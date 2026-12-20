//! Taskbar (port of TaskbarKit in Feature_Taskbar.cs). Same HKCU values Windows Settings writes;
//! the original of each is saved once as `tb0|<id>` (`none` = the value was not there).

use crate::core::{Settings, log_err, record};
use crate::core::reg::{self, Hive, Val};

#[derive(Debug, Clone)]
pub struct TbItem {
    pub id: &'static str,
    pub group: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub sub: &'static str,
    pub name: &'static str,
    pub default: i64,
    pub min_build: u32,
    pub labels: &'static [&'static str],
    pub values: &'static [i64],
    pub auto_hide: bool,
}

const ADV: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const THEMES: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const OFF_ON: &[&str] = &["Off", "On"];
const B01: &[i64] = &[0, 1];
const B012: &[i64] = &[0, 1, 2];

macro_rules! item {
    ($id:expr, $g:expr, $t:expr, $d:expr, $sub:expr, $n:expr, $def:expr, $mb:expr, $l:expr, $v:expr) => {
        TbItem { id: $id, group: $g, title: $t, detail: $d, sub: $sub, name: $n, default: $def, min_build: $mb, labels: $l, values: $v, auto_hide: false }
    };
}

pub const ITEMS: &[TbItem] = &[
    item!("align", "Layout", "Icon position", "Where Start and your app icons sit.", ADV, "TaskbarAl", 1, 22000, &["Left", "Centre"], B01),
    item!("search", "Layout", "Search", "The search box next to Start.", r"Software\Microsoft\Windows\CurrentVersion\Search", "SearchboxTaskbarMode", 2, 0, &["Hidden", "Icon only", "Search box"], B012),
    item!("taskview", "Layout", "Task view button", "The button that shows all open windows and desktops.", ADV, "ShowTaskViewButton", 1, 0, &["Hide", "Show"], B01),
    TbItem { id: "autohide", group: "Layout", title: "Hide the taskbar automatically", detail: "It slides away until you move the pointer to the screen edge.", sub: "", name: "", default: 0, min_build: 0, labels: OFF_ON, values: B01, auto_hide: true },
    item!("combine", "Buttons", "Group the buttons of one app", "Whether several windows of an app share one button.", ADV, "TaskbarGlomLevel", 0, 22621, &["Always", "When full", "Never"], B012),
    item!("badges", "Buttons", "Unread badges on buttons", "The small counters, for example on chat apps.", ADV, "TaskbarBadges", 1, 0, OFF_ON, B01),
    item!("flash", "Buttons", "Flashing buttons", "An app may flash its button to ask for attention.", ADV, "TaskbarFlashing", 1, 22000, OFF_ON, B01),
    item!("endtask", "Buttons", "End task in the right-click menu", "Close a frozen app straight from its taskbar button.", r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings", "TaskbarEndTask", 0, 22631, OFF_ON, B01),
    item!("seconds", "Clock and corner", "Seconds in the clock", "Shows 12:30:45 instead of 12:30. Uses a little more power.", ADV, "ShowSecondsInSystemClock", 0, 22621, OFF_ON, B01),
    item!("desktopcorner", "Clock and corner", "Show desktop corner", "Click the far corner of the taskbar to see the desktop.", ADV, "TaskbarSd", 1, 22000, OFF_ON, B01),
    item!("monitors", "Second screen", "Taskbar on every screen", "A taskbar on your other monitors too.", ADV, "MMTaskbarEnabled", 1, 0, &["Main only", "Every screen"], B01),
    item!("monitorapps", "Second screen", "Where app buttons appear", "With a taskbar on every screen.", ADV, "MMTaskbarMode", 0, 0, &["All taskbars", "Main and its screen", "Its screen only"], B012),
    item!("colour", "Colour", "Taskbar and Start colour", "Windows mode: changes the taskbar and Start, not your apps.", THEMES, "SystemUsesLightTheme", 1, 0, &["Dark", "Light"], B01),
    item!("accent", "Colour", "Accent colour on the taskbar", "Paints the taskbar in your Windows accent colour. Needs the dark colour.", THEMES, "ColorPrevalence", 0, 0, OFF_ON, B01),
];

pub const STYLES: &[(&str, &str)] = &[
    ("Windows 11", "align=1 search=2 taskview=1 combine=0 badges=1 flash=1 seconds=0 desktopcorner=1 autohide=0"),
    ("Classic", "align=0 search=1 taskview=1 combine=2 badges=1 flash=1 seconds=1 desktopcorner=1 autohide=0"),
    ("Clean", "align=1 search=0 taskview=0 combine=0 badges=0 flash=1 seconds=0 desktopcorner=1"),
    ("Gaming", "align=0 search=0 taskview=0 combine=1 badges=0 flash=0 endtask=1"),
];

pub fn style_text(name: &str) -> &'static str {
    match name {
        "Windows 11" => "Centred icons, search box, one button per app: how Windows 11 comes.",
        "Classic" => "Icons on the left, a button for every window, clock with seconds.",
        "Clean" => "Centred and quiet: no search, no Task view, no badges.",
        _ => "Left, no search or Task view, nothing flashing during a match, End task on right-click.",
    }
}

