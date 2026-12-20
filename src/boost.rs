//! Game Boost extras that go past a plain "game mode": a profile per game, a finer system timer while you play,
//! a standby-memory cleaner that only acts when free RAM runs low, network priority (DSCP) for the game,
//! a refresh-rate check, and opt-in "max FPS" presets for the games' own settings files (always backed up first).

use crate::core::{Settings, log_err, log_info, mb, record, reg};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

// ------------------------------------------------------------------ per-game profiles

pub struct GameProfile {
    pub exe: &'static str,
    pub title: &'static str,
    /// Game Mode mode id used when the mode is set to "Auto"
    pub mode: &'static str,
    /// false for games whose anti-cheat (Vanguard, Ricochet) dislikes per-program Windows settings
    pub ifeo_ok: bool,
    pub dscp: bool,
    pub note: &'static str,
}

const fn g(exe: &'static str, title: &'static str, mode: &'static str, ifeo_ok: bool, note: &'static str) -> GameProfile {
    GameProfile { exe, title, mode, ifeo_ok, dscp: true, note }
}

pub const PROFILES: &[GameProfile] = &[
    g("TslGame.exe", "PUBG: Battlegrounds", "competitive", true, "Competitive: CPU-heavy at high frame rates. DirectX 11 is usually smoother than DX12 on AMD cards. Keep one frame limiter (RTSS or in-game), not both."),
    g("VALORANT-Win64-Shipping.exe", "VALORANT", "competitive", false, "Competitive. Vanguard: no per-program priority settings are written for this game; only the graphics preference and network priority."),
    g("cs2.exe", "Counter-Strike 2", "competitive", true, "Competitive. Useful launch options in Steam: -novid -high is not needed (Game Boost sets priority)."),
    g("FortniteClient-Win64-Shipping.exe", "Fortnite", "competitive", true, "Competitive. Performance mode (in the game's video settings) gives the highest frame rates on mid-range cards."),
    g("r5apex.exe", "Apex Legends", "competitive", true, "Competitive."),
    g("r5apex_dx12.exe", "Apex Legends (DX12)", "competitive", true, "Competitive."),
    g("Overwatch.exe", "Overwatch 2", "competitive", true, "Competitive. Turn on Reduce Buffering in the game."),
    g("RainbowSix.exe", "Rainbow Six Siege", "competitive", true, "Competitive."),
    g("RainbowSix_Vulkan.exe", "Rainbow Six Siege (Vulkan)", "competitive", true, "Competitive."),
    g("MarvelRivals-Win64-Shipping.exe", "Marvel Rivals", "competitive", true, "Competitive."),
    g("TheFinals.exe", "The Finals", "competitive", true, "Competitive."),
    g("Deadlock.exe", "Deadlock", "competitive", true, "Competitive."),
    g("League of Legends.exe", "League of Legends", "competitive", false, "Competitive. Vanguard: graphics preference and network priority only."),
    g("dota2.exe", "Dota 2", "competitive", true, "Competitive."),
    g("RobloxPlayerBeta.exe", "Roblox", "competitive", true, "Competitive. Set Max Frame Rate in Roblox's own settings menu."),
    g("javaw.exe", "Minecraft (Java)", "heavy", true, "Heavy: Minecraft Java leans on RAM. Close browsers before playing."),
    g("cod.exe", "Call of Duty", "heavy", false, "Heavy. Ricochet anti-cheat: graphics preference and network priority only."),
    g("GTA5.exe", "GTA V", "heavy", true, "Heavy: open world, streams a lot of data."),
    g("GTA5_Enhanced.exe", "GTA V Enhanced", "heavy", true, "Heavy."),
    g("Cyberpunk2077.exe", "Cyberpunk 2077", "heavy", true, "Heavy."),
    g("RDR2.exe", "Red Dead Redemption 2", "heavy", true, "Heavy."),
    g("eldenring.exe", "Elden Ring", "heavy", false, "Heavy. Easy Anti-Cheat: graphics preference and network priority only."),
    g("RustClient.exe", "Rust", "heavy", true, "Heavy."),
    g("EscapeFromTarkov.exe", "Escape from Tarkov", "heavy", false, "Heavy. BattlEye: graphics preference and network priority only."),
    g("Palworld-Win64-Shipping.exe", "Palworld", "heavy", true, "Heavy."),
    g("HogwartsLegacy.exe", "Hogwarts Legacy", "heavy", true, "Heavy."),
];

