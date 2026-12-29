//! Vertices and the tools that build models out of simple shapes.

use crate::gl::{self, Attr};
use crate::math::*;

/// What a surface is made of. The shader draws each in its own way.
pub mod mat {
    pub const PLAIN: u8 = 0;
    pub const SKIN: u8 = 1;
    pub const CLOTH: u8 = 2;
    pub const HAIR: u8 = 3;
    pub const METAL: u8 = 4;
    /// Dark by day, lit at night.
    pub const WINDOW: u8 = 5;
    pub const LEAVES: u8 = 6;
    pub const COBBLES: u8 = 7;
    pub const GROUND: u8 = 8;
    /// Ground in a town of the elves, the people of the coast and the beastfolk.
    pub const MOON: u8 = 16;
    pub const FLAG: u8 = 17;
    pub const CLAY: u8 = 18;
    /// Skin under a net of thin threads. The colour of the threads is packed into the coordinates that come along.
    pub const NET: u8 = 19;
    /// Skin under thin cloth, packed the same way.
    pub const SHEER: u8 = 25;
    /// Linen wound in turns, one step of the first coordinate for each.
    pub const WOUND: u8 = 26;
    pub const LACE: u8 = 27;
    /// Ribbed knitwear, by the same coordinates.
    pub const KNIT: u8 = 20;
    /// Fur, combed along the coordinates.
    pub const FUR: u8 = 21;
    /// Scales, laid along the coordinates.
    pub const SCALE: u8 = 22;
    /// Jelly that light shines into.
    pub const JELLY: u8 = 23;
    /// Hide with sweat on it.
    pub const SKIN2: u8 = 24;
    pub const WOOD: u8 = 9;
    pub const GLOW: u8 = 10;
    pub const ROOF: u8 = 11;
    pub const STONE: u8 = 12;
    /// Takes its colour from a picture, such as a painted sign.
    pub const PICTURE: u8 = 13;
    /// Falling water, seen through.
    pub const FLOW: u8 = 14;
    /// Water in a basin.
    pub const POOL: u8 = 15;
    /// Smooth skin of a fruit, waxed by nature.
    pub const FRUIT: u8 = 29;
    /// Skin with pores, as on an orange or a potato.
    pub const PEEL: u8 = 30;
    /// Wet scales and wet ice.
    pub const GILL: u8 = 31;
    /// Baked.
    pub const CRUST: u8 = 32;
    /// Fired clay under glass.
    pub const GLAZE: u8 = 33;
    /// The bark of a tree, furrowed upwards.
    pub const BARK: u8 = 34;
    /// A stone as it lies in the field.
    pub const ROCK: u8 = 35;
    /// The glass of a lamp out in the street, which is dark until evening.
    pub const LAMP: u8 = 36;
    /// Grows on the bed of a lake and goes to and fro with the water.
    pub const WEED: u8 = 37;
    /// A fish, which bends as it swims.
    pub const FISH: u8 = 38;
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Vert {
    pub pos: Vec3,
    /// The fourth number tells parts apart, so that a line is drawn between them.
    pub normal: [i8; 4],
    /// The fourth number is the material.
    pub colour: [u8; 4],
    /// Where on its own surface a place is, in 256ths of a metre: along the grain, and across. See [`on`].
    pub at: [i16; 2],
}
pub const STATIC: [Attr; 4] = [Attr::F32(0, 3), Attr::I8n(1, 4), Attr::U8n(2, 4), Attr::I16n(9, 2)];
/// A surface that has no measures of its own.
pub const NOWHERE: [i16; 2] = [i16::MIN, 0];
/// Boards lie side by side on this one, each 19 cm wide.
pub const BOARDS: f32 = 64.0;
/// Boards of a floor, which also end somewhere along their length.
pub const PLANKED: f32 = 110.0;
/// The end of a beam, where one sees its rings.
pub const SAWN: f32 = -64.0;
pub const BOARD: f32 = 0.19;
/// A place on a surface: metres along the grain, metres across, and what sort of surface it is.
pub fn on(u: f32, v: f32, sort: f32) -> [i16; 2] {
    let f = |v: f32| (v * 256.0).round().clamp(-32700.0, 32700.0) as i16;
    [f(u), f(v + sort)]
}

/// A place on the sawn end of a trunk, measured from near its heart.
pub fn ring(own: f32, x: f32, y: f32) -> [i16; 2] {
    on((own * 40.0).floor() + 0.5 + x + (own * 91.0).sin() * 0.04, y + (own * 57.0).cos() * 0.04, SAWN)
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct SkinVert {
    pub v: Vert,
    pub bones: [u8; 4],
    pub weights: [u8; 4],
    /// Place in the face picture. Outside 0 to 1 there is no face.
    pub uv: [f32; 2],
}
pub const SKINNED: [Attr; 7] = [Attr::F32(0, 3), Attr::I8n(1, 4), Attr::U8n(2, 4), Attr::I16n(9, 2), Attr::U8(3, 4), Attr::U8n(4, 4), Attr::F32(5, 2)];

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Inst {
    pub pos: Vec3,
    pub scale: f32,
    pub yaw: f32,
    pub tint: [u8; 4],
}
pub const INSTANCE: [Attr; 3] = [Attr::F32(6, 4), Attr::F32(8, 1), Attr::U8n(7, 4)];

pub fn pack(n: Vec3, part: u8) -> [i8; 4] {
    let f = |v: f32| (v * 127.0).round() as i8;
    [f(n.x), f(n.y), f(n.z), (part & 127) as i8]
}
pub fn vert(pos: Vec3, n: Vec3, c: Rgb, m: u8, part: u8) -> Vert {
    Vert { pos, normal: pack(n, part), colour: [c.0, c.1, c.2, m], at: NOWHERE }
}

#[derive(Default, Clone)]
pub struct Builder {
    pub verts: Vec<Vert>,
    pub idx: Vec<u32>,
    pub part: u8,
    stack: Vec<Mat4>,
    top: Mat4,
}
impl Builder {
    pub fn new() -> Builder {
        Builder { top: Mat4::ID, ..Default::default() }
    }
    pub fn push(&mut self, m: Mat4) -> &mut Self {
        self.stack.push(self.top);
        self.top = self.top * m;
        self
    }
    pub fn pop(&mut self) -> &mut Self {
        self.top = self.stack.pop().unwrap_or_default();
        self
    }
    /// Builds something in a frame of its own: moved, and turned around the upright axis.
    pub fn at(&mut self, p: Vec3, yaw: f32, f: impl FnOnce(&mut Builder)) -> &mut Self {
        self.push(Mat4::trs(p, Quat::axis(Vec3::Y, yaw), Vec3::ONE));
        f(self);
        self.pop()
    }
    /// The next shapes count as a new part, with a line around it.
    pub fn next(&mut self) -> &mut Self {
        self.part = (self.part + 37) & 127;
        self
    }
    fn vertex(&mut self, p: Vec3, n: Vec3, c: Rgb, m: u8) -> u32 {
        let v = vert(self.top.point(p), self.top.dir(n).norm(), c, m, self.part);
        self.verts.push(v);
        self.verts.len() as u32 - 1
    }
    pub fn quad(&mut self, p: [Vec3; 4], c: Rgb, m: u8) {
        let n = (p[1] - p[0]).cross(p[3] - p[0]).norm();
        let i: Vec<u32> = p.iter().map(|&q| self.vertex(q, n, c, m)).collect();
        self.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3]]);
    }
    pub fn tri(&mut self, p: [Vec3; 3], c: Rgb, m: u8) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).norm();
        for q in p {
            let i = self.vertex(q, n, c, m);
            self.idx.push(i);
        }
    }
    /// A box from its centre and full size, turned by Euler angles.
    pub fn block(&mut self, c: Vec3, s: Vec3, turn: Vec3, col: Rgb, m: u8) -> &mut Self {
        let own = (c.x * 12.9898 + c.y * 37.719 + c.z * 78.233 + s.x * 3.7).sin().abs() * 997.0;
        self.hewn(c, Quat::euler(turn), s, col, m, own.fract())
    }
    /// A box whose surfaces know their own measures, so that grain runs along a beam whichever way it lies.
    /// `own` is a number from 0 to 1 that makes this piece different from the next.
    pub fn hewn(&mut self, c: Vec3, q: Quat, s: Vec3, col: Rgb, m: u8, own: f32) -> &mut Self {
        self.sawn(c, q, s, col, m, own, 0.0)
    }
    /// The same with no face at one end of its first axis, where another one goes on: at `open`, which is 1 or -1.
    #[allow(clippy::too_many_arguments)]
    pub fn sawn(&mut self, c: Vec3, q: Quat, s: Vec3, col: Rgb, m: u8, own: f32, open: f32) -> &mut Self {
        let wood = m == mat::WOOD;
        let long = if s.x >= s.y && s.x >= s.z { 0 } else if s.y >= s.z { 1 } else { 2 };
        let size = [s.x, s.y, s.z];
        let base = own * 40.0;
        self.push(Mat4::trs(c, q, s));
        // the axis a face looks along, and the two in it
        for (n, a, b) in [(2usize, 0usize, 1usize), (0, 2, 1), (1, 0, 2)] {
            for side in [1.0f32, -1.0] {
                if n == 0 && side == open {
                    continue;
                }
                let i = self.verts.len() as u32;
                let mut nn = [0.0; 3];
                nn[n] = side;
                // along the grain, or level with the ground
                let (u, v) = if wood && size[b] > size[a] { (b, a) } else { (a, b) };
                let sort = if wood && n == long && size[u] < size[long] * 0.8 {
                    SAWN
                } else if wood && size[v].min(size[u]) > 0.85 {
                    BOARDS
                } else {
                    0.0
                };
                // whole boards only
                let wide = if sort == BOARDS { (size[v] / BOARD).round() * BOARD } else { size[v] };
                let none = size[u] > 80.0 || wide > 28.0;
                for (x, y) in [(-0.5f32, -0.5f32), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
                    let mut p = [0.0; 3];
                    (p[n], p[a], p[b]) = (side * 0.5, x, y);
                    let k = self.vertex(v3(p[0], p[1], p[2]), v3(nn[0], nn[1], nn[2]), col, m);
                    if sort == SAWN {
                        self.verts[k as usize].at = ring(own, p[u] * size[u], p[v] * size[v]);
                    } else if !none {
                        self.verts[k as usize].at = on(base + (p[u] + 0.5) * size[u], (p[v] + 0.5) * wide, sort);
                    }
                }
                // which way round the corners go depends on the axes
                let even = (n == 2) == (side > 0.0);
                self.idx.extend(if even { [i, i + 1, i + 2, i, i + 2, i + 3] } else { [i, i + 2, i + 1, i, i + 3, i + 2] });
            }
        }
        self.pop()
    }
    pub fn cube(&mut self, c: Vec3, s: Vec3, col: Rgb, m: u8) -> &mut Self {
        self.block(c, s, Vec3::ZERO, col, m)
    }
    /// A shape turned on a lathe: pairs of radius and height, from the bottom up.
    pub fn lathe(&mut self, c: Vec3, prof: &[(f32, f32)], sides: usize, col: Rgb, m: u8) -> &mut Self {
        let base = self.verts.len() as u32;
        let wide = prof.iter().fold(0.0f32, |w, p| w.max(p.0));
        let own = (c.x * 12.9898 + c.y * 37.719 + c.z * 78.233).sin().abs() * 997.0;
        let mut run = own.fract() * 40.0;
        for (i, &(r, y)) in prof.iter().enumerate() {
            if i > 0 {
                run += (r - prof[i - 1].0).hypot(y - prof[i - 1].1);
            }
            let (a, b) = (prof[i.saturating_sub(1)], prof[(i + 1).min(prof.len() - 1)]);
            let (nr, ny) = (b.1 - a.1, a.0 - b.0);
            for k in 0..=sides {
                let t = k as f32 / sides as f32 * TAU;
                let k = self.vertex(c + v3(t.sin() * r, y, t.cos() * r), v3(t.sin() * nr, ny, t.cos() * nr).norm(), col, m) as usize;
                if m == mat::WOOD && wide * TAU < 28.0 && run < 100.0 {
                    // the flat ends show rings, or boards if it is a table
                    self.verts[k].at = if (a.1 - b.1).abs() > 1e-4 || prof.len() > 2 {
                        on(run, t * wide, 0.0)
                    } else if wide < 0.42 {
                        ring(own.fract(), t.sin() * r, t.cos() * r)
                    } else {
                        on(20.0 + own.fract() * 40.0 + t.sin() * r, 1.9 + t.cos() * r, BOARDS)
                    };
                }
            }
        }
        let w = sides as u32 + 1;
        for i in 0..prof.len() as u32 - 1 {
            for k in 0..sides as u32 {
                let (a, b) = (base + i * w + k, base + i * w + k + 1);
                self.idx.extend([a, b, b + w, a, b + w, a + w]);
            }
        }
        self
    }
    pub fn ball(&mut self, c: Vec3, r: Vec3, col: Rgb, m: u8, detail: usize) -> &mut Self {
        self.push(Mat4::trs(c, Quat::ID, r));
        let prof: Vec<(f32, f32)> = (0..=detail).map(|i| (i as f32 / detail as f32 * PI).sin_cos()).map(|(s, c)| (s, -c)).collect();
        self.lathe(Vec3::ZERO, &prof, detail * 2, col, m);
        self.pop()
    }
    /// A round bar between two points that may taper.
    pub fn bar(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32, sides: usize, col: Rgb, m: u8) -> &mut Self {
        let l = (b - a).len();
        self.push(Mat4::trs(a, Quat::between(Vec3::Y, (b - a).norm()), Vec3::ONE));
        self.lathe(Vec3::ZERO, &[(0.0, 0.0), (r0, 0.0), (r1, l), (0.0, l)], sides, col, m);
        self.pop()
    }
    /// A round shape that follows points in space: place, thickness and colour of each ring.
    pub fn tube(&mut self, line: &[(Vec3, f32, Rgb)], sides: usize, m: u8) -> &mut Self {
        let last = line.len() - 1;
        let along = |i: usize| (line[(i + 1).min(last)].0 - line[i.saturating_sub(1)].0).norm();
        let first = along(0);
        let mut x = if first.y.abs() < 0.9 { Vec3::Y.cross(first).norm() } else { v3(1., 0., 0.) };
        let mut rows: Vec<Vec<u32>> = Vec::new();
        let mut run = 0.0;
        for (i, &(c, r, col)) in line.iter().enumerate() {
            if i > 0 {
                run += (c - line[i - 1].0).len();
            }
            let d = along(i);
            // carried along without twisting
            x = (x - d * x.dot(d)).norm();
            let y = d.cross(x);
            let slope = (line[(i + 1).min(last)].1 - line[i.saturating_sub(1)].1) / (line[(i + 1).min(last)].0 - line[i.saturating_sub(1)].0).len().max(1e-5);
            rows.push((0..=sides).map(|k| {
                let t = k as f32 / sides as f32 * TAU;
                let (s, q) = t.sin_cos();
                let o = x * q + y * s;
                let i = self.vertex(c + o * r, (o - d * slope).norm(), col, m);
                if m == mat::WOOD {
                    self.verts[i as usize].at = on(run % 100.0, t * line[0].1, 0.0);
                }
                i
            }).collect());
        }
        for w in rows.windows(2) {
            for k in 0..sides {
                let (a, b, c, d) = (w[0][k], w[0][k + 1], w[1][k + 1], w[1][k]);
                self.idx.extend([a, b, c, a, c, d]);
            }
        }
        self
    }
    pub fn append(&mut self, verts: &[Vert], idx: &[u32]) {
        let base = self.verts.len() as u32;
        let (top, part) = (self.top, self.part as i8);
        self.verts.extend(verts.iter().map(|v| {
            let n = top.dir(v3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32)).norm();
            let mut n = pack(n, 0);
            n[3] = v.normal[3] ^ part;
            Vert { pos: top.point(v.pos), normal: n, colour: v.colour, at: v.at }
        }));
        self.idx.extend(idx.iter().map(|i| i + base));
    }
    pub fn upload(&self) -> gl::Mesh {
        gl::Mesh::new(&self.verts, &self.idx, &STATIC)
    }
}

