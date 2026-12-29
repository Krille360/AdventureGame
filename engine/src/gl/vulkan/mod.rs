//! Vulkan 1.3, spoken to in the few words the rest of the engine uses.
//!
//! What is set, such as the depth test or a number a shader is told, is only written down. When something is drawn all of
//! it is made into what Vulkan wants: a pipeline, which is made once for each combination and kept, a set with the
//! pictures, and a place in memory with the numbers. A picture is recorded in full and handed over when it is done, and
//! two may be on their way at the same time. What the card still needs is therefore not thrown away at once, but when the
//! picture it was thrown away in has been drawn.
//!
//! Pictures one draws into have the lowest row first. Only the window has the highest first, and is
//! drawn upside down for that.
//!
//! With `ELDORIA_VALIDATE` set, Khronos' own layer looks over the shoulder and says what is wrong. Everything then has a piece
//! of memory of its own, so that the layer sees each thing for itself, and what is drawn has to lie within what there is.
//!
//! When the driver gives up there is nothing to go on with. `fault` finds out what there is to know about it.

mod fault;
mod heap;
pub mod spirv;
#[allow(dead_code)]
mod sys;
use super::{Attr, Kind};
use crate::math::Mat4;
use crate::platform::Window;
pub use fault::lost;
use heap::Room;
use spirv::Shader;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr};
use std::ptr::{null, null_mut};
use sys::*;

/// Pictures a shader can look at, and the most it can be told at once.
const PICTURES: usize = 4;
const BLOCK: usize = 8192;
/// Pictures that are on their way at the same time.
const AHEAD: usize = 2;
const PIECE: u64 = 32 << 20;
/// So much may wait to be sent to the card before it is sent off. It is only ever reached while the world is made.
const HEAVY: u64 = 96 << 20;

type Res<T> = Result<T, String>;
fn ok(r: i32, what: &str) -> Res<()> {
    if r < 0 { Err(format!("Vulkan could not {what} ({r})")) } else { Ok(()) }
}
/// For what can only go wrong if the card is gone or has no memory left.
#[track_caller]
fn must(r: i32, what: &str) {
    if let Err(e) = ok(r, what) {
        if r == ERROR_DEVICE_LOST {
            panic!("{e}: the graphics driver has started over.{}", fault::story());
        }
        panic!("{e}");
    }
}
/// Asks twice, as Vulkan wants it: how many there are, and then for all of them.
fn all<T: Clone + Default>(ask: impl Fn(*mut u32, *mut T) -> i32) -> Vec<T> {
    let mut n = 0;
    ask(&mut n, null_mut());
    let mut l = vec![T::default(); n as usize];
    ask(&mut n, l.as_mut_ptr());
    l.truncate(n as usize);
    l
}

// ---------- memory ----------
struct Block {
    buffer: u64,
    memory: u64,
    map: *mut u8,
    size: u64,
    room: Room,
}
/// A place in one of the large pieces of memory. Nothing at all has no length.
#[derive(Clone, Copy, Default)]
struct Place {
    /// Whether the processor can write there itself.
    near: bool,
    block: u32,
    at: u64,
    len: u64,
}
/// Memory that is written from the beginning for every picture, and forgotten when that has been drawn.
#[derive(Default)]
struct Pad {
    blocks: Vec<(u64, u64, *mut u8, u64)>,
    block: usize,
    at: u64,
    used: u64,
}

// ---------- what the engine holds ----------
struct Image {
    image: u64,
    view: u64,
    memory: u64,
    format: u32,
    size: (u32, u32),
    mips: u32,
    layout: u32,
    sampler: u64,
}
struct Prog {
    name: String,
    modules: [u64; 2],
    halves: [Shader; 2],
    /// What each half has been told, and where that lies now if nothing has changed since.
    told: [Vec<u8>; 2],
    sent: [Option<(usize, u32)>; 2],
    /// Which unit each picture is looked for on.
    units: Vec<(String, u32)>,
}
#[derive(PartialEq)]
struct Cut {
    stride: usize,
    attrs: Vec<Attr>,
    step: usize,
    each: Vec<Attr>,
}
/// Everything a pipeline is made for. The rest is said while drawing.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    program: u32,
    cut: u32,
    colours: [u32; 2],
    depth: u32,
    blend: Option<[u32; 4]>,
    masks: [u8; 2],
}
enum Trash {
    Place(Place),
    Image([u64; 3]),
    Pipeline(u64),
    Module(u64),
}
/// One picture on its way.
struct Slot {
    pool: u64,
    lists: Vec<Handle>,
    next: usize,
    fence: u64,
    /// Rings when there is a picture of the window to draw in.
    ready: u64,
    /// When the card began and when it was done, and whether it has been asked.
    times: u64,
    timed: bool,
    /// For numbers, instances and the like, and for what is to be copied to the card.
    pad: Pad,
    freight: Pad,
    pools: Vec<u64>,
    pool_at: usize,
    sets: HashMap<([(u64, u64); PICTURES], [u64; 2]), u64>,
    trash: Vec<Trash>,
}
#[derive(Default)]
struct Chain {
    chain: u64,
    images: Vec<(u64, u64)>,
    layout: Vec<u32>,
    /// One for each, which rings when it has been drawn.
    done: Vec<u64>,
    size: (u32, u32),
    /// The one that is drawn now.
    now: Option<u32>,
    stale: bool,
}
#[derive(Clone, PartialEq)]
enum Goal {
    Window,
    Off(Vec<u32>, Option<u32>),
}
impl Goal {
    fn has(&self, t: u32) -> bool {
        matches!(self, Goal::Off(c, d) if c.contains(&t) || *d == Some(t))
    }
}
struct State {
    depth: bool,
    write: bool,
    cull: bool,
    blend: bool,
    offset: bool,
    scissor: bool,
    mix: [u32; 4],
    masks: [u8; 2],
    bias: [f32; 2],
    cut: [i32; 4],
    view: [i32; 4],
    clear: [f32; 4],
}
/// What has been said to the list that is recorded now.
#[derive(Default, PartialEq, Clone, Copy)]
struct Said {
    pipeline: u64,
    set: (u64, [u32; 2]),
    view: Option<([i32; 4], bool, [i32; 4])>,
    depth: Option<(bool, bool)>,
    cull: Option<bool>,
    bias: Option<Option<[u32; 2]>>,
}

struct Card {
    vk: Device,
    ask: Instance,
    physical: Handle,
    device: Handle,
    queue: Handle,
    family: u32,
    surface: u64,
    memory: PhysicalDeviceMemoryProperties,
    limits: PhysicalDeviceLimits,
    name: String,
    layout: u64,
    sets: u64,
    cache: u64,
    samplers: HashMap<(bool, bool, bool), u64>,
    near: Vec<Block>,
    far: Vec<Block>,
    images: Vec<Option<Image>>,
    programs: Vec<Option<Prog>>,
    cuts: Vec<Cut>,
    pipelines: HashMap<Key, u64>,
    slots: Vec<Slot>,
    slot: usize,
    /// What is copied to the card before the picture is drawn, and the drawing itself.
    before: Handle,
    list: Handle,
    /// Whether the window's picture has been waited for by something that is on its way already.
    waited: bool,
    chain: Chain,
    /// How colours lie in the window.
    format: u32,
    size: (u32, u32),
    vsync: bool,
    modes: Vec<u32>,
    goal: Goal,
    drawing: bool,
    /// What is to be wiped before something is drawn: the colours, the depth.
    wipe: [bool; 2],
    state: State,
    said: Said,
    program: u32,
    units: [u32; 8],
    /// Pictures to look at where there are none: one with colours, one with depths.
    blank: [u32; 2],
    instances: (u64, u64),
    zero: Place,
    /// How long the last picture took that it is done with, in milliseconds, and whether it says how much memory is taken.
    took: Option<f32>,
    budget: bool,
    /// Whether everything is looked at closely, and whether the card is to remember how far it has come.
    strict: bool,
    trail: bool,
    /// When the pictures of the window were made.
    linked: Option<std::time::Instant>,
}
const NOTHING: u32 = u32::MAX;
thread_local!(static CARD: RefCell<Option<Box<Card>>> = const { RefCell::new(None) });
#[track_caller]
fn with<R>(f: impl FnOnce(&mut Card) -> R) -> R {
    CARD.with(|c| f(c.borrow_mut().as_mut().expect("Vulkan has not been started")))
}
/// The same, for what is dropped. At the very end the card is gone before everything that lies on it.
fn if_there(f: impl FnOnce(&mut Card)) {
    let _ = CARD.try_with(|c| if let Ok(mut c) = c.try_borrow_mut() { if let Some(c) = c.as_mut() { f(c) } });
}

/// Starts it for a window that has been opened for it. Everything that is drawn from now on goes this way. `trail` is for
/// somebody whose driver has given up before: then the card remembers what it was at, where it can.
pub fn start(w: &Window, cache: Option<Vec<u8>>, trail: bool) -> Res<()> {
    let c = Card::new(w, cache, trail)?;
    CARD.with(|h| *h.borrow_mut() = Some(Box::new(c)));
    with(|c| {
        for (i, k) in [Kind::Rgba8, Kind::Depth].into_iter().enumerate() {
            let t = c.new_image(1, 1, k, true, false);
            c.fill_image(t, 0, 0, 1, 1, &[255; 4], false);
            c.blank[i] = t;
            if k == Kind::Depth {
                c.images[t as usize].as_mut().unwrap().sampler = c.sampler(true, false, true);
            }
        }
        c.zero = c.send(&[0u8; 64]);
    });
    Ok(())
}
/// Shows what has been drawn.
pub fn present(size: (u32, u32)) {
    with(|c| {
        c.chain.stale |= c.size != size;
        c.size = size;
        c.present();
    });
}
/// Whether pictures wait for the screen. Gives whether there was a choice.
pub fn set_vsync(on: bool) -> bool {
    with(|c| {
        c.chain.stale |= c.vsync != on;
        c.vsync = on;
        c.modes.iter().any(|m| *m != PRESENT_MODE_FIFO_KHR)
    })
}
/// What the driver has worked out so far, to be handed to it the next time it starts.
pub fn cache() -> Vec<u8> {
    with(|c| all(|n, p: *mut u8| {
        // here it is counted in more than 32 bits
        let mut m = if p.is_null() { 0usize } else { unsafe { *n as usize } };
        let r = unsafe { (c.vk.GetPipelineCacheData)(c.device, c.cache, &mut m, p.cast()) };
        unsafe { *n = m as u32 };
        r
    }))
}
/// Waits until the card is done, before the window goes away.
pub fn stop() {
    if_there(|c| unsafe {
        (c.vk.DeviceWaitIdle)(c.device);
    });
}

