//! Live numbers for the Dashboard, Processes and Game Mode pages (port of Monitor.cs and Sensors.cs).
//! Language-independent Windows performance counters (PDH English names), the NVIDIA library when present,
//! the graphics driver's own temperature, and CPU temperature from MSI Afterburner or HWiNFO shared memory.
//! No kernel driver is installed: such drivers can conflict with anti-cheat.

use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct Reading {
    pub value: f64,
    pub source: String,
    pub reason: String,
}

impl Reading {
    pub fn of(v: f64, src: impl Into<String>) -> Self {
        Reading { value: v, source: src.into(), reason: String::new() }
    }
    pub fn none(why: impl Into<String>) -> Self {
        Reading { value: -1.0, source: String::new(), reason: why.into() }
    }
    pub fn ok(&self) -> bool {
        self.value >= 0.0
    }
}

#[derive(Debug, Clone, Default)]
pub struct ProcRow {
    pub name: String,
    pub count: u32,
    pub pid: u32,
    pub path: String,
    pub cpu: f64,
    pub gpu: f64,
    pub ram_mb: f64,
    pub vram_mb: f64,
    pub is_game: bool,
}

impl ProcRow {
    pub fn display(&self) -> String {
        if self.count > 1 { format!("{}  ({})", self.name, self.count) } else { self.name.clone() }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Sample {
    pub cpu: f64,
    pub gpu: f64,
    pub ram_used_mb: f64,
    pub ram_total_mb: f64,
    pub vram_used_mb: f64,
    pub gpu_ok: bool,
    pub gpu_source: String,
    pub gpu_reason: String,
    pub gpu_temp: Reading,
    pub cpu_temp: Reading,
    pub disk: Reading,
    pub gpu_fan: Reading,
    pub rows: Vec<ProcRow>,
}

pub const KNOWN_GAMES: &[&str] = &[
    "TslGame", "VALORANT-Win64-Shipping", "VALORANT", "cs2", "csgo", "FortniteClient-Win64-Shipping", "r5apex", "r5apex_dx12", "ApexLegends",
    "Overwatch", "GTA5", "GTA5_Enhanced", "RDR2", "eldenring", "nightreign", "cyberpunk2077", "witcher3", "Destiny2", "RainbowSix", "RainbowSix_Vulkan",
    "dota2", "League of Legends", "RobloxPlayerBeta", "FallGuys_client_game", "VRChat", "Minecraft", "javaw", "BF2042", "bf1", "bfv", "Warzone", "cod", "ModernWarfare",
    "MarvelRivals-Win64-Shipping", "Deadlock", "hl2", "Palworld-Win64-Shipping", "Lethal Company", "Rust", "RustClient", "EscapeFromTarkov", "TheFinals",
    "Wuthering Waves", "GenshinImpact", "StarRail", "ZenlessZoneZero", "Hades2", "HorizonZeroDawn", "Cyberpunk2077", "hogwartslegacy", "Wow", "WoW-64", "Diablo IV", "PathOfExile_x64", "ffxiv_dx11",
];

/// Known game, or one the person added (Settings `custom_games`). Name without .exe.
pub fn is_game_name(n: &str) -> bool {
    let n = n.trim_end_matches(".exe").trim_end_matches(".EXE");
    if KNOWN_GAMES.iter().any(|g| g.eq_ignore_ascii_case(n)) {
        return true;
    }
    crate::core::Settings::get("custom_games", "").split(',').map(|s| s.trim()).any(|s| !s.is_empty() && s.trim_end_matches(".exe").eq_ignore_ascii_case(n))
}

/// pid -> (max engine-type utilisation) and overall max engine type, from "GPU Engine" instance names.
pub fn gpu_from_instances(vals: &[(String, f64)]) -> (HashMap<u32, f64>, f64) {
    let re = regex::Regex::new(r"pid_(\d+)_.*?engtype_(.+)$").unwrap();
    let mut per: HashMap<u32, HashMap<String, f64>> = HashMap::new();
    let mut total: HashMap<String, f64> = HashMap::new();
    for (name, v) in vals {
        if *v <= 0.0 {
            continue;
        }
        let Some(c) = re.captures(name) else { continue };
        let Ok(pid) = c[1].parse::<u32>() else { continue };
        let t = c[2].to_string();
        *per.entry(pid).or_default().entry(t.clone()).or_default() += v;
        *total.entry(t).or_default() += v;
    }
    let pids = per.into_iter().map(|(p, m)| (p, m.values().cloned().fold(0.0, f64::max).min(100.0))).collect();
    let tot = total.values().cloned().fold(0.0, f64::max).min(100.0);
    (pids, tot)
}

#[cfg(windows)]
pub use imp::Monitor;

#[cfg(not(windows))]
pub struct Monitor;
#[cfg(not(windows))]
impl Monitor {
    pub fn new() -> Self {
        Monitor
    }
    pub fn sample(&mut self) -> Sample {
        Sample::default()
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use crate::core::{log_err, mb};
    use std::time::Instant;
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System, UpdateKind};
    use windows::Win32::System::Performance::*;
    use windows::core::{HSTRING, PCWSTR};

    const DBL: PDH_FMT = PDH_FMT(0x200 | 0x8000); // double, no 100% cap

    struct Pdh {
        q: PDH_HQUERY,
        counters: Vec<Option<PDH_HCOUNTER>>,
    }

    impl Pdh {
        fn new(paths: &[&str]) -> Option<Pdh> {
            let mut q = PDH_HQUERY::default();
            if unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut q) } != 0 {
                return None;
            }
            let counters = paths
                .iter()
                .map(|p| {
                    let mut c = PDH_HCOUNTER::default();
                    let r = unsafe { PdhAddEnglishCounterW(q, &HSTRING::from(*p), 0, &mut c) };
                    if r == 0 { Some(c) } else { None }
                })
                .collect();
            let p = Pdh { q, counters };
            p.collect();
            Some(p)
        }
        fn collect(&self) -> bool {
            unsafe { PdhCollectQueryData(self.q) == 0 }
        }
        fn value(&self, i: usize) -> Option<f64> {
            let c = (*self.counters.get(i)?)?;
            let mut v = PDH_FMT_COUNTERVALUE::default();
            let r = unsafe { PdhGetFormattedCounterValue(c, DBL, None, &mut v) };
            if r != 0 || v.CStatus != 0 {
                return None;
            }
            Some(unsafe { v.Anonymous.doubleValue })
        }
        fn array(&self, i: usize, raw_large: bool) -> Vec<(String, f64)> {
            let Some(Some(c)) = self.counters.get(i).copied() else { return vec![] };
            let fmt = if raw_large { PDH_FMT_LARGE } else { DBL };
            let (mut size, mut count) = (0u32, 0u32);
            let r = unsafe { PdhGetFormattedCounterArrayW(c, fmt, &mut size, &mut count, None) };
            if r != PDH_MORE_DATA as u32 || size == 0 {
                return vec![];
            }
            let mut buf = vec![0u8; size as usize + 16];
            let p = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            let r = unsafe { PdhGetFormattedCounterArrayW(c, fmt, &mut size, &mut count, Some(p)) };
            if r != 0 {
                return vec![];
            }
            let items = unsafe { std::slice::from_raw_parts(p, count as usize) };
            items
                .iter()
                .filter(|it| it.FmtValue.CStatus == 0)
                .map(|it| {
                    let name = unsafe { it.szName.to_string() }.unwrap_or_default();
                    let v = unsafe { if raw_large { it.FmtValue.Anonymous.largeValue as f64 } else { it.FmtValue.Anonymous.doubleValue } };
                    (name, v)
                })
                .collect()
        }
    }

