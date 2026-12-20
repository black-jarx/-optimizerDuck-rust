use crate::services::shell::run_command;

pub fn is_hibernation_file_present() -> Option<bool> {
    #[cfg(windows)]
    {
        let sys_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
        let path = format!(r"{sys_drive}\hiberfil.sys");
        Some(std::path::Path::new(&path).exists())
    }
    #[cfg(not(windows))]
    {
        None
    }
}

pub fn set_hibernation(enabled: bool) -> Result<(), String> {
    let arg = if enabled { "on" } else { "off" };
    let out = run_command("powercfg.exe", &["/hibernate", arg]);
    if out.success {
        Ok(())
    } else {
        Err(format!("powercfg /hibernate {arg} failed: {} {}", out.stdout, out.stderr))
    }
}