// ---------- what `gl` asks for ----------
pub fn took() -> Option<f32> {
    with(|c| c.took)
}
pub fn memory() -> Option<(u32, u32)> {
    with(|c| {
        if !c.budget {
            return None;
        }
        let mut b = PhysicalDeviceMemoryBudgetPropertiesEXT::default();
        let mut m = PhysicalDeviceMemoryProperties2 { pNext: (&raw mut b).cast(), ..Default::default() };
        unsafe { (c.ask.GetPhysicalDeviceMemoryProperties2)(c.physical, &mut m) };
        let m = m.memoryProperties;
        let own = (0..m.memoryHeapCount as usize).filter(|i| m.memoryHeaps[*i].flags & MEMORY_HEAP_DEVICE_LOCAL_BIT != 0).max_by_key(|i| m.memoryHeaps[*i].size)?;
        Some(((m.memoryHeaps[own].size >> 20) as u32, (b.heapUsage[own] >> 20) as u32))
    })
}
fn set(what: u32, on: bool) {
    with(|c| *match what {
        super::DEPTH_TEST => &mut c.state.depth,
        super::CULL => &mut c.state.cull,
        super::BLEND => &mut c.state.blend,
        super::SCISSOR => &mut c.state.scissor,
        super::OFFSET => &mut c.state.offset,
        _ => panic!("nothing is called {what:#x}"),
    } = on)
}
pub fn enable(what: u32) {
    set(what, true)
}
pub fn disable(what: u32) {
    set(what, false)
}
pub fn scissor(x: i32, y: i32, w: i32, h: i32) {
    with(|c| c.state.cut = [x, y, w, h])
}
pub fn clear_color(r: f32, g: f32, b: f32, a: f32) {
    with(|c| c.state.clear = [r, g, b, a])
}
pub fn clear(what: u32) {
    with(|c| c.clear(what & 0x4000 != 0, what & 0x100 != 0))
}
pub fn depth_mask(on: u8) {
    with(|c| c.state.write = on != 0)
}
fn factor(f: u32) -> u32 {
    match f {
        0 => BLEND_FACTOR_ZERO,
        1 => BLEND_FACTOR_ONE,
        0x0302 => BLEND_FACTOR_SRC_ALPHA,
        0x0303 => BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
        _ => panic!("no such way to mix: {f:#x}"),
    }
}
pub fn blend_func(a: u32, b: u32) {
    blend_separate(a, b, a, b)
}
pub fn blend_separate(a: u32, b: u32, c: u32, d: u32) {
    with(|q| q.state.mix = [a, b, c, d].map(factor))
}
pub fn polygon_offset(f: f32, u: f32) {
    with(|c| c.state.bias = [f, u])
}
pub fn color_mask_i(i: u32, r: u8, g: u8, b: u8, a: u8) {
    with(|c| c.state.masks[i as usize] = r | g << 1 | b << 2 | a << 3)
}
pub fn screen(w: u32, h: u32) {
    screen_part(0, w, h)
}
pub fn screen_part(x: u32, w: u32, h: u32) {
    with(|c| {
        c.turn_to(Goal::Window);
        c.state.view = [x as i32, 0, w as i32, h as i32];
    })
}
pub fn driver() -> String {
    with(|c| c.name.clone())
}
pub fn capture(w: u32, h: u32) -> Vec<u8> {
    with(|c| c.capture(w, h))
}

pub struct Program(u32);
impl Program {
    pub fn new(name: &str, vertex: &str, fragment: &str) -> Program {
        let make = || -> Res<[Shader; 2]> {
            let first = Shader::new(name, vertex, true)?;
            let mut second = Shader::new(name, fragment, false)?;
            second.follow(&first)?;
            Ok([first, second])
        };
        let halves = make().unwrap_or_else(|e| panic!("shader {name}: {e}"));
        with(|c| {
            let modules = [0, 1].map(|i| {
                let mut m = 0;
                let l = &halves[i].words;
                must(unsafe { (c.vk.CreateShaderModule)(c.device, &ShaderModuleCreateInfo { codeSize: l.len() * 4, pCode: l.as_ptr(), ..Default::default() }, null(), &mut m) }, "take in a shader");
                m
            });
            let told = [0, 1].map(|i| vec![0u8; halves[i].size.max(4)]);
            let units = halves[1].pictures.iter().map(|p| (p.0.clone(), 0)).collect();
            Program(put(&mut c.programs, Prog { name: name.into(), modules, halves, told, sent: [None; 2], units }))
        })
    }
    pub fn bind(&self) {
        with(|c| c.program = self.0)
    }
    fn tell(&self, name: &str, b: &[u8]) {
        with(|c| {
            let p = c.programs[self.0 as usize].as_mut().unwrap();
            for i in 0..2 {
                let Some(&at) = p.halves[i].places.get(name) else { continue };
                // one may say more than there is room for, as when a figure has more bones than it needs
                let n = b.len().min(p.told[i].len() - at);
                let to = &mut p.told[i][at..at + n];
                if to != &b[..n] {
                    to.copy_from_slice(&b[..n]);
                    p.sent[i] = None;
                }
            }
        })
    }
    pub fn int(&self, name: &str, v: i32) {
        let picture = with(|c| {
            let u = c.programs[self.0 as usize].as_mut().unwrap().units.iter_mut().find(|u| u.0 == name);
            u.map(|u| u.1 = v as u32).is_some()
        });
        if !picture {
            self.tell(name, bytes(&[v]));
        }
    }
    pub fn floats(&self, name: &str, v: &[f32]) {
        self.tell(name, bytes(v))
    }
    pub fn fours(&self, name: &str, v: &[[f32; 4]]) {
        self.tell(name, bytes(v))
    }
    pub fn mats(&self, name: &str, m: &[Mat4]) {
        self.tell(name, bytes(m))
    }
}
impl Drop for Program {
    fn drop(&mut self) {
        if_there(|c| {
            let Some(p) = c.programs[self.0 as usize].take() else { return };
            let old: Vec<Key> = c.pipelines.keys().filter(|k| k.program == self.0).copied().collect();
            let mut l: Vec<Trash> = old.iter().map(|k| Trash::Pipeline(c.pipelines.remove(k).unwrap())).collect();
            l.extend(p.modules.map(Trash::Module));
            c.throw(l);
        })
    }
}
fn bytes<T: Copy>(v: &[T]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), std::mem::size_of_val(v)) }
}
/// Puts something in the first empty place in a list.
fn put<T>(l: &mut Vec<Option<T>>, v: T) -> u32 {
    let i = l.iter().position(Option::is_none).unwrap_or_else(|| {
        l.push(None);
        l.len() - 1
    });
    l[i] = Some(v);
    i as u32
}

/// No corner that does not exist: the card would read whatever lies there.
fn within(verts: usize, idx: &[u32]) {
    if cfg!(debug_assertions) || with(|c| c.strict) {
        let most = idx.iter().max().copied().unwrap_or(0);
        assert!(idx.is_empty() || (most as usize) < verts, "corner {most} of {verts}");
    }
}
pub struct Mesh {
    verts: Place,
    idx: Place,
    cut: u32,
}
impl Mesh {
    pub fn new<V: Copy>(verts: &[V], idx: &[u32], attrs: &[Attr]) -> Mesh {
        within(verts.len(), idx);
        with(|c| Mesh { verts: c.send(bytes(verts)), idx: c.send(bytes(idx)), cut: c.cut(Cut { stride: std::mem::size_of::<V>(), attrs: attrs.to_vec(), step: 0, each: Vec::new() }) })
    }
    pub fn instanced<I: Copy>(&mut self, attrs: &[Attr]) {
        with(|c| {
            let old = &c.cuts[self.cut as usize];
            let new = Cut { stride: old.stride, attrs: old.attrs.clone(), step: std::mem::size_of::<I>(), each: attrs.to_vec() };
            self.cut = c.cut(new);
        })
    }
    pub fn refill<V: Copy>(&mut self, verts: &[V], idx: Option<&[u32]>) {
        match idx {
            Some(i) => within(verts.len(), i),
            // the old ones count on as many as there were
            None => debug_assert!(std::mem::size_of_val(verts) as u64 >= self.verts.len, "fewer corners than before"),
        }
        with(|c| {
            c.relieve();
            // what is drawn just now may still need the old ones
            let new = c.keep(bytes(verts));
            c.throw(vec![Trash::Place(std::mem::replace(&mut self.verts, new))]);
            if let Some(i) = idx {
                let new = c.keep(bytes(i));
                c.throw(vec![Trash::Place(std::mem::replace(&mut self.idx, new))]);
            }
        })
    }
    pub fn fill_instances<I: Copy>(&self, l: &[I]) {
        with(|c| c.instances = c.jot(bytes(l), 16))
    }
    pub fn draw(&self, first: u32, n: u32) {
        with(|c| c.draw(self, first, n, 1))
    }
    pub fn draw_many(&self, count: u32, n: u32) {
        with(|c| c.draw(self, 0, count, n))
    }
}
impl Drop for Mesh {
    fn drop(&mut self) {
        if_there(|c| c.throw(vec![Trash::Place(self.verts), Trash::Place(self.idx)]))
    }
}

pub struct Texture(u32);
impl Texture {
    pub fn new(w: u32, h: u32, kind: Kind, data: Option<&[u8]>, smooth: bool, mips: bool) -> Texture {
        with(|c| {
            let t = c.new_image(w, h, kind, smooth, mips);
            if let Some(d) = data {
                c.fill_image(t, 0, 0, w, h, d, mips);
            }
            Texture(t)
        })
    }
    pub fn id(&self) -> u32 {
        self.0
    }
    pub fn compare(&self) {
        with(|c| c.images[self.0 as usize].as_mut().unwrap().sampler = c.sampler(true, false, true))
    }
    pub fn patch(&self, x: u32, y: u32, w: u32, h: u32, data: &[u8]) {
        with(|c| {
            let q = c.images[self.0 as usize].as_ref().unwrap();
            if q.layout == IMAGE_LAYOUT_UNDEFINED {
                let (size, n) = (q.size, if q.format == FORMAT_R8_UNORM { 1 } else { 4 });
                c.fill_image(self.0, 0, 0, size.0, size.1, &vec![0; (size.0 * size.1) as usize * n], false);
            }
            c.fill_image(self.0, x, y, w, h, data, false);
        })
    }
    pub fn bind(&self, unit: u32) {
        with(|c| c.units[unit as usize] = self.0)
    }
}
impl Drop for Texture {
    fn drop(&mut self) {
        if_there(|c| {
            let Some(i) = c.images[self.0 as usize].take() else { return };
            c.units.iter_mut().filter(|u| **u == self.0).for_each(|u| *u = NOTHING);
            c.throw(vec![Trash::Image([i.view, i.image, i.memory])]);
        })
    }
}
pub struct Target(Goal);
impl Target {
    pub fn new(colour: Vec<u32>, depth: Option<u32>) -> Target {
        Target(Goal::Off(colour, depth))
    }
    pub fn bind(&self, w: u32, h: u32) {
        with(|c| {
            c.turn_to(self.0.clone());
            c.state.view = [0, 0, w as i32, h as i32];
        })
    }
}
impl Drop for Target {
    fn drop(&mut self) {
        // its layers go after it
        if_there(|c| if c.goal == self.0 { c.turn_to(Goal::Window) })
    }
}

