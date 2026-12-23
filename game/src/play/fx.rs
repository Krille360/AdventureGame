//! Sparks, puffs, streaks in the air and numbers that rise from whoever was hit.

use ink::mesh::*;
use ink::render::*;
use ink::ui::Col;
use ink::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    Puff,
    Spark,
    Streak,
}
#[derive(Clone, Copy)]
struct Bit {
    p: Vec3,
    v: Vec3,
    size: f32,
    grow: f32,
    fall: f32,
    turn: f32,
    life: f32,
    max: f32,
    c: Rgb,
    alpha: f32,
    shape: Shape,
}
pub struct Pop {
    pub p: Vec3,
    pub t: f32,
    pub text: String,
    pub c: Col,
    pub size: f32,
}
pub struct Fx {
    bits: Vec<Bit>,
    pub pops: Vec<Pop>,
    pub rng: Rng,
    ribbon: gl::Mesh,
    trail: Vec<(Vec3, Vec3, f32)>,
    pub trail_colour: Rgb,
    bolts: Vec<(Vec<Vec3>, f32)>,
    pub eye: Vec3,
}
impl Fx {
    pub fn new() -> Fx {
        Fx { bits: Vec::new(), pops: Vec::new(), rng: Rng::new(99), ribbon: gl::Mesh::new::<Vert>(&[], &[], &STATIC), trail: Vec::new(), trail_colour: hex(0xffffff), bolts: Vec::new(), eye: Vec3::ZERO }
    }
    fn add(&mut self, b: Bit) {
        if self.bits.len() < 1400 {
            self.bits.push(b);
        }
    }
    fn any(&mut self) -> Vec3 {
        let (u, a) = (self.rng.range(-1.0, 1.0), self.rng.f() * TAU);
        let k = (1.0 - u * u).sqrt();
        v3(a.cos() * k, u, a.sin() * k)
    }
    pub fn puff(&mut self, p: Vec3, c: Rgb, n: usize, size: f32, speed: f32) {
        for _ in 0..n {
            let d = self.any();
            let (s, l) = (self.rng.range(0.7, 1.3), self.rng.range(0.45, 0.9));
            let turn = self.rng.f() * 6.0;
            self.add(Bit { p: p + d * size * 0.5, v: v3(d.x, d.y.abs() * 0.6 + 0.2, d.z) * speed * s, size: size * s * 0.6, grow: size * 1.3, fall: -0.2, turn, life: l, max: l, c: c.lit(0.92 + 0.16 * s * 0.5), alpha: 0.62, shape: Shape::Puff });
        }
    }
    pub fn sparks(&mut self, p: Vec3, c: Rgb, n: usize, speed: f32) {
        for _ in 0..n {
            let d = self.any();
            let (s, l) = (self.rng.range(0.4, 1.3), self.rng.range(0.22, 0.5));
            let turn = self.rng.f() * 6.0;
            self.add(Bit { p, v: d * speed * s + v3(0., speed * 0.25, 0.), size: self_size(s), grow: -0.12, fall: 7.0, turn, life: l, max: l, c, alpha: 1.0, shape: Shape::Spark });
        }
    }
    /// The flash where a blow lands: a star and a few lines out from it.
    pub fn burst(&mut self, p: Vec3, c: Rgb, size: f32) {
        self.add(Bit { p, v: Vec3::ZERO, size: size * 0.55, grow: size * 5.0, fall: 0.0, turn: 0.4, life: 0.13, max: 0.13, c: c.mix(hex(0xffffff), 0.6), alpha: 0.95, shape: Shape::Spark });
        for _ in 0..7 {
            let turn = self.rng.f() * TAU;
            let s = self.rng.range(0.6, 1.3);
            self.add(Bit { p, v: Vec3::ZERO, size: size * s * 0.7, grow: size * 3.0, fall: 0.0, turn, life: 0.14, max: 0.14, c, alpha: 0.9, shape: Shape::Streak });
        }
    }
    /// A ring of dust or light along the ground.
    pub fn ring(&mut self, p: Vec3, c: Rgb, r: f32, n: usize) {
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU;
            let d = v3(a.sin(), 0.0, a.cos());
            self.add(Bit { p: p + d * r * 0.25 + v3(0., 0.12, 0.), v: d * r * 2.2 + v3(0., 0.5, 0.), size: 0.16 * r.sqrt(), grow: 0.5, fall: 0.0, turn: a, life: 0.42, max: 0.42, c, alpha: 0.75, shape: Shape::Puff });
        }
    }
    /// Something that drifts by itself: a leaf, a firefly, smoke, a drop from the fountain.
    #[allow(clippy::too_many_arguments)]
    pub fn drift(&mut self, p: Vec3, v: Vec3, size: f32, grow: f32, fall: f32, life: f32, c: Rgb, alpha: f32, shape: Shape) {
        let turn = self.rng.f() * 6.0;
        self.add(Bit { p, v, size, grow, fall, turn, life, max: life, c, alpha, shape });
    }
    pub fn pop(&mut self, p: Vec3, text: String, c: Col, size: f32) {
        let j = v3(self.rng.range(-0.25, 0.25), 0.0, self.rng.range(-0.25, 0.25));
        self.pops.push(Pop { p: p + j, t: 0.0, text, c, size });
    }
    /// The edge of a blade just now; the streak is drawn between where it was and where it is.
    pub fn blade(&mut self, a: Vec3, b: Vec3) {
        self.trail.push((a, b, 0.15));
    }
    /// Lightning from the sky, with a branch or two.
    pub fn bolt(&mut self, to: Vec3) {
        let top = to + v3(self.rng.range(-2.0, 2.0), 15.0, self.rng.range(-2.0, 2.0));
        let n = 12;
        let main: Vec<Vec3> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                let j = 1.1 * (t * PI).sin();
                top.lerp(to, t) + v3(self.rng.range(-j, j), 0., self.rng.range(-j, j))
            })
            .collect();
        for i in [4, 7] {
            let mut p = main[i];
            let d = v3(self.rng.range(-1.0, 1.0), -1.2, self.rng.range(-1.0, 1.0));
            let mut b = vec![p];
            for _ in 0..4 {
                p += d * self.rng.range(0.4, 0.8) + v3(self.rng.range(-0.3, 0.3), 0., self.rng.range(-0.3, 0.3));
                b.push(p);
            }
            self.bolts.push((b, 0.17));
        }
        self.bolts.push((main, 0.26));
    }
    pub fn update(&mut self, dt: f32) {
        self.bolts.iter_mut().for_each(|b| b.1 -= dt);
        self.bolts.retain(|b| b.1 > 0.0);
        for b in &mut self.bits {
            b.life -= dt;
            b.v.y -= b.fall * dt;
            b.v *= 1.0 - (1.6 * dt).min(0.5);
            b.p += b.v * dt;
            b.size = (b.size + b.grow * dt).max(0.0);
        }
        self.bits.retain(|b| b.life > 0.0);
        self.pops.iter_mut().for_each(|p| p.t += dt);
        self.pops.retain(|p| p.t < 0.95);
        self.trail.iter_mut().for_each(|t| t.2 -= dt);
        self.trail.retain(|t| t.2 > 0.0);
        let (mut v, mut idx) = (Vec::new(), Vec::new());
        let n = self.trail.len();
        if n > 1 {
            const K: usize = 5;
            for w in 0..n - 1 {
                let (p0, p1, p2, p3) = (self.trail[w.saturating_sub(1)], self.trail[w], self.trail[w + 1], self.trail[(w + 2).min(n - 1)]);
                for k in 0..=K {
                    if k == K && w + 2 < n {
                        continue;
                    }
                    let t = k as f32 / K as f32;
                    // a soft curve through where the edge has been
                    let s = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t) + (b * 3.0 - a - c * 3.0 + d) * (t * t * t)) * 0.5;
                    let (a, b) = (s(p0.0, p1.0, p2.0, p3.0), s(p0.1, p1.1, p2.1, p3.1));
                    let f = (lerp(p1.2, p2.2, t) / 0.15).clamp(0.0, 1.0);
                    let a = a.lerp(b, (1.0 - f) * 0.9);
                    for (p, near) in [(a, 0.15), (b, 1.0)] {
                        v.push(vert(p, Vec3::Y, self.trail_colour.mix(hex(0xffffff), 0.75 * near * f), mat::GLOW, (127.0 * f * near) as u8));
                    }
                    let i = v.len() as u32;
                    if i > 2 {
                        idx.extend([i - 4, i - 3, i - 2, i - 2, i - 3, i - 1]);
                    }
                }
            }
        }
        for (b, l) in &self.bolts {
            for (wide, c, a) in [(0.20, hex(0x9fb8ff), 70.0), (0.065, hex(0xffffff), 127.0)] {
                let base = v.len() as u32;
                for (i, p) in b.iter().enumerate() {
                    let d = (b[(i + 1).min(b.len() - 1)] - b[i.saturating_sub(1)]).norm();
                    let side = d.cross(self.eye - *p).norm() * (wide * (1.0 - 0.5 * i as f32 / b.len() as f32));
                    for s in [-1.0, 1.0] {
                        v.push(vert(*p + side * s, Vec3::Y, c, mat::GLOW, (a * (l * 9.0).min(1.0)) as u8));
                    }
                    if i > 0 {
                        let k = base + i as u32 * 2;
                        idx.extend([k - 2, k - 1, k, k, k - 1, k + 1]);
                    }
                }
            }
        }
        self.ribbon.refill(&v, Some(&idx));
    }
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>, eye: Vec3) {
        let mut far: Vec<(f32, Inst)> = self
            .bits
            .iter()
            .map(|b| {
                let t = b.life / b.max;
                let a = if b.shape == Shape::Puff { (0.45 + b.alpha * 0.55) * (t * 1.25).min(1.0) } else { b.alpha * (t * 2.0).min(1.0) };
                ((b.p - eye).len(), Inst { pos: b.p, scale: b.size, yaw: b.shape as u8 as f32 * 10.0 + b.turn.rem_euclid(TAU), tint: [b.c.0, b.c.1, b.c.2, (a * 255.0) as u8] })
            })
            .collect();
        far.sort_by(|a, b| b.0.total_cmp(&a.0));
        s.sprites.extend(far.into_iter().map(|b| b.1));
        if self.ribbon.count > 0 {
            s.glass.push(Fixed { mesh: &self.ribbon, model: Mat4::ID, centre: Vec3::ZERO, radius: 6.0, shadow: false, two_sided: true, flash: [0.0; 4] });
        }
    }
}
fn self_size(s: f32) -> f32 {
    0.07 + 0.05 * s
}
