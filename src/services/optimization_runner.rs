use crate::common::constants::POWER_PLAN_GUID;
use crate::domain::models::*;
use crate::domain::optimizations::bloatware_and_services::optional_feature_groups;
use crate::domain::optimizations::gpu::{gpu_items_for_key, resolve_display_class_path};
use crate::services::hibernation::{is_hibernation_file_present, set_hibernation};
use crate::services::history_store::save_record;
use crate::services::power_plan::{extract_and_install_power_plan, get_active_scheme_guid};
use crate::services::registry::{delete_value, read_value, write_value, RegistryRead};
use crate::services::revert_manager::save_revert;
use crate::services::scheduled_task::{is_task_enabled, set_task_enabled};
use crate::services::service_ctrl::{query_service_startup, set_service_startup};
use crate::services::usb_power::disable_usb_power_saving;
use chrono::Utc;
use std::collections::HashMap;
use uuid::Uuid;

pub fn probe_optimization_state(
    opt: &OptimizationDef,
    info: &SystemInfo,
    revert: Option<&RevertData>,
) -> OptimizationPresence {
    let at_target = match opt.kind {
        OptimizationKind::Declarative => {
            if opt.registry_items.is_empty() && opt.services.is_empty() && opt.scheduled_tasks.is_empty() {
                None
            } else {
                let reg_ok = opt.registry_items.iter().all(|item| {
                    if let Some(target) = &item.value {
                        read_value(&item.path, &item.name).matches(target)
                    } else {
                        true
                    }
                });
                let svc_ok = opt.services.iter().all(|s| {
                    query_service_startup(&s.name)
                        .map(|cur| cur == s.startup_type || cur == ServiceStartupType::Disabled)
                        .unwrap_or(true)
                });
                Some(reg_ok && svc_ok)
            }
        }
        OptimizationKind::GpuRegistry { vendor } => {
            let mut items = Vec::new();
            for gpu in info.gpus.iter().filter(|g| g.vendor == vendor) {
                if let RegistryRead::Present(RegistryValue::String(driver)) =
                    read_value(&format!(r"HKLM\SYSTEM\CurrentControlSet\Enum\{}", gpu.pnp_device_id), "Driver")
                {
                    if let Some(path) = resolve_display_class_path(&gpu.pnp_device_id, &driver) {
                        items.extend(gpu_items_for_key(opt.key, &path));
                    }
                }
            }
            if items.is_empty() {
                None
            } else {
                Some(items.iter().all(|it| {
                    it.value.as_ref().map(|v| read_value(&it.path, &it.name).matches(v)).unwrap_or(true)
                }))
            }
        }
        OptimizationKind::ConsolidateServiceHosts => {
            if info.total_ram_kb == 0 {
                None
            } else if let RegistryRead::Present(RegistryValue::DWord(val)) =
                read_value(r"HKLM\SYSTEM\CurrentControlSet\Control", "SvcHostSplitThresholdInKB")
            {
                Some(val as u64 >= info.total_ram_kb)
            } else {
                Some(false)
            }
        }
        OptimizationKind::InstallOptimizerDuckPowerPlan => {
            get_active_scheme_guid().map(|g| g.eq_ignore_ascii_case(POWER_PLAN_GUID))
        }
        OptimizationKind::DisableHibernateAndFastStartup => {
            is_hibernation_file_present().map(|present| !present)
        }
        _ => None,
    };

    match (revert.is_some(), at_target) {
        (true, Some(true)) => OptimizationPresence::Applied,
        (true, Some(false)) => OptimizationPresence::Drifted,
        (true, None) => OptimizationPresence::Unverified,
        (false, Some(true)) => OptimizationPresence::AlreadyOptimal,
        (false, _) => OptimizationPresence::NotApplied,
    }
}

fn apply_registry_item(item: &RegistryItem, steps: &mut Vec<RevertStep>, entries: &mut Vec<ChangeEntry>) -> bool {
    let Some(val) = &item.value else {
        return true;
    };
    let prev = read_value(&item.path, &item.name);
    if prev.matches(val) {
        entries.push(ChangeEntry {
            target: format!("{}\\{}", item.path, item.name),
            description: "Already at desired value".into(),
            succeeded: true,
            skipped: true,
            error: None,
        });
        return true;
    }
    let (existed, previous) = match prev {
        RegistryRead::Present(v) => (true, Some(v)),
        _ => (false, None),
    };
    let res = write_value(&item.path, &item.name, val);
    let ok = res.is_ok();
    if ok {
        steps.push(RevertStep::Registry {
            path: item.path.clone(),
            name: item.name.clone(),
            previous,
            existed,
        });
    }
    entries.push(ChangeEntry {
        target: format!("{}\\{}", item.path, item.name),
        description: format!("Set to {}", val.display()),
        succeeded: ok,
        skipped: false,
        error: res.err(),
    });
    ok
}