// ---------- starting ----------
#[cfg(windows)]
#[repr(C)]
struct OnWindow {
    kind: u32,
    next: *const c_void,
    flags: u32,
    program: *mut c_void,
    window: *mut c_void,
}
#[cfg(not(windows))]
#[repr(C)]
struct OnWindow {
    kind: u32,
    next: *const c_void,
    flags: u32,
    display: *mut c_void,
    window: std::ffi::c_ulong,
}
unsafe extern "system" fn complain(_how: u32, _kind: u32, d: *const c_void, _me: *mut c_void) -> u32 {
    // the message is the fourth thing in it, after two numbers, an address, another number and a name
    let text = unsafe { *(d as *const u8).add(40).cast::<*const c_char>() };
    if !text.is_null() {
        eprintln!("VULKAN {}", unsafe { CStr::from_ptr(text) }.to_string_lossy());
    }
    0
}
type Finder = unsafe extern "system" fn(Handle, *const c_char) -> *const c_void;
impl Card {
    fn new(w: &Window, cache: Option<Vec<u8>>, trail: bool) -> Res<Card> {
        let find = crate::platform::vulkan().ok_or("there is no Vulkan on this computer")?;
        // the loader's one function that is found by its name
        let find: Finder = unsafe { std::mem::transmute(find) };
        let all_of = Global::load(&|n| unsafe { find(null_mut(), n.as_ptr()) })?;
        let mut version = 0;
        ok(unsafe { (all_of.EnumerateInstanceVersion)(&mut version) }, "say which version it is")?;
        const V13: u32 = 1 << 22 | 3 << 12;
        if version < V13 {
            return Err(format!("Vulkan 1.3 is needed, and this is 1.{}", version >> 12 & 0x3ff));
        }
        let looked_at = std::env::var_os("ELDORIA_VALIDATE").is_some();
        let app = ApplicationInfo { pApplicationName: c"Eldoria".as_ptr(), apiVersion: V13, ..Default::default() };
        let mut ext = vec![c"VK_KHR_surface".as_ptr(), if cfg!(windows) { c"VK_KHR_win32_surface" } else { c"VK_KHR_xlib_surface" }.as_ptr()];
        let mut layers = Vec::new();
        if looked_at {
            ext.push(c"VK_EXT_debug_utils".as_ptr());
            layers.push(c"VK_LAYER_KHRONOS_validation".as_ptr());
        }
        let info = InstanceCreateInfo { pApplicationInfo: &app, enabledExtensionCount: ext.len() as u32, ppEnabledExtensionNames: ext.as_ptr(), enabledLayerCount: layers.len() as u32, ppEnabledLayerNames: layers.as_ptr(), ..Default::default() };
        let mut instance = null_mut();
        ok(unsafe { (all_of.CreateInstance)(&info, null(), &mut instance) }, "start")?;
        let ask = Instance::load(&|n| unsafe { find(instance, n.as_ptr()) })?;
        // from here on what has been made is thrown away again if something is missing
        let r = Self::with_instance(w, cache, find, instance, ask, looked_at, trail);
        if r.is_err() {
            if let Ok(ask) = Instance::load(&|n| unsafe { find(instance, n.as_ptr()) }) {
                unsafe { (ask.DestroyInstance)(instance, null()) };
            }
        }
        r
    }
    fn with_instance(w: &Window, cache: Option<Vec<u8>>, find: Finder, instance: Handle, ask: Instance, looked_at: bool, trail: bool) -> Res<Card> {
        if looked_at {
            let f = unsafe { find(instance, c"vkCreateDebugUtilsMessengerEXT".as_ptr()) };
            if !f.is_null() {
                let f: unsafe extern "system" fn(Handle, *const DebugUtilsMessengerCreateInfoEXT, *const c_void, *mut u64) -> i32 = unsafe { std::mem::transmute(f) };
                let info = DebugUtilsMessengerCreateInfoEXT { messageSeverity: 0x1100, messageType: 7, pfnUserCallback: complain as *mut c_void, ..Default::default() };
                unsafe { f(instance, &info, null(), &mut 0) };
            }
        }
        let mut surface = 0;
        let on = w.handles();
        let (name, info) = if cfg!(windows) { (c"vkCreateWin32SurfaceKHR", 1000009000) } else { (c"vkCreateXlibSurfaceKHR", 1000004000) };
        #[cfg(windows)]
        let info = OnWindow { kind: info, next: null(), flags: 0, program: on.0, window: on.1 };
        #[cfg(not(windows))]
        let info = OnWindow { kind: info, next: null(), flags: 0, display: on.0, window: on.1 };
        let f = unsafe { find(instance, name.as_ptr()) };
        if f.is_null() {
            return Err("Vulkan cannot draw in a window here".into());
        }
        let f: unsafe extern "system" fn(Handle, *const OnWindow, *const c_void, *mut u64) -> i32 = unsafe { std::mem::transmute(f) };
        ok(unsafe { f(instance, &info, null(), &mut surface) }, "draw in the window")?;
        // the card: one of its own before one that is built in, and either before the processor
        let mut best: Option<(u32, Handle, u32, PhysicalDeviceProperties)> = None;
        let mut why = String::from("there is no graphics card that knows Vulkan");
        for d in all(|n, p: *mut usize| unsafe { (ask.EnumeratePhysicalDevices)(instance, n, p.cast()) }) {
            let d = d as Handle;
            let mut p = PhysicalDeviceProperties::default();
            unsafe { (ask.GetPhysicalDeviceProperties)(d, &mut p) };
            let who = unsafe { CStr::from_ptr(p.deviceName.as_ptr()) }.to_string_lossy().into_owned();
            let exts = all(|n, l| unsafe { (ask.EnumerateDeviceExtensionProperties)(d, null(), n, l) });
            let has = |n: &CStr| exts.iter().any(|e: &ExtensionProperties| unsafe { CStr::from_ptr(e.extensionName.as_ptr()) } == n);
            let mut new = PhysicalDeviceVulkan13Features::default();
            let mut apart = false;
            if p.apiVersion >= 1 << 22 | 3 << 12 {
                let mut f = PhysicalDeviceFeatures2 { pNext: (&raw mut new).cast(), ..Default::default() };
                unsafe { (ask.GetPhysicalDeviceFeatures2)(d, &mut f) };
                apart = f.features.independentBlend != 0;
            }
            if new.dynamicRendering == 0 || !apart || !has(c"VK_KHR_swapchain") {
                why = format!("{who} needs a newer driver: Vulkan 1.3 is missing");
                continue;
            }
            let families = all(|n, l| {
                unsafe { (ask.GetPhysicalDeviceQueueFamilyProperties)(d, n, l) };
                0
            });
            let family = families.iter().enumerate().position(|(i, f): (_, &QueueFamilyProperties)| {
                let mut shows = 0;
                unsafe { (ask.GetPhysicalDeviceSurfaceSupportKHR)(d, i as u32, surface, &mut shows) };
                f.queueFlags & QUEUE_GRAPHICS_BIT != 0 && shows != 0
            });
            let Some(family) = family else {
                why = format!("{who} cannot draw in this window");
                continue;
            };
            let rank = match p.deviceType { PHYSICAL_DEVICE_TYPE_DISCRETE_GPU => 3, PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU => 2, PHYSICAL_DEVICE_TYPE_CPU => 0, _ => 1 };
            if best.as_ref().is_none_or(|b| rank > b.0) {
                best = Some((rank, d, family as u32, p));
            }
        }
        let (_, physical, family, p) = best.ok_or(why)?;
        let one = 1.0f32;
        let queue = DeviceQueueCreateInfo { queueFamilyIndex: family, queueCount: 1, pQueuePriorities: &one, ..Default::default() };
        // colours are mixed while the layer beside them is left alone, and whoever reads beside a buffer gets nought and
        // does not bring the driver down
        let old = PhysicalDeviceFeatures { independentBlend: 1, robustBufferAccess: 1, ..Default::default() };
        let exts = all(|n, l| unsafe { (ask.EnumerateDeviceExtensionProperties)(physical, null(), n, l) });
        let has = |n: &CStr| exts.iter().any(|e: &ExtensionProperties| unsafe { CStr::from_ptr(e.extensionName.as_ptr()) } == n);
        let mut tells = PhysicalDeviceFaultFeaturesEXT::default();
        if has(c"VK_EXT_device_fault") {
            let mut f = PhysicalDeviceFeatures2 { pNext: (&raw mut tells).cast(), ..Default::default() };
            unsafe { (ask.GetPhysicalDeviceFeatures2)(physical, &mut f) };
            (tells.pNext, tells.deviceFaultVendorBinary) = (null_mut(), 0);
        }
        let mut new = PhysicalDeviceVulkan13Features { dynamicRendering: 1, pNext: if tells.deviceFault != 0 { (&raw mut tells).cast() } else { null_mut() }, ..Default::default() };
        let budget = has(c"VK_EXT_memory_budget");
        let trail = trail && has(c"VK_NV_device_diagnostic_checkpoints");
        let mut ext = vec![c"VK_KHR_swapchain".as_ptr()];
        for (there, name) in [(budget, c"VK_EXT_memory_budget"), (tells.deviceFault != 0, c"VK_EXT_device_fault"), (trail, c"VK_NV_device_diagnostic_checkpoints")] {
            if there {
                ext.push(name.as_ptr());
            }
        }
        let info = DeviceCreateInfo { pNext: (&raw mut new).cast(), queueCreateInfoCount: 1, pQueueCreateInfos: &queue, enabledExtensionCount: ext.len() as u32, ppEnabledExtensionNames: ext.as_ptr(), pEnabledFeatures: &old, ..Default::default() };
        let mut device = null_mut();
        ok(unsafe { (ask.CreateDevice)(physical, &info, null(), &mut device) }, "start the graphics card")?;
        let vk = Device::load(&|n| unsafe { (ask.GetDeviceProcAddr)(device, n.as_ptr()) })?;
        let mut queue = null_mut();
        unsafe { (vk.GetDeviceQueue)(device, family, 0, &mut queue) };
        let find = |n: &CStr| unsafe { (ask.GetDeviceProcAddr)(device, n.as_ptr()) };
        let paths = if trail { Trail::load(&find).ok() } else { None };
        let trail = paths.is_some();
        fault::watch(fault::Witness { device, queue, fault: if tells.deviceFault != 0 { Fault::load(&find).ok() } else { None }, trail: paths, names: Vec::new() });
        let mut memory = PhysicalDeviceMemoryProperties::default();
        unsafe { (ask.GetPhysicalDeviceMemoryProperties)(physical, &mut memory) };
        let modes = all(|n, l| unsafe { (ask.GetPhysicalDeviceSurfacePresentModesKHR)(physical, surface, n, l) });
        // every program has the same places: one block for each half, and the pictures
        let place = |i: u32| DescriptorSetLayoutBinding { binding: i, descriptorCount: 1, descriptorType: if i < 2 { DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC } else { DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER }, stageFlags: if i == 0 { SHADER_STAGE_VERTEX_BIT } else { SHADER_STAGE_FRAGMENT_BIT }, ..Default::default() };
        let places: Vec<_> = (0..2 + PICTURES as u32).map(place).collect();
        let (mut sets, mut layout, mut stock) = (0, 0, 0);
        ok(unsafe { (vk.CreateDescriptorSetLayout)(device, &DescriptorSetLayoutCreateInfo { bindingCount: places.len() as u32, pBindings: places.as_ptr(), ..Default::default() }, null(), &mut sets) }, "lay out its sets")?;
        ok(unsafe { (vk.CreatePipelineLayout)(device, &PipelineLayoutCreateInfo { setLayoutCount: 1, pSetLayouts: &sets, ..Default::default() }, null(), &mut layout) }, "lay out its pipelines")?;
        // what was worked out the last time only counts for the same card and driver. It says so itself, in its first 32 bytes
        let old = cache.filter(|d| d.len() > 32 && d[8..12] == p.vendorID.to_le_bytes() && d[12..16] == p.deviceID.to_le_bytes() && d[16..32] == p.pipelineCacheUUID).unwrap_or_default();
        ok(unsafe { (vk.CreatePipelineCache)(device, &PipelineCacheCreateInfo { initialDataSize: old.len(), pInitialData: old.as_ptr().cast(), ..Default::default() }, null(), &mut stock) }, "remember its pipelines")?;
        let v = p.driverVersion;
        let version = match p.vendorID { 0x10DE => format!("{}.{:02}", v >> 22, v >> 14 & 0xff), _ => format!("{}.{}.{}", v >> 22, v >> 12 & 0x3ff, v & 0xfff) };
        let name = format!("Vulkan {}.{}.{}, {}, driver {version}", p.apiVersion >> 22, p.apiVersion >> 12 & 0x3ff, p.apiVersion & 0xfff, unsafe { CStr::from_ptr(p.deviceName.as_ptr()) }.to_string_lossy());
        let mut c = Card {
            vk, ask, physical, device, queue, family, surface, memory, limits: p.limits, name, layout, sets, cache: stock, samplers: HashMap::new(), near: Vec::new(), far: Vec::new(), images: Vec::new(), programs: Vec::new(), cuts: Vec::new(), pipelines: HashMap::new(),
            slots: Vec::new(), slot: 0, before: null_mut(), list: null_mut(), waited: false, chain: Chain { stale: true, ..Default::default() }, format: FORMAT_B8G8R8A8_UNORM, size: w.size(), vsync: false, modes, goal: Goal::Window, drawing: false, wipe: [false; 2],
            state: State { depth: false, write: true, cull: false, blend: false, offset: false, scissor: false, mix: [BLEND_FACTOR_ONE, BLEND_FACTOR_ZERO, BLEND_FACTOR_ONE, BLEND_FACTOR_ZERO], masks: [15; 2], bias: [0.; 2], cut: [0; 4], view: [0; 4], clear: [0.; 4] },
            said: Said::default(), program: NOTHING, units: [NOTHING; 8], blank: [0; 2], instances: (0, 0), zero: Place::default(), took: None, budget, strict: looked_at, trail, linked: None,
        };
        for _ in 0..AHEAD {
            let s = c.new_slot()?;
            c.slots.push(s);
        }
        c.open();
        Ok(c)
    }
    fn new_slot(&self) -> Res<Slot> {
        let (mut pool, mut fence, mut ready) = (0, 0, 0);
        unsafe {
            ok((self.vk.CreateCommandPool)(self.device, &CommandPoolCreateInfo { queueFamilyIndex: self.family, ..Default::default() }, null(), &mut pool), "take orders")?;
            ok((self.vk.CreateFence)(self.device, &FenceCreateInfo { flags: FENCE_CREATE_SIGNALED_BIT, ..Default::default() }, null(), &mut fence), "make a fence")?;
        }
        ok(unsafe { (self.vk.CreateSemaphore)(self.device, &SemaphoreCreateInfo::default(), null(), &mut ready) }, "make a signal")?;
        let mut times = 0;
        ok(unsafe { (self.vk.CreateQueryPool)(self.device, &QueryPoolCreateInfo { queryType: QUERY_TYPE_TIMESTAMP, queryCount: 2, ..Default::default() }, null(), &mut times) }, "make a clock")?;
        Ok(Slot { pool, lists: Vec::new(), next: 0, fence, ready, times, timed: false, pad: Pad::default(), freight: Pad::default(), pools: Vec::new(), pool_at: 0, sets: HashMap::new(), trash: Vec::new() })
    }