pub fn profile_for(exe: &str) -> Option<&'static GameProfile> {
    let e = if exe.to_lowercase().ends_with(".exe") { exe.to_string() } else { format!("{exe}.exe") };
    PROFILES.iter().find(|p| p.exe.eq_ignore_ascii_case(&e))
}

/// Mode id for a game when Game Mode is on "Auto": its profile, else Competitive (Streaming when OBS runs).
pub fn auto_mode_for(exe: Option<&str>, obs: bool) -> &'static str {
    if obs {
        return "streaming";
    }
    exe.and_then(profile_for).map(|p| p.mode).unwrap_or("competitive")
}

// ------------------------------------------------------------------ system timer (0.5 ms while playing)

static TIMER_HELD: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtSetTimerResolution(desired: u32, set: u8, current: *mut u32) -> i32;
    fn NtQueryTimerResolution(min: *mut u32, max: *mut u32, current: *mut u32) -> i32;
}

/// (coarsest, finest, current) timer resolution in ms.
#[cfg(windows)]
pub fn timer_resolution() -> (f64, f64, f64) {
    let (mut a, mut b, mut c) = (0u32, 0u32, 0u32);
    unsafe { NtQueryTimerResolution(&mut a, &mut b, &mut c) };
    (a as f64 / 10000.0, b as f64 / 10000.0, c as f64 / 10000.0)
}
#[cfg(not(windows))]
pub fn timer_resolution() -> (f64, f64, f64) {
    (15.625, 0.5, 15.625)
}

/// Asks Windows for its finest timer while a game runs. On Windows 11 this only reaches the game when
/// the Smart Tune setting "Honour game timer requests" is on; the plan says so.
pub fn hold_timer(on: bool) -> Option<f64> {
    #[cfg(windows)]
    {
        if on == TIMER_HELD.load(Ordering::SeqCst) {
            return Some(timer_resolution().2);
        }
        let mut cur = 0u32;
        let finest = (timer_resolution().1 * 10000.0) as u32;
        let r = unsafe { NtSetTimerResolution(if on { finest.max(5000) } else { 156250 }, on as u8, &mut cur) };
        TIMER_HELD.store(on && r == 0, Ordering::SeqCst);
        if r == 0 { Some(cur as f64 / 10000.0) } else { None }
    }
    #[cfg(not(windows))]
    {
        TIMER_HELD.store(on, Ordering::SeqCst);
        Some(0.5)
    }
}

