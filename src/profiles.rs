//! App Profiles: CPU priority, disk priority, graphics card, fullscreen optimizations and DPI per program,
//! written into Windows itself (port of ProfileEngine in Feature_Profiles.cs and Feature_ProfExtras.cs).
//! Originals are kept in profile-originals.tsv (same file and format as 1.x) and `dpi0|<path>` settings.

use crate::core::reg::{self, Hive, Val};
use crate::core::{self, Settings, log_err};
use regex::Regex;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::Mutex;

pub const IFEO_ROOT: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options";
pub const GPU_KEY: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";
pub const LAYER_KEY: &str = r"Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers";
pub const FSO_FLAG: &str = "DISABLEDXMAXIMIZEDWINDOWEDMODE";

pub const CPU_TEXT: &[&str] = &["Not set", "Low", "Below normal", "Normal", "Above normal", "High"];
pub const CPU_VALS: &[i32] = &[-1, 1, 5, 2, 6, 3];
pub const IO_TEXT: &[&str] = &["Not set", "Low", "Normal", "High"];
pub const IO_VALS: &[i32] = &[-1, 1, 2, 3];
pub const GPU_TEXT: &[&str] = &["Not set", "Power saving", "High performance"];
pub const GPU_VALS: &[i32] = &[-1, 1, 2];
pub const DPI_TEXT: &[&str] = &["Not set", "Application", "System", "System (Enhanced)"];

const PROTECTED: &[&str] = &[
    "vgc.exe", "vgtray.exe", "beservice.exe", "beservice_x64.exe", "bedaisy.exe", "beclient.exe", "beclient_x64.exe", "easyanticheat.exe", "easyanticheat_eos.exe", "easyanticheat_launcher.exe", "faceit.exe", "esea.exe",
    "tslgame_be.exe", "tslgame_zk.exe", "tslgame_eac.exe", // PUBG: BattlEye launcher and PUBG's own anti-cheat
    "system", "smss.exe", "csrss.exe", "wininit.exe", "winlogon.exe", "services.exe", "lsass.exe", "svchost.exe", "dwm.exe", "msmpeng.exe", "nissrv.exe",
    "securityhealthservice.exe", "explorer.exe", "taskmgr.exe", "audiodg.exe", "vanguard.exe",
];
/// Riot games protected by Vanguard, which watches the IFEO registry area.
const NO_IFEO: &[&str] = &["valorant-win64-shipping.exe", "valorant.exe", "riotclientservices.exe", "riotclientux.exe", "riotclientuxrender.exe", "leagueclient.exe", "league of legends.exe"];

pub fn is_protected(exe: &str) -> bool {
    PROTECTED.contains(&exe.to_lowercase().as_str())
}
pub fn ifeo_blocked(exe: &str) -> bool {
    NO_IFEO.contains(&exe.to_lowercase().as_str())
}

pub fn cpu_label(v: i32) -> &'static str {
    CPU_VALS.iter().position(|x| *x == v).map(|i| CPU_TEXT[i]).unwrap_or("Not set")
}
pub fn io_label(v: i32) -> &'static str {
    match v {
        0 => "Very low",
        _ => IO_VALS.iter().position(|x| *x == v).map(|i| IO_TEXT[i]).unwrap_or("Not set"),
    }
}
pub fn gpu_label(v: i32) -> &'static str {
    GPU_VALS.iter().position(|x| *x == v).map(|i| GPU_TEXT[i]).unwrap_or("Not set")
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProgState {
    /// IFEO CpuPriorityClass: 1 low, 2 normal, 3 high, 5 below normal, 6 above normal
    pub cpu: i32,
    /// IFEO IoPriority: 0 very low, 1 low, 2 normal, 3 high
    pub io: i32,
    /// UserGpuPreferences: 1 power saving, 2 high performance
    pub gpu: i32,
    pub gpu_raw: String,
    /// fullscreen optimizations switched off
    pub fso: bool,
    /// the same flag set for all users
    pub fso_machine: bool,
    pub dpi: i32,
}

impl ProgState {
    pub fn any(&self) -> bool {
        self.cpu >= 0 || self.io >= 0 || self.gpu >= 0 || self.fso || self.fso_machine || self.dpi > 0
    }
}

