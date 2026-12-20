//! Updates (port of UpdateKit, DriverKit and UpdatePicks) plus the app catalog: one-click installs of
//! well-known apps and runtimes through winget, the way Ghost Toolbox's install section works.

use crate::core::{Settings, data_dir, data_sub, log_info, powershell, record, run};
use regex::Regex;
use std::io::{BufRead, Read};
use std::sync::OnceLock;

#[derive(Debug, Clone, Default)]
pub struct AppUpdate {
    pub name: String,
    pub id: String,
    pub version: String,
    pub available: String,
    pub source: String,
    pub selected: bool,
    pub tracked: bool,
    /// update | ok | untracked
    pub status: String,
}

fn id_ok() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._\-+]{1,120}$").unwrap())
}
pub fn valid_id(id: &str) -> bool {
    id_ok().is_match(id)
}
fn summary_line() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)^\d+\s+(upgrades?|packages?)\b.*(available|following)").unwrap())
}

pub fn has_winget() -> Option<String> {
    let r = run("winget.exe", &["--version"], 20000);
    let v = r.out.trim().to_string();
    if r.code == 0 && !v.is_empty() { Some(v) } else { None }
}

fn last_line(s: &str) -> String {
    s.replace('\r', "").split('\n').map(|x| x.trim()).filter(|x| x.len() > 3 && !x.chars().all(|c| "-\\|/ ".contains(c))).last().unwrap_or("").to_string()
}

/// Column start positions (in characters) of the header line.
fn columns(header: &str, want: &[usize]) -> Vec<usize> {
    let chars: Vec<char> = header.chars().collect();
    let words: Vec<usize> = word_starts(&chars, false);
    if want.contains(&words.len()) { words } else { word_starts(&chars, true) }
}

fn word_starts(c: &[char], allow_single_space: bool) -> Vec<usize> {
    let mut v = vec![];
    let mut i = 0;
    while i < c.len() {
        if c[i] != ' ' && (i == 0 || c[i - 1] == ' ') {
            let gap_before = i >= 2 && c[i - 1] == ' ' && c[i - 2] == ' ';
            if !allow_single_space || i == 0 || gap_before {
                v.push(i);
            }
        }
        i += 1;
    }
    v
}

fn cut(line: &[char], starts: &[usize], c: usize) -> String {
    if c >= starts.len() || starts[c] >= line.len() {
        return String::new();
    }
    let end = if c + 1 < starts.len() { starts[c + 1].min(line.len()) } else { line.len() };
    line[starts[c]..end].iter().collect::<String>().trim().to_string()
}

fn find_dash(lines: &[&str]) -> Option<usize> {
    (1..lines.len()).find(|&i| lines[i].starts_with("---") && lines[i - 1].trim().len() > 5)
}

/// Strips the progress spinner text winget prints before the table.
fn header_clean(h: &str) -> String {
    let t = h.rsplit('\r').next().unwrap_or(h);
    match t.find(|c: char| c.is_alphabetic()) {
        Some(_) => t.trim_start_matches(|c: char| "-\\|/ ".contains(c)).to_string(),
        None => t.to_string(),
    }
}

pub fn parse_table(text: &str, code: i32) -> Result<Vec<AppUpdate>, String> {
    let norm = text.replace("\r\n", "\n");
    let lines: Vec<&str> = norm.split('\n').collect();
    let Some(dash) = find_dash(&lines) else {
        if !text.trim().is_empty() && code != 0 {
            return Err(last_line(text));
        }
        return Ok(vec![]);
    };
    let header = header_clean(lines[dash - 1]);
    let pad = lines[dash - 1].chars().count() - header.chars().count();
    let starts: Vec<usize> = columns(&header, &[5]).into_iter().map(|s| s + pad).collect();
    if starts.len() < 4 {
        return Err("winget returned a table this app could not read.".into());
    }
    let mut l = vec![];
    for ln in &lines[dash + 1..] {
        let t = ln.trim();
        if t.is_empty() {
            break;
        }
        if summary_line().is_match(t) || t.to_lowercase().ends_with("available.") {
            break;
        }
        let c: Vec<char> = ln.chars().collect();
        if c.len() <= starts[1] {
            continue;
        }
        let f: Vec<String> = (0..5).map(|i| cut(&c, &starts, i)).collect();
        let ver = f[2].trim_start_matches(['<', '>', ' ']).to_string();
        if f[1].is_empty() || f[1].contains(' ') || !valid_id(&f[1]) || ver.is_empty() {
            continue;
        }
        l.push(AppUpdate { name: f[0].clone(), id: f[1].clone(), version: ver, available: f[3].clone(), source: f[4].clone(), selected: true, tracked: true, status: "update".into() });
    }
    Ok(l)
}

