//! Self-install, uninstall, start-with-Windows, single instance and the in-app updater (ports of Installer.cs,
//! Updater.cs and AutoStart). Updates come only from this project's GitHub releases and are SHA-256 checked.

use crate::core::{EXE, NAME, OLD_EXE, OLD_NAME, REPO_URL, Settings, VERSION, log_err, log_info, reg, run};
use std::path::{Path, PathBuf};

const UNINSTALL_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\IXC-Ignite";
const OLD_UNINSTALL_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\IXC-PC-Ready";
const LINK: &str = "IXC Ignite.lnk";
const OLD_LINK: &str = "IXC PC Ready.lnk";
const TASK: &str = "IXC Ignite";
const OLD_TASK: &str = "IXC PC Ready";

fn pf() -> String {
    std::env::var("ProgramW6432").or_else(|_| std::env::var("ProgramFiles")).unwrap_or_else(|_| r"C:\Program Files".into())
}
pub fn install_dir() -> PathBuf {
    PathBuf::from(pf()).join("InFerNoxC").join(NAME)
}
pub fn old_install_dir() -> PathBuf {
    PathBuf::from(pf()).join("InFerNoxC").join(OLD_NAME)
}
pub fn installed_exe() -> PathBuf {
    install_dir().join(EXE)
}
pub fn me() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}
fn same(a: &Path, b: &Path) -> bool {
    let (x, y) = (std::fs::canonicalize(a).unwrap_or(a.to_path_buf()), std::fs::canonicalize(b).unwrap_or(b.to_path_buf()));
    x.to_string_lossy().eq_ignore_ascii_case(&y.to_string_lossy())
}
pub fn is_installed_copy() -> bool {
    same(&me(), &installed_exe())
}
/// Running from the 1.x install folder (the 1.x updater replaced its own exe with this one).
pub fn is_old_location() -> bool {
    same(&me(), &old_install_dir().join(OLD_EXE))
}
fn common_desktop() -> PathBuf {
    PathBuf::from(std::env::var("PUBLIC").unwrap_or_else(|_| r"C:\Users\Public".into())).join("Desktop")
}
fn common_programs() -> PathBuf {
    PathBuf::from(std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into())).join(r"Microsoft\Windows\Start Menu\Programs")
}

