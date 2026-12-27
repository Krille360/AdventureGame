//! Win32, WGL and waveOut.

use super::{Event, Frame, Show};
use std::cell::{Cell, RefCell};
use std::ffi::{c_char, c_int, c_long, c_uint, c_void, CString};
use std::ptr::{null, null_mut};

type Handle = *mut c_void;
type Proc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

#[repr(C)]
struct Class {
    size: u32,
    style: u32,
    proc_: Proc,
    extra: c_int,
    extra_win: c_int,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    brush: Handle,
    menu: *const u16,
    name: *const u16,
    small: Handle,
}
#[repr(C)]
struct Msg {
    hwnd: Handle,
    msg: u32,
    w: usize,
    l: isize,
    time: u32,
    pt: [c_long; 2],
    private: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    l: c_long,
    t: c_long,
    r: c_long,
    b: c_long,
}
/// PIXELFORMATDESCRIPTOR, field by field.
#[repr(C)]
struct Format {
    size: u16,
    version: u16,
    flags: u32,
    kind: u8,
    colour: u8,
    parts: [u8; 13],
    depth: u8,
    stencil: u8,
    aux: u8,
    layer: u8,
    reserved: u8,
    masks: [u32; 3],
}
#[repr(C)]
struct RawDevice {
    page: u16,
    usage: u16,
    flags: u32,
    target: Handle,
}
#[repr(C)]
struct Monitor {
    size: u32,
    all: Rect,
    work: Rect,
    flags: u32,
}

/// WINDOWPLACEMENT
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Placement {
    size: u32,
    flags: u32,
    show: u32,
    small: [c_long; 2],
    large: [c_long; 2],
    normal: Rect,
}

#[link(name = "user32")]
extern "system" {
    fn GetWindowPlacement(w: Handle, p: *mut Placement) -> c_int;
    fn SetWindowPlacement(w: Handle, p: *const Placement) -> c_int;
    fn ShowWindow(w: Handle, how: c_int) -> c_int;
    fn MonitorFromRect(r: *const Rect, flags: u32) -> Handle;
    fn RegisterClassExW(c: *const Class) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, name: *const u16, style: u32, x: c_int, y: c_int, w: c_int, h: c_int, parent: Handle, menu: Handle, inst: Handle, param: Handle) -> Handle;
    fn DestroyWindow(w: Handle) -> c_int;
    fn DefWindowProcW(w: Handle, m: u32, a: usize, b: isize) -> isize;
    fn PeekMessageW(m: *mut Msg, w: Handle, lo: u32, hi: u32, remove: u32) -> c_int;
    fn TranslateMessage(m: *const Msg) -> c_int;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn GetDC(w: Handle) -> Handle;
    fn GetClientRect(w: Handle, r: *mut Rect) -> c_int;
    fn GetSystemMetrics(i: c_int) -> c_int;
    fn AdjustWindowRect(r: *mut Rect, style: u32, menu: c_int) -> c_int;
    fn ShowCursor(on: c_int) -> c_int;
    fn ClipCursor(r: *const Rect) -> c_int;
    fn ClientToScreen(w: Handle, p: *mut [c_long; 2]) -> c_int;
    fn SetCursorPos(x: c_int, y: c_int) -> c_int;
    fn SetCapture(w: Handle) -> Handle;
    fn ReleaseCapture() -> c_int;
    fn LoadCursorW(i: Handle, name: *const u16) -> Handle;
    fn LoadImageW(i: Handle, name: *const u16, kind: u32, w: c_int, h: c_int, flags: u32) -> Handle;
    fn RegisterRawInputDevices(d: *const RawDevice, n: u32, size: u32) -> c_int;
    fn GetRawInputData(h: Handle, cmd: u32, data: *mut c_void, size: *mut u32, header: u32) -> u32;
    fn SetProcessDPIAware() -> c_int;
    fn SetWindowLongPtrW(w: Handle, i: c_int, v: isize) -> isize;
    fn SetWindowPos(w: Handle, after: Handle, x: c_int, y: c_int, cx: c_int, cy: c_int, flags: u32) -> c_int;
    fn MonitorFromWindow(w: Handle, flags: u32) -> Handle;
    fn GetMonitorInfoW(m: Handle, i: *mut Monitor) -> c_int;
}
#[link(name = "gdi32")]
extern "system" {
    fn ChoosePixelFormat(dc: Handle, f: *const Format) -> c_int;
    fn SetPixelFormat(dc: Handle, n: c_int, f: *const Format) -> c_int;
    fn SwapBuffers(dc: Handle) -> c_int;
}
#[link(name = "opengl32")]
extern "system" {
    fn wglCreateContext(dc: Handle) -> Handle;
    fn wglMakeCurrent(dc: Handle, rc: Handle) -> c_int;
    fn wglDeleteContext(rc: Handle) -> c_int;
    fn wglGetProcAddress(name: *const c_char) -> *const c_void;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
    fn GetCurrentThread() -> Handle;
    fn LoadLibraryW(name: *const u16) -> Handle;
    fn SetThreadPriority(t: Handle, how: c_int) -> c_int;
    fn GetProcAddress(m: Handle, name: *const c_char) -> *const c_void;
}

