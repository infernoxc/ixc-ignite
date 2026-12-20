//! The window: navigation, theme, shared widgets, background jobs and the restore-point gate.

mod play;
mod system;

use crate::core::{self, Settings};
use eframe::egui::{self, Color32, RichText};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const ACCENT: Color32 = Color32::from_rgb(255, 98, 31);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(120, 50, 20);
pub const GOOD: Color32 = Color32::from_rgb(70, 200, 120);
pub const WARN: Color32 = Color32::from_rgb(240, 180, 60);
pub const BAD: Color32 = Color32::from_rgb(235, 80, 80);
pub const MUTED: Color32 = Color32::from_rgb(150, 150, 160);
pub const CARD: Color32 = Color32::from_rgb(28, 29, 34);
pub const BG: Color32 = Color32::from_rgb(18, 18, 22);

// ------------------------------------------------------------------ background jobs

/// A value computed on another thread. `poll` moves it into `val` when it arrives.
pub struct Bg<T> {
    rx: Option<mpsc::Receiver<T>>,
    pub val: Option<T>,
}
impl<T> Default for Bg<T> {
    fn default() -> Self {
        Bg { rx: None, val: None }
    }
}
impl<T: Send + 'static> Bg<T> {
    pub fn start(&mut self, ctx: &egui::Context, f: impl FnOnce() -> T + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        let c = ctx.clone();
        std::thread::spawn(move || {
            let v = f();
            let _ = tx.send(v);
            c.request_repaint();
        });
        self.rx = Some(rx);
    }
    pub fn poll(&mut self) -> bool {
        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(v) => {
                    self.val = Some(v);
                    self.rx = None;
                    return true;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.rx = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        false
    }
    pub fn busy(&self) -> bool {
        self.rx.is_some()
    }
}

/// Lines written by a running job (installer output and the like).
#[derive(Clone, Default)]
pub struct Lines(pub Arc<Mutex<Vec<String>>>);
impl Lines {
    pub fn push(&self, s: impl Into<String>) {
        if let Ok(mut v) = self.0.lock() {
            v.push(s.into());
            if v.len() > 2000 {
                v.drain(0..500);
            }
        }
    }
    pub fn text(&self, last: usize) -> String {
        let v = self.0.lock().map(|v| v.clone()).unwrap_or_default();
        v[v.len().saturating_sub(last)..].join("\n")
    }
    pub fn clear(&self) {
        if let Ok(mut v) = self.0.lock() {
            v.clear();
        }
    }
}

type Action = Box<dyn FnOnce() -> String + Send>;

/// Shared state every page can use.
pub struct Shared {
    pub ctx: egui::Context,
    pub hw: Option<crate::hw::HardwareInfo>,
    hw_rx: Option<mpsc::Receiver<crate::hw::HardwareInfo>>,
    pub sample: Arc<Mutex<crate::sensors::Sample>>,
    pub hist: Arc<Mutex<History>>,
    pub toast: Option<(String, Instant)>,
    /// increases when a change finished, so pages can refresh what they show
    pub changes: u64,
    results: Arc<Mutex<Vec<String>>>,
    running: Arc<Mutex<usize>>,
    queued: Vec<(String, Action)>,
    making: Bg<Result<String, String>>,
    ask: Option<String>,
    confirm: Option<(String, String, Action, bool)>,
    offer: bool,
    pub goto: Option<Page>,
}

#[derive(Default)]
pub struct History {
    pub cpu: Vec<f32>,
    pub gpu: Vec<f32>,
    pub ram: Vec<f32>,
}

