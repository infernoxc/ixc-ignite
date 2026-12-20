//! Help for every option: what it does, what it does not do, how to undo it, the exact Windows change,
//! and a link to the exact line of code on GitHub (for the released version tag).

use crate::help_data::{H, STATIC, TASKBAR_NOT, TUNE_NOT};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Default)]
pub struct Help {
    pub key: String,
    pub page: String,
    pub title: String,
    pub does: String,
    pub not: String,
    pub undo: String,
    pub change: String,
    pub code: String,
}

const SOURCES: &[(&str, &str)] = &[
    ("tune.rs", include_str!("tune.rs")),
    ("game.rs", include_str!("game.rs")),
    ("boost.rs", include_str!("boost.rs")),
    ("clean.rs", include_str!("clean.rs")),
    ("profiles.rs", include_str!("profiles.rs")),
    ("overlays.rs", include_str!("overlays.rs")),
    ("taskbar.rs", include_str!("taskbar.rs")),
    ("startup.rs", include_str!("startup.rs")),
    ("debloat.rs", include_str!("debloat.rs")),
    ("apps.rs", include_str!("apps.rs")),
    ("updates.rs", include_str!("updates.rs")),
    ("dns.rs", include_str!("dns.rs")),
    ("pagefile.rs", include_str!("pagefile.rs")),
    ("safety.rs", include_str!("safety.rs")),
    ("setup.rs", include_str!("setup.rs")),
    ("crash.rs", include_str!("crash.rs")),
    ("sensors.rs", include_str!("sensors.rs")),
];

/// GitHub link to the first line in `file` that contains `needle`.
pub fn code_link(file: &str, needle: &str) -> String {
    let base = format!("{}/blob/v{}/src/{}", crate::core::REPO_URL, crate::core::VERSION, file);
    let Some((_, text)) = SOURCES.iter().find(|(f, _)| *f == file) else { return base };
    match text.lines().position(|l| l.contains(needle)) {
        Some(i) => format!("{base}#L{}", i + 1),
        None => base,
    }
}

fn code_for(key: &str) -> String {
    let (kind, id) = key.split_once('.').unwrap_or((key, ""));
    let q = |s: &str| format!("\"{s}\"");
    match kind {
        "tune" => {
            let l = code_link("tune.rs", &format!("(\"{id}\""));
            if l.contains("#L") { l } else { code_link("tune.rs", &format!("id: \"{id}\"")) }
        }
        "gm" | "gmsvc" | "gmmode" => code_link("game.rs", &q(id)),
        "boost" | "preset" | "gp" => code_link("boost.rs", &format!("fn {id}")),
        "clean" => code_link("clean.rs", &q(id)),
        "prof" | "btn" if id.contains("setupgames") => code_link("profiles.rs", "pub fn apply"),
        "prof" => code_link("profiles.rs", "pub fn apply"),
        "over" | "vk" => code_link("overlays.rs", if kind == "vk" { "pub fn set_layer" } else { "pub fn set_blocked" }),
        "tb" | "tbstyle" => code_link("taskbar.rs", &q(id)),
        "start" | "winsvc" => code_link("startup.rs", if kind == "winsvc" { id } else { "pub fn set_enabled" }),
        "app" => code_link("debloat.rs", "pub fn remove("),
        "svc" => code_link("debloat.rs", "pub fn disable("),
        "left" => code_link("apps.rs", "pub fn remove_leftovers"),
        "upd" | "inst" => code_link("updates.rs", "pub fn winget_live"),
        "dns" => code_link("dns.rs", "pub fn apply"),
        "pf" => code_link("pagefile.rs", "pub fn save"),
        "set" if id == "restoreauto" => code_link("safety.rs", "pub fn create_restore_point"),
        "btn" if id == "resetall" => code_link("safety.rs", "pub fn reset_everything"),
        _ => format!("{}/tree/v{}/src", crate::core::REPO_URL, crate::core::VERSION),
    }
}

fn from_h(h: &H) -> Help {
    Help { key: h.key.into(), page: h.page.into(), title: h.title.into(), does: h.does.into(), not: h.not.into(), undo: h.undo.into(), change: h.change.into(), code: code_for(h.key) }
}