#[derive(Debug, Clone, Default)]
pub struct ProgEntry {
    pub exe: String,
    pub paths: Vec<String>,
    pub owners: Vec<String>,
    /// Game | App | Running | Set
    pub kind: String,
    pub running: bool,
    pub st: ProgState,
}

impl ProgEntry {
    pub fn new(exe: &str) -> Self {
        ProgEntry { exe: norm_exe(exe), kind: "App".into(), st: ProgState { cpu: -1, io: -1, gpu: -1, ..Default::default() }, ..Default::default() }
    }
    pub fn owner_text(&self) -> String {
        self.owners.iter().take(2).cloned().collect::<Vec<_>>().join(", ")
    }
}

pub fn norm_exe(exe: &str) -> String {
    let mut e = exe.trim().to_string();
    if e.is_empty() {
        return e;
    }
    if !e.to_lowercase().ends_with(".exe") {
        e.push_str(".exe");
    }
    Path::new(&e).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or(e)
}

fn read_map(h: Hive, sub: &str) -> BTreeMap<String, (String, String)> {
    // key: lower-case path -> (original spelling, value)
    reg::values(h, sub).into_iter().map(|(n, v)| (n.to_lowercase(), (n, v.to_text()))).collect()
}

pub fn read_ifeo(exe: &str, name: &str) -> i32 {
    match reg::read(Hive::Hklm, &format!(r"{IFEO_ROOT}\{exe}\PerfOptions"), name) {
        Some(Val::Dword(d)) => d as i32,
        _ => -1,
    }
}

pub fn parse_gpu(raw: &str) -> i32 {
    Regex::new(r"GpuPreference=(\d)").unwrap().captures(raw).and_then(|c| c[1].parse().ok()).unwrap_or(-1)
}

pub fn read_states(list: &mut [ProgEntry]) {
    let gpu = read_map(Hive::Hkcu, GPU_KEY);
    let lay = read_map(Hive::Hkcu, LAYER_KEY);
    let lay_lm = read_map(Hive::Hklm, LAYER_KEY);
    for e in list.iter_mut() {
        let mut s = ProgState { cpu: read_ifeo(&e.exe, "CpuPriorityClass"), io: read_ifeo(&e.exe, "IoPriority"), gpu: -1, ..Default::default() };
        for p in &e.paths {
            let pl = p.to_lowercase();
            if let Some((_, raw)) = gpu.get(&pl) {
                let g = parse_gpu(raw);
                if g >= 0 && g > s.gpu {
                    s.gpu = g;
                    s.gpu_raw = raw.clone();
                }
            }
            if let Some((_, l)) = lay.get(&pl) {
                if l.to_uppercase().contains(FSO_FLAG) {
                    s.fso = true;
                }
                if s.dpi == 0 {
                    s.dpi = dpi_mode(l);
                }
            }
            if let Some((_, l)) = lay_lm.get(&pl) {
                if l.to_uppercase().contains(FSO_FLAG) {
                    s.fso_machine = true;
                }
            }
        }
        e.st = s;
    }
}

/// Writes (val >= 0) or removes (val < 0) a PerfOptions value. None = done and read back.
pub fn set_perf(exe: &str, value_name: &str, val: i32) -> Option<String> {
    let exe = norm_exe(exe);
    if exe.is_empty() {
        return Some("No program name.".into());
    }
    if is_protected(&exe) {
        return Some(format!("{exe} is an anti-cheat, security or core Windows program. It is never changed."));
    }
    if ifeo_blocked(&exe) {
        return Some(format!("{exe} belongs to a Riot game protected by Vanguard, which watches this registry area. Priority for it is not written here."));
    }
    let key = format!(r"{IFEO_ROOT}\{exe}\PerfOptions");
    let r = if val >= 0 {
        reg::write(Hive::Hklm, &key, value_name, &Val::Dword(val as u32))
    } else {
        let r = reg::delete(Hive::Hklm, &key, value_name);
        cleanup_ifeo(&exe);
        r
    };
    if let Err(e) = r {
        log_err(&format!("ifeo {exe}"), &e);
        return Some(e.to_string());
    }
    let back = read_ifeo(&exe, value_name);
    if back != val {
        return Some(format!("Windows did not keep the value (read back {back})."));
    }
    None
}

