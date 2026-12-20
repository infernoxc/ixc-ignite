//! Shared basics: brand, data folder, log, change history, settings store, running programs, registry access.
//! The data folder and settings file are the same as in the 1.x (C#) version, so saved originals keep working.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

pub const NAME: &str = "IXC Ignite";
/// The 1.x name, used to find and migrate an older install.
pub const OLD_NAME: &str = "IXC PC Ready";
pub const EXE: &str = "IXC-Ignite.exe";
pub const OLD_EXE: &str = "IXC-PC-Ready.exe";
pub const MAKER: &str = "InFerNoxC";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const TAGLINE: &str = "Game boost, tuning and cleanup for Windows gamers";
pub const REPO_URL: &str = "https://github.com/infernoxc/ixc-pc-ready";
pub const REPO: &str = "infernoxc/ixc-pc-ready";

// ------------------------------------------------------------------ paths

static DATA_OVERRIDE: OnceLock<PathBuf> = OnceLock::new();

/// Tests point the data folder somewhere else so they never touch the real one.
pub fn set_data_dir(p: PathBuf) {
    let _ = fs::create_dir_all(&p);
    let _ = DATA_OVERRIDE.set(p);
}

pub fn data_dir() -> PathBuf {
    if let Some(p) = DATA_OVERRIDE.get() {
        return p.clone();
    }
    if cfg!(test) {
        let d = std::env::temp_dir().join(format!("ixc-ignite-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&d);
        return d;
    }
    let base = std::env::var_os("ProgramData").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    let d = base.join("InFerNoxC").join("PC-Ready");
    let _ = fs::create_dir_all(&d);
    d
}

pub fn data_sub(name: &str) -> PathBuf {
    let d = data_dir().join(name);
    let _ = fs::create_dir_all(&d);
    d
}

pub fn app_dir() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|x| x.to_path_buf())).unwrap_or_else(|| PathBuf::from("."))
}

pub fn local_now() -> chrono::DateTime<chrono::Local> {
    chrono::Local::now()
}

// ------------------------------------------------------------------ log

static LOG_LOCK: Mutex<()> = Mutex::new(());

fn log_write(level: &str, msg: &str) {
    let _g = LOG_LOCK.lock();
    let f = data_dir().join("pc-ready.log");
    if let Ok(m) = fs::metadata(&f) {
        if m.len() > 1_500_000 {
            let _ = fs::remove_file(&f);
        }
    }
    if let Ok(mut h) = fs::OpenOptions::new().create(true).append(true).open(&f) {
        let _ = write!(h, "{} [{}] {}\r\n", local_now().format("%Y-%m-%d %H:%M:%S"), level, msg);
    }
}

pub fn log_info(msg: impl AsRef<str>) {
    log_write("INFO", msg.as_ref());
}

pub fn log_err(where_: &str, err: impl std::fmt::Display) {
    log_write("ERROR", &format!("{where_}: {err}"));
}

// ------------------------------------------------------------------ change history (shown on Smart Tune and Settings)

pub fn history_file() -> PathBuf {
    data_dir().join("tune-history.txt")
}

pub fn record(line: impl AsRef<str>) {
    let _g = LOG_LOCK.lock();
    if let Ok(mut h) = fs::OpenOptions::new().create(true).append(true).open(history_file()) {
        let _ = write!(h, "{}  {}\r\n", local_now().format("%Y-%m-%d %H:%M"), line.as_ref());
    }
}

pub fn history(max: usize) -> Vec<String> {
    match fs::read_to_string(history_file()) {
        Ok(s) => s.lines().rev().filter(|l| !l.trim().is_empty()).take(max).map(|l| l.to_string()).collect(),
        Err(_) => vec![],
    }
}

// ------------------------------------------------------------------ formatting

pub fn bytes(b: f64) -> String {
    let u = ["B", "KB", "MB", "GB", "TB"];
    let (mut b, mut i) = (b, 0);
    while b >= 1024.0 && i < u.len() - 1 {
        b /= 1024.0;
        i += 1;
    }
    if i <= 1 { format!("{:.0} {}", b, u[i]) } else { format!("{:.1} {}", b, u[i]) }
}

pub fn mb(mb: f64) -> String {
    if mb >= 1024.0 { format!("{:.1} GB", mb / 1024.0) } else { format!("{:.0} MB", mb) }
}

