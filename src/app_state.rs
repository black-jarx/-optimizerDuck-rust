use crate::domain::conditions::evaluate_condition;
use crate::domain::config::AppSettings;
use crate::domain::customize::all_customize_settings;
use crate::domain::models::*;
use crate::domain::optimizations::all_optimizations;
use crate::services::config_manager::{load_settings, save_settings};
use crate::services::customize_runner::{read_dropdown_state, read_toggle_state};
use crate::services::history_store::load_all_records;
use crate::services::i18n::I18n;
use crate::services::optimization_runner::probe_optimization_state;
use crate::services::revert_manager::load_all_reverts;
use crate::services::system_info::collect_system_info;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Dashboard,
    Optimize,
    OptimizeCategory(OptimizationCategoryId),
    Customize,
    CustomizeCategory(CustomizeCategoryId),
    Bloatware,
    StartupManager,
    DiskCleanup,
    ScheduledTasks,
    Settings,
}

pub struct AppState {
    pub route: Route,
    pub settings: AppSettings,
    pub i18n: I18n,
    pub sysinfo: SystemInfo,

    pub optimizations: Vec<OptimizationDef>,
    pub opt_states: HashMap<String, OptimizationRuntimeState>,
    pub opt_search: String,
    pub opt_risk_filter: Option<OptimizationRisk>,
    pub opt_selected_detail: Option<String>,
    pub opt_optional_features: HashMap<String, bool>,
    pub hibernate_mode: String,

    pub customize_settings: Vec<CustomizeSettingDef>,
    pub customize_toggles: HashMap<String, bool>,
    pub customize_dropdowns: HashMap<String, String>,

    pub reverts: HashMap<String, RevertData>,
    pub history: Vec<ChangeRecord>,

    pub bloatware_items: Vec<BloatwarePackage>,
    pub bloatware_scanned: bool,
    pub bloatware_search: String,

    pub startup_items: Vec<StartupEntry>,
    pub startup_scanned: bool,

    pub cleanup_items: Vec<CleanupEntry>,
    pub cleanup_scanned: bool,

    pub scheduled_tasks: Vec<ScheduledTaskEntry>,
    pub tasks_scanned: bool,
    pub tasks_filter_disabled_only: bool,

    pub status_banner: Option<(String, bool)>, // (message, is_error)
}

impl AppState {
    pub fn new() -> Self {
        let settings = load_settings();
        let i18n = I18n::new(&settings.app.language);
        let sysinfo = collect_system_info();
        let optimizations = all_optimizations(&sysinfo);
        let customize_settings = all_customize_settings(&sysinfo);
        let reverts = load_all_reverts();
        let history = load_all_records();

        let hibernate_mode = if sysinfo.device_kind == DeviceKind::Laptop {
            "FastStartupOnly".to_string()
        } else {
            "DisableAll".to_string()
        };

        let mut state = Self {
            route: Route::Dashboard,
            settings,
            i18n,
            sysinfo,
            optimizations,
            opt_states: HashMap::new(),
            opt_search: String::new(),
            opt_risk_filter: None,
            opt_selected_detail: None,
            opt_optional_features: HashMap::new(),
            hibernate_mode,
            customize_settings,
            customize_toggles: HashMap::new(),
            customize_dropdowns: HashMap::new(),
            reverts,
            history,
            bloatware_items: Vec::new(),
            bloatware_scanned: false,
            bloatware_search: String::new(),
            startup_items: Vec::new(),
            startup_scanned: false,
            cleanup_items: Vec::new(),
            cleanup_scanned: false,
            scheduled_tasks: Vec::new(),
            tasks_scanned: false,
            tasks_filter_disabled_only: false,
            status_banner: None,
        };
        state.refresh_optimization_states();
        state.refresh_customize_states();
        state
    }

    pub fn refresh_optimization_states(&mut self) {
        self.reverts = load_all_reverts();
        self.history = load_all_records();
        self.opt_states.clear();
        for opt in &self.optimizations {
            let cond = evaluate_condition(opt.condition, &self.sysinfo);
            let rev = self.reverts.get(opt.key);
            let presence = probe_optimization_state(opt, &self.sysinfo, rev);
            let applied_at = rev.map(|r| r.applied_at);
            let applied_summary = self
                .history
                .iter()
                .find(|h| h.optimization_key == opt.key)
                .map(|h| h.summary.clone())
                .unwrap_or_default();

            self.opt_states.insert(
                opt.key.to_string(),
                OptimizationRuntimeState {
                    presence,
                    applied_at,
                    has_revert_data: rev.is_some(),
                    applied_summary,
                    last_options: rev.map(|r| r.options.clone()).unwrap_or_default(),
                    condition_met: cond.met,
                    condition_reason: cond.reason,
                },
            );
        }
    }

    pub fn refresh_customize_states(&mut self) {
        self.customize_toggles.clear();
        self.customize_dropdowns.clear();
        for def in &self.customize_settings {
            if matches!(def.behavior, CustomizeBehavior::Dropdown(_)) {
                self.customize_dropdowns
                    .insert(def.key.to_string(), read_dropdown_state(def));
            } else {
                self.customize_toggles
                    .insert(def.key.to_string(), read_toggle_state(def));
            }
        }
    }

    pub fn set_banner(&mut self, msg: impl Into<String>, is_error: bool) {
        self.status_banner = Some((msg.into(), is_error));
    }

    pub fn persist_settings(&self) {
        let _ = save_settings(&self.settings);
    }

    pub fn applied_count(&self) -> usize {
        self.opt_states
            .values()
            .filter(|s| {
                matches!(
                    s.presence,
                    OptimizationPresence::Applied | OptimizationPresence::Unverified
                )
            })
            .count()
    }

    pub fn optimal_count(&self) -> usize {
        self.opt_states
            .values()
            .filter(|s| s.presence == OptimizationPresence::AlreadyOptimal)
            .count()
    }
}