pub fn parse_all(text: &str, code: i32) -> Result<Vec<AppUpdate>, String> {
    let norm = text.replace("\r\n", "\n");
    let lines: Vec<&str> = norm.split('\n').collect();
    let Some(dash) = find_dash(&lines) else {
        if !text.trim().is_empty() && code != 0 {
            return Err(last_line(text));
        }
        return Ok(vec![]);
    };
    let header = header_clean(lines[dash - 1]);
    let pad = lines[dash - 1].chars().count() - header.chars().count();
    let starts: Vec<usize> = columns(&header, &[4, 5]).into_iter().map(|s| s + pad).collect();
    if starts.len() < 3 {
        return Err("winget returned a table this app could not read.".into());
    }
    let has_avail = starts.len() >= 5;
    let mut l = vec![];
    for ln in &lines[dash + 1..] {
        let t = ln.trim();
        if t.is_empty() {
            break;
        }
        if summary_line().is_match(t) || t.to_lowercase().ends_with("available.") {
            break;
        }
        let c: Vec<char> = ln.chars().collect();
        if c.len() <= starts[1] {
            continue;
        }
        let f: Vec<String> = (0..starts.len()).map(|i| cut(&c, &starts, i)).collect();
        if f[0].is_empty() || f[1].is_empty() || f[0].ends_with("available.") {
            continue;
        }
        let mut a = AppUpdate { name: f[0].clone(), id: f[1].clone(), version: f[2].trim_start_matches(['<', '>', ' ']).to_string(), ..Default::default() };
        a.available = if has_avail { f[3].clone() } else { String::new() };
        a.source = if starts.len() >= 4 { f[starts.len() - 1].clone() } else { String::new() };
        a.tracked = !a.source.is_empty() && valid_id(&a.id);
        a.status = if !a.available.is_empty() && a.tracked { "update" } else if a.tracked { "ok" } else { "untracked" }.into();
        a.selected = a.status == "update";
        l.push(a);
    }
    Ok(l)
}

pub fn scan() -> Result<Vec<AppUpdate>, String> {
    let r = run("winget.exe", &["upgrade", "--include-unknown", "--accept-source-agreements", "--disable-interactivity"], 180000);
    if r.timed_out {
        return Err("winget took too long to answer.".into());
    }
    parse_table(&r.out, r.code)
}

pub fn list_all() -> Result<Vec<AppUpdate>, String> {
    let r = run("winget.exe", &["list", "--accept-source-agreements", "--disable-interactivity"], 180000);
    if r.timed_out {
        return Err("winget took too long to list the installed apps.".into());
    }
    parse_all(&r.out, r.code)
}

/// Turns winget's progress output into readable lines (the block bars become "Downloading 40%").
pub struct LineCleaner {
    last_pct: i32,
}
impl Default for LineCleaner {
    fn default() -> Self {
        LineCleaner { last_pct: -100 }
    }
}
impl LineCleaner {
    pub fn clean(&mut self, raw: &str) -> Option<String> {
        let t = raw.trim();
        if t.is_empty() || t.chars().all(|c| "-\\|/ ".contains(c)) {
            return None;
        }
        if t.contains('\u{2588}') || t.contains('\u{2592}') {
            static P: OnceLock<Regex> = OnceLock::new();
            let p = P.get_or_init(|| Regex::new(r"(\d+)\s*%").unwrap());
            let pct = p.captures(t).and_then(|c| c[1].parse::<i32>().ok()).unwrap_or(-1);
            if pct >= 0 && pct < 100 && pct - self.last_pct < 10 {
                return None;
            }
            if pct >= 0 {
                self.last_pct = pct;
            }
            let rest: String = t.chars().filter(|c| *c != '\u{2588}' && *c != '\u{2592}').collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
            return Some(format!("Downloading  {}  {}", if pct >= 0 { format!("{pct}%") } else { String::new() }, rest));
        }
        Some(t.to_string())
    }
}

