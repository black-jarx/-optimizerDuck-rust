use crate::common::constants::{assets_directory, EMBEDDED_BLANK_ICO};
use crate::domain::models::{CustomizeBehavior, CustomizeSettingDef, RegistryValue};
use crate::services::registry::{
    delete_subkey_tree, delete_value, key_exists, read_value, write_value, RegistryRead,
};
use std::fs;

const SHORTCUT_KEY: &str = r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Icons";
const CLASSIC_MENU_BASE: &str = r"HKCU\SOFTWARE\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
const CLASSIC_MENU_INPROC: &str =
    r"HKCU\SOFTWARE\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32";

pub fn read_toggle_state(def: &CustomizeSettingDef) -> bool {
    match &def.behavior {
        CustomizeBehavior::Toggle(toggles) => toggles.iter().filter(|t| !t.is_optional).all(|t| {
            match read_value(&t.path, &t.name) {
                RegistryRead::Present(v) => v == t.on_value,
                RegistryRead::Missing => t.default_value.as_ref() == Some(&t.on_value),
                RegistryRead::Error(_) => false,
            }
        }),
        CustomizeBehavior::ShortcutArrow => match read_value(SHORTCUT_KEY, "29") {
            RegistryRead::Present(RegistryValue::String(s)) => {
                let lower = s.to_ascii_lowercase();
                !(lower.contains("shell32.dll,-50")
                    || lower.contains("shell32.dll,50")
                    || lower.ends_with("blank.ico")
                    || lower.ends_with("transparent.ico")
                    || lower.ends_with("blankicon.ico"))
            }
            _ => true,
        },
        CustomizeBehavior::MouseAcceleration => {
            let speed = read_string_int(r"HKCU\Control Panel\Mouse", "MouseSpeed");
            let t1 = read_string_int(r"HKCU\Control Panel\Mouse", "MouseThreshold1");
            let t2 = read_string_int(r"HKCU\Control Panel\Mouse", "MouseThreshold2");
            speed != 0 || t1 != 0 || t2 != 0
        }
        CustomizeBehavior::NumLockOnBoot => {
            let cur = read_string_int(r"HKCU\Control Panel\Keyboard", "InitialKeyboardIndicators");
            let def_v = read_string_int(r"HKU\.DEFAULT\Control Panel\Keyboard", "InitialKeyboardIndicators");
            (cur & 2) == 2 && (def_v & 2) == 2
        }
        CustomizeBehavior::ClassicContextMenu => key_exists(CLASSIC_MENU_INPROC),
        CustomizeBehavior::Dropdown(_) => false,
    }
}

pub fn read_dropdown_state(def: &CustomizeSettingDef) -> String {
    let CustomizeBehavior::Dropdown(options) = &def.behavior else {
        return String::new();
    };
    for opt in options {
        let matched = opt.bindings.iter().all(|b| {
            if let Some(target) = &b.value {
                read_value(&b.path, &b.name).matches(target)
            } else {
                true
            }
        });
        if matched {
            return opt.key.clone();
        }
    }
    options.first().map(|o| o.key.clone()).unwrap_or_default()
}

pub fn apply_toggle(def: &CustomizeSettingDef, on: bool) -> Result<(), String> {
    match &def.behavior {
        CustomizeBehavior::Toggle(toggles) => {
            for t in toggles {
                let target = if on { &t.on_value } else { &t.off_value };
                write_value(&t.path, &t.name, target)?;
            }
            Ok(())
        }
        CustomizeBehavior::ShortcutArrow => {
            if on {
                delete_value(SHORTCUT_KEY, "29")
            } else {
                let dir = assets_directory().join("Desktop");
                fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                let ico = dir.join("blank.ico");
                fs::write(&ico, EMBEDDED_BLANK_ICO).map_err(|e| e.to_string())?;
                write_value(
                    SHORTCUT_KEY,
                    "29",
                    &RegistryValue::String(ico.to_string_lossy().to_string()),
                )
            }
        }
        CustomizeBehavior::MouseAcceleration => {
            let p = r"HKCU\Control Panel\Mouse";
            write_value(p, "MouseSpeed", &RegistryValue::String(if on { "1" } else { "0" }.into()))?;
            write_value(p, "MouseThreshold1", &RegistryValue::String(if on { "6" } else { "0" }.into()))?;
            write_value(p, "MouseThreshold2", &RegistryValue::String(if on { "10" } else { "0" }.into()))?;
            Ok(())
        }
        CustomizeBehavior::NumLockOnBoot => {
            for p in [r"HKCU\Control Panel\Keyboard", r"HKU\.DEFAULT\Control Panel\Keyboard"] {
                let cur = read_string_int(p, "InitialKeyboardIndicators");
                let next = if on { cur | 2 } else { cur & !2 };
                write_value(p, "InitialKeyboardIndicators", &RegistryValue::String(next.to_string()))?;
            }
            Ok(())
        }
        CustomizeBehavior::ClassicContextMenu => {
            if on {
                write_value(CLASSIC_MENU_INPROC, "", &RegistryValue::String(String::new()))
            } else {
                delete_subkey_tree(CLASSIC_MENU_BASE)
            }
        }
        CustomizeBehavior::Dropdown(_) => Ok(()),
    }
}

pub fn apply_dropdown(def: &CustomizeSettingDef, option_key: &str) -> Result<(), String> {
    let CustomizeBehavior::Dropdown(options) = &def.behavior else {
        return Ok(());
    };
    let Some(opt) = options.iter().find(|o| o.key == option_key) else {
        return Err(format!("Unknown option {option_key}"));
    };
    for b in &opt.bindings {
        if let Some(val) = &b.value {
            write_value(&b.path, &b.name, val)?;
        }
    }
    Ok(())
}

fn read_string_int(path: &str, name: &str) -> i64 {
    match read_value(path, name) {
        RegistryRead::Present(RegistryValue::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        RegistryRead::Present(RegistryValue::DWord(v)) => v as i64,
        _ => 0,
    }
}
