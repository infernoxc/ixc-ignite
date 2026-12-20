//! Running programs (name, path, pid, CPU and memory), shared by several pages.

#[derive(Debug, Clone, Default)]
pub struct Proc {
    pub pid: u32,
    /// file name with .exe, e.g. "TslGame.exe"
    pub exe: String,
    pub path: String,
    pub cpu: f32,
    pub mem_bytes: u64,
}

#[cfg(windows)]
mod imp {
    use super::Proc;
    use std::sync::{Mutex, OnceLock};
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System, UpdateKind};

    fn sys() -> &'static Mutex<Option<System>> {
        static S: OnceLock<Mutex<Option<System>>> = OnceLock::new();
        S.get_or_init(|| Mutex::new(System::new_with_specifics(RefreshKind::nothing()).ok()))
    }

    /// A fresh list. CPU percentages compare with the previous call (0 on the first call).
    pub fn list() -> Vec<Proc> {
        let Ok(mut g) = sys().lock() else { return vec![] };
        let Some(s) = g.as_mut() else { return vec![] };
        s.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_cpu().with_memory().with_exe(UpdateKind::OnlyIfNotSet));
        let cores = s.cpus().len().max(1) as f32;
        let n = std::thread::available_parallelism().map(|x| x.get() as f32).unwrap_or(cores);
        s.processes()
            .values()
            .map(|p| {
                let name = p.name().to_string_lossy().to_string();
                let exe = if name.to_lowercase().ends_with(".exe") || name.is_empty() { name } else { format!("{name}.exe") };
                Proc {
                    pid: p.pid().as_u32(),
                    exe,
                    path: p.exe().map(|e| e.to_string_lossy().to_string()).unwrap_or_default(),
                    cpu: p.cpu_usage() / n,
                    mem_bytes: p.memory(),
                }
            })
            .collect()
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn list() -> Vec<super::Proc> {
        vec![]
    }
}

pub use imp::list;

pub fn running_names() -> std::collections::HashSet<String> {
    list().into_iter().map(|p| p.exe.to_lowercase()).collect()
}

pub fn is_running(exe: &str) -> bool {
    let e = exe.to_lowercase();
    let e = if e.ends_with(".exe") { e } else { format!("{e}.exe") };
    running_names().contains(&e)
}
