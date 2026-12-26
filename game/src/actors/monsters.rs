//! The shapes of those that are not animals: bones, robes, rocks, slime, spiders, bulls on two legs, and dragons.

use super::clay::*;
use super::fauna::{Creature, Frame, Piece};
use ink::mesh::mat;
use ink::sculpt::*;
use ink::*;

const X: Vec3 = v3(1., 0., 0.);
const Y: Vec3 = v3(0., 1., 0.);
const Z: Vec3 = v3(0., 0., 1.);
const SIDES: [(f32, &str); 2] = [(-1.0, "R"), (1.0, "L")];

pub fn shape(name: &str, f: &Frame) -> Option<Creature> {
    let c = |clay, keep: Box<dyn Fn(u32) -> bool>| Some(Creature { clay, keep, puff: Box::new(|_| false) });
    match name {
        "slime" => c(slime(f), Box::new(|k| k >= 11)),
        "spider" | "broodqueen" => c(spider(f, name == "broodqueen"), Box::new(|_| false)),
        "wraith" => c(wraith(f), Box::new(|k| matches!(k, 3 | 4 | 15))),
        "golemrune" | "golemcrystal" | "golemobsidian" => {
            let stays: Vec<bool> = f.pieces.iter().map(|p| p.glow > 0.3 || p.n < 60 && p.bone != f.id("head")).collect();
            c(golem(f, name), Box::new(move |k| stays[k as usize]))
        }
        "minotaur" | "asterion" => {
            let stays: Vec<bool> = f.pieces.iter().map(|p| {
                let hand = ["wpn", "gripR", "handL", "tipL", "fingL"].iter().any(|n| p.bone == f.id(n));
                hand || p.cloth != 0 || p.n == 119 || p.bone == f.id("hips") && p.n == 24
            }).collect();
            c(minotaur(f), Box::new(move |k| stays[k as usize]))
        }
        "skeleton" | "skeletonhelm" | "skeletonarcher" | "bonelord" | "lich" | "cantor" => {
            let robed = matches!(name, "lich" | "cantor");
            let stays: Vec<bool> = f.pieces.iter().map(|p| {
                let limb = ["hips", "chest", "head", "armR", "armL", "foreR", "foreL", "legR", "legL", "shinR", "shinL"].iter().any(|n| p.bone == f.id(n));
                let gold = p.colour.0 as i32 - p.colour.2 as i32 > 100;
                !(limb && p.cloth == 0 && p.glow < 0.3 && !gold || robed && p.cloth != 0 && p.bone != f.id("wpn"))
            }).collect();
            let mut l = bones(f, robed);
            if robed {
                l.extend(robes(f));
            }
            c(l, Box::new(move |k| stays[k as usize]))
        }
        "dragon" => {
            let wing = |p: &Piece| p.n == 13;
            let stays: Vec<bool> = f.pieces.iter().map(|p| wing(p)).collect();
            let puff: Vec<bool> = f.pieces.iter().map(wing).collect();
            Some(Creature { clay: dragon(f), keep: Box::new(move |k| stays[k as usize]), puff: Box::new(move |k| puff[k as usize]) })
        }
        _ => None,
    }
}
fn speck(p: Vec3, k: f32) -> f32 {
    (noise((p.x * k + p.z * k * 0.7) as f64, (p.y * k - p.z * k * 0.5) as f64) - 0.5) as f32 * 2.0
}
/// Large eyes with light in them, on both sides of a head.
#[allow(clippy::too_many_arguments)]
fn eyes(bone: usize, at: Vec3, ahead: Vec3, r: Vec3, iris: u32, step: f32, m: u8, slit: bool) -> Clay {
    let look = move |s: f32| v3(ahead.x * s, ahead.y, ahead.z).norm();
    let mid = move |s: f32| v3(at.x * s, at.y, at.z);
    let mut e = clay(step, m, move |s| {
        let sd = s.p.x.signum();
        let q = s.p - mid(sd);
        let o = look(sd);
        let side = v3(o.z, 0., -o.x).norm();
        let (x, v) = (q.dot(side) / r.x, q.y / r.y);
        if (x + 0.30).hypot(v - 0.42) < 0.24 || (x - 0.32).hypot(v + 0.42) < 0.13 {
            flat(0xffffff)
        } else if (x / if slit { 0.13 } else { 0.40 }).hypot(v / if slit { 0.74 } else { 0.48 }) < 1.0 {
            flat(0x10080f)
        } else if x.hypot(v) < 0.80 {
            flat(iris).lit(lerp(0.60, 1.30, ease(0.5, -0.7, v)))
        } else {
            flat(0x160c14)
        }
    });
    for s in [-1.0f32, 1.0] {
        e.lean(bone, mid(s), r, Quat::between(Z, look(s)), 0.001);
    }
    e
}

fn slime(f: &Frame) -> Vec<Clay> {
    let b = f.id("body");
    let mut c = clay(0.021, mat::JELLY, |s| row(19).to(6, ease(0.05, 0.75, s.p.y)).lit(1.0 + 0.25 * ease(0.6, 1.1, s.p.y)));
    c.egg(b, v3(0., 0.40, 0.), v3(0.80, 0.72, 0.80), 0.1);
    c.egg(b, v3(0., 0.20, 0.), v3(0.86, 0.30, 0.86), 0.35);
    // it runs out at the bottom, in folds that have stopped halfway
    for i in 0..13 {
        let a = i as f32 / 13.0 * TAU;
        let j = (i as f32 * 2.7).sin();
        let r = 0.80 + 0.05 * j;
        c.egg(b, v3(a.sin() * r, 0.065, a.cos() * r), v3(0.17 + 0.03 * j, 0.085 + 0.02 * j, 0.17 + 0.03 * j), 0.13);
        if i % 3 == 1 {
            c.rod(b, v3(a.sin() * 0.70, 0.56 + 0.06 * j, a.cos() * 0.70), v3(a.sin() * 0.83, 0.16, a.cos() * 0.83), 0.050, 0.095, 0.10);
        }
    }
    c.hollow(v3(0., -0.5, 0.), 1.3, 0.03, |p| p.y - 0.0);
    // bubbles inside, seen as bumps
    for (x, y, z, r) in [(-0.45f32, 0.86f32, 0.24f32, 0.060f32), (0.52, 0.70, -0.32, 0.075), (0.18, 0.98, -0.36, 0.055), (-0.62, 0.48, -0.42, 0.080)] {
        c.egg(b, v3(x, y, z), Vec3::ONE * r, 0.05);
    }
    let e = eyes(b, c.touch(v3(0.75, 0.62, 2.0), v3(0.0, 0.45, 0.0)) - v3(0.33, 0.0, 0.94) * 0.028, v3(0.33, 0.06, 0.94), v3(0.120, 0.168, 0.070), 0x3a2a5a, 0.0085, mat::PLAIN, false);
    // a small open mouth, and cheeks that blush
    let mut m = clay(0.0070, mat::PLAIN, |s| if s.p.y < 0.352 { flat(0xe0707c) } else { flat(0x7a2433) });
    let p = c.touch(v3(0., 0.36, 2.0), v3(0., 0.36, 0.));
    m.egg(b, p - v3(0., 0., 0.012), v3(0.062, 0.040, 0.022), 0.002);
    let mut k = clay(0.011, mat::PLAIN, |_| flat(0xf08a9a));
    for s in [-1.0f32, 1.0] {
        let p = c.touch(v3(s * 1.15, 0.36, 2.0), v3(0., 0.36, 0.));
        k.lean(b, p - v3(s * 0.50, 0., 0.86) * 0.012, v3(0.070, 0.036, 0.018), Quat::between(Z, v3(s * 0.50, 0.05, 0.86).norm()), 0.002);
    }
    vec![c, e, m, k]
}

