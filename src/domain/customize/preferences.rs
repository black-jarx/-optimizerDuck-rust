use crate::domain::models::*;

fn toggle(
    key: &'static str,
    section: &'static str,
    name: &'static str,
    description: &'static str,
    recommendation: RecommendationState,
    condition: ConditionKind,
    toggles: Vec<RegistryToggleDef>,
) -> CustomizeSettingDef {
    CustomizeSettingDef {
        key,
        category: CustomizeCategoryId::Preferences,
        section,
        name,
        description,
        recommendation,
        condition,
        behavior: CustomizeBehavior::Toggle(toggles),
    }
}

fn single_dword(path: &str, name: &str, on: u32, off: u32, default: u32) -> RegistryToggleDef {
    RegistryToggleDef {
        path: path.into(),
        name: name.into(),
        on_value: RegistryValue::DWord(on),
        off_value: RegistryValue::DWord(off),
        default_value: Some(RegistryValue::DWord(default)),
        is_optional: false,
    }
}

pub fn items(info: &SystemInfo) -> Vec<CustomizeSettingDef> {
    let is_win11 = info.os_build >= 22_000;
    let adv = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
    let pers = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

    let search_box_options = if is_win11 {
        vec![
            SettingOptionDef { key: "Hidden".into(), label: "Hidden".into(), bindings: vec![RegistryItem::dword(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search", "SearchboxTaskbarMode", 0)] },
            SettingOptionDef { key: "Icon".into(), label: "Icon Only".into(), bindings: vec![RegistryItem::dword(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search", "SearchboxTaskbarMode", 1)] },
            SettingOptionDef { key: "IconAndLabel".into(), label: "Icon & Label".into(), bindings: vec![RegistryItem::dword(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search", "SearchboxTaskbarMode", 2)] },
            SettingOptionDef { key: "SearchBox".into(), label: "Search Box".into(), bindings: vec![RegistryItem::dword(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search", "SearchboxTaskbarMode", 3)] },
        ]
    } else {
        vec![
            SettingOptionDef { key: "Hidden".into(), label: "Hidden".into(), bindings: vec![RegistryItem::dword(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search", "SearchboxTaskbarMode", 0)] },
            SettingOptionDef { key: "Icon".into(), label: "Icon Only".into(), bindings: vec![RegistryItem::dword(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search", "SearchboxTaskbarMode", 1)] },
            SettingOptionDef { key: "SearchBox".into(), label: "Search Box".into(), bindings: vec![RegistryItem::dword(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search", "SearchboxTaskbarMode", 2)] },
        ]
    };

    vec![
        CustomizeSettingDef {
            key: "Preferences.TaskbarAlignment",
            category: CustomizeCategoryId::Preferences,
            section: "Taskbar",
            name: "Taskbar Alignment",
            description: "Align Windows 11 taskbar icons to the Center or Left.",
            recommendation: RecommendationState::None,
            condition: ConditionKind::Windows11Only,
            behavior: CustomizeBehavior::Dropdown(vec![
                SettingOptionDef { key: "Center".into(), label: "Center".into(), bindings: vec![RegistryItem::dword(adv, "TaskbarAl", 1)] },
                SettingOptionDef { key: "Left".into(), label: "Left".into(), bindings: vec![RegistryItem::dword(adv, "TaskbarAl", 0)] },
            ]),
        },
        CustomizeSettingDef {
            key: "Preferences.CombineTaskbarButtons",
            category: CustomizeCategoryId::Preferences,
            section: "Taskbar",
            name: "Combine Taskbar Buttons",
            description: "Control when taskbar buttons combine and hide labels.",
            recommendation: RecommendationState::None,
            condition: ConditionKind::Always,
            behavior: CustomizeBehavior::Dropdown(vec![
                SettingOptionDef { key: "Always".into(), label: "Always".into(), bindings: vec![RegistryItem::dword(adv, "TaskbarGlomLevel", 0), RegistryItem::dword(adv, "MMTaskbarGlomLevel", 0)] },
                SettingOptionDef { key: "WhenFull".into(), label: "When Full".into(), bindings: vec![RegistryItem::dword(adv, "TaskbarGlomLevel", 1), RegistryItem::dword(adv, "MMTaskbarGlomLevel", 1)] },
                SettingOptionDef { key: "Never".into(), label: "Never".into(), bindings: vec![RegistryItem::dword(adv, "TaskbarGlomLevel", 2), RegistryItem::dword(adv, "MMTaskbarGlomLevel", 2)] },
            ]),
        },
        toggle("Preferences.TaskbarWidgets", "Taskbar", "Taskbar Widgets", "Show or hide the Widgets button on the Windows 11 taskbar.", RecommendationState::Off, ConditionKind::Windows11Only, vec![
            single_dword(adv, "TaskbarDa", 1, 0, 1),
            RegistryToggleDef { path: r"HKLM\SOFTWARE\Policies\Microsoft\Dsh".into(), name: "AllowNewsAndInterests".into(), on_value: RegistryValue::DWord(1), off_value: RegistryValue::DWord(0), default_value: Some(RegistryValue::DWord(1)), is_optional: true },
        ]),
        toggle("Preferences.TaskbarTaskViewButton", "Taskbar", "Task View Button", "Show or hide the Task View button on the taskbar.", RecommendationState::None, ConditionKind::Always, vec![single_dword(adv, "ShowTaskViewButton", 1, 0, 1)]),
        toggle("Preferences.TaskbarEndTask", "Taskbar", "End Task in Taskbar Menu", "Add an 'End task' command directly to taskbar right-click menus.", RecommendationState::On, ConditionKind::Windows11Only, vec![single_dword(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings", "TaskbarEndTask", 1, 0, 0)]),
        toggle("Preferences.TaskbarAnimations", "Taskbar", "Taskbar Animations", "Enable or disable taskbar hover and minimize animations.", RecommendationState::None, ConditionKind::Always, vec![single_dword(adv, "TaskbarAnimations", 1, 0, 1)]),
        toggle("Preferences.ShowSecondsInSystemClock", "Taskbar", "Show Seconds in System Clock", "Display seconds in the taskbar notification area clock.", RecommendationState::None, ConditionKind::Always, vec![single_dword(adv, "ShowSecondsInSystemClock", 1, 0, 0)]),
        toggle("Preferences.BingSearch", "Taskbar", "Bing Web Search in Start", "Enable or disable Bing web search results in Start Menu.", RecommendationState::Off, ConditionKind::Always, vec![single_dword(r"HKCU\Software\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions", 0, 1, 0)]),
        CustomizeSettingDef {
            key: "Preferences.SearchBoxTaskbarMode",
            category: CustomizeCategoryId::Preferences,
            section: "Taskbar",
            name: "Search Box Mode",
            description: "Choose how the search bar appears on the taskbar.",
            recommendation: RecommendationState::None,
            condition: ConditionKind::Always,
            behavior: CustomizeBehavior::Dropdown(search_box_options),
        },
        toggle("Preferences.TaskbarLastActiveClick", "Taskbar", "Last Active Click", "Click a grouped taskbar icon to switch directly to the last active window.", RecommendationState::None, ConditionKind::Always, vec![single_dword(adv, "LastActiveClick", 1, 0, 0)]),
        toggle("Preferences.DarkMode", "Appearance", "Dark Mode", "Switch Windows apps and system chrome between Dark and Light mode.", RecommendationState::None, ConditionKind::Always, vec![single_dword(pers, "AppsUseLightTheme", 0, 1, 1), single_dword(pers, "SystemUsesLightTheme", 0, 1, 1)]),
        toggle("Preferences.TransparencyEffects", "Appearance", "Transparency Effects", "Enable or disable Mica/Acrylic transparency effects.", RecommendationState::None, ConditionKind::Always, vec![single_dword(pers, "EnableTransparency", 1, 0, 1)]),
        toggle("Preferences.ExplorerSyncNotifications", "Explorer", "Explorer Sync Provider Ads", "Show OneDrive and sync provider notifications inside File Explorer.", RecommendationState::Off, ConditionKind::Always, vec![single_dword(adv, "ShowSyncProviderNotifications", 1, 0, 1)]),
        toggle("Preferences.SystemSuggestions", "Explorer", "System Suggestions", "Show tips and app suggestions in the Start Menu and Settings.", RecommendationState::Off, ConditionKind::Always, vec![single_dword(r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", "SystemPaneSuggestionsEnabled", 1, 0, 1)]),
        toggle("Preferences.ToastNotifications", "Explorer", "Toast Notifications", "Enable or disable system and lock screen toast notifications.", RecommendationState::None, ConditionKind::Always, vec![
            single_dword(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PushNotifications", "ToastEnabled", 1, 0, 1),
            RegistryToggleDef { path: r"HKCU\Software\Microsoft\Windows\CurrentVersion\PushNotifications".into(), name: "LockScreenToastEnabled".into(), on_value: RegistryValue::DWord(1), off_value: RegistryValue::DWord(0), default_value: Some(RegistryValue::DWord(1)), is_optional: true },
        ]),
        toggle("Preferences.ExplorerCompactMode", "Explorer", "Explorer Compact Mode", "Reduce padding between items in File Explorer.", RecommendationState::None, ConditionKind::Windows11Only, vec![single_dword(adv, "UseCompactMode", 1, 0, 0)]),
        toggle("Preferences.SnapAssistFlyout", "Explorer", "Snap Assist Flyout", "Show the snap layout picker when hovering over a window's maximize button.", RecommendationState::None, ConditionKind::Windows11Only, vec![single_dword(adv, "EnableSnapAssistFlyout", 1, 0, 1)]),
        toggle("Preferences.ExplorerItemCheckboxes", "Explorer", "Item Checkboxes", "Show selection checkboxes next to items in File Explorer.", RecommendationState::None, ConditionKind::Always, vec![single_dword(adv, "AutoCheckSelect", 1, 0, 0)]),
        toggle("Preferences.ShowFileExtensions", "Explorer", "Show File Extensions", "Always display file extensions (e.g., .exe, .json) in File Explorer.", RecommendationState::On, ConditionKind::Always, vec![single_dword(adv, "HideFileExt", 0, 1, 1)]),
        toggle("Preferences.ShowHiddenFiles", "Explorer", "Show Hidden Files", "Display hidden files and folders in File Explorer.", RecommendationState::On, ConditionKind::Always, vec![single_dword(adv, "Hidden", 1, 2, 2)]),
        toggle("Preferences.ClipboardHistory", "Explorer", "Clipboard History (Win+V)", "Keep multiple clipboard items available via Win+V.", RecommendationState::On, ConditionKind::Always, vec![single_dword(r"HKCU\Software\Microsoft\Clipboard", "EnableClipboardHistory", 1, 0, 0)]),
        toggle("Preferences.WindowShake", "Explorer", "Title Bar Window Shake", "Minimize other windows when shaking the active window's title bar.", RecommendationState::None, ConditionKind::Always, vec![single_dword(adv, "DisallowShaking", 0, 1, 0)]),
        CustomizeSettingDef {
            key: "Preferences.LaunchToThisPc",
            category: CustomizeCategoryId::Preferences,
            section: "Explorer",
            name: "File Explorer Launch Target",
            description: "Open File Explorer to This PC or Home / Quick Access.",
            recommendation: RecommendationState::None,
            condition: ConditionKind::Always,
            behavior: CustomizeBehavior::Dropdown(vec![
                SettingOptionDef { key: "ThisPc".into(), label: "This PC".into(), bindings: vec![RegistryItem::dword(adv, "LaunchTo", 1)] },
                SettingOptionDef { key: "QuickAccess".into(), label: "Quick Access".into(), bindings: vec![RegistryItem::dword(adv, "LaunchTo", 2)] },
            ]),
        },
        CustomizeSettingDef {
            key: "Preferences.ClassicContextMenu",
            category: CustomizeCategoryId::Preferences,
            section: "Explorer",
            name: "Classic Right-Click Context Menu",
            description: "Restore the full Windows 10 right-click context menu on Windows 11.",
            recommendation: RecommendationState::On,
            condition: ConditionKind::Windows11Only,
            behavior: CustomizeBehavior::ClassicContextMenu,
        },
    ]
}
