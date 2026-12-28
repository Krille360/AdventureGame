//! What lives in the water: weeds on the bed, and fish in shoals. They are part of the picture, as grass is: nothing can be
//! done with them, and nobody has to be told of them. Where a fish is follows from the hour alone, so that it is in the same
//! place for everybody who stands there. Only when somebody wades in do those nearest to them dart aside.

use super::map::*;
use ink::mesh::*;
use ink::render::*;
use ink::*;
use std::collections::HashMap;

/// Squares of the bed that weeds are sown in, and squares of water with room for a shoal each.
const BED: f32 = 8.0;
const WATERS: f32 = 18.0;
/// How far away one still sees them through the water.
const SEEN: f32 = 52.0;

struct Shoal {
    at: [f32; 2],
    /// How far from there they keep.
    room: f32,
    /// How far apart they swim, how long they are, and what they look like.
    fish: Vec<Fish>,
    seed: f32,
}
struct Fish {
    long: f32,
    /// How high up between the bed and the surface.
    high: f32,
    aside: [f32; 2],
    behind: f32,
    colour: Rgb,
}
#[derive(Default)]
struct Grown {
    beds: HashMap<(i32, i32), [Vec<Inst>; 2]>,
    shoals: HashMap<(i32, i32), Option<Shoal>>,
    around: Option<(i32, i32)>,
}
pub struct Shoals {
    weeds: [gl::Mesh; 2],
    fish: gl::Mesh,
    grown: Grown,
    beds: [Vec<Inst>; 2],
    swimming: Vec<Inst>,
}
/// Long ribbons, as high as one, and a tuft with broad leaves.
fn weed(broad: bool) -> Builder {
    let mut b = Builder::new();
    let mut r = Rng::new(if broad { 41 } else { 19 });
    for i in 0..if broad { 9 } else { 8 } {
        let a = i as f32 * 2.4 + r.f();
        let (out, side) = (v3(a.sin(), 0., a.cos()), v3(a.cos(), 0., -a.sin()));
        let foot = out * r.range(0.01, if broad { 0.03 } else { 0.10 });
        let (tall, lean, wide) = if broad { (r.range(0.22, 0.42), r.range(0.10, 0.26), 0.050) } else { (r.range(0.55, 1.0), r.range(0.02, 0.16), 0.030) };
        let n = if broad { 5 } else { 8 };
        let base = b.verts.len() as u32;
        b.next();
        for j in 0..=n {
            let t = j as f32 / n as f32;
            let sway = if broad { 0.0 } else { (t * 5.5 + i as f32).sin() * 0.035 * t };
            let at = foot + Vec3::Y * (tall * t) + out * (lean * t * t) + side * sway;
            // widest a little above the middle, and never quite to a point
            let w = wide * if broad { (0.12 + t * 1.2).min(1.0) * (1.0 - t.powi(3)).max(0.05) } else { (1.0 - 0.75 * t * t) * (1.0 + 0.35 * (t * 21.0).sin()) };
            let shade = Rgb(128, 128, 128).lit(0.50 + 0.62 * t);
            for k in [-1.0, 1.0] {
                let n = (out * 0.8 + side * (0.5 * k) + Vec3::Y * 0.5).norm();
                b.verts.push(vert(at + side * (w * k), n, shade, mat::WEED, 0));
            }
            if j > 0 {
                let a = base + (j as u32 - 1) * 2;
                b.idx.extend([a, a + 1, a + 2, a + 2, a + 1, a + 3]);
            }
        }
    }
    b
}
/// One fish a metre long, with its nose along +Z.
fn fish() -> Builder {
    let mut b = Builder::new();
    // from the nose to where the tail begins: how far along, half as wide and half as high
    const BODY: [(f32, f32, f32); 9] = [(0.50, 0.000, 0.000), (0.47, 0.022, 0.030), (0.40, 0.046, 0.068), (0.28, 0.066, 0.108), (0.12, 0.070, 0.124), (-0.06, 0.058, 0.108), (-0.22, 0.036, 0.070), (-0.34, 0.018, 0.036), (-0.40, 0.012, 0.030)];
    const ROUND: usize = 10;
    let base = b.verts.len() as u32;
    for (i, &(z, w, h)) in BODY.iter().enumerate() {
        let (before, after) = (BODY[i.saturating_sub(1)], BODY[(i + 1).min(BODY.len() - 1)]);
        let slope = (after.2 - before.2) / (before.0 - after.0).max(0.01);
        for k in 0..ROUND {
            let (s, c) = (k as f32 / ROUND as f32 * TAU).sin_cos();
            // dark along the back, silver on the side and pale below
            let shade = if c > 0.55 { 0.62 } else if c > 0.0 { 1.02 } else { 1.42 };
            let stripe = if (0.10..0.42).contains(&c) { 0.82 } else { 1.0 };
            b.verts.push(vert(v3(s * w, c * h, z), v3(s * 1.5, c, slope * 0.8).norm(), Rgb(128, 128, 128).lit(shade * stripe), mat::FISH, 1));
            if i > 0 {
                let (a, d) = (base + (i as u32 - 1) * ROUND as u32, base + i as u32 * ROUND as u32);
                let (k, l) = (k as u32, (k as u32 + 1) % ROUND as u32);
                b.idx.extend([a + k, d + k, a + l, a + l, d + k, d + l]);
            }
        }
    }
    fn fin(b: &mut Builder, p: &[Vec3], shade: f32) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).norm();
        let i = b.verts.len() as u32;
        b.verts.extend(p.iter().map(|p| vert(*p, n, Rgb(128, 128, 128).lit(shade), mat::FISH, 2)));
        b.idx.extend((1..p.len() as u32 - 1).flat_map(|k| [i, i + k, i + k + 1]));
    }
    // the tail, a fin along the back, one below, one on each side, and the eyes
    fin(&mut b, &[v3(0., 0., -0.37), v3(0., 0.125, -0.56), v3(0., 0.030, -0.49), v3(0., -0.030, -0.49), v3(0., -0.125, -0.56)], 0.80);
    fin(&mut b, &[v3(0., 0.108, 0.20), v3(0., 0.185, 0.07), v3(0., 0.150, -0.10), v3(0., 0.090, -0.12)], 0.72);
    fin(&mut b, &[v3(0., -0.090, -0.06), v3(0., -0.150, -0.17), v3(0., -0.066, -0.20)], 0.90);
    for s in [-1.0f32, 1.0] {
        fin(&mut b, &[v3(s * 0.064, -0.030, 0.22), v3(s * 0.135, -0.085, 0.07), v3(s * 0.068, -0.055, 0.12)], 0.95);
        b.next().ball(v3(s * 0.040, 0.020, 0.405), v3(0.012, 0.016, 0.016), Rgb(12, 12, 16), mat::FISH, 5);
    }
    b
}
fn deep(x: f32, z: f32) -> f32 {
    WATER - soil(x, z)
}
/// What grows on a square of the bed: ribbons where it is deep, tufts nearer to the shore, in patches with sand between.
fn sow(i: i32, j: i32) -> [Vec<Inst>; 2] {
    let mut o: [Vec<Inst>; 2] = Default::default();
    let mid = ((i as f32 + 0.5) * BED, (j as f32 + 0.5) * BED);
    if deep(mid.0, mid.1) < -3.0 {
        return o;
    }
    let mut r = Rng::new((i as u32).wrapping_mul(83_492_791) ^ (j as u32).wrapping_mul(29_986_577) ^ 5);
    for _ in 0..46 {
        let (x, z) = ((i as f32 + r.f()) * BED, (j as f32 + r.f()) * BED);
        let (k, size, yaw, tone) = (r.f(), r.range(0.55, 1.45), r.f() * TAU, r.below(4));
        let d = deep(x, z);
        let patch = noise(x as f64 * 0.16 + 40.0, z as f64 * 0.16) as f32;
        if d < 0.24 || patch < 0.46 + 0.20 * k {
            continue;
        }
        let tall = d > 0.55 && k < 0.62;
        // nothing reaches up through the surface
        let scale = if tall { size.min(d - 0.14) } else { (size * 0.75).min((d - 0.10) / 0.42) };
        let c = hex(if tall { [0x4f8f4a, 0x3f7d58, 0x7a9a45, 0x2f7a68][tone] } else { [0x7fa04a, 0xa05a6a, 0x5f9a72, 0x9a8a48][tone] });
        o[!tall as usize].push(Inst { pos: v3(x, WATER - d - 0.03, z), scale, yaw, tint: [c.0, c.1, c.2, 0] });
    }
    o
}
/// The fish that live around a place, if there is water enough.
fn school(i: i32, j: i32) -> Option<Shoal> {
    let mut r = Rng::new((i as u32).wrapping_mul(40_503) ^ (j as u32).wrapping_mul(2_654_435_761) ^ 23);
    let at = [(i as f32 + r.range(0.3, 0.7)) * WATERS, (j as f32 + r.range(0.3, 0.7)) * WATERS];
    if r.f() > 0.72 || deep(at[0], at[1]) < 0.42 {
        return None;
    }
    let fits = |m: f32| (0..8).all(|k| {
        let (s, c) = (k as f32 / 8.0 * TAU).sin_cos();
        deep(at[0] + s * m, at[1] + c * m) > 0.40
    });
    let room = [7.5, 5.5, 4.0].into_iter().find(|m| fits(*m))?;
    let d = deep(at[0], at[1]);
    // small silver ones in crowds, and larger ones a few at a time
    let (n, long, colours): (usize, f32, &[u32]) = match r.below(4) {
        0 => (3 + r.below(3), 0.52, &[0xb08a52, 0x8f7a4a]),
        1 => (4 + r.below(4), 0.36, &[0xe08a3c, 0xf0b060, 0xf4ead8]),
        2 => (8 + r.below(7), 0.21, &[0x9fc4d8, 0xb8d4e0]),
        _ => (6 + r.below(5), 0.28, &[0x5f9fc8, 0x78b4c8, 0xd8c060]),
    };
    let long = long.min(d * 0.50);
    let fish = (0..n).map(|k| Fish {
        long: long * r.range(0.8, 1.2), high: r.range(0.28, 0.72), behind: k as f32 * r.range(0.35, 0.75),
        aside: [r.range(-1.0, 1.0), r.range(-1.0, 1.0)], colour: hex(colours[r.below(colours.len())]),
    }).collect();
    Some(Shoal { at, room, fish, seed: r.f() * 100.0 })
}
impl Shoal {
    /// Where the way of the shoal goes at a moment: round about in its own water, never twice the same.
    fn way(&self, t: f64) -> [f32; 2] {
        let (s, r) = (self.seed as f64, self.room * 0.68);
        let (x, z) = ((t * 0.093 + s).sin() * 0.75 + (t * 0.041 + s * 2.1).sin() * 0.25, (t * 0.071 + s * 1.7).cos() * 0.75 + (t * 0.053 + s * 0.6).cos() * 0.25);
        [self.at[0] + x as f32 * r, self.at[1] + z as f32 * r]
    }
    /// A fish at a moment: where it is and which way it looks. `by` is whoever stands in the water.
    fn swims(&self, f: &Fish, t: f64, by: Option<Vec3>) -> Option<Inst> {
        let at = |t: f64| {
            let q = self.way(t - f.behind as f64);
            let w = (t * 0.6 + f.behind as f64 * 5.0).sin() as f32 * 0.12;
            let apart = 0.28 + f.long * 1.6;
            let (mut x, mut z) = (q[0] + f.aside[0] * apart + w, q[1] + f.aside[1] * apart - w);
            if let Some(p) = by {
                // out of the way, the more the nearer
                let (dx, dz) = (x - p.x, z - p.z);
                let l = dx.hypot(dz);
                let k = ease(3.0, 0.0, l) * 1.7 / l.max(0.7);
                (x, z) = (x + dx * k, z + dz * k);
            }
            (x, z)
        };
        let ((x, z), (ax, az)) = (at(t), at(t + 0.12));
        let d = deep(x, z);
        if d < f.long * 0.75 + 0.10 {
            return None;
        }
        let low = f.long * 0.16 + 0.06;
        let y = WATER - d + low + (d - 2.0 * low - 0.04).max(0.0) * f.high;
        let speed = (ax - x).hypot(az - z) / 0.12;
        let haste = (speed / (f.long * 7.0)).clamp(0.0, 1.0);
        Some(Inst { pos: v3(x, y, z), scale: f.long, yaw: v3(ax - x, 0., az - z).yaw(), tint: [f.colour.0, f.colour.1, f.colour.2, (haste * 255.0) as u8] })
    }
}
impl Shoals {
    pub fn new() -> Shoals {
        let up = |b: Builder| b.upload().instanced::<Inst>(&INSTANCE);
        let blind = gl::is_blind();
        let some = |f: &dyn Fn() -> Builder| up(if blind { Builder::new() } else { f() });
        Shoals { weeds: [some(&|| weed(false)), some(&|| weed(true))], fish: some(&fish), grown: Default::default(), beds: Default::default(), swimming: Vec::new() }
    }
    /// What there is to see around a place at a moment, which is counted in seconds since the world began.
    pub fn update(&mut self, eye: Vec3, hero: Vec3, moment: f64) {
        if gl::is_blind() {
            return;
        }
        let g = &mut self.grown;
        let key = |v: f32, m: f32| (v / m).floor() as i32;
        let here = (key(eye.x, BED), key(eye.z, BED));
        if g.around != Some(here) {
            g.around = Some(here);
            let n = (SEEN / BED).ceil() as i32;
            let near = |k: &(i32, i32), n: i32| (k.0 - here.0).abs() <= n && (k.1 - here.1).abs() <= n;
            g.beds.retain(|k, _| near(k, n + 3));
            self.beds.iter_mut().for_each(Vec::clear);
            for i in here.0 - n..=here.0 + n {
                for j in here.1 - n..=here.1 + n {
                    let bed = g.beds.entry((i, j)).or_insert_with(|| sow(i, j));
                    self.beds.iter_mut().zip(bed).for_each(|(all, some)| all.extend_from_slice(some));
                }
            }
        }
        self.swimming.clear();
        let (a, b, n) = (key(eye.x, WATERS), key(eye.z, WATERS), (SEEN / WATERS).ceil() as i32);
        if g.shoals.len() > 400 {
            g.shoals.retain(|k, _| (k.0 - a).abs() <= n && (k.1 - b).abs() <= n);
        }
        let by = Some(hero).filter(|p| p.y < WATER + 0.3);
        for i in a - n..=a + n {
            for j in b - n..=b + n {
                if let Some(s) = g.shoals.entry((i, j)).or_insert_with(|| school(i, j)) {
                    if (s.at[0] - eye.x).hypot(s.at[1] - eye.z) < SEEN + s.room {
                        self.swimming.extend(s.fish.iter().filter_map(|f| s.swims(f, moment, by)));
                    }
                }
            }
        }
    }
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>) {
        for (mesh, l) in self.weeds.iter().zip(&self.beds) {
            if !l.is_empty() {
                s.crowds.push(Crowd { clusters: &[], mesh, caster: None, instances: l, height: 0.4, radius: 0.8, shadow: false, apart: [0.0, SEEN] });
            }
        }
        if !self.swimming.is_empty() {
            s.crowds.push(Crowd { clusters: &[], mesh: &self.fish, caster: None, instances: &self.swimming, height: 0.0, radius: 0.7, shadow: false, apart: [0.0, SEEN] });
        }
    }
}

