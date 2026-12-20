use crate::domain::models::{ConditionKind, DeviceKind, GpuVendor, SystemInfo, VbsState};

#[derive(Debug, Clone)]
pub struct ConditionResult {
    pub met: bool,
    pub reason: String,
}

impl ConditionResult {
    pub fn ok() -> Self {
        Self {
            met: true,
            reason: String::new(),
        }
    }

    pub fn fail(reason: impl Into<String>) -> Self {
        Self {
            met: false,
            reason: reason.into(),
        }
    }
}

pub fn evaluate_condition(kind: ConditionKind, info: &SystemInfo) -> ConditionResult {
    match kind {
        ConditionKind::Always => ConditionResult::ok(),
        ConditionKind::Windows10Only => {
            if info.os_build < 22_000 {
                ConditionResult::ok()
            } else {
                ConditionResult::fail("Requires Windows 10")
            }
        }
        ConditionKind::Windows11Only => {
            if info.os_build >= 22_000 {
                ConditionResult::ok()
            } else {
                ConditionResult::fail("Requires Windows 11")
            }
        }
        ConditionKind::Windows11_22H2OrGreater => {
            if info.os_build >= 22_621 {
                ConditionResult::ok()
            } else {
                ConditionResult::fail("Requires Windows 11 22H2 (build 22621) or later")
            }
        }
        ConditionKind::Windows11_24H2OrGreater => {
            if info.os_build >= 26_100 {
                ConditionResult::ok()
            } else {
                ConditionResult::fail("Requires Windows 11 24H2 (build 26100) or later")
            }
        }
        ConditionKind::LaptopWindows10_2004OrGreater => {
            if info.device_kind == DeviceKind::Laptop && info.os_build >= 19_041 {
                ConditionResult::ok()
            } else if info.device_kind != DeviceKind::Laptop {
                ConditionResult::fail("Requires a laptop/battery-powered device")
            } else {
                ConditionResult::fail("Requires Windows 10 2004 (build 19041) or later")
            }
        }
        ConditionKind::TwelveGbMaxRam => {
            // 12 GB = 12 * 1024 * 1024 KB = 12_582_912 KB
            if info.total_ram_kb == 0 || info.total_ram_kb <= 12_582_912 {
                ConditionResult::ok()
            } else {
                ConditionResult::fail("Recommended only for systems with 12 GB RAM or less")
            }
        }
        ConditionKind::MemoryIntegritySupported => {
            if info.memory_integrity != VbsState::Unknown || info.os_build >= 17_134 {
                ConditionResult::ok()
            } else {
                ConditionResult::fail("Memory Integrity (HVCI) not supported on this OS")
            }
        }
        ConditionKind::PhysicalNic => {
            if !info.physical_nic_paths.is_empty() {
                ConditionResult::ok()
            } else {
                ConditionResult::fail("No physical network adapters detected")
            }
        }
        ConditionKind::AmdGpu => {
            if info.gpus.iter().any(|g| g.vendor == GpuVendor::Amd) {
                ConditionResult::ok()
            } else {
                ConditionResult::fail("No AMD GPU detected")
            }
        }
        ConditionKind::NvidiaGpu => {
            if info.gpus.iter().any(|g| g.vendor == GpuVendor::Nvidia) {
                ConditionResult::ok()
            } else {
                ConditionResult::fail("No NVIDIA GPU detected")
            }
        }
        ConditionKind::IntelGpu => {
            if info.gpus.iter().any(|g| g.vendor == GpuVendor::Intel) {
                ConditionResult::ok()
            } else {
                ConditionResult::fail("No Intel GPU detected")
            }
        }
        ConditionKind::RecallInstalled => {
            if info.os_build >= 26_100 && info.recall_installed {
                ConditionResult::ok()
            } else {
                ConditionResult::fail("Windows Recall is not installed on this device")
            }
        }
        ConditionKind::WsAiFabricServiceExists => {
            if info.ws_ai_fabric_exists {
                ConditionResult::ok()
            } else {
                ConditionResult::fail("WSAIFabricSvc service not found on this device")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_windows_version_conditions() {
        let mut info = SystemInfo::default();
        info.os_build = 19045;
        assert!(evaluate_condition(ConditionKind::Windows10Only, &info).met);
        assert!(!evaluate_condition(ConditionKind::Windows11Only, &info).met);

        info.os_build = 26100;
        assert!(!evaluate_condition(ConditionKind::Windows10Only, &info).met);
        assert!(evaluate_condition(ConditionKind::Windows11Only, &info).met);
        assert!(evaluate_condition(ConditionKind::Windows11_22H2OrGreater, &info).met);
        assert!(evaluate_condition(ConditionKind::Windows11_24H2OrGreater, &info).met);
    }
}