impl Shared {
    pub fn laptop(&self) -> bool {
        crate::tune::is_laptop()
    }
    pub fn hw_or_default(&self) -> crate::hw::HardwareInfo {
        self.hw.clone().unwrap_or_default()
    }
    pub fn toast(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), Instant::now()));
    }
    pub fn busy(&self) -> bool {
        self.running.lock().map(|n| *n > 0).unwrap_or(false) || self.making.busy()
    }

    /// Runs a change on a background thread (no restore point: cleaning, Game Boost, overlays, taskbar, installs).
    pub fn change(&mut self, label: impl Into<String>, f: impl FnOnce() -> String + Send + 'static) {
        self.run_now(label.into(), Box::new(f));
    }

    /// A tuning change: before the first one of the session, offers (or makes, if set to Always) a restore point.
    pub fn tune(&mut self, label: impl Into<String>, f: impl FnOnce() -> String + Send + 'static) {
        let label = label.into();
        if crate::safety::ready() {
            self.run_now(label, Box::new(f));
            return;
        }
        self.queued.push((label, Box::new(f)));
        if self.making.busy() || self.ask.is_some() || self.offer {
            return;
        }
        if crate::safety::mode() == "always" {
            self.making.start(&self.ctx, || crate::safety::create_restore_point("IXC Ignite before tuning"));
        } else {
            self.offer = true;
        }
    }

    fn run_queued(&mut self) {
        for (l, f) in std::mem::take(&mut self.queued) {
            self.run_now(l, f);
        }
    }

    /// Like `change`, but asks "are you sure?" first.
    pub fn confirm(&mut self, title: impl Into<String>, text: impl Into<String>, f: impl FnOnce() -> String + Send + 'static) {
        self.confirm = Some((title.into(), text.into(), Box::new(f), false));
    }
    /// Like `tune`, but asks "are you sure?" first.
    pub fn confirm_tune(&mut self, title: impl Into<String>, text: impl Into<String>, f: impl FnOnce() -> String + Send + 'static) {
        self.confirm = Some((title.into(), text.into(), Box::new(f), true));
    }

    fn run_now(&mut self, label: String, f: Action) {
        let res = self.results.clone();
        let running = self.running.clone();
        let c = self.ctx.clone();
        if let Ok(mut n) = running.lock() {
            *n += 1;
        }
        std::thread::spawn(move || {
            let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| format!("{label}: failed unexpectedly (see the log)."));
            if let Ok(mut r) = res.lock() {
                r.push(out);
            }
            if let Ok(mut n) = running.lock() {
                *n = n.saturating_sub(1);
            }
            c.request_repaint();
        });
    }

    fn pump(&mut self) {
        if let Some(rx) = &self.hw_rx {
            if let Ok(h) = rx.try_recv() {
                self.hw = Some(h);
                self.hw_rx = None;
                self.changes += 1;
            }
        }
        let done: Vec<String> = self.results.lock().map(|mut r| r.drain(..).collect()).unwrap_or_default();
        for d in done {
            self.changes += 1;
            if !d.is_empty() {
                self.toast(d);
            }
        }
        if self.making.poll() {
            match self.making.val.take() {
                Some(Ok(msg)) => {
                    self.toast(msg);
                    self.run_queued();
                }
                Some(Err(e)) => self.ask = Some(e),
                None => {}
            }
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        if self.offer {
            let mut pick: Option<u8> = None;
            egui::Modal::new(egui::Id::unique("offer_rp")).show(ctx, |ui| {
                ui.set_width(470.0);
                ui.heading("Make a restore point first?");
                ui.label("You are about to change Windows settings. A restore point lets you roll the whole PC back from Windows Recovery if anything ever goes wrong. It takes up to a minute. This is asked once per session, only before tuning (never for cleaning, Game Boost, overlays or installs).");
                ui.label(RichText::new("Every option also keeps its original value, so the Reset buttons work either way.").color(MUTED));
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button(RichText::new("Make restore point, then apply").color(ACCENT)).clicked() {
                        pick = Some(1);
                    }
                    if ui.button("Apply without one").clicked() {
                        pick = Some(2);
                    }
                    if ui.button("Cancel").clicked() {
                        pick = Some(3);
                    }
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("You can change this in Settings & About > Restore points.").color(MUTED).size(11.5));
                });
            });
            match pick {
                Some(1) => {
                    self.offer = false;
                    self.making.start(&self.ctx, || crate::safety::create_restore_point("IXC Ignite before tuning"));
                }
                Some(2) => {
                    self.offer = false;
                    crate::safety::mark_done();
                    self.run_queued();
                }
                Some(3) => {
                    self.offer = false;
                    self.queued.clear();
                    self.toast("Nothing was changed.");
                }
                _ => {}
            }
        }
        if self.making.busy() {
            egui::Modal::new(egui::Id::unique("making_rp")).show(ctx, |ui| {
                ui.set_width(380.0);
                ui.heading("Making a restore point");
                ui.label("Windows is saving a restore point before the first change of this session. This can take up to a minute.");
                ui.add(egui::Spinner::new());
            });
        }
        if let Some(why) = self.ask.clone() {
            let mut go: Option<bool> = None;
            egui::Modal::new(egui::Id::unique("ask_rp")).show(ctx, |ui| {
                ui.set_width(440.0);
                ui.heading("No restore point");
                ui.label(&why);
                ui.add_space(6.0);
                ui.label("Go on without a restore point? The app still saves the original value of every setting it changes, so all Reset buttons keep working.");
                ui.label(RichText::new("To fix restore points: Settings & About > Restore points > Open System Protection.").color(MUTED));
                ui.horizontal(|ui| {
                    if ui.button(RichText::new("Go on").color(ACCENT)).clicked() {
                        go = Some(true);
                    }
                    if ui.button("Cancel the change").clicked() {
                        go = Some(false);
                    }
                });
            });
            match go {
                Some(true) => {
                    self.ask = None;
                    crate::safety::mark_done();
                    self.run_queued();
                }
                Some(false) => {
                    self.ask = None;
                    self.queued.clear();
                    self.toast("Nothing was changed.");
                }
                None => {}
            }
        }
        if self.confirm.is_some() {
            let mut answer: Option<bool> = None;
            let (title, text) = self.confirm.as_ref().map(|c| (c.0.clone(), c.1.clone())).unwrap();
            egui::Modal::new(egui::Id::unique("confirm")).show(ctx, |ui| {
                ui.set_width(460.0);
                ui.heading(&title);
                ui.label(&text);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(RichText::new("Yes, go ahead").color(ACCENT)).clicked() {
                        answer = Some(true);
                    }
                    if ui.button("No").clicked() {
                        answer = Some(false);
                    }
                });
            });
            match answer {
                Some(true) => {
                    let (t, _, f, tune) = self.confirm.take().unwrap();
                    if tune {
                        self.tune(t, f);
                    } else {
                        self.change(t, f);
                    }
                }
                Some(false) => self.confirm = None,
                None => {}
            }
        }
    }
}

