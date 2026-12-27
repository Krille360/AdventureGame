//! X11, GLX and ALSA, loaded when the game starts. Works under Wayland through XWayland.

use super::{Event, Frame, Show};
use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void, CStr, CString};
use std::ptr::null_mut;

#[link(name = "dl")]
extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(lib: *mut c_void, name: *const c_char) -> *mut c_void;
}
struct Lib(*mut c_void);
impl Lib {
    fn open(names: &[&str]) -> Option<Lib> {
        names.iter().find_map(|n| {
            let n = CString::new(*n).unwrap();
            let l = unsafe { dlopen(n.as_ptr(), 2) };
            (!l.is_null()).then_some(Lib(l))
        })
    }
    fn sym(&self, name: &str) -> *mut c_void {
        let n = CString::new(name).unwrap();
        unsafe { dlsym(self.0, n.as_ptr()) }
    }
}
/// A table of functions from a shared library.
macro_rules! table {
    ($name:ident { $($f:ident: fn($($a:ty),*) $(-> $r:ty)?),* $(,)? }) => {
        #[allow(non_snake_case)]
        struct $name { $($f: unsafe extern "C" fn($($a),*) $(-> $r)?),* }
        impl $name {
            fn load(l: &Lib) -> Result<Self, String> {
                $(let $f = l.sym(stringify!($f)); if $f.is_null() { return Err(format!("{} is missing", stringify!($f))) })*
                Ok(unsafe { $name { $($f: std::mem::transmute::<*mut c_void, unsafe extern "C" fn($($a),*) $(-> $r)?>($f)),* } })
            }
        }
    };
}
type Dpy = *mut c_void;
type Xid = c_ulong;
type Atom = c_ulong;

table!(X11 {
    XOpenDisplay: fn(*const c_char) -> Dpy,
    XDefaultScreen: fn(Dpy) -> c_int,
    XDisplayWidth: fn(Dpy, c_int) -> c_int,
    XDisplayHeight: fn(Dpy, c_int) -> c_int,
    XRootWindow: fn(Dpy, c_int) -> Xid,
    XCreateColormap: fn(Dpy, Xid, *mut c_void, c_int) -> Xid,
    XCreateWindow: fn(Dpy, Xid, c_int, c_int, c_uint, c_uint, c_uint, c_int, c_uint, *mut c_void, c_ulong, *mut Attrs) -> Xid,
    XMapWindow: fn(Dpy, Xid) -> c_int,
    XStoreName: fn(Dpy, Xid, *const c_char) -> c_int,
    XChangeProperty: fn(Dpy, Xid, Atom, Atom, c_int, c_int, *const c_void, c_int) -> c_int,
    XInternAtom: fn(Dpy, *const c_char, c_int) -> Atom,
    XSetWMProtocols: fn(Dpy, Xid, *mut Atom, c_int) -> c_int,
    XPending: fn(Dpy) -> c_int,
    XNextEvent: fn(Dpy, *mut XEvent) -> c_int,
    XPeekEvent: fn(Dpy, *mut XEvent) -> c_int,
    XLookupString: fn(*mut XEvent, *mut c_char, c_int, *mut c_ulong, *mut c_void) -> c_int,
    XCreateBitmapFromData: fn(Dpy, Xid, *const c_char, c_uint, c_uint) -> Xid,
    XCreatePixmapCursor: fn(Dpy, Xid, Xid, *mut [c_ulong; 4], *mut [c_ulong; 4], c_uint, c_uint) -> Xid,
    XDefineCursor: fn(Dpy, Xid, Xid) -> c_int,
    XUndefineCursor: fn(Dpy, Xid) -> c_int,
    XGrabPointer: fn(Dpy, Xid, c_int, c_uint, c_int, c_int, Xid, Xid, c_ulong) -> c_int,
    XUngrabPointer: fn(Dpy, c_ulong) -> c_int,
    XWarpPointer: fn(Dpy, Xid, Xid, c_int, c_int, c_uint, c_uint, c_int, c_int) -> c_int,
    XSendEvent: fn(Dpy, Xid, c_int, c_long, *mut XEvent) -> c_int,
    XFlush: fn(Dpy) -> c_int,
    XGetWindowProperty: fn(Dpy, Xid, Atom, c_long, c_long, c_int, Atom, *mut Atom, *mut c_int, *mut c_ulong, *mut c_ulong, *mut *mut c_void) -> c_int,
    XFree: fn(*mut c_void) -> c_int,
    XDestroyWindow: fn(Dpy, Xid) -> c_int,
    XCloseDisplay: fn(Dpy) -> c_int,
    XDefaultVisual: fn(Dpy, c_int) -> *mut c_void,
    XDefaultDepth: fn(Dpy, c_int) -> c_int,
    XQueryExtension: fn(Dpy, *const c_char, *mut c_int, *mut c_int, *mut c_int) -> c_int,
    XGetEventData: fn(Dpy, *mut XEvent) -> c_int,
    XFreeEventData: fn(Dpy, *mut XEvent),
});
table!(Glx {
    glXChooseFBConfig: fn(Dpy, c_int, *const c_int, *mut c_int) -> *mut *mut c_void,
    glXGetVisualFromFBConfig: fn(Dpy, *mut c_void) -> *mut Visual,
    glXMakeCurrent: fn(Dpy, Xid, *mut c_void) -> c_int,
    glXSwapBuffers: fn(Dpy, Xid),
    glXQueryExtensionsString: fn(Dpy, c_int) -> *const c_char,
    glXGetProcAddressARB: fn(*const c_char) -> *const c_void,
});

