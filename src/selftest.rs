//! `--selftest` (read only) and `--functest` (changes made and undone in a sandbox key) checks.
//! Results go to stdout (when started from a console) and to selftest-result.txt in the data folder.

use crate::core::{self, Settings, reg};

struct T {
    out: String,
    fails: usize,
    passes: usize,
}

impl T {
    fn new() -> Self {
        T { out: String::new(), fails: 0, passes: 0 }
    }
    fn check(&mut self, name: &str, ok: bool, detail: impl AsRef<str>) {
        if ok {
            self.passes += 1;
        } else {
            self.fails += 1;
        }
        self.out += &format!("{}  {}  {}\r\n", if ok { "PASS" } else { "FAIL" }, name, detail.as_ref());
    }
}

/// Reads every kind of information the app shows. Changes nothing. Returns (report, failures).
pub fn run_read_only() -> (String, usize) {
    let mut t = T::new();
    t.check("admin rights", crate::win::is_admin(), "");
    t.check("data folder writable", std::fs::write(core::data_dir().join("selftest.tmp"), "x").is_ok() && std::fs::remove_file(core::data_dir().join("selftest.tmp")).is_ok(), core::data_dir().display().to_string());
    t.check("registry read", crate::win::os_build() > 0, format!("build {}", crate::win::os_build()));
    let ps = core::powershell("'é-ok'", 30000);
    t.check("PowerShell runs (encoded command, Unicode)", ps.out.contains("é-ok"), ps.text().trim());
    let hw = crate::hw::HardwareInfo::read();
    t.check("hardware: CPU", !hw.cpu_name.is_empty(), &hw.cpu_name);
    t.check("hardware: RAM", hw.ram_total_gb > 0.5, format!("{:.1} GB", hw.ram_total_gb));
    t.check("hardware: graphics", !hw.gpus.is_empty(), hw.gpus.iter().map(|g| format!("{} {} MB", g.name, g.vram_mb)).collect::<Vec<_>>().join(", "));
    t.check("hardware: disks", !hw.disks.is_empty(), format!("{} disk(s)", hw.disks.len()));
    let tw = crate::tune::build(&hw, crate::tune::is_laptop());
    t.check("Smart Tune list", tw.len() >= 40, format!("{} settings, {} on", tw.len(), tw.iter().filter(|x| x.is_on()).count()));
    let snap = crate::ops::snapshot();
    t.check("process list", snap.len() > 20, format!("{} processes", snap.len()));
    let mut m = crate::sensors::Monitor::new();
    let _ = m.sample();
    std::thread::sleep(std::time::Duration::from_millis(1200));
    let s = m.sample();
    t.check("live sample: CPU and memory", s.ram_total_mb > 0.0 && !s.rows.is_empty(), format!("CPU {:.0}%, RAM {:.0}/{:.0} MB, {} programs", s.cpu, s.ram_used_mb, s.ram_total_mb, s.rows.len()));
    t.check("live sample: GPU", s.gpu_ok, if s.gpu_ok { format!("{:.0}% ({})", s.gpu, s.gpu_source) } else { s.gpu_reason.clone() });
    t.check("GPU temperature (informational)", true, if s.gpu_temp.ok() { format!("{:.0} C, {}", s.gpu_temp.value, s.gpu_temp.source) } else { s.gpu_temp.reason.clone() });
    t.check("CPU temperature (informational)", true, if s.cpu_temp.ok() { format!("{:.0} C, {}", s.cpu_temp.value, s.cpu_temp.source) } else { "needs Afterburner or HWiNFO".into() });
    let (a, b, c) = crate::boost::timer_resolution();
    t.check("timer resolution readable", b > 0.0, format!("coarsest {a} ms, finest {b} ms, current {c} ms"));
    t.check("services readable", crate::ops::svc::exists("EventLog"), "");
    t.check("installed apps", !crate::apps::read_installed().is_empty(), "");
    t.check("startup items", true, format!("{} run entries", crate::startup::run_items().len()));
    t.check("taskbar values", true, format!("align = {}", crate::taskbar::current(crate::taskbar::get("align"))));
    let u = crate::setup::check();
    t.check("update check reaches GitHub (HTTPS)", u.ok, if u.ok { format!("latest {} (newer: {})", u.tag, u.newer) } else { u.error.clone() });
    t.check("page file", true, crate::pagefile::describe(&crate::pagefile::read()));
    t.check("active network adapter", crate::dns::active_nic().is_some(), crate::dns::active_nic().map(|n| n.name).unwrap_or_default());
    let ov = crate::overlays::categories();
    t.check("overlay scan", true, ov.iter().map(|c| c.name).collect::<Vec<_>>().join(", "));
    t.check("winget", crate::updates::has_winget().is_some(), crate::updates::has_winget().unwrap_or_default());
    t.check("help for every setting", tw.iter().all(|x| crate::help::get(&format!("tune.{}", x.id)).is_some()), "");
    t.check("display mode", crate::ops::display_mode().is_some(), format!("{:?}", crate::ops::display_mode()));
    let r = format!("{} {} self-test: {} passed, {} failed\r\n{}", core::NAME, core::VERSION, t.passes, t.fails, t.out);
    (r, t.fails)
}

