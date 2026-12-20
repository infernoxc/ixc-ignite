//! Game Overlays (port of OverlayKit in Feature_Overlays.cs).
//! DirectX overlays are blocked with a "deny execute" rule for INTERACTIVE (S-1-5-4) on the overlay DLL, exactly like 1.x;
//! Vulkan layers are switched in HKLM/HKCU ...\Khronos\Vulkan\ImplicitLayers (0 = on, 1 = off), backed up as `vk0|<hive>|<key>|<json>`.

use crate::core::{Settings, log_err, reg};

#[derive(Debug, Clone)]
pub struct OverlaySource {
    pub name: &'static str,
    pub what: &'static str,
    pub files: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct VkLayer {
    pub hive: reg::Hive,
    pub key: String,
    pub json: String,
    pub enabled: bool,
    pub overlay: bool,
}

#[cfg(windows)]
pub fn is_blocked(file: &str) -> bool {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Authorization::{ConvertStringSidToSidW, GetNamedSecurityInfoW, SE_FILE_OBJECT};
    use windows::Win32::Security::{ACCESS_DENIED_ACE, ACE_HEADER, ACL, DACL_SECURITY_INFORMATION, EqualSid, GetAce, PSECURITY_DESCRIPTOR, PSID};
    use windows::core::HSTRING;
    unsafe {
        let mut dacl: *mut ACL = std::ptr::null_mut();
        let mut sd = PSECURITY_DESCRIPTOR::default();
        if GetNamedSecurityInfoW(&HSTRING::from(file), SE_FILE_OBJECT, DACL_SECURITY_INFORMATION, None, None, Some(&mut dacl), None, &mut sd).is_err() || dacl.is_null() {
            return false;
        }
        let mut sid = PSID::default();
        let mut found = false;
        if ConvertStringSidToSidW(&HSTRING::from("S-1-5-4"), &mut sid).is_ok() {
            for i in 0..(*dacl).AceCount as u32 {
                let mut p: *mut core::ffi::c_void = std::ptr::null_mut();
                if GetAce(dacl, i, &mut p).is_err() {
                    continue;
                }
                let h = &*(p as *const ACE_HEADER);
                if h.AceType != 1 || h.AceFlags & 0x10 != 0 {
                    continue; // only explicit ACCESS_DENIED aces
                }
                let ace = &*(p as *const ACCESS_DENIED_ACE);
                let ace_sid = PSID(&ace.SidStart as *const u32 as *mut _);
                if ace.Mask & 0x20 != 0 && EqualSid(ace_sid, sid).is_ok() {
                    found = true;
                    break;
                }
            }
            let _ = LocalFree(Some(HLOCAL(sid.0)));
        }
        let _ = LocalFree(Some(HLOCAL(sd.0)));
        found
    }
}
#[cfg(not(windows))]
pub fn is_blocked(_: &str) -> bool {
    false
}

/// Blocks (or allows) one overlay DLL. Err when Windows did not keep the change.
pub fn set_blocked(file: &str, block: bool) -> Result<(), String> {
    let r = if block { crate::core::run("icacls.exe", &[file, "/deny", "*S-1-5-4:(X)"], 20000) } else { crate::core::run("icacls.exe", &[file, "/remove:d", "*S-1-5-4"], 20000) };
    if is_blocked(file) == block {
        Ok(())
    } else {
        log_err(&format!("overlay {file}"), r.text());
        Err(format!("Windows did not keep the change. {}", r.text().trim()))
    }
}

fn find(dir: &str, names: &[&str], depth: i32, into: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut dirs = vec![];
    for e in rd.flatten() {
        let p = e.path();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_file() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.to_lowercase().ends_with(".dll") && names.iter().any(|x| x.eq_ignore_ascii_case(&n)) {
                into.push(p.to_string_lossy().to_string());
            }
        } else if ft.is_dir() && !ft.is_symlink() {
            dirs.push(p);
        }
    }
    if depth <= 0 {
        return;
    }
    for d in dirs {
        let n = d.file_name().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        if n == "steamapps" || n == "games" || is_reparse(&d) {
            continue;
        }
        find(&d.to_string_lossy(), names, depth - 1, into);
    }
}

#[cfg(windows)]
fn is_reparse(p: &std::path::Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    std::fs::symlink_metadata(p).map(|m| m.file_attributes() & 0x400 != 0).unwrap_or(true)
}
#[cfg(not(windows))]
fn is_reparse(p: &std::path::Path) -> bool {
    std::fs::symlink_metadata(p).map(|m| m.file_type().is_symlink()).unwrap_or(true)
}

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

