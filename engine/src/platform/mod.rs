//! One window and its input, on Windows and Linux.

#[cfg(target_os = "linux")]
#[allow(non_snake_case)]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{audio_thread, ear_thread, give_way, introduce, tell, vulkan, Window};
#[cfg(windows)]
#[allow(non_snake_case)]
mod windows;
#[cfg(windows)]
pub use windows::{audio_thread, ear_thread, give_way, has_icon, introduce, tell, vulkan, Window};

/// How many can work beside the one who draws: one for every core there is, except the one that needs for itself.
pub fn hands() -> usize {
    std::thread::available_parallelism().map_or(2, |n| n.get()).saturating_sub(1).max(1)
}
/// Works at something beside everything else, and gives way to whoever draws and plays. All cores can be kept busy like
/// that without a picture coming late.
pub fn aside<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> std::thread::JoinHandle<T> {
    std::thread::spawn(move || {
        give_way();
        f()
    })
}

/// Keys by their place on the keyboard, so WASD sits right on every layout.
/// The numbers are the scan codes that both Windows and Linux use.
pub mod key {
    pub const ESC: u16 = 1;
    pub const N1: u16 = 2;
    pub const N2: u16 = 3;
    pub const N3: u16 = 4;
    pub const N4: u16 = 5;
    pub const N5: u16 = 6;
    pub const N6: u16 = 7;
    pub const N7: u16 = 8;
    pub const N8: u16 = 9;
    pub const N9: u16 = 10;
    pub const BACKSPACE: u16 = 14;
    pub const TAB: u16 = 15;
    pub const Q: u16 = 16;
    pub const W: u16 = 17;
    pub const E: u16 = 18;
    pub const R: u16 = 19;
    pub const T: u16 = 20;
    pub const Y: u16 = 21;
    pub const U: u16 = 22;
    pub const I: u16 = 23;
    pub const O: u16 = 24;
    pub const P: u16 = 25;
    pub const ENTER: u16 = 28;
    pub const A: u16 = 30;
    pub const S: u16 = 31;
    pub const D: u16 = 32;
    pub const F: u16 = 33;
    pub const G: u16 = 34;
    pub const H: u16 = 35;
    pub const J: u16 = 36;
    pub const K: u16 = 37;
    pub const L: u16 = 38;
    pub const LSHIFT: u16 = 42;
    pub const Z: u16 = 44;
    pub const X: u16 = 45;
    pub const C: u16 = 46;
    pub const V: u16 = 47;
    pub const B: u16 = 48;
    pub const N: u16 = 49;
    pub const M: u16 = 50;
    pub const ALT: u16 = 56;
    pub const SPACE: u16 = 57;
    pub const F11: u16 = 87;
    pub const F12: u16 = 88;
    pub const UP: u16 = 103;
    pub const LEFT: u16 = 105;
    pub const RIGHT: u16 = 106;
    pub const DOWN: u16 = 108;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Key(u16, bool),
    Char(char),
    /// Movement of the mouse itself, only while it is grabbed.
    Look(f32, f32),
    /// Where the pointer is in the window.
    Pointer(f32, f32),
    /// 0 left, 1 right, 2 middle.
    Button(u8, bool),
    Wheel(f32),
    Resize(u32, u32),
    Focus(bool),
    Close,
}

/// How the window lies on the screen.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Show {
    /// An ordinary one, with a frame.
    #[default]
    Framed,
    /// As large as the screen and without a frame, but other windows can lie on top of it.
    Whole,
    /// It has the screen to itself, and steps aside when one goes to another program.
    Full,
}
/// An ordinary window: how large it is inside, where it stands if that is known, and whether it fills the desktop.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Frame {
    pub size: (u32, u32),
    pub at: Option<(i32, i32)>,
    pub max: bool,
}
/// A window that leaves room for its frame and the taskbar, whatever the screen.
fn fit(w: u32, h: u32, sw: i32, sh: i32) -> (u32, u32) {
    let k = (sw as f32 * 0.94 / w as f32).min(sh as f32 * 0.86 / h as f32).clamp(0.3, 1.0);
    ((w as f32 * k) as u32, (h as f32 * k) as u32)
}
/// The folder where programs keep what is one's own.
fn home() -> std::path::PathBuf {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(std::path::PathBuf::from);
    let base = if cfg!(windows) {
        env("APPDATA")
    } else {
        env("XDG_DATA_HOME").or_else(|| env("HOME").map(|h| h.join(".local/share")))
    };
    base.unwrap_or_else(|| ".".into())
}
/// The folder where saves live.
pub fn data_dir() -> std::path::PathBuf {
    home().join(if cfg!(windows) { "Eldoria" } else { "eldoria" })
}
