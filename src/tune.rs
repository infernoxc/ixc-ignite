//! Smart Tune: the Windows settings, levels and hardware advice (port of Feature_Tune.cs TuneKit).
//! Every registry setting saves its original as `bk.<id>.<n>` = `V:<old>` or `ABSENT` before the first write,
//! exactly like 1.x, so originals saved by the old version still reset correctly.

use crate::core::reg::{self, Hive, Val};
use crate::core::{self, Settings};
use crate::hw::{Finding, HardwareInfo};
use regex::Regex;

pub const ULTIMATE: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";
pub const BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

#[derive(Debug, Clone, PartialEq)]
pub enum Want {
    Dword(i32),
    Str(String),
}

#[derive(Debug, Clone)]
pub struct RegEntry {
    pub hive: Hive,
    pub sub: String,
    pub name: String,
    pub want: Want,
}

impl RegEntry {
    pub fn dw(hive: &str, sub: &str, name: &str, v: i32) -> Self {
        RegEntry { hive: Hive::parse(hive), sub: sub.into(), name: name.into(), want: Want::Dword(v) }
    }
    pub fn st(hive: &str, sub: &str, name: &str, v: &str) -> Self {
        RegEntry { hive: Hive::parse(hive), sub: sub.into(), name: name.into(), want: Want::Str(v.into()) }
    }
    pub fn read(&self) -> Option<Val> {
        reg::read(self.hive, &self.sub, &self.name)
    }
    pub fn is_set(&self) -> bool {
        match (self.read(), &self.want) {
            (Some(Val::Dword(d)), Want::Dword(w)) => d as i32 == *w,
            (Some(v), Want::Str(w)) if !matches!(v, Val::Dword(_)) => v.to_text().eq_ignore_ascii_case(w),
            (Some(Val::Dword(d)), Want::Str(w)) => (d as i32).to_string().eq_ignore_ascii_case(w),
            _ => false,
        }
    }
    pub fn write(&self) -> std::io::Result<()> {
        reg::write(self.hive, &self.sub, &self.name, &want_val(&self.want))
    }
    pub fn delete(&self) -> std::io::Result<()> {
        reg::delete(self.hive, &self.sub, &self.name)
    }
    pub fn describe(&self) -> String {
        self.read().map(|v| v.to_text()).unwrap_or_else(|| "not set".into())
    }
    /// The full registry path, for help text.
    pub fn path(&self) -> String {
        format!(r"{}\{}\{}", self.hive.name(), self.sub, self.name)
    }
    pub fn want_text(&self) -> String {
        match &self.want {
            Want::Dword(d) => format!("{d} (DWORD)"),
            Want::Str(s) => format!("\"{s}\" (text)"),
        }
    }
}

