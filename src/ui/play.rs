//! Play pages: Dashboard, Game Boost, Smart Tune, Processes, App Profiles, Game Overlays.

use super::*;
use crate::core::{Settings, mb};

// ================================================================== Quick Setup

pub struct Setup {
    style: usize,
    pick: [bool; 7],
}

impl Default for Setup {
    fn default() -> Self {
        Setup { style: 0, pick: [true, true, true, true, true, false, false] }
    }
}

const STYLES: &[(&str, &str, &str)] = &[
    ("Competitive", "Shooters and esports: lowest input lag and steadiest frame times.", "auto"),
    ("Gaming and streaming", "Same, but OBS, Discord and your capture are always kept safe.", "streaming"),
    ("Big open-world games", "More free RAM and fewer background tasks for heavy games.", "heavy"),
    ("Laptop", "Speed when plugged in, without draining the battery.", "silent"),
];

const STEPS: &[(&str, &str)] = &[
    ("Best optimize", "Turns on the proven Windows settings for this PC (Smart Tune). Each one is checked and can be switched back."),
    ("Best settings for my games", "High priority, high-performance graphics card and network priority for every supported game found on this PC (anti-cheat-safe)."),
    ("Block overlays I do not use", "Stops Steam, Discord, Epic and similar overlays loading into games. RivaTuner, OBS capture and the Steam shader cache are kept."),
    ("Game Boost on its own", "Starts with Windows (minimised) and switches Game Boost on when a game starts, off when it closes."),
    ("Weekly routine clean", "Every Sunday: temporary files, update caches and SSD TRIM. Never your files."),
    ("Remove Windows apps most gamers never use", "News, Weather, Clipchamp, Solitaire and similar. Reinstall any of them free from the Store."),
    ("Faster DNS if clearly faster", "Times the main DNS services and switches only if one is clearly faster than yours."),
];

