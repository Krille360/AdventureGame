#![cfg_attr(windows, windows_subsystem = "windows")]
#![allow(dead_code)]
// tables that came over from the first game keep their numbers as they were
#![allow(clippy::approx_constant, clippy::too_many_arguments, clippy::type_complexity)]
/// The crest in every size a desktop asks for. The program for Windows has it in its file as well: see `build.rs`.
pub const ICON: &[u8] = include_bytes!("../assets/eldoria.ico");
mod actors;
mod app;
mod diary;
mod input;
mod lab;
mod lobby;
mod play;
mod save;
mod sound;
mod tunes;
mod ui;
mod world;

fn main() {
    // a window without a console has nowhere to print, so whatever goes wrong ends up in a file
    std::panic::set_hook(Box::new(|i| {
        eprintln!("{i}");
        diary::broke(i);
        let d = ink::platform::data_dir();
        let _ = std::fs::create_dir_all(&d);
        let _ = std::fs::write(d.join("crash.txt"), format!("Eldoria {}\n{i}\n", env!("CARGO_PKG_VERSION")));
    }));
    // whoever is logged in in the launcher is logged in here
    wire::glic::take_over();
    let args: Vec<String> = std::env::args().skip(1).collect();
    diary::open(args.first().is_some_and(|a| a.starts_with("--")));
    wire::log::put("login", &wire::glic::handover());
    match args.first().map(String::as_str) {
        Some("--lab") => lab::run(&args),
        Some("--view") => lab::view(&args),
        Some("--zoo") => lab::zoo(&args),
        Some("--map") => lab::map(&args),
        Some("--tune") => {
            // --tune file n: a tune as numbers, to be listened to
            let w = tunes::TUNES[args[2].parse::<usize>().unwrap()].play();
            std::fs::write(&args[1], w.iter().flat_map(|v| ((v * 32000.0) as i16).to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
        Some("--demo") => app::demo(&args[1]),
        _ => app::run(),
    }
}

#[cfg(test)]
mod tests {
    /// The build script puts it into everything that is built from here, the tests as well.
    #[test]
    #[cfg(windows)]
    fn windows_finds_the_crest_in_the_program() {
        assert!(ink::platform::has_icon());
    }
}
