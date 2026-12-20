use crate::domain::models::CleanupEntry;
use crate::services::recycle_bin::{empty_recycle_bin, query_recycle_bin_size};
use std::fs;
use std::path::Path;

fn dir_size(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in entries.flatten() {
        let p = entry.path();
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                total = total.saturating_add(meta.len());
            } else if meta.is_dir() {
                total = total.saturating_add(dir_size(&p));
            }
        }
    }
    total
}

fn clear_dir_contents(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    let mut freed = 0u64;
    for entry in entries.flatten() {
        let p = entry.path();
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                let len = meta.len();
                if fs::remove_file(&p).is_ok() {
                    freed = freed.saturating_add(len);
                }
            } else if meta.is_dir() {
                let sz = dir_size(&p);
                if fs::remove_dir_all(&p).is_ok() {
                    freed = freed.saturating_add(sz);
                }
            }
        }
    }
    freed
}

pub fn scan_cleanup_items() -> Vec<CleanupEntry> {
    let local_app = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let windir = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
    let temp = std::env::var("TEMP").unwrap_or_else(|_| format!(r"{local_app}\Temp"));

    let candidates: Vec<(&str, &str, &str, String)> = vec![
        ("user_temp", "User Temp Files", "Temporary files created by user applications.", temp),
        ("win_temp", "Windows Temp Files", "System temporary files stored in Windows\\Temp.", format!(r"{windir}\Temp")),
        ("wu_cache", "Windows Update Cache", "Downloaded update packages in SoftwareDistribution\\Download.", format!(r"{windir}\SoftwareDistribution\Download")),
        ("prefetch", "Prefetch Cache", "Windows application launch prefetch files.", format!(r"{windir}\Prefetch")),
        ("d3d_cache", "DirectX Shader Cache", "Compiled GPU shaders stored in LocalAppData\\D3DSCache.", format!(r"{local_app}\D3DSCache")),
        ("wer_reports", "Windows Error Reports", "Crash dumps and archived WER reports.", format!(r"{local_app}\Microsoft\Windows\WER")),
        ("thumbnails", "Thumbnail Cache", "Cached Explorer icon and photo thumbnails.", format!(r"{local_app}\Microsoft\Windows\Explorer")),
    ];

    let mut items = Vec::new();
    for (id, name, desc, path) in candidates {
        let sz = dir_size(Path::new(&path));
        items.push(CleanupEntry {
            id: id.into(),
            name: name.into(),
            description: desc.into(),
            path,
            size_bytes: sz,
            selected: sz > 0 && (id == "user_temp" || id == "win_temp" || id == "d3d_cache"),
            is_recycle_bin: false,
        });
    }

    let rb_size = query_recycle_bin_size();
    items.push(CleanupEntry {
        id: "recycle_bin".into(),
        name: "Recycle Bin".into(),
        description: "Permanently delete items currently in the Recycle Bin.".into(),
        path: "Shell:RecycleBinFolder".into(),
        size_bytes: rb_size,
        selected: false,
        is_recycle_bin: true,
    });

    items
}

pub fn clean_selected_items(items: &[CleanupEntry]) -> (u64, Vec<String>) {
    let mut freed = 0u64;
    let mut errors = Vec::new();
    for item in items.iter().filter(|i| i.selected) {
        if item.is_recycle_bin {
            if let Err(e) = empty_recycle_bin() {
                errors.push(e);
            } else {
                freed = freed.saturating_add(item.size_bytes);
            }
        } else {
            freed = freed.saturating_add(clear_dir_contents(Path::new(&item.path)));
        }
    }
    (freed, errors)
}
