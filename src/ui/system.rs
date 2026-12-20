//! System and app pages: Clean, Debloat, Startup, Installed Apps, Install Apps, Updates, Taskbar, Crash Center, Settings.

use super::*;
use crate::core::{Settings, bytes};
use std::sync::atomic::Ordering::Relaxed;

// ================================================================== Clean

#[derive(Default)]
pub struct Clean {
    items: Vec<crate::clean::CleanItem>,
    sizes: Bg<Vec<(String, i64)>>,
    job: Option<Arc<crate::clean::Job>>,
    run: Bg<()>,
    sched: Option<String>,
}

impl Clean {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Clean & Optimize", "Deletes the temporary files and caches you tick, frees cached memory and runs SSD TRIM. Your documents, saves and sign-ins are never touched.", "page.Clean and Optimize");
        if self.items.is_empty() {
            self.items = crate::clean::build();
        }
        if self.sizes.poll() {
            if let Some(v) = &self.sizes.val {
                for (id, s) in v {
                    if let Some(c) = self.items.iter_mut().find(|c| &c.id == id) {
                        c.size = *s;
                    }
                }
            }
        }
        if self.run.poll() {
            self.sizes.val = None;
            sh.changes += 1;
        }
        let running = self.run.busy();
        card(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.add_enabled(!running && !self.sizes.busy(), egui::Button::new("Scan sizes")).clicked() {
                    let job = crate::clean::Job::new();
                    self.sizes.start(&sh.ctx, move || crate::clean::build().iter().map(|c| (c.id.to_string(), (c.scan)(&job).unwrap_or(-1))).collect());
                }
                if self.sizes.busy() {
                    ui.spinner();
                }
                let sel: Vec<&'static str> = self.items.iter().filter(|c| c.selected).map(|c| c.id).collect();
                if ui.add_enabled(!running && !sel.is_empty(), egui::Button::new(RichText::new(format!("Clean {} selected", sel.len())).color(ACCENT))).clicked() {
                    let job = crate::clean::Job::new();
                    self.job = Some(job.clone());
                    self.run.start(&sh.ctx, move || {
                        for c in crate::clean::build().iter().filter(|c| sel.contains(&c.id)) {
                            if crate::clean::run_item(c, &job).is_err() {
                                break;
                            }
                        }
                        job.note(format!("Finished. Freed {}, skipped {}, errors {}", bytes(job.freed.load(Relaxed) as f64), job.skipped.load(Relaxed), job.errors.load(Relaxed)));
                    });
                }
                if running {
                    if let Some(j) = &self.job {
                        let paused = j.paused.load(Relaxed);
                        if ui.button(if paused { "Resume" } else { "Pause" }).clicked() {
                            j.paused.store(!paused, Relaxed);
                        }
                        if ui.button("Cancel").clicked() {
                            j.cancel();
                        }
                    }
                }
            });
            if let Some(j) = &self.job {
                ui.label(RichText::new(format!(
                    "{}  {}   freed {}   files {}   skipped {}   errors {}",
                    j.operation.lock().map(|s| s.clone()).unwrap_or_default(),
                    if running { "(working)" } else { "" },
                    bytes(j.freed.load(Relaxed) as f64),
                    j.cleaned.load(Relaxed),
                    j.skipped.load(Relaxed),
                    j.errors.load(Relaxed)
                )));
                if running {
                    ui.label(RichText::new(j.current.lock().map(|s| s.clone()).unwrap_or_default()).color(MUTED).size(11.0));
                }
                egui::ScrollArea::vertical().max_height(160.0).stick_to_bottom(true).id_salt("cleanlog").show(ui, |ui| {
                    ui.label(RichText::new(j.lines_from(0).0.join("\n")).monospace().size(11.5));
                });
            }
        });
        let mut group = "";
        for c in self.items.iter_mut() {
            if c.group != group {
                group = c.group;
                section(ui, group, "");
            }
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut c.selected, RichText::new(c.title).strong()).changed() {
                        Settings::set_bool(&format!("clean2_{}", c.id), c.selected);
                    }
                    chip(ui, &format!("{} risk", c.risk), risk_color(c.risk));
                    if c.recommended {
                        chip(ui, "recommended", GOOD);
                    }
                    ui.label(RichText::new(if c.size >= 0 { bytes(c.size as f64) } else { String::new() }).color(ACCENT));
                });
                ui.label(c.detail);
                help_box(ui, &format!("clean.{}", c.id));
            });
            ui.add_space(3.0);
        }
        section(ui, "Routine clean on a schedule", "Runs only the light, recommended items (no shader caches, Recycle Bin or event logs).");
        card(ui, |ui| {
            let cur = self.sched.get_or_insert_with(|| crate::clean::schedule_state().to_string()).clone();
            ui.horizontal(|ui| {
                for m in ["Off", "Weekly", "Monthly"] {
                    if ui.selectable_label(cur == m, m).clicked() && cur != m {
                        self.sched = Some(m.to_string());
                        sh.change("Clean schedule", move || crate::clean::set_schedule(m).map(|_| format!("Routine clean: {m}.")).unwrap_or_else(|e| e));
                    }
                }
            });
            ui.label(RichText::new(format!("Last TRIM: {}", if crate::clean::last_trim().is_empty() { "not run in this session".into() } else { crate::clean::last_trim() })).color(MUTED));
        });
    }
}

// ================================================================== Debloat

#[derive(Default)]
pub struct Debloat {
    tab: usize,
    apps: Bg<Result<Vec<crate::debloat::BloatApp>, String>>,
    sel: std::collections::HashSet<String>,
    seen: u64,
}

