//! Opens the window and has Vulkan draw in it. What the driver has worked out is kept until the next time, unless the game
//! broke before it had shown anything for a while: then that may have been the reason, and it starts from nothing. The same
//! goes for a driver that has given up, and for some time after that the card remembers what it was at.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

/// There while the game has been started and nobody knows yet whether it works.
fn doubt() -> std::path::PathBuf {
    data_dir().join("vulkan.trying")
}
/// What the driver has worked out, so that it need not do it again.
fn stock() -> std::path::PathBuf {
    data_dir().join("vulkan.cache")
}
/// How many times more the game is to be started with the card remembering what it does.
fn watched() -> std::path::PathBuf {
    data_dir().join("vulkan.lost")
}
const WATCH: u32 = 20;
static DOUBT: AtomicBool = AtomicBool::new(false);

pub(super) fn open(w: u32, h: u32) -> Result<Window, String> {
    if doubt().exists() {
        put("graphics", "the game stopped the last time, right after it had been started: the driver starts from nothing");
        let _ = std::fs::remove_file(stock());
    }
    let _ = std::fs::create_dir_all(data_dir());
    let left = std::fs::read_to_string(watched()).ok().and_then(|t| t.trim().parse::<u32>().ok()).unwrap_or(0).min(WATCH);
    if left > 0 {
        put("graphics", "the driver has given up before: the card remembers what it draws, if it can");
        let _ = if left > 1 { std::fs::write(watched(), (left - 1).to_string()) } else { std::fs::remove_file(watched()) };
    }
    let win = Window::open("Eldoria", crate::ICON, w, h)?;
    let _ = std::fs::write(doubt(), "");
    DOUBT.store(true, Ordering::Relaxed);
    if let Err(e) = gl::vulkan::start(&win, std::fs::read(stock()).ok(), left > 0) {
        // that is said, and not a thing to wonder about the next time
        well();
        win.close();
        return Err(e);
    }
    Ok(win)
}
/// It has worked for a while.
pub(super) fn well() {
    if DOUBT.swap(false, Ordering::Relaxed) {
        let _ = std::fs::remove_file(doubt());
    }
}
pub(super) fn close() {
    well();
    gl::vulkan::stop();
    // all of it or nothing: half of it would be handed to the driver the next time
    let new = stock().with_extension("new");
    if std::fs::write(&new, gl::vulkan::cache()).is_ok() {
        let _ = std::fs::rename(new, stock());
    }
}
/// The driver has given up, and the game with it. What it had worked out is not trusted any more, the next time more is
/// written down, and whoever plays is told what it was.
pub(super) fn lost(told: bool) {
    let _ = std::fs::remove_file(stock());
    let _ = std::fs::write(watched(), WATCH.to_string());
    well();
    if told {
        let log = wire::log::place().map_or("latest.log".into(), |p| p.join("latest.log").display().to_string());
        ink::platform::tell("Eldoria had to stop", &format!("The driver for the graphics card stopped and had to start over, and the game cannot go on drawing after that. Your hero is kept on the server.\n\nYou can start the game again. If it happens more than once, look for a newer driver for the graphics card, and show this file to whoever makes the game: it says what the driver was doing.\n\n{log}"));
    }
}