/// The signed-in user's own folder (Desktop, Programs ...), wherever Windows keeps it (it can be redirected).
fn user_folder(name: &str) -> Option<PathBuf> {
    reg::read_string(reg::Hive::Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders", name).filter(|p| !p.is_empty()).map(PathBuf::from)
}

pub fn refresh_version() {
    if is_installed_copy() && reg::read_string(reg::Hive::Hklm, UNINSTALL_KEY, "DisplayVersion").as_deref() != Some(VERSION) {
        let _ = reg::write(reg::Hive::Hklm, UNINSTALL_KEY, "DisplayVersion", &reg::Val::Str(VERSION.into()));
    }
}

pub fn should_offer(args: &[String]) -> bool {
    !is_installed_copy() && !args.iter().any(|a| a.eq_ignore_ascii_case("--portable") || a.eq_ignore_ascii_case("--tray")) && !Settings::get_bool("install_declined", false)
}

fn make_link(path: &Path, target: &Path) -> Result<(), String> {
    let q = crate::core::ps_quote;
    let ps = format!(
        "$s=New-Object -ComObject WScript.Shell; $l=$s.CreateShortcut({}); $l.TargetPath={}; $l.WorkingDirectory={}; $l.Description={}; $l.IconLocation={}; $l.Save(); 'OK'",
        q(&path.to_string_lossy()),
        q(&target.to_string_lossy()),
        q(&target.parent().unwrap_or(Path::new("")).to_string_lossy()),
        q(&format!("{NAME} - made by InFerNoxC")),
        q(&format!("{},0", target.to_string_lossy()))
    );
    let r = crate::core::powershell(&ps, 30000);
    if r.out.contains("OK") { Ok(()) } else { Err(r.text()) }
}

fn stop_copies_at(path: &Path) {
    let mine = std::process::id();
    for name in [EXE, OLD_EXE] {
        for pid in crate::ops::pids_by_name(name) {
            if pid != mine && crate::ops::proc_path(pid).map(|p| same(Path::new(&p), path)).unwrap_or(false) {
                crate::ops::kill(pid);
            }
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(500));
}

/// Copies this exe to Program Files, adds Desktop and Start Menu icons and an Apps & features entry,
/// and removes the 1.x install (its settings and backups stay, they are shared).
pub fn install() -> Result<(), String> {
    let dir = install_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let target = installed_exe();
    stop_copies_at(&target);
    if !same(&me(), &target) {
        std::fs::copy(me(), &target).map_err(|e| format!("Could not copy the program: {e}"))?;
    }
    make_link(&common_desktop().join(LINK), &target).map_err(|e| format!("Desktop icon: {e}"))?;
    make_link(&common_programs().join(LINK), &target).map_err(|e| format!("Start Menu icon: {e}"))?;
    let k = UNINSTALL_KEY;
    let h = reg::Hive::Hklm;
    let size = std::fs::metadata(&target).map(|m| (m.len() / 1024) as u32).unwrap_or(0);
    for (n, v) in [
        ("DisplayName", reg::Val::Str(NAME.into())),
        ("Publisher", reg::Val::Str("InFerNoxC".into())),
        ("DisplayVersion", reg::Val::Str(VERSION.into())),
        ("DisplayIcon", reg::Val::Str(target.to_string_lossy().into())),
        ("InstallLocation", reg::Val::Str(dir.to_string_lossy().into())),
        ("URLInfoAbout", reg::Val::Str(REPO_URL.into())),
        ("UninstallString", reg::Val::Str(format!("\"{}\" --uninstall", target.to_string_lossy()))),
        ("NoModify", reg::Val::Dword(1)),
        ("NoRepair", reg::Val::Dword(1)),
        ("EstimatedSize", reg::Val::Dword(size)),
    ] {
        reg::write(h, k, n, &v).map_err(|e| format!("Apps & features entry: {e}"))?;
    }
    remove_old_install();
    log_info(format!("Installed to {}", dir.display()));
    Ok(())
}

/// Takes away the 1.x (IXC PC Ready) icons, task, Apps entry and folder. Shared data is kept.
pub fn remove_old_install() {
    let had_autostart = run("schtasks.exe", &["/Query", "/TN", OLD_TASK], 15000).code == 0;
    if had_autostart {
        run("schtasks.exe", &["/Delete", "/TN", OLD_TASK, "/F"], 15000);
        let _ = enable_autostart();
    }
    let _ = std::fs::remove_file(common_desktop().join(OLD_LINK));
    let _ = std::fs::remove_file(common_programs().join(OLD_LINK));
    // 1.x could also leave its icon on the user's own Desktop or Start Menu
    for f in ["Desktop", "Programs"] {
        if let Some(d) = user_folder(f) {
            let _ = std::fs::remove_file(d.join(OLD_LINK));
        }
    }
    let _ = reg::delete_key(reg::Hive::Hklm, OLD_UNINSTALL_KEY);
    let old = old_install_dir();
    if old.exists() {
        stop_copies_at(&old.join(OLD_EXE));
        if is_old_location() {
            delete_later(&old);
        } else if std::fs::remove_dir_all(&old).is_err() {
            delete_later(&old);
        }
    }
}

/// Removes a folder a few seconds after this program has exited.
fn delete_later(dir: &Path) {
    let mut cmd = std::process::Command::new("cmd.exe");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.raw_arg(format!("/c ping -n 4 127.0.0.1 >nul & rmdir /s /q \"{}\"", dir.display()));
    }
    crate::core::hidden(&mut cmd);
    let _ = cmd.spawn();
}

pub fn uninstall() -> Result<(), String> {
    stop_copies_at(&installed_exe());
    let _ = disable_autostart();
    let _ = std::fs::remove_file(common_desktop().join(LINK));
    let _ = std::fs::remove_file(common_programs().join(LINK));
    let _ = reg::delete_key(reg::Hive::Hklm, UNINSTALL_KEY);
    delete_later(&install_dir());
    log_info("Uninstalled");
    Ok(())
}

// ------------------------------------------------------------------ start with Windows (tray)

pub fn autostart_on() -> bool {
    run("schtasks.exe", &["/Query", "/TN", TASK], 15000).code == 0
}
pub fn enable_autostart() -> Result<(), String> {
    let exe = if installed_exe().exists() { installed_exe() } else { me() };
    let tr = format!("\"{}\" --tray", exe.display());
    let r = run("schtasks.exe", &["/Create", "/TN", TASK, "/TR", &tr, "/SC", "ONLOGON", "/RL", "HIGHEST", "/F"], 20000);
    if r.code == 0 { Ok(()) } else { Err(r.text().trim().into()) }
}
pub fn disable_autostart() -> Result<(), String> {
    let r = run("schtasks.exe", &["/Delete", "/TN", TASK, "/F"], 15000);
    if r.code == 0 { Ok(()) } else { Err(r.text().trim().into()) }
}

// ------------------------------------------------------------------ single instance

#[cfg(windows)]
pub fn take_single_instance(wait_ms: u32) -> bool {
    use windows::Win32::Foundation::{WAIT_ABANDONED, WAIT_OBJECT_0};
    use windows::Win32::System::Threading::{CreateMutexW, WaitForSingleObject};
    use windows::core::w;
    unsafe {
        let Ok(h) = CreateMutexW(None, false, w!("Global\\InFerNoxC-IXC-Ignite")) else { return true };
        let r = WaitForSingleObject(h, wait_ms);
        // the handle is kept open for the life of the process on purpose
        r == WAIT_OBJECT_0 || r == WAIT_ABANDONED
    }
}
#[cfg(not(windows))]
pub fn take_single_instance(_: u32) -> bool {
    true
}

// ------------------------------------------------------------------ updater

#[derive(Debug, Clone, Default)]
pub struct UpdateInfo {
    pub ok: bool,
    pub error: String,
    pub tag: String,
    pub notes: String,
    pub page_url: String,
    pub exe_url: String,
    pub hash_url: String,
    pub exe_size: u64,
    pub newer: bool,
}

impl UpdateInfo {
    pub fn summary(&self) -> String {
        if !self.ok {
            self.error.clone()
        } else if self.newer {
            format!("Version {} is available", self.tag.trim_start_matches(['v', 'V']))
        } else {
            format!("You have the latest version ({VERSION})")
        }
    }
}

pub fn parse_version(tag: &str) -> Option<(u32, u32, u32)> {
    let re = regex::Regex::new(r"(\d+)\.(\d+)(?:\.(\d+))?").unwrap();
    let c = re.captures(tag)?;
    Some((c[1].parse().ok()?, c[2].parse().ok()?, c.get(3).map(|m| m.as_str().parse().unwrap_or(0)).unwrap_or(0)))
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().tls_config(ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).build()).timeout_global(Some(std::time::Duration::from_secs(120))).user_agent(format!("IXC-Ignite/{VERSION}")).http_status_as_error(false).build().into()
}