/// Removes empty PerfOptions and program keys this app left behind (never keys with other values, such as a debugger).
fn cleanup_ifeo(exe: &str) {
    let po = format!(r"{IFEO_ROOT}\{exe}\PerfOptions");
    if reg::key_exists(Hive::Hklm, &po) && reg::values(Hive::Hklm, &po).is_empty() && reg::subkeys(Hive::Hklm, &po).is_empty() {
        let _ = reg::delete_key(Hive::Hklm, &po);
    }
    let ek = format!(r"{IFEO_ROOT}\{exe}");
    if reg::key_exists(Hive::Hklm, &ek) && reg::values(Hive::Hklm, &ek).is_empty() && reg::subkeys(Hive::Hklm, &ek).is_empty() {
        let _ = reg::delete_key(Hive::Hklm, &ek);
    }
}

pub fn read_gpu(path: &str) -> String {
    reg::read_string(Hive::Hkcu, GPU_KEY, path).unwrap_or_default()
}

/// The GPU preference value with GpuPreference replaced (pref <= 0 removes it), other tokens kept.
pub fn with_gpu(cur: &str, pref: i32) -> String {
    let mut tokens: Vec<&str> = cur.split(';').filter(|t| !t.is_empty() && !t.to_lowercase().starts_with("gpupreference=")).collect();
    let p = format!("GpuPreference={pref}");
    if pref > 0 {
        tokens.insert(0, &p);
    }
    if tokens.is_empty() { String::new() } else { tokens.join(";") + ";" }
}

pub fn set_gpu(path: &str, pref: i32) -> Option<String> {
    let next = with_gpu(&read_gpu(path), pref);
    let r = if next.is_empty() { reg::delete(Hive::Hkcu, GPU_KEY, path) } else { reg::write(Hive::Hkcu, GPU_KEY, path, &Val::Str(next)) };
    if let Err(e) = r {
        log_err("gpu pref", &e);
        return Some(e.to_string());
    }
    if parse_gpu(&read_gpu(path)) != if pref > 0 { pref } else { -1 } {
        return Some("Windows did not keep the graphics preference.".into());
    }
    None
}

/// Layers value with the fullscreen-optimizations flag added or removed; "" means delete the value.
pub fn with_fso(cur: &str, off: bool) -> Option<String> {
    let mut tokens: Vec<String> = cur.split(' ').filter(|t| !t.is_empty() && *t != "~").map(|t| t.to_string()).collect();
    let has = tokens.iter().any(|t| t == FSO_FLAG);
    if off && !has {
        tokens.push(FSO_FLAG.into());
    } else if !off && has {
        tokens.retain(|t| t != FSO_FLAG);
    } else {
        return None; // nothing to change
    }
    Some(if tokens.is_empty() { String::new() } else { format!("~ {}", tokens.join(" ")) })
}

fn set_fso_hive(h: Hive, path: &str, off: bool) -> std::io::Result<()> {
    let cur = reg::read_string(h, LAYER_KEY, path).unwrap_or_default();
    match with_fso(&cur, off) {
        None => Ok(()),
        Some(n) if n.is_empty() => reg::delete(h, LAYER_KEY, path),
        Some(n) => reg::write(h, LAYER_KEY, path, &Val::Str(n)),
    }
}

pub fn set_fso_user(path: &str, off: bool) -> Option<String> {
    set_fso_hive(Hive::Hkcu, path, off).err().map(|e| e.to_string())
}

pub fn set_fso(path: &str, off: bool) -> Option<String> {
    if let Err(e) = set_fso_hive(Hive::Hkcu, path, off) {
        log_err("fso", &e);
        return Some(e.to_string());
    }
    if !off {
        let _ = set_fso_hive(Hive::Hklm, path, false);
    }
    None
}

// ---------------------------------------------------------------- DPI override (ProfileExtras)

const DPI_FLAGS: &[&str] = &["HIGHDPIAWARE", "DPIUNAWARE", "GDIDPISCALING"];

pub fn with_dpi(current: &str, mode: i32) -> String {
    let mut t: Vec<String> = current.split(' ').filter(|x| !x.is_empty() && *x != "~" && !DPI_FLAGS.contains(x)).map(|x| x.to_string()).collect();
    match mode {
        1 => t.push("HIGHDPIAWARE".into()),
        2 => t.push("DPIUNAWARE".into()),
        3 => {
            t.push("GDIDPISCALING".into());
            t.push("DPIUNAWARE".into());
        }
        _ => {}
    }
    if t.is_empty() { String::new() } else { format!("~ {}", t.join(" ")) }
}