pub fn plural(n: usize, word: &str) -> String {
    format!("{} {}{}", n, word, if n == 1 { "" } else { "s" })
}

// ------------------------------------------------------------------ running programs

#[derive(Debug, Default, Clone)]
pub struct RunResult {
    pub code: i32,
    pub out: String,
    pub err: String,
    pub timed_out: bool,
}

impl RunResult {
    pub fn ok(&self) -> bool {
        self.code == 0 && !self.timed_out
    }
    pub fn text(&self) -> String {
        format!("{}{}", self.out, self.err)
    }
}

#[cfg(windows)]
pub fn hidden(cmd: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000) // CREATE_NO_WINDOW
}
#[cfg(not(windows))]
pub fn hidden(cmd: &mut Command) -> &mut Command {
    cmd
}

/// Decodes console output: UTF-8 when valid, otherwise the OEM code page bytes as Latin-1.
pub fn decode(b: &[u8]) -> String {
    match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        Err(_) => {
            // UTF-16LE (some Windows tools) has many zero bytes
            if b.len() >= 4 && b.iter().skip(1).step_by(2).take(16).filter(|x| **x == 0).count() > 6 {
                let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                return String::from_utf16_lossy(&u);
            }
            b.iter().map(|&c| c as char).collect()
        }
    }
}

/// Runs a program with no window, waits up to `timeout_ms`, returns its exit code and output.
pub fn run(file: &str, args: &[&str], timeout_ms: u64) -> RunResult {
    let mut r = RunResult { code: -1, ..Default::default() };
    let mut cmd = Command::new(file);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    hidden(&mut cmd);
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            r.err = e.to_string();
            return r;
        }
    };
    let mut so = child.stdout.take();
    let mut se = child.stderr.take();
    let t1 = std::thread::spawn(move || {
        let mut v = vec![];
        if let Some(s) = so.as_mut() {
            let _ = std::io::Read::read_to_end(s, &mut v);
        }
        v
    });
    let t2 = std::thread::spawn(move || {
        let mut v = vec![];
        if let Some(s) = se.as_mut() {
            let _ = std::io::Read::read_to_end(s, &mut v);
        }
        v
    });
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(st)) => {
                r.code = st.code().unwrap_or(-1);
                break;
            }
            Ok(None) => {
                if start.elapsed() > Duration::from_millis(timeout_ms) {
                    r.timed_out = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(e) => {
                r.err = e.to_string();
                break;
            }
        }
    }
    r.out = decode(&t1.join().unwrap_or_default());
    let e = decode(&t2.join().unwrap_or_default());
    if !e.is_empty() {
        r.err.push_str(&e);
    }
    r
}

/// Runs a PowerShell command (no profile, no window).
pub fn powershell(script: &str, timeout_ms: u64) -> RunResult {
    // -EncodedCommand: no command-line quoting problems with quotes, backslashes or non-English text
    let full = format!("$ProgressPreference='SilentlyContinue'; [Console]::OutputEncoding=[Text.Encoding]::UTF8; $OutputEncoding=[Text.Encoding]::UTF8\n{script}");
    let utf16: Vec<u8> = full.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
    run("powershell.exe", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &base64(&utf16)], timeout_ms)
}

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

/// Quotes a value for use inside a single-quoted PowerShell string.
pub fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// Opens a file, folder or web address with the program Windows has for it.
pub fn open(target: &str) {
    let mut cmd = Command::new("explorer.exe");
    cmd.arg(target);
    if let Err(e) = cmd.spawn() {
        log_err("open", e);
    }
}

pub fn open_url(url: &str) {
    let mut cmd = Command::new("rundll32.exe");
    cmd.args(["url.dll,FileProtocolHandler", url]);
    if let Err(e) = cmd.spawn() {
        log_err("open url", e);
    }
}

// ------------------------------------------------------------------ settings store (key=value in ProgramData)

static SETTINGS: OnceLock<Mutex<Option<BTreeMap<String, (String, String)>>>> = OnceLock::new();

fn settings_path() -> PathBuf {
    data_dir().join("settings.ini")
}