pub fn style_values(name: &str) -> Vec<(&'static str, i64)> {
    STYLES
        .iter()
        .find(|s| s.0 == name)
        .map(|s| s.1.split(' ').filter_map(|p| p.split_once('=')).filter_map(|(k, v)| Some((ITEMS.iter().find(|i| i.id == k)?.id, v.parse().ok()?))).collect())
        .unwrap_or_default()
}

pub fn get(id: &str) -> &'static TbItem {
    ITEMS.iter().find(|i| i.id == id).expect("taskbar item")
}

pub fn supported(i: &TbItem) -> bool {
    i.min_build == 0 || crate::win::os_build() >= i.min_build
}

#[cfg(windows)]
mod bar {
    use windows::Win32::UI::Shell::{APPBARDATA, SHAppBarMessage};
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    use windows::core::w;
    fn data() -> APPBARDATA {
        APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, hWnd: unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }.unwrap_or_default(), ..Default::default() }
    }
    pub fn read() -> i64 {
        let mut d = data();
        if unsafe { SHAppBarMessage(4, &mut d) } & 1 != 0 { 1 } else { 0 } // ABM_GETSTATE, ABS_AUTOHIDE
    }
    pub fn write(on: i64) {
        let mut d = data();
        let state = unsafe { SHAppBarMessage(4, &mut d) };
        d.lParam = windows::Win32::Foundation::LPARAM(if on == 1 { state | 1 } else { state & !1 } as isize);
        unsafe { SHAppBarMessage(10, &mut d) }; // ABM_SETSTATE
    }
    pub fn tray_exists() -> bool {
        unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }.map(|h| !h.is_invalid()).unwrap_or(false)
    }
    pub fn notify() {
        use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE};
        for what in ["TraySettings", "ImmersiveColorSet"] {
            let s: Vec<u16> = what.encode_utf16().chain(std::iter::once(0)).collect();
            unsafe {
                let _ = SendMessageTimeoutW(HWND(0xFFFF as _), WM_SETTINGCHANGE, WPARAM(0), LPARAM(s.as_ptr() as isize), SMTO_ABORTIFHUNG, 2000, None);
            }
        }
    }
}
#[cfg(not(windows))]
mod bar {
    pub fn read() -> i64 {
        0
    }
    pub fn write(_: i64) {}
    pub fn tray_exists() -> bool {
        false
    }
    pub fn notify() {}
}

pub use bar::notify;

pub fn stored(i: &TbItem) -> Option<i64> {
    if i.auto_hide {
        return Some(bar::read());
    }
    match reg::read(Hive::Hkcu, i.sub, i.name) {
        Some(Val::Dword(d)) => Some(d as i32 as i64),
        _ => None,
    }
}

pub fn current(i: &TbItem) -> i64 {
    stored(i).unwrap_or(i.default)
}

fn backup_key(i: &TbItem) -> String {
    format!("tb0|{}", i.id)
}

pub fn changed(i: &TbItem) -> bool {
    !Settings::get(&backup_key(i), "").is_empty()
}

fn put(i: &TbItem, v: Option<i64>) -> std::io::Result<()> {
    if i.auto_hide {
        bar::write(v.unwrap_or(0));
        return Ok(());
    }
    match v {
        Some(x) => reg::write(Hive::Hkcu, i.sub, i.name, &Val::Dword(x as u32)),
        None => reg::delete(Hive::Hkcu, i.sub, i.name),
    }
}