fn spider(f: &Frame, queen: bool) -> Vec<Clay> {
    let (body, head, tail) = (f.id("body"), f.id("head"), f.id("tail"));
    let (dark, mark) = if queen { (12, 16) } else { (11, 15) };
    let joint = 29;
    let mut c = clay(0.0150, mat::FUR, move |s| {
        let q = s.p - v3(0., 0.90, -0.80);
        if s.bone == tail {
            // hourglasses in a row along the back, and pale bands
            let k = (q.z * 7.4 + 0.4).sin().abs();
            let w = lerp(0.03, 0.12, k) * ease(0.62, 0.20, q.z.abs());
            if s.n.y > 0.45 && q.x.abs() < w {
                return row(mark);
            }
            return row(3).to(dark, 0.75 * ease(0.2, 0.9, (q.z * 15.0 + q.x.abs() * 7.0).sin()) * ease(-0.5, 0.2, s.n.y));
        }
        if s.bone == head { row(dark) } else { row(3).to(dark, ease(0.65, 0.80, s.p.y) * 0.8) }
    });
    c.blend = 0.05;
    c.weave = Some(Box::new(|s| [s.p.x.atan2(s.p.y - 0.4) * 0.35, s.p.z]));
    c.egg(body, v3(0., 0.63, 0.06), v3(0.27, 0.185, 0.33), 0.1);
    c.egg(body, v3(0., 0.72, 0.02), v3(0.17, 0.13, 0.22), 0.12);
    c.egg(head, v3(0., 0.665, 0.42), v3(0.185, 0.155, 0.175), 0.09);
    c.egg(head, v3(0., 0.745, 0.44), v3(0.135, 0.105, 0.115), 0.06);
    c.rod(body, v3(0., 0.68, -0.20), v3(0., 0.74, -0.36), 0.070, 0.085, 0.06);
    let fat = if queen { 1.10 } else { 1.0 };
    c.egg(tail, v3(0., 0.88, -0.76), v3(0.455, 0.430, 0.55) * fat, 0.10);
    c.egg(tail, v3(0., 0.92, -1.10), v3(0.30, 0.30, 0.33) * fat, 0.20);
    for x in [-0.05f32, 0.05] {
        c.rod(tail, v3(x, 0.78, -1.36 * fat), v3(x * 1.5, 0.72, -1.50 * fat), 0.045, 0.018, 0.03);
    }
    // hair on the abdomen
    let n = 70;
    for i in 0..n {
        let y = 1.0 - (i as f32 + 0.5) / n as f32 * 1.55;
        let r = (1.0 - y * y).max(0.0).sqrt();
        let a = i as f32 * 2.399;
        let d = v3(a.sin() * r, y, a.cos() * r);
        let p = v3(0., 0.88, -0.76) + d.scale(v3(0.445, 0.420, 0.54) * fat);
        c.horn(tail, p, d + v3(0., 0.1, -0.8), v3(0., -0.2, -0.4), 0.12, 0.015, 0.018);
    }
    if queen {
        for i in 0..7 {
            let t = i as f32 / 6.0;
            c.horn(tail, v3(0., 1.30 - 0.30 * (t - 0.35) * (t - 0.35) * 2.0, lerp(-0.42, -1.25, t)), v3(0., 1.0, -0.45), v3(0., 0., -0.8), 0.24 - 0.10 * t, 0.036, 0.04);
        }
    }
    // palps
    for s in [-1.0f32, 1.0] {
        c.limb(head, &[(v3(s * 0.12, 0.60, 0.54), 0.034), (v3(s * 0.17, 0.66, 0.68), 0.028), (v3(s * 0.15, 0.50, 0.78), 0.022)], 0.03);
    }
    // legs: thigh, knee, shin and a pointed foot, each with its own bristles
    let mut l = clay(0.0130, mat::FUR, move |s| {
        let knee = f32::max(ease(0.985, 1.02, s.p.y), 0.0);
        row(0).to(8, ease(1.05, 0.55, s.p.y) * 0.9).lit(1.0 - 0.12 * knee)
    });
    l.blend = 0.04;
    l.weave = Some(Box::new(|s| [s.n.x.atan2(s.n.z) * 0.05, s.p.x.abs() + s.p.y]));
    let mut j = clay(0.0100, mat::PLAIN, move |_| row(joint));
    j.blend = 0.03;
    for i in 0..4 {
        for (s, n) in SIDES {
            let id = |k: &str| f.id(&format!("{k}{n}{i}"));
            let at = |k: &str| f.at(&format!("{k}{n}{i}"));
            let (a, b, k) = (at("a"), at("b"), at("c"));
            let out = v3(a.x, 0., a.z).norm();
            let end = k + (k - b).scale(v3(0.32, 0., 0.32)) + v3(0., -k.y + 0.012, 0.);
            let q = queen as u8 as f32;
            l.limb(id("a"), &[(a.lerp(b, 0.02), 0.050), (a.lerp(b, 0.45) + v3(0., 0.035, 0.), 0.062 + 0.008 * q), (a.lerp(b, 0.90), 0.040)], 0.04);
            l.limb(id("b"), &[(b.lerp(k, 0.06), 0.038), (b.lerp(k, 0.40) + v3(0., 0.02, 0.), 0.046 + 0.006 * q), (b.lerp(k, 0.98), 0.027)], 0.04);
            l.limb(id("c"), &[(k, 0.027), (k.lerp(end, 0.5) + out * 0.02, 0.022), (end, 0.006)], 0.03);
            j.egg(id("b"), b, Vec3::ONE * 0.047, 0.01);
            j.egg(id("c"), k, Vec3::ONE * 0.031, 0.01);
            for m in 0..14 {
                let t = (m as f32 + 0.5) / 14.0;
                let g = m as f32 * 2.399;
                let o = v3(g.sin(), 0.35, g.cos()).norm();
                l.horn(id("a"), a.lerp(b, 0.15 + t * 0.75) + v3(0., 0.03, 0.) + o * 0.042, o + out * 0.7 + v3(0., 0.3, 0.), Vec3::ZERO, 0.075, 0.0085, 0.010);
                l.horn(id("b"), b.lerp(k, 0.10 + t * 0.80) + o * 0.030, o * 0.8 + (k - b).norm(), Vec3::ZERO, 0.070, 0.0080, 0.010);
                if m < 9 {
                    l.horn(id("c"), k.lerp(end, 0.05 + t * 1.2) + o * 0.016, o * 0.7 + (end - k).norm(), Vec3::ZERO, 0.045, 0.0060, 0.008);
                }
            }
            let _ = s;
        }
    }
    // fangs
    let mut t = clay(0.0070, mat::PLAIN, move |s| if s.p.y > 0.50 { row(dark).lit(1.25) } else { flat(0xe4dac2).lit(lerp(0.65, 1.1, ease(0.30, 0.48, s.p.y))) });
    for s in [-1.0f32, 1.0] {
        t.egg(head, v3(s * 0.066, 0.585, 0.565), v3(0.054, 0.070, 0.050), 0.02);
        t.horn(head, v3(s * 0.070, 0.535, 0.590), v3(s * 0.12, -1.0, 0.10), v3(-s * 0.35, 0., -0.9), 0.25, 0.026, 0.012);
    }
    // eight eyes that glow, the middle pair the largest
    let mut e = clay(0.0062, mat::GLOW, |s| {
        let hot = s.n.dot(v3(-0.35, 0.65, 0.67)) > 0.93;
        if hot { flat(0xffffff) } else { flat(0xff4a3a).lit(lerp(0.55, 1.25, ease(-0.6, 0.6, s.n.y))) }
    });
    for s in [-1.0f32, 1.0] {
        for (x, y, z, r) in [(0.066f32, 0.700f32, 0.588f32, 0.048f32), (0.150, 0.735, 0.530, 0.032), (0.062, 0.805, 0.528, 0.026), (0.128, 0.822, 0.470, 0.020)] {
            e.egg(head, v3(s * x, y, z), Vec3::ONE * r, 0.001);
        }
    }
    vec![c, l, j, t, e]
}

/// Cloth around an upright body: a radius and a depth at every height, with folds that grow downwards.
struct Robe {
    /// Height, half width, half depth, middle of the depth.
    line: Vec<[f32; 4]>,
    folds: f32,
    count: f32,
    /// How ragged the hem is, in metres.
    ragged: f32,
}
impl Robe {
    fn at(&self, y: f32) -> [f32; 4] {
        let l = &self.line;
        let i = l.iter().position(|q| q[0] >= y).unwrap_or(l.len() - 1).max(1);
        let t = ease(l[i - 1][0], l[i][0], y);
        std::array::from_fn(|k| lerp(l[i - 1][k], l[i][k], if k == 0 { ((y - l[i - 1][0]) / (l[i][0] - l[i - 1][0])).clamp(0.0, 1.0) } else { t }))
    }
    fn dist(&self, p: Vec3) -> f32 {
        let (lo, hi) = (self.line[0][0], self.line[self.line.len() - 1][0]);
        let [_, w, d, z] = self.at(p.y);
        let q = v3(p.x, 0., p.z - z);
        let a = q.x.atan2(q.z);
        let down = ((hi - p.y) / (hi - lo)).clamp(0.0, 1.0);
        let fold = self.folds * down.powf(1.4) * ((a * self.count + (p.y * 3.0).sin() * 0.7).sin() + 0.45 * (a * (self.count * 2.0 - 1.0) + 1.7).sin());
        let l = (q.x / w).hypot(q.z / d);
        let r = (l - 1.0) * w.min(d) * (q.flat() / (l * w.min(d)).max(1e-5)).clamp(1.0, 1.6) - fold;
        let hem = lo + self.ragged * (0.5 + 0.5 * (a * 7.0 + 0.6).sin() * (a * 3.0).cos()) + self.ragged * 0.35 * (a * 19.0).sin();
        cut(r * 0.72, (p.y - hi).max(hem - p.y), 0.014)
    }
}
/// A lump that is a slice of a larger shape, so that the slices can hang on different bones.
fn slice(c: &mut Clay, r: &std::sync::Arc<Robe>, parts: &[(usize, f32, f32)]) {
    for &(bone, lo, hi) in parts {
        let k = r.clone();
        let w = (0..=8).map(|i| { let q = k.at(lerp(lo, hi, i as f32 / 8.0)); q[1].max(q[2]) + q[3].abs() }).fold(0.0, f32::max) + 0.06;
        let mid = v3(0., (lo + hi) * 0.5, 0.);
        let half = (hi - lo) * 0.5;
        c.lump(bone, mid, w.hypot(half + 0.04), 0.0004, move |p| cut(k.dist(p), (p.y - mid.y).abs() - half - 0.004, 0.002));
    }
}
/// A hood with its opening in front, and darkness inside.
fn hood(c: &mut Clay, dark: &mut Clay, bone: usize, at: Vec3, r: Vec3, tip: f32) {
    c.egg(bone, at, r, 0.05);
    c.horn(bone, at + v3(0., r.y * 0.62, -r.z * 0.45), v3(0., 0.45, -1.0), v3(0., -1.3, -0.2), tip, r.x * 0.62, 0.08);
    c.egg(bone, at + v3(0., -r.y * 0.78, -0.02), v3(r.x * 0.88, r.y * 0.42, r.z * 0.92), 0.08);
    // the rim is thicker and hangs a little over the brow
    let (n, m) = (22, at + v3(0., -r.y * 0.10, r.z * 0.70));
    let pts: Vec<(Vec3, f32)> = (0..=n).map(|i| {
        let a = i as f32 / n as f32 * TAU;
        (m + v3(a.sin() * r.x * 0.70, a.cos() * r.y * if a.cos() > 0.0 { 0.80 } else { 0.72 }, 0.035 * a.cos() - 0.02), r.x * 0.105)
    }).collect();
    c.limb(bone, &pts, 0.025);
    let q = m + v3(0., 0., r.z * 0.10);
    let k = v3(r.x * 0.62, r.y * 0.72, r.z * 0.90);
    c.hollow(q, k.y.max(k.z) + 0.01, 0.03, move |p| egg(p, q, k));
    dark.egg(bone, at + v3(0., -r.y * 0.08, r.z * 0.02), v3(r.x * 0.80, r.y * 0.80, r.z * 0.80), 0.02);
}
/// A wide sleeve that opens downwards, with folds.
fn sleeve(c: &mut Clay, bones: [usize; 2], a: Vec3, e: Vec3, end: Vec3, r: [f32; 3]) {
    c.limb(bones[0], &[(a, r[0]), (e, r[1])], 0.05);
    let d = (end - e).norm();
    let len = (end - e).len();
    let side = d.cross(Z).norm();
    let up = side.cross(d);
    let shape = move |p: Vec3, inner: f32| {
        let q = p - e;
        let t = q.dot(d);
        let k = (t / len).clamp(0.0, 1.0);
        let (x, y) = (q.dot(side), q.dot(up) - 0.10 * k * k * len);
        let w = lerp(r[1], r[2], k * k) - inner;
        let g = x.atan2(y);
        let l = x.hypot(y * 0.80) - w - 0.007 * k * (g * 6.0).sin();
        cut(l * 0.80, (t - len - 0.02 * (g * 2.0).cos()).max(-t - 0.03), 0.008)
    };
    c.lump(bones[1], e.lerp(end, 0.5), len * 0.5 + r[2] * 1.5, 0.04, move |p| shape(p, 0.0));
    c.hollow(end, r[2] * 1.4, 0.008, move |p| {
        let t = (p - e).dot(d) / len;
        cut(shape(p - d * 0.03, 0.016), (0.55 - t) * len, 0.01)
    });
}
fn wraith(f: &Frame) -> Vec<Clay> {
    let (body, t0, t1, head) = (f.id("body"), f.id("t0"), f.id("t1"), f.id("head"));
    let paint = |s: &Spot| {
        // fades towards ice at the hem
        let k = ease(0.55, -0.25, s.p.y);
        let d = row(3).to(15, ease(1.0, 1.9, s.p.y) * 0.6);
        if k > 0.05 { row(3).to(23, k * 0.70).lit(1.0 + 0.2 * k) } else { d }
    };
    let mut c = clay(0.0150, mat::CLOTH, paint);
    c.blend = 0.10;
    let r = std::sync::Arc::new(Robe {
        line: vec![[-0.30, 0.330, 0.270, -0.14], [0.10, 0.345, 0.290, -0.10], [0.55, 0.285, 0.240, -0.06], [0.95, 0.215, 0.180, -0.02], [1.20, 0.200, 0.160, 0.0], [1.45, 0.245, 0.165, 0.0], [1.58, 0.235, 0.140, 0.0], [1.68, 0.120, 0.105, 0.0]],
        folds: 0.034,
        count: 9.0,
        ragged: 0.34,
    });
    slice(&mut c, &r, &[(body, 0.86, 1.68), (t0, 0.42, 0.88), (t1, -0.32, 0.44)]);
    // tatters that hang below
    for i in 0..11 {
        let a = i as f32 / 11.0 * TAU;
        c.horn(t1, v3(a.sin() * 0.28, 0.02, -0.12 + a.cos() * 0.22), v3(a.sin() * 0.20, -1.0, a.cos() * 0.2 - 0.15), v3(0., 0., -0.5), 0.42 + 0.12 * (i as f32 * 1.9).sin(), 0.052, 0.05);
    }
    // a mantle in two ragged layers
    for (y, w, k) in [(1.56f32, 0.30f32, 13.0f32), (1.63, 0.24, 10.0)] {
        let mid = v3(0., y - 0.06, 0.);
        c.lump(body, mid, w + 0.10, 0.03, move |p| {
            let q = p - v3(0., y, 0.01);
            let a = q.x.atan2(q.z);
            let r = q.x.hypot(q.z * 1.45);
            let e = (r - (w - 0.62 * (q.y + 0.10))) * 0.72;
            let hem = -0.19 + 0.045 * (a * k).sin() + 0.02 * (a * 5.0).cos();
            cut(e, (q.y - 0.06).max(hem - q.y), 0.012)
        });
    }
    let mut d = clay(0.014, mat::PLAIN, |_| flat(0x0b0812));
    hood(&mut c, &mut d, head, v3(0., 1.85, 0.0), v3(0.205, 0.235, 0.215), 0.30);
    let mut h = clay(0.0065, mat::GLOW, |s| row(23).lit(lerp(0.75, 1.15, ease(1.15, 0.9, s.p.y))));
    for (s, n) in SIDES {
        let (a, e) = (f.at(&format!("arm{n}")), f.at(&format!("fore{n}")));
        let end = e + v3(s * 0.05, -0.20, 0.10);
        sleeve(&mut c, [f.id(&format!("arm{n}")), f.id(&format!("fore{n}"))], a, e, end, [0.085, 0.085, 0.135]);
        // a long thin hand of light
        let b = f.id(&format!("fore{n}"));
        let palm = e + v3(s * 0.025, -0.15, 0.07);
        h.limb(b, &[(e, 0.022), (palm, 0.026)], 0.03);
        h.egg(b, palm + v3(0., -0.02, 0.005), v3(0.034, 0.042, 0.022), 0.03);
        for i in 0..4 {
            let k = i as f32 - 1.5;
            let p = palm + v3(k * 0.017, -0.045, 0.012);
            let q = p + v3(k * 0.022, -0.075, 0.035);
            h.limb(b, &[(p, 0.0100), (q, 0.0085)], 0.010);
            h.horn(b, q, v3(k * 0.12, -1.0, 0.15), v3(0., -0.2, -0.9), 0.115, 0.0088, 0.006);
        }
        h.horn(b, palm + v3(-s * 0.026, -0.010, 0.012), v3(-s * 0.65, -0.65, 0.45), v3(0., -0.8, 0.), 0.105, 0.0105, 0.012);
    }
    vec![c, d, h]
}

