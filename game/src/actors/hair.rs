//! Hair as thick, pointed locks, the way it is drawn. Every lock starts on the scalp, follows
//! the head down, and falls freely where there is nothing left to lie on.

use super::body::*;
use super::figure::*;
use super::rig::*;
use ink::mesh::*;
use ink::sculpt::*;
use ink::*;

mod beard;
pub use beard::{beard, shadow, BEARDS};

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
    Taper,
    Cascade,
    Shag,
    Lob,
    Quiff,
    Tousled,
}
/// Every style there is. New ones go last, because a saved hero remembers the number.
pub const STYLES: [Style; 28] = [Style::Long, Style::Bob, Style::Ponytail, Style::Bun, Style::Braid, Style::Short, Style::Swept, Style::Wild, Style::Bald, Style::HalfUp, Style::Crown, Style::Layers, Style::Flow, Style::Hime, Style::Wavy, Style::Side, Style::Twin, Style::LowTwin, Style::Drill, Style::Chignon, Style::Wolf, Style::Spiky, Style::Taper, Style::Cascade, Style::Shag, Style::Lob, Style::Quiff, Style::Tousled];
type Named = &'static [(Style, &'static str)];
/// Whether there is hair over the forehead, which can be longer or shorter.
pub fn has_fringe(s: Style) -> bool {
    !matches!(s, Style::Bald | Style::Swept | Style::Quiff)
}
/// What women and men can choose between.
pub const WOMEN: Named = &[
    (Style::Long, "Long"), (Style::HalfUp, "Half-up with side braids"), (Style::Crown, "Crown braid"), (Style::Layers, "Long layers"), (Style::Flow, "Flowing, very long"), (Style::Hime, "Princess cut"), (Style::Wavy, "Wavy"),
    (Style::Ponytail, "Ponytail"), (Style::Side, "Side tail"), (Style::Twin, "Twin tails"), (Style::Braid, "Braid"), (Style::LowTwin, "Two low braids"), (Style::Drill, "Ringlets"), (Style::Bob, "Bob"), (Style::Lob, "Long bob"), (Style::Bun, "Bun"),
    (Style::Chignon, "Low chignon"), (Style::Wolf, "Wolf cut"), (Style::Short, "Short"), (Style::Taper, "Tapered crop"), (Style::Wild, "Messy"), (Style::Spiky, "Spiky"), (Style::Cascade, "Soft cascade"), (Style::Shag, "Feathered shag"), (Style::Tousled, "Windswept crop"), (Style::Bald, "None"),
];
pub const MEN: Named = &[
    (Style::Wild, "Messy"), (Style::Short, "Short"), (Style::Taper, "Tapered crop"), (Style::Spiky, "Spiky"), (Style::Wolf, "Wolf cut"), (Style::Swept, "Swept back"), (Style::Quiff, "Side quiff"), (Style::HalfUp, "Half-up"), (Style::Layers, "Layered"), (Style::Long, "Long"),
    (Style::Flow, "Very long"), (Style::Ponytail, "Ponytail"), (Style::Wavy, "Wavy"), (Style::Braid, "Braid"), (Style::Bun, "Topknot"), (Style::Cascade, "Soft cascade"), (Style::Shag, "Feathered shag"), (Style::Tousled, "Windswept crop"), (Style::Bald, "None"),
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

// Coordinates in the scalp frame, shared with the horn roots.
fn horn_root(b: &Body, sign: f32) -> Vec3 {
    let a = sign * 0.62;
    let d = v3(a.sin() * 0.95f32.cos(), 0.95f32.sin(), a.cos() * 0.95f32.cos());
    let mut r = 0.22 * b.big;
    for _ in 0..18 {
        r -= (b.skin(b.skull + d * r, 0.04) + 0.006) * 0.7;
    }
    d * (r / b.big)
}
pub struct Hair<'a> {
    horn: f32,
    kin: u8,
    roots: [Vec3; 2],
    socket: Vec3,
    ear_up: Vec3,
    ear_width: f32,
    ear_height: f32,
    curve: Vec<(Vec3, f32)>,
    b: &'a Body,
    m: &'a mut Model,
    colour: Rgb,
    part: u8,
    chains: Chains,
    // Front and rear guides must never share the same lock.
    front: Option<bool>,
    /// It grows on the chin and not on the scalp.
    beard: bool,
    /// See `Look::fringe`.
    low: f32,
    seed: Rng,
    fine: f32,
}
/// A soft curve through the links of a string.
fn bend(p: Vec<Vec3>) -> impl Fn(f32) -> Vec3 {
    move |t| {
        let n = p.len() - 1;
        let u = t.clamp(0.0, 1.0) * n as f32;
        let i = (u as usize).min(n - 1);
        let f = u - i as f32;
        let (a, b, c, d) = (p[i.saturating_sub(1)], p[i], p[i + 1], p[(i + 2).min(n)]);
        let (m0, m1) = ((c - a) * 0.5, (d - b) * 0.5);
        let (f2, f3) = (f * f, f * f * f);
        b * (2.0 * f3 - 3.0 * f2 + 1.0) + m0 * (f3 - 2.0 * f2 + f) + c * (3.0 * f2 - 2.0 * f3) + m1 * (f3 - f2)
    }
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
        let depth = (self.b.skull.y - w.y) / self.b.big;
        if self.beard {
            // what hangs down over the chest lags behind when the head turns
            let g = ease(0.115, 0.27, depth) * 0.55;
            (v[HEAD], v[CHEST]) = (1.0 - g, g);
            return pack_weights(&v);
        }
        // The entire scalp and both temples rotate rigidly with the skull.
        if n == 0 || depth <= 0.065 { return ([HEAD as u8,0,0,0],[255,0,0,0]); }
        {
            // the two nearest strings share the hair between them
            let c = |k: usize| {
                let p = &self.chains.points[k];
                let q = p.iter().map(|q| (*q - w).len()).fold(f32::MAX, f32::min);
                1.0 / (0.02 + v3(p[1].x - w.x, 0., p[1].z - w.z).len().min(q)).powi(3)
            };
            let mut near: Vec<(f32, usize)> = (0..n)
                .filter(|&k| self.front.is_none_or(|front| if front { k == (w.x > 0.) as usize } else { k >= 2 }))
                .map(|k| (c(k), k)).collect();
            near.sort_by(|a, b| b.0.total_cmp(&a.0));
            near.truncate(2);
            let sum: f32 = near.iter().map(|k| k.0).sum();
            for (g, k) in near {
                let p = &self.chains.points[k];
                let (dir, len) = ((p[LINKS] - p[0]).norm(), (p[LINKS] - p[0]).len());
                let t = ((w - p[0]).dot(dir) / len * LINKS as f32).clamp(-1.0, LINKS as f32 - 0.51);
                let g = g / sum;
                let hang = ease(0.065, 0.155, depth) * ease(-0.1, 0.75, t);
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
        // hair that is carved in one piece gets its strands from the way it lies around the head
        let a = q.x.atan2(q.z + 0.014);
        self.strand(q, n, c, [40.0 + a * 24.0, q.y * 6.0])
    }
    /// The last two are where on the hair a point lies: across it, counted in strands, and along it.
    fn strand(&mut self, q: Vec3, n: Vec3, c: Rgb, uv: [f32; 2]) -> u32 {
        // Apply clearance to ribbon edges and braid strands as well as guides.
        let mut p = v3(q.x.abs(), q.y, q.z);
        if self.kin == 0 && p.x > 0.045 && p.y.abs() < 0.09 {
            let ear = |v: Vec3| self.b.ear(self.b.skull + v*self.b.big)/self.b.big;
            let gap = if self.b.b.race==Race::Human {0.0032} else {0.0012} - ear(p);
            if gap > 0. { p += gradient(&ear, p, 0.0015)*gap.min(0.009); }
        } else if self.kin > 0 {
            let d = p-self.socket;
            let t = d.dot(self.ear_up).clamp(0.,self.ear_height);
            let away = d-self.ear_up*t;
            // The fold is wider across the crown than front-to-back.
            let across = v3(self.ear_up.y, -self.ear_up.x, 0.).norm();
            let axis = away.dot(across);
            let depth = away - across * axis;
            let radius = self.ear_width * (0.91 - 0.58 * ease(0.24,1.,t/self.ear_height));
            let dist = axis.hypot(depth.len() * 1.75);
            if dist < radius {
                let fade = ease(-0.027,0.,d.dot(self.ear_up));
                p += (across * axis + depth * 2.5).norm() * ((radius-dist)*fade).min(0.014);
            }
        }
        if self.horn > 0. && p.y > 0.035 {
            for &(centre,r) in &self.curve {
                let d = p-centre;
                // Do not pull strand edges into spikes along the horn.
                let distance = d.len();
                if distance < r { p += d.norm()*((r-distance)*0.45).min(0.003); }
            }
        }
        let q = v3(p.x*q.x.signum(), p.y, p.z);
        let w = self.b.skull + q * self.b.big;
        let (bones, weights) = self.weights(w);
        self.m.verts.push(SkinVert { v: vert(w, n, c, mat::HAIR, self.part), bones, weights, uv });
        self.m.verts.len() as u32 - 1
    }
    fn lock(&mut self, l: &Lock) {
        let n = ((l.len / 0.013 / self.fine) as usize).clamp(5, 34);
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
            let fall = if l.free { ease(0., l.keep * 1.65, far) } else { ease(l.keep * 0.4, l.keep, far) };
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
            // Sweep whole locks to either side before their edges meet the helix.
            if self.b.b.race==Race::Human && p.x.abs()>0.042 && p.y.abs()<0.11 {
                let root=(self.b.ear_root-self.b.skull)/self.b.big;
                let side=if l.root.z>root.z+0.006 {1.}else{-1.};
                let near=ease(0.055,0.012,(p.z-root.z).abs())*ease(0.094,0.030,(p.y-root.y).abs());
                want.z+=side*near*0.88;
            }
            // hair does not pile up on the shoulders: it slides down in front of them or behind them
            if l.free && p.y < -0.055 {
                let k = ease(0.075, 0.015, body(p));
                want.z += if l.root.z > 0.004 { 0.54 } else { -0.48 } * k;
                want.x -= p.x.signum() * 0.12 * k;
            }
            d = d.lerp(want.norm(), if l.free { 1. - (-ds * 58.).exp() } else { 0.55 }).norm();
            p += d * ds;
            if self.horn > 0.0 {
                for (idx, sign) in [-1.0, 1.0].into_iter().enumerate() {
                    let root = self.roots[idx];
                    let axis = v3(sign * 0.7, 0.9, -0.3).norm();
                    let t = (p - root).dot(axis).clamp(-0.008, 0.07 * self.horn);
                    let c = root + axis * t;
                    let delta = p - c;
                    let radius = 0.023 * (0.7 + 0.3 * self.horn) + 0.008;
                    if delta.len() < radius {
                        let side = if delta.len() > 0.0001 { delta.norm() } else { v3(0., 0., -1.) };
                        p += side * (radius - delta.len()).min(0.003);
                    }
                }
            }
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
                    let e = 0.005 + l.thick * 0.5 - body(p);
                    if e > 0.0 {
                        p += gradient(&body, p, 0.003) * e.min(0.02);
                    }
                }
            }
        }
        self.dress(&path, l.width, l.thick);
    }
    /// Turns a path into a lock with narrower ones on top of it.
    fn dress(&mut self, path: &[Vec3], width: f32, thick: f32) {
        let mut routed = path.to_vec();
        let temple = path.iter().min_by(|a,b| (a.y+0.02).abs().total_cmp(&(b.y+0.02).abs())).unwrap();
        let front = temple.z > -0.012;
        if self.chains.points.len() == 5 { self.front = Some(front); }
        // Comb around the ear along the skull's arc. A linear displacement in
        // depth leaves a ledge projecting away from the temple.
        if self.kin == 0 && !self.b.b.muzzle {
            for p in &mut routed {
                let x = p.x.abs() / self.b.girth();
                let z = p.z + 0.014;
                let yaw = x.atan2(z);
                let size = self.b.ear_scale(false).x/self.b.big;
                let long = !self.b.b.race.round_eared();
                let centre = if long { 1.67 } else { 1.61 };
                let dy = (p.y + 0.019) / (0.036 * size);
                let da = (yaw - centre) / (0.37 * size);
                let t = 1. - ease(0.38, 1.85, dy.hypot(da));
                if t <= 0. { continue; }
                let spread = (0.21 + 4.0 * width) * size;
                let target = if front { yaw.min(centre - spread) }
                    else { yaw.max(centre + spread + if long { 0.09 } else { 0. }) };
                let angle = lerp(yaw, target, t);
                let r = x.hypot(z);
                let close = 0.082 + (0.008 - 0.004 * dy.abs()).max(0.);
                let r = lerp(r, r.min(close), t);
                p.x = p.x.signum() * self.b.girth() * angle.sin() * r;
                p.z = angle.cos() * r - 0.014;
            }
        }
        // Ease the change of direction around the ear without moving
        // roots, ends or the points that were pushed clear of a shoulder.
        for i in 1..routed.len() - 1 {
            let p = routed[i];
            if p.y < -0.08 || p.y > 0.04 || p.x.abs() < 0.055 { continue; }
            let a = routed[i - 1];
            let b = routed[i + 1];
            let t = (p - a).len() / ((p - a).len() + (b - p).len()).max(1e-6);
            let d = a.lerp(b, t) - p;
            routed[i] += d * (0.002 / d.len().max(0.004));
        }
        let path = routed.as_slice();
        let n = path.len() - 1;
        let out = |q: Vec3| gradient(&|p| scalp(p), q, 0.002);
        // directions across the lock and out from the head, for every step along it
        let mut frame = Vec::with_capacity(n + 1);
        let mut side = Vec3::ZERO;
        for i in 0..=n {
            let tan = (path[(i + 1).min(n)] - path[i.saturating_sub(1)]).norm();
            let nrm = out(path[i]);
            let s = tan.cross(nrm).norm();
            side = if i == 0 { s } else { side.lerp(s, 0.5).norm() };
            let side = (side - tan * side.dot(tan)).norm();
            frame.push((side, side.cross(tan), nrm));
        }
        let tone = self.colour.lit(1.0 + (self.seed.f() - 0.5) * 0.10);
        let near = self.fine < 2.0;
        // Fine, individually rooted flyaways share the comb direction.
        // Leave the main generator in the same state at every detail level.
        if self.fine <= 1.4 && path[0].y - path[n].y > 0.18 {
            let seed = self.seed.clone();
            for side in [-1., 1.] {
                self.ribbon(path, &frame, tone.lit(1.16), side * width, 0.00055,
                    0.00038, 0.95 + side * 0.045, thick * 0.66, 3);
            }
            self.seed = seed;
        }
        // the lock itself, and on top of it narrower ones that part from it towards the tip
        self.ribbon(path, &frame, tone, 0.0, width, thick, 1.0, 0.0, if near { 8 } else { 4 });
        if near {
            let k = if self.fine < 1.4 { 3 } else { 2 };
            for i in 0..k {
                let r = [self.seed.range(-1.0, 1.0), self.seed.range(-1.0, 1.0), self.seed.f()];
                let at = ((i as f32 + 0.5) / k as f32 * 2.0 - 1.0) * 0.78 + r[0] * 0.16;
                let c = tone.lit(1.0 + r[1] * 0.08);
                self.ribbon(path, &frame, c, at * width, width * (0.34 + 0.12 * r[2]), thick * 0.70, 0.82 + 0.22 * r[2], thick * (0.36 + 0.20 * r[2]), 6);
            }
        }
    }
    /// A place on the hair by direction and height: on the dome above, straight down from its widest part below.
    fn shell(yaw: f32, a: f32, lift: f32) -> Vec3 {
        let d = ray(yaw, a.max(0.0));
        let o = v3(0., 0.030, -0.014);
        let p = o + d * (1.0 / v3(d.x / 0.0800, d.y / 0.0935, d.z / 0.0985).len() + lift);
        v3(p.x, p.y + a.min(0.0) * 0.0935, p.z)
    }
    /// A lock drawn from one place to another in one sweep: from (direction, angle up) to (direction, height).
    /// `lift` is how far out it lies at the root, midway and at the tip; `bow` bends the middle of it sideways and `hook` its tip.
    #[allow(clippy::too_many_arguments)]
    fn drape(&mut self, from: [f32; 2], to: [f32; 2], width: f32, thick: f32, lift: [f32; 3], bow: f32, hook: f32) {
        let end = if to[1] < 0.030 { (to[1] - 0.030) / 0.0935 } else { ((to[1] - 0.030) / (0.0935 + lift[2])).min(0.98).asin() };
        let n = (((from[1] - end) * 16.0 / self.fine) as usize).clamp(12, 42);
        let path: Vec<Vec3> = (0..=n).map(|i| {
            let t = i as f32 / n as f32;
            let yaw = lerp(from[0], to[0], ease(-0.35, 1.0, t) * 1.0) + bow * (t * PI).sin() + hook * t.powi(4);
            let up = if t < 0.5 { lerp(lift[0], lift[1], (t * PI).sin()) } else { lerp(lift[2], lift[1], (t * PI).sin()) };
            let mut q = Self::shell(yaw, lerp(from[1], end, t), lerp(0.002, up, ease(0., 0.32, t)));
            q.x *= self.b.girth();
            q
        }).collect();
        self.dress(&path, width, thick);
    }
    /// One strip of hair along a path: `at` metres to the side of it, `up` metres above it, `long` as a part of its length.
    #[allow(clippy::too_many_arguments)]
    fn ribbon(&mut self, path: &[Vec3], frame: &[(Vec3, Vec3, Vec3)], tone: Rgb, at: f32, width: f32, thick: f32, long: f32, up: f32, sides: usize) {
        let n = path.len() - 1;
        let first = self.m.verts.len() as u32;
        let shift = self.seed.range(0.0, 60.0);
        let bend = self.seed.range(-1.0, 1.0);
        let whole = path.windows(2).map(|w| (w[1] - w[0]).len()).sum::<f32>();
        for i in 0..=n {
            let t = i as f32 / n as f32;
            // a longer strip goes on past the end of the path
            let u = t * long * n as f32;
            let (a, f) = ((u as usize).min(n - 1), u - (u as usize).min(n - 1) as f32);
            let mid = path[a] + (path[a + 1] - path[a]) * f;
            let g = |k: fn(&(Vec3, Vec3, Vec3)) -> Vec3| k(&frame[a]).lerp(k(&frame[a + 1]), f.min(1.0)).norm();
            let (side, top, out) = (g(|k| k.0), g(|k| k.1), g(|k| k.2));
            // it follows the lock at first, then finds its own way
            let gone = ease(0.45, 1.0, t);
            let mid = mid + side * (at * ease(0., 0.18, t) * (0.80 + 0.35 * gone) + bend * 0.0050 * gone * (whole * 6.0).min(1.6)) + top * (up * ease(0.0, 0.12, t) * (1.0 - 0.3 * gone));
            // swells quickly from the root, then tapers to a point
            let w = width * (0.45 + 0.55 * ease(0.0, 0.35, t)) * (1.0 - t.powf(2.6)).max(0.0).powf(0.90) + 0.0002;
            let h = thick * (0.7 + 0.3 * ease(0.0, 0.3, t)) * (1.0 - t.powi(3)).max(0.0).sqrt() + 0.0001;
            for k in 0..sides {
                let (sa, ca) = (k as f32 / sides as f32 * TAU).sin_cos();
                // a lens with a ridge along its back
                let q = mid + side * (ca * w) + top * (sa * h * if sa > 0.0 { 1.15 } else { 0.6 });
                let nn = (side * (ca * h.max(1e-4)) + top * (sa * w.max(1e-4))).norm();
                // light falls over the hair as one mass, with only a little of each lock in it
                let nn = nn.lerp(out, 0.62).norm();
                // darker at the root and along the edges, paler at the tip
                let edge = 1.0 - 0.16 * ca.abs().powi(3) - if sa < -0.2 { 0.14 } else { 0.0 };
                let c = tone.mix(tone.lit(0.70), ease(0.30, 0.0, t) * 0.45).mix(tone.lit(1.22), ease(0.55, 1.0, t) * 0.30).lit(edge);
                self.strand(q, nn, c, [shift + ca * w / 0.0019, 1024.0 + shift.floor() * 16.0 + (t * whole * long * 9.0).min(15.9)]);
            }
        }
        let (n, k) = (n as u32, sides as u32);
        for i in 0..n {
            for j in 0..k {
                let (a, b) = (first + i * k + j, first + i * k + (j + 1) % k);
                self.m.idx.extend([a, a + k, b, b, a + k, b + k]);
            }
        }
    }
    /// A layer close to the scalp, so that skin never shows between the locks.
    fn cap(&mut self, thick: f32, line: impl Fn(f32) -> f32 + Sync) {
        self.part = (self.part + 29) & 127;
        let f = |q: Vec3| {
            let a = q.x.abs().atan2(q.z + 0.014);
            let ear = if q.x.abs() > 0.048 && q.y.abs() < 0.085 {
                self.b.ear(self.b.skull + v3(q.x.abs(), q.y, q.z) * self.b.big) / self.b.big - 0.0015
            } else { 1.0 };
            let strands = 0.0007 * (a * 34.0 + (q.y * 60.0).sin() * 0.4).sin() * ease(0.10, 0.04, q.y);
            let scalp_point = v3(q.x / self.b.girth(), q.y, q.z);
            let cap = cut(scalp(scalp_point) - thick.min(0.006) - strands, line(a) - q.y, 0.004);
            // The roots pass through the undercoat. Only the outer locks
            // part around them, so the scalp never shows through the gap.
            if self.kin > 0 { cap } else { cut(cap, -ear, 0.004) }
        };
        let s = carve(f, v3(-0.11, -0.10, -0.13), v3(0.11, 0.145, 0.105), 0.0050 * self.fine);
        let base = self.m.verts.len() as u32;
        for (p, n) in s.pos.iter().zip(&s.normal) {
            self.vertex(*p, *n, self.colour.lit(0.99));
        }
        self.m.idx.extend(s.idx.iter().map(|i| i + base));
    }
    /// How many times more locks someone gets who is seen up close, each narrower.
    fn many(&self, n: usize, width: f32) -> (usize, f32) {
        if self.fine < 2.0 { ((n as f32 * 1.6).round() as usize, width * 0.72) } else { (n, width) }
    }
    /// Hair over the forehead. `len` 0.10 ends at the brows and 0.12 over the eyelids; `sweep` combs it to one side.
    fn fringe(&mut self, n: usize, len: f32, sweep: f32, width: f32) {
        // cut shorter or longer than that, to where whoever wears it wants it
        let hem = 0.004 - (len - 0.104) * 1.1 + if self.low < 0.5 { (0.5 - self.low) * 0.080 } else { (0.5 - self.low) * 0.024 };
        // two layers: a dense one underneath, and larger pointed locks on top
        for layer in 0..if self.fine < 2.0 { 2 } else { 1 } {
            let n = if layer == 0 { n + 3 } else { n - 3 };
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
                let j = [self.seed.range(-1.0, 1.0), self.seed.range(-1.0, 1.0)];
                let yaw = t * 0.86;
                // longest at the temples, with one lock that reaches down between the eyes
                let mid = bump(t, sweep * 0.18, 0.20) * if sweep.abs() < 0.05 { 0.0 } else { 0.012 };
                let y = hem - 0.026 * t.abs().powf(2.4) - mid + 0.008 * j[0] * if sweep.abs() < 0.05 { 0.30 } else { 1.0 } + if layer == 0 { 0.004 } else { 0.0 };
                // Break the outline above each brow. Leave the straight cut on blunt bangs.
                let split = (sweep.abs() * 8.).min(1.0);
                let part = t - sweep * 0.18;
                let arch = bump(part.abs(), 0.42, 0.33);
                let y = y + split * (0.019 * arch - 0.009 * part.abs().powi(4));
                let bend = split * part.signum() * (0.09 + 0.14 * arch);
                let k = 0.0040 * layer as f32;
                let from = [yaw * 1.16 - sweep * 0.61 - bend, 1.40 - 0.16 * t.abs()];
                self.drape(from, [yaw + 0.10 * sweep + 0.03 * j[1], y], width * if layer == 0 { 0.66 } else { 0.84 } * (1.0 + 0.12 * j[1]), 0.0060, [0.003, 0.018 + k, 0.011 + k + 0.002 * j[0]], -sweep * 0.16 - bend * 0.36, sweep * 0.10 + 0.05 * j[1] - 0.05 * t);
            }
        }
    }
    /// The locks that frame a face: from the parting down before the ears, in over the cheeks at the tips.
    fn frame(&mut self, hem: f32, width: f32) {
        for s in [-1.0, 1.0] {
            if self.fine < 1.8 {
                self.drape([s * 0.66, 1.28], [s * 0.79, hem + 0.013], width * 0.27, 0.003, [0.004, 0.021, 0.015], s * 0.16, -s * 0.32);
            }
            for (a, y, w, k) in [(1.16, 0.010, 1.0, 0.0), (1.02, 0.0, 1.0, 0.0018), (0.90, 0.030, 0.72, 0.0030)] {
                let j = [self.seed.range(-1.0, 1.0), self.seed.range(-1.0, 1.0)];
                self.drape([s * (a + 0.10), 1.26], [s * (a - 0.02 + 0.03 * j[0]), hem + y + 0.008 * j[1]], width * w, 0.0072, [0.003, 0.011 + k, 0.009 + k], s * 0.05, -s * 0.13);
            }
        }
    }
    /// Locks around the sides and back. `from` and `to` are directions in radians, 0 straight ahead.
    #[allow(clippy::too_many_arguments)]
    fn skirt(&mut self, n: usize, from: f32, to: f32, up: f32, len: f32, width: f32, lift: [f32; 2], curl: f32, free: bool) {
        let (n, width) = self.many(n, width);
        for i in 0..n {
            for s in [-1.0, 1.0] {
                let t = (i as f32 + 0.5) / n as f32;
                let yaw = lerp(from, to, t) * s;
                let j = self.seed.range(-1.0, 1.0);
                let root = self.on_scalp(yaw, up + j * 0.05);
                let d = ray(yaw, 0.0);
                let l = len * (1.0 + 0.09 * j);
                self.lock(&Lock { root, dir: v3(d.x, -0.9, d.z), keep: 0.05, len: l, width: width * (1.0 + 0.12 * j), thick: 0.0095, lift: [lift[0], lift[1] + 0.003], curl: [curl, 0.10 * j], free });
            }
        }
    }
}

