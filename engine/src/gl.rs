//! What draws. The rest of the engine speaks to it the way one speaks to OpenGL 3.3, and one of two answers: OpenGL
//! itself, or Vulkan, which has all of it worked out beforehand and does not guess. Which one it is is decided once,
//! when the window opens.

mod open;
pub mod vulkan;
use crate::math::{Mat4, Vec3};
pub use open::{blind, is_blind, load};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static VULKAN: AtomicBool = AtomicBool::new(false);
pub fn is_vulkan() -> bool {
    VULKAN.load(Ordering::Relaxed)
}
macro_rules! either {
    ($($(#[$doc:meta])* $f:ident($($p:ident: $t:ty),*) $(-> $r:ty)?;)*) => {
        $($(#[$doc])* #[inline] pub fn $f($($p: $t),*) $(-> $r)? { if is_vulkan() { vulkan::$f($($p),*) } else { open::$f($($p),*) } })*
    };
}
either! {
    enable(what: u32);
    disable(what: u32);
    scissor(x: i32, y: i32, w: i32, h: i32);
    clear(what: u32);
    clear_color(r: f32, g: f32, b: f32, a: f32);
    depth_mask(on: u8);
    depth_func(f: u32);
    blend_func(a: u32, b: u32);
    blend_separate(a: u32, b: u32, c: u32, d: u32);
    polygon_offset(f: f32, u: f32);
    color_mask_i(i: u32, r: u8, g: u8, b: u8, a: u8);
    /// Whatever is drawn next goes to the window.
    screen(w: u32, h: u32);
    /// Only a part of the window, counted from its left edge.
    screen_part(x: u32, w: u32, h: u32);
    /// Reads the window as rows of RGB from the top down.
    capture(w: u32, h: u32) -> Vec<u8>;
    /// What draws: who made it, what it is and which version it speaks.
    driver() -> String;
    /// How long the card works at a picture is measured from the one to the other.
    clock_on();
    clock_off();
    /// How long it took for the last picture that it is done with, in milliseconds. Nothing where it does not say.
    took() -> Option<f32>;
    /// How much memory there is on the card and how much of it is taken, in megabytes, where the driver tells.
    memory() -> Option<(u32, u32)>;
}
/// What has been asked of the card since the last time somebody wanted to know.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Tally {
    pub draws: u32,
    pub triangles: u32,
    /// Megabytes of shapes and pictures that were sent there.
    pub sent: f32,
    /// Programs that had to be made ready.
    pub programs: u32,
}
static ASKED: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
fn note(i: usize, n: u64) {
    ASKED[i].fetch_add(n, Ordering::Relaxed);
}
pub fn tally() -> Tally {
    let [a, b, c, d] = [0, 1, 2, 3].map(|i: usize| ASKED[i].swap(0, Ordering::Relaxed));
    Tally { draws: a as u32, triangles: b as u32, sent: c as f32 / 1048576.0, programs: d as u32 }
}
pub const DEPTH_TEST: u32 = 0x0B71;
pub const CULL: u32 = 0x0B44;
pub const BLEND: u32 = 0x0BE2;
pub const SCISSOR: u32 = 0x0C11;
pub const OFFSET: u32 = 0x8037;

/// The same thing as one of the two has it.
enum Side<A, B> {
    Open(A),
    Vulkan(B),
}
macro_rules! side {
    ($s:expr, $p:pat => $e:expr) => {
        match $s {
            Side::Open($p) => $e,
            Side::Vulkan($p) => $e,
        }
    };
}
pub struct Program(Side<open::Program, vulkan::Program>);
impl Program {
    /// OpenGL translates the shaders itself. For Vulkan it has been done already: see `vulkan::spirv`.
    pub fn new(name: &str, vertex: &str, fragment: &str) -> Program {
        note(3, 1);
        Program(if is_vulkan() { Side::Vulkan(vulkan::Program::new(name, vertex, fragment)) } else { Side::Open(open::Program::new(name, vertex, fragment)) })
    }
    pub fn bind(&self) -> &Program {
        side!(&self.0, p => p.bind());
        self
    }
    pub fn int(&self, n: &str, v: i32) -> &Program {
        side!(&self.0, p => p.int(n, v));
        self
    }
    fn floats(&self, n: &str, v: &[f32]) -> &Program {
        side!(&self.0, p => p.floats(n, v));
        self
    }
    pub fn float(&self, n: &str, v: f32) -> &Program {
        self.floats(n, &[v])
    }
    pub fn vec2(&self, n: &str, a: f32, b: f32) -> &Program {
        self.floats(n, &[a, b])
    }
    pub fn vec3(&self, n: &str, v: Vec3) -> &Program {
        self.floats(n, &[v.x, v.y, v.z])
    }
    pub fn vec4(&self, n: &str, v: [f32; 4]) -> &Program {
        self.floats(n, &v)
    }
    pub fn vec4s(&self, n: &str, v: &[[f32; 4]]) -> &Program {
        side!(&self.0, p => p.fours(n, v));
        self
    }
    pub fn mat(&self, n: &str, m: &Mat4) -> &Program {
        self.mats(n, std::slice::from_ref(m))
    }
    pub fn mats(&self, n: &str, m: &[Mat4]) -> &Program {
        side!(&self.0, p => p.mats(n, m));
        self
    }
}

/// One attribute in a vertex: index, number of parts, and how they are stored.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Attr {
    F32(u32, i32),
    /// Signed bytes read as -1 to 1.
    I8n(u32, i32),
    /// Bytes read as 0 to 1.
    U8n(u32, i32),
    /// Bytes read as whole numbers.
    U8(u32, i32),
    /// Signed 16 bit numbers read as -1 to 1.
    I16n(u32, i32),
}
/// Vertices and indices on the graphics card, with optional instances.
pub struct Mesh {
    pub count: usize,
    side: Side<open::Mesh, vulkan::Mesh>,
}
impl Mesh {
    pub fn new<V: Copy>(verts: &[V], idx: &[u32], attrs: &[Attr]) -> Mesh {
        note(2, (std::mem::size_of_val(verts) + std::mem::size_of_val(idx)) as u64);
        Mesh { count: idx.len(), side: if is_vulkan() { Side::Vulkan(vulkan::Mesh::new(verts, idx, attrs)) } else { Side::Open(open::Mesh::new(verts, idx, attrs)) } }
    }
    /// Adds a second buffer that steps once per instance.
    pub fn instanced<I: Copy>(mut self, attrs: &[Attr]) -> Mesh {
        side!(&mut self.side, m => m.instanced::<I>(attrs));
        self
    }
    /// Replaces the vertices, for things that change shape every frame.
    pub fn refill<V: Copy>(&mut self, verts: &[V], idx: Option<&[u32]>) {
        side!(&mut self.side, m => m.refill(verts, idx));
        self.count = idx.map_or(self.count, <[u32]>::len);
    }
    pub fn draw(&self) {
        self.draw_part(0, self.count as u32);
    }
    pub fn draw_part(&self, first: u32, n: u32) {
        if n > 0 {
            note(0, 1);
            note(1, n as u64 / 3);
            side!(&self.side, m => m.draw(first, n));
        }
    }
    /// The instances for the next `draw_many`. They are not kept until the next picture.
    pub fn fill_instances<I: Copy>(&self, inst: &[I]) {
        side!(&self.side, m => m.fill_instances(inst));
    }
    pub fn draw_many(&self, n: usize) {
        if n > 0 && self.count > 0 {
            note(0, 1);
            note(1, (self.count / 3 * n) as u64);
            side!(&self.side, m => m.draw_many(self.count as u32, n as u32));
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Rgba8,
    R8,
    Rgba16f,
    Depth,
}
impl Kind {
    fn size(self) -> usize {
        match self {
            Kind::R8 => 1,
            Kind::Rgba8 | Kind::Depth => 4,
            Kind::Rgba16f => 8,
        }
    }
}
pub struct Texture {
    pub w: u32,
    pub h: u32,
    side: Side<open::Texture, vulkan::Texture>,
}
impl Texture {
    pub fn new(w: u32, h: u32, kind: Kind, data: Option<&[u8]>, smooth: bool, mips: bool) -> Texture {
        // the driver reads all of it, whatever it was given
        assert!(data.is_none_or(|d| d.len() >= (w * h) as usize * kind.size()), "a picture of {w} by {h} has too few points");
        note(2, data.map_or(0, |d| d.len()) as u64);
        Texture { w, h, side: if is_vulkan() { Side::Vulkan(vulkan::Texture::new(w, h, kind, data, smooth, mips)) } else { Side::Open(open::Texture::new(w, h, kind, data, smooth, mips)) } }
    }
    /// Lets the card compare depths itself, which gives soft shadow edges for free.
    pub fn compare(self) -> Texture {
        side!(&self.side, t => t.compare());
        self
    }
    pub fn patch(&self, x: u32, y: u32, w: u32, h: u32, data: &[u8]) {
        side!(&self.side, t => t.patch(x, y, w, h, data));
    }
    pub fn bind(&self, unit: u32) {
        side!(&self.side, t => t.bind(unit));
    }
}

/// A picture to draw into: some colour layers and perhaps a depth layer.
pub struct Target {
    // goes before the layers it is made of
    side: Side<open::Target, vulkan::Target>,
    pub colour: Vec<Texture>,
    pub depth: Option<Texture>,
    pub w: u32,
    pub h: u32,
}
impl Target {
    pub fn new(colour: Vec<Texture>, depth: Option<Texture>) -> Target {
        let (w, h) = colour.first().or(depth.as_ref()).map(|t| (t.w, t.h)).unwrap();
        let side = if is_vulkan() {
            let of = |t: &Texture| if let Side::Vulkan(t) = &t.side { t.id() } else { unreachable!() };
            Side::Vulkan(vulkan::Target::new(colour.iter().map(of).collect(), depth.as_ref().map(of)))
        } else {
            fn of(t: &Texture) -> &open::Texture {
                if let Side::Open(t) = &t.side { t } else { unreachable!() }
            }
            Side::Open(open::Target::new(&colour.iter().map(of).collect::<Vec<_>>(), depth.as_ref().map(of)))
        };
        Target { side, colour, depth, w, h }
    }
    pub fn bind(&self) {
        side!(&self.side, t => t.bind(self.w, self.h));
    }
    /// Takes the first colour layer out and throws the rest away.
    pub fn into_colour(mut self) -> Texture {
        self.colour.remove(0)
    }
}