impl Debloat {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Debloat", "Remove Windows apps you never use, and switch off services you do not need. Grouped by category, with the risk shown.", "page.Debloat");
        ui.horizontal(|ui| {
            if ui.selectable_label(self.tab == 0, "Windows apps").clicked() {
                self.tab = 0;
            }
            if ui.selectable_label(self.tab == 1, "Services").clicked() {
                self.tab = 1;
            }
        });
        if self.tab == 0 {
            self.apps.poll();
            if (self.apps.val.is_none() || self.seen != sh.changes) && !self.apps.busy() {
                self.seen = sh.changes;
                self.apps.start(&sh.ctx, crate::debloat::scan);
            }
            let list = match &self.apps.val {
                None => {
                    ui.spinner();
                    ui.label("Reading the Store apps...");
                    return;
                }
                Some(Err(e)) => {
                    ui.label(RichText::new(e).color(BAD));
                    return;
                }
                Some(Ok(l)) => l.clone(),
            };
            if self.sel.is_empty() {
                self.sel = list.iter().filter(|a| a.selected).map(|a| a.full_name.clone()).collect();
            }
            let chosen: Vec<crate::debloat::BloatApp> = list.iter().filter(|a| self.sel.contains(&a.full_name)).cloned().collect();
            ui.horizontal(|ui| {
                if ui.add_enabled(!chosen.is_empty(), egui::Button::new(RichText::new(format!("Remove {} selected", chosen.len())).color(ACCENT))).clicked() {
                    let names = chosen.iter().map(|a| a.title.clone()).collect::<Vec<_>>().join(", ");
                    let c2 = chosen.clone();
                    sh.confirm_tune("Remove these apps?", format!("{names}\n\nThey are removed for your account. You can reinstall any of them free from the Microsoft Store."), move || {
                        let (mut ok, mut errs) = (0, vec![]);
                        for a in &c2 {
                            match crate::debloat::remove(a) {
                                Ok(_) => ok += 1,
                                Err(e) => errs.push(format!("{}: {e}", a.title)),
                            }
                        }
                        format!("{ok} app(s) removed.{}", if errs.is_empty() { String::new() } else { format!(" Not removed: {}", errs.join("; ")) })
                    });
                }
                if ui.button("Select recommended").clicked() {
                    self.sel = list.iter().filter(|a| a.recommended).map(|a| a.full_name.clone()).collect();
                }
                if ui.button("Select none").clicked() {
                    self.sel.clear();
                    self.sel.insert(String::new());
                }
            });
            if !list.iter().any(|a| a.recommended) {
                card(ui, |ui| {
                    ui.label(RichText::new("Nothing on the list is left to remove").font(super::semibold(15.0)).color(GOOD));
                    ui.label(RichText::new(format!("None of the {} apps this page recommends removing is installed on this PC.", crate::debloat::CATALOG.len())).color(MUTED));
                });
            }
            let mut cat = String::new();
            for a in list.iter().filter(|a| a.recommended || a.category != crate::debloat::OTHER) {
                if a.category != cat {
                    cat = a.category.clone();
                    section(ui, &cat, "");
                }
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut on = self.sel.contains(&a.full_name);
                        if ui.checkbox(&mut on, RichText::new(&a.title).strong()).changed() {
                            if on {
                                self.sel.insert(a.full_name.clone());
                            } else {
                                self.sel.remove(&a.full_name);
                            }
                        }
                        chip(ui, &format!("{} risk", a.risk), risk_color(&a.risk));
                        if a.recommended {
                            chip(ui, "recommended", GOOD);
                        }
                    });
                    ui.label(RichText::new(&a.why).color(MUTED));
                });
                ui.add_space(2.0);
            }
            let others: Vec<&crate::debloat::BloatApp> = list.iter().filter(|a| !a.recommended && a.category == crate::debloat::OTHER).collect();
            if !others.is_empty() {
                ui.add_space(8.0);
                egui::CollapsingHeader::new(RichText::new(format!("Other Store apps on this PC ({}) - not recommended, only if you know what they are", others.len())).color(MUTED)).id_salt("other_store").default_open(false).show(ui, |ui| {
                    for a in others {
                        let mut on = self.sel.contains(&a.full_name);
                        if ui.checkbox(&mut on, &a.title).changed() {
                            if on {
                                self.sel.insert(a.full_name.clone());
                            } else {
                                self.sel.remove(&a.full_name);
                            }
                        }
                    }
                });
            }
            let removed = crate::debloat::removed();
            if !removed.is_empty() {
                section(ui, "Removed by this app", "Reinstall opens the app's free Microsoft Store page.");
                for (fam, title, when) in removed.iter().take(40) {
                    ui.horizontal(|ui| {
                        ui.label(format!("{title}  ({when})"));
                        if ui.small_button("Reinstall").clicked() {
                            crate::debloat::reinstall(fam);
                        }
                    });
                }
            }
        } else {
            let list = crate::debloat::catalog();
            let mut cat = "";
            for s in list.iter().filter(|s| s.exists) {
                if s.def.category != cat {
                    cat = s.def.category;
                    section(ui, cat, "");
                }
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut off = s.start == 4;
                        if ui.checkbox(&mut off, RichText::new(s.def.title).strong()).changed() {
                            let x = s.clone();
                            if off {
                                sh.tune(s.def.title, move || crate::debloat::disable(&x).map(|_| format!("{} disabled.", x.def.title)).unwrap_or_else(|e| e));
                            } else {
                                sh.change(s.def.title, move || crate::debloat::restore(&x).map(|_| format!("{} restored.", x.def.title)).unwrap_or_else(|e| e));
                            }
                        }
                        chip(ui, &format!("{} risk", s.def.risk), risk_color(s.def.risk));
                        ui.label(RichText::new(format!("{}  ({})", crate::debloat::start_text(s), s.def.name)).color(MUTED).size(11.5));
                    });
                    ui.label(s.def.why);
                    help_box(ui, &format!("svc.{}", s.def.name));
                });
                ui.add_space(2.0);
            }
        }
    }
}

// ================================================================== Startup

#[derive(Default)]
pub struct Startup {
    items: Bg<Vec<crate::startup::StartItem>>,
    seen: u64,
}