pub fn grow(m: &mut Model, b: &Body, style: Style, colour: Rgb, seed: u32, fine: f32, horn: f32, kin: u8, fringe: f32) -> Chains {
    let mut chains = Chains::default();
    let at = |q: Vec3| b.skull + q * b.big;
    let string = |a: Vec3, z: Vec3| (0..=LINKS).map(|i| at(a.lerp(z, i as f32 / LINKS as f32))).collect::<Vec<_>>();
    match style {
        Style::Lob | Style::Cascade | Style::Shag | Style::Long | Style::Layers | Style::Flow | Style::Hime | Style::Wavy | Style::HalfUp | Style::Crown => {
            let k = match style { Style::Lob => 0.46, Style::Cascade => 1.32, Style::Shag => 0.62, Style::Flow => 1.65, Style::Layers => 1.10, Style::Hime => 1.25, Style::Crown => 0.95, _ => 1.0 };
            for (x, z, x1, z1, l) in [(0.078, 0.036, 0.094, 0.116, 0.245 * k), (0.072, -0.060, 0.090, -0.102, 0.40 * k)] {
                for s in [-1.0, 1.0] {
                    chains.points.push(string(v3(s * x, -0.065, z), v3(s * x1, -0.065 - l, z1)));
                }
            }
            chains.points.push(string(v3(0., -0.065, -0.105), v3(0., -0.065 - 0.41 * k, -0.125)));
        }
        Style::Ponytail => chains.points.push(string(v3(0., 0.055, -0.135), v3(0., -0.33, -0.175))),
        Style::Braid => chains.points.push(string(v3(0.084 * b.girth(), -0.078, 0.025), v3(0.070, -0.34, 0.135))),
        Style::Side => chains.points.push(string(v3(0.088, 0.020, -0.055), v3(0.178, -0.36, -0.132))),
        Style::Twin => for s in [-1.0, 1.0] {
            chains.points.push(string(v3(s * 0.098, 0.060, -0.062), v3(s * 0.185, -0.44, -0.146)));
        },
        Style::LowTwin => for s in [-1.0, 1.0] {
            chains.points.push(string(v3(s * 0.084 * b.girth(), -0.078, 0.025), v3(s * 0.082, -0.35, 0.120)));
        },
        Style::Drill => for s in [-1.0, 1.0] {
            chains.points.push(string(v3(s * 0.088, -0.010, 0.020), v3(s * 0.112, -0.27, 0.095)));
            chains.points.push(string(v3(s * 0.070, -0.030, -0.080), v3(s * 0.095, -0.33, -0.145)));
        },
        Style::Wolf => chains.points.push(string(v3(0., -0.050, -0.105), v3(0., -0.24, -0.125))),
        _ => {}
    }
    // nothing hangs through the chest
    let parted = chains.points.len() == 5;
    for (index, chain) in chains.points.iter_mut().enumerate() {
        for p in chain {
            for _ in 0..8 {
                let e = 0.020 - b.skin(*p, 0.018);
                if e <= 0. || p.y >= b.at.neck + 0.02 { break; }
                if parted {
                    p.z += if index < 2 { e } else { -e };
                } else {
                    let mut g = gradient(&|q| b.skin(q, 0.018), *p, 0.004);
                    g.y *= 0.2;
                    *p += g.norm() * e;
                }
            }
        }
    }
    if style == Style::Bald {
        return chains;
    }
    let roots = if horn > 0.0 { [horn_root(b, -1.0), horn_root(b, 1.0)] } else { [Vec3::ZERO; 2] };
    let (root, ear_up, height, wide, _) = super::extras::ear_base(b, kin, 1.);
    let socket = (root + v3(0., b.at.head, 0.) - b.skull) / b.big;
    let ear_width = wide / b.big;
    let mut curve = Vec::new();
    if horn > 0. {
        let mut p = roots[1];
        let dx = 0.62f32.sin()*0.95f32.cos();
        for j in 0..=18 {
            let t = j as f32/18.;
            curve.push((p, (0.023*(1.-t).powf(0.75)*(0.7+0.3*horn)+0.006)/b.big));
            p += v3(dx*(1.9-t*2.6),0.42+t*0.95,-0.55*(1.-t*1.35)).norm()*(0.0205*horn.powf(0.8)/b.big);
        }
    }
    let mut h = Hair { horn, kin, roots, socket, ear_up, ear_width, ear_height: height/b.big, curve, b, m, colour, part: 60, chains, front: None, beard: false, low: fringe, seed: Rng::new(seed), fine };
    let table = |p: &'static [(f32, f32)]| {
        move |a: f32| {
            let i = p.iter().position(|q| q.0 >= a).unwrap_or(p.len() - 1).max(1);
            lerp(p[i - 1].1, p[i].1, ease(p[i - 1].0, p[i].0, a))
        }
    };
    let soft = table(&[(0., 0.046), (0.7, 0.036), (1.15, 0.006), (1.48, 0.009), (1.78, 0.005), (2.25, -0.022), (PI, -0.052)]);
    match style {
        Style::Cascade | Style::Shag => {
            h.cap(0.011, soft);
            if style == Style::Cascade {
                h.fall(style, 0.525, 0.304);
                h.frame(-0.140, 0.014);
                h.fringe(10, 0.108, 0.72, 0.015);
            } else {
                h.fall(style, 0.237, 0.155);
                h.mop(9, -0.074, 0.95, 0.018, 0.023, 0.55);
                h.frame(-0.086, 0.013);
                h.fringe(11, 0.108, -0.55, 0.014);
            }
        }
        Style::Long => {
            h.cap(0.0105, soft);
            h.fall(style, 0.395, 0.234);
            h.frame(-0.088, 0.0170);
            h.fringe(9, 0.108, 0.35, 0.0175);
        }
        Style::Lob => {
            h.cap(0.010, soft);
            h.fall(style, 0.178, 0.158);
            h.frame(-0.151, 0.016);
            h.fringe(9, 0.105, 0.64, 0.015);
        }
        Style::Bob => {
            h.cap(0.0105, soft);
            h.fall(style, 0.123, 0.11);
            h.frame(-0.100, 0.0200);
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
                h.coil(tie, 1.0);
            } else {
                for i in 0..11 {
                    let a = i as f32 / 11.0 * TAU;
                    let (s, c) = a.sin_cos();
                    let k = h.seed.range(0.85, 1.1);
                    h.lock(&Lock { root: tie + v3(s * 0.010, c * 0.010 - 0.004, -0.012), dir: v3(s * 0.45, 0.25 + c * 0.3, -1.0), keep: 0.075, len: 0.44 * k, width: 0.022, thick: 0.013, lift: [0.0, 0.03], curl: [0.05, 0.1 * s], free: true });
                }
                h.band(tie + v3(0., -0.001, -0.012), 0.0165);
            }
            h.frame(-0.092, 0.0130);
            h.fringe(8, 0.104, 0.5, 0.0165);
        }
        Style::Braid => {
            h.cap(0.0115, soft);
            h.braid(0, 16, 1.12);
            h.frame(-0.090, 0.0135);
            h.fringe(9, 0.106, 0.45, 0.0170);
        }
        Style::Taper => {
            h.cap(0.003, table(&[(0.,0.060),(0.85,0.048),(1.2,0.020),
                (1.55,0.017),(1.96,0.009),(2.4,-0.032),(PI,-0.053)]));
            h.mop(8, 0.035, 0.95, 0.014, 0.007, 0.18);
            h.mop(7, 0.054, 1.38, 0.018, 0.016, 0.35);
            h.fringe(7, 0.084, -0.55, 0.015);
        }
        Style::Short => {
            h.cap(0.0110, table(&[(0., 0.052), (0.8, 0.042), (1.2, 0.000), (1.42, -0.034), (1.75, -0.012), (2.2, -0.040), (PI, -0.056)]));
            h.mop(9, -0.050, 0.55, 0.0180, 0.018, 0.4);
            h.mop(8, -0.016, 0.95, 0.0195, 0.026, 0.6);
            h.mop(7, 0.030, 1.35, 0.0210, 0.032, 0.7);
            h.fringe(8, 0.100, -0.65, 0.0190);
        }
        Style::Tousled => {
            h.cap(0.008, soft);
            h.mop(11, -0.040, 0.68, 0.015, 0.013, 0.49);
            h.mop(10, 0.006, 1.12, 0.019, 0.028, 0.88);
            h.fringe(10, 0.099, 0.48, 0.014);
        }
        Style::Swept | Style::Quiff => {
            h.cap(0.0110, table(&[(0., 0.070), (0.8, 0.060), (1.2, 0.010), (1.42, -0.018), (1.75, -0.008), (2.2, -0.040), (PI, -0.058)]));
            // up from the forehead in a wave, and back over the crown
            let k = if h.fine < 2.0 { 17 } else { 9 };
            for layer in 0..2 {
                for i in 0..k {
                    let t = (i as f32 + 0.5) / k as f32 * 2.0 - 1.0;
                    let j = [h.seed.range(-1.0, 1.0), h.seed.range(-1.0, 1.0)];
                    let side = t.signum() * (PI - 0.55 * (1.0 - t.abs()) - 0.25);
                    let root = h.on_scalp(t * 1.20, 0.46 - 0.40 * t * t + 0.30 * layer as f32);
                    let end = Hair::shell(side + 0.10 * j[0], 0.10 - 0.25 * t.abs() + 0.10 * j[1] + 0.35 * layer as f32, 0.020);
                    let (a, z) = (root, end);
                    let o = v3(0., 0.030, -0.014);
                    let path: Vec<Vec3> = (0..=16).map(|i| {
                        let u = i as f32 / 16.0;
                        // over the top of the head rather than through it
                        // Keep the scalp centre fixed. Comb the middle of
                        // each lock sideways, tapering to zero at both ends.
                        let wave = (u * PI).sin();
                        let sweep = if style == Style::Quiff { wave * (1. - t*t) } else { 0. };
                        let lift = v3(0.51*sweep, 1.25 * wave * (1.0 - 0.75 * t * t), 0.18*sweep);
                        let d = ((a - o).norm() * (1.0 - u) + (z - o).norm() * u + lift).norm();
                        let up = lerp(0.008, 0.020 + 0.004 * layer as f32, ease(0.0, 0.5, u)) + 0.024 * (1.0 - t * t) * bump(u, 0.16, 0.22);
                        o + d * (1.0 / v3(d.x / 0.0800, d.y / 0.0935, d.z / 0.0985).len() + up + 0.016*sweep*bump(u,0.28,0.21))
                    }).collect();
                    h.dress(&path, 0.0185 * if h.fine < 2.0 { 1.0 } else { 1.7 }, 0.0080);
                }
            }
            if b.b.female {
                h.frame(-0.070, 0.0110);
            }
            h.skirt(7, 1.30, 3.05, 0.55, 0.115, 0.0220, [0.012, 0.015], 0.0, false);
            h.skirt(4, 1.90, 3.05, 1.10, 0.185, 0.0235, [0.0145, 0.018], 0.0, false);
        }
        Style::Wild => {
            h.cap(0.0120, soft);
            h.mop(9, -0.068, 0.55, 0.0200, 0.024, 0.7);
            h.mop(8, -0.030, 0.95, 0.0215, 0.036, 1.0);
            h.mop(8, 0.012, 1.25, 0.0220, 0.044, 1.0);
            h.mop(6, 0.058, 1.45, 0.0220, 0.046, 1.1);
            h.fringe(8, 0.108, 0.4, 0.0195);
        }
        Style::Spiky => {
            h.cap(0.0120, soft);
            // every ring reaches farther out than the one below it
            h.mop(9, -0.056, 0.45, 0.0190, 0.026, 0.6);
            h.mop(8, -0.012, 0.85, 0.0215, 0.048, 0.8);
            h.mop(8, 0.040, 1.10, 0.0225, 0.062, 0.9);
            h.mop(7, 0.092, 1.30, 0.0225, 0.072, 0.9);
            h.mop(5, 0.140, 1.48, 0.0215, 0.066, 0.8);
            h.fringe(7, 0.092, 0.7, 0.0200);
        }
        Style::Layers => {
            h.cap(0.0110, soft);
            h.fall(style, 0.385, 0.221);
            h.frame(-0.104, 0.0185);
            h.fringe(8, 0.112, 0.7, 0.0190);
        }
        Style::Flow => {
            h.cap(0.0110, soft);
            h.fall(style, 0.715, 0.351);
            h.frame(-0.096, 0.0165);
            h.fringe(9, 0.112, 0.55, 0.0175);
        }
        Style::Hime => {
            h.cap(0.0108, soft);
            h.fall(style, 0.502, 0.111);
            h.fringe(11, 0.104, 0.0, 0.0165);
        }
        Style::Wavy => {
            h.cap(0.0115, soft);
            h.fall(style, 0.397, 0.224);
            h.frame(-0.104, 0.0185);
            h.fringe(8, 0.114, 0.6, 0.0190);
        }
        Style::HalfUp | Style::Crown => {
            h.cap(0.0110, soft);
            h.fall(style, 0.381, 0.161);
            h.fringe(9, 0.106, 0.45, 0.0170);
            h.frame(-0.100, 0.0130);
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
                    h.lock(&Lock { root: tie + v3(q * 0.012, c * 0.010, s * 0.010), dir: v3(q * 0.84, 0.16 + c * 0.18, s * 0.22 - 0.49), keep: 0.085, len: if style == Style::Side { 0.40 } else { 0.50 } * k, width: 0.021, thick: 0.012, lift: [0.0, 0.03], curl: [0.05, 0.1 * s], free: true });
                }
                h.band(tie + v3(q * 0.010, 0., 0.), 0.0155);
            }
            h.frame(-0.098, 0.0135);
            h.fringe(9, 0.108, 0.3, 0.0170);
        }
        Style::LowTwin => {
            h.cap(0.0115, soft);
            h.braid(0, 17, 1.05);
            h.braid(1, 17, 1.05);
            h.frame(-0.090, 0.0135);
            h.fringe(9, 0.108, 0.0, 0.0170);
        }
        Style::Drill => {
            h.cap(0.0110, soft);
            h.skirt(6, 1.30, 3.05, 1.47, 0.205, 0.028, [0.015, 0.018], -0.25, false);
            for k in 0..h.chains.points.len() {
                h.ringlet(k);
            }
            h.frame(-0.080, 0.0150);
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
            h.coil(tie, 0.83);
            h.frame(-0.098, 0.0130);
            h.fringe(8, 0.110, 0.8, 0.0170);
        }
        Style::Wolf => {
            h.cap(0.0115, soft);
            h.skirt(5, 2.00, 3.05, 0.25, 0.27, 0.024, [0.012, 0.024], 0.30, true);
            h.mop(9, -0.095, 0.60, 0.0210, 0.026, 0.6);
            h.mop(8, -0.050, 1.00, 0.0220, 0.036, 0.8);
            h.mop(7, 0.004, 1.40, 0.0225, 0.042, 0.8);
            h.frame(-0.080, 0.0160);
            h.fringe(8, 0.112, 0.6, 0.0190);
        }
        Style::Bald => {}
    }
    h.chains
}
impl Hair<'_> {
    /// A ring of pointed locks from the whorl down to a height, each with a will of its own.
    fn mop(&mut self, n: usize, hem: f32, up: f32, width: f32, off: f32, wild: f32) {
        let (n, width) = if self.fine < 2.0 { (n * 3, width * 0.80) } else { (n * 2, width * 1.05) };
        for i in 0..n {
            let j = [self.seed.range(-1.0, 1.0), self.seed.range(-1.0, 1.0), self.seed.range(-1.0, 1.0)];
            let yaw = lerp(1.00, TAU - 1.00, (i as f32 + 0.5 + j[0] * 0.25) / n as f32);
            let s = (PI - yaw).signum();
            // on men it is cut shorter around the ears
            let hem = hem + if self.b.b.female { 0.0 } else { 0.052 * bump(yaw.min(TAU - yaw), 1.28, 0.62) * ease(0.06, -0.02, hem) };
            self.drape([yaw - s * 0.20, up + 0.08 * j[1]], [yaw + 0.10 * j[2] * wild, hem + 0.014 * j[1]], width * (1.0 + 0.18 * j[0]), 0.0085, [0.012, 0.012 + off * 0.55, off * (1.0 + 0.30 * j[2])], 0.06 * j[0], 0.16 * wild * j[2]);
        }
    }
    /// Long locks that swing from side to side on their way down.
    /// Each section runs from a buried root to its own hem. Sample the dome
    /// independently of length so very long hair still curves around the ear.
    // Shared comb for loose and braided sections, in head space.
    fn comb(&self, yaw: f32, up: f32, lift: f32) -> Vec3 {
        let mut p = Self::shell(yaw, up, lift);
        p.x *= self.b.girth();
        p
    }

    fn fall(&mut self, style: Style, hem: f32, front_hem: f32) {
        let n = if self.fine < 2.0 { 14 } else { 10 };
        for s in [-1.0,1.0] {
            let braided = matches!(style, Style::HalfUp | Style::Crown);
            // Reserve the first three back sections for the weave. The rest
            // sprout below the part, with no second sweep over the crown.
            let loose = if braided { n - 3 } else { n };
            for i in 0..n+2 {
                if braided && (2..5).contains(&i) {
                    self.plait(style, s, i - 2);
                    continue;
                }
                let front = i < 2;
                let u = (i as f32 - 1.5 - (n - loose) as f32) / loose as f32;
                let a = if front { 1.04 + 0.17 * i as f32 } else { lerp(1.62,PI,u) };
                let jitter = self.seed.range(-1.,1.);
                let length = if front { front_hem * (0.88 + 0.12*i as f32) }
                    else { hem * (0.9 + 0.1*u) };
                let end = length * (1. + jitter * if matches!(style, Style::Layers | Style::Shag) {0.24} else if style==Style::Hime {0.012} else {0.055});
                let mut path = Vec::new();
                let up = if front || !braided { 1.48 }
                    else if style == Style::Crown { 0.62 + 0.10*a.cos() }
                    else { lerp(0.43, 0.18, u) };
                let steps = if self.fine < 2. { 16 } else { 10 };
                for j in 0..=steps {
                    let t = j as f32 / steps as f32;
                    let yaw = s * (a + 0.055*(1.-t) + 0.018*jitter);
                    path.push(self.comb(yaw, up*(1.-t), lerp(0.001,0.010+0.001*jitter,ease(0.,0.55,t))));
                }
                let start = path[steps];
                let steps = ((end + 0.03)/0.010).ceil() as usize;
                for j in 1..=steps {
                    let t = j as f32 / steps as f32;
                    let y = lerp(0.030,-end,t);
                    let neck = ease(-0.006,-0.13,y);
                    let shoulder = ease(-0.070,-0.225,y);
                    let mut p = v3(start.x,y,start.z);
                    if front {
                        p.x += s*neck*(0.003 + 0.015*shoulder);
                        p.z += 0.014*neck + 0.065*shoulder;
                    } else {
                        p.x *= 1. - 0.12*neck + 0.18*shoulder;
                        p.z = lerp(start.z,-0.050-0.054*u,neck)-0.036*shoulder;
                    }
                    if matches!(style, Style::Bob | Style::Lob) {
                        p.x *= 1. - 0.16*ease(0.60,1.,t);
                        p.z += 0.009*ease(0.60,1.,t);
                    }
                    if style == Style::Cascade {
                        let wave = (y * 24. + a * 2. + jitter * 0.35).sin();
                        p += v3(a.cos()*s, 0., -a.sin()) * (wave * 0.018 * shoulder);
                    }
                    if style==Style::Wavy {
                        p += v3(a.cos()*s,0.,-a.sin()) * ((y*34.+a*4.).sin()*0.013*neck);
                    }
                    if y < -0.075 {
                        // Resolve shoulders on the correct side before skinning.
                        for _ in 0..6 {
                            let gap = 0.013 - self.b.skin(self.b.skull + p*self.b.big,0.012)/self.b.big;
                            if gap <= 0. {break;}
                            p.z += if front {gap} else {-gap};
                        }
                    }
                    path.push(p);
                }
                let width = if front {0.014} else {0.023 * (14. / loose as f32)};
                self.dress(&path,width,0.0075);
            }
        }
    }
    /// Keep a single indexed strip and continuous strand coordinates from
    /// the parting through every crossing, including the ends below the tie.
    fn braided_lock(&mut self, samples: &[(Vec3, f32, f32)], lane: usize) {
        let sides = if self.fine > 1.4 { 6u32 } else { 10 };
        self.part = (self.part + 29) & 127;
        let mut across = Vec3::ZERO;
        let mut length = 0.;
        let first = self.m.verts.len() as u32;
        for (i, &(p, width, depth)) in samples.iter().enumerate() {
            let prev = samples[i.saturating_sub(1)].0;
            let next = samples[(i+1).min(samples.len()-1)].0;
            let axis = (next-prev).norm();
            length += (p-prev).len();
            // Transport the section through bends without flipping at a crossing.
            let radial = (p-v3(0.,0.030,-0.014)).norm();
            let comb = radial.cross(axis).norm();
            if i == 0 { across = comb; }
            let projected = across - axis*axis.dot(across);
            across = if projected.len() < 0.001 { comb } else { projected.norm() };
            if width > depth*1.6 {
                across = across.lerp(comb*across.dot(comb).signum(),0.55).norm();
            }
            let out = axis.cross(across);
            for j in 0..sides {
                let (sin,cos) = (TAU*j as f32/sides as f32).sin_cos();
                let q = p + across*(cos*width) + out*(sin*depth);
                let normal = (across*(cos*depth) + out*(sin*width)).norm();
                let tone = self.colour.lit(0.95 + 0.04*(lane%3) as f32);
                self.strand(q, normal, tone, [lane as f32*13. + cos*4., length*9.]);
                if i > 0 {
                    let row = first + (i as u32-1)*sides;
                    let (a,b) = (row+j,row+(j+1)%sides);
                    self.m.idx.extend([a,b,a+sides,b,b+sides,a+sides]);
                }
            }
        }
    }

    // Two neighbouring locks travel together in each of the three bundles.
    fn braid(&mut self, k: usize, n: usize, fat: f32) {
        let b = self.b;
        let along = bend(self.chains.points[k].iter().map(|p| (*p-b.skull)/b.big).collect());
        let sign = along(0.).x.signum();
        let single = self.chains.points.len() == 1;
        if !single { self.front = Some(true); }
        for lane in 0..6 {
            let u = (lane as f32+0.5)/6.;
            let yaw = if single { lerp(TAU-1.30,1.30,u) } else { sign*lerp(PI,1.30,u) };
            let mut path = Vec::new();
            let radius = 0.020*fat;
            let offset = |t: f32| {
                let a = TAU*((n as f32/4.).round()*t + (lane/2) as f32/3.);
                let r = radius*(1.-0.44*t);
                v3(sign*(0.66*a.sin()+0.36*((lane%2) as f32-0.5)),0.,0.44*(2.*a).sin())*r
            };
            // Sweep behind the ear first, then turn under it towards the shoulder.
            for j in 0..32 {
                let t = j as f32/32.;
                let back = lerp(yaw, sign*(2.62-0.51*u), ease(0.06,0.71,t));
                let angle = lerp(back, sign*1.14, ease(0.65,1.,t));
                let p = self.comb(angle, lerp(1.43,-1.13,t), lerp(0.001,0.009,ease(0.,0.32,t)));
                let gather = ease(0.53,1.,t);
                let p = p.lerp(along(0.),ease(0.78,1.,t)) + offset(0.)*gather;
                let w = if single { 0.032 } else { 0.018 };
                path.push((p,lerp(w*(0.24+0.76*ease(0.,0.40,t)),radius*0.34,gather),0.007));
            }
            for j in 0..=n*6 {
                let t = j as f32/(n*6) as f32;
                let w = radius*0.34*(1.-0.44*t);
                path.push((along(t)+offset(t),w,w));
            }
            for j in 1..=8 {
                let t = j as f32/8.;
                let p = along(1.)+offset(1.)*(1.+0.65*t*t)-v3(0.,t*(0.048+0.012*u),0.);
                let w = radius*0.19*(1.-0.98*t*t);
                path.push((p,w,w));
            }
            self.braided_lock(&path,lane);
        }
        self.front = None;
        self.band(along(1.),0.011);
    }

    fn plait(&mut self, style: Style, sign: f32, lane: usize) {
        let crown = style == Style::Crown;
        let start = if crown { 0.0_f32 } else { 1.08 };
        let height = |a: f32| if crown { 0.62+0.10*a.cos() }
            else { lerp(0.52,0.18,(a-start)/(PI-start)) };
        let r = if crown { 0.0145 } else { 0.0125 };
        let root = if crown { 0.10 } else { 0.62 };
        let yaw = root + lane as f32*0.31;
        let mut path = Vec::new();
        for j in 0..16 {
            let t = j as f32/16.;
            let a = lerp(yaw,start,ease(0.,1.,t));
            let p = self.comb(sign*a,lerp(1.48,height(start)+(lane as f32-1.)*0.095,t),lerp(0.001,0.008,ease(0.,0.65,t)));
            path.push((p,0.005+0.011*(PI*t).sin(),0.005));
        }
        let steps = if crown { 84 } else { 60 };
        for j in 0..=steps {
            let t = j as f32/steps as f32;
            let a = lerp(start,PI,t);
            let phase = TAU*(t*steps as f32/24.+lane as f32/3.);
            let pull = ease(0.,0.09,t)*ease(1.,0.90,t);
            let up = height(a)+phase.sin()*r*6.5*pull
                + (lane as f32-1.)*0.095*ease(0.09,0.,t);
            let lift = 0.006 + pull*r*(0.56+0.43*(2.*phase).sin());
            let w = r*0.48*(1.-0.94*ease(0.93,1.,t));
            path.push((self.comb(sign*a,up,lift),w,w));
        }
        self.braided_lock(&path,lane);
    }
    // A three-strand plait traces a figure eight across the centreline.
    fn weave(&mut self, path: impl Fn(f32) -> Vec3, n: usize, radius: f32) {
        self.weave_by(path, n, radius, |p| p.norm());
    }
    /// `out` is which way its back is turned, by place.
    fn weave_by(&mut self, path: impl Fn(f32) -> Vec3, n: usize, radius: f32, out: impl Fn(Vec3) -> Vec3) {
        let steps = n * 6;
        let rings = if self.fine > 1.4 { 5u32 } else { 8 };
        for strand in 0..3 {
            self.part = (self.part + 29) & 127;
            let base = self.m.verts.len() as u32;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let axis = (path(t + 0.002) - path(t - 0.002)).norm();
                let side = axis.cross(out(path(t))).norm();
                let outward = axis.cross(side);
                let angle = TAU * ((n as f32 / 4.0).round() * t + strand as f32 / 3.0);
                let r = radius;
                let centre = path(t) + side * (angle.sin() * r * 0.65)
                    + outward * ((2.0 * angle).sin() * r * 0.43);
                for j in 0..rings {
                    let a = TAU * j as f32 / rings as f32;
                    let normal = side * a.cos() + outward * a.sin();
                    self.strand(centre + normal * (r * 0.48), normal, self.colour.lit(0.94 + strand as f32 * 0.04), [a * 2.0, t * 3.0]);
                    if i > 0 {
                        let a = base + (i as u32 - 1) * rings + j;
                        let b = base + (i as u32 - 1) * rings + (j + 1) % rings;
                        self.m.idx.extend([a,b,a+rings,b,b+rings,a+rings]);
                    }
                }
            }
        }
    }
    /// A corkscrew around one of the strings.
    fn ringlet(&mut self, k: usize) {
        let b = self.b;
        let pts = self.chains.points[k].clone();
        let along = bend(pts.iter().map(|p| (*p - b.skull) * (1.0 / b.big)).collect());
        let n = if self.fine < 2.0 { 90 } else { 46 };
        self.part = (self.part + 29) & 127;
        let first = self.m.verts.len() as u32;
        const K: usize = 8;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let w = t * TAU * 5.0 + k as f32;
            let r = 0.026 * (1.0 - 0.62 * t) * ease(-0.05, 0.10, t);
            let fat = 0.0175 * (1.0 - 0.55 * t) * ease(1.02, 0.92, t).max(0.05);
            let c = along(t) + v3(w.sin() * r, 0., w.cos() * r);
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
    fn band(&mut self, c: Vec3, r: f32) {
        let s = carve(|p| slab(p, c, v3(r, 0.006, r), 0.005), c - Vec3::ONE * 0.03, c + Vec3::ONE * 0.03, 0.0035 * self.fine);
        self.blob(&s, hex(0xb8343f), mat::CLOTH);
    }
    // Wind a continuous plait from the tie into the centre of the bun.
    fn coil(&mut self, tie: Vec3, height: f32) {
        self.weave(|t| {
            let a = TAU * 2.15 * t;
            let r = 0.034 * (1.0 - t) + 0.002;
            tie + v3(r * a.sin(), height * r * a.cos(), -0.006 - 0.033*t)
        }, 24, 0.014);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn braids_run_from_the_parting_to_their_ends_in_one_mesh_per_lock() {
        let b = Body::new(Build { race: Race::Elf, ears: 1., ..Default::default() });
        for fine in [1., 2.2] {
            for style in [Style::Braid, Style::LowTwin, Style::HalfUp, Style::Crown] {
                let mut m = Model::default();
                grow(&mut m, &b, style, hex(0xf3dd94), 17, fine, 0., 0, 0.5);
                // Connected components by triangle indices, independent of vertex order.
                let mut parent: Vec<_> = (0..m.verts.len()).collect();
                let root = |p: &[usize], mut i: usize| {
                    while p[i] != i { i = p[i]; }
                    i
                };
                for tri in m.idx.chunks_exact(3) {
                    for &index in &tri[1..] {
                        let a = root(&parent, tri[0] as usize);
                        let other = root(&parent,index as usize);
                        parent[other.max(a)] = other.min(a);
                    }
                }
                let mut spans = std::collections::BTreeMap::new();
                for (i,v) in m.verts.iter().enumerate() {
                    let p = (v.v.pos-b.skull)/b.big;
                    assert!(p.len().is_finite());
                    let span = spans.entry(root(&parent,i)).or_insert((false,false));
                    span.0 |= p.y > 0.118 && scalp(p).abs() < 0.008;
                    // The close-fitting scalp cap also spans crown to nape.
                    // Only count ends that emerge clear of its 6 mm surface.
                    span.1 |= scalp(p) > 0.011 && match style {
                        Style::Braid | Style::LowTwin => p.y < -0.375,
                        Style::Crown => p.z < -0.095 && p.y > 0.072,
                        _ => p.z < -0.115 && p.y > 0.036,
                    };
                }
                let count = spans.values().filter(|&&(top,end)| top && end).count();
                assert_eq!(count, if style == Style::LowTwin {12} else {6}, "{style:?} {fine}");
            }
        }
    }

    #[test]
    fn a_fringe_is_as_long_as_one_wants_it_and_stays_in_front_of_the_face() {
        for female in [true, false] {
            let b = Body::new(Build { female, ..Default::default() });
            for (style, name) in if female { WOMEN } else { MEN } {
                if !has_fringe(*style) {
                    continue;
                }
                let hem = |fringe: f32| {
                    let mut m = Model::default();
                    grow(&mut m, &b, *style, hex(0xf3dd94), 17, 1.6, 0., 0, fringe);
                    let front = m.verts.iter().map(|v| (v.v.pos - b.skull) / b.big).filter(|p| p.x.abs() < 0.045 && p.z > 0.05);
                    // above this lies the scalp, where all of it has its roots
                    front.filter(|p| p.y < 0.030).fold(0.030f32, |hem, p| {
                        let clear = b.face(b.skull + v3(p.x.abs(), p.y, p.z) * b.big) / b.big;
                        // the back of a lock may rest on the skin
                        assert!(clear > -0.001, "{name} at {fringe} is {clear} into the face at {p:?}");
                        hem.min(p.y)
                    })
                };
                let l = [0.0, 0.25, 0.5, 0.75, 1.0].map(hem);
                assert!(l.windows(2).all(|w| w[1] < w[0] - 0.004 || w[0] == 0.030), "{name}: {l:?}");
                // never so long that nothing of the eyes is left
                assert!(l[4] > -0.035 && l[4] < 0.010 && l[0] > 0.018, "{name}: {l:?}");
            }
        }
    }
    #[test]
    fn temples_are_pinned_and_forelocks_never_follow_back_guides() {
        for (race, width, fine) in [(Race::Elf, 0., 1.), (Race::Elf, 1., 2.2), (Race::Human, 0.5, 1.6)] {
            let b = Body::new(Build { race, width, ears: 1., ..Default::default() });
            for style in [Style::Long, Style::Flow, Style::Layers, Style::Wavy, Style::Hime] {
                let mut m = Model::default();
                let chains = grow(&mut m, &b, style, hex(0xf3dd94), 17, fine, 0., 0, 0.5);
                assert_eq!(chains.points.len(), 5);
                let mut tips = [0; 2];
                for v in m.verts {
                    let p = (v.v.pos - b.skull) / b.big;
                    assert!(p.len().is_finite());
                    if p.y > -0.064 {
                        assert_eq!((v.bones[0], v.weights[0]), (HEAD as u8, 255));
                    }
                    if p.y < -0.17 && p.z > 0.055 {
                        let side = (p.x > 0.) as usize;
                        tips[side] += 1;
                        for (bone, weight) in v.bones.into_iter().zip(v.weights) {
                            if weight > 0 && bone as usize != HEAD {
                                assert_eq!((bone as usize - LOOSE) / LINKS, side);
                            }
                        }
                    }
                }
                if style != Style::Hime { assert!(tips.iter().all(|n| *n > 0), "{style:?}"); }
            }
        }
    }
}