fn apply_service_item(item: &ServiceItem, steps: &mut Vec<RevertStep>, entries: &mut Vec<ChangeEntry>) -> bool {
    let prev = query_service_startup(&item.name);
    if prev == Some(item.startup_type) {
        entries.push(ChangeEntry {
            target: item.name.clone(),
            description: format!("Already {}", item.startup_type.label()),
            succeeded: true,
            skipped: true,
            error: None,
        });
        return true;
    }
    let res = set_service_startup(&item.name, item.startup_type);
    let ok = res.is_ok();
    if ok {
        if let Some(p) = prev {
            steps.push(RevertStep::Service {
                name: item.name.clone(),
                previous_startup: p,
            });
        }
    }
    entries.push(ChangeEntry {
        target: item.name.clone(),
        description: format!("Set startup type to {}", item.startup_type.label()),
        succeeded: ok,
        skipped: false,
        error: res.err(),
    });
    ok
}

pub fn apply_optimization(
    opt: &OptimizationDef,
    info: &SystemInfo,
    options: &HashMap<String, String>,
) -> ApplyResult {
    let mut steps = Vec::new();
    let mut entries = Vec::new();
    let mut all_ok = true;

    match opt.kind {
        OptimizationKind::Declarative => {
            for item in &opt.registry_items {
                if !apply_registry_item(item, &mut steps, &mut entries) {
                    all_ok = false;
                }
            }
            for del in &opt.delete_registry_values {
                let prev = read_value(&del.path, &del.name);
                if matches!(prev, RegistryRead::Missing) {
                    continue;
                }
                let res = delete_value(&del.path, &del.name);
                let ok = res.is_ok();
                if ok {
                    if let RegistryRead::Present(v) = prev {
                        steps.push(RevertStep::Registry {
                            path: del.path.clone(),
                            name: del.name.clone(),
                            previous: Some(v),
                            existed: true,
                        });
                    }
                } else {
                    all_ok = false;
                }
                entries.push(ChangeEntry {
                    target: format!("{}\\{}", del.path, del.name),
                    description: "Deleted registry value".into(),
                    succeeded: ok,
                    skipped: false,
                    error: res.err(),
                });
            }
            for svc in &opt.services {
                if !apply_service_item(svc, &mut steps, &mut entries) {
                    all_ok = false;
                }
            }
            for task in &opt.scheduled_tasks {
                let was_enabled = is_task_enabled(task);
                if was_enabled == Some(false) {
                    entries.push(ChangeEntry {
                        target: task.clone(),
                        description: "Task already disabled".into(),
                        succeeded: true,
                        skipped: true,
                        error: None,
                    });
                    continue;
                }
                let res = set_task_enabled(task, false);
                let ok = res.is_ok();
                if ok {
                    steps.push(RevertStep::ScheduledTask {
                        path: task.clone(),
                        was_enabled: was_enabled.unwrap_or(true),
                    });
                } else {
                    all_ok = false;
                }
                entries.push(ChangeEntry {
                    target: task.clone(),
                    description: "Disabled scheduled task".into(),
                    succeeded: ok,
                    skipped: false,
                    error: res.err(),
                });
            }
        }
        OptimizationKind::GpuRegistry { vendor } => {
            for gpu in info.gpus.iter().filter(|g| g.vendor == vendor) {
                if let RegistryRead::Present(RegistryValue::String(driver)) =
                    read_value(&format!(r"HKLM\SYSTEM\CurrentControlSet\Enum\{}", gpu.pnp_device_id), "Driver")
                {
                    if let Some(path) = resolve_display_class_path(&gpu.pnp_device_id, &driver) {
                        for item in gpu_items_for_key(opt.key, &path) {
                            if !apply_registry_item(&item, &mut steps, &mut entries) {
                                all_ok = false;
                            }
                        }
                    }
                }
            }
        }
        OptimizationKind::ConsolidateServiceHosts => {
            let kb = info.total_ram_kb.min(u32::MAX as u64) as u32;
            let item = RegistryItem::dword(r"HKLM\SYSTEM\CurrentControlSet\Control", "SvcHostSplitThresholdInKB", kb);
            all_ok = apply_registry_item(&item, &mut steps, &mut entries);
        }
        OptimizationKind::DisableNicPowerSaving => {
            for path in &info.physical_nic_paths {
                let item = RegistryItem::dword(path, "PnPCapabilities", 24);
                if !apply_registry_item(&item, &mut steps, &mut entries) {
                    all_ok = false;
                }
            }
        }
        OptimizationKind::DisableOptionalFeatureServices => {
            for (gkey, _, svcs) in optional_feature_groups() {
                if options.get(gkey).map(|v| v == "true").unwrap_or(false) {
                    for svc in &svcs {
                        if !apply_service_item(svc, &mut steps, &mut entries) {
                            all_ok = false;
                        }
                    }
                }
            }
        }
        OptimizationKind::DisableHibernateAndFastStartup => {
            let mode = options
                .get("Mode")
                .map(|s| s.as_str())
                .unwrap_or(if info.device_kind == DeviceKind::Laptop {
                    "FastStartupOnly"
                } else {
                    "DisableAll"
                });
            if mode == "FastStartupOnly" {
                let item = RegistryItem::dword(
                    r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power",
                    "HiberbootEnabled",
                    0,
                );
                all_ok = apply_registry_item(&item, &mut steps, &mut entries);
            } else {
                let was_present = is_hibernation_file_present().unwrap_or(false);
                let res = set_hibernation(false);
                let ok = res.is_ok();
                if ok && was_present {
                    steps.push(RevertStep::Hibernation { was_present: true });
                } else if !ok {
                    all_ok = false;
                }
                entries.push(ChangeEntry {
                    target: "Hibernation".into(),
                    description: "Disabled hibernation (powercfg /hibernate off)".into(),
                    succeeded: ok,
                    skipped: false,
                    error: res.err(),
                });
            }
        }
        OptimizationKind::DisableUsbPowerSaving => match disable_usb_power_saving() {
            Ok(states) => {
                for st in states {
                    if st.was_enabled {
                        steps.push(RevertStep::UsbPower {
                            instance_name: st.instance_name.clone(),
                            was_enabled: true,
                        });
                    }
                    entries.push(ChangeEntry {
                        target: st.instance_name,
                        description: "Disabled USB selective suspend".into(),
                        succeeded: true,
                        skipped: !st.was_enabled,
                        error: None,
                    });
                }
            }
            Err(e) => {
                all_ok = false;
                entries.push(ChangeEntry {
                    target: "USB Power Management".into(),
                    description: "Disable USB selective suspend".into(),
                    succeeded: false,
                    skipped: false,
                    error: Some(e),
                });
            }
        },
        OptimizationKind::InstallOptimizerDuckPowerPlan => match extract_and_install_power_plan() {
            Ok((previous, installed)) => {
                steps.push(RevertStep::PowerPlan {
                    previous_guid: previous,
                    installed_guid: installed.clone(),
                });
                entries.push(ChangeEntry {
                    target: "Power Plan".into(),
                    description: format!("Activated optimizerDuck power plan ({installed})"),
                    succeeded: true,
                    skipped: false,
                    error: None,
                });
            }
            Err(e) => {
                all_ok = false;
                entries.push(ChangeEntry {
                    target: "Power Plan".into(),
                    description: "Install optimizerDuck power plan".into(),
                    succeeded: false,
                    skipped: false,
                    error: Some(e),
                });
            }
        },
    }

    let now = Utc::now();
    if !steps.is_empty() {
        let _ = save_revert(&RevertData {
            id: Uuid::new_v4().to_string(),
            optimization_key: opt.key.to_string(),
            applied_at: now,
            options: options.clone(),
            steps,
        });
    }

    let applied_count = entries.iter().filter(|e| e.succeeded && !e.skipped).count();
    let failed_count = entries.iter().filter(|e| !e.succeeded).count();
    let summary = format!("{applied_count} applied, {failed_count} failed");

    let _ = save_record(&ChangeRecord {
        id: Uuid::new_v4().to_string(),
        optimization_key: opt.key.to_string(),
        timestamp: now,
        action: "Apply".into(),
        succeeded: all_ok,
        summary: summary.clone(),
        entries: entries.clone(),
    });

    ApplyResult {
        succeeded: all_ok,
        message: if all_ok {
            format!("{} — {summary}", opt.name)
        } else {
            format!("{} completed with errors ({summary})", opt.name)
        },
        entries,
    }
}