    // ---------- memory ----------
    fn kind_of_memory(&self, bits: u32, want: u32) -> Option<u32> {
        (0..self.memory.memoryTypeCount).find(|&i| bits & 1 << i != 0 && self.memory.memoryTypes[i as usize].propertyFlags & want == want)
    }
    fn piece(&self, need: &MemoryRequirements, wants: &[u32], what: &str) -> u64 {
        let mut memory = 0;
        let mut r = -2;
        for i in wants.iter().filter_map(|w| self.kind_of_memory(need.memoryTypeBits, *w)) {
            r = unsafe { (self.vk.AllocateMemory)(self.device, &MemoryAllocateInfo { allocationSize: need.size, memoryTypeIndex: i, ..Default::default() }, null(), &mut memory) };
            if r >= 0 {
                break;
            }
        }
        must(r, what);
        memory
    }
    /// A buffer with memory of its own, and where the processor finds it if it can.
    fn buffer(&self, size: u64, near: bool) -> (u64, u64, *mut u8) {
        let usage = BUFFER_USAGE_VERTEX_BUFFER_BIT | BUFFER_USAGE_INDEX_BUFFER_BIT | if near { BUFFER_USAGE_UNIFORM_BUFFER_BIT | BUFFER_USAGE_TRANSFER_SRC_BIT } else { 0 } | BUFFER_USAGE_TRANSFER_DST_BIT;
        let mut b = 0;
        unsafe {
            must((self.vk.CreateBuffer)(self.device, &BufferCreateInfo { size, usage, ..Default::default() }, null(), &mut b), "make a buffer");
            let mut need = MemoryRequirements::default();
            (self.vk.GetBufferMemoryRequirements)(self.device, b, &mut need);
            const NEAR: u32 = MEMORY_PROPERTY_HOST_VISIBLE_BIT | MEMORY_PROPERTY_HOST_COHERENT_BIT;
            let m = self.piece(&need, if near { &[NEAR] } else { &[MEMORY_PROPERTY_DEVICE_LOCAL_BIT, 0] }, "find room for a buffer");
            must((self.vk.BindBufferMemory)(self.device, b, m, 0), "use its memory");
            let mut map = null_mut();
            if near {
                must((self.vk.MapMemory)(self.device, m, 0, u64::MAX, 0, &mut map), "reach its memory");
            }
            (b, m, map.cast())
        }
    }
    fn take(&mut self, len: u64, near: bool) -> Place {
        if len == 0 {
            return Place::default();
        }
        let l = if near { &mut self.near } else { &mut self.far };
        if !self.strict {
            for (i, b) in l.iter_mut().enumerate() {
                if let Some(at) = b.room.take(len, 16) {
                    return Place { near, block: i as u32, at, len };
                }
            }
        }
        let size = if self.strict { len } else { PIECE.max(len) };
        let (buffer, memory, map) = self.buffer(size, near);
        let mut b = Block { buffer, memory, map, size, room: Room::new(size) };
        let at = b.room.take(len, 16).unwrap();
        let l = if near { &mut self.near } else { &mut self.far };
        // a large one that was given back has left an empty place in the list
        let i = l.iter().position(|b| b.size == 0).unwrap_or(l.len());
        if i < l.len() { l[i] = b } else { l.push(b) }
        Place { near, block: i as u32, at, len }
    }
    fn give(&mut self, p: Place) {
        if p.len == 0 {
            return;
        }
        let l = if p.near { &mut self.near } else { &mut self.far };
        let b = &mut l[p.block as usize];
        b.room.give(p.at, p.len);
        // a piece that was only made for one thing goes with it
        if (b.size > PIECE || self.strict) && b.room.is_empty() {
            unsafe {
                (self.vk.DestroyBuffer)(self.device, b.buffer, null());
                (self.vk.FreeMemory)(self.device, b.memory, null());
            }
            *b = Block { buffer: 0, memory: 0, map: null_mut(), size: 0, room: Room::new(0) };
        }
    }
    fn at(&self, p: Place) -> (u64, u64) {
        let l = if p.near { &self.near } else { &self.far };
        (l[p.block as usize].buffer, p.at)
    }
    /// For what changes often: it stays where the processor can write.
    fn keep(&mut self, d: &[u8]) -> Place {
        let p = self.take(d.len() as u64, true);
        if p.len > 0 {
            unsafe { std::ptr::copy_nonoverlapping(d.as_ptr(), self.near[p.block as usize].map.add(p.at as usize), d.len()) };
        }
        p
    }
    /// For what stays as it is: it is copied to the card before the next picture is drawn.
    fn send(&mut self, d: &[u8]) -> Place {
        let p = self.take(d.len() as u64, false);
        if p.len > 0 {
            let (from, at) = self.load(d);
            let copy = BufferCopy { srcOffset: at, dstOffset: p.at, size: p.len };
            unsafe { (self.vk.CmdCopyBuffer)(self.before, from, self.at(p).0, 1, &copy) };
        }
        p
    }
    fn write_down(&mut self, d: &[u8], align: u64, freight: bool) -> (u64, u64) {
        let slot = self.slot;
        let pad = if freight { &mut self.slots[slot].freight } else { &mut self.slots[slot].pad };
        let n = d.len() as u64;
        let mut at = pad.at.next_multiple_of(align);
        // what is told a program is looked at with room for the largest block after it
        while pad.blocks.get(pad.block).is_some_and(|b| at + n + BLOCK as u64 > b.3) {
            pad.block += 1;
            at = 0;
        }
        if pad.block == pad.blocks.len() {
            let size = (if freight { PIECE } else { 4 << 20 }).max(n + BLOCK as u64);
            let (b, m, map) = self.buffer(size, true);
            let pad = if freight { &mut self.slots[slot].freight } else { &mut self.slots[slot].pad };
            pad.blocks.push((b, m, map, size));
        }
        let pad = if freight { &mut self.slots[slot].freight } else { &mut self.slots[slot].pad };
        let (b, _, map, _) = pad.blocks[pad.block];
        unsafe { std::ptr::copy_nonoverlapping(d.as_ptr(), map.add(at as usize), d.len()) };
        pad.at = at + n;
        pad.used += n;
        (b, at)
    }
    /// For this picture only.
    fn jot(&mut self, d: &[u8], align: u64) -> (u64, u64) {
        self.write_down(d, align, false)
    }
    /// For what is copied to the card. If there is a great deal of it, what there was so far is sent off first.
    fn load(&mut self, d: &[u8]) -> (u64, u64) {
        if self.slots[self.slot].freight.used + d.len() as u64 > HEAVY && self.slots[self.slot].freight.used > 0 {
            self.arrived();
            unsafe {
                must((self.vk.EndCommandBuffer)(self.before), "end a list");
                must((self.vk.QueueSubmit)(self.queue, 1, &SubmitInfo { commandBufferCount: 1, pCommandBuffers: &self.before, ..Default::default() }, 0), "send something to the card");
                must((self.vk.DeviceWaitIdle)(self.device), "wait");
            }
            let s = &mut self.slots[self.slot];
            (s.freight.block, s.freight.at, s.freight.used) = (0, 0, 0);
            self.before = self.new_list();
        }
        self.write_down(d, 16, true)
    }
    /// What has been copied is there before anything is drawn with it.
    fn arrived(&self) {
        let b = MemoryBarrier { srcAccessMask: ACCESS_TRANSFER_WRITE_BIT, dstAccessMask: ACCESS_VERTEX_ATTRIBUTE_READ_BIT | ACCESS_INDEX_READ_BIT, ..Default::default() };
        unsafe { (self.vk.CmdPipelineBarrier)(self.before, PIPELINE_STAGE_TRANSFER_BIT, PIPELINE_STAGE_VERTEX_INPUT_BIT, 0, 1, &b, 0, null(), 0, null()) };
    }
    fn throw(&mut self, l: Vec<Trash>) {
        self.slots[self.slot].trash.extend(l);
    }