fn put(m: &mut HashMap<String, Help>, key: String, page: &str, title: &str, does: &str, not: &str, undo: &str, change: String) {
    let code = code_for(&key);
    m.insert(key.clone(), Help { key, page: page.into(), title: title.into(), does: does.into(), not: not.into(), undo: undo.into(), change, code });
}

fn all() -> &'static HashMap<String, Help> {
    static M: OnceLock<HashMap<String, Help>> = OnceLock::new();
    M.get_or_init(|| {
        let mut m: HashMap<String, Help> = STATIC.iter().map(|h| (h.key.to_string(), from_h(h))).collect();
        // Smart Tune: one entry per setting, generated from the same list the app applies
        let hw = crate::hw::HardwareInfo { ram_total_gb: 32.0, cores: 8, ..Default::default() };
        for t in crate::tune::build(&hw, false) {
            let not = TUNE_NOT.iter().find(|(k, _)| *k == t.id).map(|x| x.1).unwrap_or("");
            let change = match &t.kind {
                crate::tune::Kind::PowerPlan => "powercfg /duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61   (only if the plan is missing)\npowercfg /setactive <the Ultimate Performance plan>".to_string(),
                crate::tune::Kind::Registry(e) => {
                    let mut lines: Vec<String> = e
                        .iter()
                        .map(|x| {
                            let path = if t.id == "nagle" { r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\<your adapter>".to_string() } else if t.id == "msi" { r"SYSTEM\CurrentControlSet\Enum\PCI\<device>\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties".into() } else if t.id == "nicpower" { r"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-...}\<your adapter>".into() } else { x.sub.clone() };
                            format!("{}\\{}\n    {} = {}", x.hive.name(), path, x.name, x.want_text())
                        })
                        .collect();
                    lines.dedup();
                    lines.join("\n")
                }
            };
            let undo = if t.id == "plan" { "Switch it off: the plan you had before is made active again." } else { "Switch it off: the value you had before is written back (or removed if there was none)." };
            put(&mut m, format!("tune.{}", t.id), "smart-tune", t.title, t.why, not, undo, change);
        }
        for s in crate::game::SERVICES {
            put(&mut m, format!("gmsvc.{}", s.name), "game-boost", s.title, s.why, "Only stops it while Game Boost is on. Its start type is not changed and it is never deleted. Services that depend on it may stop with it.", "Stop Game Boost, or restart the PC.", format!("Service Control Manager: stop \"{0}\" (when the session starts), start \"{0}\" (when it ends)", s.name));
        }
        for (n, t, why) in crate::startup::OPTIONAL {
            put(&mut m, format!("winsvc.{n}"), "startup", t, why, "Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.", "Switch it on (automatic).", format!("Service start type of \"{n}\": Manual (on: Automatic)"));
        }
        for a in crate::debloat::CATALOG {
            put(&mut m, format!("app.{}", a.pattern), "debloat", a.title, &format!("Removes this Store app. {}", a.why), &format!("Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks.{}", if a.risk == "Medium" { " Read the note first: you may still need it." } else { "" }), "Reinstall free from the Microsoft Store ('Removed by this app' list).", format!("Remove-AppxPackage -Package <full name of {}>", a.pattern));
        }
        for s in crate::debloat::SERVICES {
            put(&mut m, format!("svc.{}", s.name), "debloat", s.title, &format!("Disables the service. {}", s.why), &format!("Does not delete the service or its files.{}", if s.risk == "Low" { "" } else { " Do not disable it if you use that feature." }), "Switch it off: the previous start type is restored. Restart to be sure.", format!("HKLM\\SYSTEM\\CurrentControlSet\\Services\\{0}\n    Start = 4 (Disabled), then the service is stopped", s.name));
        }
        for t in crate::taskbar::ITEMS {
            let not = TASKBAR_NOT.iter().find(|(k, _)| *k == t.id).map(|x| x.1).unwrap_or("");
            let change = if t.auto_hide { "The Windows taskbar call SHAppBarMessage(ABM_SETSTATE) with ABS_AUTOHIDE.".to_string() } else { format!("HKCU\\{}\n    {} (DWORD): {}", t.sub, t.name, t.values.iter().zip(t.labels).map(|(v, l)| format!("{v} = {l}")).collect::<Vec<_>>().join(", ")) };
            put(&mut m, format!("tb.{}", t.id), "taskbar", t.title, t.detail, not, "Reset writes back the value you had, or removes it if there was none.", change);
        }
        for (name, _) in crate::taskbar::STYLES {
            let change = crate::taskbar::style_values(name).iter().map(|(id, v)| format!("{} = {}", crate::taskbar::get(id).title, crate::taskbar::label(crate::taskbar::get(id), *v))).collect::<Vec<_>>().join("\n");
            put(&mut m, format!("tbstyle.{name}"), "taskbar", &format!("{name} style"), crate::taskbar::style_text(name), "Settings that are not part of this style stay as they are.", "Reset all taskbar changes.", change);
        }
        extra(&mut m);
        m
    })
}

