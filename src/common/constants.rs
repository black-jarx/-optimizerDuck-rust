use std::path::PathBuf;

pub const APP_NAME: &str = "optimizerDuck";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub const DISCORD_INVITE_URL: &str = "https://discord.gg/tDUBDCYw9Q";
pub const WEBSITE_URL: &str = "https://optimizerduck.app/";
pub const GITHUB_REPO_URL: &str = "https://github.com/itsfatduck/optimizerDuck";
pub const COMMUNITY_URL: &str = "https://optimizerduck.app/docs/community";
pub const CONTRIBUTE_URL: &str = "https://optimizerduck.app/docs/contribute/overview";
pub const ACKNOWLEDGEMENTS_URL: &str =
    "https://github.com/itsfatduck/optimizerDuck/blob/master/THIRD-PARTY-NOTICES.md";

pub const RESTORE_POINT_NAME: &str = "optimizerDuck Restore Point";
pub const POWER_PLAN_GUID: &str = "8ae61178-2c55-43f2-afb2-f83725823657";
pub const DISPLAY_CLASS_GUID: &str = "{4d36e968-e325-11ce-bfc1-08002be10318}";

pub const EMBEDDED_POWER_PLAN: &[u8] = include_bytes!("../../assets/optimizerDuck.pow");
pub const EMBEDDED_BLANK_ICO: &[u8] = include_bytes!("../../assets/blank.ico");

#[derive(Debug, Clone, Copy)]
pub struct LanguageOption {
    pub code: &'static str,
    pub display_name: &'static str,
}

pub const SUPPORTED_LANGUAGES: &[LanguageOption] = &[
    LanguageOption { code: "en-US", display_name: "English" },
    LanguageOption { code: "de-DE", display_name: "Deutsch" },
    LanguageOption { code: "fr-FR", display_name: "Français" },
    LanguageOption { code: "vi-VN", display_name: "Tiếng Việt" },
    LanguageOption { code: "zh-TW", display_name: "正體中文" },
    LanguageOption { code: "zh-CN", display_name: "简体中文" },
    LanguageOption { code: "ru-RU", display_name: "Русский" },
    LanguageOption { code: "ko-KR", display_name: "한국어" },
    LanguageOption { code: "ja-JP", display_name: "日本語" },
    LanguageOption { code: "pl-PL", display_name: "Polski" },
    LanguageOption { code: "es-ES", display_name: "Español" },
    LanguageOption { code: "pt-BR", display_name: "Português (BR)" },
    LanguageOption { code: "tr-TR", display_name: "Türkçe" },
    LanguageOption { code: "he-IL", display_name: "עברית" },
    LanguageOption { code: "ar-SA", display_name: "العربية" },
    LanguageOption { code: "it-IT", display_name: "Italiano" },
    LanguageOption { code: "id-ID", display_name: "Bahasa Indonesia" },
    LanguageOption { code: "fa-IR", display_name: "فارسی" },
    LanguageOption { code: "hu-HU", display_name: "Magyar" },
    LanguageOption { code: "uk-UA", display_name: "Українська" },
];

pub fn root_directory() -> PathBuf {
    if let Some(proj) = directories::BaseDirs::new() {
        proj.data_local_dir().join(APP_NAME)
    } else {
        std::env::temp_dir().join(APP_NAME)
    }
}

pub fn resources_directory() -> PathBuf {
    root_directory().join("Resources")
}

pub fn assets_directory() -> PathBuf {
    resources_directory().join("Assets")
}

pub fn revert_directory() -> PathBuf {
    root_directory().join("Revert")
}

pub fn history_directory() -> PathBuf {
    root_directory().join("History")
}

pub fn config_path() -> PathBuf {
    root_directory().join("settings.json")
}

