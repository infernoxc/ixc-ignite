//! Small Windows operations used by several pages: processes by name, priority, closing apps,
//! releasing standby memory, services (through the Service Control Manager) and the display mode.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prio {
    Idle,
    BelowNormal,
    Normal,
    AboveNormal,
    High,
    Realtime,
    Unknown,
}

impl Prio {
    pub fn name(&self) -> &'static str {
        match self {
            Prio::Idle => "Idle",
            Prio::BelowNormal => "BelowNormal",
            Prio::Normal => "Normal",
            Prio::AboveNormal => "AboveNormal",
            Prio::High => "High",
            Prio::Realtime => "RealTime",
            Prio::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SvcState {
    Missing,
    Stopped,
    Running,
    Pending,
}

/// Start types as Windows stores them: 2 Automatic, 3 Manual, 4 Disabled (0/1 are drivers).
#[derive(Debug, Clone)]
pub struct SvcInfo {
    pub name: String,
    pub display: String,
    pub state: SvcState,
    pub start: u32,
    pub delayed: bool,
}

pub fn start_name(start: u32, delayed: bool) -> &'static str {
    match (start, delayed) {
        (2, true) => "Automatic (delayed)",
        (2, false) => "Automatic",
        (3, _) => "Manual",
        (4, _) => "Disabled",
        (0, _) => "Boot",
        (1, _) => "System",
        _ => "Unknown",
    }
}

fn strip_exe(n: &str) -> &str {
    if n.len() > 4 && n[n.len() - 4..].eq_ignore_ascii_case(".exe") { &n[..n.len() - 4] } else { n }
}

/// Same rule as .NET Process.GetProcessesByName: name without .exe, case-insensitive.
pub fn name_matches(exe_file: &str, wanted: &str) -> bool {
    strip_exe(exe_file).eq_ignore_ascii_case(strip_exe(wanted))
}

#[cfg(windows)]
mod imp {
    use super::*;
    use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, LUID, WPARAM};
    use windows::Win32::Security::{AdjustTokenPrivileges, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY};
    use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::*;
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE};
    use windows::core::{BOOL, HSTRING, PWSTR};

    /// (pid, exe file name) of every process.
    pub fn snapshot() -> Vec<(u32, String)> {
        let mut out = vec![];
        unsafe {
            let Ok(h) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
            let mut e = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            if Process32FirstW(h, &mut e).is_ok() {
                loop {
                    let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
                    out.push((e.th32ProcessID, String::from_utf16_lossy(&e.szExeFile[..n])));
                    if Process32NextW(h, &mut e).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(h);
        }
        out
    }

    pub fn pids_by_name(name: &str) -> Vec<u32> {
        snapshot().into_iter().filter(|(p, n)| *p != 0 && name_matches(n, name)).map(|(p, _)| p).collect()
    }

    pub fn alive(pid: u32) -> bool {
        unsafe {
            let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, false, pid) else { return false };
            let r = WaitForSingleObject(h, 0);
            let _ = CloseHandle(h);
            r.0 != 0 // WAIT_OBJECT_0 = exited
        }
    }

    pub fn proc_path(pid: u32) -> Option<String> {
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut buf = [0u16; 1024];
            let mut n = buf.len() as u32;
            let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n);
            let _ = CloseHandle(h);
            r.ok()?;
            Some(String::from_utf16_lossy(&buf[..n as usize]))
        }
    }

    /// (private bytes, working set) of one process.
    pub fn proc_memory(pid: u32) -> Option<(u64, u64)> {
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut c = PROCESS_MEMORY_COUNTERS_EX { cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
            let r = GetProcessMemoryInfo(h, &mut c as *mut _ as *mut _, c.cb);
            let _ = CloseHandle(h);
            r.ok()?;
            Some((c.PrivateUsage as u64, c.WorkingSetSize as u64))
        }
    }

    fn to_class(p: Prio) -> PROCESS_CREATION_FLAGS {
        match p {
            Prio::Idle => IDLE_PRIORITY_CLASS,
            Prio::BelowNormal => BELOW_NORMAL_PRIORITY_CLASS,
            Prio::AboveNormal => ABOVE_NORMAL_PRIORITY_CLASS,
            Prio::High => HIGH_PRIORITY_CLASS,
            Prio::Realtime => REALTIME_PRIORITY_CLASS,
            _ => NORMAL_PRIORITY_CLASS,
        }
    }

    pub fn get_priority(pid: u32) -> Prio {
        unsafe {
            let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return Prio::Unknown };
            let c = GetPriorityClass(h);
            let _ = CloseHandle(h);
            match c {
                x if x == IDLE_PRIORITY_CLASS.0 => Prio::Idle,
                x if x == BELOW_NORMAL_PRIORITY_CLASS.0 => Prio::BelowNormal,
                x if x == NORMAL_PRIORITY_CLASS.0 => Prio::Normal,
                x if x == ABOVE_NORMAL_PRIORITY_CLASS.0 => Prio::AboveNormal,
                x if x == HIGH_PRIORITY_CLASS.0 => Prio::High,
                x if x == REALTIME_PRIORITY_CLASS.0 => Prio::Realtime,
                _ => Prio::Unknown,
            }
        }
    }

    /// Sets the priority class and returns what Windows reports afterwards.
    pub fn set_priority(pid: u32, p: Prio) -> Prio {
        unsafe {
            if let Ok(h) = OpenProcess(PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                let _ = SetPriorityClass(h, to_class(p));
                let _ = CloseHandle(h);
            }
        }
        get_priority(pid)
    }

    unsafe extern "system" fn close_cb(h: HWND, l: LPARAM) -> BOOL {
        let pids = unsafe { &*(l.0 as *const Vec<u32>) };
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
        if pids.contains(&pid) && unsafe { IsWindowVisible(h) }.as_bool() {
            let _ = unsafe { PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
        BOOL(1)
    }

    /// Politely asks the visible windows of these processes to close (like closing them yourself).
    pub fn ask_close(pids: &[u32]) {
        let v: Vec<u32> = pids.to_vec();
        unsafe {
            let _ = EnumWindows(Some(close_cb), LPARAM(&v as *const _ as isize));
        }
    }

    pub fn kill(pid: u32) -> bool {
        unsafe {
            let Ok(h) = OpenProcess(PROCESS_TERMINATE, false, pid) else { return false };
            let r = TerminateProcess(h, 1).is_ok();
            let _ = CloseHandle(h);
            r
        }
    }

    pub fn enable_privilege(name: &str) -> bool {
        unsafe {
            let mut t = HANDLE::default();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut t).is_err() {
                return false;
            }
            let mut luid = LUID::default();
            let mut ok = LookupPrivilegeValueW(None, &HSTRING::from(name), &mut luid).is_ok();
            if ok {
                let mut tp = TOKEN_PRIVILEGES { PrivilegeCount: 1, ..Default::default() };
                tp.Privileges[0].Luid = luid;
                tp.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
                ok = AdjustTokenPrivileges(t, false, Some(&tp), 0, None, None).is_ok();
            }
            let _ = CloseHandle(t);
            ok
        }
    }

    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn NtSetSystemInformation(class: i32, info: *mut core::ffi::c_void, len: u32) -> i32;
    }

    /// SystemMemoryListInformation (80). 4 = purge the standby list. Returns NTSTATUS (0 = ok).
    pub fn memory_command(cmd: i32) -> i32 {
        enable_privilege("SeProfileSingleProcessPrivilege");
        let mut c = cmd;
        unsafe { NtSetSystemInformation(80, &mut c as *mut i32 as *mut _, 4) }
    }

    // ------------------------------------------------------------------ services
    pub mod svc {
        use super::super::{SvcInfo, SvcState};
        use windows::Win32::System::Services::*;
        use windows::core::{HSTRING, PCWSTR, PWSTR};

        struct H(SC_HANDLE);
        impl Drop for H {
            fn drop(&mut self) {
                if !self.0.is_invalid() {
                    unsafe {
                        let _ = CloseServiceHandle(self.0);
                    }
                }
            }
        }

        fn scm(access: u32) -> Option<H> {
            unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), access).ok().map(H) }
        }
        fn open(name: &str, access: u32) -> Option<H> {
            let m = scm(SC_MANAGER_CONNECT)?;
            unsafe { OpenServiceW(m.0, &HSTRING::from(name), access).ok().map(H) }
        }

        pub fn state(name: &str) -> SvcState {
            let Some(h) = open(name, SERVICE_QUERY_STATUS) else { return SvcState::Missing };
            let mut st = SERVICE_STATUS::default();
            if unsafe { QueryServiceStatus(h.0, &mut st) }.is_err() {
                return SvcState::Missing;
            }
            match st.dwCurrentState {
                SERVICE_RUNNING => SvcState::Running,
                SERVICE_STOPPED => SvcState::Stopped,
                _ => SvcState::Pending,
            }
        }

        pub fn exists(name: &str) -> bool {
            state(name) != SvcState::Missing
        }
        pub fn running(name: &str) -> bool {
            state(name) == SvcState::Running
        }

        fn wait(name: &str, want: SvcState, ms: u64) -> bool {
            let t = std::time::Instant::now();
            loop {
                if state(name) == want {
                    return true;
                }
                if t.elapsed().as_millis() as u64 > ms {
                    return false;
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
        }

        /// Stops a service (and services that depend on it, like `net stop /y`). Waits up to `ms`.
        pub fn stop(name: &str, ms: u64) -> bool {
            if state(name) == SvcState::Stopped {
                return true;
            }
            for d in dependents(name) {
                if let Some(h) = open(&d, SERVICE_STOP) {
                    let mut st = SERVICE_STATUS::default();
                    unsafe {
                        let _ = ControlService(h.0, SERVICE_CONTROL_STOP, &mut st);
                    }
                }
            }
            let Some(h) = open(name, SERVICE_STOP | SERVICE_QUERY_STATUS) else { return false };
            let mut st = SERVICE_STATUS::default();
            unsafe {
                let _ = ControlService(h.0, SERVICE_CONTROL_STOP, &mut st);
            }
            wait(name, SvcState::Stopped, ms)
        }

        pub fn start(name: &str, ms: u64) -> bool {
            if state(name) == SvcState::Running {
                return true;
            }
            let Some(h) = open(name, SERVICE_START | SERVICE_QUERY_STATUS) else { return false };
            unsafe {
                let _ = StartServiceW(h.0, None);
            }
            wait(name, SvcState::Running, ms)
        }

        fn dependents(name: &str) -> Vec<String> {
            let Some(h) = open(name, SERVICE_ENUMERATE_DEPENDENTS) else { return vec![] };
            let mut need = 0u32;
            let mut count = 0u32;
            unsafe {
                let _ = EnumDependentServicesW(h.0, SERVICE_ACTIVE, None, 0, &mut need, &mut count);
                if need == 0 {
                    return vec![];
                }
                let mut buf = vec![0u8; need as usize + 64];
                let p = buf.as_mut_ptr() as *mut ENUM_SERVICE_STATUSW;
                if EnumDependentServicesW(h.0, SERVICE_ACTIVE, Some(p), need, &mut need, &mut count).is_err() {
                    return vec![];
                }
                std::slice::from_raw_parts(p, count as usize).iter().filter_map(|e| e.lpServiceName.to_string().ok()).collect()
            }
        }

        /// (start type, delayed) of one service.
        pub fn start_type(name: &str) -> Option<(u32, bool)> {
            let h = open(name, SERVICE_QUERY_CONFIG)?;
            unsafe {
                let mut need = 0u32;
                let _ = QueryServiceConfigW(h.0, None, 0, &mut need);
                let mut buf = vec![0u8; need.max(64) as usize];
                let p = buf.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW;
                QueryServiceConfigW(h.0, Some(p), buf.len() as u32, &mut need).ok()?;
                let start = (*p).dwStartType.0;
                let mut d = SERVICE_DELAYED_AUTO_START_INFO::default();
                let mut n2 = 0u32;
                let delayed = QueryServiceConfig2W(h.0, SERVICE_CONFIG_DELAYED_AUTO_START_INFO, Some(std::slice::from_raw_parts_mut(&mut d as *mut _ as *mut u8, std::mem::size_of::<SERVICE_DELAYED_AUTO_START_INFO>())), &mut n2).is_ok() && d.fDelayedAutostart.as_bool();
                Some((start, delayed))
            }
        }

        /// Changes the start type (2 auto, 3 manual, 4 disabled) and, for automatic, the delayed flag.
        pub fn set_start_type(name: &str, start: u32, delayed: bool) -> bool {
            let Some(h) = open(name, SERVICE_CHANGE_CONFIG | SERVICE_QUERY_CONFIG) else { return false };
            unsafe {
                let ok = ChangeServiceConfigW(h.0, ENUM_SERVICE_TYPE(SERVICE_NO_CHANGE), SERVICE_START_TYPE(start), SERVICE_ERROR(SERVICE_NO_CHANGE), PCWSTR::null(), PCWSTR::null(), None, PCWSTR::null(), PCWSTR::null(), PCWSTR::null(), PCWSTR::null()).is_ok();
                if ok && start == 2 {
                    let mut d = SERVICE_DELAYED_AUTO_START_INFO { fDelayedAutostart: delayed.into() };
                    let _ = ChangeServiceConfig2W(h.0, SERVICE_CONFIG_DELAYED_AUTO_START_INFO, Some(&mut d as *mut _ as *const _));
                }
            }
            start_type(name).map(|(s, d)| s == start && (start != 2 || d == delayed)).unwrap_or(false)
        }

        pub fn description(name: &str) -> String {
            let Some(h) = open(name, SERVICE_QUERY_CONFIG) else { return String::new() };
            unsafe {
                let mut need = 0u32;
                let _ = QueryServiceConfig2W(h.0, SERVICE_CONFIG_DESCRIPTION, None, &mut need);
                if need == 0 {
                    return String::new();
                }
                let mut buf = vec![0u8; need as usize];
                if QueryServiceConfig2W(h.0, SERVICE_CONFIG_DESCRIPTION, Some(&mut buf), &mut need).is_err() {
                    return String::new();
                }
                let d = &*(buf.as_ptr() as *const SERVICE_DESCRIPTIONW);
                if d.lpDescription.is_null() { String::new() } else { d.lpDescription.to_string().unwrap_or_default() }
            }
        }

        /// Every Win32 service with its display name, state and start type.
        pub fn list() -> Vec<SvcInfo> {
            let Some(m) = scm(SC_MANAGER_ENUMERATE_SERVICE) else { return vec![] };
            let mut out = vec![];
            unsafe {
                let mut need = 0u32;
                let mut count = 0u32;
                let mut resume = 0u32;
                let _ = EnumServicesStatusExW(m.0, SC_ENUM_PROCESS_INFO, SERVICE_WIN32, SERVICE_STATE_ALL, None, &mut need, &mut count, Some(&mut resume), PCWSTR::null());
                let mut buf = vec![0u8; need as usize + 4096];
                resume = 0;
                if EnumServicesStatusExW(m.0, SC_ENUM_PROCESS_INFO, SERVICE_WIN32, SERVICE_STATE_ALL, Some(&mut buf), &mut need, &mut count, Some(&mut resume), PCWSTR::null()).is_err() {
                    return out;
                }
                let items = std::slice::from_raw_parts(buf.as_ptr() as *const ENUM_SERVICE_STATUS_PROCESSW, count as usize);
                for e in items {
                    let name = e.lpServiceName.to_string().unwrap_or_default();
                    let display = e.lpDisplayName.to_string().unwrap_or_default();
                    let state = match e.ServiceStatusProcess.dwCurrentState {
                        SERVICE_RUNNING => SvcState::Running,
                        SERVICE_STOPPED => SvcState::Stopped,
                        _ => SvcState::Pending,
                    };
                    let (start, delayed) = start_type(&name).unwrap_or((3, false));
                    out.push(SvcInfo { name, display, state, start, delayed });
                }
            }
            let _ = PWSTR::null();
            out
        }
    }

    pub fn display_mode() -> Option<(u32, u32, u32, u32)> {
        use windows::Win32::Graphics::Gdi::{DEVMODEW, ENUM_CURRENT_SETTINGS, ENUM_DISPLAY_SETTINGS_MODE, EnumDisplaySettingsW};
        use windows::core::PCWSTR;
        unsafe {
            let mut d = DEVMODEW { dmSize: std::mem::size_of::<DEVMODEW>() as u16, ..Default::default() };
            if !EnumDisplaySettingsW(PCWSTR::null(), ENUM_CURRENT_SETTINGS, &mut d).as_bool() {
                return None;
            }
            let (w, h, hz) = (d.dmPelsWidth, d.dmPelsHeight, d.dmDisplayFrequency);
            let mut max = 0;
            for i in 0..400u32 {
                let mut m = DEVMODEW { dmSize: std::mem::size_of::<DEVMODEW>() as u16, ..Default::default() };
                if !EnumDisplaySettingsW(PCWSTR::null(), ENUM_DISPLAY_SETTINGS_MODE(i), &mut m).as_bool() {
                    break;
                }
                if m.dmPelsWidth == w && m.dmPelsHeight == h && m.dmDisplayFrequency > max {
                    max = m.dmDisplayFrequency;
                }
            }
            Some((w, h, hz, max))
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    pub fn snapshot() -> Vec<(u32, String)> {
        vec![]
    }
    pub fn pids_by_name(_: &str) -> Vec<u32> {
        vec![]
    }
    pub fn alive(_: u32) -> bool {
        false
    }
    pub fn proc_path(_: u32) -> Option<String> {
        None
    }
    pub fn proc_memory(_: u32) -> Option<(u64, u64)> {
        None
    }
    pub fn get_priority(_: u32) -> Prio {
        Prio::Unknown
    }
    pub fn set_priority(_: u32, _: Prio) -> Prio {
        Prio::Unknown
    }
    pub fn ask_close(_: &[u32]) {}
    pub fn kill(_: u32) -> bool {
        false
    }
    pub fn enable_privilege(_: &str) -> bool {
        false
    }
    pub fn memory_command(_: i32) -> i32 {
        -1
    }
    pub fn display_mode() -> Option<(u32, u32, u32, u32)> {
        None
    }
    pub mod svc {
        use super::super::{SvcInfo, SvcState};
        pub fn state(_: &str) -> SvcState {
            SvcState::Missing
        }
        pub fn exists(_: &str) -> bool {
            false
        }
        pub fn running(_: &str) -> bool {
            false
        }
        pub fn stop(_: &str, _: u64) -> bool {
            false
        }
        pub fn start(_: &str, _: u64) -> bool {
            false
        }
        pub fn start_type(_: &str) -> Option<(u32, bool)> {
            None
        }
        pub fn set_start_type(_: &str, _: u32, _: bool) -> bool {
            false
        }
        pub fn description(_: &str) -> String {
            String::new()
        }
        pub fn list() -> Vec<SvcInfo> {
            vec![]
        }
    }
}

pub use imp::*;

/// Is any process with one of these names running?
pub fn any_running(names: &[&str]) -> bool {
    let snap = snapshot();
    names.iter().any(|w| snap.iter().any(|(_, n)| name_matches(n, w)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_match_like_dotnet() {
        assert!(name_matches("Brave.exe", "brave"));
        assert!(name_matches("brave", "BRAVE.EXE"));
        assert!(!name_matches("brave2.exe", "brave"));
        assert_eq!(start_name(2, true), "Automatic (delayed)");
        assert_eq!(start_name(4, false), "Disabled");
    }
}
