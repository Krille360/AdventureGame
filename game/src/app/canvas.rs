//! Opens the window and has Vulkan draw in it. What the driver has worked out is kept until the next time, unless the game
//! broke before it had shown anything for a while: then that may have been the reason, and it starts from nothing.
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
static DOUBT: AtomicBool = AtomicBool::new(false);

pub(super) fn open(w: u32, h: u32) -> Result<Window, String> {
    if doubt().exists() {
        put("graphics", "the game stopped the last time, right after it had been started: the driver starts from nothing");
        let _ = std::fs::remove_file(stock());
    }
    let _ = std::fs::create_dir_all(data_dir());
    let win = Window::open("Eldoria", crate::ICON, w, h)?;
    let _ = std::fs::write(doubt(), "");
    DOUBT.store(true, Ordering::Relaxed);
    if let Err(e) = gl::vulkan::start(&win, std::fs::read(stock()).ok()) {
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
    let _ = std::fs::write(stock(), gl::vulkan::cache());
}
