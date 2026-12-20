//! Installed games from Steam, Epic and Riot (port of GameLib in Feature_Game.cs).

use crate::core::reg::{self, Hive};
use crate::core::log_err;
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, Default)]
pub struct GameEntry {
    pub name: String,
    pub launcher: String,
    pub dir: String,
    pub size_bytes: u64,
}

#[derive(Default)]
struct Lib {
    games: Vec<GameEntry>,
    dirs: Vec<String>,
    scanned: bool,
}

fn lib() -> &'static Mutex<Lib> {
    static L: OnceLock<Mutex<Lib>> = OnceLock::new();
    L.get_or_init(|| Mutex::new(Lib::default()))
}

pub fn all() -> Vec<GameEntry> {
    lib().lock().map(|l| l.games.clone()).unwrap_or_default()
}

pub fn scanned() -> bool {
    lib().lock().map(|l| l.scanned).unwrap_or(false)
}

/// True for a path inside any installed game's folder.
pub fn is_game_path(path: &str) -> bool {
    if path.is_empty() {
        return false;
    }
    let p = path.to_lowercase();
    lib().lock().map(|l| l.dirs.iter().any(|d| p.starts_with(d))).unwrap_or(false)
}

pub fn scan() {
    let mut list = vec![];
    scan_steam(&mut list);
    scan_epic(&mut list);
    scan_riot(&mut list);
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    let mut dirs: Vec<String> = vec![];
    for g in &list {
        if g.dir.is_empty() {
            continue;
        }
        let d = format!("{}\\", g.dir.to_lowercase().trim_end_matches('\\'));
        if !dirs.contains(&d) {
            dirs.push(d);
        }
    }
    if let Ok(mut l) = lib().lock() {
        l.games = list;
        l.dirs = dirs;
        l.scanned = true;
    }
}