impl Setup {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Quick Setup", "Set this PC up for gaming in one go. Pick how you play, tick what you want, press Apply. Everything can be undone later from its own page.", "");
        if let Some(hw) = &sh.hw {
            card(ui, |ui| {
                ui.label(RichText::new("Your PC").font(super::semibold(15.0)));
                ui.add_space(4.0);
                super::pc_grid(ui, hw, "setup_pc");
            });
        }
        section(ui, "1. How do you use this PC?", "");
        let col_w = ((ui.available_width() - 12.0) / 2.0).max(200.0);
        egui::Grid::new("setup_styles").num_columns(2).spacing([12.0, 12.0]).show(ui, |ui| {
            for (i, (t, d, _)) in STYLES.iter().enumerate() {
                if choice_card(ui, self.style == i, t, d, col_w) {
                    self.style = i;
                }
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
        section(ui, "2. What should be set up?", "");
        card(ui, |ui| {
            for (i, (t, d)) in STEPS.iter().enumerate() {
                ui.checkbox(&mut self.pick[i], RichText::new(*t).strong());
                ui.label(RichText::new(*d).color(MUTED));
                ui.add_space(3.0);
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.add_sized([200.0, 42.0], egui::Button::new(RichText::new("Apply").size(17.0).strong()).fill(ACCENT_DIM)).clicked() {
                let pick = self.pick;
                let mode = STYLES[self.style].2;
                let laptop = self.style == 3 || sh.laptop();
                let hw = sh.hw_or_default();
                Settings::set("gm_mode", mode);
                sh.tune("Quick Setup", move || quick_setup(&hw, laptop, pick));
                Settings::set_bool("setup_done", true);
            }
            if ui.button("Skip for now").clicked() {
                Settings::set_bool("setup_done", true);
                sh.goto = Some(Page::Dashboard);
            }
        });
    }
}

fn quick_setup(hw: &crate::hw::HardwareInfo, laptop: bool, pick: [bool; 7]) -> String {
    let mut out = vec![];
    if pick[0] {
        out.push(best_optimize(hw, laptop));
    }
    if pick[1] {
        let mut n = 0;
        for (exe, _, paths) in installed_profiles() {
            if crate::boost::best_for_game(&exe, &paths).is_empty() {
                n += 1;
            }
        }
        out.push(format!("Games: best settings for {n} game(s)."));
    }
    if pick[2] {
        let mut n = 0;
        for mut c in crate::overlays::categories().into_iter().filter(|c| !c.locked && !c.blocked()) {
            if crate::overlays::set_category(&mut c, true).is_ok() {
                n += 1;
            }
        }
        out.push(format!("Overlays: {n} blocked (RivaTuner, OBS and the shader cache kept)."));
    }
    if pick[3] {
        Settings::set_bool("gm_autostart", true);
        Settings::set_bool("gm_auto", true);
        out.push(match crate::setup::enable_autostart() {
            Ok(_) => "Game Boost: starts by itself when a game starts.".into(),
            Err(e) => format!("Start with Windows failed: {e}"),
        });
    }
    if pick[4] {
        out.push(crate::clean::set_schedule("Weekly").map(|_| "Routine clean: weekly.".to_string()).unwrap_or_else(|e| e));
    }
    if pick[5] {
        match crate::debloat::scan() {
            Ok(l) => {
                let n = l.iter().filter(|a| a.recommended && crate::debloat::remove(a).is_ok()).count();
                out.push(format!("Windows apps: {n} removed."));
            }
            Err(e) => out.push(e),
        }
    }
    if pick[6] {
        let mut l = crate::dns::choices(crate::dns::active_nic().as_ref());
        for c in l.iter_mut() {
            crate::dns::measure(c);
        }
        out.push(match crate::dns::better(&l) {
            Some(b) => crate::dns::apply(&b.servers).map(|_| format!("DNS: switched to {} (clearly faster).", b.name)).unwrap_or_else(|e| e),
            None => "DNS: yours is already as fast as the others, kept.".into(),
        });
    }
    format!("Quick Setup finished.\n{}", out.join("\n"))
}

// ================================================================== Dashboard

#[derive(Default)]
pub struct Dash {
    score_seen: u64,
    score: Option<(usize, usize)>,
}

impl Dash {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Dashboard", "Live load, temperatures, your hardware and anything that looks wrong.", "page.Dashboard");
        let s = sh.sample.lock().map(|s| s.clone()).unwrap_or_default();
        card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                gauge(ui, "CPU", s.cpu as f32 / 100.0, &format!("{:.0}%", s.cpu));
                if s.gpu_ok {
                    gauge(ui, "GPU", s.gpu as f32 / 100.0, &format!("{:.0}%", s.gpu));
                } else {
                    gauge(ui, "GPU", 0.0, "n/a");
                }
                let r = if s.ram_total_mb > 0.0 { s.ram_used_mb / s.ram_total_mb } else { 0.0 };
                gauge(ui, "Memory", r as f32, &format!("{:.1} / {:.0} GB", s.ram_used_mb / 1024.0, s.ram_total_mb / 1024.0));
                let vram_total = sh.hw.as_ref().and_then(|h| h.main_gpu().map(|g| g.vram_mb as f64)).unwrap_or(0.0);
                gauge(ui, "Video memory", if vram_total > 0.0 { (s.vram_used_mb / vram_total) as f32 } else { 0.0 }, &mb(s.vram_used_mb));
                gauge(ui, "Disk busy", if s.disk.ok() { s.disk.value as f32 / 100.0 } else { 0.0 }, &if s.disk.ok() { format!("{:.0}%", s.disk.value) } else { "n/a".into() });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let t = |r: &crate::sensors::Reading| if r.ok() { format!("{:.0} °C", r.value) } else { "n/a".into() };
                ui.label(RichText::new(format!("GPU temperature: {}", t(&s.gpu_temp))).strong());
                if !s.gpu_temp.ok() {
                    ui.label(RichText::new(&s.gpu_temp.reason).color(MUTED).size(11.0));
                }
                ui.separator();
                ui.label(RichText::new(format!("CPU temperature: {}", t(&s.cpu_temp))).strong());
                if s.cpu_temp.ok() {
                    ui.label(RichText::new(&s.cpu_temp.source).color(MUTED).size(11.0));
                } else {
                    ui.label(RichText::new("Open MSI Afterburner or HWiNFO to see it (Windows has no CPU temperature of its own).").color(MUTED).size(11.0));
                }
                if s.gpu_fan.ok() {
                    ui.separator();
                    ui.label(format!("GPU fan: {:.0} RPM", s.gpu_fan.value));
                }
            });
            if let Ok(h) = sh.hist.lock() {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Last two minutes").color(MUTED).size(11.5));
                    ui.label(RichText::new("━ CPU").color(ACCENT).size(11.5));
                    ui.label(RichText::new("━ GPU").color(GOOD).size(11.5));
                    ui.label(RichText::new("━ Memory").color(Color32::from_rgb(120, 160, 255)).size(11.5));
                });
                spark_multi(ui, &[(&h.cpu, ACCENT), (&h.gpu, GOOD), (&h.ram, Color32::from_rgb(120, 160, 255))]);
            }
        });
        ui.add_space(8.0);
        // optimization score, like the tools people compare this app with, but counted honestly
        if self.score.is_none() || self.score_seen != sh.changes {
            if let Some(hw) = &sh.hw {
                let set = crate::tune::best_set(hw, sh.laptop());
                let all = crate::tune::build(hw, sh.laptop());
                let applicable: Vec<_> = all.iter().filter(|t| set.contains(&t.id) && t.skip.is_none()).collect();
                let on = applicable.iter().filter(|t| t.is_on()).count();
                self.score = Some((on, applicable.len()));
                self.score_seen = sh.changes;
            }
        }
        card(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some((on, n)) = self.score {
                    let pct = if n > 0 { on * 100 / n } else { 0 };
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Optimization score").color(MUTED));
                        ui.label(RichText::new(format!("{pct}%")).size(34.0).strong().color(if pct >= 90 { GOOD } else if pct >= 60 { WARN } else { BAD }));
                        ui.label(RichText::new(format!("{on} of {n} proven settings for this PC are on")).color(MUTED));
                    });
                    ui.add_space(20.0);
                    ui.vertical(|ui| {
                        if ui.button(RichText::new("Best optimize (one click)").size(16.0).color(ACCENT)).clicked() {
                            let hw = sh.hw_or_default();
                            let laptop = sh.laptop();
                            sh.tune("Best optimize", move || best_optimize(&hw, laptop));
                        }
                        help_box(ui, "btn.bestoptimize");
                        if ui.button(if crate::game::active() { "Game Boost is on: open it" } else { "Start Game Boost" }).clicked() {
                            if !crate::game::active() {
                                sh.change("Game Boost", || crate::game::start(false));
                            }
                            sh.goto = Some(Page::GameBoost);
                        }
                    });
                } else {
                    ui.spinner();
                    ui.label("Reading your hardware...");
                }
            });
        });
        let Some(hw) = sh.hw.clone() else { return };
        section(ui, "This PC", "");
        card(ui, |ui| {
            super::pc_grid(ui, &hw, "dash_pc");
        });
        let mut findings = hw.findings.clone();
        findings.extend(crate::tune::advice(&hw).into_iter().filter(|f| f.level < 2));
        if let Some(w) = crate::boost::refresh_warning() {
            findings.insert(0, crate::hw::Finding::new(2, "Screen not at its highest refresh rate", w));
        }
        section(ui, "Worth checking", "Found on this PC. Nothing here is changed automatically.");
        for f in findings {
            card(ui, |ui| {
                let c = match f.level {
                    3 => BAD,
                    2 => WARN,
                    1 => ACCENT,
                    _ => GOOD,
                };
                ui.label(RichText::new(&f.title).strong().color(c));
                ui.label(&f.detail);
            });
            ui.add_space(4.0);
        }
    }
}

