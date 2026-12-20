//! Installed apps from the Windows uninstall lists (port of AppReader in Feature_Apps.cs).

use crate::core::reg::{self, Hive, Val};
use std::collections::HashSet;

#[derive(Debug, Clone, Default)]
pub struct AppRow {
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub size_bytes: u64,
    pub installed: String,
    pub location: String,
    pub uninstall: String,
    pub launcher: String,
    /// lower-case location ending in a backslash, for matching running programs
    pub loc_lower: String,
    pub reg_key: String,
}

/// yyyyMMdd -> yyyy-MM-dd, or "".
pub fn install_day(raw: &str) -> String {
    chrono::NaiveDate::parse_from_str(raw.trim(), "%Y%m%d").map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default()
}

pub fn read_installed() -> Vec<AppRow> {
    let mut l = vec![];
    let mut seen = HashSet::new();
    read_key(Hive::Hklm, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", &mut l, &mut seen);
    read_key(Hive::Hklm, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall", &mut l, &mut seen);
    read_key(Hive::Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Uninstall", &mut l, &mut seen);
    l
}

fn read_key(h: Hive, path: &str, l: &mut Vec<AppRow>, seen: &mut HashSet<String>) {
    for sub in reg::subkeys(h, path) {
        let k = format!(r"{path}\{sub}");
        let vals: std::collections::HashMap<String, Val> = reg::values(h, &k).into_iter().map(|(n, v)| (n.to_lowercase(), v)).collect();
        let get = |n: &str| vals.get(n).map(|v| v.to_text()).unwrap_or_default();
        let name = get("displayname");
        if name.trim().is_empty() {
            continue;
        }
        if matches!(vals.get("systemcomponent"), Some(Val::Dword(1))) || vals.contains_key("parentkeyname") {
            continue;
        }
        let nl = name.to_lowercase();
        if nl.starts_with("update for") || nl.starts_with("security update") || nl.starts_with("hotfix") {
            continue;
        }
        let ver = get("displayversion");
        if !seen.insert(format!("{}|{}", name.to_lowercase(), ver)) {
            continue;
        }
        let mut a = AppRow { name: name.trim().to_string(), publisher: get("publisher"), version: ver, installed: install_day(&get("installdate")), reg_key: format!(r"{}\{}", h.name(), k), ..Default::default() };
        if let Some(Val::Dword(es)) = vals.get("estimatedsize") {
            a.size_bytes = *es as u64 * 1024;
        }
        a.location = get("installlocation").trim().trim_matches('"').to_string();
        if a.location.is_empty() {
            let mut icon = get("displayicon");
            if let Some(c) = icon.find(',') {
                icon.truncate(c);
            }
            let icon = icon.trim().trim_matches('"').to_string();
            if icon.len() > 3 && icon.find(':') == Some(1) {
                if let Some(p) = std::path::Path::new(&icon).parent() {
                    a.location = p.to_string_lossy().to_string();
                }
            }
        }
        if a.location.len() > 3 {
            a.loc_lower = format!("{}\\", a.location.to_lowercase().trim_end_matches('\\'));
        }
        a.uninstall = get("quietuninstallstring");
        if a.uninstall.is_empty() {
            a.uninstall = get("uninstallstring");
        }
        l.push(a);
    }
}

pub fn games_as_rows() -> Vec<AppRow> {
    crate::games::all()
        .into_iter()
        .map(|g| AppRow {
            loc_lower: if g.dir.is_empty() { String::new() } else { format!("{}\\", g.dir.to_lowercase().trim_end_matches('\\')) },
            name: g.name,
            publisher: g.launcher.clone(),
            launcher: g.launcher,
            size_bytes: g.size_bytes,
            location: g.dir,
            ..Default::default()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn install_days() {
        assert_eq!(super::install_day("20261208"), "2026-12-08");
        assert_eq!(super::install_day("x"), "");
    }
}

// ------------------------------------------------------------------ uninstall, leftovers and orphans (Leftovers.cs, OrphanScan.cs)

use crate::core::{data_sub, log_err, log_info, run};

#[derive(Debug, Clone)]
pub struct LeftoverItem {
    /// Folder | Registry | Shortcut
    pub kind: String,
    /// for Registry: HKCU\... or HKLM\...
    pub path: String,
    pub why: String,
    pub size: i64,
    pub selected: bool,
}

const BAD_NAMES: &[&str] = &["microsoft", "windows", "google", "intel", "amd", "nvidia", "common files", "system32", "temp", "packages", "programs", "apps"];

fn envd(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

fn clean_name(s: &str) -> String {
    s.chars().filter(|c| !"<>:\"/\\|?*".contains(*c) && !c.is_control()).collect::<String>().trim().trim_end_matches('.').to_string()
}

fn safe_folder(folder: &str) -> bool {
    let f = folder.trim_end_matches('\\');
    if f.is_empty() {
        return false;
    }
    let sysdrive = format!("{}", crate::win::system_drive());
    let roots = [envd("ProgramFiles", r"C:\Program Files"), envd("ProgramFiles(x86)", r"C:\Program Files (x86)"), envd("ProgramData", r"C:\ProgramData"), envd("LOCALAPPDATA", ""), envd("APPDATA", ""), envd("SystemRoot", r"C:\Windows"), envd("USERPROFILE", ""), sysdrive];
    if roots.iter().any(|r| !r.is_empty() && r.trim_end_matches('\\').eq_ignore_ascii_case(f)) {
        return false;
    }
    let name = f.rsplit('\\').next().unwrap_or("").to_lowercase();
    name.len() >= 4 && !BAD_NAMES.contains(&name.as_str())
}

pub fn still_installed(a: &AppRow) -> bool {
    read_installed().iter().any(|x| x.name.eq_ignore_ascii_case(&a.name) && x.version.eq_ignore_ascii_case(&a.version))
}

fn split_reg(path: &str) -> Option<(reg::Hive, &str)> {
    let (h, sub) = path.split_once('\\')?;
    Some((if h.eq_ignore_ascii_case("HKCU") { reg::Hive::Hkcu } else { reg::Hive::Hklm }, sub))
}

fn uninstaller_exists(cmd: &str) -> bool {
    let c = cmd.trim();
    if let Some(rest) = c.strip_prefix('"') {
        if let Some(e) = rest.find('"') {
            return std::path::Path::new(&rest[..e]).exists();
        }
    }
    if c.to_lowercase().starts_with("msiexec") {
        return true;
    }
    std::path::Path::new(c.split(' ').next().unwrap_or(c)).exists()
}

const UNINSTALL_KEYS: &[&str] = &[r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall"];

/// Things an uninstalled app left behind: folders named after it, its install folder, Start Menu entries, settings keys, dead Apps entries.
pub fn scan_leftovers(a: &AppRow) -> Vec<LeftoverItem> {
    let mut res = vec![];
    let mut seen = std::collections::HashSet::new();
    let name = clean_name(&a.name);
    let publisher = clean_name(&a.publisher);
    if name.len() < 4 {
        return res;
    }
    let generic_pub = publisher.is_empty() || BAD_NAMES.iter().any(|b| publisher.to_lowercase().starts_with(b));
    let local = envd("LOCALAPPDATA", "");
    let bases = [envd("ProgramFiles", r"C:\Program Files"), envd("ProgramFiles(x86)", r"C:\Program Files (x86)"), envd("ProgramData", r"C:\ProgramData"), local.clone(), envd("APPDATA", ""), format!(r"{local}\Programs")];
    let mut add_folder = |res: &mut Vec<LeftoverItem>, p: String, why: &str, check_safe: bool| {
        if std::path::Path::new(&p).is_dir() && (!check_safe || safe_folder(&p)) && seen.insert(p.to_lowercase()) {
            let size = crate::clean::scan_dir(&p, None).unwrap_or(0);
            res.push(LeftoverItem { kind: "Folder".into(), path: p, why: why.into(), size, selected: true });
        }
    };
    for b in bases.iter().filter(|b| !b.is_empty() && !b.starts_with('\\')) {
        add_folder(&mut res, format!(r"{b}\{name}"), "Folder named after the app", true);
        if !generic_pub {
            add_folder(&mut res, format!(r"{b}\{publisher}\{name}"), "Folder named after the app", true);
        }
    }
    if !a.location.is_empty() {
        add_folder(&mut res, a.location.trim_matches('"').trim_end_matches('\\').to_string(), "The app's recorded install folder is still there", true);
    }
    let mut seen2: std::collections::HashSet<String> = res.iter().map(|r| r.path.to_lowercase()).collect();
    for sm in [format!(r"{}\Microsoft\Windows\Start Menu\Programs", envd("APPDATA", "")), format!(r"{}\Microsoft\Windows\Start Menu\Programs", envd("ProgramData", r"C:\ProgramData"))] {
        let d = format!(r"{sm}\{name}");
        if std::path::Path::new(&d).is_dir() && seen2.insert(d.to_lowercase()) {
            let size = crate::clean::scan_dir(&d, None).unwrap_or(0);
            res.push(LeftoverItem { kind: "Shortcut".into(), path: d, why: "Start Menu folder".into(), size, selected: true });
        }
        let l = format!(r"{sm}\{name}.lnk");
        if std::path::Path::new(&l).is_file() && seen2.insert(l.to_lowercase()) {
            let size = std::fs::metadata(&l).map(|m| m.len() as i64).unwrap_or(0);
            res.push(LeftoverItem { kind: "Shortcut".into(), path: l, why: "Start Menu shortcut".into(), size, selected: true });
        }
    }
    for root in [r"HKCU\Software", r"HKLM\SOFTWARE", r"HKLM\SOFTWARE\WOW6432Node"] {
        let mut keys = vec![format!(r"{root}\{name}")];
        if !generic_pub {
            keys.push(format!(r"{root}\{publisher}\{name}"));
        }
        for k in keys {
            if let Some((h, sub)) = split_reg(&k) {
                if reg::key_exists(h, sub) && seen2.insert(k.to_lowercase()) {
                    res.push(LeftoverItem { kind: "Registry".into(), path: k, why: "Settings key named after the app".into(), size: 0, selected: true });
                }
            }
        }
    }
    for up in UNINSTALL_KEYS {
        let Some((h, sub)) = split_reg(up) else { continue };
        for s in reg::subkeys(h, sub) {
            let full_sub = format!(r"{sub}\{s}");
            let dn = reg::read_string(h, &full_sub, "DisplayName").unwrap_or_default();
            if !dn.eq_ignore_ascii_case(&a.name) {
                continue;
            }
            let il = reg::read_string(h, &full_sub, "InstallLocation").unwrap_or_default().trim_matches('"').to_string();
            let us = reg::read_string(h, &full_sub, "UninstallString").unwrap_or_default();
            let gone = (!il.is_empty() && !std::path::Path::new(&il).is_dir()) || (il.is_empty() && !us.is_empty() && !uninstaller_exists(&us));
            let full = format!(r"{up}\{s}");
            if gone && seen2.insert(full.to_lowercase()) {
                res.push(LeftoverItem { kind: "Registry".into(), path: full, why: "Apps & features still lists it, but its files are gone".into(), size: 0, selected: true });
            }
        }
    }
    res
}

/// Sends a file or folder to the Recycle Bin.
#[cfg(windows)]
pub fn recycle(path: &str) -> Result<(), String> {
    use windows::Win32::UI::Shell::{FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, SHFILEOPSTRUCTW, SHFileOperationW};
    let from: Vec<u16> = path.encode_utf16().chain([0, 0]).collect();
    let mut op = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: windows::core::PCWSTR(from.as_ptr()), fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT).0 as u16, ..Default::default() };
    let r = unsafe { SHFileOperationW(&mut op) };
    if r != 0 || op.fAnyOperationsAborted.as_bool() {
        return Err(format!("Windows could not move it to the Recycle Bin (code {r})."));
    }
    if std::path::Path::new(path).exists() { Err("It is still there (in use?).".into()) } else { Ok(()) }
}
#[cfg(not(windows))]
pub fn recycle(path: &str) -> Result<(), String> {
    let p = std::path::Path::new(path);
    if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) }.map_err(|e| e.to_string())
}

pub fn backup_dir(app: &str) -> std::path::PathBuf {
    let d = data_sub("uninstall-backups").join(format!("{}-{}", chrono::Local::now().format("%Y%m%d-%H%M"), clean_name(app)));
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Removes the selected leftovers: folders and shortcuts to the Recycle Bin, registry keys after a .reg backup.
/// Returns (backup folder, ok, failed).
pub fn remove_leftovers(app: &str, items: &[LeftoverItem]) -> (std::path::PathBuf, usize, usize) {
    let dir = backup_dir(app);
    let mut man = format!("Removed by {} {} after uninstalling {}\r\n", crate::core::NAME, chrono::Local::now().format("%Y-%m-%d %H:%M"), app);
    let (mut ok, mut failed, mut n) = (0, 0, 0);
    for it in items.iter().filter(|x| x.selected) {
        let r: Result<String, String> = if it.kind == "Registry" {
            n += 1;
            let file = dir.join(format!("registry-{n}.reg"));
            let f = file.to_string_lossy().to_string();
            let e = run("reg.exe", &["export", &it.path, &f, "/y"], 20000);
            if e.code != 0 || !file.exists() {
                Err("Could not back up the key first, so it was left alone.".into())
            } else if let Some((h, sub)) = split_reg(&it.path) {
                reg::delete_key(h, sub).map(|_| format!("registry  {}   (backup: registry-{n}.reg, double-click it to restore)", it.path)).map_err(|e| e.to_string())
            } else {
                Err("Unexpected key path.".into())
            }
        } else {
            recycle(&it.path).map(|_| format!("{}  {}   (in the Recycle Bin)", if it.kind == "Folder" { "folder   " } else { "shortcut " }, it.path))
        };
        match r {
            Ok(line) => {
                ok += 1;
                man += &format!("{line}\r\n");
            }
            Err(e) => {
                failed += 1;
                man += &format!("FAILED    {}: {e}\r\n", it.path);
                log_err(&format!("leftover {}", it.path), e);
            }
        }
    }
    let _ = std::fs::write(dir.join("removed.txt"), man);
    (dir, ok, failed)
}

/// Starts the app's own uninstaller (the same command Windows' Apps list runs).
pub fn launch_uninstaller(a: &AppRow) -> Result<(), String> {
    if a.uninstall.trim().is_empty() {
        return Err(format!("{} has no uninstaller registered{}", a.name, if a.launcher.is_empty() { ".".to_string() } else { format!(" - uninstall games from {}.", a.launcher) }));
    }
    let mut cmd = std::process::Command::new("cmd.exe");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.raw_arg(format!("/c \"{}\"", a.uninstall));
    }
    crate::core::hidden(&mut cmd);
    cmd.spawn().map_err(|e| e.to_string())?;
    log_info(format!("Uninstall launched: {}", a.name));
    Ok(())
}

pub fn exe_of(cmd: &str) -> Option<String> {
    let c = expand_env(cmd.trim());
    if let Some(rest) = c.strip_prefix('"') {
        return rest.find('"').filter(|e| *e > 0).map(|e| rest[..e].to_string());
    }
    let low = c.to_lowercase();
    low.find(".exe").filter(|x| *x > 0).map(|x| c[..x + 4].to_string())
}

fn expand_env(s: &str) -> String {
    let re = regex::Regex::new(r"%([^%]+)%").unwrap();
    re.replace_all(s, |c: &regex::Captures| std::env::var(&c[1]).unwrap_or_else(|_| c[0].to_string())).to_string()
}

/// True only for a path on a fixed, ready drive that does not exist.
pub fn gone(path: &str) -> bool {
    let b = path.as_bytes();
    if path.len() < 4 || b[1] != b':' || b[2] != b'\\' {
        return false;
    }
    let drive = path[..2].to_uppercase();
    if !crate::win::fixed_volumes().iter().any(|v| v.0.to_uppercase().starts_with(&drive)) {
        return false;
    }
    !std::path::Path::new(path).exists()
}

const SYSTEM_FOLDERS: &[&str] = &[
    "windows", "microsoft", "common files", "windowsapps", "modifiablewindowsapps", "internet explorer", "dotnet", "iis", "msbuild", "reference assemblies", "uninstall information", "windowspowershell", "package", "nvidia", "amd", "intel", "realtek", "gigabyte",
    "battleye", "easyanticheat", "riot", "steam", "epic games", "installshield information", "common",
];

/// 0 = empty, 1 = only data files, 2 = has programs or is too big/odd to judge (never offered).
pub fn inspect(dir: &str) -> u8 {
    let (mut files, mut seen) = (0, 0);
    let mut todo = vec![std::path::PathBuf::from(dir)];
    while let Some(d) = todo.pop() {
        if std::fs::symlink_metadata(&d).map(|m| m.file_type().is_symlink()).unwrap_or(true) {
            return 2;
        }
        let Ok(rd) = std::fs::read_dir(&d) else { return 2 };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                todo.push(p);
            } else {
                let ext = p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
                if ["exe", "dll", "sys", "msi", "bat", "cmd", "jar", "node", "pyd"].contains(&ext.as_str()) {
                    return 2;
                }
                files += 1;
            }
            seen += 1;
            if seen > 4000 {
                return 2;
            }
        }
    }
    if files == 0 { 0 } else { 1 }
}

/// Leftovers of apps uninstalled long ago: dead Apps entries, dead shortcuts, empty or data-only program folders.
pub fn orphan_scan() -> Vec<LeftoverItem> {
    let mut res = vec![];
    let installed = read_installed();
    for up in UNINSTALL_KEYS {
        let Some((h, sub)) = split_reg(up) else { continue };
        for s in reg::subkeys(h, sub) {
            let k = format!(r"{sub}\{s}");
            let name = reg::read_string(h, &k, "DisplayName").unwrap_or_default();
            let flag = |v: &str| reg::read(h, &k, v).map(|x| x.to_text()).unwrap_or_default() == "1";
            if name.is_empty() || flag("SystemComponent") || flag("WindowsInstaller") {
                continue;
            }
            let us = reg::read_string(h, &k, "UninstallString").unwrap_or_default();
            if us.to_lowercase().contains("msiexec") {
                continue;
            }
            let loc = reg::read_string(h, &k, "InstallLocation").unwrap_or_default().trim().trim_matches('"').to_string();
            let Some(exe) = exe_of(&us) else { continue };
            if !gone(&exe) || (!loc.is_empty() && !gone(&loc)) {
                continue;
            }
            res.push(LeftoverItem { kind: "Registry".into(), path: format!(r"{up}\{s}"), why: format!("{name}: still listed in Apps, but its files are gone"), size: 0, selected: true });
        }
    }
    dead_shortcuts(&mut res);
    let local = envd("LOCALAPPDATA", "");
    let mut known: Vec<String> = vec![];
    for a in &installed {
        if !a.loc_lower.is_empty() {
            known.push(a.loc_lower.clone());
        }
        if !a.name.is_empty() {
            known.push(format!("name:{}", a.name.to_lowercase()));
        }
        if !a.publisher.is_empty() {
            known.push(format!("name:{}", a.publisher.to_lowercase()));
        }
    }
    let mut bases = vec![envd("ProgramW6432", ""), envd("ProgramFiles(x86)", "")];
    if !local.is_empty() {
        bases.push(format!(r"{local}\Programs"));
    }
    bases.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    for b in bases.iter().filter(|b| !b.is_empty()) {
        let Ok(rd) = std::fs::read_dir(b) else { continue };
        for e in rd.flatten() {
            if !e.path().is_dir() {
                continue;
            }
            let dir = e.path().to_string_lossy().to_string();
            let n = e.file_name().to_string_lossy().to_lowercase();
            if SYSTEM_FOLDERS.iter().any(|s| n.contains(s)) {
                continue;
            }
            let low = format!("{}\\", dir.to_lowercase());
            let is_known = known.iter().any(|k| match k.strip_prefix("name:") {
                Some(kn) => k.len() > 8 && (kn.contains(&n) || n.contains(kn)),
                None => k.starts_with(&low) || low.starts_with(k.as_str()),
            });
            if is_known {
                continue;
            }
            let what = inspect(&dir);
            if what == 2 {
                continue;
            }
            let size = if what == 0 { 0 } else { crate::clean::scan_dir(&dir, None).unwrap_or(0) };
            res.push(LeftoverItem { kind: "Folder".into(), path: dir, selected: what == 0, why: if what == 0 { "Empty program folder".into() } else { "No program inside, only files. Open it and look before ticking".into() }, size });
        }
    }
    res
}

fn dead_shortcuts(res: &mut Vec<LeftoverItem>) {
    let roots = [
        format!(r"{}\Microsoft\Windows\Start Menu", envd("APPDATA", "")),
        format!(r"{}\Microsoft\Windows\Start Menu", envd("ProgramData", r"C:\ProgramData")),
        format!(r"{}\Desktop", envd("USERPROFILE", "")),
        format!(r"{}\Desktop", envd("PUBLIC", r"C:\Users\Public")),
    ];
    let mut lnks = vec![];
    for r in &roots {
        collect_lnk(std::path::Path::new(r), 4, &mut lnks);
    }
    if lnks.is_empty() {
        return;
    }
    // Resolve all targets in one PowerShell call (WScript.Shell, like 1.x).
    let listfile = data_sub("scripts").join("shortcut-list.txt");
    let text: String = lnks.iter().map(|p| format!("{}\r\n", p.to_string_lossy())).collect();
    if std::fs::write(&listfile, text).is_err() {
        return;
    }
    let ps = format!(
        "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $s=New-Object -ComObject WScript.Shell; foreach($f in (Get-Content -LiteralPath {} -Encoding UTF8)){{ if($f){{ try {{ $f + \"`t\" + $s.CreateShortcut($f).TargetPath }} catch {{}} }} }}",
        crate::core::ps_quote(&listfile.to_string_lossy())
    );
    let r = crate::core::powershell(&ps, 60000);
    let _ = std::fs::remove_file(&listfile);
    for line in r.out.lines() {
        let Some((lnk, target)) = line.split_once('\t') else { continue };
        let target = target.trim();
        if target.is_empty() || target.to_lowercase().contains(r"\windows\") {
            continue;
        }
        let other = target.replace("Program Files (x86)", "Program Files");
        if gone(target) && (other == target || gone(&other)) {
            res.push(LeftoverItem { kind: "Shortcut".into(), path: lnk.to_string(), why: format!("Shortcut to a program that is gone: {target}"), size: 0, selected: true });
        }
    }
}

fn collect_lnk(dir: &std::path::Path, depth: i32, out: &mut Vec<std::path::PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_file() && p.extension().map(|x| x.eq_ignore_ascii_case("lnk")).unwrap_or(false) {
            out.push(p);
        } else if ft.is_dir() && !ft.is_symlink() && depth > 0 {
            collect_lnk(&p, depth - 1, out);
        }
    }
}