const SANDBOX: &str = r"Software\InFerNoxC\IXC-Ignite-Test";

/// Makes real changes and undoes them, checking Windows holds each state. Only touches a test key,
/// a test QoS policy for a program that does not exist, and the app's own settings file (restored).
pub fn run_functional() -> (String, usize) {
    let mut t = T::new();
    let settings_before = Settings::raw_text();
    // 1. registry backup / apply / revert mechanics, exactly as Smart Tune uses them
    let _ = reg::write(reg::Hive::Hkcu, SANDBOX, "Keep", &reg::Val::Dword(7));
    let tw = crate::tune::Tweak {
        id: "zz_selftest",
        group: "test",
        title: "self-test",
        why: "",
        skip: None,
        risk: "Low",
        restart: false,
        optional: true,
        benefit: "",
        kind: crate::tune::Kind::Registry(vec![crate::tune::RegEntry::dw("HKCU", SANDBOX, "Keep", 1), crate::tune::RegEntry::dw("HKCU", SANDBOX, "New", -1), crate::tune::RegEntry::st("HKCU", SANDBOX, "Text", "on")]),
    };
    for round in 1..=3 {
        let applied = crate::tune::apply_one(&tw, "self-test").unwrap_or(false);
        t.check(&format!("tweak apply (round {round})"), applied && tw.is_on(), tw.current());
        let reverted = crate::tune::revert_one(&tw, "self-test").unwrap_or(false);
        let keep = reg::read_i64(reg::Hive::Hkcu, SANDBOX, "Keep");
        let new_gone = reg::read(reg::Hive::Hkcu, SANDBOX, "New").is_none();
        t.check(&format!("tweak revert restores the original (round {round})"), reverted && keep == Some(7) && new_gone && !tw.app_set(), format!("Keep={keep:?}, New removed={new_gone}"));
    }
    // 2. reverting something the app never changed must leave it alone
    let _ = reg::write(reg::Hive::Hkcu, SANDBOX, "Keep", &reg::Val::Dword(1));
    let r = crate::tune::revert_one(&tw, "self-test").unwrap_or(true);
    t.check("revert without a saved original leaves it alone", !r && reg::read_i64(reg::Hive::Hkcu, SANDBOX, "Keep") == Some(1), "");
    // 3. network priority policy for a program that does not exist
    let fake = "ixc-ignite-selftest.exe";
    let nla_before = reg::read_string(reg::Hive::Hklm, r"SYSTEM\CurrentControlSet\Services\Tcpip\QoS", "Do not use NLA");
    let bk_before = Settings::get("qos_nla_bk", "");
    t.check("QoS policy set", crate::boost::set_qos(fake, true).is_ok() && crate::boost::qos_on(fake), "");
    t.check("QoS policy removed", crate::boost::set_qos(fake, false).is_ok() && !crate::boost::qos_on(fake), "");
    if bk_before.is_empty() {
        // the test turned the NLA switch on; put it back exactly as it was (real game policies were not there before)
        let bk = Settings::get("qos_nla_bk", "");
        let k = r"SYSTEM\CurrentControlSet\Services\Tcpip\QoS";
        let _ = if bk == "ABSENT" { reg::delete(reg::Hive::Hklm, k, "Do not use NLA") } else if let Some(v) = bk.strip_prefix("V:") { reg::write(reg::Hive::Hklm, k, "Do not use NLA", &reg::Val::Str(v.into())) } else { Ok(()) };
        Settings::set("qos_nla_bk", "");
        let nla_after = reg::read_string(reg::Hive::Hklm, k, "Do not use NLA");
        t.check("QoS test leaves the NLA switch as it was", nla_after == nla_before, format!("{nla_before:?} -> {nla_after:?}"));
    }
    // 4. timer hold and release
    let before = crate::boost::timer_resolution().2;
    let held = crate::boost::hold_timer(true);
    let during = crate::boost::timer_resolution().2;
    crate::boost::hold_timer(false);
    t.check("timer can be held at the finest step", held.is_some() && during <= before, format!("{before} ms -> {during} ms"));
    // 5. game settings preset writer on a copy
    let dir = core::data_sub("selftest");
    let f = dir.join("GameUserSettings.ini");
    let _ = std::fs::write(&f, "[ScalabilityGroups]\r\nsg.ShadowQuality=3\r\n");
    let txt = crate::boost::ini_set(&std::fs::read_to_string(&f).unwrap_or_default(), "ScalabilityGroups", &[("sg.ShadowQuality", "0")]);
    t.check("ini preset writer", txt.contains("sg.ShadowQuality=0") && !txt.contains("=3"), "");
    let _ = std::fs::remove_dir_all(&dir);
    // 6. clean engine on a sandbox folder
    let cd = core::data_sub("selftest-clean");
    let _ = std::fs::write(cd.join("a.tmp"), vec![0u8; 4096]);
    let job = crate::clean::Job::new();
    let freed = crate::clean::del_many(&[cd.to_string_lossy().to_string()], 0, &job).ok().unwrap_or(0);
    t.check("clean engine deletes only inside its folder", freed == 4096 && cd.exists(), format!("{freed} bytes"));
    let _ = std::fs::remove_dir_all(&cd);
    // tidy up
    let _ = reg::delete_key(reg::Hive::Hkcu, r"Software\InFerNoxC\IXC-Ignite-Test");
    let _ = Settings::write_raw(&settings_before);
    Settings::reload();
    t.check("settings file restored", Settings::raw_text() == settings_before, "");
    let r = format!("{} {} functional test: {} passed, {} failed\r\n{}", core::NAME, core::VERSION, t.passes, t.fails, t.out);
    (r, t.fails)
}