// ------------------------------------------------------------------ widgets

pub fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new().fill(CARD).corner_radius(10.0).inner_margin(14.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    })
    .inner
}

pub fn section(ui: &mut egui::Ui, title: &str, sub: &str) {
    ui.add_space(10.0);
    ui.label(RichText::new(title).size(17.0).strong());
    if !sub.is_empty() {
        ui.label(RichText::new(sub).color(MUTED));
    }
    ui.add_space(4.0);
}

pub fn chip(ui: &mut egui::Ui, text: &str, color: Color32) {
    if text.is_empty() {
        return;
    }
    egui::Frame::new().fill(color.gamma_multiply(0.18)).corner_radius(6.0).inner_margin(egui::Margin::symmetric(6, 1)).show(ui, |ui| {
        ui.label(RichText::new(text).size(11.0).color(color));
    });
}

pub fn risk_color(r: &str) -> Color32 {
    match r {
        "Low" => GOOD,
        "Medium" => WARN,
        "High" => BAD,
        _ => MUTED,
    }
}

/// The "?" explanation under an option: what it does, does not do, undo, exact change and a link to the code.
pub fn help_box(ui: &mut egui::Ui, key: &str) {
    let Some(h) = crate::help::get(key) else { return };
    egui::CollapsingHeader::new(RichText::new("What exactly does this do?").size(12.0).color(MUTED)).id_salt(format!("help-{key}")).default_open(false).show(ui, |ui| {
        ui.label(RichText::new("What it does").strong());
        ui.label(&h.does);
        if !h.not.is_empty() {
            ui.label(RichText::new("What it does not do").strong());
            ui.label(&h.not);
        }
        if !h.undo.is_empty() {
            ui.label(RichText::new("How to undo").strong());
            ui.label(&h.undo);
        }
        if !h.change.is_empty() {
            ui.label(RichText::new("Exact change in Windows").strong());
            ui.label(RichText::new(&h.change).monospace().size(11.5));
        }
        ui.hyperlink_to("See the code that does it (GitHub)", &h.code);
    });
}

pub fn status_line(ui: &mut egui::Ui, msg: &str) {
    if !msg.is_empty() {
        ui.label(RichText::new(msg).color(ACCENT));
    }
}

pub fn gauge(ui: &mut egui::Ui, label: &str, value: f32, text: &str) {
    ui.allocate_ui_with_layout(egui::vec2(150.0, 70.0), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_width(150.0);
        ui.label(RichText::new(label).color(MUTED));
        ui.label(RichText::new(text).font(semibold(22.0)));
        let col = if value > 0.9 { BAD } else if value > 0.75 { WARN } else { ACCENT };
        let (rect, _) = ui.allocate_exact_size(egui::vec2(140.0, 6.0), egui::Sense::hover());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 3.0, Color32::from_rgb(40, 42, 50));
        let v = value.clamp(0.0, 1.0);
        if v > 0.0 {
            let mut f = rect;
            f.set_width((rect.width() * v).max(4.0));
            p.rect_filled(f, 3.0, col);
        }
    });
}

/// A big clickable card for picking one option. Returns true when clicked.
pub fn choice_card(ui: &mut egui::Ui, selected: bool, title: &str, desc: &str, width: f32) -> bool {
    let fill = if selected { Color32::from_rgb(58, 32, 20) } else { CARD };
    let stroke = if selected { egui::Stroke::new(1.5, ACCENT) } else { egui::Stroke::new(1.0, Color32::from_rgb(44, 46, 54)) };
    let inner = egui::Frame::new().fill(fill).stroke(stroke).corner_radius(10.0).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
        ui.set_width(width - 28.0);
        ui.vertical(|ui| {
            ui.set_min_height(44.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(if selected { "◉" } else { "○" }).size(16.0).color(if selected { ACCENT } else { MUTED }));
                ui.label(RichText::new(title).font(semibold(15.0)).color(if selected { ACCENT } else { Color32::from_gray(230) }));
            });
            ui.add(egui::Label::new(RichText::new(desc).color(MUTED)).wrap());
        });
    });
    let r = ui.interact(inner.response.rect, ui.scope_id().with(("choice", title)), egui::Sense::click());
    if r.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    r.clicked()
}