/// AppX package names marked safe to remove by the bloatware scanner (exact parity with Shared.SafeApps).
pub const SAFE_APPS: &[&str] = &[
    // Bing / MSN / News
    "Microsoft.BingWeather",
    "Microsoft.BingNews",
    "Microsoft.News",
    "MicrosoftStart",
    "Microsoft.BingFinance",
    "Microsoft.BingSports",
    "Microsoft.BingFoodAndDrink",
    "Microsoft.BingHealthAndFitness",
    "Microsoft.BingTravel",
    "Microsoft.BingTranslator",
    // Help, Tips & Feedback
    "Microsoft.GetStarted",
    "Microsoft.WindowsTips",
    "Microsoft.WindowsFeedbackHub",
    // Communications
    "Microsoft.Messaging",
    "Microsoft.OneConnect",
    "Microsoft.People",
    "Microsoft.SkypeApp",
    "MicrosoftTeams",
    "MSTeams",
    // Office
    "Microsoft.OneNote",
    "Microsoft.Todos",
    "Microsoft.MicrosoftOfficeHub",
    "Microsoft.Office.OneNote",
    "Microsoft.Office.Sway",
    "Microsoft.MicrosoftJournal",
    "Microsoft.MicrosoftPowerBIForWindows",
    // Social & Wallet
    "Microsoft.Wallet",
    "Microsoft.MSWallet",
    // Mixed Reality & 3D
    "Microsoft.Microsoft3DViewer",
    "Microsoft.MixedReality.Portal",
    "Microsoft.Print3D",
    "Microsoft.3DBuilder",
    "Microsoft.Paint3D",
    // Multimedia & Entertainment
    "Microsoft.ZuneVideo",
    "Microsoft.WindowsSoundRecorder",
    "Microsoft.StickyNotes",
    "Microsoft.MicrosoftStickyNotes",
    "Microsoft.MicrosoftSolitaireCollection",
    "Microsoft.WindowsAlarms",
    "Microsoft.549981C3F5F10",
    // Legacy & Redundant Utilities
    "Microsoft.Windows.DevHome",
    "Microsoft.WindowsMaps",
    "Microsoft.XboxApp",
    "Microsoft.Windows.AIHub",
    "Microsoft.MinecraftUWP",
    "Microsoft.NetworkSpeedTest",
    "Drawboard.DrawboardPDF",
    // Third-party OEM
    "SpotifyAB.SpotifyMusic",
    "Clipchamp.Clipchamp",
    "Disney.37853FC22B2CE",
    "Amazon.com.Amazon",
    "4DF9E0F8.Netflix",
    "BytedancePte.Ltd.TikTok",
    "king.com.CandyCrushSaga",
    "king.com.CandyCrushSodaSaga",
    "king.com.BubbleWitch3Saga",
    "AmazonVideo.PrimeVideo",
    "Facebook.Instagram",
    "FACEBOOK.FACEBOOK",
    "7EE7776C.LinkedInforWindows",
    "Flipboard",
    "iHeartRadio",
    "PandoraMediaInc",
    "TuneInRadio",
    "Duolingo-LearnLanguagesforFree",
    "PicsArt-PhotoStudio",
    "WinZipUniversal",
    "AdobeSystemsIncorporated.AdobePhotoshopExpress",
    "OneCalendar",
    "NYTCrossword",
    "MarchofEmpires",
    "flaregamesGmbH.RoyalRevolt",
    "Asphalt8Airborne",
    "FarmVille2CountryEscape",
    "HiddenCity",
    "CaesarsSlotsFreeCasino",
    "COOKINGFEVER",
    "DisneyMagicKingdoms",
    "PhototasticCollage",
    "AutodeskSketchBook",
    "PolarrPhotoEditorAcademicEdition",
    "Sidia.LiveWallpaper",
    "HULULLC.HULUPLUS",
    "SlingTV",
    "DolbyLaboratories.DolbyAccess",
];

