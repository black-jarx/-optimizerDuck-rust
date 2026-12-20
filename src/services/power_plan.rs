use crate::common::constants::{assets_directory, EMBEDDED_POWER_PLAN, POWER_PLAN_GUID};
use crate::services::shell::run_command;
use std::fs;

pub fn get_active_scheme_guid() -> Option<String> {
    let out = run_command("powercfg.exe", &["/getactivescheme"]);
    if !out.success {
        return None;
    }
    // Output: "Power Scheme GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced)"
    for token in out.stdout.split_whitespace() {
        if token.len() == 36 && token.chars().filter(|&c| c == '-').count() == 4 {
            return Some(token.to_ascii_lowercase());
        }
    }
    None
}

pub fn set_active_scheme(guid: &str) -> Result<(), String> {
    let out = run_command("powercfg.exe", &["/setactive", guid]);
    if out.success {
        Ok(())
    } else {
        Err(format!("powercfg /setactive failed: {} {}", out.stdout, out.stderr))
    }
}

pub fn delete_scheme(guid: &str) -> Result<(), String> {
    let out = run_command("powercfg.exe", &["/delete", guid]);
    if out.success {
        Ok(())
    } else {
        Err(format!("powercfg /delete failed: {} {}", out.stdout, out.stderr))
    }
}

pub fn extract_and_install_power_plan() -> Result<(String, String), String> {
    let previous = get_active_scheme_guid()
        .ok_or_else(|| "Failed to detect active power plan GUID".to_string())?;

    let dir = assets_directory().join("PowerPlans");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create PowerPlans dir: {e}"))?;
    let pow_path = dir.join("optimizerDuck.pow");
    fs::write(&pow_path, EMBEDDED_POWER_PLAN)
        .map_err(|e| format!("Failed to extract optimizerDuck.pow: {e}"))?;

    let path_str = pow_path.to_string_lossy().to_string();
    let import = run_command("powercfg.exe", &["/import", &path_str, POWER_PLAN_GUID]);
    if !import.success {
        // Fallback: import without explicit GUID and parse returned GUID
        let retry = run_command("powercfg.exe", &["/import", &path_str]);
        if !retry.success {
            return Err(format!("powercfg /import failed: {} {}", retry.stdout, retry.stderr));
        }
        let installed = retry
            .stdout
            .split_whitespace()
            .find(|t| t.len() == 36 && t.chars().filter(|&c| c == '-').count() == 4)
            .unwrap_or(POWER_PLAN_GUID)
            .to_ascii_lowercase();
        set_active_scheme(&installed)?;
        return Ok((previous, installed));
    }

    set_active_scheme(POWER_PLAN_GUID)?;
    Ok((previous, POWER_PLAN_GUID.to_string()))
}