/// Turns on the evidence-backed set for this PC and reports what stuck.
pub fn best_optimize(hw: &crate::hw::HardwareInfo, laptop: bool) -> String {
    let set = crate::tune::best_set(hw, laptop);
    let (mut ok, mut already, mut failed, mut restart) = (0, 0, vec![], false);
    for t in crate::tune::build(hw, laptop).into_iter().filter(|t| set.contains(&t.id) && t.skip.is_none()) {
        if t.is_on() {
            already += 1;
            continue;
        }
        match crate::tune::apply_one(&t, "Best optimize") {
            Ok(true) => {
                ok += 1;
                restart |= t.restart;
            }
            Ok(false) => failed.push(format!("{} (Windows changed it back)", t.title)),
            Err(e) => failed.push(format!("{}: {e}", t.title)),
        }
    }
    let mut s = format!("Best optimize: {ok} setting(s) turned on and checked, {already} were already on.");
    if restart {
        s += " Restart the PC for all of them to take effect.";
    }
    if !failed.is_empty() {
        s += &format!(" Not applied: {}", failed.join("; "));
    }
    s
}

// ================================================================== Game Boost

#[derive(Default)]
pub struct Boost {
    new_app: String,
    glist: Bg<Vec<(String, String, Vec<String>)>>,
    games_at: u64,
    preset_msg: String,
}

/// (exe, title, full paths) of supported games installed on this PC.
fn installed_profiles() -> Vec<(String, String, Vec<String>)> {
    let games = crate::games::all();
    let mut list = vec![];
    let exes: Vec<Vec<String>> = games.iter().map(|g| crate::profiles::find_exes(&g.dir, 4, 60, 1)).collect();
    for p in crate::boost::PROFILES {
        let suffix = format!("\\{}", p.exe.to_lowercase());
        let paths: Vec<String> = exes.iter().flatten().filter(|e| e.to_lowercase().ends_with(&suffix)).cloned().collect();
        if !paths.is_empty() {
            list.push((p.exe.to_string(), p.title.to_string(), paths));
        }
    }
    list
}

const GM_OPTS: &[(&str, &str, bool)] = &[
    ("gm_auto", "End automatically when the game closes", true),
    ("gm_autostart", "Start automatically when a game is detected", false),
    ("gm_autostart_close", "Close apps when auto-started", false),
    ("gm_obs_stream", "Use Streaming mode when OBS is open", true),
    ("gm_lasso_defer", "Let Process Lasso handle priorities when it runs", true),
    ("gm_dscp", "Network priority (DSCP 46) for the detected game", true),
];

