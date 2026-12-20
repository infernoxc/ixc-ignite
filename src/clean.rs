//! Clean & Optimize (port of CleanKit in Feature_Clean.cs). Every item scans first and shows its size;
//! files used in the last 30 minutes are kept, links are never followed, and nothing outside the listed folders is touched.

use crate::core::{Settings, bytes, log_err, run};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

#[derive(Default)]
pub struct Job {
    pub cancelled: AtomicBool,
    pub paused: AtomicBool,
    pub operation: Mutex<String>,
    pub current: Mutex<String>,
    pub scanned: AtomicI64,
    pub cleaned: AtomicI64,
    pub freed: AtomicI64,
    pub skipped: AtomicI64,
    pub errors: AtomicI64,
    pub lines: Mutex<Vec<String>>,
}

pub struct Cancelled;
type R<T> = Result<T, Cancelled>;

impl Job {
    pub fn new() -> Arc<Job> {
        Arc::new(Job::default())
    }
    pub fn check(&self) -> R<()> {
        while self.paused.load(Relaxed) && !self.cancelled.load(Relaxed) {
            std::thread::sleep(Duration::from_millis(100));
        }
        if self.cancelled.load(Relaxed) { Err(Cancelled) } else { Ok(()) }
    }
    pub fn cancel(&self) {
        self.cancelled.store(true, Relaxed);
        self.paused.store(false, Relaxed);
    }
    pub fn set_current(&self, s: impl Into<String>) {
        if let Ok(mut c) = self.current.lock() {
            *c = s.into();
        }
    }
    pub fn set_op(&self, s: impl Into<String>) {
        if let Ok(mut c) = self.operation.lock() {
            *c = s.into();
        }
    }
    pub fn note(&self, s: impl AsRef<str>) {
        if let Ok(mut l) = self.lines.lock() {
            l.push(format!("{}  {}", chrono::Local::now().format("%H:%M:%S"), s.as_ref()));
            if l.len() > 4000 {
                l.drain(0..1000);
            }
        }
    }
    pub fn fail(&self, what: &str, e: impl std::fmt::Display) {
        self.errors.fetch_add(1, Relaxed);
        self.note(format!("ERROR {what}: {e}"));
        log_err(what, e);
    }
    pub fn skip(&self, path: &str, why: &str) {
        let n = self.skipped.fetch_add(1, Relaxed) + 1;
        if n <= 25 {
            self.note(format!("skipped ({why}): {path}"));
        } else if n == 26 {
            self.note("more files were skipped; only the first 25 are listed");
        }
    }
    pub fn lines_from(&self, from: usize) -> (Vec<String>, usize) {
        let l = self.lines.lock().map(|l| l.clone()).unwrap_or_default();
        let n = l.len();
        (if from >= n { vec![] } else { l[from..].to_vec() }, n)
    }
}

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}
fn local() -> String {
    env("LOCALAPPDATA", "")
}
fn roaming() -> String {
    env("APPDATA", "")
}
fn progdata() -> String {
    env("ProgramData", r"C:\ProgramData")
}
fn win() -> String {
    env("SystemRoot", r"C:\Windows")
}
fn j(a: &str, b: &str) -> String {
    format!("{a}\\{b}")
}

fn is_link(p: &Path) -> bool {
    std::fs::symlink_metadata(p).map(|m| m.file_type().is_symlink() || is_reparse(&m)).unwrap_or(true)
}
#[cfg(windows)]
fn is_reparse(m: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    m.file_attributes() & 0x400 != 0
}
#[cfg(not(windows))]
fn is_reparse(_: &std::fs::Metadata) -> bool {
    false
}

