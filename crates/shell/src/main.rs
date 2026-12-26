#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod acts;
mod app;
mod arrange;
mod clips;
mod companion;
mod drop;
mod first;
mod fit;
mod guard;
mod icons;
mod input;
mod install;
mod jobs;
mod layout;
mod overlay;
mod phone;
mod pick;
mod render;
mod search;
mod share;
mod shelf;
mod spotify;
mod state;
mod surface;
mod take;
mod ui;
mod uia;
mod views;
mod win;

use smooth_core::config::{Config, Lang};
use smooth_platform::{taskbar, util};
use std::time::{Duration, Instant};
use windows::Win32::Storage::FileSystem::{GetFileType, FILE_TYPE_DISK, FILE_TYPE_PIPE};
use windows::Win32::System::Console::{AttachConsole, GetStdHandle, ATTACH_PARENT_PROCESS, STD_OUTPUT_HANDLE};
use windows::Win32::UI::HiDpi::*;

const HELP: &str = "smooth [option]
  (nothing)     start, or open the settings of the running copy; the first time it asks how
  --try         start over the middle of the Windows taskbar, which stays; no keys are taken
  --quit        end the running copy
  --restore     bring the Windows taskbar back
  --install     copy to your programs, with a shortcut
  --uninstall   remove that copy
  --pages       say where browsers have their pages
  --version";

/// How long to wait for Explorer where there is nothing else to do.
const PATIENCE: Duration = Duration::from_secs(2);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map_or("", |s| s.as_str());
    let first = arg(0);
    if matches!(first, "--render" | "--pages" | "--help" | "-h" | "/?" | "--version") {
        // A program without a console can still write to the one it was started from. Not if somebody is reading
        // through a pipe or into a file, as the updater does: the console would take its place.
        unsafe {
            let read = GetStdHandle(STD_OUTPUT_HANDLE).is_ok_and(|h| matches!(GetFileType(h), FILE_TYPE_PIPE | FILE_TYPE_DISK));
            if !read {
                let _ = AttachConsole(ATTACH_PARENT_PROCESS);
            }
        }
    }
    let end = |r: windows::core::Result<()>| {
        if let Err(e) = r {
            install::failed(&e);
            std::process::exit(1);
        }
    };
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    // The question of the first start and the uninstaller speak before there is an `App`.
    let language = Config::load(&app::file("config.toml")).general.language;
    smooth_core::i18n::set_portuguese(language == Lang::Pt);
    match first {
        "" | "--try" => run(first == "--try"),
        "--render" => {
            if let Err(e) = render::run(&args[1..]) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        "--pages" => {
            // Where browsers say their pages are, for when the bar does not keep to one. Only places, no titles.
            for w in smooth_platform::wins::Lister::default().list().iter().filter(|w| !w.minimized) {
                println!("{} {:?}", util::file_stem(&w.exe), smooth_platform::wins::frame(w.hwnd).unwrap_or_default());
                for p in smooth_platform::wins::pages(w.hwnd) {
                    println!("  page {p:?}");
                }
            }
        }
        "--guard" => guard::detach(arg(1).parse().unwrap_or(0)),
        "--watch" => guard::watch(arg(1).parse().unwrap_or(0)),
        taskbar::PLACE => taskbar::place(&args[1..]),
        "--restore" => taskbar::restore(),
        "--quit" => {
            // Come back only when it is gone, so that whatever follows can start a new one.
            if let Some(pid) = win::call(win::Call::Quit) {
                guard::ended(pid, Duration::from_secs(10));
            }
        }
        "--install" => end(install::install()),
        "--uninstall" => end(install::uninstall()),
        "--claude-statusline" => install::claude_line(),
        smooth_core::claude::FLAG => install::claude_hook(arg(1)),
        "--version" => println!("{} {}", smooth_core::APP, env!("CARGO_PKG_VERSION")),
        "--help" | "-h" | "/?" => println!("{HELP}"),
        other => {
            eprintln!("unknown option: {other}\n{HELP}");
            std::process::exit(2);
        }
    }
}

fn run(trial: bool) {
    let since = Instant::now();
    while !guard::alone() {
        // The other copy may be about to end. Then this one takes its place.
        match win::call(win::Call::Show) {
            Some(pid) if !guard::ended(pid, Duration::from_millis(1500)) => return,
            _ if since.elapsed() > Duration::from_secs(5) => return,
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    let var = |k: &str| std::env::var(k).ok();
    let screens = var("SMOOTH_SCREEN").map_or(0, |s| s.split(',').filter_map(|n| n.trim().parse::<u32>().ok()).filter(|n| *n < 32).fold(0, |bits, n| bits | 1 << n));
    let hands_off = var("SMOOTH_TEST").is_some();
    let trial = trial
        || !hands_off
            && match first::ask() {
                first::Start::Full => false,
                first::Start::Trial => true,
                first::Start::No => return,
            };
    let how = app::Run { trial, hands_off, screens };
    if !trial {
        // A copy that did not end properly may have left the taskbar hidden.
        taskbar::give_back(PATIENCE);
        guard::start();
    }
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        let text = format!("{} {}\n{p}\n{}\n", smooth_core::APP, env!("CARGO_PKG_VERSION"), std::backtrace::Backtrace::force_capture());
        let _ = std::fs::write(util::data_dir().join("crash.txt"), text);
        before(p);
    }));
    match std::panic::catch_unwind(|| app::start(how)) {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            taskbar::give_back(PATIENCE);
            install::failed(&e);
            std::process::exit(1);
        }
        Err(_) => {
            taskbar::give_back(PATIENCE);
            std::process::exit(guard::PANIC as i32);
        }
    }
}
