//! Cloth and hair that hang by their own weight: points held together by threads of a
//! fixed length. A thread gives a little and is then pulled back, so nothing stretches.

use super::body::Body;
use super::rig::*;
use ink::mesh::*;
use ink::*;

/// Round parts of the body that cloth cannot pass through.
#[derive(Clone, Copy)]
pub struct Limb {
    pub a: Vec3,
    pub b: Vec3,
    pub r0: f32,
    pub r1: f32,
}
impl Limb {
    /// Pushes a point out and says how it was pushed.
    pub(super) fn push(&self, p: Vec3, gap: f32) -> Vec3 {
        let d = self.b - self.a;
        let t = ((p - self.a).dot(d) / d.dot(d).max(1e-6)).clamp(0.0, 1.0);
        let c = self.a + d * t;
        let r = lerp(self.r0, self.r1, t) + gap;
        let q = p - c;
        let l = q.len();
        if l < r {
            let dir = if l > 1e-5 { q * (1.0 / l) } else { v3(0., 0., 1.) };
            c + dir * r
        } else {
            p
        }
    }
}
/// The body as rods, in the world, for this moment.
pub fn limbs(b: &Body, m: &[Mat4; LOOSE]) -> Vec<Limb> {
    let at = &b.at;
    let f = b.b.female;
    let k: f32 = if f { 1.0 } else { 1.02 };
    // The tapered collision rod must still clear the thigh at 13.5 cm
    // below the hip, including the space taken up by the pleats.
    let knee = (0.064 * k).max(b.leg_reach(at.thigh) + 0.004);
    // Keep a tapered rod outside the calf even on short, stocky legs.
    let ankle = (0.050 * k).max(b.leg_reach(at.thigh + at.shin - 0.035) + 0.004);
    let mut shin = knee;
    for fraction in [0.2, 0.3, 0.4, 0.5, 0.6] {
        let radius = b.leg_reach(at.thigh + fraction * at.shin) + 0.004;
        shin = shin.max((radius - fraction * ankle) / (1. - fraction));
    }
    let t = 0.135 / at.thigh;
    let thigh = b.thigh_radius();
    let hip = (0.098 * k).max((thigh + 0.004 - t * knee) / (1.0 - t));
    let mut o = Vec::with_capacity(13);
    for (leg, s) in [(LEG_L, 1.0), (LEG_R, -1.0)] {
        let (h, n, a) = (m[leg].pos(), m[leg + 1].pos(), m[leg + 2].pos());
        o.push(Limb { a: h, b: n, r0: hip, r1: knee });
        o.push(Limb { a: n, b: a, r0: shin, r1: ankle });
        // the bottom, which lies a little behind
        o.push(Limb { a: m[if leg == LEG_L { SEAT_L } else { SEAT_R }].point(v3(s * b.rump().0.x, b.rump().0.y, b.rump().0.z)), b: m[leg].point(v3(0., -0.10, -0.030)), r0: b.rump().1 * 1.05 + 0.004, r1: thigh.max(0.084) });
    }
    o.push(Limb { a: m[HIPS].point(v3(0.050, 0.02, 0.0)), b: m[HIPS].point(v3(-0.050, 0.02, 0.0)), r0: 0.110, r1: 0.110 });
    o.push(Limb { a: m[HIPS].point(v3(0., 0.12, 0.0)), b: m[CHEST].point(v3(0., at.shoulder.y - at.chest - 0.10, -0.01)), r0: 0.100, r1: if f { 0.132 } else { 0.150 + b.b.muscle * 0.02 } });
    for arm in [ARM_L, ARM_R] {
        o.push(Limb { a: m[arm].pos(), b: m[arm + 1].pos(), r0: b.arm_at(0.03) + 0.012, r1: b.arm_at(at.upper) + 0.008 });
    }
    o.push(Limb { a: m[ARM_L].point(v3(-0.02, 0.0, 0.0)), b: m[ARM_R].point(v3(0.02, 0.0, 0.0)), r0: if f { 0.066 } else { 0.082 }, r1: if f { 0.066 } else { 0.082 } });
    for arm in [ARM_L, ARM_R] {
        // sleeves and bracers are wider than the arm
        o.push(Limb { a: m[arm + 1].pos(), b: m[arm + 2].point(v3(0., -0.06, 0.)), r0: b.arm_at(at.upper).max(b.arm_at(at.upper+0.07)) + 0.016, r1: (b.arm_at(at.upper+at.fore)+0.01).max(0.045) });
    }
    o
}

/// A swinging arm can cross the cloth in a single frame. A radial push
/// alone would then keep the cape trapped on the inside of the elbow.
/// Work in the chest frame so turns and leaning use the same constraint.
fn clear_arms(p: Vec3, chest: &Mat4, solid: &[Limb], gap: f32) -> Vec3 {
    let back = chest.dir(v3(0., 0., -1.)).norm();
    let depth = (p - chest.pos()).dot(back);
    let mut reach = depth;
    for i in [8, 9, 11, 12] {
        let arm = &solid[i];
        let a = arm.a - p;
        let d = arm.b - arm.a;
        let side = d - back * d.dot(back);
        let t = (-a.dot(side) / side.dot(side).max(1e-6)).clamp(0., 1.);
        let q = a + d * t;
        let r = lerp(arm.r0, arm.r1, t) + gap;
        let along = q.dot(back);
        let across = q - back * along;
        let h = r * r - across.dot(across);
        if h > 0. && along > -r {
            // Avoid pulling the cape out to a hand reaching far behind it.
            reach = reach.max(depth + (along + h.sqrt()).min(0.13));
        }
    }
    p + back * (reach - depth)
}