impl Boost {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Game Boost", "One switch before you play. It finds your game the moment it starts, picks the best mode for it and tells you every single thing it does.", "page.Game Boost");
        let active = crate::game::active();
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(if active { "Game Boost is ON" } else { "Game Boost is off" }).size(22.0).strong().color(if active { GOOD } else { Color32::from_gray(220) }));
                    if active {
                        if let Some(t) = crate::game::since() {
                            ui.label(RichText::new(format!("Since {}", t.format("%H:%M"))).color(MUTED));
                        }
                        ui.label(crate::game::summary());
                    }
                    match crate::game::current_game() {
                        Some(g) => ui.label(RichText::new(format!("Game running: {}", g.name)).color(ACCENT)),
                        None => ui.label(RichText::new(format!("No game running. Detector: {}", crate::game::detector_note())).color(MUTED)),
                    };
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = if active { "Stop Game Boost" } else { "Start Game Boost" };
                    if ui.add_sized([180.0, 44.0], egui::Button::new(RichText::new(label).size(17.0).strong()).fill(if active { Color32::from_rgb(60, 30, 30) } else { ACCENT_DIM })).clicked() {
                        if active {
                            sh.change("Stop Game Boost", crate::game::end);
                        } else {
                            sh.change("Start Game Boost", || crate::game::start(false));
                        }
                    }
                });
            });
        });

        section(ui, "Mode", "Auto picks the best mode for each game. A new choice takes effect the next time Game Boost starts.");
        let sel = crate::game::selected();
        ui.horizontal_wrapped(|ui| {
            for m in crate::game::modes() {
                let on = sel.id == m.id;
                let r = ui.add_sized([200.0, 30.0], egui::Button::selectable(on, RichText::new(m.title).strong()));
                if r.clicked() {
                    Settings::set("gm_mode", m.id);
                }
                r.on_hover_text(m.detail);
            }
        });
        card(ui, |ui| {
            ui.label(RichText::new(sel.detail).color(MUTED));
            ui.add_space(4.0);
            ui.label(RichText::new("What starting it will do").strong());
            for l in crate::game::describe(&sel) {
                ui.label(format!("•  {l}"));
            }
        });

        section(ui, "Options", "");
        card(ui, |ui| {
            for (k, t, d) in GM_OPTS {
                let mut v = Settings::get_bool(k, *d);
                if ui.checkbox(&mut v, *t).changed() {
                    Settings::set_bool(k, v);
                }
                help_box(ui, &format!("gm.{k}"));
            }
            let total = crate::win::memory_mb().0;
            let mut islc = crate::boost::islc_on();
            if ui.checkbox(&mut islc, "Standby-memory cleaner during games").changed() {
                Settings::set_bool("gm_islc", islc);
            }
            ui.horizontal(|ui| {
                ui.label("Clean when free RAM is under");
                let mut t = crate::boost::islc_threshold_mb() as i32;
                if ui.add(egui::Slider::new(&mut t, 512..=8192).suffix(" MB").step_by(256.0)).changed() {
                    Settings::set("gm_islc_mb", &t.to_string());
                }
                ui.label(RichText::new(format!("(this PC has {})", mb(total))).color(MUTED));
            });
            help_box(ui, "boost.standby_tick");
            help_box(ui, "boost.hold_timer");
            if !crate::boost::global_timer_requests_on() {
                ui.label(RichText::new("Windows 11 only passes the finer timer to games when Smart Tune > 'Honour game timer requests' is on.").color(WARN));
                if ui.button("Turn it on now").clicked() {
                    let hw = sh.hw_or_default();
                    let laptop = sh.laptop();
                    sh.tune("Timer requests", move || {
                        let t = crate::tune::build(&hw, laptop).into_iter().find(|t| t.id == "timer").unwrap();
                        match crate::tune::apply_one(&t, "Game Boost") {
                            Ok(true) => "Honour game timer requests is on (applies after a restart).".into(),
                            Ok(false) => "Windows changed it back.".into(),
                            Err(e) => e,
                        }
                    });
                }
            }
        });

        let m = crate::game::effective(&sel);
        if m.id == "custom" || m.close_apps {
            section(ui, "Apps to close", "Only closed when they are running. Discord, OBS, Wave Link, RTSS and Windows' own programs are protected and never closed.");
            card(ui, |ui| {
                let mut apps = crate::game::saved_apps();
                let mut remove = None;
                ui.horizontal_wrapped(|ui| {
                    for (i, a) in apps.iter().enumerate() {
                        let running = !crate::ops::pids_by_name(a).is_empty();
                        if ui.button(format!("{a}{}  x", if running { " (running)" } else { "" })).on_hover_text("Remove from the list").clicked() {
                            remove = Some(i);
                        }
                    }
                });
                if let Some(i) = remove {
                    apps.remove(i);
                    crate::game::save_apps(&apps);
                }
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.new_app).hint_text("program name, e.g. Spotify").desired_width(220.0));
                    if ui.button("Add").clicked() {
                        let n = self.new_app.trim().trim_end_matches(".exe").to_string();
                        if n.is_empty() {
                        } else if crate::game::is_guarded(&n) {
                            sh.toast(format!("{n} is protected and is never closed."));
                        } else if !apps.iter().any(|a| a.eq_ignore_ascii_case(&n)) {
                            apps.push(n);
                            crate::game::save_apps(&apps);
                        }
                        self.new_app.clear();
                    }
                    if ui.button("Default list").clicked() {
                        crate::game::save_apps(&crate::game::DEFAULT_APPS.iter().map(|s| s.to_string()).collect::<Vec<_>>());
                    }
                });
            });
        }
        if m.id == "custom" {
            section(ui, "Services to pause (Custom mode)", "Paused only while Game Boost is on, then started again.");
            card(ui, |ui| {
                let mut svcs = crate::game::saved_svcs();
                for s in crate::game::SERVICES {
                    let mut on = svcs.iter().any(|x| x.eq_ignore_ascii_case(s.name));
                    if ui.checkbox(&mut on, format!("{} ({})", s.title, s.name)).changed() {
                        svcs.retain(|x| !x.eq_ignore_ascii_case(s.name));
                        if on {
                            svcs.push(s.name.into());
                        }
                        crate::game::save_svcs(&svcs);
                    }
                }
                for (k, t) in [("gm_purge", "Free memory when starting"), ("gm_gpu", "Prefer the high-performance GPU"), ("gm_prio", "Raise the game's CPU priority")] {
                    let mut v = Settings::get_bool(k, true);
                    if ui.checkbox(&mut v, t).changed() {
                        Settings::set_bool(k, v);
                    }
                }
            });
        }

        section(ui, "Live log", "Every step Game Boost takes.");
        card(ui, |ui| {
            egui::ScrollArea::vertical().max_height(220.0).stick_to_bottom(true).id_salt("gmfeed").show(ui, |ui| {
                ui.label(RichText::new(crate::game::feed_text(200)).monospace().size(12.0));
            });
        });
        let last = crate::game::last_report();
        if !last.is_empty() {
            section(ui, "Last session", "");
            card(ui, |ui| {
                ui.label(RichText::new(last).monospace().size(12.0));
            });
        }

        // ---------------- per game
        section(ui, "Your games", "Best settings per game, applied by Windows every time the game starts, even when this app is closed. Games with Vanguard, Ricochet, BattlEye or Easy Anti-Cheat get only anti-cheat-safe settings.");
        self.glist.poll();
        if (self.glist.val.is_none() || self.games_at != sh.changes) && !self.glist.busy() && crate::games::scanned() {
            self.games_at = sh.changes;
            self.glist.start(&sh.ctx, installed_profiles);
        }
        help_box(ui, "boost.best_for_game");
        let list = self.glist.val.clone().unwrap_or_default();
        if list.is_empty() {
            ui.label(RichText::new(if crate::games::scanned() && !self.glist.busy() { "No supported game was found in your Steam, Epic or Riot folders." } else { "Looking for your games..." }).color(MUTED));
        }
        for (exe, title, paths) in list {
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&title).strong().size(15.0));
                    if crate::boost::qos_on(&exe) {
                        chip(ui, "network priority on", GOOD);
                    }
                });
                if let Some(p) = crate::boost::profile_for(&exe) {
                    ui.label(RichText::new(p.note).color(MUTED));
                }
                ui.horizontal(|ui| {
                    if ui.button(RichText::new("Best settings for this game").color(ACCENT)).clicked() {
                        let (e, ps) = (exe.clone(), paths.clone());
                        sh.tune(format!("Best settings for {title}"), move || {
                            let errs = crate::boost::best_for_game(&e, &ps);
                            if errs.is_empty() { format!("{e}: best settings applied and checked.") } else { format!("{e}: {}", errs.join("; ")) }
                        });
                    }
                    if ui.button("Reset").clicked() {
                        let e = exe.clone();
                        sh.change(format!("Reset {title}"), move || match crate::boost::reset_game(&e) {
                            Ok(_) => format!("{e}: put back to how it was."),
                            Err(x) => format!("{e}: {x}"),
                        });
                    }
                });
                for pr in crate::boost::INI_PRESETS.iter().filter(|p| p.game.eq_ignore_ascii_case(&exe)) {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(pr.title).strong());
                        if crate::boost::preset_applied(pr) {
                            chip(ui, "applied", GOOD);
                            if ui.small_button("Reset preset").clicked() {
                                self.preset_msg = match crate::boost::reset_preset(pr) {
                                    Ok(n) => format!("{n} settings file(s) put back."),
                                    Err(e) => e,
                                };
                            }
                        } else if ui.small_button("Apply preset").clicked() {
                            self.preset_msg = match crate::boost::apply_preset(pr) {
                                Ok(n) => format!("{}: written to {n} settings file(s). The original is kept for Reset.", pr.title),
                                Err(e) => e,
                            };
                        }
                    });
                    ui.label(RichText::new(pr.what).color(MUTED).size(12.0));
                }
            });
            ui.add_space(4.0);
        }
        status_line(ui, &self.preset_msg);
        ui.horizontal(|ui| {
            if ui.button("Reset network priority for all games").clicked() {
                sh.change("Network priority", || format!("Network priority removed for {} game(s).", crate::boost::reset_qos()));
            }
            help_box(ui, "boost.set_qos");
        });
    }
}