/// One chart with several 0-100 % lines and guide lines at 25/50/75 %.
pub fn spark_multi(ui: &mut egui::Ui, series: &[(&Vec<f32>, Color32)]) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width().min(620.0), 96.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 6.0, Color32::from_rgb(22, 23, 28));
    for q in [0.25f32, 0.5, 0.75] {
        let y = rect.bottom() - rect.height() * q;
        p.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], egui::Stroke::new(1.0, Color32::from_rgb(34, 36, 42)));
    }
    p.text(egui::pos2(rect.right() - 4.0, rect.top() + 2.0), egui::Align2::RIGHT_TOP, "100%", egui::FontId::proportional(10.0), MUTED);
    for (data, color) in series {
        let n = data.len();
        if n < 2 {
            continue;
        }
        let pts: Vec<egui::Pos2> = data.iter().enumerate().map(|(i, v)| egui::pos2(rect.left() + rect.width() * i as f32 / (n - 1) as f32, rect.bottom() - 2.0 - (rect.height() - 4.0) * (v / 100.0).clamp(0.0, 1.0))).collect();
        p.add(egui::Shape::line(pts, egui::Stroke::new(1.8, *color)));
    }
}

pub fn spark(ui: &mut egui::Ui, data: &[f32], max: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width().min(420.0), 46.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 6.0, Color32::from_rgb(22, 23, 28));
    if data.len() < 2 {
        return;
    }
    let n = data.len();
    let pts: Vec<egui::Pos2> = data.iter().enumerate().map(|(i, v)| egui::pos2(rect.left() + rect.width() * i as f32 / (n - 1) as f32, rect.bottom() - rect.height() * (v / max).clamp(0.0, 1.0))).collect();
    p.add(egui::Shape::line(pts, egui::Stroke::new(1.6, color)));
}

// ------------------------------------------------------------------ pages

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Setup,
    Dashboard,
    GameBoost,
    SmartTune,
    Processes,
    Profiles,
    Overlays,
    Clean,
    Debloat,
    Startup,
    Installed,
    Install,
    Updates,
    Taskbar,
    Crash,
    Settings,
}

const NAV: &[(Page, &str, &str)] = &[
    (Page::Setup, "Quick Setup", "Start"),
    (Page::Dashboard, "Dashboard", "Play"),
    (Page::GameBoost, "Game Boost", "Play"),
    (Page::SmartTune, "Smart Tune", "Play"),
    (Page::Profiles, "App Profiles", "Play"),
    (Page::Overlays, "Game Overlays", "Play"),
    (Page::Processes, "Processes", "Play"),
    (Page::Clean, "Clean & Optimize", "System"),
    (Page::Debloat, "Debloat", "System"),
    (Page::Startup, "Startup & Services", "System"),
    (Page::Taskbar, "Taskbar", "System"),
    (Page::Crash, "Crash Center", "System"),
    (Page::Install, "Install Apps", "Apps"),
    (Page::Updates, "Updates", "Apps"),
    (Page::Installed, "Installed Apps", "Apps"),
    (Page::Settings, "Settings & About", "App"),
];

/// `--size WxH`: start the window at this size (used to test snapped and small windows).
fn test_size() -> Option<[f32; 2]> {
    let v = std::env::args().skip_while(|a| a != "--size").nth(1)?;
    let (w, h) = v.split_once('x')?;
    Some([w.parse().ok()?, h.parse().ok()?])
}

/// `--screenshots <folder>`: visits every page and saves what it shows (used to test the interface).
struct Shots {
    dir: std::path::PathBuf,
    idx: usize,
    part: usize,
    since: Instant,
    pending: Arc<Mutex<bool>>,
    requested: bool,
}

fn save_bmp(path: &std::path::Path, img: &egui::ColorImage) {
    let [w, h] = img.resolution();
    let row = (w * 3).div_ceil(4) * 4;
    let mut b = Vec::with_capacity(54 + row * h);
    let size = (54 + row * h) as u32;
    b.extend_from_slice(b"BM");
    b.extend_from_slice(&size.to_le_bytes());
    b.extend_from_slice(&[0; 4]);
    b.extend_from_slice(&54u32.to_le_bytes());
    b.extend_from_slice(&40u32.to_le_bytes());
    b.extend_from_slice(&(w as i32).to_le_bytes());
    b.extend_from_slice(&(-(h as i32)).to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24u16.to_le_bytes());
    b.extend_from_slice(&[0; 24]);
    for y in 0..h {
        for x in 0..w {
            let c = img.pixels()[y * w + x];
            b.extend_from_slice(&[c.b(), c.g(), c.r()]);
        }
        b.extend(std::iter::repeat_n(0u8, row - w * 3));
    }
    let _ = std::fs::write(path, b);
}