    // ---------- pictures ----------
    fn sampler(&mut self, smooth: bool, mips: bool, compare: bool) -> u64 {
        if let Some(s) = self.samplers.get(&(smooth, mips, compare)) {
            return *s;
        }
        let f = if smooth { FILTER_LINEAR } else { FILTER_NEAREST };
        let i = SamplerCreateInfo {
            magFilter: f, minFilter: if mips { FILTER_LINEAR } else { f }, mipmapMode: if mips { SAMPLER_MIPMAP_MODE_LINEAR } else { SAMPLER_MIPMAP_MODE_NEAREST },
            addressModeU: SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE, addressModeV: SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE, addressModeW: SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
            compareEnable: compare as u32, compareOp: COMPARE_OP_LESS_OR_EQUAL, maxLod: if mips { 1000. } else { 0. }, ..Default::default()
        };
        let mut s = 0;
        must(unsafe { (self.vk.CreateSampler)(self.device, &i, null(), &mut s) }, "make a sampler");
        self.samplers.insert((smooth, mips, compare), s);
        s
    }
    fn view(&self, image: u64, format: u32, aspect: u32, mips: u32) -> u64 {
        let i = ImageViewCreateInfo { image, viewType: IMAGE_VIEW_TYPE_2D, format, subresourceRange: ImageSubresourceRange { aspectMask: aspect, levelCount: mips, layerCount: 1, ..Default::default() }, ..Default::default() };
        let mut v = 0;
        must(unsafe { (self.vk.CreateImageView)(self.device, &i, null(), &mut v) }, "look at a picture");
        v
    }
    fn new_image(&mut self, w: u32, h: u32, kind: Kind, smooth: bool, mips: bool) -> u32 {
        let format = match kind { Kind::Rgba8 => FORMAT_R8G8B8A8_UNORM, Kind::R8 => FORMAT_R8_UNORM, Kind::Rgba16f => FORMAT_R16G16B16A16_SFLOAT, Kind::Depth => FORMAT_D32_SFLOAT };
        let deep = kind == Kind::Depth;
        let levels = if mips { w.max(h).ilog2() + 1 } else { 1 };
        let usage = IMAGE_USAGE_SAMPLED_BIT | IMAGE_USAGE_TRANSFER_DST_BIT | IMAGE_USAGE_TRANSFER_SRC_BIT | if deep { IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT } else { IMAGE_USAGE_COLOR_ATTACHMENT_BIT };
        let i = ImageCreateInfo { imageType: IMAGE_TYPE_2D, format, extent: Extent3D { width: w, height: h, depth: 1 }, mipLevels: levels, arrayLayers: 1, samples: SAMPLE_COUNT_1_BIT, usage, ..Default::default() };
        let mut image = 0;
        let memory = unsafe {
            must((self.vk.CreateImage)(self.device, &i, null(), &mut image), "make a picture");
            let mut need = MemoryRequirements::default();
            (self.vk.GetImageMemoryRequirements)(self.device, image, &mut need);
            let m = self.piece(&need, &[MEMORY_PROPERTY_DEVICE_LOCAL_BIT, 0], "find room for a picture");
            must((self.vk.BindImageMemory)(self.device, image, m, 0), "use its memory");
            m
        };
        let view = self.view(image, format, aspect(format), levels);
        let sampler = self.sampler(smooth, mips, false);
        put(&mut self.images, Image { image, view, memory, format, size: (w, h), mips: levels, layout: IMAGE_LAYOUT_UNDEFINED, sampler })
    }
    /// One picture, or some of its smaller copies, is needed for something else from here on.
    fn change(&self, list: Handle, image: u64, format: u32, from: u32, to: u32, mips: (u32, u32)) {
        let use_of = |l: u32, before: bool| match l {
            // the window's own come from the screen, and are waited for where colours are written
            IMAGE_LAYOUT_UNDEFINED => (PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT | PIPELINE_STAGE_TRANSFER_BIT, 0),
            IMAGE_LAYOUT_PRESENT_SRC_KHR => (if before { PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT } else { PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT }, 0),
            IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL => (PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT, ACCESS_COLOR_ATTACHMENT_WRITE_BIT | ACCESS_COLOR_ATTACHMENT_READ_BIT),
            IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL => (PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT, ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT | ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT),
            IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL => (PIPELINE_STAGE_FRAGMENT_SHADER_BIT, ACCESS_SHADER_READ_BIT),
            IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL => (PIPELINE_STAGE_TRANSFER_BIT, ACCESS_TRANSFER_READ_BIT),
            _ => (PIPELINE_STAGE_TRANSFER_BIT, ACCESS_TRANSFER_WRITE_BIT),
        };
        let (a, b) = (use_of(from, true), use_of(to, false));
        // depths may have been written in the picture before, and the first use here has to come after that
        let a = if from == IMAGE_LAYOUT_UNDEFINED && to == IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL { (b.0 | PIPELINE_STAGE_FRAGMENT_SHADER_BIT, ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT) } else { a };
        let m = ImageMemoryBarrier { srcAccessMask: a.1, dstAccessMask: b.1, oldLayout: from, newLayout: to, srcQueueFamilyIndex: u32::MAX, dstQueueFamilyIndex: u32::MAX, image, subresourceRange: ImageSubresourceRange { aspectMask: aspect(format), baseMipLevel: mips.0, levelCount: mips.1, layerCount: 1, ..Default::default() }, ..Default::default() };
        unsafe { (self.vk.CmdPipelineBarrier)(list, a.0, b.0, 0, 0, null(), 0, null(), 1, &m) };
    }
    /// Writes in a picture before anything is drawn, and makes its smaller copies if it has any.
    fn fill_image(&mut self, t: u32, x: u32, y: u32, w: u32, h: u32, d: &[u8], mips: bool) {
        let (image, format, layout, size, levels) = {
            let i = self.images[t as usize].as_ref().unwrap();
            (i.image, i.format, i.layout, i.size, i.mips)
        };
        let n = (w * h) as usize * match format { FORMAT_R8_UNORM => 1, FORMAT_R16G16B16A16_SFLOAT => 8, _ => 4 };
        let (from, at) = self.load(&d[..n]);
        let l = self.before;
        self.change(l, image, format, layout, IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, (0, levels));
        let c = BufferImageCopy { bufferOffset: at, imageSubresource: ImageSubresourceLayers { aspectMask: aspect(format), layerCount: 1, ..Default::default() }, imageOffset: Offset3D { x: x as i32, y: y as i32, z: 0 }, imageExtent: Extent3D { width: w, height: h, depth: 1 }, ..Default::default() };
        unsafe { (self.vk.CmdCopyBufferToImage)(l, from, image, IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &c) };
        if mips {
            let corner = |k: u32| Offset3D { x: (size.0 >> k).max(1) as i32, y: (size.1 >> k).max(1) as i32, z: 1 };
            let part = |k: u32| ImageSubresourceLayers { aspectMask: aspect(format), mipLevel: k, layerCount: 1, ..Default::default() };
            for k in 1..levels {
                self.change(l, image, format, IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, (k - 1, 1));
                let b = ImageBlit { srcSubresource: part(k - 1), srcOffsets: [Offset3D::default(), corner(k - 1)], dstSubresource: part(k), dstOffsets: [Offset3D::default(), corner(k)] };
                unsafe { (self.vk.CmdBlitImage)(l, image, IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, image, IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &b, FILTER_LINEAR) };
            }
            if levels > 1 {
                self.change(l, image, format, IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, (0, levels - 1));
            }
            self.change(l, image, format, IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, (levels - 1, 1));
        } else {
            self.change(l, image, format, IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, (0, levels));
        }
        self.images[t as usize].as_mut().unwrap().layout = IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL;
    }

