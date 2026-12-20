use crate::common::constants::{is_caution_app, is_safe_app};
use crate::domain::models::{BloatwareClassification, BloatwarePackage};
use crate::services::shell::run_powershell;

pub fn scan_bloatware() -> Vec<BloatwarePackage> {
    let script = r#"
Get-AppxPackage -AllUsers:$false -ErrorAction SilentlyContinue |
    Where-Object { -not $_.IsFramework -and -not $_.NonRemovable } |
    Select-Object Name,PackageFullName,Publisher,Version |
    ConvertTo-Json -Compress
"#;
    let out = run_powershell(script);
    if !out.success || out.stdout.is_empty() {
        return Vec::new();
    }
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&out.stdout) else {
        return Vec::new();
    };
    let arr = val.as_array().cloned().unwrap_or_else(|| vec![val]);
    let mut pkgs = Vec::new();
    for item in arr {
        let name = item["Name"].as_str().unwrap_or_default().to_string();
        if name.is_empty() {
            continue;
        }
        let full = item["PackageFullName"].as_str().unwrap_or(&name).to_string();
        let publisher = item["Publisher"].as_str().unwrap_or("Unknown").to_string();
        let version = item["Version"].as_str().unwrap_or("0.0.0").to_string();

        let classification = if is_safe_app(&name) {
            BloatwareClassification::Safe
        } else if is_caution_app(&name) {
            BloatwareClassification::Caution
        } else {
            BloatwareClassification::Unusual
        };

        pkgs.push(BloatwarePackage {
            name,
            package_full_name: full,
            publisher,
            version,
            classification,
            selected: false,
        });
    }
    pkgs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    pkgs
}

pub fn remove_package(pkg: &BloatwarePackage, remove_provisioned: bool) -> Result<(), String> {
    let escaped_full = pkg.package_full_name.replace('\'', "''");
    let escaped_name = pkg.name.replace('\'', "''");
    let mut script = format!(
        "Remove-AppxPackage -Package '{escaped_full}' -ErrorAction Stop"
    );
    if remove_provisioned {
        script.push_str(&format!(
            "; Get-AppxProvisionedPackage -Online | Where-Object {{ $_.DisplayName -eq '{escaped_name}' }} | Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Out-Null"
        ));
    }
    let out = run_powershell(&script);
    if out.success {
        Ok(())
    } else {
        Err(format!("Failed to remove {}: {}", pkg.name, out.stderr))
    }
}