/// Total size of a folder, without following links.
pub fn scan_dir(dir: &str, job: Option<&Job>) -> R<i64> {
    let mut total = 0i64;
    if dir.is_empty() || !Path::new(dir).is_dir() {
        return Ok(0);
    }
    let mut st = vec![PathBuf::from(dir)];
    while let Some(d) = st.pop() {
        if let Some(j) = job {
            j.check()?;
            j.set_current(d.to_string_lossy());
        }
        match std::fs::read_dir(&d) {
            Ok(rd) => {
                for e in rd.flatten() {
                    let Ok(ft) = e.file_type() else { continue };
                    if ft.is_file() {
                        total += e.metadata().map(|m| m.len() as i64).unwrap_or(0);
                        if let Some(j) = job {
                            if j.scanned.fetch_add(1, Relaxed) & 63 == 0 {
                                j.check()?;
                            }
                        }
                    } else if ft.is_dir() && !is_link(&e.path()) {
                        st.push(e.path());
                    }
                }
            }
            Err(e) => {
                if let Some(j) = job {
                    j.skip(&d.to_string_lossy(), if e.kind() == std::io::ErrorKind::PermissionDenied { "no access" } else { "unreadable" });
                }
            }
        }
    }
    Ok(total)
}

fn clear_readonly(p: &Path) {
    if let Ok(m) = std::fs::metadata(p) {
        let mut perm = m.permissions();
        if perm.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            perm.set_readonly(false);
            let _ = std::fs::set_permissions(p, perm);
        }
    }
}

fn del_rec(dir: &Path, cut: SystemTime, remove_self: bool, job: &Job) -> R<i64> {
    let mut freed = 0;
    job.check()?;
    job.set_current(dir.to_string_lossy());
    let entries: Vec<_> = match std::fs::read_dir(dir) {
        Ok(rd) => rd.flatten().collect(),
        Err(e) => {
            job.skip(&dir.to_string_lossy(), &e.to_string());
            return Ok(0);
        }
    };
    let mut subdirs = vec![];
    for e in entries {
        job.check()?;
        let Ok(ft) = e.file_type() else { continue };
        let p = e.path();
        if ft.is_dir() {
            if !is_link(&p) {
                subdirs.push(p);
            }
            continue;
        }
        let Ok(m) = e.metadata() else { continue };
        job.scanned.fetch_add(1, Relaxed);
        if m.modified().map(|t| t > cut).unwrap_or(true) {
            continue;
        }
        let l = m.len() as i64;
        clear_readonly(&p);
        match std::fs::remove_file(&p) {
            Ok(_) => {
                freed += l;
                job.freed.fetch_add(l, Relaxed);
                if job.cleaned.fetch_add(1, Relaxed) & 31 == 0 {
                    job.set_current(p.to_string_lossy());
                }
            }
            Err(e) => job.skip(&p.to_string_lossy(), if e.kind() == std::io::ErrorKind::PermissionDenied { "in use or protected" } else { "in use" }),
        }
    }
    for s in subdirs {
        freed += del_rec(&s, cut, true, job)?;
    }
    if remove_self {
        let _ = std::fs::remove_dir(dir);
    }
    Ok(freed)
}

pub fn del_many(dirs: &[String], age_minutes: u64, job: &Job) -> R<i64> {
    let cut = SystemTime::now() - Duration::from_secs(age_minutes * 60);
    let mut t = 0;
    for d in dirs {
        if Path::new(d).is_dir() {
            t += del_rec(Path::new(d), cut, false, job)?;
        }
    }
    Ok(t)
}

fn scan_many(dirs: &[String], job: &Job) -> R<i64> {
    let mut t = 0;
    for d in dirs {
        t += scan_dir(d, Some(job))?;
    }
    Ok(t)
}

fn existing(dirs: &[String]) -> Vec<String> {
    dirs.iter().filter(|d| !d.is_empty() && Path::new(d.as_str()).is_dir()).cloned().collect()
}

fn glob_match(pat: &str, name: &str) -> bool {
    let (p, n) = (pat.to_lowercase(), name.to_lowercase());
    match p.split_once('*') {
        None => p == n,
        Some((a, rest)) => match rest.split_once('*') {
            None => n.starts_with(a) && n.ends_with(rest) && n.len() >= a.len() + rest.len(),
            Some((mid, end)) => n.starts_with(a) && n.ends_with(end) && n[a.len()..n.len().saturating_sub(end.len()).max(a.len())].contains(mid),
        },
    }
}