/// A skeleton. In a robe only what can be seen of it.
fn bones(f: &Frame, robed: bool) -> Vec<Clay> {
    let (hips, chest, head) = (f.id("hips"), f.id("chest"), f.id("head"));
    let hz = f.at("head").z - 0.006;
    let paint = |s: &Spot| row(0).to(2, 0.5).lit(lerp(0.80, 1.03, s.open) - 0.10 * speck(s.p, 26.0).max(0.0));
    let mut all = Vec::new();
    let mut c = clay(0.0062, mat::PLAIN, paint);
    c.blend = 0.012;
    let k = |x: f32, y: f32, z: f32| v3(x, y, z + hz);
    // the skull: large sockets, high cheekbones, a small jaw
    let mut h = clay(0.0054, mat::PLAIN, paint);
    h.egg(head, k(0., 2.030, -0.010), v3(0.112, 0.108, 0.128), 0.03);
    h.egg(head, k(0., 1.965, 0.060), v3(0.082, 0.070, 0.074), 0.05);
    h.egg(head, k(0., 1.902, 0.092), v3(0.046, 0.040, 0.046), 0.035);
    for s in [-1.0f32, 1.0] {
        h.limb(head, &[(k(s * 0.040, 1.932, 0.122), 0.014), (k(s * 0.074, 1.936, 0.098), 0.0165), (k(s * 0.097, 1.950, 0.040), 0.010), (k(s * 0.100, 1.965, -0.010), 0.008)], 0.016);
        h.limb(head, &[(k(s * 0.012, 2.018, 0.118), 0.011), (k(s * 0.050, 2.026, 0.112), 0.013), (k(s * 0.090, 1.998, 0.078), 0.011)], 0.020);
        h.limb(head, &[(k(s * 0.088, 1.945, 0.000), 0.014), (k(s * 0.075, 1.862, 0.026), 0.0145), (k(s * 0.040, 1.838, 0.092), 0.0145), (k(0., 1.836, 0.118), 0.0165)], 0.020);
        let e = k(s * 0.043, 1.978, 0.118);
        h.hollow(e, 0.05, 0.010, move |p| egg(p, e, v3(0.033, 0.034, 0.050)));
        let n = k(s * 0.0085, 1.934, 0.150);
        h.hollow(n, 0.04, 0.004, move |p| rod(n + v3(0., 0.014, -0.004), n + v3(s * 0.004, -0.008, 0.), 0.004, 0.009).dist(p));
        let t = k(s * 0.125, 1.985, 0.030);
        h.hollow(t, 0.05, 0.030, move |p| egg(p, t, v3(0.026, 0.044, 0.044)));
    }
    let gap = k(0., 1.868, 0.110);
    h.hollow(gap, 0.08, 0.006, move |p| slab(p, gap, v3(0.052, 0.0045, 0.06), 0.004));
    let mut inside = clay(0.0085, mat::PLAIN, |_| flat(0x150f1a));
    inside.egg(head, k(0., 1.985, 0.040), v3(0.074, 0.055, 0.076), 0.02);
    let mut teeth = clay(0.0034, mat::PLAIN, |s| flat(0xf4ecd8).lit(lerp(0.75, 1.0, s.open)));
    for i in 0..10 {
        let a = (i as f32 - 4.5) * 0.235;
        let p = |r: f32, y: f32| k(a.sin() * r, y, 0.088 + a.cos() * r * 1.02);
        teeth.egg(head, p(0.0465, 1.8790), v3(0.0052, 0.0110, 0.0048), 0.001);
        teeth.egg(head, p(0.0450, 1.8585), v3(0.0048, 0.0100, 0.0046), 0.001);
    }
    all.extend([h, inside, teeth]);
    // neck
    for i in 0..5 {
        let y = 1.690 + i as f32 * 0.036;
        let b = if i < 3 { chest } else { head };
        c.egg(b, v3(0., y, -0.025), v3(0.026, 0.0150, 0.024), 0.010);
        c.rod(b, v3(0., y, -0.040), v3(0., y - 0.012, -0.066), 0.0070, 0.0050, 0.008);
        c.rod(b, v3(-0.034, y, -0.028), v3(0.034, y, -0.028), 0.0060, 0.0060, 0.008);
    }
    for (s, n) in SIDES {
        let id = |b: &str| f.id(&format!("{b}{n}"));
        let at = |b: &str| f.at(&format!("{b}{n}"));
        // forearm: two bones that cross a little
        let (e, w) = (at("fore"), at("hand"));
        c.egg(id("fore"), e + v3(0., 0.004, -0.006), v3(0.026, 0.024, 0.022), 0.015);
        for (q, r) in [(1.0f32, 0.0100f32), (-1.0, 0.0085)] {
            let a = v3(q * 0.013, -0.02, 0.0);
            let b = v3(-q * 0.004, 0.035, q * 0.013);
            c.limb(id("fore"), &[(e + a, r * 1.5), (e.lerp(w, 0.16) + a, r), (e.lerp(w, 0.55) + v3(q * 0.012, 0., 0.004), r * 0.92), (w + b, r * 1.25), (w + b.scale(v3(1.5, 0.3, 1.0)), r * 1.45)], 0.010);
        }
        if robed {
            continue;
        }
        // shoulder and upper arm
        let a = at("arm");
        c.limb(id("arm"), &[(a + v3(0., -0.004, 0.), 0.030), (a.lerp(e, 0.12), 0.0185), (a.lerp(e, 0.5) + v3(0., 0., 0.004), 0.0145), (a.lerp(e, 0.88), 0.0165)], 0.018);
        for q in [-1.0f32, 1.0] {
            c.egg(id("arm"), e + v3(q * 0.017, 0.022, 0.), v3(0.015, 0.017, 0.017), 0.012);
        }
        // collarbone and shoulder blade
        c.limb(chest, &[(v3(s * 0.016, 1.632, 0.078), 0.0135), (v3(s * 0.085, 1.668, 0.066), 0.0095), (v3(s * 0.150, 1.672, 0.026), 0.0095), (v3(s * 0.196, 1.684, 0.004), 0.0140)], 0.012);
        c.lean(chest, v3(s * 0.108, 1.572, -0.092), v3(0.050, 0.082, 0.0085), Quat::axis(Y, s * 0.35) * Quat::axis(Z, -s * 0.22), 0.012);
        c.limb(chest, &[(v3(s * 0.050, 1.606, -0.106), 0.0085), (v3(s * 0.140, 1.650, -0.092), 0.0100), (v3(s * 0.196, 1.686, -0.024), 0.0125)], 0.012);
        // leg
        let (l, kn, an) = (at("leg"), at("shin"), v3(at("leg").x, 0.075, -0.012));
        c.egg(id("leg"), l + v3(s * 0.004, 0.004, 0.), Vec3::ONE * 0.030, 0.012);
        c.limb(id("leg"), &[(l + v3(s * 0.030, -0.008, 0.), 0.024), (l.lerp(kn, 0.14) + v3(s * 0.016, 0., 0.), 0.0200), (l.lerp(kn, 0.5) + v3(s * 0.004, 0., 0.006), 0.0165), (l.lerp(kn, 0.88), 0.0200)], 0.022);
        for q in [-1.0f32, 1.0] {
            c.egg(id("leg"), kn + v3(q * 0.021, 0.026, -0.004), v3(0.0205, 0.023, 0.026), 0.014);
        }
        c.egg(id("shin"), kn + v3(0., 0.012, 0.030), v3(0.0185, 0.0215, 0.0120), 0.008);
        c.limb(id("shin"), &[(kn + v3(0., -0.018, -0.004), 0.031), (kn.lerp(an, 0.13), 0.0200), (kn.lerp(an, 0.55) + v3(0., 0., 0.004), 0.0145), (an, 0.0190)], 0.018);
        c.limb(id("shin"), &[(kn + v3(s * 0.030, -0.030, -0.012), 0.0115), (kn.lerp(an, 0.5) + v3(s * 0.026, 0., -0.010), 0.0070), (an + v3(s * 0.020, -0.010, -0.004), 0.0115)], 0.010);
        c.egg(id("shin"), v3(l.x, 0.034, -0.040), v3(0.023, 0.026, 0.032), 0.020);
        c.egg(id("shin"), v3(l.x, 0.044, 0.022), v3(0.030, 0.022, 0.034), 0.020);
        for i in 0..5 {
            let q = i as f32 - 2.0;
            let (p0, p1) = (v3(l.x + q * 0.0105, 0.036, 0.040), v3(l.x + q * 0.0155 + s * 0.004, 0.018, 0.096 - 0.004 * (q * s + 2.0)));
            c.limb(id("shin"), &[(p0, 0.0088), (p0.lerp(p1, 0.5), 0.0064), (p1, 0.0092)], 0.007);
            c.limb(id("shin"), &[(p1, 0.0088), (p1 + v3(q * 0.002, -0.006, 0.026), 0.0060), (p1 + v3(q * 0.002, -0.008, 0.046), 0.0066)], 0.005);
        }
    }
    if !robed {
        // the spine, with a wing on each side of every part
        for i in 0..14 {
            let t = i as f32 / 13.0;
            let y = lerp(1.115, 1.665, t);
            let z = -0.045 - 0.045 * ease(0.15, 0.75, t) + 0.030 * ease(0.80, 1.0, t);
            let b = if y < 1.335 { hips } else { chest };
            let r = lerp(1.15, 0.85, t);
            c.egg(b, v3(0., y, z), v3(0.030, 0.0178, 0.027) * r, 0.008);
            c.rod(b, v3(0., y, z - 0.015), v3(0., y - 0.014, z - 0.050), 0.0085, 0.0055, 0.008);
            c.rod(b, v3(-0.042 * r, y + 0.004, z - 0.010), v3(0.042 * r, y + 0.004, z - 0.010), 0.0065, 0.0065, 0.008);
        }
        // ribs: from the spine around to the breastbone, the lowest two end in the air
        for i in 0..8 {
            let t = i as f32 / 7.0;
            let y = lerp(1.648, 1.372, t);
            let w = [0.078, 0.104, 0.120, 0.128, 0.131, 0.129, 0.123, 0.113][i];
            let d = [0.062, 0.082, 0.096, 0.104, 0.106, 0.103, 0.096, 0.080][i];
            let r = 0.0088;
            let zb = -0.085 + 0.012 * t;
            for s in [-1.0f32, 1.0] {
                let end = if i < 6 { 2.86 } else { 2.05 - 0.25 * (i - 6) as f32 };
                let n = 11;
                let pts: Vec<(Vec3, f32)> = (0..=n).map(|j| {
                    let a = lerp(0.16, end, j as f32 / n as f32);
                    // behind at first, then forward and down
                    let fall = 0.062 * ease(0.2, 2.4, a) - 0.014 * ease(2.3, 2.9, a);
                    (v3(s * a.sin() * w, y - fall, lerp(zb, 0.012, 0.5) - a.cos() * d + 0.012), r * lerp(1.0, 0.80, j as f32 / n as f32))
                }).collect();
                c.limb(chest, &pts, 0.0045);
            }
        }
        c.limb(chest, &[(v3(0., 1.632, 0.082), 0.0165), (v3(0., 1.560, 0.112), 0.0140), (v3(0., 1.440, 0.122), 0.0130), (v3(0., 1.402, 0.118), 0.0070)], 0.010);
        // the pelvis: two bowls with a ring between them
        for s in [-1.0f32, 1.0] {
            c.lean(hips, v3(s * 0.094, 1.088, -0.022), v3(0.062, 0.070, 0.0130), Quat::axis(Y, -s * 0.95) * Quat::axis(X, -0.30), 0.016);
            c.limb(hips, &[(v3(s * 0.034, 1.128, -0.060), 0.0125), (v3(s * 0.098, 1.156, -0.044), 0.0110), (v3(s * 0.142, 1.122, 0.012), 0.0120), (v3(s * 0.130, 1.078, 0.044), 0.0125)], 0.014);
            c.limb(hips, &[(v3(s * 0.106, 1.026, 0.012), 0.0200), (v3(s * 0.060, 1.000, 0.050), 0.0135), (v3(s * 0.010, 0.992, 0.062), 0.0145)], 0.014);
            c.limb(hips, &[(v3(s * 0.098, 1.010, -0.006), 0.0180), (v3(s * 0.064, 0.952, -0.012), 0.0145), (v3(s * 0.034, 0.968, 0.038), 0.0110), (v3(s * 0.012, 0.990, 0.060), 0.0110)], 0.014);
        }
        c.limb(hips, &[(v3(0., 1.108, -0.058), 0.034), (v3(0., 1.046, -0.080), 0.0250), (v3(0., 0.984, -0.066), 0.0090)], 0.02);
    }
    all.push(c);
    all
}
/// What a lich or a cantor wears, in the colours of what the old one wore.
fn robes(f: &Frame) -> Vec<Clay> {
    let (hips, chest, head) = (f.id("hips"), f.id("chest"), f.id("head"));
    let hue = f.pieces.iter().find(|p| p.cloth != 0 && p.bone == hips).unwrap().tint;
    let gold = 0xd8a648;
    let mut c = clay(0.0120, mat::CLOTH, move |s| {
        // hems and a stole with gold along them
        let front = s.p.z > 0.0 && s.p.y < 1.62;
        let x = s.p.x.abs();
        if front && x < 0.078 && s.bone != head && x > 0.066 {
            return flat(gold);
        }
        if front && x < 0.066 && s.bone != head && s.p.y < 1.50 {
            return row(hue).lit(1.45);
        }
        row(hue).lit(1.0 + 0.10 * ease(0.2, 1.0, s.n.y))
    });
    c.blend = 0.05;
    let r = std::sync::Arc::new(Robe {
        line: vec![[-0.03, 0.350, 0.300, -0.01], [0.40, 0.290, 0.245, 0.0], [0.80, 0.215, 0.180, 0.0], [1.10, 0.168, 0.135, 0.0], [1.22, 0.158, 0.128, 0.0], [1.42, 0.195, 0.158, -0.01], [1.60, 0.220, 0.145, -0.01], [1.70, 0.165, 0.110, -0.01], [1.76, 0.080, 0.080, -0.01]],
        folds: 0.022,
        count: 10.0,
        ragged: 0.10,
    });
    slice(&mut c, &r, &[(hips, -0.06, 1.24), (chest, 1.20, 1.77)]);
    // a pointed mantle over the shoulders
    c.lump(chest, v3(0., 1.62, 0.), 0.34, 0.025, |p| {
        let q = p - v3(0., 1.70, -0.01);
        let a = q.x.atan2(q.z);
        let r = q.x.hypot(q.z * 1.40);
        let e = (r - (0.215 - 0.68 * q.y)) * 0.72;
        let hem = -0.115 - 0.055 * (0.5 + 0.5 * (a * 6.0 + PI).cos()).powi(2);
        cut(e, (q.y - 0.05).max(hem - q.y), 0.010)
    });
    let mut d = clay(0.010, mat::PLAIN, |_| flat(0x120e18));
    let mut hd = clay(0.0095, mat::CLOTH, move |s| row(hue).lit(1.0 + 0.10 * ease(0.2, 1.0, s.n.y)));
    let z = f.at("head").z;
    // only the shell of the hood: a skull lives in it
    let at = v3(0., 2.015, z - 0.050);
    hood(&mut hd, &mut d, head, at, v3(0.185, 0.215, 0.195), 0.26);
    let inner = v3(0., 1.985, z + 0.02);
    hd.hollow(inner, 0.26, 0.02, move |p| egg(p, inner, v3(0.150, 0.185, 0.185)));
    let mut g = clay(0.0068, mat::METAL, move |_| flat(gold));
    for (s, n) in SIDES {
        let (a, e, w) = (f.at(&format!("arm{n}")), f.at(&format!("fore{n}")), f.at(&format!("hand{n}")));
        let ids = [f.id(&format!("arm{n}")), f.id(&format!("fore{n}"))];
        sleeve(&mut c, ids, a + v3(-s * 0.02, 0., 0.), e, e.lerp(w, 0.86), [0.078, 0.072, 0.135]);
        // a brooch on each shoulder
        g.egg(chest, v3(s * 0.112, 1.655, 0.102), v3(0.022, 0.022, 0.010), 0.004);
    }
    g.limb(chest, &[(v3(-0.112, 1.652, 0.108), 0.0055), (v3(-0.055, 1.615, 0.140), 0.0055), (v3(0., 1.602, 0.150), 0.0055), (v3(0.055, 1.615, 0.140), 0.0055), (v3(0.112, 1.652, 0.108), 0.0055)], 0.004);
    // a belt of cord with an end that hangs
    let ring: Vec<(Vec3, f32)> = (0..=28).map(|i| {
        let a = i as f32 / 28.0 * TAU;
        (v3(a.sin() * 0.168, 1.205 - 0.012 * a.cos(), a.cos() * 0.138), 0.0125)
    }).collect();
    g.limb(hips, &ring, 0.004);
    g.limb(hips, &[(v3(0.03, 1.19, 0.145), 0.010), (v3(0.035, 1.05, 0.165), 0.009), (v3(0.032, 0.90, 0.190), 0.009), (v3(0.032, 0.86, 0.196), 0.017)], 0.006);
    vec![c, hd, g]
}

