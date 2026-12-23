//! Building blocks for houses and everything around them.

use super::map::*;
use ink::mesh::*;
use ink::render::*;
use ink::*;
use std::collections::HashMap;

/// Collects what stands still, sorted into squares that can be skipped when they are out of sight.
#[derive(Default)]
pub struct Kit {
    cells: HashMap<(i32, i32), Builder>,
    pub solids: Solids,
    pub lamps: Vec<Vec3>,
    pub chimneys: Vec<Vec3>,
    pub trees: Vec<[f32; 2]>,
    pub labels: Vec<(Vec3, &'static str, &'static str)>,
    o: Vec3,
    yaw: f32,
    y: f32,
    key: (i32, i32),
}
pub struct Still {
    pub mesh: gl::Mesh,
    pub centre: Vec3,
    pub radius: f32,
}
const CELL: f32 = 48.0;
impl Kit {
    /// Everything inside is placed around a point and turned with it.
    pub fn frame(&mut self, x: f32, z: f32, yaw: f32, y: f32, f: impl FnOnce(&mut Kit)) {
        let old = (self.o, self.yaw, self.y, self.key);
        self.o = v3(x, y, z);
        self.yaw = yaw;
        self.y = y;
        self.key = ((x / CELL).floor() as i32, (z / CELL).floor() as i32);
        let m = Mat4::trs(self.o, Quat::axis(Vec3::Y, yaw), Vec3::ONE);
        self.b().push(m);
        f(self);
        self.b().pop();
        (self.o, self.yaw, self.y, self.key) = old;
    }
    pub fn b(&mut self) -> &mut Builder {
        self.cells.entry(self.key).or_insert_with(Builder::new)
    }
    /// A place in the world from one in the frame.
    pub fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.o + Quat::axis(Vec3::Y, self.yaw).rot(v3(x, y, z))
    }
    pub fn solid(&mut self, x: f32, z: f32, a: f32, b: f32, h: f32) {
        let p = self.at(x, 0.0, z);
        let (s, c) = self.yaw.sin_cos();
        // right angles stay exact; anything else gets the box around it
        let (a, b) = (a * c.abs() + b * s.abs(), a * s.abs() + b * c.abs());
        self.solids.block(Block { x: p.x, z: p.z, a, b, h, round: false });
    }
    pub fn post(&mut self, x: f32, z: f32, r: f32, h: f32) {
        let p = self.at(x, 0.0, z);
        self.solids.block(Block { x: p.x, z: p.z, a: r, b: r, h, round: true });
    }
    pub fn cube(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: Rgb, m: u8) {
        self.b().next().cube(v3(x, y, z), v3(w, h, d), c, m);
    }
    pub fn tilt(&mut self, p: Vec3, s: Vec3, turn: Vec3, c: Rgb, m: u8) {
        self.b().next().block(p, s, turn, c, m);
    }
    pub fn lamp(&mut self, x: f32, z: f32) {
        let ink = hex(0x3b3442);
        let b = self.b().next();
        b.lathe(v3(x, 0., z), &[(0.0, 0.0), (0.20, 0.0), (0.20, 0.12), (0.09, 0.22), (0.06, 0.40), (0.045, 2.55), (0.075, 2.62), (0.0, 2.64)], 8, ink, mat::METAL).next();
        b.lathe(v3(x, 2.66, z), &[(0.0, 0.0), (0.10, 0.0), (0.16, 0.30), (0.0, 0.31)], 6, hex(0xffdf9a), mat::WINDOW).next();
        b.lathe(v3(x, 2.96, z), &[(0.21, 0.0), (0.12, 0.10), (0.03, 0.18), (0.0, 0.26)], 6, ink, mat::METAL);
        self.post(x, z, 0.16, 3.0);
        let p = self.at(x, 2.75, z);
        self.lamps.push(p);
    }
    pub fn barrel(&mut self, x: f32, z: f32) {
        let b = self.b().next();
        b.lathe(v3(x, 0., z), &[(0.0, 0.0), (0.30, 0.0), (0.36, 0.28), (0.37, 0.48), (0.35, 0.70), (0.30, 0.95), (0.26, 0.95), (0.25, 0.90), (0.0, 0.90)], 12, hex(0x8a5c3c), mat::WOOD);
        for y in [0.16, 0.74] {
            b.next().lathe(v3(x, y, z), &[(0.0, 0.0), (0.36, 0.0), (0.372, 0.03), (0.372, 0.06), (0.0, 0.08)], 12, hex(0x55515e), mat::METAL);
        }
        self.post(x, z, 0.36, 1.0);
    }
    pub fn crate_(&mut self, x: f32, z: f32, s: f32, y: f32) {
        self.cube(x, y + s * 0.5, z, s, s, s, hex(0xa97b50), mat::WOOD);
        for k in [-1.0, 1.0] {
            self.cube(x, y + s * 0.5 + k * s * 0.44, z, s + 0.05, s * 0.12, s + 0.05, hex(0x8a5c3c), mat::WOOD);
        }
        if y == 0.0 {
            self.solid(x, z, s * 0.5, s * 0.5, s);
        }
    }
    pub fn pot(&mut self, x: f32, y: f32, z: f32, w: f32, seed: &mut Rng) {
        self.cube(x, y, z, w, 0.22, 0.26, hex(0x8a5c3c), mat::WOOD);
        for i in 0..(w / 0.16) as usize {
            let q = v3(x - w * 0.5 + 0.10 + i as f32 * 0.16, y + 0.19 + seed.f() * 0.06, z + seed.range(-0.05, 0.08));
            let c = hex(*seed.pick(&[0xe0677a, 0xf2c14e, 0xf4eee2, 0xc79be0, 0xe88a5a]));
            self.b().next().ball(q - v3(0., 0.07, 0.), v3(0.11, 0.08, 0.11), hex(0x6a9a4a), mat::LEAVES, 4);
            self.b().next().ball(q, v3(0.06, 0.05, 0.06), c, mat::PLAIN, 4);
        }
    }
    pub fn fence(&mut self, x1: f32, z1: f32, x2: f32, z2: f32) {
        let wood = hex(0x8d6748);
        let (dx, dz) = (x2 - x1, z2 - z1);
        let l = dx.hypot(dz);
        let n = (l / 1.8).round().max(1.0) as usize;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.cube(x1 + dx * t, 0.55, z1 + dz * t, 0.16, 1.1, 0.16, wood, mat::WOOD);
        }
        let yaw = dx.atan2(dz);
        for y in [0.45, 0.85] {
            self.tilt(v3((x1 + x2) * 0.5, y, (z1 + z2) * 0.5), v3(0.07, 0.12, l), v3(0., yaw, 0.), wood.lit(1.08), mat::WOOD);
        }
        self.solid((x1 + x2) * 0.5, (z1 + z2) * 0.5, dx.abs() * 0.5 + 0.1, dz.abs() * 0.5 + 0.1, 1.1);
    }
    pub fn banner(&mut self, x: f32, y: f32, z: f32, c: Rgb, h: f32) {
        self.cube(x, y - h * 0.5, z, 0.95, h, 0.05, c, mat::CLOTH);
        self.cube(x, y - 0.06, z + 0.01, 1.12, 0.12, 0.10, hex(0xdba544), mat::METAL);
        self.tilt(v3(x, y - h * 0.45, z + 0.035), v3(0.34, 0.34, 0.03), v3(0., 0., PI / 4.0), hex(0xdba544), mat::METAL);
        self.cube(x, y - h + 0.06, z + 0.006, 0.97, 0.10, 0.06, hex(0xdba544), mat::CLOTH);
    }
    /// Four slopes or two, with an overhang, resting on walls at a height.
    pub fn roof(&mut self, w: f32, d: f32, y: f32, rise: f32, over: f32, c: Rgb, gable: Rgb) {
        let (a, b) = (w * 0.5 + over, d * 0.5 + over);
        let low = y - rise * over / (d * 0.5);
        let t = 0.20;
        let ridge = a - 0.0;
        let k = self.b();
        for s in [1.0f32, -1.0] {
            k.next();
            let (p0, p1, p2, p3) = (v3(-a * s, low, b * s), v3(a * s, low, b * s), v3(ridge * s, y + rise, 0.), v3(-ridge * s, y + rise, 0.));
            let up = v3(0., t, 0.);
            k.quad([p0 + up, p1 + up, p2 + up, p3 + up], c, mat::ROOF);
            k.quad([p3, p2, p1, p0], c.lit(0.6), mat::WOOD);
            k.quad([p0, p1, p1 + up, p0 + up], c.lit(0.75), mat::WOOD);
            k.quad([p1, p2, p2 + up, p1 + up], c.lit(0.75), mat::WOOD);
            k.quad([p3, p0, p0 + up, p3 + up], c.lit(0.75), mat::WOOD);
        }
        for s in [1.0f32, -1.0] {
            k.next();
            k.tri([v3(s * w * 0.5, y, d * 0.5 * s), v3(s * w * 0.5, y, -d * 0.5 * s), v3(s * w * 0.5, y + rise - 0.02, 0.)], gable, mat::PLAIN);
        }
        self.cube(0., y + rise + t * 0.9, 0., a * 2.0 + 0.1, 0.20, 0.34, c.lit(0.82), mat::WOOD);
    }
    /// A window with a frame, a sill and light behind it. `out` is which way it looks: along z or x.
    pub fn window(&mut self, x: f32, y: f32, z: f32, side: f32, w: f32, h: f32, wood: Rgb) {
        let turn = if side == 0.0 { 0.0 } else { side * PI / 2.0 };
        let m = Mat4::trs(v3(x, y, z), Quat::axis(Vec3::Y, turn), Vec3::ONE);
        let b = self.b();
        b.push(m);
        b.next().cube(v3(0., 0., 0.02), v3(w + 0.22, h + 0.22, 0.12), wood, mat::WOOD);
        b.next().cube(v3(0., 0., 0.06), v3(w, h, 0.10), hex(0xf6d489), mat::WINDOW);
        b.next().cube(v3(0., 0., 0.10), v3(0.07, h, 0.07), wood, mat::WOOD);
        b.next().cube(v3(0., 0., 0.10), v3(w, 0.07, 0.07), wood, mat::WOOD);
        b.next().cube(v3(0., -h * 0.5 - 0.12, 0.12), v3(w + 0.34, 0.09, 0.28), wood.lit(1.15), mat::WOOD);
        b.pop();
    }
    pub fn finish(self) -> (Vec<Still>, Solids) {
        let mut o = Vec::new();
        for b in self.cells.values().filter(|b| !b.idx.is_empty()) {
            let (lo, hi) = b.verts.iter().fold((Vec3::ONE * 1e9, Vec3::ONE * -1e9), |(l, h), v| (l.min(v.pos), h.max(v.pos)));
            o.push(Still { mesh: b.upload(), centre: (lo + hi) * 0.5, radius: (hi - lo).len() * 0.5 });
        }
        (o, self.solids)
    }
}
impl Still {
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>, eye: Vec3, far: f32) {
        if (self.centre - eye).len() - self.radius < far {
            s.fixed.push(Fixed { mesh: &self.mesh, model: Mat4::ID, centre: self.centre, radius: self.radius, shadow: true, two_sided: false, flash: [0.0; 4] });
        }
    }
}
