//! Game Mode: one switch before you play (port of the GameMode engine in Feature_Game.cs).
//! Same settings keys as 1.x: gm_mode, gm_apps, gm_svcs, gm_purge, gm_gpu, gm_prio, gm_auto, gm_autostart,
//! gm_autostart_close, gm_obs_stream, gm_lasso_defer, gm_active, gm_last, gm_paused, gm_toast_bk.

use crate::core::{Settings, log_err, log_info, mb, reg};
use crate::ops::{self, Prio, svc};
use crate::sensors::Sample;
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[derive(Debug, Clone, Default)]
pub struct Mode {
    pub id: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub close_apps: bool,
    pub extra_apps: bool,
    pub pause_svcs: bool,
    pub all_svcs: bool,
    pub light_svcs: bool,
    pub purge: bool,
    pub gpu: bool,
    pub lower_bg: bool,
    pub quiet: bool,
    pub obs_up: bool,
    pub boost: bool,
}

pub struct SvcDef {
    pub name: &'static str,
    pub title: &'static str,
    pub why: &'static str,
    pub default_on: bool,
}

pub const GUARD: &[&str] = &[
    "explorer", "dwm", "winlogon", "csrss", "wininit", "services", "lsass", "svchost", "system", "smss", "fontdrvhost", "audiodg", "sihost", "taskhostw",
    "obs64", "obs32", "obs", "streamlabs obs", "streamlabs desktop", "tslgame", "valorant-win64-shipping", "vgc", "vgtray", "beservice", "easyanticheat",
    "processlasso", "processgovernor", "insightsservice", "ixc-pc-ready", "powershell", "powershell_ise", "pwsh", "cmd", "windowsterminal", "wt", "openconsole", "taskmgr", "mmc", "regedit",
    "discord", "discordptb", "discordcanary", "wavelink", "elgato", "streamdeck", "voicemeeter", "voicemeeterpro", "rtss", "msiafterburner", "radeonsoftware", "amdrsserv", "cncmd", "dllhost", "conhost",
    "ctfmon", "searchhost", "startmenuexperiencehost", "shellexperiencehost", "textinputhost", "runtimebroker", "applicationframehost", "securityhealthsystray", "claude",
];
pub const DEFAULT_APPS: &[&str] = &["chrome", "msedge", "brave", "firefox", "opera", "OneDrive", "Teams", "ms-teams", "Spotify", "Slack", "Skype", "Zoom", "Notion", "Dropbox"];
const HEAVY_EXTRA: &[&str] = &["Widgets", "PhoneExperienceHost", "Telegram", "WhatsApp"];
const LOWER_NAMES: &[&str] = &["steamwebhelper", "RiotClientServices", "RiotClientUx", "RiotClientUxRender", "EpicWebHelper", "EpicGamesLauncher", "chrome", "msedge", "brave", "firefox", "opera"];
const LIGHT_SVCS: &[&str] = &["DiagTrack", "WerSvc", "MapsBroker", "DoSvc"];
const OBS_NAMES: &[&str] = &["obs64", "obs32", "streamlabs desktop", "streamlabs obs"];
const NOT_GAME: &[&str] = &[
    "ExecPubg", "iigw_server", "BEService", "BEService_x64", "BEClient", "BEClient_x64", "vgc", "vgtray", "EasyAntiCheat", "EasyAntiCheat_EOS", "EasyAntiCheat_Launcher", "UnityCrashHandler64", "CrashReportClient",
];
pub const PURGE_BELOW_MB: f64 = 2048.0;
pub const RAM_WARN_USED_MB: f64 = 6144.0;
const TOAST_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\PushNotifications";

pub const SERVICES: &[SvcDef] = &[
    SvcDef { name: "WSearch", title: "Windows Search indexer", why: "Stops file indexing (disk and CPU use) while you play.", default_on: true },
    SvcDef { name: "SysMain", title: "SysMain (Superfetch)", why: "Stops background memory prefetching.", default_on: true },
    SvcDef { name: "DiagTrack", title: "Connected User Experiences and Telemetry", why: "Stops telemetry uploads.", default_on: true },
    SvcDef { name: "DoSvc", title: "Delivery Optimization", why: "Stops Windows sharing update files over your network.", default_on: true },
    SvcDef { name: "BITS", title: "Background Intelligent Transfer", why: "Stops background downloads that compete with your game's network traffic.", default_on: true },
    SvcDef { name: "wuauserv", title: "Windows Update", why: "Pauses update downloads until the session ends (it is started again afterwards).", default_on: false },
    SvcDef { name: "WerSvc", title: "Windows Error Reporting", why: "Stops crash-report uploads during play.", default_on: true },
    SvcDef { name: "MapsBroker", title: "Downloaded Maps Manager", why: "Rarely needed; stops map updates.", default_on: true },
    SvcDef { name: "Spooler", title: "Print Spooler", why: "Only pause this if you are not printing.", default_on: false },
];