pub fn dpi_mode(value: &str) -> i32 {
    let t: Vec<&str> = value.split(' ').collect();
    if t.contains(&"HIGHDPIAWARE") {
        1
    } else if t.contains(&"GDIDPISCALING") {
        3
    } else if t.contains(&"DPIUNAWARE") {
        2
    } else {
        0
    }
}

pub fn read_layers(path: &str) -> String {
    reg::read_string(Hive::Hkcu, LAYER_KEY, path).unwrap_or_default()
}

pub fn set_dpi(path: &str, mode: i32) -> Option<String> {
    let cur = read_layers(path);
    let key = format!("dpi0|{path}");
    if Settings::get(&key, "-") == "-" {
        Settings::set(&key, &dpi_mode(&cur).to_string());
    }
    let next = with_dpi(&cur, mode);
    let r = if next.is_empty() { reg::delete(Hive::Hkcu, LAYER_KEY, path) } else { reg::write(Hive::Hkcu, LAYER_KEY, path, &Val::Str(next)) };
    if let Err(e) = r {
        log_err("dpi", &e);
        return Some(e.to_string());
    }
    if dpi_mode(&read_layers(path)) == mode { None } else { Some("Windows did not keep the DPI setting.".into()) }
}

pub fn reset_dpi(e: &ProgEntry) -> Option<String> {
    let mut err = None;
    for p in &e.paths {
        let key = format!("dpi0|{p}");
        let Ok(was) = Settings::get(&key, "-").parse::<i32>() else { continue };
        if let Some(a) = set_dpi(p, was) {
            err = Some(a);
        }
        Settings::set(&key, "");
    }
    err
}

pub fn has_dpi_backup(e: &ProgEntry) -> bool {
    e.paths.iter().any(|p| Settings::get(&format!("dpi0|{p}"), "-").parse::<i32>().is_ok())
}

// ---------------------------------------------------------------- saved originals

static LK: Mutex<()> = Mutex::new(());

fn backup_file() -> std::path::PathBuf {
    core::data_dir().join("profile-originals.tsv")
}

fn backup_lines() -> Vec<String> {
    fs::read_to_string(backup_file()).map(|s| s.lines().filter(|l| !l.is_empty()).map(|l| l.trim_start_matches('\u{feff}').to_string()).collect()).unwrap_or_default()
}

fn write_backup(lines: &[String]) {
    let r = if lines.is_empty() { fs::remove_file(backup_file()).or(Ok(())) } else { fs::write(backup_file(), lines.join("\r\n") + "\r\n") };
    if let Err(e) = r {
        log_err("profile backup", e);
    }
}

/// Saves the program's current values once, before the first change.
pub fn backup_once(e: &ProgEntry) {
    let _g = LK.lock();
    let mut lines = backup_lines();
    let pfx = format!("{}\t", e.exe.to_lowercase());
    if lines.iter().any(|l| l.to_lowercase().starts_with(&pfx)) {
        return;
    }
    let s = &e.st;
    let paths = if e.paths.is_empty() { vec![String::new()] } else { e.paths.clone() };
    for p in paths {
        let (mut gp, mut fs_) = (-1, false);
        if !p.is_empty() {
            gp = parse_gpu(&read_gpu(&p));
            fs_ = s.fso;
        }
        lines.push(format!("{}\t{}\t{}\t{}\t{}\t{}", e.exe, s.cpu, s.io, p, gp, if fs_ { "1" } else { "0" }));
    }
    write_backup(&lines);
}

pub fn has_backup(exe: &str) -> bool {
    let pfx = format!("{}\t", exe.to_lowercase());
    backup_lines().iter().any(|l| l.to_lowercase().starts_with(&pfx))
}

/// [cpu, io, gpu, fso] the program had before this app first changed it.
pub fn original(exe: &str) -> Option<[i32; 4]> {
    for l in backup_lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() >= 6 && f[0].eq_ignore_ascii_case(exe) {
            return Some([f[1].parse().unwrap_or(-1), f[2].parse().unwrap_or(-1), f[4].parse().unwrap_or(-1), if f[5] == "1" { 1 } else { 0 }]);
        }
    }
    None
}