pub fn scan() -> Vec<OverlaySource> {
    let local = env("LOCALAPPDATA", "");
    let roam = env("APPDATA", "");
    let pf = env("ProgramW6432", r"C:\Program Files");
    let pf86 = env("ProgramFiles(x86)", r"C:\Program Files (x86)");
    let steam = reg::read_string(reg::Hive::Hkcu, r"Software\Valve\Steam", "SteamPath")
        .or_else(|| reg::read_string(reg::Hive::Hklm, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"))
        .unwrap_or_default()
        .replace('/', "\\");
    let j = |a: &str, b: &str| format!("{a}\\{b}");
    let list: Vec<(&'static str, &'static str, Vec<String>, Vec<&str>, i32)> = vec![
        ("Steam overlay", "Steam's in-game menu and chat. Blocking it also stops in-game purchases that open through Steam.", vec![steam], vec!["GameOverlayRenderer.dll", "GameOverlayRenderer64.dll", "SteamOverlayVulkanLayer.dll", "SteamOverlayVulkanLayer64.dll"], 0),
        ("Discord overlay", "Discord's in-game voice bubbles and notifications. Voice chat itself keeps working.", vec![j(&local, "Discord"), j(&roam, "discord")], vec!["DiscordHook.dll", "DiscordHook64.dll"], 6),
        ("EA app overlay", "The EA in-game menu.", vec![j(&pf, "Electronic Arts"), j(&pf86, "Origin")], vec!["IGO32.dll", "IGO64.dll"], 3),
        ("Epic overlay", "The Epic Games in-game menu.", vec![j(&pf86, r"Epic Games\Launcher"), j(&pf86, r"Epic Games\Epic Online Services")], vec!["EOSOVH-Win32-Shipping.dll", "EOSOVH-Win64-Shipping.dll"], 7),
        ("Ubisoft overlay", "The Ubisoft Connect in-game menu.", vec![j(&pf86, r"Ubisoft\Ubisoft Game Launcher")], vec!["overlay.dll", "overlay64.dll"], 1),
    ];
    let mut res = vec![];
    for (name, what, dirs, names, depth) in list {
        let mut files = vec![];
        for d in dirs.iter().filter(|d| !d.is_empty() && !d.starts_with('\\')) {
            find(d, &names, depth, &mut files);
        }
        if !files.is_empty() {
            res.push(OverlaySource { name, what, files });
        }
    }
    res
}

const VK_KEYS: &[&str] = &[r"SOFTWARE\Khronos\Vulkan\ImplicitLayers", r"SOFTWARE\WOW6432Node\Khronos\Vulkan\ImplicitLayers"];

fn file_name(json: &str) -> String {
    json.rsplit(['\\', '/']).next().unwrap_or(json).to_lowercase()
}

pub fn is_overlay_layer(json: &str) -> bool {
    let n = file_name(json);
    if n.contains("obs") || n.contains("rtss") {
        return false;
    }
    ["steamoverlay", "steamfossilize", "eosoverlay", "discord", "galaxy", "overwolf", "ow-", "medal", "ubisoft", "rockstar"].iter().any(|x| n.contains(x))
}

pub fn layer_kind(json: &str) -> &'static str {
    let n = file_name(json);
    if n.starts_with("obs") {
        "obs"
    } else if n.contains("rtss") {
        "rtss"
    } else if n.contains("steamfossilize") {
        "steamshaders"
    } else if n.contains("steamoverlay") {
        "steam"
    } else if n.contains("eosoverlay") {
        "epic"
    } else if n.contains("discord") {
        "discord"
    } else if n.contains("galaxy") {
        "gog"
    } else if n.contains("overwolf") || n.starts_with("ow-") {
        "overwolf"
    } else if n.contains("medal") {
        "medal"
    } else if n.contains("ubisoft") {
        "ubisoft"
    } else if n.contains("rockstar") {
        "rockstar"
    } else if n.starts_with("amd") || n.starts_with("nv") || n.starts_with("intel") || n.starts_with("igvk") {
        "driver"
    } else {
        "other"
    }
}

fn kind_name(k: &str) -> &'static str {
    match k {
        "obs" => "OBS game capture",
        "rtss" => "RivaTuner (frame limiter and on-screen stats)",
        "steamshaders" => "Steam shader cache (not an overlay)",
        "steam" => "Steam in-game overlay",
        "epic" => "Epic in-game overlay",
        "discord" => "Discord in-game overlay",
        "gog" => "GOG Galaxy overlay",
        "overwolf" => "Overwolf overlay",
        "medal" => "Medal clip recorder",
        "ubisoft" => "Ubisoft in-game overlay",
        "rockstar" => "Rockstar in-game overlay",
        "driver" => "Graphics driver add-on",
        _ => "Other add-on",
    }
}

