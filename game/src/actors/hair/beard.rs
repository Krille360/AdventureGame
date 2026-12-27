//! Beards, made of the same locks as the hair. First a mass lies on the jaw, so that no skin shows through, and then locks
//! are combed down over it. Plaits and rings come last.

use super::*;

/// What a man can choose between, in the order they are shown. The numbers are saved with the hero, and 1 is what there was
/// when there was only one kind.
pub const BEARDS: [(u8, &str); 13] = [(0, "None"), (2, "Stubble"), (3, "Moustache"), (4, "Handlebars"), (5, "Goatee"), (6, "Side-whiskers"), (7, "Short"), (1, "Full"), (8, "Long"), (9, "Braided"), (10, "Two braids"), (11, "Ducktail"), (12, "Royal curl")];

/// How a kind of beard is cut. Lengths are in the head's own measure.
#[derive(Clone, Copy)]
struct Shape {
    /// From where to where it goes round the face, 0 being the chin and 1.4 the ears.
    from: f32,
    to: f32,
    thick: f32,
    /// How far it hangs under the chin, and how wide it is there.
    hang: f32,
    wide: f32,
    lip: Lip,
    braids: u8,
}
#[derive(Clone, Copy, PartialEq)]
enum Lip {
    None,
    Trim,
    Heavy,
    Curled,
}
fn shape(kind: u8) -> Option<Shape> {
    let s = Shape { from: 0.0, to: 1.42, thick: 0.0095, hang: 0.026, wide: 0.044, lip: Lip::Trim, braids: 0 };
    Some(match kind {
        1 => s,
        3 => Shape { thick: 0.0, hang: 0.0, lip: Lip::Heavy, ..s },
        4 => Shape { thick: 0.0, hang: 0.0, lip: Lip::Curled, ..s },
        5 => Shape { to: 0.42, thick: 0.0060, hang: 0.020, wide: 0.017, ..s },
        6 => Shape { from: 0.50, thick: 0.0125, hang: 0.0, ..s },
        7 => Shape { thick: 0.0050, hang: 0.003, wide: 0.034, ..s },
        8 => Shape { thick: 0.0110, hang: 0.150, wide: 0.060, lip: Lip::Heavy, ..s },
        9 => Shape { thick: 0.0105, hang: 0.030, wide: 0.046, lip: Lip::Heavy, braids: 1, ..s },
        10 => Shape { thick: 0.0105, hang: 0.026, wide: 0.050, lip: Lip::Heavy, braids: 2, ..s },
        11 => Shape { thick: 0.008, hang: 0.088, wide: 0.023, lip: Lip::Trim, ..s },
        12 => Shape { to: 1.15, thick: 0.011, hang: 0.053, wide: 0.049, lip: Lip::Curled, ..s },
        _ => return None,
    })
}
/// The height on the cheek where it begins, by direction: under the nose, down past the mouth and up to the ears.
fn brink(a: f32) -> f32 {
    const L: [(f32, f32); 7] = [(0.0, -0.0520), (0.30, -0.0545), (0.58, -0.0600), (0.85, -0.0480), (1.10, -0.0290), (1.30, -0.0080), (1.60, 0.0040)];
    let i = L.iter().position(|q| q.0 >= a).unwrap_or(L.len() - 1).max(1);
    lerp(L[i - 1].1, L[i].1, ease(L[i - 1].0, L[i].0, a))
}
/// The edge of the jaw by direction.
fn jaw(a: f32) -> f32 {
    lerp(-0.0930, -0.0400, ease(0.10, 1.45, a))
}
const CHIN: f32 = -0.078;