/// A stone with flat faces and worn edges, inside a box.
fn rock(c: &mut Clay, bone: usize, mid: Vec3, r: Vec3, seed: u32, edge: f32) {
    let mut g = Rng::new(seed * 7919 + 13);
    let n = 17;
    let l: Vec<(Vec3, f32)> = (0..n).map(|i| {
        let y = 1.0 - (i as f32 + 0.5) / n as f32 * 2.0;
        let a = i as f32 * 2.399 + g.range(-0.25, 0.25);
        let q = (1.0 - y * y).sqrt();
        let d = (v3(a.sin() * q, y, a.cos() * q) + v3(g.range(-0.2, 0.2), g.range(-0.2, 0.2), g.range(-0.2, 0.2))).norm();
        (d, d.scale(r).len() * g.range(0.80, 0.97))
    }).collect();
    c.lump(bone, mid, r.x.max(r.y).max(r.z) * 1.05, 0.02, move |p| {
        let q = p - mid;
        let mut o = -1e3f32;
        for (d, w) in &l {
            o = cut(o, q.dot(*d) - w, edge);
        }
        o
    });
}
fn golem(f: &Frame, name: &str) -> Vec<Clay> {
    let rune = name == "golemrune";
    let m = if rune { mat::STONE } else { mat::METAL };
    let moss = f.pieces.iter().find(|p| p.bone == f.id("chest") && p.n == 60 && p.lo.y > 2.1).map_or(0, |p| p.tint);
    let seat = |c: &mut Clay| {
        c.grain = Some(Box::new(|p| 0.007 * speck(p, 9.0) + 0.003 * speck(p, 31.0)));
        c.blend = 0.04;
    };
    let mut all = Vec::new();
    for (i, p) in f.pieces.iter().enumerate().filter(|(_, p)| p.glow < 0.3 && (p.n >= 60 || p.bone == f.id("head"))) {
        let tint = p.tint;
        let mut c = clay(0.032, m, move |s| {
            // every face a little lighter or darker, and something that grows on top
            let face = ((s.n.x * 7.0).floor() + (s.n.y * 5.0).floor() * 1.7 + (s.n.z * 6.0).floor() * 2.3).sin();
            let edge = 0.86 + 0.24 * ease(0.72, 1.0, s.open);
            if s.n.y > 0.62 && speck(s.p, 5.0) > if rune { -0.12 } else { 0.30 } && tint != moss {
                return row(moss).lit(1.0 + 0.10 * face);
            }
            row(tint).lit((1.0 + 0.095 * face + 0.08 * speck(s.p, 13.)) * edge)
        });
        seat(&mut c);
        let (mid, r) = ((p.lo + p.hi) * 0.5, (p.hi - p.lo) * 0.5);
        rock(&mut c, p.bone, mid, r * 1.05, i as u32 + 1, r.x.min(r.y) * 0.13);
        // smaller stones that have cracked off and stayed where they were
        if r.x.min(r.y).min(r.z) > 0.18 {
            let mut g = Rng::new(i as u32 + 40);
            for k in 0..5 {
                let d = v3(g.range(-1.0, 1.0), g.range(-0.9, 0.9), g.range(-1.0, 1.0)).norm();
                // nothing in front of the runes on the chest
                if d.z > 0.45 && d.x.abs() < 0.7 && p.bone == f.id("chest") {
                    continue;
                }
                rock(&mut c, p.bone, mid + d.scale(r) * 0.80, r * g.range(0.24, 0.40), i as u32 * 31 + k, r.x * 0.05);
            }
        }
        all.push(c);
    }
    // fingers for the fists, and a heavy brow
    for (s, n) in SIDES {
        let b = f.id(&format!("hand{n}"));
        let p = f.pieces.iter().find(|p| p.bone == b).unwrap();
        let (mid, tint) = ((p.lo + p.hi) * 0.5, p.tint);
        let mut c = clay(0.022, m, move |s| row(tint).lit(1.0 + 0.08 * ((s.n.x * 7.0).floor() + (s.n.z * 6.0).floor()).sin()));
        seat(&mut c);
        for i in 0..3 {
            let x = (i as f32 - 1.0) * 0.185;
            rock(&mut c, b, mid + v3(x, -0.10, 0.36), v3(0.100, 0.135, 0.125), 70 + i, 0.025);
            rock(&mut c, b, mid + v3(x, -0.27, 0.27), v3(0.090, 0.095, 0.120), 80 + i, 0.022);
        }
        rock(&mut c, b, mid + v3(-s * 0.32, -0.04, 0.24), v3(0.105, 0.150, 0.120), 90, 0.025);
        all.push(c);
    }
    all
}