#[test]
fn fish_stay_in_the_water_and_weeds_below_its_surface() {
    let (mut fish, mut weeds) = (0, 0);
    for (x, z) in [(1540.0f32, 890.0f32), (2180.0, -585.0), (540.0, -2020.0), (285.0, 1062.0)] {
        for i in -4..=4 {
            for j in -4..=4 {
                if let Some(s) = school((x / WATERS) as i32 + i, (z / WATERS) as i32 + j) {
                    for f in &s.fish {
                        for k in 0..90 {
                            let t = 4.0e5 + k as f64 * 7.3;
                            let by = (k % 3 == 0).then(|| v3(s.at[0], WATER - 0.4, s.at[1]));
                            let Some(q) = s.swims(f, t, by) else { continue };
                            let floor = soil(q.pos.x, q.pos.z);
                            assert!(q.pos.y - f.long * 0.15 > floor && q.pos.y + f.long * 0.19 < WATER, "{:?} over {floor}", q.pos);
                            // no fish jumps from one place to another
                            if let Some(n) = s.swims(f, t + 0.03, by) {
                                assert!((n.pos - q.pos).len() < 0.12, "{:?} {:?}", q.pos, n.pos);
                            }
                            fish += 1;
                        }
                    }
                }
                for (k, l) in sow((x / BED) as i32 + i, (z / BED) as i32 + j).iter().enumerate() {
                    for w in l {
                        assert!(w.pos.y + w.scale * [1.0, 0.42][k] < WATER, "{:?} {}", w.pos, w.scale);
                        weeds += 1;
                    }
                }
            }
        }
    }
    assert!(fish > 3000 && weeds > 300, "{fish} fish and {weeds} weeds");
}