/// Reads the latest GitHub release and finds the exe and its .sha256 file.
pub fn from_release_json(v: &serde_json::Value) -> UpdateInfo {
    let mut u = UpdateInfo { tag: v["tag_name"].as_str().unwrap_or("").into(), notes: v["body"].as_str().unwrap_or("").into(), page_url: v["html_url"].as_str().unwrap_or(REPO_URL).into(), ..Default::default() };
    let Some(latest) = parse_version(&u.tag) else {
        u.error = format!("The latest release has no version number in its tag ({}).", u.tag);
        return u;
    };
    let assets = v["assets"].as_array().cloned().unwrap_or_default();
    for want in [EXE, OLD_EXE] {
        if let Some(a) = assets.iter().find(|a| a["name"].as_str().map(|n| n.eq_ignore_ascii_case(want)).unwrap_or(false)) {
            u.exe_url = a["browser_download_url"].as_str().unwrap_or("").into();
            u.exe_size = a["size"].as_u64().unwrap_or(0);
            let hash_name = format!("{want}.sha256");
            u.hash_url = assets.iter().find(|a| a["name"].as_str().map(|n| n.eq_ignore_ascii_case(&hash_name)).unwrap_or(false)).and_then(|a| a["browser_download_url"].as_str()).unwrap_or("").into();
            break;
        }
    }
    u.newer = parse_version(VERSION).map(|c| latest > c).unwrap_or(false);
    u.ok = true;
    u
}

pub fn check() -> UpdateInfo {
    let api = format!("{}/releases/latest", REPO_URL.replace("https://github.com/", "https://api.github.com/repos/"));
    match agent().get(&api).header("Accept", "application/vnd.github+json").call() {
        Ok(mut r) => {
            let st = r.status().as_u16();
            if st == 404 {
                return UpdateInfo { error: "No release has been published yet.".into(), ..Default::default() };
            }
            if st == 403 || st == 429 {
                return UpdateInfo { error: "GitHub is limiting requests from your connection right now. Try again in an hour.".into(), ..Default::default() };
            }
            match r.body_mut().read_to_string().map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<serde_json::Value>(&t).map_err(|e| e.to_string())) {
                Ok(v) => from_release_json(&v),
                Err(e) => UpdateInfo { error: format!("Could not read GitHub's answer: {e}"), ..Default::default() },
            }
        }
        Err(e) => UpdateInfo { error: format!("Could not reach GitHub: {e}"), ..Default::default() },
    }
}