fn with_settings<R>(f: impl FnOnce(&mut BTreeMap<String, (String, String)>) -> R) -> R {
    let m = SETTINGS.get_or_init(|| Mutex::new(None));
    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        // keys are case-insensitive like the 1.x version: stored lower-cased, original spelling kept for writing
        let mut d = BTreeMap::new();
        if let Ok(s) = fs::read_to_string(settings_path()) {
            for line in s.lines() {
                if let Some(i) = line.find('=') {
                    if i > 0 {
                        let k = line[..i].trim().to_string();
                        d.insert(k.to_lowercase(), (k, line[i + 1..].trim().to_string()));
                    }
                }
            }
        }
        *g = Some(d);
    }
    f(g.as_mut().unwrap())
}

pub struct Settings;

impl Settings {
    pub fn get(key: &str, def: &str) -> String {
        with_settings(|d| d.get(&key.to_lowercase()).map(|v| v.1.clone()).unwrap_or_else(|| def.to_string()))
    }
    pub fn get_opt(key: &str) -> Option<String> {
        with_settings(|d| d.get(&key.to_lowercase()).map(|v| v.1.clone()))
    }
    pub fn get_bool(key: &str, def: bool) -> bool {
        let v = Self::get(key, if def { "1" } else { "0" });
        v == "1" || v.eq_ignore_ascii_case("true")
    }
    pub fn set(key: &str, val: &str) {
        with_settings(|d| {
            let lk = key.to_lowercase();
            let name = d.get(&lk).map(|v| v.0.clone()).unwrap_or_else(|| key.to_string());
            d.insert(lk, (name, val.to_string()));
            let mut s = String::new();
            for (_, (k, v)) in d.iter() {
                s.push_str(k);
                s.push('=');
                s.push_str(v);
                s.push_str("\r\n");
            }
            if let Err(e) = fs::write(settings_path(), s) {
                log_err("settings write", e);
            }
        })
    }
    pub fn set_bool(key: &str, v: bool) {
        Self::set(key, if v { "1" } else { "0" })
    }
    /// Keys starting with a prefix (for listing saved originals).
    pub fn keys_with_prefix(prefix: &str) -> Vec<(String, String)> {
        let p = prefix.to_lowercase();
        with_settings(|d| d.iter().filter(|(k, v)| k.starts_with(&p) && !v.1.is_empty()).map(|(_, v)| (v.0.clone(), v.1.clone())).collect())
    }
    /// Forget the cached values, so the file on disk is read again.
    pub fn reload() {
        let m = SETTINGS.get_or_init(|| Mutex::new(None));
        *m.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
    pub fn raw_text() -> String {
        fs::read_to_string(settings_path()).unwrap_or_default()
    }
    pub fn write_raw(text: &str) -> std::io::Result<()> {
        fs::write(settings_path(), text)?;
        Self::reload();
        Ok(())
    }
}

const THIS_PC_ONLY: &[&str] = &["bk.", "svcbk.", "start0|", "vk0|", "tb0|", "dpi0|", "dns_backup", "pagefile_backup", "pagefile_changed", "gm_paused", "gm_toast_bk", "win_"];

/// A saved original or window position: true for this PC only.
pub fn is_this_pc_only(line: &str) -> bool {
    let l = line.to_lowercase();
    THIS_PC_ONLY.iter().any(|p| l.starts_with(p))
}

/// The choices to carry to another PC.
pub fn portable(settings_text: &str) -> String {
    settings_text.lines().filter(|l| !l.trim().is_empty() && !is_this_pc_only(l)).collect::<Vec<_>>().join("\r\n")
}

/// Imported choices plus the saved originals of the PC doing the import.
pub fn merge(imported: &str, current: &str) -> String {
    let mut v: Vec<&str> = imported.lines().filter(|l| !l.trim().is_empty() && !is_this_pc_only(l)).collect();
    v.extend(current.lines().filter(|l| !l.trim().is_empty() && is_this_pc_only(l)));
    v.join("\r\n") + "\r\n"
}

// ------------------------------------------------------------------ registry

pub mod reg {
    //! Registry access used everywhere. On other systems every call reports "not set" so tests of the
    //! pure logic still build there.

    #[derive(Debug, Clone, PartialEq)]
    pub enum Val {
        Dword(u32),
        Qword(u64),
        Str(String),
        ExpandStr(String),
        Multi(Vec<String>),
        Bin(Vec<u8>),
    }