/// Puts one program back to its saved original. None = done (or nothing to do).
pub fn reset(e: &ProgEntry) -> Option<String> {
    let _g = LK.lock();
    let (mut mine, mut rest): (Vec<Vec<String>>, Vec<String>) = (vec![], vec![]);
    for l in backup_lines() {
        let f: Vec<String> = l.split('\t').map(|x| x.to_string()).collect();
        if f.len() >= 6 && f[0].eq_ignore_ascii_case(&e.exe) { mine.push(f) } else { rest.push(l) }
    }
    if mine.is_empty() {
        return None; // never changed by this app: leave whatever is there
    }
    let mut err = None;
    let cpu: i32 = mine[0][1].parse().unwrap_or(-1);
    let io: i32 = mine[0][2].parse().unwrap_or(-1);
    if !is_protected(&e.exe) && !ifeo_blocked(&e.exe) {
        if let Some(a) = set_perf(&e.exe, "CpuPriorityClass", cpu) {
            err = Some(a);
        }
        if let Some(a) = set_perf(&e.exe, "IoPriority", io) {
            err = Some(a);
        }
    }
    let mut paths: Vec<String> = e.paths.clone();
    for m in &mine {
        if !m[3].is_empty() && !paths.iter().any(|p| p.eq_ignore_ascii_case(&m[3])) {
            paths.push(m[3].clone());
        }
    }
    for p in &paths {
        let m = mine.iter().find(|f| f[3].eq_ignore_ascii_case(p));
        let gp = m.map(|f| f[4].parse().unwrap_or(-1)).unwrap_or(-1);
        let fs_ = m.map(|f| f[5] == "1").unwrap_or(false);
        if let Some(a) = set_gpu(p, gp) {
            err = Some(a);
        }
        if let Some(a) = set_fso_user(p, fs_) {
            err = Some(a);
        }
    }
    write_backup(&rest);
    err
}

/// Puts every program this app changed back. Returns how many.
pub fn reset_all() -> usize {
    let mut map: BTreeMap<String, ProgEntry> = BTreeMap::new();
    for l in backup_lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() < 6 {
            continue;
        }
        let e = map.entry(f[0].to_lowercase()).or_insert_with(|| ProgEntry { exe: f[0].to_string(), ..ProgEntry::new(f[0]) });
        if !f[3].is_empty() {
            e.paths.push(f[3].to_string());
        }
    }
    // DPI originals live in settings
    for (k, _) in Settings::keys_with_prefix("dpi0|") {
        let path = k[5..].to_string();
        let exe = Path::new(&path).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
        let e = map.entry(exe.to_lowercase()).or_insert_with(|| ProgEntry::new(&exe));
        if !e.paths.iter().any(|p| p.eq_ignore_ascii_case(&path)) {
            e.paths.push(path);
        }
    }
    let mut n = 0;
    for e in map.values() {
        let had = has_backup(&e.exe);
        if reset(e).is_none() && had {
            n += 1;
        }
        let _ = reset_dpi(e);
    }
    n
}

/// Applies priorities, graphics card and fullscreen setting, saving originals first. Returns the problems (empty = all good).
pub fn apply(e: &ProgEntry, cpu: i32, io: i32, gpu: i32, fso: bool, touch_cpu: bool, touch_gpu: bool) -> Vec<String> {
    let mut errs = vec![];
    if is_protected(&e.exe) {
        errs.push(format!("{} is protected and is never changed.", e.exe));
        return errs;
    }
    backup_once(e);
    if touch_cpu && !ifeo_blocked(&e.exe) {
        if let Some(a) = set_perf(&e.exe, "CpuPriorityClass", cpu) {
            errs.push(format!("CPU priority: {a}"));
        }
        if let Some(a) = set_perf(&e.exe, "IoPriority", io) {
            errs.push(format!("I/O priority: {a}"));
        }
    }
    if touch_gpu {
        for p in &e.paths {
            if let Some(a) = set_gpu(p, gpu) {
                errs.push(format!("Graphics: {a}"));
            }
            if let Some(a) = set_fso(p, fso) {
                errs.push(format!("Fullscreen: {a}"));
            }
        }
    }
    errs
}

// ---------------------------------------------------------------- catalog