struct Mass<'a> {
    b: &'a Body,
    s: Shape,
    /// How far down it ends, and how far forward its middle lies there.
    end: f32,
    fore: f32,
    mouth: f32,
}
impl Mass<'_> {
    fn new(b: &Body, s: Shape) -> Mass<'_> {
        let end = -0.095 - s.hang;
        let clear = |z: f32| b.skin(b.skull + v3(0., end + 0.012, z) * b.big, 0.05) / b.big;
        // in front of the chest, however broad that is
        let fore = (0..40).map(|i| 0.050 + i as f32 * 0.003).find(|z| clear(*z) > 0.018 || s.hang < 0.06).unwrap_or(0.12);
        Mass { b, s, end, fore, mouth: -0.0658 + (b.b.mouth_y - 0.5) * 0.013 - (b.b.chin - 0.5) * 0.0056 }
    }
    /// The middle of what hangs under the chin, seen from above.
    fn axis(&self, y: f32) -> f32 {
        lerp(0.046, self.fore, ease(CHIN, self.end, y))
    }
    fn wide(&self, y: f32) -> f32 {
        let u = ((CHIN - y) / (CHIN - self.end)).clamp(0.0, 1.0);
        self.s.wide * (1.0 - (if self.s.hang > 0.06 { 0.68 } else { 0.45 }) * u.powf(if self.s.hang > 0.06 { 2.0 } else { 1.5 }))
    }
    fn face(&self, q: Vec3) -> f32 {
        self.b.face(self.b.skull + v3(q.x.abs(), q.y, q.z) * self.b.big) / self.b.big
    }
    fn at(&self, q: Vec3) -> f32 {
        let s = &self.s;
        let a = q.x.abs().atan2(q.z + 0.014);
        let top = brink(a);
        let mut t = ease(0.0, 0.017, top - q.y) * ease(s.to, s.to - 0.17, a);
        if s.from > 0.0 {
            t *= ease(s.from, s.from + 0.16, a);
        }
        // where there is none it lies just under the skin
        let mut o = self.face(q) - s.thick * t + 0.0016;
        if s.hang > 0.0 {
            let (w, z) = (self.wide(q.y), q.z - self.axis(q.y));
            let d = w * if s.hang > 0.06 { 0.56 } else { 0.72 };
            let r = ((q.x / w).hypot(z / d) - 1.0) * d.min(w) * 0.8;
            o = melt(o, cut(r, (q.y - CHIN - 0.004).max(self.end - q.y), 0.014), 0.012);
        }
        // the mouth stays free
        cut(o, -egg(q, v3(0., self.mouth - 0.0012, 0.088), v3(0.0165, 0.0068, 0.030)), 0.004)
    }
    /// Where one comes to the beard from outside, in a direction and at a height.
    fn on(&self, yaw: f32, y: f32, lift: f32) -> Vec3 {
        let o = v3(0., y, lerp(self.axis(y), -0.014, ease(-0.100, -0.070, y)));
        let d = v3(yaw.sin(), 0., yaw.cos());
        let mut r = 0.15f32;
        for _ in 0..26 {
            r = (r - (self.at(o + d * r) - lift) * 0.72).max(0.0015);
        }
        o + d * r
    }
}