/// Something carried on the back, over the cape: a rod, or a disc if both ends are the same. The cape lies flat under it.
#[derive(Clone, Copy)]
pub struct Pack {
    pub a: Vec3,
    pub b: Vec3,
    /// How far to the side it reaches, and how far in from its middle the side towards the wearer is.
    pub r: f32,
    pub depth: f32,
    pub back: Vec3,
}
impl Pack {
    /// Where cloth lies under it: out of the back it covers, straight in from it, and never slid aside. The number says
    /// how much of the cloth's own way is left to it.
    fn press(&self, p: Vec3, solid: &[Limb]) -> (Vec3, f32) {
        let d = self.b - self.a;
        let t = ((p - self.a).dot(d) / d.dot(d).max(1e-6)).clamp(0.0, 1.0);
        let q = p - (self.a + d * t);
        let out = q.dot(self.back);
        let aside = (q - self.back * out).len();
        let k = ease(self.r + 0.06, self.r, aside);
        if k <= 0.0 {
            return (p, 0.0);
        }
        let from = p - self.back * (out + 0.5);
        let body = [6, 7, 10].iter().fold(-0.5f32, |m, &i| m.max(exit(from, self.back, &solid[i], 0.010) - 0.5));
        let to = out.min(-self.depth - 0.006).max(body);
        (p + self.back * ((to - out) * k), k)
    }
}
/// The outside of a skirt, row by row: height above the hips, and how far each column reaches.
pub struct Shell {
    c: Vec3,
    up: Vec3,
    rows: Vec<(f32, Vec<Vec3>)>,
}
impl Shell {
    fn push(&self, p: Vec3, gap: f32) -> Vec3 {
        let q = p - self.c;
        let h = q.dot(self.up);
        let last = self.rows.len() - 1;
        if h > self.rows[0].0 || h < self.rows[last].0 - 0.05 {
            return p;
        }
        let flat = q - self.up * h;
        let l = flat.len().max(1e-4);
        let d = flat * (1.0 / l);
        let i = self.rows.iter().position(|r| r.0 < h).unwrap_or(last);
        let reach = |r: usize| self.rows[r].1.iter().filter(|s| s.dot(d) > s.len() * 0.94).map(|s| s.len()).fold(0.0, f32::max);
        let r = reach(i).max(reach(i.saturating_sub(1))) + gap;
        if l < r {
            p + d * (r - l)
        } else {
            p
        }
    }
}

/// Directions around a skirt that are told apart.
const COVER: usize = 72;
/// Heights and reach of a skirt in every direction, from its waist down.
pub struct Cover {
    rows: Vec<Vec<(f32, f32)>>,
}
impl Cover {
    /// How far down the skirt a place under it lies, from 0 at the waist to 1 at the hem. `p` is seen from the hips.
    pub fn over(&self, p: Vec3) -> Option<f32> {
        let any = &self.rows[0];
        if p.y > any[0].0 + 0.03 || p.y < any[any.len() - 1].0 - 0.03 {
            return None;
        }
        let l = &self.rows[(((p.x.atan2(p.z) + PI) / TAU * COVER as f32) as usize).min(COVER - 1)];
        let r = (1..l.len()).find(|&r| l[r].0 <= p.y)?;
        if p.y > l[0].0 {
            return None;
        }
        let ((y0, r0), (y1, r1)) = (l[r - 1], l[r]);
        let t = (y0 - p.y) / (y0 - y1).max(1e-5);
        (p.flat() < lerp(r0, r1, t) - 0.002).then(|| (r as f32 - 1.0 + t) / (l.len() - 1) as f32)
    }
}
/// A skirt, a cape or a scarf: columns of points hanging from a line on the body.
pub struct Drape {
    pattern: Option<super::tailor::Pattern>,
    vent: Option<(usize, f32)>,
    cols: usize,
    rows: usize,
    closed: bool,
    /// Where the top hangs, in the bone it hangs from.
    pins: Vec<Vec3>,
    /// The shape it wants when nothing moves, in the same bone.
    rest: Vec<Vec3>,
    bone: usize,
    p: Vec<Vec3>,
    old: Vec<Vec3>,
    stiff: f32,
    pub kind: Kind,
    /// Made when it is first moved, on the thread that draws. The shape can be asked for before that.
    pub mesh: Option<gl::Mesh>,
    idx: Vec<u32>,
    verts: Vec<Vert>,
    colour: Rgb,
    trim: Option<Rgb>,
    pleats: f32,
    /// The other colour of a tartan.
    check: Option<Rgb>,
    fresh: bool,
    /// Set when it goes along with its bone until it is woven anew: how to get from where it was woven into the bone.
    laid: Option<Mat4>,
    /// Seconds until that is. Below nought it moves by itself, and only waits for its turn.
    due: f32,
    /// From the world into the bone, when it last moved by itself.
    moved: Mat4,
    pub part: u8,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Skirt,
    Cape,
    Scarf,
}
pub struct Cut {
    pub kind: Kind,
    pub cols: usize,
    pub rows: usize,
    pub closed: bool,
    pub bone: usize,
    pub stiff: f32,
    pub colour: Rgb,
    pub trim: Option<Rgb>,
    pub pleats: f32,
    pub part: u8,
}
/// Limit bending along a short skirt seam in hip space. A running thigh
/// can lift the hem, but cannot turn successive rows back over one another.
fn limit_fold(p: Vec3, above: Vec3, home: Vec3, up: Vec3, length: f32, row: f32) -> Vec3 {
    let rise = (p - home).dot(up) - length * 0.105;
    let fold = (p - above).dot(up) + row * 0.48;
    p - up * rise.max(fold).max(0.)
}