/// Runs a program, passing each cleaned output line to `line`. Returns (code, output, timed_out).
pub fn run_live(file: &str, args: &[&str], timeout_ms: u64, line: &(dyn Fn(String) + Send + Sync)) -> (i32, String, bool) {
    let mut cmd = std::process::Command::new(file);
    cmd.args(args).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
    crate::core::hidden(&mut cmd);
    let Ok(mut child) = cmd.spawn() else { return (-1, format!("could not start {file}"), false) };
    let all = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let mut readers = vec![];
    for stream in [child.stdout.take().map(|s| Box::new(s) as Box<dyn Read + Send>), child.stderr.take().map(|s| Box::new(s) as Box<dyn Read + Send>)].into_iter().flatten() {
        let tx = tx.clone();
        readers.push(std::thread::spawn(move || {
            let mut r = std::io::BufReader::new(stream);
            let mut buf = vec![];
            loop {
                buf.clear();
                // split on \r as well as \n so progress bars come through
                let mut byte = [0u8; 1];
                let mut got = false;
                while let Ok(1) = r.read(&mut byte) {
                    got = true;
                    if byte[0] == b'\n' || byte[0] == b'\r' {
                        break;
                    }
                    buf.push(byte[0]);
                }
                if !buf.is_empty() {
                    let _ = tx.send(String::from_utf8_lossy(&buf).to_string());
                }
                if !got {
                    break;
                }
            }
            let _ = r.fill_buf();
        }));
    }
    drop(tx);
    let t = std::time::Instant::now();
    let mut cleaner = LineCleaner::default();
    let mut timed_out = false;
    let code = loop {
        while let Ok(s) = rx.try_recv() {
            if let Some(c) = cleaner.clean(&s) {
                all.lock().unwrap().push_str(&format!("{c}\n"));
                line(c);
            }
        }
        match child.try_wait() {
            Ok(Some(s)) => break s.code().unwrap_or(-1),
            Ok(None) => {}
            Err(_) => break -1,
        }
        if t.elapsed().as_millis() as u64 > timeout_ms {
            timed_out = true;
            let _ = child.kill();
            break -1;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    };
    for r in readers {
        let _ = r.join();
    }
    while let Ok(s) = rx.try_recv() {
        if let Some(c) = cleaner.clean(&s) {
            all.lock().unwrap().push_str(&format!("{c}\n"));
            line(c);
        }
    }
    let out = all.lock().unwrap().clone();
    (code, out, timed_out)
}

pub const ERR_USER_ONLY: i32 = 0x8A150056u32 as i32;

pub fn is_user_only(code: i32, low: &str) -> bool {
    code == ERR_USER_ONLY || low.contains("cannot be run from an administrator context")
}

const USER_ONLY_KEY: &str = "upd_user_only";
pub fn known_user_only(id: &str) -> bool {
    Settings::get(USER_ONLY_KEY, "").split(',').any(|x| x.eq_ignore_ascii_case(id))
}
fn remember_user_only(id: &str) {
    if known_user_only(id) {
        return;
    }
    let cur = Settings::get(USER_ONLY_KEY, "");
    Settings::set(USER_ONLY_KEY, &if cur.is_empty() { id.to_string() } else { format!("{cur},{id}") });
}

/// None = success. Otherwise a plain explanation of what went wrong.
pub fn explain(code: i32, output: &str, timed_out: bool) -> Option<String> {
    if timed_out {
        return Some("It ran for more than 25 minutes, so it was stopped. The installer may be waiting for something on screen or for another install to finish.".into());
    }
    let low = output.to_lowercase();
    static IM: OnceLock<Regex> = OnceLock::new();
    let inner = IM.get_or_init(|| Regex::new(r"(?i)exit code:?\s*(-?\d+)").unwrap()).captures(output).and_then(|c| c[1].parse::<i64>().ok());
    if code == 0 || inner == Some(3010) || inner == Some(1641) || low.contains("successfully installed") {
        return None;
    }
    let hex = format!("0x{:08X}", code as u32);
    let why = if is_user_only(code, &low) {
        "This app only installs for your own Windows account, and its installer refuses to run from an administrator program like this one. Open the app and update it from inside (Spotify updates itself), or run 'winget upgrade' in a normal, non-admin window. It is skipped in Update all from now on.".to_string()
    } else if low.contains("no installed package found") || low.contains("no applicable upgrade") || low.contains("no newer package") {
        "winget cannot match the copy on this PC to the package it knows (it was installed another way, or it is a different edition). Update it inside the app, or reinstall it once through winget.".into()
    } else if low.contains("no package found matching") {
        "winget does not know this package id any more. The catalog entry needs updating.".into()
    } else if low.contains("hash") && (low.contains("does not match") || low.contains("mismatch")) {
        "The downloaded installer did not match the published checksum, so winget refused to run it. The publisher may have just replaced the file. Try again later.".into()
    } else if low.contains("failed in attempting to update the source") || low.contains("unable to connect") || low.contains("download failed") || low.contains("0x80072ee7") || low.contains("0x80072efd") {
        "winget could not reach its servers or the download site. Check the internet connection, a VPN or a firewall, then try again.".into()
    } else if low.contains("does not support the installation") || low.contains("no applicable installer") {
        "This package has no installer for this PC (architecture, Windows version or install scope).".into()
    } else if low.contains("in use") || low.contains("is running") || low.contains("close the application") {
        "The app is open. Close it and run the update again.".into()
    } else {
        match inner {
            Some(1618) => "Another installation is running right now (Windows Installer error 1618). Wait for it to finish, then try again.".into(),
            Some(1602) | Some(1223) => "The installer was cancelled before it finished.".into(),
            Some(5) | Some(740) => format!("The installer was refused permission (error {}).", inner.unwrap()),
            Some(1603) => "The installer stopped with a fatal error (1603). This is most often because the app was still open or one of its files was locked.".into(),
            Some(n) => format!("The installer itself failed with its own exit code {n}."),
            None => "winget stopped with an error it did not describe.".into(),
        }
    };
    let lines: Vec<&str> = output.lines().map(|x| x.trim()).filter(|x| x.len() > 4 && !x.starts_with("Downloading")).collect();
    let tail = if lines.is_empty() { String::new() } else { format!("\nwinget said: {}", lines[lines.len().saturating_sub(3)..].join(" / ")) };
    Some(format!("{why}\nTechnical: exit code {hex}{}.{tail}", inner.map(|n| format!(", installer code {n}")).unwrap_or_default()))
}

pub fn log_file() -> std::path::PathBuf {
    data_dir().join("app-update-last.log")
}

fn safe_file(id: &str) -> String {
    id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' { c } else { '_' }).collect()
}

/// Updates (`install` false) or installs (`install` true) one winget package. None = success.
pub fn winget_live(name: &str, id: &str, install: bool, line: &(dyn Fn(String) + Send + Sync)) -> Option<String> {
    if !valid_id(id) {
        return Some("Unexpected package id.".into());
    }
    if !install && known_user_only(id) {
        let s = format!("Skipped: {name} only updates from your own (non-admin) account. Open it and let it update itself.");
        line(s.clone());
        return Some(s);
    }
    let log = data_sub("scripts").join(format!("winget-{}.log", safe_file(id))).to_string_lossy().to_string();
    let verb = if install { "install" } else { "upgrade" };
    let mut args = vec![verb, "--id", id, "--exact", "--silent", "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity", "--log", log.as_str()];
    let (mut code, mut out, mut to) = run_live("winget.exe", &args, 1_500_000, line);
    if code != 0 && out.to_lowercase().contains("--log") && out.contains("not") && out.len() < 600 {
        args.truncate(args.len() - 2);
        (code, out, to) = run_live("winget.exe", &args, 1_500_000, line);
    }
    let reason = explain(code, &out, to);
    let _ = std::fs::write(log_file(), format!("{}  {} ({})  exit {}\r\n{}\r\n{}\r\nwinget log: {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), name, id, code, out, reason.clone().unwrap_or_else(|| "OK".into()), log));
    match reason {
        None => {
            log_info(format!("{} {} (winget)", if install { "Installed" } else { "Updated" }, name));
            record(format!("{} app {}", if install { "Installed" } else { "Updated" }, name));
            None
        }
        Some(r) => {
            if is_user_only(code, &out.to_lowercase()) {
                remember_user_only(id);
            }
            log_info(format!("winget {verb} of {name} failed: {}", r.replace('\n', " | ")));
            Some(format!("{r}\nFull log: {log}"))
        }
    }
}

pub fn update(a: &AppUpdate) -> Option<String> {
    winget_live(&a.name, &a.id, false, &|_| {})
}

// ------------------------------------------------------------------ skip lists (same keys as 1.x)

pub const SKIP_APPS: &str = "upd_skip_apps";
pub const SKIP_DRIVERS: &str = "upd_skip_drivers";

fn clean_id(id: &str) -> String {
    id.replace(';', ",").replace(['\r', '\n'], " ").trim().to_string()
}
pub fn skipped(list: &str) -> std::collections::HashSet<String> {
    Settings::get(list, "").split(';').filter(|s| !s.is_empty()).map(|s| s.to_lowercase()).collect()
}
pub fn is_skipped(list: &str, id: &str) -> bool {
    skipped(list).contains(&clean_id(id).to_lowercase())
}
pub fn set_skip(list: &str, id: &str, skip: bool) {
    let mut v: Vec<String> = Settings::get(list, "").split(';').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
    let c = clean_id(id);
    v.retain(|x| !x.eq_ignore_ascii_case(&c));
    if skip {
        v.push(c);
    }
    Settings::set(list, &v.join(";"));
}

/// Apps that Update all would update.
pub fn all_apps(apps: &[AppUpdate]) -> Vec<AppUpdate> {
    let s = skipped(SKIP_APPS);
    apps.iter().filter(|a| a.status == "update" && !s.contains(&clean_id(&a.id).to_lowercase())).cloned().collect()
}

/// Program paths of running processes that belong to this app's install folder.
pub fn running_for(name: &str) -> Vec<u32> {
    let key = name.to_lowercase();
    if key.is_empty() {
        return vec![];
    }
    let rows = crate::apps::read_installed();
    let Some(row) = rows.iter().find(|x| {
        let n = x.name.to_lowercase();
        !x.loc_lower.is_empty() && (n == key || n.starts_with(&key) || key.starts_with(&n))
    }) else {
        return vec![];
    };
    let loc = row.loc_lower.clone();
    let me = std::process::id();
    crate::ops::snapshot()
        .into_iter()
        .filter(|(pid, _)| *pid != me)
        .filter(|(pid, _)| crate::ops::proc_path(*pid).map(|p| p.to_lowercase().starts_with(&loc)).unwrap_or(false))
        .map(|(pid, _)| pid)
        .collect()
}

/// `--appupdate`: the scheduled app update. Open apps are left alone.
pub fn run_headless() -> i32 {
    if has_winget().is_none() {
        log_info("App updates skipped: winget not found");
        return 2;
    }
    let (list, err) = match scan() {
        Ok(l) => (l, None),
        Err(e) => (vec![], Some(e)),
    };
    let todo = all_apps(&list);
    let mut sum = err.map(|e| format!("{e}\r\n")).unwrap_or_default();
    let mut bad = 0;
    for a in &todo {
        if !running_for(&a.name).is_empty() {
            sum += &format!("left alone (open): {}\r\n", a.name);
            continue;
        }
        let e = update(a);
        if e.is_some() {
            bad += 1;
        }
        sum += &format!("{}{}{}\r\n", if e.is_none() { "updated: " } else { "failed: " }, a.name, e.map(|x| format!(" - {}", x.lines().next().unwrap_or(""))).unwrap_or_default());
    }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(data_dir().join("app-update-log.txt")) {
        let _ = write!(f, "{}\r\n{}\r\n", chrono::Local::now().format("%Y-%m-%d %H:%M"), sum);
    }
    log_info(format!("Scheduled app update finished: {} tried, {} failed", todo.len(), bad));
    0
}

pub const TASK_NAME: &str = "IXC Ignite App Updates";
const OLD_TASK_NAME: &str = "IXC PC Ready App Updates";

pub fn schedule_state() -> &'static str {
    for n in [TASK_NAME, OLD_TASK_NAME] {
        let r = run("schtasks.exe", &["/Query", "/TN", n, "/XML"], 15000);
        if r.code == 0 {
            return if r.out.contains("ScheduleByMonth") { "Monthly" } else { "Weekly" };
        }
    }
    "Off"
}

pub fn set_schedule(mode: &str) -> Result<(), String> {
    run("schtasks.exe", &["/Delete", "/TN", OLD_TASK_NAME, "/F"], 15000);
    if mode == "Off" {
        run("schtasks.exe", &["/Delete", "/TN", TASK_NAME, "/F"], 15000);
        return Ok(());
    }
    let exe = std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
    let tr = format!("\"{exe}\" --appupdate");
    let mut a = vec!["/Create", "/TN", TASK_NAME, "/TR", tr.as_str()];
    a.extend(if mode == "Monthly" { ["/SC", "MONTHLY", "/D", "1"] } else { ["/SC", "WEEKLY", "/D", "SUN"] });
    a.extend(["/ST", "13:00", "/RL", "HIGHEST", "/F"]);
    let r = run("schtasks.exe", &a, 20000);
    if r.code == 0 { Ok(()) } else { Err(r.text().trim().to_string()) }
}

// ------------------------------------------------------------------ drivers

#[derive(Debug, Clone, Default)]
pub struct DriverRow {
    pub category: String,
    pub device: String,
    pub maker: String,
    pub version: String,
    pub link: String,
    pub link_text: String,
    pub date: Option<chrono::NaiveDate>,
    pub age_months: i32,
    pub builtin: bool,
    pub old: bool,
}

#[derive(Debug, Clone, Default)]
pub struct WuDriver {
    pub id: String,
    pub title: String,
    pub maker: String,
    pub model: String,
    pub date: String,
    pub cls: String,
    pub size: i64,
}

fn cat(cls: &str, name: &str) -> Option<&'static str> {
    match cls.to_uppercase().as_str() {
        "DISPLAY" => Some("Graphics"),
        "NET" => Some("Network"),
        "MEDIA" => Some("Audio"),
        "BLUETOOTH" => Some("Bluetooth"),
        "HDC" | "SCSIADAPTER" | "DISKDRIVE" => Some("Storage"),
        "SYSTEM" => {
            static R: OnceLock<Regex> = OnceLock::new();
            R.get_or_init(|| Regex::new(r"(?i)AMD|Chipset|Management Engine|SMBus|PSP|GPIO|Ryzen|Intel\(R\).*(Host Bridge|LPC|PCI Express Root)").unwrap()).is_match(name).then_some("Chipset and system")
        }
        _ => None,
    }
}

fn maker_link(d: &mut DriverRow) {
    let m = format!("{} {}", d.maker, d.device).to_lowercase();
    let (l, t) = if m.contains("nvidia") {
        ("https://www.nvidia.com/en-us/drivers/", "NVIDIA drivers")
    } else if Regex::new(r"advanced micro|\bamd\b|radeon|ryzen").unwrap().is_match(&m) {
        ("https://www.amd.com/en/support/download/drivers.html", "AMD drivers")
    } else if m.contains("intel") {
        ("https://www.intel.com/content/www/us/en/support/detect.html", "Intel driver tool")
    } else if m.contains("realtek") {
        ("https://www.realtek.com/Download", "Realtek downloads")
    } else if Regex::new(r"qualcomm|atheros|killer|mediatek|ralink|broadcom").unwrap().is_match(&m) {
        ("ms-settings:windowsupdate-optionalupdates", "Windows optional updates")
    } else {
        return;
    };
    d.link = l.into();
    d.link_text = t.into();
}

pub fn drivers_installed() -> (Vec<DriverRow>, Vec<String>) {
    use crate::win::{n, s, wmi};
    let skip = Regex::new(r"(?i)Virtual|WAN Miniport|Kernel Debug|Bluetooth Device \(|Microsoft Basic|Remote Desktop|Teredo|ISATAP|6to4|Loopback|Hyper-V|Standard (SATA|NVM)").unwrap();
    let mut res = vec![];
    let mut seen = std::collections::HashSet::new();
    let now = chrono::Local::now().date_naive();
    for o in wmi("root\\cimv2", "SELECT DeviceName,Manufacturer,DriverVersion,DriverDate,DeviceClass,DriverProviderName FROM Win32_PnPSignedDriver") {
        let name = s(&o, "DeviceName");
        let Some(c) = cat(&s(&o, "DeviceClass"), &name) else { continue };
        if name.is_empty() || (skip.is_match(&name) && c != "Graphics") {
            continue;
        }
        let ver = s(&o, "DriverVersion");
        if !seen.insert(format!("{c}|{name}|{ver}").to_lowercase()) {
            continue;
        }
        let maker = s(&o, "Manufacturer");
        let mut d = DriverRow { category: c.into(), device: name, maker: if maker.is_empty() { s(&o, "DriverProviderName") } else { maker }, version: ver, age_months: -1, ..Default::default() };
        d.date = crate::win::cim_date(&s(&o, "DriverDate")).map(|x| x.date());
        d.builtin = d.maker.to_lowercase().starts_with("microsoft") || d.date.map(|x| chrono::Datelike::year(&x) <= 2009).unwrap_or(false);
        if let Some(dt) = d.date {
            use chrono::Datelike;
            d.age_months = (now.year() - dt.year()) * 12 + now.month() as i32 - dt.month() as i32;
            let limit = match c {
                "Graphics" => 9,
                "Chipset and system" => 24,
                _ => 30,
            };
            d.old = !d.builtin && d.age_months > limit;
        }
        maker_link(&mut d);
        res.push(d);
    }
    let mut problems = vec![];
    for o in wmi("root\\cimv2", "SELECT Name,ConfigManagerErrorCode FROM Win32_PnPEntity WHERE ConfigManagerErrorCode <> 0") {
        let code = n(&o, "ConfigManagerErrorCode");
        if code == 22 {
            continue; // disabled on purpose
        }
        problems.push(format!(
            "{}  (error code {}{})",
            s(&o, "Name"),
            code,
            match code {
                28 => ": no driver installed",
                10 => ": device cannot start",
                _ => "",
            }
        ));
    }
    res.sort_by(|a, b| (a.category.as_str(), a.device.as_str()).cmp(&(b.category.as_str(), b.device.as_str())));
    (res, problems)
}

pub fn age_text(d: &DriverRow) -> String {
    match d.age_months {
        m if m < 0 => "date unknown".into(),
        m if d.builtin && m > 30 => "Windows built-in driver".into(),
        m if m < 1 => "this month".into(),
        m if m < 24 => format!("{m} month{} old", if m == 1 { "" } else { "s" }),
        m => format!("{} years old", m / 12),
    }
}

pub fn auto_driver_state() -> &'static str {
    use crate::core::reg::{Hive, read_i64};
    if read_i64(Hive::Hklm, r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate", "ExcludeWUDriversInQualityUpdate") == Some(1) {
        return "Windows Update is blocked from delivering drivers (a policy or tweak on this PC sets that).";
    }
    if read_i64(Hive::Hklm, r"SOFTWARE\Microsoft\Windows\CurrentVersion\DriverSearching", "SearchOrderConfig") == Some(0) {
        return "Windows is set not to look for drivers on Windows Update by itself, so none arrive automatically. The search button below still checks Windows Update when you ask.";
    }
    "Windows Update may deliver driver updates automatically with its monthly updates. You can also search for them yourself below."
}