    // ---------- one picture after another ----------
    fn new_list(&mut self) -> Handle {
        let s = &mut self.slots[self.slot];
        if s.next == s.lists.len() {
            let mut l = null_mut();
            must(unsafe { (self.vk.AllocateCommandBuffers)(self.device, &CommandBufferAllocateInfo { commandPool: s.pool, commandBufferCount: 1, ..Default::default() }, &mut l) }, "take more orders");
            s.lists.push(l);
        }
        let l = s.lists[s.next];
        s.next += 1;
        must(unsafe { (self.vk.BeginCommandBuffer)(l, &CommandBufferBeginInfo { flags: COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT, ..Default::default() }) }, "begin a list");
        l
    }
    /// Begins the next picture, when the one that was drawn here the last time is done.
    fn open(&mut self) {
        let s = &self.slots[self.slot];
        unsafe {
            must((self.vk.WaitForFences)(self.device, 1, &s.fence, 1, u64::MAX), "wait for the picture before");
            must((self.vk.ResetFences)(self.device, 1, &s.fence), "close a fence");
        }
        self.waited = false;
        // the picture that was drawn with these is done, so that it is known how long it took
        if std::mem::take(&mut self.slots[self.slot].timed) {
            let mut t = [0u64; 2];
            let r = unsafe { (self.vk.GetQueryPoolResults)(self.device, self.slots[self.slot].times, 0, 2, 16, t.as_mut_ptr().cast(), 8, QUERY_RESULT_64_BIT) };
            self.took = (r == 0 && t[1] > t[0]).then(|| (t[1] - t[0]) as f32 * self.limits.timestampPeriod / 1e6);
        }
        self.start_over();
    }
    /// A great deal may be drawn or changed before anything is shown, as while the world is made or when the game is tried
    /// out. What there is of it is then done at once, so that it does not have to be remembered.
    fn relieve(&mut self) {
        let s = &self.slots[self.slot];
        if s.trash.len() < 6000 && s.pad.used < 96 << 20 {
            return;
        }
        self.rest();
        self.hand_over(false);
        must(unsafe { (self.vk.DeviceWaitIdle)(self.device) }, "wait");
        self.start_over();
    }
    /// Everything that was needed for what has been drawn here is free again.
    fn start_over(&mut self) {
        let s = &mut self.slots[self.slot];
        unsafe {
            must((self.vk.ResetCommandPool)(self.device, s.pool, 0), "forget old orders");
            for p in &s.pools {
                must((self.vk.ResetDescriptorPool)(self.device, *p, 0), "forget old sets");
            }
        }
        s.next = 0;
        s.pool_at = 0;
        s.sets.clear();
        for p in [&mut s.pad, &mut s.freight] {
            (p.block, p.at, p.used) = (0, 0, 0);
        }
        for t in std::mem::take(&mut s.trash) {
            unsafe {
                match t {
                    Trash::Place(p) => self.give(p),
                    Trash::Image([v, i, m]) => {
                        (self.vk.DestroyImageView)(self.device, v, null());
                        (self.vk.DestroyImage)(self.device, i, null());
                        (self.vk.FreeMemory)(self.device, m, null());
                    }
                    Trash::Pipeline(p) => (self.vk.DestroyPipeline)(self.device, p, null()),
                    Trash::Module(m) => (self.vk.DestroyShaderModule)(self.device, m, null()),
                }
            }
        }
        self.programs.iter_mut().flatten().for_each(|p| p.sent = [None; 2]);
        self.instances = (0, 0);
        self.before = self.new_list();
        self.list = self.new_list();
        self.said = Said::default();
        if self.limits.timestampComputeAndGraphics != 0 {
            let times = self.slots[self.slot].times;
            unsafe {
                (self.vk.CmdResetQueryPool)(self.before, times, 0, 2);
                (self.vk.CmdWriteTimestamp)(self.before, PIPELINE_STAGE_TOP_OF_PIPE_BIT, times, 0);
            }
        }
    }
    /// Hands over what has been recorded.
    fn hand_over(&mut self, last: bool) {
        self.arrived();
        if last && self.limits.timestampComputeAndGraphics != 0 {
            unsafe { (self.vk.CmdWriteTimestamp)(self.list, PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, self.slots[self.slot].times, 1) };
            self.slots[self.slot].timed = true;
        }
        unsafe {
            must((self.vk.EndCommandBuffer)(self.before), "end a list");
            must((self.vk.EndCommandBuffer)(self.list), "end a list");
        }
        let s = &self.slots[self.slot];
        let lists = [self.before, self.list];
        let wait = self.chain.now.is_some() && !self.waited;
        let at = PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT | PIPELINE_STAGE_TRANSFER_BIT;
        let done = self.chain.now.filter(|_| last).map(|i| self.chain.done[i as usize]);
        let info = SubmitInfo { waitSemaphoreCount: wait as u32, pWaitSemaphores: &s.ready, pWaitDstStageMask: &at, commandBufferCount: 2, pCommandBuffers: lists.as_ptr(), signalSemaphoreCount: done.is_some() as u32, pSignalSemaphores: done.as_ref().map_or(null(), |d| d as *const u64), ..Default::default() };
        must(unsafe { (self.vk.QueueSubmit)(self.queue, 1, &info, if last { s.fence } else { 0 }) }, "draw");
        self.waited |= wait;
    }
    fn present(&mut self) {
        self.turn_to(Goal::Window);
        // a window that was only wiped is shown as well
        if self.wipe != [false; 2] {
            self.begin();
        }
        self.rest();
        if let Some(i) = self.chain.now {
            let (image, _) = self.chain.images[i as usize];
            self.change(self.list, image, FORMAT_B8G8R8A8_UNORM, self.chain.layout[i as usize], IMAGE_LAYOUT_PRESENT_SRC_KHR, (0, 1));
            self.chain.layout[i as usize] = IMAGE_LAYOUT_PRESENT_SRC_KHR;
        }
        self.hand_over(true);
        if let Some(i) = self.chain.now.take() {
            let info = PresentInfoKHR { waitSemaphoreCount: 1, pWaitSemaphores: &self.chain.done[i as usize], swapchainCount: 1, pSwapchains: &self.chain.chain, pImageIndices: &i, ..Default::default() };
            match unsafe { (self.vk.QueuePresentKHR)(self.queue, &info) } {
                ERROR_OUT_OF_DATE_KHR => self.chain.stale = true,
                r => {
                    must(r, "show a picture");
                    self.chain.stale |= r == SUBOPTIMAL_KHR && self.settled();
                }
            }
        }
        self.slot = (self.slot + 1) % AHEAD;
        self.open();
    }
    /// Whether the window's pictures are a while old. Some drivers go on saying of every picture that it could fit better, and
    /// to stop everything and make them anew each time is hard on both the card and the driver.
    fn settled(&self) -> bool {
        self.linked.is_none_or(|t| t.elapsed().as_secs_f32() > 1.0)
    }
    /// The pictures of the window, made anew when it has another size or is to be shown in another way.
    fn link(&mut self) -> bool {
        let mut s = SurfaceCapabilitiesKHR::default();
        must(unsafe { (self.ask.GetPhysicalDeviceSurfaceCapabilitiesKHR)(self.physical, self.surface, &mut s) }, "ask about the window");
        let e = if s.currentExtent.width == u32::MAX { Extent2D { width: self.size.0, height: self.size.1 } } else { s.currentExtent };
        // a window that has been made small has nothing to draw in
        if e.width == 0 || e.height == 0 {
            return false;
        }
        unsafe { (self.vk.DeviceWaitIdle)(self.device) };
        let formats = all(|n, l| unsafe { (self.ask.GetPhysicalDeviceSurfaceFormatsKHR)(self.physical, self.surface, n, l) });
        // the pictures are worked out the way screens want them, and are not to be made brighter once more
        let f = [FORMAT_B8G8R8A8_UNORM, FORMAT_R8G8B8A8_UNORM].into_iter().find(|w| formats.iter().any(|f: &SurfaceFormatKHR| f.format == *w || f.format == FORMAT_UNDEFINED)).expect("Vulkan has no colours for this screen");
        self.format = f;
        let mode = if self.vsync { PRESENT_MODE_FIFO_KHR } else { [PRESENT_MODE_IMMEDIATE_KHR, PRESENT_MODE_MAILBOX_KHR].into_iter().find(|m| self.modes.contains(m)).unwrap_or(PRESENT_MODE_FIFO_KHR) };
        let n = (s.minImageCount + 1).max(3).min(if s.maxImageCount == 0 { u32::MAX } else { s.maxImageCount });
        let see = s.supportedUsageFlags & IMAGE_USAGE_TRANSFER_SRC_BIT;
        let info = SwapchainCreateInfoKHR {
            surface: self.surface, minImageCount: n, imageFormat: f, imageColorSpace: COLOR_SPACE_SRGB_NONLINEAR_KHR, imageExtent: e, imageArrayLayers: 1, imageUsage: IMAGE_USAGE_COLOR_ATTACHMENT_BIT | see,
            preTransform: s.currentTransform, compositeAlpha: if s.supportedCompositeAlpha & COMPOSITE_ALPHA_OPAQUE_BIT_KHR != 0 { COMPOSITE_ALPHA_OPAQUE_BIT_KHR } else { s.supportedCompositeAlpha & s.supportedCompositeAlpha.wrapping_neg() },
            presentMode: mode, clipped: 1, oldSwapchain: self.chain.chain, ..Default::default()
        };
        let mut chain = 0;
        let r = unsafe { (self.vk.CreateSwapchainKHR)(self.device, &info, null(), &mut chain) };
        let old = std::mem::take(&mut self.chain);
        unsafe {
            old.images.iter().for_each(|i| (self.vk.DestroyImageView)(self.device, i.1, null()));
            old.done.iter().for_each(|s| (self.vk.DestroySemaphore)(self.device, *s, null()));
            (self.vk.DestroySwapchainKHR)(self.device, old.chain, null());
        }
        self.chain.stale = true;
        // it may just be changing its size
        if r < 0 {
            return false;
        }
        let l: Vec<u64> = all(|n, p| unsafe { (self.vk.GetSwapchainImagesKHR)(self.device, chain, n, p) });
        let done = l.iter().map(|_| {
            let mut s = 0;
            must(unsafe { (self.vk.CreateSemaphore)(self.device, &SemaphoreCreateInfo::default(), null(), &mut s) }, "make a signal");
            s
        }).collect();
        self.chain = Chain { chain, layout: vec![IMAGE_LAYOUT_UNDEFINED; l.len()], images: l.iter().map(|i| (*i, self.view(*i, f, IMAGE_ASPECT_COLOR_BIT, 1))).collect(), done, size: (e.width, e.height), now: None, stale: false };
        self.linked = Some(std::time::Instant::now());
        true
    }
    /// Sees to it that there is a picture of the window to draw in. There is none while it is made small.
    fn window(&mut self) -> bool {
        for _ in 0..3 {
            if self.chain.now.is_some() {
                return true;
            }
            if self.chain.stale && !self.link() {
                return false;
            }
            let mut i = 0;
            match unsafe { (self.vk.AcquireNextImageKHR)(self.device, self.chain.chain, u64::MAX, self.slots[self.slot].ready, 0, &mut i) } {
                ERROR_OUT_OF_DATE_KHR => self.chain.stale = true,
                r => {
                    must(r, "get the next picture of the window");
                    self.chain.stale |= r == SUBOPTIMAL_KHR && self.settled();
                    self.chain.layout[i as usize] = IMAGE_LAYOUT_UNDEFINED;
                    self.chain.now = Some(i);
                    self.waited = false;
                }
            }
        }
        self.chain.now.is_some()
    }