fn want_val(w: &Want) -> Val {
    match w {
        Want::Dword(d) => Val::Dword(*d as u32),
        Want::Str(s) => Val::Str(s.clone()),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Registry(Vec<RegEntry>),
    PowerPlan,
}

#[derive(Debug, Clone)]
pub struct Tweak {
    pub id: &'static str,
    pub group: &'static str,
    pub title: &'static str,
    pub why: &'static str,
    pub skip: Option<String>,
    pub risk: &'static str,
    pub restart: bool,
    /// never turned on by "Apply all recommended" or by a profile; the person picks these
    pub optional: bool,
    /// honest size of the effect: Noticeable / Small / Situational ...
    pub benefit: &'static str,
    pub kind: Kind,
}

impl PartialEq for RegEntry {
    fn eq(&self, o: &Self) -> bool {
        self.hive == o.hive && self.sub == o.sub && self.name == o.name && self.want == o.want
    }
}

impl Tweak {
    pub fn entries(&self) -> &[RegEntry] {
        match &self.kind {
            Kind::Registry(e) => e,
            Kind::PowerPlan => &[],
        }
    }
    pub fn is_on(&self) -> bool {
        match &self.kind {
            Kind::Registry(e) => !e.is_empty() && e.iter().all(|x| x.is_set()),
            Kind::PowerPlan => active_plan().1.to_lowercase().contains("ultimate"),
        }
    }
    /// True when this app changed it, so a saved original exists.
    pub fn app_set(&self) -> bool {
        match &self.kind {
            Kind::Registry(e) => (0..e.len()).any(|i| !Settings::get(&format!("bk.{}.{}", self.id, i), "").is_empty()),
            Kind::PowerPlan => !Settings::get("bk.plan", "").is_empty(),
        }
    }
    pub fn current(&self) -> String {
        match &self.kind {
            Kind::Registry(e) => e.iter().map(|x| x.describe()).collect::<Vec<_>>().join(", "),
            Kind::PowerPlan => active_plan().1,
        }
    }
    pub fn on(&self) -> Result<(), String> {
        match &self.kind {
            Kind::Registry(e) => {
                for (i, x) in e.iter().enumerate() {
                    let bk = format!("bk.{}.{}", self.id, i);
                    if Settings::get(&bk, "").is_empty() {
                        let cur = x.read();
                        Settings::set(&bk, &match cur {
                            None => "ABSENT".to_string(),
                            Some(v) => format!("V:{}", v.to_text()),
                        });
                    }
                    x.write().map_err(|err| format!("{}: {}", x.path(), err))?;
                }
                Ok(())
            }
            Kind::PowerPlan => plan_on(),
        }
    }
    /// Puts back the saved original. A setting with no saved original is left alone.
    pub fn off(&self) -> Result<(), String> {
        match &self.kind {
            Kind::Registry(e) => {
                for (i, x) in e.iter().enumerate() {
                    let bk = format!("bk.{}.{}", self.id, i);
                    let old = Settings::get(&bk, "");
                    if old.is_empty() {
                        continue; // no saved original: this app never changed it, so leave it
                    }
                    if old == "ABSENT" {
                        x.delete().map_err(|err| format!("{}: {}", x.path(), err))?;
                    } else {
                        let v = old.get(2..).unwrap_or("");
                        let back = match &x.want {
                            Want::Dword(_) => match v.trim().parse::<i64>() {
                                Ok(n) => Val::Dword(n as i32 as u32),
                                Err(_) => Val::Str(v.to_string()),
                            },
                            Want::Str(_) => Val::Str(v.to_string()),
                        };
                        reg::write(x.hive, &x.sub, &x.name, &back).map_err(|err| format!("{}: {}", x.path(), err))?;
                    }
                    Settings::set(&bk, "");
                }
                Ok(())
            }
            Kind::PowerPlan => {
                let mut back = Settings::get("bk.plan", "");
                if back.is_empty() {
                    back = BALANCED.into();
                }
                let r = core::run("powercfg.exe", &["/setactive", &back], 10000);
                if !r.ok() && !back.eq_ignore_ascii_case(BALANCED) {
                    // the saved plan was deleted since: fall back to Balanced rather than leaving Ultimate on
                    core::run("powercfg.exe", &["/setactive", BALANCED], 10000);
                }
                Settings::set("bk.plan", "");
                Ok(())
            }
        }
    }
}

/// (guid, name) of the active power plan.
pub fn active_plan() -> (String, String) {
    let r = core::run("powercfg.exe", &["/getactivescheme"], 10000);
    let re = Regex::new(r"([0-9a-fA-F\-]{36})\s*\(([^)]*)\)").unwrap();
    match re.captures(&r.out) {
        Some(c) => (c[1].to_string(), c[2].to_string()),
        None => (String::new(), "unknown".into()),
    }
}

/// Finds or creates the Ultimate Performance plan and makes it active. Returns its GUID.
pub fn ensure_ultimate() -> Result<String, String> {
    let l = core::run("powercfg.exe", &["/list"], 10000);
    let re = Regex::new(r"(?i)([0-9a-fA-F\-]{36})\s*\(Ultimate Performance\)").unwrap();
    let mut guid = re.captures(&l.out).map(|c| c[1].to_string());
    if guid.is_none() {
        let d = core::run("powercfg.exe", &["/duplicatescheme", ULTIMATE], 10000);
        guid = Regex::new(r"([0-9a-fA-F\-]{36})").unwrap().captures(&d.out).map(|c| c[1].to_string());
    }
    let g = guid.ok_or_else(|| "Windows did not create the Ultimate Performance plan.".to_string())?;
    let r = core::run("powercfg.exe", &["/setactive", &g], 10000);
    if !r.ok() {
        return Err(format!("Windows did not switch to it: {}", r.text().trim()));
    }
    Ok(g)
}

fn plan_on() -> Result<(), String> {
    let cur = active_plan().0;
    if !cur.is_empty() && Settings::get("bk.plan", "").is_empty() {
        Settings::set("bk.plan", &cur);
    }
    ensure_ultimate().map(|_| ())
}

pub struct Level {
    pub name: &'static str,
    pub detail: &'static str,
    pub ids: &'static [&'static str],
}

pub const LEVELS: &[Level] = &[
    Level { name: "Safe", detail: "Only no-risk settings: Game Mode on, no hidden recorder, no Game Bar pop-ups, no startup delay.", ids: &["gamemode", "dvr", "gamebar", "startdelay"] },
    Level { name: "Balanced", detail: "Safe plus a small foreground boost and no background Store apps.", ids: &["gamemode", "dvr", "gamebar", "startdelay", "prio", "sysresp", "bgapps"] },
    Level { name: "Gaming", detail: "Balanced plus game scheduling priority, no network throttling, no power throttling, Ultimate Performance plan, clean full shutdown and fullscreen optimizations off.", ids: &["gamemode", "dvr", "gamebar", "startdelay", "prio", "sysresp", "bgapps", "gamestask", "netthr", "pthrottle", "faststart", "plan", "fso"] },
    Level { name: "Streaming", detail: "Gaming for a PC that also runs OBS: the same set, so OBS is not slowed down in the background. Nothing is closed.", ids: &["gamemode", "dvr", "gamebar", "startdelay", "prio", "sysresp", "bgapps", "gamestask", "netthr", "pthrottle", "faststart", "plan", "fso"] },
    Level { name: "Competitive", detail: "Everything that measurably helps: all of Gaming plus mouse acceleration off, TCP no-delay for steadier ping, honoured timer requests, fewer animations, higher input-system priority, smaller input buffers, quieter background services, browsers that fully close and no network-card power saving. This is the maximum set this app offers.", ids: &["gamemode", "dvr", "gamebar", "startdelay", "prio", "sysresp", "bgapps", "gamestask", "netthr", "pthrottle", "faststart", "plan", "fso", "mouse", "nagle", "timer", "visualfx", "csrss", "inputqueue", "wer", "pca", "browserbg", "lastaccess", "nicpower", "pagingexec", "svchost"] },
    Level { name: "Heavy games", detail: "For big open-world titles: Gaming plus TCP no-delay and honoured timer requests. Keeps your normal look and mouse settings.", ids: &["gamemode", "dvr", "gamebar", "startdelay", "prio", "sysresp", "bgapps", "gamestask", "netthr", "pthrottle", "faststart", "plan", "fso", "nagle", "timer"] },
    Level { name: "Low-end PC", detail: "For 8 GB of RAM or fewer, or 4 cores or fewer: fewer animations, no background apps and no recorder, so more memory and CPU is left for the game.", ids: &["gamemode", "dvr", "gamebar", "startdelay", "prio", "sysresp", "bgapps", "visualfx"] },
    Level { name: "Laptop", detail: "Keeps battery life: no power-plan or throttling changes.", ids: &["gamemode", "dvr", "gamebar", "startdelay", "prio", "sysresp", "bgapps"] },
];