pub const WU_OFF_TEXT: &str = "Windows Update is turned off on this PC, so it cannot offer drivers. Use the maker buttons next to each driver below.";

pub fn wu_off() -> bool {
    crate::core::reg::read_i64(crate::core::reg::Hive::Hklm, r"SYSTEM\CurrentControlSet\Services\wuauserv", "Start") == Some(4)
}

fn guid_ok(s: &str) -> bool {
    Regex::new(r"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$").unwrap().is_match(s)
}

pub fn search_windows_update() -> Result<Vec<WuDriver>, String> {
    if wu_off() {
        return Err(WU_OFF_TEXT.into());
    }
    let ps = r#"$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.Encoding]::UTF8
try {
  $s=New-Object -ComObject Microsoft.Update.Session
  $se=$s.CreateUpdateSearcher()
  $r=$se.Search("IsInstalled=0 and Type='Driver' and IsHidden=0")
  foreach($u in $r.Updates){
    $d=''; try{$d=$u.DriverVerDate.ToString('yyyy-MM-dd')}catch{}
    $sz=0; try{$sz=[int64]$u.MaxDownloadSize}catch{}
    Write-Output ('DRV|' + $u.Identity.UpdateID + '|' + $u.Title + '|' + $u.DriverManufacturer + '|' + $u.DriverModel + '|' + $d + '|' + $u.DriverClass + '|' + $sz)
  }
  Write-Output 'DONE'
} catch { Write-Output ('ERR|' + $_.Exception.Message) }"#;
    let r = powershell(ps, 240000);
    if r.timed_out {
        return Err("Windows Update took too long to answer.".into());
    }
    let mut l = vec![];
    let mut done = false;
    for line in r.out.lines() {
        if let Some(e) = line.strip_prefix("ERR|") {
            return Err(format!("Windows Update said: {e}"));
        }
        if line.starts_with("DONE") {
            done = true;
        }
        let Some(rest) = line.strip_prefix("DRV|") else { continue };
        let p: Vec<&str> = rest.split('|').collect();
        if p.len() < 7 || !guid_ok(p[0]) {
            continue;
        }
        l.push(WuDriver { id: p[0].into(), title: p[1].into(), maker: p[2].into(), model: p[3].into(), date: p[4].into(), cls: p[5].into(), size: p[6].trim().parse().unwrap_or(0) });
    }
    if !done && l.is_empty() {
        return Err(format!("Windows Update gave no answer. {}", r.err.trim()));
    }
    Ok(l)
}

