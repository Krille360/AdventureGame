//! The wardrobe. Every garment is cut from the body's own shape; skirts and capes hang freely.

use super::body::*;
use super::cloth::*;
use super::figure::*;
use super::rig::*;
use ink::mesh::mat;
use ink::sculpt::*;
use ink::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outfit {
    Traveller,
    Knight,
    Mage,
    Ranger,
    Gown,
    Villager,
    Smith,
    Guard,
    Raider,
}
/// What the player can choose between.
pub const CHOICES: [(Outfit, &str); 6] =
    [(Outfit::Traveller, "Traveller"), (Outfit::Knight, "Knight"), (Outfit::Mage, "Mage"), (Outfit::Ranger, "Ranger"), (Outfit::Gown, "Evening gown"), (Outfit::Villager, "Townsfolk")];

pub struct Dressed {
    pub wear: Vec<Garment>,
    pub drapes: Vec<Drape>,
}
const LEATHER: Rgb = hex(0x7a4c30);
const DARK: Rgb = hex(0x3a2c36);
const CREAM: Rgb = hex(0xf3e8d4);
const GOLD: Rgb = hex(0xdba544);
const STEEL: Rgb = hex(0xb4bfcc);

/// Below zero from `lo` upwards on the trunk. Arms do not count.
fn from(s: &Spot, lo: f32) -> f32 {
    (lo - s.y).min(-s.hole)
}
fn band(v: f32, mid: f32, half: f32) -> f32 {
    (v - mid).abs() - half
}
/// Folds where cloth gathers at the elbow and the waist.
fn folds(s: &Spot, at: f32) -> f32 {
    0.0022 * ((s.arm - at) * 170.0 + s.p.z * 40.0).sin() * bump(s.arm, at, 0.07)
}
impl Body {
    /// The point on the body at a height and a direction, a little way out.
    pub fn ring(&self, y: f32, turn: f32, out: f32) -> Vec3 {
        let (s, c) = turn.sin_cos();
        let mut r = 0.30f32;
        for _ in 0..14 {
            r -= (self.skin(v3(s * r, y, c * r), 0.03) - out) * 0.8;
        }
        v3(s * r, y, c * r)
    }
}
fn skirt(b: &Body, top: f32, len: f32, flare: f32, pleats: f32, colour: Rgb, trim: Option<Rgb>, cols: usize, part: u8) -> Drape {
    let y0 = b.at.hip.y + top;
    let rows = ((len / 0.062) as usize).clamp(5, 13);
    let pts: Vec<Vec3> = (0..=240).map(|i| b.ring(y0, i as f32 / 240.0 * TAU, 0.0145)).collect();
    let hips: Vec<Vec3> = (0..=240).map(|i| b.ring(b.at.hip.y - 0.01, i as f32 / 240.0 * TAU, 0.020)).collect();
    Drape::new(Cut { kind: Kind::Skirt, cols, rows, closed: true, bone: HIPS, stiff: if len < 0.5 { 20.0 } else { 9.0 }, colour, trim, pleats, part }, |u, t| {
        let i = (u * 240.0).round() as usize % 240;
        let (a, h) = (pts[i], hips[i]);
        let y = y0 - len * t;
        // over the hips first, then out
        let k = ease(0.0, (top + 0.01).max(0.05), y0 - y);
        let r0 = lerp(a.flat(), h.flat().max(a.flat()), k);
        let r = r0 + flare * (t * 0.75 + t * t * 0.25);
        let d = v3(a.x, 0., a.z).norm();
        v3(d.x * r, y - b.at.hip.y, d.z * r)
    })
}
fn cape(b: &Body, len: f32, colour: Rgb, trim: Option<Rgb>, part: u8) -> Drape {
    let at = b.at;
    let rows = ((len / 0.085) as usize).clamp(6, 13);
    let pins: Vec<Vec3> = (0..=60)
        .map(|i| {
            // along the shoulders from the left collarbone around the back
            let a = lerp(0.86, TAU - 0.86, i as f32 / 60.0);
            let y = at.shoulder.y + 0.040 + 0.026 * (1.0 - a.sin().abs()) * if a.cos() < 0.0 { 1.0 } else { 0.2 };
            let (s, c) = a.sin_cos();
            let mut r = 0.22;
            for _ in 0..16 {
                r -= (b.skin(v3(s * r, y, c * r - 0.02), 0.03) - 0.018) * 0.7;
            }
            v3(s * r, y - at.chest, c * r - 0.02)
        })
        .collect();
    let w = at.shoulder.x + 0.075;
    Drape::new(Cut { kind: Kind::Cape, cols: 15, rows, closed: false, bone: CHEST, stiff: 3.0, colour, trim, pleats: 0.004, part }, move |u, t| {
        let p = pins[(u * 60.0).round() as usize];
        let x = lerp(1.0, -1.0, u);
        let q = v3(x * w * (1.0 + 0.45 * t), p.y - len * t, -0.155 - 0.10 * t + 0.16 * x * x * x * x);
        p.lerp(q, ease(0.0, 0.24, t))
    })
}

