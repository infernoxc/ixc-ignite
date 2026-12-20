//! Startup & Services (port of StartMgr in Feature_Start.cs). Same switches Windows' own Task Manager uses
//! (StartupApproved bytes), scheduled tasks that run at logon or boot, and service start types.
//! Each item's original state is saved once under `start0|<kind>|<id>` so Reset puts it back.

use crate::core::{Settings, log_err, log_info, powershell, reg};
use crate::ops::svc;
use regex::Regex;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Run,
    Folder,
    Task,
    Service,
}

impl Kind {
    pub fn name(&self) -> &'static str {
        match self {
            Kind::Run => "Run",
            Kind::Folder => "Folder",
            Kind::Task => "Task",
            Kind::Service => "Service",
        }
    }
}

#[derive(Debug, Clone)]
pub struct StartItem {
    pub kind: Kind,
    pub name: String,
    pub command: String,
    pub source: String,
    pub enabled: bool,
    pub protected: bool,
    pub reason: String,
    pub hive: String,
    pub approved: String,
    pub value_name: String,
    pub task_path: String,
    pub svc_name: String,
}

impl StartItem {
    fn new(kind: Kind) -> Self {
        StartItem { kind, name: String::new(), command: String::new(), source: String::new(), enabled: false, protected: false, reason: String::new(), hive: String::new(), approved: String::new(), value_name: String::new(), task_path: String::new(), svc_name: String::new() }
    }
}

fn protected_svc() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)vgc|vgk|beservice|battleye|easyanticheat|eaanticheat|faceit|vanguard|defender|msmpeng|nissrv|windefend|security|firewall|nvidia|nvdisplay|radeon|amd |amdfend|amdrs|realtek|intel\(r\)|wlan|bluetooth|audio|asus|gigabyte|msi |armoury").unwrap())
}
fn protected_run() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)securityhealth|windowsdefender|vgtray|riot vanguard|realtek|nvidia|radeon|amd|rtkauduservice|igfx|processlasso|process lasso").unwrap())
}

pub fn is_protected_run(text: &str) -> bool {
    protected_run().is_match(text)
}
pub fn is_protected_svc(text: &str) -> bool {
    protected_svc().is_match(text)
}

fn hive(h: &str) -> reg::Hive {
    if h == "HKLM" { reg::Hive::Hklm } else { reg::Hive::Hkcu }
}

/// First byte of the StartupApproved value: even = on, odd = off. No value = on.
pub fn approved_bytes_enabled(b: &[u8]) -> bool {
    b.is_empty() || b[0] & 1 == 0
}

fn approved_enabled(h: &str, path: &str, name: &str) -> bool {
    match reg::read(hive(h), path, name) {
        Some(reg::Val::Bin(b)) => approved_bytes_enabled(&b),
        _ => true,
    }
}

pub fn approved_value(enable: bool, filetime: u64) -> Vec<u8> {
    let mut b = vec![0u8; 12];
    b[0] = if enable { 2 } else { 3 };
    if !enable {
        b[4..12].copy_from_slice(&filetime.to_le_bytes());
    }
    b
}

fn filetime_now() -> u64 {
    let unix = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64 / 100).unwrap_or(0);
    unix + 116_444_736_000_000_000
}

fn add_run(l: &mut Vec<StartItem>, h: &str, run: &str, approved: &str, source: &str) {
    for (n, v) in reg::values(hive(h), run) {
        if n.is_empty() {
            continue;
        }
        let mut s = StartItem::new(Kind::Run);
        s.command = v.to_text();
        s.name = n.clone();
        s.source = source.into();
        s.hive = h.into();
        s.value_name = n.clone();
        s.approved = approved.into();
        s.enabled = approved_enabled(h, approved, &n);
        if is_protected_run(&format!("{} {}", n, s.command)) {
            s.protected = true;
            s.reason = "Hardware or security helper - left alone".into();
        }
        l.push(s);
    }
}

pub fn startup_folder_user() -> String {
    std::env::var("APPDATA").map(|a| format!(r"{a}\Microsoft\Windows\Start Menu\Programs\Startup")).unwrap_or_default()
}
pub fn startup_folder_all() -> String {
    std::env::var("ProgramData").map(|a| format!(r"{a}\Microsoft\Windows\Start Menu\Programs\StartUp")).unwrap_or_default()
}

