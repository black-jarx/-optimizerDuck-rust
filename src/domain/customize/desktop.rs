use crate::domain::models::*;

fn icon_toggle(
    key: &'static str,
    name: &'static str,
    description: &'static str,
    clsid: &str,
    default_hidden: bool,
) -> CustomizeSettingDef {
    CustomizeSettingDef {
        key,
        category: CustomizeCategoryId::Desktop,
        section: "Icons",
        name,
        description,
        recommendation: RecommendationState::None,
        condition: ConditionKind::Always,
        behavior: CustomizeBehavior::Toggle(vec![RegistryToggleDef {
            path: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel".into(),
            name: clsid.into(),
            on_value: RegistryValue::DWord(0),
            off_value: RegistryValue::DWord(1),
            default_value: Some(RegistryValue::DWord(if default_hidden { 1 } else { 0 })),
            is_optional: false,
        }]),
    }
}

pub fn items() -> Vec<CustomizeSettingDef> {
    vec![
        icon_toggle("Desktop.ShowThisPc", "Show This PC", "Display the This PC icon on the desktop.", "{20D04FE0-3AEA-1069-A2D8-08002B30309D}", true),
        icon_toggle("Desktop.ShowRecycleBin", "Show Recycle Bin", "Display the Recycle Bin icon on the desktop.", "{645FF040-5081-101B-9F08-00AA002F954E}", false),
        icon_toggle("Desktop.ShowUserFiles", "Show User Files", "Display your personal user folder icon on the desktop.", "{59031a47-3f72-44a7-89c5-5595fe6b30ee}", true),
        icon_toggle("Desktop.ShowNetwork", "Show Network", "Display the Network icon on the desktop.", "{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}", true),
        icon_toggle("Desktop.ShowControlPanel", "Show Control Panel", "Display the Control Panel icon on the desktop.", "{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}", true),
        CustomizeSettingDef {
            key: "Desktop.ShowDesktopIcons",
            category: CustomizeCategoryId::Desktop,
            section: "Icons",
            name: "Show Desktop Icons",
            description: "Toggle visibility of all icons on the desktop.",
            recommendation: RecommendationState::None,
            condition: ConditionKind::Always,
            behavior: CustomizeBehavior::Toggle(vec![RegistryToggleDef {
                path: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced".into(),
                name: "HideIcons".into(),
                on_value: RegistryValue::DWord(0),
                off_value: RegistryValue::DWord(1),
                default_value: Some(RegistryValue::DWord(0)),
                is_optional: false,
            }]),
        },
        CustomizeSettingDef {
            key: "Desktop.ShortcutArrow",
            category: CustomizeCategoryId::Desktop,
            section: "Behaviors",
            name: "Show Shortcut Arrow",
            description: "Show or hide the shortcut overlay arrow on desktop icons using the embedded blank.ico.",
            recommendation: RecommendationState::None,
            condition: ConditionKind::Always,
            behavior: CustomizeBehavior::ShortcutArrow,
        },
    ]
}