impl Drape {
    /// `f` gives the resting shape in the bone: across from 0 to 1, down from 0 to 1.
    pub fn new(c: Cut, f: impl Fn(f32, f32) -> Vec3) -> Drape {
        let across = if c.closed { c.cols } else { c.cols - 1 };
        let rest: Vec<Vec3> = (0..c.rows).flat_map(|r| (0..c.cols).map(move |q| (q, r))).map(|(q, r)| f(q as f32 / across as f32, r as f32 / (c.rows - 1) as f32)).collect();
        // front, back and hem, with a finer weave than the threads
        let mut d = Drape { vent: None, pattern: None, cols: c.cols, rows: c.rows, closed: c.closed, pins: rest[..c.cols].to_vec(), p: rest.clone(), old: rest.clone(), rest, bone: c.bone, stiff: c.stiff, kind: c.kind, mesh: None, idx: Vec::new(), verts: Vec::new(), colour: c.colour, trim: c.trim, pleats: c.pleats, check: None, fresh: true, laid: None, due: 0.0, moved: Mat4::ID, part: c.part };
        d.idx = d.indices();
        d.weave();
        d
    }
    #[cfg(test)]
    pub(super) fn template(&self) -> (&[Vec3],usize,bool) { (&self.rest,self.cols,self.closed) }
    pub(super) fn cut_from(mut self, pattern: super::tailor::Pattern) -> Self {
        self.pattern = Some(pattern);
        self
    }
    pub(super) fn design(&mut self, default: super::tailor::Pattern) {
        let pattern = *self.pattern.get_or_insert(default);
        if let Some(panel) = pattern.piece(self.part) {
            panel.hang(&mut self.rest, self.cols, self.closed);
        }
        let across = if self.closed {self.cols} else {self.cols-1};
        for (i,p) in self.rest.iter_mut().enumerate().skip(self.cols) {
            let u = (2.*(i%self.cols) as f32/across as f32-1.).abs();
            let v = 1.-(i/self.cols) as f32/(self.rows-1) as f32;
            p.y += pattern.sample(u,v).hem;
        }
        self.p.copy_from_slice(&self.rest);
        self.old.copy_from_slice(&self.rest);
        self.weave();
    }
    /// Another one of the same cut, for somebody else.
    pub fn twin(&self) -> Drape {
        Drape { vent: self.vent, pattern: self.pattern, cols: self.cols, rows: self.rows, closed: self.closed, pins: self.pins.clone(), rest: self.rest.clone(), bone: self.bone, p: self.rest.clone(), old: self.rest.clone(), stiff: self.stiff, kind: self.kind, mesh: None, idx: self.idx.clone(), verts: self.verts.clone(), colour: self.colour, trim: self.trim, pleats: self.pleats, check: self.check, fresh: true, laid: None, due: 0.0, moved: Mat4::ID, part: self.part }
    }
    /// Far away nobody sees cloth move, so it is not woven anew for every picture.
    pub fn hang(&mut self) {
        if self.laid.is_none() || self.due < 1e6 {
            self.p.copy_from_slice(&self.rest);
            self.weave();
            self.put();
            (self.laid, self.due) = (Some(Mat4::ID), 1e9);
        }
    }
    /// Where the mesh lies, seen from the world.
    pub fn place(&self, bones: &[Mat4; LOOSE]) -> Mat4 {
        self.laid.map_or(Mat4::ID, |l| bones[self.bone] * l)
    }
    /// Takes the points along to where the bone has gone, for they are about to move by themselves again.
    fn loosen(&mut self, bones: &[Mat4; LOOSE]) {
        if self.laid.is_some() && self.due >= 0.0 {
            let t = self.place(bones);
            self.p.iter_mut().for_each(|p| *p = t.point(*p));
            self.old.copy_from_slice(&self.p);
        }
        (self.laid, self.due) = (None, 0.0);
        self.moved = bones[self.bone].inv_rigid();
    }
    /// Goes along with its bone for a picture or two, and keeps the speed it had.
    pub fn wait(&mut self) {
        if self.laid.is_none() {
            (self.laid, self.due) = (Some(self.moved), -1.0);
        }
    }
    fn put(&mut self) {
        match &mut self.mesh {
            Some(m) => m.refill(&self.verts, None),
            None => {
                let mut m = gl::Mesh::new::<Vert>(&[], &[], &STATIC);
                m.refill(&self.verts, Some(&self.idx));
                self.mesh = Some(m);
            }
        }
    }
    /// Lays something on the outside of a cape. `back` is the way out from the wearer.
    pub fn over(&self, p: Vec3, back: Vec3, gap: f32) -> Vec3 {
        // how deep the cape lies under this place: the nearest points as seen from behind, weighed together
        let (mut sum, mut all, mut crest) = (0.0, 0.0, f32::NEG_INFINITY);
        for q in &self.p[self.cols..] {
            let d = *q - p;
            let depth = d.dot(back);
            let aside = (d - back * depth).len();
            if aside < 0.075 && depth.abs() < 0.30 {
                let k = 1.0 - aside / 0.075;
                // A nearby fold still needs clearance when its neighbours
                // lie much farther in. Fade its influence across the lock.
                crest = crest.max(depth - 1.15 * aside);
                sum += depth * k;
                all += k;
            }
        }
        if all < 0.05 { p } else { p + back * ((sum / all).max(crest) + gap).clamp(0.0, 0.16) }
    }
    /// The skirt as it hangs at rest, for finding out what it covers.
    pub fn cover(&self) -> Option<Cover> {
        if self.kind != Kind::Skirt || !self.closed {
            return None;
        }
        let (w, h) = (self.cols, self.rows);
        let hem = |c: usize| { let q = self.rest[(h - 1) * w + c]; q.x.atan2(q.z) };
        let rows = (0..COVER).map(|i| {
            let a = (i as f32 + 0.5) / COVER as f32 * TAU - PI;
            let off = |c: usize| { let d = (hem(c) - a).abs(); d.min(TAU - d) };
            let c = (0..w).min_by(|p, q| off(*p).total_cmp(&off(*q))).unwrap_or(0);
            (0..h).map(|r| { let q = self.rest[r * w + c]; (q.y, q.flat()) }).collect()
        }).collect();
        Some(Cover { rows })
    }
    /// A bound centre vent starts above the tail and follows the fabric
    /// down to the hem. Short shoulder capes do not need an opening.
    pub(super) fn cape_vent(&mut self, hip: f32, radius: f32) {
        let centre = self.cols/2;
        let y = |r:usize| self.rest[r*self.cols+centre].y;
        if y(self.rows-1) > hip+0.12 { return; }
        let start = (1..self.rows).find(|&r|y(r)<=hip+0.19).unwrap_or(self.rows-1);
        self.vent = Some(((start-1)*Self::FINE, radius));
        self.idx = self.indices();
        self.weave();
    }
    pub fn tail_opening(&mut self, radius: f32) {
        // Cut both faces in the rest pose. Keep the same opening while the cloth moves.
        let mut idx = Vec::new();
        for tri in self.indices().chunks_exact(3) {
            let p = (self.verts[tri[0] as usize].pos + self.verts[tri[1] as usize].pos + self.verts[tri[2] as usize].pos) * (1./3.);
            if p.z >= -0.04 || p.x.hypot(p.y - 0.045) > radius + 0.004 { idx.extend_from_slice(tri); }
        }
        self.idx = idx;
    }
    pub fn check(mut self, c: Rgb) -> Drape {
        self.check = Some(c);
        self
    }
    /// The skirt as it hangs just now, for whatever lies on top of it.
    pub fn shell(&self, bones: &[Mat4; LOOSE]) -> Shell {
        let m = &bones[self.bone];
        let (c, up) = (m.point(Vec3::ZERO), m.dir(Vec3::Y));
        let rows = (0..self.rows)
            .map(|r| {
                let row = &self.p[r * self.cols..(r + 1) * self.cols];
                let h = row.iter().map(|p| (*p - c).dot(up)).sum::<f32>() / self.cols as f32;
                (h, row.iter().map(|p| *p - c - up * (*p - c).dot(up)).collect())
            })
            .collect();
        Shell { c, up, rows }
    }
    /// How wide the hem is, for keeping the hands clear of it.
    pub fn width(&self) -> (f32, f32) {
        let last = &self.rest[(self.rows - 1) * self.cols..];
        (last.iter().fold(0.0f32, |a, p| a.max(p.x)), self.rest[self.rest.len() - 1].y)
    }
    const FINE: usize = 4;
    fn grid(&self) -> (usize, usize) {
        let w = if self.closed { self.cols * Self::FINE } else { (self.cols - 1) * Self::FINE + 1 };
        (w, (self.rows - 1) * Self::FINE + 1)
    }
    /// Which rows are cloth and which are trim. They share no corners, so the border stays sharp.
    fn ribbons(&self) -> Vec<(usize, usize, bool)> {
        let h = self.grid().1;
        if self.trim.is_some() {
            vec![(0, h - 3, false), (h - 3, h - 1, true)]
        } else {
            vec![(0, h - 1, false)]
        }
    }
    fn indices(&self) -> Vec<u32> {
        let (w, _) = self.grid();
        let mut o = Vec::new();
        let rows: usize = self.ribbons().iter().map(|r| r.1 - r.0 + 1).sum();
        let n = (w * rows) as u32;
        let last = if self.closed { w } else { w - 1 };
        let mut base = 0;
        for (r0, r1, _) in self.ribbons() {
            let h = r1 - r0 + 1;
            let f = |r: usize, c: usize| ((base + r) * w + c % w) as u32;
            for r in 0..h - 1 {
                let split = self.vent.is_some_and(|(start,_)| r0+r>=start);
                for c in 0..last {
                    if split && (w/2-1..=w/2).contains(&c) {
                        if self.vent.is_some_and(|(start,_)| r0+r == start) {
                            let (a,b) = (f(r,c),f(r,c+1));
                            o.extend([a,a+n,b,b,a+n,b+n]);
                        }
                        continue;
                    }
                    let (a, b, d, e) = (f(r, c), f(r, c + 1), f(r + 1, c), f(r + 1, c + 1));
                    o.extend([a, d, b, b, d, e]);
                    o.extend([a + n, b + n, d + n, b + n, e + n, d + n]);
                }
                if !self.closed {
                    for c in [0, w - 1].into_iter().chain([w/2-1,w/2+1].into_iter().filter(|_|split)) {
                        let (a, b) = (f(r, c), f(r + 1, c));
                        o.extend([a, a + n, b, b, a + n, b + n]);
                    }
                }
            }
            base += h;
        }
        for c in 0..last {
            if self.vent.is_some() && (w/2-1..=w/2).contains(&c) { continue; }
            let (a, b) = (((base - 1) * w + c) as u32, ((base - 1) * w + (c + 1) % w) as u32);
            o.extend([a, a + n, b, b, a + n, b + n]);
        }
        o
    }
    /// Whoever wears it is somewhere else all of a sudden, and nothing may show: every thread comes along.
    pub fn carried(&mut self, c: &Carry) {
        // what was woven just now is laid along with its bone, which has been moved already
        self.wait();
        self.p.iter_mut().chain(&mut self.old).for_each(|p| *p = c.point(*p));
    }
    pub fn step(&mut self, dt: f32, bones: &[Mat4; LOOSE], solid: &[Limb], wind: Vec3, floor: f32, under: Option<&Shell>, pack: Option<Pack>) {
        self.simulate(dt,bones,solid,wind,floor,under,pack);
        self.weave();
        self.put();
    }
    fn simulate(&mut self, dt: f32, bones: &[Mat4; LOOSE], solid: &[Limb], wind: Vec3, floor: f32, under: Option<&Shell>, pack: Option<Pack>) {
        self.loosen(bones);
        let m = &bones[self.bone];
        let (w, h) = (self.cols, self.rows);
        let far = self.p[0] - m.point(self.pins[0]);
        if self.fresh || far.len() > 1.5 {
            self.fresh = false;
            for (p, r) in self.p.iter_mut().zip(&self.rest) {
                *p = m.point(*r);
            }
            self.old.copy_from_slice(&self.p);
        }
        // Carry most of the short garment with the moving pelvis. Move both
        // samples equally, so this translation does not become extra velocity.
        let short = self.kind == Kind::Skirt && self.pins[0].y - self.rest[(h - 1) * w].y <= 0.33;
        {
            let carry = self.pins.iter().enumerate().fold(Vec3::ZERO, |d, (i, pin)| d + (m.point(*pin) - self.p[i])) * ((if short { 0.94 } else { 0.84 }) / w as f32);
            for i in w..self.p.len() {
                self.p[i] += carry;
                self.old[i] += carry;
            }
        }
        let steps = (dt / 0.0085).ceil().clamp(1.0, 5.0) as usize;
        let sd = (dt / steps as f32).min(0.012);
        let centre = m.point(Vec3::ZERO);
        let up = m.dir(Vec3::Y);
        let drag = match self.kind { Kind::Scarf => 2.1, Kind::Cape => 1.45, Kind::Skirt => 1.05 };
        let lifted = [solid[0], solid[3]].map(|s| (s, ease(0.90, 0.60, (s.a - s.b).norm().dot(up))));
        for _ in 0..steps {
            for i in w..w * h {
                let r = i / w;
                let v = (self.p[i] - self.old[i]) * (1.0 - 8.2 * sd);
                let v = if v.len() > 0.09 { v * (0.09 / v.len()) } else { v };
                self.old[i] = self.p[i];
                let home = m.point(self.rest[i]);
                // cloth has a will of its own near where it is sewn
                let will = self.stiff * (1.0 - 0.72 * (r as f32 / h as f32));
                self.p[i] = self.p[i] + v + (v3(0., -9.0, 0.) + wind * (drag * ease(0., 0.75, r as f32 / (h - 1) as f32))) * (sd * sd) + (home - self.p[i]) * (will * 18.0 * sd * sd).min(0.5);
            }
            for c in 0..w {
                self.p[c] = m.point(self.pins[c]);
                self.old[c] = self.p[c];
            }
            for it in 0..3 {
                for r in 1..h {
                    for c in 0..w {
                        let i = r * w + c;
                        let len = (self.rest[i] - self.rest[i - w]).len();
                        let d = self.p[i] - self.p[i - w];
                        let l = d.len().max(1e-5);
                        // threads down never grow, the one above holds
                        let k = if r == 1 { 1.0 } else { 0.72 };
                        let e = d * ((l - len) / l);
                        self.p[i] -= e * k;
                        if r > 1 {
                            self.p[i - w] += e * (1.0 - k);
                        }
                    }
                    let last = if self.closed { w } else { w - 1 };
                    for c in 0..last {
                        let (i, j) = (r * w + c, r * w + (c + 1) % w);
                        let len = (self.rest[i] - self.rest[j]).len();
                        let d = self.p[j] - self.p[i];
                        let l = d.len().max(1e-5);
                        // sideways it folds freely but stretches no more than a hand's width
                        let want = l.clamp(len * 0.80, len * (1.10 + 0.20 * r as f32 / h as f32));
                        let e = d * ((l - want) / l * 0.5);
                        self.p[i] += e;
                        self.p[j] -= e;
                    }
                }
                for i in w..w * h {
                    let mut p = self.p[i];
                    if self.kind == Kind::Skirt {
                        // each column keeps its own direction from the hips and lies outside the leg that reaches farthest there
                        let home = m.point(self.rest[i]);
                        if short {
                            let length = self.pins[i % w].y - self.rest[i].y;
                            let row = self.rest[i - w].y - self.rest[i].y;
                            p = limit_fold(p, self.p[i - w], home, up, length, row);
                        }
                        let axis = centre + up * (p - centre).dot(up);
                        let to = home - (centre + up * (home - centre).dot(up));
                        let to = to.norm();
                        let mut q = p - axis;
                        let side = q - to * q.dot(to);
                        let r = q.dot(to).max(0.03);
                        q = to * r + side * 0.6;
                        p = axis + q;
                        let mut reach = r;
                        // The fitted yoke already follows the sculpted waist. A round
                        // pelvis proxy here used to force it away from the stomach.
                        let free = ease(0.075, -0.035, self.rest[i].y);
                        // Keep the valleys between pleats outside the moving seat.
                        let row = (i / w) as f32 / (h - 1) as f32;
                        let back = ease(0.0, 0.6, -self.rest[i].z / self.rest[i].flat().max(0.001));
                        let gap = 0.008 + 0.006 * row
                            + self.pleats * (1.0 + back) * ease(0.0, 0.55, row);
                        for s in &solid[..6] {
                            reach = reach.max(exit(axis + side * 0.6, to, s, gap));
                        }
                        p += to * (reach - r);
                        p = home.lerp(p, free);
                        if let Some(inner) = under {
                            p = p.lerp(inner.push(p, 0.009 + self.pleats), free);
                        }
                        // the yoke keeps its fit until a thigh comes up under it
                        if free < 1.0 {
                            for (s, k) in lifted {
                                if k > 0.0 {
                                    let now = (p - axis).dot(to);
                                    p += to * ((exit(axis, to, &s, 0.012) - now).max(0.0) * k);
                                }
                            }
                        }
                    } else if self.kind == Kind::Scarf {
                        let front = m.dir(v3(0.,0.,1.));
                        let home = m.point(self.rest[i]);
                        let t = (i/w) as f32 / (h-1) as f32;
                        let free = ease(0.32, 0.84, t);
                        p = home.lerp(p, 0.2 + 0.8*free);
                        if let Some(inner) = under { p = inner.push(p, 0.016); }
                        for arm in [8, 9, 11, 12] {
                            p = solid[arm].push(p, 0.012);
                        }
                        p += front * ((home-p).dot(front) - 0.006*free).max(0.0);
                    } else {
                        let mut held = 0.0;
                        if let Some(k) = pack {
                            (p, held) = k.press(p, solid);
                        }
                        if held < 0.5 {
                            for s in solid {
                                p = s.push(p, 0.018);
                            }
                            if let Some(u) = under {
                                p = u.push(p, 0.035);
                            }
                        } else {
                            // it does not slide about under there, and lies on the skirt and not in it
                            if let (Some(u), Some(k)) = (under, pack) {
                                let out = (u.push(p, 0.014) - p).dot(k.back);
                                p += k.back * out.max(0.0);
                            }
                            self.old[i] = self.old[i].lerp(p, 0.4 * held);
                        }
                    }
                    if self.kind == Kind::Cape && it == 2 {
                        p = clear_arms(p, m, solid, 0.023);
                    }
                    p.y = p.y.max(floor + 0.02);
                    self.p[i] = p;
                }

            }
        }
    }
    /// Follows the bone without moving on its own, for people far away.
    pub fn settle(&mut self, dt: f32, bones: &[Mat4; LOOSE], solid: impl Fn() -> Vec<Limb>) {
        self.due -= dt;
        // a dozen times a second is enough for somebody across the street, and in between it goes along
        if self.laid.is_some() && (0.0..1e6).contains(&self.due) {
            return;
        }
        self.due = 0.075 + 0.0003 * (self.cols * self.rows % 40) as f32;
        let m = &bones[self.bone];
        for (p, r) in self.p.iter_mut().zip(&self.rest) {
            *p = m.point(*r);
        }
        if self.kind == Kind::Skirt {
            // no weight and no wind, but the knees still go in front
            let solid = solid();
            let (centre, up) = (m.point(Vec3::ZERO), m.dir(Vec3::Y));
            for p in &mut self.p[self.cols * 2..] {
                let axis = centre + up * (*p - centre).dot(up);
                let r = *p - axis;
                let to = r.norm();
                let reach = [0, 1, 3, 4].iter().fold(r.len(), |a, &i| a.max(exit(axis, to, &solid[i], 0.012)));
                *p = axis + to * reach;
            }
        }
        if self.kind == Kind::Cape {
            let solid = solid();
            for p in &mut self.p[self.cols..] {
                *p = clear_arms(*p, m, &solid, 0.023);
            }
        }
        self.old.copy_from_slice(&self.p);
        self.weave();
        self.put();
        self.laid = Some(bones[self.bone].inv_rigid());
    }
    /// Draws smooth cloth between the points.
    fn weave(&mut self) {
        let (w, h) = self.grid();
        let k = Self::FINE;
        let (cw, ch) = (self.cols as i32, self.rows as i32);
        let at = |c: i32, r: i32| {
            let c = if self.closed { c.rem_euclid(cw) } else { c.clamp(0, cw - 1) };
            self.p[(r.clamp(0, ch - 1) * cw + c) as usize]
        };
        // how much each of four points in a row weighs, for every step between the middle two
        let weigh: [[f32; 4]; Self::FINE] = std::array::from_fn(|i| {
            let t = i as f32 / k as f32;
            let (t2, t3) = (t * t, t * t * t);
            [(2.0 * t2 - t - t3) * 0.5, (2.0 - 5.0 * t2 + 3.0 * t3) * 0.5, (t + 4.0 * t2 - 3.0 * t3) * 0.5, (t3 - t2) * 0.5]
        });
        let mix = |q: [Vec3; 4], w: &[f32; 4]| q[0] * w[0] + q[1] * w[1] + q[2] * w[2] + q[3] * w[3];
        // first across, in the rows there are, and then down between them
        let mut row = vec![Vec3::ZERO; w * self.rows];
        for r in 0..ch {
            for c in 0..w {
                let c0 = (c / k) as i32;
                row[r as usize * w + c] = if c % k == 0 { at(c0, r) } else { mix([at(c0 - 1, r), at(c0, r), at(c0 + 1, r), at(c0 + 2, r)], &weigh[c % k]) };
            }
        }
        let mut g = vec![Vec3::ZERO; w * h];
        for r in 0..h {
            let line = |d: i32| &row[((r / k) as i32 + d).clamp(0, ch - 1) as usize * w..][..w];
            let out = &mut g[r * w..][..w];
            if r % k == 0 {
                out.copy_from_slice(line(0));
                continue;
            }
            let (a, b, c, d, w4) = (line(-1), line(0), line(1), line(2), &weigh[r % k]);
            for (i, o) in out.iter_mut().enumerate() {
                *o = mix([a[i], b[i], c[i], d[i]], w4);
            }
        }
        let normal = |g: &[Vec3], r: usize, c: usize| {
            let (l, q) = if self.closed { ((c + w - 1) % w, (c + 1) % w) } else { (c.saturating_sub(1), (c + 1).min(w - 1)) };
            let (u, d) = (r.saturating_sub(1), (r + 1).min(h - 1));
            (g[d * w + c] - g[u * w + c]).cross(g[r * w + q] - g[r * w + l]).norm()
        };
        if self.pleats > 0.0 {
            let n: Vec<Vec3> = (0..w * h).map(|i| normal(&g, i / w, i % w)).collect();
            for r in 0..h {
                let t = r as f32 / (h - 1) as f32;
                for c in 0..w {
                    let s = ((c % k) as f32 / k as f32 * TAU).cos();
                    g[r * w + c] += n[r * w + c] * (s * self.pleats * ease(0.0, 0.5, t));
                }
            }
        }
        if let Some((start,radius)) = self.vent {
            // Spread the two edges along the moving row, in world or bone
            // space. Keep the outside edges and the shoulder pins fixed.
            let mid = w/2;
            for r in start+1..h {
                let row = &mut g[r*w..][..w];
                let axis = (row[w-1]-row[0]).norm();
                let open = ease(0., 1.6*k as f32, (r-start) as f32);
                let width = radius * open * lerp(1.,0.58,ease(0.65,1.,r as f32/h as f32));
                for j in 1..mid {
                    let shift = axis * (width * (mid-j) as f32 / mid as f32);
                    row[mid-j] -= shift;
                    row[mid+j] += shift;
                }
            }
        }
        let mut front = Vec::with_capacity((h + 1) * w * 2);
        let mut back = Vec::with_capacity((h + 1) * w);
        for (r0, r1, trim) in self.ribbons() {
            let col = if trim { self.trim.unwrap_or(self.colour) } else { self.colour };
            let part = self.part + if trim { 9 } else { 0 };
            for r in r0..=r1 {
                for c in 0..w {
                    let n = normal(&g, r, c);
                    // the bottom of a fold lies in its own shade
                    let deep = if self.pleats > 0.006 && (c + k / 2) % k == 0 { 1.0 - 0.30 * ease(0.02, 0.3, r as f32 / h as f32) } else { 1.0 };
                    let col = match self.check.filter(|_| !trim) {
                        // broad stripes both ways, darkest where they cross
                        Some(o) => col.mix(o, 0.42 * ((c / 4 % 3 == 0) as u32 as f32) + 0.42 * ((r % 7 < 2) as u32 as f32)),
                        None => col,
                    }
                    .lit(deep);
                    let mut point = g[r*w+c];
                    let col = if let Some(pattern) = self.pattern {
                        let across = if self.closed {w} else {w-1};
                        let stitch = pattern.sample((2.*c as f32/across as f32-1.).abs(),1.-r as f32/(h-1) as f32);
                        point += n*stitch.relief;
                        stitch.dye(col, if trim {0.26}else{0.95})
                    } else {col};
                    let bound = self.vent.is_some_and(|(start,_)| r>=start && c.abs_diff(w/2)==1);
                    let col = if bound { self.trim.unwrap_or(self.colour.lit(1.35)) } else { col };
                    let mut outer = vert(point, n, col, mat::CLOTH, part);
                    if !trim && self.trim.is_some() && self.kind != Kind::Scarf {
                        // Distance to the hem and centre fold in panel space. Mirroring
                        // about the centre avoids a UV discontinuity on closed skirts.
                        let across = if self.closed { w } else { w-1 };
                        let u = (c as f32 / across as f32 - 0.5).abs();
                        let drop = (h-3-r) as f32 / (h-1) as f32;
                        outer.at = on(u*16., drop*16., if self.closed { 32. } else { 64. });
                    }
                    front.push(outer);
                    back.push(vert(point - n * 0.005, -n, col.lit(0.80), mat::CLOTH, part));
                }
            }
        }
        front.extend(back);
        self.verts = front;
    }
}
/// How far out along `d` from `o` one has to go to leave a rod.
fn exit(o: Vec3, d: Vec3, s: &Limb, gap: f32) -> f32 {
    let mut best = 0.0f32;
    // the rod as a few balls: cheap, and smooth enough for cloth
    for i in 0..=6 {
        let t = i as f32 / 6.0;
        let (c, r) = (s.a.lerp(s.b, t), lerp(s.r0, s.r1, t) + gap);
        let q = c - o;
        let k = q.dot(d);
        let h = r * r - (q.dot(q) - k * k);
        if h > 0.0 {
            best = best.max(k + h.sqrt());
        }
    }
    best
}

