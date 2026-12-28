//! Everything drawn for a moment: puffs, sparks, stars, circles on the ground, arcs, lightning and numbers.

use ink::mesh::*;
use ink::render::*;
use ink::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Puff = 0,
    Spark = 1,
    Streak = 2,
    Star = 3,
    Burst = 4,
    Cross = 5,
    Ring = 6,
    Claw = 7,
    Heart = 8,
    Dot = 9,
    Leaf = 10,
}
#[derive(Clone)]
struct Bit {
    p: Vec3,
    v: Vec3,
    size: f32,
    grow: f32,
    fall: f32,
    drag: f32,
    turn: f32,
    spin: f32,
    t: f32,
    life: f32,
    c: [Rgb; 3],
    alpha: f32,
    shape: Shape,
    pop: bool,
    floor: f32,
}
/// How a cloud of puffs behaves.
#[derive(Clone, Copy)]
pub struct Cloud {
    pub n: usize,
    pub size: f32,
    pub speed: f32,
    pub life: f32,
    pub rise: f32,
    pub spread: f32,
}
impl Default for Cloud {
    fn default() -> Cloud {
        Cloud { n: 1, size: 0.3, speed: 1.0, life: 0.6, rise: 0.6, spread: 0.2 }
    }
}
#[derive(Clone, Copy)]
pub struct Icon {
    pub size: f32,
    pub life: f32,
    pub rise: f32,
    pub spread: f32,
    pub pop: bool,
    pub turn: f32,
}
impl Default for Icon {
    fn default() -> Icon {
        Icon { size: 0.5, life: 0.5, rise: 1.0, spread: 0.0, pop: false, turn: 0.0 }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Paint {
    Ring = 0,
    Fill = 1,
    Cone = 2,
    Line = 3,
    Magic = 4,
    Alchemy = 5,
    Pool = 6,
    Pillar = 10,
    Arc = 11,
    Plain = 12,
}
/// Something painted on the ground or in the air for a while.
struct Mark {
    radius: f32,
    kind: Paint,
    v: Vec<(Vec3, [f32; 2])>,
    idx: Vec<u32>,
    c: Rgb,
    alpha: f32,
    t: f32,
    life: f32,
    seed: f32,
    set: f32,
    spin: f32,
    id: u32,
    /// Pillars get thinner: their middle.
    mid: Vec3,
}
/// Numbers and words that rise from someone. `kind` decides their look.
pub struct Pop {
    pub p: Vec3,
    pub t: f32,
    pub text: String,
    pub kind: &'static str,
}
/// Small solid things that fly about or stand for a moment.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Prop {
    Arrow,
    Glow,
    Flask,
    Orb,
    Rock,
    Spear,
    Spike,
    Icicle,
    Wave,
    Star,
    Anvil,
    Judge,
    Barrel,
    Trap,
    TrapShut,
    Falcon,
    Phoenix,
    Bloom,
    Banner,
    Dome,
    Shield,
    Web,
    Meat,
}
pub struct Thing {
    pub prop: Prop,
    pub p: Vec3,
    pub q: Quat,
    pub s: Vec3,
    pub c: Rgb,
    /// Lit from within when above nought, seen through when below.
    pub glow: f32,
    pub t: f32,
    pub life: f32,
    pub motion: Motion,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Motion {
    Still,
    /// Falls onto its place during the first part of its life, and shrinks away at the end.
    Drop(f32, f32),
    /// Comes up out of the ground and goes down again.
    Grow,
    /// From here to where it stands, in a straight line.
    From(Vec3),
    Up(Vec3),
    Fade,
}
pub struct Fx {
    bits: Vec<Bit>,
    marks: Vec<Mark>,
    pub pops: Vec<Pop>,
    pub things: Vec<Thing>,
    pub rng: Rng,
    ribbon: gl::Mesh,
    trails: Vec<(u32, Rgb, Vec<(Vec3, Vec3, f32)>)>,
    bolts: Vec<(Vec<Vec3>, f32, f32, f32, Rgb)>,
    pub eye: Vec3,
    next: u32,
    /// Lines at the edge of the picture when something goes very fast.
    pub speed: f32,
    pub time: f32,
}
const WHITE: Rgb = Rgb(255, 255, 255);
impl Fx {
    pub fn new() -> Fx {
        Fx { bits: Vec::new(), marks: Vec::new(), pops: Vec::new(), things: Vec::new(), rng: Rng::new(99), ribbon: gl::Mesh::new::<Vert>(&[], &[], &STATIC), trails: Vec::new(), bolts: Vec::new(), eye: Vec3::ZERO, next: 1, speed: 0.0, time: 0.0 }
    }
    fn add(&mut self, b: Bit) {
        if self.bits.len() < 1800 && (b.p - self.eye).flat() < 90.0 {
            self.bits.push(b);
        }
    }
    fn r(&mut self, a: f32, b: f32) -> f32 {
        self.rng.range(a, b)
    }
    fn one(&mut self, c: &[u32]) -> Rgb {
        hex(c[self.rng.below(c.len())])
    }
    pub fn puff(&mut self, p: Vec3, c: &[u32], o: Cloud) {
        for _ in 0..o.n {
            let q = p + v3(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.)) * o.spread;
            let v = v3(self.r(-1., 1.) * o.speed, self.r(0.1, 1.) * o.speed + o.rise, self.r(-1., 1.) * o.speed);
            let (size, life, turn, c) = (o.size * self.r(0.6, 1.25), o.life * self.r(0.65, 1.2), self.r(0., 6.), self.one(c));
            self.add(Bit { p: q, v, size, grow: 0.0, fall: 0.0, drag: 2.5, turn, spin: 0.0, t: 0.0, life, c: [c; 3], alpha: 0.7, shape: Shape::Puff, pop: false, floor: -99. });
        }
    }
    pub fn spark(&mut self, p: Vec3, c: u32, n: usize, speed: f32, size: f32, life: f32, dir: Option<Vec3>) {
        for _ in 0..n {
            let mut v = v3(self.r(-1., 1.), self.r(-0.3, 1.1), self.r(-1., 1.)).norm();
            if let Some(d) = dir {
                v = (v * 0.8 + d).norm();
            }
            let (k, s, l, turn) = (speed * self.r(0.45, 1.2), size * self.r(0.7, 1.4), life * self.r(0.6, 1.3), self.r(0., 6.));
            self.add(Bit { p, v: v * k, size: s * 1.7, grow: 0.0, fall: 14.0, drag: 0.0, turn, spin: 0.0, t: 0.0, life: l, c: [hex(c); 3], alpha: 1.0, shape: Shape::Spark, pop: false, floor: -99. });
        }
    }
    /// Pieces that bounce on the ground.
    pub fn chunk(&mut self, p: Vec3, c: Rgb, n: usize, speed: f32, size: f32, life: f32) {
        let floor = crate::world::map::soil(p.x, p.z).max(p.y - 1.6) + 0.05;
        for _ in 0..n {
            let v = v3(self.r(-1., 1.) * speed, self.r(0.5, 1.3) * speed, self.r(-1., 1.) * speed);
            let (s, l, turn, spin) = (size * self.r(0.5, 1.4), life * self.r(0.7, 1.3), self.r(0., 6.), self.r(-9., 9.));
            let c = c.lit(self.r(0.8, 1.1));
            self.add(Bit { p, v, size: s, grow: 0.0, fall: 18.0, drag: 0.0, turn, spin, t: 0.0, life: l, c: [c; 3], alpha: 1.0, shape: Shape::Dot, pop: false, floor });
        }
    }
    pub fn icon(&mut self, p: Vec3, shape: Shape, c: u32, o: Icon) {
        let q = p + v3(self.r(-1., 1.), self.r(-0.3, 0.3), self.r(-1., 1.)) * o.spread;
        let turn = if matches!(shape, Shape::Star | Shape::Burst) && o.turn == 0.0 { self.r(0., 6.) } else { 0.0 };
        self.add(Bit { p: q, v: v3(0., o.rise, 0.), size: o.size * 0.5, grow: 0.0, fall: 0.0, drag: 0.0, turn, spin: o.turn, t: 0.0, life: o.life, c: [hex(c); 3], alpha: 1.0, shape, pop: o.pop, floor: -99. });
    }
    /// A flash like a star, sparks along the blow, and a little of what the other one is made of.
    pub fn hit(&mut self, p: Vec3, c: u32, heavy: bool, dir: Option<Vec3>, blood: Option<Rgb>) {
        self.icon(p, Shape::Burst, 0xfff8e6, Icon { size: if heavy { 2.2 } else { 1.2 }, life: if heavy { 0.16 } else { 0.11 }, rise: 0., ..Default::default() });
        self.icon(p, Shape::Star, c, Icon { size: if heavy { 3.4 } else { 1.9 }, life: if heavy { 0.22 } else { 0.15 }, rise: 0., ..Default::default() });
        self.spark(p, c, if heavy { 16 } else { 8 }, if heavy { 11. } else { 8. }, 0.06, 0.35, dir);
        if let Some(b) = blood {
            self.chunk(p, b, if heavy { 7 } else { 4 }, 3.4, 0.07, 0.6);
        }
    }
    /// Something that drifts by itself: a leaf, a firefly, smoke.
    #[allow(clippy::too_many_arguments)]
    pub fn drift(&mut self, p: Vec3, v: Vec3, size: f32, grow: f32, fall: f32, life: f32, c: Rgb, alpha: f32, shape: Shape) {
        let turn = self.r(0., 6.);
        self.add(Bit { p, v, size, grow, fall, drag: 1.6, turn, spin: 0.0, t: 0.0, life, c: [c; 3], alpha, shape, pop: false, floor: -99. });
    }
    /// A single spark that moves in a straight line.
    pub fn mote(&mut self, p: Vec3, v: Vec3, size: f32, life: f32, c: u32) {
        self.add(Bit { p, v, size: size * 1.8, grow: 0.0, fall: 0.0, drag: 0.0, turn: 0.4, spin: 0.0, t: 0.0, life, c: [hex(c); 3], alpha: 1.0, shape: Shape::Spark, pop: false, floor: -99. });
    }
    /// A leaf or a petal that turns as it falls.
    pub fn leaf(&mut self, p: Vec3, v: Vec3, life: f32, c: u32) {
        let (turn, spin, size) = (self.r(0., 6.), self.r(-2.4, 2.4), self.r(0.12, 0.18));
        self.add(Bit { p, v, size, grow: 0.0, fall: 0.0, drag: 0.0, turn, spin, t: 0.0, life, c: [hex(c); 3], alpha: 1.0, shape: Shape::Leaf, pop: false, floor: -99. });
    }
    /// A wisp behind something that flies.
    pub fn streak(&mut self, p: Vec3, c: &[u32], size: f32) {
        let v = v3(self.r(-0.4, 0.4), self.r(-0.2, 0.5), self.r(-0.4, 0.4));
        let (s, turn, c) = (size * self.r(0.6, 1.3), self.r(0., 6.), self.one(c));
        self.add(Bit { p, v, size: s, grow: 0.0, fall: 0.0, drag: 0.0, turn, spin: 0.0, t: 0.0, life: 0.28, c: [c; 3], alpha: 0.9, shape: Shape::Puff, pop: false, floor: -99. });
    }
    pub fn pop(&mut self, p: Vec3, text: impl Into<String>, kind: &'static str) {
        let j = v3(self.r(-0.25, 0.25), 0.0, self.r(-0.25, 0.25));
        self.pops.push(Pop { p: p + j, t: 0.0, text: text.into(), kind });
        if self.pops.len() > 60 {
            self.pops.remove(0);
        }
    }