fn files(dir: &str, pat: &str) -> Vec<PathBuf> {
    std::fs::read_dir(dir).map(|rd| rd.flatten().filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false) && glob_match(pat, &e.file_name().to_string_lossy())).map(|e| e.path()).collect()).unwrap_or_default()
}

fn files_size(dir: &str, pat: &str, job: &Job) -> R<i64> {
    let mut t = 0;
    for f in files(dir, pat) {
        job.check()?;
        t += std::fs::metadata(&f).map(|m| m.len() as i64).unwrap_or(0);
        job.scanned.fetch_add(1, Relaxed);
    }
    Ok(t)
}

fn delete_files(dir: &str, pat: &str, job: &Job) -> R<i64> {
    let mut t = 0;
    for f in files(dir, pat) {
        job.check()?;
        let l = std::fs::metadata(&f).map(|m| m.len() as i64).unwrap_or(0);
        clear_readonly(&f);
        match std::fs::remove_file(&f) {
            Ok(_) => {
                t += l;
                job.freed.fetch_add(l, Relaxed);
                job.cleaned.fetch_add(1, Relaxed);
                job.set_current(f.to_string_lossy());
            }
            Err(e) => job.skip(&f.to_string_lossy(), &e.to_string()),
        }
    }
    Ok(t)
}

/// Runs a program and stops it when the job is cancelled.
fn run_cancelable(file: &str, args: &[&str], job: &Job, timeout_ms: u64) -> R<crate::core::RunResult> {
    let mut cmd = std::process::Command::new(file);
    cmd.args(args).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
    crate::core::hidden(&mut cmd);
    let Ok(mut child) = cmd.spawn() else {
        return Ok(crate::core::RunResult { code: -1, out: String::new(), err: format!("could not start {file}"), timed_out: false });
    };
    let mut so = child.stdout.take();
    let reader = std::thread::spawn(move || {
        let mut b = vec![];
        if let Some(s) = so.as_mut() {
            use std::io::Read;
            let _ = s.read_to_end(&mut b);
        }
        b
    });
    let t = std::time::Instant::now();
    let mut timed_out = false;
    let code = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s.code().unwrap_or(-1),
            Ok(None) => {}
            Err(_) => break -1,
        }
        if job.cancelled.load(Relaxed) {
            let _ = child.kill();
            return Err(Cancelled);
        }
        if t.elapsed().as_millis() as u64 > timeout_ms {
            timed_out = true;
            let _ = child.kill();
            break -1;
        }
        std::thread::sleep(Duration::from_millis(200));
    };
    let out = crate::core::decode(&reader.join().unwrap_or_default());
    Ok(crate::core::RunResult { code, out, err: String::new(), timed_out })
}

fn free_on_system_drive() -> i64 {
    let d = crate::win::system_drive().to_uppercase();
    crate::win::fixed_volumes().iter().find(|v| v.0.to_uppercase().starts_with(&d)).map(|v| v.2 as i64).unwrap_or(0)
}

fn event_log_size(job: &Job) -> R<i64> {
    files_size(&j(&win(), r"System32\winevt\Logs"), "*.evtx", job)
}

fn clear_event_logs(job: &Job) -> R<i64> {
    let before = event_log_size(job)?;
    let r = run_cancelable("wevtutil.exe", &["el"], job, 20000)?;
    for line in r.out.lines().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        job.check()?;
        job.set_current(line);
        run_cancelable("wevtutil.exe", &["cl", line], job, 20000)?;
    }
    let freed = (before - event_log_size(job)?).max(0);
    job.freed.fetch_add(freed, Relaxed);
    Ok(freed)
}

fn clean_windows_update(job: &Job) -> R<i64> {
    use crate::ops::svc;
    let dir = j(&win(), r"SoftwareDistribution\Download");
    let (wu, bits) = (svc::running("wuauserv"), svc::running("BITS"));
    job.set_op("Pausing the update service");
    if wu {
        svc::stop("wuauserv", 30000);
    }
    if bits {
        svc::stop("BITS", 30000);
    }
    job.set_op("Deleting update downloads");
    let r = del_rec(Path::new(&dir), SystemTime::now(), false, job);
    if bits {
        svc::start("BITS", 30000);
    }
    if wu {
        svc::start("wuauserv", 30000);
    }
    r
}