    impl Drop for Pdh {
        fn drop(&mut self) {
            unsafe {
                let _ = PdhCloseQuery(self.q);
            }
        }
    }

    pub struct Monitor {
        sys: Option<System>,
        pdh: Option<Pdh>,
        pdh_retry: Option<Instant>,
        gpu_reason: String,
        primary_luid: i64,
        thermal_why: String,
        last_path: HashMap<u32, String>,
    }

    // 0 cpu total, 1 gpu engine, 2 gpu process memory, 3 gpu adapter memory, 4 disk idle, 5 thermal zones
    const COUNTERS: &[&str] = &[
        r"\Processor(_Total)\% Processor Time",
        r"\GPU Engine(*)\Utilization Percentage",
        r"\GPU Process Memory(*)\Dedicated Usage",
        r"\GPU Adapter Memory(*)\Dedicated Usage",
        r"\PhysicalDisk(_Total)\% Idle Time",
        r"\Thermal Zone Information(*)\Temperature",
    ];

    impl Default for Monitor {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Monitor {
        pub fn new() -> Monitor {
            Monitor {
                sys: System::new_with_specifics(RefreshKind::nothing()).ok(),
                pdh: Pdh::new(COUNTERS),
                pdh_retry: None,
                gpu_reason: String::new(),
                primary_luid: 0,
                thermal_why: String::new(),
                last_path: HashMap::new(),
            }
        }

