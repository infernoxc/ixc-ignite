# IXC PC Ready 2.0: Rust port (working notes)

Goal: rebuild 1.3.0 (C#/WPF, now in `legacy-cs/`) entirely in Rust, same features, same safety, same data
folder and `settings.ini` format (`C:\ProgramData\InFerNoxC\PC-Ready`), so saved originals from 1.x still reset.

UI: eframe/egui (glow), one native exe, no web view. Windows APIs: winreg, wmi, windows, sysinfo.
TLS: ureq + native-tls (SChannel, no C compiler needed).

Build check in the cloud: `cargo check --target x86_64-pc-windows-gnu` (no linker needed).
Real build + tests: on the PC (`E:\IXC-PC-Ready-RS`, cargo 1.100) and GitHub Actions windows-latest.

## Module map (Rust <- C#)
- core.rs <- Core.cs (Brand, Paths, Log, Util.Run, Settings, history) + registry helpers   DONE
- win.rs  <- DriveKit.cs, Native.cs bits, WMI helper                                        DONE
- hw.rs   <- Hardware.cs                                                                    DONE
- tune.rs <- Feature_Tune.cs TuneKit                                                        DONE (logic)
- safety.rs <- Safety.cs (restore point, reset everything)                                  TODO
- sensors.rs <- Sensors.cs, Monitor.cs (live load, temps, per-process GPU)                 TODO
- game.rs <- Feature_Game.cs                                                                TODO
- profiles.rs <- Feature_Profiles.cs, Feature_ProfExtras.cs                                 TODO
- clean.rs <- Feature_Clean.cs                                                              TODO
- debloat.rs <- Feature_Debloat.cs (apps + services SvcKit)                                 TODO
- updates.rs <- Feature_Updates.cs, Feature_UpdExtras.cs, Feature_UpdProgress.cs            TODO
- startup.rs <- Feature_Start.cs                                                            TODO
- apps.rs <- Feature_Apps.cs, Leftovers.cs, OrphanScan.cs                                   TODO
- crash.rs <- Feature_Crash.cs                                                              TODO
- taskbar.rs <- Feature_Taskbar.cs                                                          TODO
- dns.rs <- Feature_Dns.cs; pagefile.rs <- Feature_Pagefile.cs                              TODO
- overlays.rs <- Feature_Overlays.cs                                                        TODO
- about.rs/settings page <- Feature_About.cs                                                TODO
- help.rs <- Help.cs, HelpText.cs (every option explained + GitHub code link)              TODO
- installer.rs <- Installer.cs; updater.rs <- Updater.cs                                    TODO
- selftest.rs <- FuncTest.cs + legacy-cs/tests/CleanMachineTest.cs                          TODO
- ui/*.rs <- App.cs, UiKit.cs, Look.cs, Gauge.cs, Dialog.cs                                 TODO

## Saved-original keys (must stay identical)
bk.<tweak>.<n> = V:<old> | ABSENT ; bk.plan = <guid> ; svcbk.* ; start0|* ; vk0|* ; tb0|* ; dpi0|* ;
dns_backup ; pagefile_backup ; pagefile_changed ; gm_paused ; gm_toast_bk ; win_* (this-PC-only keys)
