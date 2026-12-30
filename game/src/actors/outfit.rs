//! The wardrobe. Every garment is cut from the body's own shape; skirts and capes hang freely.

use super::body::*;
use super::tailor;
use super::person::{Look, Wear, BASE};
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
        // Stay inside the gap between the hip and the arm on broad figures.
        let mut r = if y <= self.at.hip.y + 0.17 { 0.235f32 } else { 0.30 };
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
    let rows = ((len / 0.046) as usize).clamp(8, 15);
    Drape::new(Cut { kind: Kind::Skirt, cols, rows, closed: true, bone: HIPS, stiff: if len < 0.5 { 20.0 } else { 9.0 }, colour, trim, pleats, part }, |u, t| {
        skirt_point(b, top, len, flare, pleats, part, u, t)
    })
}
fn skirt_point(b: &Body, top: f32, len: f32, flare: f32, pleats: f32, part: u8, u: f32, t: f32) -> Vec3 {
    let angle = u * TAU;
    let layer = if part == 104 { 0.007 } else { 0.0 };
    let y = b.at.hip.y + top - len * t;
    // Follow the actual cross section down to the seat. The first ring
    // is buried in the waistband. Flare and pleats grow below the seam.
    let fall = ease(0.0, 0.58, t);
    let out = 0.004 + layer + fall * (0.004 + pleats * 0.72);
    let a = b.ring(y.max(b.at.hip.y - 0.04), angle, out);
    let h = widest(b, angle, out);
    let k = ease(0.045, -0.04, y - b.at.hip.y);
    let radius = lerp(a.flat(), h.flat().max(a.flat()), k) + flare * t * t;
    v3(angle.sin() * radius, y - b.at.hip.y, angle.cos() * radius)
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
    let rows = ((len / 0.065).ceil() as usize).clamp(8, 17);
    let pins: Vec<Vec3> = (0..=60)
        .map(|i| {
            // along the shoulders from the left around the back
            pin(b, lerp(from, TAU - from, i as f32 / 60.0)) - v3(0., at.chest, 0.)
        })
        .collect();
    let w = at.shoulder.x + if from > 1.5 { 0.045 } else { 0.075 };
    Drape::new(Cut { kind: Kind::Cape, cols: 21, rows, closed: false, bone: CHEST, stiff: 3.0, colour, trim, pleats: 0.004, part }, move |u, t| {
        let p = pins[(u * 60.0).round() as usize];
        let x = lerp(1.0, -1.0, u);
        let q = v3(x * w * (1.0 + 0.45 * t), p.y - len * t, -0.155 - 0.10 * t + 0.070 * x * x * x * x);
        let mut point = p.lerp(q, ease(0.0, 0.22, t));
        point.y = q.y;
        point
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
    let x = b.foot_x();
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
    wear.push(garment(colour, 0.0170, move |s| band(s.y, y, 0.017).max(s.hole)).snug(0.035).of(mat::WOOD).trim());
    let z = b.ring(b.at.hip.y + y, 0.0, 0.0200).z;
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
    for piece in &mut d { piece.design(tailor::Pattern::hanging(l,piece.kind)); }
    if let Some(r) = tail_gap(l) {
        for piece in &mut d {
            match piece.kind {
                Kind::Skirt => piece.tail_opening(r),
                Kind::Cape => piece.cape_vent(b.at.hip.y-b.at.chest, r*1.9+0.012),
                Kind::Scarf => (),
            }
        }
    }
    // skirts first, so that a cape knows what it lies on
    d.sort_by_key(|q| q.kind == Kind::Cape);
    Dressed { wear, drapes: d }
}
impl Wear {
    pub fn base_layers(&self) -> (bool, bool) {
        (self.chosen && self.bra, self.chosen && self.briefs)
    }
}

/// What the clothes someone wears do to a bust, and whether they end on it.
pub fn hold(l: &Look) -> (Hold, bool) {
    let w = &l.wear;
    let o = match (w.chosen, w.own) {
        (true, 1) => Outfit::Regalia,
        (true, 2) => Outfit::Own,
        _ => l.outfit,
    };
    let support = match w.lingerie[0] {
        1 | 2 | 6 => Hold::Lifted,
        3 => Hold::Apart,
        4 => Hold::Band,
        5 | 7 => Hold::Pressed,
        _ => Hold::Held,
    };
    match o {
        Outfit::Own => match w.top {
            BASE if !w.base_layers().0 => (Hold::Free, false),
            BASE => (support, false),
            0 | 4 | 10 if w.bra => (support, false),
            0 | 4 | 10 => (Hold::Free, false),
            2 | 7 | 14 => (Hold::Lifted, true),
            3 => (Hold::Band, true),
            5 | 16 | 25 => (Hold::Pressed, true),
            26 | 28 | 30 | 38 => (Hold::Pressed, false),
            27 | 29 | 37 => (Hold::Lifted, false),
            6 | 20 => (Hold::Apart, false),
            21 => (Hold::Pressed, false),
            23 => (Hold::Pressed, true),
            22 | 24 => (Hold::Lifted, false),
            8 | 9 if w.show > 1 => (Hold::Band, true),
            8 | 9 => (Hold::Free, false),
            12 | 19 => (Hold::Pressed, false),
            13 | 17 => (Hold::Lifted, false),
            15 => (Hold::Flat, false),
            18 => (Hold::Band, true),
            _ => (Hold::Held, false),
        },
        Outfit::Traveller | Outfit::Villager | Outfit::Miss => (Hold::Lifted, false),
        Outfit::Gown => (Hold::Pressed, true),
        Outfit::Knight | Outfit::Guard => (Hold::Flat, false),
        Outfit::Regalia => (Hold::Lifted, w.show > 1),
        Outfit::Smith => (Hold::Free, false),
        _ => (Hold::Held, false),
    }
}
type Hang<'a> = &'a mut dyn FnMut(&dyn Fn() -> Drape);
/// Metal and its edge, better with every tier.
pub(crate) const METALS: [(u32, u32); 14] = [(0xa79c94, 0xc99a45), (0xb4bfcc, 0xdba544), (0xcfdbe6, 0xdba544), (0xa9d3e6, 0xe0b04a), (0x8f7fb0, 0xd478e8), (0xf3d48f, 0xe0683c), (0xd2555a, 0xffd76a), (0xbff0ee, 0x4fe0d0), (0xdfe3ff, 0x7a8cff), (0x7f98d8, 0xfff27a), (0x5b6b62, 0x6fffb0), (0xffb347, 0xff5a3c), (0xfff3d8, 0xff8ad8), (0xffffff, 0x8ff0ff)];
/// The metal and the trim of an armour, whatever manner it is made in.
pub(crate) fn metals(n: u8) -> (u32, u32) {
    let m = lore::arms::manner('a', n as usize);
    if m.name.is_empty() { METALS[lore::arms::tier(n as usize)] } else { (m.look[0], m.look[1]) }
}
fn tail_gap(l: &Look) -> Option<f32> {
    match l.extra.kin {
        1 => Some(0.028), 2 => Some(0.038), 3 => Some(0.048), 4|5 => Some(0.044), 6 => Some(0.022),
        _ if l.build.race == Race::Demon => Some(0.022), _ => None,
    }
}
pub(super) fn make(b: &Body, look: &Look, hang: Hang) -> Vec<Garment> {
    let (main, second, wear) = (look.main, look.second, look.wear);
    let o = match (wear.chosen, wear.own) {
        (true, 1) => Outfit::Regalia,
        (true, 2) => Outfit::Own,
        _ => look.outfit,
    };
    let mut w = Vec::new();
    let (top, bottom) = wear.base_layers();
    foundation(b, top, bottom, wear.lingerie, &mut w);
    let mut set = whole(b, o, main, second, &wear, hang);
    if o != Outfit::Own { tailor::Pattern::suit(o).set(&mut set); }
    w.extend(set);
    if wear.jacket > 0 && wear.own == 2 {
        let start = w.len();
        let jacket = wear.jacket_colour.unwrap_or(wear.accent);
        let hem = match wear.jacket {1 => b.low().min(0.28), 2 | 4 => 0.112, 5 => 0.038, 6 => 0.165, _ => 0.064};
        let neck = b.at.neck;
        let sleeve = b.at.upper + match wear.jacket {1 => -0.082, 4 => -0.18, 6 => 0.048, _ => b.at.fore - 0.034 };
        let cut = wear.jacket;
        let open = move |s:&Spot| (match cut {
            4 => 0.026 + 0.125*ease(0.17,0.45,s.y),
            5 => 0.008 + 0.105*ease(0.33,0.47,s.y),
            6 => 0.019 + 0.038*ease(0.28,0.41,s.y),
            7 => 0.052 + 0.084*ease(0.31,0.46,s.y),
            _ => 0.070 + 0.060*ease(0.25,0.48,s.y),
        } - s.p.x).min(s.p.z);
        let edge = move |s:&Spot| from(s,hem).max(s.p.y-neck-0.007).max(s.arm-sleeve).max(open(s));
        w.push(garment(jacket,0.020,edge).snug(0.032));
        let braid = match cut { 4|6 => GOLD, 7 => CREAM, _ => main.lit(1.18) };
        if cut >= 4 {
            w.push(garment(braid,0.023,move |s| edge(s).max((s.y-hem-0.032).abs()-0.007).max(-s.hole)).snug(0.032).trim());
        }
        w.push(garment(braid,0.0225,move |s| edge(s).max(-edge(s)-0.011)).snug(0.032).trim());
        tailor::JACKET.item(wear.jacket).set(&mut w[start..]);
        if matches!(cut,3|7) { hang(&|| open_skirt(b,hem+0.006,if cut==7 {0.73} else {0.57},0.095,0.012,jacket,Some(main),22,104,0.62).cut_from(tailor::JACKET.item(wear.jacket))); }
    }
    if let Some(radius) = tail_gap(look) {
        for piece in &mut w {
            let old = std::mem::replace(&mut piece.edge, Box::new(|_| 1.));
            piece.edge = Box::new(move |s| {
                let edge = old(s);
                if s.p.z < -0.04 && s.y < 0.11 { edge.max(radius - s.p.x.hypot(s.y-0.045)) } else { edge }
            });
        }
    }
    if wear.chosen {
        let (metal, edge) = metals(wear.tier);
        if wear.tier > 1 && !matches!(o, Outfit::Knight) {
            pauldrons(b, hex(metal), hex(edge), &mut w);
        }
        if let Some(c) = wear.scarf {
            let start = w.len();
            scarf(b, c, &mut w);
            tailor::SCARF.item(wear.scarf_cut).set(&mut w[start..]);
            hang(&|| scarf_end(b, c, wear.scarf_cut));
        }
    }
    if wear.slung > 0 {
        let caped = if wear.chosen { wear.cape.is_some() } else { matches!(o, Outfit::Traveller | Outfit::Knight | Outfit::Mage | Outfit::Ranger | Outfit::Regalia) };
        sling(b, wear.slung, caped, &mut w);
    }
    w
}
/// What is carried on the back hangs in a broad strap over one shoulder and under the other arm, outside of everything else
/// that is worn: 1 over the left shoulder, 2 over the right one, 3 both. Under a cape nobody sees it, and it would only come
/// through the cloth there.
fn sling(b: &Body, which: u8, caped: bool, w: &mut Vec<Garment>) {
    type Way = std::sync::Arc<dyn Fn(&Spot) -> f32 + Send + Sync>;
    // the strap asks the clothes under it how far out they reach, and so they have to be shared with it
    let share = |f: &mut Box<dyn Fn(&Spot) -> f32 + Send + Sync>| -> Way {
        let way: Way = std::mem::replace(f, Box::new(|_| 1.0)).into();
        let same = way.clone();
        *f = Box::new(move |s| same(s));
        way
    };
    let under: Vec<(Way, Way)> = w.iter_mut().filter(|g| g.extra.is_none()).map(|g| (share(&mut g.edge), share(&mut g.out))).collect();
    let under = std::sync::Arc::new(under);
    let sh = b.at.shoulder.y - b.at.hip.y;
    for side in [1.0f32, -1.0] {
        if which & if side > 0.0 { 1 } else { 2 } == 0 {
            continue;
        }
        // in the middle of the chest where the two would meet, the one over the left shoulder lies on top
        let line = move |s: &Spot| s.p.x * s.side * side * 0.80 - (s.y - 0.30) * 0.60;
        let edge = move |s: &Spot, wide: f32| (line(s).abs() - wide).max(s.y - sh - 0.05).max(0.02 - s.y).max(s.hole - 0.01).max(if caped { -0.035 - s.p.z } else { -1.0 });
        let over = |more: f32| {
            let under = under.clone();
            let more = more + if side > 0.0 && which == 3 { 0.003 } else { 0.0 };
            move |s: &Spot| under.iter().map(|(e, o)| {
                let k = ease(0.010, 0.0, e(s));
                if k > 0.0 { o(s) * k } else { 0.0 }
            }).fold(0.0, f32::max) + more
        };
        w.push(garment(LEATHER.lit(0.62), 0.0, move |s| edge(s, 0.0175)).loose(over(0.0050)).snug(0.06).of(mat::WOOD).trim());
        // sewn along both sides
        w.push(garment(LEATHER.lit(1.15), 0.0, move |s| (line(s).abs() - 0.0128).abs().max(edge(s, 0.0175)) - 0.0016).loose(over(0.0062)).snug(0.06).of(mat::WOOD).trim());
    }
}
/// Independent cuts with a shared palette for matching sets. All curves are
/// in body space so the lace and straps move with the cloth.
fn foundation(b: &Body, top: bool, bottom: bool, styles: [u8; 2], w: &mut Vec<Garment>) {
    let female = b.b.female;
    let [bra, brief] = if female || styles == [u8::MAX; 2] { styles } else { [0, 0] };
    let palette = |id| match id {
        255 => (hex(0xffffff), hex(0xffffff)),
        1 => (hex(0x9d3459), hex(0xffb7bc)),
        2 => (hex(0x202441), hex(0xbb9a59)),
        3 => (hex(0xf8e4bc), hex(0xc16e67)),
        4 => (hex(0x195257), hex(0xbde9cf)),
        5 => (hex(0x601633), hex(0xe4aa74)),
        6 => (hex(0x125555), hex(0xffd697)),
        7 => (hex(0x272042), hex(0xc3b7eb)),
        8 => (hex(0x21182e), hex(0xba98d8)),
        9 => (hex(0x982e51), hex(0xf7baa1)),
        10 => (hex(0x17555c), hex(0xe4c782)),
        _ => (hex(0x443650), hex(0xd7b0aa)),
    };
    let fabric = |id| if (8..=10).contains(&id) { mat::SHEER } else if matches!(id, 1 | 5) { mat::LACE } else { mat::CLOTH };
    let lace = |s: &Spot| 0.0035 * (s.round * 32.).cos();
    if top && female {
        let (c, piping) = palette(bra);
        let (m, r) = b.chest();
        let low = if b.b.female { b.low() - match bra { 5 => 0.079, 7 => 0.055, 4 => 0.035, _ => 0.014 } } else { 0.095 };
        let neckline = move |s: &Spot| {
            let front = ease(0.0, 0.055, s.p.z);
            let dip = bump(s.p.x, 0., 0.045) * front;
            let peak = bump(s.p.x, m.x, 0.057) * front;
            let edge = match bra {
                8..=10 => 0.035 * peak - 0.056 * dip + lace(s),
                1 => 0.024 * peak - 0.078 * dip + lace(s),
                2 => -0.019 + 0.008 * peak - 0.024 * dip,
                3 => 0.061 * peak - 0.050 * dip - 0.020,
                4 => 0.029 - 0.022 * dip,
                5 => 0.012 * peak - 0.046 * dip + lace(s),
                6 => 0.034 * peak - 0.041 * dip + lace(s),
                7 => 0.009 - 0.042 * dip + 0.016 * peak,
                _ => -0.023 * dip,
            };
            s.y - (m.y + r * 0.66 + edge).min(0.467)
        };
        let hem = move |s: &Spot| low - s.y + if bra == 5 { lace(s) + 0.027 * (s.round * 2.).sin().abs() } else { 0. };
        let cup = move |s: &Spot| hem(s).max(neckline(s)).max(s.hole);
        w.push(garment(c, 0.0028, cup).of(fabric(bra)).snug(0.008).detail(0.74));
        w.push(garment(piping, 0.0038, move |s| {
            let rim = if bra == 0 { 1. } else { band(neckline(s), -0.006, 0.0035) };
            let seam = match bra {
                5 => band(s.p.x, 0.056, 0.003).max(s.y - m.y + r * 0.55),
                8..=10 => band(s.y + 0.38 * s.p.x, m.y + 0.006, 0.003).max(-s.p.z),
                6 => band((s.p.x - m.x).hypot(s.y - m.y), r * 0.84, 0.004).max(s.y - m.y).max(-s.p.z),
                7 => band(s.y + 0.52 * s.p.x * s.side, m.y - 0.027, 0.006).max(-s.p.z),
                _ => 1.,
            };
            band(hem(s), -0.007, 0.004).min(rim).min(seam).max(cup(s))
        }).snug(0.008).trim());
        let width = match bra { 4 => 0.022, 7 => 0.016, 1 | 3 | 6 => 0.0055, _ => 0.009 };
        let x = if bra == 3 { m.x } else if bra == 2 { 0.107 } else { 0.086 };
        w.push(garment(c, 0.0030, move |s| band(s.p.x, x, width).max(-neckline(s) - 0.008).max(s.hole)).snug(0.008).trim());
    }
    if bra != 255 { tailor::BRA.item(bra).set(w); }
    let start = w.len();
    if bottom {
        let (c, piping) = palette(brief);
        let rise = match brief { 2 | 3 => 0.016, 5 => 0.115, _ if !b.b.female => 0.060, _ => 0.038 };
        let waist = move |s: &Spot| s.y - rise + match brief {
            1 | 3 => 0.039 * (s.round * 2.).cos(),
            2 => 0.012 * (s.round * 2.).cos(),
            5 | 8..=10 => lace(s),
            _ => 0.,
        };
        // Narrow back on the two string cuts, joined to a continuous waistband.
        let leg = move |s: &Spot| {
            let x = s.p.x;
            let front = ease(-0.02, 0.035, s.p.z);
            let y = match brief {
                1 | 3 => {
                    let strap = if brief == 3 { 0.007 } else { 0.017 };
                    let panel = (x - 0.021).max(0.) * if brief == 3 { 1.52 } else { 1.15 };
                    let back = (x - strap).max(0.) * 6.;
                    (-0.127 + lerp(back, panel, front) - s.y).min(-waist(s) - strap * 1.55)
                }
                2 => -0.127 + (x - 0.022).max(0.) * (0.62 + 0.23 * front) - s.y,
                4 => -0.153 + 0.02 * x - s.y,
                5 | 8..=10 => -0.124 + (x - 0.025).max(0.) * 0.63 - s.y + lace(s),
                _ => -0.122 + (if female { 0.46 } else { 0.08 }) * (x - 0.026).max(0.) - s.y,
            };
            y.max(s.hole)
        };
        w.push(garment(c, 0.0027, move |s| waist(s).max(leg(s))).of(fabric(brief)).snug(0.009).detail(0.72));
        w.push(garment(piping, 0.0038, move |s| {
            let trim = if matches!(brief, 1 | 2 | 5..=10) { band(leg(s), -0.006, 0.0035) } else { 1. };
            band(waist(s), -0.006, 0.0035).min(trim).max(waist(s)).max(leg(s))
        }).snug(0.009).trim());
    }
    if brief != 255 { tailor::BRIEF.item(brief).set(&mut w[start..]); }
}

/// Transfer only the fine surface details that stretch fabric would follow.
fn fitted(pieces: &mut [Garment], amount: f32) {
    for g in pieces.iter_mut().filter(|g| !g.trim && g.snug > 0.0 && g.snug <= 0.032) {
        g.relief = amount;
        g.detail = g.detail.min(0.74);
    }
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
fn scarf_end(b: &Body, c: Rgb, cut: u8) -> Drape {
    let (length, width, trim) = match cut {
        1 => (0.31, 0.060, Some(GOLD)),
        2 => (0.59, 0.092, Some(CREAM)),
        _ => (0.49, 0.074, Some(c.lit(1.35))),
    };
    let at = b.at;
    // A vertical tangent below the fullest part keeps the tail off the abdomen.
    let mut profile = [0.0_f32; 15];
    let mut reach = b.ring(at.neck + 0.020, 0., 0.029).z;
    for (i,z) in profile.iter_mut().enumerate() {
        let y = at.neck - 0.012 - length * i as f32 / 14.0;
        for x in [0.012, 0.045, 0.081] {
            let mut d = 0.34;
            for _ in 0..14 {
                d -= (b.skin(v3(x,y,d), 0.012) - 0.016) * 0.72;
            }
            reach = reach.max(d);
        }
        *z = reach;
    }
    Drape::new(Cut { kind: Kind::Scarf, cols: 5, rows: 15, closed: false, bone: CHEST, stiff: 6.0, colour: c.lit(0.96), trim, pleats: 0.002, part: 120 }, move |u, t| {
        v3(0.009 + width*u, at.neck - at.chest - 0.012 - length*t, profile[(t*14.).round() as usize] + 0.003*(u*PI).sin())
    })
}
fn whole(b: &Body, o: Outfit, main: Rgb, second: Rgb, wear: &Wear, hang: Hang) -> Vec<Garment> {
    // those who choose for themselves also choose whether to wear a cape
    let own = wear.chosen;
    let custom_cape = own && wear.cape_cut > 0;
    let caped = !own || (wear.cape.is_some() && !custom_cape);
    if let Some(c) = wear.cape.filter(|_| custom_cape) {
        let (length, trim) = if wear.cape_cut == 1 { (0.54, CREAM) } else { (1.09, GOLD) };
        let from = if matches!(o, Outfit::Knight | Outfit::Regalia) { BEHIND } else { OVER };
        hang(&|| cape(b, length, c, Some(trim), 110, from));
    }
    let second_cape = wear.cape.filter(|_| own).unwrap_or(second);
    let show = if own { wear.show } else { 1 };
    let deeper = [-0.06, 0.0, 0.030, 0.045][show.min(3) as usize];
    let (metal, edge) = if own { let m = metals(wear.tier); (hex(m.0), hex(m.1)) } else { (STEEL, GOLD) };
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
                if !own { w.push(under(DARK)); }
                w.push(garment(CREAM, 0.0, move |s| from(s, 0.10).max(neckline(s, 0.125 + deeper, 0.085)).max(s.arm - l + 0.018)).loose(move |s| 0.0042 + 0.017 * bump(s.arm, 0.10, 0.085) * ease(-0.02, 0.05, s.hole) + 0.012 * bump(s.arm, l - 0.075, 0.055) + folds(s, 0.20)));
                cuffs(b, main, &mut w);
                let vest = second;
                w.push(garment(vest, 0.0105, move |s| (0.122 - s.y).max(s.y - 0.375 - 0.055 * ease(0.2, 1.2, s.round) + 0.030 * bump(s.p.x, 0.0, 0.03)).max(s.hole)).snug(0.05).of(mat::WOOD));
                w.push(garment(GOLD, 0.0146, move |s| band(s.y, 0.372 + 0.055 * ease(0.2, 1.2, s.round) - 0.030 * bump(s.p.x, 0.0, 0.03), 0.0042).max(s.hole)).snug(0.05).trim());
                lacing(b, 0.190, 0.335, &mut w);
                belt(0.130, &mut w, LEATHER.lit(0.8), b);
                hang(&|| skirt(b, 0.130, 0.250, 0.030, 0.0120, main, Some(GOLD), 28, 100));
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
            // The velvet collar and its two bound edges are part of the uniform.
            let collar = move |s: &Spot| n - s.p.y - 0.034 - 0.031 * bump(s.p.x, 0., 0.079) * ease(0., 0.045, s.p.z);
            w.push(garment(main.lit(0.58), 0.012, move |s| collar(s).max(s.p.y - n - 0.022)).snug(0.028));
            for top_edge in [false, true] {
                w.push(garment(GOLD, 0.0145, move |s| {
                    let dist = if top_edge { s.p.y - n - 0.019 } else { collar(s) };
                    (dist.abs() - 0.0038).max(s.hole + 0.01)
                }).snug(0.03).of(mat::METAL).trim());
            }
            // breastplate: a shell with a ridge down the middle
            let top = sh - 0.012;
            w.push(garment(metal, 0.0, move |s| (0.198 - 0.022 * ease(0.8, 0.0, s.round) - s.y).max(s.y - top + 0.045 * bump(s.p.x, 0.0, 0.055)).max(s.hole + 0.010)).loose(move |s| 0.0145 + 0.006 * bump(s.p.x, 0.0, 0.020) * ease(0.0, 0.05, s.p.z)).snug(0.075).of(mat::METAL));
            w.push(garment(GOLD, 0.0, move |s| ((s.y - top + 0.045 * bump(s.p.x, 0.0, 0.055)).abs() - 0.0055).max(s.hole + 0.010)).loose(|s| 0.0168 + 0.006 * bump(s.p.x, 0.0, 0.020) * ease(0.0, 0.05, s.p.z)).snug(0.075).of(mat::METAL).trim());
            // Paired inlaid chevrons follow the fitted shell, including its centre ridge.
            for depth in [0.105,0.135] {
                w.push(garment(edge,0.,move |s| {
                    let x=s.p.x.abs();
                    (s.y-top+depth-x*0.46).abs().max(x-0.144).max(0.045-s.p.z).max(s.hole+0.02)-0.004
                }).loose(|s|0.017+0.006*bump(s.p.x,0.,0.020)).snug(0.075).of(mat::METAL).trim());
            }
            pauldrons(b, metal, edge, &mut w);
            bracers(b, metal, edge, mat::METAL, &mut w);
            belt(waist - 0.045, &mut w, LEATHER, b);
            hang(&|| skirt(b, waist - 0.045, if f { 0.285 } else { 0.40 }, if f { 0.030 } else { 0.065 }, 0.012, main, Some(GOLD), 24, 100));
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
            if !own { w.push(under(DARK)); }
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
            if wear.slung == 0 { strap(b, &mut w); }
            bracers(b, LEATHER, GOLD, mat::WOOD, &mut w);
            belt(waist - 0.05, &mut w, LEATHER.lit(0.7), b);
            hang(&|| skirt(b, waist - 0.05, if f { 0.272 } else { 0.25 }, if f { 0.022 } else { 0.045 }, 0.008, main.lit(0.92), Some(second), 24, 100));
            boots(b, LEATHER.lit(0.85), 0.40, Some(LEATHER.lit(1.2)), &mut w);
            if caped {
                hang(&|| cape(b, 0.82, second_cape, None, 110, OVER));
                clasp(b, &mut w, OVER);
            }
        }
        Outfit::Gown => {
            if !own { w.push(under(main.lit(0.7))); }
            if f {
                let brim = b.edge_line();
                w.push(garment(main, 0.0055, move |s| (0.13 - s.y).max(brim(s)).max(s.hole)).snug(0.030));
                w.push(garment(GOLD, 0.0078, move |s| ((brim(s) + 0.004).abs() - 0.0052).max(s.hole)).snug(0.030).trim());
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
            if !own { w.push(under(DARK)); }
            // a blouse that leaves the shoulders free, a laced corset and a short pleated skirt
            w.push(garment(CREAM, 0.0, move |s| from(s, 0.10).max(neckline(s, 0.115, 0.090)).max(s.arm - at.upper + 0.02)).loose(move |s| 0.0046 + 0.024 * bump(s.arm, 0.115, 0.070) * ease(-0.02, 0.05, s.hole) + folds(s, 0.18)));
            w.push(garment(second, 0.0, move |s| band(s.arm, at.upper - 0.030, 0.009).max(-s.hole)).loose(|_| 0.0075).trim());
            w.push(garment(main, 0.0105, move |s| (0.150 - s.y).max(s.y - 0.365 - 0.050 * bump(s.p.x, 0.082, 0.034) * ease(0.36, 0.33, s.y)).max(s.hole)).snug(0.05).of(mat::WOOD));
            w.push(garment(second, 0.0122, move |s| band(s.y, 0.158, 0.0060).max(s.hole)).snug(0.05).trim());
            lacing(b, 0.185, 0.330, &mut w);
            hang(&|| skirt(b, 0.140, 0.260, 0.036, 0.0150, main.lit(0.95), Some(second), 30, 100));
            w.push(stockings(DARK, 0.190));
            w.push(garment(second, 0.0050, |s| band(s.leg, 0.197, 0.008).max(s.hole).max(s.y + 0.09)).snug(0.012).trim());
            boots(b, LEATHER.lit(0.8), 0.22, Some(second), &mut w);
        }
        Outfit::Coat => {
            if f {
                if !own { w.push(under(DARK)); }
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
                hang(&|| skirt(b, 0.145, 0.268, 0.034, 0.012, second, Some(GOLD), 28, 100));
            }
            hang(&|| open_skirt(b, hem + 0.012, if f { 0.80 } else { 0.74 }, 0.150, 0.010, main, Some(GOLD), 24, 104, 0.70));
            boots(b, LEATHER.lit(0.75), if f { 0.38 } else { 0.32 }, Some(LEATHER.lit(1.2)), &mut w);
        }
        Outfit::Villager | Outfit::Miss => {
            let sleeve = if f { l - 0.12 } else { at.upper + 0.03 };
            if f {
                if !own { w.push(under(CREAM.lit(0.8))); }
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
            w.push(garment(LEATHER, 0.0135, move |s| (-0.045 - s.y).max(s.y - 0.400 + 0.9 * (s.p.x - 0.075).max(0.0)).max(s.round - 1.25).max(s.hole)).snug(0.06).of(mat::WOOD).loose(|s| 0.0135 + 0.016 * ease(0.09, -0.03, s.y)));
            belt(waist - 0.03, &mut w, LEATHER.lit(0.6), b);
            hang(&|| skirt(b, waist - 0.045, 0.43, 0.075, 0.006, LEATHER, None, 28, 100));
            bracers(b, LEATHER.lit(0.8), LEATHER.lit(0.6), mat::WOOD, &mut w);
            boots(b, LEATHER.lit(0.7), 0.30, None, &mut w);
        }
        Outfit::Regalia => {
            let pale = main.mix(hex(0xffffff), 0.80);
            let deep = main.lit(0.62);
            let open = show > 1;
            let sweet = b.edge_line();
            if !own { w.push(under(if open { pale } else { DARK })); }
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
            // when it is meant to be open, the collar cape parts in front
            let bare = move |s: &Spot| if f && open && s.p.z > 0.0 { 0.088 - s.p.x + 0.45 * (s.p.y - n + 0.04) } else { -1.0 };
            // a short collar cape with a stone, detached sleeves with mounts of gold
            w.push(garment(main, 0.0, move |s| (n - 0.062 - 0.036 * bump(s.p.x, 0.0, 0.05) * ease(-0.02, 0.03, s.p.z) - 0.10 * (s.p.x - 0.10).max(0.0) - s.p.y).max(s.p.y - n - 0.030).max(s.arm - 0.05).max(bare(s))).loose(|s| 0.0150 + 0.05 * (s.arm + 0.02).max(0.0)).snug(0.06));
            w.push(garment(GOLD, 0.0, move |s| band(s.p.y + 0.036 * bump(s.p.x, 0.0, 0.05) * ease(-0.02, 0.03, s.p.z) + 0.10 * (s.p.x - 0.10).max(0.0), n - 0.060, 0.0048).max(s.arm - 0.05).max(bare(s) + 0.003)).loose(|s| 0.0175 + 0.05 * (s.arm + 0.02).max(0.0)).snug(0.06).trim());
            w.push(garment(deep, 0.0088, move |s| band(s.p.y, n + 0.034, 0.016)).snug(0.02).trim());
            if f && open {
                w.push(garment(GOLD, 0.0, move |s| (bare(s).abs() - 0.0042).max(n - 0.062 - 0.10 * (s.p.x - 0.10).max(0.0) - s.p.y).max(s.p.y - n - 0.030).max(-s.p.z)).loose(|_| 0.0172).snug(0.06).trim());
                gem(b, b.brim(0.0) - 0.010, 0.0, 0.80, main, &mut w);
            } else {
                gem(b, n - at.hip.y - 0.052, 0.0, 1.15, main, &mut w);
            }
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
                hang(&|| skirt(b, top, 0.268, 0.046, 0.010, pale, Some(GOLD), 26, 108));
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
            let transfer = if wear.bra { 0.18 } else { 1.0 };
            if wear.top != BASE {
                own_top(b, main, wear, show, &mut |make| hang(&|| make().cut_from(tailor::TOP.item(wear.top))), &mut w);
                tailor::TOP.item(wear.top).set(&mut w);
                if matches!(wear.top, 4 | 11 | 18 | 20 | 21 | 24 | 27..=29) {
                    fitted(&mut w, 0.80 * transfer);
                }
            }
            // The robe supplies the moving skirt. Keep the chosen skirt for when it comes off.
            let mut lower = *wear;
            if matches!(wear.top, 35 | 36) && !matches!(wear.bottom, 6 | 7 | 9 | 11 | 14 | 15) {
                lower.bottom = 11;
            }
            own_bottom(b, main, &lower, show, hang, &mut w);
            if caped {
                hang(&|| cape(b, 0.80, second_cape, Some(GOLD), 110, OVER));
                clasp(b, &mut w, OVER);
            }
        }
        Outfit::Raider => {
            if !own { w.push(under(DARK)); }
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
    let p = b.ring(b.at.hip.y + y, turn, (size * 0.022).clamp(0.014, 0.020));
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
    let pts: Vec<Vec3> = (0..=240).map(|i| b.ring(y0, turn(i), 0.006)).collect();
    let hips: Vec<Vec3> = (0..=240).map(|i| widest(b, turn(i), 0.014)).collect();
    let over = if part == 104 { 0.018 } else { 0.0 };
    Drape::new(Cut { kind: Kind::Skirt, cols, rows, closed: false, bone: HIPS, stiff: if len < 0.5 { 20.0 } else { 9.0 }, colour, trim, pleats, part }, |u, t| {
        let i = (u * 240.0).round() as usize;
        let (a, h) = (pts[i], hips[i]);
        let y = y0 - len * t;
        let k = ease(0.0, (top + 0.01).max(0.05), y0 - y);
        let r = lerp(a.flat(), h.flat().max(a.flat()), k) + flare * (t * 0.75 + t * t * 0.25) + over * ease(0.0, 0.25, t);
        let d = v3(a.x, 0., a.z).norm();
        v3(d.x * r, y - b.at.hip.y, d.z * r)
    })
}
/// The loose end of a skirt wound around the hips: it lies over the rest in front, cut on the slant.
fn wrap(b: &Body, top: f32, len: f32, colour: Rgb) -> Drape {
    let y0 = b.at.hip.y + top;
    let turn = move |i: usize| lerp(-0.42, 1.75, i as f32 / 120.0);
    let pts: Vec<Vec3> = (0..=120).map(|i| b.ring(y0, turn(i), 0.008)).collect();
    let hips: Vec<Vec3> = (0..=120).map(|i| widest(b, turn(i), 0.024)).collect();
    Drape::new(Cut { kind: Kind::Skirt, cols: 14, rows: 7, closed: false, bone: HIPS, stiff: 22.0, colour, trim: Some(colour.lit(1.35)), pleats: 0.004, part: 104 }, |u, t| {
        let i = (u * 120.0).round() as usize;
        let (a, h) = (pts[i], hips[i]);
        let y = y0 - len * (1.26 - 0.42 * u) * t;
        let k = ease(0.0, (top + 0.01).max(0.05), y0 - y);
        let r = lerp(a.flat(), h.flat().max(a.flat()), k) + 0.034 * (t * 0.75 + t * t * 0.25) + 0.018 * ease(0.0, 0.2, t);
        let d = v3(a.x, 0., a.z).norm();
        v3(d.x * r, y - b.at.hip.y, d.z * r)
    })
}
impl Body {
    /// Below zero under the upper edge of cloth that ends on the bust. Straight across the back.
    fn edge_line(&self) -> impl Fn(&Spot) -> f32 + Copy + Send + Sync + 'static {
        const N: usize = 40;
        let l: [f32; N] = std::array::from_fn(|i| self.brim(i as f32 * 0.005));
        let back = if self.b.female { l[N - 1].min(0.452) } else { 0.452 };
        move |s: &Spot| {
            let u = (s.p.x / 0.005).min(N as f32 - 1.001);
            let i = u as usize;
            s.y - lerp(back, lerp(l[i], l[i + 1], u.fract()), ease(-0.03, 0.02, s.p.z))
        }
    }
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
    let sweet = b.edge_line();
    let depth = if f { [0.0, 0.088, 0.142, 0.170][k] } else { [0.0, 0.085, 0.200, 0.300][k] };
    let wide = if f { 0.080 } else { 0.060 };
    // a shirt under it all, with sleeves of some length
    let shirt = move |c: Rgb, lo: f32, d: f32, sleeve: f32, puff: f32| garment(c, 0.0, move |s| from(s, lo).max(neckline(s, d, wide)).max(s.arm - sleeve)).loose(move |s| 0.0045 + puff * bump(s.arm, sleeve - 0.05, 0.06) + folds(s, at.upper));
    let long = l - 0.018;
    // anything short ends below the bust, however large it is
    let low = if f { (b.low() - 0.014).min(0.296) } else { 0.296 };
    match wear.top {
        41 | 42 => {
            let petal = wear.top == 41;
            let sleeve = if petal { 0.118 } else { long };
            let edge = move |s: &Spot| {
                let hem = if petal { 0.119 + 0.017 * (s.round * 6.).cos() } else { 0.072 };
                from(s, hem).max(neckline(s, if petal { 0.099 } else { 0.052 }, wide)).max(s.arm - sleeve)
            };
            let out = move |s: &Spot| 0.007 + folds(s, at.upper)
                + if petal { 0.019 * bump(s.arm, 0.073, 0.044) } else { 0. };
            w.push(garment(main, 0., edge).loose(out).snug(0.023));
            let braid = move |s: &Spot| {
                let line = if petal { band(s.y, 0.172, 0.009) }
                    else { band(s.p.x * s.side, (s.y - 0.31) * 0.57, 0.014).max(-s.p.z) };
                edge(s).max((-edge(s)-0.011).min(line.max(s.hole)))
            };
            w.push(garment(if petal { CREAM } else { GOLD }, 0., braid).loose(move |s| out(s)+0.003).snug(0.023).trim());
        }
        39 | 40 => {
            let silk = wear.top == 40;
            let sleeve = if silk { at.upper + 0.065 } else { long };
            let hem = if silk && f { 0.116 } else { 0.088 };
            let trim = if silk { CREAM } else { GOLD };
            let edge = move |s: &Spot| from(s, hem).max(neckline(s, if silk { 0.103 } else { 0.044 }, wide)).max(s.arm - sleeve);
            let out = move |s: &Spot| 0.007 + folds(s, at.upper)
                + if silk { 0.031 * bump(s.arm, sleeve - 0.077, 0.059) } else { 0.009 * bump(s.arm, 0.048, 0.052) };
            w.push(garment(main, 0., edge).loose(out).snug(0.023));
            let border = move |s: &Spot| {
                let bib = if silk {
                    band(s.y + 0.045 * (s.round * 2.).cos(), hem + 0.065, 0.004)
                } else {
                    band(s.p.x, 0.029 + 0.080 * ease(hem, sh, s.y), 0.006).max(-s.p.z)
                };
                edge(s).max((-edge(s)-0.011).min(bib.max(s.hole)).min(band(s.arm, sleeve-0.032, 0.004)))
            };
            w.push(garment(trim, 0., border).loose(move |s| out(s)+0.002).snug(0.023).trim());
            if !silk {
                for y in [0.153, 0.202, 0.251] { button(b, y, w); }
            }
        }
        35 | 36 => {
            let moon = wear.top == 35;
            let trim = if moon { hex(0xd0e6f4) } else { GOLD };
            let sash = if f { 0.157 } else { 0.125 };
            let neck = if moon { 0.089 } else { 0.036 };
            let sleeve = if moon { long - 0.075 } else { long };
            let edge = move |s: &Spot| from(s, sash - 0.028).max(neckline(s, neck, wide)).max(s.arm - sleeve);
            let out = move |s: &Spot| 0.009 + folds(s, at.upper)
                + if moon { 0.038 * ease(sleeve - 0.16, sleeve, s.arm) } else { 0.015 * bump(s.arm, 0.068, 0.053) };
            w.push(garment(main, 0., edge).loose(out).snug(0.031));
            // Curved overlapping lapels for Moonveil, a squared placket for Embercourt.
            let panel = move |s: &Spot| {
                let t = ease(sash, sh, s.y);
                let x = if moon { 0.021 + 0.087 * t * t } else { 0.044 + 0.044 * t };
                (s.p.x - x).max(-s.p.z).max(s.hole).max(edge(s))
            };
            w.push(garment(two, 0., panel).loose(move |s| out(s) + 0.003).snug(0.031));
            let border = move |s: &Spot| {
                let cuff = band(s.arm, sleeve - 0.021, 0.009).max(-s.hole);
                let piping = band(panel(s), -0.008, 0.005);
                cuff.min(piping).min(band(neckline(s, neck, wide), -0.009, 0.006)).max(edge(s))
            };
            w.push(garment(trim, 0., border).loose(move |s| out(s) + 0.005).snug(0.031).trim());
            if moon {
                hang(&|| skirt(b, sash, 0.91, 0.17, 0.017, main, Some(trim), 36, 100));
                gem(b, sh - 0.084, 0., 0.94, two, w);
            } else {
                hang(&|| open_skirt(b, sash, 0.82, 0.14, 0.009, main, Some(trim), 30, 104, 0.38));
                collar(two, n - 0.006, w);
                for i in 0..3 { button(b, sash + 0.055 + i as f32 * 0.049, w); }
            }
            belt(sash, w, two.lit(0.72), b);
        }
        34 => {
            // Quilted wool, a split hide apron, brass edging and hammered cuffs.
            let copper = hex(0xd69a50);
            w.push(shirt(main.lit(0.75), -0.055, 0.047, long, 0.014));
            let apron = move |s: &Spot| {
                (s.p.x - 0.117 - 0.045 * ease(0.30, 0.0, s.y)).max(-s.p.z)
                    .max(s.y - sh + 0.093).max(-0.115 - s.y + 0.25 * s.p.x)
            };
            w.push(garment(LEATHER, 0.022, apron).snug(0.06));
            w.push(garment(copper, 0.024, move |s| apron(s).abs() - 0.006).trim().of(mat::METAL));
            collar(wear.accent, n - 0.012, w);
            bracers(b, LEATHER, copper, mat::METAL, w);
            belt(waist - 0.04, w, DARK, b);
            for j in 0..3 { button(b, sh - 0.12 - j as f32 * 0.042, w); }
        }
        31..=33 => {
            let sleeve = match wear.top {31=>l-0.12,32=>0.21,_=>0.045};
            let hem = if wear.top==32 {-0.060} else {0.032};
            w.push(shirt(main,hem,if wear.top==31 {0.098} else {0.044},sleeve,0.004));
            w.push(garment(two,0.012,move |s| band(s.arm,sleeve-0.016,0.012).max(-s.hole)).trim());
            w.push(garment(two,0.013,move |s| band(s.y,hem+0.016,0.011).max(s.hole)).trim());
            if wear.top != 31 {
                let guard = wear.top == 32;
                let braid = move |s: &Spot| {
                    let chevron = band(s.y - s.p.x * 0.47, sh - 0.142, 0.009).max(s.y - sh + 0.026);
                    let hemline = band(s.y, hem + 0.038, 0.0045);
                    chevron.max(-s.p.z).min(hemline).max(s.hole)
                };
                w.push(garment(if guard { GOLD } else { two.mix(CREAM, 0.55) }, 0.009, braid).trim());
                if guard { belt(0.096, w, LEATHER, b); }
            }
            if wear.top==31 { for i in 0..3 { button(b,sh-0.09+0.031*i as f32,w); } }
            else { collar(two,n-0.012,w); }
        }
        0 | 10 => {
            let c = if wear.top == 0 { CREAM } else { main };
            if show < 3 || f {
                let sleeve = if show > 1 { 0.20 } else { long };
                w.push(shirt(c, waist - 0.05, depth, sleeve, 0.012));
                w.push(garment(two, 0.0118, move |s| band(s.arm, sleeve - 0.010, 0.0110).max(-s.hole)).trim());
                if show < 2 {
                    collar(c.lit(1.04), n - 0.010, w);
                }
                let piping = move |s: &Spot| {
                    let cuff = band(s.arm, sleeve - 0.030, 0.0045).max(-s.hole);
                    let rim = band(neckline(s, depth, wide), -0.009, 0.005).max(s.hole);
                    cuff.min(rim)
                };
                w.push(garment(two.mix(CREAM, 0.42), 0., piping)
                    .loose(move |s| 0.0075 + 0.012 * bump(s.arm, sleeve - 0.05, 0.06) + folds(s, at.upper)).trim());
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
            w.push(garment(main, 0.0056, move |s| (waist - 0.03 - s.y).max(sweet(s)).max(s.hole)).snug(0.030));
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
            let c = if plate { hex(metals(wear.tier.max(1)).0) } else { main };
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
            let d = [0.050, 0.112, 0.146, 0.166][k];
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
            let (rx, ry) = ((if halter { 0.030f32 } else { 0.066 } * grow).max(0.001), (if halter { 0.046f32 } else { 0.036 } * grow).max(0.001));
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
        15 => {
            // linen wound tightly around the chest, turn upon turn
            let b_top = b.chest().0.y + b.chest().1 * 0.95;
            let (lo, wind) = (low - 0.020, move |s: &Spot| 0.0040 + 0.0016 * ((s.y + 0.016 * (s.round * s.side + 0.6).sin()) * 250.0).sin().max(-0.35));
            w.push(garment(CREAM, 0.0, move |s| (lo - s.y).max(s.y - b_top).max(s.hole)).loose(wind).snug(0.055).of(mat::WOUND));
            w.push(garment(CREAM, 0.0042, move |s| band(s.arm, l - 0.080, 0.056).max(-s.hole)).of(mat::WOUND).trim());
            if show < 2 {
                w.push(garment(main, 0.0, move |s| from(s, waist - 0.05).max(s.p.y - n - 0.010).max(s.arm - 0.05).max(if s.p.z > 0.0 { 0.075 - s.p.x } else { -1.0 })).loose(|_| 0.0120).snug(0.05));
            }
        }
        16 => {
            // cups that lift and push together, on a corset with whalebone
            let lo = waist - 0.035;
            let c = b.chest();
            w.push(garment(main, 0.0062, move |s| (lo - s.y).max(sweet(s) + 0.012).max(s.hole)).snug(0.034).of(mat::WOOD));
            w.push(garment(two, 0.0074, move |s| (low + 0.010 + 0.10 * (c.0.x - s.p.x).abs() - s.y).max(sweet(s)).max(-s.p.z).max(s.p.x - c.0.x - c.1 * 0.86)).snug(0.012));
            w.push(garment(GOLD, 0.0092, move |s| (sweet(s).abs() - 0.0036).max(s.hole)).snug(0.018).trim());
            for x in [0.040f32, 0.082] {
                w.push(garment(main.lit(0.68), 0.0084, move |s| band(s.p.x - 0.10 * (s.y - 0.20), x, 0.0030).max(lo - s.y).max(s.y - low - 0.004).max(-s.p.z)).snug(0.034).trim());
            }
            w.push(garment(two, 0.0084, move |s| band(s.y, lo + 0.007, 0.0065).max(s.hole)).snug(0.034).trim());
            lacing(b, lo + 0.020, low - 0.012, w);
            gem(b, b.brim(0.0) - 0.012, 0.0, 0.50, two, w);
            if show < 3 {
                straps(b, main, w);
            }
        }
        17 => {
            // a loose blouse, and a corset that ends just below
            w.push(shirt(CREAM, waist - 0.05, depth * 1.05, if show > 1 { 0.205 } else { long }, 0.020));
            let top = move |s: &Spot| s.y - low - 0.016 + 0.016 * bump(s.p.x, 0.0, 0.05) * ease(-0.02, 0.02, s.p.z);
            w.push(garment(main, 0.0118, move |s| (waist - 0.030 - s.y).max(top(s)).max(s.hole)).snug(0.050).of(mat::WOOD));
            w.push(garment(GOLD, 0.0138, move |s| (top(s).abs() - 0.0040).max(s.hole)).snug(0.050).trim());
            for x in [0.046f32, 0.088] {
                w.push(garment(two, 0.0136, move |s| band(s.p.x, x, 0.0042).max(waist - 0.028 - s.y).max(top(s) + 0.004).max(-s.p.z)).snug(0.050).trim());
            }
            lacing(b, waist + 0.004, low - 0.010, w);
            w.push(garment(main, 0.0110, move |s| band(s.p.x, 0.098, 0.0125).max(low - s.y).max(s.hole)).snug(0.034).trim());
        }
        18 => {
            let lo = if show < 2 { waist - 0.03 } else { low - 0.008 };
            w.push(garment(main, 0.0050, move |s| (lo - s.y).max(sweet(s)).max(s.hole)).snug(0.022).of(mat::KNIT));
            for top in [true, false] {
                w.push(garment(two, 0.0068, move |s| (if top { sweet(s) + 0.005 } else { s.y - lo - 0.006 }.abs() - 0.0062).max(s.hole)).snug(0.022).trim());
            }
        }
        19 => {
            // tight leather that does not quite meet in front, held by a cord
            let lo = if show < 2 { waist - 0.05 } else { low - 0.030 };
            let top = b.brim(b.chest().0.x) + 0.018;
            let gap = [0.0, 0.012, 0.019, 0.023][k];
            let open = move |s: &Spot| if s.p.z > 0.0 { gap * ease(lo - 0.01, low + 0.03, s.y) + 0.55 * (s.y - top + 0.030).max(0.0) - s.p.x } else { -1.0 };
            if show == 0 {
                w.push(shirt(CREAM, waist - 0.05, 0.05, long, 0.0));
            }
            let body = move |s: &Spot| (lo - s.y).max(open(s)).max(s.p.y - n - 0.004).max(s.hole + 0.010 - 0.018 * ease(0.40, 0.48, s.y));
            w.push(garment(main, 0.0066, body).snug(0.026).of(mat::WOOD));
            w.push(garment(two, 0.0084, move |s| (open(s).abs() - 0.0036).max(lo - s.y).max(s.p.y - n - 0.004).max(-s.p.z).max(s.hole + 0.010)).snug(0.026).trim());
            lacing(b, lo + 0.018, b.brim(0.0) + 0.006, w);
        }
        20 => {
            // two pieces of cloth and a string, for the beach
            let (c, r) = b.chest();
            let (ax, ay) = (c.x + r * 0.06, c.y + r * 1.02);
            let lo = low + r * 0.10;
            let half = move |s: &Spot| ((s.p.x - lerp(c.x, ax, ((s.y - lo) / (ay - lo)).clamp(0.0, 1.0))).abs() - 0.004 - (ay - s.y).max(0.0) * 0.56) * 0.87;
            let cup = move |s: &Spot| half(s).max(lo - s.y).max(s.y - ay).max(-s.p.z);
            w.push(garment(main, 0.0044, cup).snug(0.010).detail(0.75));
            w.push(garment(two, 0.0060, move |s| (cup(s).abs() - 0.0030).max(-s.p.z)).snug(0.010).trim());
            w.push(garment(two, 0.0050, move |s| band(s.y, lo - 0.001, 0.0042).max(s.hole)).snug(0.012).trim());
            // strings from the points to the back of the neck
            let nh = n - at.hip.y + 0.022;
            w.push(garment(two, 0.0046, move |s| {
                let t = ((s.y - ay) / (nh - ay)).clamp(0.0, 1.0);
                band(s.p.x, lerp(ax, 0.040, t), 0.0040).max(ay - 0.006 - s.y).max(s.y - nh).max(-s.p.z - 0.01)
            }).snug(0.010).trim());
            w.push(garment(two, 0.0044, move |s| band(s.y, nh - 0.002, 0.0040).max(s.p.z + 0.004)).snug(0.010).trim());
        }
        21 => {
            // a tight suit with a standing collar, its zip pulled down as far as one dares
            let (c, r) = b.chest();
            let end = [n - at.hip.y - 0.01, c.y + r * 0.30, c.y - r * 0.45, low + 0.004][k];
            let zip = move |s: &Spot| if s.p.z > -0.01 {
                let t = s.y - end;
                let half = if t > 0.0 { 0.040 * ease(0.0, 0.09, t) + 0.10 * (s.y - c.y - r * 0.9).max(0.0) } else { t };
                half - s.p.x
            } else {
                -1.0
            };
            w.push(garment(main, 0.0046, move |s| from(s, waist - 0.05).max(s.p.y - n - 0.040).max(zip(s)).max(s.arm - long)).snug(0.018).of(mat::WOOD));
            w.push(garment(GOLD, 0.0064, move |s| ((zip(s)).abs() - 0.0030).max(end - 0.002 - s.y).max(s.p.y - n - 0.040).max(-s.p.z)).snug(0.018).of(mat::METAL).trim());
            w.push(garment(two, 0.0062, move |s| band(s.p.x, 0.112 - 0.16 * (s.y - 0.30).abs().min(0.10), 0.0080).max(waist - 0.05 - s.y).max(0.0 - s.p.z).max(s.hole)).snug(0.022).trim());
            w.push(garment(two, 0.0064, move |s| band(s.arm, l - 0.040, 0.020).max(-s.hole)).trim());
            if show > 0 {
                let p = b.ring(at.hip.y + end - 0.006, 0.0, 0.0085);
                w.push(garment(GOLD, 0.0, |_| 1.0).with(move |_, x| slab(x, p + v3(0., -0.012, 0.002), v3(0.0042, 0.0130, 0.0022), 0.002)).of(mat::METAL).trim().detail(0.36));
            }
        }
        22 => {
            // two lengths of cloth that cross over the breastbone and meet behind the neck
            let (c, r) = b.chest();
            let (lo, nh) = (low - 0.004, n - at.hip.y + 0.026);
            for (q, out) in [(1.0f32, 0.0042f32), (-1.0, 0.0088)] {
                let edge = move |s: &Spot| {
                    let x = s.p.x * s.side * q;
                    let t = ((s.y - c.y) / (nh - c.y)).clamp(0.0, 1.0);
                    // open between the two from below the middle up to where they cross
                    let gap = c.x * [0.0, 0.20, 0.46, 0.58][k];
                    let inner = if s.y < c.y { gap * ease(lo, c.y - r * 0.15, s.y) - 0.002 } else { lerp(gap - 0.002, -0.046, t.powf(0.85)) };
                    let outer = lerp(c.x + r * 0.94, -0.022, ease(-0.10, 0.92, t));
                    ((inner - x).max(x - outer) * 0.80).max(lo - s.y).max(s.y - nh).max(-s.p.z - 0.012)
                };
                w.push(garment(if q > 0.0 { main } else { main.lit(0.94) }, 0.0, edge).loose(move |s| {
                    let x = s.p.x * s.side * q;
                    out + 0.0007 * ((x - 0.5 * s.y) * 210.0).sin() * ease(c.y - r * 0.3, c.y + r, s.y)
                }).snug(0.016));
            }
            w.push(garment(main, 0.0050, move |s| (lo - s.y).max(s.y - lo - 0.055).max(s.p.z - 0.055).max(s.hole)).snug(0.020));
            w.push(garment(two, 0.0080, move |s| band(s.y, lo + 0.007, 0.0072).max(s.hole)).snug(0.020).trim());
            w.push(garment(GOLD, 0.0070, move |s| band(s.p.y, n + 0.038, 0.0088)).snug(0.0).of(mat::METAL).trim());
            gem(b, n - at.hip.y + 0.022, 0.0, 0.66, two, w);
            for t in [0.110, 0.200] {
                w.push(garment(GOLD, 0.0060, move |s| band(s.arm, t, 0.0052).max(-s.hole).max(s.off - 0.016)).snug(0.0).of(mat::METAL).trim());
            }
        }
        23 => {
            // a square neck with short puffed sleeves, laced over the ribs
            let strap = move |s: &Spot| if s.p.z > -0.01 { (sweet(s) + if show == 0 { -0.050 } else { 0.0 }).min(0.090 - s.p.x) } else { s.p.y - n + 0.035 };
            let sleeve = 0.150;
            w.push(garment(main, 0.0, move |s| from(s, waist - 0.05).max(strap(s)).max(s.p.y - n - 0.004).max(s.arm - sleeve)).loose(move |s| 0.0048 + 0.026 * bump(s.arm, 0.080, 0.062) * ease(0.0, 0.05, s.hole)).snug(0.018));
            w.push(garment(CREAM, 0.0, move |s| ((strap(s) + 0.004).abs() - 0.0072).max(s.p.y - n + 0.022).max(-s.p.z).max(s.hole)).loose(|s| 0.0072 + 0.0016 * (s.p.x * 330.0 + s.y * 260.0).sin()).snug(0.018).trim());
            w.push(garment(two, 0.0070, move |s| band(s.arm, sleeve - 0.006, 0.0080).max(-s.hole).max(s.off - 0.030)).trim());
            w.push(garment(two, 0.0072, move |s| band(s.y, low - 0.004, 0.0065).max(s.hole)).snug(0.034).trim());
            lacing(b, waist + 0.01, low - 0.022, w);
        }
        24 => {
            // a shirt that nobody buttoned, only tied together under the bust
            let (c, r) = b.chest();
            let knot = low + 0.006;
            let open = move |s: &Spot| if s.p.z > 0.0 { ([0.10, 0.26, 0.38, 0.44][k] * (s.y - knot).max(0.0) + 0.55 * (s.y - c.y - r * 0.55).max(0.0) - 0.002 - s.p.x) * 0.88 } else { -1.0 };
            let hem = move |s: &Spot| knot - 0.022 + 0.030 * ease(0.02, 0.14, s.p.x) * ease(-0.05, 0.05, s.p.z) - s.y;
            let sleeve = if show > 1 { at.upper - 0.05 } else { long };
            w.push(garment(main.mix(hex(0xffffff), 0.72), 0.0, move |s| (if s.hole > 0.0 { -s.hole } else { hem(s) }).max(open(s)).max(s.p.y - n - 0.006).max(s.arm - sleeve)).loose(move |s| 0.0052 + 0.0016 * ((s.y - knot) * 60.0 + s.p.x * 170.0).sin() * ease(0.10, 0.0, s.y - knot) + folds(s, sleeve - 0.04)).snug(0.030));
            w.push(garment(main.mix(hex(0xffffff), 0.55), 0.0082, move |s| ((open(s) + 0.006).abs() - 0.0052).max(knot - s.y).max(s.p.y - n - 0.006).max(-s.p.z).max(s.hole)).snug(0.030).trim());
            w.push(garment(main.mix(hex(0xffffff), 0.55), 0.0090, move |s| band(s.arm, sleeve - 0.010, 0.0110).max(-s.hole)).trim());
            // the knot and its two ends
            let p = b.ring(at.hip.y + knot - 0.008, 0.0, 0.0130);
            w.push(garment(main.mix(hex(0xffffff), 0.66), 0.0, |_| 1.0).with(move |_, x| {
                let q = x - p;
                let mut o = egg(q, Vec3::ZERO, v3(0.0165, 0.0130, 0.0110));
                for g in [-1.0f32, 1.0] {
                    o = melt(o, rod(v3(g * 0.004, -0.004, 0.0), v3(g * 0.026, -0.058, 0.002), 0.0050, 0.0125).flat(v3(1.0, 1.0, 0.42)).dist(q), 0.006);
                }
                o
            }).trim().detail(0.42));
        }
        25..=30 | 37 | 38 if f => crop(b, main, wear, k, w),
        _ => w.push(shirt(CREAM, waist - 0.05, depth, long, 0.0)),
    }
}
/// Six short cuts. Use the supported bust as the reference for the neckline
/// and hem, so changing size or support does not move a cup off its centre.
fn crop(b: &Body, main: Rgb, wear: &Wear, k: usize, w: &mut Vec<Garment>) {
    let (c, r) = b.chest();
    let at = b.at;
    let neck = at.neck - at.hip.y;
    let kind = wear.top;
    let hem = b.low() - [0.066, 0.032, 0.019, 0.011][k];
    let dip = c.y - r * [0.04, 0.57, 0.76, 0.89][k];
    let gap = c.x * [0.12, 0.44, 0.57, 0.68][k];
    let edge = if matches!(kind, 26 | 28 | 30 | 37) { GOLD } else { main.mix(CREAM, 0.64) };
    let accent = wear.accent;
    let opening = move |s: &Spot| {
        let t = (s.y - dip) / (c.y - dip).max(0.018);
        let half = match kind {
            // A rounded sweetheart, a straight V and a wide scoop.
            37 => gap * ease(0., 1., t) + 0.34 * (s.y - c.y).max(0.),
            38 => gap * t.clamp(0., 1.) + 0.60 * (s.y - c.y).max(0.),
            25 => gap * (1.0 - (1.0 - t.clamp(0., 1.)).powi(2)),
            26 | 27 => gap * t.clamp(0., 1.) + (s.y - c.y).max(0.) * if kind == 27 { 0.56 } else { 0.40 },
            28 => gap * ease(0., 1., t) * ease(neck + 0.035, c.y + r * 0.45, s.y),
            29 => gap * ease(0., 0.8, t) + 0.42 * (s.y - c.y).max(0.),
            _ => gap * (1.0 - ((s.y - c.y) / (c.y - dip).max(0.025)).abs()).max(0.),
        };
        let close = match kind {
            28 => s.y - neck - 0.025,
            30 => s.y - c.y - (c.y - dip).max(0.025),
            _ => -1.0,
        };
        (half - s.p.x).min(s.y - dip).min(s.p.z + 0.003).min(-close)
    };
    let outline = move |s: &Spot| {
        let x = s.p.x;
        let upper = match kind {
            37 => (s.y - c.y - r * (0.28 + 0.49 * bump(x, c.x, r))).min((x - c.x - 0.026).abs() - 0.012),
            38 => (s.y - c.y - r * 0.46).min((x - 0.098).abs() - 0.041),
            25 => s.y - (c.y + r * (0.32 + 0.32 * bump(x, c.x, r * 0.72))),
            26 => (s.y - c.y - r * 0.50).min((x - 0.099).abs() - 0.022),
            27 => s.y - neck - 0.004,
            28 => (s.y - c.y - r * 0.24).min((x - lerp(c.x, 0.034, ease(c.y, neck, s.y))).abs() - 0.023),
            29 => (s.y - c.y - r * 0.43 - 0.013 * s.side * ease(0., 0.05, x)).min(0.063 - x * s.side),
            _ => (s.y - c.y - r * 0.42).min(x + 0.48 * (s.y - c.y) - 0.130),
        };
        let back = if kind == 27 { neck } else { c.y + 0.032 };
        let top = if matches!(kind, 28 | 30) { lerp(s.y - back, upper, ease(-0.02, 0.012, s.p.z)) } else { upper };
        let hemline = if matches!(kind, 26 | 37) { hem - 0.031 * bump(x, 0., 0.057) } else { hem };
        let torso = (hemline - s.y).max(top).max(s.hole);
        let cloth = if kind == 27 { torso.min((-s.hole - 0.006).max(s.arm - at.upper + 0.04)) } else { torso };
        cloth.max(s.y - neck - 0.024).max(opening(s))
    };
    let body = garment(main, 0.0062, outline).snug(0.020);
    w.push(match kind {
        26 => body.of(mat::WOOD),
        27 => body.loose(|s| 0.006 + 0.022 * bump(s.arm, 0.085, 0.064) * ease(0., 0.045, s.hole)),
        29 => body.of(mat::KNIT),
        _ => body,
    });
    // Bind the cut edge and the lower band to the very same surface.
    w.push(garment(edge, 0.0089, move |s| (outline(s) + 0.005).abs().max(0.005 - s.p.z).max(s.hole + 0.010) - 0.0052).snug(0.020).trim());
    w.push(garment(accent, 0.0084, move |s| band(s.y, hem + 0.011, 0.009).max(s.hole).max(outline(s))).snug(0.020).trim());
    match kind {
        25 => {
            for y in [0.105, 0.132] {
                w.push(garment(main, 0.005, move |s| band(s.arm, y, 0.007).max(-s.hole).max(s.off - 0.016)).snug(0.0).trim());
            }
        }
        37 | 38 => {
            let seam = move |s: &Spot| {
                let line = if kind == 37 {
                    band((s.p.x - c.x).hypot(s.y - c.y), r * 0.82, 0.005).max(s.y - c.y)
                } else {
                    band(s.y + 0.59 * s.p.x * s.side, c.y - r * 0.64, 0.016)
                };
                line.max(-s.p.z).max(outline(s))
            };
            w.push(garment(if kind == 37 { edge } else { accent }, 0.009, seam).snug(0.020).trim());
            if kind == 37 { gem(b, hem, 0., 0.64, accent, w); }
        }
        26 => lacing(b, hem - 0.014, dip - 0.004, w),
        27 => w.push(garment(accent, 0.009, move |s| band(s.arm, at.upper - 0.049, 0.010).max(-s.hole)).trim()),
        28 | 30 => {
            w.push(garment(accent, 0.006, move |s| band(s.y, neck + 0.019, 0.010)).snug(0.008).trim());
            gem(b, neck + 0.017, 0., 0.62, main, w);
        }
        _ => {
            w.push(garment(accent, 0.006, move |s| band(s.arm, 0.086, 0.022).max(-s.hole).max(s.side * 0.05).max(s.off - 0.016)).snug(0.0));
        }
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
    let shaft: f32 = match wear.shoes {
        0 => 0.17, 1 => if f { 0.39 } else { 0.36 }, 2 => 0.60, 7 => 0.20,
        8 => 0.365, 9 => 0.125, 10 => 0.335, 11 => 0.18, 12 => 0.245, 13 => 0.295, 14 => 0.064, 15 => 0.32, 16 => 0.039, 17 => 0.21, _ => 0.,
    };
    let tuck = shin - shaft + 0.042;
    // with a bare waist it sits lower
    let bare = f && (matches!(wear.top, 25..=30 | 37 | 38) || (show > 1 && matches!(wear.top, 4..=7 | 11 | 13 | 15 | 18..=20 | 22 | 24)));
    let y = if f { if bare { 0.080 } else { 0.118 } } else { 0.090 };
    let cut_ = [-0.030, 0.0, 0.008, 0.016][show.min(3) as usize];
    // how long a miniskirt is: it ends a hand below the hips and no lower
    let mini = |more: f32| y + 0.104 + more - cut_ + (b.b.seat - 0.5).max(0.0) * 0.045;
    let first = w.len();
    match wear.bottom {
        BASE => {}
        1 => hang(&|| skirt(b, y, mini(0.004), 0.032, 0.0105, two, Some(main), 30, 100).check(main.lit(0.80))),
        2 => hang(&|| skirt(b, y, mini(0.0), 0.060, 0.0060, two, Some(GOLD), 28, 100)),
        3 => hang(&|| skirt(b, y, mini(0.0), 0.010, 0.0, two.lit(0.8), Some(two.lit(0.55)), 26, 100)),
        4 => {
            hang(&|| skirt(b, y, mini(0.016), 0.066, 0.0120, CREAM, Some(two), 28, 100));
            hang(&|| skirt(b, y + 0.004, mini(-0.058), 0.070, 0.0120, two, Some(GOLD), 28, 104));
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
            hang(&|| skirt(b, y, mini(0.0), 0.046, 0.0180, LEATHER.lit(0.8), Some(hex(METALS[1].0)), 18, 100));
            hang(&|| skirt(b, y + 0.004, y * 0.5 + 0.055, 0.054, 0.0160, hex(metals(wear.tier.max(1)).0), Some(GOLD), 18, 104));
        }
        12 => {
            // the lower part of a bodysuit, cut high, with a long skirt behind
            w.push(garment(main, 0.0042, move |s| (s.y - y + 0.010).max(s.hole).max(-0.115 + 0.62 * (s.p.x - 0.02).max(0.0) - s.y)).snug(0.030).of(mat::WOOD));
            w.push(garment(GOLD, 0.0076, move |s| ((-0.108 + 0.62 * (s.p.x - 0.02).max(0.0) - s.y).abs() * 0.85 - 0.0038).max(s.hole).max(0.022 - s.p.x)).snug(0.030).trim());
            hang(&|| open_skirt(b, y - 0.005, 0.86, 0.120, 0.0120, two, Some(GOLD), 20, 100, 1.35));
        }
        13 => {
            hang(&|| skirt(b, y, mini(-0.004), 0.024, 0.0030, two.lit(0.90), Some(two.lit(1.30)), 28, 100));
            hang(&|| wrap(b, y + 0.002, mini(0.0), two));
        }
        11 => w.push(legs(if f { two } else { two.lit(0.75) }, y + 0.006, (shin - 0.10).min(tuck), 0.0044).snug(0.012)),
        14 | 15 => {
            let end = (if wear.bottom == 14 { at.thigh+0.075 } else { shin-0.075 }).min(tuck);
            w.push(legs(two,y+0.005,end,0.0048).snug(0.014));
            w.push(garment(main,0.008,move |s| band(s.leg,end-0.023,0.018).max(s.hole)).trim());
        }
        _ => hang(&|| skirt(b, y, mini(0.0), 0.038, 0.0110, two, Some(two.mix(hex(0xffffff), 0.55)), 30, 100)),
    }
    if matches!(wear.bottom, 7 | 9 | 12) {
        fitted(&mut w[first..], if wear.briefs { 0.15 } else { 0.85 });
    }
    if !matches!(wear.bottom, BASE | 7 | 9 | 12) {
        if matches!(wear.bottom, 0..=4 | 13) {
            let band_colour = two.lit(0.78);
            w.push(garment(band_colour, 0.012, move |s| band(s.y, y, 0.016).max(s.hole)).snug(0.030).trim());
            w.push(garment(two.mix(CREAM, 0.55), 0.0135, move |s| band(s.y, y + 0.009, 0.003).max(s.hole)).snug(0.030).trim());
            gem(b, y, 0.58, 0.65, main, w);
        } else {
            if matches!(wear.bottom,6|11|14|15) {
                w.push(garment(LEATHER,0.008,move |s| band(s.y,y,0.011).max(s.hole)).snug(0.014).trim());
            } else { belt(y + 0.010, w, LEATHER.lit(0.7), b); }
        }
    }
    tailor::BOTTOM.item(wear.bottom).set(&mut w[first..]);
    let first = w.len();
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
            3 | 4 | 7 => {
                // thin enough to see the skin through, all the way up or to the middle of the thigh
                let high = wear.legs == 7;
                let mut g = garment(leg, 0.0011, move |s| if high { (0.176 - s.leg).max(s.y + 0.09).max(s.hole) } else { (s.y - 0.02).max(s.hole) }).snug(0.0);
                g.mat = if wear.legs == 3 { mat::SHEER } else { mat::NET };
                w.push(g);
                if high {
                    // a broad band of lace at the top
                    w.push(garment(leg, 0.0, |s| band(s.leg + 0.0035 * (s.round * 34.0).sin().abs(), 0.180, 0.0185).max(s.hole).max(s.y + 0.08)).loose(|s| 0.0030 + 0.0010 * (s.round * 68.0).sin() * (s.leg * 420.0).sin()).snug(0.010).trim());
                }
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
    tailor::LEGS.item(wear.legs).set(&mut w[first..]);
    let first = w.len();
    let c = wear.shoe;
    match wear.shoes {
        8..=17 => {
            let cut = wear.shoes;
            let trim = match cut { 8 | 11 | 15 | 17 => GOLD, 10 => hex(0x909bab), _ => CREAM };
            boots(b, c, shaft, Some(if cut == 13 { CREAM } else { c.lit(1.38) }), w);
            let leg_x = b.foot_x();
            let detail = move |s: &Spot| {
                let h = shin - s.leg;
                let x = s.p.x - leg_x;
                let front = -s.p.z;
                let line = match cut {
                    8 => band(h + x.abs()*0.72, 0.298, 0.009).min(band(x, 0., 0.006)).max(front),
                    9 => band((h-0.070).abs(), x*0.68, 0.008).min(band((h-0.070).abs(), -x*0.68, 0.008)).max(front),
                    10 => (x.abs() - 0.043).max(0.093 + x.abs() - h).max(front).min(band(h, 0.066, 0.013)),
                    11 => band(h, 0.066, 0.012).min(band(h + 0.23*s.p.z, 0.128, 0.009)),
                    14 => band(h, 0.047, 0.004),
                    15 => band(h + x.abs()*0.64, 0.26, 0.013).min(band(x.abs(),0.046,0.005)),
                    16 => band(h,0.023,0.004),
                    17 => band(h+0.026*(s.round*2.).sin(),0.101,0.009).min(band(h,0.146,0.006)),
                    12 => {
                        let row = ((h - 0.062).rem_euclid(0.046) - 0.023).abs();
                        band(row, x.abs()*0.68, 0.006).max(x.abs()-0.034).max(front)
                    }
                    _ => band(h + 0.012*(s.round*4.).cos(), 0.235, 0.038),
                };
                line.max(0.041-h).max(h-shaft+0.027).max(s.hole).max(s.y+0.1)
            };
            let layer = if cut == 13 { 0.027 } else { 0.018 };
            w.push(garment(trim, layer, detail).snug(0.045).of(if matches!(cut, 8 | 10 | 11) { mat::METAL } else { mat::PLAIN }).trim());
            if cut == 9 { heel(b, c.lit(0.52), w); }
        }
        0 => boots(b, c, shaft, Some(c.lit(1.35)), w),
        1 => boots(b, c, shaft, Some(c.lit(1.35)), w),
        2 => boots(b, c, shaft, Some(GOLD), w),
        3 => {
            boots(b, c, 0.055, None, w);
            w.push(garment(c, 0.0065, move |s| band(s.leg, shin - 0.055, 0.0065).max(s.hole).max(s.y + 0.1)).snug(0.02).trim());
            heel(b, c.lit(0.6), w);
        }
        4 => {
            sandal(b, c, w);
        }
        6 => {
            sandal(b, c, w);
            heel(b, c.lit(0.55), w);
            let shin = b.at.thigh + b.at.shin;
            w.push(garment(c, 0.008, move |s| band(s.leg, shin - 0.075, 0.010).max(s.hole).max(s.y + 0.1)).snug(0.018).of(mat::WOOD).trim());
        }
        7 => {
            boots(b, c, shaft, Some(c.lit(1.25)), w);
            let shin = b.at.thigh + b.at.shin;
            for h in [0.075, 0.15] {
                w.push(garment(LEATHER.lit(0.65), 0.013, move |s| band(s.leg, shin - h, 0.010).max(s.hole).max(s.y + 0.1)).snug(0.025).of(mat::WOOD).trim());
                w.push(garment(GOLD, 0.016, move |s| band(s.leg, shin - h, 0.014).max(band(s.p.x.abs(), 0.11, 0.012)).max(-s.p.z).max(s.hole)).snug(0.02).of(mat::METAL).trim());
            }
        }
        _ => {}
    }
    tailor::SHOE.item(wear.shoes).set(&mut w[first..]);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn robes_replace_the_skirt_without_changing_the_outfit() {
        for female in [true, false] {
            for top in [35, 36] {
                let mut l = Look::default();
                l.build.female = female;
                l.wear = Wear { chosen: true, own: 2, top, bottom: 1, ..Wear::default() };
                let outfit = dress(&Body::new(l.build), &l);
                assert_eq!(outfit.drapes.iter().filter(|d| d.kind == Kind::Skirt).count(), 1);
                assert_eq!(l.wear.bottom, 1);
            }
        }
    }

    #[test]
    fn string_backs_are_narrower_than_briefs_and_keep_a_waistband() {
        let b = Body::new(Build::default());
        for id in 0..6 {
            let mut pieces = Vec::new();
            foundation(&b, false, true, [0, id], &mut pieces);
            let covered = |x, y| {
                let spot = b.spot(v3(x, b.at.hip.y + y, -0.115));
                pieces.iter().any(|g| !g.trim && (g.edge)(&spot) < 0.)
            };
            assert!(covered(0., -0.045), "centre {id}");
            assert_eq!(covered(0.035, -0.045), !matches!(id, 1 | 3), "width {id}");
            assert!((-10..=12).any(|j| covered(0.09, j as f32 * 0.01)), "band {id}");
        }
    }

    #[test]
    fn short_tops_follow_the_supported_bust_and_leave_the_waist_open() {
        for top in (25..=30).chain([37, 38]) {
            for size in [0.1, 0.55, 0.95] {
                let mut look = Look { wear: Wear { chosen: true, own: 2, top, bottom: 0, legs: 0, shoes: 5, ..Default::default() }, ..Default::default() };
                look.build.bust = size;
                (look.build.hold, look.build.edge) = hold(&look);
                let b = Body::new(look.build);
                let (c, r) = b.chest();
                for show in 1..=3 {
                    look.wear.show = show;
                    let clothes = dress_only(&b, &look);
                    let covered = |x, y, z| {
                        let spot = b.spot(v3(x, b.at.hip.y + y, z));
                        clothes.iter().any(|g| !g.trim && (g.edge)(&spot) < 0.)
                    };
                    assert!(!covered(0., 0.145, 0.075), "waist {top} {size} {show}");
                    assert!(!covered(0., c.y, 0.090), "neckline {top} {size} {show}");
                    for side in [-1., 1.] {
                        assert!(covered(side * c.x, c.y, c.z + r), "cup {top} {size} {show}");
                    }
                }
            }
        }
    }

    #[test]
    fn layers_soften_relief_and_rigid_pieces_hide_it() {
        let b = Body::new(Build::default());
        let transfer = |top, bottom, underwear| {
            let l = Look { wear: Wear { chosen: true, own: 2, top, bottom, bra: underwear, briefs: underwear, ..Default::default() }, ..Default::default() };
            dress_only(&b, &l).iter().map(|g| g.relief).fold(0.0, f32::max)
        };
        assert_eq!(transfer(7, 11, false), 0.);
        for (top, bottom) in [(18, 11), (7, 7)] {
            assert!(transfer(top, bottom, false) > transfer(top, bottom, true));
        }
    }

    #[test]
    fn mini_seams_stay_inside_the_waistband() {
        for hips in [0., 0.5, 1.] {
            for wide in [0., 1.] {
                let b = Body::new(Build { hips, wide, seat: hips, ..Default::default() });
                for top in [0.080, 0.118] {
                    for i in 0..30 {
                        let p = skirt_point(&b, top, top + 0.104, 0.038, 0.011, 100, i as f32 / 30., 0.);
                        let gap = b.skin(p + Vec3::Y * b.at.hip.y, 0.030);
                        assert!((0.000..0.012).contains(&gap), "gap {gap} at {p:?}");
                    }
                }
            }
        }
    }
}
