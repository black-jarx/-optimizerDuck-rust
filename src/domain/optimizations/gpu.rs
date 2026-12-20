use crate::common::constants::DISPLAY_CLASS_GUID;
use crate::domain::models::*;

/// Resolves the hardware Display Class key for a GPU PnP Device ID.
/// Exact port of `Gpu.TryResolveClassKeyPath`.
pub fn resolve_display_class_path(pnp_device_id: &str, driver_value: &str) -> Option<String> {
    if pnp_device_id.trim().is_empty() {
        return None;
    }
    let driver = driver_value.trim();
    let sep = driver.find('\\')?;
    let class_guid = &driver[..sep];
    let instance = &driver[sep + 1..];
    if !class_guid.eq_ignore_ascii_case(DISPLAY_CLASS_GUID)
        || instance.len() != 4
        || !instance.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    Some(format!(r"HKLM\SYSTEM\CurrentControlSet\Control\Class\{DISPLAY_CLASS_GUID}\{instance}"))
}

pub fn gpu_items_for_key(opt_key: &str, class_path: &str) -> Vec<RegistryItem> {
    match opt_key {
        "Gpu.AmdDisableUlps" => vec![RegistryItem::dword(class_path, "EnableULPS", 0)],
        "Gpu.AmdDisablePowerGating" => vec![
            RegistryItem::dword(class_path, "DisablePowerGating", 1),
            RegistryItem::dword(class_path, "PP_GPUPowerDownEnabled", 0),
            RegistryItem::dword(class_path, "DisableDynamicPstate", 1),
        ],
        "Gpu.AmdDisableVideoClockGating" => vec![
            RegistryItem::dword(class_path, "DisableVCEPowerGating", 1),
            RegistryItem::dword(class_path, "DisableVceClockGating", 1),
            RegistryItem::dword(class_path, "EnableUvdClockGating", 0),
            RegistryItem::dword(class_path, "EnableVceSwClockGating", 0),
        ],
        "Gpu.AmdDisableAspm" => vec![
            RegistryItem::dword(class_path, "EnableAspmL0s", 0),
            RegistryItem::dword(class_path, "EnableAspmL1", 0),
        ],
        "Gpu.NvidiaDisableDynamicPstate" => {
            vec![RegistryItem::dword(class_path, "DisableDynamicPstate", 1)]
        }
        "Gpu.NvidiaDisableAsyncPstates" => {
            vec![RegistryItem::dword(class_path, "DisableASyncPstates", 1)]
        }
        "Gpu.IntelDisableAsyncFlips" => {
            vec![RegistryItem::dword(class_path, "Display1_DisableAsyncFlips", 1)]
        }
        "Gpu.IntelDisableAdaptiveVsync" => {
            vec![RegistryItem::dword(class_path, "AdaptiveVsyncEnable", 0)]
        }
        _ => Vec::new(),
    }
}