fn junk() -> Regex {
    Regex::new(r"(?i)(unins|uninst|vc_?redist|vcredist|dxsetup|dotnet|crash|setup|install|^update|updater|notification_helper|elevate|webview|cefsharp|werfault|helper|bootstrap|^launcher_|reporter|diagnostic)").unwrap()
}
const SKIP_DIRS: &[&str] = &[
    "_commonredist", "redist", "redistributables", "__installer", "support", "node_modules", "locales", "resources", "swiftshader", "crashreport", "crashpad",
    "directx", "vcredist", "dotnet", "engine", "thirdparty", "easyanticheat", "battleye", "cache", "logs", "$recycle.bin", "windows", "plugins", "mono", "il2cpp",
];

fn walk(dir: &Path, depth: u32, max_depth: u32, min_size: u64, found: &mut Vec<(String, u64)>, budget: &mut i32, j: &Regex) {
    *budget -= 1;
    if *budget < 0 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut subs = vec![];
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        let name = e.file_name().to_string_lossy().to_string();
        if ft.is_dir() {
            if !SKIP_DIRS.contains(&name.to_lowercase().as_str()) {
                subs.push(e.path());
            }
        } else if ft.is_file() && name.to_lowercase().ends_with(".exe") {
            if let Ok(m) = e.metadata() {
                if m.len() >= min_size && !j.is_match(&name) {
                    found.push((e.path().to_string_lossy().to_string(), m.len()));
                }
            }
        }
    }
    if depth >= max_depth {
        return;
    }
    for s in subs {
        walk(&s, depth + 1, max_depth, min_size, found, budget, j);
    }
}

/// The biggest program files in a folder, skipping installers, helpers and redistributables.
pub fn find_exes(dir: &str, max_depth: u32, take: usize, min_size: u64) -> Vec<String> {
    let p = Path::new(dir);
    if dir.is_empty() || !p.is_dir() {
        return vec![];
    }
    let mut found = vec![];
    let mut budget = 500;
    walk(p, 0, max_depth, min_size, &mut found, &mut budget, &junk());
    found.sort_by(|a, b| b.1.cmp(&a.1));
    found.into_iter().take(take).map(|x| x.0).collect()
}

fn rank(k: &str) -> i32 {
    match k {
        "Game" => 3,
        "App" => 2,
        "Running" => 1,
        _ => 0,
    }
}

fn add(map: &mut BTreeMap<String, ProgEntry>, exe: &str, path: Option<&str>, owner: Option<&str>, kind: &str) {
    let exe = norm_exe(exe);
    if exe.is_empty() {
        return;
    }
    let e = map.entry(exe.to_lowercase()).or_insert_with(|| ProgEntry { kind: kind.into(), ..ProgEntry::new(&exe) });
    if let Some(p) = path.filter(|p| !p.is_empty()) {
        if !e.paths.iter().any(|x| x.eq_ignore_ascii_case(p)) {
            e.paths.push(p.to_string());
        }
    }
    if let Some(o) = owner.filter(|o| !o.is_empty()) {
        if !e.owners.iter().any(|x| x.eq_ignore_ascii_case(o)) {
            e.owners.push(o.to_string());
        }
    }
    if rank(kind) > rank(&e.kind) {
        e.kind = kind.into();
    }
}

