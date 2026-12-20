use crate::domain::models::RegistryValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryRead {
    Present(RegistryValue),
    Missing,
    Error(String),
}

impl RegistryRead {
    pub fn matches(&self, target: &RegistryValue) -> bool {
        match self {
            Self::Present(v) => v == target,
            _ => false,
        }
    }
}

pub fn split_hive(full_path: &str) -> Option<(&'static str, &str)> {
    let trimmed = full_path.trim().trim_start_matches('\\');
    let (hive, sub) = trimmed.split_once('\\').unwrap_or((trimmed, ""));
    let normalized = match hive.to_ascii_uppercase().as_str() {
        "HKLM" | "HKEY_LOCAL_MACHINE" => "HKLM",
        "HKCU" | "HKEY_CURRENT_USER" => "HKCU",
        "HKCR" | "HKEY_CLASSES_ROOT" => "HKCR",
        "HKU" | "HKEY_USERS" => "HKU",
        _ => return None,
    };
    Some((normalized, sub))
}

#[cfg(windows)]
mod platform {
    use super::*;
    use winreg::enums::*;
    use winreg::{RegKey, RegValue};

    fn predef(hive: &str) -> Option<RegKey> {
        match hive {
            "HKLM" => Some(RegKey::predef(HKEY_LOCAL_MACHINE)),
            "HKCU" => Some(RegKey::predef(HKEY_CURRENT_USER)),
            "HKCR" => Some(RegKey::predef(HKEY_CLASSES_ROOT)),
            "HKU" => Some(RegKey::predef(HKEY_USERS)),
            _ => None,
        }
    }

    pub fn read_value(path: &str, name: &str) -> RegistryRead {
        let Some((hive, sub)) = split_hive(path) else {
            return RegistryRead::Error(format!("Invalid registry hive in {path}"));
        };
        let Some(root) = predef(hive) else {
            return RegistryRead::Error(format!("Unsupported hive {hive}"));
        };
        let key = match root.open_subkey_with_flags(sub, KEY_READ | KEY_WOW64_64KEY) {
            Ok(k) => k,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return RegistryRead::Missing,
            Err(e) => return RegistryRead::Error(e.to_string()),
        };
        let raw: RegValue = match key.get_raw_value(name) {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return RegistryRead::Missing,
            Err(e) => return RegistryRead::Error(e.to_string()),
        };
        match raw.vtype {
            RegType::REG_DWORD => {
                if raw.bytes.len() >= 4 {
                    let val = u32::from_le_bytes([raw.bytes[0], raw.bytes[1], raw.bytes[2], raw.bytes[3]]);
                    RegistryRead::Present(RegistryValue::DWord(val))
                } else {
                    RegistryRead::Error("Invalid REG_DWORD length".into())
                }
            }
            RegType::REG_QWORD => {
                if raw.bytes.len() >= 8 {
                    let mut arr = [0u8; 8];
                    arr.copy_from_slice(&raw.bytes[..8]);
                    RegistryRead::Present(RegistryValue::QWord(u64::from_le_bytes(arr)))
                } else {
                    RegistryRead::Error("Invalid REG_QWORD length".into())
                }
            }
            RegType::REG_SZ => {
                let s = decode_utf16(&raw.bytes);
                RegistryRead::Present(RegistryValue::String(s))
            }
            RegType::REG_EXPAND_SZ => {
                let s = decode_utf16(&raw.bytes);
                RegistryRead::Present(RegistryValue::ExpandString(s))
            }
            RegType::REG_BINARY => RegistryRead::Present(RegistryValue::Binary(raw.bytes)),
            RegType::REG_MULTI_SZ => {
                let s = decode_utf16(&raw.bytes);
                let parts = s.split('\0').filter(|p| !p.is_empty()).map(|p| p.to_string()).collect();
                RegistryRead::Present(RegistryValue::MultiString(parts))
            }
            _ => RegistryRead::Present(RegistryValue::Binary(raw.bytes)),
        }
    }