impl Startup {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Startup & Services", "Choose what starts with Windows. Nothing is ever deleted. Security, graphics, audio, network and anti-cheat entries are locked.", "page.Startup and Services");
        self.items.poll();
        if (self.items.val.is_none() || self.seen != sh.changes) && !self.items.busy() {
            self.seen = sh.changes;
            self.items.start(&sh.ctx, || {
                let mut v = crate::startup::run_items();
                v.extend(crate::startup::task_items());
                v.extend(crate::startup::service_items(true));
                v.extend(crate::startup::optional_windows_items());
                v
            });
        }
        if ui.button("Reset all startup changes").clicked() {
            sh.confirm("Reset all startup changes?", "Every startup item, task and service this app changed goes back to how it was.", || format!("{} item(s) put back.", crate::startup::reset_all()));
        }
        let Some(list) = self.items.val.clone() else {
            ui.spinner();
            return;
        };
        let secs: [(&str, &str, fn(&crate::startup::StartItem) -> bool); 4] = [
            ("Startup apps", "sec.Startup apps", |s| matches!(s.kind, crate::startup::Kind::Run | crate::startup::Kind::Folder)),
            ("Scheduled tasks at sign-in", "sec.Scheduled tasks at sign-in", |s| s.kind == crate::startup::Kind::Task),
            ("Background services from installed apps", "sec.Background services from installed apps", |s| s.kind == crate::startup::Kind::Service && !crate::startup::OPTIONAL.iter().any(|o| o.0.eq_ignore_ascii_case(&s.svc_name))),
            ("Optional Windows services", "sec.Optional Windows services", |s| s.kind == crate::startup::Kind::Service && crate::startup::OPTIONAL.iter().any(|o| o.0.eq_ignore_ascii_case(&s.svc_name))),
        ];
        for (title, key, f) in secs {
            section(ui, title, "");
            help_box(ui, key);
            for s in list.iter().filter(|s| f(s)) {
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut on = s.enabled;
                        let r = ui.add_enabled(!s.protected, egui::Checkbox::new(&mut on, RichText::new(&s.name).strong()));
                        if r.changed() {
                            let mut x = s.clone();
                            sh.tune(s.name.clone(), move || crate::startup::set_enabled(&mut x, on).map(|_| format!("{}: {}.", x.name, if on { "starts with Windows" } else { "no longer starts by itself" })).unwrap_or_else(|e| format!("{}: {e}", x.name)));
                        }
                        if s.protected {
                            chip(ui, "locked", MUTED);
                        } else if s.enabled {
                            chip(ui, "starts with Windows", GOOD);
                        } else {
                            chip(ui, "off", MUTED);
                        }
                        ui.label(RichText::new(&s.source).color(MUTED).size(11.5));
                        if crate::startup::changed(s) && ui.small_button("Reset").clicked() {
                            let mut x = s.clone();
                            sh.change(s.name.clone(), move || match crate::startup::reset(&mut x) {
                                Ok(_) => format!("{}: put back.", x.name),
                                Err(e) => e,
                            });
                        }
                    });
                    if !s.reason.is_empty() {
                        ui.label(RichText::new(&s.reason).color(MUTED).size(12.0));
                    }
                    ui.label(RichText::new(&s.command).monospace().size(10.5).color(MUTED));
                });
                ui.add_space(2.0);
            }
        }
    }
}

// ================================================================== Installed apps

#[derive(Default)]
pub struct Installed {
    list: Bg<Vec<crate::apps::AppRow>>,
    seen: u64,
    filter: String,
    left: Bg<(String, Vec<crate::apps::LeftoverItem>)>,
    sel: std::collections::HashSet<String>,
    msg: String,
}