/// Every installed game and app, running programs, and anything that already has a setting in the registry.
pub fn build_catalog() -> Vec<ProgEntry> {
    let mut map: BTreeMap<String, ProgEntry> = BTreeMap::new();
    let win = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into()).to_lowercase();
    if !crate::games::scanned() {
        crate::games::scan();
    }
    for g in crate::games::all() {
        for p in find_exes(&g.dir, 5, 5, 3 * 1024 * 1024) {
            let f = Path::new(&p).file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
            add(&mut map, &f, Some(&p), Some(&g.name), "Game");
        }
    }
    for a in crate::apps::read_installed() {
        if a.location.is_empty() || !Path::new(&a.location).is_dir() {
            continue;
        }
        let ll = a.location.to_lowercase();
        let nl = a.name.to_lowercase();
        if ll.starts_with(&win) || nl.contains("redistributable") || nl.contains("runtime") {
            continue;
        }
        let is_game = crate::games::is_game_path(&format!("{}\\", a.location));
        for p in find_exes(&a.location, 2, 4, 512 * 1024) {
            let f = Path::new(&p).file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
            add(&mut map, &f, Some(&p), Some(&a.name), if is_game { "Game" } else { "App" });
        }
    }
    let procs = crate::procs::list();
    for pr in &procs {
        if pr.path.is_empty() || pr.path.to_lowercase().starts_with(&win) {
            continue;
        }
        add(&mut map, &pr.exe, Some(&pr.path), None, "Running");
    }
    // everything already set in the registry, even for programs that are not installed any more
    for n in reg::subkeys(Hive::Hklm, IFEO_ROOT) {
        if !n.to_lowercase().ends_with(".exe") {
            continue;
        }
        if !reg::values(Hive::Hklm, &format!(r"{IFEO_ROOT}\{n}\PerfOptions")).is_empty() {
            add(&mut map, &n, None, None, "Set");
        }
    }
    for (_, (k, v)) in read_map(Hive::Hkcu, GPU_KEY) {
        if parse_gpu(&v) >= 0 {
            let f = Path::new(&k).file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
            add(&mut map, &f, Some(&k), None, "Set");
        }
    }
    for (_, (k, v)) in read_map(Hive::Hkcu, LAYER_KEY) {
        if v.to_uppercase().contains(FSO_FLAG) || dpi_mode(&v) > 0 {
            let f = Path::new(&k).file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
            if f.to_lowercase().ends_with(".exe") {
                add(&mut map, &f, Some(&k), None, "Set");
            }
        }
    }
    let running: HashSet<String> = procs.iter().map(|p| p.exe.to_lowercase()).collect();
    let mut list: Vec<ProgEntry> = map.into_values().filter(|e| !is_protected(&e.exe)).collect();
    for e in list.iter_mut() {
        e.running = running.contains(&e.exe.to_lowercase());
    }
    list.sort_by(|a, b| a.exe.to_lowercase().cmp(&b.exe.to_lowercase()));
    read_states(&mut list);
    list
}

// ---------------------------------------------------------------- recipes and recommendations

pub struct Preset {
    pub exe: &'static str,
    pub note: &'static str,
    pub cpu: i32,
    pub io: i32,
    pub gpu: i32,
    pub fso: bool,
}

pub const PRESETS: &[Preset] = &[
    Preset { exe: "TslGame.exe", note: "PUBG", cpu: 3, io: 3, gpu: 2, fso: true },
    Preset { exe: "VALORANT-Win64-Shipping.exe", note: "VALORANT (graphics and fullscreen only, Vanguard)", cpu: -1, io: -1, gpu: 2, fso: true },
    Preset { exe: "obs64.exe", note: "OBS Studio", cpu: 6, io: -1, gpu: -1, fso: false },
    Preset { exe: "steamwebhelper.exe", note: "Steam browser helper", cpu: 5, io: 1, gpu: -1, fso: false },
    Preset { exe: "brave.exe", note: "Brave", cpu: 5, io: 1, gpu: -1, fso: false },
    Preset { exe: "Discord.exe", note: "Discord", cpu: 5, io: -1, gpu: -1, fso: false },
];

pub struct Advice {
    pub exe: String,
    pub cpu: i32,
    pub io: i32,
    pub why: &'static str,
}

const STREAMING: &[&str] = &["obs64.exe", "obs32.exe", "streamlabs obs.exe", "wavelink.exe"];
const BACKGROUND: &[&str] = &[
    "brave.exe", "chrome.exe", "msedge.exe", "firefox.exe", "opera.exe", "steamwebhelper.exe", "epicgameslauncher.exe", "epicwebhelper.exe",
    "eadesktop.exe", "upc.exe", "battle.net.exe", "galaxyclient.exe", "spotify.exe", "onedrive.exe", "dropbox.exe", "googledrivefs.exe",
    "ms-teams.exe", "teams.exe", "slack.exe", "telegram.exe", "whatsapp.exe", "claude.exe", "node.exe", "qbittorrent.exe", "utorrent.exe",
    "ccxprocess.exe", "adobearm.exe", "acrobat.exe", "winrar.exe",
];
const NOT_A_GAME: &[&str] = &["crash", "report", "launcher", "unins", "setup", "redist", "helper", "updater", "install", "_be", "_zk", "_eac"];

pub fn advice_for(e: &ProgEntry) -> Option<Advice> {
    let exe = e.exe.to_lowercase();
    if exe.is_empty() || is_protected(&e.exe) || ifeo_blocked(&e.exe) {
        return None;
    }
    let a = |cpu, io, why| Some(Advice { exe: e.exe.clone(), cpu, io, why });
    if STREAMING.contains(&exe.as_str()) {
        return a(6, 2, "streaming: Above normal, so it stays smooth without fighting the game");
    }
    if exe == "discord.exe" {
        return a(5, 2, "voice chat: Below normal");
    }
    if BACKGROUND.contains(&exe.as_str()) {
        return a(5, 1, "background app: Below normal, low disk");
    }
    if e.kind == "Game" && !NOT_A_GAME.iter().any(|x| exe.contains(x)) {
        return a(3, 3, "game: High");
    }
    None
}