const WINDOWED: u32 = 0x10CF0000; // an ordinary window, visible
const BORDERLESS: u32 = 0x90000000;

thread_local!(static QUEUE: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) });
// Whether it has the screen to itself just now.
thread_local!(static ALONE: Cell<bool> = const { Cell::new(false) });
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
/// Turns Windows' extended scan codes into the numbers in `key`.
fn scan(l: isize) -> u16 {
    let (code, ext) = ((l >> 16) as u16 & 0xff, l & (1 << 24) != 0);
    match (ext, code) {
        (true, 0x48) => 103,
        (true, 0x4b) => 105,
        (true, 0x4d) => 106,
        (true, 0x50) => 108,
        _ => code,
    }
}
unsafe extern "system" fn on_message(w: Handle, m: u32, a: usize, b: isize) -> isize {
    let push = |e| QUEUE.with(|q| q.borrow_mut().push(e));
    let button = |n, down| {
        if down {
            SetCapture(w);
        } else {
            ReleaseCapture();
        }
        push(Event::Button(n, down))
    };
    match m {
        0x0010 => push(Event::Close),
        0x0005 => push(Event::Resize(b as u32 & 0xffff, (b >> 16) as u32 & 0xffff)),
        0x0007 => push(Event::Focus(true)),
        0x0008 => {
            push(Event::Focus(false));
            // otherwise it would lie on top of whatever one went to
            if ALONE.get() {
                ShowWindow(w, 6);
            }
        }
        0x0100 | 0x0104 => {
            if b & (1 << 30) == 0 {
                push(Event::Key(scan(b), true));
            }
            if m == 0x0104 && a == 0x73 {
                push(Event::Close); // Alt+F4
            }
        }
        0x0101 | 0x0105 => push(Event::Key(scan(b), false)),
        0x0102 => {
            if let Some(c) = char::from_u32(a as u32).filter(|c| !c.is_control()) {
                push(Event::Char(c));
            }
        }
        0x0200 => push(Event::Pointer((b & 0xffff) as i16 as f32, (b >> 16 & 0xffff) as i16 as f32)),
        0x0201 => button(0, true),
        0x0202 => button(0, false),
        0x0204 => button(1, true),
        0x0205 => button(1, false),
        0x0207 => button(2, true),
        0x0208 => button(2, false),
        0x020A => push(Event::Wheel((a >> 16) as i16 as f32 / 120.0)),
        0x00FF => {
            // raw mouse: header of 24 bytes, then flags, buttons and the movement
            let mut buf = [0u32; 16];
            let mut size = 64;
            GetRawInputData(b as Handle, 0x10000003, buf.as_mut_ptr().cast(), &mut size, 24);
            if buf[0] == 0 && buf[6] & 1 == 0 {
                push(Event::Look(buf[9] as i32 as f32, buf[10] as i32 as f32));
            }
            return DefWindowProcW(w, m, a, b);
        }
        _ => return DefWindowProcW(w, m, a, b),
    }
    0
}