pub fn global_timer_requests_on() -> bool {
    crate::win::os_build() < 22000 || reg::read_i64(reg::Hive::Hklm, r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel", "GlobalTimerResolutionRequests") == Some(1)
}

// ------------------------------------------------------------------ standby memory cleaner

static LAST_PURGE: Mutex<Option<std::time::Instant>> = Mutex::new(None);

pub fn islc_on() -> bool {
    let total = crate::win::memory_mb().0;
    Settings::get_bool("gm_islc", total > 0.0 && total <= 17000.0)
}
pub fn islc_threshold_mb() -> f64 {
    Settings::get("gm_islc_mb", "1024").parse::<f64>().unwrap_or(1024.0).clamp(256.0, 8192.0)
}

/// Called every few seconds during a session: releases the standby list only when free RAM is below the
/// threshold, never while OBS runs, at most once a minute. Returns MB freed when it acted.
pub fn standby_tick(free_mb: f64) -> Option<f64> {
    if !islc_on() || free_mb >= islc_threshold_mb() || crate::game::obs_running() {
        return None;
    }
    let mut last = LAST_PURGE.lock().ok()?;
    if last.map(|t| t.elapsed().as_secs() < 60).unwrap_or(false) {
        return None;
    }
    *last = Some(std::time::Instant::now());
    let before = crate::win::memory_mb().1;
    if crate::ops::memory_command(4) != 0 {
        return None;
    }
    let freed = (crate::win::memory_mb().1 - before).max(0.0);
    log_info(format!("Standby cleaner: free RAM was {}, released {}", mb(free_mb), mb(freed)));
    Some(freed)
}

// ------------------------------------------------------------------ network priority (DSCP 46) per game

const QOS: &str = r"SOFTWARE\Policies\Microsoft\Windows\QoS";
const QOS_NLA: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip\QoS";

fn qos_name(exe: &str) -> String {
    format!("IXC Ignite {}", exe.trim_end_matches(".exe").trim_end_matches(".EXE"))
}

pub fn qos_on(exe: &str) -> bool {
    reg::read_string(reg::Hive::Hklm, &format!(r"{QOS}\{}", qos_name(exe)), "DSCP Value").as_deref() == Some("46")
}

/// Marks the game's network packets as high priority (DSCP 46, "expedited"). Routers that honour DSCP,
/// including most gaming routers, send them first; others ignore it, so it never hurts.
pub fn set_qos(exe: &str, on: bool) -> Result<(), String> {
    let key = format!(r"{QOS}\{}", qos_name(exe));
    if !on {
        reg::delete_key(reg::Hive::Hklm, &key).map_err(|e| e.to_string())?;
        record(format!("Network priority removed for {exe}"));
        return Ok(());
    }
    let file = if exe.to_lowercase().ends_with(".exe") { exe.to_string() } else { format!("{exe}.exe") };
    for (n, v) in [
        ("Version", "1.0"),
        ("Application Name", file.as_str()),
        ("Protocol", "*"),
        ("Local Port", "*"),
        ("Local IP", "*"),
        ("Local IP Prefix Length", "*"),
        ("Remote Port", "*"),
        ("Remote IP", "*"),
        ("Remote IP Prefix Length", "*"),
        ("DSCP Value", "46"),
        ("Throttle Rate", "-1"),
    ] {
        reg::write(reg::Hive::Hklm, &key, n, &reg::Val::Str(v.into())).map_err(|e| e.to_string())?;
    }
    // home PCs are not on a domain: without this Windows ignores QoS policies
    if Settings::get("qos_nla_bk", "").is_empty() {
        let cur = reg::read_string(reg::Hive::Hklm, QOS_NLA, "Do not use NLA");
        Settings::set("qos_nla_bk", &cur.map(|v| format!("V:{v}")).unwrap_or_else(|| "ABSENT".into()));
    }
    reg::write(reg::Hive::Hklm, QOS_NLA, "Do not use NLA", &reg::Val::Str("1".into())).map_err(|e| e.to_string())?;
    record(format!("Network priority (DSCP 46) set for {exe}"));
    Ok(())
}

/// Removes every DSCP policy this app made and puts the NLA switch back.
pub fn reset_qos() -> usize {
    let mut n = 0;
    for k in reg::subkeys(reg::Hive::Hklm, QOS) {
        if k.starts_with("IXC Ignite ") && reg::delete_key(reg::Hive::Hklm, &format!(r"{QOS}\{k}")).is_ok() {
            n += 1;
        }
    }
    let bk = Settings::get("qos_nla_bk", "");
    if !bk.is_empty() {
        let _ = if bk == "ABSENT" { reg::delete(reg::Hive::Hklm, QOS_NLA, "Do not use NLA") } else { reg::write(reg::Hive::Hklm, QOS_NLA, "Do not use NLA", &reg::Val::Str(bk.trim_start_matches("V:").into())) };
        Settings::set("qos_nla_bk", "");
    }
    n
}

// ------------------------------------------------------------------ refresh rate

/// A warning when the main screen runs below the highest refresh rate it offers at its resolution.
pub fn refresh_warning() -> Option<String> {
    let (w, h, hz, max) = crate::ops::display_mode()?;
    if max > hz && hz > 0 {
        Some(format!("Your main screen runs at {hz} Hz but supports {max} Hz at {w}x{h}. Set {max} Hz in Settings > System > Display > Advanced display: every frame shows sooner."))
    } else {
        None
    }
}

// ------------------------------------------------------------------ game settings presets (opt-in, backed up)

pub struct IniPreset {
    pub game: &'static str,
    pub title: &'static str,
    pub what: &'static str,
    /// path relative to %LOCALAPPDATA%; `*` matches one folder level
    pub rel: &'static str,
    pub section: &'static str,
    pub keys: &'static [(&'static str, &'static str)],
}

const UE_LOW: &[(&str, &str)] = &[
    ("sg.ResolutionQuality", "100"),
    ("sg.ViewDistanceQuality", "0"),
    ("sg.AntiAliasingQuality", "0"),
    ("sg.ShadowQuality", "0"),
    ("sg.PostProcessQuality", "0"),
    ("sg.TextureQuality", "0"),
    ("sg.EffectsQuality", "0"),
    ("sg.FoliageQuality", "0"),
    ("sg.ShadingQuality", "0"),
];

pub const INI_PRESETS: &[IniPreset] = &[
    IniPreset { game: "TslGame.exe", title: "PUBG: highest frame rate", what: "Sets every quality group to Very Low and keeps the render scale at 100 so players stay sharp. Same as picking Very Low in the game, written while the game is closed.", rel: r"TslGame\Saved\Config\WindowsNoEditor\GameUserSettings.ini", section: "ScalabilityGroups", keys: UE_LOW },
    IniPreset { game: "FortniteClient-Win64-Shipping.exe", title: "Fortnite: highest frame rate", what: "Sets every quality group to Low and keeps the 3D resolution at 100%. Use it together with Performance mode in the game.", rel: r"FortniteGame\Saved\Config\WindowsClient\GameUserSettings.ini", section: "ScalabilityGroups", keys: UE_LOW },
    IniPreset { game: "VALORANT-Win64-Shipping.exe", title: "VALORANT: highest frame rate", what: "Sets the quality groups to Low. VALORANT also keeps settings in your Riot account, so it can put your own choices back when you sign in; then pick Low in the game once.", rel: r"VALORANT\Saved\Config\*\Windows\GameUserSettings.ini", section: "ScalabilityGroups", keys: UE_LOW },
];

fn expand(rel: &str) -> Vec<std::path::PathBuf> {
    let base = std::path::PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default());
    let mut cur = vec![base];
    for part in rel.split('\\') {
        let mut next = vec![];
        for c in &cur {
            if part == "*" {
                if let Ok(rd) = std::fs::read_dir(c) {
                    next.extend(rd.flatten().filter(|e| e.path().is_dir()).map(|e| e.path()));
                }
            } else {
                next.push(c.join(part));
            }
        }
        cur = next;
    }
    cur.into_iter().filter(|p| p.is_file()).collect()
}