impl Hair<'_> {
    /// One lock along a path. Its back is turned away from the middle of the head.
    fn brush(&mut self, m: &Mass, path: &[Vec3], width: f32, thick: f32) {
        let n = path.len() - 1;
        let mut side = Vec3::ZERO;
        let frame: Vec<(Vec3, Vec3, Vec3)> = (0..=n).map(|i| {
            let tan = (path[(i + 1).min(n)] - path[i.saturating_sub(1)]).norm();
            let p = path[i];
            let out = v3(p.x, 0.012, p.z - lerp(m.axis(p.y) - 0.012, -0.014, ease(-0.110, -0.070, p.y))).norm();
            let s = tan.cross(out).norm();
            side = if i == 0 { s } else { side.lerp(s, 0.5).norm() };
            let s = (side - tan * side.dot(tan)).norm();
            (s, s.cross(tan), out)
        }).collect();
        let tone = self.colour.lit(0.95 + 0.12 * self.seed.f());
        let near = self.fine < 1.8;
        self.ribbon(path, &frame, tone, 0.0, width, thick, 1.0, 0.0, if near { 6 } else { 4 });
        if near {
            for k in [-0.5, 0.45] {
                let r = self.seed.f();
                let c = tone.lit(0.94 + 0.14 * r);
                self.ribbon(path, &frame, c, k * width, width * 0.46, thick * 0.72, 0.84 + 0.22 * r, thick * 0.42, 5);
            }
        }
    }
    /// Locks from the cheeks down over the jaw and on to the tip, in layers that lie over each other like shingles.
    fn comb_down(&mut self, m: &Mass) {
        let s = m.s;
        let long = s.hang > 0.06;
        let (n, w) = self.many(if s.to < 0.6 { 4 } else { 11 }, 0.0098);
        let steps = if self.fine < 1.8 { 14 } else { 8 };
        for (layer, start) in [(0, 0.52), (1, 0.26), (2, 0.0)] {
            for i in 0..n {
                for side in [-1.0f32, 1.0] {
                    let j = [self.seed.range(-1.0, 1.0), self.seed.range(-1.0, 1.0)];
                    let a = lerp(s.from, s.to - 0.10, (i as f32 + 0.5 + 0.2 * j[0] + 0.33 * layer as f32) / (n as f32 + 0.6));
                    let front = ease(1.15, 0.35, a);
                    let top = brink(a) - 0.004;
                    let low = jaw(a) - if s.from > 0.0 { 0.004 } else { s.hang * front } - 0.006;
                    let y0 = lerp(top, low, start * if long { 0.55 } else { 0.9 });
                    // the upper layers end before the lower ones do
                    let y1 = lerp(y0, low, if layer == 2 && long { 0.62 } else { 1.0 }) + 0.006 * j[1];
                    if y1 > y0 - 0.006 || a < 0.30 && y0 > m.mouth - 0.011 && y0 < m.mouth + 0.010 {
                        continue;
                    }
                    let y0 = if a < 0.30 { y0.min(m.mouth - 0.010) } else { y0 };
                    let to = a * lerp(0.92, if long { 0.70 } else { 0.80 }, front);
                    let path: Vec<Vec3> = (0..=steps).map(|k| {
                        let t = k as f32 / steps as f32;
                        let lift = s.thick * 0.10 + 0.0016 * (t * PI).sin() + if t > 0.8 { 0.002 * (t - 0.8) * 5.0 } else { 0.0 };
                        m.on(side * lerp(a, to, ease(0.0, 1.0, t)), lerp(y0, y1, t), lift)
                    }).collect();
                    self.brush(m, &path, w * lerp(0.82, 1.15, front) * if s.to < 0.6 { 0.62 } else { 1.0 }, 0.0016 + s.thick * 0.22);
                }
            }
        }
    }
    fn whiskers(&mut self, m: &Mass) {
        let (reach, drop, k) = match m.s.lip {
            Lip::None => return,
            Lip::Trim => (0.31, 0.0135, 1.0),
            Lip::Heavy => (0.42, 0.0330, 1.35),
            Lip::Curled => (0.47, 0.0100, 1.20),
        };
        let n = if self.fine < 1.8 { 7 } else { 4 };
        // under the nose, however far down that is
        let from = (m.mouth + 0.0132).min(m.b.b.nose_and_mouth().0 - 0.0045);
        for side in [-1.0f32, 1.0] {
            for i in 0..n {
                let u = i as f32 / (n - 1) as f32;
                let j = self.seed.range(-1.0, 1.0);
                // those nearest the middle are the lowest and the shortest
                let a = [0.015 + 0.15 * u, reach * (0.62 + 0.38 * u) + 0.012 * j];
                let path: Vec<Vec3> = (0..=12).map(|q| {
                    let t = q as f32 / 12.0;
                    let mut y = from + 0.0014 * u - 0.0050 * (1.0 - u) * t - drop * (0.55 + 0.45 * u) * t.powf(if m.s.lip == Lip::Curled { 1.0 } else { 2.0 });
                    let mut lift = 0.0032 * k * ease(-0.15, 0.30, t) + 0.0012 * u;
                    if m.s.lip == Lip::Curled {
                        // out past the cheek and up again
                        y += 0.034 * ease(0.52, 1.0, t).powi(2) * (0.5 + 0.5 * u);
                        lift += 0.010 * ease(0.45, 1.0, t);
                    }
                    m.on(side * lerp(a[0], a[1], t), y, lift + 0.0016)
                }).collect();
                self.brush(m, &path, 0.0046 * k, 0.0026 * k);
            }
        }
    }
    /// A plait from the chin down over the chest, held together by rings.
    fn hang_plait(&mut self, m: &Mass, x: f32, len: f32, r: f32) {
        let b = self.b;
        let top = v3(x, m.end + 0.020, m.axis(m.end) + 0.004);
        let mut pts = vec![top];
        for i in 1..=LINKS {
            let t = i as f32 / LINKS as f32;
            let mut p = top + v3(x * 0.35 * t, -len * t, 0.0);
            // it rests on the chest
            for _ in 0..30 {
                if b.skin(b.skull + p * b.big, 0.05) / b.big > r + 0.012 { break; }
                p.z += 0.003;
            }
            pts.push(p);
        }
        let along = bend(pts);
        self.weave_by(&along, 12, r, |_| v3(0., 0., 1.0));
        let gold = hex(0xd9a441);
        for t in [0.10, 0.98] {
            let c = along(t);
            let s = carve(|p| slab(p, c, v3(r * 1.12, 0.0062, r * 1.05), 0.004), c - Vec3::ONE * 0.034, c + Vec3::ONE * 0.034, 0.0032 * self.fine);
            self.blob(&s, gold, mat::METAL);
        }
        let c = along(1.0);
        for i in 0..7 {
            let a = i as f32 / 7.0 * TAU;
            let path: Vec<Vec3> = (0..=6).map(|k| {
                let t = k as f32 / 6.0;
                c + v3(a.sin() * r * (0.55 + 0.35 * (t * PI).sin()), -0.004 - 0.032 * t, a.cos() * r * (0.45 + 0.30 * (t * PI).sin()))
            }).collect();
            self.brush(m, &path, 0.0052, 0.0034);
        }
    }
}