/// Text for the 2.0 (IXC Ignite) additions.
fn extra(m: &mut HashMap<String, Help>) {
    let gb = "game-boost";
    put(m, "page.Game Boost".into(), gb, "Game Boost", "One switch before you play. Finds your game the moment it starts, picks the best mode for it, frees the PC, holds a finer system timer, cleans standby memory when RAM runs low and marks the game's network traffic as high priority. Every step is written to the live log.", "It does not change in-game settings (unless you press a game preset), your FPS cap or anti-cheat, and never closes your game, OBS or Discord.", "Press Stop, or let it end when the game closes. Persistent Windows settings it makes (graphics preference, network priority) have their own Reset.", String::new());
    put(m, "gmmode.auto".into(), gb, "Auto (best per game)", "Uses the profile of the game that starts: Competitive for shooters and esports, Heavy games for big open worlds, Streaming when OBS is open.", "Unknown games get Competitive.", "Pick another mode.", "Profiles: see the list in boost.rs".into());
    put(m, "boost.hold_timer".into(), gb, "Finer system timer while you play", "Asks Windows for its finest timer (0.5 ms instead of 15.6 ms) for the length of the session. Measured to make frame pacing and input more even.", "On Windows 11 a game only benefits when Smart Tune's 'Honour game timer requests' is on. Uses a little more power while it is held.", "Released automatically when Game Boost ends or the app closes.", "NtSetTimerResolution(5000, TRUE) at start, (…, FALSE) at the end".into());
    put(m, "boost.standby_tick".into(), gb, "Standby-memory cleaner", "While Game Boost is on, if free RAM drops under the threshold, Windows' cached (standby) memory is released so the game does not stutter while Windows frees it at a bad moment. At most once a minute; never while OBS runs.", "Open apps keep their memory. It does nothing on PCs with plenty of free RAM.", "Switch it off in the Game Boost options.", "NtSetSystemInformation(SystemMemoryListInformation, MemoryPurgeStandbyList)".into());
    put(m, "boost.set_qos".into(), gb, "Network priority for games (DSCP 46)", "Adds a Windows QoS policy that marks the game's packets 'expedited'. Routers that honour DSCP (most gaming routers and many ISP boxes with QoS on) send them before downloads and streams.", "Does not lower ping to the server and does nothing on routers that ignore DSCP. It never slows anything down.", "Reset network priority on the Game Boost page, or Reset everything.", "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\QoS\\IXC Ignite <game>\n    Application Name = <game>.exe, DSCP Value = 46, Throttle Rate = -1\nHKLM\\SYSTEM\\CurrentControlSet\\Services\\Tcpip\\QoS\n    Do not use NLA = 1   (needed outside a company domain)".into());
    put(m, "boost.best_for_game".into(), gb, "Best settings for this game", "Applies the per-program settings that suit the game: CPU and disk priority High (skipped for Vanguard, Ricochet, EAC and BattlEye games), High performance graphics, fullscreen optimizations off, and network priority.", "Windows applies them every time the game starts, even when this app is closed. Nothing inside the game folder is touched.", "Reset on the same game.", "Image File Execution Options\\<game>.exe\\PerfOptions, DirectX UserGpuPreferences, AppCompatFlags Layers, QoS policy".into());
    put(m, "boost.apply_preset".into(), gb, "Game settings preset (highest frame rate)", "Writes the lowest quality settings into the game's own settings file while the game is closed, keeping the render scale at 100% so players stay sharp.", "Changes how the game looks. Only offered for games whose settings file is a plain text file. The game can still save your own choices afterwards.", "Reset preset puts the original file back (kept in the app's data folder).", "The [ScalabilityGroups] section of the game's GameUserSettings.ini".into());
    put(m, "boost.refresh_warning".into(), gb, "Refresh-rate check", "Warns when your main screen runs below the highest refresh rate it offers at its resolution.", "Does not change the display mode itself.", "", "EnumDisplaySettings (read only)".into());
    put(m, "btn.bestoptimize".into(), "smart-tune", "Best optimize (one click)", "Applies the settings with a measured or well-documented effect for this kind of PC: timer requests, scheduling, power plan and throttling (desktops), Game DVR off, network-card power saving off, quieter background services, browsers that fully close, and memory settings for 16 GB or more. Each one is checked afterwards.", "Nothing that trades away security (no Defender, Firewall, UAC, VBS or anti-cheat changes), no HPET or page-file tricks that measure worse, and nothing that needs judging per PC (those stay as optional switches).", "Switch any setting off, or Revert all.", "See each setting's own entry".into());
    put(m, "page.Install Apps".into(), "install", "Install Apps", "Installs well-known apps and the runtimes games need (Visual C++, DirectX, .NET, Java) with one click, through winget: the publisher's own installer, checksum-checked.", "It does not bundle anything, change your browser or add toolbars.", "Uninstall from Installed Apps.", "winget install --id <package> --exact --silent".into());
    put(m, "over.cat".into(), "game-overlays", "Overlay categories", "Every add-on that can load into games, grouped by the program it belongs to, with what stops working if you block it.", "RivaTuner, OBS capture, the Steam shader cache and graphics driver add-ons are locked so a frame cap, recording or shader cache is never lost by mistake.", "Allow it again with the same switch.", String::new());
}