impl Installed {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Installed Apps", "Uninstall programs with their own uninstaller, then find what they left behind. Leftovers go to the Recycle Bin and registry keys are backed up first.", "page.Installed Apps");
        self.list.poll();
        if (self.list.val.is_none() || self.seen != sh.changes) && !self.list.busy() {
            self.seen = sh.changes;
            self.list.start(&sh.ctx, || {
                let mut v = crate::apps::read_installed();
                v.extend(crate::apps::games_as_rows());
                v.sort_by_key(|a| a.name.to_lowercase());
                v
            });
        }
        if self.left.poll() {
            self.sel = self.left.val.as_ref().map(|(_, l)| l.iter().filter(|x| x.selected).map(|x| x.path.clone()).collect()).unwrap_or_default();
        }
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("search").desired_width(200.0));
            if ui.add_enabled(!self.left.busy(), egui::Button::new("Find all leftovers")).clicked() {
                self.left.start(&sh.ctx, || ("apps uninstalled earlier".to_string(), crate::apps::orphan_scan()));
            }
            help_box(ui, "btn.leftovers");
        });
        status_line(ui, &self.msg);
        if self.left.busy() {
            ui.spinner();
        }
        if let Some((app, items)) = self.left.val.clone() {
            card(ui, |ui| {
                ui.label(RichText::new(format!("Leftovers of {app}: {}", items.len())).strong());
                if items.is_empty() {
                    ui.label("Nothing was left behind.");
                }
                for it in &items {
                    ui.horizontal(|ui| {
                        let mut on = self.sel.contains(&it.path);
                        if ui.checkbox(&mut on, format!("[{}] {}", it.kind, it.path)).changed() {
                            if on {
                                self.sel.insert(it.path.clone());
                            } else {
                                self.sel.remove(&it.path);
                            }
                        }
                        if it.size > 0 {
                            ui.label(RichText::new(bytes(it.size as f64)).color(MUTED));
                        }
                    });
                    ui.label(RichText::new(&it.why).color(MUTED).size(11.5));
                }
                ui.horizontal(|ui| {
                    if !items.is_empty() && ui.button(RichText::new("Remove ticked").color(ACCENT)).clicked() {
                        let chosen: Vec<crate::apps::LeftoverItem> = items.iter().map(|x| crate::apps::LeftoverItem { selected: self.sel.contains(&x.path), ..x.clone() }).collect();
                        let a = app.clone();
                        sh.confirm("Remove the ticked leftovers?", "Folders and shortcuts go to the Recycle Bin. Registry keys are exported to a .reg file first (double-click it to bring a key back).", move || {
                            let (dir, ok, bad) = crate::apps::remove_leftovers(&a, &chosen);
                            format!("{ok} removed, {bad} failed. Backup and list: {}", dir.display())
                        });
                        self.left.val = None;
                    }
                    if ui.button("Close").clicked() {
                        self.left.val = None;
                    }
                });
            });
        }
        let Some(list) = self.list.val.clone() else {
            ui.spinner();
            return;
        };
        let f = self.filter.to_lowercase();
        egui::Grid::new("apps").striped(true).num_columns(5).show(ui, |ui| {
            for a in list.iter().filter(|a| f.is_empty() || a.name.to_lowercase().contains(&f) || a.publisher.to_lowercase().contains(&f)) {
                ui.label(RichText::new(&a.name).strong());
                ui.label(RichText::new(&a.publisher).color(MUTED));
                ui.label(if a.size_bytes > 0 { bytes(a.size_bytes as f64) } else { String::new() });
                ui.label(&a.installed);
                ui.horizontal(|ui| {
                    if ui.small_button("Uninstall").clicked() {
                        self.msg = match crate::apps::launch_uninstaller(a) {
                            Ok(_) => format!("Uninstaller started for {}. When it has finished, press Leftovers on the same app.", a.name),
                            Err(e) => e,
                        };
                    }
                    if ui.small_button("Leftovers").clicked() {
                        if crate::apps::still_installed(a) && !a.uninstall.is_empty() {
                            self.msg = format!("{} is still installed. Uninstall it first, then look for leftovers.", a.name);
                        } else {
                            let x = a.clone();
                            self.left.start(&sh.ctx, move || (x.name.clone(), crate::apps::scan_leftovers(&x)));
                        }
                    }
                    if !a.location.is_empty() && ui.small_button("Folder").clicked() {
                        crate::core::open(&a.location);
                    }
                });
                ui.end_row();
            }
        });
    }
}

// ================================================================== Install apps (catalog)

#[derive(Default)]
pub struct Install {
    have: Bg<std::collections::HashSet<String>>,
    sel: std::collections::HashSet<&'static str>,
    out: Lines,
    job: Bg<String>,
    winget: Option<Option<String>>,
}

impl Install {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Install Apps", "One click installs for the apps and runtimes gamers need. Every one is the publisher's own installer through winget, checksum-checked, with no extras bundled.", "page.Install Apps");
        if self.winget.is_none() {
            self.winget = Some(crate::updates::has_winget());
        }
        if let Some(None) = &self.winget {
            ui.label(RichText::new("winget (App Installer) is not on this PC, so installs cannot run. Get 'App Installer' from the Microsoft Store.").color(BAD));
            return;
        }
        self.have.poll();
        if self.job.poll() {
            if let Some(m) = self.job.val.take() {
                sh.toast(m);
            }
            self.have.val = None;
        }
        if self.have.val.is_none() && !self.have.busy() {
            self.have.start(&sh.ctx, crate::updates::installed_ids);
        }
        let have = self.have.val.clone().unwrap_or_default();
        ui.horizontal(|ui| {
            let n = self.sel.len();
            if ui.add_enabled(n > 0 && !self.job.busy(), egui::Button::new(RichText::new(format!("Install {n} selected")).color(ACCENT))).clicked() {
                let picks: Vec<&'static str> = self.sel.iter().copied().collect();
                let out = self.out.clone();
                out.clear();
                self.sel.clear();
                self.job.start(&sh.ctx, move || {
                    let (mut ok, mut bad) = (0, vec![]);
                    for id in picks {
                        let Some(a) = crate::updates::CATALOG.iter().find(|a| a.id == id) else { continue };
                        out.push(format!("--- {} ---", a.name));
                        let o2 = out.clone();
                        match crate::updates::install(a, &move |l| o2.push(l)) {
                            None => ok += 1,
                            Some(e) => {
                                out.push(e.clone());
                                bad.push(a.name);
                            }
                        }
                    }
                    format!("{ok} app(s) installed.{}", if bad.is_empty() { String::new() } else { format!(" Failed: {}", bad.join(", ")) })
                });
            }
            if self.job.busy() {
                ui.spinner();
                ui.label("Installing...");
            }
            if self.have.busy() {
                ui.label(RichText::new("checking what is installed...").color(MUTED));
            }
        });
        let text = self.out.text(30);
        if !text.is_empty() {
            card(ui, |ui| {
                egui::ScrollArea::vertical().max_height(160.0).stick_to_bottom(true).id_salt("instout").show(ui, |ui| {
                    ui.label(RichText::new(text).monospace().size(11.5));
                });
            });
        }
        let mut cat = "";
        for a in crate::updates::CATALOG {
            if a.category != cat {
                cat = a.category;
                section(ui, cat, "");
            }
            let installed = have.contains(&a.id.to_lowercase());
            ui.horizontal(|ui| {
                let mut on = self.sel.contains(a.id);
                if ui.add_enabled(!installed, egui::Checkbox::new(&mut on, RichText::new(a.name).strong())).changed() {
                    if on {
                        self.sel.insert(a.id);
                    } else {
                        self.sel.remove(a.id);
                    }
                }
                if installed {
                    chip(ui, "installed", GOOD);
                }
                ui.label(RichText::new(a.what).color(MUTED));
            });
        }
    }
}

// ================================================================== Updates

#[derive(Default)]
pub struct Updates {
    scan: Bg<Result<Vec<crate::updates::AppUpdate>, String>>,
    sel: std::collections::HashSet<String>,
    out: Lines,
    job: Bg<String>,
    drivers: Bg<(Vec<crate::updates::DriverRow>, Vec<String>)>,
    wu: Bg<Result<Vec<crate::updates::WuDriver>, String>>,
    sched: Option<String>,
}