pub fn preset_files(p: &IniPreset) -> Vec<std::path::PathBuf> {
    expand(p.rel)
}

/// Sets key=value lines in one [section] of an ini text, adding missing keys, keeping everything else.
pub fn ini_set(text: &str, section: &str, keys: &[(&str, &str)]) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out: Vec<String> = vec![];
    let mut in_sec = false;
    let mut found_sec = false;
    let mut done: std::collections::HashSet<String> = Default::default();
    let flush = |out: &mut Vec<String>, done: &mut std::collections::HashSet<String>| {
        for (k, v) in keys {
            if !done.contains(&k.to_lowercase()) {
                out.push(format!("{k}={v}"));
                done.insert(k.to_lowercase());
            }
        }
    };
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            if in_sec {
                // insert missing keys before any blank lines at the end of the section
                let mut tail = vec![];
                while out.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
                    tail.push(out.pop().unwrap());
                }
                flush(&mut out, &mut done);
                out.extend(tail.into_iter().rev());
            }
            in_sec = t[1..t.len() - 1].eq_ignore_ascii_case(section);
            found_sec |= in_sec;
            out.push(line.to_string());
            continue;
        }
        if in_sec {
            if let Some((k, _)) = t.split_once('=') {
                if let Some((kk, v)) = keys.iter().find(|(kk, _)| kk.eq_ignore_ascii_case(k.trim())) {
                    out.push(format!("{kk}={v}"));
                    done.insert(kk.to_lowercase());
                    continue;
                }
            }
        }
        out.push(line.to_string());
    }
    if in_sec {
        flush(&mut out, &mut done);
    }
    if !found_sec {
        out.push(format!("[{section}]"));
        flush(&mut out, &mut done);
    }
    let mut s = out.join(nl);
    s.push_str(nl);
    s
}

fn backup_path(file: &std::path::Path) -> std::path::PathBuf {
    let name = file.to_string_lossy().replace([':', '\\', '/'], "_");
    crate::core::data_sub("game-settings-backups").join(format!("{name}.original"))
}

pub fn preset_applied(p: &IniPreset) -> bool {
    preset_files(p).iter().any(|f| backup_path(f).exists())
}

/// Writes the preset into every settings file of the game. The first original is kept for Reset.
pub fn apply_preset(p: &IniPreset) -> Result<usize, String> {
    if !crate::ops::pids_by_name(p.game).is_empty() {
        return Err("Close the game first: it writes its settings back when it exits.".into());
    }
    let files = preset_files(p);
    if files.is_empty() {
        return Err("The game's settings file was not found. Start the game once, close it, then try again.".into());
    }
    let mut n = 0;
    for f in &files {
        let text = std::fs::read_to_string(f).map_err(|e| e.to_string())?;
        let bk = backup_path(f);
        if !bk.exists() {
            std::fs::write(&bk, &text).map_err(|e| e.to_string())?;
        }
        let new = ini_set(&text, p.section, p.keys);
        // the file is left writable on purpose: the game must stay free to save your own later choices
        std::fs::write(f, new).map_err(|e| format!("{}: {e}", f.display()))?;
        n += 1;
    }
    record(format!("Game settings preset: {}", p.title));
    Ok(n)
}

