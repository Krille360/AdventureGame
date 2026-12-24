//! The wardrobe. Every garment is cut from the body's own shape; skirts and capes hang freely.

use super::body::*;
use super::person::{Look, Wear};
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
    Miss,
    Coat,
    /// Festive clothes for those who go far.
    Regalia,
    /// Piece by piece, as chosen.
    Own,
}
/// What the player can choose between.
pub const CHOICES: [(Outfit, &str); 9] =
    [(Outfit::Traveller, "Traveller"), (Outfit::Knight, "Knight"), (Outfit::Mage, "Mage"), (Outfit::Ranger, "Ranger"), (Outfit::Gown, "Evening gown"), (Outfit::Villager, "Townsfolk"), (Outfit::Miss, "Short skirt"), (Outfit::Coat, "Long coat"), (Outfit::Smith, "Smith")];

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
    0.0026 * ((s.arm - at) * 105.0 + s.p.z * 34.0).sin() * bump(s.arm, at, 0.07)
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
/// The hips where they reach farthest in one direction.
fn widest(b: &Body, turn: f32, out: f32) -> Vec3 {
    let (a, z) = (b.ring(b.at.hip.y - 0.006, turn, out), b.ring(b.at.hip.y - 0.050, turn, out));
    if a.flat() > z.flat() { a } else { z }
}
fn skirt(b: &Body, top: f32, len: f32, flare: f32, pleats: f32, colour: Rgb, trim: Option<Rgb>, cols: usize, part: u8) -> Drape {
    let y0 = b.at.hip.y + top;
    let rows = ((len / 0.062) as usize).clamp(5, 13);
    let pts: Vec<Vec3> = (0..=240).map(|i| b.ring(y0, i as f32 / 240.0 * TAU, 0.0145)).collect();
    let hips: Vec<Vec3> = (0..=240).map(|i| widest(b, i as f32 / 240.0 * TAU, 0.020)).collect();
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
/// How far forward around the neck a cape begins: over the shoulders, or behind the plates of a knight.
const OVER: f32 = 0.86;
const BEHIND: f32 = 2.02;
fn pin(b: &Body, a: f32) -> Vec3 {
    let at = b.at;
    let y = at.shoulder.y + 0.040 + 0.026 * (1.0 - a.sin().abs()) * if a.cos() < 0.0 { 1.0 } else { 0.2 };
    let (s, c) = a.sin_cos();
    let mut r = 0.22;
    for _ in 0..16 {
        r -= (b.skin(v3(s * r, y, c * r - 0.02), 0.03) - 0.024) * 0.7;
    }
    v3(s * r, y, c * r - 0.02)
}
fn cape(b: &Body, len: f32, colour: Rgb, trim: Option<Rgb>, part: u8, from: f32) -> Drape {
    let at = b.at;
    let rows = ((len / 0.085) as usize).clamp(6, 13);
    let pins: Vec<Vec3> = (0..=60)
        .map(|i| {
            // along the shoulders from the left around the back
            pin(b, lerp(from, TAU - from, i as f32 / 60.0)) - v3(0., at.chest, 0.)
        })
        .collect();
    let w = at.shoulder.x + if from > 1.5 { 0.045 } else { 0.075 };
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
    wear.push(garment(colour, 0.0, move |s| band(s.p.y + 0.020 * (s.p.z * 14.0).clamp(-1.0, 1.0), n + 0.012, 0.024).max(s.hole)).loose(move |s| 0.010 + 0.10 * (s.p.y - n + 0.004).max(0.0)).snug(0.03).trim());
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
pub fn dress_only(b: &Body, l: &Look) -> Vec<Garment> {
    make(b, l, &mut |_| {})
}
pub fn dress(b: &Body, l: &Look) -> Dressed {
    let mut d: Vec<Drape> = Vec::new();
    let wear = make(b, l, &mut |f| d.push(f()));
    // skirts first, so that a cape knows what it lies on
    d.sort_by_key(|q| q.kind == Kind::Cape);
    Dressed { wear, drapes: d }
}
type Hang<'a> = &'a mut dyn FnMut(&dyn Fn() -> Drape);
/// Metal and its edge, better with every tier.
const METALS: [(u32, u32); 14] = [(0xa79c94, 0xc99a45), (0xb4bfcc, 0xdba544), (0xcfdbe6, 0xdba544), (0xa9d3e6, 0xe0b04a), (0x8f7fb0, 0xd478e8), (0xf3d48f, 0xe0683c), (0xd2555a, 0xffd76a), (0xbff0ee, 0x4fe0d0), (0xdfe3ff, 0x7a8cff), (0x7f98d8, 0xfff27a), (0x5b6b62, 0x6fffb0), (0xffb347, 0xff5a3c), (0xfff3d8, 0xff8ad8), (0xffffff, 0x8ff0ff)];
fn make(b: &Body, look: &Look, hang: Hang) -> Vec<Garment> {
    let (main, second, wear) = (look.main, look.second, look.wear);
    let o = match (wear.chosen, wear.own) {
        (true, 1) => Outfit::Regalia,
        (true, 2) => Outfit::Own,
        _ => look.outfit,
    };
    let mut w = whole(b, o, main, second, &wear, hang);
    if wear.chosen {
        let (metal, edge) = METALS[(wear.tier as usize).min(13)];
        if wear.tier > 1 && !matches!(o, Outfit::Knight) {
            pauldrons(b, hex(metal), hex(edge), &mut w);
        }
        if let Some(c) = wear.scarf {
            scarf(b, c, &mut w);
            hang(&|| scarf_end(b, c));
        }
    }
    w
}
/// Two turns around the neck.
fn scarf(b: &Body, c: Rgb, w: &mut Vec<Garment>) {
    let n = b.at.neck;
    let o = b.ring(n + 0.020, 0.0, 0.0);
    let back = b.ring(n + 0.020, PI, 0.0);
    let side = b.ring(n + 0.020, PI * 0.5, 0.0).x;
    let (mid, deep) = ((o.z + back.z) * 0.5, (o.z - back.z) * 0.5);
    for (y, out, thick, tilt) in [(0.002f32, 0.026f32, 0.025f32, 0.30f32), (0.032, 0.017, 0.021, 0.12)] {
        w.push(garment(c.lit(if thick > 0.022 { 1.0 } else { 1.08 }), 0.0, |_| 1.0).with(move |_, x| {
            let q = v3(x.x, x.y - n - y + tilt * (x.z - mid), x.z - mid);
            let (a, d) = (side + out * 0.9, deep + out);
            let r = (q.x / a).hypot(q.z / d);
            let turn = q.x.atan2(q.z);
            let fold = 0.0022 * (turn * 9.0 + q.y * 130.0).sin();
            (((r - 1.0) * a.min(d)).hypot(q.y * 0.80) - thick - fold) * 0.72
        }).detail(0.75));
    }
}
fn scarf_end(b: &Body, c: Rgb) -> Drape {
    let at = b.at;
    let z = b.ring(at.neck - 0.02, PI, 0.030).z;
    Drape::new(Cut { kind: Kind::Cape, cols: 4, rows: 9, closed: false, bone: CHEST, stiff: 2.0, colour: c.lit(0.96), trim: Some(c.lit(1.35)), pleats: 0.003, part: 120 }, move |u, t| v3(lerp(0.052, -0.028, u) + 0.03 * t, at.neck - at.chest + 0.010 - 0.46 * t, z - 0.012 - 0.075 * ease(0.0, 0.3, t)))
}
fn whole(b: &Body, o: Outfit, main: Rgb, second: Rgb, wear: &Wear, hang: Hang) -> Vec<Garment> {
    // those who choose for themselves also choose whether to wear a cape
    let own = wear.chosen;
    let caped = !own || wear.cape.is_some();
    let second_cape = wear.cape.filter(|_| own).unwrap_or(second);
    let show = if own { wear.show } else { 1 };
    let deeper = [-0.06, 0.0, 0.030, 0.045][show.min(3) as usize];
    let (metal, edge) = if own { let m = METALS[(wear.tier as usize).min(13)]; (hex(m.0), hex(m.1)) } else { (STEEL, GOLD) };
    let f = b.b.female;
    let at = b.at;
    let mut w: Vec<Garment> = Vec::new();
    let l = at.upper + at.fore;
    let n = at.neck;
    let sh = at.shoulder.y - at.hip.y;
    let waist = if f { 0.205 } else { 0.160 };
    let under = |c: Rgb| garment(c, 0.0035, |s| (-0.085 - s.y).max(s.y - 0.055).max(s.hole));
    // lower at the front, in a curve
    let neckline = move |s: &Spot, depth: f32, wide: f32| {
        // a soft bell, and measured across the line itself, so that a trim along it is equally wide everywhere
        let w = wide * 1.22;
        let t = (s.p.x / w).min(1.0);
        let front = ease(-0.045, 0.0, s.p.z);
        let slope = front * depth * 4.0 * t * (1.0 - t * t) / w;
        (s.p.y - (n + 0.004 - lerp(0.012, depth * (1.0 - t * t).powi(2), front))) / (1.0 + slope * slope).sqrt()
    };
    match o {
        Outfit::Traveller => {
            if f {
                w.push(under(DARK));
                w.push(garment(CREAM, 0.0, move |s| from(s, 0.10).max(neckline(s, 0.125 + deeper, 0.085)).max(s.arm - l + 0.018)).loose(move |s| 0.0042 + 0.017 * bump(s.arm, 0.10, 0.085) * ease(-0.02, 0.05, s.hole) + 0.012 * bump(s.arm, l - 0.075, 0.055) + folds(s, 0.20)));
                cuffs(b, main, &mut w);
                let vest = second;
                w.push(garment(vest, 0.0105, move |s| (0.158 - s.y).max(s.y - 0.375 - 0.055 * ease(0.2, 1.2, s.round) + 0.030 * bump(s.p.x, 0.0, 0.03)).max(s.hole)).snug(0.05).of(mat::WOOD));
                w.push(garment(GOLD, 0.0146, move |s| band(s.y, 0.372 + 0.055 * ease(0.2, 1.2, s.round) - 0.030 * bump(s.p.x, 0.0, 0.03), 0.0042).max(s.hole)).snug(0.05).trim());
                lacing(b, 0.190, 0.335, &mut w);
                belt(0.168, &mut w, LEATHER.lit(0.8), b);
                hang(&|| skirt(b, 0.168, 0.335, 0.108, 0.0150, main, Some(GOLD), 28, 100));
                w.push(stockings(DARK, 0.205));
                w.push(garment(second, 0.0050, |s| band(s.leg, 0.212, 0.010).max(s.hole).max(s.y + 0.09)).snug(0.012).trim());
                boots(b, LEATHER, 0.315, Some(LEATHER.lit(1.35)), &mut w);
            } else {
                w.push(legs(DARK, 0.16, at.thigh + at.shin - 0.1, 0.006));
                w.push(garment(CREAM, 0.0, move |s| from(s, 0.02).max(neckline(s, 0.110 + deeper * 2.5, 0.055 + deeper.max(0.0) * 0.4)).max(s.arm - l + 0.018)).loose(move |s| 0.0060 + 0.014 * bump(s.arm, l - 0.09, 0.07) + folds(s, at.upper)));
                cuffs(b, second, &mut w);
                w.push(garment(main, 0.0130, move |s| (-0.060 - s.y).max(neckline(s, 0.240, 0.062)).max(s.hole + 0.012)).snug(0.06));
                w.push(garment(GOLD, 0.0148, move |s| (neckline(s, 0.240, 0.062).abs() - 0.0045).max(s.hole + 0.02)).snug(0.06).trim());
                belt(waist - 0.03, &mut w, LEATHER.lit(0.8), b);
                bracers(b, LEATHER, LEATHER.lit(0.7), mat::WOOD, &mut w);
                boots(b, LEATHER, 0.330, Some(LEATHER.lit(1.35)), &mut w);
            }
            if caped {
                hang(&|| cape(b, 0.62, second_cape.lit(0.95), Some(GOLD), 110, OVER));
                clasp(b, &mut w, OVER);
            }
        }
        Outfit::Knight | Outfit::Guard => {
            let guard = o == Outfit::Guard;
            w.push(legs(DARK, 0.16, at.thigh + at.shin - 0.1, 0.005));
            w.push(garment(main, 0.0, move |s| from(s, waist - 0.055).max(s.p.y - n - 0.030).max(s.arm - l + 0.02)).loose(move |s| 0.0075 + folds(s, at.upper)).snug(0.05));
            // breastplate: a shell with a ridge down the middle
            let top = sh - 0.012;
            w.push(garment(metal, 0.0, move |s| (0.198 - 0.022 * ease(0.8, 0.0, s.round) - s.y).max(s.y - top + 0.045 * bump(s.p.x, 0.0, 0.055)).max(s.hole + 0.010)).loose(move |s| 0.0145 + 0.006 * bump(s.p.x, 0.0, 0.020) * ease(0.0, 0.05, s.p.z)).snug(0.075).of(mat::METAL));
            w.push(garment(GOLD, 0.0, move |s| ((s.y - top + 0.045 * bump(s.p.x, 0.0, 0.055)).abs() - 0.0055).max(s.hole + 0.010)).loose(|s| 0.0168 + 0.006 * bump(s.p.x, 0.0, 0.020) * ease(0.0, 0.05, s.p.z)).snug(0.075).of(mat::METAL).trim());
            pauldrons(b, metal, edge, &mut w);
            bracers(b, metal, edge, mat::METAL, &mut w);
            belt(waist - 0.045, &mut w, LEATHER, b);
            hang(&|| skirt(b, waist - 0.045, if f { 0.35 } else { 0.40 }, 0.065, 0.013, main, Some(GOLD), 24, 100));
            boots(b, metal.lit(0.92), if f { 0.42 } else { 0.40 }, Some(GOLD), &mut w);
            for g in w.iter_mut().rev().take(3) {
                if g.colour != metal.lit(0.92).lit(0.45) {
                    g.mat = mat::METAL;
                }
            }
            if !guard
                && caped {
                    hang(&|| cape(b, 1.02, second_cape, Some(GOLD), 110, BEHIND));
                    clasp(b, &mut w, BEHIND);
                }
        }
        Outfit::Mage => {
            w.push(under(DARK));
            let sleeve = l - 0.03;
            w.push(garment(main, 0.0, move |s| from(s, 0.115).max(neckline(s, if f { 0.150 + deeper * 0.7 } else { 0.040 + deeper.max(0.0) * 3.0 }, 0.070)).max(s.arm - sleeve)).loose(move |s| 0.0052 + 0.060 * ease(at.upper + 0.02, l, s.arm).powi(2) + folds(s, at.upper * 0.8)).snug(0.03));
            w.push(garment(GOLD, 0.0, move |s| band(s.arm, sleeve - 0.004, 0.0085).max(-s.hole)).loose(move |s| 0.0075 + 0.060 * ease(at.upper + 0.02, l, s.arm).powi(2)).trim());
            w.push(garment(GOLD, 0.0090, move |s| (neckline(s, if f { 0.150 + deeper * 0.7 } else { 0.040 + deeper.max(0.0) * 3.0 }, 0.070).abs() - 0.0045).max(s.hole)).snug(0.03).trim());
            w.push(garment(second, 0.0095, move |s| (0.128 - s.y).max(s.y - 0.290 - 0.020 * (s.round - 1.2).cos()).max(s.hole)).snug(0.05));
            for y in [0.133, 0.286] {
                w.push(garment(GOLD, 0.0115, move |s| band(s.y - if y > 0.2 { 0.020 * (s.round - 1.2).cos() } else { 0.0 }, y, 0.0045).max(s.hole)).snug(0.05).trim());
            }
            w.push(if f { stockings(DARK, 0.180) } else { legs(DARK, 0.10, at.thigh + at.shin - 0.1, 0.005) });
            hang(&|| skirt(b, 0.135, 0.80, 0.155, 0.020, main, Some(GOLD), 34, 100));
            boots(b, LEATHER.lit(0.75), 0.30, None, &mut w);
            if caped {
                hang(&|| cape(b, 1.02, second_cape, Some(GOLD), 110, OVER));
                clasp(b, &mut w, OVER);
            }
        }
        Outfit::Ranger => {
            w.push(legs(LEATHER.lit(0.72), 0.16, at.thigh + at.shin - 0.1, 0.005));
            w.push(garment(main, 0.0, move |s| from(s, waist - 0.06).max(neckline(s, 0.085 + deeper * if f { 1.0 } else { 2.6 }, 0.060 + deeper.max(0.0) * 0.4)).max(s.arm - l + 0.02)).loose(move |s| 0.0058 + folds(s, at.upper)));
            w.push(garment(LEATHER, 0.0112, move |s| (waist - 0.058 - s.y).max(s.y - sh + 0.060 - 0.05 * bump(s.p.x, 0.075, 0.03)).max(s.hole + 0.006)).snug(0.05).of(mat::WOOD));
            strap(b, &mut w);
            bracers(b, LEATHER, GOLD, mat::WOOD, &mut w);
            belt(waist - 0.05, &mut w, LEATHER.lit(0.7), b);
            hang(&|| skirt(b, waist - 0.05, 0.25, 0.045, 0.008, main.lit(0.92), Some(second), 24, 100));
            boots(b, LEATHER.lit(0.85), 0.40, Some(LEATHER.lit(1.2)), &mut w);
            if caped {
                hang(&|| cape(b, 0.82, second_cape, None, 110, OVER));
                clasp(b, &mut w, OVER);
            }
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
        Outfit::Miss if f => {
            w.push(under(DARK));
            // a blouse that leaves the shoulders free, a laced corset and a short pleated skirt
            w.push(garment(CREAM, 0.0, move |s| from(s, 0.10).max(neckline(s, 0.115, 0.090)).max(s.arm - at.upper + 0.02)).loose(move |s| 0.0046 + 0.024 * bump(s.arm, 0.115, 0.070) * ease(-0.02, 0.05, s.hole) + folds(s, 0.18)));
            w.push(garment(second, 0.0, move |s| band(s.arm, at.upper - 0.030, 0.009).max(-s.hole)).loose(|_| 0.0075).trim());
            w.push(garment(main, 0.0105, move |s| (0.150 - s.y).max(s.y - 0.365 - 0.050 * bump(s.p.x, 0.082, 0.034) * ease(0.36, 0.33, s.y)).max(s.hole)).snug(0.05).of(mat::WOOD));
            w.push(garment(second, 0.0122, move |s| band(s.y, 0.158, 0.0060).max(s.hole)).snug(0.05).trim());
            lacing(b, 0.185, 0.330, &mut w);
            hang(&|| skirt(b, 0.160, 0.285, 0.118, 0.0200, main.lit(0.95), Some(second), 30, 100));
            w.push(stockings(DARK, 0.190));
            w.push(garment(second, 0.0050, |s| band(s.leg, 0.197, 0.008).max(s.hole).max(s.y + 0.09)).snug(0.012).trim());
            boots(b, LEATHER.lit(0.8), 0.22, Some(second), &mut w);
        }
        Outfit::Coat => {
            if f {
                w.push(under(DARK));
                w.push(stockings(DARK, 0.200));
            } else {
                w.push(legs(second.lit(0.55), 0.16, at.thigh + at.shin - 0.1, 0.006));
            }
            w.push(garment(CREAM, 0.0, move |s| from(s, 0.03).max(neckline(s, 0.075 + deeper * if f { 1.4 } else { 2.6 }, 0.055)).max(s.arm - l + 0.012)).loose(move |s| 0.0050 + folds(s, at.upper)));
            // a waistcoat, and over it a long coat that stands open
            w.push(garment(second, 0.0100, move |s| (if f { 0.13 } else { 0.0 } - s.y).max(neckline(s, 0.215, 0.050)).max(s.hole)).snug(0.05));
            let hem = if f { 0.138 } else { 0.080 };
            w.push(garment(main, 0.0, move |s| from(s, hem).max(s.p.y - n - 0.020).max(s.arm - l + 0.035).max(if s.p.z > 0.0 { 0.052 + 0.03 * ease(0.1, 0.4, s.y) - s.p.x.abs() } else { -1.0 })).loose(move |s| 0.0165 + folds(s, at.upper)).snug(0.06));
            w.push(garment(GOLD, 0.0, move |s| band(s.arm, l - 0.045, 0.006).max(-s.hole)).loose(|_| 0.0185).trim());
            belt(waist - 0.03, &mut w, LEATHER.lit(0.7), b);
            if f {
                hang(&|| skirt(b, 0.150, 0.270, 0.050, 0.012, second, Some(GOLD), 28, 100));
            }
            hang(&|| open_skirt(b, hem + 0.012, if f { 0.80 } else { 0.74 }, 0.150, 0.010, main, Some(GOLD), 24, 104, 0.70));
            boots(b, LEATHER.lit(0.75), if f { 0.38 } else { 0.32 }, Some(LEATHER.lit(1.2)), &mut w);
        }
        Outfit::Villager | Outfit::Miss => {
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
            w.push(garment(main, 0.0, move |s| from(s, 0.0).max(neckline(s, 0.090 + deeper * 1.2, 0.070)).max(s.arm - sleeve)).loose(move |s| 0.0065 + 0.008 * bump(s.arm, sleeve - 0.015, 0.025) + folds(s, 0.16)));
            // an apron of thick leather
            w.push(garment(LEATHER, 0.0135, move |s| (-0.045 - s.y).max(s.y - 0.400 + 0.9 * (s.p.x - 0.075).max(0.0)).max(s.round - 1.25).max(s.hole)).snug(0.06).of(mat::WOOD));
            belt(waist - 0.03, &mut w, LEATHER.lit(0.6), b);
            hang(&|| skirt(b, 0.02, 0.36, 0.06, 0.002, LEATHER, None, 24, 100));
            bracers(b, LEATHER.lit(0.8), LEATHER.lit(0.6), mat::WOOD, &mut w);
            boots(b, LEATHER.lit(0.7), 0.30, None, &mut w);
        }
        Outfit::Regalia => {
            let pale = main.mix(hex(0xffffff), 0.80);
            let deep = main.lit(0.62);
            let open = show > 1;
            let sweet = move |s: &Spot| s.y - 0.452 + 0.030 * bump(s.p.x, 0.0, 0.040) * ease(-0.02, 0.02, s.p.z);
            w.push(under(if open { pale } else { DARK }));
            if f {
                let low = if show > 2 { 0.300 } else { 0.10 };
                let d = [0.0, 0.115, 0.0, 0.0][show as usize];
                w.push(garment(pale, 0.0052, move |s| (low - s.y).max(if open { sweet(s) } else { neckline(s, d, 0.075) }).max(s.hole)).snug(0.030));
                w.push(garment(GOLD, 0.0076, move |s| (if open { sweet(s) } else { neckline(s, d, 0.075) }.abs() - 0.0050).max(s.hole)).snug(0.030).trim());
                // a sash under the bust, with a stone in the middle
                w.push(garment(deep, 0.0105, move |s| (0.265 + 0.012 * s.round.cos() - s.y).max(s.y - 0.322 + 0.016 * s.round.cos()).max(s.hole)).snug(0.05));
                w.push(garment(GOLD, 0.0125, move |s| band(s.y + 0.016 * s.round.cos(), 0.322, 0.0045).max(s.hole)).snug(0.05).trim());
                gem(b, 0.300, 0.0, 0.95, main, &mut w);
                w.push(if show == 0 { legs(DARK, 0.10, at.thigh + at.shin - 0.1, 0.004) } else { stockings(DARK, if show == 1 { 0.19 } else { 0.24 }) });
                if show > 0 {
                    for t in [0.135, 0.172] {
                        w.push(garment(LEATHER.lit(0.8), 0.0060, move |s| band(s.leg, t, 0.0075).max(s.hole).max(s.y + 0.09)).snug(0.012).trim().of(mat::WOOD));
                    }
                }
            } else {
                w.push(legs(DARK, 0.16, at.thigh + at.shin - 0.1, 0.006));
                if show < 3 {
                    w.push(garment(pale, 0.0, move |s| from(s, 0.02).max(neckline(s, 0.02 + 0.10 * show as f32, 0.060)).max(s.hole)).loose(|_| 0.0095));
                } else {
                    strap(b, &mut w);
                }
            }
            // a short collar cape with a stone, detached sleeves with mounts of gold
            w.push(garment(main, 0.0, move |s| (n - 0.062 - 0.036 * bump(s.p.x, 0.0, 0.05) * ease(-0.02, 0.03, s.p.z) - 0.10 * (s.p.x - 0.10).max(0.0) - s.p.y).max(s.p.y - n - 0.030).max(s.arm - 0.05)).loose(|s| 0.0150 + 0.05 * (s.arm + 0.02).max(0.0)).snug(0.06));
            w.push(garment(GOLD, 0.0, move |s| band(s.p.y + 0.036 * bump(s.p.x, 0.0, 0.05) * ease(-0.02, 0.03, s.p.z) + 0.10 * (s.p.x - 0.10).max(0.0), n - 0.060, 0.0048).max(s.arm - 0.05)).loose(|s| 0.0175 + 0.05 * (s.arm + 0.02).max(0.0)).snug(0.06).trim());
            w.push(garment(deep, 0.0088, move |s| band(s.p.y, n + 0.034, 0.016)).snug(0.02).trim());
            gem(b, n - at.hip.y - 0.052, 0.0, 1.15, main, &mut w);
            let (a0, a1) = (at.upper - 0.13, l - 0.05);
            if show == 0 {
                w.push(garment(pale, 0.0045, move |s| (0.0 - s.arm).max(s.arm - a0 - 0.02).max(-s.hole)));
            }
            w.push(garment(pale, 0.0, move |s| (a0 - s.arm).max(s.arm - a1).max(-s.hole)).loose(move |s| 0.0075 + 0.012 * bump(s.arm, a0 + 0.05, 0.05) + 0.050 * ease(at.upper, a1, s.arm).powi(2)));
            for (t, o) in [(a0 + 0.004, 0.0105), (a1 - 0.006, 0.0600)] {
                w.push(garment(GOLD, o, move |s| band(s.arm, t, 0.0085).max(-s.hole)).trim());
            }
            w.push(garment(deep, 0.0050, move |s| (l - 0.13 - s.arm).max(s.arm - l + 0.004).max(-s.hole)));
            // the coat: long behind and open in front, with another layer over it
            let top = if f { 0.150 } else { 0.100 };
            let gap = if f && open { 0.80 } else { 0.55 };
            hang(&|| open_skirt(b, top, 0.80, 0.150, 0.014, pale, Some(GOLD), 26, 100, gap));
            hang(&|| open_skirt(b, top, 0.50, 0.170, 0.010, main.mix(hex(0xffffff), 0.12), Some(GOLD), 18, 104, 2.05));
            if f && show > 0 {
                hang(&|| skirt(b, top, 0.235, 0.080, 0.010, pale, Some(GOLD), 26, 108));
            }
            belt(top + 0.012, &mut w, LEATHER.lit(0.8), b);
            for q in [1.0f32, -1.0] {
                w.push(garment(LEATHER.lit(0.7), 0.0220, move |s| band(s.y + 0.028 * (s.round * s.side * q).sin() + 0.018, top, 0.0095).max(s.hole)).snug(0.06).of(mat::WOOD).trim());
            }
            boots(b, LEATHER.lit(0.85), if f && show > 0 { if open { 0.52 } else { 0.44 } } else { 0.36 }, Some(GOLD), &mut w);
            bracers(b, deep, GOLD, mat::WOOD, &mut w);
            if caped {
                hang(&|| cape(b, 0.95, second_cape, Some(GOLD), 110, BEHIND));
            }
        }
        Outfit::Own => {
            own_top(b, main, wear, show, hang, &mut w);
            own_bottom(b, main, wear, show, hang, &mut w);
            if caped {
                hang(&|| cape(b, 0.80, second_cape, Some(GOLD), 110, OVER));
                clasp(b, &mut w, OVER);
            }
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
/// A stone in a mount of gold, on the front of the body.
fn gem(b: &Body, y: f32, turn: f32, size: f32, c: Rgb, w: &mut Vec<Garment>) {
    let p = b.ring(b.at.hip.y + y, turn, 0.020);
    let d = v3(turn.sin(), 0., turn.cos());
    let q = move |p: Vec3, o: Vec3| { let q = p - o; v3(q.dot(v3(d.z, 0., -d.x)), q.y, q.dot(d)) };
    w.push(garment(GOLD, 0.0, |_| 1.0).with(move |_, x| egg(q(x, p), Vec3::ZERO, v3(0.0185, 0.0235, 0.0080) * size)).of(mat::METAL).trim().detail(0.45));
    w.push(garment(c.mix(hex(0x6fd0ff), 0.45).lit(1.2), 0.0, |_| 1.0).with(move |_, x| egg(q(x, p + d * 0.005), Vec3::ZERO, v3(0.0120, 0.0160, 0.0085) * size)).of(mat::GLOW).trim().detail(0.42));
}
/// A skirt with an opening in front. `gap` is how far to each side it reaches, in radians.
#[allow(clippy::too_many_arguments)]
fn open_skirt(b: &Body, top: f32, len: f32, flare: f32, pleats: f32, colour: Rgb, trim: Option<Rgb>, cols: usize, part: u8, gap: f32) -> Drape {
    let y0 = b.at.hip.y + top;
    let rows = ((len / 0.066) as usize).clamp(5, 13);
    let turn = move |i: usize| lerp(gap, TAU - gap, i as f32 / 240.0);
    let pts: Vec<Vec3> = (0..=240).map(|i| b.ring(y0, turn(i), 0.0185)).collect();
    let hips: Vec<Vec3> = (0..=240).map(|i| widest(b, turn(i), 0.027)).collect();
    let over = if part == 104 { 0.018 } else { 0.0 };
    Drape::new(Cut { kind: Kind::Skirt, cols, rows, closed: false, bone: HIPS, stiff: if len < 0.5 { 20.0 } else { 9.0 }, colour, trim, pleats, part }, |u, t| {
        let i = (u * 240.0).round() as usize;
        let (a, h) = (pts[i], hips[i]);
        let y = y0 - len * t;
        let k = ease(0.0, (top + 0.01).max(0.05), y0 - y);
        let r = lerp(a.flat(), h.flat().max(a.flat()), k) + flare * (t * 0.75 + t * t * 0.25) + over;
        let d = v3(a.x, 0., a.z).norm();
        v3(d.x * r, y - b.at.hip.y, d.z * r)
    })
}
/// The loose end of a skirt wound around the hips: it lies over the rest in front, cut on the slant.
fn wrap(b: &Body, top: f32, len: f32, colour: Rgb) -> Drape {
    let y0 = b.at.hip.y + top;
    let turn = move |i: usize| lerp(-0.42, 1.75, i as f32 / 120.0);
    let pts: Vec<Vec3> = (0..=120).map(|i| b.ring(y0, turn(i), 0.0175)).collect();
    let hips: Vec<Vec3> = (0..=120).map(|i| widest(b, turn(i), 0.024)).collect();
    Drape::new(Cut { kind: Kind::Skirt, cols: 14, rows: 7, closed: false, bone: HIPS, stiff: 22.0, colour, trim: Some(colour.lit(1.35)), pleats: 0.004, part: 104 }, |u, t| {
        let i = (u * 120.0).round() as usize;
        let (a, h) = (pts[i], hips[i]);
        let y = y0 - len * (1.26 - 0.42 * u) * t;
        let k = ease(0.0, (top + 0.01).max(0.05), y0 - y);
        let r = lerp(a.flat(), h.flat().max(a.flat()), k) + 0.086 * (t * 0.75 + t * t * 0.25) + 0.020 * ease(0.0, 0.2, t);
        let d = v3(a.x, 0., a.z).norm();
        v3(d.x * r, y - b.at.hip.y, d.z * r)
    })
}
/// The upper half of one's own wardrobe.
fn own_top(b: &Body, main: Rgb, wear: &Wear, show: u8, hang: Hang, w: &mut Vec<Garment>) {
    let f = b.b.female;
    let at = b.at;
    let (l, n) = (at.upper + at.fore, at.neck);
    let sh = at.shoulder.y - at.hip.y;
    let two = wear.accent;
    let waist = if f { 0.150 } else { 0.05 };
    let k = show.min(3) as usize;
    let neckline = move |s: &Spot, depth: f32, wide: f32| {
        // a soft bell, and measured across the line itself, so that a trim along it is equally wide everywhere
        let w = wide * 1.22;
        let t = (s.p.x / w).min(1.0);
        let front = ease(-0.045, 0.0, s.p.z);
        let slope = front * depth * 4.0 * t * (1.0 - t * t) / w;
        (s.p.y - (n + 0.004 - lerp(0.012, depth * (1.0 - t * t).powi(2), front))) / (1.0 + slope * slope).sqrt()
    };
    let sweet = move |s: &Spot| s.y - 0.452 + 0.030 * bump(s.p.x, 0.0, 0.040) * ease(-0.02, 0.02, s.p.z);
    let depth = if f { [0.0, 0.075, 0.120, 0.150][k] } else { [0.0, 0.085, 0.200, 0.300][k] };
    let wide = if f { 0.080 } else { 0.060 };
    // a shirt under it all, with sleeves of some length
    let shirt = move |c: Rgb, lo: f32, d: f32, sleeve: f32, puff: f32| garment(c, 0.0, move |s| from(s, lo).max(neckline(s, d, wide)).max(s.arm - sleeve)).loose(move |s| 0.0045 + puff * bump(s.arm, sleeve - 0.05, 0.06) + folds(s, at.upper));
    let long = l - 0.018;
    // anything short ends below the bust, however large it is
    let low = if f { (b.low() - 0.014).min(0.296) } else { 0.296 };
    if f && !matches!(wear.bottom, 7 | 9 | 12) {
        w.push(garment(DARK, 0.0030, |s| (-0.085 - s.y).max(s.y - 0.045).max(s.hole)));
    }
    match wear.top {
        0 | 10 => {
            let c = if wear.top == 0 { CREAM } else { main };
            if show < 3 || f {
                let sleeve = if show > 1 { 0.20 } else { long };
                w.push(shirt(c, waist - 0.05, depth, sleeve, 0.012));
                w.push(garment(two, 0.0118, move |s| band(s.arm, sleeve - 0.010, 0.0110).max(-s.hole)).trim());
                if show < 2 {
                    collar(c.lit(1.04), n - 0.010, w);
                }
                if f && wear.top == 0 {
                    // a ribbon at the throat
                    gem(b, n - at.hip.y - depth - 0.012, 0.0, 0.62, two, w);
                }
            } else {
                strap(b, w);
            }
        }
        1 => {
            w.push(shirt(CREAM, waist - 0.05, depth * 0.8, if show > 1 { 0.20 } else { long }, 0.014));
            let v = move |s: &Spot| s.p.y - lerp(at.hip.y + if f { 0.350 } else { 0.300 }, n + 0.006, ease(0.0, 0.085, s.p.x)) + if s.p.z < -0.01 { 0.02 } else { 0.0 };
            w.push(garment(main, 0.0118, move |s| (waist - 0.07 - s.y).max(v(s)).max(s.hole + 0.006)).snug(0.05));
            w.push(garment(GOLD, 0.0140, move |s| (v(s).abs() - 0.0046).max(s.hole + 0.010).max(-0.02 - s.p.z)).snug(0.05).trim());
            for i in 0..4 {
                button(b, waist + 0.005 + i as f32 * 0.048, w);
            }
        }
        2 => {
            w.push(garment(CREAM, 0.0048, move |s| (waist - 0.04 - s.y).max(sweet(s)).max(s.hole)).snug(0.022));
            w.push(garment(main, 0.0105, move |s| (waist - 0.020 - s.y).max(s.y - 0.385 - 0.030 * bump(s.p.x, 0.082, 0.034)).max(s.hole)).snug(0.05).of(mat::WOOD));
            w.push(garment(GOLD, 0.0126, move |s| band(s.y - 0.030 * bump(s.p.x, 0.082, 0.034), 0.385, 0.0044).max(s.hole)).snug(0.05).trim());
            lacing(b, waist + 0.02, 0.350, w);
            if show < 3 {
                w.push(garment(CREAM, 0.0, move |s| (0.045 - s.arm).max(s.arm - 0.215).max(-s.hole)).loose(|s| 0.006 + 0.026 * bump(s.arm, 0.130, 0.075)));
                for t in [0.050, 0.212] {
                    w.push(garment(main, 0.0105, move |s| band(s.arm, t, 0.0075).max(-s.hole)).trim());
                }
            }
            if show < 2 {
                straps(b, main, w);
            }
        }
        3 => {
            w.push(garment(main, 0.0056, move |s| (waist - 0.03 - s.y).max(s.y - 0.452).max(s.hole)).snug(0.030));
            // a frill that lies around bust and arms
            w.push(garment(CREAM, 0.0, move |s| band(s.p.y + if s.hole > 0.0 { 0.0 } else { 0.10 * (0.12 - s.p.x).max(0.0) * 0.2 }, at.hip.y + 0.430, 0.030).max(s.arm - 0.16)).loose(|s| 0.0125 + 0.0045 * (s.round * 22.0 + s.arm * 60.0).sin()).snug(0.05));
            w.push(garment(GOLD, 0.0, move |s| band(s.p.y, at.hip.y + 0.458, 0.0050).max(s.arm - 0.16)).loose(|_| 0.0140).snug(0.05).trim());
            w.push(garment(main, 0.0, move |s| (0.100 - s.arm).max(s.arm - l + 0.03).max(-s.hole)).loose(move |s| 0.0060 + 0.044 * ease(at.upper, l, s.arm).powi(2) + folds(s, at.upper)));
        }
        4 => {
            let sleeve = [long, 0.15, 0.13, 0.08][k];
            let lo = move |s: &Spot| low - 0.004 - 0.008 * (s.round * 2.0).cos();
            w.push(garment(main, 0.0, move |s| (if s.hole > 0.0 { -1.0 } else { lo(s) - s.y }).max(neckline(s, depth, wide)).max(s.arm - sleeve)).loose(move |s| 0.0068 + folds(s, 0.12)).snug(0.032));
            w.push(garment(two, 0.0094, move |s| band(s.y - low + 0.004 + 0.008 * (s.round * 2.0).cos(), 0.008, 0.009).max(s.hole)).snug(0.032).trim());
            w.push(garment(two, 0.0094, move |s| (neckline(s, depth, wide).abs() - 0.0060).max(s.arm - 0.02)).snug(0.032).trim());
            w.push(garment(two, 0.0100, move |s| band(s.arm, sleeve - 0.008, 0.009).max(-s.hole)).trim());
        }
        5 | 7 => {
            let plate = wear.top == 7;
            let c = if plate { hex(METALS[(wear.tier as usize).clamp(1, 13)].0) } else { main };
            let lo = if show < 2 { waist - 0.02 } else { low };
            if show < 2 {
                // a bodice down to the waist for those who want it
                w.push(garment(two, 0.0050, move |s| (lo - s.y).max(s.y - 0.330).max(s.hole)).snug(0.05));
            }
            w.push(garment(c, 0.0085, move |s| (low - s.y).max(sweet(s)).max(s.hole)).snug(0.024).of(if plate { mat::METAL } else { mat::CLOTH }));
            for (y, top) in [(low + 0.006, false), (0.0, true)] {
                w.push(garment(GOLD, 0.0110, move |s| (if top { sweet(s).abs() } else { (s.y - y).abs() } - 0.0048).max(s.hole)).snug(0.024).trim());
            }
            gem(b, 0.405, 0.0, 0.70, two, w);
            if show < 3 {
                straps(b, if plate { LEATHER } else { two }, w);
            }
            w.push(garment(two, 0.0034, move |s| band(s.p.y, n + 0.043, 0.0075)).snug(0.0).trim());
        }
        6 => {
            // two broad bands from the waist over the bust to the neck
            let v = move |s: &Spot| (0.012 + 0.32 * (s.y - low - 0.004).max(0.0) * ease(0.50, 0.42, s.y)).min(0.060) - s.p.x;
            let lo = if show > 1 { low } else { waist - 0.03 };
            w.push(garment(main, 0.0064, move |s| (lo - s.y).max(if s.p.z > -0.02 && s.y > low + 0.004 { v(s) } else { -1.0 }).max(s.p.y - n - 0.012).max(if s.p.z < 0.0 { s.y - 0.380 } else { -1.0 }).max(s.hole + 0.030 * ease(0.36, 0.48, s.y))).snug(0.030));
            w.push(garment(two, 0.0084, move |s| band(s.y, lo + 0.008, 0.008).max(s.hole)).snug(0.030).trim());
            w.push(garment(two, 0.0072, move |s| band(s.p.y, n + 0.014, 0.0110)).snug(0.02).trim());
            gem(b, low + 0.022, 0.0, 0.62, two, w);
        }
        8 | 9 => {
            let coat = wear.top == 9;
            if f || show < 3 {
                if f && show > 1 {
                    w.push(garment(CREAM, 0.0050, move |s| (if coat { waist - 0.04 } else { low } - s.y).max(sweet(s)).max(s.hole)).snug(0.026));
                } else {
                    w.push(shirt(CREAM, waist - 0.05, depth, long, 0.0));
                }
            }
            let lo = if coat { waist - 0.03 } else { if f { low - 0.034 } else { 0.170 } };
            let x = 0.056;
            w.push(garment(main, 0.0, move |s| from(s, lo).max(s.p.y - n - 0.010).max(s.arm - l + 0.05).max(if s.p.z > 0.0 { x - s.p.x } else { -1.0 })).loose(move |s| 0.0148 + folds(s, at.upper)).snug(0.06).of(if coat { mat::CLOTH } else { mat::WOOD }));
            w.push(garment(GOLD, 0.0172, move |s| ((s.p.x - x).abs() - 0.0044).max(lo - s.y).max(s.p.y - n - 0.008).max(-s.p.z).max(s.arm)).snug(0.06).trim());
            w.push(garment(two, 0.0185, move |s| band(s.p.x - 0.18 * (s.y - sh + 0.12).max(0.0), x + 0.020, 0.017).max(sh - 0.17 - s.y).max(s.p.y - n - 0.006).max(-s.p.z).max(s.arm)).snug(0.06).trim());
            w.push(garment(two, 0.0185, move |s| band(s.arm, l - 0.072, 0.019).max(-s.hole)).trim());
            if coat {
                hang(&|| open_skirt(b, waist - 0.01, 0.74, 0.13, 0.010, main, Some(GOLD), 22, 104, 0.62));
            }
        }
        11 => {
            // ribbed knitwear with a wide scoop, sleeves of its own on the upper arms and a collar to match
            let lo = if show < 2 { waist - 0.03 } else { low - 0.006 };
            let d = [0.050, 0.098, 0.128, 0.146][k];
            w.push(garment(main, 0.0050, move |s| (lo - s.y).max(neckline(s, d, 0.066)).max(s.hole + 0.010 - 0.030 * ease(0.36, 0.48, s.y))).snug(0.028).of(mat::KNIT));
            w.push(garment(main.lit(1.25), 0.0066, move |s| (neckline(s, d, 0.066).abs() - 0.0030).max(s.hole + 0.010 - 0.030 * ease(0.36, 0.48, s.y))).snug(0.028).trim());
            w.push(garment(main, 0.0052, move |s| band(s.arm, 0.088, if show == 0 { 0.060 } else { 0.026 }).max(-s.hole).max(s.off - 0.014)).snug(0.0).of(mat::KNIT));
            w.push(garment(main, 0.0040, move |s| band(s.p.y, n + 0.036, 0.0145)).snug(0.0).of(mat::KNIT).trim());
        }
        12 | 13 => {
            // closed at the neck, with an opening over the bust
            let (m, r) = b.chest();
            let halter = wear.top == 13;
            let grow: f32 = [0.0f32, 0.75, 1.0, 1.15][k];
            let (rx, ry) = ((if halter { 0.030f32 } else { 0.046 } * grow).max(0.001), (if halter { 0.046f32 } else { 0.031 } * grow).max(0.001));
            let cy = m.y + r * if halter { 0.62 } else { 0.60 };
            let key = move |s: &Spot| if grow > 0.0 && s.p.z > 0.0 { (1.0 - (s.p.x / rx).hypot((s.y - cy) / ry)) * rx.min(ry) } else { -1.0 };
            let lo = if halter && show > 1 { low - 0.004 } else { waist - 0.05 };
            let side = move |s: &Spot| if halter { s.hole + 0.034 * ease(0.36, 0.48, s.y) + 0.034 * ease(0.43, 0.49, s.y) } else { s.arm - long };
            w.push(garment(main, 0.0052, move |s| if halter { lo - s.y } else { from(s, lo) }.max(s.p.y - n - 0.030).max(key(s)).max(side(s))).snug(0.026));
            if halter {
                w.push(garment(two, 0.0072, move |s| (key(s).abs() - 0.0034).max(-s.p.z)).snug(0.026).trim());
                w.push(garment(two, 0.0074, move |s| band(s.y, lo + 0.008, 0.008).max(s.hole)).snug(0.026).trim());
                w.push(garment(GOLD, 0.0062, move |s| band(s.p.y, n + 0.034, 0.0085)).snug(0.0).of(mat::METAL).trim());
                gem(b, n - at.hip.y + 0.012, 0.0, 0.62, two, w);
                // airy sleeves held by rings of gold
                w.push(garment(CREAM.mix(two, 0.18), 0.0, move |s| (0.060 - s.arm).max(s.arm - 0.225).max(-s.hole).max(s.off - 0.056)).snug(0.0).loose(|s| 0.006 + 0.036 * bump(s.arm, 0.150, 0.080) + 0.0014 * (s.p.z * 260.0).sin()));
                for t in [0.064, 0.222] {
                    w.push(garment(GOLD, 0.0110, move |s| band(s.arm, t, 0.0075).max(-s.hole).max(s.off - 0.020)).snug(0.0).of(mat::METAL).trim());
                }
            } else {
                // a harness of narrow straps that meet in a ring
                let y0 = low - 0.012;
                w.push(garment(two, 0.0086, move |s| band(s.y, y0, 0.0055).max(s.hole)).snug(0.040).trim());
                w.push(garment(two, 0.0086, move |s| ((s.y - y0 + 0.75 * s.p.x).abs() * 0.8 - 0.0052).max(s.y - y0).max(0.10 - s.y).max(-s.p.z).max(s.hole)).snug(0.040).trim());
                w.push(garment(two, 0.0086, move |s| band(s.p.x, 0.092, 0.0052).max(y0 - s.y).max(s.hole)).snug(0.026).trim());
                let p = b.ring(at.hip.y + y0, 0.0, 0.0125);
                w.push(garment(STEEL, 0.0, |_| 1.0).with(move |_, x| { let q = x - p; (q.x.hypot(q.y) - 0.0125).hypot(q.z) - 0.0030 }).of(mat::METAL).trim().detail(0.36));
            }
        }
        14 => {
            // a corset with a bandeau, seamed in gold all the way down
            let lo = waist - 0.05;
            w.push(garment(main, 0.0056, move |s| (lo - s.y).max(sweet(s)).max(s.hole)).snug(0.030).of(mat::WOOD));
            w.push(garment(GOLD, 0.0076, move |s| (sweet(s).abs() - 0.0044).max(s.hole)).snug(0.030).trim());
            w.push(garment(GOLD, 0.0072, move |s| band(s.p.x, 0.030 + 0.10 * (s.y - 0.16).max(0.0), 0.0032).max(lo - s.y).max(sweet(s)).max(-s.p.z)).snug(0.030).trim());
            w.push(garment(two, 0.0068, move |s| band(s.y, low - 0.012, 0.0065).max(s.hole)).snug(0.034).trim());
            // gloves to above the elbow
            if show > 0 {
                w.push(garment(main, 0.0042, move |s| (at.upper - 0.085 - s.arm).max(s.arm - l + 0.004).max(-s.hole)).of(mat::WOOD));
                w.push(garment(GOLD, 0.0066, move |s| band(s.arm, at.upper - 0.082, 0.0055).max(-s.hole)).trim());
            } else {
                w.push(shirt(CREAM, waist - 0.05, 0.05, long, 0.0));
            }
        }
        _ => w.push(shirt(CREAM, waist - 0.05, depth, long, 0.0)),
    }
}
/// Straps over the shoulders.
fn straps(b: &Body, c: Rgb, w: &mut Vec<Garment>) {
    let at = b.at;
    w.push(garment(c, 0.0060, move |s| band(s.p.x, 0.084 + 0.10 * (at.shoulder.y - s.p.y).max(0.0) * 0.1, 0.0085).max(at.hip.y + if s.p.z > 0.0 { 0.430 } else { 0.380 } - s.p.y).max(s.hole)).snug(0.03).trim());
}
fn button(b: &Body, y: f32, w: &mut Vec<Garment>) {
    let p = b.ring(b.at.hip.y + y, 0.0, 0.0150);
    w.push(garment(GOLD, 0.0, |_| 1.0).with(move |_, x| egg(x, p, v3(0.0075, 0.0075, 0.0045))).of(mat::METAL).trim().detail(0.36));
}
/// The lower half: skirt or trousers, stockings and shoes.
fn own_bottom(b: &Body, main: Rgb, wear: &Wear, show: u8, hang: Hang, w: &mut Vec<Garment>) {
    let f = b.b.female;
    let at = b.at;
    let two = wear.accent;
    let shin = at.thigh + at.shin;
    // with a bare waist it sits lower
    let bare = f && show > 1 && matches!(wear.top, 4..=7 | 11 | 13);
    let y = if f { if bare { 0.095 } else { 0.150 } } else { 0.090 };
    let cut_ = [0.0, 0.0, 0.010, 0.030][show.min(3) as usize];
    match wear.bottom {
        1 => hang(&|| skirt(b, y, 0.300 - cut_ + (y - 0.150), 0.115, 0.0190, two, Some(main), 30, 100).check(main.lit(0.80))),
        2 => hang(&|| skirt(b, y, 0.295 - cut_ + (y - 0.150), 0.175, 0.0060, two, Some(GOLD), 28, 100)),
        3 => hang(&|| skirt(b, y, 0.275 - cut_ + (y - 0.150), 0.040, 0.0, two.lit(0.8), Some(two.lit(0.55)), 26, 100)),
        4 => {
            hang(&|| skirt(b, y, 0.310 - cut_ + (y - 0.150), 0.150, 0.0140, CREAM, Some(two), 28, 100));
            hang(&|| skirt(b, y + 0.004, 0.205 - cut_ + (y - 0.150), 0.165, 0.0140, two, Some(GOLD), 28, 104));
        }
        5 => hang(&|| open_skirt(b, y, 0.84 + (y - 0.150), 0.150, 0.0150, two, Some(GOLD), 28, 100, 0.42)),
        6 => {
            w.push(legs(two, y + 0.01, if f { 0.115 } else { at.thigh - 0.02 }, 0.0070));
            let t = if f { 0.108 } else { at.thigh - 0.026 };
            w.push(garment(two.lit(1.3), 0.0095, move |s| band(s.leg, t, 0.008).max(s.hole).max(s.y + 0.02)).snug(0.012).trim());
        }
        7 => {
            w.push(garment(two, 0.0058, move |s| (s.y - y - 0.005).max(s.hole).max(-0.115 + 0.42 * (s.p.x - 0.03).max(0.0) - s.y)).snug(0.030));
            w.push(garment(two.lit(1.3), 0.0080, move |s| band(s.y, y - 0.004, 0.008).max(s.hole)).snug(0.030).trim());
        }
        8 => hang(&|| open_skirt(b, y - 0.01, 0.42 + (y - 0.150), 0.085, 0.0120, two, Some(GOLD), 24, 100, 0.30)),
        9 => {
            w.push(garment(two, 0.0052, move |s| (s.y - 0.040).max(s.hole).max(-0.115 + 0.62 * (s.p.x - 0.02).max(0.0) - s.y)).snug(0.026));
            w.push(garment(GOLD, 0.0074, move |s| band(s.y, 0.038, 0.0045).max(s.hole)).snug(0.026).trim());
            for q in [1.35f32, -1.35] {
                gem(b, 0.036, q, 0.55, two, w);
            }
        }
        10 => {
            hang(&|| skirt(b, y, 0.265 - cut_ + (y - 0.150), 0.095, 0.0240, LEATHER.lit(0.8), Some(hex(METALS[1].0)), 18, 100));
            hang(&|| skirt(b, y + 0.004, 0.135 + (y - 0.150) * 0.5, 0.105, 0.0200, hex(METALS[(wear.tier as usize).clamp(1, 13)].0), Some(GOLD), 18, 104));
        }
        12 => {
            // the lower part of a bodysuit, cut high, with a long skirt behind
            w.push(garment(main, 0.0042, move |s| (s.y - y + 0.010).max(s.hole).max(-0.115 + 0.62 * (s.p.x - 0.02).max(0.0) - s.y)).snug(0.030).of(mat::WOOD));
            w.push(garment(GOLD, 0.0076, move |s| ((-0.108 + 0.62 * (s.p.x - 0.02).max(0.0) - s.y).abs() * 0.85 - 0.0038).max(s.hole).max(0.022 - s.p.x)).snug(0.030).trim());
            hang(&|| open_skirt(b, y - 0.005, 0.86, 0.120, 0.0120, two, Some(GOLD), 20, 100, 1.35));
        }
        13 => {
            hang(&|| skirt(b, y, 0.262 - cut_ + (y - 0.150), 0.070, 0.0030, two.lit(0.90), Some(two.lit(1.30)), 28, 100));
            hang(&|| wrap(b, y + 0.002, 0.272 - cut_ + (y - 0.150), two));
        }
        11 => w.push(legs(if f { two } else { two.lit(0.75) }, y + 0.01, shin - 0.10, 0.0062)),
        _ => hang(&|| skirt(b, y, 0.295 - cut_ + (y - 0.150), 0.120, 0.0200, two, Some(two.mix(hex(0xffffff), 0.55)), 30, 100)),
    }
    if !matches!(wear.bottom, 7 | 9 | 12) {
        belt(y + 0.010, w, LEATHER.lit(0.7), b);
    }
    let leg = wear.leg;
    if f && wear.bottom != 11 {
        match wear.legs {
            1 | 2 => {
                w.push(stockings(leg, 0.185));
                w.push(garment(leg.lit(1.4).mix(two, 0.35), 0.0052, |s| band(s.leg, 0.192, 0.0095).max(s.hole).max(s.y + 0.09)).snug(0.012).trim());
                if wear.legs == 2 {
                    w.push(garment(leg, 0.0040, |s| (((s.round - 0.55).abs().min((s.round - 2.5).abs())) * 0.085 - 0.0045).max(s.leg - 0.19).max(s.hole).max(s.y - 0.05).max(-s.leg)).snug(0.012).trim());
                }
            }
            3 => w.push(garment(leg.mix(CREAM, 0.12), 0.0020, |s| (s.y - 0.02).max(s.hole)).snug(0.012)),
            4 => {
                let mut g = garment(leg, 0.0022, |s| (s.y - 0.02).max(s.hole)).snug(0.012);
                g.mat = mat::NET;
                g.trim = true;
                w.push(g);
            }
            5 => {
                for t in [0.105, 0.145, 0.185] {
                    w.push(garment(leg.mix(LEATHER, 0.5), 0.0062, move |s| band(s.leg, t, 0.0070).max(s.hole).max(s.y + 0.08)).snug(0.012).of(mat::WOOD).trim());
                }
            }
            6 => {
                // a stocking on one leg and a strap on the other
                w.push(garment(leg, 0.0028, |s| (0.150 - s.leg).max(s.hole).max(s.y + 0.09).max(-s.p.x * s.side)).snug(0.012));
                w.push(garment(GOLD, 0.0052, |s| band(s.leg, 0.156, 0.0060).max(s.hole).max(s.y + 0.08).max(-s.p.x * s.side)).snug(0.012).trim());
                for t in [0.140, 0.158] {
                    w.push(garment(leg.mix(LEATHER, 0.3), 0.0056, move |s| band(s.leg, t, 0.0052).max(s.hole).max(s.y + 0.08).max(s.p.x * s.side)).snug(0.012).of(mat::WOOD).trim());
                }
            }
            _ => {}
        }
    }
    let c = wear.shoe;
    match wear.shoes {
        0 => boots(b, c, 0.17, Some(c.lit(1.35)), w),
        1 => boots(b, c, if f { 0.39 } else { 0.36 }, Some(c.lit(1.35)), w),
        2 => boots(b, c, 0.60, Some(GOLD), w),
        3 => {
            boots(b, c, 0.055, None, w);
            w.push(garment(c, 0.0065, move |s| band(s.leg, shin - 0.055, 0.0065).max(s.hole).max(s.y + 0.1)).snug(0.02).trim());
            heel(b, c.lit(0.6), w);
        }
        4 => {
            sandal(b, c, w);
        }
        _ => {}
    }
}
fn heel(b: &Body, c: Rgb, w: &mut Vec<Garment>) {
    let x = b.foot_x();
    w.push(garment(c, 0.0, |_| 1.0).with(move |_, p| { let q = v3(p.x.abs() - x, p.y, p.z); cut(rod(v3(0., 0.052, -0.052), v3(0., 0.0, -0.060), 0.020, 0.011).dist(q), -q.y, 0.002) }).trim());
}
/// A sole and a few straps.
fn sandal(b: &Body, c: Rgb, w: &mut Vec<Garment>) {
    let x = b.foot_x();
    let shin = b.at.thigh + b.at.shin;
    let k = if b.b.female { 1.0 } else { 1.10 };
    w.push(
        garment(c.lit(0.7), 0.0, |_| 1.0)
            .with(move |_, p| {
                let q = v3(p.x.abs() - x, p.y, p.z) * (1.0 / k);
                let q = v3(q.x - q.z.max(0.0) * 0.10, q.y, q.z);
                let o = rod(v3(0., 0.008, -0.034), v3(0.003, 0.008, 0.138), 0.037, 0.040).flat(v3(1.02, 1., 1.)).dist(q);
                cut(o, (q.y - 0.009).max(-q.y - 0.002), 0.002) * k
            })
            .trim(),
    );
    w.push(garment(c, 0.0055, move |s| (s.p.y - 0.075).max(-s.p.y).max(((s.p.z - 0.085).abs() - 0.0085).min((s.p.z - 0.035 + (0.05 - s.p.y) * 0.4).abs() - 0.0070))).snug(0.01).of(mat::WOOD).trim());
    for t in [0.05, 0.095, 0.140] {
        w.push(garment(c, 0.0050, move |s| band(s.leg + 0.02 * s.p.z * 6.0, shin - t, 0.0060).max(s.hole).max(s.y + 0.1)).snug(0.012).of(mat::WOOD).trim());
    }
}
/// A round brooch at each end of the cape.
fn clasp(b: &Body, w: &mut Vec<Garment>, from: f32) {
    let p = pin(b, from);
    let out = v3(p.x, 0., p.z).norm();
    let c = p + out * 0.004;
    w.push(
        garment(GOLD, 0.0, |_| 1.0)
            .with(move |_, p| {
                let q = v3(p.x.abs(), p.y, p.z) - c;
                let d = q.dot(out);
                egg(v3(q.dot(v3(out.z, 0., -out.x)), q.y, d), Vec3::ZERO, v3(0.021, 0.021, 0.010))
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
        let x = s.p.x * s.side;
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
