# IXC Ignite 2.0: the Rust rebuild of IXC PC Ready

2.0 rebuilds 1.3.0 (C#/WPF, kept in `legacy-cs/`) entirely in Rust, renamed **IXC Ignite**, with the same
data folder and `settings.ini` format (`C:\ProgramData\InFerNoxC\PC-Ready`), so originals saved by 1.x still reset.

- UI: eframe/egui (glow), one native exe, Windows' Segoe UI font. Windows APIs: winreg, wmi, windows, sysinfo.
- HTTPS: ureq with native-tls (SChannel). The TLS provider is set explicitly in `setup::agent()`.
- Exe `IXC-Ignite.exe`, installed to `C:\Program Files\InFerNoxC\IXC Ignite`. The 1.x install (link, uninstall
  entry, task, folder) is removed on first install. The updater accepts `IXC-Ignite.exe` or `IXC-PC-Ready.exe`
  release assets with a `.sha256`, so 1.x copies update themselves to 2.0.

## Modules

| Rust | From 1.x | What |
|---|---|---|
| core.rs | Core.cs | names, paths, log, settings.ini, PowerShell runner, registry helpers |
| win.rs, hw.rs | DriveKit, Native, Hardware | Windows helpers, hardware and findings |
| sensors.rs | Sensors, Monitor | PDH, NVML, D3DKMT, Afterburner/HWiNFO shared memory |
| tune.rs | Feature_Tune | Smart Tune settings, levels, Best optimize |
| game.rs, boost.rs | Feature_Game | Game Boost engine, per-game profiles, timer, standby cleaner, DSCP, game presets |
| profiles.rs, games.rs | Feature_Profiles | App Profiles (IFEO, GPU preference, FSO, DPI) |
| overlays.rs | Feature_Overlays | overlay categories, ACL blocks, Vulkan layers |
| clean.rs, debloat.rs, startup.rs, taskbar.rs, dns.rs, pagefile.rs | matching features | |
| updates.rs, apps.rs, crash.rs | Updates, Installed, Crash | winget, drivers, install catalog, leftovers, event logs |
| setup.rs, safety.rs | Setup, Safety | install, autostart, updater, restore points, reset everything |
| help.rs, help_data.rs | HelpText.cs | every option explained, with a link to its line of code |
| selftest.rs | SelfTest, CleanMachineTest | `--selftest`, `--functest`, `--cleanmachine` |
| ui/ | MainWindow + pages | 16 pages |

## Command line

`--selftest`, `--functest`, `--cleanmachine` (throw-away machines only, needs `IXC_CLEAN_MACHINE=1`),
`--cleanup`, `--appupdate`, `--install`, `--uninstall [--quiet]`, `--helpdump <dir>`, `--version`,
`--tray`, `--portable`, `--screenshots <dir>` and `--size WxH` (interface tests).
