use crate::domain::models::{RegistryValue, StartupEntry};
use crate::services::registry::{delete_value, enum_value_names, write_value};

const STARTUP_KEYS: &[(&str, &str)] = &[
    (r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "Current User (Run)"),
    (r"HKCU\Software\Microsoft\Windows\CurrentVersion\RunOnce", "Current User (RunOnce)"),
    (r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run", "All Users (Run)"),
    (r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce", "All Users (RunOnce)"),
    (r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", "All Users WOW64 (Run)"),
];

pub fn list_startup_entries() -> Vec<StartupEntry> {
    let mut entries = Vec::new();
    for (path, label) in STARTUP_KEYS {
        for (name, cmd) in enum_value_names(path) {
            if name.is_empty() {
                continue;
            }
            entries.push(StartupEntry {
                name,
                command: cmd,
                location: label.to_string(),
                source_type: "Registry".to_string(),
                enabled: true,
                registry_path: Some((*path).to_string()),
            });
        }
    }
    entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    entries
}

pub fn delete_startup_entry(entry: &StartupEntry) -> Result<(), String> {
    if let Some(path) = &entry.registry_path {
        delete_value(path, &entry.name)
    } else {
        Err("Only registry startup entries can be removed here".to_string())
    }
}

pub fn add_startup_entry(path: &str, name: &str, command: &str) -> Result<(), String> {
    write_value(path, name, &RegistryValue::String(command.to_string()))
}