/// What hair lies on: the back in its clothes, and a cape over that.
pub struct Back<'a> {
    pub body: &'a Body,
    pub solid: &'a [Limb],
    pub chest: Mat4,
    pub hips: Mat4,
    pub capes: Vec<&'a Drape>,
}
impl Back<'_> {
    /// Clothes and half a lock of hair lie between the skin and the middle of the lock.
    const THICK: f32 = 0.027;
    fn lay(&self, p: Vec3) -> Vec3 {
        let at = &self.body.at;
        let up = v3(0., at.chest, 0.);
        let q = self.chest.inv_rigid().point(p) + up;
        let mut p = if q.y > at.chest {
            self.chest.point(self.body.off_back(q, Self::THICK) - up)
        } else {
            let up = v3(0., at.hip.y, 0.);
            let q = self.hips.inv_rigid().point(p) + up;
            self.hips.point(self.body.off_back(q, Self::THICK) - up)
        };
        if q.z < 0.02 {
            let back = self.chest.dir(v3(0., 0., -1.)).norm();
            for c in &self.capes {
                p = c.over(p, back, 0.034);
            }
        }
        p
    }
}
/// Strings of points that carry long hair.
pub struct Strands {
    rest: Vec<Vec<Vec3>>,
    p: Vec<Vec<Vec3>>,
    old: Vec<Vec<Vec3>>,
    fresh: bool,
}
impl Strands {
    /// `points` are given where they were sculpted; `head` is where the head was then.
    pub fn new(points: &[Vec<Vec3>], head: &Mat4) -> Strands {
        let rest: Vec<Vec<Vec3>> = points.iter().map(|c| c.iter().map(|p| head.point(*p)).collect()).collect();
        Strands { p: rest.clone(), old: rest.clone(), rest, fresh: true }
    }
    /// The same as for clothes.
    pub fn carried(&mut self, c: &Carry) {
        self.p.iter_mut().chain(&mut self.old).flatten().for_each(|p| *p = c.point(*p));
    }
    /// Moves the hair and gives the matrix for each of its bones.
    pub fn step(&mut self, dt: f32, head: &Mat4, on: &Back, wind: Vec3, out: &mut [Mat4]) {
        let solid = on.solid;
        if self.fresh || self.p.first().is_some_and(|c| (c[0] - head.point(self.rest[0][0])).len() > 1.5) {
            self.fresh = false;
            for (p, r) in self.p.iter_mut().zip(&self.rest) {
                p.iter_mut().zip(r).for_each(|(p, r)| *p = head.point(*r));
            }
            self.old = self.p.clone();
        }
        let steps = (dt / 0.0085).ceil().clamp(1.0, 5.0) as usize;
        let sd = (dt / steps as f32).min(0.012);
        // The shoulder line and spine define the chest plane even when the
        // head turns away from the torso. Guide roots remain in head space.
        let shoulders = solid[10];
        let centre = (shoulders.a + shoulders.b) * 0.5;
        let forward = (shoulders.a - shoulders.b).cross(solid[7].b - solid[7].a).norm();
        for (k, rest) in self.rest.iter().enumerate() {
            let front = rest[0].z > 0.020 && rest.last().unwrap().z > 0.065;
            let (p, old) = (&mut self.p[k], &mut self.old[k]);
            let carry = (head.point(rest[0]) - p[0]) * 0.88;
            for i in 1..rest.len() {
                p[i] += carry;
                old[i] += carry;
            }
            for _ in 0..steps {
                p[0] = head.point(rest[0]);
                for i in 1..rest.len() {
                    let v = (p[i] - old[i]) * (1.0 - 9.4 * sd);
                    let v = if v.len() > 0.08 { v * (0.08 / v.len()) } else { v };
                    old[i] = p[i];
                    let home = head.point(rest[i]);
                    let will = if i == 1 { 70.0 } else { 27.0 / i as f32 };
                    p[i] = p[i] + v + (v3(0., -9.0, 0.) + wind * 1.12) * (sd * sd) + (home - p[i]) * (will * will * sd * sd).min(0.5);
                }
                for _ in 0..2 {
                    for i in 1..rest.len() {
                        let len = (rest[i] - rest[i - 1]).len();
                        let d = p[i] - p[i - 1];
                        p[i] = p[i - 1] + d * (len / d.len().max(1e-5));
                        for (j,s) in solid[6..].iter().enumerate() {
                            // The torso capsule spans the width of the ribs. Its
                            // depth along the spine is considerably smaller.
                            if j == 1 {
                                let mut ribs = *s;
                                ribs.r0 = 0.079;
                                ribs.r1 = 0.086;
                                p[i] = ribs.push(p[i], 0.011);

                            } else {
                                p[i] = s.push(p[i], 0.013);
                            }
                        }
                        // Arm constraints must not push the lock back through the cape.
                        if !front { p[i] = on.lay(p[i]); }
                        if front {
                            let depth = (p[i] - centre).dot(forward);
                            let limit = 0.018 + 0.050 * ease(0., 0.15, rest[0].y - rest[i].y);
                            if depth < limit {
                                let correction = forward * (limit - depth);
                                p[i] += correction;
                                old[i] += correction;
                            }
                        }
                    }
                }
            }
            // each bone sits halfway down its piece and turns with it
            for i in 0..rest.len() - 1 {
                let r = (rest[i + 1] - rest[i]).norm();
                let d = (p[i + 1] - p[i]).norm();
                let was = head.dir(r);
                let q = Quat::between(was, d);
                let turn = Mat4::trs(p[i], q, Vec3::ONE) * Mat4::at(-head.point(rest[i]));
                out[k * (rest.len() - 1) + i] = turn * *head;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swinging_arm_cannot_trap_the_cape_on_its_front() {
        for yaw in [0., 1.4, -2.8] {
            let m = Mat4::trs(v3(3.,1.,-5.), Quat::axis(Vec3::Y, yaw), Vec3::ONE);
            let arm = Limb { a: m.point(v3(0.18,0.1,-0.14)), b: m.point(v3(0.18,-0.2,-0.14)), r0: 0.055, r1: 0.055 };
            let rods = [arm; 13];
            let p = m.point(v3(0.18,0.,-0.105));
            let out = clear_arms(p, &m, &rods, 0.023);
            assert!((out - m.point(v3(0.18,0.,-0.218))).len() < 0.0001);
            assert!((clear_arms(out, &m, &rods, 0.023)-out).len() < 0.0001);
        }
    }

    #[test]
    fn hair_clears_a_raised_fold_in_the_cape() {
        let c = Cut { kind: Kind::Cape, cols: 7, rows: 5, closed: false, bone: CHEST, stiff: 0.2, colour: hex(0xffffff), trim: None, pleats: 0., part: 0 };
        let mut d = Drape::new(c, |x, y| v3((x-0.5)*0.20, y*0.2, -0.10));
        d.p[17].z = -0.18;
        let p = d.over(v3(0., 0.1, -0.12), v3(0.,0.,-1.), 0.034);
        assert!(p.z <= -0.2139);
    }

    #[test]
    fn cloth_clears_the_upper_thigh_at_both_width_limits() {
        for female in [false, true] {
            for thigh_width in [0., 1.] {
                let b = Body::new(super::super::body::Build { female, thigh_width, ..Default::default() });
                let rods = limbs(&b, &[Mat4::ID; LOOSE]);
                for leg in [rods[0], rods[3]] {
                    let radius = lerp(leg.r0, leg.r1, 0.135 / b.at.thigh);
                    assert!(radius >= b.thigh_radius() + 0.0039);
                }
            }
        }
    }

    #[test]
    fn front_guides_stay_over_the_chest_in_wind_and_turns() {
        let b = Body::new(super::super::body::Build::default());
        let rig = Rig::new(b.at);
        let mut pose = [Quat::ID; LOOSE];
        let chain: Vec<Vec3> = (0..5).map(|i| b.skull + v3(0.08,-0.065-i as f32*0.065,0.036+i as f32*0.022)).collect();
        let mut strands = Strands::new(&[chain],&rig.inv[HEAD]);
        let mut out = [Mat4::ID;4];
        for i in 0..120 {
            pose[HEAD] = Quat::axis(Vec3::Y, (i as f32 * 0.07).sin()*0.95);
            let m = rig.solve(&pose, Vec3::ZERO, Mat4::ID);
            let solid = limbs(&b,&m);
            let on = Back { body: &b, solid: &solid, chest: m[CHEST], hips: m[HIPS], capes: Vec::new() };
            strands.step(1./60.,&m[HEAD],&on,v3(2.,0.,-9.),&mut out);
            assert!((strands.p[0][0]-m[HEAD].point(strands.rest[0][0])).len()<0.00001);
            for p in &strands.p[0][1..] { assert!(p.z > 0.0 && p.len().is_finite()); }
        }
    }

    /// Woven in the world, laid along with a bone or hung on it far away: it is always the same cloth in the same place.
    #[test]
    fn cloth_goes_along_with_its_bone_when_it_is_not_woven() {
        let b = Body::new(super::super::body::Build::default());
        let rig = Rig::new(b.at);
        let l = crate::actors::person::Look { outfit: crate::actors::outfit::Outfit::Mage, ..Default::default() };
        let mut skirt = crate::actors::outfit::dress(&b, &l).drapes.into_iter().find(|d| d.kind == Kind::Skirt).unwrap();
        let at = |x: f32, yaw: f32| rig.solve(&[Quat::ID; LOOSE], Vec3::ZERO, Mat4::trs(v3(x, 0., 0.), Quat::axis(Vec3::Y, yaw), Vec3::ONE));
        let home = skirt.verts.clone();
        let (a, z) = (at(40.0, 0.3), at(41.5, 0.9));
        let n = home.len() / 3;
        // just woven where the bone was, and seen a little later
        skirt.laid = Some(a[HIPS].inv_rigid());
        skirt.p = skirt.rest.iter().map(|r| a[HIPS].point(*r)).collect();
        skirt.weave();
        let seen = skirt.place(&z).point(skirt.verts[n].pos);
        assert!((seen - z[HIPS].point(home[n].pos)).len() < 0.001, "{seen:?}");
        // and when it moves by itself again it is where it was seen
        skirt.loosen(&z);
        assert!((skirt.p[5] - z[HIPS].point(skirt.rest[5])).len() < 0.001 && skirt.laid.is_none());
        skirt.weave();
        assert!((skirt.verts[n].pos - seen).len() < 0.002);
        // one that only waits for its turn goes along too, but keeps its points where they were, and with them its speed
        let before = skirt.p.clone();
        skirt.wait();
        let seen = skirt.place(&a).point(skirt.verts[n].pos);
        assert!((seen - a[HIPS].point(home[n].pos)).len() < 0.002, "{seen:?}");
        skirt.wait();
        skirt.loosen(&a);
        assert!(skirt.p == before && skirt.laid.is_none() && skirt.place(&a) == Mat4::ID);
    }

    #[test]
    fn cape_vent_leaves_a_clear_path_through_both_faces() {
        use super::super::{outfit::dress,person::Look};
        let mut look = Look::default();
        look.extra.kin = 3;
        look.wear.chosen = true;
        look.wear.cape = Some(look.main);
        look.wear.cape_cut = 2;
        let b = Body::new(look.build);
        let cape = dress(&b,&look).drapes.into_iter().find(|d| d.kind==Kind::Cape).unwrap();
        let (w,h) = cape.grid();
        let (start,_) = cape.vent.unwrap();
        assert_eq!(cape.idx,cape.twin().indices());
        for tri in cape.idx.chunks_exact(3) {
            assert!(tri.iter().all(|i| (*i as usize)<cape.verts.len()));
            let row = |i:u32| (i as usize % (cape.verts.len()/2))/w;
            if tri.iter().all(|i|row(*i)>start) {
                assert!(tri.iter().all(|i| (*i as usize)%w!=w/2));
            }
        }
        let i=(h/2)*w+w/2;
        assert!((cape.verts[i-1].pos-cape.verts[i+1].pos).len()>0.16);
    }

    #[test]
    fn fitted_layers_stay_attached_in_turns_and_gusts() {
        use super::super::{body::RACES, outfit::dress, person::{Look,Wear}};
        for race in RACES {
            for female in [false,true] {
                let mut look = Look::default();
                look.build.female = female;
                look.build.race = race;
                look.build.muscle = if female {0.1} else {1.};
                look.build.hips = if female {1.} else {0.};
                look.build.calf_width = 1.;
                look.build.thigh_width = 1.;
                look.wear = Wear { chosen:true, own:2, top:35, bottom:11, jacket:3,
                    cape:Some(look.main), scarf:Some(look.main), cape_cut:2, scarf_cut:2, ..Wear::default() };
                let look = look.whole();
                let b = Body::new(look.build);
                let rig = Rig::new(b.at);
                let mut dressed = dress(&b,&look);
                assert!(dressed.drapes.len()>=4);
                for frame in 0..12 {
                    let t = frame as f32 * 0.21;
                    let mut pose = [Quat::ID;LOOSE];
                    pose[ARM_L] = Quat::axis(v3(1.,0.,0.),0.8*t.sin());
                    pose[LEG_R] = Quat::axis(v3(1.,0.,0.),0.72*t.sin());
                    let bones = rig.solve(&pose, Vec3::ZERO, Mat4::trs(Vec3::ZERO,Quat::axis(Vec3::Y,t),Vec3::ONE));
                    let rods = limbs(&b,&bones);
                    for f in [0.2,0.3,0.4,0.5,0.6] {
                        assert!(lerp(rods[1].r0, rods[1].r1, f) >= b.leg_reach(b.at.thigh+f*b.at.shin)+0.0039);
                    }
                    let wind = v3([0.,3.,12.,-7.][frame/3],0.,0.);
                    for d in &mut dressed.drapes {
                        d.simulate(1./30.,&bones,&rods,wind,0.,None,None);
                        for (i,p) in d.pins.iter().enumerate() {
                            assert!((d.p[i]-bones[d.bone].point(*p)).len()<0.0001);
                        }
                        assert!(d.p[d.cols..].iter().all(|p|p.y>=0.019 && p.len()<3.));
                    }
                }
            }
        }
    }

    #[test]
    fn short_hem_does_not_invert_when_the_hips_turn() {
        for up in [Vec3::Y, v3(0.6, 0.8, 0.), -Vec3::Y] {
            let home = v3(2., 3., 1.);
            let above = home + up * 0.03;
            let p = limit_fold(home + up * 0.12, above, home, up, 0.22, 0.03);
            assert!((p - above).dot(up) < -0.014);
            assert!((p - home).dot(up) <= 0.024);
            assert_eq!(limit_fold(home, above, home, up, 0.22, 0.03), home);
        }
    }
}
