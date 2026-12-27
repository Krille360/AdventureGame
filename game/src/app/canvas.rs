//! Opens the window for what one has chosen to draw with. OpenGL is always there. Vulkan is newer, and if it cannot be had,
//! or the game broke with it the last time before it had shown anything for a while, OpenGL is taken instead.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

/// There while Vulkan has been started and nobody knows yet whether it works.
fn doubt() -> std::path::PathBuf {
    data_dir().join("vulkan.trying")
}
/// What the driver has worked out, so that it need not do it again.
fn stock() -> std::path::PathBuf {
    data_dir().join("vulkan.cache")
}
static DOUBT: AtomicBool = AtomicBool::new(false);

/// `ELDORIA_GRAPHICS`, `opengl` or `vulkan`, says more than the setting.
pub(super) fn open(w: u32, h: u32, api: u8) -> Result<Window, String> {
    let said = std::env::var("ELDORIA_GRAPHICS").unwrap_or_default().to_lowercase();
    let vulkan = match said.as_str() { "vulkan" => true, "opengl" => false, _ => api == 1 };
    if vulkan {
        match with_vulkan(w, h, said.is_empty()) {
            Ok(w) => return Ok(w),
            Err(e) => put("graphics", &format!("OpenGL is used instead of Vulkan: {e}")),
        }
    }
    let win = Window::open("Eldoria", crate::ICON, w, h, false)?;
    gl::load(&win)?;
    Ok(win)
}
fn with_vulkan(w: u32, h: u32, careful: bool) -> Result<Window, String> {
    if careful && doubt().exists() {
        // the next time it is tried again: it may have been something else, or the driver may be a new one
        let _ = std::fs::remove_file(doubt());
        return Err("the game stopped the last time, right after it had been started".into());
    }
    let _ = std::fs::create_dir_all(data_dir());
    let win = Window::open("Eldoria", crate::ICON, w, h, true)?;
    if careful {
        let _ = std::fs::write(doubt(), "");
        DOUBT.store(true, Ordering::Relaxed);
    }
    if let Err(e) = gl::vulkan::start(&win, std::fs::read(stock()).ok()) {
        win.close();
        well();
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
    if gl::is_vulkan() {
        gl::vulkan::stop();
        let _ = std::fs::write(stock(), gl::vulkan::cache());
    }
}
