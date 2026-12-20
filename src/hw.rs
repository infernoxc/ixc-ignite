//! Hardware facts and plain-English findings (port of Hardware.cs).

use crate::core::reg::{self, Hive};
use crate::core::{self, log_err};
use crate::win;
use chrono::NaiveDateTime;
use regex::Regex;

#[derive(Debug, Clone, Default)]
pub struct GpuInfo {
    pub name: String,
    pub driver: String,
    pub driver_date: Option<NaiveDateTime>,
    pub vram_mb: i64,
    pub vendor: String,
    pub hz: i64,
    pub res: String,
}

#[derive(Debug, Clone, Default)]
pub struct RamModule {
    pub slot: String,
    pub capacity_gb: f64,
    pub speed: i64,
    pub configured: i64,
    pub maker: String,
    pub part: String,
}

#[derive(Debug, Clone, Default)]
pub struct DiskInfo {
    pub model: String,
    pub kind: String,
    pub size_gb: f64,
}

/// Level: 0 ok, 1 info, 2 warn, 3 problem.
#[derive(Debug, Clone)]
pub struct Finding {
    pub level: u8,
    pub title: String,
    pub detail: String,
}

impl Finding {
    pub fn new(level: u8, title: impl Into<String>, detail: impl Into<String>) -> Self {
        Finding { level, title: title.into(), detail: detail.into() }
    }
}

#[derive(Debug, Clone, Default)]
pub struct HardwareInfo {
    pub cpu_name: String,
    pub cpu_vendor: String,
    pub board: String,
    pub bios: String,
    pub os: String,
    pub os_build: String,
    pub cores: i64,
    pub threads: i64,
    pub cpu_max_mhz: i64,
    pub gpus: Vec<GpuInfo>,
    pub ram: Vec<RamModule>,
    pub ram_slots: i64,
    pub ram_total_gb: f64,
    pub disks: Vec<DiskInfo>,
    pub sys_drive: String,
    pub sys_free_gb: f64,
    pub sys_total_gb: f64,
    pub uptime_days: f64,
    pub hags: bool,
    pub antivirus: Vec<String>,
    pub is_laptop: bool,
    pub has_battery: bool,
    pub power_plan: String,
    pub power_plan_guid: String,
    pub gpu_source_note: String,
    pub findings: Vec<Finding>,
}

const GPU_CLASS: &str = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";

fn skip_adapter(n: &str) -> bool {
    let l = n.to_lowercase();
    n.is_empty() || l.contains("basic") || l.contains("virtual") || l.contains("remote")
}

/// Real VRAM from the driver's own registry value (WMI's AdapterRAM stops at 4 GB).
pub fn vram_from_registry(name: &str) -> i64 {
    for sub in reg::subkeys(Hive::Hklm, GPU_CLASS) {
        if sub.len() != 4 {
            continue;
        }
        let key = format!(r"{GPU_CLASS}\{sub}");
        let desc = reg::read_string(Hive::Hklm, &key, "DriverDesc").unwrap_or_default();
        if !desc.eq_ignore_ascii_case(name) {
            continue;
        }
        match reg::read(Hive::Hklm, &key, "HardwareInformation.qwMemorySize") {
            Some(reg::Val::Qword(q)) => return q as i64,
            Some(reg::Val::Bin(b)) if b.len() >= 8 => return i64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]),
            _ => {}
        }
        match reg::read(Hive::Hklm, &key, "HardwareInformation.MemorySize") {
            Some(reg::Val::Bin(b)) if b.len() >= 4 => return u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as i64,
            Some(reg::Val::Dword(d)) => return d as i64,
            _ => {}
        }
    }
    0
}

fn squash(s: &str) -> String {
    Regex::new(r"\s+").unwrap().replace_all(s, " ").trim().to_string()
}