fn add_folder(l: &mut Vec<StartItem>, dir: &str, h: &str, source: &str) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let ap = if h == "HKLM" { r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder" } else { r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder" };
    for e in rd.flatten() {
        if !e.path().is_file() {
            continue;
        }
        let n = e.file_name().to_string_lossy().to_string();
        if n.eq_ignore_ascii_case("desktop.ini") {
            continue;
        }
        let mut s = StartItem::new(Kind::Folder);
        s.name = e.path().file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
        s.command = e.path().to_string_lossy().to_string();
        s.source = source.into();
        s.hive = h.into();
        s.value_name = n.clone();
        s.approved = ap.into();
        s.enabled = approved_enabled(h, ap, &n);
        l.push(s);
    }
}

pub fn run_items() -> Vec<StartItem> {
    let mut l = vec![];
    add_run(&mut l, "HKCU", r"Software\Microsoft\Windows\CurrentVersion\Run", r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run", "Current user");
    add_run(&mut l, "HKLM", r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run", r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run", "All users");
    add_run(&mut l, "HKLM", r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32", "All users (32-bit)");
    add_folder(&mut l, &startup_folder_user(), "HKCU", "Startup folder (you)");
    add_folder(&mut l, &startup_folder_all(), "HKLM", "Startup folder (all users)");
    l
}

fn set_approved(s: &StartItem, enable: bool) -> Result<(), String> {
    reg::write(hive(&s.hive), &s.approved, &s.value_name, &reg::Val::Bin(approved_value(enable, filetime_now()))).map_err(|e| e.to_string())
}

/// Parses the task lines written by the PowerShell lister: path \t name \t enabled \t command.
pub fn parse_tasks(out: &str) -> Vec<StartItem> {
    out.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
            if f.len() < 4 {
                return None;
            }
            let mut s = StartItem::new(Kind::Task);
            s.task_path = f[0].to_string();
            s.name = f[1].to_string();
            s.enabled = f[2] == "1";
            s.command = f[3].trim().to_string();
            s.source = "Scheduled task".into();
            if is_protected_run(&format!("{} {}", s.name, s.command)) {
                s.protected = true;
                s.reason = "Hardware or security helper - left alone".into();
            }
            Some(s)
        })
        .collect()
}

/// Non-Microsoft scheduled tasks that start at logon or boot.
pub fn task_items() -> Vec<StartItem> {
    let ps = r#"[Console]::OutputEncoding=[Text.Encoding]::UTF8
Get-ScheduledTask | Where-Object { $_.TaskPath -notlike '\Microsoft*' } | ForEach-Object {
  $t = $_
  $logon = @($t.Triggers | Where-Object { $_ -and ($_.CimClass.CimClassName -eq 'MSFT_TaskLogonTrigger' -or $_.CimClass.CimClassName -eq 'MSFT_TaskBootTrigger') }).Count -gt 0
  if ($logon) {
    $a = @($t.Actions)[0]; $cmd = ''
    if ($a -and $a.Execute) { $cmd = ($a.Execute + ' ' + $a.Arguments) }
    $en = if ($t.State -eq 'Disabled') { '0' } else { '1' }
    ($t.TaskPath + $t.TaskName) + "`t" + $t.TaskName + "`t" + $en + "`t" + ($cmd -replace "[`t`r`n]", ' ')
  }
}"#;
    let r = powershell(ps, 60000);
    if r.timed_out {
        log_err("tasks", "timed out");
    }
    parse_tasks(&r.out)
}

fn set_task(s: &StartItem, enable: bool) -> Result<(), String> {
    let (folder, name) = match s.task_path.rfind('\\') {
        Some(i) => (&s.task_path[..=i], &s.task_path[i + 1..]),
        None => ("\\", s.task_path.as_str()),
    };
    let ps = format!(
        "$ErrorActionPreference='Stop'; {} -TaskPath {} -TaskName {} | Out-Null; 'OK'",
        if enable { "Enable-ScheduledTask" } else { "Disable-ScheduledTask" },
        crate::core::ps_quote(folder),
        crate::core::ps_quote(name)
    );
    let r = powershell(&ps, 30000);
    if r.out.trim_end().ends_with("OK") { Ok(()) } else { Err(format!("{} {}", r.err.trim(), r.out.trim()).trim().to_string()) }
}

