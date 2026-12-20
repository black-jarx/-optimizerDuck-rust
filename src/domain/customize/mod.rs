pub mod desktop;
pub mod gaming;
pub mod preferences;
pub mod system_features;

use crate::domain::models::{CustomizeCategoryId, CustomizeSettingDef, SystemInfo};

pub fn all_customize_settings(info: &SystemInfo) -> Vec<CustomizeSettingDef> {
    let mut list = Vec::with_capacity(48);
    list.extend(system_features::items());
    list.extend(desktop::items());
    list.extend(preferences::items(info));
    list.extend(gaming::items());
    list
}

pub fn settings_for_category(
    category: CustomizeCategoryId,
    info: &SystemInfo,
) -> Vec<CustomizeSettingDef> {
    match category {
        CustomizeCategoryId::SystemFeatures => system_features::items(),
        CustomizeCategoryId::Desktop => desktop::items(),
        CustomizeCategoryId::Preferences => preferences::items(info),
        CustomizeCategoryId::Gaming => gaming::items(),
    }
}