/// How dark the skin is at a place on the head, from the roots of a beard or from what was shaved yesterday.
pub fn shadow(kind: u8, q: Vec3) -> f32 {
    if kind == 0 || q.z < -0.03 {
        return 0.0;
    }
    let a = q.x.abs().atan2(q.z + 0.014);
    let (to, k) = match kind { 2 => (1.42, 0.40), 3 | 4 => (0.45, 0.26), 5 => (0.46, 0.26), _ => (1.42, 0.30) };
    let low = if matches!(kind, 3 | 4) { -0.066 } else { jaw(a) - 0.012 };
    k * ease(0.0, 0.018, brink(a) - q.y) * ease(to, to - 0.20, a) * ease(low - 0.012, low + 0.004, q.y)
}
/// Lets a beard grow on a face. `kind` is a number from `BEARDS`. Stubble is painted and not made.
pub fn beard(m: &mut Model, b: &Body, kind: u8, colour: Rgb, seed: u32, fine: f32) {
    let Some(s) = shape(kind) else { return };
    let mass = Mass::new(b, s);
    let mut h = Hair { horn: 0.0, kin: 0, roots: [Vec3::ZERO; 2], socket: Vec3::ZERO, ear_up: Vec3::Y, ear_width: 0.0, ear_height: 0.1, curve: Vec::new(), b, m, colour, part: 90, chains: Chains::default(), front: None, beard: true, low: 0.5, seed: Rng::new(seed ^ 0x5bea), fine };
    if s.thick > 0.0 {
        let f = |q: Vec3| {
            let a = q.x.abs().atan2(q.z + 0.014);
            let strands = 0.0006 * (q.x * 900.0 + (q.y * 70.0).sin()).sin() * ease(0.0, 0.02, brink(a) - q.y);
            cut(cut(mass.at(q) - strands, q.y - brink(a) - 0.003, 0.003), (a - s.to - 0.02) * 0.08, 0.002)
        };
        let low = mass.end - 0.012;
        let c = carve(f, v3(-0.105, low, -0.03), v3(0.105, 0.012, 0.135), 0.0042 * fine);
        let base = h.m.verts.len() as u32;
        for (p, n) in c.pos.iter().zip(&c.normal) {
            h.strand(*p, *n, colour.lit(0.80), [p.x * 520.0, p.y * 9.0]);
        }
        h.m.idx.extend(c.idx.iter().map(|i| i + base));
        h.comb_down(&mass);
    }
    match s.braids {
        1 => h.hang_plait(&mass, 0.0, 0.135, 0.0155),
        2 => [-1.0, 1.0].into_iter().for_each(|k| h.hang_plait(&mass, k * 0.021, 0.120, 0.0118)),
        _ => {}
    }
    h.whiskers(&mass);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::body::{Build, Race};
    #[test]
    fn every_beard_lies_on_the_chin_and_leaves_the_mouth_free() {
        for (race, muscle) in [(Race::Human, 0.2), (Race::Dwarf, 1.0)] {
            let b = Body::new(Build { female: false, race, muscle, ..Default::default() });
            for (kind, name) in BEARDS {
                let mut m = Model::default();
                beard(&mut m, &b, kind, hex(0x7a4a2c), 3, 3.0);
                assert_eq!(m.verts.is_empty(), matches!(kind, 0 | 2), "{name} is there or is not");
                for v in &m.verts {
                    let q = (v.v.pos - b.skull) * (1.0 / b.big);
                    assert!(q.y < 0.02 && q.y > -0.42 && q.x.abs() < 0.13 && q.z > -0.05, "{name}: {q:?}");
                    // in front of the lips, whatever hangs beside them
                    let lips = v3(q.x / 0.008, (q.y + 0.0665) / 0.0025, 0.0).len();
                    assert!(lips > 1.0 || q.z < 0.078, "{name} covers the mouth at {q:?}");
                    assert_eq!(v.weights.iter().map(|w| *w as u32).sum::<u32>(), 255);
                }
            }
        }
        // each has a number of its own, and those are what a hero is saved with
        let mut l: Vec<u8> = BEARDS.iter().map(|k| k.0).collect();
        l.sort();
        assert_eq!(l, (0..BEARDS.len() as u8).collect::<Vec<_>>());
    }
}