// ================================================================== Smart Tune

#[derive(Default)]
pub struct Tune {
    list: Vec<crate::tune::Tweak>,
    states: Vec<(bool, bool)>,
    seen: u64,
    dns: Bg<Vec<crate::dns::DnsChoice>>,
    pf_min: String,
    pf_max: String,
    msg: String,
}

impl Tune {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Smart Tune", "Windows settings for gaming, chosen for your hardware. Each one is read back from Windows, so the switch shows what is really set.", "page.Smart Tune");
        let Some(hw) = sh.hw.clone() else {
            ui.spinner();
            ui.label("Reading your hardware...");
            return;
        };
        let laptop = sh.laptop();
        if self.list.is_empty() || self.seen != sh.changes {
            self.list = crate::tune::build(&hw, laptop);
            self.states = self.list.iter().map(|t| (t.is_on(), t.app_set())).collect();
            self.seen = sh.changes;
        }
        let (rec, why) = crate::tune::recommend_level(&hw, laptop);
        card(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.add_sized([230.0, 40.0], egui::Button::new(RichText::new("Best optimize (one click)").size(16.0).strong()).fill(ACCENT_DIM)).clicked() {
                    let (h, l) = (hw.clone(), laptop);
                    sh.tune("Best optimize", move || best_optimize(&h, l));
                }
                if ui.button("Revert all").clicked() {
                    let (h, l) = (hw.clone(), laptop);
                    sh.confirm("Revert all Smart Tune settings?", "Every setting this app changed on this page goes back to the value you had before.", move || {
                        let mut n = 0;
                        for t in crate::tune::build(&h, l) {
                            if matches!(crate::tune::revert_one(&t, "Revert all"), Ok(true)) {
                                n += 1;
                            }
                        }
                        format!("{n} setting(s) put back.")
                    });
                }
            });
            help_box(ui, "btn.bestoptimize");
            ui.add_space(4.0);
            ui.label(RichText::new(format!("Recommended level for this PC: {rec}. {why}")).color(MUTED));
            ui.horizontal_wrapped(|ui| {
                for l in crate::tune::LEVELS {
                    let b = ui.button(if l.name == rec { RichText::new(format!("{} ★", l.name)).color(ACCENT) } else { RichText::new(l.name) });
                    let clicked = b.clicked();
                    b.on_hover_text(l.detail);
                    if clicked {
                        let (h, lap, ids) = (hw.clone(), laptop, l.ids);
                        let name = l.name;
                        sh.tune(format!("Level {name}"), move || {
                            let (mut ok, mut bad) = (0, 0);
                            for t in crate::tune::build(&h, lap).into_iter().filter(|t| ids.contains(&t.id) && t.skip.is_none() && !t.is_on()) {
                                match crate::tune::apply_one(&t, name) {
                                    Ok(true) => ok += 1,
                                    _ => bad += 1,
                                }
                            }
                            format!("Level {name}: {ok} setting(s) turned on{}.", if bad > 0 { format!(", {bad} did not stick") } else { String::new() })
                        });
                    }
                }
            });
        });
        let mut groups: Vec<&str> = vec![];
        for t in &self.list {
            if !groups.contains(&t.group) {
                groups.push(t.group);
            }
        }
        for g in groups {
            section(ui, g, "");
            for (i, t) in self.list.iter().enumerate().filter(|(_, t)| t.group == g) {
                let (on, mine) = self.states[i];
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut v = on;
                        let enabled = t.skip.is_none();
                        let r = ui.add_enabled(enabled, egui::Checkbox::new(&mut v, RichText::new(t.title).strong().size(15.0)));
                        if r.changed() {
                            let tt = t.clone();
                            if v {
                                sh.tune(t.title, move || match crate::tune::apply_one(&tt, "") {
                                    Ok(true) => format!("{}: on and checked.{}", tt.title, if tt.restart { " Restart (or sign out) to finish." } else { "" }),
                                    Ok(false) => format!("{}: Windows or a policy changed it back.", tt.title),
                                    Err(e) => format!("{}: {e}", tt.title),
                                });
                            } else {
                                sh.change(t.title, move || match crate::tune::revert_one(&tt, "") {
                                    Ok(true) => format!("{}: put back to your previous value.", tt.title),
                                    Ok(false) => format!("{}: this app did not set it, so it was left as it is.", tt.title),
                                    Err(e) => format!("{}: {e}", tt.title),
                                });
                            }
                        }
                        chip(ui, t.benefit, ACCENT);
                        chip(ui, &format!("{} risk", t.risk), risk_color(t.risk));
                        if t.restart {
                            chip(ui, "restart", MUTED);
                        }
                        if t.optional {
                            chip(ui, "your choice", MUTED);
                        }
                        if mine {
                            if ui.small_button("Reset").on_hover_text("Write back the value you had before").clicked() {
                                let tt = t.clone();
                                sh.change(t.title, move || match crate::tune::revert_one(&tt, "reset") {
                                    Ok(_) => format!("{}: put back.", tt.title),
                                    Err(e) => e,
                                });
                            }
                        }
                    });
                    ui.label(t.why);
                    if let Some(s) = &t.skip {
                        ui.label(RichText::new(s).color(WARN));
                    }
                    ui.label(RichText::new(format!("Now: {}", t.current())).color(MUTED).size(11.5));
                    help_box(ui, &format!("tune.{}", t.id));
                });
                ui.add_space(3.0);
            }
        }

        section(ui, "Hardware notes", "Things that can only be changed in the BIOS or by you.");
        for f in crate::tune::advice(&hw) {
            card(ui, |ui| {
                ui.label(RichText::new(&f.title).strong());
                ui.label(&f.detail);
            });
        }

        // ---------------- DNS
        section(ui, "DNS speed", "Times how fast each DNS service answers from your connection. A faster one makes sites and logins start quicker; it does not lower in-game ping.");
        card(ui, |ui| {
            self.dns.poll();
            ui.horizontal(|ui| {
                if ui.add_enabled(!self.dns.busy(), egui::Button::new("Test DNS speed")).clicked() {
                    self.dns.start(&sh.ctx, || {
                        let mut l = crate::dns::choices(crate::dns::active_nic().as_ref());
                        for c in l.iter_mut() {
                            crate::dns::measure(c);
                        }
                        l
                    });
                }
                if self.dns.busy() {
                    ui.spinner();
                    ui.label("Testing, about 10 seconds...");
                }
                if crate::dns::has_backup() && ui.button("Reset my DNS").clicked() {
                    sh.change("DNS", || crate::dns::restore().map(|_| "Your previous DNS is back.".to_string()).unwrap_or_else(|e| e));
                }
            });
            if let Some(l) = &self.dns.val {
                for c in l {
                    ui.label(format!("{} ({}):  {}   {}/{}", c.name, c.servers[0], if c.ms < 0.0 { "no reliable answer".into() } else { format!("{:.0} ms", c.ms) }, c.answered, c.sent));
                }
                match crate::dns::better(l) {
                    None => {
                        ui.label(RichText::new("Keep your current DNS. No other one is clearly faster.").color(GOOD));
                    }
                    Some(b) => {
                        ui.label(RichText::new(format!("{} is clearly faster.", b.name)).color(ACCENT));
                        if ui.button(format!("Use {}", b.name)).clicked() {
                            let s = b.servers.clone();
                            let n = b.name.clone();
                            sh.tune("DNS", move || crate::dns::apply(&s).map(|_| format!("Now using {n}.")).unwrap_or_else(|e| e));
                        }
                    }
                }
            }
        });

        // ---------------- page file
        section(ui, "Virtual memory", "Page file size that suits your RAM. It prevents out-of-memory crashes; it does not add FPS.");
        card(ui, |ui| {
            let row = crate::pagefile::row_for(hw.ram_total_gb);
            if self.pf_min.is_empty() {
                self.pf_min = row.min.to_string();
                self.pf_max = row.max.to_string();
            }
            ui.label(RichText::new(format!("Saved setting: {}", crate::pagefile::describe(&crate::pagefile::read()))).strong());
            let fm = crate::pagefile::file_mb();
            ui.label(RichText::new(format!("{}{}", if crate::pagefile::restart_needed() { "Restart needed: Windows still uses the old size until you restart. " } else { "" }, if fm > 0 { format!("Page file on disk right now: {fm} MB.") } else { String::new() })).color(MUTED));
            egui::Grid::new("pftable").striped(true).show(ui, |ui| {
                ui.label("Your RAM");
                ui.label("Start (MB)");
                ui.label("Max (MB)");
                ui.end_row();
                for r in crate::pagefile::TABLE {
                    let own = std::ptr::eq(r, row);
                    let t = |s: String| if own { RichText::new(s).color(ACCENT).strong() } else { RichText::new(s) };
                    ui.label(t(format!("{}{}", r.label, if own { "  (this PC)" } else { "" })));
                    ui.label(t(r.min.to_string()));
                    ui.label(t(r.max.to_string()));
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Start (MB)");
                ui.add(egui::TextEdit::singleline(&mut self.pf_min).desired_width(80.0));
                ui.label("Maximum (MB)");
                ui.add(egui::TextEdit::singleline(&mut self.pf_max).desired_width(80.0));
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button("Apply these sizes").clicked() {
                    match (self.pf_min.trim().parse::<i64>(), self.pf_max.trim().parse::<i64>()) {
                        (Ok(lo), Ok(hi)) => sh.tune("Virtual memory", move || crate::pagefile::save(lo, hi).unwrap_or_else(|e| e)),
                        _ => self.msg = "Not applied. Type whole numbers in MB.".into(),
                    }
                }
                if ui.button(format!("Use recommended ({} / {})", row.min, row.max)).clicked() {
                    let (lo, hi) = (row.min as i64, row.max as i64);
                    sh.tune("Virtual memory", move || crate::pagefile::save(lo, hi).unwrap_or_else(|e| e));
                }
                if ui.button("Let Windows manage").clicked() {
                    sh.tune("Virtual memory", || crate::pagefile::write(vec![crate::pagefile::MANAGED.into()]).unwrap_or_else(|e| e));
                }
                if ui.button("Reset").clicked() {
                    sh.change("Virtual memory", || crate::pagefile::undo().map(|_| format!("Put back to {}. Restart to apply.", crate::pagefile::describe(&crate::pagefile::read()))).unwrap_or_else(|e| e));
                }
            });
            status_line(ui, &self.msg);
        });
    }
}