pub fn layer_name(json: &str) -> String {
    let f = file_name(json);
    let n = f.rsplit_once('.').map(|x| x.0).unwrap_or(&f);
    let kind = layer_kind(json);
    let bits = if n.contains("32") {
        ", 32-bit games"
    } else if n.contains("64") {
        ", 64-bit games"
    } else if kind.starts_with("steam") {
        ", 32-bit games"
    } else {
        ""
    };
    format!("{}{}", kind_name(kind), bits)
}

pub fn in_block_all(l: &VkLayer) -> bool {
    l.overlay && layer_kind(&l.json) != "steamshaders"
}

/// (label, tone) shown next to a layer.
pub fn advice(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "obs" => ("KEEP FOR STREAMING", "Good"),
        "rtss" => ("KEEP", "Good"),
        "steamshaders" => ("KEEP: REDUCES STUTTER", "Good"),
        "driver" | "other" => ("LEFT ALONE", "Info"),
        _ => ("BLOCK IF YOU DO NOT USE IT", "Info"),
    }
}

fn hive_name(h: reg::Hive) -> &'static str {
    match h {
        reg::Hive::Hklm => "LocalMachine",
        reg::Hive::Hkcu => "CurrentUser",
        reg::Hive::Hku => "Users",
        reg::Hive::Hkcr => "ClassesRoot",
    }
}

pub fn layers() -> Vec<VkLayer> {
    let mut res = vec![];
    for h in [reg::Hive::Hklm, reg::Hive::Hkcu] {
        for key in VK_KEYS {
            for (name, v) in reg::values(h, key) {
                if let reg::Val::Dword(d) = v {
                    res.push(VkLayer { hive: h, key: key.to_string(), overlay: is_overlay_layer(&name), json: name, enabled: d == 0 });
                }
            }
        }
    }
    res
}

pub fn is_keep_tool(json: &str) -> bool {
    let n = file_name(json);
    n.starts_with("obs-") || n.starts_with("rtss")
}

pub fn can_set(l: &VkLayer, enabled: bool) -> bool {
    l.overlay || (enabled && is_keep_tool(&l.json))
}

pub fn layer_note(l: &VkLayer) -> &'static str {
    if l.overlay {
        if l.enabled { "Loads into Vulkan games" } else { "Blocked" }
    } else if is_keep_tool(&l.json) {
        if l.enabled { "Capture or frame limiter: locked on, so it cannot be blocked by mistake" } else { "Switched off in Windows. Turn this switch off to allow it again" }
    } else {
        "Driver or tool layer, left alone"
    }
}

pub fn key0(l: &VkLayer) -> String {
    format!("vk0|{}|{}|{}", hive_name(l.hive), l.key, l.json).replace('=', "-").trim().to_string()
}

pub fn layer_changed(l: &VkLayer) -> bool {
    !Settings::get(&key0(l), "").is_empty()
}

pub fn reset_layer(l: &mut VkLayer) -> bool {
    let was = Settings::get(&key0(l), "");
    if was.is_empty() {
        return false;
    }
    match reg::write(l.hive, &l.key, &l.json, &reg::Val::Dword(if was == "1" { 0 } else { 1 })) {
        Ok(_) => {
            l.enabled = was == "1";
            Settings::set(&key0(l), "");
            true
        }
        Err(e) => {
            log_err("vk reset", e);
            false
        }
    }
}

pub fn set_layer(l: &mut VkLayer, enabled: bool) -> Result<(), String> {
    if !can_set(l, enabled) {
        return Err("This layer is left alone.".into());
    }
    if Settings::get(&key0(l), "").is_empty() {
        Settings::set(&key0(l), if l.enabled { "1" } else { "0" });
    }
    reg::write(l.hive, &l.key, &l.json, &reg::Val::Dword(if enabled { 0 } else { 1 })).map_err(|e| {
        log_err("vk set", &e);
        e.to_string()
    })?;
    l.enabled = enabled;
    Ok(())
}