pub fn modes() -> Vec<Mode> {
    vec![
        Mode { id: "auto", title: "Auto (best per game)", detail: "Picks the best mode for the game that starts: Competitive for shooters and esports games, Heavy games for big open worlds, Streaming whenever OBS is open. Each known game also gets its own notes and anti-cheat-safe handling.",
            close_apps: true, pause_svcs: true, purge: true, gpu: true, lower_bg: true, quiet: true, boost: true, ..Default::default() },
        Mode { id: "competitive", title: "Competitive", detail: "Everything that helps frame time and input: closes your chosen apps, pauses background services, frees memory, game to High priority and the fast GPU, launchers and browsers to Below Normal, notifications silenced.",
            close_apps: true, pause_svcs: true, purge: true, gpu: true, lower_bg: true, quiet: true, boost: true, ..Default::default() },
        Mode { id: "streaming", title: "Streaming", detail: "Keeps OBS and Discord safe: the game gets High priority, OBS gets Above Normal so the encoder is not starved, only light services are paused, nothing is purged mid-stream.",
            close_apps: true, light_svcs: true, gpu: true, lower_bg: true, quiet: true, obs_up: true, boost: true, ..Default::default() },
        Mode { id: "heavy", title: "Heavy games", detail: "Competitive plus more: closes extra background apps (Widgets, Phone Link, chat apps), pauses every optional service including Windows Update, and releases cached memory when RAM is low. For big open-world games on 16 GB.",
            close_apps: true, extra_apps: true, pause_svcs: true, all_svcs: true, purge: true, gpu: true, lower_bg: true, quiet: true, boost: true, ..Default::default() },
        Mode { id: "silent", title: "Silent / battery", detail: "Gentle: nothing is closed or boosted. Light services paused, launchers and browsers lowered, notifications silenced. Good on a laptop or when you want less heat and fan noise.",
            light_svcs: true, lower_bg: true, quiet: true, ..Default::default() },
        Mode { id: "custom", title: "Custom", detail: "Exactly the apps, services and options you choose below.", close_apps: true, pause_svcs: true, ..Default::default() },
    ]
}

pub fn is_guarded(n: &str) -> bool {
    GUARD.iter().any(|g| g.eq_ignore_ascii_case(n))
}

pub fn selected() -> Mode {
    let id = Settings::get("gm_mode", "auto");
    modes().into_iter().find(|m| m.id == id).unwrap_or_else(|| modes().remove(0))
}

pub fn effective(m: &Mode) -> Mode {
    if m.id != "custom" {
        return m.clone();
    }
    Mode {
        purge: Settings::get_bool("gm_purge", true),
        gpu: Settings::get_bool("gm_gpu", true),
        boost: Settings::get_bool("gm_prio", true),
        ..m.clone()
    }
}