#[repr(C)]
struct Attrs {
    background_pixmap: Xid,
    background_pixel: c_ulong,
    border_pixmap: Xid,
    border_pixel: c_ulong,
    bit_gravity: c_int,
    win_gravity: c_int,
    backing_store: c_int,
    backing_planes: c_ulong,
    backing_pixel: c_ulong,
    save_under: c_int,
    event_mask: c_long,
    do_not_propagate: c_long,
    override_redirect: c_int,
    colormap: Xid,
    cursor: Xid,
}
#[repr(C)]
struct Visual {
    visual: *mut c_void,
    id: c_ulong,
    screen: c_int,
    depth: c_int,
}
/// Every X event fits in 24 longs. The fields are read by offset below.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
struct XEvent([c_long; 24]);
impl XEvent {
    fn kind(&self) -> c_int {
        self.0[0] as c_int
    }
    fn int(&self, byte: usize) -> c_int {
        unsafe { *(self.0.as_ptr() as *const u8).add(byte).cast::<c_int>() }
    }
}

extern "C" {
    fn gethostname(name: *mut c_char, len: usize) -> c_int;
    fn setpriority(which: c_int, who: c_uint, nice: c_int) -> c_int;
}
/// Where Vulkan begins, if there is any: the one function that all the others are asked of.
pub fn vulkan() -> Option<*const c_void> {
    let p = Lib::open(&["libvulkan.so.1", "libvulkan.so"])?.sym("vkGetInstanceProcAddr");
    (!p.is_null()).then_some(p.cast_const())
}
/// This thread, and those it starts, come after the others when there is not room for everybody.
pub fn give_way() {
    // on Linux it is only the thread that asks, not the whole program
    unsafe { setpriority(0, 0, 10) };
}
/// The name the window goes by among the others, and the desktop finds the program by.
const CLASS: &str = "eldoria";
/// The pictures in an icon that are written as plain points, each with its size and then row after row from the top.
fn pictures(ico: &[u8]) -> Vec<Vec<c_ulong>> {
    let num = |i: usize| ico.get(i..i + 4).map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap()) as usize);
    (0..*ico.get(4).unwrap_or(&0) as usize).filter_map(|i| {
        let (n, at) = (*ico.get(6 + i * 16)? as usize, num(6 + i * 16 + 12));
        // the largest is a PNG file, and has a width of nought here since 256 does not fit
        if n == 0 || num(at) != 40 {
            return None;
        }
        let px = |x, y| num(at + 40 + ((n - 1 - y) * n + x) * 4) as c_ulong;
        Some([n as c_ulong, n as c_ulong].into_iter().chain((0..n * n).map(|i| px(i % n, i / n))).collect())
    }).collect()
}
/// The largest picture, as the PNG file it is.
fn largest(ico: &[u8]) -> Option<&[u8]> {
    let at = ico.windows(8).position(|w| w == b"\x89PNG\r\n\x1a\n")?;
    Some(&ico[at..])
}
/// What the desktop reads to know what a program is called and looks like. It is not shown among the programs one can
/// start: whatever put the game there does that, and sees to it that it is the newest.
fn entry(name: &str, about: &str, exe: &str, icon: &str) -> String {
    let exe: String = exe.chars().flat_map(|c| match c {
        // once for the quotes, and once more since it is a line in a file
        '"' | '`' | '$' => vec!['\\', '\\', c],
        '\\' => vec!['\\'; 4],
        '%' => vec!['%', '%'],
        c => vec![c],
    }).collect();
    format!("[Desktop Entry]\nType=Application\nName={name}\nComment={about}\nExec=\"{exe}\"\nIcon={icon}\nTerminal=false\nCategories=Game;\nStartupWMClass={CLASS}\nNoDisplay=true\n")
}
/// The file of a program has no picture of its own on Linux: the desktop has to be told, in the folder it looks in.
/// Nothing is written if it knows already.
pub fn introduce(name: &str, about: &str, ico: &[u8]) {
    let (Some(png), Some(exe)) = (largest(ico), std::env::current_exe().ok().and_then(|p| p.to_str().map(String::from))) else { return };
    let home = super::home();
    let (dir, apps) = (home.join("icons/hicolor/256x256/apps"), home.join("applications"));
    let (icon, file) = (dir.join("eldoria.png"), apps.join("eldoria.desktop"));
    let text = entry(name, about, &exe, &icon.to_string_lossy());
    let same = std::fs::read(&icon).is_ok_and(|b| b == png);
    if same && std::fs::read_to_string(&file).is_ok_and(|t| t == text) {
        return;
    }
    let write = || -> std::io::Result<()> {
        std::fs::create_dir_all(&dir)?;
        std::fs::create_dir_all(&apps)?;
        std::fs::write(&icon, png)?;
        std::fs::write(&file, text)
    };
    if write().is_err() {
        return;
    }
    // some file managers can show a picture on the very file, if they are asked to
    let mut url = String::from("file://");
    for b in icon.to_string_lossy().bytes() {
        if b.is_ascii_alphanumeric() || b"/._-~".contains(&b) { url.push(b as char) } else { url.push_str(&format!("%{b:02X}")) }
    }
    let gio = std::process::Command::new("gio").args(["set", &exe, "metadata::custom-icon", &url]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
    if let Ok(mut c) = gio {
        std::thread::spawn(move || c.wait());
    }
}

const MASK: c_long = 1 | 2 | 4 | 8 | 64 | (1 << 17) | (1 << 21); // keys, buttons, motion, structure, focus

pub struct Window {
    x: X11,
    /// Only for OpenGL. Vulkan finds its own way to the window.
    glx: Option<Glx>,
    dpy: Dpy,
    win: Xid,
    root: Xid,
    close: Atom,
    blank: Xid,
    size: (u32, u32),
    grabbed: bool,
    raw: c_int,
    how: Show,
    /// How it was the last time it had a frame.
    framed: Frame,
}

impl Window {
    /// The icon is one with many sizes, as Windows has them. A window for Vulkan is not one that OpenGL can draw in.
    pub fn open(title: &str, icon: &[u8], w: u32, h: u32, vulkan: bool) -> Result<Window, String> {
        let xl = Lib::open(&["libX11.so.6", "libX11.so"]).ok_or("libX11 was not found. On Arch: pacman -S libx11")?;
        let x = X11::load(&xl)?;
        let glx = if vulkan { None } else { Some(Glx::load(&Lib::open(&["libGL.so.1", "libGL.so"]).ok_or("libGL was not found. On Arch: pacman -S libglvnd mesa")?)?) };
        unsafe {
            let dpy = (x.XOpenDisplay)(std::ptr::null());
            if dpy.is_null() {
                return Err("no X display. Under Wayland, install and start XWayland".into());
            }
            let screen = (x.XDefaultScreen)(dpy);
            let root = (x.XRootWindow)(dpy, screen);
            let (w, h) = super::fit(w, h, (x.XDisplayWidth)(dpy, screen), (x.XDisplayHeight)(dpy, screen));
            let mut cfg = null_mut();
            let (visual, depth) = if let Some(glx) = &glx {
                // RGBA8, 24 bit depth, double buffered, true colour
                let want = [0x8012, 1, 0x8010, 1, 0x8011, 1, 0x22, 0x8002, 8, 8, 9, 8, 10, 8, 12, 24, 5, 1, 0];
                let mut n = 0;
                let cfgs = (glx.glXChooseFBConfig)(dpy, screen, want.as_ptr(), &mut n);
                if cfgs.is_null() || n < 1 {
                    return Err("no suitable OpenGL framebuffer".into());
                }
                cfg = *cfgs;
                let v = &*(glx.glXGetVisualFromFBConfig)(dpy, cfg);
                (v.visual, v.depth)
            } else {
                ((x.XDefaultVisual)(dpy, screen), (x.XDefaultDepth)(dpy, screen))
            };
            let mut a: Attrs = std::mem::zeroed();
            a.colormap = (x.XCreateColormap)(dpy, root, visual, 0);
            a.event_mask = MASK;
            let win = (x.XCreateWindow)(dpy, root, 0, 0, w, h, 0, depth, 1, visual, (1 << 13) | (1 << 11) | (1 << 3), &mut a);
            let name = CString::new(title).unwrap();
            (x.XStoreName)(dpy, win, name.as_ptr());
            let atom = |s: &str| (x.XInternAtom)(dpy, CString::new(s).unwrap().as_ptr(), 0);
            let mut close = atom("WM_DELETE_WINDOW");
            (x.XSetWMProtocols)(dpy, win, &mut close, 1);
            // who the window belongs to and what it looks like, for the taskbar, the frame and the list of what is running
            let tell = |what: &str, kind: Atom, bits: c_int, d: *const c_void, n: usize| (x.XChangeProperty)(dpy, win, atom(what), kind, bits, 0, d, n as c_int);
            let class = format!("{CLASS}\0{CLASS}\0");
            tell("WM_CLASS", 31, 8, class.as_ptr().cast(), class.len());
            tell("_NET_WM_NAME", atom("UTF8_STRING"), 8, title.as_ptr().cast(), title.len());
            let mut host = [0u8; 256];
            if gethostname(host.as_mut_ptr().cast(), 255) == 0 {
                tell("WM_CLIENT_MACHINE", 31, 8, host.as_ptr().cast(), host.iter().position(|b| *b == 0).unwrap_or(0));
                let pid = std::process::id() as c_ulong;
                tell("_NET_WM_PID", 6, 32, (&raw const pid).cast(), 1);
            }
            let icons = pictures(icon).concat();
            tell("_NET_WM_ICON", 6, 32, icons.as_ptr().cast(), icons.len());
            (x.XMapWindow)(dpy, win);
            if let Some(glx) = &glx {
                let make = (glx.glXGetProcAddressARB)(c"glXCreateContextAttribsARB".as_ptr());
                if make.is_null() {
                    return Err("OpenGL 3.3 is not available".into());
                }
                type Make = unsafe extern "C" fn(Dpy, *mut c_void, *mut c_void, c_int, *const c_int) -> *mut c_void;
                let make: Make = std::mem::transmute(make);
                let ctx = make(dpy, cfg, null_mut(), 1, [0x2091, 3, 0x2092, 3, 0x9126, 1, 0].as_ptr());
                if ctx.is_null() || (glx.glXMakeCurrent)(dpy, win, ctx) == 0 {
                    return Err("could not create an OpenGL 3.3 context".into());
                }
            }
            let bits = [0 as c_char; 8];
            let pix = (x.XCreateBitmapFromData)(dpy, win, bits.as_ptr(), 8, 8);
            let mut black = [0; 4];
            let mut black2 = [0; 4];
            let blank = (x.XCreatePixmapCursor)(dpy, pix, pix, &mut black, &mut black2, 0, 0);
            let raw = Self::raw_input(&x, dpy, root).unwrap_or(-1);
            Ok(Window { x, glx, dpy, win, root, close, blank, size: (w, h), grabbed: false, raw, how: Show::Framed, framed: Frame { size: (w, h), at: None, max: false } })
        }
    }
    /// Asks for unaccelerated mouse movement through XInput 2.
    fn raw_input(x: &X11, dpy: Dpy, root: Xid) -> Option<c_int> {
        let (mut op, mut a, mut b) = (0, 0, 0);
        unsafe {
            if (x.XQueryExtension)(dpy, c"XInputExtension".as_ptr(), &mut op, &mut a, &mut b) == 0 {
                return None;
            }
            let xi = Lib::open(&["libXi.so.6", "libXi.so"])?;
            let (ver, sel) = (xi.sym("XIQueryVersion"), xi.sym("XISelectEvents"));
            if ver.is_null() || sel.is_null() {
                return None;
            }
            let ver: unsafe extern "C" fn(Dpy, *mut c_int, *mut c_int) -> c_int = std::mem::transmute(ver);
            let (mut major, mut minor) = (2, 0);
            if ver(dpy, &mut major, &mut minor) != 0 {
                return None;
            }
            #[repr(C)]
            struct Mask {
                device: c_int,
                len: c_int,
                mask: *mut u8,
            }
            let mut bits = [0u8, 0, 2, 0]; // bit 17: raw motion
            let mut m = Mask { device: 1, len: 4, mask: bits.as_mut_ptr() };
            let sel: unsafe extern "C" fn(Dpy, Xid, *mut Mask, c_int) -> c_int = std::mem::transmute(sel);
            sel(dpy, root, &mut m, 1);
            Some(op)
        }
    }
    pub fn proc_address(&self, name: &str) -> *const c_void {
        self.glx.as_ref().map_or(std::ptr::null(), |g| unsafe { (g.glXGetProcAddressARB)(CString::new(name).unwrap().as_ptr()) })
    }
    /// What Vulkan has to know to draw in it.
    pub fn handles(&self) -> (*mut c_void, Xid) {
        (self.dpy, self.win)
    }
    /// Closes it, so that another can be opened in its place.
    pub fn close(self) {
        unsafe {
            (self.x.XDestroyWindow)(self.dpy, self.win);
            (self.x.XCloseDisplay)(self.dpy);
        }
    }
    pub fn size(&self) -> (u32, u32) {
        self.size
    }
    pub fn set_vsync(&self, enabled: bool) -> bool {
        let Some(glx) = &self.glx else { return crate::gl::vulkan::set_vsync(enabled) };
        unsafe {
            // GLX can return non-null stubs for unsupported extensions.
            let screen = (self.x.XDefaultScreen)(self.dpy);
            let ptr = (glx.glXQueryExtensionsString)(self.dpy, screen);
            if ptr.is_null() { return false; }
            let extensions = CStr::from_ptr(ptr).to_bytes();
            let has = |name: &[u8]| extensions.split(|&b| b == b' ').any(|e| e == name);
            if has(b"GLX_EXT_swap_control") {
                let ptr = self.proc_address("glXSwapIntervalEXT");
                if !ptr.is_null() {
                    let set: unsafe extern "C" fn(Dpy, Xid, c_int) = std::mem::transmute(ptr);
                    set(self.dpy, self.win, enabled as c_int);
                    return true;
                }
            }
            if has(b"GLX_MESA_swap_control") {
                let ptr = self.proc_address("glXSwapIntervalMESA");
                if !ptr.is_null() {
                    let set: unsafe extern "C" fn(c_uint) -> c_int = std::mem::transmute(ptr);
                    return set(enabled as c_uint) == 0;
                }
            }
            false
        }
    }
    pub fn swap(&mut self) {
        match &self.glx {
            Some(g) => unsafe { (g.glXSwapBuffers)(self.dpy, self.win) },
            None => crate::gl::vulkan::present(self.size),
        }
    }
    pub fn grab(&mut self, on: bool) {
        if on == self.grabbed {
            return;
        }
        self.grabbed = on;
        unsafe {
            if on {
                (self.x.XDefineCursor)(self.dpy, self.win, self.blank);
                (self.x.XGrabPointer)(self.dpy, self.win, 1, 4 | 8 | 64, 1, 1, self.win, self.blank, 0);
                self.centre();
            } else {
                (self.x.XUngrabPointer)(self.dpy, 0);
                (self.x.XUndefineCursor)(self.dpy, self.win);
            }
            (self.x.XFlush)(self.dpy);
        }
    }
    fn centre(&self) {
        let (w, h) = self.size;
        unsafe { (self.x.XWarpPointer)(self.dpy, 0, self.win, 0, 0, 0, 0, w as c_int / 2, h as c_int / 2) };
    }
    fn atom(&self, s: &CStr) -> Atom {
        unsafe { (self.x.XInternAtom)(self.dpy, s.as_ptr(), 0) }
    }
    /// Asks whoever looks after the windows for something, or that it be taken back.
    fn wish(&self, on: bool, what: [&CStr; 2]) {
        let mut e = XEvent([0; 24]);
        e.0[0] = 33;
        e.0[4] = self.win as c_long;
        e.0[5] = self.atom(c"_NET_WM_STATE") as c_long;
        e.0[6] = 32;
        e.0[7] = on as c_long;
        for (i, w) in what.iter().enumerate().filter(|w| !w.1.is_empty()) {
            e.0[8 + i] = self.atom(w) as c_long;
        }
        unsafe {
            (self.x.XSendEvent)(self.dpy, self.root, 0, (1 << 19) | (1 << 20), &mut e);
            (self.x.XFlush)(self.dpy);
        }
    }
    fn is(&self, what: &CStr) -> bool {
        let (mut kind, mut bits, mut n, mut left, mut d) = (0, 0, 0, 0, null_mut());
        unsafe {
            let bad = (self.x.XGetWindowProperty)(self.dpy, self.win, self.atom(c"_NET_WM_STATE"), 0, 32, 0, 4, &mut kind, &mut bits, &mut n, &mut left, &mut d) != 0;
            if bad || d.is_null() {
                return false;
            }
            let found = bits == 32 && std::slice::from_raw_parts(d as *const Atom, n as usize).contains(&self.atom(what));
            (self.x.XFree)(d);
            found
        }
    }
    pub fn show(&mut self, how: Show) {
        if how == self.how {
            return;
        }
        self.framed = self.frame();
        self.how = how;
        // whoever has the screen to themselves need not be laid together with everything else before it is shown
        let direct = [0 as c_ulong, 2, 1][how as usize];
        unsafe { (self.x.XChangeProperty)(self.dpy, self.win, self.atom(c"_NET_WM_BYPASS_COMPOSITOR"), 6, 32, 0, (&raw const direct).cast(), 1) };
        self.wish(how != Show::Framed, [c"_NET_WM_STATE_FULLSCREEN", c""]);
    }
    /// How it lies on the desktop, or did before it covered the screen.
    pub fn frame(&self) -> Frame {
        if self.how != Show::Framed || self.is(c"_NET_WM_STATE_FULLSCREEN") {
            return self.framed;
        }
        let max = self.is(c"_NET_WM_STATE_MAXIMIZED_VERT") && self.is(c"_NET_WM_STATE_MAXIMIZED_HORZ");
        Frame { size: if max { self.framed.size } else { self.size }, at: None, max }
    }
    /// Lays it the way it was. It was opened in the right size, and where it stands is not for a program to say.
    pub fn restore(&mut self, f: &Frame) {
        self.framed = Frame { size: self.size, at: None, max: f.max };
        if f.max {
            self.wish(true, [c"_NET_WM_STATE_MAXIMIZED_VERT", c"_NET_WM_STATE_MAXIMIZED_HORZ"]);
        }
    }
    pub fn poll(&mut self, out: &mut Vec<Event>) {
        let (cx, cy) = (self.size.0 as c_int / 2, self.size.1 as c_int / 2);
        let mut strayed = false;
        unsafe {
            while (self.x.XPending)(self.dpy) > 0 {
                let mut e = XEvent([0; 24]);
                (self.x.XNextEvent)(self.dpy, &mut e);
                match e.kind() {
                    k @ (2 | 3) => {
                        let code = (e.int(84) - 8) as u16;
                        if k == 3 && (self.x.XPending)(self.dpy) > 0 {
                            // a key held down sends release and press as a pair: skip both
                            let mut n = XEvent([0; 24]);
                            (self.x.XPeekEvent)(self.dpy, &mut n);
                            if n.kind() == 2 && n.int(84) == e.int(84) && n.0[7] == e.0[7] {
                                (self.x.XNextEvent)(self.dpy, &mut n);
                                self.typed(&mut n, out);
                                continue;
                            }
                        }
                        out.push(Event::Key(code, k == 2));
                        if k == 2 {
                            self.typed(&mut e, out);
                        }
                    }
                    k @ (4 | 5) => match e.int(84) {
                        1 => out.push(Event::Button(0, k == 4)),
                        2 => out.push(Event::Button(2, k == 4)),
                        3 => out.push(Event::Button(1, k == 4)),
                        4 if k == 4 => out.push(Event::Wheel(1.0)),
                        5 if k == 4 => out.push(Event::Wheel(-1.0)),
                        _ => {}
                    },
                    6 => {
                        let (px, py) = (e.int(64), e.int(68));
                        if self.grabbed {
                            if self.raw < 0 && (px != cx || py != cy) {
                                out.push(Event::Look((px - cx) as f32, (py - cy) as f32));
                            }
                            strayed |= (px - cx).abs() > self.size.0 as c_int / 5 || (py - cy).abs() > self.size.1 as c_int / 5 || self.raw < 0 && (px != cx || py != cy);
                        } else {
                            out.push(Event::Pointer(px as f32, py as f32));
                        }
                    }
                    9 => out.push(Event::Focus(true)),
                    10 => out.push(Event::Focus(false)),
                    22 => {
                        let s = (e.int(56) as u32, e.int(60) as u32);
                        if s != self.size {
                            self.size = s;
                            out.push(Event::Resize(s.0, s.1));
                        }
                    }
                    33 if e.0[7] as Atom == self.close => out.push(Event::Close),
                    35 if e.int(32) == self.raw && (self.x.XGetEventData)(self.dpy, &mut e) != 0 => {
                        if e.int(36) == 17 && self.grabbed {
                            // XIRawEvent: valuators with a bit mask, raw values without acceleration
                            let d = e.0[6] as *const u8;
                            let len = *d.add(64).cast::<c_int>();
                            let mask = *d.add(72).cast::<*const u8>();
                            let mut raw = *d.add(88).cast::<*const f64>();
                            let mut m = [0f32; 2];
                            for (i, v) in m.iter_mut().enumerate() {
                                if len > 0 && *mask & (1 << i) != 0 {
                                    *v = *raw as f32;
                                    raw = raw.add(1);
                                }
                            }
                            out.push(Event::Look(m[0], m[1]));
                        }
                        (self.x.XFreeEventData)(self.dpy, &mut e);
                    }
                    _ => {}
                }
            }
        }
        if strayed {
            self.centre();
        }
    }
    fn typed(&self, e: &mut XEvent, out: &mut Vec<Event>) {
        let mut buf = [0u8; 8];
        let mut sym = 0;
        let n = unsafe { (self.x.XLookupString)(e, buf.as_mut_ptr().cast(), 8, &mut sym, null_mut()) };
        // XLookupString answers in Latin-1, which covers the western layouts
        out.extend(buf[..n.max(0) as usize].iter().map(|&b| b as char).filter(|c| !c.is_control()).map(Event::Char));
    }
}

/// Runs the mixer for ever and hands the sound to ALSA (PipeWire and PulseAudio answer to it too).
pub fn audio_thread(rate: u32, mut fill: impl FnMut(&mut [i16]) + Send + 'static) {
    std::thread::spawn(move || unsafe {
        let Some(l) = Lib::open(&["libasound.so.2", "libasound.so"]) else { return };
        table!(Alsa {
            snd_pcm_open: fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int,
            snd_pcm_set_params: fn(*mut c_void, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int,
            snd_pcm_writei: fn(*mut c_void, *const c_void, c_ulong) -> c_long,
            snd_pcm_recover: fn(*mut c_void, c_int, c_int) -> c_int,
        });
        let Ok(a) = Alsa::load(&l) else { return };
        let mut pcm = null_mut();
        if (a.snd_pcm_open)(&mut pcm, c"default".as_ptr(), 0, 0) < 0 || (a.snd_pcm_set_params)(pcm, 2, 3, 2, rate, 1, 60_000) < 0 {
            return;
        }
        let mut buf = [0i16; 1024];
        loop {
            fill(&mut buf);
            let n = (a.snd_pcm_writei)(pcm, buf.as_ptr().cast(), 512);
            if n < 0 && (a.snd_pcm_recover)(pcm, n as c_int, 1) < 0 {
                return;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_icon_is_read_from_the_top() {
        // two points wide, and the lowest row comes first in the file
        let mut d = vec![0, 0, 1, 0, 1, 0, 2, 2, 0, 0, 1, 0, 32, 0, 60, 0, 0, 0, 22, 0, 0, 0, 40, 0, 0, 0];
        d.resize(22 + 40, 0);
        for c in [0xff00_0003u32, 4, 0xff00_0001, 2] {
            d.extend(c.to_le_bytes());
        }
        assert_eq!(pictures(&d), [[2, 2, 0xff00_0001, 2, 0xff00_0003, 4]]);
        assert!(pictures(&d[..22]).is_empty() && pictures(&[]).is_empty() && largest(&d).is_none());
    }
    #[test]
    fn a_path_is_written_so_that_the_desktop_understands_it() {
        let t = entry("Eldoria", "x", "/home/a b/50%$/eldoria", "/i.png");
        assert!(t.contains("Exec=\"/home/a b/50%%\\\\$/eldoria\"\n") && t.contains("StartupWMClass=eldoria\n"), "{t}");
    }
}
