//! Small Windows helpers: WMI queries, drive type, battery, memory, admin check.

use std::collections::HashMap;

#[cfg(windows)]
pub use wmi::Variant;

#[cfg(not(windows))]
#[derive(Debug, Clone)]
pub enum Variant {
    Null,
    String(String),
}

pub type Row = HashMap<String, Variant>;

/// Runs a WMI query and returns the rows (empty on any error, which is logged).
#[cfg(windows)]
pub fn wmi(namespace: &str, query: &str) -> Vec<Row> {
    let con = match wmi::WMIConnection::with_namespace_path(namespace) {
        Ok(c) => c,
        Err(e) => {
            crate::core::log_err(&format!("WMI {namespace}"), e);
            return vec![];
        }
    };
    match con.raw_query::<Row>(query) {
        Ok(v) => v,
        Err(e) => {
            crate::core::log_err(&format!("WMI {query}"), e);
            vec![]
        }
    }
}
#[cfg(not(windows))]
pub fn wmi(_: &str, _: &str) -> Vec<Row> {
    vec![]
}

pub fn s(r: &Row, k: &str) -> String {
    match r.get(k) {
        #[cfg(windows)]
        Some(Variant::String(s)) => s.trim().to_string(),
        #[cfg(windows)]
        Some(v @ (Variant::I1(_) | Variant::I2(_) | Variant::I4(_) | Variant::I8(_) | Variant::UI1(_) | Variant::UI2(_) | Variant::UI4(_) | Variant::UI8(_))) => {
            num(v).map(|x| x.to_string()).unwrap_or_default()
        }
        #[cfg(windows)]
        Some(Variant::Bool(b)) => b.to_string(),
        #[cfg(not(windows))]
        Some(Variant::String(s)) => s.trim().to_string(),
        _ => String::new(),
    }
}

#[cfg(windows)]
fn num(v: &Variant) -> Option<i64> {
    Some(match v {
        Variant::I1(x) => *x as i64,
        Variant::I2(x) => *x as i64,
        Variant::I4(x) => *x as i64,
        Variant::I8(x) => *x,
        Variant::UI1(x) => *x as i64,
        Variant::UI2(x) => *x as i64,
        Variant::UI4(x) => *x as i64,
        Variant::UI8(x) => *x as i64,
        Variant::R4(x) => *x as i64,
        Variant::R8(x) => *x as i64,
        Variant::String(s) => return s.trim().parse().ok(),
        Variant::Bool(b) => *b as i64,
        _ => return None,
    })
}

pub fn n(r: &Row, k: &str) -> i64 {
    #[cfg(windows)]
    {
        r.get(k).and_then(num).unwrap_or(0)
    }
    #[cfg(not(windows))]
    {
        let _ = (r, k);
        0
    }
}

