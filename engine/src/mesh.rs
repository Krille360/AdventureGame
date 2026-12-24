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
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Vert {
    pub pos: Vec3,
    /// The fourth number tells parts apart, so that a line is drawn between them.
    pub normal: [i8; 4],
    /// The fourth number is the material.
    pub colour: [u8; 4],
}
pub const STATIC: [Attr; 3] = [Attr::F32(0, 3), Attr::I8n(1, 4), Attr::U8n(2, 4)];

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct SkinVert {
    pub v: Vert,
    pub bones: [u8; 4],
    pub weights: [u8; 4],
    /// Place in the face picture. Outside 0 to 1 there is no face.
    pub uv: [f32; 2],
}
pub const SKINNED: [Attr; 6] = [Attr::F32(0, 3), Attr::I8n(1, 4), Attr::U8n(2, 4), Attr::U8(3, 4), Attr::U8n(4, 4), Attr::F32(5, 2)];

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
    Vert { pos, normal: pack(n, part), colour: [c.0, c.1, c.2, m] }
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
        self.push(Mat4::trs(c, Quat::euler(turn), s * 0.5));
        let p = |x: f32, y: f32, z: f32| v3(x, y, z);
        for (a, b, c_, d) in [
            (p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.)),
            (p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.)),
            (p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.)),
            (p(-1., -1., -1.), p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.)),
            (p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), p(-1., 1., -1.)),
            (p(-1., -1., -1.), p(1., -1., -1.), p(1., -1., 1.), p(-1., -1., 1.)),
        ] {
            self.quad([a, b, c_, d], col, m);
        }
        self.pop()
    }
    pub fn cube(&mut self, c: Vec3, s: Vec3, col: Rgb, m: u8) -> &mut Self {
        self.block(c, s, Vec3::ZERO, col, m)
    }
    /// A shape turned on a lathe: pairs of radius and height, from the bottom up.
    pub fn lathe(&mut self, c: Vec3, prof: &[(f32, f32)], sides: usize, col: Rgb, m: u8) -> &mut Self {
        let base = self.verts.len() as u32;
        for (i, &(r, y)) in prof.iter().enumerate() {
            let (a, b) = (prof[i.saturating_sub(1)], prof[(i + 1).min(prof.len() - 1)]);
            let (nr, ny) = (b.1 - a.1, a.0 - b.0);
            for k in 0..=sides {
                let t = k as f32 / sides as f32 * TAU;
                self.vertex(c + v3(t.sin() * r, y, t.cos() * r), v3(t.sin() * nr, ny, t.cos() * nr).norm(), col, m);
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
        for (i, &(c, r, col)) in line.iter().enumerate() {
            let d = along(i);
            // carried along without twisting
            x = (x - d * x.dot(d)).norm();
            let y = d.cross(x);
            let slope = (line[(i + 1).min(last)].1 - line[i.saturating_sub(1)].1) / (line[(i + 1).min(last)].0 - line[i.saturating_sub(1)].0).len().max(1e-5);
            rows.push((0..=sides).map(|k| {
                let (s, q) = (k as f32 / sides as f32 * TAU).sin_cos();
                let o = x * q + y * s;
                self.vertex(c + o * r, (o - d * slope).norm(), col, m)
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
            Vert { pos: top.point(v.pos), normal: n, colour: v.colour }
        }));
        self.idx.extend(idx.iter().map(|i| i + base));
    }
    pub fn upload(&self) -> gl::Mesh {
        gl::Mesh::new(&self.verts, &self.idx, &STATIC)
    }
}

// Workers prepare CPU data. Delay GL allocation until a camera needs this mesh.
pub struct Pending {
    pub count: usize,
    data: std::cell::RefCell<Option<(Vec<Vert>, Vec<u32>)>>,
    mesh: std::cell::OnceCell<gl::Mesh>,
}
impl Pending {
    pub fn new(data: (Vec<Vert>, Vec<u32>)) -> Self {
        Self { count: data.1.len(), data: std::cell::RefCell::new(Some(data)), mesh: Default::default() }
    }
    pub fn get(&self) -> &gl::Mesh {
        self.mesh.get_or_init(|| {
            let (vertices, indices) = self.data.borrow_mut().take().unwrap();
            gl::Mesh::new(&vertices, &indices, &STATIC)
        })
    }
}