fn split_list(v: &str) -> Vec<String> {
    v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

pub fn saved_apps() -> Vec<String> {
    match Settings::get_opt("gm_apps") {
        None => DEFAULT_APPS.iter().map(|s| s.to_string()).collect(),
        Some(v) => split_list(&v),
    }
}
pub fn save_apps(l: &[String]) {
    Settings::set("gm_apps", &l.join(","));
}
pub fn saved_svcs() -> Vec<String> {
    match Settings::get_opt("gm_svcs") {
        None => SERVICES.iter().filter(|s| s.default_on).map(|s| s.name.to_string()).collect(),
        Some(v) => split_list(&v),
    }
}
pub fn save_svcs(l: &[String]) {
    Settings::set("gm_svcs", &l.join(","));
}

pub fn apps_for(m: &Mode) -> Vec<String> {
    let mut l: Vec<String> = vec![];
    if m.close_apps {
        l.extend(saved_apps());
    }
    if m.extra_apps {
        for s in HEAVY_EXTRA {
            if !l.iter().any(|x| x.eq_ignore_ascii_case(s)) {
                l.push(s.to_string());
            }
        }
    }
    l.into_iter().filter(|x| !is_guarded(x)).collect()
}

pub fn svcs_for(m: &Mode) -> Vec<String> {
    let mut l: Vec<String> = if m.all_svcs {
        SERVICES.iter().filter(|s| s.name != "Spooler").map(|s| s.name.to_string()).collect()
    } else if m.pause_svcs {
        saved_svcs()
    } else if m.light_svcs {
        LIGHT_SVCS.iter().map(|s| s.to_string()).collect()
    } else {
        vec![]
    };
    let mut seen = HashSet::new();
    l.retain(|s| seen.insert(s.to_lowercase()));
    l
}

/// The plain list of what starting this mode will do.
pub fn describe(raw: &Mode) -> Vec<String> {
    let m = effective(raw);
    let mut l = vec![];
    let apps = apps_for(&m);
    if !apps.is_empty() {
        l.push(format!("Close: {}  (only the ones that are running)", apps.join(", ")));
    }
    let sv: Vec<String> = svcs_for(&m).into_iter().filter(|s| svc::exists(s)).collect();
    if !sv.is_empty() {
        l.push(format!("Pause services: {}  (started again when it ends)", sv.join(", ")));
    }
    if m.purge {
        l.push("Release cached memory only if free RAM is under 2 GB (skipped while OBS is running; open apps are never pushed out of RAM)".into());
    }
    if m.boost {
        l.push("Set the game's CPU priority to High (the game only, never anti-cheat)".into());
    }
    if m.obs_up {
        l.push("Set OBS to Above Normal priority".into());
    }
    if m.gpu {
        l.push("Set the game's Windows graphics preference to High performance".into());
    }
    if m.lower_bg {
        l.push("Lower Steam/Riot/Epic helpers and browsers to Below Normal priority".into());
    }
    if m.quiet {
        l.push("Turn app notification pop-ups off, back on afterwards".into());
    }
    if (m.id == "competitive" || m.id == "heavy") && Settings::get_bool("gm_obs_stream", true) {
        l.push("If OBS is open: switch to Streaming mode instead".into());
    }
    if Settings::get_bool("gm_lasso_defer", true) {
        l.push("If Process Lasso is running: leave all CPU priorities to it".into());
    }
    l.push(format!("Hold the finest system timer (0.5 ms) while you play{}", if crate::boost::global_timer_requests_on() { "" } else { "  (turn on Smart Tune > Honour game timer requests so Windows 11 passes it to the game)" }));
    if crate::boost::islc_on() {
        l.push(format!("Standby-memory cleaner: if free RAM drops under {} during the game, release cached memory (at most once a minute, never while OBS runs)", mb(crate::boost::islc_threshold_mb())));
    }
    if Settings::get_bool("gm_dscp", true) {
        l.push("Mark the game's network packets high priority (DSCP 46) so routers that honour it send them first".into());
    }
    l.push("Warn if your screen is not running at its highest refresh rate".into());
    l.push(format!("Check RAM before the game and name the biggest apps if more than {} is in use", mb(RAM_WARN_USED_MB)));
    l.push("Log RAM every 30 seconds and add it to the session report".into());
    l
}

pub fn is_not_the_game(n: &str) -> bool {
    if n.is_empty() || NOT_GAME.iter().any(|x| x.eq_ignore_ascii_case(n)) || crate::profiles::is_protected(&format!("{n}.exe")) {
        return true;
    }
    let l = n.to_lowercase();
    l.ends_with("_be") || l.ends_with("_zk") || l.ends_with("_eac") || l.contains("anticheat") || l.contains("battleye")
}

/// Helper programs inside a game folder that are not the game itself.
pub fn is_helper_name(n: &str) -> bool {
    let l = n.to_lowercase();
    ["crash", "launcher", "setup", "redist", "unins", "easyanticheat", "beservice", "helper"].iter().any(|k| l.contains(k))
}

pub fn obs_running() -> bool {
    ops::any_running(OBS_NAMES)
}
pub fn lasso_running() -> bool {
    ops::any_running(&["ProcessLasso", "ProcessGovernor"])
}
fn lasso_defers() -> bool {
    Settings::get_bool("gm_lasso_defer", true) && lasso_running()
}
fn avail_mb() -> f64 {
    crate::win::memory_mb().1
}

// ------------------------------------------------------------------ state

#[derive(Debug, Clone)]
pub struct Detected {
    pub name: String,
    pub path: String,
    pub pid: u32,
    pub at: chrono::DateTime<chrono::Local>,
}

#[derive(Default)]
struct State {
    active: bool,
    since: Option<chrono::DateTime<chrono::Local>>,
    summary: String,
    run: Option<Mode>,
    live: HashMap<u32, Detected>,
    seen: HashSet<u32>,
    saw_game: bool,
    boosted: HashSet<u32>,
    closed: Vec<String>,
    stopped: Vec<String>,
    freed_mb: f64,
    peak_name: String,
    peak: [f64; 4],
    ram_warn: String,
    start_used: f64,
    sum_used: f64,
    peak_used: f64,
    total_mb: f64,
    n_used: u32,
    app_peak: HashMap<String, f64>,
    last_csv: Option<Instant>,
    csv: String,
    detector_note: String,
    watcher: bool,
}

fn st() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(State { detector_note: "starting".into(), ..Default::default() }))
}
fn mode_lock() -> &'static Mutex<()> {
    static L: OnceLock<Mutex<()>> = OnceLock::new();
    L.get_or_init(|| Mutex::new(()))
}
fn feed() -> &'static Mutex<Vec<String>> {
    static F: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    F.get_or_init(|| Mutex::new(vec![]))
}

pub fn say(msg: impl AsRef<str>) {
    let line = format!("{}   {}", chrono::Local::now().format("%H:%M:%S"), msg.as_ref());
    if let Ok(mut f) = feed().lock() {
        f.push(line);
        if f.len() > 300 {
            f.drain(0..100);
        }
    }
    log_info(format!("GameMode: {}", msg.as_ref()));
}

pub fn feed_text(max: usize) -> String {
    let f = feed().lock().map(|f| f.clone()).unwrap_or_default();
    let s = f.len().saturating_sub(max);
    f[s..].join("\n")
}
pub fn feed_count() -> usize {
    feed().lock().map(|f| f.len()).unwrap_or(0)
}