/// Numbers inside an array property (for example ChassisTypes).
pub fn nums(r: &Row, k: &str) -> Vec<i64> {
    #[cfg(windows)]
    {
        match r.get(k) {
            Some(Variant::Array(a)) => a.iter().filter_map(num).collect(),
            Some(v) => num(v).into_iter().collect(),
            None => vec![],
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (r, k);
        vec![]
    }
}

/// CIM datetime "20261208123456.000000+330" as local time.
pub fn cim_date(s: &str) -> Option<chrono::NaiveDateTime> {
    if s.len() < 14 {
        return None;
    }
    chrono::NaiveDateTime::parse_from_str(&s[..14], "%Y%m%d%H%M%S").ok()
}

/// What kind of drive a path is (\\.\PhysicalDrive0 or \\.\C:): NVMe SSD, SSD, HDD, USB ..., or Disk.
pub fn classify_drive(bus: i32, seek_penalty: Option<bool>, trim: Option<bool>, model: &str) -> String {
    let m = model.to_lowercase();
    let kind = if bus == 17 {
        "NVMe SSD"
    } else if seek_penalty == Some(false) {
        "SSD"
    } else if seek_penalty == Some(true) {
        "HDD"
    } else if trim == Some(true) || m.contains("ssd") || m.contains("nvme") {
        "SSD"
    } else {
        "Disk"
    };
    if bus == 7 && kind != "Disk" { format!("USB {kind}") } else { kind.to_string() }
}

pub fn is_ssd(kind: &str) -> bool {
    kind.contains("SSD")
}

#[cfg(windows)]
pub fn drive_kind(path: &str, model: &str) -> String {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
    use windows::Win32::System::IO::DeviceIoControl;
    use windows::core::HSTRING;
    let (mut bus, mut seek, mut trim) = (0i32, None, None);
    unsafe {
        let h = CreateFileW(&HSTRING::from(path), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None);
        if let Ok(h) = h {
            let ask = |prop: i32, size: usize, need: u32| -> Option<Vec<u8>> {
                let mut q = [0u8; 12];
                q[..4].copy_from_slice(&prop.to_le_bytes());
                let mut a = vec![0u8; size];
                let mut got = 0u32;
                let ok = DeviceIoControl(h, 0x002D1400, Some(q.as_ptr() as _), 12, Some(a.as_mut_ptr() as _), size as u32, Some(&mut got), None).is_ok();
                if ok && got >= need { Some(a) } else { None }
            };
            if let Some(d) = ask(0, 1024, 32) {
                bus = i32::from_le_bytes([d[28], d[29], d[30], d[31]]);
            }
            if let Some(s) = ask(7, 16, 9) {
                seek = Some(s[8] != 0);
            }
            if let Some(t) = ask(8, 16, 9) {
                trim = Some(t[8] != 0);
            }
            let _ = CloseHandle(h);
        }
    }
    classify_drive(bus, seek, trim, model)
}
#[cfg(not(windows))]
pub fn drive_kind(_: &str, model: &str) -> String {
    classify_drive(0, None, None, model)
}

/// Fixed drives: (letter like "C:", kind, free bytes, total bytes).
#[cfg(windows)]
pub fn fixed_volumes() -> Vec<(String, String, u64, u64)> {
    use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives};
    use windows::core::HSTRING;
    let mut v = vec![];
    let mask = unsafe { GetLogicalDrives() };
    for i in 0..26u32 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let letter = format!("{}:", (b'A' + i as u8) as char);
        let root = HSTRING::from(format!("{letter}\\"));
        if unsafe { GetDriveTypeW(&root) } != 3 {
            continue; // DRIVE_FIXED
        }
        let (mut free, mut total) = (0u64, 0u64);
        if unsafe { GetDiskFreeSpaceExW(&root, Some(&mut free), Some(&mut total), None) }.is_err() {
            continue;
        }
        let kind = drive_kind(&format!(r"\\.\{letter}"), "");
        v.push((letter, kind, free, total));
    }
    v
}
#[cfg(not(windows))]
pub fn fixed_volumes() -> Vec<(String, String, u64, u64)> {
    vec![]
}

pub fn system_drive() -> String {
    std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into())
}

/// True when Windows reports a battery (laptops; a UPS can also show up).
#[cfg(windows)]
pub fn has_battery() -> bool {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.is_ok() && s.BatteryFlag & 128 == 0 && s.BatteryFlag != 255
}
#[cfg(not(windows))]
pub fn has_battery() -> bool {
    false
}

/// (total MB, available MB) of physical memory.
#[cfg(windows)]
pub fn memory_mb() -> (f64, f64) {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    if unsafe { GlobalMemoryStatusEx(&mut m) }.is_ok() {
        (m.ullTotalPhys as f64 / 1048576.0, m.ullAvailPhys as f64 / 1048576.0)
    } else {
        (0.0, 0.0)
    }
}
#[cfg(not(windows))]
pub fn memory_mb() -> (f64, f64) {
    (0.0, 0.0)
}

#[cfg(windows)]
pub fn is_admin() -> bool {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    unsafe {
        let mut t = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut t).is_err() {
            return false;
        }
        let mut e = TOKEN_ELEVATION::default();
        let mut len = 0u32;
        let ok = GetTokenInformation(t, TokenElevation, Some(&mut e as *mut _ as _), std::mem::size_of::<TOKEN_ELEVATION>() as u32, &mut len).is_ok();
        let _ = CloseHandle(t);
        ok && e.TokenIsElevated != 0
    }
}
#[cfg(not(windows))]
pub fn is_admin() -> bool {
    false
}

/// Windows build number (for example 26100).
pub fn os_build() -> u32 {
    crate::core::reg::read_string(crate::core::reg::Hive::Hklm, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "CurrentBuildNumber").and_then(|s| s.parse().ok()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drive_rules_match_the_old_version() {
        assert_eq!(classify_drive(17, None, None, ""), "NVMe SSD");
        assert_eq!(classify_drive(11, Some(false), None, ""), "SSD");
        assert_eq!(classify_drive(11, Some(true), None, ""), "HDD");
        assert_eq!(classify_drive(7, Some(false), None, ""), "USB SSD");
        assert_eq!(classify_drive(0, None, None, "Samsung SSD 870"), "SSD");
        assert_eq!(classify_drive(7, None, None, "Generic"), "Disk");
    }
    #[test]
    fn cim_dates_parse() {
        let d = cim_date("20261208123456.000000+330").unwrap();
        assert_eq!(d.format("%Y-%m-%d %H:%M:%S").to_string(), "2026-12-08 12:34:56");
    }
}