pub fn driver_key(d: &WuDriver) -> String {
    clean_id(&if d.model.is_empty() { d.title.clone() } else { format!("{} {}", d.cls, d.model) })
}

/// Ok(reboot needed) or Err(reason).
pub fn install_windows_update(d: &WuDriver) -> Result<bool, String> {
    if !guid_ok(&d.id) {
        return Err("Unexpected update id.".into());
    }
    if wu_off() {
        return Err(WU_OFF_TEXT.into());
    }
    let ps = format!(
        r#"$ErrorActionPreference='Stop'
try {{
  $id='{}'
  $s=New-Object -ComObject Microsoft.Update.Session
  $se=$s.CreateUpdateSearcher()
  $r=$se.Search("IsInstalled=0 and Type='Driver' and IsHidden=0")
  $c=New-Object -ComObject Microsoft.Update.UpdateColl
  foreach($u in $r.Updates){{ if($u.Identity.UpdateID -eq $id){{ if(-not $u.EulaAccepted){{$u.AcceptEula()}}; [void]$c.Add($u) }} }}
  if($c.Count -eq 0){{ Write-Output 'RES|NOTFOUND'; exit 0 }}
  $dl=$s.CreateUpdateDownloader(); $dl.Updates=$c; [void]$dl.Download()
  $in=$s.CreateUpdateInstaller(); $in.Updates=$c; $ir=$in.Install()
  Write-Output ('RES|' + $ir.ResultCode + '|' + $ir.RebootRequired)
}} catch {{ Write-Output ('RES|ERR|' + $_.Exception.Message) }}"#,
        d.id
    );
    let r = powershell(&ps, 1_500_000);
    if r.timed_out {
        return Err("Took more than 25 minutes, stopped waiting.".into());
    }
    let Some(res) = r.out.lines().find(|x| x.starts_with("RES|")) else { return Err("Windows Update gave no answer.".into()) };
    let p: Vec<&str> = res.split('|').collect();
    match p.get(1).copied() {
        Some("NOTFOUND") => Err("Windows Update no longer offers this driver.".into()),
        Some("ERR") => Err(p.get(2).unwrap_or(&"Failed.").to_string()),
        Some("2") | Some("3") => {
            log_info(format!("Installed driver via Windows Update: {}", d.title));
            record(format!("Installed driver {}", d.title));
            Ok(p.get(2) == Some(&"True"))
        }
        Some(c) => Err(format!("Windows Update result code {c}.")),
        None => Err("Windows Update gave no answer.".into()),
    }
}

