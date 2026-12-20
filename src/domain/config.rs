use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppTheme {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppOptions {
    pub language: String,
    pub theme: AppTheme,
    pub legal_accepted: bool,
}

impl Default for AppOptions {
    fn default() -> Self {
        Self {
            language: "en-US".to_string(),
            theme: AppTheme::Dark,
            legal_accepted: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct OptimizeOptions {
    pub shell_timeout_ms: u64,
    pub show_completion_notification: bool,
    pub smooth_scrolling: bool,
}

impl Default for OptimizeOptions {
    fn default() -> Self {
        Self {
            shell_timeout_ms: 120_000,
            show_completion_notification: false,
            smooth_scrolling: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BloatwareOptions {
    pub remove_provisioned: bool,
}

impl Default for BloatwareOptions {
    fn default() -> Self {
        Self {
            remove_provisioned: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub app: AppOptions,
    pub optimize: OptimizeOptions,
    pub bloatware: BloatwareOptions,
}