/// Recommended priorities that differ from what is set now.
pub fn plan(entries: &[ProgEntry]) -> Vec<Advice> {
    entries.iter().filter_map(|e| advice_for(e).filter(|a| e.st.cpu != a.cpu || e.st.io != a.io)).collect()
}

/// Old versions kept profiles in app-profiles.tsv and applied them while running; moved into the registry once.
pub fn migrate_old_profiles() {
    let old = core::data_dir().join("app-profiles.tsv");
    let Ok(text) = fs::read_to_string(&old) else { return };
    let mut n = 0;
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 7 || f[0].is_empty() || f[4] != "1" {
            continue;
        }
        let mut e = ProgEntry::new(f[0]);
        if !f[5].is_empty() {
            e.paths.push(f[5].to_string());
        }
        read_states(std::slice::from_mut(&mut e));
        let cpu = match f[1] {
            "Idle" => 1,
            "BelowNormal" => 5,
            "Normal" => 2,
            "AboveNormal" => 6,
            "High" => 3,
            _ => -1,
        };
        let gpu: i32 = f[2].parse().unwrap_or(-1);
        backup_once(&e);
        if cpu >= 0 {
            set_perf(&e.exe, "CpuPriorityClass", cpu);
        }
        for p in &e.paths {
            if gpu > 0 {
                set_gpu(p, gpu);
            }
            if f[3] == "1" {
                set_fso(p, true);
            }
        }
        n += 1;
    }
    let _ = fs::rename(&old, old.with_extension("tsv.migrated"));
    core::log_info(format!("Moved {n} old app profiles into the registry"));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn value_editing_keeps_other_flags() {
        assert_eq!(with_gpu("", 2), "GpuPreference=2;");
        assert_eq!(with_gpu("SwapEffectUpgradeEnable=1;GpuPreference=1;", 2), "GpuPreference=2;SwapEffectUpgradeEnable=1;");
        assert_eq!(with_gpu("GpuPreference=2;", -1), "");
        assert_eq!(with_fso("", true), Some(format!("~ {FSO_FLAG}")));
        assert_eq!(with_fso(&format!("~ {FSO_FLAG} HIGHDPIAWARE"), false), Some("~ HIGHDPIAWARE".into()));
        assert_eq!(with_fso(&format!("~ {FSO_FLAG}"), false), Some(String::new()));
        assert_eq!(with_fso("~ HIGHDPIAWARE", false), None);
        assert_eq!(with_dpi(&format!("~ {FSO_FLAG}"), 3), format!("~ {FSO_FLAG} GDIDPISCALING DPIUNAWARE"));
        assert_eq!(dpi_mode("~ GDIDPISCALING DPIUNAWARE"), 3);
        assert_eq!(with_dpi("~ HIGHDPIAWARE", 0), "");
    }
    #[test]
    fn anti_cheat_and_vanguard_games_are_never_written() {
        assert!(set_perf("TslGame_BE.exe", "CpuPriorityClass", 3).unwrap().contains("never changed"));
        assert!(set_perf("VALORANT-Win64-Shipping.exe", "CpuPriorityClass", 3).unwrap().contains("Vanguard"));
        assert_eq!(norm_exe("obs64"), "obs64.exe");
    }
    #[test]
    fn recommendations() {
        let mut g = ProgEntry::new("TslGame.exe");
        g.kind = "Game".into();
        assert_eq!(advice_for(&g).unwrap().cpu, 3);
        let mut be = ProgEntry::new("TslGame_BE.exe");
        be.kind = "Game".into();
        assert!(advice_for(&be).is_none());
        let mut l = ProgEntry::new("ExecPubg.exe");
        l.kind = "Game".into();
        assert_eq!(advice_for(&l).unwrap().cpu, 3);
        assert_eq!(advice_for(&ProgEntry::new("obs64.exe")).unwrap().cpu, 6);
        assert_eq!(advice_for(&ProgEntry::new("brave.exe")).unwrap().io, 1);
    }
}