// ------------------------------------------------------------------ app catalog (install section)

pub struct CatalogApp {
    pub category: &'static str,
    pub name: &'static str,
    pub id: &'static str,
    pub what: &'static str,
}

const fn c(category: &'static str, name: &'static str, id: &'static str, what: &'static str) -> CatalogApp {
    CatalogApp { category, name, id, what }
}

/// Every entry installs the publisher's own package through winget (signed and checksum-checked by winget).
pub const CATALOG: &[CatalogApp] = &[
    c("Runtimes games need", "Visual C++ 2015-2022 (64-bit)", "Microsoft.VCRedist.2015+.x64", "Most games and launchers need it. Safe to install even if present."),
    c("Runtimes games need", "Visual C++ 2015-2022 (32-bit)", "Microsoft.VCRedist.2015+.x86", "32-bit games and tools need it."),
    c("Runtimes games need", "Visual C++ 2013 (64-bit)", "Microsoft.VCRedist.2013.x64", "Older games."),
    c("Runtimes games need", "Visual C++ 2013 (32-bit)", "Microsoft.VCRedist.2013.x86", "Older games."),
    c("Runtimes games need", "Visual C++ 2012 (64-bit)", "Microsoft.VCRedist.2012.x64", "Older games."),
    c("Runtimes games need", "Visual C++ 2010 (64-bit)", "Microsoft.VCRedist.2010.x64", "Older games."),
    c("Runtimes games need", "Visual C++ 2008 (32-bit)", "Microsoft.VCRedist.2008.x86", "Very old games."),
    c("Runtimes games need", "DirectX End-User Runtime", "Microsoft.DirectX", "The DirectX 9 to 11 extras (d3dx9, xinput1_3) that older games ask for."),
    c("Runtimes games need", ".NET Desktop Runtime 8", "Microsoft.DotNet.DesktopRuntime.8", "Apps and launchers built on .NET 8."),
    c("Runtimes games need", ".NET Desktop Runtime 9", "Microsoft.DotNet.DesktopRuntime.9", "Apps built on .NET 9."),
    c("Runtimes games need", "Java (Temurin 21)", "EclipseAdoptium.Temurin.21.JRE", "Minecraft mods and Java tools."),
    c("Game launchers", "Steam", "Valve.Steam", "Valve's store and launcher."),
    c("Game launchers", "Epic Games Launcher", "EpicGames.EpicGamesLauncher", "Fortnite and Epic store."),
    c("Game launchers", "EA app", "ElectronicArts.EADesktop", "EA games."),
    c("Game launchers", "Ubisoft Connect", "Ubisoft.Connect", "Ubisoft games."),
    c("Game launchers", "Battle.net", "Blizzard.BattleNet", "Blizzard and Call of Duty."),
    c("Game launchers", "GOG Galaxy", "GOG.Galaxy", "GOG games."),
    c("Game launchers", "Riot Client (VALORANT / League)", "RiotGames.Valorant.AP", "Installs VALORANT through Riot's own installer."),
    c("Game tools", "MSI Afterburner", "Guru3D.Afterburner", "GPU fan curve, power limit and monitoring."),
    c("Game tools", "RivaTuner Statistics Server", "Guru3D.RTSS", "Frame limiter and on-screen stats. The overlay to keep."),
    c("Game tools", "CapFrameX", "CXWorld.CapFrameX", "Measures FPS, 1% lows and frame times."),
    c("Game tools", "HWiNFO", "REALiX.HWiNFO", "Every sensor, including CPU temperature."),
    c("Game tools", "CPU-Z", "CPUID.CPU-Z", "CPU, board and RAM details."),
    c("Game tools", "GPU-Z", "TechPowerUp.GPU-Z", "Graphics card details."),
    c("Game tools", "CrystalDiskInfo", "CrystalDewWorld.CrystalDiskInfo", "Drive health."),
    c("Game tools", "CrystalDiskMark", "CrystalDewWorld.CrystalDiskMark", "Drive speed test."),
    c("Streaming and recording", "OBS Studio", "OBSProject.OBSStudio", "Streaming and recording."),
    c("Streaming and recording", "Streamlabs Desktop", "Streamlabs.Streamlabs", "Streaming with alerts built in."),
    c("Streaming and recording", "Elgato Camera Hub", "Elgato.CameraHub", "Elgato webcam settings."),
    c("Streaming and recording", "Elgato Wave Link", "Elgato.WaveLink", "Elgato microphone mixer."),
    c("Streaming and recording", "Elgato Stream Deck", "Elgato.StreamDeck", "Stream Deck software."),
    c("Streaming and recording", "VB-Audio Voicemeeter Banana", "VB-Audio.Voicemeeter.Banana", "Audio mixer for streaming."),
    c("Chat", "Discord", "Discord.Discord", "Voice and text chat."),
    c("Chat", "TeamSpeak", "TeamSpeakSystems.TeamSpeakClient", "Low-latency voice chat."),
    c("Chat", "Telegram", "Telegram.TelegramDesktop", "Messages."),
    c("Chat", "WhatsApp", "9NKSQGP7F2NH", "Messages (Microsoft Store package)."),
    c("Browsers", "Brave", "Brave.Brave", "Fast browser with ad blocking."),
    c("Browsers", "Firefox", "Mozilla.Firefox", "Mozilla's browser."),
    c("Browsers", "Google Chrome", "Google.Chrome", "Google's browser."),
    c("Media", "VLC", "VideoLAN.VLC", "Plays every video and audio file."),
    c("Media", "Spotify", "Spotify.Spotify", "Music. Installs for your own account."),
    c("Media", "K-Lite Codec Pack (Standard)", "CodecGuide.K-LiteCodecPack.Standard", "Codecs and Media Player Classic."),
    c("Media", "HandBrake", "HandBrake.HandBrake", "Video converter."),
    c("Utilities", "7-Zip", "7zip.7zip", "Opens zip, rar and 7z files."),
    c("Utilities", "Everything", "voidtools.Everything", "Finds any file instantly."),
    c("Utilities", "ShareX", "ShareX.ShareX", "Screenshots and screen clips."),
    c("Utilities", "Notepad++", "Notepad++.Notepad++", "Text editor."),
    c("Utilities", "PowerToys", "Microsoft.PowerToys", "Microsoft's power-user tools."),
    c("Utilities", "Revo Uninstaller", "RevoUninstaller.RevoUninstaller", "Uninstaller that also removes leftovers."),
    c("Utilities", "qBittorrent", "qBittorrent.qBittorrent", "Torrent client without ads."),
    c("Utilities", "AnyDesk", "AnyDesk.AnyDesk", "Remote desktop."),
    c("Utilities", "Windows Terminal", "Microsoft.WindowsTerminal", "Modern command line."),
    c("Development", "Visual Studio Code", "Microsoft.VisualStudioCode", "Code editor."),
    c("Development", "Git", "Git.Git", "Version control."),
    c("Development", "Node.js LTS", "OpenJS.NodeJS.LTS", "JavaScript runtime."),
    c("Development", "Python 3.12", "Python.Python.3.12", "Python."),
    c("Development", "Rust (rustup)", "Rustlang.Rustup", "Rust toolchain."),
];