pub fn active() -> bool {
    st().lock().map(|s| s.active).unwrap_or(false)
}
pub fn since() -> Option<chrono::DateTime<chrono::Local>> {
    st().lock().ok().and_then(|s| s.since)
}
pub fn summary() -> String {
    st().lock().map(|s| s.summary.clone()).unwrap_or_default()
}
pub fn last_report() -> String {
    Settings::get("gm_last", "").replace("\\n", "\n")
}
pub fn detector_note() -> String {
    st().lock().map(|s| s.detector_note.clone()).unwrap_or_default()
}
pub fn current_game() -> Option<Detected> {
    st().lock().ok().and_then(|s| s.live.values().max_by_key(|d| d.at).cloned())
}
pub fn live_count() -> usize {
    st().lock().map(|s| s.live.len()).unwrap_or(0)
}

/// Starts the background game detector (a scan every second; every new process is checked once).
pub fn start_watcher() {
    {
        let Ok(mut s) = st().lock() else { return };
        if s.watcher {
            return;
        }
        s.watcher = true;
        s.detector_note = "1 second scan".into();
    }
    std::thread::Builder::new()
        .name("ixc-game-detect".into())
        .spawn(|| {
            let mut gone_ticks = 0;
            loop {
                let snap = ops::snapshot();
                let alive: HashSet<u32> = snap.iter().map(|(p, _)| *p).collect();
                for (pid, name) in &snap {
                    let new = st().lock().map(|s| !s.seen.contains(pid)).unwrap_or(false);
                    if new {
                        inspect(*pid, name);
                    }
                }
                let gone: Vec<Detected> = {
                    let mut s = st().lock().unwrap();
                    let g: Vec<Detected> = s.live.values().filter(|d| !alive.contains(&d.pid)).cloned().collect();
                    for d in &g {
                        s.live.remove(&d.pid);
                    }
                    s.seen.retain(|p| alive.contains(p));
                    g
                };
                for d in &gone {
                    let secs = (chrono::Local::now() - d.at).num_seconds().max(0);
                    say(format!("Game closed: {} (ran {:02}:{:02}:{:02})", d.name, secs / 3600, secs / 60 % 60, secs % 60));
                }
                let (act, live, saw) = st().lock().map(|s| (s.active, s.live.len(), s.saw_game)).unwrap_or((false, 1, false));
                if act && live == 0 && saw && Settings::get_bool("gm_auto", true) {
                    gone_ticks += 1;
                    if gone_ticks == 1 {
                        say("No game is running. Ending Game Boost in 6 seconds unless a game starts again.");
                    }
                    if gone_ticks >= 6 {
                        gone_ticks = 0;
                        end();
                    }
                } else {
                    gone_ticks = 0;
                }
                std::thread::sleep(std::time::Duration::from_millis(if live > 0 { 2000 } else { 1000 }));
            }
        })
        .ok();
}

fn inspect(pid: u32, exe: &str) {
    {
        let Ok(mut s) = st().lock() else { return };
        if !s.seen.insert(pid) {
            return;
        }
    }
    let n = exe.strip_suffix(".exe").or_else(|| exe.strip_suffix(".EXE")).unwrap_or(exe);
    if n.is_empty() || is_not_the_game(n) {
        return;
    }
    let mut game = crate::sensors::is_game_name(n);
    let path;
    if !game {
        if ["svchost", "conhost", "System"].iter().any(|x| x.eq_ignore_ascii_case(n)) {
            return;
        }
        path = ops::proc_path(pid).unwrap_or_default();
        game = !path.is_empty() && crate::games::is_game_path(&path) && !is_helper_name(n);
    } else {
        path = ops::proc_path(pid).unwrap_or_default();
    }
    if !game {
        return;
    }
    let d = Detected { name: n.to_string(), pid, path: path.clone(), at: chrono::Local::now() };
    let act = {
        let mut s = st().lock().unwrap();
        s.live.insert(pid, d.clone());
        s.saw_game = true;
        s.active
    };
    say(format!("Detected game: {} (process {}{})", n, pid, if path.is_empty() { String::new() } else { format!(", {path}") }));
    if act {
        apply_to_game(&d);
    } else if Settings::get_bool("gm_autostart", false) {
        say(format!("Auto-start is on: starting {} mode", selected().title));
        std::thread::spawn(|| {
            start(true);
        });
    }
}

/// After a crash or power cut: start services that a session paused, and put notifications back.
pub fn restore_if_left_over() {
    let left = Settings::get("gm_paused", "");
    if !left.is_empty() && !active() {
        for s in split_list(&left) {
            svc::start(&s, 30000);
        }
        Settings::set("gm_paused", "");
        log_info(format!("Restored leftover paused services: {left}"));
    }
    restore_toast();
    if Settings::get_bool("gm_active", false) && !active() {
        Settings::set_bool("gm_active", false);
    }
}