/// Trousers, or stockings when they start low on the thigh.
fn legs(colour: Rgb, top: f32, to: f32, out: f32) -> Garment {
    garment(colour, out, move |s| (s.y - top).max(s.hole).max(s.leg - to))
}
fn stockings(colour: Rgb, from: f32) -> Garment {
    garment(colour, 0.0028, move |s| (from - s.leg).max(s.hole).max(s.y + 0.09)).snug(0.012)
}
fn boots(b: &Body, colour: Rgb, height: f32, cuff: Option<Rgb>, wear: &mut Vec<Garment>) {
    let l = b.at.thigh + b.at.shin;
    let k = if b.b.female { 1.0 } else { 1.10 };
    let heel = if b.b.female { 0.030 } else { 0.014 };
    let x = b.foot_x();
    let _ = heel;
    let g = garment(colour, 0.007, move |s| (l - height - s.leg - 0.012 * (s.p.z * 12.0).sin()).max(s.hole).max(s.y + 0.1).max(-s.p.y))
        .loose(move |s| 0.0065 + 0.007 * ease(l - 0.10, l - height, s.leg) + 0.0018 * (s.leg * 120.0 + s.round * 2.0).sin() * bump(s.leg, l - 0.045, 0.035))
        .snug(0.045)
        .of(mat::WOOD);
    // the shoe over the toes, and a sole with a heel
    let shoe = move |_: &Body, p: Vec3| {
        let q = v3(p.x.abs() - x, p.y, p.z) * (1.0 / k);
        let q = v3(q.x - q.z.max(0.0) * 0.10, q.y, q.z);
        let o = rod(v3(0., 0.062, 0.006), v3(0.003, 0.030, 0.128), 0.041, 0.031).flat(v3(1.12, 1., 1.)).dist(q);
        cut(o, -q.y, 0.004) * k
    };
    let sole = move |_: &Body, p: Vec3| {
        let q = v3(p.x.abs() - x, p.y, p.z) * (1.0 / k);
        let q = v3(q.x - q.z.max(0.0) * 0.10, q.y, q.z);
        let o = rod(v3(0., 0.008, -0.034), v3(0.003, 0.008, 0.130), 0.037, 0.038).flat(v3(1.02, 1., 1.)).dist(q);
        cut(o, (q.y - 0.012).max(-q.y - 0.002), 0.002) * k
    };
    wear.push(g.with(shoe));
    let mut s = garment(colour.lit(0.45), 0.0, |_| 1.0).with(sole).trim();
    s.mat = mat::PLAIN;
    wear.push(s);
    if let Some(c) = cuff {
        wear.push(garment(c, 0.0175, move |s| band(s.leg + 0.012 * (s.p.z * 12.0).sin(), l - height + 0.016, 0.016).max(s.hole).max(s.y + 0.1)).snug(0.045).trim());
    }
}
fn belt(y: f32, wear: &mut Vec<Garment>, colour: Rgb, b: &Body) {
    wear.push(garment(colour, 0.0195, move |s| band(s.y, y, 0.017).max(s.hole)).snug(0.05).of(mat::WOOD).trim());
    let z = b.ring(b.at.hip.y + y, 0.0, 0.0245).z;
    let y = b.at.hip.y + y;
    wear.push(
        garment(GOLD, 0.0, |_| 1.0)
            .with(move |_, p| {
                let o = slab(p, v3(0., y, z), v3(0.024, 0.022, 0.006), 0.004);
                cut(o, -slab(p, v3(0., y, z + 0.006), v3(0.014, 0.012, 0.012), 0.002), 0.002)
            })
            .of(mat::METAL)
            .trim()
            .detail(0.45),
    );
}
/// The two flaps and the point of a collar.
fn collar(colour: Rgb, n: f32, wear: &mut Vec<Garment>) {
    wear.push(garment(colour, 0.0, move |s| band(s.p.y - 0.020 * (s.p.z * 14.0).clamp(-1.0, 1.0) * -1.0, n + 0.012, 0.024).max(s.hole)).loose(move |s| 0.010 + 0.10 * (s.p.y - n + 0.004).max(0.0)).snug(0.03).trim());
}
fn pauldrons(b: &Body, colour: Rgb, edge: Rgb, wear: &mut Vec<Garment>) {
    let a = b.at.shoulder;
    for (i, c) in [(0, colour), (1, edge)] {
        let d = i as f32;
        wear.push(
            garment(c, 0.0, |_| 1.0)
                .with(move |b, p| {
                    let q = v3(p.x.abs(), p.y, p.z);
                    let l = b.to_arm(q);
                    let r = b.arm_at(0.03) + 0.012;
                    let mut o = 1.0f32;
                    for k in 0..3 {
                        let k = k as f32;
                        let c = v3(0.004, 0.004 - k * 0.036, 0.0);
                        let plate = egg(l, c, v3(r + 0.022 - k * 0.006, 0.056, r + 0.026 - k * 0.006));
                        let rim = c.y - 0.026;
                        // the plate itself, or only the gold along its lower edge
                        let part = if d > 0.5 { (l.y - rim).abs() - 0.0050 } else { rim - l.y };
                        o = o.min(cut(plate - d * 0.0018, part.max(-l.x - 0.030), 0.003));
                    }
                    o
                })
                .of(mat::METAL)
                .trim()
                .detail(0.62),
        );
    }
    let _ = a;
}
fn bracers(b: &Body, colour: Rgb, trim: Rgb, m: u8, wear: &mut Vec<Garment>) {
    let l = b.at.upper + b.at.fore;
    wear.push(garment(colour, 0.0085, move |s| (l - 0.155 - s.arm).max(s.arm - l + 0.012).max(-s.hole)).loose(move |s| 0.0118 + 0.05 * (l - 0.08 - s.arm).max(0.0)).of(m).trim());
    for t in [l - 0.148, l - 0.018] {
        wear.push(garment(trim, 0.0158, move |s| band(s.arm, t, 0.0065).max(-s.hole)).trim().of(if m == mat::METAL { mat::METAL } else { mat::WOOD }));
    }
}
fn cuffs(b: &Body, colour: Rgb, wear: &mut Vec<Garment>) {
    let l = b.at.upper + b.at.fore;
    wear.push(garment(colour, 0.0125, move |s| band(s.arm, l - 0.022, 0.013).max(-s.hole)).trim());
}

