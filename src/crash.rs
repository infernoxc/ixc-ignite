//! Crash Center (port of CrashKit in Feature_Crash.cs): reads 30 days of Windows event logs and names likely causes.

use crate::core::{log_err, run};
use chrono::{DateTime, Local};
use regex::Regex;
use std::collections::HashMap;

pub const DAYS: i64 = 30;
const WINDOW: &str = "TimeCreated[timediff(@SystemTime) <= 2592000000]";

const CODES: &[(&str, &str)] = &[
    ("c0000374", "Heap corruption: something wrote into memory it did not own. Usual causes: unstable or mismatched RAM, an overlay or injected DLL, or damaged game files."),
    ("c0000005", "Access violation: the program touched memory it should not. Often a bad overlay or driver, a damaged install, or unstable RAM / overclock."),
    ("c0000409", "Fast-fail / stack buffer overrun: the program detected corruption in itself and shut down. Same family of causes as heap corruption."),
    ("c0000142", "A DLL failed to start. Usually a broken runtime, security software or an overlay getting in the way."),
    ("c0000135", "A required DLL is missing. Reinstall the app or its Visual C++ / .NET runtime."),
    ("c000001d", "Illegal CPU instruction. Can mean an unstable overclock / undervolt or a corrupted file."),
    ("c0000006", "In-page error: Windows could not read data from storage. Check the SSD health and cables / drivers."),
    ("c00000fd", "Stack overflow inside the program. That is the app's own bug."),
    ("c0000417", "Invalid parameter handler. That is usually an app bug."),
    ("e06d7363", "Unhandled C++ exception. The app's own bug or missing files."),
    ("80000003", "Breakpoint hit. Common with anti-cheat or debugging tools."),
    ("c0000094", "Integer divide by zero in the program."),
];

const MOD_HINTS: &[(&str, &str)] = &[
    ("atidxx64", "AMD graphics driver"),
    ("amdxx64", "AMD graphics driver"),
    ("aticfx", "AMD graphics driver"),
    ("amdvlk", "AMD Vulkan driver"),
    ("atiumd", "AMD graphics driver"),
    ("nvwgf2um", "NVIDIA graphics driver"),
    ("nvlddmkm", "NVIDIA graphics driver"),
    ("nvd3dum", "NVIDIA graphics driver"),
    ("igd10um", "Intel graphics driver"),
    ("ig9icd", "Intel graphics driver"),
    ("d3d11", "DirectX runtime (usually the graphics driver)"),
    ("d3d12", "DirectX runtime (usually the graphics driver)"),
    ("dxgi", "DirectX runtime (usually the graphics driver)"),
    ("ntdll", "Windows core library - points to memory corruption"),
    ("kernelbase", "Windows core library"),
    ("ucrtbase", "C runtime"),
    ("vcruntime", "Visual C++ runtime"),
    ("msvcp", "Visual C++ runtime"),
    ("beclient", "BattlEye anti-cheat"),
    ("battleye", "BattlEye anti-cheat"),
    ("easyanticheat", "Easy Anti-Cheat"),
    ("vgc", "Riot Vanguard"),
    ("gameoverlayrenderer", "Steam overlay"),
    ("discordhook", "Discord overlay"),
    ("rtss", "RivaTuner / MSI Afterburner overlay"),
    ("nahimic", "Nahimic audio software"),
    ("unityplayer", "Unity engine"),
    ("mono", "Unity / Mono runtime"),
];

const OVERLAY_PROCS: &[&str] = &["RTSS", "RTSSHooksLoader64", "MSIAfterburner", "Overwolf", "OverwolfBrowser", "Discord", "GameBar", "GameBarFTServer", "Medal", "NVIDIA Share", "nvsphelper64", "Nahimic3", "NahimicService", "SonicStudio3", "aida64"];

#[derive(Debug, Clone)]
pub struct CrashGroup {
    pub app: String,
    pub code: String,
    pub module: String,
    pub count: usize,
    pub last: DateTime<Local>,
    pub meaning: String,
    pub module_hint: String,
}

#[derive(Debug, Clone)]
pub struct CrashEvent {
    pub key: String,
    pub category: String,
    pub source: String,
    pub title: String,
    pub detail: String,
    pub time: DateTime<Local>,
    pub event_id: i64,
}

#[derive(Debug, Clone, Default)]
pub struct SourceStatus {
    pub name: String,
    pub count: usize,
    pub error: String,
}