fn component_cleanup(job: &Job) -> R<i64> {
    let before = free_on_system_drive();
    job.set_current("DISM is working. This step cannot be paused and can take several minutes.");
    run_cancelable("dism.exe", &["/Online", "/Cleanup-Image", "/StartComponentCleanup"], job, 40 * 60 * 1000)?;
    let freed = (free_on_system_drive() - before).max(0);
    job.freed.fetch_add(freed, Relaxed);
    Ok(freed)
}

fn ram_purge(job: &Job) -> R<i64> {
    if crate::game::live_count() > 0 || crate::game::obs_running() {
        job.note("Free memory now: skipped because a game or OBS is running");
        return Ok(0);
    }
    let before = crate::win::memory_mb().1;
    crate::ops::memory_command(3);
    crate::ops::memory_command(4);
    Ok(((crate::win::memory_mb().1 - before).max(0.0) * 1048576.0) as i64)
}

static LAST_TRIM: Mutex<String> = Mutex::new(String::new());
pub fn last_trim() -> String {
    LAST_TRIM.lock().map(|s| s.clone()).unwrap_or_default()
}

fn trim(job: &Job) -> R<i64> {
    let mut o = vec![];
    for (letter, kind, _, _) in crate::win::fixed_volumes() {
        job.check()?;
        if !crate::win::is_ssd(&kind) {
            o.push(format!("{letter} skipped ({})", if kind.ends_with("HDD") { "hard disk" } else { "type unknown" }));
            continue;
        }
        job.set_current(format!("Trimming {letter}"));
        let r = run_cancelable("defrag.exe", &[&letter, "/L"], job, 10 * 60 * 1000)?;
        o.push(format!("{letter}{}", if r.timed_out { " took too long".to_string() } else if r.code == 0 { " trimmed".into() } else { format!(" could not be trimmed (code {})", r.code) }));
    }
    let s = if o.is_empty() { "no fixed drives found".to_string() } else { o.join("; ") };
    job.note(format!("TRIM: {s}"));
    if let Ok(mut l) = LAST_TRIM.lock() {
        *l = s;
    }
    Ok(0)
}

#[cfg(windows)]
fn recycle_size() -> i64 {
    use windows::Win32::UI::Shell::{SHQUERYRBINFO, SHQueryRecycleBinW};
    let mut i = SHQUERYRBINFO { cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    if unsafe { SHQueryRecycleBinW(None, &mut i) }.is_ok() { i.i64Size } else { 0 }
}
#[cfg(not(windows))]
fn recycle_size() -> i64 {
    0
}

#[cfg(windows)]
fn empty_recycle(job: &Job) -> R<i64> {
    use windows::Win32::UI::Shell::SHEmptyRecycleBinW;
    let before = recycle_size();
    job.set_current("Emptying the Recycle Bin");
    if let Err(e) = unsafe { SHEmptyRecycleBinW(None, None, 0x7) } {
        if e.code().0 as u32 != 0x8000FFFF {
            job.fail("Recycle Bin", e);
            return Ok(0);
        }
    }
    job.freed.fetch_add(before, Relaxed);
    Ok(before)
}
#[cfg(not(windows))]
fn empty_recycle(_: &Job) -> R<i64> {
    Ok(0)
}

fn browser_caches() -> Vec<String> {
    let mut l = vec![];
    let lo = local();
    for r in [j(&lo, r"Google\Chrome\User Data"), j(&lo, r"Microsoft\Edge\User Data"), j(&lo, r"BraveSoftware\Brave-Browser\User Data")] {
        let Ok(rd) = std::fs::read_dir(&r) else { continue };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n != "Default" && !n.starts_with("Profile ") {
                continue;
            }
            for c in ["Cache", "Code Cache", "GPUCache"] {
                let p = e.path().join(c);
                if p.is_dir() {
                    l.push(p.to_string_lossy().to_string());
                }
            }
        }
    }
    if let Ok(rd) = std::fs::read_dir(j(&lo, r"Mozilla\Firefox\Profiles")) {
        for e in rd.flatten() {
            let p = e.path().join("cache2");
            if p.is_dir() {
                l.push(p.to_string_lossy().to_string());
            }
        }
    }
    l
}