impl Updates {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Updates", "Newer versions of your apps through winget, and your drivers with their age and the maker's download page. Nothing updates until you press a button.", "page.Updates");
        self.scan.poll();
        self.drivers.poll();
        self.wu.poll();
        if self.job.poll() {
            if let Some(m) = self.job.val.take() {
                sh.toast(m);
            }
            self.scan.val = None;
        }
        section(ui, "App updates", "");
        card(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.add_enabled(!self.scan.busy() && !self.job.busy(), egui::Button::new("Check for app updates")).clicked() {
                    self.scan.start(&sh.ctx, crate::updates::scan);
                }
                if self.scan.busy() {
                    ui.spinner();
                }
                if let Some(Ok(list)) = &self.scan.val {
                    let all = crate::updates::all_apps(list);
                    let chosen: Vec<crate::updates::AppUpdate> = all.iter().filter(|a| self.sel.contains(&a.id) || self.sel.is_empty()).cloned().collect();
                    if ui.add_enabled(!chosen.is_empty() && !self.job.busy(), egui::Button::new(RichText::new(format!("Update {}", chosen.len())).color(ACCENT))).clicked() {
                        let out = self.out.clone();
                        out.clear();
                        let retry = Settings::get_bool("upd_retry", true);
                        let leave_open = Settings::get_bool("upd_leaveopen", false);
                        self.job.start(&sh.ctx, move || {
                            let (mut ok, mut bad) = (0, vec![]);
                            for a in &chosen {
                                if leave_open && !crate::updates::running_for(&a.name).is_empty() {
                                    out.push(format!("Left alone (open): {}", a.name));
                                    continue;
                                }
                                out.push(format!("--- {} {} -> {} ---", a.name, a.version, a.available));
                                let o2 = out.clone();
                                let mut r = crate::updates::winget_live(&a.name, &a.id, false, &move |l| o2.push(l));
                                if r.as_ref().map(|e| !e.starts_with("Skipped")).unwrap_or(false) && retry {
                                    out.push("That failed. Trying once more...");
                                    let o3 = out.clone();
                                    r = crate::updates::winget_live(&a.name, &a.id, false, &move |l| o3.push(l));
                                }
                                match r {
                                    None => ok += 1,
                                    Some(e) => {
                                        out.push(e);
                                        bad.push(a.name.clone());
                                    }
                                }
                            }
                            format!("{ok} app(s) updated.{}", if bad.is_empty() { String::new() } else { format!(" Not updated: {}", bad.join(", ")) })
                        });
                    }
                }
                if self.job.busy() {
                    ui.spinner();
                    ui.label("Updating...");
                }
            });
            for (k, t, d) in [("upd_retry", "Retry a failed app once", true), ("upd_leaveopen", "Leave open apps alone", false)] {
                let mut v = Settings::get_bool(k, d);
                if ui.checkbox(&mut v, t).changed() {
                    Settings::set_bool(k, v);
                }
            }
            match &self.scan.val {
                Some(Err(e)) => {
                    ui.label(RichText::new(e).color(BAD));
                }
                Some(Ok(list)) => {
                    if list.is_empty() {
                        ui.label(RichText::new("Every app winget knows is up to date.").color(GOOD));
                    }
                    ui.label(RichText::new("Tick to update only some; with nothing ticked, all are updated. Skip keeps an app out of updates.").color(MUTED).size(11.5));
                    for a in list {
                        let skipped = crate::updates::is_skipped(crate::updates::SKIP_APPS, &a.id);
                        ui.horizontal(|ui| {
                            let mut on = self.sel.contains(&a.id);
                            if ui.add_enabled(!skipped, egui::Checkbox::new(&mut on, RichText::new(&a.name).strong())).changed() {
                                if on {
                                    self.sel.insert(a.id.clone());
                                } else {
                                    self.sel.remove(&a.id);
                                }
                            }
                            ui.label(format!("{}  →  {}", a.version, a.available));
                            if crate::updates::known_user_only(&a.id) {
                                chip(ui, "updates itself", MUTED);
                            }
                            if ui.small_button(if skipped { "Unskip" } else { "Skip" }).clicked() {
                                crate::updates::set_skip(crate::updates::SKIP_APPS, &a.id, !skipped);
                            }
                        });
                    }
                }
                None => {}
            }
            let text = self.out.text(40);
            if !text.is_empty() {
                egui::ScrollArea::vertical().max_height(180.0).stick_to_bottom(true).id_salt("updout").show(ui, |ui| {
                    ui.label(RichText::new(text).monospace().size(11.5));
                });
            }
            ui.horizontal(|ui| {
                ui.label("Automatic app updates:");
                let cur = self.sched.get_or_insert_with(|| crate::updates::schedule_state().to_string()).clone();
                for m in ["Off", "Weekly", "Monthly"] {
                    if ui.selectable_label(cur == m, m).clicked() && cur != m {
                        self.sched = Some(m.to_string());
                        sh.change("App update schedule", move || crate::updates::set_schedule(m).map(|_| format!("Automatic app updates: {m}.")).unwrap_or_else(|e| e));
                    }
                }
            });
        });

        section(ui, "Drivers", "Age of each important driver, with the maker's own download page. Newer is not always better: update graphics drivers often, the rest when something is wrong.");
        card(ui, |ui| {
            if self.drivers.val.is_none() && !self.drivers.busy() {
                self.drivers.start(&sh.ctx, crate::updates::drivers_installed);
            }
            ui.label(RichText::new(crate::updates::auto_driver_state()).color(MUTED));
            match &self.drivers.val {
                None => {
                    ui.spinner();
                }
                Some((rows, problems)) => {
                    for p in problems {
                        ui.label(RichText::new(format!("Needs attention: {p}")).color(WARN));
                    }
                    egui::Grid::new("drv").striped(true).num_columns(5).show(ui, |ui| {
                        for d in rows {
                            ui.label(RichText::new(&d.category).color(MUTED));
                            ui.label(RichText::new(&d.device).strong());
                            ui.label(&d.version);
                            ui.label(RichText::new(crate::updates::age_text(d)).color(if d.old { WARN } else { Color32::from_gray(200) }));
                            if !d.link.is_empty() {
                                ui.hyperlink_to(&d.link_text, &d.link);
                            } else {
                                ui.label("");
                            }
                            ui.end_row();
                        }
                    });
                }
            }
            ui.add_space(6.0);
            if crate::updates::wu_off() {
                ui.label(RichText::new(crate::updates::WU_OFF_TEXT).color(MUTED));
            } else {
                ui.horizontal(|ui| {
                    if ui.add_enabled(!self.wu.busy(), egui::Button::new("Search Windows Update for drivers")).clicked() {
                        self.wu.start(&sh.ctx, crate::updates::search_windows_update);
                    }
                    if self.wu.busy() {
                        ui.spinner();
                    }
                });
                match &self.wu.val {
                    Some(Err(e)) => {
                        ui.label(RichText::new(e).color(BAD));
                    }
                    Some(Ok(l)) => {
                        if l.is_empty() {
                            ui.label("Windows Update offers no drivers for this PC.");
                        }
                        for d in l {
                            ui.horizontal(|ui| {
                                ui.label(format!("{} ({}, {})", d.title, d.date, bytes(d.size as f64)));
                                if ui.small_button("Install").clicked() {
                                    let x = d.clone();
                                    sh.change("Driver", move || match crate::updates::install_windows_update(&x) {
                                        Ok(rb) => format!("{} installed.{}", x.title, if rb { " Restart to finish." } else { "" }),
                                        Err(e) => e,
                                    });
                                }
                            });
                        }
                    }
                    None => {}
                }
            }
        });
    }
}

