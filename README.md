# optimizerDuck (Rust + GPUI)

1:1 rewrite of **optimizerDuck** (originally .NET 10 / WPF-UI v2.30.0) in **Rust** using **GPUI**, packaged with a GitHub Actions workflow to build the standalone 64-bit Windows executable (`optimizerDuck-Windows-x64.exe`).

## Parity Overview

| Area | Original (.NET 10 / WPF) | Rust + GPUI Rewrite |
|---|---|---|
| Optimization Categories | 7 production categories | All 7 (`Performance`, `SecurityAndPrivacy`, `Gpu`, `Power`, `BloatwareAndServices`, `UserExperience`, `AI`) |
| Optimizations | 62 optimizations | All 62 with exact GUIDs, registry paths, values, services, scheduled tasks, conditions, risks, tags, and metadata |
| Customize Categories | 4 categories | All 4 (`SystemFeatures`, `Desktop`, `Preferences`, `Gaming`) |
| Customize Settings | 47 settings | All 47 (toggles, dropdowns, custom behaviors like `ShortcutArrow`, `MouseAcceleration`, `NumLockOnBoot`, `ClassicContextMenu`) |
| System Conditions | 15 built-in conditions | All 15 (Windows 10/11/22H2/24H2/26H2, CPU/GPU brand, laptop, RAM min/max, HVCI, Physical NIC, Recall, WSAIFabricSvc, registry/service checks) |
| Revert & History | JSON journal + history store | Per-item JSON revert journal (`%LocalAppData%\optimizerDuck\Revert`) & history (`%LocalAppData%\optimizerDuck\History`) supporting Registry, Service, ScheduledTask, PowerPlan, Hibernation, USB Power, and Shell steps |
| Tools Pages | Bloatware, Startup Manager, Disk Cleanup, Scheduled Tasks | All 4 tools implemented with native PowerShell/Win32 integrations |
| Localization | 20 languages (`.resx`, 1,014 keys) | All 20 languages converted to embedded JSON (`assets/i18n/*.json`) |
| Embedded Assets | `optimizerDuck.pow`, `blank.ico`, `Logo.ico`, PNG icons | Copied and embedded verbatim |
| Elevation & DPI | `app.manifest` (`requireAdministrator`, `PerMonitorV2`) | Identical `app.manifest` embedded via `build.rs` + `winresource` |

## Building on Windows 64-bit

### Via GitHub Actions (Recommended)
Push this repository to GitHub (or trigger **Build Windows x64** manually from the **Actions** tab). The workflow:
1. Installs the stable Rust toolchain targeting `x86_64-pc-windows-msvc`
2. Runs unit tests (`cargo test`)
3. Builds the stripped, LTO-optimized release binary (`optimizerDuck.exe`)
4. Uploads `optimizerDuck-Windows-x64.exe` and `optimizerDuck-Windows-x64.zip` as build artifacts (and attaches them to a GitHub Release when pushing a `v*` tag).

### Locally on Windows
Requires the [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) and Rust (`x86_64-pc-windows-msvc`):

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

The output binary will be at `target\x86_64-pc-windows-msvc\release\optimizerDuck.exe`.

## License

GPL-3.0 — see `LICENSE`.
