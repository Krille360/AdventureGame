//! Hair as thick, pointed locks, the way it is drawn. Every lock starts on the scalp, follows
//! the head down, and falls freely where there is nothing left to lie on.

use super::body::*;
use super::figure::*;
use super::rig::*;
use ink::mesh::*;
use ink::sculpt::*;
use ink::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    Long,
    Bob,
    Ponytail,
    Bun,
    Braid,
    Short,
    Swept,
    Wild,
    Bald,
    HalfUp,
    Crown,
    Layers,
    Flow,
    Hime,
    Wavy,
    Side,
    Twin,
    LowTwin,
    Drill,
    Chignon,
    Wolf,
    Spiky,
}
/// Every style there is. New ones go last, because a saved hero remembers the number.
pub const STYLES: [Style; 22] = [Style::Long, Style::Bob, Style::Ponytail, Style::Bun, Style::Braid, Style::Short, Style::Swept, Style::Wild, Style::Bald, Style::HalfUp, Style::Crown, Style::Layers, Style::Flow, Style::Hime, Style::Wavy, Style::Side, Style::Twin, Style::LowTwin, Style::Drill, Style::Chignon, Style::Wolf, Style::Spiky];
type Named = &'static [(Style, &'static str)];
/// What women and men can choose between.
pub const WOMEN: Named = &[
    (Style::Long, "Long"), (Style::HalfUp, "Half-up with side braids"), (Style::Crown, "Crown braid"), (Style::Layers, "Long layers"), (Style::Flow, "Flowing, very long"), (Style::Hime, "Princess cut"), (Style::Wavy, "Wavy"),
    (Style::Ponytail, "Ponytail"), (Style::Side, "Side tail"), (Style::Twin, "Twin tails"), (Style::Braid, "Braid"), (Style::LowTwin, "Two low braids"), (Style::Drill, "Ringlets"), (Style::Bob, "Bob"), (Style::Bun, "Bun"),
    (Style::Chignon, "Low chignon"), (Style::Wolf, "Wolf cut"), (Style::Short, "Short"), (Style::Wild, "Messy"), (Style::Spiky, "Spiky"), (Style::Bald, "None"),
];
pub const MEN: Named = &[
    (Style::Wild, "Messy"), (Style::Short, "Short"), (Style::Spiky, "Spiky"), (Style::Wolf, "Wolf cut"), (Style::Swept, "Swept back"), (Style::HalfUp, "Half-up"), (Style::Layers, "Layered"), (Style::Long, "Long"),
    (Style::Flow, "Very long"), (Style::Ponytail, "Ponytail"), (Style::Wavy, "Wavy"), (Style::Braid, "Braid"), (Style::Bun, "Topknot"), (Style::Bald, "None"),
];

/// Strings of bones that hair hangs on: where each starts and how far down it reaches.
#[derive(Clone, Default)]
pub struct Chains {
    pub points: Vec<Vec<Vec3>>,
}
pub const LINKS: usize = 4;

struct Lock {
    root: Vec3,
    /// Which way it sets off, and how long it keeps to that before it falls.
    dir: Vec3,
    keep: f32,
    len: f32,
    width: f32,
    thick: f32,
    /// How far from the head it lies, at the root and at the end.
    lift: [f32; 2],
    /// Bends the tip: outwards, and sideways.
    curl: [f32; 2],
    free: bool,
}