fn quiet_on() {
    let cur = reg::read(reg::Hive::Hkcu, TOAST_KEY, "ToastEnabled").and_then(|v| v.as_i64());
    if Settings::get("gm_toast_bk", "").is_empty() {
        Settings::set("gm_toast_bk", &cur.map(|v| format!("V:{v}")).unwrap_or_else(|| "ABSENT".into()));
    }
    match reg::write(reg::Hive::Hkcu, TOAST_KEY, "ToastEnabled", &reg::Val::Dword(0)) {
        Ok(_) => say(format!("Notifications: pop-ups turned off (was {})", match cur {
            None => "default on",
            Some(0) => "off",
            _ => "on",
        })),
        Err(e) => say(format!("Notifications: could not change ({e})")),
    }
}

fn restore_toast() {
    let bk = Settings::get("gm_toast_bk", "");
    if bk.is_empty() {
        return;
    }
    let r = if bk == "ABSENT" {
        reg::delete(reg::Hive::Hkcu, TOAST_KEY, "ToastEnabled")
    } else {
        reg::write(reg::Hive::Hkcu, TOAST_KEY, "ToastEnabled", &reg::Val::Dword(bk.trim_start_matches("V:").parse().unwrap_or(1)))
    };
    match r {
        Ok(_) => {
            Settings::set("gm_toast_bk", "");
            say("Notifications: put back to how they were");
        }
        Err(e) => say(format!("Notifications: could not restore ({e})")),
    }
}

/// Top apps by private memory, grouped by name: "brave 2.4 GB".
pub fn top_apps(n: usize) -> Vec<String> {
    let mut m: HashMap<String, f64> = HashMap::new();
    for (pid, exe) in ops::snapshot() {
        let name = exe.strip_suffix(".exe").unwrap_or(&exe).to_string();
        if pid == 0 || ["Idle", "System", "Memory Compression", "Registry", "[System Process]"].contains(&name.as_str()) {
            continue;
        }
        if let Some((private, _)) = ops::proc_memory(pid) {
            *m.entry(name).or_default() += private as f64 / 1048576.0;
        }
    }
    let mut v: Vec<(String, f64)> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.into_iter().take(n).map(|(k, x)| format!("{k} {}", mb(x))).collect()
}

fn ram_check(s: &mut State) {
    s.ram_warn.clear();
    let (total, avail) = crate::win::memory_mb();
    if total <= 0.0 {
        return;
    }
    let used = total - avail;
    s.start_used = used;
    if used < RAM_WARN_USED_MB {
        say(format!("RAM: {} of {} in use before the game, that is fine", mb(used), mb(total)));
        return;
    }
    s.ram_warn = format!("High RAM before the game: {} of {} in use. Biggest: {}", mb(used), mb(total), top_apps(5).join(", "));
    say(format!("WARNING  {}. Close what you do not need for this session.", s.ram_warn));
}

fn session_begin(s: &mut State) {
    s.app_peak.clear();
    s.start_used = 0.0;
    s.sum_used = 0.0;
    s.peak_used = 0.0;
    s.total_mb = 0.0;
    s.n_used = 0;
    s.last_csv = None;
    let p = crate::core::data_sub("sessions").join(format!("session-{}.csv", chrono::Local::now().format("%Y%m%d-%H%M%S")));
    s.csv = match std::fs::write(&p, "time,ram_used_mb,ram_total_mb,game,game_ram_mb,top1,top1_mb,top2,top2_mb,top3,top3_mb\r\n") {
        Ok(_) => p.to_string_lossy().to_string(),
        Err(e) => {
            log_err("session csv", e);
            String::new()
        }
    };
}

fn csv_name(s: &str) -> String {
    s.replace(',', " ").replace('"', "")
}

/// Called with every monitor sample while Game Mode is on: RAM log and the game's peak numbers.
pub fn tick(sm: &Sample) {
    if active() && sm.ram_total_mb > 0.0 {
        if let Some(freed) = crate::boost::standby_tick(sm.ram_total_mb - sm.ram_used_mb) {
            say(format!("Memory: free RAM ran low, released {} of cached memory", mb(freed)));
        }
    }
    let Ok(mut s) = st().lock() else { return };
    if !s.active || sm.ram_total_mb <= 0.0 {
        return;
    }
    s.total_mb = sm.ram_total_mb;
    s.sum_used += sm.ram_used_mb;
    s.n_used += 1;
    s.peak_used = s.peak_used.max(sm.ram_used_mb);
    for r in &sm.rows {
        let e = s.app_peak.entry(r.name.clone()).or_insert(0.0);
        *e = e.max(r.ram_mb);
    }
    let game = sm.rows.iter().filter(|r| r.is_game).max_by(|a, b| (a.gpu + a.cpu).total_cmp(&(b.gpu + b.cpu)));
    let due = s.last_csv.map(|t| t.elapsed().as_secs() >= 30).unwrap_or(true);
    if !s.csv.is_empty() && due {
        s.last_csv = Some(Instant::now());
        let gr = sm.rows.iter().filter(|r| r.is_game).max_by(|a, b| a.ram_mb.total_cmp(&b.ram_mb));
        let mut top: Vec<_> = sm.rows.iter().filter(|r| !r.is_game).collect();
        top.sort_by(|a, b| b.ram_mb.total_cmp(&a.ram_mb));
        let mut line = format!("{},{:.0},{:.0},{},{}", chrono::Local::now().format("%H:%M:%S"), sm.ram_used_mb, sm.ram_total_mb, gr.map(|g| csv_name(&g.name)).unwrap_or_default(), gr.map(|g| format!("{:.0}", g.ram_mb)).unwrap_or_default());
        for i in 0..3 {
            match top.get(i) {
                Some(t) => line += &format!(",{},{:.0}", csv_name(&t.name), t.ram_mb),
                None => line += ",,",
            }
        }
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(&s.csv) {
            let _ = write!(f, "{line}\r\n");
        }
    }
    if let Some(g) = game {
        if s.peak_name != g.name {
            s.peak_name = g.name.clone();
            s.peak = [0.0; 4];
        }
        s.peak[0] = s.peak[0].max(g.cpu);
        s.peak[1] = s.peak[1].max(g.gpu);
        s.peak[2] = s.peak[2].max(g.ram_mb);
        s.peak[3] = s.peak[3].max(g.vram_mb);
    }
}