        pub fn sample(&mut self) -> Sample {
            let mut s = Sample::default();
            let (total, avail) = crate::win::memory_mb();
            s.ram_total_mb = total;
            s.ram_used_mb = total - avail;
            if self.pdh.is_none() && self.pdh_retry.map(|t| t.elapsed().as_secs() >= 15).unwrap_or(true) {
                self.pdh = Pdh::new(COUNTERS);
                self.pdh_retry = Some(Instant::now());
            }
            let mut gpu_pid: HashMap<u32, f64> = HashMap::new();
            let mut vram_pid: HashMap<u32, f64> = HashMap::new();
            if let Some(p) = &self.pdh {
                if p.collect() {
                    s.cpu = p.value(0).unwrap_or(0.0).clamp(0.0, 100.0);
                    let eng = p.array(1, false);
                    if p.counters[1].is_some() {
                        let (pids, tot) = gpu_from_instances(&eng);
                        gpu_pid = pids;
                        s.gpu = tot;
                        s.gpu_ok = true;
                        s.gpu_source = "Windows GPU counters".into();
                    } else {
                        self.gpu_reason = "the GPU Engine counters are missing (needs Windows 10 1709 or newer with a WDDM 2.x driver)".into();
                    }
                    let pidre = regex::Regex::new(r"pid_(\d+)_").unwrap();
                    for (n, v) in p.array(2, true) {
                        if let Some(c) = pidre.captures(&n) {
                            if let Ok(pid) = c[1].parse::<u32>() {
                                *vram_pid.entry(pid).or_default() += v / 1048576.0;
                            }
                        }
                    }
                    let luidre = regex::Regex::new(r"luid_0x([0-9a-fA-F]+)_0x([0-9a-fA-F]+)").unwrap();
                    let mut best = 0.0;
                    for (n, v) in p.array(3, true) {
                        let m = v / 1048576.0;
                        if m >= best {
                            best = m;
                            if let Some(c) = luidre.captures(&n) {
                                let hi = i64::from_str_radix(&c[1], 16).unwrap_or(0);
                                let lo = i64::from_str_radix(&c[2], 16).unwrap_or(0);
                                self.primary_luid = (hi << 32) | lo;
                            }
                        }
                    }
                    s.vram_used_mb = best;
                    s.disk = match p.value(4) {
                        Some(idle) => Reading::of((100.0 - idle).clamp(0.0, 100.0), "Windows disk counters"),
                        None => Reading::none("Windows disk counters are not available."),
                    };
                    let zones = p.array(5, false);
                    let t = zones.iter().map(|(_, k)| k - 273.15).fold(-1.0, f64::max);
                    self.thermal_why = if zones.is_empty() {
                        "Windows lists no thermal zones on this PC.".into()
                    } else if (25.0..=110.0).contains(&t) {
                        String::new()
                    } else {
                        format!("Windows only exposes a motherboard thermal zone here ({:.0}\u{b0}C), which is not the CPU core temperature.", t)
                    };
                    if self.thermal_why.is_empty() {
                        s.cpu_temp = Reading::of(t, "Motherboard thermal zone (approximate, not the CPU core sensor)");
                    }
                } else {
                    self.pdh = None;
                    self.gpu_reason = "Windows performance counters did not answer".into();
                }
            }
            // temperatures
            let nv = nvml::poll();
            let ka = kmt::read();
            if let Some(b) = nv.iter().filter(|g| g.temp >= 0.0).max_by(|a, b| a.temp.total_cmp(&b.temp)) {
                s.gpu_temp = Reading::of(b.temp, "NVIDIA driver (NVML)");
            } else {
                let pick = ka.iter().find(|a| a.temp >= 0.0 && a.luid == self.primary_luid).or_else(|| ka.iter().filter(|a| a.temp >= 0.0).max_by(|a, b| a.temp.total_cmp(&b.temp)));
                match pick {
                    Some(a) => {
                        s.gpu_temp = Reading::of(a.temp, "Windows graphics driver");
                        if a.fan > 0 {
                            s.gpu_fan = Reading::of(a.fan as f64, "Windows graphics driver");
                        }
                    }
                    None => s.gpu_temp = Reading::none(if ka.is_empty() { "Windows did not list a graphics adapter for sensors." } else { "The graphics driver does not report a temperature to Windows." }),
                }
            }
            if !s.gpu_ok {
                if let Some(g) = nv.iter().filter(|g| g.util >= 0.0).max_by(|a, b| a.util.total_cmp(&b.util)) {
                    s.gpu = g.util;
                    s.gpu_ok = true;
                    s.gpu_source = "NVIDIA driver (NVML)".into();
                }
            }
            if s.vram_used_mb <= 0.0 {
                s.vram_used_mb = nv.iter().map(|g| g.vram_used).fold(0.0, f64::max);
            }
            if !s.gpu_ok {
                s.gpu_reason = format!("{}. Retrying automatically.", if self.gpu_reason.is_empty() { "No GPU counters" } else { &self.gpu_reason });
            }
            let ext = ext::cpu_temp();
            if ext.ok() {
                s.cpu_temp = ext;
            } else if !s.cpu_temp.ok() {
                s.cpu_temp = Reading::none(format!("{} {} Reading core temperature needs a hardware sensor driver, which this app does not install because such drivers can conflict with anti-cheat.", ext.reason, self.thermal_why));
            }
            // programs
            let mut by_name: HashMap<String, ProcRow> = HashMap::new();
            if let Some(sys) = self.sys.as_mut() {
                sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_cpu().with_memory().with_exe(UpdateKind::OnlyIfNotSet));
                let n = std::thread::available_parallelism().map(|x| x.get() as f64).unwrap_or(1.0);
                for (pid, p) in sys.processes() {
                    let pid = pid.as_u32();
                    if pid == 0 {
                        continue;
                    }
                    let mut name = p.name().to_string_lossy().to_string();
                    if name.to_lowercase().ends_with(".exe") {
                        name.truncate(name.len() - 4);
                    }
                    let path = p.exe().map(|e| e.to_string_lossy().to_string()).unwrap_or_default();
                    let r = by_name.entry(name.to_lowercase()).or_insert_with(|| ProcRow { is_game: is_game_name(&name), name: name.clone(), pid, ..Default::default() });
                    r.count += 1;
                    r.cpu += p.cpu_usage() as f64 / n;
                    r.gpu += gpu_pid.get(&pid).copied().unwrap_or(0.0);
                    r.ram_mb += p.memory() as f64 / 1048576.0;
                    r.vram_mb += vram_pid.get(&pid).copied().unwrap_or(0.0);
                    if r.path.is_empty() && !path.is_empty() {
                        r.path = path;
                        r.pid = pid;
                        if !r.is_game && crate::games::is_game_path(&r.path) {
                            r.is_game = true;
                        }
                    }
                }
            }
            for r in by_name.values_mut() {
                r.gpu = r.gpu.min(100.0);
                if !r.path.is_empty() {
                    self.last_path.insert(r.pid, r.path.clone());
                }
            }
            s.rows = by_name.into_values().collect();
            if s.rows.is_empty() {
                log_err("monitor", "no processes read");
            }
            let _ = mb(0.0);
            s
        }
    }