fn minotaur(f: &Frame) -> Vec<Clay> {
    let (hips, chest, head) = (f.id("hips"), f.id("chest"), f.id("head"));
    // skin, darker fur and hooves as the old one had them
    let tint = |b: &str, n: usize| f.pieces.iter().find(|p| p.bone == f.id(b) && p.n == n && p.cloth == 0 && p.glow < 0.3).unwrap().tint;
    let (skin, fur, hoof, face, nose) = (tint("armR", 168), tint("legR", 168), tint("shinR", 43), tint("armR", 266), 0x2a1c24);
    let mut c = clay(0.0190, mat::SKIN2, move |s| {
        let low = ease(1.02, 0.80, s.p.y);
        let warm = 0.10 * ease(0.2, 0.9, s.n.z) * ease(1.3, 1.6, s.p.y);
        if s.bone == head { row(face).to(fur, ease(0.0, -0.10, s.p.z) * 0.8) } else { row(skin).to(fur, low).lit(1.0 + warm) }
    });
    c.blend = 0.055;
    let soft = 0.09;
    // trunk
    c.egg(hips, v3(0., 0.93, 0.), v3(0.270, 0.185, 0.205), soft);
    c.rod(hips, v3(0., 0.98, 0.), v3(0., 1.26, 0.020), 0.232, 0.232, soft);
    c.egg(chest, v3(0., 1.58, -0.015), v3(0.375, 0.330, 0.245), soft);
    c.egg(chest, v3(0., 1.34, 0.005), v3(0.290, 0.265, 0.225), soft);
    for (s, n) in SIDES {
        let id = |b: &str| f.id(&format!("{b}{n}"));
        let x = |x: f32, y: f32, z: f32| v3(s * x, y, z);
        // chest, belly and the sides
        c.lean(chest, x(0.175, 1.660, 0.155), v3(0.185, 0.128, 0.105), Quat::axis(Z, -s * 0.16), 0.030);
        for (i, (y, r)) in [(1.455f32, 0.062f32), (1.340, 0.062), (1.225, 0.060)].into_iter().enumerate() {
            c.egg(if i == 2 { hips } else { chest }, x(0.072, y, 0.188 - 0.006 * i as f32), v3(0.066, r, 0.036), 0.022);
        }
        for i in 0..4 {
            c.lean(chest, x(0.262 - 0.012 * i as f32, 1.50 - 0.075 * i as f32, 0.105 - 0.008 * i as f32), v3(0.060, 0.030, 0.060), Quat::axis(Z, s * 0.6), 0.026);
        }
        c.rod(chest, x(0.24, 1.800, -0.010), x(0.47, 1.790, 0.0), 0.185, 0.150, 0.08);
        // back: broad muscles and the ridge to the neck
        c.lean(chest, x(0.225, 1.520, -0.130), v3(0.170, 0.270, 0.105), Quat::axis(Z, s * 0.30), 0.050);
        c.limb(chest, &[(x(0.055, 2.030, -0.090), 0.105), (x(0.270, 1.900, -0.070), 0.095), (x(0.440, 1.850, -0.010), 0.075)], 0.07);
        c.limb(chest, &[(x(0.055, 1.80, -0.200), 0.060), (x(0.050, 1.10, -0.150), 0.055)], 0.05);
        // shoulder and arm
        let a = f.at(&format!("arm{n}"));
        let (e, w) = (f.at(&format!("fore{n}")), f.at(&format!("hand{n}")));
        c.egg(id("arm"), a + v3(s * 0.010, -0.005, 0.), v3(0.165, 0.190, 0.172), 0.045);
        c.limb(id("arm"), &[(a + v3(0., -0.10, 0.), 0.115), (e + v3(0., 0.05, 0.), 0.082)], 0.05);
        c.egg(id("arm"), a.lerp(e, 0.56) + v3(0., 0., 0.055), v3(0.092, 0.150, 0.085), 0.026);
        c.egg(id("arm"), a.lerp(e, 0.50) + v3(s * 0.020, 0., -0.060), v3(0.090, 0.165, 0.078), 0.030);
        c.egg(id("fore"), e + v3(0., 0., -0.045), v3(0.050, 0.055, 0.045), 0.03);
        c.limb(id("fore"), &[(e, 0.088), (e.lerp(w, 0.22) + v3(s * 0.010, 0., 0.010), 0.112), (e.lerp(w, 0.62), 0.085), (w, 0.062)], 0.04);
        c.egg(id("fore"), e.lerp(w, 0.20) + v3(s * 0.050, 0.02, 0.025), v3(0.060, 0.125, 0.060), 0.022);
        // legs: heavy thighs, thin shins and hooves
        let (l, k) = (f.at(&format!("leg{n}")), f.at(&format!("shin{n}")));
        c.limb(id("leg"), &[(l + v3(0., 0.02, 0.), 0.185), (l.lerp(k, 0.45) + v3(s * 0.010, 0., 0.030), 0.168), (k + v3(0., 0.02, 0.020), 0.112)], 0.06);
        c.egg(id("leg"), l.lerp(k, 0.50) + v3(-s * 0.020, 0., 0.105), v3(0.105, 0.180, 0.075), 0.040);
        c.egg(id("leg"), l + v3(0., -0.03, -0.095), v3(0.150, 0.155, 0.120), 0.060);
        c.limb(id("shin"), &[(k + v3(0., 0.01, 0.015), 0.110), (k + v3(0., -0.13, -0.045), 0.094), (v3(l.x, 0.170, -0.040), 0.060), (v3(l.x, 0.070, 0.010), 0.068)], 0.04);
    }
    // neck and head
    c.rod(chest, v3(0., 1.88, -0.04), v3(0., 2.10, 0.0), 0.205, 0.165, 0.10);
    c.egg(head, v3(0., 2.215, 0.045), v3(0.168, 0.170, 0.190), 0.06);
    c.rod(head, v3(0., 2.195, 0.150), v3(0., 2.085, 0.395), 0.132, 0.094, 0.07);
    c.egg(head, v3(0., 2.075, 0.415), v3(0.118, 0.074, 0.082), 0.045);
    c.rod(head, v3(0., 2.085, 0.160), v3(0., 2.000, 0.360), 0.092, 0.062, 0.03);
    c.egg(head, v3(0., 2.350, 0.020), v3(0.120, 0.075, 0.110), 0.06);
    for s in [-1.0f32, 1.0] {
        c.rod(head, v3(s * 0.020, 2.292, 0.232), v3(s * 0.142, 2.322, 0.135), 0.034, 0.032, 0.030);
        c.egg(head, v3(s * 0.118, 2.170, 0.120), v3(0.066, 0.076, 0.090), 0.05);
        let e = v3(s * 0.118, 2.258, 0.222);
        c.hollow(e, 0.06, 0.020, move |p| egg(p, e, Vec3::ONE * 0.040));
        let q = v3(s * 0.056, 2.085, 0.492);
        c.hollow(q, 0.05, 0.012, move |p| egg(p, q, v3(0.026, 0.018, 0.034)));
        // ears, held out below the horns
        let (a, d) = (v3(s * 0.165, 2.262, 0.010), v3(s * 1.0, -0.14, -0.06).norm());
        c.lump(head, a + d * 0.13, 0.19, 0.03, move |p| {
            let q = p - a;
            let t = q.dot(d) / 0.27;
            let w = 0.068 * (0.42 + 0.85 * (t.clamp(0.0, 1.0) * PI).sin()) * (1.0 - t.clamp(0.0, 1.0).powi(4)).max(0.0).sqrt() + 0.002;
            let r = q - d * q.dot(d);
            cut((r.y / w).hypot(r.z / (w * 0.42)) * w * 0.42 - w * 0.42, ((t - 1.0) * 0.27).max(-t * 0.27 - 0.03), 0.01)
        });
        let i = a + d * 0.14 + v3(0., 0., 0.030);
        c.hollow(i, 0.11, 0.010, move |p| { let q = p - i; let t = q.dot(d); let r = q - d * t; ((r.y / 0.040).hypot((r.z - 0.012) / 0.024).hypot(t / 0.100) - 1.0) * 0.024 });
    }
    // fur in tufts: mane, shoulders, forearms and shins
    let mut m = clay(0.0160, mat::FUR, move |s| row(fur).lit(lerp(0.72, 1.12, s.open)));
    m.blend = 0.05;
    m.weave = Some(Box::new(|s| [s.p.x * 0.8 + s.p.z * 0.6, s.p.y]));
    let mut g = Rng::new(91);
    for ring in 0..6 {
        let t = ring as f32 / 5.0;
        let c0 = v3(0., lerp(2.36, 1.86, t), lerp(0.02, -0.07, t));
        let (rx, rz) = (lerp(0.105, 0.265, t), lerp(0.110, 0.200, t));
        let n = 11 + ring * 3;
        for j in 0..n {
            // open in front, where the face is
            let a = lerp(if t < 0.55 { 1.05 } else { 0.0 }, if t < 0.55 { TAU - 1.05 } else { TAU }, (j as f32 + 0.5) / n as f32);
            let o = v3(a.sin(), 0., a.cos());
            let len = 0.20 + 0.08 * g.f();
            m.horn(if t < 0.5 { head } else { chest }, c0 + v3(o.x * rx, 0., o.z * rz), o * 0.70 + v3(0., -0.45, -0.10), v3(0., -1.3, 0.), len, 0.050, 0.030);
        }
    }
    for i in 0..9 {
        // a lock over the brow
        let k = i as f32 - 4.0;
        m.horn(head, v3(k * 0.026, 2.392, 0.060), v3(k * 0.12, 0.10, 1.0), v3(0., -2.0, 0.), 0.17 - 0.010 * k.abs(), 0.034, 0.024);
    }
    for (s, n) in SIDES {
        let (l, sh) = (f.at(&format!("leg{n}")), f.id(&format!("shin{n}")));
        let fo = f.id(&format!("fore{n}"));
        for ring in 0..4 {
            let y = [0.36, 0.27, 0.19, 0.115][ring];
            let r = [0.088, 0.078, 0.062, 0.064][ring];
            let z = [-0.022, -0.036, -0.030, 0.0][ring];
            for j in 0..11 {
                let a = (j as f32 + 0.5 * (ring % 2) as f32) / 11.0 * TAU;
                let o = v3(a.sin(), 0., a.cos());
                m.horn(sh, v3(l.x, y, z) + o * r, o * 0.55 + v3(0., -0.8, 0.), v3(0., -0.8, 0.), 0.13 + 0.03 * g.f(), 0.032, 0.025);
            }
        }
        let e = f.at(&format!("fore{n}"));
        for j in 0..7 {
            m.horn(fo, e + v3(s * 0.02 * (j as f32 - 3.0), -0.01 - 0.012 * j as f32, -0.080), v3(s * 0.10 * (j as f32 - 3.0), -0.6, -0.8), v3(0., -0.7, 0.), 0.13, 0.028, 0.025);
        }
    }
    // tail
    m.limb(hips, &[(v3(0., 1.02, -0.19), 0.036), (v3(0.03, 0.80, -0.32), 0.026), (v3(0.06, 0.52, -0.34), 0.022)], 0.03);
    for j in 0..7 {
        let a = j as f32 / 7.0 * TAU;
        m.horn(hips, v3(0.06, 0.52, -0.34), v3(a.sin() * 0.35, -1.0, a.cos() * 0.35), Vec3::ZERO, 0.22, 0.026, 0.014);
    }
    // horns, hooves and nose
    let mut h = clay(0.0105, mat::PLAIN, move |s| {
        if s.p.y < 0.2 {
            return row(hoof);
        }
        if s.p.z > 0.40 && s.p.y < 2.2 {
            return flat(nose).lit(if s.n.y > 0.55 { 1.7 } else { 1.0 });
        }
        let t = ease(0.16, 0.62, s.p.x.abs());
        flat(0xe8dcc0).lit(lerp(0.62, 1.05, t) * (1.0 - 0.10 * (s.p.x * 150.0).sin().max(0.0) * (1.0 - t)))
    });
    h.blend = 0.02;
    h.egg(head, v3(0., 2.112, 0.470), v3(0.084, 0.044, 0.034), 0.02);
    for (s, n) in SIDES {
        let mut line = Vec::new();
        let mut p = v3(s * 0.118, 2.325, -0.005);
        for i in 0..=14 {
            let t = i as f32 / 14.0;
            // out from the head, then up and forward
            line.push((p, 0.074 * (1.0 - t).powf(0.70) * (1.0 + 0.045 * (t * 62.0).sin() * (1.0 - t)) + 0.004));
            let d = v3(s * lerp(1.0, -0.12, t * t), lerp(-0.05, 1.05, ease(0.15, 0.85, t)), lerp(-0.10, 0.80, ease(0.20, 1.0, t))).norm();
            p += d * 0.056;
        }
        h.limb(head, &line, 0.006);
        let l = f.at(&format!("leg{n}"));
        let b = f.id(&format!("shin{n}"));
        h.lump(b, v3(l.x, 0.05, 0.03), 0.20, 0.01, move |p| {
            let q = p - v3(l.x, 0.0, 0.025);
            let t = (q.y / 0.13).clamp(0.0, 1.0);
            let e = (q.x.hypot((q.z - 0.030 * (1.0 - t)) * 0.82) - lerp(0.112, 0.078, t)) * 0.82;
            let e = cut(e, (q.y - 0.13).max(-q.y - 0.055), 0.016);
            cut(e, 0.010 * ease(-0.03, 0.05, q.z) - q.x.abs(), 0.008)
        });
    }
    let e = eyes(head, v3(0.112, 2.256, 0.218), v3(0.55, 0.0, 0.84), v3(0.036, 0.031, 0.026), 0xff8a3a, 0.0050, mat::GLOW, false);
    vec![c, m, h, e]
}

