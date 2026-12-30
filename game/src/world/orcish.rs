//! What a settlement of orcs is made of (`lore::tribes`): hides over poles, stakes, a hut, a tower, and skulls on top. Every
//! piece is shaped for how far they have come with it, and for how long nobody has looked after it: hides come loose, poles
//! lean and fall, and what lies on the ground turns grey and green and is gone in the end.
use super::*;
use lore::tribes::{Part, Tribe, What};

/// The steps in which a piece grows and falls apart. It is shaped anew only when it has come to the next one.
const UP: f32 = 14.0;
const DOWN: f32 = 12.0;
/// How it stands: how many steps it has grown, and how many it has rotted.
pub type Step = (u8, u8);
pub fn step(p: &Part, t: &Tribe) -> Step {
    let (grown, rot) = p.now(t);
    ((grown * UP).ceil() as u8, (rot * DOWN).ceil() as u8)
}
/// Whether there is anything of it to be seen.
pub fn stands(s: Step) -> bool {
    s.0 > 0 && s.1 < DOWN as u8
}

/// A piece in its place, and how to put things there.
struct Shape {
    b: Builder,
    dice: Rng,
    c: Vec3,
    right: Vec3,
    ahead: Vec3,
    up: f32,
    rot: f32,
}
/// The colour of something that has been out in the rain for a while.
fn worn(rot: f32, c: u32) -> Rgb {
    hex(c).mix(hex(0x5e6650), rot * 0.62).lit(1.0 - rot * 0.22)
}
impl Shape {
    /// Over the ground, so high.
    fn on(&self, x: f32, y: f32, z: f32) -> Vec3 {
        let q = self.c + self.right * x + self.ahead * z;
        v3(q.x, soil(q.x, q.z) + y, q.z)
    }
    /// A pole in the ground. When its time has come it leans, and then it falls and lies there for a while. Gives where its
    /// upper end is, as long as it stands.
    fn pole(&mut self, foot: [f32; 2], top: [f32; 3], r: f32, falls: f32, c: u32) -> Option<Vec3> {
        let (a, d) = (self.dice.f() * TAU, self.dice.f());
        if self.rot > falls + 0.3 {
            return None;
        }
        let col = worn(self.rot, c);
        let (p, q) = (self.on(foot[0], -0.3, foot[1]), self.on(top[0], top[1], top[2]));
        let long = (q - p).len();
        if self.rot > falls {
            // down it goes, and moss grows on what is left of it: it broke where it was rotten
            let (e, y) = (Vec3::heading(a), r * 0.6);
            let o = p + e * (long * 0.72);
            self.b.next().bar(v3(p.x, soil(p.x, p.z) + y, p.z), v3(o.x, soil(o.x, o.z) + y, o.z), r, r * 0.8, 6, col, mat::WOOD);
            return None;
        }
        let q = q + Vec3::heading(a) * (long * 0.16 * (self.rot / falls.max(0.05)).min(1.0) * d);
        self.b.next().bar(p, q, r, r * 0.8, 6, col, mat::WOOD);
        Some(q)
    }
    /// A skull with horns, or what is left of whoever had it.
    fn skull(&mut self, p: Vec3, yaw: f32, k: f32) {
        let bone = worn(self.rot, 0xe4d9bd);
        let (f, s) = (Vec3::heading(yaw), Vec3::heading(yaw + PI * 0.5));
        self.b.next().ball(p, v3(0.17, 0.16, 0.18) * k, bone, mat::PLAIN, 7);
        self.b.next().ball(p + f * (0.17 * k) - Vec3::Y * (0.08 * k), v3(0.10, 0.09, 0.13) * k, bone.lit(0.95), mat::PLAIN, 6);
        for d in [-1.0f32, 1.0] {
            self.b.next().ball(p + f * (0.15 * k) + s * (d * 0.07 * k) + Vec3::Y * (0.02 * k), Vec3::ONE * (0.042 * k), hex(0x2a211c), mat::PLAIN, 5);
            let a = p + s * (d * 0.13 * k) + Vec3::Y * (0.07 * k);
            let line: Vec<(Vec3, f32, Rgb)> = (0..=6).map(|i| i as f32 / 6.0).map(|t| (a + s * (d * 0.34 * k * (t * 1.5).sin()) + Vec3::Y * (0.30 * k * t * t), 0.045 * k * (1.0 - t * 0.85), bone.lit(0.82 + t * 0.2))).collect();
            self.b.next().tube(&line, 6, mat::PLAIN);
        }
    }
    /// A hide from corner to corner. It sags a little between them.
    fn hide(&mut self, q: [Vec3; 4], sag: f32, c: Rgb) {
        const N: usize = 3;
        let n = (q[1] - q[0]).cross(q[3] - q[0]).norm();
        let at = |i: usize, j: usize| {
            let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
            q[0].lerp(q[1], u).lerp(q[3].lerp(q[2], u), v) - n * (sag * (u * PI).sin() * (v * PI).sin())
        };
        let c = c.lit(0.88 + self.dice.f() * 0.24);
        self.b.next();
        for i in 0..N {
            for j in 0..N {
                self.b.quad([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], c, mat::CLOTH);
            }
        }
        // sewn along the edges
        if self.dice.f() < 0.45 {
            let (a, b) = (q[0].lerp(q[1], 0.3).lerp(q[3].lerp(q[2], 0.3), 0.4), q[0].lerp(q[1], 0.7).lerp(q[3].lerp(q[2], 0.7), 0.62));
            let (w, o) = ((q[3] - q[0]).norm() * 0.14, n * 0.02);
            self.b.quad([a - w + o, b - w + o, b + w + o, a + w + o], c.lit(0.72), mat::CLOTH);
        }
    }
}