// ================================================================== Taskbar

#[derive(Default)]
pub struct Taskbar {}

impl Taskbar {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Taskbar", "The taskbar settings Windows itself has, one by one or as a ready-made style. Nothing is injected into Explorer.", "page.Taskbar");
        card(ui, |ui| {
            ui.label(RichText::new("Styles").strong());
            ui.horizontal_wrapped(|ui| {
                for (name, _) in crate::taskbar::STYLES {
                    let b = ui.button(*name);
                    let clicked = b.clicked();
                    b.on_hover_text(crate::taskbar::style_text(name));
                    if clicked {
                        let n = *name;
                        sh.change(format!("Taskbar style {n}"), move || {
                            let mut errs = vec![];
                            for (id, v) in crate::taskbar::style_values(n) {
                                let it = crate::taskbar::get(id);
                                if crate::taskbar::supported(it) {
                                    if let Err(e) = crate::taskbar::set(it, v) {
                                        errs.push(format!("{}: {e}", it.title));
                                    }
                                }
                            }
                            crate::taskbar::notify();
                            format!("{n} style applied.{}", if errs.is_empty() { String::new() } else { format!(" {}", errs.join("; ")) })
                        });
                    }
                }
                if ui.button("Restart taskbar").clicked() {
                    sh.change("Restart taskbar", || if crate::taskbar::restart_explorer() { "Taskbar restarted.".into() } else { "Explorer did not come back by itself: press Ctrl+Shift+Esc, File > Run new task, explorer.exe".into() });
                }
                if ui.button("Reset all taskbar changes").clicked() {
                    sh.change("Taskbar", || format!("{} setting(s) put back.", crate::taskbar::reset_all()));
                }
            });
            if let Some(sab) = crate::taskbar::start_all_back() {
                if ui.button("Open StartAllBack settings").clicked() {
                    crate::core::open(&sab);
                }
            }
        });
        let mut group = "";
        for it in crate::taskbar::ITEMS {
            if it.group != group {
                group = it.group;
                section(ui, group, "");
            }
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(it.title).strong());
                    if !crate::taskbar::supported(it) {
                        chip(ui, "needs a newer Windows 11", MUTED);
                        return;
                    }
                    let cur = crate::taskbar::current(it);
                    for (v, l) in it.values.iter().zip(it.labels) {
                        if ui.selectable_label(cur == *v, *l).clicked() && cur != *v {
                            let vv = *v;
                            sh.change(it.title, move || match crate::taskbar::set(it, vv) {
                                Ok(_) => {
                                    crate::taskbar::notify();
                                    format!("{} = {}.", it.title, crate::taskbar::label(it, vv))
                                }
                                Err(e) => e,
                            });
                        }
                    }
                    if crate::taskbar::changed(it) && ui.small_button("Reset").clicked() {
                        sh.change(it.title, move || {
                            crate::taskbar::reset(it);
                            crate::taskbar::notify();
                            format!("{} put back.", it.title)
                        });
                    }
                });
                ui.label(RichText::new(it.detail).color(MUTED));
                help_box(ui, &format!("tb.{}", it.id));
            });
            ui.add_space(2.0);
        }
    }
}

// ================================================================== Crash Center

#[derive(Default)]
pub struct Crash {
    rep: Bg<crate::crash::CrashReport>,
    msg: String,
}

