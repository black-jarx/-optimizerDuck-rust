use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OptimizationRisk {
    Safe,
    Moderate,
    Risky,
}

impl OptimizationRisk {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Safe => "Safe",
            Self::Moderate => "Moderate",
            Self::Risky => "Risky",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OptimizationTag {
    Security,
    Privacy,
    System,
    Performance,
    Latency,
    Disk,
    Ram,
    Display,
    Nvidia,
    Amd,
    Intel,
    Power,
    Network,
    NetworkRequired,
    Audio,
    Visual,
    Windows10Only,
    Windows11Only,
}

impl OptimizationTag {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Security => "Security",
            Self::Privacy => "Privacy",
            Self::System => "System",
            Self::Performance => "Performance",
            Self::Latency => "Latency",
            Self::Disk => "Disk",
            Self::Ram => "RAM",
            Self::Display => "Display",
            Self::Nvidia => "NVIDIA",
            Self::Amd => "AMD",
            Self::Intel => "Intel",
            Self::Power => "Power",
            Self::Network => "Network",
            Self::NetworkRequired => "Network Required",
            Self::Audio => "Audio",
            Self::Visual => "Visual",
            Self::Windows10Only => "Windows 10",
            Self::Windows11Only => "Windows 11",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OptimizationCategoryId {
    Performance,
    SecurityAndPrivacy,
    Gpu,
    Power,
    BloatwareAndServices,
    UserExperience,
    Ai,
}

impl OptimizationCategoryId {
    pub const ALL: &'static [Self] = &[
        Self::Performance,
        Self::SecurityAndPrivacy,
        Self::Gpu,
        Self::Power,
        Self::BloatwareAndServices,
        Self::UserExperience,
        Self::Ai,
    ];