// ================================================================== Processes

#[derive(Default)]
pub struct Procs {
    sort: usize,
    filter: String,
}

impl Procs {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Processes", "Running programs grouped by name, with CPU, GPU, memory and video memory use. Read only.", "page.Processes");
        let s = sh.sample.lock().map(|s| s.clone()).unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label("Sort by");
            for (i, n) in ["CPU", "GPU", "Memory", "Video memory", "Name"].iter().enumerate() {
                if ui.selectable_label(self.sort == i, *n).clicked() {
                    self.sort = i;
                }
            }
            ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("filter").desired_width(160.0));
        });
        if !s.gpu_ok && !s.gpu_reason.is_empty() {
            ui.label(RichText::new(format!("GPU per program: {}", s.gpu_reason)).color(MUTED));
        }
        let mut rows = s.rows.clone();
        let f = self.filter.to_lowercase();
        rows.retain(|r| f.is_empty() || r.name.to_lowercase().contains(&f));
        match self.sort {
            0 => rows.sort_by(|a, b| b.cpu.total_cmp(&a.cpu)),
            1 => rows.sort_by(|a, b| b.gpu.total_cmp(&a.gpu)),
            2 => rows.sort_by(|a, b| b.ram_mb.total_cmp(&a.ram_mb)),
            3 => rows.sort_by(|a, b| b.vram_mb.total_cmp(&a.vram_mb)),
            _ => rows.sort_by_key(|a| a.name.to_lowercase()),
        }
        card(ui, |ui| {
            egui::Grid::new("procs").striped(true).num_columns(6).min_col_width(80.0).show(ui, |ui| {
                for h in ["Program", "CPU", "GPU", "Memory", "Video memory", ""] {
                    ui.label(RichText::new(h).strong());
                }
                ui.end_row();
                for r in rows.iter().take(150) {
                    ui.label(if r.is_game { RichText::new(r.display()).color(ACCENT) } else { RichText::new(r.display()) });
                    ui.label(format!("{:.1}%", r.cpu));
                    ui.label(if s.gpu_ok { format!("{:.0}%", r.gpu) } else { "-".into() });
                    ui.label(mb(r.ram_mb));
                    ui.label(if r.vram_mb > 0.5 { mb(r.vram_mb) } else { "-".into() });
                    if !r.path.is_empty() && ui.small_button("Folder").clicked() {
                        let _ = std::process::Command::new("explorer.exe").arg(format!("/select,{}", r.path)).spawn();
                    } else if r.path.is_empty() {
                        ui.label("");
                    }
                    ui.end_row();
                }
            });
        });
    }
}