impl Crash {
    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Crash Center", "Reads the last 30 days of Windows logs and explains crashes in plain words. It changes nothing and sends nothing anywhere.", "page.Crash Center");
        self.rep.poll();
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.rep.busy(), egui::Button::new(if self.rep.val.is_some() { "Read the logs again" } else { "Read the logs" })).clicked() {
                let hw = sh.hw.clone();
                self.rep.start(&sh.ctx, move || crate::crash::build(hw.as_ref()));
            }
            if self.rep.busy() {
                ui.spinner();
                ui.label("Reading the event logs...");
            }
            if let Some(r) = &self.rep.val {
                if ui.button("Save report").clicked() {
                    let dir = crate::core::data_sub("reports");
                    let stamp = chrono::Local::now().format("%Y%m%d-%H%M");
                    let t = dir.join(format!("crash-report-{stamp}.txt"));
                    let c = dir.join(format!("crash-events-{stamp}.csv"));
                    let ok = std::fs::write(&t, crate::crash::as_text(r, sh.hw.as_ref())).is_ok() && std::fs::write(&c, crate::crash::events_csv(&r.events)).is_ok();
                    self.msg = if ok { format!("Saved: {}", t.display()) } else { "Could not save the report.".into() };
                    if ok {
                        crate::core::open(&dir.to_string_lossy());
                    }
                }
            }
        });
        status_line(ui, &self.msg);
        let Some(r) = &self.rep.val else { return };
        card(ui, |ui| {
            ui.label(format!(
                "App crashes {}   hangs {}   unexpected shutdowns {}   blue screens {}   GPU resets {}   hardware errors {}   disk errors {}   minidumps {}",
                r.apps.iter().map(|a| a.count).sum::<usize>(),
                r.hangs,
                r.kernel41 + r.unexpected6008,
                r.bug_checks,
                r.gpu_resets,
                r.whea,
                r.disk_errors,
                r.minidumps
            ));
        });
        section(ui, "Likely causes", "Ranked guesses from your logs and hardware. Nothing is changed.");
        for (t, d) in &r.causes {
            card(ui, |ui| {
                ui.label(RichText::new(t).strong().color(ACCENT));
                ui.label(d);
            });
            ui.add_space(3.0);
        }
        if !r.apps.is_empty() {
            section(ui, "Crashes by app", "");
            egui::Grid::new("crashapps").striped(true).num_columns(5).show(ui, |ui| {
                for g in r.apps.iter().take(40) {
                    ui.label(RichText::new(&g.app).strong());
                    ui.label(format!("x{}", g.count));
                    ui.label(format!("{}  {}", g.code, g.module));
                    ui.label(g.last.format("%d %b %H:%M").to_string());
                    ui.label(RichText::new(format!("{} {}", g.meaning, if g.module_hint.is_empty() { String::new() } else { format!("[{}]", g.module_hint) })).size(11.5).color(MUTED));
                    ui.end_row();
                }
            });
        }
        egui::CollapsingHeader::new(format!("Events ({})", r.events.len())).id_salt("crashev").show(ui, |ui| {
            for e in r.events.iter().take(300) {
                ui.label(RichText::new(format!("{}  [{}]  {}", e.time.format("%Y-%m-%d %H:%M"), e.category, e.title)).strong().size(12.0));
                ui.label(RichText::new(&e.detail).size(11.5).color(MUTED));
            }
        });
        egui::CollapsingHeader::new("Log sources").id_salt("crashsrc").show(ui, |ui| {
            for s in &r.sources {
                ui.label(format!("{}: {} record(s){}", s.name, s.count, if s.error.is_empty() { String::new() } else { format!(" - {}", s.error) }));
            }
        });
    }
}

// ================================================================== Settings & About

pub struct SettingsPage {
    upd: Bg<crate::setup::UpdateInfo>,
    inst: Bg<Result<std::path::PathBuf, String>>,
    selftest: Bg<String>,
    rp: Bg<Result<String, String>>,
    msg: String,
    autostart: Option<bool>,
}