#[derive(Debug, Clone, Default)]
pub struct CrashReport {
    pub events: Vec<CrashEvent>,
    pub sources: Vec<SourceStatus>,
    pub duplicates: usize,
    pub apps: Vec<CrashGroup>,
    pub hangs: usize,
    pub kernel41: usize,
    pub unexpected6008: usize,
    pub bug_checks: usize,
    pub gpu_resets: usize,
    pub whea: usize,
    pub disk_errors: usize,
    pub bug_check_codes: Vec<String>,
    pub overlays: Vec<String>,
    pub causes: Vec<(String, String)>,
    pub minidumps: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Ev {
    pub id: i64,
    pub record: i64,
    pub log: String,
    pub time: Option<DateTime<Local>>,
    pub provider: String,
    pub text: String,
    pub props: Vec<String>,
}

pub fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&#13;", "").replace("&#10;", "\n").replace("&amp;", "&")
}

/// Parses `wevtutil qe /f:RenderedXml` output.
pub fn parse_events(xml: &str, log: &str) -> Vec<Ev> {
    let ev = Regex::new(r"(?s)<Event[ >].*?</Event>").unwrap();
    let id = Regex::new(r"<EventID[^>]*>(\d+)</EventID>").unwrap();
    let rec = Regex::new(r"<EventRecordID>(\d+)</EventRecordID>").unwrap();
    let tm = Regex::new(r"<TimeCreated SystemTime='([^']+)'").unwrap();
    let tm2 = Regex::new(r#"<TimeCreated SystemTime="([^"]+)""#).unwrap();
    let prov = Regex::new(r#"<Provider Name=['"]([^'"]+)['"]"#).unwrap();
    let data = Regex::new(r"(?s)<Data(?: [^>]*)?(?:/>|>(.*?)</Data>)").unwrap();
    let msg = Regex::new(r"(?s)<Message>(.*?)</Message>").unwrap();
    let ed = Regex::new(r"(?s)<EventData>(.*?)</EventData>").unwrap();
    ev.find_iter(xml)
        .map(|m| {
            let e = m.as_str();
            let mut out = Ev { log: log.into(), ..Default::default() };
            out.id = id.captures(e).and_then(|c| c[1].parse().ok()).unwrap_or(0);
            out.record = rec.captures(e).and_then(|c| c[1].parse().ok()).unwrap_or(0);
            out.time = tm.captures(e).or_else(|| tm2.captures(e)).and_then(|c| DateTime::parse_from_rfc3339(&c[1]).ok()).map(|t| t.with_timezone(&Local));
            out.provider = prov.captures(e).map(|c| c[1].to_string()).unwrap_or_default();
            if let Some(body) = ed.captures(e) {
                out.props = data.captures_iter(&body[1]).map(|c| unescape(c.get(1).map(|x| x.as_str()).unwrap_or(""))).collect();
            }
            out.text = msg.captures(e).map(|c| unescape(&c[1])).unwrap_or_default();
            out
        })
        .collect()
}

fn query(rep: &mut CrashReport, log: &str, xpath: &str, max: usize, label: &str) -> Vec<Ev> {
    let q = format!("/q:{xpath}");
    let c = format!("/c:{max}");
    let r = run("wevtutil.exe", &["qe", log, &q, "/rd:true", &c, "/f:RenderedXml"], 120000);
    let mut st = SourceStatus { name: label.into(), ..Default::default() };
    let l = if r.code != 0 && !r.out.contains("<Event") {
        let e = r.text().trim().to_string();
        st.error = if e.to_lowercase().contains("access is denied") { "No permission. Run the app as administrator.".into() } else if e.is_empty() { format!("wevtutil exit code {}", r.code) } else { e };
        log_err(&format!("event query {label}"), &st.error);
        vec![]
    } else {
        parse_events(&r.out, log)
    };
    st.count = l.len();
    rep.sources.push(st);
    l
}

pub fn hint_for(module: &str) -> String {
    let m = module.to_lowercase();
    MOD_HINTS.iter().find(|(k, _)| m.contains(k)).map(|(_, v)| v.to_string()).unwrap_or_default()
}

pub fn meaning_for(code: &str) -> String {
    CODES.iter().find(|(k, _)| k.eq_ignore_ascii_case(code)).map(|(_, v)| v.to_string()).unwrap_or_else(|| format!("Exception code {code}."))
}

fn add_event(rep: &mut CrashReport, e: &Ev, cat: &str, title: &str, detail: &str) {
    let t = e.time.unwrap_or_else(Local::now);
    let key = format!("{}|{}|{}|{}", e.log, e.record, e.id, t.timestamp_millis());
    if rep.events.iter().any(|x| x.key == key) {
        rep.duplicates += 1;
        return;
    }
    let mut d = detail.trim().to_string();
    if d.chars().count() > 1500 {
        d = d.chars().take(1500).collect::<String>() + "...";
    }
    rep.events.push(CrashEvent { key, category: cat.into(), source: if e.provider.is_empty() { e.log.clone() } else { e.provider.clone() }, title: title.into(), detail: d, time: t, event_id: e.id });
}

pub fn build(hw: Option<&crate::hw::HardwareInfo>) -> CrashReport {
    let mut rep = CrashReport::default();
    let crashes = query(&mut rep, "Application", &format!("*[System[Provider[@Name='Application Error'] and (EventID=1000) and {WINDOW}]]"), 800, "Application crashes (event 1000)");
    let mut g: HashMap<String, CrashGroup> = HashMap::new();
    for e in &crashes {
        if e.props.len() < 8 {
            continue;
        }
        add_event(&mut rep, e, "App crash", &e.props[0], &format!("Crashed in {}, exception {}", e.props[3], e.props[6]));
        let (app, module) = (e.props[0].clone(), e.props[3].clone());
        let code = e.props[6].replace("0x", "").to_lowercase();
        let t = e.time.unwrap_or_else(Local::now);
        let cg = g.entry(format!("{app}|{code}|{module}").to_lowercase()).or_insert_with(|| CrashGroup { meaning: meaning_for(&code), module_hint: hint_for(&module), app, code, module, count: 0, last: t });
        cg.count += 1;
        if t > cg.last {
            cg.last = t;
        }
    }
    let mut apps: Vec<CrashGroup> = g.into_values().collect();
    apps.sort_by(|a, b| b.count.cmp(&a.count).then(b.last.cmp(&a.last)));
    rep.apps = apps;
    let hangs = query(&mut rep, "Application", &format!("*[System[Provider[@Name='Application Hang'] and (EventID=1002) and {WINDOW}]]"), 500, "Application hangs (event 1002)");
    for e in &hangs {
        add_event(&mut rep, e, "Hang", e.props.first().map(|s| s.as_str()).unwrap_or("Application"), "The program stopped responding and was closed or waited on.");
    }
    rep.hangs = hangs.len();
    let lke = Regex::new(r"(?i)\b(141|117|1a8|193)\b").unwrap();
    for e in query(&mut rep, "Application", &format!("*[System[Provider[@Name='Windows Error Reporting'] and (EventID=1001) and {WINDOW}]]"), 400, "Windows Error Reporting (event 1001)") {
        let t = format!("{} {}", e.text, e.props.join(" "));
        if t.to_lowercase().contains("livekernelevent") && lke.is_match(&t) {
            rep.gpu_resets += 1;
            add_event(&mut rep, &e, "GPU reset", "Graphics driver reset", "Windows recovered the graphics driver after it stopped responding (LiveKernelEvent).");
        }
    }
    let bc = Regex::new(r"0x[0-9a-fA-F]{8}").unwrap();
    for e in query(&mut rep, "System", &format!("*[System[(EventID=41 or EventID=1001 or EventID=6008 or EventID=4101) and {WINDOW}]]"), 600, "System: shutdowns, blue screens, display resets") {
        let p = e.provider.to_lowercase();
        if e.id == 41 && p.contains("kernel-power") {
            rep.kernel41 += 1;
            add_event(&mut rep, &e, "Shutdown", "Unexpected power loss or restart", "Kernel-Power 41: the PC restarted without shutting down cleanly.");
        } else if e.id == 6008 {
            rep.unexpected6008 += 1;
            let t = e.text.clone();
            add_event(&mut rep, &e, "Shutdown", "Previous shutdown was unexpected", &t);
        } else if e.id == 1001 && p.contains("wer-systemerrorreporting") {
            rep.bug_checks += 1;
            let t = e.text.clone();
            add_event(&mut rep, &e, "Blue screen", "Windows restarted after a blue screen", &t);
            if let Some(m) = bc.find(&format!("{} {}", e.text, e.props.first().cloned().unwrap_or_default())) {
                let c = m.as_str().to_lowercase();
                if !rep.bug_check_codes.contains(&c) {
                    rep.bug_check_codes.push(c);
                }
            }
        } else if e.id == 4101 {
            rep.gpu_resets += 1;
            let t = e.text.clone();
            add_event(&mut rep, &e, "GPU reset", "Display driver stopped responding and recovered", &t);
        }
    }
    let wh = query(&mut rep, "System", &format!("*[System[Provider[@Name='Microsoft-Windows-WHEA-Logger'] and {WINDOW}]]"), 200, "Hardware errors (WHEA)");
    for e in &wh {
        add_event(&mut rep, e, "Hardware", "Hardware error reported by the CPU or bus", &e.text);
    }
    rep.whea = wh.len();
    let dk = query(&mut rep, "System", &format!("*[System[Provider[@Name='disk'] and (EventID=7 or EventID=11 or EventID=51 or EventID=153) and {WINDOW}]]"), 200, "Disk errors");
    for e in &dk {
        add_event(&mut rep, e, "Disk", &format!("Disk error (event {})", e.id), &e.text);
    }
    rep.disk_errors = dk.len();
    rep.events.sort_by(|a, b| b.time.cmp(&a.time));
    let md = format!("{}\\Minidump", std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()));
    rep.minidumps = std::fs::read_dir(md).map(|r| r.flatten().filter(|e| e.path().extension().map(|x| x.eq_ignore_ascii_case("dmp")).unwrap_or(false)).count()).unwrap_or(0);
    rep.overlays = OVERLAY_PROCS.iter().filter(|o| !crate::ops::pids_by_name(o).is_empty()).map(|s| s.to_string()).collect();
    build_causes(&mut rep, hw);
    rep
}

fn pl(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

pub fn build_causes(r: &mut CrashReport, hw: Option<&crate::hw::HardwareInfo>) {
    let has = |a: &CrashGroup, w: &str| a.module_hint.to_lowercase().contains(&w.to_lowercase());
    let memoryish: usize = r.apps.iter().filter(|a| a.code == "c0000374" || a.code == "c0000409" || (a.code == "c0000005" && a.module.to_lowercase().contains("ntdll"))).map(|a| a.count).sum();
    let ram_finding = hw.map(|h| h.findings.iter().any(|f| f.level >= 2 && (f.title.to_lowercase().contains("ram") || f.title.to_lowercase().contains("memory")))).unwrap_or(false);
    let gpuish: usize = r.apps.iter().filter(|a| has(a, "graphics") || has(a, "DirectX") || has(a, "Vulkan")).map(|a| a.count).sum::<usize>() + r.gpu_resets;
    let overlayish: usize = r.apps.iter().filter(|a| has(a, "overlay") || has(a, "RivaTuner") || has(a, "Nahimic")).map(|a| a.count).sum();
    let anti: usize = r.apps.iter().filter(|a| has(a, "anti-cheat") || has(a, "Vanguard")).map(|a| a.count).sum();
    if memoryish >= 2 || (memoryish >= 1 && ram_finding) {
        let mut d = format!("{} point to corrupted memory (error c0000374 / c0000409 / ntdll). ", pl(memoryish, "crash", "crashes"));
        if ram_finding {
            d += "Your RAM also has a flagged problem (see the list below), which makes this the most likely cause. ";
        }
        d += "Try: 1) run MemTest86 or Windows Memory Diagnostic for a few passes, 2) in the BIOS lower the RAM speed one step or test one stick at a time, 3) remove overlays (next item), 4) verify the game's files.";
        r.causes.push((format!("Memory instability{}", if ram_finding { " (RAM mismatch found)" } else { "" }), d));
    }
    if !r.overlays.is_empty() && (memoryish > 0 || overlayish > 0 || !r.apps.is_empty()) {
        r.causes.push(("Overlay or hook software is running".into(), format!("{} inject code into games. They are a known trigger for heap-corruption crashes. Turn off in-game overlays (RTSS, Discord, GeForce / Radeon overlay) and test again.", r.overlays.join(", "))));
    }
    if gpuish > 0 {
        r.causes.push(("Graphics driver or GPU resets".into(), format!("{} involve the graphics driver (driver timeouts or crashes inside driver files). Do a clean driver install, remove any GPU undervolt / overclock, and check GPU temperature and power cables.", pl(gpuish, "event", "events"))));
    }
    if r.kernel41 > 0 || r.unexpected6008 > 0 || r.bug_checks > 0 {
        let n = r.kernel41 + r.unexpected6008;
        let mut d = format!("{}{}. ", pl(n, "unexpected shutdown", "unexpected shutdowns"), if r.bug_checks > 0 { format!(" and {}{}", pl(r.bug_checks, "blue screen", "blue screens"), if r.bug_check_codes.is_empty() { String::new() } else { format!(" ({})", r.bug_check_codes.join(", ")) }) } else { String::new() });
        d += "Usual causes: power supply or cable problems, overheating, an unstable overclock / RAM profile, or a driver fault. Check CPU and GPU temperatures under load and update the BIOS and chipset drivers.";
        r.causes.push(("PC lost power or blue-screened".into(), d));
    }
    if r.whea > 0 {
        r.causes.push(("Hardware errors reported by the CPU".into(), format!("{}. Windows records these when the CPU, memory controller or PCIe bus corrects or reports a hardware error. An unstable overclock, RAM profile or undervolt is the common reason.", pl(r.whea, "WHEA event", "WHEA events"))));
    }
    if r.disk_errors > 0 {
        r.causes.push(("Storage errors".into(), format!("{}. Check the SSD health (CrystalDiskInfo), update the NVMe driver / firmware and reseat the drive.", pl(r.disk_errors, "disk error event", "disk error events"))));
    }
    if anti > 0 {
        r.causes.push(("Anti-cheat involved".into(), format!("{} mention anti-cheat modules. Repair or reinstall the anti-cheat from the game launcher and exclude the game folder from other security software.", pl(anti, "crash", "crashes"))));
    }
    if r.causes.is_empty() {
        if r.apps.is_empty() {
            r.causes.push((format!("No crashes in the last {DAYS} days"), "Nothing to fix here. Note: if you cleared the Windows event logs recently, older crashes are gone.".into()));
        } else {
            r.causes.push(("No clear pattern".into(), "The crashes below do not share a common cause. Look at the most frequent app first.".into()));
        }
    }
}

fn csv(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\"").replace(['\r', '\n'], " "))
}