    impl Val {
        /// The value as the 1.x version wrote it in saved originals (Convert.ToString of a .NET object).
        pub fn to_text(&self) -> String {
            match self {
                Val::Dword(d) => (*d as i32).to_string(),
                Val::Qword(q) => (*q as i64).to_string(),
                Val::Str(s) | Val::ExpandStr(s) => s.clone(),
                Val::Multi(v) => v.join("\n"),
                Val::Bin(b) => b.iter().map(|x| format!("{:02X}", x)).collect(),
            }
        }
        pub fn as_i64(&self) -> Option<i64> {
            match self {
                Val::Dword(d) => Some(*d as i32 as i64),
                Val::Qword(q) => Some(*q as i64),
                Val::Str(s) | Val::ExpandStr(s) => s.trim().parse().ok(),
                _ => None,
            }
        }
        pub fn as_str(&self) -> Option<&str> {
            match self {
                Val::Str(s) | Val::ExpandStr(s) => Some(s),
                _ => None,
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Hive {
        Hklm,
        Hkcu,
        Hku,
        Hkcr,
    }

    impl Hive {
        pub fn parse(s: &str) -> Hive {
            match s.to_uppercase().as_str() {
                "HKLM" | "HKEY_LOCAL_MACHINE" => Hive::Hklm,
                "HKU" | "HKEY_USERS" => Hive::Hku,
                "HKCR" | "HKEY_CLASSES_ROOT" => Hive::Hkcr,
                _ => Hive::Hkcu,
            }
        }
        pub fn name(&self) -> &'static str {
            match self {
                Hive::Hklm => "HKLM",
                Hive::Hkcu => "HKCU",
                Hive::Hku => "HKU",
                Hive::Hkcr => "HKCR",
            }
        }
    }

    #[cfg(windows)]
    mod imp {
        use super::*;
        use winreg::RegKey;
        use winreg::enums::*;

        fn root(h: Hive) -> RegKey {
            RegKey::predef(match h {
                Hive::Hklm => HKEY_LOCAL_MACHINE,
                Hive::Hkcu => HKEY_CURRENT_USER,
                Hive::Hku => HKEY_USERS,
                Hive::Hkcr => HKEY_CLASSES_ROOT,
            })
        }

        fn open(h: Hive, sub: &str, write: bool) -> std::io::Result<RegKey> {
            // 64-bit view always, like the 1.x version running as a 64-bit process
            let flags = if write { KEY_READ | KEY_WRITE | KEY_WOW64_64KEY } else { KEY_READ | KEY_WOW64_64KEY };
            root(h).open_subkey_with_flags(sub, flags)
        }

        pub fn read(h: Hive, sub: &str, name: &str) -> Option<Val> {
            let k = open(h, sub, false).ok()?;
            let raw = k.get_raw_value(name).ok()?;
            Some(from_raw(raw))
        }

        fn from_raw(raw: winreg::RegValue) -> Val {
            let b: &[u8] = &raw.bytes[..];
            match raw.vtype {
                REG_DWORD if b.len() >= 4 => Val::Dword(u32::from_le_bytes([b[0], b[1], b[2], b[3]])),
                REG_QWORD if b.len() >= 8 => Val::Qword(u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])),
                REG_SZ | REG_EXPAND_SZ | REG_MULTI_SZ => {
                    let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                    let s = String::from_utf16_lossy(&u);
                    match raw.vtype {
                        REG_MULTI_SZ => Val::Multi(s.split('\0').filter(|x| !x.is_empty()).map(|x| x.to_string()).collect()),
                        REG_EXPAND_SZ => Val::ExpandStr(s.trim_end_matches('\0').to_string()),
                        _ => Val::Str(s.trim_end_matches('\0').to_string()),
                    }
                }
                _ => Val::Bin(b.to_vec()),
            }
        }

        pub fn write(h: Hive, sub: &str, name: &str, v: &Val) -> std::io::Result<()> {
            let (k, _) = root(h).create_subkey_with_flags(sub, KEY_READ | KEY_WRITE | KEY_WOW64_64KEY)?;
            match v {
                Val::Dword(d) => k.set_value(name, d),
                Val::Qword(q) => k.set_value(name, q),
                Val::Str(s) => k.set_value(name, s),
                Val::ExpandStr(s) => {
                    let mut bytes: Vec<u8> = s.encode_utf16().chain(std::iter::once(0)).flat_map(|c| c.to_le_bytes()).collect();
                    if bytes.is_empty() {
                        bytes = vec![0, 0];
                    }
                    k.set_raw_value(name, &winreg::RegValue { bytes: bytes.into(), vtype: REG_EXPAND_SZ })
                }
                Val::Multi(m) => k.set_value(name, m),
                Val::Bin(b) => k.set_raw_value(name, &winreg::RegValue { bytes: b.clone().into(), vtype: REG_BINARY }),
            }
        }