// ================================================================== App Profiles

#[derive(Default)]
pub struct Profiles {
    list: Bg<Vec<crate::profiles::ProgEntry>>,
    seen: u64,
    filter: String,
}

fn combo(ui: &mut egui::Ui, id: String, cur: i32, vals: &[i32], texts: &[&str]) -> Option<i32> {
    let mut out = None;
    let i = vals.iter().position(|v| *v == cur).unwrap_or(0);
    egui::ComboBox::from_id_salt(id).selected_text(texts[i]).width(130.0).show_ui(ui, |ui| {
        for (j, t) in texts.iter().enumerate() {
            if ui.selectable_label(i == j, *t).clicked() && i != j {
                out = Some(vals[j]);
            }
        }
    });
    out
}

impl Profiles {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "App Profiles", "Priority, graphics card and fullscreen behaviour per program. Windows applies them itself, even when this app is closed. Anti-cheat and Windows' own programs are never changed.", "page.App Profiles");
        self.list.poll();
        if (self.list.val.is_none() || self.seen != sh.changes) && !self.list.busy() {
            self.seen = sh.changes;
            self.list.start(&sh.ctx, crate::profiles::build_catalog);
        }
        ui.horizontal(|ui| {
            if ui.button(RichText::new("Set up all my games").color(ACCENT)).clicked() {
                let list = self.list.val.clone().unwrap_or_default();
                sh.tune("Set up all my games", move || {
                    let mut n = 0;
                    let mut errs = vec![];
                    for e in list.iter().filter(|e| e.kind == "Game") {
                        let ifeo = crate::boost::profile_for(&e.exe).map(|p| p.ifeo_ok).unwrap_or(true);
                        let r = crate::profiles::apply(e, 3, 3, 2, true, ifeo, true);
                        if r.is_empty() {
                            n += 1;
                        } else {
                            errs.extend(r);
                        }
                    }
                    format!("{n} game(s) set up.{}", if errs.is_empty() { String::new() } else { format!(" Problems: {}", errs.join("; ")) })
                });
            }
            help_box(ui, "btn.setupgames");
            if ui.button("Recommended priorities").clicked() {
                let list = self.list.val.clone().unwrap_or_default();
                sh.tune("Recommended priorities", move || {
                    let plan = crate::profiles::plan(&list);
                    let mut n = 0;
                    for a in &plan {
                        if let Some(e) = list.iter().find(|e| e.exe == a.exe) {
                            if crate::profiles::apply(e, a.cpu, a.io, -1, false, true, false).is_empty() {
                                n += 1;
                            }
                        }
                    }
                    format!("{n} program(s) given recommended priorities.")
                });
            }
            if ui.button("Reset all programs").clicked() {
                sh.confirm("Reset all app profiles?", "Every program this app changed goes back to its saved original.", || format!("{} program(s) put back.", crate::profiles::reset_all()));
            }
            ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("filter").desired_width(150.0));
        });
        let Some(list) = self.list.val.clone() else {
            ui.spinner();
            return;
        };
        let f = self.filter.to_lowercase();
        for e in list.iter().filter(|e| f.is_empty() || e.exe.to_lowercase().contains(&f) || e.owner_text().to_lowercase().contains(&f)) {
            card(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&e.exe).strong());
                    chip(ui, &e.kind, if e.kind == "Game" { ACCENT } else { MUTED });
                    if e.running {
                        chip(ui, "running", GOOD);
                    }
                    ui.label(RichText::new(e.owner_text()).color(MUTED).size(11.5));
                });
                if crate::profiles::is_protected(&e.exe) {
                    ui.label(RichText::new("Protected: never changed.").color(MUTED));
                    return;
                }
                ui.horizontal_wrapped(|ui| {
                    let blocked = crate::profiles::ifeo_blocked(&e.exe);
                    ui.label("CPU");
                    if !blocked {
                        if let Some(v) = combo(ui, format!("cpu{}", e.exe), e.st.cpu, crate::profiles::CPU_VALS, crate::profiles::CPU_TEXT) {
                            let x = e.clone();
                            sh.tune("CPU priority", move || err_or(crate::profiles::apply(&x, v, x.st.io, -1, false, true, false), &x.exe));
                        }
                        ui.label("Disk");
                        if let Some(v) = combo(ui, format!("io{}", e.exe), e.st.io, crate::profiles::IO_VALS, crate::profiles::IO_TEXT) {
                            let x = e.clone();
                            sh.tune("Disk priority", move || err_or(crate::profiles::apply(&x, x.st.cpu, v, -1, false, true, false), &x.exe));
                        }
                    } else {
                        ui.label(RichText::new("anti-cheat: not set").color(MUTED));
                    }
                    if !e.paths.is_empty() {
                        ui.label("Graphics");
                        if let Some(v) = combo(ui, format!("gpu{}", e.exe), e.st.gpu, crate::profiles::GPU_VALS, crate::profiles::GPU_TEXT) {
                            let x = e.clone();
                            sh.tune("Graphics", move || err_or(crate::profiles::apply(&x, -1, -1, v, x.st.fso, false, true), &x.exe));
                        }
                        let mut fso = e.st.fso;
                        if ui.checkbox(&mut fso, "Fullscreen optimizations off").changed() {
                            let x = e.clone();
                            sh.tune("Fullscreen", move || err_or(crate::profiles::apply(&x, -1, -1, x.st.gpu, fso, false, true), &x.exe));
                        }
                    }
                    if crate::profiles::has_backup(&e.exe) && ui.small_button("Reset").clicked() {
                        let x = e.clone();
                        sh.change("Reset", move || crate::profiles::reset(&x).unwrap_or_else(|| format!("{} put back.", x.exe)));
                    }
                });
            });
            ui.add_space(3.0);
        }
    }
}