pub fn service_items(third_party: bool) -> Vec<StartItem> {
    let rows = crate::win::wmi("root\\cimv2", "SELECT Name,DisplayName,StartMode,State,PathName,Description FROM Win32_Service");
    let mut l = vec![];
    for o in rows {
        let name = crate::win::s(&o, "Name");
        let path = crate::win::s(&o, "PathName");
        let disp = crate::win::s(&o, "DisplayName");
        let mode = crate::win::s(&o, "StartMode");
        let lp = path.to_lowercase();
        let is_windows = lp.contains("\\windows\\") || lp.contains("svchost");
        if third_party == is_windows {
            continue;
        }
        let mut s = StartItem::new(Kind::Service);
        s.name = disp.clone();
        s.svc_name = name.clone();
        s.command = path.trim_matches('"').to_string();
        s.source = crate::win::s(&o, "State");
        s.enabled = mode == "Auto";
        s.reason = crate::win::s(&o, "Description");
        if is_protected_svc(&format!("{name} {disp} {path}")) {
            s.protected = true;
            s.reason = "Graphics, audio, network or security service - left alone".into();
        }
        l.push(s);
    }
    l
}

pub const OPTIONAL: &[(&str, &str, &str)] = &[
    ("DiagTrack", "Connected User Experiences and Telemetry", "Sends usage data to Microsoft. Safe to set to Manual."),
    ("MapsBroker", "Downloaded Maps Manager", "Only needed by the Maps app."),
    ("WerSvc", "Windows Error Reporting", "Uploads crash reports to Microsoft."),
    ("XblAuthManager", "Xbox Live Auth Manager", "Only needed for Xbox / Game Pass sign-in. Leave on if you use those."),
    ("XblGameSave", "Xbox Live Game Save", "Cloud saves for Xbox titles."),
    ("XboxNetApiSvc", "Xbox Live Networking", "Xbox networking features."),
    ("XboxGipSvc", "Xbox Accessory Management", "Only for Xbox controllers and accessories."),
    ("lfsvc", "Geolocation Service", "Location for apps. Not needed on a desktop."),
    ("RetailDemo", "Retail Demo Service", "Store demo mode. Never needed."),
    ("Fax", "Fax", "Never needed."),
    ("PhoneSvc", "Phone Service", "Phone Link calling."),
    ("RemoteRegistry", "Remote Registry", "Lets other PCs edit your registry. Better off."),
    ("SysMain", "SysMain (Superfetch)", "Preloads apps into RAM. Not useful on an SSD."),
    ("WSearch", "Windows Search indexer", "Indexes files in the background. Leave on if you search often."),
    ("TabletInputService", "Touch Keyboard and Handwriting", "Only for touch screens and pens."),
];

pub fn optional_windows_items() -> Vec<StartItem> {
    let all = service_items(false);
    OPTIONAL
        .iter()
        .filter_map(|(n, t, why)| {
            let mut s = all.iter().find(|x| x.svc_name.eq_ignore_ascii_case(n))?.clone();
            s.name = t.to_string();
            s.reason = why.to_string();
            s.protected = false;
            Some(s)
        })
        .collect()
}

pub fn key0(s: &StartItem) -> String {
    let id = match s.kind {
        Kind::Service => s.svc_name.clone(),
        Kind::Task => format!("{}\\{}", s.task_path, s.name),
        _ => format!("{}\\{}\\{}", s.hive, s.approved, s.value_name),
    };
    format!("start0|{}|{}", s.kind.name(), id).replace('=', "-").trim().to_string()
}

const SVC_ROOT: &str = r"SYSTEM\CurrentControlSet\Services\";

fn state_now(s: &StartItem) -> String {
    if s.kind != Kind::Service {
        return if s.enabled { "1".into() } else { "0".into() };
    }
    let k = format!("{SVC_ROOT}{}", s.svc_name);
    let v = reg::read_i64(reg::Hive::Hklm, &k, "Start").unwrap_or(3);
    let d = reg::read_i64(reg::Hive::Hklm, &k, "DelayedAutostart");
    let ty = if v == 2 { if d == Some(1) { "delayed-auto" } else { "auto" } } else if v == 4 { "disabled" } else { "demand" };
    format!("{}|{}", ty, d.map(|x| x.to_string()).unwrap_or_else(|| "-".into()))
}