    // ---------- on the ground ----------
    #[allow(clippy::too_many_arguments)]
    fn mark(&mut self, kind: Paint, v: Vec<(Vec3, [f32; 2])>, idx: Vec<u32>, c: Rgb, alpha: f32, life: f32, set: f32, spin: f32, mid: Vec3) -> u32 {
        self.next += 1;
        let seed = self.r(0., 50.);
        let radius = v.iter().map(|(p,_)| (*p-mid).len()).fold(0.,f32::max);
        self.marks.push(Mark { radius, kind, v, idx, c, alpha, t: 0.0, life, seed, set, spin, id: self.next, mid });
        self.next
    }
    /// A round shape that follows the ground. `h` gives its height.
    #[allow(clippy::too_many_arguments)]
    fn disc(&mut self, h: &dyn Fn(f32, f32) -> f32, kind: Paint, p: Vec3, r: f32, yaw: f32, c: Rgb, alpha: f32, life: f32, set: f32, spin: f32) -> u32 {
        let (segs, rings) = (((r * 5.0).ceil() as usize).clamp(28, 60), ((r * 0.9).ceil() as usize).clamp(3, 9));
        let (mut v, mut idx) = (Vec::new(), Vec::new());
        for i in 0..=rings {
            for j in 0..=segs {
                let (a, l) = ((j as f32 / segs as f32 - 0.5) * TAU, i as f32 / rings as f32);
                let (x, z) = (p.x + (a + yaw).sin() * l * r, p.z + (a + yaw).cos() * l * r);
                v.push((v3(x, h(x, z) + 0.09, z), [l, a]));
                if i > 0 && j > 0 {
                    let a = ((i - 1) * (segs + 1) + j - 1) as u32;
                    let b = a + segs as u32 + 1;
                    idx.extend([a, b, a + 1, a + 1, b, b + 1]);
                }
            }
        }
        self.mark(kind, v, idx, c, alpha, life, set, spin, p)
    }
    pub fn shock(&mut self, h: &dyn Fn(f32, f32) -> f32, p: Vec3, r: f32, c: u32, life: f32) {
        self.disc(h, Paint::Ring, p, r, 0.0, hex(c), 1.0, life, 0.0, 0.0);
        for _ in 0..(r * 2.2) as usize {
            let (a, d) = (self.r(0., TAU), r * self.r(0.3, 0.8));
            let q = v3(p.x + a.sin() * d, 0., p.z + a.cos() * d);
            let (vy, size, life) = (self.r(0.6, 2.), self.r(0.2, 0.45), self.r(0.4, 0.8));
            self.add(Bit { p: v3(q.x, h(q.x, q.z) + 0.2, q.z), v: v3(a.sin() * 4., vy, a.cos() * 4.), size, grow: 0., fall: 0., drag: 4., turn: a, spin: 0., t: 0., life, c: [hex(0xcbb99c); 3], alpha: 0.6, shape: Shape::Puff, pop: false, floor: -99. });
        }
    }
    /// A warning before something heavy lands.
    pub fn warn(&mut self, h: &dyn Fn(f32, f32) -> f32, p: Vec3, r: f32, life: f32, c: u32, alpha: f32) -> u32 {
        self.disc(h, Paint::Fill, p, r, 0.0, hex(c), alpha, life, 0.0, 0.0)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn cone(&mut self, h: &dyn Fn(f32, f32) -> f32, p: Vec3, r: f32, yaw: f32, spread: f32, life: f32, c: u32) -> u32 {
        self.disc(h, Paint::Cone, p, r, yaw, hex(c), 0.8, life, spread, 0.0)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn line(&mut self, h: &dyn Fn(f32, f32) -> f32, p: Vec3, yaw: f32, length: f32, width: f32, life: f32, c: u32) -> u32 {
        let (mut v, mut idx) = (Vec::new(), Vec::new());
        let rings = length.ceil() as usize;
        for i in 0..=rings {
            for j in 0..=4 {
                let (a, b) = ((j as f32 / 4.0 - 0.5) * width, i as f32 / rings as f32 * length);
                let (x, z) = (p.x + yaw.sin() * b + yaw.cos() * a, p.z + yaw.cos() * b - yaw.sin() * a);
                v.push((v3(x, h(x, z) + 0.09, z), [j as f32 / 4.0, i as f32 / rings as f32]));
                if i > 0 && j > 0 {
                    let a = ((i - 1) * 5 + j - 1) as u32;
                    idx.extend([a, a + 5, a + 1, a + 1, a + 5, a + 6]);
                }
            }
        }
        self.mark(Paint::Line, v, idx, hex(c), 0.8, life, 0.0, 0.0, p)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn rune(&mut self, h: &dyn Fn(f32, f32) -> f32, p: Vec3, r: f32, c: u32, life: f32, kind: Paint, spin: f32) -> u32 {
        self.disc(h, kind, p, r, 0.0, hex(c), 1.0, life, 0.0, spin)
    }
    pub fn pool(&mut self, h: &dyn Fn(f32, f32) -> f32, p: Vec3, r: f32, c: u32, life: f32) -> u32 {
        self.disc(h, Paint::Pool, p, r, 0.0, hex(c), 1.0, life, 0.0, 0.0)
    }
    pub fn kill(&mut self, id: u32) {
        self.marks.retain(|m| m.id != id);
    }

    // ---------- in the air ----------
    /// Half a moon of air after a cut.
    #[allow(clippy::too_many_arguments)]
    pub fn crescent(&mut self, p: Vec3, yaw: f32, r: f32, tilt: f32, c: u32, life: f32, flip: f32, h: f32, arc: f32, width: f32) {
        let (mut v, mut idx) = (Vec::new(), Vec::new());
        let q = Quat::axis(Vec3::Y, yaw) * Quat::axis(v3(0., 0., 1.), tilt);
        for i in 0..=30 {
            for j in 0..=3 {
                let (u, l) = (i as f32 / 30.0, j as f32 / 3.0);
                let a = (u - 0.5) * arc * flip;
                let d = r * (1.0 - width + width * l);
                v.push((p + v3(0., h, 0.) + q.rot(v3(-a.sin() * d, 0., a.cos() * d)), [u, l]));
                if i > 0 && j > 0 {
                    let a = ((i - 1) * 4 + j - 1) as u32;
                    idx.extend([a, a + 4, a + 1, a + 1, a + 4, a + 5]);
                }
            }
        }
        self.mark(Paint::Arc, v, idx, hex(c), 1.0, life, 0.0, 0.0, p);
    }
    pub fn pillar(&mut self, p: Vec3, r: f32, h: f32, c: u32, life: f32) {
        let (mut v, mut idx) = (Vec::new(), Vec::new());
        for i in 0..=20u32 {
            let (s, q) = (i as f32 / 20.0 * TAU).sin_cos();
            v.push((p + v3(s * r * 1.15, 0., q * r * 1.15), [i as f32 / 20.0, 0.0]));
            v.push((p + v3(s * r, h, q * r), [i as f32 / 20.0, 1.0]));
            if i > 0 {
                let a = i * 2;
                idx.extend([a - 2, a, a - 1, a - 1, a, a + 1]);
            }
        }
        self.mark(Paint::Pillar, v, idx, hex(c), 1.0, life, 0.0, 0.0, p);
    }
    /// Lightning from one place to another.
    #[allow(clippy::too_many_arguments)]
    pub fn bolt(&mut self, a: Vec3, b: Vec3, c: u32, life: f32, jag: f32, width: f32, n: usize) {
        let l = (0..=n)
            .map(|i| {
                let j = if i > 0 && i < n { jag } else { 0.0 };
                a.lerp(b, i as f32 / n as f32) + v3(self.r(-j, j), self.r(-j, j), self.r(-j, j))
            })
            .collect();
        self.bolts.push((l, life, life, width, hex(c)));
    }
    pub fn zap(&mut self, a: Vec3, b: Vec3, c: u32) {
        self.bolt(a, b, c, 0.2, 0.5, 0.09, 9);
    }
    pub fn explode(&mut self, p: Vec3, r: f32, c: &[u32]) {
        self.icon(p, Shape::Burst, 0xfffbe8, Icon { size: r * 2.2, life: 0.13, rise: 0., ..Default::default() });
        for _ in 0..(12.0 + r * 5.0) as usize {
            let d = v3(self.r(-1., 1.), self.r(-0.2, 1.), self.r(-1., 1.)).norm();
            let k = self.rng.below(c.len());
            let (v, size, life, turn) = (r * self.r(1.4, 3.4), r * self.r(0.18, 0.4) * (1.0 - k as f32 * 0.08), self.r(0.35, 0.6) + k as f32 * 0.13, self.r(0., 6.));
            let from = k.min(c.len().saturating_sub(2));
            let at = |i: usize| hex(c[(from + i).min(c.len() - 1)]);
            self.add(Bit { p: p + d * r * 0.3, v: d * v, size, grow: 0., fall: -1.5, drag: 4.5, turn, spin: 0., t: 0., life, c: [at(0), at(1), at(2)], alpha: 1.0, shape: Shape::Puff, pop: false, floor: -99. });
        }
        self.spark(p, c[1.min(c.len() - 1)], 14, r * 4.5, 0.08, 0.5, None);
    }
    pub fn fireball(&mut self, p: Vec3, r: f32) {
        self.explode(p, r, &[0xfff0b8, 0xf0a04b, 0xc8503a, 0x5b4350]);
    }
    /// Needles of ice out of the ground.
    pub fn ice(&mut self, h: &dyn Fn(f32, f32) -> f32, p: Vec3, r: f32, n: usize, c: u32) {
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU + self.r(-0.2, 0.2);
            let d = r * self.r(0.12, 1.).sqrt();
            let (x, z) = (p.x + a.sin() * d, p.z + a.cos() * d);
            let (tall, w) = (self.r(1., 2.4) * (1.2 - d / r * 0.4), self.r(0.8, 1.5) * 0.24);
            let q = Quat::axis(v3(a.cos(), 0., -a.sin()), 0.38);
            self.things.push(Thing { prop: Prop::Icicle, p: v3(x, h(x, z), z), q, s: v3(w, tall, w), c: hex(c), glow: 0.0, t: -d / r * 0.1, life: 1.5, motion: Motion::Grow });
        }
        self.puff(p + v3(0., 0.5, 0.), &[0xffffff, 0xdff3f7], Cloud { n: 12, size: 0.4, speed: r * 0.8, ..Default::default() });
    }
    pub fn thing(&mut self, prop: Prop, p: Vec3, q: Quat, s: f32, c: u32, life: f32, motion: Motion) {
        self.things.push(Thing { prop, p, q, s: Vec3::ONE * s, c: hex(c), glow: 0.0, t: 0.0, life, motion });
    }
    /// The edge of a blade just now; the streak is drawn between where it was and where it is.
    pub fn blade(&mut self, who: u32, c: Rgb, a: Vec3, b: Vec3) {
        let i = self.trails.iter().position(|t| t.0 == who).unwrap_or_else(|| {
            self.trails.push((who, c, Vec::new()));
            self.trails.len() - 1
        });
        self.trails[i].1 = c;
        self.trails[i].2.push((a, b, 0.15));
    }
    /// One lick of flame above a fire.
    pub fn flame(&mut self, p: Vec3, size: f32) {
        let (x, z, k) = (self.r(-1., 1.), self.r(-1., 1.), self.r(0.7, 1.3));
        let q = p + v3(x * size * 0.35, 0.15, z * size * 0.35);
        self.drift(q, v3(x * 0.15, 1.5 * k, z * 0.15), 0.34 * size * k + 0.06, -0.3, 0.0, 0.55 * k, hex(if k > 1.0 { 0xffc860 } else { 0xf58a3a }), 0.95, Shape::Puff);
        if k > 1.18 {
            self.mote(q, v3(x * 0.5, 2.4, z * 0.5), 0.04, 1.3, 0xffd890);
        }
    }
    pub fn clear(&mut self) {
        self.marks.clear();
        self.things.clear();
    }
    /// Dust, sparks and rising numbers come along when everybody around them is moved.
    pub fn carried(&mut self, c: &Carry) {
        for b in &mut self.bits {
            (b.p, b.v, b.floor) = (c.point(b.p), c.dir(b.v), b.floor + c.to.y - c.from.y);
        }
        for m in &mut self.marks {
            m.mid = c.point(m.mid);
            m.v.iter_mut().for_each(|v| v.0 = c.point(v.0));
        }
        self.pops.iter_mut().for_each(|p| p.p = c.point(p.p));
        let turn = Quat::axis(Vec3::Y, c.yaw());
        for t in &mut self.things {
            (t.p, t.q) = (c.point(t.p), turn * t.q);
            t.motion = match t.motion { Motion::From(p) => Motion::From(c.point(p)), Motion::Up(v) => Motion::Up(c.dir(v)), m => m };
        }
        for t in &mut self.trails {
            t.2.iter_mut().for_each(|(a, b, _)| (*a, *b) = (c.point(*a), c.point(*b)));
        }
        self.bolts.iter_mut().for_each(|b| b.0.iter_mut().for_each(|p| *p = c.point(*p)));
        self.eye = c.point(self.eye);
    }
    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        self.speed = (self.speed - dt * 2.6).max(0.0);
        self.bolts.iter_mut().for_each(|b| b.1 -= dt);
        self.bolts.retain(|b| b.1 > 0.0);
        for b in &mut self.bits {
            b.t += dt;
            b.v.y -= b.fall * dt;
            b.v *= (-b.drag * dt).exp();
            b.p += b.v * dt;
            b.turn += b.spin * dt;
            b.size = (b.size + b.grow * dt).max(0.0);
            if b.p.y < b.floor {
                b.p.y = b.floor;
                b.v = v3(b.v.x * 0.6, b.v.y * -0.35, b.v.z * 0.6);
            }
        }
        self.bits.retain(|b| b.t < b.life);
        self.marks.iter_mut().for_each(|m| {
            m.t += dt;
            if matches!(m.kind, Paint::Magic | Paint::Alchemy) {
                m.set += m.spin * dt;
            }
        });
        self.marks.retain(|m| m.t < m.life);
        self.things.iter_mut().for_each(|m| m.t += dt);
        self.things.retain(|m| m.t < m.life);
        self.pops.iter_mut().for_each(|p| p.t += dt);
        self.pops.retain(|p| p.t < 1.0);
        self.trails.iter_mut().for_each(|t| {
            t.2.iter_mut().for_each(|t| t.2 -= dt);
            t.2.retain(|t| t.2 > 0.0);
        });
        self.trails.retain(|t| !t.2.is_empty());
        let (mut v, mut idx) = (Vec::new(), Vec::new());
        for (_, colour, l) in &self.trails {
            let n = l.len();
            let first = v.len();
            const K: usize = 5;
            for w in 0..n.saturating_sub(1) {
                let (p0, p1, p2, p3) = (l[w.saturating_sub(1)], l[w], l[w + 1], l[(w + 2).min(n - 1)]);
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
                        v.push(vert(p, Vec3::Y, colour.mix(WHITE, 0.75 * near * f), mat::GLOW, (127.0 * f * near) as u8));
                    }
                    let i = v.len() as u32;
                    if i as usize > first + 2 {
                        idx.extend([i - 4, i - 3, i - 2, i - 2, i - 3, i - 1]);
                    }
                }
            }
        }
        for (b, l, whole, width, c) in &self.bolts {
            for (wide, c, a) in [(width * 2.2, *c, 80.0), (*width, hex(0xfffdf0), 127.0)] {
                let base = v.len() as u32;
                for (i, p) in b.iter().enumerate() {
                    let d = (b[(i + 1).min(b.len() - 1)] - b[i.saturating_sub(1)]).norm();
                    let side = d.cross(self.eye - *p).norm() * wide;
                    for s in [-1.0, 1.0] {
                        v.push(vert(*p + side * s, Vec3::Y, c, mat::GLOW, (a * (l / whole * 2.0).min(1.0)) as u8));
                    }
                    if i > 0 {
                        let k = base + i as u32 * 2;
                        idx.extend([k - 2, k - 1, k, k, k - 1, k + 1]);
                    }
                }
            }
        }
        if !idx.is_empty() || self.ribbon.count > 0 { self.ribbon.refill(&v, Some(&idx)); }
    }
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>, eye: Vec3) {
        let mut far: Vec<(f32, Inst)> = Vec::with_capacity(self.bits.len());
        for b in &self.bits {
            let t = b.t / b.life;
            let k = match b.shape {
                Shape::Puff => if t < 0.22 { 0.45 + t / 0.22 * 0.55 } else { 1.0 - ((t - 0.22) / 0.78).powi(3) * 0.5 },
                Shape::Dot | Shape::Leaf => if t > 0.75 { (1.0 - t) * 4.0 } else { 1.0 },
                Shape::Spark | Shape::Streak => 1.0 - t,
                _ if b.pop => if t < 0.25 { t / 0.25 * 1.15 } else { 1.0 - ((t - 0.25) / 0.75).powi(3) },
                _ => 1.0 - t * t,
            };
            let a = match b.shape {
                Shape::Puff => (0.45 + b.alpha * 0.55) * ((1.0 - t) * 1.6).min(1.0),
                Shape::Spark | Shape::Streak => b.alpha * ((1.0 - t) * 2.0).min(1.0),
                _ => 1.0,
            };
            let c = b.c[((t * 3.0) as usize).min(2)];
            let size = b.size * if b.shape == Shape::Puff { k * 1.25 } else { k };
            if !s.sees(b.p, size.abs()*3.) { continue; }
            let offset = b.p - eye;
            far.push((offset.dot(offset), Inst { pos: b.p, scale: size, yaw: b.shape as u8 as f32 * 10.0 + b.turn.rem_euclid(TAU), tint: [c.0, c.1, c.2, (a * 254.0) as u8] }));
        }
        far.sort_by(|a, b| b.0.total_cmp(&a.0));
        s.sprites.extend(far.into_iter().map(|b| b.1));
        if self.ribbon.count > 0 {
            s.glass.push(Fixed { mesh: &self.ribbon, model: Mat4::ID, centre: Vec3::ZERO, radius: 6.0, shadow: false, two_sided: true, flash: [0.0; 4] });
        }
        for m in &self.marks {
            if !s.sees(m.mid,m.radius+0.25) { continue; }
            let t = m.t / m.life;
            let (mut time, mut alpha) = (t, m.alpha);
            if matches!(m.kind, Paint::Magic | Paint::Alchemy) {
                time = (m.t / 0.35).min(1.0);
                alpha *= ((1.0 - t) * m.life / 0.3).clamp(0.0, 1.0);
            }
            let base = s.marks.0.len() as u32;
            let thin = if m.kind == Paint::Pillar { 1.0 - t * 0.5 } else { 1.0 };
            let c = [m.c.0, m.c.1, m.c.2, (alpha * 255.0) as u8];
            s.marks.0.extend(m.v.iter().map(|(p, k)| ink::render::Mark { pos: v3(m.mid.x + (p.x - m.mid.x) * thin, p.y, m.mid.z + (p.z - m.mid.z) * thin), k: *k, colour: c, par: [m.kind as u8 as f32, time, m.seed, m.set] }));
            s.marks.1.extend(m.idx.iter().map(|i| i + base));
        }
    }
}
impl Thing {
    /// Where it is at this moment.
    /// How much of it there is: less than one lets light through.
    pub fn see(&self) -> f32 {
        let t = (self.t / self.life).clamp(0.0, 1.0);
        (if self.glow < 0.0 { -self.glow } else { 1.0 }) * if self.motion == Motion::Fade { (1.0 - t) * 0.98 } else { 1.0 }
    }
    pub fn model(&self) -> Mat4 {
        let t = (self.t / self.life).max(0.0);
        match self.motion {
            Motion::Still | Motion::Fade => Mat4::trs(self.p, self.q, self.s),
            Motion::Drop(h, end) => {
                let k = (t / end).min(1.0);
                let away = ((1.0 - t) / 0.15).clamp(0.01, 1.0);
                Mat4::trs(self.p + v3(0., h * (1.0 - k * k), 0.), self.q, self.s * away)
            }
            Motion::Grow => {
                let k = if self.t < 0.0 { 0.01 } else if t < 0.06 { t / 0.06 } else if t > 0.7 { 1.0 - (t - 0.7) / 0.3 } else { 1.0 };
                Mat4::trs(self.p, self.q, v3(self.s.x, self.s.y * k.max(0.02), self.s.z))
            }
            Motion::From(a) => Mat4::trs(a.lerp(self.p, t), self.q, self.s),
            Motion::Up(v) => Mat4::trs(self.p + v * t, self.q, self.s),
        }
    }
}
