#![cfg_attr(windows, windows_subsystem = "windows")]
#![allow(dead_code)]
// tables that came over from the first game keep their numbers as they were
#![allow(clippy::approx_constant, clippy::too_many_arguments, clippy::type_complexity)]
mod actors;
mod app;
mod input;
mod lab;
mod lobby;
mod play;
mod save;
mod sound;
mod ui;
mod world;

fn main() {
    // a window without a console has nowhere to print, so whatever goes wrong ends up in a file
    std::panic::set_hook(Box::new(|i| {
        eprintln!("{i}");
        let d = ink::platform::data_dir();
        let _ = std::fs::create_dir_all(&d);
        let _ = std::fs::write(d.join("crash.txt"), format!("Eldoria {}\n{i}\n", env!("CARGO_PKG_VERSION")));
    }));
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--lab") => lab::run(&args),
        Some("--view") => lab::view(&args),
        Some("--zoo") => lab::zoo(&args),
        Some("--demo") => app::demo(&args[1]),
        _ => app::run(),
    }
}
