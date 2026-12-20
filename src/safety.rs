//! Restore point before the first change, and "Reset everything this app changed" (port of Safety.cs).

use crate::core::{Settings, log_err, powershell, record};
use std::sync::atomic::{AtomicBool, Ordering};

/// A restore point exists for this run, or the person chose to go on without one.
static DONE: AtomicBool = AtomicBool::new(false);

/// "ask" (default): offer a restore point before the first tuning change of a session; "always"; "never".
/// Only tuning changes (Smart Tune, profiles, services, startup, debloat, page file, DNS) use it:
/// cleaning, Game Boost sessions, overlays, taskbar and app installs never do.
pub fn mode() -> String {
    let m = Settings::get("restore_mode", "");
    if m.is_empty() {
        return if Settings::get_bool("restore_auto", true) { "ask".into() } else { "never".into() };
    }
    m
}
pub fn set_mode(m: &str) {
    Settings::set("restore_mode", m);
}
pub fn auto() -> bool {
    mode() != "never"
}
/// True when a tuning change may go ahead without a restore-point step first.
pub fn ready() -> bool {
    DONE.load(Ordering::SeqCst) || mode() == "never"
}
pub fn mark_done() {
    DONE.store(true, Ordering::SeqCst);
}

/// Same PowerShell call as 1.x. Ok(message) when a usable restore point exists afterwards.
pub fn create_restore_point(name: &str) -> Result<String, String> {
    let name: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || " -_().".contains(*c)).collect();
    let script = format!(
        "$ErrorActionPreference='Stop'; try {{ Enable-ComputerRestore -Drive \"$env:SystemDrive\\\" -ErrorAction SilentlyContinue; $b=@(Get-ComputerRestorePoint).Count; $l=@(Get-ComputerRestorePoint | Select-Object -Last 1).SequenceNumber; Checkpoint-Computer -Description '{name}' -RestorePointType APPLICATION_INSTALL -WarningAction SilentlyContinue; $n=@(Get-ComputerRestorePoint | Select-Object -Last 1).SequenceNumber; if($n -ne $l){{'NEW'}} elseif($b -gt 0){{'RECENT'}} else {{'NONE'}} }} catch {{ 'ERR ' + $_.Exception.Message }}"
    );
    let r = powershell(&script, 180_000);
    let o = r.out.trim();
    if o.ends_with("NEW") {
        mark_done();
        record("Restore point created");
        return Ok("Restore point created.".into());
    }
    if o.ends_with("RECENT") {
        mark_done();
        return Ok("Windows already has a recent restore point, so it did not add another.".into());
    }
    if r.timed_out {
        return Err("Could not make a restore point: Windows took more than 3 minutes.".into());
    }
    Err(format!("Could not make a restore point{}", o.rsplit("ERR ").next().filter(|_| o.contains("ERR ")).map(|e| format!(": {e}")).unwrap_or_else(|| ".".into())))
}

/// Puts back every Windows change this app made, in a safe order. One line per area.
pub fn reset_everything(hw: &crate::hw::HardwareInfo) -> Vec<String> {
    let mut done = vec![];
    let mut step = |name: &str, f: &mut dyn FnMut() -> String| {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(&mut *f));
        match r {
            Ok(s) => done.push(format!("{name}: {s}")),
            Err(_) => {
                log_err("reset all", name);
                done.push(format!("{name}: FAILED"));
            }
        }
    };
    step("Smart Tune", &mut || {
        let (mut n, mut bad) = (0, 0);
        for t in crate::tune::build(hw, crate::tune::is_laptop()) {
            if !t.app_set() {
                continue;
            }
            match t.off() {
                Ok(_) => n += 1,
                Err(e) => {
                    bad += 1;
                    log_err(&format!("reset {}", t.id), e);
                }
            }
        }
        format!("{n} setting(s) put back{}", if bad > 0 { format!(", {bad} failed") } else { String::new() })
    });
    step("App profiles", &mut || format!("{} program(s) put back", crate::profiles::reset_all()));
    step("Network priority", &mut || format!("{} game(s) put back", crate::boost::reset_qos()));
    step("Game settings presets", &mut || format!("{} file(s) put back", crate::boost::reset_all_presets()));
    step("Services", &mut || format!("{} restored", crate::debloat::restore_all()));
    step("Startup", &mut || format!("{} item(s) put back", crate::startup::reset_all()));
    step("Game overlays", &mut || format!("{} allowed again", crate::overlays::reset_all()));
    step("Taskbar", &mut || format!("{} setting(s) put back", crate::taskbar::reset_all()));
    step("DNS", &mut || {
        if !crate::dns::has_backup() {
            return "not changed by this app".into();
        }
        crate::dns::restore().map(|_| "put back".to_string()).unwrap_or_else(|e| e)
    });
    step("Virtual memory", &mut || {
        if Settings::get("pagefile_backup", "").is_empty() {
            return "not changed by this app".into();
        }
        crate::pagefile::undo().map(|_| "put back (restart to apply)".to_string()).unwrap_or_else(|e| e)
    });
    record(format!("Reset everything: {}", done.join("; ")));
    done
}
