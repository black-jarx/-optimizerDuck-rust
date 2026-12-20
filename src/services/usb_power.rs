use crate::services::shell::run_powershell;

#[derive(Debug, Clone)]
pub struct UsbHubState {
    pub instance_name: String,
    pub was_enabled: bool,
}

pub fn disable_usb_power_saving() -> Result<Vec<UsbHubState>, String> {
    let script = r#"
$devices = Get-CimInstance -Namespace root\wmi -ClassName MSPower_DeviceEnable -ErrorAction SilentlyContinue |
    Where-Object { $_.InstanceName -like '*USB*' }
$result = @()
foreach ($d in $devices) {
    $prev = [bool]$d.Enable
    if ($prev) {
        $d.Enable = $false
        Set-CimInstance -InputObject $d -ErrorAction SilentlyContinue | Out-Null
    }
    $result += [PSCustomObject]@{ InstanceName = $d.InstanceName; WasEnabled = $prev }
}
$result | ConvertTo-Json -Compress
"#;
    let out = run_powershell(script);
    if !out.success {
        return Err(format!("USB power query failed: {}", out.stderr));
    }
    if out.stdout.trim().is_empty() {
        return Ok(Vec::new());
    }
    let val: serde_json::Value =
        serde_json::from_str(&out.stdout).map_err(|e| format!("Invalid USB JSON: {e}"))?;
    let arr = val.as_array().cloned().unwrap_or_else(|| vec![val]);
    let mut states = Vec::new();
    for item in arr {
        if let Some(name) = item["InstanceName"].as_str() {
            states.push(UsbHubState {
                instance_name: name.to_string(),
                was_enabled: item["WasEnabled"].as_bool().unwrap_or(false),
            });
        }
    }
    Ok(states)
}

pub fn restore_usb_power_state(instance_name: &str, enable: bool) -> Result<(), String> {
    let val = if enable { "$true" } else { "$false" };
    let escaped = instance_name.replace('\'', "''");
    let script = format!(
        "$d = Get-CimInstance -Namespace root\\wmi -ClassName MSPower_DeviceEnable -ErrorAction SilentlyContinue | Where-Object {{ $_.InstanceName -eq '{escaped}' }}; if ($d) {{ $d.Enable = {val}; Set-CimInstance -InputObject $d | Out-Null }}"
    );
    let out = run_powershell(&script);
    if out.success {
        Ok(())
    } else {
        Err(out.stderr)
    }
}