/// The program's picture, which was put into its file when it was built: see `dress.rs`. Windows wants it in two sizes,
/// one for the taskbar and one for the corner of the window.
fn icon(size: c_int) -> Handle {
    unsafe { LoadImageW(GetModuleHandleW(null()), 1 as *const u16, 1, size, size, 0) }
}
pub fn has_icon() -> bool {
    [16, 32, 256].iter().all(|n| !icon(*n).is_null())
}
/// Windows knows already what a program is called and looks like.
pub fn introduce(_name: &str, _about: &str, _icon: &[u8]) {}

/// Where Vulkan begins, if there is any: the one function that all the others are asked of.
pub fn vulkan() -> Option<*const c_void> {
    unsafe {
        let l = LoadLibraryW(wide("vulkan-1.dll").as_ptr());
        let p = if l.is_null() { null() } else { GetProcAddress(l, c"vkGetInstanceProcAddr".as_ptr()) };
        (!p.is_null()).then_some(p)
    }
}
/// This thread comes after the others when there is not room for everybody.
pub fn give_way() {
    unsafe { SetThreadPriority(GetCurrentThread(), -1) };
}
/// The room the frame takes around what is inside: left, above, right and below.
fn rim() -> Rect {
    let mut r = Rect::default();
    unsafe { AdjustWindowRect(&mut r, WINDOWED, 0) };
    r
}
fn placed(win: Handle) -> Placement {
    let mut p = Placement { size: std::mem::size_of::<Placement>() as u32, ..Default::default() };
    unsafe { GetWindowPlacement(win, &mut p) };
    p
}
/// Without a frame, over the whole screen it is on.
fn cover(win: Handle, alone: bool) {
    unsafe {
        let mut m: Monitor = std::mem::zeroed();
        m.size = std::mem::size_of::<Monitor>() as u32;
        GetMonitorInfoW(MonitorFromWindow(win, 2), &mut m);
        let r = m.all;
        SetWindowLongPtrW(win, -16, BORDERLESS as isize);
        // above everything else, or among the others
        SetWindowPos(win, if alone { -1isize } else { -2 } as Handle, r.l, r.t, r.r - r.l, r.b - r.t, 0x20 | 0x40);
    }
}
/// With a frame again, as large as it was and where it was.
fn uncover(win: Handle, p: &Placement) {
    unsafe {
        SetWindowLongPtrW(win, -16, WINDOWED as isize);
        SetWindowPlacement(win, p);
        SetWindowPos(win, -2isize as Handle, 0, 0, 0, 0, 0x20 | 0x01 | 0x02);
    }
}
fn told(p: &Placement) -> Frame {
    let (n, f) = (p.normal, rim());
    let size = ((n.r - n.l - (f.r - f.l)).max(64) as u32, (n.b - n.t - (f.b - f.t)).max(64) as u32);
    // whoever made it small meant to have it back the way it was
    Frame { size, at: Some((n.l, n.t)), max: p.show == 3 || p.show == 2 && p.flags & 2 != 0 }
}
fn put_back(win: Handle, f: &Frame) {
    let mut p = placed(win);
    let (w, h) = (p.normal.r - p.normal.l, p.normal.b - p.normal.t);
    if let Some((x, y)) = f.at {
        let r = Rect { l: x, t: y, r: x + w, b: y + h };
        // the screen it was on may be gone
        if !unsafe { MonitorFromRect(&r, 0) }.is_null() {
            p.normal = r;
        }
    }
    (p.flags, p.show) = (0, if f.max { 3 } else { 1 });
    unsafe { SetWindowPlacement(win, &p) };
}