pub fn get(key: &str) -> Option<Help> {
    all().get(key).cloned()
}

pub fn for_page(page: &str) -> Vec<Help> {
    let mut v: Vec<Help> = all().values().filter(|h| h.page == page).cloned().collect();
    v.sort_by(|a, b| a.key.cmp(&b.key));
    v
}

/// `--helpdump <folder>`: writes the help as Markdown files, one per page (docs/ in the repository).
pub fn dump(dir: &std::path::Path) -> std::io::Result<usize> {
    std::fs::create_dir_all(dir)?;
    let mut pages: Vec<String> = all().values().map(|h| h.page.clone()).collect();
    pages.sort();
    pages.dedup();
    for p in &pages {
        let mut s = String::new();
        let items = for_page(p);
        if let Some(head) = items.iter().find(|h| h.key.starts_with("page.")) {
            s += &format!("# {}\n\n{}\n\n", head.title, head.does);
        }
        for h in items.iter().filter(|h| !h.key.starts_with("page.")) {
            s += &format!("## {}\n\n**What it does:** {}\n\n", h.title, h.does);
            if !h.not.is_empty() {
                s += &format!("**What it does not do:** {}\n\n", h.not);
            }
            if !h.undo.is_empty() {
                s += &format!("**Undo:** {}\n\n", h.undo);
            }
            if !h.change.is_empty() {
                s += &format!("**Exact change:**\n\n```\n{}\n```\n\n", h.change);
            }
            s += &format!("[See the code]({})\n\n", h.code);
        }
        std::fs::write(dir.join(format!("{p}.md")), s)?;
    }
    Ok(pages.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_setting_has_help_and_a_code_line() {
        let hw = crate::hw::HardwareInfo { ram_total_gb: 32.0, cores: 8, ..Default::default() };
        for t in crate::tune::build(&hw, false) {
            let h = get(&format!("tune.{}", t.id)).unwrap_or_else(|| panic!("no help for {}", t.id));
            assert!(!h.not.is_empty(), "no 'does not' text for {}", t.id);
            assert!(h.code.contains("#L"), "no code line for {}", t.id);
        }
        for t in crate::taskbar::ITEMS {
            assert!(get(&format!("tb.{}", t.id)).is_some());
        }
        assert!(get("clean.trim").is_some());
        assert!(get("boost.set_qos").unwrap().code.contains("#L"));
        let d = std::env::temp_dir().join(format!("ixc-help-{}", std::process::id()));
        assert!(dump(&d).unwrap() >= 10);
        let _ = std::fs::remove_dir_all(d);
    }
}