impl SettingsPage {
    pub fn new(ctx: &egui::Context) -> Self {
        let mut s = SettingsPage { upd: Bg::default(), inst: Bg::default(), selftest: Bg::default(), rp: Bg::default(), msg: String::new(), autostart: None };
        if Settings::get_bool("update_check", true) {
            s.upd.start(ctx, crate::setup::check);
        }
        s
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        page_head(ui, "Settings & About", "App settings, updates, restore points and the safety rules of this app.", "page.About and Settings");
        self.upd.poll();
        self.selftest.poll();
        if self.rp.poll() {
            self.msg = match self.rp.val.take() {
                Some(Ok(m)) | Some(Err(m)) => m,
                None => String::new(),
            };
        }
        if self.inst.poll() {
            match self.inst.val.take() {
                Some(Ok(p)) => {
                    crate::boost::hold_timer(false);
                    let _ = std::process::Command::new(p).arg("--updated").spawn();
                    std::process::exit(0);
                }
                Some(Err(e)) => self.msg = e,
                None => {}
            }
        }
        card(ui, |ui| {
            ui.label(RichText::new(format!("{} {}", crate::core::NAME, crate::core::VERSION)).size(20.0).strong());
            ui.label(RichText::new(crate::core::TAGLINE).color(MUTED));
            ui.label("Made by InFerNoxC. Free and open source: every option links to the exact code that runs it.");
            ui.horizontal(|ui| {
                ui.hyperlink_to("Source code on GitHub", crate::core::REPO_URL);
                ui.hyperlink_to("Every option explained", format!("{}/tree/main/docs", crate::core::REPO_URL));
            });
        });
        section(ui, "App updates", "Checks GitHub Releases, downloads the new version, checks its SHA-256 against the published one, then swaps the program file.");
        card(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.add_enabled(!self.upd.busy(), egui::Button::new("Check for updates")).clicked() {
                    self.upd.start(&sh.ctx, crate::setup::check);
                }
                if self.upd.busy() || self.inst.busy() {
                    ui.spinner();
                }
                if let Some(u) = &self.upd.val {
                    ui.label(u.summary());
                    if u.ok && u.newer && ui.add_enabled(!self.inst.busy(), egui::Button::new(RichText::new("Install update").color(ACCENT))).clicked() {
                        let uu = u.clone();
                        self.inst.start(&sh.ctx, move || crate::setup::install_update(&uu));
                    }
                }
            });
            if let Some(u) = &self.upd.val {
                if u.ok && u.newer && !u.notes.is_empty() {
                    egui::CollapsingHeader::new("What is new").id_salt("notes").show(ui, |ui| {
                        ui.label(&u.notes);
                    });
                }
            }
            let mut v = Settings::get_bool("update_check", true);
            if ui.checkbox(&mut v, "Check when the app starts").changed() {
                Settings::set_bool("update_check", v);
            }
        });
        section(ui, "Restore points", "A restore point is a safety net for tuning changes. By default the app asks once per session, before the first tuning change. It covers Windows settings, not your documents.");
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Before the first tuning change of a session:");
                let cur = crate::safety::mode();
                for (m, t) in [("ask", "Ask me"), ("always", "Always make one"), ("never", "Never")] {
                    if ui.selectable_label(cur == m, t).clicked() {
                        crate::safety::set_mode(m);
                    }
                }
            });
            ui.label(RichText::new("Only tuning (Smart Tune, App Profiles, Debloat, Startup, page file, DNS) uses restore points. Cleaning, Game Boost, overlays, the taskbar and app installs never do.").color(MUTED).size(11.5));
            help_box(ui, "set.restoreauto");
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(!self.rp.busy(), egui::Button::new("Create restore point now")).clicked() {
                    self.rp.start(&sh.ctx, || crate::safety::create_restore_point("IXC Ignite manual"));
                }
                if self.rp.busy() {
                    ui.spinner();
                }
                if ui.button("Open System Restore").clicked() {
                    let _ = std::process::Command::new("rstrui.exe").spawn();
                }
                if ui.button("Open System Protection").clicked() {
                    let _ = std::process::Command::new("SystemPropertiesProtection.exe").spawn();
                }
            });
            ui.add_space(4.0);
            if ui.button(RichText::new("Reset everything this app changed").color(WARN)).clicked() {
                let hw = sh.hw_or_default();
                sh.confirm("Put back every Windows change made by this app?", "Smart Tune settings, app profiles, network priority, game presets, services, startup items, overlays, taskbar settings, DNS and virtual memory return to their saved originals. Removed apps and deleted temporary files are not brought back.", move || crate::safety::reset_everything(&hw).join("\n"));
            }
            help_box(ui, "btn.resetall");
            status_line(ui, &self.msg);
        });
        section(ui, "Behaviour", "");
        card(ui, |ui| {
            let on = *self.autostart.get_or_insert_with(crate::setup::autostart_on);
            let mut v = on;
            if ui.checkbox(&mut v, "Start with Windows (minimised, so Game Boost auto-start can work)").changed() {
                self.autostart = Some(v);
                sh.change("Start with Windows", move || {
                    let r = if v { crate::setup::enable_autostart() } else { crate::setup::disable_autostart() };
                    r.map(|_| format!("Start with Windows: {}.", if v { "on" } else { "off" })).unwrap_or_else(|e| e)
                });
            }
            ui.horizontal(|ui| {
                ui.label("Sensor refresh");
                let mut ms: i32 = Settings::get("sensor_ms", "1000").parse().unwrap_or(1000);
                if ui.add(egui::Slider::new(&mut ms, 500..=5000).suffix(" ms").step_by(250.0)).changed() {
                    Settings::set("sensor_ms", &ms.to_string());
                }
            });
            if !crate::setup::is_installed_copy() && ui.button("Install on this PC (Desktop and Start Menu icons)").clicked() {
                sh.change("Install", || crate::setup::install().map(|_| format!("Installed to {}. Open it from the Desktop icon from now on.", crate::setup::install_dir().display())).unwrap_or_else(|e| format!("Could not install: {e}")));
            }
        });
        section(ui, "Backup and restore of your choices", "Saves your settings (not Windows' own backups, which stay on this PC) to a file in Documents.");
        card(ui, |ui| {
            let file = std::path::PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join("Documents").join("IXC-Ignite-settings.txt");
            ui.horizontal(|ui| {
                if ui.button("Save to Documents").clicked() {
                    self.msg = match std::fs::write(&file, crate::core::portable(&Settings::raw_text())) {
                        Ok(_) => format!("Saved {}", file.display()),
                        Err(e) => e.to_string(),
                    };
                }
                if ui.button("Load from Documents").clicked() {
                    self.msg = match std::fs::read_to_string(&file) {
                        Ok(t) => match Settings::write_raw(&crate::core::merge(&t, &Settings::raw_text())) {
                            Ok(_) => {
                                Settings::reload();
                                "Loaded. Settings from this PC (backups of original values) were kept.".into()
                            }
                            Err(e) => e.to_string(),
                        },
                        Err(_) => format!("No file at {}", file.display()),
                    };
                }
                if ui.button("Open data folder").clicked() {
                    crate::core::open(&crate::core::data_dir().to_string_lossy());
                }
            });
        });
        section(ui, "Self-test", "Checks that every part of the app can read this PC. It changes nothing.");
        card(ui, |ui| {
            if ui.add_enabled(!self.selftest.busy(), egui::Button::new("Run self-test")).clicked() {
                self.selftest.start(&sh.ctx, || crate::selftest::run_read_only().0);
            }
            if self.selftest.busy() {
                ui.spinner();
            }
            if let Some(t) = &self.selftest.val {
                ui.label(RichText::new(t).monospace().size(11.5));
            }
        });
        section(ui, "What this app will and will not do", "");
        card(ui, |ui| {
            for l in [
                "It never turns off Defender, Firewall, UAC, Windows security features or anti-cheat.",
                "It never overclocks, flashes firmware or installs drivers by itself.",
                "Every change saves the original value first, and every option has a Reset.",
                "Before the first tuning change of a session it offers a Windows restore point (you choose: ask, always or never). Cleaning, Game Boost and installs never make one.",
                "It sends nothing about you anywhere. The only network calls are GitHub (app updates), winget (apps you choose) and the DNS test.",
            ] {
                ui.label(format!("•  {l}"));
            }
        });
    }
}