// Workers prepare CPU data. The card gets it when a camera needs this mesh.
enum Plan {
    Ready(Vec<Vert>, Vec<u32>),
    /// Not even built before somebody comes close enough to see it.
    Later(Box<dyn FnOnce() -> Builder + Send>),
}
pub struct Pending {
    pub count: usize,
    data: std::cell::RefCell<Option<Plan>>,
    mesh: std::cell::OnceCell<gl::Mesh>,
}
impl Pending {
    pub fn new(data: (Vec<Vert>, Vec<u32>)) -> Self {
        let count = data.1.len();
        Self { count, data: std::cell::RefCell::new((!gl::is_blind()).then(|| Plan::Ready(data.0, data.1))), mesh: Default::default() }
    }
    pub fn later(f: impl FnOnce() -> Builder + Send + 'static) -> Self {
        Self { count: 0, data: std::cell::RefCell::new(Some(Plan::Later(Box::new(f)))), mesh: Default::default() }
    }
    pub fn get(&self) -> &gl::Mesh {
        self.mesh.get_or_init(|| {
            match self.data.borrow_mut().take().unwrap() {
                Plan::Ready(v, i) => gl::Mesh::new(&v, &i, &STATIC),
                Plan::Later(f) => f().upload(),
            }
        })
    }
}