pub fn label(i: &TbItem, v: i64) -> String {
    i.values.iter().position(|x| *x == v).map(|p| i.labels[p].to_string()).unwrap_or_else(|| v.to_string())
}

pub fn set(i: &TbItem, value: i64) -> Result<(), String> {
    if !changed(i) {
        Settings::set(&backup_key(i), &stored(i).map(|v| v.to_string()).unwrap_or_else(|| "none".into()));
    }
    if let Err(e) = put(i, Some(value)) {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            return Err("Windows protects this setting on your version. Change it in Settings > Personalisation > Taskbar.".into());
        }
        log_err(&format!("taskbar {}", i.id), &e);
        return Err(e.to_string());
    }
    if i.auto_hide {
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
    if current(i) != value {
        return Err("Windows did not keep the change.".into());
    }
    record(format!("Taskbar: {} = {}", i.title, label(i, value)));
    Ok(())
}

pub fn reset(i: &TbItem) -> bool {
    let was = Settings::get(&backup_key(i), "");
    if was.is_empty() {
        return false;
    }
    match put(i, was.parse().ok()) {
        Ok(_) => {
            Settings::set(&backup_key(i), "");
            record(format!("Taskbar: {} put back", i.title));
            true
        }
        Err(e) => {
            log_err(&format!("taskbar reset {}", i.id), e);
            false
        }
    }
}

pub fn reset_all() -> usize {
    let n = ITEMS.iter().filter(|i| reset(i)).count();
    if n > 0 {
        notify();
    }
    n
}

pub fn start_all_back() -> Option<String> {
    for root in ["ProgramW6432", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Ok(r) = std::env::var(root) {
            let f = format!(r"{r}\StartAllBack\StartAllBackCfg.exe");
            if std::path::Path::new(&f).exists() {
                return Some(f);
            }
        }
    }
    None
}

/// Restarts Windows Explorer in this session so taskbar changes show. True when the taskbar came back.
pub fn restart_explorer() -> bool {
    let me = std::process::id();
    let my_session = session_of(me);
    for p in crate::ops::pids_by_name("explorer") {
        if session_of(p) == my_session {
            crate::ops::kill(p);
        }
    }
    for _ in 0..32 {
        std::thread::sleep(std::time::Duration::from_millis(250));
        if bar::tray_exists() {
            return true;
        }
    }
    false
}

#[cfg(windows)]
fn session_of(pid: u32) -> u32 {
    let mut s = 0u32;
    unsafe {
        let _ = windows::Win32::System::RemoteDesktop::ProcessIdToSessionId(pid, &mut s);
    }
    s
}
#[cfg(not(windows))]
fn session_of(_: u32) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn taskbar_items_and_styles() {
        assert_eq!(ITEMS.len(), 14);
        let g = style_values("Gaming");
        assert!(g.contains(&("endtask", 1)) && g.contains(&("align", 0)));
        assert_eq!(style_values("Windows 11").len(), 9);
        assert_eq!(label(get("search"), 1), "Icon only");
        assert_eq!(label(get("search"), 7), "7");
    }
}

#[cfg(test)]
mod overlap_tests {
    /// Two pages must never own the same Windows value, or resetting one would undo the other.
    #[test]
    fn taskbar_items_do_not_share_values_with_smart_tune() {
        let tw = crate::tune::build(&crate::hw::HardwareInfo { ram_total_gb: 8.0, cores: 4, ..Default::default() }, false);
        for i in super::ITEMS {
            for t in &tw {
                for e in t.entries() {
                    assert!(!(e.sub.eq_ignore_ascii_case(i.sub) && e.name.eq_ignore_ascii_case(i.name)), "taskbar item {} and Smart Tune {} both change {}", i.id, t.id, i.name);
                }
            }
        }
    }
    #[test]
    fn smart_tune_settings_do_not_share_values() {
        let tw = crate::tune::build(&crate::hw::HardwareInfo { ram_total_gb: 8.0, cores: 4, ..Default::default() }, false);
        let mut seen = std::collections::HashMap::new();
        for t in &tw {
            for e in t.entries() {
                let k = format!("{}\\{}", e.sub.to_lowercase(), e.name.to_lowercase());
                if let Some(other) = seen.insert(k.clone(), t.id) {
                    assert_eq!(other, t.id, "Smart Tune {} and {} both change {}", other, t.id, k);
                }
            }
        }
    }
}