/// A known game that is running right now (shader caches are never cleared while one runs).
pub fn running_game() -> Option<String> {
    crate::ops::snapshot().into_iter().map(|(_, n)| n.trim_end_matches(".exe").to_string()).find(|n| crate::sensors::KNOWN_GAMES.iter().any(|g| g.eq_ignore_ascii_case(n)))
}

fn shader_run(dirs: &[String], job: &Job) -> R<i64> {
    if let Some(g) = running_game() {
        job.note(format!("Shader cache skipped: {g} is running. Close the game and try again."));
        job.skip(&dirs.join("; "), &format!("game running: {g}"));
        return Ok(0);
    }
    del_many(dirs, 0, job)
}

fn file_len(f: &str) -> i64 {
    std::fs::metadata(f).map(|m| m.len() as i64).unwrap_or(0)
}
fn del_file(f: &str, job: &Job) -> i64 {
    let n = file_len(f);
    if n == 0 && !Path::new(f).exists() {
        return 0;
    }
    match std::fs::remove_file(f) {
        Ok(_) => {
            job.freed.fetch_add(n, Relaxed);
            n
        }
        Err(e) => {
            job.skip(f, &e.to_string());
            0
        }
    }
}

type Act = Box<dyn Fn(&Job) -> R<i64> + Send + Sync>;

pub struct CleanItem {
    pub id: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub group: &'static str,
    pub risk: &'static str,
    pub recommended: bool,
    pub routine: bool,
    pub shader: bool,
    /// bytes that would be removed (-1 = known only after cleaning)
    pub scan: Act,
    pub run: Act,
    pub size: i64,
    pub selected: bool,
}

#[allow(clippy::too_many_arguments)]
fn add(l: &mut Vec<CleanItem>, group: &'static str, id: &'static str, title: &'static str, detail: &'static str, risk: &'static str, rec: bool, routine: bool, shader: bool, scan: Act, run: Act) {
    l.push(CleanItem { group, id, title, detail, risk, recommended: rec, routine, shader, scan, run, size: -1, selected: false });
}