/// Allows every blocked overlay DLL and puts every changed Vulkan layer back. Returns how many.
pub fn reset_all() -> usize {
    let mut n = 0;
    for s in scan() {
        for f in &s.files {
            if is_blocked(f) && set_blocked(f, false).is_ok() {
                n += 1;
            }
        }
    }
    for mut l in layers() {
        if reset_layer(&mut l) {
            n += 1;
        }
    }
    n
}

// ------------------------------------------------------------------ one category per program

#[derive(Debug, Clone)]
pub struct Category {
    pub id: &'static str,
    pub name: &'static str,
    pub what: &'static str,
    /// what stops working when it is blocked
    pub if_blocked: &'static str,
    /// never blocked by this app (frame limiter, recording, shader cache, driver)
    pub locked: bool,
    pub running: bool,
    pub dx_files: Vec<String>,
    pub vk: Vec<VkLayer>,
}

impl Category {
    pub fn present(&self) -> bool {
        !self.dx_files.is_empty() || !self.vk.is_empty()
    }
    /// Blocked when every part that can be blocked is blocked.
    pub fn blocked(&self) -> bool {
        self.present() && self.dx_files.iter().all(|f| is_blocked(f)) && self.vk.iter().filter(|l| l.overlay).all(|l| !l.enabled)
    }
}

struct CatDef {
    id: &'static str,
    name: &'static str,
    what: &'static str,
    if_blocked: &'static str,
    locked: bool,
    procs: &'static [&'static str],
}

const CATS: &[CatDef] = &[
    CatDef { id: "rtss", name: "RivaTuner (RTSS)", what: "Your frame limiter and on-screen FPS/temperature display. It hooks into games to cap and time frames.", if_blocked: "Locked: blocking it would remove your frame cap and stats, so this app never does.", locked: true, procs: &["RTSS", "RTSSHooksLoader64"] },
    CatDef { id: "obs", name: "OBS game capture", what: "Lets OBS record or stream a game with Game Capture.", if_blocked: "Locked: blocking it would make OBS Game Capture show a black screen.", locked: true, procs: &["obs64", "obs32"] },
    CatDef { id: "steamshaders", name: "Steam shader cache (Fossilize)", what: "Steam records shaders so Vulkan games can prepare them ahead of time.", if_blocked: "Locked: blocking it brings back shader-compile stutter in Vulkan games.", locked: true, procs: &[] },
    CatDef { id: "steam", name: "Steam overlay", what: "Shift+Tab menu, Steam chat, screenshots, web browser and in-game purchases inside games.", if_blocked: "Shift+Tab, Steam's FPS counter, screenshots (F12) and purchases inside games stop working. Steam itself, friends list and downloads keep working.", locked: false, procs: &["GameOverlayUI"] },
    CatDef { id: "discord", name: "Discord overlay", what: "Voice bubbles and message pop-ups drawn inside games.", if_blocked: "You no longer see who is talking inside the game. Voice chat, messages and streaming in Discord keep working.", locked: false, procs: &[] },
    CatDef { id: "epic", name: "Epic Games overlay", what: "The Epic friends and purchase menu inside games.", if_blocked: "Epic's in-game friends list, invites and purchases stop. Fortnite and other games still start and play.", locked: false, procs: &[] },
    CatDef { id: "ea", name: "EA app overlay", what: "The EA in-game menu.", if_blocked: "The EA in-game menu stops. A few EA games expect it for invites.", locked: false, procs: &[] },
    CatDef { id: "ubisoft", name: "Ubisoft Connect overlay", what: "The Ubisoft in-game menu.", if_blocked: "The Ubisoft in-game menu stops. A few Ubisoft games expect it for invites.", locked: false, procs: &[] },
    CatDef { id: "gog", name: "GOG Galaxy overlay", what: "The GOG in-game menu.", if_blocked: "The GOG in-game menu stops.", locked: false, procs: &[] },
    CatDef { id: "overwolf", name: "Overwolf", what: "Overwolf apps drawn inside games.", if_blocked: "Overwolf apps stop showing inside games.", locked: false, procs: &["Overwolf"] },
    CatDef { id: "medal", name: "Medal clip recorder", what: "Records clips from games.", if_blocked: "Medal may not record games while blocked.", locked: false, procs: &["Medal"] },
    CatDef { id: "rockstar", name: "Rockstar overlay", what: "The Rockstar Launcher in-game menu.", if_blocked: "The Rockstar in-game menu stops.", locked: false, procs: &[] },
    CatDef { id: "driver", name: "Graphics driver add-ons", what: "Layers installed by your AMD, NVIDIA or Intel driver.", if_blocked: "Locked: they are part of the driver.", locked: true, procs: &[] },
    CatDef { id: "other", name: "Other add-ons", what: "Add-ons this app does not recognise.", if_blocked: "Left alone: this app does not know what they belong to.", locked: true, procs: &[] },
];