pub fn steam_path() -> Option<String> {
    let s = reg::read_string(Hive::Hkcu, r"Software\Valve\Steam", "SteamPath")
        .filter(|s| !s.is_empty())
        .or_else(|| reg::read_string(Hive::Hklm, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"))?;
    if s.is_empty() { None } else { Some(s.replace('/', "\\")) }
}

/// Steam library folders listed in libraryfolders.vdf, plus Steam's own folder.
pub fn steam_libraries() -> Vec<String> {
    let Some(steam) = steam_path() else { return vec![] };
    let mut libs = vec![steam.clone()];
    let vdf = Path::new(&steam).join(r"steamapps\libraryfolders.vdf");
    if let Ok(t) = fs::read_to_string(&vdf) {
        libs.extend(parse_library_folders(&t).into_iter());
    }
    let mut out: Vec<String> = vec![];
    for l in libs {
        if !out.iter().any(|x| x.eq_ignore_ascii_case(&l)) {
            out.push(l);
        }
    }
    out
}

pub fn parse_library_folders(vdf: &str) -> Vec<String> {
    Regex::new(r#""path"\s+"([^"]+)""#).unwrap().captures_iter(vdf).map(|c| c[1].replace("\\\\", "\\")).collect()
}

/// (name, installdir, size) from an appmanifest; None for tools such as Steamworks Common or Proton.
pub fn parse_manifest(t: &str) -> Option<(String, String, u64)> {
    let n = Regex::new(r#""name"\s+"([^"]+)""#).unwrap().captures(t)?[1].to_string();
    let d = Regex::new(r#""installdir"\s+"([^"]+)""#).unwrap().captures(t)?[1].to_string();
    let s = Regex::new(r#""SizeOnDisk"\s+"(\d+)""#).unwrap().captures(t).and_then(|c| c[1].parse().ok()).unwrap_or(0);
    let l = n.to_lowercase();
    if l.starts_with("steamworks common") || l.starts_with("steam linux runtime") || l.starts_with("proton") {
        return None;
    }
    Some((n, d, s))
}

fn scan_steam(list: &mut Vec<GameEntry>) {
    for libdir in steam_libraries() {
        let apps = Path::new(&libdir).join("steamapps");
        let Ok(rd) = fs::read_dir(&apps) else { continue };
        for f in rd.flatten() {
            let name = f.file_name().to_string_lossy().to_string();
            if !(name.starts_with("appmanifest_") && name.ends_with(".acf")) {
                continue;
            }
            let Ok(t) = fs::read_to_string(f.path()) else { continue };
            if let Some((n, d, s)) = parse_manifest(&t) {
                list.push(GameEntry { name: n, launcher: "Steam".into(), dir: apps.join("common").join(d).to_string_lossy().to_string(), size_bytes: s });
            }
        }
    }
}

pub fn parse_epic_item(t: &str) -> Option<(String, String, u64)> {
    let n = Regex::new(r#""DisplayName"\s*:\s*"([^"]+)""#).unwrap().captures(t)?[1].to_string();
    let d = Regex::new(r#""InstallLocation"\s*:\s*"([^"]+)""#).unwrap().captures(t)?[1].replace("\\\\", "\\").replace('/', "\\");
    let s = Regex::new(r#""InstallSize"\s*:\s*(\d+)"#).unwrap().captures(t).and_then(|c| c[1].parse().ok()).unwrap_or(0);
    Some((n, d, s))
}

fn scan_epic(list: &mut Vec<GameEntry>) {
    let base = std::env::var_os("ProgramData").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    let dir = base.join(r"Epic\EpicGamesLauncher\Data\Manifests");
    let Ok(rd) = fs::read_dir(&dir) else { return };
    for f in rd.flatten() {
        if f.path().extension().map(|e| e.eq_ignore_ascii_case("item")).unwrap_or(false) {
            if let Ok(t) = fs::read_to_string(f.path()) {
                if let Some((n, d, s)) = parse_epic_item(&t) {
                    list.push(GameEntry { name: n, launcher: "Epic Games".into(), dir: d, size_bytes: s });
                }
            }
        }
    }
}

fn scan_riot(list: &mut Vec<GameEntry>) {
    for (letter, _, _, _) in crate::win::fixed_volumes() {
        let root = PathBuf::from(format!("{letter}\\Riot Games"));
        let Ok(rd) = fs::read_dir(&root) else { continue };
        for sub in rd.flatten() {
            if !sub.path().is_dir() {
                continue;
            }
            let n = sub.file_name().to_string_lossy().to_string();
            if ["riot client", "riot vanguard", "metadata"].contains(&n.to_lowercase().as_str()) {
                continue;
            }
            let dir = sub.path().to_string_lossy().to_string();
            list.push(GameEntry { size_bytes: dir_size(&sub.path()), name: n, launcher: "Riot Games".into(), dir });
        }
    }
}

/// Total size of the files in a folder (follows no links; errors count as zero).
pub fn dir_size(p: &Path) -> u64 {
    let mut total = 0u64;
    let mut stack = vec![p.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                stack.push(e.path());
            } else if let Ok(m) = e.metadata() {
                total += m.len();
            }
        }
    }
    total
}

pub fn scan_in_background() {
    std::thread::spawn(|| {
        if std::panic::catch_unwind(scan).is_err() {
            log_err("game scan", "failed");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steam_and_epic_files_parse() {
        let vdf = "\"libraryfolders\"\n{\n \"0\"\n {\n  \"path\"  \"C:\\\\Program Files (x86)\\\\Steam\"\n }\n \"1\" { \"path\" \"D:\\\\SteamLibrary\" }\n}";
        assert_eq!(parse_library_folders(vdf), vec![r"C:\Program Files (x86)\Steam".to_string(), r"D:\SteamLibrary".to_string()]);
        let acf = "\"AppState\"\n{\n\t\"appid\"\t\t\"578080\"\n\t\"name\"\t\t\"PUBG: BATTLEGROUNDS\"\n\t\"installdir\"\t\t\"PUBG\"\n\t\"SizeOnDisk\"\t\t\"42000000000\"\n}";
        assert_eq!(parse_manifest(acf), Some(("PUBG: BATTLEGROUNDS".into(), "PUBG".into(), 42000000000)));
        assert_eq!(parse_manifest("\"name\" \"Proton 9.0\"\n\"installdir\" \"Proton\""), None);
        let item = r#"{ "DisplayName": "Fortnite", "InstallLocation": "C:/Program Files/Epic Games/Fortnite", "InstallSize": 12345 }"#;
        assert_eq!(parse_epic_item(item), Some(("Fortnite".into(), r"C:\Program Files\Epic Games\Fortnite".into(), 12345)));
    }
}