const NAV_ICONS: &[(&str, &str)] = &[
    ("Quick Setup", "🚀"),
    ("Dashboard", "🏠"),
    ("Game Boost", "🎮"),
    ("Smart Tune", "⚡"),
    ("App Profiles", "📋"),
    ("Game Overlays", "🖥"),
    ("Processes", "📊"),
    ("Clean & Optimize", "✨"),
    ("Debloat", "🗑"),
    ("Startup & Services", "🔌"),
    ("Taskbar", "🔧"),
    ("Crash Center", "💥"),
    ("Install Apps", "📦"),
    ("Updates", "🔄"),
    ("Installed Apps", "🗂"),
    ("Settings & About", "⚙"),
];

pub struct App {
    shots: Option<Shots>,
    pub sh: Shared,
    page: Page,
    last_sample: Instant,
    p_setup: play::Setup,
    p_dash: play::Dash,
    p_boost: play::Boost,
    p_tune: play::Tune,
    p_procs: play::Procs,
    p_prof: play::Profiles,
    p_over: play::Overlays,
    p_clean: system::Clean,
    p_debloat: system::Debloat,
    p_start: system::Startup,
    p_inst: system::Installed,
    p_install: system::Install,
    p_upd: system::Updates,
    p_tb: system::Taskbar,
    p_crash: system::Crash,
    p_set: system::SettingsPage,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, update_note: Option<String>) -> Self {
        let ctx = cc.egui_ctx.clone();
        setup_style(&ctx);
        let sample = Arc::new(Mutex::new(crate::sensors::Sample::default()));
        let hist = Arc::new(Mutex::new(History::default()));
        start_monitor(ctx.clone(), sample.clone(), hist.clone());
        crate::game::start_watcher();
        crate::games::scan_in_background();
        let mut sh = Shared {
            ctx: ctx.clone(),
            hw: None,
            hw_rx: Some(crate::hw::read_in_background()),
            sample,
            hist,
            toast: None,
            changes: 0,
            results: Default::default(),
            running: Default::default(),
            queued: vec![],
            making: Bg::default(),
            ask: None,
            confirm: None,
            offer: false,
            goto: None,
        };
        if let Some(n) = update_note {
            sh.toast(n);
        }
        let shots = std::env::args().skip_while(|a| a != "--screenshots").nth(1).map(|d| {
            let dir = std::path::PathBuf::from(d);
            let _ = std::fs::create_dir_all(&dir);
            Shots { dir, idx: 0, part: 0, since: Instant::now(), pending: Arc::new(Mutex::new(false)), requested: false }
        });
        App {
            shots,
            sh,
            page: if Settings::get_bool("setup_done", false) { Page::Dashboard } else { Page::Setup },
            last_sample: Instant::now(),
            p_setup: Default::default(),
            p_dash: Default::default(),
            p_boost: Default::default(),
            p_tune: Default::default(),
            p_procs: Default::default(),
            p_prof: Default::default(),
            p_over: Default::default(),
            p_clean: Default::default(),
            p_debloat: Default::default(),
            p_start: Default::default(),
            p_inst: Default::default(),
            p_install: Default::default(),
            p_upd: Default::default(),
            p_tb: Default::default(),
            p_crash: Default::default(),
            p_set: system::SettingsPage::new(&ctx),
        }
    }
}

/// Windows' own Segoe UI for text (clearer than the built-in font), with emoji and symbol fallbacks.
fn setup_fonts(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    let dir = std::path::PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into())).join("Fonts");
    let mut load = |key: &str, file: &str| -> bool {
        match std::fs::read(dir.join(file)) {
            Ok(b) if b.len() > 1000 => {
                f.font_data.insert(key.into(), std::sync::Arc::new(egui::FontData::from_owned(b)));
                true
            }
            _ => false,
        }
    };
    let ui_font = load("SegoeUI", "segoeui.ttf");
    let semi = load("SegoeUISemibold", "seguisb.ttf");
    let sym = load("SegoeUISymbol", "seguisym.ttf");
    let prop = f.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    let mut main: Vec<String> = vec![];
    if ui_font {
        main.push("SegoeUI".into());
    }
    main.extend(prop.iter().cloned());
    if sym {
        main.push("SegoeUISymbol".into());
    }
    f.families.insert(egui::FontFamily::Proportional, main.clone());
    let mut strong = main.clone();
    if semi {
        strong.insert(0, "SegoeUISemibold".into());
    }
    f.families.insert(egui::FontFamily::Name("semibold".into()), strong);
    if sym {
        f.families.entry(egui::FontFamily::Monospace).or_default().push("SegoeUISymbol".into());
    }
    ctx.set_fonts(f);
}