        pub fn delete(h: Hive, sub: &str, name: &str) -> std::io::Result<()> {
            match open(h, sub, true) {
                Ok(k) => match k.delete_value(name) {
                    Ok(()) => Ok(()),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                    Err(e) => Err(e),
                },
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(e),
            }
        }

        pub fn delete_key(h: Hive, sub: &str) -> std::io::Result<()> {
            match root(h).delete_subkey_all(sub) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                r => r,
            }
        }

        pub fn subkeys(h: Hive, sub: &str) -> Vec<String> {
            open(h, sub, false).map(|k| k.enum_keys().filter_map(|x| x.ok()).collect()).unwrap_or_default()
        }

        pub fn values(h: Hive, sub: &str) -> Vec<(String, Val)> {
            open(h, sub, false).map(|k| k.enum_values().filter_map(|x| x.ok()).map(|(n, v)| (n, from_raw(v))).collect()).unwrap_or_default()
        }

        pub fn key_exists(h: Hive, sub: &str) -> bool {
            open(h, sub, false).is_ok()
        }
    }

    #[cfg(not(windows))]
    mod imp {
        use super::*;
        pub fn read(_: Hive, _: &str, _: &str) -> Option<Val> {
            None
        }
        pub fn write(_: Hive, _: &str, _: &str, _: &Val) -> std::io::Result<()> {
            Err(std::io::Error::other("registry needs Windows"))
        }
        pub fn delete(_: Hive, _: &str, _: &str) -> std::io::Result<()> {
            Ok(())
        }
        pub fn delete_key(_: Hive, _: &str) -> std::io::Result<()> {
            Ok(())
        }
        pub fn subkeys(_: Hive, _: &str) -> Vec<String> {
            vec![]
        }
        pub fn values(_: Hive, _: &str) -> Vec<(String, Val)> {
            vec![]
        }
        pub fn key_exists(_: Hive, _: &str) -> bool {
            false
        }
    }

    pub use imp::*;

    pub fn read_i64(h: Hive, sub: &str, name: &str) -> Option<i64> {
        read(h, sub, name).and_then(|v| v.as_i64())
    }
    pub fn read_string(h: Hive, sub: &str, name: &str) -> Option<String> {
        read(h, sub, name).map(|v| v.to_text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base64_matches_the_standard() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn sizes_read_like_before() {
        assert_eq!(bytes(512.0), "512 B");
        assert_eq!(bytes(2048.0), "2 KB");
        assert_eq!(bytes(5.5 * 1024.0 * 1024.0), "5.5 MB");
        assert_eq!(mb(2048.0), "2.0 GB");
        assert_eq!(mb(300.0), "300 MB");
    }

    #[test]
    fn portable_settings_leave_this_pcs_originals_behind() {
        let s = "tune_level=Gaming\r\nbk.prio.0=V:2\r\nstart0|x=1\r\nrestore_auto=1\r\n";
        assert_eq!(portable(s), "tune_level=Gaming\r\nrestore_auto=1");
        let m = merge("tune_level=Competitive\r\nbk.other.0=V:9", s);
        assert!(m.contains("tune_level=Competitive") && m.contains("bk.prio.0=V:2") && !m.contains("bk.other"));
    }

    #[test]
    fn dword_text_matches_dotnet() {
        assert_eq!(reg::Val::Dword(0xFFFF_FFFF).to_text(), "-1");
        assert_eq!(reg::Val::Dword(38).to_text(), "38");
    }

    #[test]
    fn settings_round_trip_case_insensitive() {
        let d = std::env::temp_dir().join(format!("ixc-core-test-{}", std::process::id()));
        set_data_dir(d.clone());
        Settings::set("Some_Key", "1");
        assert_eq!(Settings::get("some_key", ""), "1");
        Settings::reload();
        assert!(Settings::get_bool("SOME_KEY", false));
        let _ = std::fs::remove_dir_all(d);
    }
}
