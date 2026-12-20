//! Debloat: remove Store apps you never use, and switch off services you do not need (port of Feature_Debloat.cs).
//! Service backups use the 1.x key `svcbk.<name>` = `<Start>|<DelayedAutostart>`; removed apps go to debloat-removed.tsv.

use crate::core::{Settings, log_err, log_info, powershell, reg};

#[derive(Debug, Clone)]
pub struct B {
    pub pattern: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub risk: &'static str,
    pub recommended: bool,
    pub why: &'static str,
}

pub const CATALOG: &[B] = &[
    B { pattern: "Microsoft.BingNews", title: "News", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Headlines app. Nothing else depends on it." },
    B { pattern: "Microsoft.BingWeather", title: "Weather", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Weather app. The taskbar weather is separate." },
    B { pattern: "Microsoft.BingFinance", title: "Money", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Finance news app." },
    B { pattern: "Microsoft.BingSports", title: "Sports", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Sports news app." },
    B { pattern: "Microsoft.BingSearch", title: "Bing search app", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Web search shortcut." },
    B { pattern: "Microsoft.MicrosoftSolitaireCollection", title: "Solitaire and casual games", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Ad-supported card games." },
    B { pattern: "Microsoft.MicrosoftOfficeHub", title: "Microsoft 365 (Office) hub", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "An ad for Microsoft 365. Installed Office apps are not affected." },
    B { pattern: "Microsoft.WindowsFeedbackHub", title: "Feedback Hub", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Sends feedback to Microsoft." },
    B { pattern: "Microsoft.GetHelp", title: "Get Help", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Support chat shortcut." },
    B { pattern: "Microsoft.Getstarted", title: "Tips", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Pop-up tips." },
    B { pattern: "Microsoft.People", title: "People", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Contacts app." },
    B { pattern: "Microsoft.WindowsMaps", title: "Maps", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Offline maps app." },
    B { pattern: "Microsoft.ZuneVideo", title: "Movies and TV", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Video store app. VLC and other players are not affected." },
    B { pattern: "Microsoft.ZuneMusic", title: "Media Player", category: "Microsoft consumer apps", risk: "Medium", recommended: false, why: "The built-in music and video player. Keep it if you use it." },
    B { pattern: "Microsoft.Todos", title: "Microsoft To Do", category: "Microsoft consumer apps", risk: "Low", recommended: false, why: "Task list app." },
    B { pattern: "Microsoft.MicrosoftStickyNotes", title: "Sticky Notes", category: "Microsoft consumer apps", risk: "Low", recommended: false, why: "Desktop notes." },
    B { pattern: "Microsoft.PowerAutomateDesktop", title: "Power Automate", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Automation tool most people never open." },
    B { pattern: "Microsoft.Windows.DevHome", title: "Dev Home", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Developer dashboard." },
    B { pattern: "Microsoft.OutlookForWindows", title: "New Outlook", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Mail app. Remove it if you use a browser or another mail program." },
    B { pattern: "Microsoft.windowscommunicationsapps", title: "Mail and Calendar (old)", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Retired mail app." },
    B { pattern: "MicrosoftCorporationII.MicrosoftFamily", title: "Microsoft Family", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Parental controls front end." },
    B { pattern: "Clipchamp.Clipchamp", title: "Clipchamp video editor", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Online-first video editor." },
    B { pattern: "Microsoft.549981C3F5F10", title: "Cortana", category: "Microsoft consumer apps", risk: "Low", recommended: true, why: "Retired assistant." },
    B { pattern: "Microsoft.Copilot", title: "Copilot app", category: "AI and Copilot", risk: "Low", recommended: true, why: "The Copilot assistant app." },
    B { pattern: "Microsoft.Windows.Ai.Copilot.Provider", title: "Copilot provider", category: "AI and Copilot", risk: "Low", recommended: true, why: "Background part of Copilot." },
    B { pattern: "MicrosoftWindows.Client.WebExperience", title: "Widgets (Windows Web Experience Pack)", category: "AI and Copilot", risk: "Medium", recommended: false, why: "Powers the Widgets board and news feed. Removing it turns the Widgets button off." },
    B { pattern: "Microsoft.XboxApp", title: "Xbox Console Companion", category: "Xbox and gaming apps", risk: "Medium", recommended: false, why: "Old Xbox app." },
    B { pattern: "Microsoft.GamingApp", title: "Xbox app", category: "Xbox and gaming apps", risk: "Medium", recommended: false, why: "Needed for Game Pass and Microsoft Store games. Keep it if you use either." },
    B { pattern: "Microsoft.XboxGamingOverlay", title: "Xbox Game Bar", category: "Xbox and gaming apps", risk: "Medium", recommended: false, why: "Win+G overlay and capture. OBS does not need it." },
    B { pattern: "Microsoft.XboxGameOverlay", title: "Xbox Game overlay", category: "Xbox and gaming apps", risk: "Medium", recommended: false, why: "Part of Game Bar." },
    B { pattern: "Microsoft.XboxSpeechToTextOverlay", title: "Xbox speech overlay", category: "Xbox and gaming apps", risk: "Medium", recommended: false, why: "Part of Game Bar." },
    B { pattern: "Microsoft.Xbox.TCUI", title: "Xbox sign-in UI", category: "Xbox and gaming apps", risk: "Medium", recommended: false, why: "Needed by some Store games to sign in." },
    B { pattern: "Microsoft.MixedReality.Portal", title: "Mixed Reality Portal", category: "3D and mixed reality", risk: "Low", recommended: true, why: "VR headset setup. Not for SteamVR." },
    B { pattern: "Microsoft.Microsoft3DViewer", title: "3D Viewer", category: "3D and mixed reality", risk: "Low", recommended: true, why: "3D model viewer." },
    B { pattern: "Microsoft.Print3D", title: "Print 3D", category: "3D and mixed reality", risk: "Low", recommended: true, why: "3D printing app." },
    B { pattern: "Microsoft.3DBuilder", title: "3D Builder", category: "3D and mixed reality", risk: "Low", recommended: true, why: "3D modelling app." },
    B { pattern: "Microsoft.YourPhone", title: "Phone Link", category: "Communication and phone", risk: "Medium", recommended: false, why: "Links an Android phone or iPhone. Keep it if you use it." },
    B { pattern: "Microsoft.SkypeApp", title: "Skype", category: "Communication and phone", risk: "Low", recommended: true, why: "Retired chat app." },
    B { pattern: "MicrosoftTeams", title: "Microsoft Teams (personal)", category: "Communication and phone", risk: "Low", recommended: true, why: "Consumer Teams chat." },
    B { pattern: "MSTeams", title: "Microsoft Teams (personal, new)", category: "Communication and phone", risk: "Low", recommended: true, why: "Consumer Teams chat." },
    B { pattern: "king.com.*", title: "Candy Crush and King games", category: "Sponsored and trial apps", risk: "Low", recommended: true, why: "Pre-installed sponsored games." },
    B { pattern: "*Disney*", title: "Disney+", category: "Sponsored and trial apps", risk: "Low", recommended: true, why: "Streaming app placed by the PC maker." },
    B { pattern: "*TikTok*", title: "TikTok", category: "Sponsored and trial apps", risk: "Low", recommended: true, why: "Sponsored app." },
    B { pattern: "*Instagram*", title: "Instagram", category: "Sponsored and trial apps", risk: "Low", recommended: true, why: "Sponsored app." },
    B { pattern: "*Facebook*", title: "Facebook", category: "Sponsored and trial apps", risk: "Low", recommended: true, why: "Sponsored app." },
    B { pattern: "*Netflix*", title: "Netflix", category: "Sponsored and trial apps", risk: "Low", recommended: true, why: "Streaming app. You can still watch in the browser." },
    B { pattern: "*PrimeVideo*", title: "Prime Video", category: "Sponsored and trial apps", risk: "Low", recommended: true, why: "Streaming app." },
    B { pattern: "*LinkedIn*", title: "LinkedIn", category: "Sponsored and trial apps", risk: "Low", recommended: true, why: "Sponsored app." },
    B { pattern: "*Twitter*", title: "Twitter / X", category: "Sponsored and trial apps", risk: "Low", recommended: true, why: "Sponsored app." },
    B { pattern: "*Hulu*", title: "Hulu", category: "Sponsored and trial apps", risk: "Low", recommended: true, why: "Streaming app." },
    B { pattern: "*AmazonAlexa*", title: "Amazon Alexa", category: "Sponsored and trial apps", risk: "Low", recommended: true, why: "Voice assistant app." },
    B { pattern: "*SpotifyMusic*", title: "Spotify (Store version)", category: "Sponsored and trial apps", risk: "Low", recommended: false, why: "Remove only if you use the Spotify desktop installer or the web player." },
];

const NEVER_REMOVE: &[&str] = &[
    "Microsoft.WindowsStore", "Microsoft.StorePurchaseApp", "Microsoft.DesktopAppInstaller", "Microsoft.SecHealthUI", "Microsoft.Windows.SecHealthUI",
            "Microsoft.WindowsTerminal", "Microsoft.WindowsCalculator", "Microsoft.WindowsNotepad", "Microsoft.Paint", "Microsoft.MSPaint", "Microsoft.Windows.Photos", "Microsoft.WindowsCamera",
            "Microsoft.XboxIdentityProvider", "Microsoft.WebMediaExtensions", "Microsoft.HEIFImageExtension", "Microsoft.VP9VideoExtensions", "Microsoft.WebpImageExtension",
            "MicrosoftWindows.Client.CBS", "Microsoft.AAD.BrokerPlugin", "Microsoft.Windows.ShellExperienceHost", "Microsoft.Windows.StartMenuExperienceHost", "Microsoft.UI.Xaml",
            "NVIDIACorp.NVIDIAControlPanel", "AdvancedMicroDevicesInc-2.AMDRadeonSoftware", "RealtekSemiconductorCorp.RealtekAudioControl", "Microsoft.MicrosoftEdge", "MicrosoftCorporationII.QuickAssist"
];

#[derive(Debug, Clone, Default)]
pub struct BloatApp {
    pub title: String,
    pub category: String,
    pub risk: String,
    pub recommended: bool,
    pub why: String,
    pub full_name: String,
    pub family: String,
    pub name: String,
    pub selected: bool,
}

pub const OTHER: &str = "Other Store apps (your choice)";

pub fn is_protected(name: &str) -> bool {
    if NEVER_REMOVE.iter().any(|n| n.eq_ignore_ascii_case(name)) {
        return true;
    }
    let l = name.to_lowercase();
    ["vclibs", "net.native", "framework", "webview", "runtime", "nvidia", "radeon", "realtek", "advancedmicro", ".amd", "intelcorp", "security", "riotgames", "valve", ".steam", "battleye", "videoextension", "imageextension", "mediaextension", "applicationcompatibilityenhancements", "windowsappruntime"].iter().any(|k| l.contains(k))
        || l.starts_with("amd")
        || l.starts_with("intel")
        || l.starts_with("steam")
}

pub fn pattern_match(pattern: &str, name: &str) -> bool {
    let n = name.to_lowercase();
    let p = pattern.to_lowercase();
    if p.len() > 2 && p.starts_with('*') && p.ends_with('*') {
        return n.contains(p.trim_matches('*'));
    }
    if let Some(pre) = p.strip_suffix('*') {
        return n.starts_with(pre);
    }
    p == n
}

#[derive(Debug, Clone)]
pub struct Pkg {
    pub name: String,
    pub full: String,
    pub family: String,
    pub non_removable: bool,
    pub framework: bool,
}

pub fn parse_pkgs(out: &str) -> Vec<Pkg> {
    out.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.trim().split('|').collect();
            if f.len() < 5 {
                return None;
            }
            Some(Pkg { name: f[0].into(), full: f[1].into(), family: f[2].into(), non_removable: f[3] == "True", framework: f[4] == "True" })
        })
        .collect()
}

pub fn installed() -> Result<Vec<Pkg>, String> {
    let r = powershell("[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-AppxPackage | ForEach-Object { $_.Name + '|' + $_.PackageFullName + '|' + $_.PackageFamilyName + '|' + $_.NonRemovable + '|' + $_.IsFramework }", 90000);
    if r.timed_out {
        return Err("Windows took too long to list the Store apps.".into());
    }
    let l = parse_pkgs(&r.out);
    if l.is_empty() {
        return Err(format!("No Store apps were listed. {}", r.err.trim()));
    }
    Ok(l)
}

pub fn build_list(pk: &[Pkg]) -> Vec<BloatApp> {
    let mut res = vec![];
    let mut used = std::collections::HashSet::new();
    for c in CATALOG {
        for p in pk {
            if p.framework || p.non_removable || is_protected(&p.name) || used.contains(&p.full.to_lowercase()) || !pattern_match(c.pattern, &p.name) {
                continue;
            }
            used.insert(p.full.to_lowercase());
            res.push(BloatApp { title: c.title.into(), category: c.category.into(), risk: c.risk.into(), recommended: c.recommended, why: c.why.into(), full_name: p.full.clone(), family: p.family.clone(), name: p.name.clone(), selected: c.recommended });
        }
    }
    let mut rest: Vec<&Pkg> = pk.iter().collect();
    rest.sort_by_key(|p| p.name.to_lowercase());
    for p in rest {
        if p.framework || p.non_removable || is_protected(&p.name) || used.contains(&p.full.to_lowercase()) {
            continue;
        }
        let l = p.name.to_lowercase();
        if l.starts_with("microsoft.windows.") || l.starts_with("windows.") || l.starts_with("microsoftwindows.") || l.starts_with("microsoft.ui") {
            continue;
        }
        res.push(BloatApp { title: p.name.clone(), category: OTHER.into(), risk: "Medium".into(), recommended: false, why: "Not in the recommended list. Remove it only if you know what it is.".into(), full_name: p.full.clone(), family: p.family.clone(), name: p.name.clone(), selected: false });
    }
    res
}

pub fn scan() -> Result<Vec<BloatApp>, String> {
    installed().map(|p| build_list(&p))
}

fn removed_file() -> std::path::PathBuf {
    crate::core::data_dir().join("debloat-removed.tsv")
}

pub fn safe_package_name(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "._-~".contains(c))
}

/// Removes one Store app for the current user. Err holds Windows' message.
pub fn remove(a: &BloatApp) -> Result<(), String> {
    if is_protected(&a.name) {
        return Err("Protected app, not removed.".into());
    }
    if !safe_package_name(&a.full_name) {
        return Err("Unexpected package name.".into());
    }
    let r = powershell(&format!("Remove-AppxPackage -Package '{}' -ErrorAction Stop", a.full_name), 120000);
    if r.code != 0 {
        let m = format!("{} {}", r.err.trim(), r.out.trim());
        return Err(m.trim().lines().next().unwrap_or("Windows refused.").to_string());
    }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(removed_file()) {
        let _ = write!(f, "{}\t{}\t{}\r\n", a.family, a.title, chrono::Local::now().format("%Y-%m-%d %H:%M"));
    }
    log_info(format!("Removed Store app {}", a.name));
    Ok(())
}

/// (family, title, when), newest first.
pub fn removed() -> Vec<(String, String, String)> {
    let mut l: Vec<(String, String, String)> = std::fs::read_to_string(removed_file())
        .unwrap_or_default()
        .lines()
        .filter_map(|s| {
            let f: Vec<&str> = s.trim_start_matches('\u{feff}').split('\t').collect();
            if f.len() >= 3 { Some((f[0].into(), f[1].into(), f[2].into())) } else { None }
        })
        .collect();
    l.reverse();
    l
}

pub fn reinstall(family: &str) {
    crate::core::open(&format!("ms-windows-store://pdp/?PFN={family}"));
}

// ------------------------------------------------------------------ services

#[derive(Debug, Clone)]
pub struct S {
    pub category: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub risk: &'static str,
    pub why: &'static str,
}

pub const SERVICES: &[S] = &[
    S { category: "Telemetry and diagnostics", name: "DiagTrack", title: "Connected User Experiences and Telemetry", risk: "Low", why: "Collects usage data and sends it to Microsoft." },
    S { category: "Telemetry and diagnostics", name: "dmwappushservice", title: "WAP push message routing", risk: "Low", why: "Used by telemetry and mobile-style push messages." },
    S { category: "Telemetry and diagnostics", name: "WerSvc", title: "Windows Error Reporting", risk: "Low", why: "Uploads crash reports. Crash Center reads the event log, not this service." },
    S { category: "Telemetry and diagnostics", name: "PcaSvc", title: "Program Compatibility Assistant", risk: "Low", why: "Pops up compatibility prompts for old programs." },
    S { category: "Telemetry and diagnostics", name: "diagnosticshub.standardcollector.service", title: "Diagnostics Hub collector", risk: "Low", why: "Developer diagnostics. Not used while gaming." },
    S { category: "Xbox and Game Pass (only if you do not use them)", name: "XblAuthManager", title: "Xbox Live Auth Manager", risk: "Medium", why: "Sign-in for Xbox services. Games from the Store and Game Pass need it." },
    S { category: "Xbox and Game Pass (only if you do not use them)", name: "XblGameSave", title: "Xbox Live Game Save", risk: "Medium", why: "Cloud saves for Xbox and Store games." },
    S { category: "Xbox and Game Pass (only if you do not use them)", name: "XboxNetApiSvc", title: "Xbox Live Networking", risk: "Medium", why: "Xbox party chat and multiplayer for Store games." },
    S { category: "Xbox and Game Pass (only if you do not use them)", name: "XboxGipSvc", title: "Xbox Accessory Management", risk: "Medium", why: "Xbox controller extras. Controllers still work as plain gamepads." },
    S { category: "Printing and fax", name: "Spooler", title: "Print Spooler", risk: "Medium", why: "Needed to print. Safe to disable on a PC with no printer. Also closes a long-running source of security bugs." },
    S { category: "Printing and fax", name: "PrintNotify", title: "Printer Extensions and Notifications", risk: "Low", why: "Pop-ups from printers." },
    S { category: "Printing and fax", name: "Fax", title: "Fax", risk: "Low", why: "Fax support. Almost nobody uses it." },
    S { category: "Remote access", name: "RemoteRegistry", title: "Remote Registry", risk: "Low", why: "Lets other PCs edit your registry. Off is the safe state." },
    S { category: "Remote access", name: "TermService", title: "Remote Desktop Services", risk: "Medium", why: "Lets you or others connect to this PC remotely. Keep it if you use Remote Desktop." },
    S { category: "Remote access", name: "SessionEnv", title: "Remote Desktop Configuration", risk: "Medium", why: "Goes with Remote Desktop." },
    S { category: "Remote access", name: "UmRdpService", title: "Remote Desktop port redirector", risk: "Medium", why: "Goes with Remote Desktop." },
    S { category: "Remote access", name: "WinRM", title: "Windows Remote Management", risk: "Low", why: "Remote administration. Not needed at home." },
    S { category: "Remote access", name: "RemoteAccess", title: "Routing and Remote Access", risk: "Low", why: "Turns the PC into a router or VPN server." },
    S { category: "Network discovery and sharing", name: "lltdsvc", title: "Link-Layer Topology Discovery Mapper", risk: "Low", why: "Draws the network map. Not needed." },
    S { category: "Network discovery and sharing", name: "FDResPub", title: "Function Discovery Resource Publication", risk: "Low", why: "Shows this PC to others on the network." },
    S { category: "Network discovery and sharing", name: "SSDPSRV", title: "SSDP Discovery", risk: "Medium", why: "Finds UPnP devices. Some routers use UPnP for game port forwarding." },
    S { category: "Network discovery and sharing", name: "upnphost", title: "UPnP Device Host", risk: "Medium", why: "Hosts UPnP devices on this PC. Not needed for games." },
    S { category: "Network discovery and sharing", name: "SharedAccess", title: "Internet Connection Sharing", risk: "Low", why: "Shares this PC's internet with others." },
    S { category: "Network discovery and sharing", name: "icssvc", title: "Windows Mobile Hotspot Service", risk: "Low", why: "Mobile hotspot from this PC." },
    S { category: "Bluetooth and wireless (only if you have none)", name: "bthserv", title: "Bluetooth Support Service", risk: "Medium", why: "Needed for any Bluetooth device. Disable only on a PC with no Bluetooth." },
    S { category: "Bluetooth and wireless (only if you have none)", name: "BTAGService", title: "Bluetooth Audio Gateway", risk: "Low", why: "Bluetooth headsets as speakerphones." },
    S { category: "Bluetooth and wireless (only if you have none)", name: "WFDSConMgrSvc", title: "Wi-Fi Direct Services Connection Manager", risk: "Low", why: "Wi-Fi Direct to printers and TVs." },
    S { category: "Search and indexing", name: "WSearch", title: "Windows Search indexer", risk: "Medium", why: "Makes Start and Explorer searches instant. Without it search is slower but works." },
    S { category: "Location, sensors and consumer extras", name: "lfsvc", title: "Geolocation Service", risk: "Low", why: "Location for apps. Not needed on a desktop." },
    S { category: "Location, sensors and consumer extras", name: "SensrSvc", title: "Sensor Monitoring Service", risk: "Low", why: "Light and tilt sensors, tablets only." },
    S { category: "Location, sensors and consumer extras", name: "SensorService", title: "Sensor Service", risk: "Low", why: "Tablet sensors." },
    S { category: "Location, sensors and consumer extras", name: "MapsBroker", title: "Downloaded Maps Manager", risk: "Low", why: "Offline maps updates." },
    S { category: "Location, sensors and consumer extras", name: "RetailDemo", title: "Retail Demo Service", risk: "Low", why: "Shop demo mode. Never needed." },
    S { category: "Location, sensors and consumer extras", name: "PhoneSvc", title: "Phone Service", risk: "Low", why: "Phone Link calling." },
    S { category: "Location, sensors and consumer extras", name: "WalletService", title: "Wallet Service", risk: "Low", why: "Digital wallet." },
    S { category: "Location, sensors and consumer extras", name: "WMPNetworkSvc", title: "Windows Media Player Network Sharing", risk: "Low", why: "Shares your media library on the network." },
    S { category: "Location, sensors and consumer extras", name: "TabletInputService", title: "Touch Keyboard and Handwriting Panel", risk: "Low", why: "Touch screens and pens only." },
    S { category: "Location, sensors and consumer extras", name: "SCardSvr", title: "Smart Card", risk: "Low", why: "Smart-card readers. Needed in some offices." },
    S { category: "Location, sensors and consumer extras", name: "ScDeviceEnum", title: "Smart Card Device Enumeration", risk: "Low", why: "Goes with Smart Card." },
    S { category: "Location, sensors and consumer extras", name: "WpcMonSvc", title: "Parental Controls", risk: "Low", why: "Family safety rules." },
    S { category: "Location, sensors and consumer extras", name: "wisvc", title: "Windows Insider Service", risk: "Low", why: "Insider preview builds." },
    S { category: "Virtual machine guest services (host PCs do not need them)", name: "vmicheartbeat", title: "Hyper-V Heartbeat", risk: "Low", why: "Only used inside a virtual machine." },
    S { category: "Virtual machine guest services (host PCs do not need them)", name: "vmicshutdown", title: "Hyper-V Guest Shutdown", risk: "Low", why: "Only used inside a virtual machine." },
    S { category: "Virtual machine guest services (host PCs do not need them)", name: "vmictimesync", title: "Hyper-V Time Synchronization", risk: "Low", why: "Only used inside a virtual machine." },
    S { category: "Virtual machine guest services (host PCs do not need them)", name: "vmickvpexchange", title: "Hyper-V Data Exchange", risk: "Low", why: "Only used inside a virtual machine." },
    S { category: "Virtual machine guest services (host PCs do not need them)", name: "vmicrdv", title: "Hyper-V Remote Desktop Virtualization", risk: "Low", why: "Only used inside a virtual machine." },
];

#[derive(Debug, Clone)]
pub struct SvcEntry {
    pub def: &'static S,
    pub exists: bool,
    pub start: i64,
    pub delayed: bool,
}

const KEY: &str = r"SYSTEM\CurrentControlSet\Services\";

pub fn read_one(def: &'static S) -> SvcEntry {
    let k = format!("{KEY}{}", def.name);
    let exists = reg::key_exists(reg::Hive::Hklm, &k);
    SvcEntry {
        def,
        exists,
        start: if exists { reg::read_i64(reg::Hive::Hklm, &k, "Start").unwrap_or(-1) } else { -1 },
        delayed: exists && reg::read_i64(reg::Hive::Hklm, &k, "DelayedAutostart") == Some(1),
    }
}

pub fn catalog() -> Vec<SvcEntry> {
    SERVICES.iter().map(read_one).collect()
}

pub fn start_text(s: &SvcEntry) -> &'static str {
    match s.start {
        2 if s.delayed => "Automatic (delayed)",
        2 => "Automatic",
        3 => "Manual",
        4 => "Disabled",
        0 | 1 => "Driver",
        _ => "?",
    }
}

fn bk(name: &str) -> String {
    format!("svcbk.{name}")
}

pub fn changed(s: &SvcEntry) -> bool {
    !Settings::get(&bk(s.def.name), "").is_empty()
}

pub fn disable(s: &SvcEntry) -> Result<(), String> {
    if s.start == 4 {
        return Ok(());
    }
    let k = format!("{KEY}{}", s.def.name);
    if !reg::key_exists(reg::Hive::Hklm, &k) {
        return Err("Service not found.".into());
    }
    if Settings::get(&bk(s.def.name), "").is_empty() {
        let v = reg::read_i64(reg::Hive::Hklm, &k, "Start").unwrap_or(3);
        let d = reg::read_i64(reg::Hive::Hklm, &k, "DelayedAutostart").unwrap_or(0);
        Settings::set(&bk(s.def.name), &format!("{v}|{d}"));
    }
    reg::write(reg::Hive::Hklm, &k, "Start", &reg::Val::Dword(4)).map_err(|e| {
        log_err(&format!("disable service {}", s.def.name), &e);
        e.to_string()
    })?;
    crate::ops::svc::stop(s.def.name, 15000);
    crate::core::record(format!("Disabled service {} ({})", s.def.name, s.def.title));
    Ok(())
}

pub fn restore(s: &SvcEntry) -> Result<(), String> {
    let b = Settings::get(&bk(s.def.name), "");
    let (mut start, mut delayed) = (3u32, 0u32);
    if !b.is_empty() {
        let p: Vec<&str> = b.split('|').collect();
        start = p[0].trim().parse().unwrap_or(3);
        if p.len() > 1 {
            delayed = p[1].trim().parse().unwrap_or(0);
        }
    } else if s.start != 4 {
        return Ok(()); // this app never changed it
    }
    let k = format!("{KEY}{}", s.def.name);
    if !reg::key_exists(reg::Hive::Hklm, &k) {
        return Err("Service not found.".into());
    }
    reg::write(reg::Hive::Hklm, &k, "Start", &reg::Val::Dword(start)).map_err(|e| e.to_string())?;
    if delayed == 1 {
        let _ = reg::write(reg::Hive::Hklm, &k, "DelayedAutostart", &reg::Val::Dword(1));
    } else {
        let _ = reg::delete(reg::Hive::Hklm, &k, "DelayedAutostart");
    }
    Settings::set(&bk(s.def.name), "");
    crate::core::record(format!("Restored service {} to {}", s.def.name, if start == 2 { "automatic" } else { "manual" }));
    Ok(())
}

/// Puts back every service this app disabled. Returns how many.
pub fn restore_all() -> usize {
    catalog().iter().filter(|s| s.exists && changed(s) && restore(s).is_ok()).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn store_list_rules() {
        assert!(pattern_match("king.com.*", "king.com.CandyCrushSaga"));
        assert!(pattern_match("*Netflix*", "4DF9E0F8.Netflix"));
        assert!(!pattern_match("Microsoft.People", "Microsoft.PeopleX"));
        assert!(is_protected("Microsoft.WindowsStore") && is_protected("Microsoft.VCLibs.140.00") && is_protected("AdvancedMicroDevicesInc-2.AMDRadeonSoftware"));
        assert!(!is_protected("Microsoft.BingNews"));
        let out = "Microsoft.BingNews|Microsoft.BingNews_1_x64__8w|Microsoft.BingNews_8w|False|False\nMicrosoft.VCLibs|V_1|V_8|False|True\nFoo.Bar|Foo.Bar_1|Foo.Bar_8|False|False\nMicrosoft.Windows.Photos|P|P8|False|False";
        let l = build_list(&parse_pkgs(out));
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].title, "News");
        assert!(l[0].selected);
        assert_eq!(l[1].category, "Other Store apps (your choice)");
        assert!(safe_package_name("Microsoft.BingNews_4.55.62231.0_x64__8wekyb3d8bbwe"));
        assert!(!safe_package_name("x'; rm"));
        assert_eq!(SERVICES.len(), 46);
        assert_eq!(CATALOG.len(), 52);
    }
}