pub struct Hair<'a> {
    b: &'a Body,
    m: &'a mut Model,
    colour: Rgb,
    part: u8,
    chains: Chains,
    seed: Rng,
    fine: f32,
}
/// The scalp, in the head's own measure.
fn scalp(q: Vec3) -> f32 {
    egg(v3(q.x.abs(), q.y, q.z), v3(0., 0.030, -0.014), v3(0.0800, 0.0935, 0.0985))
}
fn ray(yaw: f32, up: f32) -> Vec3 {
    let (s, c) = up.sin_cos();
    v3(yaw.sin() * c, s, yaw.cos() * c)
}
impl Hair<'_> {
    fn on_scalp(&self, yaw: f32, up: f32) -> Vec3 {
        let d = ray(yaw, up);
        let o = v3(0., 0.030, -0.014);
        o + d * (1.0 / v3(d.x / 0.0800, d.y / 0.0935, d.z / 0.0985).len())
    }
    fn weights(&self, w: Vec3) -> ([u8; 4], [u8; 4]) {
        let mut v = [0f32; BONES];
        v[HEAD] = 1.0;
        let n = self.chains.points.len();
        if n > 0 {
            // the two nearest strings share the hair between them
            let c = |k: usize| {
                let p = &self.chains.points[k];
                let q = p.iter().map(|q| (*q - w).len()).fold(f32::MAX, f32::min);
                1.0 / (0.02 + v3(p[1].x - w.x, 0., p[1].z - w.z).len().min(q)).powi(3)
            };
            let mut near: Vec<(f32, usize)> = (0..n).map(|k| (c(k), k)).collect();
            near.sort_by(|a, b| b.0.total_cmp(&a.0));
            near.truncate(2);
            let sum: f32 = near.iter().map(|k| k.0).sum();
            for (g, k) in near {
                let p = &self.chains.points[k];
                let (dir, len) = ((p[LINKS] - p[0]).norm(), (p[LINKS] - p[0]).len());
                let t = ((w - p[0]).dot(dir) / len * LINKS as f32).clamp(-1.0, LINKS as f32 - 0.51);
                let g = g / sum;
                let hang = ease(-0.6, 0.5, t);
                v[HEAD] -= g * hang;
                let i = (t - 0.5).max(0.0);
                let (a, f) = (i as usize, i.fract());
                v[LOOSE + k * LINKS + a] += g * hang * (1.0 - f);
                v[LOOSE + k * LINKS + (a + 1).min(LINKS - 1)] += g * hang * f;
            }
        }
        pack_weights(&v)
    }
    fn vertex(&mut self, q: Vec3, n: Vec3, c: Rgb) -> u32 {
        let w = self.b.skull + q * self.b.big;
        let (bones, weights) = self.weights(w);
        self.m.verts.push(SkinVert { v: vert(w, n, c, mat::HAIR, self.part), bones, weights, uv: NO_FACE });
        self.m.verts.len() as u32 - 1
    }
    fn lock(&mut self, l: &Lock) {
        let n = ((l.len / 0.016 / self.fine) as usize).clamp(4, 26);
        let ds = l.len / n as f32;
        let mut p = l.root;
        let mut d = l.dir.norm();
        let mut path = Vec::with_capacity(n + 1);
        let out = |q: Vec3| gradient(&|p| scalp(p), q, 0.002);
        let body = |q: Vec3| self.b.skin(self.b.skull + q * self.b.big, 0.02) / self.b.big;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            path.push(p);
            let far = ds * (i as f32);
            let fall = ease(l.keep * 0.4, l.keep, far);
            let mut want = l.dir.norm().lerp(v3(0., -1., 0.), fall);
            let g = out(p);
            want += g * (l.curl[0] * ease(0.55, 1.0, t)) + v3(p.z, 0., -p.x).norm() * (l.curl[1] * ease(0.35, 1.0, t));
            // keep to the head while there is head to lie on
            let h = lerp(l.lift[0], l.lift[1], t);
            let near = scalp(p);
            if near < h + 0.012 {
                want -= g * want.dot(g).min(0.0);
                want -= g * want.dot(g).max(0.0) * 0.6;
            }
            d = d.lerp(want.norm(), 0.55).norm();
            p += d * ds;
            // combed hair keeps to the head all the way
            let loose = scalp(p) - h;
            if l.curl == [0.0, 0.0] && !l.free && loose > 0.0 && l.keep < 1.0 {
                p -= out(p) * loose * 0.8;
            }
            for _ in 0..2 {
                let e = h - scalp(p);
                if e > 0.0 {
                    p += out(p) * e;
                }
                if l.free && p.y < -0.05 {
                    let e = 0.012 + l.thick * 0.5 - body(p);
                    if e > 0.0 {
                        p += gradient(&body, p, 0.003) * e.min(0.02);
                    }
                }
            }
        }
        self.part = (self.part + 29) & 127;
        #[allow(non_snake_case)]
        let K: usize = if self.fine > 2.0 { 4 } else { 8 };
        let tone = self.colour.lit(1.0 + (self.seed.f() - 0.5) * 0.10);
        let first = self.m.verts.len() as u32;
        let mut side = Vec3::ZERO;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let tan = (path[(i + 1).min(n)] - path[i.saturating_sub(1)]).norm();
            let nrm = out(path[i]);
            let s = tan.cross(nrm).norm();
            side = if i == 0 { s } else { side.lerp(s, 0.5).norm() };
            let side = (side - tan * side.dot(tan)).norm();
            let up = side.cross(tan);
            // swells quickly from the root, then tapers to a point
            let w = l.width * (0.62 + 0.38 * ease(0.0, 0.25, t)) * (1.0 - t.powf(2.6)).max(0.0).powf(0.80);
            let h = l.thick * (0.7 + 0.3 * ease(0.0, 0.3, t)) * (1.0 - t.powi(3)).max(0.0).sqrt();
            for k in 0..K {
                let a = k as f32 / K as f32 * TAU;
                let (sa, ca) = a.sin_cos();
                // a lens with a ridge along its back
                let q = path[i] + side * (ca * w) + up * (sa * h * if sa > 0.0 { 1.15 } else { 0.6 });
                let nn = (side * (ca * h.max(1e-4)) + up * (sa * w.max(1e-4))).norm();
                self.vertex(q, nn, tone.mix(self.colour.lit(0.72), ease(0.35, 0.0, t) * 0.35));
            }
        }
        let (n, k) = (n as u32, K as u32);
        for i in 0..n {
            for j in 0..k {
                let (a, b) = (first + i * k + j, first + i * k + (j + 1) % k);
                self.m.idx.extend([a, a + k, b, b, a + k, b + k]);
            }
        }
    }
    /// A layer close to the scalp, so that skin never shows between the locks.
    fn cap(&mut self, thick: f32, line: impl Fn(f32) -> f32) {
        self.part = (self.part + 29) & 127;
        let f = |q: Vec3| {
            let a = q.x.abs().atan2(q.z + 0.014);
            let ear = egg(v3(q.x.abs(), q.y, q.z), v3(0.082, -0.004, -0.010), v3(0.020, 0.026, 0.019));
            let strands = 0.0016 * (a * 34.0 + (q.y * 60.0).sin() * 0.4).sin() * ease(0.10, 0.04, q.y);
            cut(cut(scalp(q) - thick - strands, line(a) - q.y, 0.006), -ear, 0.004)
        };
        let s = carve(f, v3(-0.11, -0.10, -0.13), v3(0.11, 0.145, 0.105), 0.0050 * self.fine);
        let base = self.m.verts.len() as u32;
        for (p, n) in s.pos.iter().zip(&s.normal) {
            self.vertex(*p, *n, self.colour.lit(0.93));
        }
        self.m.idx.extend(s.idx.iter().map(|i| i + base));
    }
    fn fringe(&mut self, n: usize, len: f32, sweep: f32, width: f32) {
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let yaw = t * 0.98 + sweep * 0.10;
            let j = self.seed.range(-1.0, 1.0);
            let root = self.on_scalp(yaw * 0.9 - sweep * 0.35, 1.34 - 0.10 * t.abs());
            let to = ray(yaw + sweep * 0.55, -0.35);
            let l = len * (1.0 + 0.20 * t.abs() + 0.09 * j) + 0.040;
            self.lock(&Lock { root, dir: v3(to.x, -0.25 - 0.45 * t.abs(), to.z), keep: l * (0.8 - 0.50 * t.abs()), len: l, width: width * (1.0 + 0.15 * j), thick: 0.0075, lift: [0.010, 0.0150 + 0.002 * j], curl: [0.04, sweep * 0.25 + 0.05 * j], free: false });
        }
    }
    /// Locks around the sides and back. `from` and `to` are directions in radians, 0 straight ahead.
    #[allow(clippy::too_many_arguments)]
    fn skirt(&mut self, n: usize, from: f32, to: f32, up: f32, len: f32, width: f32, lift: [f32; 2], curl: f32, free: bool) {
        for i in 0..n {
            for s in [-1.0, 1.0] {
                let t = (i as f32 + 0.5) / n as f32;
                let yaw = lerp(from, to, t) * s;
                let j = self.seed.range(-1.0, 1.0);
                let root = self.on_scalp(yaw, up + j * 0.05);
                let d = ray(yaw, 0.0);
                let l = len * (1.0 + 0.09 * j);
                self.lock(&Lock { root, dir: v3(d.x, -0.9, d.z), keep: 0.05, len: l, width: width * (1.0 + 0.12 * j), thick: 0.0095, lift, curl: [curl, 0.10 * j], free });
            }
        }
    }
}