/// The PC's parts as a tidy two-column table.
pub fn pc_grid(ui: &mut egui::Ui, hw: &crate::hw::HardwareInfo, id: &str) {
    let mut rows: Vec<(&str, String)> = vec![("Processor", format!("{}  ({} cores, {} threads)", hw.cpu_name, hw.cores, hw.threads))];
    for g in &hw.gpus {
        rows.push(("Graphics", format!("{}  {:.0} GB  (driver {})", g.name, g.vram_mb as f64 / 1024.0, g.driver)));
    }
    let speed = hw.ram.iter().map(|m| m.configured).max().unwrap_or(0);
    let maker = hw.ram.first().map(|m| m.maker.trim().to_string()).unwrap_or_default();
    rows.push(("Memory", format!("{:.0} GB  ({} of {} slots{}{})", hw.ram_total_gb, hw.ram.len(), hw.ram_slots, if speed > 0 { format!(", {speed} MT/s") } else { String::new() }, if maker.is_empty() || maker.eq_ignore_ascii_case("unknown") { String::new() } else { format!(", {maker}") })));
    rows.push(("Motherboard", format!("{}  (BIOS {})", hw.board, hw.bios)));
    rows.push(("Windows", format!("{}  build {}", hw.os, hw.os_build)));
    for d in &hw.disks {
        rows.push(("Disk", format!("{}  {:.0} GB  {}", d.model.trim(), d.size_gb, d.kind)));
    }
    if hw.sys_total_gb > 0.0 {
        rows.push(("Free on system drive", format!("{:.0} GB of {:.0} GB on {}", hw.sys_free_gb, hw.sys_total_gb, hw.sys_drive)));
    }
    if !hw.power_plan.is_empty() {
        rows.push(("Power plan", hw.power_plan.clone()));
    }
    egui::Grid::new(id).num_columns(2).spacing([18.0, 5.0]).show(ui, |ui| {
        for (k, v) in rows {
            ui.label(RichText::new(k).color(MUTED));
            ui.label(v);
            ui.end_row();
        }
    });
}

pub fn semibold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("semibold".into()))
}

fn setup_style(ctx: &egui::Context) {
    setup_fonts(ctx);
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = Color32::from_rgb(14, 14, 18);
    v.selection.bg_fill = ACCENT_DIM;
    v.selection.stroke = egui::Stroke::new(1.0, ACCENT);
    v.hyperlink_color = Color32::from_rgb(255, 150, 90);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, ACCENT);
    v.widgets.active.bg_fill = ACCENT_DIM;
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        if let Some(f) = s.text_styles.get_mut(&egui::TextStyle::Body) {
            f.size = 14.0;
        }
        if let Some(f) = s.text_styles.get_mut(&egui::TextStyle::Button) {
            f.size = 14.0;
        }
        s.text_styles.insert(egui::TextStyle::Heading, semibold(24.0));
        if let Some(f) = s.text_styles.get_mut(&egui::TextStyle::Small) {
            f.size = 11.5;
        }
    });
}