    // ---------------------------------------------------------------- NVIDIA library (only when an NVIDIA driver is installed)
    pub mod nvml {
        use std::sync::Mutex;
        use std::time::Instant;
        use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
        use windows::core::{HSTRING, PCSTR};

        #[derive(Debug, Clone)]
        pub struct NvGpu {
            pub name: String,
            pub temp: f64,
            pub util: f64,
            pub vram_used: f64,
            pub vram_total: f64,
        }

        type FInit = unsafe extern "C" fn() -> i32;
        type FCount = unsafe extern "C" fn(*mut u32) -> i32;
        type FHandle = unsafe extern "C" fn(u32, *mut usize) -> i32;
        type FName = unsafe extern "C" fn(usize, *mut u8, u32) -> i32;
        type FTemp = unsafe extern "C" fn(usize, i32, *mut u32) -> i32;
        type FUtil = unsafe extern "C" fn(usize, *mut [u32; 2]) -> i32;
        type FMem = unsafe extern "C" fn(usize, *mut [u64; 3]) -> i32;

        struct Lib {
            count: FCount,
            handle: FHandle,
            name: Option<FName>,
            temp: Option<FTemp>,
            util: Option<FUtil>,
            mem: Option<FMem>,
        }

        static STATE: Mutex<(Option<Lib>, Option<Instant>, String)> = Mutex::new((None, None, String::new()));