pub fn grow(m: &mut Model, b: &Body, style: Style, colour: Rgb, seed: u32, fine: f32) -> Chains {
    let mut chains = Chains::default();
    let at = |q: Vec3| b.skull + q * b.big;
    let string = |a: Vec3, z: Vec3| (0..=LINKS).map(|i| at(a.lerp(z, i as f32 / LINKS as f32))).collect::<Vec<_>>();
    match style {
        Style::Long | Style::Layers | Style::Flow | Style::Hime | Style::Wavy | Style::HalfUp | Style::Crown => {
            let k = match style { Style::Flow => 1.65, Style::Layers => 1.10, Style::Hime => 1.25, Style::Crown => 0.95, _ => 1.0 };
            for (x, z, x1, z1, l) in [(0.078, 0.030, 0.082, 0.052, 0.30 * k), (0.072, -0.060, 0.090, -0.085, 0.40 * k)] {
                for s in [-1.0, 1.0] {
                    chains.points.push(string(v3(s * x, -0.030, z), v3(s * x1, -0.030 - l, z1)));
                }
            }
            chains.points.push(string(v3(0., -0.030, -0.105), v3(0., -0.03 - 0.41 * k, -0.130)));
        }
        Style::Ponytail => chains.points.push(string(v3(0., 0.055, -0.135), v3(0., -0.33, -0.175))),
        Style::Braid => chains.points.push(string(v3(0.060, -0.070, 0.020), v3(0.070, -0.34, 0.135))),
        Style::Side => chains.points.push(string(v3(0.088, 0.020, -0.055), v3(0.135, -0.36, -0.030))),
        Style::Twin => for s in [-1.0, 1.0] {
            chains.points.push(string(v3(s * 0.098, 0.060, -0.062), v3(s * 0.175, -0.44, -0.085)));
        },
        Style::LowTwin => for s in [-1.0, 1.0] {
            chains.points.push(string(v3(s * 0.066, -0.075, -0.010), v3(s * 0.082, -0.35, 0.120)));
        },
        Style::Drill => for s in [-1.0, 1.0] {
            chains.points.push(string(v3(s * 0.088, -0.010, 0.020), v3(s * 0.112, -0.27, 0.095)));
            chains.points.push(string(v3(s * 0.070, -0.030, -0.080), v3(s * 0.095, -0.33, -0.145)));
        },
        Style::Wolf => chains.points.push(string(v3(0., -0.050, -0.105), v3(0., -0.24, -0.125))),
        _ => {}
    }
    if style == Style::Bald {
        return chains;
    }
    let mut h = Hair { b, m, colour, part: 60, chains, seed: Rng::new(seed), fine };
    let table = |p: &'static [(f32, f32)]| {
        move |a: f32| {
            let i = p.iter().position(|q| q.0 >= a).unwrap_or(p.len() - 1).max(1);
            lerp(p[i - 1].1, p[i].1, ease(p[i - 1].0, p[i].0, a))
        }
    };
    let soft = table(&[(0., 0.062), (0.7, 0.052), (1.15, 0.006), (1.38, -0.026), (1.75, -0.014), (2.2, -0.052), (PI, -0.066)]);
    match style {
        Style::Long => {
            h.cap(0.0105, soft);
            h.skirt(4, 2.35, 3.05, 0.55, 0.52, 0.030, [0.012, 0.020], 0.02, true);
            h.skirt(4, 1.50, 2.35, 0.62, 0.48, 0.027, [0.012, 0.022], 0.03, true);
            h.skirt(6, 1.25, 3.05, 1.36, 0.42, 0.029, [0.016, 0.027], 0.05, true);
            h.skirt(2, 1.12, 1.42, 0.78, 0.34, 0.017, [0.014, 0.022], 0.0, true);
            h.fringe(9, 0.108, 0.35, 0.0175);
        }
        Style::Bob => {
            h.cap(0.0105, soft);
            h.skirt(5, 1.75, 3.05, 0.50, 0.190, 0.027, [0.013, 0.026], -0.45, false);
            h.skirt(6, 1.20, 3.05, 1.36, 0.255, 0.029, [0.016, 0.032], -0.40, false);
            h.skirt(2, 1.10, 1.45, 0.80, 0.195, 0.020, [0.014, 0.024], -0.25, false);
            h.fringe(9, 0.112, -0.15, 0.0180);
        }
        Style::Ponytail | Style::Bun => {
            h.cap(0.0110, soft);
            // combed back to where it is tied
            let tie = if style == Style::Bun { v3(0., 0.070, -0.110) } else { v3(0., 0.062, -0.118) };
            for i in 0..12 {
                for s in [-1.0, 1.0] {
                    let t = i as f32 / 11.0;
                    let root = h.on_scalp(s * lerp(0.35, 2.75, t), lerp(1.15, -0.42, ease(0.0, 0.75, t)));
                    let l = (tie - root).len() * 1.12;
                    h.lock(&Lock { root, dir: tie - root, keep: 9.0, len: l, width: 0.0175, thick: 0.0060, lift: [0.0115, 0.0150], curl: [0.0, 0.0], free: false });
                }
            }
            if style == Style::Bun {
                for i in 0..9 {
                    let a = i as f32 / 9.0 * TAU;
                    let (s, c) = a.sin_cos();
                    let root = tie + v3(s * 0.026, c * 0.026, -0.022);
                    h.ring(root, tie + v3(0., 0.004, -0.030), a);
                }
            } else {
                for i in 0..11 {
                    let a = i as f32 / 11.0 * TAU;
                    let (s, c) = a.sin_cos();
                    let k = h.seed.range(0.85, 1.1);
                    h.lock(&Lock { root: tie + v3(s * 0.010, c * 0.010 - 0.004, -0.012), dir: v3(s * 0.45, 0.25 + c * 0.3, -1.0), keep: 0.075, len: 0.44 * k, width: 0.022, thick: 0.013, lift: [0.0, 0.03], curl: [0.05, 0.1 * s], free: true });
                }
                h.band(tie + v3(0., -0.001, -0.012), 0.0165);
            }
            h.skirt(1, 1.16, 1.20, 0.75, 0.20, 0.0110, [0.014, 0.018], 0.0, false);
            h.fringe(8, 0.104, 0.5, 0.0165);
        }
        Style::Braid => {
            h.cap(0.0115, soft);
            h.skirt(7, 1.25, 3.05, 1.36, 0.215, 0.028, [0.014, 0.016], -0.5, false);
            h.braid(0, 16, 1.12);
            h.skirt(1, 1.14, 1.20, 0.78, 0.17, 0.0120, [0.014, 0.018], 0.0, false);
            h.fringe(9, 0.106, 0.45, 0.0170);
        }
        Style::Short => {
            h.cap(0.0110, table(&[(0., 0.066), (0.8, 0.056), (1.2, 0.012), (1.42, -0.012), (1.75, -0.006), (2.2, -0.030), (PI, -0.046)]));
            h.skirt(6, 1.30, 3.05, 0.35, 0.075, 0.0200, [0.012, 0.018], 0.25, false);
            h.skirt(7, 1.10, 3.00, 0.85, 0.105, 0.0215, [0.015, 0.024], 0.30, false);
            h.skirt(6, 0.95, 3.05, 1.38, 0.105, 0.0220, [0.018, 0.028], 0.42, false);
            h.fringe(8, 0.090, -0.55, 0.0180);
        }
        Style::Swept => {
            h.cap(0.0110, table(&[(0., 0.070), (0.8, 0.060), (1.2, 0.010), (1.42, -0.018), (1.75, -0.008), (2.2, -0.040), (PI, -0.058)]));
            for i in 0..9 {
                let t = i as f32 / 8.0 * 2.0 - 1.0;
                let root = h.on_scalp(t * 1.12, 0.60 - 0.22 * t * t);
                let k = h.seed.range(0.9, 1.1);
                h.lock(&Lock { root, dir: v3(t * 0.10, 0.60, -0.90), keep: 0.17, len: 0.265 * k, width: 0.0225, thick: 0.0095, lift: [0.012, 0.0165], curl: [0.0, 0.0], free: false });
            }
            h.skirt(7, 1.30, 3.05, 0.55, 0.115, 0.0220, [0.012, 0.015], 0.0, false);
            h.skirt(4, 1.90, 3.05, 1.10, 0.185, 0.0235, [0.0145, 0.018], 0.0, false);
        }
        Style::Wild => {
            h.cap(0.0120, soft);
            h.tufts(5, 0.12, 0.115, 0.0230, 0.55, 0.030);
            h.tufts(6, 0.52, 0.125, 0.0250, 0.75, 0.036);
            h.tufts(6, 0.92, 0.125, 0.0250, 0.90, 0.042);
            h.tufts(4, 1.24, 0.110, 0.0240, 1.00, 0.044);
            h.fringe(8, 0.108, 0.4, 0.0195);
        }
        Style::Spiky => {
            h.cap(0.0120, soft);
            for (n, up, len) in [(6, -0.05, 0.060), (6, 0.35, 0.070), (6, 0.78, 0.078), (4, 1.18, 0.082)] {
                h.spikes(n, up, len);
            }
            h.fringe(7, 0.092, 0.7, 0.0200);
        }
        Style::Layers => {
            h.cap(0.0110, soft);
            h.skirt(5, 1.70, 3.05, 0.45, 0.56, 0.027, [0.012, 0.022], 0.10, true);
            h.skirt(5, 1.35, 3.00, 0.85, 0.42, 0.027, [0.015, 0.030], 0.35, true);
            h.skirt(6, 1.20, 3.05, 1.36, 0.30, 0.028, [0.018, 0.036], 0.55, true);
            h.skirt(2, 1.05, 1.40, 0.95, 0.20, 0.019, [0.016, 0.030], 0.35, false);
            h.fringe(8, 0.112, 0.7, 0.0190);
        }
        Style::Flow => {
            h.cap(0.0110, soft);
            h.skirt(5, 2.20, 3.05, 0.50, 0.92, 0.031, [0.012, 0.024], 0.06, true);
            h.skirt(4, 1.50, 2.35, 0.62, 0.78, 0.028, [0.012, 0.026], 0.08, true);
            h.skirt(6, 1.25, 3.05, 1.36, 0.70, 0.030, [0.016, 0.030], 0.10, true);
            h.skirt(2, 1.08, 1.42, 0.80, 0.46, 0.017, [0.014, 0.024], 0.05, true);
            h.fringe(9, 0.112, 0.55, 0.0175);
        }
        Style::Hime => {
            h.cap(0.0108, soft);
            h.skirt(6, 1.75, 3.05, 0.50, 0.66, 0.030, [0.012, 0.018], 0.0, true);
            h.skirt(7, 1.35, 3.05, 1.36, 0.62, 0.030, [0.015, 0.021], 0.0, true);
            // cut straight beside the cheeks, and straight across the forehead
            h.skirt(3, 1.02, 1.36, 0.85, 0.215, 0.019, [0.015, 0.018], 0.0, false);
            h.fringe(11, 0.104, 0.0, 0.0165);
        }
        Style::Wavy => {
            h.cap(0.0115, soft);
            for (n, up, len, lift) in [(5, 0.50, 0.50, 0.026), (6, 0.90, 0.46, 0.034), (6, 1.36, 0.42, 0.038)] {
                h.waves(n, up, len, lift);
            }
            h.fringe(8, 0.114, 0.6, 0.0190);
        }
        Style::HalfUp | Style::Crown => {
            h.cap(0.0110, soft);
            h.skirt(4, 2.35, 3.05, 0.40, 0.50, 0.030, [0.012, 0.020], 0.04, true);
            h.skirt(4, 1.50, 2.35, 0.45, 0.44, 0.027, [0.012, 0.022], 0.06, true);
            let tie = v3(0., 0.050, -0.112);
            for i in 0..9 {
                for s in [-1.0, 1.0] {
                    let t = i as f32 / 8.0;
                    let root = h.on_scalp(s * lerp(0.40, 2.30, t), lerp(1.12, 0.35, ease(0.0, 0.8, t)));
                    h.lock(&Lock { root, dir: tie - root, keep: 9.0, len: (tie - root).len() * 1.10, width: 0.0175, thick: 0.0060, lift: [0.0115, 0.0150], curl: [0.0, 0.0], free: false });
                }
            }
            if style == Style::HalfUp {
                h.skirt(4, 2.40, 3.05, 0.90, 0.40, 0.026, [0.020, 0.032], 0.10, true);
                h.band(tie + v3(0., 0., -0.012), 0.0150);
                for s in [-1.0, 1.0] {
                    h.plait(|t| { let a = lerp(0.95, 2.75, t) * s; (a, lerp(0.42, 0.18, t)) }, 11, 0.0125);
                }
            } else {
                // a braid that goes all the way round like a crown
                h.plait(|t| (lerp(-PI, PI, t), 0.62 + 0.10 * (lerp(-PI, PI, t)).cos()), 26, 0.0145);
            }
            h.fringe(9, 0.106, 0.45, 0.0170);
            h.skirt(1, 1.12, 1.22, 0.78, 0.22, 0.0125, [0.014, 0.020], 0.0, false);
        }
        Style::Side | Style::Twin => {
            h.cap(0.0110, soft);
            let sides: &[f32] = if style == Style::Side { &[1.0] } else { &[1.0, -1.0] };
            for &q in sides {
                let tie = if style == Style::Side { v3(0.082, 0.020, -0.062) } else { v3(q * 0.090, 0.062, -0.062) };
                for i in 0..if style == Style::Side { 22 } else { 12 } {
                    let n = if style == Style::Side { 22.0 } else { 12.0 };
                    let t = (i as f32 + 0.5) / n;
                    let yaw = if style == Style::Side { lerp(-2.6, 2.6, t) } else { q * lerp(0.30, 2.80, t) };
                    let root = h.on_scalp(yaw, lerp(1.20, -0.30, ease(0.25, 1.0, (yaw.abs() / PI).min(1.0))));
                    h.lock(&Lock { root, dir: tie - root, keep: 9.0, len: (tie - root).len() * 1.14, width: 0.0170, thick: 0.0060, lift: [0.0115, 0.0150], curl: [0.0, 0.0], free: false });
                }
                for i in 0..10 {
                    let (s, c) = (i as f32 / 10.0 * TAU).sin_cos();
                    let k = h.seed.range(0.85, 1.1);
                    h.lock(&Lock { root: tie + v3(q * 0.012, c * 0.010, s * 0.010), dir: v3(q * 1.0, 0.30 + c * 0.3, s * 0.4 - 0.2), keep: 0.070, len: if style == Style::Side { 0.40 } else { 0.50 } * k, width: 0.021, thick: 0.012, lift: [0.0, 0.03], curl: [0.05, 0.1 * s], free: true });
                }
                h.band(tie + v3(q * 0.010, 0., 0.), 0.0155);
            }
            h.skirt(1, 1.14, 1.20, 0.75, 0.21, 0.0115, [0.014, 0.018], 0.0, false);
            h.fringe(9, 0.108, 0.3, 0.0170);
        }
        Style::LowTwin => {
            h.cap(0.0115, soft);
            h.skirt(7, 1.25, 3.05, 1.36, 0.215, 0.028, [0.014, 0.016], -0.5, false);
            h.braid(0, 17, 1.05);
            h.braid(1, 17, 1.05);
            h.skirt(1, 1.14, 1.20, 0.78, 0.17, 0.0120, [0.014, 0.018], 0.0, false);
            h.fringe(9, 0.108, 0.0, 0.0170);
        }
        Style::Drill => {
            h.cap(0.0110, soft);
            h.skirt(6, 1.30, 3.05, 1.36, 0.205, 0.028, [0.015, 0.018], -0.25, false);
            for k in 0..h.chains.points.len() {
                h.ringlet(k);
            }
            h.fringe(9, 0.106, 0.25, 0.0175);
        }
        Style::Chignon => {
            h.cap(0.0110, soft);
            let tie = v3(0., -0.055, -0.105);
            for i in 0..13 {
                for s in [-1.0, 1.0] {
                    let t = i as f32 / 12.0;
                    let root = h.on_scalp(s * lerp(0.35, 2.85, t), lerp(1.18, -0.10, ease(0.0, 0.8, t)));
                    h.lock(&Lock { root, dir: tie - root, keep: 9.0, len: (tie - root).len() * 1.16, width: 0.0175, thick: 0.0060, lift: [0.0115, 0.0150], curl: [0.0, 0.0], free: false });
                }
            }
            for i in 0..9 {
                let a = i as f32 / 9.0 * TAU;
                let (s, c) = a.sin_cos();
                h.ring(tie + v3(s * 0.027, c * 0.022, -0.018), tie + v3(0., 0.0, -0.028), a);
            }
            h.skirt(1, 1.10, 1.24, 0.78, 0.24, 0.0120, [0.014, 0.022], 0.15, false);
            h.fringe(8, 0.110, 0.8, 0.0170);
        }
        Style::Wolf => {
            h.cap(0.0115, soft);
            h.skirt(5, 2.00, 3.05, 0.25, 0.27, 0.024, [0.012, 0.024], 0.30, true);
            h.tufts(6, 0.45, 0.165, 0.0240, 0.55, 0.030);
            h.tufts(6, 0.88, 0.150, 0.0250, 0.70, 0.038);
            h.tufts(4, 1.24, 0.120, 0.0240, 0.80, 0.040);
            h.skirt(2, 1.02, 1.40, 0.70, 0.165, 0.0175, [0.013, 0.026], 0.20, false);
            h.fringe(8, 0.112, 0.6, 0.0190);
        }
        Style::Bald => {}
    }
    h.chains
}
impl Hair<'_> {
    /// Untidy locks in a ring around the head, each with a will of its own.
    fn tufts(&mut self, n: usize, up: f32, len: f32, width: f32, wild: f32, off: f32) {
        for i in 0..n * 2 {
            let j = [self.seed.range(-1.0, 1.0), self.seed.range(-1.0, 1.0), self.seed.range(-1.0, 1.0)];
            let yaw = lerp(1.05, TAU - 1.05, (i as f32 + 0.5 + j[0] * 0.25) / (n * 2) as f32);
            let root = self.on_scalp(yaw, up + j[1] * 0.10);
            let d = ray(yaw + j[2] * 0.7, up - 0.75);
            self.lock(&Lock { root, dir: d + v3(0., -0.35, 0.), keep: len * 0.55, len: len * (1.0 + 0.18 * j[1]), width: width * (1.0 + 0.15 * j[0]), thick: 0.0125, lift: [0.014, off * (1.0 + 0.35 * j[2])], curl: [wild, 0.55 * j[2]], free: false });
        }
    }
    /// Locks that stand straight out.
    fn spikes(&mut self, n: usize, up: f32, len: f32) {
        for i in 0..n * 2 {
            let j = [self.seed.range(-1.0, 1.0), self.seed.range(-1.0, 1.0)];
            let yaw = lerp(0.85, TAU - 0.85, (i as f32 + 0.5 + j[0] * 0.2) / (n * 2) as f32);
            let root = self.on_scalp(yaw, up);
            let d = ray(yaw + j[1] * 0.35, up - 0.35 + 0.3 * j[0]);
            self.lock(&Lock { root, dir: d + v3(0., 0.05, -0.45), keep: 9.0, len: len * (1.0 + 0.25 * j[1]), width: 0.0270, thick: 0.0150, lift: [0.010, 0.060], curl: [0.02, 0.0], free: false });
        }
    }
    /// Long locks that swing from side to side on their way down.
    fn waves(&mut self, n: usize, up: f32, len: f32, lift: f32) {
        for i in 0..n * 2 {
            let j = self.seed.range(-1.0, 1.0);
            let yaw = lerp(1.22, TAU - 1.22, (i as f32 + 0.5) / (n * 2) as f32);
            let root = self.on_scalp(yaw, up + 0.05 * j);
            let d = ray(yaw, 0.0);
            let from = self.m.verts.len();
            self.lock(&Lock { root, dir: v3(d.x, -0.9, d.z), keep: 0.05, len: len * (1.0 + 0.10 * j), width: 0.0270, thick: 0.0115, lift: [0.014, lift], curl: [0.10, 0.12 * j], free: true });
            let big = self.b.big;
            let side = v3(d.z, 0., -d.x);
            for v in &mut self.m.verts[from..] {
                let y = (self.b.skull.y - v.v.pos.y) / big;
                v.v.pos += side * ((y * 34.0 + i as f32 * 1.3).sin() * 0.0095 * ease(0.0, 0.14, y) * big);
            }
        }
    }
    /// A braid that hangs from one of the strings.
    fn braid(&mut self, k: usize, n: usize, fat: f32) {
        let b = self.b;
        let pts = self.chains.points[k].clone();
        let (a, z) = ((pts[0] - b.skull) * (1.0 / b.big), (pts[LINKS] - b.skull) * (1.0 / b.big));
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            self.bead(a.lerp(z, t) + v3(s * 0.0075 * fat, 0., 0.), v3(0.0155, 0.0185, 0.0135) * (fat * (1.0 - 0.35 * t)), s * 0.55);
        }
        self.band(z + v3(0., -0.010, 0.), 0.0110);
        for i in 0..5 {
            let g = i as f32 / 5.0 * TAU;
            self.lock(&Lock { root: z + v3(g.sin() * 0.004, -0.012, g.cos() * 0.004), dir: v3(g.sin() * 0.3, -1.0, g.cos() * 0.3), keep: 0.02, len: 0.06, width: 0.008, thick: 0.006, lift: [0.0, 0.0], curl: [0.0, 0.0], free: true });
        }
    }
    /// A braid laid around the head. `at` gives the direction for each part of it.
    fn plait(&mut self, at: impl Fn(f32) -> (f32, f32), n: usize, r: f32) {
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let (yaw, up) = at(t);
            let (p, d) = (self.on_scalp(yaw, up), ray(yaw, up));
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let c = p + d * (0.012 + r * 0.5) + v3(0., s * r * 0.42, 0.);
            // the beads lie along the head
            let q = Quat::axis(Vec3::Y, yaw) * Quat::axis(v3(0., 0., 1.), s * 0.5);
            let inv = q.inv();
            let big = r * 1.7;
            let sh = carve(|p| egg(inv.rot(p - c), Vec3::ZERO, v3(r * 1.35, r * 0.92, r)), c - Vec3::ONE * big, c + Vec3::ONE * big, 0.0036 * self.fine);
            self.blob(&sh, self.colour, mat::HAIR);
        }
    }
    /// A corkscrew around one of the strings.
    fn ringlet(&mut self, k: usize) {
        let b = self.b;
        let pts = self.chains.points[k].clone();
        let (a, z) = ((pts[0] - b.skull) * (1.0 / b.big), (pts[LINKS] - b.skull) * (1.0 / b.big));
        let n = 46;
        self.part = (self.part + 29) & 127;
        let first = self.m.verts.len() as u32;
        const K: usize = 6;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let w = t * TAU * 5.0 + k as f32;
            let r = 0.026 * (1.0 - 0.62 * t) * ease(-0.05, 0.10, t);
            let fat = 0.0175 * (1.0 - 0.55 * t) * ease(1.02, 0.92, t).max(0.05);
            let c = a.lerp(z, t) + v3(w.sin() * r, 0., w.cos() * r);
            let out = v3(w.sin(), 0.25, w.cos()).norm();
            let up = v3(0., 1., 0.);
            for q in 0..K {
                let g = q as f32 / K as f32 * TAU;
                let d = out * (g.cos() * fat * 0.62) + up * (g.sin() * fat);
                self.vertex(c + d, d.norm(), self.colour.lit(0.94 + 0.10 * g.sin()));
            }
        }
        for i in 0..n as u32 {
            for j in 0..K as u32 {
                let (a, b) = (first + i * K as u32 + j, first + i * K as u32 + (j + 1) % K as u32);
                self.m.idx.extend([a, b, a + K as u32, b, b + K as u32, a + K as u32]);
            }
        }
    }
    fn blob(&mut self, s: &Shape, c: Rgb, m: u8) {
        self.part = (self.part + 29) & 127;
        let base = self.m.verts.len() as u32;
        for (p, n) in s.pos.iter().zip(&s.normal) {
            let i = self.vertex(*p, *n, c);
            self.m.verts[i as usize].v.colour[3] = m;
        }
        self.m.idx.extend(s.idx.iter().map(|i| i + base));
    }
    fn bead(&mut self, c: Vec3, r: Vec3, lean: f32) {
        let q = Quat::axis(v3(0., 0., 1.), lean);
        let i = q.inv();
        let m = r.x.max(r.y) * 1.3;
        let s = carve(|p| egg(i.rot(p - c), Vec3::ZERO, r) + 0.0006 * ((i.rot(p - c).x * 900.0).sin()), c - Vec3::ONE * m, c + Vec3::ONE * m, 0.0035 * self.fine);
        self.blob(&s, self.colour, mat::HAIR);
    }
    fn band(&mut self, c: Vec3, r: f32) {
        let s = carve(|p| slab(p, c, v3(r, 0.006, r), 0.005), c - Vec3::ONE * 0.03, c + Vec3::ONE * 0.03, 0.0035 * self.fine);
        self.blob(&s, hex(0xb8343f), mat::CLOTH);
    }
    /// One turn of a bun.
    fn ring(&mut self, a: Vec3, mid: Vec3, turn: f32) {
        let q = Quat::axis(v3(0., 0., 1.), -turn);
        let i = q.inv();
        let s = carve(|p| egg(i.rot(p - a.lerp(mid, 0.35)), Vec3::ZERO, v3(0.013, 0.031, 0.024)), a - Vec3::ONE * 0.05, a + Vec3::ONE * 0.05, 0.0042 * self.fine);
        self.blob(&s, self.colour, mat::HAIR);
    }
}
