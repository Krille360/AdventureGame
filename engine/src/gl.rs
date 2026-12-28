//! What draws: Vulkan, with everything worked out beforehand. The rest of the engine asks for it in a few simple words
//! (a program, a mesh, a picture, draw), and knows nothing of pipelines and memory. The shaders are written in GLSL and
//! translated beforehand: see `vulkan::spirv`.
//!
//! A program that shows nothing, such as the server, says so with `blind`. Then nothing is made here at all, no driver is
//! needed, and everything one asks for is an empty shell.

pub mod vulkan;
use crate::math::{Mat4, Vec3};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static BLIND: AtomicBool = AtomicBool::new(false);
/// For a program that shows nothing. Whoever makes something large only to have it drawn asks `is_blind` first.
pub fn blind() {
    BLIND.store(true, Ordering::Relaxed);
}
/// Whether nobody will ever see what is made here.
pub fn is_blind() -> bool {
    BLIND.load(Ordering::Relaxed)
}
macro_rules! words {
    ($($(#[$doc:meta])* $f:ident($($p:ident: $t:ty),*) $(-> $r:ty = $nothing:expr)?;)*) => {
        $($(#[$doc])* #[inline] pub fn $f($($p: $t),*) $(-> $r)? { if is_blind() { $($nothing)? } else { vulkan::$f($($p),*) } })*
    };
}
words! {
    enable(what: u32);
    disable(what: u32);
    scissor(x: i32, y: i32, w: i32, h: i32);
    clear(what: u32);
    clear_color(r: f32, g: f32, b: f32, a: f32);
    depth_mask(on: u8);
    blend_func(a: u32, b: u32);
    blend_separate(a: u32, b: u32, c: u32, d: u32);
    polygon_offset(f: f32, u: f32);
    color_mask_i(i: u32, r: u8, g: u8, b: u8, a: u8);
    /// Whatever is drawn next goes to the window.
    screen(w: u32, h: u32);
    /// Only a part of the window, counted from its left edge.
    screen_part(x: u32, w: u32, h: u32);
    /// Reads the window as rows of RGB from the top down.
    capture(w: u32, h: u32) -> Vec<u8> = Vec::new();
    /// What draws: what it is and which version it speaks.
    driver() -> String = "nothing".into();
    /// How long the card worked at the last picture that it is done with, from the first order to the last, in
    /// milliseconds. Nothing where it does not say.
    took() -> Option<f32> = None;
    /// How much memory there is on the card and how much of it is taken, in megabytes, where the driver tells.
    memory() -> Option<(u32, u32)> = None;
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

pub struct Program(Option<vulkan::Program>);
impl Program {
    pub fn new(name: &str, vertex: &str, fragment: &str) -> Program {
        note(3, 1);
        Program((!is_blind()).then(|| vulkan::Program::new(name, vertex, fragment)))
    }
    pub fn bind(&self) -> &Program {
        if let Some(p) = &self.0 { p.bind() }
        self
    }
    pub fn int(&self, n: &str, v: i32) -> &Program {
        if let Some(p) = &self.0 { p.int(n, v) }
        self
    }
    fn floats(&self, n: &str, v: &[f32]) -> &Program {
        if let Some(p) = &self.0 { p.floats(n, v) }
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
        if let Some(p) = &self.0 { p.fours(n, v) }
        self
    }
    pub fn mat(&self, n: &str, m: &Mat4) -> &Program {
        self.mats(n, std::slice::from_ref(m))
    }
    pub fn mats(&self, n: &str, m: &[Mat4]) -> &Program {
        if let Some(p) = &self.0 { p.mats(n, m) }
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
    side: Option<vulkan::Mesh>,
}
impl Mesh {
    pub fn new<V: Copy>(verts: &[V], idx: &[u32], attrs: &[Attr]) -> Mesh {
        note(2, (std::mem::size_of_val(verts) + std::mem::size_of_val(idx)) as u64);
        Mesh { count: idx.len(), side: (!is_blind()).then(|| vulkan::Mesh::new(verts, idx, attrs)) }
    }
    /// Adds a second buffer that steps once per instance.
    pub fn instanced<I: Copy>(mut self, attrs: &[Attr]) -> Mesh {
        if let Some(m) = &mut self.side { m.instanced::<I>(attrs) }
        self
    }
    /// Replaces the vertices, for things that change shape every frame.
    pub fn refill<V: Copy>(&mut self, verts: &[V], idx: Option<&[u32]>) {
        if let Some(m) = &mut self.side { m.refill(verts, idx) }
        self.count = idx.map_or(self.count, <[u32]>::len);
    }
    pub fn draw(&self) {
        self.draw_part(0, self.count as u32);
    }
    pub fn draw_part(&self, first: u32, n: u32) {
        if n > 0 {
            note(0, 1);
            note(1, n as u64 / 3);
            if let Some(m) = &self.side { m.draw(first, n) }
        }
    }
    /// The instances for the next `draw_many`. They are not kept until the next picture.
    pub fn fill_instances<I: Copy>(&self, inst: &[I]) {
        if let Some(m) = &self.side { m.fill_instances(inst) }
    }
    pub fn draw_many(&self, n: usize) {
        if n > 0 && self.count > 0 {
            note(0, 1);
            note(1, (self.count / 3 * n) as u64);
            if let Some(m) = &self.side { m.draw_many(self.count as u32, n as u32) }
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
    side: Option<vulkan::Texture>,
}
impl Texture {
    pub fn new(w: u32, h: u32, kind: Kind, data: Option<&[u8]>, smooth: bool, mips: bool) -> Texture {
        // the driver reads all of it, whatever it was given
        assert!(data.is_none_or(|d| d.len() >= (w * h) as usize * kind.size()), "a picture of {w} by {h} has too few points");
        note(2, data.map_or(0, |d| d.len()) as u64);
        Texture { w, h, side: (!is_blind()).then(|| vulkan::Texture::new(w, h, kind, data, smooth, mips)) }
    }
    /// Lets the card compare depths itself, which gives soft shadow edges for free.
    pub fn compare(self) -> Texture {
        if let Some(t) = &self.side { t.compare() }
        self
    }
    pub fn patch(&self, x: u32, y: u32, w: u32, h: u32, data: &[u8]) {
        if let Some(t) = &self.side { t.patch(x, y, w, h, data) }
    }
    pub fn bind(&self, unit: u32) {
        if let Some(t) = &self.side { t.bind(unit) }
    }
}

/// A picture to draw into: some colour layers and perhaps a depth layer.
pub struct Target {
    // goes before the layers it is made of
    side: Option<vulkan::Target>,
    pub colour: Vec<Texture>,
    pub depth: Option<Texture>,
    pub w: u32,
    pub h: u32,
}
impl Target {
    pub fn new(colour: Vec<Texture>, depth: Option<Texture>) -> Target {
        let (w, h) = colour.first().or(depth.as_ref()).map(|t| (t.w, t.h)).unwrap();
        let of = |t: &Texture| t.side.as_ref().map(vulkan::Texture::id);
        let side = (!is_blind()).then(|| vulkan::Target::new(colour.iter().filter_map(of).collect(), depth.as_ref().and_then(of)));
        Target { side, colour, depth, w, h }
    }
    pub fn bind(&self) {
        if let Some(t) = &self.side { t.bind(self.w, self.h) }
    }
    /// Takes the first colour layer out and throws the rest away.
    pub fn into_colour(mut self) -> Texture {
        self.colour.remove(0)
    }
}
