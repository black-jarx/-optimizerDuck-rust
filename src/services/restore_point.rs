use crate::common::constants::RESTORE_POINT_NAME;
use crate::services::shell::run_powershell;

pub fn create_restore_point(description: Option<&str>) -> Result<String, String> {
    let name = description.unwrap_or(RESTORE_POINT_NAME).replace('\'', "''");
    let script = format!(
        "Enable-ComputerRestore -Drive \"$env:SystemDrive\\\" -ErrorAction SilentlyContinue; Checkpoint-Computer -Description '{name}' -RestorePointType MODIFY_SETTINGS"
    );
    let out = run_powershell(&script);
    if out.success {
        Ok(format!("Created System Restore Point: {name}"))
    } else {
        Err(format!(
            "Failed to create restore point: {} {}",
            out.stdout, out.stderr
        ))
    }
}