pub struct Window {
    win: Handle,
    dc: Handle,
    /// Only for OpenGL. Vulkan finds its own way to the window.
    gl: Option<Handle>,
    size: (u32, u32),
    grabbed: bool,
    how: Show,
    /// How it lay on the desktop before it covered the screen.
    before: Placement,
}
impl Window {
    /// The icon is not needed here: it lies in the program. A window for Vulkan is not one that OpenGL can draw in.
    pub fn open(title: &str, _icon: &[u8], w: u32, h: u32, vulkan: bool) -> Result<Window, String> {
        unsafe {
            SetProcessDPIAware();
            let (w, h) = super::fit(w, h, GetSystemMetrics(0), GetSystemMetrics(1));
            let inst = GetModuleHandleW(null());
            let (class, name) = (wide("eldoria"), wide(title));
            let c = Class {
                size: std::mem::size_of::<Class>() as u32,
                style: 0x20 | 3,
                proc_: on_message,
                extra: 0,
                extra_win: 0,
                instance: inst,
                icon: icon(GetSystemMetrics(11)),
                cursor: LoadCursorW(null_mut(), 32512 as *const u16),
                brush: null_mut(),
                menu: null(),
                name: class.as_ptr(),
                small: icon(GetSystemMetrics(49)),
            };
            RegisterClassExW(&c);
            let mut r = Rect { l: 0, t: 0, r: w as c_long, b: h as c_long };
            AdjustWindowRect(&mut r, WINDOWED, 0);
            let make = |style, w, h| CreateWindowExW(0, class.as_ptr(), name.as_ptr(), style, c_int::MIN, c_int::MIN, w, h, null_mut(), null_mut(), inst, null_mut());
            let open = || {
                let win = make(WINDOWED, r.r - r.l, r.b - r.t);
                if win.is_null() { Err("could not open a window".to_string()) } else { Ok((win, GetDC(win))) }
            };
            let (win, dc, gl) = if vulkan {
                let (win, dc) = open()?;
                (win, dc, None)
            } else {
                let format = Format { size: 40, version: 1, flags: 0x25, kind: 0, colour: 32, parts: [0; 13], depth: 24, stencil: 8, aux: 0, layer: 0, reserved: 0, masks: [0; 3] };
                // a hidden window with an old context, only to find the function that makes a new one
                let tmp = make(0, 64, 64);
                let tdc = GetDC(tmp);
                SetPixelFormat(tdc, ChoosePixelFormat(tdc, &format), &format);
                let old = wglCreateContext(tdc);
                wglMakeCurrent(tdc, old);
                let create = wglGetProcAddress(c"wglCreateContextAttribsARB".as_ptr());
                wglMakeCurrent(null_mut(), null_mut());
                wglDeleteContext(old);
                DestroyWindow(tmp);
                if create.is_null() {
                    return Err("OpenGL 3.3 is not available. Update the graphics driver.".into());
                }
                let (win, dc) = open()?;
                if SetPixelFormat(dc, ChoosePixelFormat(dc, &format), &format) == 0 {
                    return Err("could not open a window".into());
                }
                let create: unsafe extern "system" fn(Handle, Handle, *const c_int) -> Handle = std::mem::transmute(create);
                let rc = create(dc, null_mut(), [0x2091, 3, 0x2092, 3, 0x9126, 1, 0].as_ptr());
                if rc.is_null() || wglMakeCurrent(dc, rc) == 0 {
                    return Err("could not create an OpenGL 3.3 context. Update the graphics driver.".into());
                }
                (win, dc, Some(GetModuleHandleW(wide("opengl32.dll").as_ptr())))
            };
            RegisterRawInputDevices(&RawDevice { page: 1, usage: 2, flags: 0, target: win }, 1, std::mem::size_of::<RawDevice>() as u32);
            let mut c = Rect::default();
            GetClientRect(win, &mut c);
            Ok(Window { win, dc, gl, size: (c.r.max(1) as u32, c.b.max(1) as u32), grabbed: false, how: Show::Framed, before: placed(win) })
        }
    }
    /// What Vulkan has to know to draw in it.
    pub fn handles(&self) -> (Handle, Handle) {
        (unsafe { GetModuleHandleW(null()) }, self.win)
    }
    /// Closes it, so that another can be opened in its place.
    pub fn close(self) {
        ALONE.set(false);
        unsafe { DestroyWindow(self.win) };
        QUEUE.with(|q| q.borrow_mut().clear());
    }
    pub fn proc_address(&self, name: &str) -> *const c_void {
        let Some(gl) = self.gl else { return null() };
        let n = CString::new(name).unwrap();
        unsafe {
            // functions from OpenGL 1.1 live in the library itself
            match wglGetProcAddress(n.as_ptr()) {
                p if p as usize <= 3 || p as isize == -1 => GetProcAddress(gl, n.as_ptr()),
                p => p,
            }
        }
    }
    pub fn size(&self) -> (u32, u32) {
        self.size
    }
    pub fn set_vsync(&self, enabled: bool) -> bool {
        if self.gl.is_none() {
            return crate::gl::vulkan::set_vsync(enabled);
        }
        let ptr = self.proc_address("wglSwapIntervalEXT");
        if ptr.is_null() { return false; }
        unsafe {
            let set: unsafe extern "system" fn(c_int) -> c_int = std::mem::transmute(ptr);
            set(enabled as c_int) != 0
        }
    }
    pub fn swap(&mut self) {
        if self.gl.is_some() {
            unsafe { SwapBuffers(self.dc) };
        } else {
            crate::gl::vulkan::present(self.size);
        }
    }
    pub fn grab(&mut self, on: bool) {
        if on != self.grabbed {
            self.grabbed = on;
            unsafe { ShowCursor(!on as c_int) };
            self.hold();
        }
    }
    /// Keeps the hidden pointer inside the window while the mouse turns the camera.
    fn hold(&self) {
        unsafe {
            if !self.grabbed {
                ClipCursor(null());
                return;
            }
            let mut c = [self.size.0 as c_long / 2, self.size.1 as c_long / 2];
            ClientToScreen(self.win, &mut c);
            SetCursorPos(c[0], c[1]);
            ClipCursor(&Rect { l: c[0] - 2, t: c[1] - 2, r: c[0] + 2, b: c[1] + 2 });
        }
    }
    pub fn show(&mut self, how: Show) {
        if how == self.how {
            return;
        }
        if self.how == Show::Framed {
            self.before = placed(self.win);
        }
        self.how = how;
        ALONE.set(false);
        if how == Show::Framed { uncover(self.win, &self.before) } else { cover(self.win, how == Show::Full) }
        ALONE.set(how == Show::Full);
        self.hold();
    }
    /// How it lies on the desktop, or did before it covered the screen.
    pub fn frame(&self) -> Frame {
        told(&if self.how == Show::Framed { placed(self.win) } else { self.before })
    }
    /// Lays it the way it was. It was opened in the right size.
    pub fn restore(&mut self, f: &Frame) {
        put_back(self.win, f);
    }
    pub fn poll(&mut self, out: &mut Vec<Event>) {
        unsafe {
            let mut m: Msg = std::mem::zeroed();
            while PeekMessageW(&mut m, null_mut(), 0, 0, 1) != 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        let grabbed = self.grabbed;
        QUEUE.with(|q| out.extend(q.borrow_mut().drain(..).filter(|e| !matches!(e, Event::Look(..)) || grabbed)));
        for e in out.iter() {
            if let Event::Resize(w, h) = *e {
                if w > 0 && h > 0 {
                    self.size = (w, h);
                }
            }
        }
        out.retain(|e| !matches!(e, Event::Resize(0, _) | Event::Resize(_, 0)));
    }
}

#[repr(C)]
struct Wave {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes: u32,
    align: u16,
    bits: u16,
    extra: u16,
}
#[repr(C)]
struct Header {
    data: *mut c_void,
    len: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: *mut Header,
    reserved: usize,
}
#[link(name = "winmm")]
extern "system" {
    fn waveOutOpen(h: *mut Handle, dev: c_uint, f: *const Wave, cb: usize, inst: usize, flags: u32) -> u32;
    fn waveOutPrepareHeader(h: Handle, w: *mut Header, size: u32) -> u32;
    fn waveOutWrite(h: Handle, w: *mut Header, size: u32) -> u32;
}
/// Runs the mixer for ever and hands the sound to Windows, six short buffers at a time.
pub fn audio_thread(rate: u32, mut fill: impl FnMut(&mut [i16]) + Send + 'static) {
    std::thread::spawn(move || unsafe {
        let f = Wave { tag: 1, channels: 2, rate, bytes: rate * 4, align: 4, bits: 16, extra: 0 };
        let mut dev = null_mut();
        if waveOutOpen(&mut dev, u32::MAX, &f, 0, 0, 0) != 0 {
            return;
        }
        let size = std::mem::size_of::<Header>() as u32;
        let mut data = vec![[0i16; 1024]; 6];
        let mut heads: Vec<Header> = data.iter_mut().map(|d| Header { data: d.as_mut_ptr().cast(), len: 2048, recorded: 0, user: 0, flags: 0, loops: 0, next: null_mut(), reserved: 0 }).collect();
        for h in &mut heads {
            waveOutPrepareHeader(dev, h, size);
            h.flags |= 1;
        }
        loop {
            for (h, d) in heads.iter_mut().zip(&mut data) {
                while std::ptr::read_volatile(&h.flags) & 1 == 0 {
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
                fill(d);
                h.flags &= !1;
                if waveOutWrite(dev, h, size) != 0 {
                    return;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The desktop is asked about it, so nothing here is drawn and no graphics card is needed.
    #[test]
    fn a_window_comes_back_the_way_it_was() {
        unsafe {
            let (class, name) = (wide("STATIC"), wide("Eldoria, tried out"));
            let f = rim();
            let win = CreateWindowExW(0, class.as_ptr(), name.as_ptr(), WINDOWED, 40, 30, 500 + f.r - f.l, 300 + f.b - f.t, null_mut(), null_mut(), GetModuleHandleW(null()), null_mut());
            assert!(!win.is_null());
            let was = told(&placed(win));
            assert_eq!((was.size, was.max), ((500, 300), false));
            // over the whole screen, and back
            let inside = |w| { let mut r = Rect::default(); GetClientRect(w, &mut r); (r.r, r.b) };
            let screen = (GetSystemMetrics(0), GetSystemMetrics(1));
            for alone in [false, true] {
                let p = placed(win);
                cover(win, alone);
                assert_eq!(inside(win), screen);
                uncover(win, &p);
                assert_eq!((told(&placed(win)), inside(win)), (was, (500, 300)));
            }
            // one that filled the desktop does so again, and has not forgotten how large it is otherwise
            put_back(win, &Frame { max: true, ..was });
            let p = placed(win);
            assert_eq!(told(&p), Frame { max: true, ..was });
            cover(win, true);
            uncover(win, &p);
            assert_eq!(told(&placed(win)), Frame { max: true, ..was });
            // a place on a screen that is not there any more is let be
            put_back(win, &Frame { at: Some((90_000, 90_000)), max: false, ..was });
            assert!(told(&placed(win)).at.unwrap().0 < 90_000);
            DestroyWindow(win);
        }
    }
}
