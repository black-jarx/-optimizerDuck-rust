use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub struct ShellOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub success: bool,
}

pub fn run_command(program: &str, args: &[&str]) -> ShellOutput {
    let mut cmd = Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    match cmd.output() {
        Ok(out) => {
            let code = out.status.code().unwrap_or(-1);
            ShellOutput {
                exit_code: code,
                stdout: String::from_utf8_lossy(&out.stdout).trim().to_string(),
                stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
                success: out.status.success(),
            }
        }
        Err(e) => ShellOutput {
            exit_code: -1,
            stdout: String::new(),
            stderr: format!("Failed to spawn {program}: {e}"),
            success: false,
        },
    }
}

pub fn run_powershell(script: &str) -> ShellOutput {
    run_command(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ],
    )
}

pub fn open_url(url: &str) {
    #[cfg(windows)]
    {
        let _ = Command::new("cmd")
            .args(["/c", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = url;
    }
}

pub fn restart_explorer() -> ShellOutput {
    run_powershell("Stop-Process -Name explorer -Force; Start-Process explorer.exe")
}
