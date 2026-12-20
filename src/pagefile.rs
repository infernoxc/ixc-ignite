//! Virtual memory (port of PagefileKit in Feature_Pagefile.cs). Backup `pagefile_backup` (values joined by |),
//! `pagefile_changed` = .NET UTC ticks of the last change (to tell when a restart is still needed).

use crate::core::{Settings, log_err, record, reg};

const KEY: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management";
pub const MANAGED: &str = r"?:\pagefile.sys";

pub struct RamRow {
    pub gb: u32,
    pub min: u32,
    pub max: u32,
    pub label: &'static str,
}

pub const TABLE: &[RamRow] = &[
    RamRow { gb: 4, min: 6144, max: 12288, label: "4 GB" },
    RamRow { gb: 8, min: 8192, max: 16384, label: "8 GB" },
    RamRow { gb: 12, min: 8192, max: 16384, label: "12 GB" },
    RamRow { gb: 16, min: 8192, max: 16384, label: "16 GB" },
    RamRow { gb: 24, min: 4096, max: 16384, label: "24 GB" },
    RamRow { gb: 32, min: 4096, max: 16384, label: "32 GB" },
    RamRow { gb: 48, min: 4096, max: 8192, label: "48 GB" },
    RamRow { gb: 64, min: 4096, max: 8192, label: "64 GB or more" },
];

pub fn row_for(ram_gb: f64) -> &'static RamRow {
    TABLE.iter().find(|r| ram_gb <= r.gb as f64 + 1.5).unwrap_or(&TABLE[TABLE.len() - 1])
}

pub fn check(min: i64, max: i64, free_gb: f64, current_mb: i64) -> Option<String> {
    if min < 1024 {
        return Some("The starting size must be at least 1024 MB. Smaller can stop crash dumps and some games.".into());
    }
    if max < min {
        return Some("The maximum cannot be smaller than the starting size.".into());
    }
    if max > 65536 {
        return Some("More than 65536 MB gives nothing on a gaming PC.".into());
    }
    let need = (max - current_mb) as f64 / 1024.0 + 10.0;
    if free_gb < need {
        return Some(format!("Not enough free space on the Windows drive: {free_gb:.0} GB free, {need:.0} GB needed."));
    }
    None
}

pub fn read() -> Vec<String> {
    match reg::read(reg::Hive::Hklm, KEY, "PagingFiles") {
        Some(reg::Val::Multi(v)) => v,
        Some(reg::Val::Str(s)) if !s.is_empty() => vec![s],
        _ => vec![],
    }
}