        fn init() -> Option<Lib> {
            let sys = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into()) + r"\System32\nvml.dll";
            let pf = std::env::var("ProgramW6432").or_else(|_| std::env::var("ProgramFiles")).unwrap_or_else(|_| r"C:\Program Files".into()) + r"\NVIDIA Corporation\NVSMI\nvml.dll";
            for p in [sys, pf] {
                if !std::path::Path::new(&p).exists() {
                    continue;
                }
                unsafe {
                    let Ok(h) = LoadLibraryW(&HSTRING::from(p.as_str())) else { continue };
                    let f = |n: &str| GetProcAddress(h, PCSTR(format!("{n}\0").as_ptr()));
                    let (Some(i), Some(c), Some(hd)) = (f("nvmlInit_v2"), f("nvmlDeviceGetCount_v2"), f("nvmlDeviceGetHandleByIndex_v2")) else { continue };
                    let init: FInit = std::mem::transmute(i);
                    if init() != 0 {
                        continue;
                    }
                    return Some(Lib {
                        count: std::mem::transmute::<_, FCount>(c),
                        handle: std::mem::transmute::<_, FHandle>(hd),
                        name: f("nvmlDeviceGetName").map(|x| std::mem::transmute::<_, FName>(x)),
                        temp: f("nvmlDeviceGetTemperature").map(|x| std::mem::transmute::<_, FTemp>(x)),
                        util: f("nvmlDeviceGetUtilizationRates").map(|x| std::mem::transmute::<_, FUtil>(x)),
                        mem: f("nvmlDeviceGetMemoryInfo").map(|x| std::mem::transmute::<_, FMem>(x)),
                    });
                }
            }
            None
        }