fn put_delayed_flag(service: &str, flag: &str) {
    let k = format!("{SVC_ROOT}{service}");
    if !reg::key_exists(reg::Hive::Hklm, &k) {
        return;
    }
    match flag.parse::<u32>() {
        Ok(v) => {
            let _ = reg::write(reg::Hive::Hklm, &k, "DelayedAutostart", &reg::Val::Dword(v));
        }
        Err(_) => {
            let _ = reg::delete(reg::Hive::Hklm, &k, "DelayedAutostart");
        }
    }
}

pub fn changed(s: &StartItem) -> bool {
    !Settings::get(&key0(s), "").is_empty()
}

fn apply(s: &mut StartItem, enable: bool) -> Result<(), String> {
    match s.kind {
        Kind::Run | Kind::Folder => set_approved(s, enable)?,
        Kind::Task => set_task(s, enable)?,
        Kind::Service => {
            if !svc::set_start_type(&s.svc_name, if enable { 2 } else { 3 }, false) {
                return Err("Windows refused to change the service.".into());
            }
        }
    }
    s.enabled = enable;
    log_info(format!("Startup {} '{}' -> {}", s.kind.name(), s.name, if enable { "enabled" } else { "disabled" }));
    Ok(())
}

pub fn set_enabled(s: &mut StartItem, enable: bool) -> Result<(), String> {
    if Settings::get(&key0(s), "").is_empty() {
        Settings::set(&key0(s), &state_now(s));
    }
    apply(s, enable)
}

/// Puts one item back to its saved original. Ok(false) when this app never changed it.
pub fn reset(s: &mut StartItem) -> Result<bool, String> {
    let was = Settings::get(&key0(s), "");
    if was.is_empty() {
        return Ok(false);
    }
    if s.kind == Kind::Service {
        let p: Vec<&str> = was.split('|').collect();
        let (start, delayed) = match p[0] {
            "auto" => (2, false),
            "delayed-auto" => (2, true),
            "disabled" => (4, false),
            _ => (3, false),
        };
        if !svc::set_start_type(&s.svc_name, start, delayed) {
            return Err("Windows refused to change the service.".into());
        }
        if p.len() > 1 {
            put_delayed_flag(&s.svc_name, p[1]);
        }
        s.enabled = start == 2;
    } else {
        apply(s, was == "1")?;
    }
    Settings::set(&key0(s), "");
    log_info(format!("Startup {} '{}' reset", s.kind.name(), s.name));
    Ok(true)
}

pub fn all_items() -> Vec<StartItem> {
    let mut all = run_items();
    all.extend(task_items());
    all.extend(service_items(true));
    all.extend(optional_windows_items());
    all
}

pub fn reset_all() -> usize {
    let mut n = 0;
    for mut s in all_items() {
        match reset(&mut s) {
            Ok(true) => n += 1,
            Ok(false) => {}
            Err(e) => log_err(&format!("startup reset {}", s.name), e),
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_rules_match_windows_and_1x() {
        assert!(approved_bytes_enabled(&[]));
        assert!(approved_bytes_enabled(&[2, 0, 0]));
        assert!(!approved_bytes_enabled(&[3, 0, 0]));
        let b = approved_value(false, 0x0102030405060708);
        assert_eq!(b.len(), 12);
        assert_eq!(b[0], 3);
        assert_eq!(&b[4..12], &[8, 7, 6, 5, 4, 3, 2, 1]);
        assert_eq!(approved_value(true, 99), vec![2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(is_protected_run("SecurityHealth %windir%\\system32\\SecurityHealthSystray.exe"));
        assert!(!is_protected_run("Spotify C:\\Users\\x\\Spotify.exe"));
        assert!(is_protected_svc("vgc Vanguard"));
        let t = parse_tasks("\\Foo\\Bar\tBar\t1\tC:\\x.exe -a\r\n\\NVIDIA app\tNVIDIA app\t0\tnv.exe\nbad");
        assert_eq!(t.len(), 2);
        assert_eq!(key0(&t[0]), "start0|Task|\\Foo\\Bar\\Bar");
        assert!(t[1].protected && !t[1].enabled);
        let mut r = StartItem::new(Kind::Run);
        r.hive = "HKCU".into();
        r.approved = r"Software\X\Run".into();
        r.value_name = "A=B".into();
        assert_eq!(key0(&r), r"start0|Run|HKCU\Software\X\Run\A-B");
    }
}