    pub fn key(&self) -> &'static str {
        match self {
            Self::Performance => "Performance",
            Self::SecurityAndPrivacy => "SecurityAndPrivacy",
            Self::Gpu => "Gpu",
            Self::Power => "PowerManagement",
            Self::BloatwareAndServices => "BloatwareAndServices",
            Self::UserExperience => "UserExperience",
            Self::Ai => "AI",
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            Self::Performance => "Performance",
            Self::SecurityAndPrivacy => "Security & Privacy",
            Self::Gpu => "GPU",
            Self::Power => "Power Management",
            Self::BloatwareAndServices => "Bloatware & Services",
            Self::UserExperience => "User Experience",
            Self::Ai => "AI",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Self::Performance => "Reduce background overhead, optimize scheduling, and lower latency.",
            Self::SecurityAndPrivacy => "Disable telemetry, tracking, ads, and unnecessary diagnostic logging.",
            Self::Gpu => "Vendor-specific display class registry optimizations for AMD, NVIDIA, and Intel GPUs.",
            Self::Power => "Control hibernation, Fast Startup, USB power saving, and the optimizerDuck power plan.",
            Self::BloatwareAndServices => "Disable legacy/optional Windows services and prevent silent app installs.",
            Self::UserExperience => "Streamline Explorer, Start Menu, Search, animations, and Windows Update pause limits.",
            Self::Ai => "Disable Recall, Click to Do, Copilot, Edge AI, Paint AI, and Notepad AI features.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OptimizationPresence {
    #[default]
    NotApplied,
    Applied,
    AlreadyOptimal,
    Drifted,
    Unverified,
}

impl OptimizationPresence {
    pub fn label(&self) -> &'static str {
        match self {
            Self::NotApplied => "Not Applied",
            Self::Applied => "Applied",
            Self::AlreadyOptimal => "Already Optimal",
            Self::Drifted => "Drifted",
            Self::Unverified => "Unverified",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RestartRequirement {
    #[default]
    None,
    Explorer,
    SignOut,
    Reboot,
}

impl RestartRequirement {
    pub fn label(&self) -> &'static str {
        match self {
            Self::None => "",
            Self::Explorer => "Requires Explorer restart",
            Self::SignOut => "Requires sign-out",
            Self::Reboot => "Requires reboot",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegistryValue {
    DWord(u32),
    QWord(u64),
    String(String),
    ExpandString(String),
    MultiString(Vec<String>),
    Binary(Vec<u8>),
}

impl RegistryValue {
    pub fn display(&self) -> String {
        match self {
            Self::DWord(v) => format!("{v} (0x{v:X})"),
            Self::QWord(v) => format!("{v} (0x{v:X})"),
            Self::String(s) => format!("\"{s}\""),
            Self::ExpandString(s) => format!("expand:\"{s}\""),
            Self::MultiString(v) => format!("[{}]", v.join(", ")),
            Self::Binary(b) => format!("{} bytes", b.len()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistryItem {
    pub path: String,
    pub name: String,
    pub value: Option<RegistryValue>,
}

impl RegistryItem {
    pub fn dword(path: impl Into<String>, name: impl Into<String>, val: u32) -> Self {
        Self {
            path: path.into(),
            name: name.into(),
            value: Some(RegistryValue::DWord(val)),
        }
    }

    pub fn sz(path: impl Into<String>, name: impl Into<String>, val: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            name: name.into(),
            value: Some(RegistryValue::String(val.into())),
        }
    }

    pub fn delete_val(path: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            name: name.into(),
            value: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServiceStartupType {
    Boot,
    System,
    Automatic,
    AutomaticDelayedStart,
    Manual,
    Disabled,
}

impl ServiceStartupType {
    pub fn sc_value(&self) -> &'static str {
        match self {
            Self::Boot => "boot",
            Self::System => "system",
            Self::Automatic => "auto",
            Self::AutomaticDelayedStart => "delayed-auto",
            Self::Manual => "demand",
            Self::Disabled => "disabled",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Boot => "Boot",
            Self::System => "System",
            Self::Automatic => "Automatic",
            Self::AutomaticDelayedStart => "Automatic (Delayed)",
            Self::Manual => "Manual",
            Self::Disabled => "Disabled",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceItem {
    pub name: String,
    pub startup_type: ServiceStartupType,
}

impl ServiceItem {
    pub fn disable(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            startup_type: ServiceStartupType::Disabled,
        }
    }

    pub fn manual(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            startup_type: ServiceStartupType::Manual,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GpuVendor {
    Unknown,
    Nvidia,
    Amd,
    Intel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuInfo {
    pub name: String,
    pub vendor: GpuVendor,
    pub pnp_device_id: String,
    pub driver_version: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceKind {
    Unknown,
    Desktop,
    Laptop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VbsState {
    Unknown,
    Enabled,
    Disabled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub os_name: String,
    pub os_version: String,
    pub os_build: u32,
    pub os_arch: String,
    pub cpu_name: String,
    pub cpu_brand: String,
    pub cpu_cores: u32,
    pub total_ram_kb: u64,
    pub gpus: Vec<GpuInfo>,
    pub device_kind: DeviceKind,
    pub physical_nic_paths: Vec<String>,
    pub memory_integrity: VbsState,
    pub recall_installed: bool,
    pub ws_ai_fabric_exists: bool,
    pub hostname: String,
    pub username: String,
}

impl Default for SystemInfo {
    fn default() -> Self {
        Self {
            os_name: "Windows".to_string(),
            os_version: "10.0".to_string(),
            os_build: 22631,
            os_arch: "x86_64".to_string(),
            cpu_name: "Unknown CPU".to_string(),
            cpu_brand: "Unknown".to_string(),
            cpu_cores: 1,
            total_ram_kb: 0,
            gpus: Vec::new(),
            device_kind: DeviceKind::Desktop,
            physical_nic_paths: Vec::new(),
            memory_integrity: VbsState::Unknown,
            recall_installed: false,
            ws_ai_fabric_exists: false,
            hostname: "PC".to_string(),
            username: "User".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RevertStep {
    Registry {
        path: String,
        name: String,
        previous: Option<RegistryValue>,
        existed: bool,
    },
    Service {
        name: String,
        previous_startup: ServiceStartupType,
    },
    ScheduledTask {
        path: String,
        was_enabled: bool,
    },
    PowerPlan {
        previous_guid: String,
        installed_guid: String,
    },
    Hibernation {
        was_present: bool,
    },
    UsbPower {
        instance_name: String,
        was_enabled: bool,
    },
    Shell {
        command: String,
        revert_command: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevertData {
    pub id: String,
    pub optimization_key: String,
    pub applied_at: DateTime<Utc>,
    pub options: HashMap<String, String>,
    pub steps: Vec<RevertStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeEntry {
    pub target: String,
    pub description: String,
    pub succeeded: bool,
    pub skipped: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeRecord {
    pub id: String,
    pub optimization_key: String,
    pub timestamp: DateTime<Utc>,
    pub action: String,
    pub succeeded: bool,
    pub summary: String,
    pub entries: Vec<ChangeEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyResult {
    pub succeeded: bool,
    pub message: String,
    pub entries: Vec<ChangeEntry>,
}

#[derive(Debug, Clone)]
pub struct OptimizationOption {
    pub key: String,
    pub label: String,
    pub description: String,
    pub default_value: String,
    pub choices: Vec<(String, String)>, // (value, display_label)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptimizationKind {
    Declarative,
    GpuRegistry { vendor: GpuVendor },
    ConsolidateServiceHosts,
    DisableNicPowerSaving,
    DisableOptionalFeatureServices,
    DisableHibernateAndFastStartup,
    DisableUsbPowerSaving,
    InstallOptimizerDuckPowerPlan,
}

#[derive(Debug, Clone)]
pub struct OptimizationDef {
    pub id: &'static str,
    pub key: &'static str,
    pub category: OptimizationCategoryId,
    pub name: &'static str,
    pub description: &'static str,
    pub risk: OptimizationRisk,
    pub tags: &'static [OptimizationTag],
    pub condition: ConditionKind,
    pub restart: RestartRequirement,
    pub sets_group_policy: bool,
    pub confirm_before_apply: bool,
    pub kind: OptimizationKind,
    pub registry_items: Vec<RegistryItem>,
    pub delete_registry_values: Vec<RegistryItem>,
    pub services: Vec<ServiceItem>,
    pub scheduled_tasks: Vec<String>,
    pub sources: &'static [(&'static str, &'static str)],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConditionKind {
    Always,
    Windows10Only,
    Windows11Only,
    Windows11_22H2OrGreater,
    Windows11_24H2OrGreater,
    LaptopWindows10_2004OrGreater,
    TwelveGbMaxRam,
    MemoryIntegritySupported,
    PhysicalNic,
    AmdGpu,
    NvidiaGpu,
    IntelGpu,
    RecallInstalled,
    WsAiFabricServiceExists,
}

#[derive(Debug, Clone, Default)]
pub struct OptimizationRuntimeState {
    pub presence: OptimizationPresence,
    pub applied_at: Option<DateTime<Utc>>,
    pub has_revert_data: bool,
    pub applied_summary: String,
    pub last_options: HashMap<String, String>,
    pub condition_met: bool,
    pub condition_reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CustomizeCategoryId {
    SystemFeatures,
    Desktop,
    Preferences,
    Gaming,
}

impl CustomizeCategoryId {
    pub const ALL: &'static [Self] = &[
        Self::SystemFeatures,
        Self::Desktop,
        Self::Preferences,
        Self::Gaming,
    ];

    pub fn title(&self) -> &'static str {
        match self {
            Self::SystemFeatures => "System Features",
            Self::Desktop => "Desktop",
            Self::Preferences => "Preferences",
            Self::Gaming => "Gaming",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Self::SystemFeatures => "Boot, developer, network, input, and power system switches.",
            Self::Desktop => "Desktop icon visibility and shortcut overlay arrow behavior.",
            Self::Preferences => "Taskbar layout, appearance, File Explorer, and search preferences.",
            Self::Gaming => "Game Mode, Game Bar, DVR, mouse acceleration, HAGS, MPO, and DLSS.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecommendationState {
    None,
    On,
    Off,
    Depends,
}

#[derive(Debug, Clone)]
pub struct RegistryToggleDef {
    pub path: String,
    pub name: String,
    pub on_value: RegistryValue,
    pub off_value: RegistryValue,
    pub default_value: Option<RegistryValue>,
    pub is_optional: bool,
}

#[derive(Debug, Clone)]
pub struct SettingOptionDef {
    pub key: String,
    pub label: String,
    pub bindings: Vec<RegistryItem>,
}

#[derive(Debug, Clone)]
pub enum CustomizeBehavior {
    Toggle(Vec<RegistryToggleDef>),
    Dropdown(Vec<SettingOptionDef>),
    ShortcutArrow,
    MouseAcceleration,
    NumLockOnBoot,
    ClassicContextMenu,
}

#[derive(Debug, Clone)]
pub struct CustomizeSettingDef {
    pub key: &'static str,
    pub category: CustomizeCategoryId,
    pub section: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub recommendation: RecommendationState,
    pub condition: ConditionKind,
    pub behavior: CustomizeBehavior,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BloatwareClassification {
    Safe,
    Caution,
    Unusual,
}

#[derive(Debug, Clone)]
pub struct BloatwarePackage {
    pub name: String,
    pub package_full_name: String,
    pub publisher: String,
    pub version: String,
    pub classification: BloatwareClassification,
    pub selected: bool,
}

#[derive(Debug, Clone)]
pub struct StartupEntry {
    pub name: String,
    pub command: String,
    pub location: String,
    pub source_type: String,
    pub enabled: bool,
    pub registry_path: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CleanupEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub path: String,
    pub size_bytes: u64,
    pub selected: bool,
    pub is_recycle_bin: bool,
}

#[derive(Debug, Clone)]
pub struct ScheduledTaskEntry {
    pub name: String,
    pub path: String,
    pub state: String,
    pub enabled: bool,
    pub description: String,
    pub triggers: Vec<String>,
}
