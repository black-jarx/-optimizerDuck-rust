use crate::common::constants::history_directory;
use crate::domain::models::ChangeRecord;
use std::fs;

pub fn save_record(record: &ChangeRecord) -> Result<(), String> {
    let dir = history_directory();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create History dir: {e}"))?;
    let safe = record
        .optimization_key
        .replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_");
    let path = dir.join(format!("{safe}.json"));
    let json = serde_json::to_string_pretty(record)
        .map_err(|e| format!("Failed to serialize history record: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Failed to write history file: {e}"))?;
    Ok(())
}

pub fn load_all_records() -> Vec<ChangeRecord> {
    let mut list = Vec::new();
    let Ok(entries) = fs::read_dir(history_directory()) else {
        return list;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()) == Some("json") {
            if let Ok(raw) = fs::read_to_string(&p) {
                if let Ok(rec) = serde_json::from_str::<ChangeRecord>(&raw) {
                    list.push(rec);
                }
            }
        }
    }
    list.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    list
}
