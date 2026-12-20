use crate::domain::models::{DeviceKind, GpuInfo, GpuVendor, SystemInfo, VbsState};
use crate::services::registry::{read_value, RegistryRead};
use crate::services::service_ctrl::service_exists;
use crate::services::shell::run_powershell;

pub fn collect_system_info() -> SystemInfo {
    let mut info = SystemInfo::default();
    info.os_arch = std::env::consts::ARCH.to_string();
    info.hostname = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".to_string());
    info.username = std::env::var("USERNAME").unwrap_or_else(|_| "User".to_string());

    #[cfg(windows)]
    {
        if let RegistryRead::Present(crate::domain::models::RegistryValue::String(s)) =
            read_value(r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion", "ProductName")
        {
            info.os_name = s;
        }
        if let RegistryRead::Present(crate::domain::models::RegistryValue::String(b)) =
            read_value(r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion", "CurrentBuildNumber")
        {
            if let Ok(num) = b.parse::<u32>() {
                info.os_build = num;
                if num >= 22_000 && info.os_name.contains("Windows 10") {
                    info.os_name = info.os_name.replace("Windows 10", "Windows 11");
                }
            }
        }
        if let RegistryRead::Present(crate::domain::models::RegistryValue::String(dv)) =
            read_value(r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion", "DisplayVersion")
        {
            info.os_version = dv;
        }
        if let RegistryRead::Present(crate::domain::models::RegistryValue::String(cpu)) =
            read_value(r"HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString")
        {
            info.cpu_name = cpu.trim().to_string();
            let lower = info.cpu_name.to_ascii_lowercase();
            info.cpu_brand = if lower.contains("intel") {
                "Intel".into()
            } else if lower.contains("amd") {
                "AMD".into()
            } else if lower.contains("qualcomm") || lower.contains("snapdragon") {
                "Qualcomm".into()
            } else {
                "Other".into()
            };
        }
        info.cpu_cores = std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(1);

        // Total RAM in KB via GlobalMemoryStatusEx
        unsafe {
            let mut mem: windows_sys::Win32::System::SystemInformation::MEMORYSTATUSEX =
                std::mem::zeroed();
            mem.dwLength = std::mem::size_of_val(&mem) as u32;
            if windows_sys::Win32::System::SystemInformation::GlobalMemoryStatusEx(&mut mem) != 0 {
                info.total_ram_kb = mem.ullTotalPhys / 1024;
            }
        }

        // Memory Integrity (HVCI)
        match read_value(
            r"HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity",
            "Enabled",
        ) {
            RegistryRead::Present(crate::domain::models::RegistryValue::DWord(1)) => {
                info.memory_integrity = VbsState::Enabled;
            }
            RegistryRead::Present(crate::domain::models::RegistryValue::DWord(0)) => {
                info.memory_integrity = VbsState::Disabled;
            }
            _ => info.memory_integrity = VbsState::Unknown,
        }

        info.ws_ai_fabric_exists = service_exists("WSAIFabricSvc");

        // GPU enumeration via PowerShell/CIM
        let gpu_script = "Get-CimInstance Win32_VideoController | Select-Object Name,PNPDeviceID,DriverVersion | ConvertTo-Json -Compress";
        let gpu_out = run_powershell(gpu_script);
        if gpu_out.success && !gpu_out.stdout.is_empty() {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&gpu_out.stdout) {
                let arr = if let Some(a) = val.as_array() {
                    a.clone()
                } else {
                    vec![val]
                };
                for item in arr {
                    let name = item["Name"].as_str().unwrap_or_default().to_string();
                    let pnp = item["PNPDeviceID"].as_str().unwrap_or_default().to_string();
                    let driver = item["DriverVersion"].as_str().unwrap_or_default().to_string();
                    let lower = name.to_ascii_lowercase();
                    let vendor = if lower.contains("nvidia") {
                        GpuVendor::Nvidia
                    } else if lower.contains("amd") || lower.contains("radeon") {
                        GpuVendor::Amd
                    } else if lower.contains("intel") {
                        GpuVendor::Intel
                    } else {
                        GpuVendor::Unknown
                    };
                    if !name.is_empty() {
                        info.gpus.push(GpuInfo {
                            name,
                            vendor,
                            pnp_device_id: pnp,
                            driver_version: driver,
                        });
                    }
                }
            }
        }

        // Battery / Device kind
        let bat_out = run_powershell("(Get-CimInstance Win32_Battery).Count");
        if bat_out.success && bat_out.stdout.trim().parse::<u32>().unwrap_or(0) > 0 {
            info.device_kind = DeviceKind::Laptop;
        } else {
            info.device_kind = DeviceKind::Desktop;
        }

        // Recall check (Win11 24H2+)
        if info.os_build >= 26_100 {
            let rec = run_powershell("(Get-WindowsOptionalFeature -Online -FeatureName Recall -ErrorAction SilentlyContinue).State");
            info.recall_installed = rec.success && rec.stdout.contains("Enabled");
        }
    }

    info
}