pub fn sha256_file(p: &Path) -> std::io::Result<String> {
    use sha2::{Digest, Sha256};
    let mut f = std::fs::File::open(p)?;
    let mut h = Sha256::new();
    std::io::copy(&mut f, &mut h)?;
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Downloads, verifies (GitHub host, published SHA-256, Windows program) and swaps the exe. Ok(path of the new exe).
pub fn install_update(u: &UpdateInfo) -> Result<PathBuf, String> {
    if !u.ok || !u.newer {
        return Err("There is no newer version to install.".into());
    }
    if u.exe_url.is_empty() {
        return Err(format!("The release has no {EXE} file attached."));
    }
    if u.hash_url.is_empty() {
        return Err("The release has no published SHA-256 file, so the download cannot be verified. Nothing was installed.".into());
    }
    if !u.exe_url.starts_with("https://github.com/") || !u.hash_url.starts_with("https://github.com/") {
        return Err("The download is not hosted on GitHub. Nothing was installed.".into());
    }
    let a = agent();
    let hash_text = a.get(&u.hash_url).call().map_err(|e| e.to_string())?.body_mut().read_to_string().map_err(|e| e.to_string())?;
    let expected = regex::Regex::new(r"\b[0-9a-fA-F]{64}\b").unwrap().find(&hash_text).map(|m| m.as_str().to_lowercase()).ok_or("The published SHA-256 file is not valid. Nothing was installed.")?;
    let self_path = me();
    let dir = self_path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let tmp = dir.join("IXC-Ignite.update.tmp");
    {
        let mut resp = a.get(&u.exe_url).call().map_err(|e| format!("The update failed: {e}. Your current version was not changed."))?;
        let mut reader = resp.body_mut().with_config().limit(400 * 1024 * 1024).reader();
        let mut f = std::fs::File::create(&tmp).map_err(|e| format!("Windows would not let the update be saved ({e}). Run the app as administrator and try again."))?;
        std::io::copy(&mut reader, &mut f).map_err(|e| format!("The download stopped: {e}. Your current version was not changed."))?;
    }
    let actual = sha256_file(&tmp).map_err(|e| e.to_string())?;
    if actual != expected {
        let _ = std::fs::remove_file(&tmp);
        return Err("The download does not match its published SHA-256, so it was discarded. Nothing was installed.".into());
    }
    let mut head = [0u8; 2];
    use std::io::Read;
    std::fs::File::open(&tmp).and_then(|mut f| f.read_exact(&mut head)).map_err(|e| e.to_string())?;
    if &head != b"MZ" {
        let _ = std::fs::remove_file(&tmp);
        return Err("The download is not a Windows program. Nothing was installed.".into());
    }
    let old = PathBuf::from(format!("{}.old", self_path.display()));
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&self_path, &old).map_err(|e| format!("Windows would not let the program file be replaced ({e}). Your current version was not changed."))?;
    if let Err(e) = std::fs::rename(&tmp, &self_path) {
        let _ = std::fs::rename(&old, &self_path);
        return Err(format!("The update failed: {e}. Your current version was not changed."));
    }
    log_info(format!("Updated to {} (sha256 verified)", u.tag));
    Ok(self_path)
}

pub fn just_replaced() -> bool {
    PathBuf::from(format!("{}.old", me().display())).exists()
}

pub fn cleanup_old() {
    let s = me();
    let _ = std::fs::remove_file(format!("{}.old", s.display()));
    if let Some(d) = s.parent() {
        let _ = std::fs::remove_file(d.join("IXC-Ignite.update.tmp"));
        let _ = std::fs::remove_file(d.join("IXC-PC-Ready.update.tmp"));
    }
}

pub fn restart_self(args: &[&str]) {
    match std::process::Command::new(me()).args(args).spawn() {
        Ok(_) => std::process::exit(0),
        Err(e) => log_err("restart", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_reading() {
        assert_eq!(parse_version("v2.0.1"), Some((2, 0, 1)));
        assert_eq!(parse_version("1.3"), Some((1, 3, 0)));
        assert!(parse_version("latest").is_none());
        let v = serde_json::json!({"tag_name": "v99.0.0", "html_url": "https://github.com/x", "assets": [
            {"name": "IXC-PC-Ready.exe", "browser_download_url": "https://github.com/a/old.exe", "size": 5},
            {"name": "IXC-Ignite.exe", "browser_download_url": "https://github.com/a/new.exe", "size": 9},
            {"name": "IXC-Ignite.exe.sha256", "browser_download_url": "https://github.com/a/new.sha", "size": 1}]});
        let u = from_release_json(&v);
        assert!(u.ok && u.newer);
        assert_eq!(u.exe_url, "https://github.com/a/new.exe");
        assert_eq!(u.hash_url, "https://github.com/a/new.sha");
        let same_v = serde_json::json!({"tag_name": format!("v{VERSION}"), "assets": []});
        assert!(!from_release_json(&same_v).newer);
        let p = std::env::temp_dir().join("ixc-sha-test.bin");
        std::fs::write(&p, b"abc").unwrap();
        assert_eq!(sha256_file(&p).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let _ = std::fs::remove_file(p);
    }
}
