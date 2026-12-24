//! The shapes of the creatures, one after the other.

use super::clay::*;
use ink::mesh::mat;
use ink::sculpt::*;
use ink::*;

/// A piece of the old model.
pub struct Piece {
    pub n: usize,
    pub bone: usize,
    pub tint: u16,
    pub colour: Rgb,
    pub glow: f32,
    pub cloth: u8,
    pub lo: Vec3,
    pub hi: Vec3,
}
/// What a sculptor needs to know about the model it replaces.
pub struct Frame<'a> {
    pub names: &'a [String],
    pub world: &'a [Vec3],
    pub pieces: &'a [Piece],
}
impl Frame<'_> {
    pub fn id(&self, n: &str) -> usize {
        self.names.iter().position(|k| k == n).unwrap_or_else(|| panic!("no bone called {n}"))
    }
    pub fn at(&self, n: &str) -> Vec3 {
        self.world[self.id(n)]
    }
}
/// The new skins, and which pieces of the old model stay.
pub struct Creature {
    pub clay: Vec<Clay>,
    pub keep: Box<dyn Fn(u32) -> bool>,
    /// Pieces of cloth or skin that are divided finely and bulge between their edges.
    pub puff: Box<dyn Fn(u32) -> bool>,
}
pub fn shape(name: &str, f: &Frame) -> Option<Creature> {
    let none = |clay| Some(Creature { clay, keep: Box::new(|_| false), puff: Box::new(|_| false) });
    match name {
        "wolf" => none(beast(f, &WOLF)),
        "fox" => none(beast(f, &FOX)),
        "deer" => none(beast(f, &DEER)),
        "hare" => none(beast(f, &HARE)),
        "boar" => none(beast(f, &BOAR)),
        "horse" => Some(Creature { clay: beast(f, &HORSE), keep: Box::new(|k| (45..=54).contains(&k) || (56..=59).contains(&k)), puff: Box::new(|_| false) }),
        _ => super::monsters::shape(name, f),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Foot {
    Paw,
    Hoof,
}
#[derive(Clone, Copy, PartialEq)]
enum Ear {
    Point,
    Long,
    Leaf,
}
/// Proportions of someone on four legs. Lengths in metres.
struct Beast {
    name: &'static str,
    /// Half width, half height, half length.
    chest: Vec3,
    ribs: Vec3,
    loin: [f32; 2],
    rump: Vec3,
    neck: [f32; 2],
    /// How large the head is, and how long and thick the muzzle at both ends.
    head: f32,
    muzzle: [f32; 3],
    /// Radius at shoulder, elbow, wrist and pastern.
    leg: [f32; 4],
    foot: Foot,
    foot_size: f32,
    ear: (Ear, f32, f32),
    step: f32,
    /// Rows in the model's own palette: coat, pale parts, dark parts.
    coat: u16,
    pale: u16,
    dark: u16,
    eye: u32,
    /// How large the tufts of fur are.
    fur: f32,
}
const WOLF: Beast = Beast { name: "wolf", chest: v3(0.200, 0.265, 0.27), ribs: v3(0.190, 0.225, 0.36), loin: [0.150, 0.170], rump: v3(0.170, 0.200, 0.24), neck: [0.185, 0.150], head: 1.16, muzzle: [0.165, 0.092, 0.058], leg: [0.088, 0.058, 0.040, 0.038], foot: Foot::Paw, foot_size: 1.0, ear: (Ear::Point, 0.23, 0.066), step: 0.0151, coat: 0, pale: 15, dark: 28, eye: 0x59d8ff, fur: 1.0 };
const FOX: Beast = Beast { name: "fox", chest: v3(0.118, 0.150, 0.20), ribs: v3(0.108, 0.125, 0.28), loin: [0.088, 0.098], rump: v3(0.100, 0.118, 0.17), neck: [0.100, 0.082], head: 0.95, muzzle: [0.165, 0.070, 0.030], leg: [0.052, 0.034, 0.024, 0.024], foot: Foot::Paw, foot_size: 0.64, ear: (Ear::Point, 0.24, 0.066), step: 0.0106, coat: 1, pale: 20, dark: 33, eye: 0xd98a2e, fur: 0.75 };
const DEER: Beast = Beast { name: "deer", chest: v3(0.165, 0.215, 0.25), ribs: v3(0.170, 0.200, 0.36), loin: [0.135, 0.150], rump: v3(0.158, 0.185, 0.23), neck: [0.125, 0.078], head: 0.90, muzzle: [0.200, 0.078, 0.052], leg: [0.082, 0.044, 0.028, 0.026], foot: Foot::Hoof, foot_size: 0.80, ear: (Ear::Leaf, 0.21, 0.052), step: 0.0134, coat: 0, pale: 20, dark: 34, eye: 0x3a2230, fur: 0.0 };
const HARE: Beast = Beast { name: "hare", chest: v3(0.080, 0.092, 0.115), ribs: v3(0.092, 0.105, 0.17), loin: [0.090, 0.100], rump: v3(0.108, 0.125, 0.135), neck: [0.066, 0.062], head: 0.80, muzzle: [0.055, 0.070, 0.050], leg: [0.040, 0.026, 0.019, 0.019], foot: Foot::Paw, foot_size: 0.48, ear: (Ear::Long, 0.37, 0.042), step: 0.0076, coat: 0, pale: 20, dark: 36, eye: 0x4a2a30, fur: 0.45 };
const BOAR: Beast = Beast { name: "boar", chest: v3(0.262, 0.335, 0.31), ribs: v3(0.255, 0.275, 0.38), loin: [0.215, 0.215], rump: v3(0.215, 0.240, 0.24), neck: [0.250, 0.215], head: 1.36, muzzle: [0.215, 0.125, 0.080], leg: [0.105, 0.062, 0.042, 0.040], foot: Foot::Hoof, foot_size: 0.95, ear: (Ear::Leaf, 0.17, 0.062), step: 0.0162, coat: 0, pale: 13, dark: 24, eye: 0xc8452e, fur: 0.9 };
const HORSE: Beast = Beast { name: "horse", chest: v3(0.225, 0.285, 0.31), ribs: v3(0.240, 0.265, 0.44), loin: [0.215, 0.225], rump: v3(0.225, 0.265, 0.30), neck: [0.185, 0.112], head: 1.10, muzzle: [0.365, 0.100, 0.076], leg: [0.115, 0.066, 0.042, 0.040], foot: Foot::Hoof, foot_size: 1.25, ear: (Ear::Leaf, 0.20, 0.046), step: 0.0185, coat: 10, pale: 0, dark: 51, eye: 0x3a2028, fur: 0.0 };

fn beast(f: &Frame, b: &'static Beast) -> Vec<Clay> {
    let is = |n: &str| b.name == n;
    let (body, rear, front, neck, head, jaw) = (f.id("body"), f.id("rear"), f.id("front"), f.id("neck"), f.id("head"), f.id("jaw"));
    let yb = f.at("body").y;
    let (fl, bl) = (f.at("FL"), f.at("BL"));
    let (kf, kb) = (f.at("FL2").y, f.at("BL2").y);
    let (zf, zr) = (fl.z, bl.z);
    let u = yb / 0.95;
    let (np, hp) = (f.at("neck"), f.at("head"));
    let h = b.head;
    let up = |y: f32| v3(0., y, 0.);
    let soft = 0.16 * u;
    // colours
    let (coat, pale, dark) = (b.coat, b.pale, b.dark);
    let name = b.name;
    let ml = b.muzzle[0];
    let hoof = b.foot == Foot::Hoof;
    let ribs_z = lerp(zf, zr, 0.40);
    let painter = move |s: &Spot| {
        let q = (s.p - hp) * (1.0 / h);
        let d = row(coat);
        let on_head = s.bone == head || s.bone == jaw;
        let on_leg = s.p.y < kb.max(kf) * 1.02 && !on_head;
        let under = if on_leg { 0.0 } else { 1.0 } * ease(0.05, -0.55, s.n.y) * ease(yb + 0.02 * u, yb - 0.16 * u, s.p.y);
        match name {
            "wolf" | "fox" => {
                let mut t = under;
                if on_head {
                    // white cheeks and the sides of the muzzle, dark along its back
                    t = ease(0.03, -0.03, q.y - 0.10 * q.x.abs() - 0.02) * ease(0.02, 0.09, q.z);
                    t = t.max(bump(q.y, 0.115, 0.018) * bump(q.x.abs(), 0.062, 0.022) * ease(0.08, 0.13, q.z) * 0.9);
                } else {
                    t = t.max(ease(0.10, 0.60, s.n.z) * ease(zf + 0.02, zf + 0.12 * u, s.p.z) * ease(np.y + 0.30 * u, np.y, s.p.y));
                }
                if on_leg && name == "wolf" {
                    t = t.max(ease(0.22, 0.12, s.p.y));
                }
                let d = d.to(pale, t);
                if on_leg && name == "fox" {
                    return row(coat).to(dark, ease(kf * 0.80, kf * 0.45, s.p.y));
                }
                // a darker saddle over the back
                let back = ease(0.35, 0.9, s.n.y) * ease(yb, yb + 0.15 * u, s.p.y) * if on_head { 0.0 } else { 1.0 };
                d.lit(1.0 - if name == "wolf" { 0.22 } else { 0.10 } * back)
            }
            "deer" => {
                let mut t = under;
                if on_head {
                    t = ease(0.0, -0.04, q.y + 0.10 * q.z - 0.012) * 0.9;
                    t = t.max(bump(q.y, 0.062, 0.050) * bump(q.x.abs(), 0.108, 0.030) * ease(0.02, 0.07, q.z) * 0.55);
                } else if s.bone == neck {
                    t = t.max(ease(0.35, 0.85, s.n.z) * 0.8);
                }
                // white spots along the flanks
                if !on_head && !on_leg && s.n.y.abs() < 0.85 && s.p.z < zf {
                    let g = v3(s.p.z * 7.0, (s.p.y - yb) * 8.0, 0.0);
                    let id = v3(g.x.floor(), g.y.floor(), 0.0);
                    let r = |a: f32| ((id.x * 12.9 + id.y * 78.2 + a).sin() * 43758.5).fract().abs();
                    let c = v3(id.x + 0.30 + 0.4 * r(1.0), id.y + 0.30 + 0.4 * r(7.0), 0.0);
                    if s.p.y > yb - 0.02 && r(3.0) > 0.25 {
                        t = t.max(ease(0.24, 0.17, (g - c).len()));
                    }
                }
                let d = d.to(pale, t);
                if on_leg { d.lit(lerp(0.80, 1.0, ease(0.10, kf, s.p.y))) } else { d }
            }
            "horse" => {
                // a blaze down the face, and socks
                let t = if on_head { bump(q.x, 0.0, 0.030) * ease(0.02, 0.06, q.y + 0.35 * q.z - 0.02) } else { ease(kf * 0.52, kf * 0.42, s.p.y) * if on_leg && s.p.x * s.p.z > 0.0 { 1.0 } else { 0.0 } };
                if t > 0.02 {
                    let mut w = flat(0xf3e6d2);
                    w.lit = 1.0;
                    return if t > 0.5 { w } else { d };
                }
                if on_head {
                    return d.to(dark, ease(ml * 0.72, ml * 1.05, q.z - 0.10) * 0.75);
                }
                d.to(dark, ease(kf * 0.75, kf * 0.30, s.p.y) * 0.65)
            }
            "boar" => {
                let t = if on_head { ease(0.12, 0.42, q.z) * 0.8 } else { under * 0.7 };
                if on_leg { d.to(dark, ease(kf, kf * 0.4, s.p.y) * 0.7) } else { d.to(pale, t).lit(1.0 - 0.18 * ease(0.4, 0.9, s.n.y)) }
            }
            _ => {
                let t = if on_head { ease(0.0, -0.03, q.y - 0.02) } else { under.max(if on_leg { ease(kf * 0.7, kf * 0.2, s.p.y) } else { 0.0 }) };
                d.to(pale, t)
            }
        }
    };
    let mut c = clay(b.step, mat::FUR, painter);
    c.blend = 0.055 * u;
    // strands follow the back, the legs and the head
    let (xl, zb) = (fl.x, (zf + zr) * 0.5);
    c.weave = Some(Box::new(move |s| {
        if s.p.y < yb * 0.70 && s.p.z < zf + 0.3 * u {
            let z = if s.p.z > zb { zf } else { zr };
            let a = (s.p.x.abs() - xl).atan2(s.p.z - z);
            [a * 0.06, s.p.y]
        } else {
            let a = s.p.x.atan2((s.p.y - yb + 0.10 * u).abs() + 0.02);
            [a * 0.22 * u + 0.35 * (s.p.y - yb), s.p.z - 0.4 * s.p.y]
        }
    }));
    // trunk
    let top = yb + 0.03 * u;
    c.egg(front, v3(0., top - 0.010 * u, zf - 0.06 * u), b.chest, soft);
    c.egg(body, v3(0., top + 0.004 * u, ribs_z), b.ribs, soft);
    c.rod(body, v3(0., top + 0.030 * u, ribs_z - 0.1 * u), v3(0., top + 0.025 * u, zr + 0.10 * u), b.loin[0], b.loin[1], soft);
    c.egg(rear, v3(0., top + 0.015 * u, zr + 0.03 * u), b.rump, soft);
    // withers, a hint of a spine and the breast
    c.rod(front, v3(0., top + b.chest.y * 0.62, zf - 0.02 * u), v3(0., top + b.ribs.y * 0.66, zf - 0.30 * u), 0.085 * u, 0.050 * u, soft);
    c.egg(front, v3(0., top - 0.02 * u, zf + b.chest.z * 0.52), v3(b.chest.x * 0.66, b.chest.y * 0.62, b.chest.z * 0.44), soft);
    // neck: thick below, with a nape
    let throat = v3(0., np.y + 0.02 * u, np.z - 0.02 * u);
    let nape = hp + v3(0., 0.02 * h, -0.05 * h);
    c.rod(neck, throat, throat.lerp(nape, 0.55) + v3(0., 0.01, 0.), b.neck[0], lerp(b.neck[0], b.neck[1], 0.62), soft);
    c.rod(neck, throat.lerp(nape, 0.5), nape, lerp(b.neck[0], b.neck[1], 0.55), b.neck[1], soft * 0.8);
    // legs
    for (s, l) in [(-1.0f32, "R"), (1.0, "L")] {
        let sx = |v: Vec3| v3(v.x * s, v.y, v.z);
        let (a, a2, r, r2) = (f.id(&format!("F{l}")), f.id(&format!("F{l}2")), f.id(&format!("B{l}")), f.id(&format!("B{l}2")));
        let [l0, l1, l2, l3] = b.leg;
        let ground = if hoof { 0.10 * b.foot_size } else { 0.055 * b.foot_size };
        // front: shoulder blade, upper arm, elbow, forearm, wrist
        let x = fl.x;
        c.lean(a, sx(v3(x * 0.80, yb + 0.05 * u, zf - 0.01)), v3(l0 * 0.85, b.chest.y * 0.80, l0 * 1.45), Quat::axis(v3(1., 0., 0.), 0.28), soft);
        let elbow = v3(x, lerp(kf, yb, 0.36), zf - 0.040 * u);
        c.limb(a, &[(sx(v3(x * 0.88, yb - 0.02 * u, zf + 0.04 * u)), l0 * 1.05), (sx(elbow), l1 * 1.22), (sx(v3(x, kf, zf - 0.010 * u)), l1)], soft * 0.6);
        let wrist = v3(x, lerp(ground, kf, 0.40), zf + 0.006 * u);
        c.limb(a2, &[(sx(v3(x, kf, zf - 0.010 * u)), l1), (sx(wrist), l2 * 1.12), (sx(wrist - up(0.035 * u)), l2), (sx(v3(x, ground + 0.02, zf + 0.012 * u)), l3)], 0.05 * u);
        // back: haunch, stifle in front, hock behind
        let x = bl.x;
        c.lean(r, sx(v3(x * 0.78, yb - 0.02 * u, zr + 0.03 * u)), v3(l0 * 1.10, b.rump.y * 1.02, l0 * 1.95), Quat::axis(v3(1., 0., 0.), -0.35), soft);
        let stifle = v3(x, lerp(kb, yb, 0.22), zr + 0.095 * u);
        let hock = v3(x, lerp(ground, kb, 0.50), zr - 0.105 * u);
        c.limb(r, &[(sx(v3(x * 0.88, yb - 0.10 * u, zr + 0.03 * u)), l0 * 1.35), (sx(stifle), l1 * 1.48)], soft * 0.6);
        c.limb(r2, &[(sx(stifle.lerp(hock, 0.15)), l1 * 1.36), (sx(hock.lerp(stifle, 0.30)), l1 * 0.86), (sx(hock), l2 * 1.05), (sx(v3(x, ground + 0.03, zr - 0.055 * u)), l3 * 1.02), (sx(v3(x, ground, zr - 0.035 * u)), l3)], 0.05 * u);
        c.egg(r2, sx(hock + v3(0., 0.012 * u, -0.022 * u)), Vec3::ONE * (l2 * 0.80), 0.03 * u);
        if !hoof {
            for (bone, z, k) in [(a2, zf + 0.02 * u, 1.0), (r2, zr - 0.03 * u, 0.95)] {
                let k = k * b.foot_size * if is("hare") && z < 0.0 { 1.25 } else { 1.0 };
                let long = if is("hare") && z < 0.0 { 1.9 } else { 1.0 };
                c.egg(bone, sx(v3(x, 0.046 * k, z + 0.030 * k)), v3(0.066 * k, 0.046 * k, 0.085 * k * long), 0.05 * k);
                for (i, dx) in [-0.042f32, -0.015, 0.015, 0.042].into_iter().enumerate() {
                    let z = z + (0.100 - if i % 3 == 0 { 0.016 } else { 0.0 }) * k * if long > 1.0 { 1.4 } else { 1.0 };
                    c.egg(bone, sx(v3(x + dx * k, 0.031 * k, z)), v3(0.0215 * k, 0.029 * k, 0.034 * k), 0.012 * k);
                }
            }
        } else if !is("boar") {
            // feathers of hair over the hoof
            for (bone, z) in [(a2, zf + 0.012 * u), (r2, zr - 0.035 * u)] {
                c.egg(bone, sx(v3(x, ground + 0.03, z - 0.012)), v3(l3 * 1.18, 0.038 * b.foot_size, l3 * 1.35), 0.03);
            }
        }
    }
    // head
    let at = move |x: f32, y: f32, z: f32| hp + v3(x, y, z) * h;
    let [ml, m0, m1] = b.muzzle;
    let hs = 0.07 * h;
    c.egg(head, at(0., 0.050, 0.030), v3(0.118, 0.112, 0.135) * h, hs);
    let drop = if is("horse") { 0.34 } else if is("deer") { 0.20 } else if is("boar") { 0.16 } else { 0.14 };
    let nose = at(0., 0.012 - ml * drop, 0.115) + v3(0., 0., ml);
    let bridge = at(0., 0.030, 0.110);
    c.rod(head, bridge, nose, m0, m1, hs * 1.1);
    c.rod(head, bridge + v3(0., m0 * 0.35, 0.), nose + v3(0., m1 * 0.30, -m1), m0 * 0.62, m1 * 0.62, hs * 0.6);
    for s in [-1.0f32, 1.0] {
        // cheek, brow and the bed of the eye
        c.egg(head, at(s * 0.062, 0.000, 0.045), v3(0.066, 0.075, 0.095) * h, hs);
        c.rod(head, at(s * 0.040, 0.112, 0.118), at(s * 0.104, 0.108, 0.060), 0.020 * h, 0.014 * h, hs * 0.5);
        let e = at(s * 0.106, 0.060, 0.108);
        let r = 0.040 * h;
        c.hollow(e, r * 1.2, 0.030 * h, move |p| egg(p, e, Vec3::ONE * r));
        if matches!(b.name, "horse" | "deer") {
            let q = nose + v3(s * m1 * 0.72, m1 * 0.12, m1 * 0.62);
            let r = m1 * 0.22;
            c.hollow(q, r * 2.0, r * 0.7, move |p| egg(p, q, v3(r, r * 1.1, r * 1.5)));
        }
    }
    // tufts of fur: points that lie in the direction the coat grows
    let mut rng = Rng::new(name.len() as u32 * 77 + 5);
    if b.fur > 0.0 {
        let k = b.fur * u.max(0.42);
        if is("wolf") || is("fox") {
            // the ruff around the neck, in rows from the ears to the breast
            let rows = if is("wolf") { 6 } else { 4 };
            for i in 0..rows {
                let t = i as f32 / (rows - 1) as f32;
                let c0 = nape.lerp(throat + v3(0., -0.02 * u, -0.02 * u), t);
                let rr = lerp(b.neck[1], b.neck[0], t) * 0.84;
                let ax = (throat - nape).norm();
                let (e1, e2) = (v3(1., 0., 0.), ax.cross(v3(1., 0., 0.)).norm());
                let n = 13 + i * 2;
                for j in 0..n {
                    let a = (j as f32 + 0.5 * (i % 2) as f32) / n as f32 * TAU;
                    let o = e1 * a.sin() + e2 * a.cos();
                    let len = (0.175 + 0.055 * rng.f() + 0.04 * t) * k;
                    c.horn(if t > 0.75 { front } else { neck }, c0 + o * rr, o * 0.80 + ax * 0.75 + v3(0., -0.20, -0.15), ax * 0.5 + v3(0., -0.9, 0.), len, 0.044 * k, 0.030 * k);
                }
            }
            for s in [-1.0f32, 1.0] {
                // cheeks
                for i in 0..5 {
                    let t = i as f32 / 4.0;
                    c.horn(head, at(s * 0.095, lerp(0.050, -0.055, t), lerp(-0.010, 0.050, t)), v3(s * 0.75, -0.40 - 0.3 * t, -0.65), v3(0., -0.3, -0.2), 0.125 * h, 0.034 * h, 0.026 * h);
                }
                // elbows and haunches
                for i in 0..4 {
                    let t = i as f32 / 3.0;
                    c.horn(f.id(if s > 0.0 { "BL" } else { "BR" }), v3(s * bl.x * 1.05, lerp(yb * 0.92, kb * 1.12, t), zr - lerp(0.12, 0.03, t) * u), v3(s * 0.12, -0.75, -0.7), v3(0., -0.4, 0.), 0.11 * k, 0.028 * k, 0.05 * k);
                    c.horn(f.id(if s > 0.0 { "FL" } else { "FR" }), v3(s * fl.x * 1.02, lerp(yb * 0.90, kf * 1.12, t), zf - lerp(0.09, 0.055, t) * u), v3(s * 0.15, -0.80, -0.55), v3(0., -0.3, 0.), 0.09 * k, 0.024 * k, 0.04 * k);
                }
            }
            // belly
            for i in 0..14 {
                let t = i as f32 / 13.0;
                let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                c.horn(body, v3(s * 0.07 * u, yb - b.ribs.y * lerp(1.02, 0.66, t), lerp(zf - 0.10 * u, zr + 0.16 * u, t)), v3(s * 0.15, -0.8, -0.8), v3(0., 0.1, -0.5), 0.085 * k, 0.026 * k, 0.05 * k);
            }
            // and along the back
            for i in 0..11 {
                let t = i as f32 / 10.0;
                c.horn(if t < 0.35 { front } else { body }, v3(0., top + b.ribs.y * lerp(1.12, 0.78, t), lerp(zf, zr + 0.1 * u, t)), v3(0., 0.38, -1.0), v3(0., -0.3, -0.2), 0.12 * k, 0.034 * k, 0.05 * k);
            }
        }
        if is("boar") {
            // a mane of bristles from the crown of the head to the loins
            for i in 0..34 {
                let t = i as f32 / 33.0;
                let z = lerp(hp.z + 0.02, zr + 0.05, t);
                let (bone, y) = if z > np.z { (neck, lerp(top + b.chest.y * 0.95, hp.y + 0.14 * h, (z - np.z) / (hp.z - np.z))) } else if z > zf - 0.2 { (front, top + b.chest.y * 0.93) } else { (body, top + b.ribs.y * lerp(0.98, 0.84, ease(zf - 0.2, zr, z))) };
                let j = rng.range(-1.0, 1.0);
                c.horn(bone, v3(j * 0.035, y, z), v3(j * 0.35, 0.95, -0.85), v3(0., -0.35, -0.6), lerp(0.20, 0.09, t) * (1.0 + 0.2 * rng.f()), 0.022, 0.026);
            }
            for i in 0..26 {
                let t = i as f32 / 25.0;
                let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                c.horn(body, v3(s * b.ribs.x * 0.95, yb + rng.range(-0.18, 0.12), lerp(zf + 0.05, zr, t)), v3(s * 0.30, -0.35, -0.9), v3(0., -0.4, -0.2), 0.085, 0.024, 0.035);
            }
        }
        if is("hare") {
            for s in [-1.0f32, 1.0] {
                for i in 0..3 {
                    c.horn(head, at(s * 0.085, 0.01 - 0.03 * i as f32, 0.02), v3(s * 0.6, -0.45, -0.6), v3(0., -0.3, 0.), 0.050 * h, 0.022 * h, 0.03 * h);
                }
            }
            for i in 0..7 {
                let a = i as f32 / 7.0 * TAU;
                c.horn(front, v3(a.sin() * 0.030, yb - 0.01 + a.cos() * 0.030, zf + 0.085), v3(a.sin() * 0.4, -0.5, 0.9), v3(0., -0.8, 0.), 0.055, 0.020, 0.025);
            }
        }
    }
    // tail
    let (t0, t1, t2) = (f.at("t0"), f.at("t1"), f.at("t2"));
    let (i0, i1, i2) = (f.id("t0"), f.id("t1"), f.id("t2"));
    match b.name {
        "wolf" | "fox" => {
            let fat = if is("fox") { 0.125 } else { 0.088 };
            let end = t2 + v3(0., 0.0, if is("fox") { -0.30 } else { -0.24 });
            c.limb(i0, &[(t0 + v3(0., -0.03, 0.08), 0.050 * u), (t1, fat * 0.92)], soft * 0.6);
            c.limb(i1, &[(t1, fat * 0.92), (t2, fat)], soft);
            c.limb(i2, &[(t2, fat), (t2.lerp(end, 0.55), fat * 0.74), (end, 0.012)], soft * 0.5);
            for i in 0..44 {
                let t = i as f32 / 43.0;
                let a = i as f32 * 2.399;
                let o = v3(a.sin(), a.cos(), 0.);
                let z = lerp(t0.z - 0.10, end.z + 0.10, t);
                let bone = if z > t1.z { i0 } else if z > t2.z { i1 } else { i2 };
                let y = if z > t1.z { lerp(t0.y, t1.y, (t0.z - z) / (t0.z - t1.z)) } else { t1.y };
                let r = fat * lerp(0.62, 0.90, (t * PI).sin());
                c.horn(bone, v3(o.x * r, y + o.y * r, z), o * 0.42 + v3(0., 0., -1.0), v3(0., -0.1, -0.5), 0.13 * b.fur, 0.030 * b.fur, 0.035);
            }
        }
        "deer" => {
            c.limb(i0, &[(t0 + v3(0., -0.02, 0.05), 0.040), (t2 + v3(0., -0.09, -0.03), 0.030), (t2 + v3(0., -0.16, -0.03), 0.008)], 0.05);
            for i in 0..8 {
                let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                c.horn(i1, t1 + v3(s * 0.018, -0.01 - 0.012 * i as f32, -0.03), v3(s * 0.3, -1.0, -0.5), v3(0., -0.4, 0.2), 0.10, 0.018, 0.02);
            }
        }
        "hare" => {
            c.egg(i0, t0 + v3(0., 0.030, 0.045), v3(0.046, 0.050, 0.048), 0.03);
            for i in 0..16 {
                let d = v3((i as f32 * 2.4).sin(), 1.0 - i as f32 / 8.0 + 0.2, (i as f32 * 2.4).cos() - 0.4).norm();
                c.horn(i0, t0 + v3(0., 0.030, 0.045) + d * 0.036, d + v3(0., 0.2, -0.3), v3(0., -0.2, -0.3), 0.040, 0.014, 0.014);
            }
        }
        "boar" => {
            c.limb(i0, &[(t0, 0.026), (t1 + v3(0., -0.03, 0.), 0.017)], 0.05);
            c.limb(i1, &[(t1 + v3(0., -0.03, 0.), 0.017), (t2 + v3(0.02, -0.08, 0.), 0.013)], 0.02);
            for i in 0..6 {
                let a = i as f32;
                c.horn(i2, t2 + v3(0.02, -0.08, 0.), v3(a.sin() * 0.35, -1.0, a.cos() * 0.35), Vec3::ZERO, 0.10, 0.012, 0.01);
            }
        }
        _ => {
            c.limb(i0, &[(t0 + v3(0., -0.01, 0.06), 0.062), (t0 + v3(0., -0.02, -0.06), 0.045)], 0.06);
        }
    }
    let mut all = vec![c];
    // ears are thin, so they are carved finer and lie on top
    let (kind, tall, wide) = b.ear;
    let ear_paint = move |s: &Spot| {
        // the inside is pink
        let q = s.p - hp;
        let side = v3(q.x.signum() * if kind == Ear::Leaf { 0.25 } else { 0.22 }, 0.0, 1.0).norm();
        let t = ease(0.45, 0.80, s.n.dot(side)) * ease(0.98, 0.80, s.open);
        if t > 0.5 { flat(if matches!(name, "wolf") { 0xc9a9b4 } else { 0xf0b6a8 }) } else if name == "fox" { row(coat).to(dark, ease(hp.y + h * 0.16 + tall * 0.45, hp.y + h * 0.16 + tall * 0.75, s.p.y)) } else { row(coat).lit(0.95) }
    };
    let mut e = clay(b.step * 0.55, mat::FUR, ear_paint);
    e.blend = 0.03;
    for s in [-1.0f32, 1.0] {
        let (a, d) = match kind {
            Ear::Point => (at(s * 0.070, 0.115, 0.005), v3(s * 0.34, 1.0, -0.02)),
            Ear::Long => (at(s * 0.040, 0.130, -0.01), v3(s * 0.26, 1.0, -0.38)),
            Ear::Leaf => (at(s * 0.095, 0.105, -0.015), v3(s * 1.0, if is("horse") { 2.6 } else { 0.55 }, -0.10)),
        };
        let d = d.norm();
        // facing forwards and a little out
        let out = v3(s * 0.40, 0.05, 1.0);
        let out = (out - d * out.dot(d)).norm();
        let side = d.cross(out).norm();
        let shape = move |t: f32| match kind {
            Ear::Point => wide * (1.0 - t).max(0.0).powf(0.78) * (1.0 + 0.35 * t),
            Ear::Long => wide * (0.62 + 0.75 * (t * PI).sin()) * (1.0 - t.powi(5)).max(0.0).sqrt(),
            Ear::Leaf => wide * (0.45 + 0.85 * (t * PI).sin()) * (1.0 - t.powi(3)).max(0.0).sqrt(),
        };
        let flat_ = move |p: Vec3, k: f32, off: f32| {
            let q = p - a;
            let t = q.dot(d) / tall;
            let w = (shape(t.clamp(0.0, 1.0)) * k).max(0.0015);
            let (x, z) = (q.dot(side), q.dot(out) - off);
            let thick = w * 0.62 + 0.002;
            let e = ((x / w).hypot(z / thick) - 1.0) * w.min(thick);
            cut(e * 0.8, ((t - 1.0) * tall).max(-t * tall - 0.03), 0.004)
        };
        let mid = a + d * (tall * 0.5);
        e.lump(head, mid, tall * 0.62, 0.02, move |p| flat_(p, 1.0, 0.0));
        e.hollow(mid, tall * 0.62, 0.006, move |p| flat_(p, 0.80, wide * 0.50));
    }
    all.push(e);
    // the lower jaw is a piece of its own, or it could not open
    let jp = f.at("jaw");
    let end = v3(0., nose.y - m1 * 0.52, nose.z - m1 * 0.45);
    let mut j = clay(b.step * 0.7, mat::FUR, move |s| if s.n.y > 0.55 && s.p.z > jp.z + 0.02 { flat(0xa24a58) } else if name == "horse" { row(coat).to(dark, 0.5) } else { row(pale) });
    j.limb(jaw, &[(jp + v3(0., 0.012, -0.02), m0 * 0.60), (end + v3(0., m1 * 0.18, 0.), m1 * 0.60)], 0.02);
    j.hollow(jp.lerp(end, 0.55) + v3(0., 0.035 * h, 0.), 0.2, 0.012, move |p| {
        let t = ((p.z - jp.z) / (end.z - jp.z)).clamp(-0.2, 1.1);
        lerp(jp.y + 0.022, end.y + m1 * 0.22, t) - p.y
    });
    all.push(j);
    // hard things: nose, claws, hooves
    let mut d = clay(b.step * 0.55, mat::PLAIN, move |s| {
        let hot = s.n.dot(v3(0.25, 0.75, 0.6)) > 0.93;
        if name == "boar" && s.bone == head { row(pale).to(dark, 0.35) } else if hot { row(dark).lit(1.8) } else { row(dark) }
    });
    d.blend = 0.02;
    if is("boar") {
        // a snout like a disc, with two holes
        let q = nose + v3(0., 0.004, m1 * 0.92);
        d.rod(head, q - v3(0., 0., 0.02), q + v3(0., 0.004, 0.012), 0.060, 0.056, 0.01);
        for s in [-1.0f32, 1.0] {
            let c = q + v3(s * 0.024, 0.004, 0.060);
            d.hollow(c, 0.03, 0.006, move |p| egg(p, c, v3(0.011, 0.016, 0.024)));
        }
    } else if !is("horse") {
        let q = nose + v3(0., m1 * 0.55, m1 * 0.72);
        d.egg(head, q, v3(m1 * 0.62, m1 * 0.46, m1 * 0.44), 0.01);
        d.rod(head, q - v3(0., m1 * 0.2, 0.), q - v3(0., m1 * 0.95, m1 * 0.10), m1 * 0.10, m1 * 0.05, 0.01);
    }
    for (s, l) in [(-1.0f32, "R"), (1.0, "L")] {
        for (bone, x, z, k) in [(f.id(&format!("F{l}2")), fl.x, zf + 0.02 * u, 1.0), (f.id(&format!("B{l}2")), bl.x, zr - 0.03 * u, 0.95)] {
            let k = k * b.foot_size;
            if hoof {
                // a cone cut off below, split in two for those that have it
                let (r0, r1, tall) = (0.046 * k, 0.062 * k, 0.095 * k);
                let c0 = v3(s * x, 0.0, z);
                let split = !is("horse");
                d.lump(bone, c0 + v3(0., tall * 0.5, 0.01), 0.11 * k, 0.01, move |p| {
                    let q = p - c0;
                    let t = (q.y / tall).clamp(0.0, 1.0);
                    let r = lerp(r1, r0, t);
                    let e = (q.x.hypot((q.z - 0.018 * k * (1.0 - t)) * 0.86) - r) * 0.86;
                    let e = cut(e, (q.y - tall).max(-q.y - 0.002), 0.010 * k);
                    if split { cut(e, 0.0055 * k * ease(-0.02, 0.03, q.z) - q.x.abs(), 0.004) } else { e }
                });
            } else {
                for dx in [-0.042f32, -0.015, 0.015, 0.042] {
                    d.horn(bone, v3(s * (x + dx * k), 0.030 * k, z + (0.118 - if dx.abs() > 0.03 { 0.016 } else { 0.0 }) * k), v3(0., -0.12, 1.0), v3(0., -0.9, 0.), 0.040 * k, 0.0085 * k, 0.002);
                }
            }
        }
    }
    all.push(d);
    // eyes: large and dark, with light in them
    let glow = is("wolf");
    let iris = b.eye;
    let er = h * if hoof { 0.031 } else { 0.034 };
    let eye = move |s: f32| at(s * if is("hare") { 0.098 } else { 0.090 }, 0.058, 0.104);
    let ahead = |s: f32| v3(s * 0.72, 0.04, 0.70).norm();
    let mut y = clay(0.0042 * h.max(0.6), if glow { mat::GLOW } else { mat::PLAIN }, move |s| {
        let sd = s.p.x.signum();
        let q = s.p - eye(sd);
        let o = ahead(sd);
        let side = v3(o.z, 0., -o.x).norm();
        let (x, v) = (q.dot(side) / er, (q.y - 0.0) / er);
        if (x + 0.30).hypot(v - 0.42) < 0.26 || (x - 0.34).hypot(v + 0.40) < 0.13 {
            flat(0xffffff)
        } else if x.hypot(v * 0.85) < 0.34 {
            flat(0x120a16)
        } else if x.hypot(v * 0.85) < 0.74 {
            flat(iris).lit(lerp(0.62, 1.35, ease(0.5, -0.7, v)))
        } else {
            flat(0x1a1018)
        }
    });
    for s in [-1.0f32, 1.0] {
        let q = Quat::between(v3(0., 0., 1.), ahead(s));
        y.lean(head, eye(s), v3(er * 1.02, er * if is("wolf") { 0.86 } else { 1.08 }, er * 0.80), q, 0.002);
    }
    all.push(y);
    // lids: a dark line over the eye that ends in a point
    let mut lid = clay(0.0046 * h.max(0.6), mat::PLAIN, move |_| row(dark));
    for s in [-1.0f32, 1.0] {
        let o = ahead(s);
        let side = v3(o.z, 0., -o.x).norm() * s;
        let e = eye(s) + o * (er * 0.52);
        let slant = if matches!(b.name, "wolf" | "boar") { 0.42 } else { 0.0 };
        let pts: Vec<(Vec3, f32)> = (0..=6).map(|i| {
            let t = i as f32 / 6.0 * 2.0 - 1.0;
            // from the nose outwards
            (e + side * (t * er * 1.02) + v3(0., er * (0.92 - 0.55 * t * t + slant * t), 0.) - o * (er * 0.42 * t * t), er * lerp(0.10, 0.17, (t + 1.0) * 0.5))
        }).collect();
        lid.limb(head, &pts, 0.004);
        if hoof || is("hare") {
            for i in 0..3 {
                lid.horn(head, pts[6 - i].0, side * 0.9 + v3(0., 0.6, 0.) + o * 0.3, v3(0., 0.5, 0.), er * 0.55, er * 0.10, 0.002);
            }
        }
    }
    all.push(lid);
    // teeth, tusks, antlers and mane
    let mut t = clay(b.step * 0.5, mat::PLAIN, |s| flat(0xf2ead8).lit(if s.open < 0.6 { 0.8 } else { 1.0 }));
    if is("wolf") || is("fox") {
        for s in [-1.0f32, 1.0] {
            t.horn(head, nose + v3(s * m1 * 0.66, -m1 * 0.40, m1 * 0.22), v3(s * 0.12, -1.0, 0.10), v3(0., 0., -0.3), 0.060 * h, 0.012 * h, 0.002);
            for i in 0..4 {
                t.horn(head, nose + v3(s * lerp(m1, m0, i as f32 / 5.0) * 0.48, -m1 * 0.42, -0.035 * h * (i + 1) as f32), v3(0., -1.0, 0.), Vec3::ZERO, 0.026 * h, 0.008 * h, 0.002);
                t.horn(jaw, end + v3(s * lerp(m1, m0, i as f32 / 5.0) * 0.45, m1 * 0.12, -0.035 * h * i as f32), v3(0., 1.0, 0.), Vec3::ZERO, 0.026 * h, 0.007 * h, 0.002);
            }
        }
    }
    if is("boar") {
        for s in [-1.0f32, 1.0] {
            t.horn(head, nose + v3(s * 0.062, -0.030, -0.030), v3(s * 0.9, 0.25, 0.65), v3(-s * 0.9, 2.2, -0.2), 0.21, 0.021, 0.004);
            t.horn(head, nose + v3(s * 0.066, -0.020, -0.105), v3(s * 0.9, 0.35, 0.35), v3(-s * 0.4, 1.8, 0.), 0.12, 0.015, 0.004);
        }
    }
    if is("wolf") || is("fox") || is("boar") {
        all.push(t);
    }
    if is("deer") {
        let mut a = clay(0.0062, mat::PLAIN, move |s| {
            let k = ease(hp.y + 0.35, hp.y + 0.75, s.p.y);
            row(40).lit(lerp(0.80, 1.16, k))
        });
        let grain = |p: Vec3| 0.0011 * (p.y * 240.0 + (p.x * 60.0).sin() * 2.0).sin();
        a.grain = Some(Box::new(grain));
        for s in [-1.0f32, 1.0] {
            // the beam sweeps back and out, then forward; points stand up from it
            let mut p = at(s * 0.050, 0.140, 0.020);
            let mut line = vec![(p, 0.024)];
            for i in 0..9 {
                let t = i as f32 / 8.0;
                let d = v3(s * lerp(0.75, 0.25, t), lerp(0.80, 0.85, t), lerp(-0.62, 0.52, t)).norm();
                p += d * 0.074;
                line.push((p, lerp(0.022, 0.006, t)));
            }
            a.limb(head, &line, 0.01);
            a.egg(head, line[0].0, v3(0.030, 0.014, 0.030), 0.01);
            a.horn(head, line[1].0, v3(s * 0.10, 0.45, 1.0), v3(0., 1.3, 0.), 0.17, 0.014, 0.012);
            a.horn(head, line[3].0, v3(s * 0.30, 0.55, 0.9), v3(0., 1.2, 0.), 0.17, 0.0135, 0.012);
            a.horn(head, line[5].0, v3(s * 0.25, 0.95, 0.45), v3(0., 0.6, 0.), 0.17, 0.012, 0.012);
            a.horn(head, line[7].0, v3(s * 0.75, 0.90, -0.10), v3(-s * 0.4, 0.5, 0.), 0.13, 0.010, 0.012);
        }
        all.push(a);
    }
    if is("horse") {
        // mane, forelock and tail in locks
        let mut m = clay(0.0105, mat::HAIR, |s| row(65).lit(if s.open < 0.7 { 0.75 } else { 1.0 }));
        m.blend = 0.05;
        m.weave = Some(Box::new(|s| [(s.p.z + s.p.x) * 260.0, s.p.y * 6.0]));
        let crest = |t: f32| {
            let c = throat.lerp(nape, t);
            c + v3(0., 0.45, -0.80).norm() * lerp(b.neck[0], b.neck[1], t) * 0.93 + v3(0., 0.03, 0.)
        };
        for i in 0..26 {
            let t = i as f32 / 25.0;
            let p = crest(t);
            let s = if i % 5 == 4 { -1.0 } else { 1.0 };
            let j = rng.range(-1.0, 1.0);
            let bone = if t > 0.85 { head } else { neck };
            m.rod(bone, p, crest((t + 0.06).min(1.0)), 0.034, 0.032, 0.03);
            m.horn(bone, p + v3(s * 0.012, 0.012, 0.), v3(s * 0.95, 0.42, -0.12 + 0.2 * j), v3(-s * 0.20, -2.9, -0.35 + 0.35 * j), 0.40 + 0.07 * j, 0.036, 0.022);
        }
        for i in 0..5 {
            let j = i as f32 - 2.0;
            m.horn(head, at(j * 0.012, 0.150, 0.0), v3(j * 0.22, 0.25, 1.0), v3(j * 0.05, -2.2, 0.35), 0.27 - 0.02 * j.abs(), 0.022, 0.014);
        }
        for i in 0..18 {
            let a = i as f32 * 2.4;
            let r = 0.028 * (i as f32 / 18.0).sqrt();
            let j = rng.range(-1.0, 1.0);
            m.limb(i0, &[(t0 + v3(a.sin() * r, 0.01 + a.cos() * r, -0.03), 0.026), (t1 + v3(a.sin() * r * 1.8, a.cos() * r + 0.02, -0.02), 0.030)], 0.02);
            m.limb(i1, &[(t1 + v3(a.sin() * r * 1.8, a.cos() * r + 0.02, -0.02), 0.030), (t2 + v3(a.sin() * r * 2.6, a.cos() * r, -0.02), 0.032)], 0.02);
            m.horn(i2, t2 + v3(a.sin() * r * 2.6, a.cos() * r, -0.02), v3(a.sin() * 0.14, -1.0, -0.10 + 0.08 * j), v3(-a.sin() * 0.15, 0., 0.25), 0.62 + 0.10 * j, 0.034, 0.02);
        }
        all.push(m);
    }
    all
}