/// Samples the PC once a second (every 3 s while the window is minimised and Game Mode is off).
fn start_monitor(ctx: egui::Context, out: Arc<Mutex<crate::sensors::Sample>>, hist: Arc<Mutex<History>>) {
    std::thread::Builder::new()
        .name("ixc-monitor".into())
        .spawn(move || {
            let mut m = crate::sensors::Monitor::new();
            loop {
                let s = m.sample();
                crate::game::tick(&s);
                if let Ok(mut g) = hist.lock() {
                    let h = &mut *g;
                    let ram = if s.ram_total_mb > 0.0 { (s.ram_used_mb / s.ram_total_mb * 100.0) as f32 } else { 0.0 };
                    for (v, x) in [(&mut h.cpu, s.cpu as f32), (&mut h.gpu, s.gpu as f32), (&mut h.ram, ram)] {
                        v.push(x);
                        if v.len() > 120 {
                            v.remove(0);
                        }
                    }
                }
                if let Ok(mut o) = out.lock() {
                    *o = s;
                }
                ctx.request_repaint();
                let ms: u64 = Settings::get("sensor_ms", "1000").parse().unwrap_or(1000).clamp(500, 5000);
                std::thread::sleep(Duration::from_millis(ms));
            }
        })
        .ok();
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.sh.pump();
        if let Some(p) = self.sh.goto.take() {
            self.page = p;
        }
        let _ = self.last_sample;
        let mut scroll_to: Option<f32> = None;
        if let Some(sh) = &mut self.shots {
            ctx.request_repaint();
            if sh.idx == 0 && sh.part == 0 && sh.since.elapsed() < Duration::from_millis(50) {
                core::log_info("screenshot mode running");
            }
            if sh.idx >= NAV.len() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                self.page = NAV[sh.idx].0;
                scroll_to = Some(sh.part as f32 * 650.0);
                let wait = if sh.part == 0 { 7 } else { 1 };
                let busy = *sh.pending.lock().unwrap();
                if sh.requested && !busy {
                    // the picture of this part is saved: move on
                    sh.requested = false;
                    sh.part += 1;
                    if sh.part == 3 {
                        sh.part = 0;
                        sh.idx += 1;
                    }
                    sh.since = Instant::now();
                } else if !sh.requested && sh.since.elapsed() > Duration::from_secs(wait) {
                    *sh.pending.lock().unwrap() = true;
                    sh.requested = true;
                    let path = sh.dir.join(format!("{:02}-{}-{}.bmp", sh.idx, NAV[sh.idx].1.replace([' ', '&'], ""), sh.part));
                    let flag = sh.pending.clone();
                    let c = ctx.clone();
                    ctx.request_screenshot(move |img| {
                        save_bmp(&path, &img);
                        *flag.lock().unwrap() = false;
                        c.request_repaint();
                    });
                }
            }
        }
        egui::Panel::left("nav").resizable(false).exact_size(210.0).frame(egui::Frame::new().fill(Color32::from_rgb(14, 14, 18)).inner_margin(12.0)).show(ui, |ui| {
            let page = &mut self.page;
            let busy = self.sh.busy();
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                if busy {
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new());
                        ui.label(RichText::new("Working...").color(MUTED));
                    });
                }
                if !crate::win::is_admin() {
                    ui.label(RichText::new("Not running as administrator: most changes will fail.").color(BAD).size(11.0));
                }
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    // scrolls when the window is short, so every page stays reachable
                    egui::ScrollArea::vertical().id_salt("nav_scroll").auto_shrink([false, false]).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("IXC").size(24.0).strong().color(ACCENT));
                            ui.label(RichText::new("Ignite").size(24.0).strong());
                        });
                        ui.label(RichText::new(format!("v{}  by InFerNoxC", core::VERSION)).size(11.0).color(MUTED));
                        ui.add_space(10.0);
                        let mut group = "";
                        for (p, name, g) in NAV {
                            if *g != group {
                                group = g;
                                ui.add_space(6.0);
                                ui.label(RichText::new(g.to_uppercase()).size(10.5).color(MUTED));
                            }
                            let selected = *page == *p;
                            let icon = NAV_ICONS.iter().find(|(n, _)| n == name).map(|x| x.1).unwrap_or("");
                            let col = if selected { ACCENT } else { Color32::from_gray(215) };
                            let badge = if *p == Page::GameBoost && crate::game::active() { RichText::new("● ON").size(11.0).color(GOOD) } else { RichText::new("") };
                            let r = ui.add(egui::Button::selectable(selected, RichText::new(format!("{icon}   {name}")).color(col)).right_text(badge).min_size(egui::vec2(180.0, 30.0)));
                            if r.clicked() {
                                *page = *p;
                            }
                        }
                    });
                });
            });
        });
        let toast = self.sh.toast.clone();
        if let Some((t, at)) = &toast {
            if at.elapsed() < Duration::from_secs(12) {
                egui::Panel::bottom("toast").frame(egui::Frame::new().fill(Color32::from_rgb(36, 26, 20)).inner_margin(10.0)).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(t).color(Color32::from_rgb(255, 200, 170)));
                        if ui.small_button("Close").clicked() {
                            self.sh.toast = None;
                        }
                    });
                });
                ctx.request_repaint_after(Duration::from_secs(1));
            }
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 18, right: 12, top: 14, bottom: 8 })).show(ui, |ui| {
            let mut sa = egui::ScrollArea::vertical().auto_shrink(false).id_salt(format!("{:?}", self.page));
            if let Some(y) = scroll_to {
                sa = sa.vertical_scroll_offset(y);
            }
            sa.show(ui, |ui| {
                let w = ui.available_width().min(1100.0);
                ui.set_max_width(w);
                match self.page {
                    Page::Setup => self.p_setup.ui(ui, &mut self.sh),
                    Page::Dashboard => self.p_dash.ui(ui, &mut self.sh),
                    Page::GameBoost => self.p_boost.ui(ui, &mut self.sh),
                    Page::SmartTune => self.p_tune.ui(ui, &mut self.sh),
                    Page::Processes => self.p_procs.ui(ui, &mut self.sh),
                    Page::Profiles => self.p_prof.ui(ui, &mut self.sh),
                    Page::Overlays => self.p_over.ui(ui, &mut self.sh),
                    Page::Clean => self.p_clean.ui(ui, &mut self.sh),
                    Page::Debloat => self.p_debloat.ui(ui, &mut self.sh),
                    Page::Startup => self.p_start.ui(ui, &mut self.sh),
                    Page::Installed => self.p_inst.ui(ui, &mut self.sh),
                    Page::Install => self.p_install.ui(ui, &mut self.sh),
                    Page::Updates => self.p_upd.ui(ui, &mut self.sh),
                    Page::Taskbar => self.p_tb.ui(ui, &mut self.sh),
                    Page::Crash => self.p_crash.ui(ui, &mut self.sh),
                    Page::Settings => self.p_set.ui(ui, &mut self.sh),
                }
                ui.add_space(30.0);
            });
        });
        self.sh.dialogs(&ctx);
        if crate::game::active() || self.sh.busy() {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        crate::boost::hold_timer(false);
    }
}