/// The sewn clothes alone, which need no graphics card.
pub fn dress_only(b: &Body, o: Outfit, main: Rgb, second: Rgb) -> Vec<Garment> {
    make(b, o, main, second, &mut |_| {})
}
pub fn dress(b: &Body, o: Outfit, main: Rgb, second: Rgb) -> Dressed {
    let mut d: Vec<Drape> = Vec::new();
    let wear = make(b, o, main, second, &mut |f| d.push(f()));
    // the cape hangs outside the skirt
    let cone = d.iter().find(|q| q.kind == Kind::Skirt).map(|q| q.cone(b.at.chest - b.at.hip.y));
    if let Some(c) = cone {
        d.iter_mut().filter(|q| q.kind == Kind::Cape).for_each(|q| q.over.push(c));
    }
    Dressed { wear, drapes: d }
}
type Hang<'a> = &'a mut dyn FnMut(&dyn Fn() -> Drape);
fn make(b: &Body, o: Outfit, main: Rgb, second: Rgb, hang: Hang) -> Vec<Garment> {
    let f = b.b.female;
    let at = b.at;
    let mut w: Vec<Garment> = Vec::new();
    let l = at.upper + at.fore;
    let n = at.neck;
    let sh = at.shoulder.y - at.hip.y;
    let waist = if f { 0.205 } else { 0.160 };
    let under = |c: Rgb| garment(c, 0.0035, |s| (-0.085 - s.y).max(s.y - 0.055).max(s.hole));
    // lower at the front, in a curve
    let neckline = move |s: &Spot, depth: f32, wide: f32| s.p.y - (n + 0.004 - if s.p.z > -0.01 { depth * (1.0 - (s.p.x / wide).powi(2)).max(0.0) } else { 0.012 });
    match o {
        Outfit::Traveller => {
            if f {
                w.push(under(DARK));
                w.push(garment(CREAM, 0.0, move |s| from(s, 0.10).max(neckline(s, 0.125, 0.085)).max(s.arm - l + 0.018)).loose(move |s| 0.0042 + 0.017 * bump(s.arm, 0.10, 0.085) * ease(-0.02, 0.05, s.hole) + 0.012 * bump(s.arm, l - 0.075, 0.055) + folds(s, 0.20)));
                cuffs(b, main, &mut w);
                let vest = second;
                w.push(garment(vest, 0.0105, move |s| (0.158 - s.y).max(s.y - 0.375 - 0.055 * ease(0.2, 1.2, s.round) + 0.030 * bump(s.p.x, 0.0, 0.03)).max(s.hole)).snug(0.05).of(mat::WOOD));
                w.push(garment(GOLD, 0.0125, move |s| band(s.y, 0.372 + 0.055 * ease(0.2, 1.2, s.round) - 0.030 * bump(s.p.x, 0.0, 0.03), 0.0042).max(s.hole)).snug(0.05).trim());
                lacing(b, 0.190, 0.335, &mut w);
                belt(0.168, &mut w, LEATHER.lit(0.8), b);
                hang(&|| skirt(b, 0.168, 0.335, 0.108, 0.0150, main, Some(GOLD), 28, 100));
                w.push(stockings(DARK, 0.205));
                w.push(garment(second, 0.0050, |s| band(s.leg, 0.212, 0.010).max(s.hole).max(s.y + 0.09)).snug(0.012).trim());
                boots(b, LEATHER, 0.315, Some(LEATHER.lit(1.35)), &mut w);
            } else {
                w.push(legs(DARK, 0.16, at.thigh + at.shin - 0.1, 0.006));
                w.push(garment(CREAM, 0.0, move |s| from(s, 0.02).max(neckline(s, 0.110, 0.055)).max(s.arm - l + 0.018)).loose(move |s| 0.0060 + 0.014 * bump(s.arm, l - 0.09, 0.07) + folds(s, at.upper)));
                cuffs(b, second, &mut w);
                w.push(garment(main, 0.0130, move |s| (-0.060 - s.y).max(neckline(s, 0.240, 0.062)).max(s.hole + 0.012)).snug(0.06));
                w.push(garment(GOLD, 0.0148, move |s| (neckline(s, 0.240, 0.062).abs() - 0.0045).max(s.hole + 0.02)).snug(0.06).trim());
                belt(waist - 0.03, &mut w, LEATHER.lit(0.8), b);
                bracers(b, LEATHER, LEATHER.lit(0.7), mat::WOOD, &mut w);
                boots(b, LEATHER, 0.330, Some(LEATHER.lit(1.35)), &mut w);
            }
            hang(&|| cape(b, 0.62, second.lit(0.9), Some(GOLD), 110));
            clasp(b, &mut w);
        }
        Outfit::Knight | Outfit::Guard => {
            let guard = o == Outfit::Guard;
            w.push(legs(DARK, 0.16, at.thigh + at.shin - 0.1, 0.005));
            w.push(garment(main, 0.0, move |s| from(s, waist - 0.055).max(s.p.y - n - 0.030).max(s.arm - l + 0.02)).loose(move |s| 0.0075 + folds(s, at.upper)).snug(0.05));
            // breastplate: a shell with a ridge down the middle
            let top = sh - 0.012;
            w.push(garment(STEEL, 0.0, move |s| (0.198 - 0.022 * ease(0.8, 0.0, s.round) - s.y).max(s.y - top + 0.045 * bump(s.p.x, 0.0, 0.055)).max(s.hole + 0.010)).loose(move |s| 0.0145 + 0.006 * bump(s.p.x, 0.0, 0.020) * ease(0.0, 0.05, s.p.z)).snug(0.075).of(mat::METAL));
            w.push(garment(GOLD, 0.0, move |s| ((s.y - top + 0.045 * bump(s.p.x, 0.0, 0.055)).abs() - 0.0055).max(s.hole + 0.010)).loose(|s| 0.0168 + 0.006 * bump(s.p.x, 0.0, 0.020) * ease(0.0, 0.05, s.p.z)).snug(0.075).of(mat::METAL).trim());
            pauldrons(b, STEEL, GOLD, &mut w);
            bracers(b, STEEL, GOLD, mat::METAL, &mut w);
            belt(waist - 0.045, &mut w, LEATHER, b);
            hang(&|| skirt(b, waist - 0.045, if f { 0.35 } else { 0.40 }, 0.065, 0.013, main, Some(GOLD), 24, 100));
            boots(b, STEEL.lit(0.92), if f { 0.42 } else { 0.40 }, Some(GOLD), &mut w);
            for g in w.iter_mut().rev().take(3) {
                if g.colour != STEEL.lit(0.92).lit(0.45) {
                    g.mat = mat::METAL;
                }
            }
            if !guard {
                hang(&|| cape(b, 1.02, second, Some(GOLD), 110));
                clasp(b, &mut w);
            }
        }
        Outfit::Mage => {
            w.push(under(DARK));
            let sleeve = l - 0.03;
            w.push(garment(main, 0.0, move |s| from(s, 0.115).max(neckline(s, if f { 0.150 } else { 0.040 }, 0.070)).max(s.arm - sleeve)).loose(move |s| 0.0052 + 0.060 * ease(at.upper + 0.02, l, s.arm).powi(2) + folds(s, at.upper * 0.8)).snug(0.03));
            w.push(garment(GOLD, 0.0, move |s| band(s.arm, sleeve - 0.004, 0.0085).max(-s.hole)).loose(move |s| 0.0075 + 0.060 * ease(at.upper + 0.02, l, s.arm).powi(2)).trim());
            w.push(garment(GOLD, 0.0090, move |s| (neckline(s, if f { 0.150 } else { 0.040 }, 0.070).abs() - 0.0045).max(s.hole)).snug(0.03).trim());
            w.push(garment(second, 0.0095, move |s| (0.128 - s.y).max(s.y - 0.290 - 0.020 * (s.round - 1.2).cos()).max(s.hole)).snug(0.05));
            for y in [0.133, 0.286] {
                w.push(garment(GOLD, 0.0115, move |s| band(s.y - if y > 0.2 { 0.020 * (s.round - 1.2).cos() } else { 0.0 }, y, 0.0045).max(s.hole)).snug(0.05).trim());
            }
            w.push(if f { stockings(DARK, 0.180) } else { legs(DARK, 0.10, at.thigh + at.shin - 0.1, 0.005) });
            hang(&|| skirt(b, 0.135, 0.80, 0.155, 0.020, main, Some(GOLD), 34, 100));
            boots(b, LEATHER.lit(0.75), 0.30, None, &mut w);
            hang(&|| cape(b, 1.02, second, Some(GOLD), 110));
            clasp(b, &mut w);
        }
        Outfit::Ranger => {
            w.push(legs(LEATHER.lit(0.72), 0.16, at.thigh + at.shin - 0.1, 0.005));
            w.push(garment(main, 0.0, move |s| from(s, waist - 0.06).max(neckline(s, 0.085, 0.060)).max(s.arm - l + 0.02)).loose(move |s| 0.0058 + folds(s, at.upper)));
            w.push(garment(LEATHER, 0.0112, move |s| (waist - 0.058 - s.y).max(s.y - sh + 0.060 - 0.05 * bump(s.p.x, 0.075, 0.03)).max(s.hole + 0.006)).snug(0.05).of(mat::WOOD));
            strap(b, &mut w);
            bracers(b, LEATHER, GOLD, mat::WOOD, &mut w);
            belt(waist - 0.05, &mut w, LEATHER.lit(0.7), b);
            hang(&|| skirt(b, waist - 0.05, 0.25, 0.045, 0.008, main.lit(0.92), Some(second), 24, 100));
            boots(b, LEATHER.lit(0.85), 0.40, Some(LEATHER.lit(1.2)), &mut w);
            hang(&|| cape(b, 0.82, second, None, 110));
            clasp(b, &mut w);
        }
        Outfit::Gown => {
            w.push(under(main.lit(0.7)));
            if f {
                let top = 0.448;
                w.push(garment(main, 0.0055, move |s| (0.13 - s.y).max(s.y - top + 0.030 * bump(s.p.x, 0.0, 0.040) * ease(-0.02, 0.02, s.p.z)).max(s.hole)).snug(0.030));
                w.push(garment(GOLD, 0.0078, move |s| band(s.y + 0.030 * bump(s.p.x, 0.0, 0.040) * ease(-0.02, 0.02, s.p.z), top - 0.004, 0.0052).max(s.hole)).snug(0.030).trim());
                w.push(garment(main, 0.0, move |s| band(s.arm, 0.095, 0.052).max(-s.hole)).loose(|s| 0.006 + 0.022 * bump(s.arm, 0.095, 0.042)).trim());
                w.push(garment(second, 0.0088, move |s| (0.142 - s.y).max(s.y - 0.232).max(s.hole)).snug(0.05));
                w.push(garment(GOLD, 0.0022, move |s| band(s.p.y, n + 0.030, 0.0055)).snug(0.0).of(mat::METAL).trim());
                w.push(stockings(CREAM, 0.20));
            } else {
                w.push(legs(DARK, 0.16, at.thigh + at.shin - 0.05, 0.006));
                w.push(garment(CREAM, 0.0050, move |s| from(s, 0.05).max(s.p.y - n - 0.030).max(s.arm - l + 0.004)));
                w.push(garment(main, 0.0, move |s| from(s, -0.10).max(neckline(s, 0.260, 0.050)).max(s.arm - l + 0.03)).loose(move |s| 0.0125 + folds(s, at.upper)).snug(0.06));
                w.push(garment(GOLD, 0.0142, move |s| (neckline(s, 0.260, 0.050).abs() - 0.0048).max(s.hole + 0.02)).snug(0.06).trim());
            }
            hang(&|| skirt(b, if f { 0.15 } else { -0.02 }, if f { 0.92 } else { 0.20 }, if f { 0.200 } else { 0.03 }, 0.022, main, Some(GOLD), 34, 100));
            boots(b, if f { main.lit(0.7) } else { DARK }, if f { 0.12 } else { 0.36 }, None, &mut w);
        }
        Outfit::Villager => {
            let sleeve = if f { l - 0.12 } else { at.upper + 0.03 };
            if f {
                w.push(under(CREAM.lit(0.8)));
                w.push(garment(CREAM, 0.0, move |s| from(s, 0.10).max(neckline(s, 0.080, 0.090)).max(s.arm - sleeve)).loose(move |s| 0.0045 + 0.016 * bump(s.arm, 0.10, 0.09) * ease(-0.02, 0.05, s.hole) + folds(s, at.upper)));
                w.push(garment(main, 0.0100, move |s| (0.142 - s.y).max(s.y - 0.340 - 0.06 * bump(s.p.x, 0.085, 0.030) * ease(0.36, 0.33, s.y)).max(s.hole)).snug(0.05));
                lacing(b, 0.170, 0.300, &mut w);
                hang(&|| skirt(b, 0.150, 0.66, 0.120, 0.018, main, Some(second), 32, 100));
                w.push(stockings(CREAM.lit(0.9), 0.25));
                boots(b, LEATHER, 0.17, None, &mut w);
            } else {
                w.push(legs(second.lit(0.7), 0.16, at.thigh + at.shin - 0.1, 0.007));
                w.push(garment(CREAM.mix(main, 0.10), 0.0, move |s| from(s, -0.03).max(neckline(s, 0.100, 0.050)).max(s.arm - sleeve)).loose(move |s| 0.0075 + 0.008 * bump(s.arm, sleeve - 0.02, 0.03) + folds(s, 0.18)));
                w.push(garment(main, 0.0138, move |s| (-0.040 - s.y).max(neckline(s, 0.250, 0.075)).max(s.hole + 0.014)).snug(0.06));
                belt(waist - 0.06, &mut w, LEATHER, b);
                boots(b, LEATHER, 0.26, None, &mut w);
            }
        }
        Outfit::Smith => {
            w.push(legs(DARK.lit(1.2), 0.16, at.thigh + at.shin - 0.1, 0.007));
            let sleeve = at.upper - 0.04;
            w.push(garment(main, 0.0, move |s| from(s, 0.0).max(neckline(s, 0.090, 0.070)).max(s.arm - sleeve)).loose(move |s| 0.0065 + 0.008 * bump(s.arm, sleeve - 0.015, 0.025) + folds(s, 0.16)));
            // an apron of thick leather
            w.push(garment(LEATHER, 0.0135, move |s| (-0.045 - s.y).max(s.y - 0.400 + 0.9 * (s.p.x - 0.075).max(0.0)).max(s.round - 1.25).max(s.hole)).snug(0.06).of(mat::WOOD));
            belt(waist - 0.03, &mut w, LEATHER.lit(0.6), b);
            hang(&|| skirt(b, 0.02, 0.36, 0.06, 0.002, LEATHER, None, 24, 100));
            bracers(b, LEATHER.lit(0.8), LEATHER.lit(0.6), mat::WOOD, &mut w);
            boots(b, LEATHER.lit(0.7), 0.30, None, &mut w);
        }
        Outfit::Raider => {
            w.push(under(DARK));
            w.push(garment(LEATHER.lit(0.75), 0.0110, move |s| (if f { 0.27 } else { 0.06 } - s.y).max(s.y - sh + 0.030).max(s.hole + 0.004)).snug(0.05).of(mat::WOOD));
            strap(b, &mut w);
            // a collar of fur over the shoulders
            w.push(garment(hex(0x6b5648), 0.0, move |s| band(s.p.y + 0.10 * s.p.x, at.shoulder.y + 0.038, 0.030).max(s.arm - 0.055)).loose(|s| 0.022 + 0.008 * ((s.round * 26.0).sin() * (s.p.y * 160.0 + s.round * 9.0).sin())).snug(0.05).trim());
            belt(waist - 0.06, &mut w, LEATHER.lit(0.6), b);
            hang(&|| skirt(b, waist - 0.07, 0.30, 0.07, 0.006, main, None, 24, 100));
            bracers(b, LEATHER.lit(0.7), STEEL.lit(0.6), mat::WOOD, &mut w);
            boots(b, LEATHER.lit(0.6), 0.30, Some(hex(0x6b5648)), &mut w);
        }
    }
    if matches!(o, Outfit::Villager) && !f {
        collar(CREAM, n - 0.010, &mut w);
    }
    w
}
/// A brooch at the throat with a cord to each side, holding the cape.
fn clasp(b: &Body, w: &mut Vec<Garment>) {
    let a = b.at.shoulder;
    let y = a.y + 0.028;
    let z = |x: f32| {
        let mut z = 0.18;
        for _ in 0..14 {
            z -= (b.skin(v3(x, y, z), 0.03) - 0.016) * 0.8;
        }
        z
    };
    let (x0, x1) = (0.078, 0.112);
    let (z0, z1) = (z(x0), z(x1));
    w.push(
        garment(GOLD, 0.0, |_| 1.0)
            .with(move |_, p| {
                let q = v3(p.x.abs(), p.y, p.z);
                egg(q, v3(x0 + 0.004, y, z0 + 0.002), v3(0.019, 0.019, 0.009)).min(rod(v3(x0, y, z0), v3(x1, y + 0.008, z1), 0.006, 0.006).dist(q))
            })
            .of(mat::METAL)
            .trim()
            .detail(0.5),
    );
}
/// A broad strap across the chest.
fn strap(b: &Body, w: &mut Vec<Garment>) {
    let sh = b.at.shoulder.y - b.at.hip.y;
    w.push(garment(LEATHER.lit(0.6), 0.0205, move |s| {
        let x = s.p.x * s.side * if s.p.z > 0.0 { 1.0 } else { 1.0 };
        (((x * 0.80 - (s.y - 0.30) * 0.60).abs()) - 0.017).max(s.y - sh - 0.03).max(0.06 - s.y).max(s.hole - 0.01)
    }).snug(0.06).of(mat::WOOD).trim());
}
/// Crossed laces down the front of a bodice.
fn lacing(b: &Body, lo: f32, hi: f32, w: &mut Vec<Garment>) {
    let h = b.at.hip.y;
    let n = 5;
    let pts: Vec<[Vec3; 2]> = (0..=n)
        .map(|i| {
            let y = h + lerp(lo, hi, i as f32 / n as f32);
            [-1.0f32, 1.0].map(|s| {
                let x = s * 0.021;
                let mut z = 0.20;
                for _ in 0..14 {
                    z -= (b.skin(v3(x, y, z), 0.05) - 0.0125) * 0.8;
                }
                v3(x, y, z)
            })
        })
        .collect();
    let rods: Vec<Rod> = pts.windows(2).flat_map(|p| [rod(p[0][0], p[1][1], 0.0024, 0.0024), rod(p[0][1], p[1][0], 0.0024, 0.0024)]).collect();
    w.push(garment(GOLD, 0.0, |_| 1.0).with(move |_, p| if p.x.abs() > 0.06 || p.z < 0.0 { 0.05 } else { rods.iter().map(|r| r.dist(p)).fold(1.0, f32::min) }).trim().detail(0.36));
}