/// AppX package names marked caution by the bloatware scanner (exact parity with Shared.CautionApps).
pub const CAUTION_APPS: &[&str] = &[
    // Core Utilities
    "Microsoft.WindowsCalculator",
    "Microsoft.WindowsPhotos",
    "Microsoft.MSPaint",
    "Microsoft.Paint",
    "Microsoft.WindowsNotepad",
    "Microsoft.WindowsCamera",
    "Microsoft.ScreenSketch",
    // Default browser
    "Microsoft.MicrosoftEdge",
    "Microsoft.MicrosoftEdge.Stable",
    // System Tools
    "Microsoft.WindowsStore",
    "Microsoft.StorePurchaseApp",
    "Microsoft.DesktopAppInstaller",
    "Microsoft.WindowsTerminal",
    "Microsoft.WindowsTerminalPreview",
    "Microsoft.RemoteDesktop",
    "Microsoft.PowerAutomateDesktop",
    // Communication & Collaboration
    "Microsoft.WindowsCommunicationsApps",
    "Microsoft.OutlookForWindows",
    "Microsoft.YourPhone",
    "MicrosoftWindows.CrossDevice",
    // Widgets & Search integration
    "Microsoft.StartExperiencesApp",
    "MicrosoftWindows.Client.WebExperience",
    "Microsoft.WidgetsPlatformRuntime",
    "Microsoft.BingSearch",
    // Default media handler
    "Microsoft.ZuneMusic",
    // Security, Family & Support
    "MicrosoftCorporationII.MicrosoftFamily",
    "MicrosoftCorporationII.MicrosoftSupportDiagnosticTool",
    "MicrosoftCorporationII.QuickAssist",
    "Microsoft.GetHelp",
    // Cloud & Productivity
    "Microsoft.OneDrive",
    "Microsoft.Whiteboard",
    "Microsoft.M365Companions",
    // Media Extensions
    "Microsoft.HEIFImageExtension",
    "Microsoft.WebMediaExtensions",
    "Microsoft.WebpImageExtension",
    "Microsoft.RawImageExtension",
    "Microsoft.VP9VideoExtensions",
    "Microsoft.AV1VideoExtension",
    "Microsoft.HEVCVideoExtension",
    "Microsoft.MPEG2VideoExtension",
    // Xbox / Gaming Services
    "Microsoft.XboxIdentityProvider",
    "Microsoft.XboxSpeechToTextOverlay",
    "Microsoft.XboxGameOverlay",
    "Microsoft.XboxGamingOverlay",
    "Microsoft.Xbox.TCUI",
    "Microsoft.GamingApp",
    // OEM Software
    "AD2F1837.HPAIExperienceCenter",
    "AD2F1837.HPConnectedMusic",
    "AD2F1837.HPConnectedPhotopoweredbySnapfish",
    "AD2F1837.HPDesktopSupportUtilities",
    "AD2F1837.HPEasyClean",
    "AD2F1837.HPFileViewer",
    "AD2F1837.HPJumpStarts",
    "AD2F1837.HPPCHardwareDiagnosticsWindows",
    "AD2F1837.HPPowerManager",
    "AD2F1837.HPPrinterControl",
    "AD2F1837.HPPrivacySettings",
    "AD2F1837.HPQuickDrop",
    "AD2F1837.HPQuickTouch",
    "AD2F1837.HPRegistration",
    "AD2F1837.HPSupportAssistant",
    "AD2F1837.HPSureShieldAI",
    "AD2F1837.HPSystemInformation",
    "AD2F1837.HPWelcome",
    "AD2F1837.HPWorkWell",
    "AD2F1837.myHP",
    "DellInc.DellSupportAssistforPCs",
    "DellInc.DellDigitalDelivery",
    "DellInc.DellMobileConnect",
    "E046963F.LenovoCompanion",
    "LenovoCompanyLimited.LenovoVantageService",
    "LGElectronics.LGMonitorApp",
    "EclipseManager",
    "ACGMediaPlayer",
    "ActiproSoftwareLLC",
    "CyberLinkMediaSuiteEssentials",
];

pub fn is_safe_app(package_name: &str) -> bool {
    SAFE_APPS.iter().any(|s| s.eq_ignore_ascii_case(package_name))
}

pub fn is_caution_app(package_name: &str) -> bool {
    CAUTION_APPS.iter().any(|s| s.eq_ignore_ascii_case(package_name))
}
