use crate::domain::models::ServiceStartupType;
use crate::services::shell::run_command;

pub fn query_service_startup(name: &str) -> Option<ServiceStartupType> {
    let out = run_command("sc.exe", &["qc", name]);
    if !out.success {
        return None;
    }
    for line in out.stdout.lines() {
        let l = line.trim();
        if l.starts_with("START_TYPE") {
            if l.contains("DISABLED") {
                return Some(ServiceStartupType::Disabled);
            } else if l.contains("DEMAND_START") {
                return Some(ServiceStartupType::Manual);
            } else if l.contains("DELAYED") {
                return Some(ServiceStartupType::AutomaticDelayedStart);
            } else if l.contains("AUTO_START") {
                return Some(ServiceStartupType::Automatic);
            } else if l.contains("BOOT_START") {
                return Some(ServiceStartupType::Boot);
            } else if l.contains("SYSTEM_START") {
                return Some(ServiceStartupType::System);
            }
        }
    }
    None
}

pub fn set_service_startup(name: &str, startup: ServiceStartupType) -> Result<(), String> {
    let start_arg = format!("start= {}", startup.sc_value());
    let out = run_command("sc.exe", &["config", name, &start_arg]);
    if out.success {
        if startup == ServiceStartupType::Disabled {
            let _ = run_command("sc.exe", &["stop", name]);
        }
        Ok(())
    } else {
        Err(format!("sc config {name} failed: {} {}", out.stdout, out.stderr))
    }
}

pub fn service_exists(name: &str) -> bool {
    run_command("sc.exe", &["query", name]).success
}