pub fn build(t: &Tribe, p: &Part, s: Step) -> Builder {
    let c = t.at(p.at);
    let yaw = t.turn + p.yaw;
    let mut h = Shape { b: Builder::new(), dice: Rng::new(p.seed.wrapping_mul(7919) | 1), c: v3(c[0], 0., c[1]), right: Vec3::heading(yaw + PI * 0.5), ahead: Vec3::heading(yaw), up: s.0 as f32 / UP, rot: s.1 as f32 / DOWN };
    match p.what {
        What::Fire => {
            fire(&mut h);
            seats(&mut h, t);
        }
        What::Tent => tent(&mut h, p.size),
        What::Rack => rack(&mut h),
        What::Totem => totem(&mut h, p.size),
        What::Hut => hut(&mut h),
        What::Stakes => stakes(&mut h, p.size),
        What::Tower => tower(&mut h),
    }
    h.b
}
fn fire(h: &mut Shape) {
    // a ring of stones around ash and half burnt logs
    let ash = h.on(0., 0.03, 0.);
    h.b.next().lathe(ash, &[(0.0, 0.05), (0.55, 0.04), (0.86, -0.06)], 14, hex(0x4a4440).mix(hex(0x6f7a58), h.rot * 0.8), mat::ROCK);
    for i in 0..11 {
        let a = i as f32 / 11.0 * TAU + h.dice.f() * 0.2;
        let k = h.dice.range(0.13, 0.23);
        let q = h.on(a.sin() * 0.95, k * 0.35, a.cos() * 0.95);
        let c = worn(h.rot, 0x7d7870).lit(h.dice.range(0.8, 1.1));
        h.b.next().ball(q, v3(k, k * 0.75, k * 0.9), c, mat::ROCK, 5);
    }
    if h.rot < 0.5 {
        for i in 0..5 {
            let a = i as f32 / 5.0 * TAU + 0.3;
            let (p, q) = (h.on(a.sin() * 0.62, 0.05, a.cos() * 0.62), h.on(a.sin() * -0.06, 0.52, a.cos() * -0.06));
            h.b.next().bar(p, q, 0.075, 0.055, 6, hex(if i % 2 == 0 { 0x3a2c25 } else { 0x57402f }), mat::WOOD);
        }
        // the pot has seen better days
        let p = h.on(1.7, 0.30, 0.5);
        h.b.next().lathe(p, &[(0.0, -0.28), (0.24, -0.26), (0.36, -0.05), (0.33, 0.16), (0.38, 0.20)], 12, worn(h.rot, 0x46424a), mat::METAL);
    }
}
/// A piece of a trunk for each of those who sit there, and more of them as there are more to sit.
fn seats(h: &mut Shape, t: &Tribe) {
    for i in (1..=t.crew()).filter(|i| Tribe::sits(*i)) {
        let q = t.home(i);
        let (long, r) = (h.dice.range(0.42, 0.62), h.dice.range(0.19, 0.23));
        let across = Vec3::heading((v3(t.x, 0., t.z) - v3(q[0], 0., q[1])).yaw() + PI * 0.5 + (h.dice.f() - 0.5) * 0.3);
        let c = v3(q[0], soil(q[0], q[1]) + r * 0.86, q[1]);
        let at = |d: f32| { let p = c + across * d; v3(p.x, soil(p.x, p.z) + r * 0.86, p.z) };
        h.b.next().bar(at(-long), at(long), r, r * 0.96, 11, worn(h.rot, 0x6b4a38), mat::WOOD);
    }
}
fn tent(h: &mut Shape, k: f32) {
    const N: usize = 7;
    let (r, high) = (1.75 * k, 2.55 * k);
    // as the poles give way the top comes down and to one side
    let slump = ((h.rot - 0.15) / 0.6).clamp(0.0, 1.0);
    let side = h.dice.f() * TAU;
    let top = [side.sin() * slump * r * 0.7, high * (1.0 - slump * 0.80), side.cos() * slump * r * 0.7];
    let feet: Vec<[f32; 2]> = (0..N).map(|i| (i as f32 + 0.5) / N as f32 * TAU).map(|a| [a.sin() * r, a.cos() * r]).collect();
    let poles = (h.up / 0.42 * N as f32).ceil() as usize;
    for f in feet.iter().take(poles) {
        let over = 0.14;
        let falls = 0.35 + h.dice.f() * 0.45;
        h.pole(*f, [top[0] - f[0] * over, top[1] + high * over, top[2] - f[1] * over], 0.055, if slump > 0.0 { falls } else { 1.0 }, 0x6b4a32);
    }
    // hides from pole to pole, but for the way in
    let hides = [0x8a5f3e, 0x7a5136, 0x9b7148, 0x6d4a35, 0xa07c55, 0x5f4433];
    let done = ((h.up - 0.42) / 0.58 * (N - 1) as f32).ceil().max(0.0) as usize;
    for i in 0..N - 1 {
        let gone = h.dice.f() * 0.75 + 0.18;
        let c = worn(h.rot, hides[(h.dice.f() * 6.0) as usize % 6]);
        if i >= done || h.rot > gone {
            continue;
        }
        let (a, b) = (feet[i], feet[i + 1]);
        let q = [h.on(a[0] * 1.03, 0.02, a[1] * 1.03), h.on(b[0] * 1.03, 0.02, b[1] * 1.03), h.on(top[0] + b[0] * 0.07, top[1] * 0.985, top[2] + b[1] * 0.07), h.on(top[0] + a[0] * 0.07, top[1] * 0.985, top[2] + a[1] * 0.07)];
        h.hide(q, 0.07 + slump * 0.22, c);
    }
    if h.up >= 1.0 && h.rot < 0.3 {
        // something soft inside, and tusks over the way in
        let p = h.on(0., 0.06, -0.15);
        h.b.next().ball(p, v3(0.95 * k, 0.10, 1.15 * k), worn(h.rot, 0x574639), mat::FUR, 8);
        let p = h.on(0., high * 0.74, r * 0.36);
        let y = h.ahead.yaw();
        h.skull(p, y, 0.8);
    }
}
fn rack(h: &mut Shape) {
    let tops: Vec<Option<Vec3>> = [-1.15f32, 1.15].iter().map(|x| {
        let a = h.pole([*x, -0.36], [*x, 1.5, 0.06], 0.045, 0.5, 0x6b4a32);
        let b = if h.up > 0.3 { h.pole([*x, 0.36], [*x, 1.5, -0.06], 0.045, 0.55, 0x6b4a32) } else { None };
        a.or(b)
    }).collect();
    if let (true, Some(a), Some(b)) = (h.up > 0.6 && h.rot < 0.5, tops[0], tops[1]) {
        let d = (b - a) * 0.12;
        h.b.next().bar(a - d - Vec3::Y * 0.08, b + d - Vec3::Y * 0.08, 0.042, 0.042, 6, worn(h.rot, 0x5b3f2c), mat::WOOD);
        // meat, and nobody asks of whom
        if h.up >= 1.0 && h.rot < 0.12 {
            for i in 0..6 {
                let q = a.lerp(b, (i as f32 + 0.6) / 6.4) - Vec3::Y * 0.1;
                let l = h.dice.range(0.32, 0.62);
                h.b.next().tube(&[(q, 0.02, hex(0x8a3b34)), (q - Vec3::Y * (l * 0.3), 0.07, hex(0x9d463c)), (q - Vec3::Y * (l * 0.8), 0.085, hex(0x7f352f)), (q - Vec3::Y * l, 0.02, hex(0xb8705e))], 7, mat::SKIN2);
            }
        }
    }
}
fn totem(h: &mut Shape, k: f32) {
    let high = 3.5 * k * h.up.max(0.2);
    let Some(top) = h.pole([0., 0.], [0., high, 0.], 0.14 * k, 0.62, 0x5b4030) else {
        // the head has rolled a little way
        if h.rot < 0.9 {
            let p = h.on(1.1, 0.12, 0.6);
            h.skull(p, 1.0, 1.1);
        }
        return;
    };
    let foot = h.on(0., 0., 0.);
    let on = |t: f32| foot.lerp(top, t);
    if h.up > 0.5 {
        for (t, c) in [(0.30, 0x9c3a2c), (0.36, 0xd8c29a), (0.62, 0x9c3a2c)] {
            let (a, b) = (on(t), on(t + 0.045));
            h.b.next().bar(a, b, 0.165 * k, 0.165 * k, 9, worn(h.rot, c), mat::PLAIN);
        }
    }
    if h.up >= 1.0 {
        // two bones across, with feathers and teeth on strings
        let q = on(0.80);
        for d in [-1.0f32, 1.0] {
            let e = q + h.right * (d * 0.62 * k) + Vec3::Y * 0.12;
            h.b.next().bar(q - h.right * (d * 0.1), e, 0.045, 0.035, 6, worn(h.rot, 0xdccfae), mat::PLAIN);
            for i in 0..3 {
                if h.rot > 0.2 + i as f32 * 0.12 {
                    continue;
                }
                let a = q.lerp(e, 0.45 + i as f32 * 0.25);
                let l = h.dice.range(0.3, 0.55);
                h.b.next().bar(a, a - Vec3::Y * l, 0.008, 0.008, 4, hex(0x3b2c22), mat::CLOTH);
                let c = [0x9c3a2c, 0xd8c29a, 0x3f4a3a][i];
                h.b.next().ball(a - Vec3::Y * (l + 0.10), v3(0.035, 0.12, 0.02), hex(c), mat::PLAIN, 5);
            }
        }
        let y = h.ahead.yaw();
        h.skull(top + Vec3::Y * 0.12, y, 1.55 * k);
    }
}
fn stakes(h: &mut Shape, half: f32) {
    let n = (half * 2.0 / 0.33).round() as usize;
    let done = (h.up * n as f32).ceil() as usize;
    let at = |i: usize| -half + half * 2.0 * (i as f32 + 0.5) / n as f32;
    let mut up = vec![false; n];
    for i in 0..n {
        let (x, z, high, r) = (at(i), (h.dice.f() - 0.5) * 0.14, h.dice.range(1.9, 2.55), h.dice.range(0.10, 0.145));
        let (lean, falls, out) = ((h.dice.f() - 0.5) * 0.16, 0.22 + h.dice.f() * 0.62, h.dice.range(0.05, 0.30));
        if i >= done {
            continue;
        }
        let tone = [0x6f4e36, 0x7b583c, 0x634630, 0x85633f][(h.dice.f() * 4.0) as usize % 4];
        // sharpened at the top, and leaning towards whoever comes
        if let Some(q) = h.pole([x, z], [x + lean, high, z + out], r, falls, tone) {
            up[i] = true;
            let d = (q - h.on(x, -0.3, z)).norm();
            let c = worn(h.rot, tone).lit(1.35);
            h.b.next().bar(q - d * 0.02, q + d * 0.34, r * 0.8, 0.008, 6, c, mat::WOOD);
        }
    }
    // tied together with rope and a rail, as long as both ends of it have something to hold on to
    for w in (0..n).step_by(4) {
        let e = (w + 4).min(n - 1);
        if w < e && up[w] && up[e] && h.rot < 0.45 {
            for y in [0.72f32, 1.52] {
                let (a, b) = (h.on(at(w) - 0.1, y, -0.13), h.on(at(e) + 0.1, y, -0.13));
                h.b.next().bar(a, b, 0.05, 0.05, 5, worn(h.rot, 0x5b3f2c), mat::WOOD);
            }
        }
    }
    if h.up >= 1.0 && h.dice.f() < 0.3 && up[n / 2] && h.rot < 0.3 {
        let (p, y) = (h.on(at(n / 2), 2.75, 0.2), h.ahead.yaw());
        h.skull(p, y, 0.95);
    }
}
fn hut(h: &mut Shape) {
    let (a, b, wall, ridge) = (2.95f32, 2.2f32, 1.75f32, 3.35f32);
    // posts, then what lies on them, then the walls and last the roof
    let part = |from: f32, to: f32| ((h.up - from) / (to - from)).clamp(0.0, 1.0);
    let (posts, beams, walls, roof) = (part(0.0, 0.3), part(0.3, 0.45), part(0.45, 0.72), part(0.72, 1.0));
    let sag = (h.rot * 1.35).min(1.0).powf(1.4);
    let feet = [[-a, -b], [a, -b], [-a, b], [a, b], [0.0, -b], [-0.95, b], [0.95, b], [-a, 0.0], [a, 0.0]];
    for (i, f) in feet.iter().enumerate().take((posts * 9.0).ceil() as usize) {
        let high = if i >= 7 { ridge - 0.1 } else { wall + 0.1 };
        let falls = 0.55 + h.dice.f() * 0.3;
        h.pole(*f, [f[0] * 1.02, high * (1.0 - sag * 0.12), f[1] * 1.02], 0.13, falls, 0x5f4431);
    }
    let y = |v: f32| v * (1.0 - sag * 0.55);
    if beams > 0.0 && h.rot < 0.75 {
        let c = worn(h.rot, 0x55392a);
        for (p, q) in [([-a - 0.5, ridge, 0.0], [a + 0.5, ridge, 0.0]), ([-a - 0.2, wall, -b], [a + 0.2, wall, -b]), ([-a - 0.2, wall, b], [a + 0.2, wall, b])].iter().take((beams * 3.0).ceil() as usize) {
            let mid = h.on(0.0, y(p[1]) - sag * 0.6, p[2]);
            let (s, e) = (h.on(p[0], y(p[1]), p[2]), h.on(q[0], y(q[1]), q[2]));
            h.b.next().bar(s, mid, 0.10, 0.10, 7, c, mat::WOOD);
            h.b.next().bar(mid, e, 0.10, 0.10, 7, c, mat::WOOD);
        }
    }
    let hides = [0x7a5136, 0x8a5f3e, 0x5f4433, 0x9b7148];
    // walls of hide: the back, the sides and beside the door
    let l: Vec<[[f32; 2]; 2]> = vec![[[-a, -b], [0.0, -b]], [[0.0, -b], [a, -b]], [[a, -b], [a, 0.0]], [[a, 0.0], [a, b]], [[-a, 0.0], [-a, -b]], [[-a, b], [-a, 0.0]], [[a, b], [0.95, b]], [[-0.95, b], [-a, b]]];
    let done = (walls * l.len() as f32).ceil() as usize;
    for (i, [p, q]) in l.iter().enumerate() {
        let (gone, c) = (0.25 + h.dice.f() * 0.5, worn(h.rot, hides[(h.dice.f() * 4.0) as usize % 4]));
        if i >= done || h.rot > gone {
            continue;
        }
        let high = |x: f32, z: f32| y(if z.abs() < 0.1 { ridge - 0.25 } else { wall }) - if x.abs() < 0.1 { sag * 0.5 } else { 0.0 };
        let w = [h.on(p[0], 0.0, p[1]), h.on(q[0], 0.0, q[1]), h.on(q[0], high(q[0], q[1]), q[1]), h.on(p[0], high(p[0], p[1]), p[1])];
        h.hide(w, 0.05 + sag * 0.2, c);
    }
    // the roof hangs over the edges
    let n = 5;
    let done = (roof * (n * 2) as f32).ceil() as usize;
    for i in 0..n * 2 {
        let (s, k) = (if i % 2 == 0 { 1.0f32 } else { -1.0 }, i / 2);
        let (gone, c) = (0.10 + h.dice.f() * 0.72, worn(h.rot, hides[(h.dice.f() * 4.0) as usize % 4]));
        if i >= done || h.rot > gone {
            continue;
        }
        let long = a + 0.45;
        let x = |k: usize| -long + long * 2.0 * k as f32 / n as f32;
        let (x0, x1) = (x(k) - 0.05, x(k + 1) + 0.05);
        let low = |x: f32| sag * 0.9 * (1.0 - (x / long).abs());
        let q = [h.on(x0, y(wall) - 0.22 - low(x0), s * (b + 0.45)), h.on(x1, y(wall) - 0.22 - low(x1), s * (b + 0.45)), h.on(x1, y(ridge) + 0.12 - low(x1), 0.0), h.on(x0, y(ridge) + 0.12 - low(x0), 0.0)];
        h.hide(if s > 0.0 { q } else { [q[1], q[0], q[3], q[2]] }, 0.10 + sag * 0.35, c);
    }
    if h.up >= 1.0 && h.rot < 0.35 {
        // tusks that cross over the gables, and whose hut it is over the door
        for d in [-1.0f32, 1.0] {
            for s in [-1.0f32, 1.0] {
                let line: Vec<(Vec3, f32, Rgb)> = (0..=7).map(|i| i as f32 / 7.0).map(|t| (h.on(d * (a + 0.42), y(ridge) - 0.55 + t * 1.75, s * (0.75 - t * 1.35 + t * t * 0.95)), 0.13 * (1.0 - t * 0.9), worn(h.rot, 0xe4d9bd).lit(0.8 + t * 0.25))).collect();
                h.b.next().tube(&line, 8, mat::PLAIN);
            }
        }
        let (p, w) = (h.on(0., y(wall) + 0.42, b + 0.62), h.ahead.yaw());
        h.skull(p, w, 1.9);
        // a red cloth on each side of the door
        for s in [-1.0f32, 1.0] {
            let x = s * 1.9;
            let q = [h.on(x - 0.34, 0.55, b + 0.10), h.on(x + 0.34, 0.45, b + 0.10), h.on(x + 0.36, wall - 0.05, b + 0.08), h.on(x - 0.36, wall - 0.05, b + 0.08)];
            h.hide(q, 0.04, worn(h.rot, 0x93342a));
        }
    }
}
fn tower(h: &mut Shape) {
    let high = 4.7;
    let k = 1.05;
    // at some point it all comes down at once, and lies there as a heap
    if h.rot > 0.7 {
        for i in 0..9 {
            let (a, l, x, z) = (h.dice.f() * TAU, h.dice.range(1.4, 3.4), h.dice.range(-1.2, 1.2), h.dice.range(-1.2, 1.2));
            let y = 0.08 + (i % 3) as f32 * 0.13;
            let (p, q) = (h.on(x, y, z), h.on(x + a.sin() * l, y + 0.1, z + a.cos() * l));
            h.b.next().bar(p, q, 0.10, 0.08, 6, worn(h.rot, 0x634630), mat::WOOD);
        }
        return;
    }
    let lean = [(h.dice.f() - 0.5) * h.rot * 2.2, (h.dice.f() - 0.5) * h.rot * 2.2];
    let legs = (h.up / 0.35 * 4.0).ceil() as usize;
    let up = |h: &Shape, x: f32, y: f32, z: f32| h.on(x, 0.0, z) + Vec3::Y * y + h.right * (lean[0] * y / high) + h.ahead * (lean[1] * y / high);
    for [x, z] in [[-k, -k], [k, k], [k, -k], [-k, k]].iter().take(legs) {
        let (p, q) = (up(h, x * 1.18, -0.3, z * 1.18), up(h, *x, high + 1.0, *z));
        h.b.next().bar(p, q, 0.115, 0.09, 7, worn(h.rot, 0x634630), mat::WOOD);
    }
    if h.up > 0.35 {
        for (i, (p, q)) in [([-k, -k], [k, -k]), ([k, -k], [k, k]), ([k, k], [-k, k]), ([-k, k], [-k, -k])].iter().enumerate() {
            if h.up < 0.35 + (i + 1) as f32 * 0.06 {
                break;
            }
            let (a, b) = (up(h, p[0] * 1.12, 1.0, p[1] * 1.12), up(h, q[0], 3.3, q[1]));
            h.b.next().bar(a, b, 0.05, 0.05, 6, worn(h.rot, 0x5b3f2c), mat::WOOD);
        }
    }
    let boards = ((h.up - 0.6) / 0.2 * 7.0).ceil().clamp(0.0, 7.0) as usize;
    for i in 0..boards {
        if h.dice.f() < h.rot * 0.8 {
            continue;
        }
        let x = -k - 0.2 + (i as f32 + 0.5) * (2.0 * k + 0.4) / 7.0;
        let (a, b) = (up(h, x, high, -k - 0.25), up(h, x, high, k + 0.25));
        let c = worn(h.rot, 0x7b583c).lit(h.dice.range(0.85, 1.1));
        let turn = Quat::axis(Vec3::Y, h.ahead.yaw());
        h.b.next().hewn((a + b) * 0.5, turn, v3(0.31, 0.07, 2.0 * k + 0.5), c, mat::WOOD, h.dice.f());
    }
    if h.up > 0.85 {
        // a rail around it, hides against the wind and a roof
        for (i, (p, q)) in [([-k, -k], [k, -k]), ([k, -k], [k, k]), ([k, k], [-k, k]), ([-k, k], [-k, -k])].iter().enumerate() {
            let (a, b) = (up(h, p[0], high + 0.95, p[1]), up(h, q[0], high + 0.95, q[1]));
            h.b.next().bar(a, b, 0.05, 0.05, 6, worn(h.rot, 0x5b3f2c), mat::WOOD);
            let (gone, c) = (0.2 + h.dice.f() * 0.5, worn(h.rot, [0x7a5136, 0x8a5f3e, 0x5f4433, 0x93342a][i]));
            if h.rot < gone {
                let w = [up(h, p[0], high + 0.05, p[1]), up(h, q[0], high + 0.05, q[1]), b, a];
                h.hide(w, 0.05, c);
            }
        }
        if h.up >= 1.0 {
            let y = h.ahead.yaw();
            let p = up(h, 0., high + 1.12, k);
            h.skull(p, y, 1.2);
            // a ladder against the back
            for s in [-0.24f32, 0.24] {
                let (a, b) = (up(h, s, -0.05, -k - 1.15), up(h, s, high + 0.35, -k - 0.22));
                h.b.next().bar(a, b, 0.04, 0.04, 6, worn(h.rot, 0x6b4a32), mat::WOOD);
            }
            for i in 1..13 {
                let t = i as f32 / 13.0;
                if h.dice.f() < h.rot {
                    continue;
                }
                let z = -k - 1.15 + 0.93 * t;
                let (a, b) = (up(h, -0.24, (high + 0.4) * t, z), up(h, 0.24, (high + 0.4) * t, z));
                h.b.next().bar(a, b, 0.028, 0.028, 5, worn(h.rot, 0x6b4a32), mat::WOOD);
            }
        }
    }
}
/// The ground they have worn bare: from the gate to the fire and around it. It grows with them, and the grass comes back
/// from the edges when they are gone.
pub fn bare(t: &Tribe) -> f32 {
    let r = 4.5 + (t.days as f32 * 0.9).min(6.5);
    (r * (1.0 - t.empty.map_or(0.0, |e| (e / 12.0) as f32))).max(0.0)
}
pub fn earth(t: &Tribe) -> Builder {
    let mut b = Builder::new();
    let r = bare(t);
    if r < 1.0 {
        return b;
    }
    let (n, m) = (28, 5);
    let mut dice = Rng::new(t.no.wrapping_mul(977) | 1);
    let edge: Vec<f32> = (0..n).map(|_| dice.range(0.82, 1.12)).collect();
    let (gs, gc) = t.turn.sin_cos();
    let at = |i: usize, j: usize| {
        let a = i as f32 / n as f32 * TAU;
        let d = v3(a.sin(), 0., a.cos());
        // farther out towards the gate, where they come and go
        let far = r * edge[i % n] * (1.0 + 0.75 * (d.x * gs + d.z * gc).max(0.0).powi(6));
        v3(t.x, 0., t.z) + d * (far * j as f32 / m as f32)
    };
    for i in 0..n {
        for j in 0..m {
            let q = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)].map(|q| q);
            let base = b.verts.len();
            b.quad(q, Rgb(120, 96, 70), mat::GROUND);
            for (v, k) in b.verts[base..].iter_mut().zip([j, j + 1, j + 1, j]) {
                let (q, e) = (v.pos, 0.4);
                let y = soil(q.x, q.z);
                let up = v3(soil(q.x - e, q.z) - soil(q.x + e, q.z), 2.0 * e, soil(q.x, q.z - e) - soil(q.x, q.z + e)).norm();
                let c = super::super::ground::colour(q.x as f64, q.z as f64, y as f64);
                // painted like a road: earth in the middle, and frayed into the grass at the edge
                let d = (k as f32 / m as f32 - 0.62) * 9.0;
                *v = ink::mesh::vert(v3(q.x, y + if k == m { -0.05 } else { 0.045 }, q.z), up, c, mat::GROUND, 0);
                v.normal[3] = ((2.6 + d) / 12.0 * 127.0).clamp(-127.0, 127.0) as i8;
            }
        }
    }
    b
}
/// What of it stands in somebody's way.
pub fn blocks(t: &Tribe, p: &Part, s: Step) -> Vec<Block> {
    let ([a, b], h, round) = p.half();
    let (grown, rot) = (s.0 as f32 / UP, s.1 as f32 / DOWN);
    let least = match p.what { What::Fire => 0.0, What::Stakes => 0.5, _ => 0.3 };
    let most = match p.what { What::Fire => 0.5, What::Stakes => 0.45, What::Tower => 0.7, _ => 0.6 };
    if grown <= least || rot > most {
        return vec![];
    }
    let yaw = t.turn + p.yaw;
    let (c, right, ahead) = (t.at(p.at), Vec3::heading(yaw + PI * 0.5), Vec3::heading(yaw));
    let put = |x: f32, z: f32, r: f32, h: f32| { let q = right * x + ahead * z; Block { x: c[0] + q.x, z: c[1] + q.z, a: r, b: r, h, round: true } };
    match p.what {
        _ if round => vec![put(0., 0., a, h)],
        What::Tower => [[-1.0f32, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]].iter().map(|q| put(q[0] * a, q[1] * b, 0.26, h)).collect(),
        // round ones side by side, since it may look in any direction
        What::Hut => (0..8).map(|i| put(-a + 0.95 + (i % 4) as f32 * (a - 0.95) * 2.0 / 3.0, if i < 4 { -b + 1.15 } else { b - 1.15 }, 1.2, h)).collect(),
        What::Stakes => {
            let n = ((grown.min(1.0) * a * 2.0) / 0.5).ceil() as usize;
            (0..n).map(|i| put(-a + 0.25 + i as f32 * 0.5, 0.1, 0.30, h)).filter(|q| q.a > 0.0).collect()
        }
        _ => vec![put(-a * 0.5, 0., b, h), put(a * 0.5, 0., b, h)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_grows_and_falls_apart_and_nothing_flies() {
        let t = Tribe { slot: 0, no: 5, x: -1200.0, z: 640.0, turn: 0.7, days: 20.0, empty: None };
        for p in t.parts() {
            let whole = build(&t, &p, (UP as u8, 0)).verts.len();
            assert!(whole > 60, "{:?} is nothing", p.what);
            for s in (1..=UP as u8).map(|g| (g, 0)).chain((1..DOWN as u8).map(|r| (UP as u8, r))) {
                let b = build(&t, &p, s);
                let c = t.at(p.at);
                assert!(b.verts.len() <= whole * 3 / 2, "{:?} at {s:?} has {} corners, and {whole} when it is new", p.what, b.verts.len());
                let odd = b.verts.iter().find(|v| !(v.pos.y.is_finite() && (-1.2..7.6).contains(&(v.pos.y - soil(v.pos.x, v.pos.z))) && (v.pos.x - c[0]).hypot(v.pos.z - c[1]) < 6.5)).map(|v| (v.pos, v.pos.y - soil(v.pos.x, v.pos.z), (v.pos.x - c[0]).hypot(v.pos.z - c[1])));
                assert!(odd.is_none() && b.verts.iter().all(|v| v.pos.y.is_finite() && (-1.2..7.6).contains(&(v.pos.y - soil(v.pos.x, v.pos.z))) && (v.pos.x - c[0]).hypot(v.pos.z - c[1]) < 6.5), "{:?} at {s:?}: {odd:?}", p.what);
            }
            assert!(!stands((UP as u8, DOWN as u8)) && blocks(&t, &p, (UP as u8, DOWN as u8 - 1)).is_empty());
            // what stands in the way is where one sees it
            for q in blocks(&t, &p, (UP as u8, 0)) {
                let c = t.at(p.at);
                assert!((q.x - c[0]).hypot(q.z - c[1]) < 3.3);
            }
        }
        assert!(bare(&t) > 9.0 && bare(&Tribe { empty: Some(12.0), ..t }) == 0.0);
        assert!(earth(&t).verts.len() > 200);
    }
}