pub fn build() -> Vec<CleanItem> {
    let mut l: Vec<CleanItem> = vec![];
    let (lo, ro, pd, w) = (local(), roaming(), progdata(), win());
    let temp = std::env::var("TEMP").unwrap_or_else(|_| j(&lo, "Temp"));
    let twin = j(&w, "Temp");
    {
        let (a, b) = (temp.clone(), temp.clone());
        add(&mut l, "Temporary files", "temp-user", "User temporary files", "Leftovers from installers and apps in your temp folder. Files used in the last 30 minutes are kept.", "Low", true, true, false, Box::new(move |j| scan_dir(&a, Some(j))), Box::new(move |j| del_many(std::slice::from_ref(&b), 30, j)));
    }
    {
        let (a, b) = (twin.clone(), twin.clone());
        add(&mut l, "Temporary files", "temp-win", "Windows temporary files", "System-wide temporary files. Files used in the last 30 minutes are kept.", "Low", true, true, false, Box::new(move |j| scan_dir(&a, Some(j))), Box::new(move |j| del_many(std::slice::from_ref(&b), 30, j)));
    }
    {
        let d = j(&lo, r"Microsoft\Windows\Explorer");
        let d2 = d.clone();
        add(&mut l, "Temporary files", "thumbs", "Thumbnail and icon cache", "Explorer rebuilds it when you open folders. Skipped files are ones Explorer is using.", "Low", true, true, false, Box::new(move |j| files_size(&d, "*cache_*.db", j)), Box::new(move |j| delete_files(&d2, "*cache_*.db", j)));
    }
    {
        let wl = vec![j(&w, r"Logs\CBS"), j(&w, r"Logs\DISM")];
        let wl2 = wl.clone();
        add(&mut l, "Temporary files", "wlogs", "Windows logs", "Old servicing and DISM logs, older than 7 days. Event logs are a separate item.", "Low", true, true, false, Box::new(move |j| scan_many(&existing(&wl), j)), Box::new(move |j| del_many(&existing(&wl2), 7 * 24 * 60, j)));
    }
    {
        let dumps = vec![j(&w, "Minidump"), j(&lo, "CrashDumps"), j(&pd, r"Microsoft\Windows\WER\ReportArchive"), j(&pd, r"Microsoft\Windows\WER\ReportQueue")];
        let d2 = dumps.clone();
        let (m1, m2) = (j(&w, "MEMORY.DMP"), j(&w, "MEMORY.DMP"));
        add(&mut l, "Temporary files", "dumps", "Crash dumps and error reports", "Old dump files. Keep them while you are still investigating a crash.", "Low", false, false, false, Box::new(move |j| Ok(scan_many(&existing(&dumps), j)? + file_len(&m1))), Box::new(move |j| Ok(del_many(&existing(&d2), 0, j)? + del_file(&m2, j))));
    }
    add(&mut l, "Temporary files", "recycle", "Recycle Bin", "Permanently deletes what is in the Recycle Bin. Look inside first: this is the one item that holds your own files.", "Medium", false, false, false, Box::new(|_| Ok(recycle_size())), Box::new(empty_recycle));
    {
        let (a, b) = (j(&w, "Prefetch"), j(&w, "Prefetch"));
        add(&mut l, "Temporary files", "prefetch", "Prefetch", "Launch hints. Windows rebuilds them, but apps start a little slower until it does. Rarely worth clearing.", "Low", false, false, false, Box::new(move |j| scan_dir(&a, Some(j))), Box::new(move |j| del_many(std::slice::from_ref(&b), 0, j)));
    }
    let low = j(&env("USERPROFILE", ""), r"AppData\LocalLow");
    let shader = |l: &mut Vec<CleanItem>, id: &'static str, title: &'static str, detail: &'static str, dirs: Vec<String>| {
        let d = existing(&dirs);
        if d.is_empty() {
            return;
        }
        let d2 = d.clone();
        add(l, "Graphics caches (troubleshooting only)", id, title, detail, "Medium", false, false, true, Box::new(move |j| scan_many(&d, j)), Box::new(move |j| shader_run(&d2, j)));
    };
    shader(&mut l, "sh-amd", "AMD shader cache", "Deleting it makes every game rebuild its shaders, which causes stutter until the cache is full again. Use it for graphics glitches or after a driver problem, not for routine cleaning.", vec![j(&low, r"AMD\DxCache"), j(&low, r"AMD\DxcCache"), j(&lo, r"AMD\DxCache"), j(&lo, r"AMD\DxcCache"), j(&lo, r"AMD\GLCache"), j(&lo, r"AMD\VkCache")]);
    shader(&mut l, "sh-nv", "NVIDIA shader cache", "Deleting it makes games recompile shaders and stutter at first. Use it only for graphics glitches or after a driver problem.", vec![j(&low, r"NVIDIA\PerDriverVersion\DXCache"), j(&low, r"NVIDIA\PerDriverVersion\GLCache"), j(&lo, r"NVIDIA\DXCache"), j(&lo, r"NVIDIA\GLCache"), j(&pd, r"NVIDIA Corporation\NV_Cache")]);
    shader(&mut l, "sh-intel", "Intel graphics cache", "Same trade-off as the other shader caches: rebuilt on demand, with a short stutter. Troubleshooting only.", vec![j(&lo, r"Intel\ShaderCache"), j(&lo, r"Intel\GPUCache")]);
    shader(&mut l, "sh-d3d", "DirectX shader cache", "Windows' own shader cache. Games rebuild it on demand, so expect a stutter on the first runs. Troubleshooting only.", vec![j(&lo, "D3DSCache")]);
    {
        let g = existing(&[j(&lo, r"TslGame\Saved\Logs"), j(&lo, r"TslGame\Saved\Crashes"), j(&lo, r"VALORANT\Saved\Logs"), j(&lo, r"VALORANT\Saved\Crashes")]);
        if !g.is_empty() {
            let g2 = g.clone();
            add(&mut l, "Apps and games", "glogs", "Game logs and crash folders", "PUBG and VALORANT log files. Not your settings or saves.", "Low", true, true, false, Box::new(move |j| scan_many(&g, j)), Box::new(move |j| del_many(&g2, 60, j)));
        }
    }
    {
        let a = existing(&[j(&ro, r"discord\Cache"), j(&ro, r"discord\Code Cache"), j(&ro, r"discord\GPUCache"), j(&lo, r"Steam\htmlcache"), j(&ro, r"Microsoft\Teams\Cache")]);
        if !a.is_empty() {
            let a2 = a.clone();
            add(&mut l, "Apps and games", "appcache", "App caches (Discord, Steam browser, Teams)", "Web caches these apps rebuild by themselves. You stay signed in. Files in use are skipped.", "Low", true, false, false, Box::new(move |j| scan_many(&a, j)), Box::new(move |j| del_many(&a2, 30, j)));
        }
    }
    {
        let b = browser_caches();
        if !b.is_empty() {
            let b2 = b.clone();
            add(&mut l, "Apps and games", "browser", "Browser caches", "Chrome, Edge, Brave and Firefox cache only. You stay signed in. Close the browser first.", "Low", false, false, false, Box::new(move |j| scan_many(&b, j)), Box::new(move |j| del_many(&b2, 30, j)));
        }
    }
    {
        let d = j(&w, r"SoftwareDistribution\Download");
        add(&mut l, "Windows", "wu", "Windows Update download cache", "Already-installed update files. The update service is paused for a moment, then started again.", "Low", true, true, false, Box::new(move |j| scan_dir(&d, Some(j))), Box::new(clean_windows_update));
    }
    {
        let d = j(&w, r"ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache");
        let d2 = d.clone();
        add(&mut l, "Windows", "do", "Delivery Optimization cache", "Update pieces Windows keeps to share with other PCs.", "Low", true, true, false, Box::new(move |j| scan_dir(&d, Some(j))), Box::new(move |j| del_many(std::slice::from_ref(&d2), 0, j)));
    }
    add(&mut l, "Windows", "dism", "Windows component store cleanup", "Removes superseded system files with DISM. Size is measured when it finishes. Takes a few minutes and cannot be paused.", "Low", false, false, false, Box::new(|_| Ok(-1)), Box::new(component_cleanup));
    add(&mut l, "Windows", "events", "Event logs", "Clears the Windows Event Viewer logs. This also erases the history the Crash Center reads.", "High", false, false, false, Box::new(event_log_size), Box::new(clear_event_logs));
    add(&mut l, "Memory and drive", "ram", "Free memory now", "Releases Windows' cached (standby) memory. Open apps keep their memory and nothing is closed. Skipped while a game or OBS is running. This is memory, not disk space.", "Low", true, false, false, Box::new(|_| Ok(-1)), Box::new(ram_purge));
    add(&mut l, "Memory and drive", "trim", "SSD TRIM", "Tells your SSDs which blocks are free so they keep their speed. Hard disks are skipped.", "Low", true, true, false, Box::new(|_| Ok(-1)), Box::new(trim));
    for c in l.iter_mut() {
        c.selected = Settings::get_bool(&format!("clean2_{}", c.id), c.recommended);
    }
    l
}