pub fn is_laptop() -> bool {
    crate::win::has_battery()
}

/// Picks a level from the hardware, and says why.
pub fn recommend_level(hw: &HardwareInfo, laptop: bool) -> (&'static str, String) {
    if laptop {
        return ("Laptop", "This PC has a battery, so power-hungry settings are left alone.".into());
    }
    if hw.ram_total_gb <= 8.5 || (hw.cores > 0 && hw.cores <= 4) {
        return ("Low-end PC", format!("This PC has {:.0} GB of RAM and {} cores, so freeing memory and CPU matters most.", hw.ram_total_gb, hw.cores));
    }
    ("Gaming", format!("A plugged-in desktop with {} cores and {:.0} GB of RAM can take the full gaming set. Pick Competitive if you also want mouse acceleration off.", hw.cores, hw.ram_total_gb))
}

const PROF: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
const CDM: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
pub const AI_GROUP: &str = "AI, ads and privacy";

fn reg_t(id: &'static str, group: &'static str, title: &'static str, why: &'static str, e: Vec<RegEntry>) -> Tweak {
    Tweak { id, group, title, why, skip: None, risk: "Low", restart: false, optional: false, benefit: "", kind: Kind::Registry(e) }
}

/// Network adapters that have an address: TcpAckFrequency / TCPNoDelay targets.
pub fn nagle_entries() -> Vec<RegEntry> {
    let base = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";
    let mut v = vec![];
    for n in reg::subkeys(Hive::Hklm, base) {
        let sub = format!(r"{base}\{n}");
        let mut ip = reg::read_string(Hive::Hklm, &sub, "DhcpIPAddress").unwrap_or_default();
        if ip.is_empty() {
            if let Some(Val::Multi(m)) = reg::read(Hive::Hklm, &sub, "IPAddress") {
                ip = m.first().cloned().unwrap_or_default();
            }
        }
        if ip.is_empty() || ip == "0.0.0.0" {
            continue;
        }
        v.push(RegEntry::dw("HKLM", &sub, "TcpAckFrequency", 1));
        v.push(RegEntry::dw("HKLM", &sub, "TCPNoDelay", 1));
    }
    v
}

/// MSISupported=1 for PCI graphics and network devices that have the MSI key but are not using it yet.
pub fn msi_entries() -> Vec<RegEntry> {
    let mut v = vec![];
    for row in crate::win::wmi("root\\cimv2", "SELECT DeviceID,PNPClass FROM Win32_PnPEntity WHERE (PNPClass='Display' OR PNPClass='Net') AND DeviceID LIKE 'PCI%'") {
        let id = crate::win::s(&row, "DeviceID");
        if id.is_empty() || id.contains('"') {
            continue;
        }
        let sub = format!(r"SYSTEM\CurrentControlSet\Enum\{id}\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties");
        if reg::key_exists(Hive::Hklm, &sub) {
            v.push(RegEntry::dw("HKLM", &sub, "MSISupported", 1));
        }
    }
    v
}

/// Power-saving switches of the active network adapter (only values its driver already has).
pub fn nic_power_entries() -> Vec<RegEntry> {
    let Some(nic) = crate::dns::active_nic() else { return vec![] };
    let class = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}";
    for k in reg::subkeys(Hive::Hklm, class) {
        let sub = format!(r"{class}\{k}");
        if !reg::read_string(Hive::Hklm, &sub, "NetCfgInstanceId").unwrap_or_default().eq_ignore_ascii_case(&nic.id) {
            continue;
        }
        let mut v = vec![];
        for name in ["*EEE", "EEELinkAdvertisement", "EnableGreenEthernet", "GigaLite", "PowerSavingMode", "AdvancedEEE", "EnablePME", "*SelectiveSuspend", "ULPMode"] {
            if let Some(Val::Str(_)) = reg::read(Hive::Hklm, &sub, name) {
                v.push(RegEntry::st("HKLM", &sub, name, "0"));
            }
        }
        // 24 = Windows may not turn this device off to save power
        v.push(RegEntry::dw("HKLM", &sub, "PnPCapabilities", 24));
        return v;
    }
    vec![]
}