    // ---------- drawing ----------
    fn turn_to(&mut self, g: Goal) {
        if self.goal == g {
            return;
        }
        // something that was only wiped has been wiped as well
        if self.wipe != [false; 2] {
            self.begin();
        }
        self.rest();
        self.relieve();
        self.goal = g;
    }
    fn rest(&mut self) {
        if std::mem::take(&mut self.drawing) {
            unsafe { (self.vk.CmdEndRendering)(self.list) };
        }
    }
    fn formats(&self) -> ([u32; 2], u32, usize) {
        match &self.goal {
            Goal::Window => ([self.format, 0], 0, 1),
            Goal::Off(c, d) => {
                let of = |i: &u32| self.images[*i as usize].as_ref().unwrap().format;
                (std::array::from_fn(|i| c.get(i).map_or(0, of)), d.as_ref().map_or(0, of), c.len())
            }
        }
    }
    /// Begins to draw in what is to be drawn in. Gives whether there is anything.
    fn begin(&mut self) -> bool {
        if self.drawing {
            return true;
        }
        if self.goal == Goal::Window && !self.window() {
            self.wipe = [false; 2];
            return false;
        }
        let list = self.list;
        let colour = ClearValue { color: ClearColorValue { float32: self.state.clear } };
        let far = ClearValue { depthStencil: ClearDepthStencilValue { depth: 1.0, stencil: 0 } };
        let part = |view: u64, layout: u32, wipe: bool, fresh: bool, v: ClearValue| RenderingAttachmentInfo { imageView: view, imageLayout: layout, loadOp: if wipe { ATTACHMENT_LOAD_OP_CLEAR } else if fresh { ATTACHMENT_LOAD_OP_DONT_CARE } else { ATTACHMENT_LOAD_OP_LOAD }, storeOp: ATTACHMENT_STORE_OP_STORE, clearValue: v, ..Default::default() };
        let mut colours = Vec::new();
        let mut depth = None;
        let size = match self.goal.clone() {
            Goal::Window => {
                let i = self.chain.now.unwrap() as usize;
                let (image, view) = self.chain.images[i];
                let old = self.chain.layout[i];
                self.change(list, image, self.format, old, IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, (0, 1));
                self.chain.layout[i] = IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL;
                // what stood there is from another picture, or from nowhere
                colours.push(part(view, IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL, self.wipe[0] || old == IMAGE_LAYOUT_UNDEFINED, false, colour));
                self.chain.size
            }
            Goal::Off(l, d) => {
                let mut size = (1, 1);
                for (t, deep) in l.iter().map(|t| (*t, false)).chain(d.map(|t| (t, true))) {
                    let wipe = self.wipe[deep as usize];
                    let to = if deep { IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL } else { IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL };
                    let q = self.images[t as usize].as_mut().unwrap();
                    let old = std::mem::replace(&mut q.layout, to);
                    let (image, format, view) = (q.image, q.format, q.view);
                    size = q.size;
                    self.change(list, image, format, old, to, (0, 1));
                    let p = part(view, to, wipe, old == IMAGE_LAYOUT_UNDEFINED, if deep { far } else { colour });
                    if deep { depth = Some(p) } else { colours.push(p) }
                }
                size
            }
        };
        let info = RenderingInfo { renderArea: Rect2D { extent: Extent2D { width: size.0, height: size.1 }, ..Default::default() }, layerCount: 1, colorAttachmentCount: colours.len() as u32, pColorAttachments: colours.as_ptr(), pDepthAttachment: depth.as_ref().map_or(null(), |d| d), ..Default::default() };
        unsafe { (self.vk.CmdBeginRendering)(list, &info) };
        self.wipe = [false; 2];
        self.drawing = true;
        true
    }
    fn clear(&mut self, colour: bool, depth: bool) {
        let depth = depth && matches!(self.goal, Goal::Off(_, Some(_)));
        if !self.drawing {
            self.wipe = [self.wipe[0] | colour, self.wipe[1] | depth];
            return;
        }
        let (_, _, n) = self.formats();
        let mut l: Vec<ClearAttachment> = (0..if colour { n } else { 0 }).map(|i| ClearAttachment { aspectMask: IMAGE_ASPECT_COLOR_BIT, colorAttachment: i as u32, clearValue: ClearValue { color: ClearColorValue { float32: self.state.clear } } }).collect();
        if depth {
            l.push(ClearAttachment { aspectMask: IMAGE_ASPECT_DEPTH_BIT, clearValue: ClearValue { depthStencil: ClearDepthStencilValue { depth: 1.0, stencil: 0 } }, ..Default::default() });
        }
        let size = self.goal_size();
        let r = ClearRect { rect: Rect2D { extent: Extent2D { width: size.0, height: size.1 }, ..Default::default() }, layerCount: 1, ..Default::default() };
        unsafe { (self.vk.CmdClearAttachments)(self.list, l.len() as u32, l.as_ptr(), 1, &r) };
    }
    fn goal_size(&self) -> (u32, u32) {
        match &self.goal {
            Goal::Window => self.chain.size,
            Goal::Off(c, d) => self.images[*c.first().or(d.as_ref()).unwrap() as usize].as_ref().unwrap().size,
        }
    }
    fn cut(&mut self, c: Cut) -> u32 {
        self.cuts.iter().position(|q| *q == c).unwrap_or_else(|| {
            self.cuts.push(c);
            self.cuts.len() - 1
        }) as u32
    }
    fn pipeline(&mut self, k: Key, layers: usize) -> u64 {
        if let Some(p) = self.pipelines.get(&k) {
            return *p;
        }
        let p = self.programs[k.program as usize].as_ref().unwrap();
        let cut = &self.cuts[k.cut as usize];
        let entries: Vec<SpecializationMapEntry> = (0..p.halves[1].constants.len() as u32).map(|i| SpecializationMapEntry { constantID: i, offset: i * 4, size: 4 }).collect();
        let level = SpecializationInfo { mapEntryCount: entries.len() as u32, pMapEntries: entries.as_ptr(), dataSize: entries.len() * 4, pData: p.halves[1].constants.as_ptr().cast() };
        let stage = |i: usize| PipelineShaderStageCreateInfo { stage: if i == 0 { SHADER_STAGE_VERTEX_BIT } else { SHADER_STAGE_FRAGMENT_BIT }, module: p.modules[i], pName: c"main".as_ptr(), pSpecializationInfo: if i == 0 { null() } else { &level }, ..Default::default() };
        let stages = [stage(0), stage(1)];
        // where each number in a vertex lies. What a shader wants and a mesh does not have is nought
        let mut attrs = Vec::new();
        for (binding, l) in [(0, &cut.attrs), (1, &cut.each)] {
            let mut offset = 0;
            for a in l {
                let (location, format, n) = match *a {
                    Attr::F32(i, n) => (i, [FORMAT_R32_SFLOAT, FORMAT_R32G32_SFLOAT, FORMAT_R32G32B32_SFLOAT, FORMAT_R32G32B32A32_SFLOAT][n as usize - 1], n * 4),
                    Attr::I8n(i, 4) => (i, FORMAT_R8G8B8A8_SNORM, 4),
                    Attr::U8n(i, 4) => (i, FORMAT_R8G8B8A8_UNORM, 4),
                    Attr::U8(i, 4) => (i, FORMAT_R8G8B8A8_UINT, 4),
                    Attr::I16n(i, 2) => (i, FORMAT_R16G16_SNORM, 4),
                    a => panic!("Vulkan has nothing for {a:?}"),
                };
                if p.halves[0].inputs.iter().any(|i| i.location == location) {
                    attrs.push(VertexInputAttributeDescription { location, binding, format, offset });
                }
                offset += n as u32;
            }
        }
        for i in &p.halves[0].inputs {
            if !attrs.iter().any(|a| a.location == i.location) {
                attrs.push(VertexInputAttributeDescription { location: i.location, binding: 2, format: if i.whole { FORMAT_R8G8B8A8_UINT } else { FORMAT_R32G32B32A32_SFLOAT }, offset: 0 });
            }
        }
        let binding = |binding, stride: usize, rate| VertexInputBindingDescription { binding, stride: stride as u32, inputRate: rate };
        let bindings: Vec<_> = [binding(0, cut.stride, VERTEX_INPUT_RATE_VERTEX), binding(1, cut.step, VERTEX_INPUT_RATE_INSTANCE), binding(2, 0, VERTEX_INPUT_RATE_VERTEX)].into_iter().filter(|b| attrs.iter().any(|a| a.binding == b.binding)).collect();
        let input = PipelineVertexInputStateCreateInfo { vertexBindingDescriptionCount: bindings.len() as u32, pVertexBindingDescriptions: bindings.as_ptr(), vertexAttributeDescriptionCount: attrs.len() as u32, pVertexAttributeDescriptions: attrs.as_ptr(), ..Default::default() };
        let shape = PipelineInputAssemblyStateCreateInfo { topology: PRIMITIVE_TOPOLOGY_TRIANGLE_LIST, ..Default::default() };
        let view = PipelineViewportStateCreateInfo { viewportCount: 1, scissorCount: 1, ..Default::default() };
        let raster = PipelineRasterizationStateCreateInfo { lineWidth: 1.0, ..Default::default() };
        let many = PipelineMultisampleStateCreateInfo { rasterizationSamples: SAMPLE_COUNT_1_BIT, ..Default::default() };
        let depth = PipelineDepthStencilStateCreateInfo { depthCompareOp: COMPARE_OP_LESS_OR_EQUAL, ..Default::default() };
        let mix = k.blend.unwrap_or_default();
        let paints: Vec<_> = (0..layers).map(|i| PipelineColorBlendAttachmentState { blendEnable: k.blend.is_some() as u32, srcColorBlendFactor: mix[0], dstColorBlendFactor: mix[1], srcAlphaBlendFactor: mix[2], dstAlphaBlendFactor: mix[3], colorWriteMask: k.masks[i] as u32, ..Default::default() }).collect();
        let blend = PipelineColorBlendStateCreateInfo { attachmentCount: layers as u32, pAttachments: paints.as_ptr(), ..Default::default() };
        let said = [DYNAMIC_STATE_VIEWPORT, DYNAMIC_STATE_SCISSOR, DYNAMIC_STATE_DEPTH_BIAS, DYNAMIC_STATE_CULL_MODE, DYNAMIC_STATE_FRONT_FACE, DYNAMIC_STATE_DEPTH_TEST_ENABLE, DYNAMIC_STATE_DEPTH_WRITE_ENABLE, DYNAMIC_STATE_DEPTH_BIAS_ENABLE];
        let dynamic = PipelineDynamicStateCreateInfo { dynamicStateCount: said.len() as u32, pDynamicStates: said.as_ptr(), ..Default::default() };
        let into = PipelineRenderingCreateInfo { colorAttachmentCount: layers as u32, pColorAttachmentFormats: k.colours.as_ptr(), depthAttachmentFormat: k.depth, ..Default::default() };
        let info = GraphicsPipelineCreateInfo {
            pNext: (&raw const into).cast(), stageCount: 2, pStages: stages.as_ptr(), pVertexInputState: &input, pInputAssemblyState: &shape, pViewportState: &view, pRasterizationState: &raster, pMultisampleState: &many,
            pDepthStencilState: &depth, pColorBlendState: &blend, pDynamicState: &dynamic, layout: self.layout, basePipelineIndex: -1, ..Default::default()
        };
        let mut l = 0;
        must(unsafe { (self.vk.CreateGraphicsPipelines)(self.device, self.cache, 1, &info, null(), &mut l) }, "make a pipeline");
        self.pipelines.insert(k, l);
        l
    }
    /// The pictures and the numbers as one set. The same ones are used again within a picture.
    fn set_of(&mut self, pictures: [(u64, u64); PICTURES], buffers: [u64; 2]) -> u64 {
        if let Some(s) = self.slots[self.slot].sets.get(&(pictures, buffers)) {
            return *s;
        }
        const EACH: u32 = 512;
        let s = &mut self.slots[self.slot];
        let mut set = 0;
        loop {
            if s.pool_at == s.pools.len() {
                let sizes = [DescriptorPoolSize { type_: DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC, descriptorCount: EACH * 2 }, DescriptorPoolSize { type_: DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, descriptorCount: EACH * PICTURES as u32 }];
                let mut p = 0;
                must(unsafe { (self.vk.CreateDescriptorPool)(self.device, &DescriptorPoolCreateInfo { maxSets: EACH, poolSizeCount: 2, pPoolSizes: sizes.as_ptr(), ..Default::default() }, null(), &mut p) }, "make room for sets");
                s.pools.push(p);
            }
            let info = DescriptorSetAllocateInfo { descriptorPool: s.pools[s.pool_at], descriptorSetCount: 1, pSetLayouts: &self.sets, ..Default::default() };
            if unsafe { (self.vk.AllocateDescriptorSets)(self.device, &info, &mut set) } >= 0 {
                break;
            }
            s.pool_at += 1;
        }
        let numbers = buffers.map(|buffer| DescriptorBufferInfo { buffer, offset: 0, range: BLOCK as u64 });
        let seen = pictures.map(|(sampler, view)| DescriptorImageInfo { sampler, imageView: view, imageLayout: IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL });
        let writes = [
            WriteDescriptorSet { dstSet: set, dstBinding: 0, descriptorCount: 1, descriptorType: DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC, pBufferInfo: &numbers[0], ..Default::default() },
            WriteDescriptorSet { dstSet: set, dstBinding: 1, descriptorCount: 1, descriptorType: DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC, pBufferInfo: &numbers[1], ..Default::default() },
            // four places after each other with one in each can be written as one
            WriteDescriptorSet { dstSet: set, dstBinding: 2, descriptorCount: PICTURES as u32, descriptorType: DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, pImageInfo: seen.as_ptr(), ..Default::default() },
        ];
        unsafe { (self.vk.UpdateDescriptorSets)(self.device, 3, writes.as_ptr(), 0, null()) };
        self.slots[self.slot].sets.insert((pictures, buffers), set);
        set
    }
    fn draw(&mut self, m: &Mesh, first: u32, n: u32, instances: u32) {
        // never more than there is
        let there = ((m.idx.len / 4) as u32).saturating_sub(first);
        debug_assert!(n <= there, "{n} corners from {first} on are drawn, and there are {there}");
        assert!(!self.strict || n <= there, "{n} corners from {first} on are drawn, and there are {there}");
        let n = n.min(there);
        if n == 0 || instances == 0 {
            return;
        }
        let id = self.program;
        assert_ne!(id, NOTHING, "nothing has been said about how to draw");
        // the pictures it looks at, which must not be drawn in any more
        let p = self.programs[id as usize].as_ref().unwrap();
        let mut looks = [self.blank[0]; PICTURES];
        for (i, ((_, unit), (_, deep))) in p.units.iter().zip(&p.halves[1].pictures).enumerate() {
            let t = self.units[*unit as usize];
            // one that is drawn in may still lie there from the picture before, for a shader that does not care
            let fits = t != NOTHING && !self.goal.has(t) && self.images[t as usize].as_ref().is_some_and(|q| q.layout != IMAGE_LAYOUT_UNDEFINED && (!deep || q.format == FORMAT_D32_SFLOAT));
            looks[i] = if fits { t } else { self.blank[*deep as usize] };
        }
        for t in looks {
            let q = self.images[t as usize].as_ref().unwrap();
            if q.layout != IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL {
                let (image, format, old) = (q.image, q.format, q.layout);
                self.rest();
                self.change(self.list, image, format, old, IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL, (0, 1));
                self.images[t as usize].as_mut().unwrap().layout = IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL;
            }
        }
        if !self.begin() {
            return;
        }
        let (colours, depth, layers) = self.formats();
        let s = &self.state;
        let key = Key { program: id, cut: m.cut, colours, depth, blend: s.blend.then_some(s.mix), masks: if layers > 1 { s.masks } else { [s.masks[0], 0] } };
        let pipeline = self.pipeline(key, layers);
        let list = self.list;
        if self.said.pipeline != pipeline {
            unsafe { (self.vk.CmdBindPipeline)(list, PIPELINE_BIND_POINT_GRAPHICS, pipeline) };
            if self.trail {
                let (w, h) = self.goal_size();
                let into = match &self.goal { Goal::Window => "the window".into(), Goal::Off(c, d) => format!("{} pictures{}", c.len(), if d.is_some() { " with depth" } else { "" }) };
                fault::step(list, format!("{} into {into}, {w} by {h}", self.programs[id as usize].as_ref().unwrap().name));
            }
            self.said.pipeline = pipeline;
        }
        // what it has been told
        let align = self.limits.minUniformBufferOffsetAlignment.max(16);
        let mut told = [(0u64, 0u32); 2];
        for i in 0..2 {
            let p = self.programs[id as usize].as_mut().unwrap();
            told[i] = match p.sent[i] {
                Some((b, at)) => (b as u64, at),
                None => {
                    let d = std::mem::take(&mut p.told[i]);
                    let (b, at) = self.jot(&d, align);
                    let p = self.programs[id as usize].as_mut().unwrap();
                    p.told[i] = d;
                    p.sent[i] = Some((b as usize, at as u32));
                    (b, at as u32)
                }
            };
        }
        let pictures = looks.map(|t| {
            let q = self.images[t as usize].as_ref().unwrap();
            (q.sampler, q.view)
        });
        let set = self.set_of(pictures, [told[0].0, told[1].0]);
        let offsets = [told[0].1, told[1].1];
        if self.said.set != (set, offsets) {
            unsafe { (self.vk.CmdBindDescriptorSets)(list, PIPELINE_BIND_POINT_GRAPHICS, self.layout, 0, 1, &set, 2, offsets.as_ptr()) };
            self.said.set = (set, offsets);
        }
        self.say(list);
        unsafe {
            let (vb, vo) = self.at(m.verts);
            let (ib, io) = self.at(m.idx);
            let (zb, zo) = self.at(self.zero);
            let i = if self.instances.0 == 0 { (zb, zo) } else { self.instances };
            (self.vk.CmdBindVertexBuffers)(list, 0, 3, [vb, i.0, zb].as_ptr(), [vo, i.1, zo].as_ptr());
            (self.vk.CmdBindIndexBuffer)(list, ib, io, INDEX_TYPE_UINT32);
            (self.vk.CmdDrawIndexed)(list, n, instances, first, 0, 0);
        }
    }
    /// Says what is not part of a pipeline, if it is not as it was.
    fn say(&mut self, list: Handle) {
        let window = self.goal == Goal::Window;
        let (w, h) = self.goal_size();
        let s = &self.state;
        let cut = if s.scissor { s.cut } else { [0, 0, w as i32, h as i32] };
        // from below, or from above
        let (x0, x1) = (cut[0].clamp(0, w as i32), (cut[0] + cut[2]).clamp(0, w as i32));
        let (y0, y1) = (cut[1].clamp(0, h as i32), (cut[1] + cut[3]).clamp(0, h as i32));
        let top = if window { h as i32 - y1 } else { y0 };
        let cut = [x0, top, (x1 - x0).max(0), (y1 - y0).max(0)];
        let view = Some((s.view, window, cut));
        if self.said.view != view {
            let [x, y, vw, vh] = s.view.map(|v| v as f32);
            let v = if window { Viewport { x, y: h as f32 - y, width: vw, height: -vh, minDepth: 0., maxDepth: 1. } } else { Viewport { x, y, width: vw, height: vh, minDepth: 0., maxDepth: 1. } };
            let r = Rect2D { offset: Offset2D { x: cut[0], y: cut[1] }, extent: Extent2D { width: cut[2] as u32, height: cut[3] as u32 } };
            unsafe {
                (self.vk.CmdSetViewport)(list, 0, 1, &v);
                (self.vk.CmdSetScissor)(list, 0, 1, &r);
                // seen from below everything turns the other way
                (self.vk.CmdSetFrontFace)(list, if window { FRONT_FACE_COUNTER_CLOCKWISE } else { FRONT_FACE_CLOCKWISE });
            }
            self.said.view = view;
        }
        let depth = Some((s.depth, s.write));
        if self.said.depth != depth {
            unsafe {
                (self.vk.CmdSetDepthTestEnable)(list, s.depth as u32);
                (self.vk.CmdSetDepthWriteEnable)(list, (s.depth && s.write) as u32);
            }
            self.said.depth = depth;
        }
        if self.said.cull != Some(s.cull) {
            unsafe { (self.vk.CmdSetCullMode)(list, if s.cull { CULL_MODE_BACK_BIT } else { CULL_MODE_NONE }) };
            self.said.cull = Some(s.cull);
        }
        let bias = Some(s.offset.then_some(s.bias.map(f32::to_bits)));
        if self.said.bias != bias {
            unsafe {
                (self.vk.CmdSetDepthBiasEnable)(list, s.offset as u32);
                let b = if s.offset { s.bias } else { [0.; 2] };
                (self.vk.CmdSetDepthBias)(list, b[1], 0., b[0]);
            }
            self.said.bias = bias;
        }
    }
    /// Only for tests and pictures: everything stops until it is there.
    fn capture(&mut self, w: u32, h: u32) -> Vec<u8> {
        self.turn_to(Goal::Window);
        if !self.begin() {
            return vec![0; (w * h * 3) as usize];
        }
        self.rest();
        let i = self.chain.now.unwrap() as usize;
        let (sw, sh) = self.chain.size;
        let image = self.chain.images[i].0;
        self.change(self.list, image, self.format, self.chain.layout[i], IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, (0, 1));
        self.chain.layout[i] = IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL;
        let (b, m, map) = self.buffer(sw as u64 * sh as u64 * 4, true);
        let c = BufferImageCopy { imageSubresource: ImageSubresourceLayers { aspectMask: IMAGE_ASPECT_COLOR_BIT, layerCount: 1, ..Default::default() }, imageExtent: Extent3D { width: sw, height: sh, depth: 1 }, ..Default::default() };
        unsafe { (self.vk.CmdCopyImageToBuffer)(self.list, image, IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, b, 1, &c) };
        self.hand_over(false);
        must(unsafe { (self.vk.DeviceWaitIdle)(self.device) }, "wait");
        let px = unsafe { std::slice::from_raw_parts(map, (sw * sh * 4) as usize) };
        let blue_first = self.format == FORMAT_B8G8R8A8_UNORM;
        let mut out = Vec::with_capacity((w * h * 3) as usize);
        for y in 0..h {
            for x in 0..w {
                let p = if x < sw && y < sh { &px[((y * sw + x) * 4) as usize..][..3] } else { &[0; 3] };
                out.extend(if blue_first { [p[2], p[1], p[0]] } else { [p[0], p[1], p[2]] });
            }
        }
        unsafe {
            (self.vk.DestroyBuffer)(self.device, b, null());
            (self.vk.FreeMemory)(self.device, m, null());
        }
        self.before = self.new_list();
        self.list = self.new_list();
        self.said = Said::default();
        out
    }
}
fn aspect(format: u32) -> u32 {
    if format == FORMAT_D32_SFLOAT { IMAGE_ASPECT_DEPTH_BIT } else { IMAGE_ASPECT_COLOR_BIT }
}