pub fn events_csv(list: &[CrashEvent]) -> String {
    let mut s = String::from("Time,Category,Source,EventId,Title,Detail\r\n");
    for c in list {
        s += &format!("{},{},{},{},{},{}\r\n", c.time.format("%Y-%m-%d %H:%M:%S"), csv(&c.category), csv(&c.source), c.event_id, csv(&c.title), csv(&c.detail));
    }
    s
}

pub fn as_text(r: &CrashReport, hw: Option<&crate::hw::HardwareInfo>) -> String {
    let mut s = format!("{} - crash report {}\r\nLast {DAYS} days\r\n\r\n", crate::core::NAME, Local::now().format("%Y-%m-%d %H:%M"));
    if let Some(h) = hw {
        s += &format!("PC\r\n{}\r\n", h.summary());
    }
    s += &format!(
        "Totals: app crashes {}, hangs {}, unexpected shutdowns {}, blue screens {}, GPU resets {}, hardware errors {}, disk errors {}\r\n\r\nLikely causes\r\n",
        r.apps.iter().map(|a| a.count).sum::<usize>(),
        r.hangs,
        r.kernel41 + r.unexpected6008,
        r.bug_checks,
        r.gpu_resets,
        r.whea,
        r.disk_errors
    );
    for (t, d) in &r.causes {
        s += &format!("- {t}: {d}\r\n");
    }
    s += "\r\nCrashes by app\r\n";
    for g in r.apps.iter().take(40) {
        s += &format!("- {}  x{}  code {}  module {}  last {}  {}{}\r\n", g.app, g.count, g.code, g.module, g.last.format("%Y-%m-%d %H:%M"), g.meaning, if g.module_hint.is_empty() { String::new() } else { format!("  [{}]", g.module_hint) });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn events_parse_and_causes() {
        let xml = "<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'><System><Provider Name='Application Error'/><EventID Qualifiers='0'>1000</EventID><TimeCreated SystemTime='2026-12-18T10:20:30.1234567Z'/><EventRecordID>77</EventRecordID></System><EventData><Data>TslGame.exe</Data><Data>1.0</Data><Data>0</Data><Data>ntdll.dll</Data><Data>10.0</Data><Data>0</Data><Data>c0000374</Data><Data>0x1</Data></EventData><RenderingInfo Culture='en-US'><Message>Faulting application name: TslGame.exe &amp; more</Message></RenderingInfo></Event>";
        let e = parse_events(xml, "Application");
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].id, 1000);
        assert_eq!(e[0].record, 77);
        assert_eq!(e[0].props[6], "c0000374");
        assert!(e[0].text.contains("& more"));
        assert!(e[0].time.is_some());
        assert_eq!(hint_for("atidxx64.dll"), "AMD graphics driver");
        assert!(meaning_for("C0000005").starts_with("Access violation"));
        let mut r = CrashReport::default();
        let t = Local::now();
        r.apps.push(CrashGroup { app: "TslGame.exe".into(), code: "c0000374".into(), module: "ntdll.dll".into(), count: 3, last: t, meaning: String::new(), module_hint: hint_for("ntdll.dll") });
        build_causes(&mut r, None);
        assert!(r.causes[0].0.starts_with("Memory instability"));
        let mut empty = CrashReport::default();
        build_causes(&mut empty, None);
        assert!(empty.causes[0].0.starts_with("No crashes"));
    }
}