        pub fn poll() -> Vec<NvGpu> {
            let Ok(mut st) = STATE.lock() else { return vec![] };
            if st.0.is_none() {
                if st.1.map(|t| t.elapsed().as_secs() < 30).unwrap_or(false) {
                    return vec![];
                }
                st.1 = Some(Instant::now());
                st.0 = init();
                st.2 = if st.0.is_some() { "ok".into() } else { "nvml.dll not found (no NVIDIA driver installed)".into() };
            }
            let Some(l) = st.0.as_ref() else { return vec![] };
            let mut out = vec![];
            unsafe {
                let mut n = 0u32;
                if (l.count)(&mut n) != 0 {
                    st.0 = None;
                    return out;
                }
                for i in 0..n {
                    let mut h = 0usize;
                    if (l.handle)(i, &mut h) != 0 {
                        continue;
                    }
                    let mut g = NvGpu { name: String::new(), temp: -1.0, util: -1.0, vram_used: -1.0, vram_total: -1.0 };
                    if let Some(f) = l.name {
                        let mut b = [0u8; 96];
                        if f(h, b.as_mut_ptr(), 96) == 0 {
                            g.name = String::from_utf8_lossy(&b[..b.iter().position(|x| *x == 0).unwrap_or(96)]).to_string();
                        }
                    }
                    if let Some(f) = l.temp {
                        let mut t = 0u32;
                        if f(h, 0, &mut t) == 0 {
                            g.temp = t as f64;
                        }
                    }
                    if let Some(f) = l.util {
                        let mut u = [0u32; 2];
                        if f(h, &mut u) == 0 {
                            g.util = u[0] as f64;
                        }
                    }
                    if let Some(f) = l.mem {
                        let mut m = [0u64; 3];
                        if f(h, &mut m) == 0 {
                            g.vram_total = m[0] as f64 / 1048576.0;
                            g.vram_used = m[2] as f64 / 1048576.0;
                        }
                    }
                    out.push(g);
                }
            }
            out
        }
    }

    // ---------------------------------------------------------------- graphics driver temperature (D3DKMT)
    pub mod kmt {
        #[repr(C)]
        #[derive(Clone, Copy, Default)]
        struct Luid {
            low: u32,
            high: i32,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Default)]
        struct AdapterInfo {
            h: u32,
            luid: Luid,
            sources: u32,
            precise: i32,
        }
        #[repr(C)]
        struct Enum2 {
            n: u32,
            p: *mut AdapterInfo,
        }
        #[repr(C)]
        struct Query {
            h: u32,
            ty: i32,
            data: *mut u8,
            size: u32,
        }
        #[repr(C)]
        struct Close {
            h: u32,
        }
        #[link(name = "gdi32")]
        unsafe extern "system" {
            fn D3DKMTEnumAdapters2(e: *mut Enum2) -> i32;
            fn D3DKMTQueryAdapterInfo(q: *mut Query) -> i32;
            fn D3DKMTCloseAdapter(c: *mut Close) -> i32;
        }

        pub struct Adapter {
            pub luid: i64,
            pub temp: f64,
            pub fan: i32,
        }

        /// KMTQAITYPE_ADAPTERPERFDATA: 62 in current SDKs, 56 on older ones.
        pub fn read() -> Vec<Adapter> {
            let mut res = vec![];
            unsafe {
                let mut e = Enum2 { n: 0, p: std::ptr::null_mut() };
                if D3DKMTEnumAdapters2(&mut e) != 0 || e.n == 0 {
                    return res;
                }
                let mut arr = vec![AdapterInfo::default(); e.n as usize];
                e.p = arr.as_mut_ptr();
                if D3DKMTEnumAdapters2(&mut e) != 0 {
                    return res;
                }
                for ai in arr.iter().take(e.n as usize) {
                    let mut a = Adapter { luid: ((ai.luid.high as i64) << 32) | ai.luid.low as i64, temp: -1.0, fan: -1 };
                    let mut data = [0u8; 128];
                    for ty in [62, 56] {
                        data.fill(0);
                        let mut q = Query { h: ai.h, ty, data: data.as_mut_ptr(), size: 64 };
                        if D3DKMTQueryAdapterInfo(&mut q) != 0 {
                            continue;
                        }
                        let raw = u32::from_le_bytes([data[56], data[57], data[58], data[59]]);
                        let fan = u32::from_le_bytes([data[48], data[49], data[50], data[51]]);
                        if fan > 0 && fan < 20000 {
                            a.fan = fan as i32;
                        }
                        if (130..=1500).contains(&raw) {
                            a.temp = raw as f64 / 10.0; // deci-Celsius
                            break;
                        }
                        if (15..130).contains(&raw) {
                            a.temp = raw as f64;
                            break;
                        }
                    }
                    let mut c = Close { h: ai.h };
                    D3DKMTCloseAdapter(&mut c);
                    res.push(a);
                }
            }
            res
        }
    }

    // ---------------------------------------------------------------- CPU temperature from MSI Afterburner or HWiNFO
    pub mod ext {
        use super::Reading;
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Memory::{FILE_MAP_READ, MapViewOfFile, OpenFileMappingW, UnmapViewOfFile, VirtualQuery, MEMORY_BASIC_INFORMATION};
        use windows::core::HSTRING;

        fn with_map<T>(name: &str, f: impl FnOnce(&[u8]) -> T) -> Option<T> {
            unsafe {
                let h = OpenFileMappingW(FILE_MAP_READ.0, false, &HSTRING::from(name)).ok()?;
                let v = MapViewOfFile(h, FILE_MAP_READ, 0, 0, 0);
                if v.Value.is_null() {
                    let _ = CloseHandle(h);
                    return None;
                }
                let mut mbi = MEMORY_BASIC_INFORMATION::default();
                VirtualQuery(Some(v.Value), &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>());
                let s = std::slice::from_raw_parts(v.Value as *const u8, mbi.RegionSize);
                let r = f(s);
                let _ = UnmapViewOfFile(v);
                let _ = CloseHandle(h);
                Some(r)
            }
        }

        fn u32at(b: &[u8], o: usize) -> u32 {
            b.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]])).unwrap_or(0)
        }
        fn s_at(b: &[u8], o: usize, max: usize) -> String {
            let Some(x) = b.get(o..o + max) else { return String::new() };
            let n = x.iter().position(|c| *c == 0).unwrap_or(max);
            x[..n].iter().map(|c| *c as char).collect()
        }

        pub fn afterburner() -> Reading {
            let r = with_map("MAHMSharedMemory", |a| {
                if u32at(a, 0) == 0xDEAD {
                    return Reading::none("MSI Afterburner is closing.");
                }
                let (hdr, num, esz) = (u32at(a, 8) as usize, u32at(a, 12) as usize, u32at(a, 16) as usize);
                if num == 0 || num > 600 || !(1312..=4096).contains(&esz) || hdr > 4096 {
                    return Reading::none("MSI Afterburner shared memory has an unknown layout.");
                }
                let (mut best, mut best_name, mut exact) = (-1.0f64, String::new(), false);
                for i in 0..num {
                    let o = hdr + i * esz;
                    if o + esz > a.len() {
                        break;
                    }
                    let name = s_at(a, o, 260);
                    let n = name.to_lowercase();
                    if !n.contains("cpu") || !n.contains("temp") || n.contains("gpu") {
                        continue;
                    }
                    let v = f32::from_le_bytes([a[o + 1300], a[o + 1301], a[o + 1302], a[o + 1303]]) as f64;
                    if v.is_nan() || !(5.0..=125.0).contains(&v) {
                        continue;
                    }
                    let main = n == "cpu temperature" || n.contains("package") || n.contains("tctl") || n.contains("tdie");
                    if main && !exact {
                        best = v;
                        best_name = name;
                        exact = true;
                    } else if main == exact && v > best {
                        best = v;
                        best_name = name;
                    }
                }
                if best < 0.0 {
                    Reading::none("MSI Afterburner is running but its monitor has no CPU temperature graph enabled (Settings > Monitoring > tick CPU temperature).")
                } else {
                    Reading::of(best, format!("MSI Afterburner ({best_name})"))
                }
            });
            r.unwrap_or_else(|| Reading::none("MSI Afterburner is not running."))
        }

        pub fn hwinfo() -> Reading {
            let r = with_map("Global\\HWiNFO_SENS_SM2", |a| {
                if u32at(a, 0) == 0xDEAD {
                    return Reading::none("HWiNFO shared memory is closed.");
                }
                let (off, size, num) = (u32at(a, 32) as usize, u32at(a, 36) as usize, u32at(a, 40) as usize);
                if num == 0 || num > 5000 || !(300..=1024).contains(&size) {
                    return Reading::none("HWiNFO shared memory has an unknown layout.");
                }
                let (mut best, mut name, mut rank) = (-1.0f64, String::new(), 99);
                for i in 0..num {
                    let o = off + i * size;
                    if o + size > a.len() {
                        break;
                    }
                    if u32at(a, o) != 1 {
                        continue; // temperature readings only
                    }
                    let mut label = s_at(a, o + 140, 128);
                    if label.is_empty() {
                        label = s_at(a, o + 12, 128);
                    }
                    let l = label.to_lowercase();
                    if !l.contains("cpu") || l.contains("gpu") {
                        continue;
                    }
                    let v = f64::from_le_bytes(a[o + 284..o + 292].try_into().unwrap_or([0; 8]));
                    if v.is_nan() || !(5.0..=125.0).contains(&v) {
                        continue;
                    }
                    let r = if l.contains("tctl") || l.contains("tdie") { 0 } else if l.contains("package") { 1 } else if l.contains("die") { 2 } else { 3 };
                    if r < rank || (r == rank && v > best) {
                        rank = r;
                        best = v;
                        name = label;
                    }
                }
                if best < 0.0 { Reading::none("HWiNFO is running but publishes no CPU temperature.") } else { Reading::of(best, format!("HWiNFO ({name})")) }
            });
            r.unwrap_or_else(|| Reading::none("HWiNFO is not running with shared memory support."))
        }

        pub fn cpu_temp() -> Reading {
            let a = afterburner();
            if a.ok() {
                return a;
            }
            let h = hwinfo();
            if h.ok() { h } else { Reading::none(format!("{} {}", a.reason, h.reason)) }
        }

        pub fn find_afterburner() -> Option<String> {
            for pf in ["ProgramFiles(x86)", "ProgramFiles"] {
                if let Ok(b) = std::env::var(pf) {
                    let p = format!(r"{b}\MSI Afterburner\MSIAfterburner.exe");
                    if std::path::Path::new(&p).exists() {
                        return Some(p);
                    }
                }
            }
            None
        }
        pub fn find_hwinfo() -> Option<String> {
            for (pf, sub) in [("ProgramFiles", r"HWiNFO64\HWiNFO64.exe"), ("ProgramFiles(x86)", r"HWiNFO32\HWiNFO32.exe")] {
                if let Ok(b) = std::env::var(pf) {
                    let p = format!(r"{b}\{sub}");
                    if std::path::Path::new(&p).exists() {
                        return Some(p);
                    }
                }
            }
            None
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gpu_instances_take_the_busiest_engine_per_program() {
        let v = vec![
            ("pid_100_luid_0x0_0x1_phys_0_eng_0_engtype_3D".to_string(), 40.0),
            ("pid_100_luid_0x0_0x1_phys_0_eng_1_engtype_3D".to_string(), 20.0),
            ("pid_100_luid_0x0_0x1_phys_0_eng_5_engtype_VideoEncode".to_string(), 30.0),
            ("pid_200_luid_0x0_0x1_phys_0_eng_0_engtype_3D".to_string(), 10.0),
        ];
        let (p, t) = gpu_from_instances(&v);
        assert_eq!(p[&100], 60.0);
        assert_eq!(p[&200], 10.0);
        assert_eq!(t, 70.0);
        assert!(is_game_name("TslGame"));
        assert!(is_game_name("tslgame.exe"));
        assert!(!is_game_name("notepad"));
    }
}