fn dx_category(source_name: &str) -> &'static str {
    match source_name {
        "Steam overlay" => "steam",
        "Discord overlay" => "discord",
        "EA app overlay" => "ea",
        "Epic overlay" => "epic",
        "Ubisoft overlay" => "ubisoft",
        _ => "other",
    }
}

/// Every overlay on this PC grouped by its program, in a fixed order (locked tools first).
pub fn categories() -> Vec<Category> {
    let snap = crate::ops::snapshot();
    let running = |procs: &[&str]| procs.iter().any(|p| snap.iter().any(|(_, n)| crate::ops::name_matches(n, p)));
    let mut cats: Vec<Category> = CATS.iter().map(|d| Category { id: d.id, name: d.name, what: d.what, if_blocked: d.if_blocked, locked: d.locked, running: running(d.procs), dx_files: vec![], vk: vec![] }).collect();
    for s in scan() {
        let id = dx_category(s.name);
        if let Some(c) = cats.iter_mut().find(|c| c.id == id) {
            c.dx_files.extend(s.files);
        }
    }
    for l in layers() {
        let k = layer_kind(&l.json);
        let id = if k == "epic" { "epic" } else { k };
        let target = if cats.iter().any(|c| c.id == id) { id } else { "other" };
        if let Some(c) = cats.iter_mut().find(|c| c.id == target) {
            c.vk.push(l);
        }
    }
    cats.into_iter().filter(|c| c.present()).collect()
}

/// Blocks or allows every part of one category. Locked categories are refused.
pub fn set_category(c: &mut Category, block: bool) -> Result<(), String> {
    if c.locked {
        return Err(format!("{} is locked and never blocked by this app.", c.name));
    }
    let mut errs = vec![];
    for f in &c.dx_files {
        if is_blocked(f) != block {
            if let Err(e) = set_blocked(f, block) {
                errs.push(e);
            }
        }
    }
    for l in c.vk.iter_mut().filter(|l| l.overlay && layer_kind(&l.json) != "steamshaders") {
        if l.enabled == block {
            if let Err(e) = set_layer(l, !block) {
                errs.push(e);
            }
        }
    }
    if errs.is_empty() {
        crate::core::record(format!("Overlay {}: {}", c.name, if block { "blocked" } else { "allowed" }));
        Ok(())
    } else {
        Err(errs.join("; "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layer_rules() {
        assert!(is_overlay_layer(r"C:\Program Files (x86)\Steam\SteamOverlayVulkanLayer64.json"));
        assert!(!is_overlay_layer(r"C:\Program Files\obs-studio\data\obs-plugins\win-capture\obs-vulkan64.json"));
        assert!(!is_overlay_layer("rtss_vk.json"));
        assert_eq!(layer_kind("steamfossilize_vk.json"), "steamshaders");
        assert_eq!(layer_name(r"C:\x\SteamOverlayVulkanLayer64.json"), "Steam in-game overlay, 64-bit games");
        assert_eq!(layer_name("amdvlk64.json"), "Graphics driver add-on, 64-bit games");
        let l = VkLayer { hive: reg::Hive::Hklm, key: VK_KEYS[0].into(), json: "C:\\a=b.json".into(), enabled: true, overlay: true };
        assert_eq!(key0(&l), r"vk0|LocalMachine|SOFTWARE\Khronos\Vulkan\ImplicitLayers|C:\a-b.json");
        assert!(can_set(&l, false));
        let o = VkLayer { json: "obs-vulkan64.json".into(), overlay: false, ..l.clone() };
        assert!(can_set(&o, true) && !can_set(&o, false));
        let s = VkLayer { json: "steamfossilize_vk64.json".into(), ..l };
        assert!(!in_block_all(&s));
        assert!(CATS.iter().filter(|c| c.locked).any(|c| c.id == "rtss") && CATS.iter().any(|c| c.id == "obs" && c.locked));
        let mut locked = Category { id: "rtss", name: "RTSS", what: "", if_blocked: "", locked: true, running: false, dx_files: vec![], vk: vec![] };
        assert!(set_category(&mut locked, true).is_err());
    }
}