pub fn page_head(ui: &mut egui::Ui, title: &str, sub: &str, help_key: &str) {
    ui.label(RichText::new(title).size(26.0).strong());
    ui.label(RichText::new(sub).color(MUTED));
    if !help_key.is_empty() {
        help_box(ui, help_key);
    }
    ui.add_space(8.0);
}

pub fn run(update_note: Option<String>, minimized: bool) -> eframe::Result {
    let icon = egui::IconData { rgba: include_bytes!("../../assets/icon64.rgba").to_vec(), width: 64, height: 64 };
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title(core::NAME).with_inner_size(test_size().unwrap_or([1240.0, 800.0])).with_min_inner_size([900.0, 600.0]).with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(core::NAME, opts, Box::new(move |cc| {
        if minimized {
            cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        Ok(Box::new(App::new(cc, update_note)))
    }))
}

/// Clicks through the real window without a screen: every navigation button, at three window sizes
/// (normal, snapped to half a 1080p screen, and the smallest allowed), plus the safe buttons.
/// Nothing here changes Windows: the one tuning switch it flips is cancelled at the restore-point question.
#[cfg(all(test, windows))]
mod click_tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    fn frames(h: &mut Harness<'_, App>, n: usize) {
        for _ in 0..n {
            h.step();
            std::thread::sleep(Duration::from_millis(15));
        }
    }

    fn nav(h: &mut Harness<'_, App>, name: &str) {
        let label = format!("   {name}");
        h.query_all_by_label_contains(&label).next().unwrap_or_else(|| panic!("no navigation button for {name}")).scroll_to_me();
        frames(h, 3);
        h.query_all_by_label_contains(&label).next().unwrap().click();
        frames(h, 4);
    }

    fn wait_for(h: &mut Harness<'_, App>, text: &str, secs: u64) -> bool {
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(secs) {
            frames(h, 5);
            if h.query_all_by_label_contains(text).next().is_some() {
                return true;
            }
        }
        false
    }

    #[test]
    fn every_page_and_safe_button_works_at_every_window_size() {
        let mut h = Harness::builder().with_size(egui::vec2(1240.0, 800.0)).build_eframe(|cc| App::new(cc, None));
        frames(&mut h, 10);
        for size in [egui::vec2(1240.0, 800.0), egui::vec2(960.0, 1000.0), egui::vec2(900.0, 600.0), egui::vec2(1920.0, 1040.0)] {
            h.set_size(size);
            for (page, name, _) in NAV {
                nav(&mut h, name);
                assert_eq!(h.state().page, *page, "clicking {name} at {size:?} did not open it");
            }
        }

        // Clean: Scan sizes is read only
        nav(&mut h, "Clean & Optimize");
        h.get_by_label("Scan sizes").click();
        assert!(wait_for(&mut h, "MB", 120) || wait_for(&mut h, "GB", 5), "Scan sizes showed no sizes");

        // Processes: sorting
        nav(&mut h, "Processes");
        for s in ["GPU", "Memory", "Video memory", "Name", "CPU"] {
            h.query_all_by_label(s).next().expect("sort button").click();
            frames(&mut h, 3);
        }

        // Debloat: tabs
        nav(&mut h, "Debloat");
        h.get_by_label("Services").click();
        frames(&mut h, 3);
        h.get_by_label("Windows apps").click();
        frames(&mut h, 3);

        // Settings: update check reaches GitHub
        nav(&mut h, "Settings & About");
        h.get_by_label("Check for updates").click();
        assert!(wait_for(&mut h, "latest version", 60) || wait_for(&mut h, "is available", 2), "update check gave no answer");

        // Smart Tune: a tuning change must ask about a restore point first, and Cancel must change nothing
        crate::safety::set_mode("ask");
        nav(&mut h, "Smart Tune");
        let hw = crate::hw::HardwareInfo::read();
        let tw = crate::tune::build(&hw, false);
        // a setting that is off now: turning it on is a tuning change (turning one off only puts back a saved value)
        let Some(t) = tw.iter().find(|t| t.skip.is_none() && !t.is_on() && matches!(t.kind, crate::tune::Kind::Registry(_))) else {
            return;
        };
        let before = t.current();
        h.get_by_label(t.title).scroll_to_me();
        frames(&mut h, 3);
        h.get_by_label(t.title).click();
        assert!(wait_for(&mut h, "Make restore point, then apply", 5), "the restore-point question did not appear for {}", t.id);
        h.get_by_label("Cancel").click();
        frames(&mut h, 10);
        std::thread::sleep(Duration::from_secs(2));
        frames(&mut h, 5);
        assert_eq!(t.current(), before, "Cancel still changed {}", t.id);
        assert!(h.query_all_by_label_contains("Make restore point, then apply").next().is_none(), "the question did not close");
    }
}