pub fn describe(v: &[String]) -> String {
    if v.iter().all(|x| x.trim().is_empty()) {
        return "No page file".into();
    }
    if v.iter().any(|x| x.starts_with("?:")) {
        return "Managed by Windows".into();
    }
    v.iter()
        .filter(|x| !x.trim().is_empty())
        .map(|x| {
            let p: Vec<&str> = x.split(' ').collect();
            if p.len() < 3 {
                return x.clone();
            }
            let drive: String = match p[0].find(":\\") {
                Some(i) if i >= 1 => p[0][i - 1..=i].to_string(),
                _ => p[0].chars().take(2).collect(),
            };
            if p[1] == "0" { format!("{drive} size chosen by Windows") } else { format!("{drive} {} to {} MB", p[1], p[2]) }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn write_raw(v: &[String]) -> Result<(), String> {
    reg::write(reg::Hive::Hklm, KEY, "PagingFiles", &reg::Val::Multi(v.to_vec())).map_err(|e| e.to_string())?;
    if read() != v {
        return Err("Windows did not keep the setting.".into());
    }
    Ok(())
}

pub fn apply(v: &[String]) -> Result<(), String> {
    if Settings::get("pagefile_backup", "").is_empty() {
        Settings::set("pagefile_backup", &read().join("|"));
    }
    write_raw(v).map_err(|e| {
        log_err("pagefile", &e);
        e
    })?;
    record(format!("Virtual memory: {}", describe(v)));
    Ok(())
}

pub fn undo() -> Result<(), String> {
    let b = Settings::get("pagefile_backup", "");
    if b.is_empty() {
        return Err("Nothing to undo: this app has not changed it.".into());
    }
    let before = read();
    let v: Vec<String> = b.split('|').map(|s| s.to_string()).collect();
    write_raw(&v)?;
    Settings::set("pagefile_backup", "");
    if before != read() {
        mark_changed();
    }
    record("Virtual memory put back");
    Ok(())
}

pub fn system_drive() -> String {
    format!("{}\\", crate::win::system_drive())
}

/// .NET DateTime.UtcNow.Ticks, so 1.x and 2.x read each other's value.
pub fn dotnet_ticks_now() -> i64 {
    let unix_100ns = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| (d.as_nanos() / 100) as i64).unwrap_or(0);
    unix_100ns + 621_355_968_000_000_000
}

fn mark_changed() {
    Settings::set("pagefile_changed", &dotnet_ticks_now().to_string());
}

#[cfg(windows)]
fn uptime_ms() -> i64 {
    unsafe { windows::Win32::System::SystemInformation::GetTickCount64() as i64 }
}
#[cfg(not(windows))]
fn uptime_ms() -> i64 {
    i64::MAX / 4
}

pub fn waiting_for_restart() -> bool {
    let Ok(t) = Settings::get("pagefile_changed", "").parse::<i64>() else { return false };
    t > dotnet_ticks_now() - uptime_ms() * 10_000
}

pub fn file_mb() -> i64 {
    std::fs::metadata(format!("{}pagefile.sys", system_drive())).map(|m| (m.len() / 1048576) as i64).unwrap_or(0)
}

pub fn outside_saved(saved: &[String], file_mb: i64) -> bool {
    if saved.len() != 1 || file_mb <= 0 {
        return false;
    }
    let p: Vec<&str> = saved[0].split(' ').filter(|s| !s.is_empty()).collect();
    if p.len() < 3 {
        return false;
    }
    let (Ok(lo), Ok(hi)) = (p[p.len() - 2].parse::<i64>(), p[p.len() - 1].parse::<i64>()) else { return false };
    if lo <= 0 || hi <= 0 {
        return false;
    }
    file_mb < lo || file_mb > hi
}

pub fn restart_needed() -> bool {
    waiting_for_restart() || outside_saved(&read(), file_mb())
}

pub fn saved_message(before: &[String], after: &[String]) -> String {
    if before == after {
        format!("Already set to {}. Nothing needed to change.", describe(after))
    } else {
        format!("Applied and checked: Windows now has {} saved. Restart the PC to start using it.", describe(after))
    }
}

fn free_gb(drive: &str) -> f64 {
    crate::win::fixed_volumes().iter().find(|v| drive.to_uppercase().starts_with(&v.0.to_uppercase())).map(|v| v.2 as f64 / 1073741824.0).unwrap_or(0.0)
}

/// Writes the new setting. Ok(message) or Err(message).
pub fn write(v: Vec<String>) -> Result<String, String> {
    let before = read();
    apply(&v).map_err(|e| format!("Not applied. {e}"))?;
    if before != v {
        mark_changed();
    }
    Ok(saved_message(&before, &v))
}

pub fn save(lo: i64, hi: i64) -> Result<String, String> {
    let d = system_drive();
    if let Some(bad) = check(lo, hi, free_gb(&d), file_mb()) {
        return Err(format!("Not applied. {bad}"));
    }
    write(vec![format!("{d}pagefile.sys {lo} {hi}")])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pagefile_rules() {
        assert_eq!(row_for(31.9).gb, 32);
        assert_eq!(row_for(15.9).max, 16384);
        assert_eq!(row_for(200.0).gb, 64);
        assert!(check(512, 2048, 100.0, 0).is_some());
        assert!(check(4096, 16384, 100.0, 0).is_none());
        assert!(check(4096, 16384, 5.0, 0).unwrap().contains("Not enough"));
        assert_eq!(describe(&[r"C:\pagefile.sys 16384 32768".into()]), "C: 16384 to 32768 MB");
        assert_eq!(describe(&[r"\??\C:\pagefile.sys 0 0".into()]), "C: size chosen by Windows");
        assert_eq!(describe(&[MANAGED.into()]), "Managed by Windows");
        assert_eq!(describe(&[]), "No page file");
        assert!(outside_saved(&[r"C:\pagefile.sys 16384 32768".into()], 4096));
        assert!(!outside_saved(&[r"C:\pagefile.sys 16384 32768".into()], 16384));
    }
}