fn dragon(f: &Frame) -> Vec<Clay> {
    let id = |n: &str| f.id(n);
    let at = |n: &str| f.at(n);
    let (body, chest, rear, head, jaw) = (id("body"), id("chest"), id("rear"), id("head"), id("jaw"));
    let hp = at("head");
    let spine: Vec<(usize, Vec3, f32)> = vec![
        (rear, v3(0., 2.36, -1.70), 0.80),
        (rear, v3(0., 2.45, -1.10), 0.96),
        (body, v3(0., 2.46, -0.20), 1.02),
        (chest, v3(0., 2.52, 0.80), 1.08),
        (chest, v3(0., 2.66, 1.60), 0.98),
        (id("n1"), at("n1") + v3(0., 0., 0.05), 0.74),
        (id("n2"), at("n2"), 0.54),
        (id("n3"), at("n3"), 0.44),
        (id("n4"), at("n4"), 0.385),
        (head, hp + v3(0., 0.0, -0.05), 0.360),
    ];
    let (coat, dark, bone, pale) = (20u16, 168u16, 161u16, 66u16);
    // how far along the animal a point lies: over the back, up the neck
    let along = |p: Vec3| p.z + 0.9 * (p.y - 2.6).max(0.0) * ease(1.2, 2.4, p.z);
    let mut c = clay(0.055, mat::SCALE, move |s| {
        let leg = s.p.x.abs() > 0.62 && s.p.y < 1.9;
        // the belly and the throat are plated and pale
        let down = if s.p.z > 2.0 && s.bone != head { (-s.n.y * 0.75 + s.n.z * 0.66).max(0.0) } else { -s.n.y };
        let belly = if leg { 0.0 } else { ease(0.42, 0.66, down) };
        if belly > 0.5 {
            let k = (along(s.p) * 9.5).sin();
            return row(pale).lit(lerp(0.80, 1.05, ease(-0.9, -0.4, k)));
        }
        // darker over the back, with bands
        let back = ease(0.35, 0.95, s.n.y) * if leg { 0.3 } else { 1.0 };
        let band = 0.5 + 0.5 * (along(s.p) * 3.4 + s.p.x.abs() * 1.2).sin();
        row(coat).to(dark, back * (0.55 + 0.25 * band)).lit(1.0 + 0.12 * ease(0.2, -0.4, s.n.y))
    });
    c.blend = 0.24;
    c.weave = Some(Box::new(move |s| {
        let mid = 2.45 + 0.9 * (s.p.z - 1.8).max(0.0) * 0.8;
        [s.p.x.atan2(s.p.y - mid + if s.p.z > 2.0 { 0.6 } else { 0.0 }) * 0.85, along(s.p) - s.p.y * 0.25]
    }));
    c.grain = Some(Box::new(move |p| {
        // plates across the belly
        let w = ease(0.75, 0.25, p.x.abs()) * ease(2.3, 1.7, p.y - 1.05 * (p.z - 1.6).max(0.0)) * ease(-6.0, -3.0, p.z);
        0.022 * w * (along(p) * 9.5).sin().min(0.0).abs().powi(4)
    }));
    let soft = 0.55;
    for w in spine.windows(2) {
        let ((b0, a, r0), (_, z, r1)) = (w[0], w[1]);
        c.rod(b0, a, z, r0, r1, soft * r1.min(0.8));
    }
    // depth of the chest, haunches and shoulders
    c.egg(chest, v3(0., 2.22, 1.10), v3(0.92, 1.02, 1.15), 0.6);
    c.egg(body, v3(0., 2.18, -0.10), v3(0.90, 0.92, 1.20), 0.6);
    c.egg(chest, v3(0., 3.05, 1.05), v3(0.62, 0.55, 0.95), 0.6);
    // tail
    let mut last = (rear, v3(0., 2.36, -1.70), 0.80f32);
    for i in 0..8 {
        let b = id(&format!("t{i}"));
        let a = at(&format!("t{i}"));
        let r = 0.70 * (1.0 - (i as f32 + 0.35) / 8.6).powf(1.05) + 0.05;
        c.rod(last.0, last.1, a, last.2, r, 0.30 * r);
        last = (b, a, r);
    }
    c.rod(last.0, last.1, last.1 + v3(0., -0.06, -0.75), last.2, 0.030, 0.05);
    for (s, n) in SIDES {
        let b = |k: &str| f.id(&format!("{k}{n}"));
        let q = |k: &str| f.at(&format!("{k}{n}"));
        let (a, k, w) = (q("F"), f.at(&format!("F{n}2")), f.at(&format!("F{n}3")));
        let (b2, b3) = (f.id(&format!("F{n}2")), f.id(&format!("F{n}3")));
        c.lean(b("F"), a + v3(-s * 0.10, 0.05, 0.), v3(0.42, 0.80, 0.56), Quat::axis(X, 0.18), 0.35);
        c.limb(b("F"), &[(a + v3(0., -0.2, 0.), 0.44), (a.lerp(k, 0.60) + v3(s * 0.03, 0., 0.05), 0.34), (k, 0.255)], 0.25);
        c.limb(b2, &[(k, 0.255), (k.lerp(w, 0.30) + v3(0., 0., 0.05), 0.275), (k.lerp(w, 0.75), 0.190), (w, 0.185)], 0.18);
        let (a, k, w) = (q("B"), f.at(&format!("B{n}2")), f.at(&format!("B{n}3")));
        let (h2, h3) = (f.id(&format!("B{n}2")), f.id(&format!("B{n}3")));
        c.lean(b("B"), a + v3(-s * 0.08, 0.08, 0.02), v3(0.47, 0.86, 0.72), Quat::axis(X, -0.25), 0.35);
        c.limb(b("B"), &[(a + v3(0., -0.2, 0.), 0.50), (a.lerp(k, 0.62) + v3(s * 0.03, 0., 0.10), 0.38), (k, 0.265)], 0.25);
        let hock = v3(k.x, 0.52, -1.36);
        c.limb(h2, &[(k, 0.265), (k.lerp(hock, 0.45), 0.235), (hock, 0.165), (w, 0.180)], 0.16);
        c.horn(h2, hock + v3(0., 0.04, -0.08), v3(0., 0.45, -1.0), v3(0., 0.7, 0.), 0.36, 0.085, 0.08);
        // feet with four toes
        for (bone, w, z) in [(b3, v3(q("F").x * 1.13, 0.0, 1.45), 1.0), (h3, v3(q("B").x * 1.13, 0.0, -1.15), 0.96f32)] {
            c.egg(bone, w + v3(0., 0.17, 0.10), v3(0.235, 0.170, 0.300) * z, 0.12);
            for i in 0..4 {
                let g = (i as f32 - 1.5) * 0.30;
                let d = v3(g.sin(), 0., g.cos());
                let p0 = w + v3(g * 0.30, 0.15, 0.22);
                c.limb(bone, &[(p0, 0.105), (p0 + d * 0.20 + v3(0., 0.035, 0.), 0.095), (p0 + d * 0.40 + v3(0., -0.055, 0.), 0.082)], 0.07);
            }
            c.rod(bone, w + v3(-s * 0.13, 0.15, -0.05), w + v3(-s * 0.24, 0.10, -0.22), 0.080, 0.062, 0.06);
        }
        // the arm of the wing, thick with muscle at the shoulder
        let (w1, w2, w3) = (f.at(&format!("w1{n}")), f.at(&format!("w2{n}")), f.at(&format!("w3{n}")));
        c.egg(chest, w1 + v3(-s * 0.05, -0.15, -0.05), v3(0.40, 0.42, 0.55), 0.35);
        c.limb(b("w1"), &[(w1, 0.29), (w1.lerp(w2, 0.35) + v3(0., 0.05, 0.), 0.235), (w2, 0.155)], 0.18);
        c.limb(b("w2"), &[(w2, 0.155), (w2.lerp(w3, 0.25), 0.150), (w3, 0.105)], 0.10);
        c.egg(b("w3"), w3, Vec3::ONE * 0.135, 0.08);
        for i in 0..3 {
            let (a, m) = (f.at(&format!("f{i}{n}")), f.at(&format!("g{i}{n}")));
            let e = m + (m - a) * [0.84, 0.86, 1.0][i] + v3(0., [-0.16, -0.22, -0.22][i], [0.0, 0.03, 0.0][i]);
            c.limb(f.id(&format!("f{i}{n}")), &[(a, 0.095), (a.lerp(m, 0.5), 0.066), (m, 0.072)], 0.05);
            c.limb(f.id(&format!("g{i}{n}")), &[(m, 0.072), (m.lerp(e, 0.5), 0.046), (e, 0.014)], 0.03);
        }
    }
    // head: a broad skull, a long snout with ridges along it
    let mut h = clay(0.0235, mat::SCALE, move |s| {
        let q = s.p - hp;
        let low = ease(-0.02, -0.10, q.y + 0.13 * q.z.max(0.0)) * ease(0.2, -0.4, s.n.y);
        row(coat).to(dark, ease(0.35, 0.9, s.n.y) * 0.75).lit(1.0 + 0.25 * low)
    });
    h.blend = 0.06;
    h.weave = Some(Box::new(move |s| [(s.p.x * 1.0 + s.p.y * 0.5) * 2.0, (s.p.z - s.p.y * 0.3) * 2.0]));
    let k = |x: f32, y: f32, z: f32| hp + v3(x, y, z);
    h.egg(head, k(0., 0.090, 0.140), v3(0.360, 0.310, 0.420), 0.12);
    h.rod(head, k(0., 0.080, 0.36), k(0., -0.085, 1.27), 0.270, 0.170, 0.16);
    h.egg(head, k(0., -0.075, 1.30), v3(0.195, 0.150, 0.180), 0.10);
    h.rod(head, k(0., 0.255, 0.32), k(0., 0.095, 1.14), 0.080, 0.050, 0.10);
    for s in [-1.0f32, 1.0] {
        let x = |x: f32, y: f32, z: f32| k(s * x, y, z);
        h.limb(head, &[(x(0.085, 0.270, 0.62), 0.045), (x(0.215, 0.330, 0.36), 0.085), (x(0.320, 0.350, 0.08), 0.075)], 0.07);
        h.egg(head, x(0.260, -0.020, 0.12), v3(0.170, 0.210, 0.280), 0.12);
        h.limb(head, &[(x(0.300, -0.090, 0.10), 0.080), (x(0.250, -0.110, 0.50), 0.070), (x(0.180, -0.180, 1.00), 0.055), (x(0.105, -0.205, 1.33), 0.050)], 0.07);
        let e = x(0.310, 0.185, 0.365);
        h.hollow(e, 0.13, 0.05, move |p| egg(p, e, v3(0.080, 0.080, 0.110)));
        h.egg(head, x(0.100, 0.055, 1.300), v3(0.062, 0.052, 0.080), 0.05);
        let o = x(0.128, 0.065, 1.375);
        h.hollow(o, 0.07, 0.015, move |p| egg(p, o, v3(0.026, 0.024, 0.046)));
        // small spikes along the cheek
        for i in 0..5 {
            let t = i as f32 / 4.0;
            h.horn(head, x(lerp(0.345, 0.255, t), lerp(-0.02, -0.14, t), lerp(-0.12, 0.30, t)), v3(s * 0.85, -0.25, -0.75), v3(0., 0.3, -0.6), lerp(0.36, 0.17, t), lerp(0.062, 0.038, t), 0.05);
        }
        // fins behind the jaw
        h.lump(head, x(0.42, 0.02, -0.22), 0.52, 0.03, move |p| {
            let q = p - (hp + v3(s * 0.24, 0.02, -0.02));
            let q = v3(q.x * s, q.y, q.z);
            let d = v3(0.52, 0.0, -0.85);
            let t = q.dot(d);
            let y = q.y;
            let side = (q - d * t).dot(v3(0.85, 0., 0.52));
            let n = y.atan2(t.max(0.01));
            let r = 0.52 - 0.13 * (n * 5.5).cos().abs().powi(2).mul_add(-1.0, 1.0);
            cut(side.abs() - 0.016 - 0.010 * (n * 11.0).cos().max(0.0), (t.hypot(y) - r).max(y.abs() - 0.95 * t - 0.05), 0.012)
        });
    }
    let jp = at("jaw");
    let mut j = clay(0.0225, mat::SCALE, move |s| {
        if s.n.y > 0.45 { flat(0x9a3f4e) } else { row(coat).to(pale, ease(0.1, -0.5, s.n.y)) }
    });
    j.weave = Some(Box::new(|s| [(s.p.x + s.p.y) * 2.0, s.p.z * 2.0]));
    j.rod(jaw, jp + v3(0., -0.02, -0.06), jp + v3(0., -0.035, 0.98), 0.200, 0.108, 0.08);
    for s in [-1.0f32, 1.0] {
        j.limb(jaw, &[(jp + v3(s * 0.235, 0.03, 0.02), 0.090), (jp + v3(s * 0.205, 0.010, 0.40), 0.066), (jp + v3(s * 0.115, 0.0, 1.00), 0.050)], 0.06);
    }
    j.hollow(jp + v3(0., 0.12, 0.5), 0.75, 0.03, move |p| jp.y + 0.075 - 0.02 * (p.x * 8.0).cos() - p.y);
    j.horn(jaw, jp + v3(0., -0.10, 0.92), v3(0., -1.0, 0.25), v3(0., 0., -1.0), 0.24, 0.045, 0.04);
    // tongue
    let mut t = clay(0.020, mat::PLAIN, |s| flat(0xc8505c).lit(lerp(0.75, 1.05, s.open)));
    t.limb(jaw, &[(jp + v3(0., 0.055, 0.10), 0.060), (jp + v3(0., 0.080, 0.50), 0.052), (jp + v3(0., 0.070, 0.84), 0.022)], 0.02);
    // horns, claws, teeth and the ridge along the back
    let mut n = clay(0.0215, mat::PLAIN, move |s| {
        let k = speck(s.p, 4.0);
        row(bone).lit(lerp(0.72, 1.05, s.open) * (1.0 + 0.05 * k))
    });
    n.blend = 0.05;
    for s in [-1.0f32, 1.0] {
        for (x, y, z, len, r, d, bend) in [(0.235f32, 0.330f32, -0.080f32, 1.75f32, 0.120f32, v3(0.34, 0.42, -1.0), v3(0.25, 0.95, 0.15)), (0.300, 0.130, -0.140, 0.95, 0.080, v3(0.70, 0.05, -1.0), v3(0.0, 0.55, 0.0)), (0.120, 0.380, 0.060, 0.62, 0.060, v3(0.15, 0.75, -0.9), v3(0., 0., -0.8))] {
            let mut line = Vec::new();
            let mut p = hp + v3(s * x, y, z);
            let mut d = v3(d.x * s, d.y, d.z).norm();
            for i in 0..=16 {
                let t = i as f32 / 16.0;
                line.push((p, r * (1.0 - t).powf(0.75) * (1.0 + 0.06 * (t * 70.0).sin() * (1.0 - t)) + 0.006));
                p += d * (len / 16.0);
                d = (d + v3(bend.x * s, bend.y, bend.z) * (1.0 / 16.0)).norm();
            }
            n.limb(head, &line, 0.012);
        }
        // teeth: long in front, shorter backwards
        for i in 0..8 {
            let t = i as f32 / 7.0;
            let len = [0.24, 0.13, 0.17, 0.12, 0.13, 0.10, 0.09, 0.08][i];
            n.horn(head, hp + v3(s * lerp(0.100, 0.265, t), lerp(-0.190, -0.100, t), lerp(1.34, 0.42, t)), v3(s * 0.10, -1.0, 0.05), v3(0., 0., -0.35), len, 0.034, 0.004);
            if i < 7 {
                n.horn(jaw, jp + v3(s * lerp(0.085, 0.205, t), 0.040, lerp(1.00, 0.24, t)), v3(s * 0.12, 1.0, 0.05), v3(0., 0., -0.35), len * 0.85, 0.029, 0.004);
            }
        }
        let nn = if s < 0.0 { "R" } else { "L" };
        for (b, w, z) in [(f.id(&format!("F{nn}3")), v3(at("FL").x * 1.13 * s, 0.0, 1.45), 1.0f32), (f.id(&format!("B{nn}3")), v3(at("BL").x * 1.13 * s, 0.0, -1.15), 1.0)] {
            for i in 0..4 {
                let g = (i as f32 - 1.5) * 0.30;
                let d = v3(g.sin(), 0., g.cos());
                n.horn(b, w + v3(g * 0.30, 0.125, 0.22) + d * 0.42, d + v3(0., 0.12, 0.), v3(0., -1.7, 0.), 0.34 * z, 0.066, 0.01);
            }
            n.horn(b, w + v3(-s * 0.24, 0.10, -0.22), v3(-s * 0.5, 0., -1.0), v3(0., -1.4, 0.), 0.24, 0.050, 0.01);
        }
        n.horn(f.id(&format!("w3{nn}")), f.at(&format!("w3{nn}")) + v3(0., 0.05, 0.06), v3(s * 0.15, 1.0, 0.35), v3(0., 0.2, -1.2), 0.62, 0.075, 0.02);
    }
    // plates from the crown of the head to the tip of the tail, the largest over the shoulders
    let mut r = clay(0.027, mat::PLAIN, move |s| row(dark).to(bone, ease(0.55, 1.0, s.open) * 0.18).lit(lerp(0.80, 1.10, s.open)));
    r.blend = 0.05;
    let mut path: Vec<(usize, Vec3, f32)> = spine.iter().rev().copied().collect();
    path.extend((0..8).map(|i| (id(&format!("t{i}")), at(&format!("t{i}")), 0.70 * (1.0 - (i as f32 + 0.35) / 8.6).powf(1.05) + 0.05)));
    path.push((id("t7"), at("t7") + v3(0., -0.06, -0.70), 0.03));
    let total: f32 = path.windows(2).map(|w| (w[1].1 - w[0].1).len()).sum();
    let (mut gone, mut next, mut i) = (0.0, 0.25, 0);
    for w in path.windows(2) {
        let (a, z) = (w[0], w[1]);
        let len = (z.1 - a.1).len();
        while next < gone + len {
            let t = (next - gone) / len;
            let p = a.1.lerp(z.1, t);
            let d = (z.1 - a.1).norm();
            let up = (Y - d * d.y).norm();
            let q = next / total;
            let size = (0.24 + 0.56 * bump(q, 0.30, 0.20)) * (1.0 - 0.75 * ease(0.45, 1.0, q));
            // the back is higher than the middle line where the withers are
            let lift = lerp(a.2, z.2, t) * 0.93 + 0.18 * bump(p.z, 1.0, 0.9) * if p.y < 3.0 { 1.0 } else { 0.0 };
            r.horn(if t < 0.5 { a.0 } else { z.0 }, p + up * lift - d * size * 0.2, up + d * 0.45, d * 1.0, size, size * 0.21, 0.03);
            for s in [-1.0f32, 1.0] {
                if q < 0.75 && i % 2 == 0 {
                    r.horn(if t < 0.5 { a.0 } else { z.0 }, p + (up * 0.80 + X * (s * 0.55)).norm() * lerp(a.2, z.2, t) * 0.95, up * 0.7 + X * (s * 0.7) + d * 0.9, d, size * 0.42, size * 0.12, 0.03);
                }
            }
            next += 0.16 + size * 0.42;
            i += 1;
        }
        gone += len;
    }
    // a blade at the end of the tail
    let end = at("t7") + v3(0., -0.05, -0.55);
    r.lump(id("t7"), end + v3(0., 0., -0.15), 0.55, 0.04, move |p| {
        let q = p - end;
        let t = (-q.z + 0.12) / 0.62;
        let w = 0.24 * (t.clamp(0.0, 1.0) * PI).sin().powf(0.7) * (1.15 - 0.5 * t.clamp(0.0, 1.0)) + 0.004;
        cut((q.y.abs() / w - 1.0) * 0.05 + q.x.abs() * 0.6 - 0.004, ((t - 1.0) * 0.62).max(-t * 0.62), 0.01)
    });
    let e = eyes(head, hp + v3(0.318, 0.180, 0.368), v3(0.86, 0.10, 0.50), v3(0.088, 0.078, 0.052), 0xffc23a, 0.0125, mat::GLOW, true);
    let mut lid = clay(0.0165, mat::PLAIN, move |_| row(dark).lit(0.8));
    for s in [-1.0f32, 1.0] {
        lid.limb(head, &[(hp + v3(s * 0.300, 0.215, 0.475), 0.026), (hp + v3(s * 0.352, 0.250, 0.385), 0.034), (hp + v3(s * 0.352, 0.245, 0.285), 0.036), (hp + v3(s * 0.340, 0.262, 0.170), 0.020)], 0.02);
    }
    // where the fire shows through the skin of throat and chest before it comes out
    let mut fire = clay(0.026, mat::GLOW, |s| row(199).lit(lerp(0.80, 1.10, ease(0.3, 1.0, s.n.z))));
    fire.egg(id("gl"), at("gl") - v3(0., 0., 0.03), v3(0.170, 0.300, 0.090), 0.01);
    fire.egg(id("gl2"), at("gl2") + v3(0., 0.05, 0.12), v3(0.260, 0.300, 0.180), 0.01);
    vec![c, h, j, t, n, r, e, lid, fire]
}