/// The evidence-backed set "Best optimize" applies for this PC: changes with a measured or well-documented effect,
/// nothing that trades security, and nothing that needs judging per PC (those stay optional).
pub fn best_set(hw: &HardwareInfo, laptop: bool) -> Vec<&'static str> {
    let mut ids = vec!["gamemode", "dvr", "gamebar", "startdelay", "prio", "gamestask", "faststart", "timer", "wer", "pca", "browserbg", "lastaccess", "nicpower", "mouse", "fso"];
    if !laptop {
        ids.extend(["plan", "pthrottle"]);
    }
    if hw.ram_total_gb >= 15.5 {
        ids.extend(["pagingexec", "svchost"]);
    }
    if hw.ram_total_gb > 0.0 && hw.ram_total_gb <= 8.5 {
        ids.extend(["visualfx", "bgapps"]);
    }
    ids
}

/// Every Smart Tune setting for this PC.
pub fn build(hw: &HardwareInfo, laptop: bool) -> Vec<Tweak> {
    let mut l: Vec<Tweak> = vec![];
    let sr = "Scheduler and responsiveness";
    l.push(reg_t("prio", sr, "Foreground boost for games", "Gives the app you are using longer CPU time slices than background tasks.", vec![RegEntry::dw("HKLM", r"SYSTEM\CurrentControlSet\Control\PriorityControl", "Win32PrioritySeparation", 38)]));
    l.push(reg_t("sysresp", sr, "Reserve less CPU for background media", "Windows holds back 20% of the CPU for background media tasks; this lowers it to 10%.", vec![RegEntry::dw("HKLM", PROF, "SystemResponsiveness", 10)]));
    l.push(reg_t("netthr", sr, "Remove network throttling", "Stops Windows limiting network packets while media plays, which keeps ping steadier.", vec![RegEntry::dw("HKLM", PROF, "NetworkThrottlingIndex", -1)]));
    let games = format!(r"{PROF}\Tasks\Games");
    l.push(reg_t("gamestask", sr, "Games get high scheduling priority", "Tells the multimedia scheduler to give games top GPU and CPU priority.", vec![
        RegEntry::dw("HKLM", &games, "GPU Priority", 8),
        RegEntry::dw("HKLM", &games, "Priority", 6),
        RegEntry::st("HKLM", &games, "Scheduling Category", "High"),
        RegEntry::st("HKLM", &games, "SFIO Priority", "High"),
    ]));
    let mut pt = reg_t("pthrottle", sr, "Turn off power throttling", "Stops Windows slowing apps it thinks are in the background, such as OBS while you game.", vec![RegEntry::dw("HKLM", r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling", "PowerThrottlingOff", 1)]);
    if laptop {
        pt.skip = Some("Skipped on laptops: it would cost battery life.".into());
    }
    l.push(pt);
    l.push(reg_t("startdelay", sr, "No delay for startup apps", "Windows waits about 10 seconds after sign-in before starting your startup apps; this removes the wait.", vec![RegEntry::dw("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "StartupDelayInMSec", 0)]));

    l.push(reg_t("gamemode", "Gaming", "Windows Game Mode on", "Lets Windows focus resources on the running game and pause driver and update installs.", vec![
        RegEntry::dw("HKCU", r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1),
        RegEntry::dw("HKCU", r"Software\Microsoft\GameBar", "AllowAutoGameMode", 1),
    ]));
    l.push(reg_t("dvr", "Gaming", "Turn off Xbox Game Bar background capture", "Stops the hidden recorder that costs frames. OBS is not affected.", vec![
        RegEntry::dw("HKCU", r"System\GameConfigStore", "GameDVR_Enabled", 0),
        RegEntry::dw("HKCU", r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0),
    ]));
    l.push(reg_t("bgapps", "Gaming", "Stop Store apps running in the background", "Frees RAM and CPU used by apps you are not looking at.", vec![RegEntry::dw("HKCU", r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications", "GlobalUserDisabled", 1)]));
    l.push(reg_t("faststart", "Gaming", "Full shutdown instead of Fast Startup", "Fast Startup keeps stale driver state between sessions, a known source of odd crashes. A real shutdown starts clean.", vec![RegEntry::dw("HKLM", r"SYSTEM\CurrentControlSet\Control\Session Manager\Power", "HiberbootEnabled", 0)]));

    l.push(reg_t("mouse", "Input", "Mouse acceleration off", "Makes aim consistent: the same hand movement always moves the cursor the same distance. Applies after you sign out and in.", vec![
        RegEntry::st("HKCU", r"Control Panel\Mouse", "MouseSpeed", "0"),
        RegEntry::st("HKCU", r"Control Panel\Mouse", "MouseThreshold1", "0"),
        RegEntry::st("HKCU", r"Control Panel\Mouse", "MouseThreshold2", "0"),
    ]));
    let mut vfx = reg_t("visualfx", "Low-end PCs", "Fewer animations and no transparency", "Window animations and taskbar effects cost a little GPU and CPU. Useful on weak PCs and integrated graphics. Takes effect after sign-out.", vec![
        RegEntry::st("HKCU", r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "0"),
        RegEntry::dw("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "TaskbarAnimations", 0),
        RegEntry::dw("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency", 0),
    ]);
    vfx.restart = true;
    l.push(vfx);

    let mut plan = Tweak { id: "plan", group: "Power", title: "Ultimate Performance power plan", why: "Keeps the CPU from down-clocking between frames. Best for a desktop that stays plugged in.", skip: None, risk: "Low", restart: false, optional: false, benefit: "", kind: Kind::PowerPlan };
    if laptop {
        plan.skip = Some("Skipped on laptops: it would drain the battery.".into());
    }
    l.push(plan);

    l.push(reg_t("gamebar", "Gaming", "No Game Bar pop-ups", "Stops the Game Bar start-up panel and the controller button from opening the overlay in the middle of a match.", vec![
        RegEntry::dw("HKCU", r"Software\Microsoft\GameBar", "ShowStartupPanel", 0),
        RegEntry::dw("HKCU", r"Software\Microsoft\GameBar", "UseNexusForGameBarEnabled", 0),
    ]));
    l.push(reg_t("fso", "Gaming", "Fullscreen optimizations off (all games)", "Makes games use true fullscreen instead of Windows' windowed trick, which can add a little input delay. Set per game on the App Profiles page too.", vec![
        RegEntry::dw("HKCU", r"System\GameConfigStore", "GameDVR_FSEBehaviorMode", 2),
        RegEntry::dw("HKCU", r"System\GameConfigStore", "GameDVR_HonorUserFSEBehaviorMode", 1),
        RegEntry::dw("HKCU", r"System\GameConfigStore", "GameDVR_DXGIHonorFSEWindowsCompatible", 1),
    ]));
    l.push(reg_t("timer", sr, "Honour game timer requests", "Lets games ask for a finer system timer (0.5 ms) and keep it. Needs Windows 11 build 22621 or newer; harmless on older builds.", vec![RegEntry::dw("HKLM", r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel", "GlobalTimerResolutionRequests", 1)]));
    let nag = nagle_entries();
    let mut nt = reg_t("nagle", "Network", "TCP no-delay on your active network adapter", "Sends small TCP packets immediately instead of waiting to bundle them. Helps TCP traffic such as game lobbies and voice chat. Games that use UDP (most shooters) are not affected, so the gain is small.", nag.clone());
    if nag.is_empty() {
        nt.skip = Some("No active network adapter was found.".into());
    }
    l.push(nt);

    // ---------------- added in 2.0 (IXC Ignite): the groups people ask optimizers for, each one reversible
    let il = "Input and latency";
    let mut cs = reg_t("csrss", il, "Higher priority for the input and window system (CSRSS)", "CSRSS is the Windows process that handles mouse, keyboard and window messages for every app. Giving it high CPU and I/O priority keeps input handling ahead of background work when the CPU is busy. Windows protects the process itself, so this uses the documented per-program priority setting (Image File Execution Options) that Windows reads when CSRSS starts.", vec![
        RegEntry::dw("HKLM", r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\csrss.exe\PerfOptions", "CpuPriorityClass", 4),
        RegEntry::dw("HKLM", r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\csrss.exe\PerfOptions", "IoPriority", 3),
    ]);
    cs.restart = true;
    l.push(cs);
    let mut mq = reg_t("inputqueue", il, "Smaller mouse and keyboard input buffers", "Windows keeps room for 100 queued mouse and keyboard events by default. A smaller buffer (32) means events are handed over sooner. 32 still has room for 8000 Hz mice. Takes effect after a restart.", vec![
        RegEntry::dw("HKLM", r"SYSTEM\CurrentControlSet\Services\mouclass\Parameters", "MouseDataQueueSize", 32),
        RegEntry::dw("HKLM", r"SYSTEM\CurrentControlSet\Services\kbdclass\Parameters", "KeyboardDataQueueSize", 32),
    ]);
    mq.restart = true;
    l.push(mq);

    let bg = "Background activity";
    l.push(reg_t("wer", bg, "Turn off Windows Error Reporting uploads", "Stops Windows collecting and uploading crash reports in the background after a program crashes. The Crash Center still works, because it reads the event log.", vec![RegEntry::dw("HKLM", r"SOFTWARE\Microsoft\Windows\Windows Error Reporting", "Disabled", 1)]));
    l.push(reg_t("pca", bg, "Turn off the Program Compatibility Assistant", "Stops the background service that watches every program you start for old-Windows problems and shows 'this program might not have installed correctly' pop-ups.", vec![RegEntry::dw("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\AppCompat", "DisablePCA", 1)]));
    l.push(reg_t("maintenance", bg, "Turn off Automatic Maintenance", "Windows runs disk checks, defrag/TRIM and update work when it thinks the PC is idle, which can start in the middle of a game while you stand still. If you turn this off, run the SSD TRIM item on the Clean page now and then (or schedule the routine clean).", vec![RegEntry::dw("HKLM", r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Schedule\Maintenance", "MaintenanceDisabled", 1)]));
    l.push(reg_t("browserbg", bg, "Browsers close completely when you close them", "Brave, Chrome and Edge keep running in the background after you close the last window (and Edge pre-loads itself at sign-in). This uses the browsers' official policies so they fully exit and free their RAM before you play. Your browser may say 'managed by your organization' because of this policy; that only means a policy is set.", vec![
        RegEntry::dw("HKLM", r"SOFTWARE\Policies\BraveSoftware\Brave", "BackgroundModeEnabled", 0),
        RegEntry::dw("HKLM", r"SOFTWARE\Policies\Google\Chrome", "BackgroundModeEnabled", 0),
        RegEntry::dw("HKLM", r"SOFTWARE\Policies\Microsoft\Edge", "BackgroundModeEnabled", 0),
        RegEntry::dw("HKLM", r"SOFTWARE\Policies\Microsoft\Edge", "StartupBoostEnabled", 0),
    ]));

    let ms = "Memory and storage";
    let mut pe = reg_t("pagingexec", ms, "Keep Windows' own code in RAM", "Tells Windows not to move its kernel and drivers out to the page file. With 16 GB or more there is room for it, and it removes rare hitches when Windows has to read its own code back from disk. Takes effect after a restart.", vec![RegEntry::dw("HKLM", r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management", "DisablePagingExecutive", 1)]);
    pe.restart = true;
    if hw.ram_total_gb > 0.0 && hw.ram_total_gb < 15.5 {
        pe.skip = Some("Skipped: this PC has less than 16 GB of RAM, so keeping it free for games matters more.".into());
    }
    l.push(pe);
    let mut svch = reg_t("svchost", ms, "Fewer service host processes", "Since Windows 10 1703 every service runs in its own svchost process when the PC has more than 3.5 GB of RAM. Setting the split threshold to the amount of RAM in this PC groups them again, which means dozens fewer processes and a little less RAM and CPU overhead. Takes effect after a restart.", vec![RegEntry::dw("HKLM", r"SYSTEM\CurrentControlSet\Control", "SvcHostSplitThresholdInKB", ((hw.ram_total_gb.max(4.0) * 1024.0 * 1024.0) as i64).min(i32::MAX as i64) as i32)]);
    svch.restart = true;
    if hw.ram_total_gb <= 0.0 {
        svch.skip = Some("Skipped: the amount of RAM could not be read.".into());
    }
    l.push(svch);
    l.push(reg_t("lastaccess", ms, "Stop writing 'last opened' times to files", "Every time a file is read, NTFS also writes the time it was opened. Games read thousands of files; this skips that extra write (Windows' own 'system managed, off' setting).", vec![RegEntry::dw("HKLM", r"SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisableLastAccessUpdate", 0x8000_0001u32 as i32)]));
    l.push(reg_t("8dot3", ms, "No old 8.3 short file names on new files", "NTFS still creates a second DOS-style name (PROGRA~1) for every new file. Nothing modern needs it; turning it off makes creating files, such as shader caches and game updates, a little faster. Existing short names are kept.", vec![RegEntry::dw("HKLM", r"SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisable8dot3NameCreation", 1)]));

    let gr = "Graphics";
    let mut hags = reg_t("hags", gr, "Hardware-accelerated GPU scheduling on", "Lets the graphics card manage its own work queue instead of the CPU. On recent cards it can lower latency a little and is needed for frame generation; on some driver versions it causes stutter. Test your games after turning it on. Takes effect after a restart.", vec![RegEntry::dw("HKLM", r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", 2)]);
    hags.restart = true;
    l.push(hags);
    let msi = msi_entries();
    let mut mt = reg_t("msi", gr, "Message-signalled interrupts for the graphics card and network adapter", "Devices can signal the CPU with old shared interrupt lines or with MSI messages. MSI has less overhead and no sharing, which lowers DPC latency. Most modern cards already use MSI; this switches on any that support it but are not using it. Takes effect after a restart.", msi.clone());
    mt.restart = true;
    if msi.is_empty() {
        mt.skip = Some("No graphics or network device that supports MSI was found.".into());
    }
    l.push(mt);

    let nicp = nic_power_entries();
    let mut np = reg_t("nicpower", "Network", "Turn off network adapter power saving", "Energy Efficient Ethernet and Green Ethernet let the network card nap between packets; waking it up adds small latency spikes. This also stops Windows switching the adapter off to save power. The adapter restarts its connection for a second when you apply it.", nicp.clone());
    if nicp.is_empty() {
        np.skip = Some("No active network adapter with power-saving settings was found.".into());
    }
    l.push(np);

    let ai = AI_GROUP;
    l.push(reg_t("copilot", ai, "Turn off Windows Copilot", "Hides the Copilot button and stops it opening. Remove the app itself on the Debloat page.", vec![RegEntry::dw("HKCU", r"Software\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", 1)]));
    l.push(reg_t("recall", ai, "Turn off Recall and AI data analysis", "Stops Windows taking snapshots of your screen for AI search. Only exists on newer Windows 11 builds; harmless elsewhere.", vec![RegEntry::dw("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis", 1)]));
    l.push(reg_t("bingsearch", ai, "No web results in Start search", "Start search stops sending what you type to Bing. It only searches your PC and apps.", vec![RegEntry::dw("HKCU", r"Software\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions", 1)]));
    l.push(reg_t("adid", ai, "Turn off the advertising ID", "Stops apps using one ID to track you for ads.", vec![RegEntry::dw("HKCU", r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0)]));
    l.push(reg_t("suggest", ai, "No app suggestions, tips or ads in Windows", "Stops Start menu suggestions, lock-screen tips, silently installed sponsored apps and the welcome pop-ups.", vec![
        RegEntry::dw("HKCU", CDM, "SystemPaneSuggestionsEnabled", 0),
        RegEntry::dw("HKCU", CDM, "SilentInstalledAppsEnabled", 0),
        RegEntry::dw("HKCU", CDM, "SoftLandingEnabled", 0),
        RegEntry::dw("HKCU", CDM, "SubscribedContent-338388Enabled", 0),
        RegEntry::dw("HKCU", CDM, "SubscribedContent-338389Enabled", 0),
        RegEntry::dw("HKCU", CDM, "SubscribedContent-310093Enabled", 0),
        RegEntry::dw("HKCU", CDM, "SubscribedContent-353698Enabled", 0),
    ]));
    l.push(reg_t("consumer", ai, "Stop Windows installing sponsored apps", "Blocks the consumer experience that adds Candy Crush and similar apps after updates and for new accounts.", vec![RegEntry::dw("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\CloudContent", "DisableWindowsConsumerFeatures", 1)]));
    l.push(reg_t("widgets", ai, "Turn off Widgets and the news feed", "Removes the Widgets board that runs web content in the background.", vec![RegEntry::dw("HKLM", r"SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests", 0)]));
    l.push(reg_t("activity", ai, "Turn off activity history upload", "Stops Windows recording the apps and files you open and syncing that history to Microsoft.", vec![
        RegEntry::dw("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\System", "PublishUserActivities", 0),
        RegEntry::dw("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\System", "UploadUserActivities", 0),
    ]));
    l.push(reg_t("telemetry", ai, "Lowest diagnostic data (telemetry)", "Sets Windows to send only the minimum required diagnostic data. On Pro, Education and Enterprise this is 'Security' (off); on Home Windows treats it as 'Required'.", vec![RegEntry::dw("HKLM", r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry", 0)]));
    l.push(reg_t("tailored", ai, "No tailored experiences from diagnostic data", "Stops Windows using your diagnostic data to pick tips and ads for you.", vec![RegEntry::dw("HKCU", r"Software\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", 0)]));

    for t in l.iter_mut() {
        if matches!(t.id, "faststart" | "plan" | "pthrottle" | "netthr" | "msi" | "hags" | "maintenance" | "csrss") {
            t.risk = "Medium";
        }
        if matches!(t.id, "mouse" | "faststart" | "visualfx") {
            t.restart = true;
        }
        if t.group == AI_GROUP {
            t.optional = true;
        }
        // left out of "Apply all recommended": little gain, or can upset notifications, alt-tab, audio or the look of Windows
        if matches!(t.id, "netthr" | "nagle" | "timer" | "fso" | "bgapps" | "csrss" | "inputqueue" | "maintenance" | "hags" | "msi" | "8dot3" | "svchost" | "pagingexec") {
            t.optional = true;
        }
        if t.id == "visualfx" && hw.ram_total_gb > 8.5 && hw.cores > 4 {
            t.optional = true;
        }
        if t.id == "mouse" && laptop {
            t.optional = true;
        }
        t.benefit = match t.id {
            "dvr" | "pthrottle" | "plan" | "visualfx" | "bgapps" | "browserbg" | "nicpower" => "Noticeable",
            "csrss" | "inputqueue" | "msi" | "hags" | "maintenance" => "Situational",
            "mouse" => "Aim consistency",
            "faststart" => "Stability",
            "nagle" | "fso" | "timer" => "Situational",
            "startdelay" => "Boot only",
            _ if t.group != AI_GROUP => "Small",
            _ => "",
        };
        if matches!(t.id, "nagle" | "timer" | "fso") {
            t.risk = "Low";
        }
    }
    l
}

/// Hardware-specific advice that cannot be applied from Windows.
pub fn advice(hw: &HardwareInfo) -> Vec<Finding> {
    let mut l = vec![];
    let cpu = hw.cpu_name.to_lowercase();
    if cpu.contains("x3d") {
        l.push(Finding::new(1, "X3D processor", "Your CPU's big cache works best when Windows decides where games run. Keep Game Mode on and do not pin games to specific cores with affinity tools. Install the latest AMD chipset driver."));
    } else if cpu.contains("ryzen") {
        l.push(Finding::new(1, "AMD Ryzen", "Keep the AMD chipset driver current and use a High or Ultimate performance plan. In the BIOS, make sure DOCP / EXPO is on."));
    }
    if Regex::new(r"(?i)i[3579]-1[2-9]\d{3}|Core\(TM\) Ultra").unwrap().is_match(&hw.cpu_name) {
        l.push(Finding::new(1, "Intel hybrid processor", "Games land on the fast cores when Windows Game Mode is on and the power plan is High performance. Do not disable E-cores unless a specific game needs it."));
    }
    if let Some(g) = hw.main_gpu() {
        if !hw.hags && g.vram_mb >= 6000 && !g.name.to_lowercase().contains("intel") {
            l.push(Finding::new(1, "Hardware-accelerated GPU scheduling is off", "On a recent graphics card this can lower latency. Try it in Settings > System > Display > Graphics, then check your games feel the same or better. Leave it off if you see stutter."));
        }
        if g.name.to_lowercase().contains("radeon") && hw.cores > 0 {
            l.push(Finding::new(1, "Smart Access Memory", "If your motherboard and card support it, turn on Resizable BAR / Above 4G decoding in the BIOS. It is free performance on Radeon cards."));
        }
    }
    if hw.disks.iter().any(|d| d.kind == "HDD") && hw.disks.iter().any(|d| d.kind.contains("SSD")) {
        l.push(Finding::new(1, "Install games on the SSD", "You have a hard disk and an SSD. Keep games and Windows on the SSD."));
    }
    if reg::read_i64(Hive::Hklm, r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity", "Enabled") == Some(1) {
        l.push(Finding::new(2, "Memory integrity (core isolation) is on", "It protects against driver-level attacks but costs a few percent in some CPU-heavy games. Turning it off is a security trade-off, so it stays your decision: Windows Security > Device security > Core isolation."));
    } else {
        l.push(Finding::new(0, "Memory integrity is off", "That is the faster setting for games."));
    }
    for f in hw.findings.iter().filter(|x| x.level >= 2) {
        l.push(f.clone());
    }
    l
}

/// Reverts one setting. True only when something was really put back.
pub fn revert_one(t: &Tweak, tag: &str) -> Result<bool, String> {
    if !t.app_set() {
        core::log_info(format!("Tweak {} left as is: not set by this app, no original saved", t.id));
        return Ok(false);
    }
    let before = t.current();
    t.off()?;
    let after = t.current();
    core::record(format!(
        "Reverted {}  [{} -> {}]{}{}",
        t.title,
        before,
        after,
        if tag.is_empty() { String::new() } else { format!("  ({tag})") },
        if t.restart { "  (needs sign-out or restart)" } else { "" }
    ));
    Ok(true)
}

/// Turns one setting on and records it. Returns true when Windows really holds the new value afterwards.
pub fn apply_one(t: &Tweak, tag: &str) -> Result<bool, String> {
    let before = t.current();
    t.on()?;
    let stuck = t.is_on();
    if stuck {
        core::record(format!(
            "Applied {}  [{} -> {}]{}{}",
            t.title,
            before,
            t.current(),
            if tag.is_empty() { String::new() } else { format!("  ({tag})") },
            if t.restart { "  (needs sign-out or restart)" } else { "" }
        ));
    } else {
        core::record(format!("DID NOT STICK {}  (Windows or a policy changed it back)", t.title));
    }
    Ok(stuck)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn levels_only_name_real_settings_and_grow_in_order() {
        let ids: Vec<&str> = build(&HardwareInfo { ram_total_gb: 32.0, cores: 8, ..Default::default() }, false).iter().map(|t| t.id).collect();
        for l in LEVELS {
            for i in l.ids {
                assert!(ids.contains(i), "{} names unknown setting {}", l.name, i);
            }
        }
        let g = LEVELS.iter().find(|l| l.name == "Gaming").unwrap();
        let c = LEVELS.iter().find(|l| l.name == "Competitive").unwrap();
        assert!(g.ids.iter().all(|i| c.ids.contains(i)));
    }
    #[test]
    fn laptops_skip_power_settings_and_weak_pcs_get_low_end() {
        let hw = HardwareInfo { ram_total_gb: 8.0, cores: 4, ..Default::default() };
        let t = build(&hw, true);
        assert!(t.iter().find(|x| x.id == "plan").unwrap().skip.is_some());
        assert!(t.iter().find(|x| x.id == "pthrottle").unwrap().skip.is_some());
        assert_eq!(recommend_level(&hw, false).0, "Low-end PC");
        assert_eq!(recommend_level(&hw, true).0, "Laptop");
        // on a strong desktop the animation setting is an optional extra
        let big = build(&HardwareInfo { ram_total_gb: 32.0, cores: 8, ..Default::default() }, false);
        assert!(big.iter().find(|x| x.id == "visualfx").unwrap().optional);
        assert_eq!(big.iter().find(|x| x.id == "dvr").unwrap().benefit, "Noticeable");
    }
    #[test]
    fn best_set_names_real_settings() {
        let hw = HardwareInfo { ram_total_gb: 32.0, cores: 8, ..Default::default() };
        let ids: Vec<&str> = build(&hw, false).iter().map(|t| t.id).collect();
        for i in best_set(&hw, false) {
            assert!(ids.contains(&i), "best set names unknown setting {i}");
        }
        assert!(!best_set(&hw, true).contains(&"plan"));
        let mut seen = std::collections::HashSet::new();
        assert!(ids.iter().all(|i| seen.insert(*i)), "duplicate ids");
    }
    #[test]
    fn network_throttling_writes_ffffffff() {
        let t = build(&HardwareInfo::default(), false);
        let e = &t.iter().find(|x| x.id == "netthr").unwrap().entries()[0];
        assert_eq!(want_val(&e.want), Val::Dword(0xFFFF_FFFF));
    }
}
