#![cfg_attr(not(test), windows_subsystem = "windows")]
#![allow(dead_code)]

mod apps;
mod boost;
mod clean;
mod core;
mod crash;
mod debloat;
mod dns;
mod game;
mod games;
mod help;
mod help_data;
mod hw;
mod ops;
mod overlays;
mod pagefile;
mod procs;
mod profiles;
mod safety;
mod selftest;
mod sensors;
mod setup;
mod startup;
mod taskbar;
mod tune;
#[cfg(windows)]
mod ui;
mod updates;
mod win;

/// Prints to the console the program was started from (it is a window app, so it has none of its own).
fn say(text: &str) {
    #[cfg(windows)]
    unsafe {
        let _ = windows::Win32::System::Console::AttachConsole(windows::Win32::System::Console::ATTACH_PARENT_PROCESS);
    }
    println!("{text}");
}

fn report(name: &str, (text, fails): (String, usize)) -> i32 {
    let f = core::data_dir().join(format!("{name}-result.txt"));
    let _ = std::fs::write(&f, &text);
    say(&text);
    say(&format!("Saved to {}", f.display()));
    if fails == 0 { 0 } else { 1 }
}

#[cfg(windows)]
fn ask(text: &str, buttons: u32) -> i32 {
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONQUESTION, MESSAGEBOX_STYLE, MessageBoxW};
    use windows::core::HSTRING;
    unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(format!("{} - made by InFerNoxC", core::NAME)), MESSAGEBOX_STYLE(buttons) | MB_ICONQUESTION).0 }
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let bt = std::backtrace::Backtrace::force_capture();
        core::log_err("PANIC", format!("{info}\n{bt}"));
    }));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |a: &str| args.iter().any(|x| x.eq_ignore_ascii_case(a));
    let code = if has("--selftest") {
        report("selftest", selftest::run_read_only())
    } else if has("--cleanmachine") {
        report("cleanmachine", selftest::run_clean_machine())
    } else if has("--functest") {
        report("functest", selftest::run_functional())
    } else if has("--cleanup") {
        clean::run_headless()
    } else if has("--appupdate") {
        updates::run_headless()
    } else if let Some(i) = args.iter().position(|a| a.eq_ignore_ascii_case("--helpdump")) {
        let dir = args.get(i + 1).cloned().unwrap_or_else(|| "docs".into());
        match help::dump(std::path::Path::new(&dir)) {
            Ok(n) => {
                say(&format!("Wrote {n} help pages to {dir}"));
                0
            }
            Err(e) => {
                say(&format!("Could not write the help: {e}"));
                1
            }
        }
    } else if has("--install") {
        // silent install, used by the clean-machine test
        match setup::install() {
            Ok(_) => {
                say(&format!("Installed to {}", setup::install_dir().display()));
                0
            }
            Err(e) => {
                say(&format!("Install failed: {e}"));
                1
            }
        }
    } else if has("--uninstall") {
        run_uninstall(has("--quiet"))
    } else if has("--version") {
        say(&format!("{} {}", core::NAME, core::VERSION));
        0
    } else {
        run_window(&args)
    };
    std::process::exit(code);
}

fn run_uninstall(quiet: bool) -> i32 {
    #[cfg(windows)]
    if !quiet && ask(&format!("Remove {} from this PC?\n\nYour settings and backups are kept so you can still put changes back later.", core::NAME), 4) != 6 {
        return 0;
    }
    match setup::uninstall() {
        Ok(_) => {
            #[cfg(windows)]
            if !quiet {
                ask(&format!("{} was removed.", core::NAME), 0);
            }
            0
        }
        Err(e) => {
            say(&e);
            1
        }
    }
}

fn run_window(args: &[String]) -> i32 {
    let has = |a: &str| args.iter().any(|x| x.eq_ignore_ascii_case(a));
    if !setup::take_single_instance(if has("--updated") { 8000 } else { 1500 }) {
        // another copy is open; it stays the only one
        return 0;
    }
    setup::cleanup_old();
    setup::refresh_version();
    game::restore_if_left_over();
    profiles::migrate_old_profiles();
    core::log_info(format!("{} {} started", core::NAME, core::VERSION));
    let mut note = None;
    if has("--updated") {
        note = Some(format!("Updated to version {}.", core::VERSION));
    }
    // The 1.x updater put this version in the old folder: move it to its new home once.
    if setup::is_old_location() {
        match setup::install() {
            Ok(_) => {
                let _ = std::process::Command::new(setup::installed_exe()).arg("--updated").spawn();
                return 0;
            }
            Err(e) => note = Some(format!("Could not move to the new install folder: {e}")),
        }
    }
    #[cfg(windows)]
    if setup::should_offer(args) {
        let already = setup::installed_exe().exists();
        let text = if already {
            format!("{} is already installed.\n\nYes: update it and open it\nNo: just run this copy\nCancel: close", core::NAME)
        } else {
            format!("Install {} on this PC?\n\nIt adds an icon to your Desktop and Start Menu. You can remove it any time from Settings > Apps.\n\nYes: install and open it\nNo: run once without installing\nCancel: close", core::NAME)
        };
        match ask(&text, 3) {
            6 => match setup::install() {
                Ok(_) => {
                    let _ = std::process::Command::new(setup::installed_exe()).spawn();
                    return 0;
                }
                Err(e) => {
                    ask(&format!("Could not install:\n\n{e}\n\n{} will run without installing.", core::NAME), 0);
                }
            },
            7 => core::Settings::set_bool("install_declined", true),
            _ => return 0,
        }
    }
    #[cfg(windows)]
    {
        if let Err(e) = ui::run(note, has("--tray")) {
            core::log_err("window", &e);
            ask(&format!("{} could not open its window:\n\n{e}\n\nThis usually means the graphics driver has no OpenGL 2 support (for example in a basic virtual machine).", core::NAME), 0);
            return 1;
        }
    }
    let _ = note;
    0
}
