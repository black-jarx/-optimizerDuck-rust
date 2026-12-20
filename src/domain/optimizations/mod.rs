pub mod ai;
pub mod bloatware_and_services;
pub mod gpu;
pub mod performance;
pub mod power_management;
pub mod security_and_privacy;
pub mod user_experience;

use crate::domain::models::{OptimizationCategoryId, OptimizationDef, SystemInfo};

pub fn all_optimizations(info: &SystemInfo) -> Vec<OptimizationDef> {
    let mut list = Vec::with_capacity(64);
    list.extend(performance::items(info));
    list.extend(security_and_privacy::items(info));
    list.extend(gpu::items());
    list.extend(power_management::items());
    list.extend(bloatware_and_services::items());
    list.extend(user_experience::items(info));
    list.extend(ai::items());
    list
}

pub fn optimizations_for_category(
    category: OptimizationCategoryId,
    info: &SystemInfo,
) -> Vec<OptimizationDef> {
    match category {
        OptimizationCategoryId::Performance => performance::items(info),
        OptimizationCategoryId::SecurityAndPrivacy => security_and_privacy::items(info),
        OptimizationCategoryId::Gpu => gpu::items(),
        OptimizationCategoryId::Power => power_management::items(),
        OptimizationCategoryId::BloatwareAndServices => bloatware_and_services::items(),
        OptimizationCategoryId::UserExperience => user_experience::items(info),
        OptimizationCategoryId::Ai => ai::items(),
    }
}