/// Ids from the catalog that `winget list` shows as installed (lower case).
pub fn installed_ids() -> std::collections::HashSet<String> {
    list_all().unwrap_or_default().into_iter().map(|a| a.id.to_lowercase()).collect()
}

pub fn install(a: &CatalogApp, line: &(dyn Fn(String) + Send + Sync)) -> Option<String> {
    winget_live(a.name, a.id, true, line)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn winget_tables_parse() {
        let up = "   - \r   \\ \r\nName                 Id                   Version      Available    Source\n---------------------------------------------------------------------------\nBrave                Brave.Brave          131.1.73.97  131.1.73.101 winget\nDiscord              Discord.Discord      1.0.9175     1.0.9176     winget\n2 upgrades available.\n";
        let l = parse_table(up, 0).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].id, "Brave.Brave");
        assert_eq!(l[0].available, "131.1.73.101");
        assert_eq!(l[1].source, "winget");
        let all = "Name           Id                Version   Available Source\n-------------------------------------------------------------\nVLC media      VideoLAN.VLC      3.0.21              winget\nOld thing      ARP\\Machine\\X64  1.0\n7-Zip          7zip.7zip         23.01     24.08     winget\n";
        let a = parse_all(all, 0).unwrap();
        assert_eq!(a.len(), 3);
        assert_eq!(a[0].status, "ok");
        assert_eq!(a[1].status, "untracked");
        assert_eq!(a[2].status, "update");
        assert!(explain(0, "", false).is_none());
        assert!(explain(1, "Installer failed with exit code: 1618", false).unwrap().contains("1618"));
        assert!(explain(ERR_USER_ONLY, "", false).unwrap().contains("own Windows account"));
        let mut c = LineCleaner::default();
        assert_eq!(c.clean("  ██████▒▒▒▒  40%  ").unwrap().split_whitespace().collect::<Vec<_>>()[..2], ["Downloading", "40%"]);
        assert!(c.clean("  ██████▒▒▒  45%").is_none());
        assert!(c.clean(" - ").is_none());
        assert!(CATALOG.iter().all(|a| valid_id(a.id)));
        let mut ids = std::collections::HashSet::new();
        assert!(CATALOG.iter().all(|a| ids.insert(a.id)));
    }
}
