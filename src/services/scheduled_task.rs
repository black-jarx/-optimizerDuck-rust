use crate::domain::models::ScheduledTaskEntry;
use crate::services::shell::{run_command, run_powershell};

pub fn is_task_enabled(full_path: &str) -> Option<bool> {
    let out = run_command("schtasks.exe", &["/Query", "/TN", full_path, "/FO", "CSV", "/NH"]);
    if !out.success {
        return None;
    }
    let lower = out.stdout.to_ascii_lowercase();
    if lower.contains("disabled") {
        Some(false)
    } else if !lower.is_empty() {
        Some(true)
    } else {
        None
    }
}

pub fn set_task_enabled(full_path: &str, enabled: bool) -> Result<(), String> {
    let flag = if enabled { "/Enable" } else { "/Disable" };
    let out = run_command("schtasks.exe", &["/Change", "/TN", full_path, flag]);
    if out.success {
        Ok(())
    } else {
        Err(format!(
            "schtasks {flag} {full_path} failed: {} {}",
            out.stdout, out.stderr
        ))
    }
}

pub fn delete_task(full_path: &str) -> Result<(), String> {
    let out = run_command("schtasks.exe", &["/Delete", "/TN", full_path, "/F"]);
    if out.success {
        Ok(())
    } else {
        Err(format!(
            "schtasks /Delete {full_path} failed: {} {}",
            out.stdout, out.stderr
        ))
    }
}

pub fn list_scheduled_tasks() -> Vec<ScheduledTaskEntry> {
    let script = r#"
Get-ScheduledTask -ErrorAction SilentlyContinue | Select-Object TaskName,TaskPath,State,Description,
    @{N='Triggers';E={($_.Triggers | ForEach-Object { $_.CimClass.CimClassName -replace 'MSFT_Task','' -replace 'Trigger','' }) -join ','}} |
    ConvertTo-Json -Compress
"#;
    let out = run_powershell(script);
    if !out.success || out.stdout.is_empty() {
        return Vec::new();
    }
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&out.stdout) else {
        return Vec::new();
    };
    let arr = val.as_array().cloned().unwrap_or_else(|| vec![val]);
    let mut tasks = Vec::new();
    for item in arr {
        let name = item["TaskName"].as_str().unwrap_or_default().to_string();
        let folder = item["TaskPath"].as_str().unwrap_or("\\").to_string();
        let state = item["State"].as_str().unwrap_or("Unknown").to_string();
        let description = item["Description"].as_str().unwrap_or("").to_string();
        let triggers_raw = item["Triggers"].as_str().unwrap_or("");
        let triggers = triggers_raw
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        let enabled = !state.eq_ignore_ascii_case("Disabled");
        tasks.push(ScheduledTaskEntry {
            path: format!("{folder}{name}"),
            name,
            state,
            enabled,
            description,
            triggers,
        });
    }
    tasks.sort_by(|a, b| a.path.to_lowercase().cmp(&b.path.to_lowercase()));
    tasks
}