#[cfg(test)]
mod leftover_tests {
    use super::*;
    #[test]
    fn leftover_rules() {
        assert!(!safe_folder(r"C:\Program Files"));
        assert!(!safe_folder(r"C:\Program Files\Microsoft"));
        assert!(!safe_folder(r"D:\abc"));
        assert!(safe_folder(r"C:\Program Files\SomeApp"));
        assert_eq!(exe_of("\"C:\\A B\\unins000.exe\" /S").as_deref(), Some("C:\\A B\\unins000.exe"));
        assert_eq!(exe_of("C:\\X\\uninstall.exe --remove").as_deref(), Some("C:\\X\\uninstall.exe"));
        assert_eq!(clean_name("Foo: Bar?"), "Foo Bar");
        let d = std::env::temp_dir().join(format!("ixc-inspect-{}", std::process::id()));
        std::fs::create_dir_all(d.join("a")).unwrap();
        assert_eq!(inspect(&d.to_string_lossy()), 0);
        std::fs::write(d.join("a").join("x.txt"), "x").unwrap();
        assert_eq!(inspect(&d.to_string_lossy()), 1);
        std::fs::write(d.join("y.dll"), "x").unwrap();
        assert_eq!(inspect(&d.to_string_lossy()), 2);
        let _ = std::fs::remove_dir_all(&d);
    }
}