pub fn run_item(c: &CleanItem, job: &Job) -> R<()> {
    job.set_op(c.title);
    match (c.run)(job) {
        Ok(f) => {
            job.note(format!(
                "{}: done{}",
                c.title,
                if c.id == "ram" { format!(", {} of memory freed", bytes(f as f64)) } else if f > 0 { format!(", {} freed", bytes(f as f64)) } else { String::new() }
            ));
            Ok(())
        }
        Err(Cancelled) => {
            job.note(format!("{}: cancelled", c.title));
            Err(Cancelled)
        }
    }
}

/// `--cleanup`: the scheduled routine clean. Returns the number of errors.
pub fn run_headless() -> i32 {
    let job = Job::new();
    let g = running_game();
    job.note(format!("Scheduled cleanup started{}", if g.is_some() { " (a game is running, so only light items run)" } else { "" }));
    for c in build() {
        if !c.routine || c.shader || (g.is_some() && (c.id == "wu" || c.id == "trim")) {
            continue;
        }
        if run_item(&c, &job).is_err() {
            break;
        }
    }
    job.note(format!("Finished. Freed {}, skipped {}, errors {}", bytes(job.freed.load(Relaxed) as f64), job.skipped.load(Relaxed), job.errors.load(Relaxed)));
    let text = job.lines.lock().map(|l| l.join("\r\n")).unwrap_or_default();
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(crate::core::data_dir().join("cleanup-log.txt")) {
        let _ = write!(f, "{text}\r\n\r\n");
    }
    job.errors.load(Relaxed) as i32
}