pub fn items() -> Vec<OptimizationDef> {
    vec![
        OptimizationDef {
            id: "4433CE93-B632-4D67-AE71-0241C31099C0",
            key: "Gpu.AmdDisableUlps",
            category: OptimizationCategoryId::Gpu,
            name: "AMD: Disable ULPS",
            description: "Disables Ultra Low Power State (ULPS) on AMD GPUs to improve stability and reduce wake latency.",
            risk: OptimizationRisk::Moderate,
            tags: &[OptimizationTag::Amd, OptimizationTag::Power],
            condition: ConditionKind::AmdGpu,
            restart: RestartRequirement::Reboot,
            sets_group_policy: false,
            confirm_before_apply: false,
            kind: OptimizationKind::GpuRegistry { vendor: GpuVendor::Amd },
            registry_items: vec![],
            delete_registry_values: vec![],
            services: vec![],
            scheduled_tasks: vec![],
            sources: &[("Disable ULPS - KernelOS Docs", "https://kernelos.org/docs/en/post-install/graphics/graphics_amd/")],
        },
        OptimizationDef {
            id: "A3836587-C461-4BEB-9C4C-88493B36C138",
            key: "Gpu.AmdDisablePowerGating",
            category: OptimizationCategoryId::Gpu,
            name: "AMD: Disable Power Gating",
            description: "Disables GPU power gating and dynamic P-states on AMD adapters for lower latency at higher idle power.",
            risk: OptimizationRisk::Risky,
            tags: &[OptimizationTag::Amd, OptimizationTag::Performance],
            condition: ConditionKind::AmdGpu,
            restart: RestartRequirement::Reboot,
            sets_group_policy: false,
            confirm_before_apply: false,
            kind: OptimizationKind::GpuRegistry { vendor: GpuVendor::Amd },
            registry_items: vec![],
            delete_registry_values: vec![],
            services: vec![],
            scheduled_tasks: vec![],
            sources: &[("Disable power gating - KernelOS Docs", "https://kernelos.org/docs/en/post-install/graphics/graphics_amd/")],
        },
        OptimizationDef {
            id: "DB379BB5-FC8C-4AD3-BE32-11BE09E76FBA",
            key: "Gpu.AmdDisableVideoClockGating",
            category: OptimizationCategoryId::Gpu,
            name: "AMD: Disable Video Clock Gating",
            description: "Disables VCE/UVD video clock and power gating on AMD GPUs.",
            risk: OptimizationRisk::Moderate,
            tags: &[OptimizationTag::Amd, OptimizationTag::Performance],
            condition: ConditionKind::AmdGpu,
            restart: RestartRequirement::Reboot,
            sets_group_policy: false,
            confirm_before_apply: false,
            kind: OptimizationKind::GpuRegistry { vendor: GpuVendor::Amd },
            registry_items: vec![],
            delete_registry_values: vec![],
            services: vec![],
            scheduled_tasks: vec![],
            sources: &[("Disable clock gating - KernelOS Docs", "https://kernelos.org/docs/en/post-install/graphics/graphics_amd/")],
        },
        OptimizationDef {
            id: "8A4B4C4D-000E-42DB-8BD7-293067F8FAE7",
            key: "Gpu.AmdDisableAspm",
            category: OptimizationCategoryId::Gpu,
            name: "AMD: Disable PCIe ASPM",
            description: "Disables L0s and L1 PCIe Active State Power Management on AMD display adapters.",
            risk: OptimizationRisk::Moderate,
            tags: &[OptimizationTag::Amd, OptimizationTag::Latency],
            condition: ConditionKind::AmdGpu,
            restart: RestartRequirement::Reboot,
            sets_group_policy: false,
            confirm_before_apply: false,
            kind: OptimizationKind::GpuRegistry { vendor: GpuVendor::Amd },
            registry_items: vec![],
            delete_registry_values: vec![],
            services: vec![],
            scheduled_tasks: vec![],
            sources: &[("PCI_EXPRESS_ASPM_CONTROL - Microsoft Learn", "https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/ne-ntddk-pci_express_aspm_control")],
        },
        OptimizationDef {
            id: "FA58802F-B98C-4E98-AA67-067C5A394296",
            key: "Gpu.NvidiaDisableDynamicPstate",
            category: OptimizationCategoryId::Gpu,
            name: "NVIDIA: Disable Dynamic P-State",
            description: "Locks NVIDIA GPU out of dynamic P-state downclocking for consistent latency at higher idle power.",
            risk: OptimizationRisk::Risky,
            tags: &[OptimizationTag::Nvidia, OptimizationTag::Power],
            condition: ConditionKind::NvidiaGpu,
            restart: RestartRequirement::Reboot,
            sets_group_policy: false,
            confirm_before_apply: false,
            kind: OptimizationKind::GpuRegistry { vendor: GpuVendor::Nvidia },
            registry_items: vec![],
            delete_registry_values: vec![],
            services: vec![],
            scheduled_tasks: vec![],
            sources: &[("GPU P-states - NVIDIA NVAPI", "https://docs.nvidia.com/nvapi/group__gpupstate.html")],
        },
        OptimizationDef {
            id: "9E7702BE-9E03-4C96-A316-C4E435CB993E",
            key: "Gpu.NvidiaDisableAsyncPstates",
            category: OptimizationCategoryId::Gpu,
            name: "NVIDIA: Disable Async P-States",
            description: "Disables asynchronous P-state transitions on NVIDIA GPUs.",
            risk: OptimizationRisk::Moderate,
            tags: &[OptimizationTag::Nvidia, OptimizationTag::Performance],
            condition: ConditionKind::NvidiaGpu,
            restart: RestartRequirement::Reboot,
            sets_group_policy: false,
            confirm_before_apply: false,
            kind: OptimizationKind::GpuRegistry { vendor: GpuVendor::Nvidia },
            registry_items: vec![],
            delete_registry_values: vec![],
            services: vec![],
            scheduled_tasks: vec![],
            sources: &[("GPU P-states - NVIDIA NVAPI", "https://docs.nvidia.com/nvapi/group__gpupstate.html")],
        },
        OptimizationDef {
            id: "DF8739FF-E322-4958-B369-DF584BB9B0C1",
            key: "Gpu.IntelDisableAsyncFlips",
            category: OptimizationCategoryId::Gpu,
            name: "Intel: Disable Async Flips",
            description: "Sets Display1_DisableAsyncFlips=1 on Intel display adapters.",
            risk: OptimizationRisk::Moderate,
            tags: &[OptimizationTag::Intel, OptimizationTag::Latency],
            condition: ConditionKind::IntelGpu,
            restart: RestartRequirement::Reboot,
            sets_group_policy: false,
            confirm_before_apply: false,
            kind: OptimizationKind::GpuRegistry { vendor: GpuVendor::Intel },
            registry_items: vec![],
            delete_registry_values: vec![],
            services: vec![],
            scheduled_tasks: vec![],
            sources: &[("DXGI flip model - Microsoft Learn", "https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/for-best-performance--use-dxgi-flip-model")],
        },
        OptimizationDef {
            id: "EBFB0DED-5D1A-4CD1-B5C0-4F7018DD6054",
            key: "Gpu.IntelDisableAdaptiveVsync",
            category: OptimizationCategoryId::Gpu,
            name: "Intel: Disable Adaptive VSync",
            description: "Disables Intel Adaptive VSync via AdaptiveVsyncEnable=0.",
            risk: OptimizationRisk::Moderate,
            tags: &[OptimizationTag::Intel, OptimizationTag::Display],
            condition: ConditionKind::IntelGpu,
            restart: RestartRequirement::Reboot,
            sets_group_policy: false,
            confirm_before_apply: false,
            kind: OptimizationKind::GpuRegistry { vendor: GpuVendor::Intel },
            registry_items: vec![],
            delete_registry_values: vec![],
            services: vec![],
            scheduled_tasks: vec![],
            sources: &[("Intel Adaptive Sync - Intel Developer", "https://www.intel.com/content/www/us/en/developer/articles/technical/enabling-intel-adaptive-sync-with-11th-generation-intel-processor-graphics-and-microsoft.html")],
        },
    ]
}