fn close_app(name: &str) -> Option<bool> {
    let pids = ops::pids_by_name(name);
    if pids.is_empty() {
        return None;
    }
    let mbs: f64 = pids.iter().filter_map(|p| ops::proc_memory(*p)).map(|(_, ws)| ws as f64 / 1048576.0).sum();
    say(format!("Closing {} ({} process{}, {})", name, pids.len(), if pids.len() == 1 { "" } else { "es" }, mb(mbs)));
    ops::ask_close(&pids);
    for _ in 0..8 {
        std::thread::sleep(std::time::Duration::from_millis(250));
        if pids.iter().all(|p| !ops::alive(*p)) {
            break;
        }
    }
    let mut forced = false;
    for p in &pids {
        if ops::alive(*p) && ops::kill(*p) {
            forced = true;
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(150));
    let still = !ops::pids_by_name(name).is_empty();
    if still {
        say(format!("   {name} is still running (it may restart itself)"));
        Some(false)
    } else {
        say(format!("   closed{}", if forced { " (had to force it)" } else { "" }));
        Some(true)
    }
}

pub fn start(auto: bool) -> String {
    let _g = mode_lock().lock().unwrap_or_else(|e| e.into_inner());
    if active() {
        return "Game Boost is already on.".into();
    }
    let mut m = effective(&selected());
    if m.id == "auto" {
        let game = current_game().map(|d| d.name);
        let id = crate::boost::auto_mode_for(game.as_deref(), obs_running() && Settings::get_bool("gm_obs_stream", true));
        let picked = modes().into_iter().find(|x| x.id == id).unwrap();
        say(format!("Auto: {} mode{}", picked.title, game.map(|g| format!(" for {g}")).unwrap_or_else(|| " (no game running yet)".into())));
        m = picked;
    }
    if (m.id == "competitive" || m.id == "heavy") && Settings::get_bool("gm_obs_stream", true) && obs_running() {
        say(format!("OBS is running, so Streaming mode is used instead of {} (nothing is purged, OBS gets Above Normal)", m.title));
        m = modes().into_iter().find(|x| x.id == "streaming").unwrap();
    }
    say(format!("Starting {} mode{}", m.title, if auto { " (auto-start: a game was detected)" } else { "" }));
    {
        let mut s = st().lock().unwrap();
        s.run = Some(m.clone());
        s.closed.clear();
        s.stopped.clear();
        s.boosted.clear();
        s.freed_mb = 0.0;
        s.peak_name.clear();
        s.peak = [0.0; 4];
        session_begin(&mut s);
        ram_check(&mut s);
    }
    let lasso = lasso_defers();
    if lasso {
        say("Process Lasso is running: CPU priorities (game, OBS, browsers) are left to it so the two tools do not fight");
    }
    let mut to_close = apps_for(&m);
    if auto && !to_close.is_empty() && !Settings::get_bool("gm_autostart_close", false) {
        say("Auto-start: no apps are closed (turn on 'Close apps when auto-started' to allow it)");
        to_close.clear();
    }
    let mut closed = vec![];
    for name in &to_close {
        if close_app(name) == Some(true) {
            closed.push(name.clone());
        }
    }
    let mut stopped = vec![];
    for sv in svcs_for(&m) {
        if !svc::running(&sv) {
            continue;
        }
        say(format!("Pausing service {sv}"));
        if svc::stop(&sv, 30000) {
            stopped.push(sv);
            say("   stopped");
        } else {
            say("   could not stop it (Windows keeps it running)");
        }
    }
    Settings::set("gm_paused", &stopped.join(","));
    let mut freed = 0.0;
    if m.purge {
        let avail = avail_mb();
        if obs_running() {
            say("Memory: left alone because OBS is running (clearing memory mid-stream can cause dropped frames)");
        } else if avail >= PURGE_BELOW_MB {
            say(format!("Memory: left alone, {} is already free (only cleared below {})", mb(avail), mb(PURGE_BELOW_MB)));
        } else {
            let r = ops::memory_command(4);
            freed = (avail_mb() - avail).max(0.0);
            if r == 0 {
                say(format!("Memory: released standby cache because free RAM was low. Free RAM went up by {}", mb(freed)));
            } else {
                say(format!("Memory: Windows refused to release the standby cache (status 0x{r:08X})"));
            }
        }
    }
    if m.lower_bg && lasso {
        say("Priority: launchers and browsers left to Process Lasso");
    } else if m.lower_bg {
        let mut n = 0;
        for name in LOWER_NAMES {
            for p in ops::pids_by_name(name) {
                if ops::get_priority(p) != Prio::BelowNormal && ops::set_priority(p, Prio::BelowNormal) == Prio::BelowNormal {
                    n += 1;
                }
            }
        }
        say(if n > 0 { format!("Priority: lowered {n} launcher/browser processes to Below Normal") } else { "Priority: no launcher or browser processes needed lowering".into() });
    }
    if m.obs_up && lasso {
        say("Priority: OBS left to Process Lasso");
    } else if m.obs_up {
        let mut n = 0;
        for name in ["obs64", "obs32", "streamlabs desktop"] {
            for p in ops::pids_by_name(name) {
                if ops::set_priority(p, Prio::AboveNormal) == Prio::AboveNormal {
                    n += 1;
                }
            }
        }
        say(if n > 0 { "Priority: OBS set to Above Normal" } else { "OBS is not running (it will not be touched later either)" });
    }
    if m.quiet {
        quiet_on();
    }
    match crate::boost::hold_timer(true) {
        Some(ms) => say(format!("Timer: system timer held at {ms:.2} ms while Game Boost is on{}", if crate::boost::global_timer_requests_on() { "" } else { " (Windows 11 keeps it for this app only until 'Honour game timer requests' is on in Smart Tune)" })),
        None => say("Timer: Windows did not accept the finer timer request"),
    }
    if let Some(w) = crate::boost::refresh_warning() {
        say(format!("Screen: {w}"));
    }
    let summary = {
        let mut s = st().lock().unwrap();
        s.closed = closed;
        s.stopped = stopped.clone();
        s.freed_mb = freed;
        s.active = true;
        s.since = Some(chrono::Local::now());
        s.summary = format!(
            "Closed {} app{}, paused {} service{}{}.{}",
            s.closed.len(),
            if s.closed.len() == 1 { "" } else { "s" },
            stopped.len(),
            if stopped.len() == 1 { "" } else { "s" },
            if freed > 0.0 { format!(", freed {} of RAM", mb(freed)) } else { String::new() },
            if s.ram_warn.is_empty() { String::new() } else { format!("  {}.", s.ram_warn) }
        );
        s.summary.clone()
    };
    Settings::set_bool("gm_active", true);
    say(format!("Game Boost is on. {summary}"));
    match current_game() {
        Some(d) => apply_to_game(&d),
        None => say("Waiting for a game to start..."),
    }
    summary
}

fn apply_to_game(d: &Detected) {
    let m = st().lock().ok().and_then(|s| s.run.clone()).unwrap_or_else(|| effective(&selected()));
    if is_not_the_game(&d.name) {
        say(format!("Skipped {}: anti-cheat or helper, never changed", d.name));
        return;
    }
    {
        let Ok(mut s) = st().lock() else { return };
        if !s.boosted.insert(d.pid) {
            return;
        }
    }
    if m.boost && lasso_defers() {
        say(format!("Priority: {} left to Process Lasso", d.name));
    } else if m.boost {
        let (mut ok, mut back) = (0, Prio::Unknown);
        for p in ops::pids_by_name(&d.name) {
            back = ops::set_priority(p, Prio::High);
            if back == Prio::High {
                ok += 1;
            }
        }
        say(if ok > 0 { format!("Priority: {} set to High (read back: {})", d.name, back.name()) } else { format!("Priority: could not change {} (Windows refused)", d.name) });
    }
    if Settings::get_bool("gm_dscp", true) && !crate::boost::qos_on(&d.name) {
        match crate::boost::set_qos(&d.name, true) {
            Ok(_) => say(format!("Network: {} packets marked high priority (DSCP 46). This Windows setting stays; Reset on the Game Boost page removes it", d.name)),
            Err(e) => say(format!("Network: could not set priority ({e})")),
        }
    }
    if m.gpu && !d.path.is_empty() {
        let key = r"Software\Microsoft\DirectX\UserGpuPreferences";
        match reg::read(reg::Hive::Hkcu, key, &d.path) {
            None => match reg::write(reg::Hive::Hkcu, key, &d.path, &reg::Val::Str("GpuPreference=2;".into())) {
                Ok(_) => say(format!("Graphics: {} set to High performance GPU (this Windows setting stays after the game closes)", d.name)),
                Err(e) => say(format!("Graphics: could not set GPU preference ({e})")),
            },
            Some(v) => say(format!("Graphics: {} already has a GPU preference ({}), left as it is", d.name, v.to_text())),
        }
    }
}

fn hms(secs: i64) -> String {
    format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}

pub fn end() -> String {
    let _g = mode_lock().lock().unwrap_or_else(|e| e.into_inner());
    if !active() {
        return "Game Boost is off.".into();
    }
    say("Ending Game Boost");
    let mut n = 0;
    let mut not_back = vec![];
    for s in split_list(&Settings::get("gm_paused", "")) {
        let up = svc::start(&s, 30000);
        say(format!("Service {}{}", s, if up { " started again" } else { " could not be started (it will start on demand)" }));
        if up {
            n += 1;
        } else {
            not_back.push(s);
        }
    }
    Settings::set("gm_paused", "");
    restore_toast();
    crate::boost::hold_timer(false);
    let mut s = st().lock().unwrap();
    let since = s.since.unwrap_or_else(chrono::Local::now);
    let dur = (chrono::Local::now() - since).num_seconds().max(0);
    let title = s.run.as_ref().map(|m| m.title).unwrap_or("Game Boost");
    let mut r = String::new();
    r += &format!("Last session: {}, {} mode, lasted {}\n", since.format("%d %b %H:%M"), title, hms(dur));
    r += &if s.peak_name.is_empty() {
        "No game was detected during this session.\n".to_string()
    } else {
        format!(
            "Game: {}  -  peak CPU {:.0}%, peak GPU {:.0}%, peak RAM {}{} (measured while it ran)\n",
            s.peak_name,
            s.peak[0],
            s.peak[1],
            mb(s.peak[2]),
            if s.peak[3] > 1.0 { format!(", peak VRAM {}", mb(s.peak[3])) } else { String::new() }
        )
    };
    r += &format!("Closed: {}\n", if s.closed.is_empty() { "nothing".into() } else { s.closed.join(", ") });
    r += &format!(
        "Paused services: {}\n",
        if s.stopped.is_empty() {
            "none".into()
        } else {
            format!(
                "{}{}",
                s.stopped.join(", "),
                if not_back.is_empty() { "  (all started again)".into() } else { format!("  (not running again: {}, Windows starts them when needed)", not_back.join(", ")) }
            )
        }
    );
    if s.n_used > 0 {
        r += &format!("RAM during session: at start {}, average {}, peak {} of {}\n", mb(s.start_used), mb(s.sum_used / s.n_used as f64), mb(s.peak_used), mb(s.total_mb));
    }
    let mut big: Vec<(&String, &f64)> = s.app_peak.iter().collect();
    big.sort_by(|a, b| b.1.total_cmp(a.1));
    if !big.is_empty() {
        r += &format!("Biggest apps (peak RAM): {}\n", big.iter().take(6).map(|(k, v)| format!("{k} {}", mb(**v))).collect::<Vec<_>>().join(", "));
    }
    if !s.ram_warn.is_empty() {
        r += &format!("{}\n", s.ram_warn);
    }
    if !s.csv.is_empty() {
        r += &format!("RAM every 30 s: {}\n", s.csv);
    }
    r += &format!("RAM freed at start: {}", if s.freed_mb > 0.0 { mb(s.freed_mb) } else { "n/a".into() });
    Settings::set("gm_last", &r.replace('\n', "\\n"));
    if !s.csv.is_empty() {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(&s.csv) {
            let _ = write!(f, "# {}\r\n", r.replace('\n', "\r\n# "));
        }
    }
    s.active = false;
    s.saw_game = false;
    s.summary = format!(
        "Restored {} service{}{}.",
        n,
        if n == 1 { "" } else { "s" },
        if not_back.is_empty() { String::new() } else { format!(", {} not running yet ({})", not_back.len(), not_back.join(", ")) }
    );
    let summary = s.summary.clone();
    drop(s);
    Settings::set_bool("gm_active", false);
    say(format!("Game Boost is off. {summary}"));
    summary
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modes_and_rules_match_the_old_version() {
        let ms = modes();
        assert_eq!(ms.len(), 6);
        let heavy = ms.iter().find(|m| m.id == "heavy").unwrap();
        let sv = svcs_for(heavy);
        assert!(sv.contains(&"wuauserv".to_string()) && !sv.contains(&"Spooler".to_string()));
        let silent = ms.iter().find(|m| m.id == "silent").unwrap();
        assert_eq!(svcs_for(silent), vec!["DiagTrack", "WerSvc", "MapsBroker", "DoSvc"]);
        assert!(apps_for(silent).is_empty());
        assert!(is_not_the_game("TslGame_BE"));
        assert!(is_not_the_game("ExecPubg"));
        assert!(is_not_the_game("EasyAntiCheat_EOS"));
        assert!(!is_not_the_game("TslGame"));
        assert!(is_guarded("Discord") && is_guarded("OBS64"));
        assert!(is_helper_name("UnityCrashHandler64") && is_helper_name("EpicGamesLauncher"));
        assert!(!is_helper_name("TslGame"));
    }
}