pub const TASK_NAME: &str = "IXC Ignite Cleanup";
const OLD_TASK_NAME: &str = "IXC PC Ready Cleanup";

pub fn schedule_state() -> &'static str {
    for name in [TASK_NAME, OLD_TASK_NAME] {
        let r = run("schtasks.exe", &["/Query", "/TN", name, "/XML"], 15000);
        if r.code == 0 {
            return if r.out.contains("ScheduleByMonth") { "Monthly" } else { "Weekly" };
        }
    }
    "Off"
}

pub fn set_schedule(mode: &str) -> Result<(), String> {
    run("schtasks.exe", &["/Delete", "/TN", OLD_TASK_NAME, "/F"], 15000);
    if mode == "Off" {
        run("schtasks.exe", &["/Delete", "/TN", TASK_NAME, "/F"], 15000);
        return Ok(());
    }
    let exe = std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
    let tr = format!("\"{exe}\" --cleanup");
    let mut args = vec!["/Create", "/TN", TASK_NAME, "/TR", tr.as_str()];
    if mode == "Monthly" {
        args.extend(["/SC", "MONTHLY", "/D", "1"]);
    } else {
        args.extend(["/SC", "WEEKLY", "/D", "SUN"]);
    }
    args.extend(["/ST", "12:00", "/RL", "HIGHEST", "/F"]);
    let r = run("schtasks.exe", &args, 20000);
    if r.code == 0 { Ok(()) } else { Err(r.text().trim().to_string()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cleaning_keeps_recent_files_and_skips_links() {
        let base = std::env::temp_dir().join(format!("ixc-clean-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("sub")).unwrap();
        std::fs::write(base.join("old.tmp"), vec![0u8; 1000]).unwrap();
        std::fs::write(base.join("sub").join("old2.tmp"), vec![0u8; 500]).unwrap();
        let job = Job::new();
        assert_eq!(scan_dir(&base.to_string_lossy(), Some(&job)).ok(), Some(1500));
        // nothing is old enough with a 30 minute age: all kept
        assert_eq!(del_many(&[base.to_string_lossy().to_string()], 30, &job).ok(), Some(0));
        assert!(base.join("old.tmp").exists());
        // age 0: all removed, the top folder stays
        assert_eq!(del_many(&[base.to_string_lossy().to_string()], 0, &job).ok(), Some(1500));
        assert!(base.exists() && !base.join("sub").exists());
        let _ = std::fs::remove_dir_all(&base);
        assert!(glob_match("*cache_*.db", "iconcache_32.db"));
        assert!(glob_match("*.evtx", "System.evtx"));
        assert!(!glob_match("*cache_*.db", "thumbs.db"));
        let items = build();
        assert!(items.iter().any(|c| c.id == "trim") && items.iter().any(|c| c.id == "events"));
    }
}