pub fn reset_preset(p: &IniPreset) -> Result<usize, String> {
    let mut n = 0;
    for f in preset_files(p) {
        let bk = backup_path(&f);
        if bk.exists() {
            std::fs::copy(&bk, &f).map_err(|e| e.to_string())?;
            let _ = std::fs::remove_file(&bk);
            n += 1;
        }
    }
    if n > 0 {
        record(format!("Game settings put back: {}", p.title));
    }
    Ok(n)
}

pub fn reset_all_presets() -> usize {
    INI_PRESETS.iter().map(|p| reset_preset(p).unwrap_or_else(|e| {
        log_err("preset reset", e);
        0
    })).sum()
}

// ------------------------------------------------------------------ one game, best settings

/// Everything "Best for this game" does, in plain words, before it is done.
pub fn plan_for(exe: &str) -> Vec<String> {
    let mut l = vec![];
    let p = profile_for(exe);
    match p {
        Some(p) if p.ifeo_ok => l.push("CPU priority High and disk priority High, every time it starts (Windows per-program setting)".into()),
        Some(_) => l.push("No per-program priority setting (its anti-cheat dislikes them). Game Mode raises priority while it runs instead".into()),
        None => l.push("CPU priority High and disk priority High, every time it starts (Windows per-program setting)".into()),
    }
    l.push("Graphics preference: High performance GPU".into());
    l.push("Fullscreen optimizations off for this game".into());
    l.push("Network packets marked high priority (DSCP 46)".into());
    if let Some(p) = p {
        l.push(format!("Game Mode on Auto uses {} mode for it", p.mode));
        l.push(p.note.to_string());
    }
    l
}

/// Applies the best per-program settings for one game (priority, GPU, fullscreen, network). Returns problems (empty = all good).
pub fn best_for_game(exe: &str, paths: &[String]) -> Vec<String> {
    let mut e = crate::profiles::ProgEntry::new(exe);
    e.paths = paths.to_vec();
    let ifeo = profile_for(exe).map(|p| p.ifeo_ok).unwrap_or(true);
    let mut errs = crate::profiles::apply(&e, 3, 3, 2, true, ifeo, !paths.is_empty());
    if let Err(x) = set_qos(&e.exe, true) {
        errs.push(format!("Network priority: {x}"));
    }
    if errs.is_empty() {
        record(format!("Best settings for {}", e.exe));
    }
    errs
}

/// Puts one game's per-program settings and network priority back.
pub fn reset_game(exe: &str) -> Result<(), String> {
    let e = crate::profiles::ProgEntry::new(exe);
    if let Some(x) = crate::profiles::reset(&e) {
        return Err(x);
    }
    set_qos(&e.exe, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profiles_and_ini() {
        assert_eq!(profile_for("TslGame").unwrap().mode, "competitive");
        assert!(!profile_for("VALORANT-Win64-Shipping.exe").unwrap().ifeo_ok);
        assert_eq!(auto_mode_for(Some("GTA5.exe"), false), "heavy");
        assert_eq!(auto_mode_for(Some("TslGame.exe"), true), "streaming");
        assert_eq!(auto_mode_for(None, false), "competitive");
        let ini = "[/Script/X]\r\nA=1\r\n\r\n[ScalabilityGroups]\r\nsg.ShadowQuality=3\r\nsg.ResolutionQuality=80.000000\r\n\r\n[Other]\r\nB=2\r\n";
        let out = ini_set(ini, "ScalabilityGroups", UE_LOW);
        assert!(out.contains("sg.ShadowQuality=0\r\n"));
        assert!(out.contains("sg.ResolutionQuality=100\r\n"));
        assert!(out.contains("sg.FoliageQuality=0\r\n"));
        assert!(out.contains("[Other]\r\nB=2"));
        assert!(out.find("sg.FoliageQuality").unwrap() < out.find("[Other]").unwrap());
        let fresh = ini_set("", "ScalabilityGroups", &[("a", "1")]);
        assert_eq!(fresh, "[ScalabilityGroups]\na=1\n");
        let mut seen = std::collections::HashSet::new();
        assert!(PROFILES.iter().all(|p| seen.insert(p.exe.to_lowercase())));
    }
}