pub fn active_power_plan() -> (String, String) {
    let r = core::run("powercfg.exe", &["/getactivescheme"], 8000);
    let re = Regex::new(r"([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})\s*\(([^)]*)\)").unwrap();
    match re.captures(&r.out) {
        Some(c) => (c[1].to_lowercase(), c[2].trim().to_string()),
        None => (String::new(), String::new()),
    }
}

impl HardwareInfo {
    pub fn main_gpu(&self) -> Option<&GpuInfo> {
        let mut best: Option<&GpuInfo> = None;
        for g in &self.gpus {
            if best.map(|b| g.vram_mb > b.vram_mb).unwrap_or(true) {
                best = Some(g);
            }
        }
        best
    }

    pub fn read() -> HardwareInfo {
        let mut h = HardwareInfo::default();
        let cv = "ROOT\\CIMV2";
        for o in win::wmi(cv, "SELECT Name,Manufacturer,NumberOfCores,NumberOfLogicalProcessors,MaxClockSpeed FROM Win32_Processor") {
            h.cpu_name = squash(&win::s(&o, "Name"));
            h.cpu_vendor = win::s(&o, "Manufacturer");
            h.cores += win::n(&o, "NumberOfCores");
            h.threads += win::n(&o, "NumberOfLogicalProcessors");
            h.cpu_max_mhz = win::n(&o, "MaxClockSpeed");
        }
        if h.threads == 0 {
            h.threads = std::thread::available_parallelism().map(|n| n.get() as i64).unwrap_or(0);
        }

        for o in win::wmi(cv, "SELECT Name,DriverVersion,DriverDate,AdapterRAM,CurrentRefreshRate,CurrentHorizontalResolution,CurrentVerticalResolution,AdapterCompatibility FROM Win32_VideoController") {
            let n = win::s(&o, "Name");
            if skip_adapter(&n) {
                continue;
            }
            let mut g = GpuInfo { name: n.clone(), driver: win::s(&o, "DriverVersion"), vendor: win::s(&o, "AdapterCompatibility"), ..Default::default() };
            g.driver_date = win::cim_date(&win::s(&o, "DriverDate"));
            let mut vram = vram_from_registry(&n);
            if vram <= 0 {
                vram = win::n(&o, "AdapterRAM");
            }
            g.vram_mb = vram / (1024 * 1024);
            g.hz = win::n(&o, "CurrentRefreshRate");
            let (w, hh) = (win::n(&o, "CurrentHorizontalResolution"), win::n(&o, "CurrentVerticalResolution"));
            if w > 0 && hh > 0 {
                g.res = format!("{w}x{hh}");
            }
            h.gpus.push(g);
        }
        if h.gpus.is_empty() {
            h.gpu_fallback();
        }

        for o in win::wmi(cv, "SELECT BankLabel,DeviceLocator,Capacity,Speed,ConfiguredClockSpeed,Manufacturer,PartNumber FROM Win32_PhysicalMemory") {
            let m = RamModule {
                slot: win::s(&o, "DeviceLocator"),
                capacity_gb: win::n(&o, "Capacity") as f64 / 1073741824.0,
                speed: win::n(&o, "Speed"),
                configured: win::n(&o, "ConfiguredClockSpeed"),
                maker: win::s(&o, "Manufacturer"),
                part: win::s(&o, "PartNumber"),
            };
            h.ram_total_gb += m.capacity_gb;
            h.ram.push(m);
        }
        if h.ram_total_gb <= 0.0 {
            // trimmed Windows builds sometimes hide the modules; fall back to the total Windows sees
            let (t, _) = win::memory_mb();
            h.ram_total_gb = (t / 1024.0).round();
        }
        for o in win::wmi(cv, "SELECT MemoryDevices FROM Win32_PhysicalMemoryArray") {
            h.ram_slots += win::n(&o, "MemoryDevices");
        }
        for o in win::wmi(cv, "SELECT Manufacturer,Product FROM Win32_BaseBoard") {
            h.board = format!("{} {}", win::s(&o, "Manufacturer"), win::s(&o, "Product")).trim().to_string();
        }
        for o in win::wmi(cv, "SELECT SMBIOSBIOSVersion FROM Win32_BIOS") {
            h.bios = win::s(&o, "SMBIOSBIOSVersion");
        }
        for o in win::wmi(cv, "SELECT Caption,BuildNumber,LastBootUpTime FROM Win32_OperatingSystem") {
            h.os = win::s(&o, "Caption").replace("Microsoft ", "");
            h.os_build = win::s(&o, "BuildNumber");
            if let Some(b) = win::cim_date(&win::s(&o, "LastBootUpTime")) {
                h.uptime_days = (core::local_now().naive_local() - b).num_seconds() as f64 / 86400.0;
            }
        }
        for o in win::wmi(cv, "SELECT Index,Model,Size FROM Win32_DiskDrive") {
            let size = win::n(&o, "Size") as f64 / 1073741824.0;
            if size <= 0.0 {
                continue; // empty card reader slot
            }
            let model = win::s(&o, "Model");
            let kind = win::drive_kind(&format!(r"\\.\PhysicalDrive{}", win::n(&o, "Index")), &model);
            h.disks.push(DiskInfo { model, kind, size_gb: size });
        }
        let sd = win::system_drive();
        for (letter, _, free, total) in win::fixed_volumes() {
            if letter.eq_ignore_ascii_case(&sd) {
                h.sys_drive = format!("{letter}\\");
                h.sys_free_gb = free as f64 / 1073741824.0;
                h.sys_total_gb = total as f64 / 1073741824.0;
            }
        }
        h.hags = reg::read_i64(Hive::Hklm, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode") == Some(2);
        for o in win::wmi("ROOT\\SecurityCenter2", "SELECT displayName FROM AntiVirusProduct") {
            h.antivirus.push(win::s(&o, "displayName"));
        }
        for o in win::wmi(cv, "SELECT ChassisTypes FROM Win32_SystemEnclosure") {
            if win::nums(&o, "ChassisTypes").iter().any(|c| [8, 9, 10, 11, 12, 14, 18, 21, 30, 31, 32].contains(c)) {
                h.is_laptop = true;
            }
        }
        h.has_battery = !win::wmi(cv, "SELECT Name FROM Win32_Battery").is_empty();
        let (guid, name) = active_power_plan();
        h.power_plan_guid = guid;
        h.power_plan = name;
        h.build_findings();
        h
    }

    /// If WMI lists no graphics adapter, read them straight from the registry class key.
    fn gpu_fallback(&mut self) {
        for sub in reg::subkeys(Hive::Hklm, GPU_CLASS) {
            if sub.len() != 4 {
                continue;
            }
            let key = format!(r"{GPU_CLASS}\{sub}");
            let Some(n) = reg::read_string(Hive::Hklm, &key, "DriverDesc") else { continue };
            if skip_adapter(&n) {
                continue;
            }
            self.gpus.push(GpuInfo {
                driver: reg::read_string(Hive::Hklm, &key, "DriverVersion").unwrap_or_default(),
                vendor: reg::read_string(Hive::Hklm, &key, "ProviderName").unwrap_or_default(),
                vram_mb: vram_from_registry(&n) / (1024 * 1024),
                name: n,
                ..Default::default()
            });
        }
        if !self.gpus.is_empty() {
            self.gpu_source_note = "Graphics adapters were read from the registry because WMI returned none.".into();
        }
    }

    pub fn build_findings(&mut self) {
        let mut f: Vec<Finding> = vec![];
        if self.ram.is_empty() {
            f.push(Finding::new(1, "RAM not readable", "Windows did not report memory module details."));
        } else {
            if self.ram.len() == 1 && self.ram_slots >= 2 {
                f.push(Finding::new(2, "Single memory stick", "Only one RAM module is installed, so memory runs single-channel. Two matching sticks give noticeably more bandwidth, which helps CPU-bound games."));
            }
            let mut parts: Vec<String> = self.ram.iter().map(|m| m.part.trim().to_uppercase()).collect();
            parts.dedup();
            parts.sort();
            parts.dedup();
            let mut caps: Vec<i64> = self.ram.iter().map(|m| m.capacity_gb.round() as i64).collect();
            caps.sort();
            caps.dedup();
            let mut spd: Vec<i64> = self.ram.iter().map(|m| m.speed).collect();
            spd.sort();
            spd.dedup();
            if self.ram.len() > 1 && (parts.len() > 1 || caps.len() > 1 || spd.len() > 1) {
                let why = if parts.len() > 1 {
                    format!("different part numbers ({})", parts.join(" / "))
                } else if caps.len() > 1 {
                    "different capacities".into()
                } else {
                    "different rated speeds".into()
                };
                f.push(Finding::new(2, "RAM sticks are not a matched kit", format!("The installed modules have {why}. Mixed kits can be unstable at XMP/DOCP speeds and are a classic cause of random game crashes and heap-corruption errors. Run a memory test and, if errors appear, lower the RAM speed or use a matched kit.")));
            }
            let slow = self.ram.iter().filter(|m| m.configured > 0 && m.speed > 0 && m.configured + 100 < m.speed).count();
            if slow > 0 {
                f.push(Finding::new(2, "RAM running below its rated speed", format!("Memory is set to {} MT/s but rated for {} MT/s. Enable DOCP / XMP in the BIOS for free performance.", self.ram[0].configured, self.ram[0].speed)));
            } else if self.ram.iter().any(|m| m.configured >= 2933) {
                f.push(Finding::new(0, "RAM speed", format!("{} MT/s, {} module(s), {:.0} GB total.", self.ram[0].configured, self.ram.len(), self.ram_total_gb)));
            }
            if self.ram_total_gb > 0.0 && self.ram_total_gb < 15.5 {
                f.push(Finding::new(2, "Low memory", format!("Only {:.0} GB of RAM. Modern games and streaming are happier with 16 GB or more.", self.ram_total_gb)));
            }
        }
        if self.antivirus.is_empty() {
            f.push(Finding::new(2, "No antivirus registered", "Windows Security Center reports no active antivirus. Install one you trust, or re-enable Windows Defender, to stay protected."));
        } else {
            f.push(Finding::new(0, "Antivirus", self.antivirus.join(", ")));
        }
        if self.sys_total_gb > 0.0 {
            let pct = self.sys_free_gb / self.sys_total_gb * 100.0;
            if pct < 10.0 {
                f.push(Finding::new(3, "System drive almost full", format!("{} has only {:.1} GB free ({:.0}%). SSDs slow down when nearly full.", self.sys_drive, self.sys_free_gb, pct)));
            } else if pct < 20.0 {
                f.push(Finding::new(2, "System drive getting full", format!("{} has {:.1} GB free ({:.0}%). Keep at least 20% free for best SSD speed.", self.sys_drive, self.sys_free_gb, pct)));
            } else {
                f.push(Finding::new(0, "System drive space", format!("{:.0} GB free on {}", self.sys_free_gb, self.sys_drive)));
            }
        }
        if !self.disks.is_empty() && self.disks.iter().all(|d| d.kind.ends_with("HDD")) {
            f.push(Finding::new(2, "No SSD detected", "Games and Windows on a hard disk load slowly and stutter. An SSD is the biggest upgrade for that."));
        }
        if let Some(g) = self.main_gpu() {
            if let Some(dd) = g.driver_date {
                let months = (core::local_now().naive_local() - dd).num_days() as f64 / 30.4;
                if months > 12.0 {
                    f.push(Finding::new(2, "Old graphics driver", format!("{} driver is from {}. Update from the {} website.", g.name, dd.format("%b %Y"), if g.vendor.is_empty() { "GPU" } else { &g.vendor })));
                } else {
                    f.push(Finding::new(0, "Graphics driver", format!("{} ({})", g.driver, dd.format("%b %Y"))));
                }
            }
        }
        if self.uptime_days > 7.0 {
            f.push(Finding::new(1, "Long uptime", format!("PC has been on for {:.0} days. A restart clears leaked memory and pending updates.", self.uptime_days)));
        }
        if self.gpus.len() > 1 {
            let main = self.main_gpu().map(|g| g.name.clone()).unwrap_or_else(|| "dedicated GPU".into());
            f.push(Finding::new(1, "More than one GPU", format!("Make sure your game is set to use the {main} (see App Profiles > Graphics card).")));
        }
        self.findings = f;
    }

    pub fn summary(&self) -> String {
        let mut s = String::new();
        s += &format!("CPU: {} ({}C/{}T)\n", self.cpu_name, self.cores, self.threads);
        for g in &self.gpus {
            s += &format!("GPU: {} {} MB driver {}\n", g.name, g.vram_mb, g.driver);
        }
        s += &format!("RAM: {:.0} GB in {}/{} slots\n", self.ram_total_gb, self.ram.len(), self.ram_slots);
        for m in &self.ram {
            s += &format!("  {} {:.0}GB {}/{} {} {}\n", m.slot, m.capacity_gb, m.speed, m.configured, m.maker, m.part);
        }
        s += &format!("Board: {} BIOS {}\nOS: {} build {}\n", self.board, self.bios, self.os, self.os_build);
        for d in &self.disks {
            s += &format!("Disk: {} {} {:.0} GB\n", d.model, d.kind, d.size_gb);
        }
        s += &format!("HAGS: {}  AV: {}\n", self.hags, self.antivirus.join(","));
        for f in &self.findings {
            s += &format!("[{}] {} - {}\n", f.level, f.title, f.detail);
        }
        s
    }
}

/// Reads hardware on a background thread; WMI must not run on the window thread.
pub fn read_in_background() -> std::sync::mpsc::Receiver<HardwareInfo> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let h = std::panic::catch_unwind(HardwareInfo::read).unwrap_or_else(|_| {
            log_err("hardware", "reading hardware failed");
            HardwareInfo::default()
        });
        let _ = tx.send(h);
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stick(part: &str, gb: f64, speed: i64, conf: i64) -> RamModule {
        RamModule { slot: "A".into(), capacity_gb: gb, speed, configured: conf, maker: "x".into(), part: part.into() }
    }
    #[test]
    fn mismatched_kit_and_slow_ram_are_found() {
        let mut h = HardwareInfo { ram: vec![stick("A1", 8.0, 3200, 2133), stick("B2", 16.0, 3200, 2133)], ram_slots: 4, ram_total_gb: 24.0, ..Default::default() };
        h.build_findings();
        let t: Vec<&str> = h.findings.iter().map(|f| f.title.as_str()).collect();
        assert!(t.contains(&"RAM sticks are not a matched kit"));
        assert!(t.contains(&"RAM running below its rated speed"));
        assert!(t.contains(&"No antivirus registered"));
    }
    #[test]
    fn matched_kit_is_fine_and_main_gpu_is_the_biggest() {
        let mut h = HardwareInfo { ram: vec![stick("X", 16.0, 3200, 3200), stick("X", 16.0, 3200, 3200)], ram_slots: 4, ram_total_gb: 32.0, antivirus: vec!["Defender".into()], ..Default::default() };
        h.gpus = vec![GpuInfo { name: "iGPU".into(), vram_mb: 512, ..Default::default() }, GpuInfo { name: "RX 6600".into(), vram_mb: 8176, ..Default::default() }];
        h.build_findings();
        assert!(!h.findings.iter().any(|f| f.level >= 2));
        assert_eq!(h.main_gpu().unwrap().name, "RX 6600");
    }
}