/// `--cleanmachine`: for a throw-away test machine only (needs IXC_CLEAN_MACHINE=1).
/// Turns on every Smart Tune setting, disables every listed service and changes every taskbar item,
/// then resets them all, and checks that Windows holds exactly the values it had before.
pub fn run_clean_machine() -> (String, usize) {
    let mut t = T::new();
    if std::env::var("IXC_CLEAN_MACHINE").ok().as_deref() != Some("1") {
        t.check("guard", false, "This test changes Windows. It only runs with IXC_CLEAN_MACHINE=1 on a throw-away machine.");
        let r = t.out.clone();
        return (r, t.fails);
    }
    let hw = crate::hw::HardwareInfo::read();
    let tw = crate::tune::build(&hw, crate::tune::is_laptop());
    let snap = |tw: &[crate::tune::Tweak]| -> Vec<(String, Option<reg::Val>)> { tw.iter().flat_map(|x| x.entries().iter().map(|e| (format!("{} {}", x.id, e.path()), e.read()))).collect() };
    let plan_before = crate::tune::active_plan().0;
    let reg_before = snap(&tw);
    let svc_before: Vec<(String, i64, bool)> = crate::debloat::catalog().into_iter().map(|s| (s.def.name.to_string(), s.start, s.delayed)).collect();
    let tb_before: Vec<(String, i64)> = crate::taskbar::ITEMS.iter().filter(|i| crate::taskbar::supported(i)).map(|i| (i.id.to_string(), crate::taskbar::current(i))).collect();

    // apply
    let (mut applied, mut stuck) = (0, 0);
    for x in tw.iter().filter(|x| x.skip.is_none() && !x.is_on()) {
        applied += 1;
        match crate::tune::apply_one(x, "clean-machine test") {
            Ok(true) => stuck += 1,
            Ok(false) => t.check(&format!("tune {} sticks", x.id), true, "Windows changed it back (informational)"),
            Err(e) => t.check(&format!("tune {} applies", x.id), false, e),
        }
    }
    t.check("Smart Tune: settings turned on", applied == 0 || stuck > 0, format!("{stuck} of {applied} held"));
    let mut svc_n = 0;
    for s in crate::debloat::catalog().into_iter().filter(|s| s.exists && s.start != 4) {
        if crate::debloat::disable(&s).is_ok() {
            svc_n += 1;
        }
    }
    t.check("services disabled", true, format!("{svc_n} service(s)"));
    let mut tb_n = 0;
    for i in crate::taskbar::ITEMS.iter().filter(|i| crate::taskbar::supported(i) && !i.auto_hide) {
        let cur = crate::taskbar::current(i);
        if let Some(v) = i.values.iter().find(|v| **v != cur) {
            if crate::taskbar::set(i, *v).is_ok() {
                tb_n += 1;
            }
        }
    }
    t.check("taskbar items changed", true, format!("{tb_n} item(s)"));

    // reset everything the same way the app's Reset buttons do
    let mut reverted = 0;
    for x in &tw {
        match crate::tune::revert_one(x, "clean-machine test") {
            Ok(true) => reverted += 1,
            Ok(false) => {}
            Err(e) => t.check(&format!("tune {} reverts", x.id), false, e),
        }
    }
    t.check("Smart Tune: settings reset", true, format!("{reverted} reset"));
    t.check("services restored", true, format!("{} put back", crate::debloat::restore_all()));
    t.check("taskbar reset", true, format!("{} put back", crate::taskbar::reset_all()));

    // compare
    let reg_after = snap(&tw);
    let diff: Vec<String> = reg_before.iter().zip(reg_after.iter()).filter(|(a, b)| a.1 != b.1).map(|(a, b)| format!("{}: {:?} -> {:?}", a.0, a.1, b.1)).collect();
    t.check("registry identical to before", diff.is_empty(), if diff.is_empty() { format!("{} values compared", reg_before.len()) } else { diff.join(" | ") });
    let svc_after: Vec<(String, i64, bool)> = crate::debloat::catalog().into_iter().map(|s| (s.def.name.to_string(), s.start, s.delayed)).collect();
    let sd: Vec<String> = svc_before.iter().zip(svc_after.iter()).filter(|(a, b)| a != b).map(|(a, b)| format!("{} {}->{}", a.0, a.1, b.1)).collect();
    t.check("services identical to before", sd.is_empty(), if sd.is_empty() { format!("{} services compared", svc_before.len()) } else { sd.join(", ") });
    let tb_after: Vec<(String, i64)> = crate::taskbar::ITEMS.iter().filter(|i| crate::taskbar::supported(i)).map(|i| (i.id.to_string(), crate::taskbar::current(i))).collect();
    let td: Vec<String> = tb_before.iter().zip(tb_after.iter()).filter(|(a, b)| a != b).map(|(a, b)| format!("{} {}->{}", a.0, a.1, b.1)).collect();
    t.check("taskbar identical to before", td.is_empty(), if td.is_empty() { format!("{} items compared", tb_before.len()) } else { td.join(", ") });
    let plan_after = crate::tune::active_plan().0;
    t.check("power plan identical to before", plan_before == plan_after, format!("{plan_before} / {plan_after}"));
    let r = format!("{}\r\nRESULT  {} passed, {} failed\r\n", t.out, t.passes, t.fails);
    (r, t.fails)
}