    pub fn write_value(path: &str, name: &str, value: &RegistryValue) -> Result<(), String> {
        let (hive, sub) = split_hive(path).ok_or_else(|| format!("Invalid hive in {path}"))?;
        let root = predef(hive).ok_or_else(|| format!("Unsupported hive {hive}"))?;
        let (key, _) = root
            .create_subkey_with_flags(sub, KEY_SET_VALUE | KEY_READ | KEY_WOW64_64KEY)
            .map_err(|e| format!("Failed to open/create {path}: {e}"))?;

        match value {
            RegistryValue::DWord(v) => key.set_value(name, v),
            RegistryValue::QWord(v) => key.set_value(name, v),
            RegistryValue::String(s) => key.set_value(name, s),
            RegistryValue::ExpandString(s) => {
                let raw = RegValue {
                    bytes: encode_utf16(s),
                    vtype: RegType::REG_EXPAND_SZ,
                };
                key.set_raw_value(name, &raw)
            }
            RegistryValue::MultiString(items) => key.set_value(name, items),
            RegistryValue::Binary(bytes) => {
                let raw = RegValue {
                    bytes: bytes.clone(),
                    vtype: RegType::REG_BINARY,
                };
                key.set_raw_value(name, &raw)
            }
        }
        .map_err(|e| format!("Failed to write {path}\\{name}: {e}"))
    }

    pub fn delete_value(path: &str, name: &str) -> Result<(), String> {
        let (hive, sub) = split_hive(path).ok_or_else(|| format!("Invalid hive in {path}"))?;
        let root = predef(hive).ok_or_else(|| format!("Unsupported hive {hive}"))?;
        let key = match root.open_subkey_with_flags(sub, KEY_SET_VALUE | KEY_WOW64_64KEY) {
            Ok(k) => k,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.to_string()),
        };
        match key.delete_value(name) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("Failed to delete {path}\\{name}: {e}")),
        }
    }

    pub fn key_exists(path: &str) -> bool {
        let Some((hive, sub)) = split_hive(path) else {
            return false;
        };
        let Some(root) = predef(hive) else {
            return false;
        };
        root.open_subkey_with_flags(sub, KEY_READ | KEY_WOW64_64KEY).is_ok()
    }

    pub fn delete_subkey_tree(path: &str) -> Result<(), String> {
        let (hive, sub) = split_hive(path).ok_or_else(|| format!("Invalid hive in {path}"))?;
        let root = predef(hive).ok_or_else(|| format!("Unsupported hive {hive}"))?;
        match root.delete_subkey_all(sub) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("Failed to delete key tree {path}: {e}")),
        }
    }

    pub fn enum_value_names(path: &str) -> Vec<(String, String)> {
        let Some((hive, sub)) = split_hive(path) else {
            return Vec::new();
        };
        let Some(root) = predef(hive) else {
            return Vec::new();
        };
        let Ok(key) = root.open_subkey_with_flags(sub, KEY_READ | KEY_WOW64_64KEY) else {
            return Vec::new();
        };
        key.enum_values()
            .filter_map(|res| res.ok())
            .map(|(name, val)| {
                let s = match val.vtype {
                    RegType::REG_SZ | RegType::REG_EXPAND_SZ => decode_utf16(&val.bytes),
                    _ => String::new(),
                };
                (name, s)
            })
            .collect()
    }

    fn decode_utf16(bytes: &[u8]) -> String {
        let u16s: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let trimmed = match u16s.iter().rposition(|&c| c != 0) {
            Some(pos) => &u16s[..=pos],
            None => &[],
        };
        String::from_utf16_lossy(trimmed)
    }

    fn encode_utf16(s: &str) -> Vec<u8> {
        let mut out = Vec::with_capacity((s.len() + 1) * 2);
        for c in s.encode_utf16().chain(std::iter::once(0)) {
            out.extend_from_slice(&c.to_le_bytes());
        }
        out
    }
}

#[cfg(not(windows))]
mod platform {
    use super::*;

    pub fn read_value(_path: &str, _name: &str) -> RegistryRead {
        RegistryRead::Missing
    }
    pub fn write_value(_path: &str, _name: &str, _value: &RegistryValue) -> Result<(), String> {
        Ok(())
    }
    pub fn delete_value(_path: &str, _name: &str) -> Result<(), String> {
        Ok(())
    }
    pub fn key_exists(_path: &str) -> bool {
        false
    }
    pub fn delete_subkey_tree(_path: &str) -> Result<(), String> {
        Ok(())
    }
    pub fn enum_value_names(_path: &str) -> Vec<(String, String)> {
        Vec::new()
    }
}

pub use platform::{
    delete_subkey_tree, delete_value, enum_value_names, key_exists, read_value, write_value,
};