fn err_or(errs: Vec<String>, exe: &str) -> String {
    if errs.is_empty() { format!("{exe}: saved and checked.") } else { format!("{exe}: {}", errs.join("; ")) }
}

// ================================================================== Overlays

#[derive(Default)]
pub struct Overlays {
    cats: Bg<Vec<crate::overlays::Category>>,
    seen: u64,
}

impl Overlays {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Game Overlays", "Every program that can load into your games, each in its own box with what stops working if you block it. RivaTuner, OBS capture, the Steam shader cache and graphics drivers are locked so they are never blocked by mistake.", "over.cat");
        self.cats.poll();
        if (self.cats.val.is_none() || self.seen != sh.changes) && !self.cats.busy() {
            self.seen = sh.changes;
            self.cats.start(&sh.ctx, crate::overlays::categories);
        }
        let Some(cats) = self.cats.val.clone() else {
            ui.spinner();
            ui.label("Looking for overlays...");
            return;
        };
        if cats.is_empty() {
            ui.label("No overlays were found on this PC.");
        }
        if ui.button("Block every overlay that is not locked").clicked() {
            sh.confirm("Block all overlays?", "Every overlay below that is not locked is blocked. RivaTuner, OBS, the Steam shader cache and driver add-ons stay as they are.", || {
                let mut n = 0;
                let mut errs = vec![];
                for mut c in crate::overlays::categories().into_iter().filter(|c| !c.locked) {
                    match crate::overlays::set_category(&mut c, true) {
                        Ok(_) => n += 1,
                        Err(e) => errs.push(e),
                    }
                }
                format!("{n} overlay group(s) blocked.{}", if errs.is_empty() { String::new() } else { format!(" Problems: {}", errs.join("; ")) })
            });
        }
        for c in cats {
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(c.name).strong().size(16.0));
                    if c.locked {
                        chip(ui, "locked: kept on", GOOD);
                    } else if c.blocked() {
                        chip(ui, "blocked", WARN);
                    } else {
                        chip(ui, "loads into games", ACCENT);
                    }
                    if c.running {
                        chip(ui, "running now", MUTED);
                    }
                    if !c.locked {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let blocked = c.blocked();
                            if ui.button(if blocked { "Allow again" } else { "Block" }).clicked() {
                                let mut cc = c.clone();
                                sh.change(c.name, move || match crate::overlays::set_category(&mut cc, !blocked) {
                                    Ok(_) => format!("{}: {}.", cc.name, if blocked { "allowed again" } else { "blocked" }),
                                    Err(e) => format!("{}: {e}", cc.name),
                                });
                            }
                        });
                    }
                });
                ui.label(c.what);
                ui.label(RichText::new(format!("{} {}", if c.locked { "Always kept on:" } else { "If you block it:" }, c.if_blocked)).color(if c.locked { GOOD } else { WARN }));
                egui::CollapsingHeader::new(RichText::new(format!("Files and layers ({})", c.dx_files.len() + c.vk.len())).size(12.0).color(MUTED)).id_salt(format!("ov{}", c.id)).show(ui, |ui| {
                    for f in &c.dx_files {
                        ui.label(RichText::new(format!("{}  {}", if crate::overlays::is_blocked(f) { "[blocked]" } else { "[loads]" }, f)).monospace().size(11.0));
                    }
                    for l in &c.vk {
                        ui.label(RichText::new(format!("Vulkan: {}  {}  ({})", if l.enabled { "[on]" } else { "[off]" }, crate::overlays::layer_name(&l.json), crate::overlays::layer_note(l))).size(11.5));
                    }
                });
            });
            ui.add_space(4.0);
        }
    }
}
