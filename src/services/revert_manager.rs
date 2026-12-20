use crate::common::constants::revert_directory;
use crate::domain::models::{ApplyResult, ChangeEntry, RevertData, RevertStep};
use crate::services::hibernation::set_hibernation;
use crate::services::power_plan::{delete_scheme, set_active_scheme};
use crate::services::registry::{delete_value, write_value};
use crate::services::scheduled_task::set_task_enabled;
use crate::services::service_ctrl::set_service_startup;
use crate::services::shell::run_powershell;
use crate::services::usb_power::restore_usb_power_state;
use std::collections::HashMap;
use std::fs;

fn file_path(key: &str) -> std::path::PathBuf {
    let safe = key.replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_");
    revert_directory().join(format!("{safe}.json"))
}

pub fn save_revert(data: &RevertData) -> Result<(), String> {
    let dir = revert_directory();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create Revert dir: {e}"))?;
    let json = serde_json::to_string_pretty(data)
        .map_err(|e| format!("Failed to serialize revert data: {e}"))?;
    fs::write(file_path(&data.optimization_key), json)
        .map_err(|e| format!("Failed to write revert file: {e}"))?;
    Ok(())
}

pub fn load_revert(key: &str) -> Option<RevertData> {
    let raw = fs::read_to_string(file_path(key)).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn delete_revert(key: &str) {
    let _ = fs::remove_file(file_path(key));
}

pub fn load_all_reverts() -> HashMap<String, RevertData> {
    let mut map = HashMap::new();
    let Ok(entries) = fs::read_dir(revert_directory()) else {
        return map;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()) == Some("json") {
            if let Ok(raw) = fs::read_to_string(&p) {
                if let Ok(data) = serde_json::from_str::<RevertData>(&raw) {
                    map.insert(data.optimization_key.clone(), data);
                }
            }
        }
    }
    map
}

pub fn execute_revert(key: &str) -> ApplyResult {
    let Some(data) = load_revert(key) else {
        return ApplyResult {
            succeeded: false,
            message: format!("No revert data found for {key}"),
            entries: vec![],
        };
    };

    let mut entries = Vec::new();
    let mut all_ok = true;

    for step in data.steps.iter().rev() {
        match step {
            RevertStep::Registry {
                path,
                name,
                previous,
                existed,
            } => {
                let res = if *existed {
                    if let Some(val) = previous {
                        write_value(path, name, val)
                    } else {
                        Ok(())
                    }
                } else {
                    delete_value(path, name)
                };
                let ok = res.is_ok();
                if !ok {
                    all_ok = false;
                }
                entries.push(ChangeEntry {
                    target: format!("{path}\\{name}"),
                    description: if *existed { "Restored registry value" } else { "Removed registry value" }.into(),
                    succeeded: ok,
                    skipped: false,
                    error: res.err(),
                });
            }
            RevertStep::Service {
                name,
                previous_startup,
            } => {
                let res = set_service_startup(name, *previous_startup);
                let ok = res.is_ok();
                if !ok {
                    all_ok = false;
                }
                entries.push(ChangeEntry {
                    target: name.clone(),
                    description: format!("Restored service startup to {}", previous_startup.label()),
                    succeeded: ok,
                    skipped: false,
                    error: res.err(),
                });
            }
            RevertStep::ScheduledTask { path, was_enabled } => {
                let res = set_task_enabled(path, *was_enabled);
                let ok = res.is_ok();
                if !ok {
                    all_ok = false;
                }
                entries.push(ChangeEntry {
                    target: path.clone(),
                    description: if *was_enabled { "Re-enabled task" } else { "Disabled task" }.into(),
                    succeeded: ok,
                    skipped: false,
                    error: res.err(),
                });
            }
            RevertStep::PowerPlan {
                previous_guid,
                installed_guid,
            } => {
                let res = set_active_scheme(previous_guid);
                let ok = res.is_ok();
                if ok && installed_guid != previous_guid {
                    let _ = delete_scheme(installed_guid);
                } else if !ok {
                    all_ok = false;
                }
                entries.push(ChangeEntry {
                    target: "Power Plan".into(),
                    description: format!("Restored power scheme {previous_guid}"),
                    succeeded: ok,
                    skipped: false,
                    error: res.err(),
                });
            }
            RevertStep::Hibernation { was_present } => {
                let res = set_hibernation(*was_present);
                let ok = res.is_ok();
                if !ok {
                    all_ok = false;
                }
                entries.push(ChangeEntry {
                    target: "Hibernation".into(),
                    description: format!("Restored hibernation to {was_present}"),
                    succeeded: ok,
                    skipped: false,
                    error: res.err(),
                });
            }
            RevertStep::UsbPower {
                instance_name,
                was_enabled,
            } => {
                let res = restore_usb_power_state(instance_name, *was_enabled);
                let ok = res.is_ok();
                if !ok {
                    all_ok = false;
                }
                entries.push(ChangeEntry {
                    target: instance_name.clone(),
                    description: format!("Restored USB power saving to {was_enabled}"),
                    succeeded: ok,
                    skipped: false,
                    error: res.err(),
                });
            }
            RevertStep::Shell {
                command,
                revert_command,
            } => {
                if let Some(rc) = revert_command {
                    let out = run_powershell(rc);
                    if !out.success {
                        all_ok = false;
                    }
                    entries.push(ChangeEntry {
                        target: command.clone(),
                        description: "Executed revert command".into(),
                        succeeded: out.success,
                        skipped: false,
                        error: if out.success { None } else { Some(out.stderr) },
                    });
                }
            }
        }
    }

    if all_ok {
        delete_revert(key);
    }

    ApplyResult {
        succeeded: all_ok,
        message: if all_ok {
            format!("Successfully reverted {key}")
        } else {
            format!("Reverted {key} with some errors")
        },
        entries,
    }
}
