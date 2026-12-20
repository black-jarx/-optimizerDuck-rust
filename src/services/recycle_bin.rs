use crate::services::shell::run_powershell;

pub fn empty_recycle_bin() -> Result<(), String> {
    let out = run_powershell("Clear-RecycleBin -Force -ErrorAction SilentlyContinue");
    if out.success {
        Ok(())
    } else {
        Err(format!("Failed to empty Recycle Bin: {}", out.stderr))
    }
}

pub fn query_recycle_bin_size() -> u64 {
    let script = r#"
try {
    $shell = New-Object -ComObject Shell.Application
    $bin = $shell.NameSpace(0x0a)
    $total = 0L
    foreach ($item in $bin.Items()) { $total += [int64]$item.Size }
    $total
} catch { 0 }
"#;
    let out = run_powershell(script);
    out.stdout.trim().parse::<u64>().unwrap_or(0)
}
