//! The continent: its coast, its mountains, its roads, and what one can bump into.

use super::data::*;
pub use lore::places::*;
use lore::wells::{self, Frame, GATES};
use ink::{noise, v3, Vec3};
use std::sync::OnceLock;

// Roads keep their old resolution and bounds. Outside them lies wilderness.
const ROAD_SIZE: f64 = 5655.0;
pub const SIZE: f64 = 8011.25;
pub const WATER: f32 = -2.5;

pub fn hall_at(x: f32, z: f32) -> Option<&'static Hall> {
    HALLS.iter().find(|h| (x - h.x).abs() < h.half().0 && (z - h.z).abs() < h.half().1)
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Distance in from the coast. Below zero is sea.
pub fn shore(x: f64, z: f64) -> f64 {
    let coast = |u: f64, v: f64| {
        3935. - u.abs() - 365. * noise(u * 0.0016 + 13., v * 0.0021) - 95. * noise(u * 0.007, v * 0.008) - 25. * noise(u * 0.022, v * 0.023)
    };
    let a = coast(x, z);
    let b = coast(z, -x);
    a.min(b) - 280. * (1. - (a - b).abs() / 1120.).max(0.).powi(2)
}

// Two drainage basins. Tributaries meet the main channel at their mouths.
fn wilderness(x: f64, z: f64, h: f64) -> f64 {
    let edge = x.abs().max(z.abs());
    let relief = noise(x * 0.0017 + 12., z * 0.0015);
    let ridge = 1. - (noise(x * 0.004, z * 0.003 + x * 0.001) * 2. - 1.).abs();
    let mut land = h + smooth((edge - 1600.) / 760.) * smooth((relief - 0.27) / 0.42) * (8. + ridge * ridge * 46.);
    let east = |v: f64| 2490. + 260. * (v * 0.002).sin() + 89. * (v * 0.006).sin() + 21. * (v * 0.017).sin()
        + 165. * (noise(42.,v*0.003)-noise(42.,0.));
    let north = |u: f64| -2380. + 228. * (u * 0.0026).sin() + 54. * (u * 0.012).cos()
        + 182. * (noise(u*0.0028,33.)-noise(0.,33.));
    let mut bank = ((x - east(z)).abs() - 33. - 22. * relief).min((z - north(x)).abs() - 24. - 15. * relief);
    if x > east(850.) {
        bank = bank.min((z - 850. - 118. * ((x - east(850.)) * 0.006).sin()).abs() - 12.);
    }
    if z < north(-950.) {
        bank = bank.min((x + 950. - 74. * ((z - north(-950.)) * 0.009).sin()).abs() - 10.);
    }
    for (a, b, r, k) in [
        (east(1400.), 1400., 351., 0.71),
        (east(-620.), -620., 192., 1.22),
        (-1740., north(-1740.), 295., 1.48),
        (-3120., 850., 205., 0.72),
        (620., 2910., 380., 1.36),
    ] {
        let d = (x - a).hypot((z - b) * k);
        if d < 2. * r + 96. {
            // Different scales cut long inlets and small coves into each basin.
            let inlet = noise(x*0.004,z*0.004) - 0.5;
            let cove = noise(x*0.011+31.,z*0.011) - 0.5;
            bank = bank.min(d - r * (1. + inlet*0.95 + cove*0.32));
        }
    }
    bank += 15. * (noise(x * 0.018, z * 0.018) - 0.5);
    if bank < 96. {
        let bed = WATER as f64 + (bank * 0.087).clamp(-5.4, 3.);
        land = bed + (land - bed) * smooth(bank / 96.);
    }
    land
}
fn rolling(x: f64, z: f64) -> f64 {
    let h = 2.6 + (x * 0.043).sin() * 2.7 + (z * 0.05).cos() * 2.9 + (x * 0.13 - z * 0.086).sin() * 1.1 + ((x + z) * 0.017 + 1.0).sin() * 3.2;
    h + (noise(x * 0.011 + 5.0, z * 0.011) - 0.42) * 13.0
}
pub fn realm_at(x: f64, z: f64) -> Realm {
    let pass = 170.*(noise(x*0.0025,z*0.0025)-0.5);
    if (x + 1540.).hypot(z - 1540.) < 1120. + 90. * noise(x * 0.006, z * 0.006)
        || (x < -1490.+pass && z > 1240.+pass) {
        return Realm::Dwarf;
    }
    if x < 600.0 {
        return Realm::Empire;
    }
    let u = x + (noise(x * 0.0045 + 3.0, z * 0.0045) - 0.5) * 170.0 + (noise(x * 0.019 + 9.0, z * 0.019) - 0.5) * 38.0;
    let v = z + (noise(x * 0.0045 + 40.0, z * 0.0045 + 7.0) - 0.5) * 170.0 + (noise(x * 0.019 + 50.0, z * 0.019) - 0.5) * 38.0;
    match () {
        _ if u < 726.0 => Realm::Empire,
        _ if u > 1392.0 => Realm::Human,
        _ if v < 190.0 => Realm::Elf,
        _ => Realm::Beast,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Biome {
    Meadow,
    Deep,
    Mint,
    Wheat,
    Autumn,
    Snow,
    Elven,
    Savanna,
    Coast,
}
pub fn biome(x: f64, z: f64) -> Biome {
    let climate = noise(x*0.002,z*0.002)*400.;
    if x.abs().max(z.abs()) > 1850.+climate {
        if z < -1650.-climate || z-x > 4000.+climate { return Biome::Snow; }
        if shore(x,z)<75. { return Biome::Coast; }
        let front = 260. + 490. * (noise(x*0.0017+9.,z*0.002)-0.5) + 145. * (noise(x*0.008,z*0.008)-0.5);
        if x > 1310. + climate { return if z < front { Biome::Elven } else { Biome::Savanna }; }
    }
    match realm_at(x, z) {
        Realm::Dwarf => return if z > 1900. || x < -1810. { Biome::Snow } else { Biome::Autumn },
        Realm::Elf => return Biome::Elven,
        Realm::Beast => return Biome::Savanna,
        Realm::Human => return Biome::Coast,
        Realm::Empire => {}
    }
    let wx = x + (noise(x * 0.02, z * 0.02) - 0.5) * 130.0;
    let wz = z + (noise(x * 0.02 + 40.0, z * 0.02) - 0.5) * 130.0;
    let far = (noise(x * 0.0042 + 21.0, z * 0.0042 + 5.0) - 0.5) * 420.0;
    if wz + far * 0.8 < -960.0 {
        return Biome::Snow;
    }
    let home = (1.0 - x.hypot(z) / (330.0 + far)).max(0.0);
    let n = noise(wx * 0.0026 + 8.0, wz * 0.0026 + 3.0) + if wz > 700.0 { 0.12 } else { 0.0 } - if wx < -900.0 { 0.12 } else { 0.0 };
    let k = n + (0.43 - n) * (home * 2.2).min(1.0);
    match () {
        _ if k < 0.36 => Biome::Deep,
        _ if k < 0.5 => Biome::Meadow,
        _ if k < 0.62 => Biome::Mint,
        _ if k < 0.78 => Biome::Wheat,
        _ => Biome::Autumn,
    }
}

const CELL: f64 = 2.5;
const GN: usize = (ROAD_SIZE / CELL) as usize + 1;
const FAR: f64 = 72.0;
/// Ground made level: middle, radius and height. `kind` tells what stands there.
#[derive(Clone, Copy)]
pub struct Flat {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub h: f64,
    pub kind: FlatKind,
}
#[derive(Clone, Copy)]
pub enum FlatKind {
    Camp(usize),
    Stop(usize),
    Hollow,
    Seat(usize),
    /// A training yard outside a wall.
    Yard,
}
#[derive(Default)]
struct Cell {
    flats: Vec<Flat>,
    hills: Vec<Hill>,
}
struct Terrain {
    road: Vec<f32>,
    cells: Vec<Cell>,
}
const CN: i32 = 132;
fn cell(x: f64, z: f64) -> usize {
    let i = ((x / 64.0).floor() as i32 + CN / 2).clamp(0, CN - 1);
    let j = ((z / 64.0).floor() as i32 + CN / 2).clamp(0, CN - 1);
    (i * CN + j) as usize
}
fn terrain() -> &'static Terrain {
    static T: OnceLock<Terrain> = OnceLock::new();
    T.get_or_init(|| {
        let mut road = vec![(FAR * FAR) as f32; GN * GN];
        for &[a, b, c, e] in &ROADS {
            let (u, v) = (c - a, e - b);
            let l = if u * u + v * v == 0.0 { 1.0 } else { u * u + v * v };
            let at = |q: f64| (q + ROAD_SIZE / 2.0) / CELL;
            let lo = |q: f64| at(q - FAR).floor().max(0.0) as usize;
            let hi = |q: f64| (at(q + FAR).ceil() as usize).min(GN - 1);
            for j in lo(b.min(e))..=hi(b.max(e)) {
                for i in lo(a.min(c))..=hi(a.max(c)) {
                    let (x, z) = (i as f64 * CELL - ROAD_SIZE / 2.0 - a, j as f64 * CELL - ROAD_SIZE / 2.0 - b);
                    let t = ((x * u + z * v) / l).clamp(0.0, 1.0);
                    let d = ((x - u * t).powi(2) + (z - v * t).powi(2)) as f32;
                    let k = &mut road[j * GN + i];
                    *k = k.min(d);
                }
            }
        }
        road.iter_mut().for_each(|v| *v = v.sqrt());
        let mut cells: Vec<Cell> = (0..CN * CN).map(|_| Cell::default()).collect();
        let flat = |x: f64, z: f64, r: f64, kind| Flat { x, z, r, h: rolling(x, z).max(1.4), kind };
        let mut flats: Vec<Flat> = CAMPS.iter().enumerate().map(|(i, c)| flat(c.x, c.z, c.r + 2.0, FlatKind::Camp(i))).collect();
        flats.extend(STOPS.iter().enumerate().map(|(i, c)| flat(c.x, c.z, 16.0, FlatKind::Stop(i))));
        flats.push(flat(-430.0, 110.0, 19.0, FlatKind::Hollow));
        flats.extend(SEATS.iter().enumerate().map(|(i, c)| flat(c.x, c.z, c.r + 6.0, FlatKind::Seat(i))));
        flats.extend(YARDS.iter().skip(1).zip(&SEATS).filter_map(|(y, s)| {
            let (x, z) = (y[0] as f64, y[1] as f64);
            let far = (x - s.x).hypot(z - s.z);
            // close to the wall it lies as high as the town does
            (far > s.r).then(|| Flat { h: if far < s.r + 34.0 { rolling(s.x, s.z).max(1.4) } else { rolling(x, z).max(1.4) }, ..flat(x, z, 14.0, FlatKind::Yard) })
        }));
        let mut spread = |x: f64, z: f64, l: f64, put: &dyn Fn(&mut Cell)| {
            let f = |v: f64| (v / 64.0).floor() as i32;
            for i in f(x - l)..=f(x + l) {
                for j in f(z - l)..=f(z + l) {
                    if (-CN / 2..CN / 2).contains(&i) && (-CN / 2..CN / 2).contains(&j) {
                        put(&mut cells[((i + CN / 2) * CN + j + CN / 2) as usize]);
                    }
                }
            }
        };
        for f in &flats {
            spread(f.x, f.z, f.r + 16.0, &|c| c.flats.push(*f));
        }
        for p in PEAKS.iter().chain(&RANGES) {
            spread(p.x, p.z, p.flat + p.slope, &|c| c.hills.push(*p));
        }
        Terrain { road, cells }
    })
}
pub fn flats(x: f64, z: f64) -> &'static [Flat] {
    &terrain().cells[cell(x, z)].flats
}
/// Distance to the nearest road, at most 72 metres.
pub fn road(x: f64, z: f64) -> f64 {
    let g = |q: f64| ((q + ROAD_SIZE / 2.0) / CELL).clamp(0.0, GN as f64 - 1.001);
    let (u, v) = (g(x), g(z));
    let (i, j) = (u as usize, v as usize);
    let (a, b) = (u - i as f64, v - j as f64);
    let r = &terrain().road;
    let k = j * GN + i;
    let f = |k: usize| r[k] as f64;
    (f(k) * (1.0 - a) + f(k + 1) * a) * (1.0 - b) + (f(k + GN) * (1.0 - a) + f(k + GN + 1) * a) * b
}
/// Distance to the nearest street in the capital. Below zero is on the stones.
pub fn street(x: f32, z: f32) -> f32 {
    // the cells of the gaol have a floor of stone too
    let gaol = ((x - 34.0).abs() - 7.0).max((z + 62.0).abs() - 6.0);
    STREETS.iter().fold(((x - PLAZA[0]).hypot(z - PLAZA[1]) - PLAZA[2]).min(gaol), |d, &[a, b, c, e, w]| {
        let (u, v) = (c - a, e - b);
        let t = (((x - a) * u + (z - b) * v) / (u * u + v * v)).clamp(0.0, 1.0);
        d.min((x - a - u * t).hypot(z - b - v * t) - w)
    })
}
/// Signed distance shared by paving, edging and meadow placement.
pub fn seat_street(s: &Seat, x: f64, z: f64) -> f64 {
    let (dx, dz) = ((x - s.x).abs(), (z - s.z).abs());
    let l = dx.hypot(dz);
    let w = if s.realm == Realm::Elf { 2.6 } else { 3.0 };
    (l - s.core).min(dx.min(dz) - w).min((l - s.r * 0.62).abs() - 2.0).max(l - s.r - 4.0)
}
/// How much of a point belongs to the level ground of the capital.
fn city(x: f64, z: f64) -> f64 {
    if x.abs() > 200.0 || !(-315.0..=205.0).contains(&z) {
        return 0.0;
    }
    let dx = (-158.0 - x).max(0.0).max(x - 158.0);
    let dz = (-274.0 - z).max(0.0).max(z - 166.0);
    1.0 - smooth(dx.hypot(dz) / 34.0)
}
/// Roads are dug and banked: they climb evenly instead of taking every bump, and most of all where they go up to a
/// town. Heights of the roadway, laid out in squares round about the roads.
struct Grade {
    /// How high the roadway is, and how far away, both in half centimetres. Kept in blocks, as most of the land has none.
    at: std::collections::HashMap<(i32, i32), Box<[[i16; 2]; BLOCK * BLOCK]>>,
}
const BLOCK: usize = 16;
impl Grade {
    fn get(&self, i: i32, j: i32) -> Option<[f64; 2]> {
        let n = BLOCK as i32;
        let v = self.at.get(&(i.div_euclid(n), j.div_euclid(n)))?[(j.rem_euclid(n) * n + i.rem_euclid(n)) as usize];
        (v[1] != i16::MAX).then_some([v[0] as f64 / 200.0, v[1] as f64 / 200.0])
    }
}
/// Between the points where the height of a roadway is worked out, and how far from the road it is known.
const STEP: f64 = 2.0;
const VERGE: f64 = 27.0;
/// The posts on the borders. Their gates stand across the road, and there it lies as it did when they were built.
const POSTS: [[f64; 2]; 8] = [[650.8, 180.4], [704.8, -260.2], [745.0, 1264.0], [771.7, -918.3], [774.7, 1070.2], [806.3, 230.3], [1324.0, 213.5], [1444.3, -133.3]];
const POST: f64 = 9.5;
/// No roadway is dug deeper or banked higher than this.
const DIG: f64 = 10.0;
fn grade() -> &'static Grade {
    static G: OnceLock<Grade> = OnceLock::new();
    G.get_or_init(|| {
        // every road as a row of points that know their neighbours
        let mut at: std::collections::HashMap<(i64, i64), usize> = Default::default();
        let (mut p, mut to): (Vec<[f64; 2]>, Vec<Vec<usize>>) = (Vec::new(), Vec::new());
        // out of every gate of a town goes a way, also where there is no road
        let gates = SEATS.iter().flat_map(|s| [(0., 1.), (1., 0.), (0., -1.), (-1., 0.)].map(|(u, v)| {
            let far = (0..12).map(|k| s.r + 6.0 + k as f64 * 5.0).take_while(|l| bare(s.x + u * l, s.z + v * l) > -0.6).last().unwrap_or(s.r);
            [s.x + u * s.r, s.z + v * s.r, s.x + u * far, s.z + v * far]
        }));
        for r in ROADS.iter().copied().chain(gates) {
            let n = ((r[2] - r[0]).hypot(r[3] - r[1]) / STEP).ceil().max(1.0) as usize;
            let mut last = None;
            for k in 0..=n {
                let t = k as f64 / n as f64;
                let q = [r[0] + (r[2] - r[0]) * t, r[1] + (r[3] - r[1]) * t];
                // where roads meet they share a point
                let i = *at.entry(((q[0] / 1.5).round() as i64, (q[1] / 1.5).round() as i64)).or_insert_with(|| {
                    p.push(q);
                    to.push(Vec::new());
                    p.len() - 1
                });
                if let Some(l) = last.filter(|l| *l != i) {
                    to[i].push(l);
                    to[l].push(i);
                }
                last = Some(i);
            }
        }
        let raw: Vec<f64> = p.iter().map(|q| bare(q[0], q[1])).collect();
        // on ground that is level already the road lies as it does, and so does it on the dragons' own mountains
        let kept: Vec<bool> = p.iter().map(|q| {
            city(q[0], q[1]) > 0.97 || POSTS.iter().any(|f| (q[0] - f[0]).hypot(q[1] - f[1]) < POST + 1.0) || flats(q[0], q[1]).iter().any(|f| (q[0] - f.x).hypot(q[1] - f.z) < f.r + 1.0) || PEAKS.iter().chain(&RANGES).any(|h| (q[0] - h.x).hypot(q[1] - h.z) < h.flat + h.slope * 0.8)
        }).collect();
        let mut h = raw.clone();
        for _ in 0..1400 {
            for i in 0..h.len() {
                if kept[i] || to[i].is_empty() {
                    continue;
                }
                let mid = to[i].iter().map(|k| h[*k]).sum::<f64>() / to[i].len() as f64;
                h[i] = (mid + (raw[i] - mid) * 0.002).clamp(raw[i] - DIG, raw[i] + DIG).max(-0.25);
            }
        }
        // a square knows the heights of the road nearest to it, the closer the more
        let mut sum: std::collections::HashMap<(i32, i32), [f64; 3]> = Default::default();
        for (q, h) in p.iter().zip(&h) {
            let f = |v: f64| (v / STEP).floor() as i32;
            for i in f(q[0] - VERGE)..=f(q[0] + VERGE) + 1 {
                for j in f(q[1] - VERGE)..=f(q[1] + VERGE) + 1 {
                    let d = (i as f64 * STEP - q[0]).powi(2) + (j as f64 * STEP - q[1]).powi(2);
                    let w = 1.0 / (d + 1.5).powi(2);
                    let s = sum.entry((i, j)).or_insert([0.0, 0.0, 1e9]);
                    s[0] += w * h;
                    s[1] += w;
                    s[2] = s[2].min(d);
                }
            }
        }
        let mut g = Grade { at: Default::default() };
        let n = BLOCK as i32;
        for ((i, j), s) in sum {
            let b = g.at.entry((i.div_euclid(n), j.div_euclid(n))).or_insert_with(|| Box::new([[0, i16::MAX]; BLOCK * BLOCK]));
            b[(j.rem_euclid(n) * n + i.rem_euclid(n)) as usize] = [(s[0] / s[1] * 200.0).round() as i16, (s[2].sqrt() * 200.0).round() as i16];
        }
        g
    })
}
/// The ground itself, without floors and stairs.
pub fn soil64(x: f64, z: f64) -> f64 {
    forecourt(x, z, roads(x, z))
}
/// In front of the way down to a dungeon it is level, so that one walks straight in through the door.
fn forecourt(x: f64, z: f64, h: f64) -> f64 {
    let Some(g) = GATES.iter().find(|g| (x - g.at[0] as f64).abs() < 14.0 && (z - g.at[2] as f64).abs() < 14.0) else { return h };
    let [u, _, w] = g.local([x as f32, 0.0, z as f32]).map(|v| v as f64);
    // The new portals stand against a bank of rock. Feather it into the
    // hillside behind the threshold without raising the approach.
    let mut h = h;
    if GATES[3..].contains(g) {
        let bank = smooth(w/3.) * smooth((14.-w)/6.) * smooth((11.-u.abs())/6.);
        h += bank * (g.at[1] as f64 + 4.8 - h).max(0.);
    }
    let aside = (u.abs() - 3.6).max(0.0);
    // behind the door the hill begins at once
    let k = 1.0 - smooth(if w > 0.0 { aside.hypot((w - 0.8).max(0.0)) / 2.2 } else { aside.hypot((-w - 6.2).max(0.0)) / 5.0 });
    h + (g.at[1] as f64 - h) * k
}
/// Whether that is one of the things a gate is made of.
pub fn gate_near(x: f32, z: f32) -> Option<&'static Frame> {
    GATES.iter().find(|g| (x - g.at[0]).hypot(z - g.at[2]) < 7.5)
}
fn roads(x: f64, z: f64) -> f64 {
    let h = bare(x, z);
    if city(x, z) >= 1.0 {
        return h;
    }
    let (u, v) = (x / STEP, z / STEP);
    let (i, j) = (u.floor(), v.floor());
    let (a, b) = (u - i, v - j);
    let g = grade();
    let f = |di: i32, dj: i32| g.get(i as i32 + di, j as i32 + dj);
    let (Some(q), Some(r), Some(s), Some(t)) = (f(0, 0), f(1, 0), f(0, 1), f(1, 1)) else { return h };
    let mid = |k: usize| (q[k] * (1.0 - a) + r[k] * a) * (1.0 - b) + (s[k] * (1.0 - a) + t[k] * a) * b;
    let (way, d) = (mid(0) - h, mid(1));
    // the sides slope off, the further the more there was to dig
    let wide = (4.0 + 2.4 * way.abs()).min(VERGE - 8.0);
    // but not into the gardens where people live
    let homes = flats(x, z).iter().filter(|f| matches!(f.kind, FlatKind::Stop(_))).fold(1.0, |k: f64, f| k.min(smooth(((x - f.x).hypot(z - f.z) - f.r - 9.0) / 6.0)));
    let mut k = 1.0 - smooth((d - 2.9 - 1.3 * homes) / (2.2 + (wide - 2.2) * homes));
    // nothing is moved under what was built on level ground
    for f in flats(x, z) {
        let l = (x - f.x).hypot(z - f.z);
        k *= smooth((l - f.r) / 5.0);
    }
    for f in &POSTS {
        k *= smooth(((x - f[0]).hypot(z - f[1]) - POST) / 5.0);
    }
    k *= 1.0 - smooth(city(x, z) * 1.6 - 0.6);
    h + way * k
}
/// How much higher the ground is than it was when the things of old were set on it.
pub fn moved(x: f32, z: f32) -> f32 {
    if x > DEPTH { 0.0 } else { (soil64(x as f64, z as f64) - bare(x as f64, z as f64)) as f32 }
}
/// The ground before any road was laid on it.
pub(crate) fn bare(x: f64, z: f64) -> f64 {
    let ch = CITY.h as f64;
    let city = city(x, z);
    if city >= 1.0 {
        return ch;
    }
    let mut h = rolling(x, z);
    // Folded granite ridges fall away to the old valley floors along roads,
    // settlement pads, waystones and the extension's coastline.
    let spur = smooth((-x + z - 3200.)/1200.);
    let radius = (x + 1540. + 870.*spur).hypot(z - 1540. - 690.*spur);
    let ridge_end = 1110. + 200.*(noise(x*0.003,z*0.003)-0.5);
    if radius<ridge_end {
        let valley=smooth((road(x,z)-9.)/46.)*smooth(shore(x,z)/100.)*smooth((ridge_end-radius)/230.);
        if valley>0. {
            let ridge=1.-(noise(x*0.006+z*0.003,z*0.009)*2.-1.).abs();
            let crag=1.-(noise(x*0.023,z*0.028)*2.-1.).abs();
            let clear=SHRINES.iter().filter(|s|s.1 < -400. && s.2>360.).fold(1_f64,|m,s|
                m.min(smooth(((x-s.1 as f64).hypot(z-s.2 as f64)-10.)/26.)));
            h+=valley*clear*(11.+ridge*ridge*(52.+crag*18.));
        }
    }
    // The Sunken Labyrinth opens west. Keep the existing threshold level.
    let dx=x+910.851;
    let dz=z-624.165;
    if dx>3. && dx<109. && dz.abs()<52. {
        let rise=smooth((dx-3.)/12.);
        let ridge=smooth(1.-((dx-32.)/76.).hypot(dz/52.));
        h+=rise*ridge*(34.+18.*noise(x*0.081,z*0.061))*smooth((road(x,z)-5.)/12.);
    }
    let c = &terrain().cells[cell(x, z)];
    for f in &c.flats {
        let d = (x - f.x).hypot(z - f.z);
        if d < f.r + 16.0 {
            h += (f.h - h) * (1.0 - smooth((d - f.r) / 16.0));
        }
    }
    for p in &c.hills {
        let d = (x - p.x).hypot(z - p.z);
        if d <= p.flat + p.slope {
            let k = 1.0 - smooth((d - p.flat) / p.slope);
            h = h * (1.0 - k * 0.8) + p.h * k + (x * 0.5).sin() * (z * 0.43).cos() * 1.6 * k * smooth((d - p.flat) / 12.0);
        }
    }
    if h < 0.0 {
        // roads always lie dry, on a low bank through the marshes
        let d = road(x, z);
        if d < 13.0 {
            h += (-0.25 - h.min(-0.25)) * (1.0 - smooth((d - 5.0) / 8.0));
        }
    }
    let e = if x.abs() < 1000.0 && z.abs() < 1000.0 { 99.0 } else { shore(x, z) };
    if e > 0.0 && h < -2.4 {
        h = -2.4 - (1.0 - ((h + 2.4) * 0.8).exp()) * 0.9;
    }
    if x.abs().max(z.abs()) > 1600. {
        let mut weight = smooth((road(x,z)-10.)/36.);
        for f in &c.flats {
            weight *= smooth(((x-f.x).hypot(z-f.z)-f.r)/16.);
        }
        h += (wilderness(x,z,h)-h)*weight;
    }
    h += (ch - h) * city;
    if e > 24.0 {
        h
    } else {
        h * ((e + 6.0) / 24.0).clamp(0.0, 1.0) - (-e - 6.0).max(0.0) * 0.5
    }
}
pub fn soil(x: f32, z: f32) -> f32 {
    soil64(x as f64, z as f64) as f32
}

/// Which land's capital a point lies in, and how far it is there to the edge of a street. Below nought is on the stones.
pub fn seat_at(x: f64, z: f64) -> Option<(&'static Seat, f64)> {
    flats(x, z).iter().find_map(|f| if let FlatKind::Seat(i) = f.kind { Some(&SEATS[i]).filter(|s| (x - s.x).hypot(z - s.z) < s.r + 4.0) } else { None }).map(|s| (s, seat_street(s, x, z)))
}
/// Something solid, square or round, standing on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub x: f32,
    pub z: f32,
    pub a: f32,
    pub b: f32,
    pub h: f32,
    pub round: bool,
}
impl Block {
    /// Smallest horizontal displacement that separates a circle from this obstacle.
    fn contact(&self, x: f32, z: f32, radius: f32) -> Option<(f32, f32)> {
        let (x, z) = (x - self.x, z - self.z);
        let (dx, dz, r) = if self.round {
            (x, z, self.a + radius)
        } else {
            if x.abs() >= self.a + radius || z.abs() >= self.b + radius { return None; }
            let dx = x - x.clamp(-self.a, self.a);
            let dz = z - z.clamp(-self.b, self.b);
            if dx == 0. && dz == 0. {
                let (u, v) = (self.a + radius - x.abs(), self.b + radius - z.abs());
                return Some(if u < v { (u.copysign(x), 0.) } else { (0., v.copysign(z)) });
            }
            (dx, dz, radius)
        };
        let d2 = dx*dx + dz*dz;
        if d2 >= r*r { return None; }
        if d2 < 1e-14 { return Some((r, 0.)); }
        let k = r / d2.sqrt() - 1.;
        Some((dx*k, dz*k))
    }
    /// Whether a line from somewhere and so far goes through it, when it stands on a floor that is so high.
    fn cuts(&self, from: Vec3, d: Vec3, foot: impl Fn() -> f32) -> bool {
        let (mut lo, mut hi) = (0.0001_f32, 0.9999_f32);
        if self.round {
            let (x,z) = (from.x-self.x, from.z-self.z);
            let a = d.x*d.x+d.z*d.z;
            let k = x*d.x+z*d.z;
            let c = x*x+z*z-self.a*self.a;
            if a < 1e-10 {
                if c > 0. { return false; }
            } else {
                let disc = k*k-a*c;
                if disc < 0. { return false; }
                let root = disc.sqrt();
                lo = lo.max((-k-root)/a);
                hi = hi.min((-k+root)/a);
            }
        } else {
            for (x, dx, r) in [(from.x-self.x,d.x,self.a),(from.z-self.z,d.z,self.b)] {
                if dx.abs() < 1e-6 {
                    if x.abs() > r { return false; }
                } else {
                    let (a,b) = ((-r-x)/dx,(r-x)/dx);
                    lo = lo.max(a.min(b));
                    hi = hi.min(a.max(b));
                }
            }
        }
        if lo > hi { return false; }
        let foot = foot();
        let (a,z) = (from.y+d.y*lo, from.y+d.y*hi);
        a.min(z) <= foot+self.h && a.max(z) >= foot
    }
}

/// Something close by that hands and blades have to stay out of.
#[derive(Clone, Copy)]
pub struct Wall {
    pub b: Block,
    pub top: f32,
}
impl Wall {
    /// How far a point is from the surface, less than nought inside, and the way straight out of it.
    pub fn skin(&self, p: Vec3) -> (f32, Vec3) {
        let (x, z) = (p.x - self.b.x, p.z - self.b.z);
        if self.b.round {
            let l = x.hypot(z).max(1e-4);
            return (l - self.b.a, v3(x / l, 0., z / l));
        }
        let (u, v) = (x.abs() - self.b.a, z.abs() - self.b.b);
        let side = v3(1.0f32.copysign(x), 0., 1.0f32.copysign(z));
        if u > 0.0 && v > 0.0 {
            let l = u.hypot(v);
            (l, v3(side.x * u / l, 0., side.z * v / l))
        } else if u > v {
            (u, v3(side.x, 0., 0.))
        } else {
            (v, v3(0., 0., side.z))
        }
    }
}
/// The few walls that somebody stands next to.
pub type Beside = [Option<Wall>; 4];

/// A slab on the ground, turned any way.
#[derive(Clone, Copy)]
pub struct Slab {
    pub x: f32,
    pub z: f32,
    pub a: f32,
    pub b: f32,
    /// Which way its long side points.
    pub side: Vec3,
    pub round: bool,
}
impl Slab {
    fn has(&self, x: f32, z: f32, m: f32) -> bool {
        let (dx, dz) = (x - self.x, z - self.z);
        if self.round {
            return dx.hypot(dz) < self.a + m;
        }
        let u = dx * self.side.x + dz * self.side.z;
        let v = dx * self.side.z - dz * self.side.x;
        u.abs() < self.a + m && v.abs() < self.b + m
    }
}

/// A floor above the ground, or a ramp along z when the two heights differ.
#[derive(Clone, Copy)]
pub struct Deck {
    pub x0: f32,
    pub x1: f32,
    pub z0: f32,
    pub z1: f32,
    pub h0: f32,
    pub h1: f32,
    /// The ramp goes along x instead.
    pub across: bool,
}
impl Deck {
    /// How high it is there, if it is there at all.
    fn at(&self, x: f32, z: f32) -> Option<f32> {
        if !(x > self.x0 && x < self.x1 && z > self.z0 && z < self.z1) {
            return None;
        }
        let k = if self.across { (x - self.x0) / (self.x1 - self.x0) } else { (z - self.z0) / (self.z1 - self.z0) };
        Some(self.h0 + (self.h1 - self.h0) * k)
    }
}
/// A floor above the ground floor of a house. Everything else here is told from above, one height for every spot, so what
/// stands up there is kept by itself, and whoever is up there bumps into that and not into what is below.
#[derive(Clone)]
pub struct Loft {
    /// The house to the outside of its walls: x, z, and half of it each way.
    pub area: [f32; 4],
    /// The floor below, and the one above.
    pub low: f32,
    pub high: f32,
    /// From the upper floor to its ceiling.
    pub tall: f32,
    /// The flight of stairs: a ramp from the one to the other.
    pub flight: Deck,
    /// The hole in the floor above it: from and to along x, and from and to along z.
    pub hole: [f32; 4],
    /// The parts of the house that people go between: 0 is all of the ground, then where one steps onto the stairs, the
    /// stairs, and after them the rooms of the upper floor. From and to along x, and from and to along z.
    pub parts: Vec<[f32; 4]>,
    /// What leads from one of them to another, and a point on either side of that.
    pub doors: Vec<(usize, usize, Vec3, Vec3)>,
    pub walls: Vec<Block>,
}
/// So much below the upper floor one is on it, as far as walls go. That is somewhere on the stairs.
const BELOW: f32 = 1.0;
impl Loft {
    pub fn has(&self, x: f32, z: f32) -> bool {
        (x - self.area[0]).abs() < self.area[2] && (z - self.area[1]).abs() < self.area[3]
    }
    fn open(&self, x: f32, z: f32) -> bool {
        x > self.hole[0] && x < self.hole[1] && z > self.hole[2] && z < self.hole[3]
    }
    pub fn floor(&self, x: f32, z: f32) -> f32 {
        self.flight.at(x, z).unwrap_or(self.high)
    }
    /// Which part of the house that is. In a doorway it is none of them.
    pub fn part(&self, p: Vec3) -> Option<usize> {
        if !self.has(p.x, p.z) {
            return Some(0);
        }
        let l = |r: &[f32; 4]| p.x >= r[0] && p.x <= r[1] && p.z >= r[2] && p.z <= r[3];
        let up = p.y > self.high - BELOW;
        match self.parts.iter().enumerate().skip(1).find(|(i, r)| (*i == 2 || (*i > 2) == up) && l(r)) {
            Some((i, _)) => Some(i),
            None => (!up).then_some(0),
        }
    }
    /// How many doors there are from every part to one of them.
    fn far(&self, to: usize) -> Vec<usize> {
        let mut d = vec![99; self.parts.len()];
        d[to] = 0;
        for _ in 0..d.len() {
            for (a, b, ..) in &self.doors {
                (d[*a], d[*b]) = (d[*a].min(d[*b] + 1), d[*b].min(d[*a] + 1));
            }
        }
        d
    }
    /// Where to go next for somebody who is on their way from one floor to the other, or from room to room up there, and
    /// whether that is straight ahead. Nothing if they may go as they do anywhere else.
    pub fn hop(&self, p: Vec3, to: Vec3) -> Option<(Vec3, bool)> {
        let (here, there) = (self.part(p), self.part(to).unwrap_or(0));
        if here == Some(there) {
            return (there != 0).then_some((to, true));
        }
        let d = self.far(there);
        // whoever stands between two parts goes on to the one that is nearer to where they are going
        let off = |a: &Vec3, b: &Vec3| {
            let (l, q) = (v3(b.x - a.x, 0., b.z - a.z), v3(p.x - a.x, 0., p.z - a.z));
            (q - l * (q.dot(l) / l.dot(l).max(1e-3)).clamp(0.0, 1.0)).len()
        };
        let good = |i: usize, j: usize| here.is_none_or(|h| h == i || h == j) && d[i] != d[j];
        let (i, j, a, b) = self.doors.iter().filter(|q| good(q.0, q.1)).min_by(|q, r| {
            let k = |q: &&(usize, usize, Vec3, Vec3)| if here.is_some() { d[q.0].min(d[q.1]) as f32 * 100.0 } else { 0.0 } + off(&q.2, &q.3);
            k(q).total_cmp(&k(r))
        })?;
        let (from, a, b) = if d[*i] > d[*j] { (*i, *a, *b) } else { (*j, *b, *a) };
        let near = off(&a, &b) < 0.36;
        Some(if near || here.is_none() || from == 2 { (b, true) } else { (a, from != 0) })
    }
}
/// One end of the stairs to a dungeon, or between two of its floors: `lore::wells` says what they look like.
pub type Shaft = wells::End;
/// The walls around such stairs begin far below them and end above the door. No other wall is this high.
const PIT_WALL: f32 = 38.5;
const PIT_FOOT: f32 = 31.0;
/// Nothing higher than this can be jumped over or stood on.
const HURDLE: f32 = 1.75;
/// What stands in the way, sorted into squares so that few have to be asked.
#[derive(Default, Clone)]
pub struct Solids {
    pub(super) kerbs: std::collections::HashMap<(i32,i32),Vec<super::kerb::Kerb>>,
    blocks: std::collections::HashMap<(i32, i32), Vec<Block>>,
    decks: std::collections::HashMap<(i32, i32), Vec<Deck>>,
    lofts: Vec<Loft>,
    /// Which of them there are in each square.
    above: std::collections::HashMap<(i32, i32), Vec<usize>>,
    slabs: std::collections::HashMap<(i32, i32), Vec<Slab>>,
    /// Stairs that lead down into the ground, or up out of a floor below it.
    shafts: Vec<Shaft>,
    /// What stood here before anything grew or was pitched.
    first: std::collections::HashMap<(i32, i32), Vec<Block>>,
}
impl Solids {
    /// How much is written down here: squares and things in them.
    pub fn weigh(&self) -> String {
        let f = |m: &std::collections::HashMap<(i32, i32), Vec<Block>>| (m.len(), m.values().map(|v| v.capacity()).sum::<usize>());
        format!("blocks {:?}, first {:?}, decks {}, slabs {:?}, kerbs {:?}", f(&self.blocks), f(&self.first), self.decks.len(), (self.slabs.len(), self.slabs.values().map(|v| v.len()).sum::<usize>()), (self.kerbs.len(), self.kerbs.values().map(|v| v.len()).sum::<usize>()))
    }
    /// What was built, by itself, for whoever draws the map in the background.
    pub fn plan(&self) -> Solids {
        Solids { kerbs: self.kerbs.clone(), blocks: self.first.clone(), slabs: self.slabs.clone(), first: self.first.clone(), ..Default::default() }
    }
    /// The squares of it that lie within a frame.
    pub(super) fn within(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> Solids {
        let f = |v: f32| (v / 12.0).floor() as i32;
        let mut o = Solids::default();
        for k in (f(x0)..=f(x1)).flat_map(|i| (f(z0)..=f(z1)).map(move |j| (i, j))) {
            self.first.get(&k).map(|l| (o.blocks.insert(k, l.clone()), o.first.insert(k, l.clone())));
            self.slabs.get(&k).map(|l| o.slabs.insert(k, l.clone()));
            self.kerbs.get(&k).map(|l| o.kerbs.insert(k, l.clone()));
        }
        o
    }
    /// Everything is built: from here on, things only come and go.
    pub fn settle(&mut self) {
        self.first = self.blocks.clone();
    }
    /// Was there something here from the beginning? The answer is the same for everybody.
    pub fn founded(&self, x: f32, z: f32, r: f32) -> bool {
        self.first.get(&((x / 12.0).floor() as i32, (z / 12.0).floor() as i32)).is_some_and(|l| l.iter().any(|b| b.contact(x, z, r).is_some()))
    }
    pub fn block(&mut self, b: Block) {
        let f = |v: f32| (v / 12.0).floor() as i32;
        for i in f(b.x - b.a - 3.0)..=f(b.x + b.a + 3.0) {
            for j in f(b.z - b.b - 3.0)..=f(b.z + b.b + 3.0) {
                self.blocks.entry((i, j)).or_default().push(b);
            }
        }
    }
    /// Puts a stairwell into the ground, with walls around it. Whatever stood there gives way.
    pub fn sink(&mut self, e: Shaft) {
        let turned = |[x, z, a, b]: [f32; 4]| {
            let p = e.frame.world([x, 0.0, z]);
            let (a, b) = if e.frame.turn & 1 == 1 { (b, a) } else { (a, b) };
            [p[0], p[2], a, b]
        };
        e.ways().into_iter().for_each(|r| self.carve(turned(r)));
        for [x, z, a, b] in e.walls().into_iter().map(turned) {
            self.block(Block { x, z, a, b, h: PIT_WALL, round: false });
        }
        self.shafts.push(e);
    }
    /// Takes a square piece out of what stands there. What is round and in the way goes as a whole.
    fn carve(&mut self, [x, z, a, b]: [f32; 4]) {
        let hit: Vec<Block> = self.all().filter(|q| (q.x - x).abs() < q.a + a - 0.01 && (q.z - z).abs() < q.b.max(if q.round { q.a } else { 0.0 }) + b - 0.01).collect();
        for q in hit {
            self.blocks.values_mut().for_each(|v| v.retain(|o| (o.x, o.z, o.a, o.b) != (q.x, q.z, q.a, q.b)));
            if q.round {
                continue;
            }
            let (x0, x1, z0, z1) = (q.x - q.a, q.x + q.a, q.z - q.b, q.z + q.b);
            let (u0, u1, v0, v1) = (x - a, x + a, z - b, z + b);
            let mid = (x0.max(u0), x1.min(u1));
            for (l, r, n, s) in [(x0, u0, z0, z1), (u1, x1, z0, z1), (mid.0, mid.1, z0, v0), (mid.0, mid.1, v1, z1)] {
                if r - l > 0.05 && s - n > 0.05 {
                    self.block(Block { x: (l + r) * 0.5, z: (n + s) * 0.5, a: (r - l) * 0.5, b: (s - n) * 0.5, ..q });
                }
            }
        }
    }
    /// The stairs somebody is on, and where on them.
    pub fn shaft(&self, p: Vec3) -> Option<(&Shaft, Vec3)> {
        self.shafts.iter().find_map(|e| e.on([p.x, p.y, p.z]).map(|q| (e, v3(q[0], q[1], q[2]))))
    }
    pub fn shafts(&self) -> &[Shaft] {
        &self.shafts
    }
    /// How high the steps are there, if there are any.
    fn steps(&self, x: f32, z: f32) -> Option<f32> {
        self.shafts.iter().find_map(|e| {
            if (x - e.frame.at[0]).abs() > 13.0 || (z - e.frame.at[2]).abs() > 13.0 {
                return None;
            }
            let q = e.frame.local([x, 0.0, z]);
            e.has(q[0], q[2]).then(|| e.frame.at[1] + wells::floor(q[0], q[2]))
        })
    }
    /// Puts a floor above the one of a house.
    pub fn raise(&mut self, l: Loft) {
        let f = |v: f32| (v / 12.0).floor() as i32;
        let [x, z, a, b] = l.area;
        for i in f(x - a)..=f(x + a) {
            for j in f(z - b)..=f(z + b) {
                self.above.entry((i, j)).or_default().push(self.lofts.len());
            }
        }
        self.deck(l.flight);
        self.lofts.push(l);
    }
    /// The upper floors around there, whatever the height.
    fn over(&self, x: f32, z: f32) -> impl Iterator<Item = &Loft> {
        self.above.get(&((x / 12.0).floor() as i32, (z / 12.0).floor() as i32)).into_iter().flatten().map(|i| &self.lofts[*i]).filter(move |l| l.has(x, z))
    }
    /// All the upper floors there are.
    pub fn lofts(&self) -> &[Loft] {
        &self.lofts
    }
    /// The house with an upper floor that a point is in, on either floor.
    pub fn house(&self, x: f32, z: f32) -> Option<&Loft> {
        self.over(x, z).next()
    }
    /// The upper floor somebody is on whose feet are there.
    pub fn loft(&self, p: Vec3) -> Option<&Loft> {
        self.over(p.x, p.z).find(|l| p.y > l.high - BELOW)
    }
    /// The same, for whoever goes to and fro there and changes what stands on it.
    pub fn loft_mut(&mut self, x: f32, z: f32) -> Option<&mut Loft> {
        let i = self.lofts.iter().position(|l| l.has(x, z))?;
        self.lofts.get_mut(i)
    }
    /// The stairs between two floors of a house that somebody is on: how far up they are, from 0 to 1.
    pub fn flight(&self, p: Vec3) -> Option<f32> {
        let l = self.house(p.x, p.z)?;
        l.flight.at(p.x, p.z).filter(|y| (p.y - y).abs() < 1.6).map(|y| (y - l.low) / (l.high - l.low))
    }
    /// The ground under somebody whose feet are about there: the upper floor for whoever is on it.
    pub fn footing(&self, p: Vec3) -> f32 {
        self.loft(p).map_or_else(|| self.height(p.x, p.z), |l| l.floor(p.x, p.z))
    }
    /// What stands around somebody on the floor they are on, and how high that floor is if it is an upper one.
    fn around(&self, p: Vec3) -> (&[Block], Option<f32>) {
        self.loft(p).map_or_else(|| (self.near(p.x, p.z), None), |l| (&l.walls[..], Some(l.high)))
    }
    /// The same as `blocked` on the floor that a point is on.
    pub fn shut(&self, p: Vec3, r: f32) -> bool {
        self.around(p).0.iter().any(|b| b.contact(p.x, p.z, r).is_some())
    }
    pub fn deck(&mut self, d: Deck) {
        let cell = |v: f32| (v / 12.).floor() as i32;
        for i in cell(d.x0)..=cell(d.x1) {
            for j in cell(d.z0)..=cell(d.z1) {
                self.decks.entry((i, j)).or_default().push(d);
            }
        }
    }
    pub fn pave(&mut self, s: Slab) {
        let f = |v: f32| (v / 12.0).floor() as i32;
        let r = s.a.hypot(s.b) + 0.5;
        for i in f(s.x - r)..=f(s.x + r) {
            for j in f(s.z - r)..=f(s.z + r) {
                self.slabs.entry((i, j)).or_default().push(s);
            }
        }
    }
    /// Is there a slab here for grass to break its neck on?
    pub fn paved(&self, x: f32, z: f32, m: f32) -> bool {
        let cell = ((x / 12.).floor() as i32, (z / 12.).floor() as i32);
        self.kerbs.get(&cell).is_some_and(|l| l.iter().any(|k| k.supports(x,z))) ||
        self.slabs.get(&cell).is_some_and(|l| l.iter().any(|s| s.has(x, z, m)))
    }
    /// Takes away everything east of a line, blocks and floors.
    pub fn raze(&mut self, x0: f32) {
        self.blocks.retain(|k, v| {
            if (k.0 + 1) as f32 * 12.0 > x0 {
                v.retain(|b| b.x < x0);
            }
            !v.is_empty()
        });
        self.decks.retain(|_, decks| {
            decks.retain(|d| d.x0 < x0 - 4.0);
            !decks.is_empty()
        });
        self.shafts.retain(|e| e.place == 0);
    }
    /// Takes away everything whose middle is there, walls and floors.
    pub(super) fn clear_out(&mut self, gone: impl Fn(f32, f32) -> bool) {
        self.blocks.values_mut().for_each(|v| v.retain(|b| !gone(b.x, b.z)));
        self.decks.values_mut().for_each(|v| v.retain(|d| !gone((d.x0 + d.x1) * 0.5, (d.z0 + d.z1) * 0.5)));
        self.slabs.values_mut().for_each(|v| v.retain(|s| !gone(s.x, s.z)));
    }
    pub fn unblock(&mut self, x: f32, z: f32) {
        self.blocks.values_mut().for_each(|v| v.retain(|b| (b.x - x).abs() > 0.01 || (b.z - z).abs() > 0.01));
    }
    /// The same for something small that comes and goes, without looking through the whole world for it.
    pub fn unblock_small(&mut self, x: f32, z: f32) {
        let (i, j) = ((x / 12.0).floor() as i32, (z / 12.0).floor() as i32);
        for k in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (i + a, j + b))) {
            if let Some(v) = self.blocks.get_mut(&k) {
                v.retain(|b| (b.x - x).abs() > 0.01 || (b.z - z).abs() > 0.01);
            }
        }
    }
    /// The floor something stands on.
    fn foot(&self, b: &Block) -> f32 {
        if b.h == PIT_WALL {
            let near = |e: &&Shaft| (e.frame.at[0] - b.x).abs() < 14.0 && (e.frame.at[2] - b.z).abs() < 14.0;
            return self.shafts.iter().find(near).map_or(0.0, |e| e.frame.at[1]) - PIT_FOOT;
        }
        if b.x > DEPTH { self.height(b.x, b.z) } else { soil(b.x, b.z) }
    }
    pub fn all(&self) -> impl Iterator<Item = Block> + '_ {
        self.blocks.iter().flat_map(|(k, l)| l.iter().filter(move |b| ((b.x / 12.0).floor() as i32, (b.z / 12.0).floor() as i32) == *k)).copied()
    }
    pub fn near(&self, x: f32, z: f32) -> &[Block] {
        self.blocks.get(&((x / 12.0).floor() as i32, (z / 12.0).floor() as i32)).map_or(&[], |v| v)
    }
    /// What stands within reach of somebody and higher than their waist, the nearest first.
    pub fn beside(&self, p: Vec3, r: f32) -> Beside {
        let mut out: Beside = [None; 4];
        let mut far = [f32::MAX; 4];
        let (l, floor) = self.around(p);
        for b in l.iter().filter(|b| b.contact(p.x, p.z, r).is_some()) {
            let top = floor.unwrap_or_else(|| self.foot(b)) + b.h;
            if top < p.y + 0.6 {
                continue;
            }
            let w = Wall { b: *b, top };
            let d = w.skin(p).0;
            if let Some(i) = (0..4).find(|&i| d < far[i]) {
                out.copy_within(i..3, i + 1);
                far.copy_within(i..3, i + 1);
                (out[i], far[i]) = (Some(w), d);
            }
        }
        out
    }
    /// Something at the height of the hands right in front of somebody: a counter, a table, an anvil.
    pub fn bench(&self, p: Vec3, yaw: f32) -> bool {
        [0.55, 0.8, 1.05, 1.3].iter().map(|k| p + Vec3::heading(yaw) * *k).any(|q| {
            let (l, floor) = self.around(q);
            l.iter().any(|b| b.contact(q.x, q.z, 0.12).is_some() && (0.55..1.6).contains(&(floor.unwrap_or_else(|| self.foot(b)) + b.h - p.y)))
        })
    }
    pub fn blocked(&self, x: f32, z: f32, r: f32) -> bool {
        self.near(x, z).iter().any(|b| b.contact(x, z, r).is_some())
    }
    /// Segment test for UI and aim. Check thin walls analytically, without
    /// reading pixels from the GPU or sampling the terrain every few cm.
    pub fn sight(&self, from: Vec3, to: Vec3) -> bool {
        let d = to - from;
        let cell = |v: f32| (v/12.).floor() as i32;
        let mut seen = usize::MAX;
        for i in cell(from.x.min(to.x))..=cell(from.x.max(to.x)) {
            for j in cell(from.z.min(to.z))..=cell(from.z.max(to.z)) {
                if self.blocks.get(&(i,j)).is_some_and(|l| l.iter().any(|b| b.cuts(from, d, || self.foot(b)))) { return false; }
                for k in self.above.get(&(i, j)).into_iter().flatten() {
                    if std::mem::replace(&mut seen, *k) == *k { continue; }
                    let l = &self.lofts[*k];
                    if from.y.max(to.y) > l.high && l.walls.iter().any(|b| b.cuts(from, d, || l.high)) { return false; }
                    // and nobody sees through the floor, but where the stairs come up through it
                    let t = (l.high - 0.15 - from.y) / if d.y.abs() < 1e-4 { 1e-4 } else { d.y };
                    let q = from + d * t;
                    if (0.0..1.0).contains(&t) && l.has(q.x, q.z) && !l.open(q.x, q.z) { return false; }
                }
            }
        }
        let steps = (d.flat()/1.5).ceil() as usize;
        for i in 1..steps {
            let p = from + d*(i as f32/steps as f32);
            if p.y < self.height(p.x,p.z) { return false; }
        }
        true
    }
    pub fn hits_solid(&self, p: Vec3, r: f32) -> bool {
        let (l, floor) = self.around(p);
        l.iter().any(|b| {
            if b.contact(p.x, p.z, r).is_none() { return false; }
            let floor = floor.unwrap_or_else(|| self.foot(b));
            p.y + r >= floor && p.y - r <= floor + b.h
        })
    }
    /// Whether there is water there, so much deeper than nothing. The stairs down to a dungeon are dry, however deep they go.
    pub fn flooded(&self, x: f32, z: f32, deep: f32) -> bool {
        self.steps(x, z).is_none() && self.height(x, z) < WATER - deep
    }
    pub fn kerb_top(&self, x: f32, z: f32) -> Option<f32> {
        let cell = ((x / 12.).floor() as i32, (z / 12.).floor() as i32);
        self.kerbs.get(&cell)?.iter().filter(|k| k.supports(x, z))
            .map(|k| k.top).max_by(f32::total_cmp)
    }
    pub fn height(&self, x: f32, z: f32) -> f32 {
        if let Some(y) = self.steps(x, z) { return y; }
        let mut h = soil(x, z);
        if let Some(top) = self.kerb_top(x, z) { h = h.max(top); }
        let cell = ((x / 12.).floor() as i32, (z / 12.).floor() as i32);
        let Some(decks) = self.decks.get(&cell) else { return h };
        for d in decks {
            if let Some(y) = d.at(x, z) {
                h = h.max(y);
            }
        }
        h
    }
    /// Moves someone, sliding along what is in the way. Says whether something was.
    pub fn walk(&self, p: &mut Vec3, x: f32, z: f32, r: f32) -> bool {
        self.pass(p, x, z, r, f32::NEG_INFINITY)
    }
    /// Is this low enough to get over for someone whose feet are at a height? Knees come up a little on the way.
    fn under(&self, b: &Block, feet: f32, floor: Option<f32>) -> bool {
        b.h <= HURDLE && feet > f32::NEG_INFINITY && floor.unwrap_or_else(|| self.foot(b)) + b.h <= feet + 0.34
    }
    /// The top of something low and broad that somebody stands on or comes down on: a crate, a boulder, a table.
    pub fn perch(&self, x: f32, z: f32, feet: f32) -> Option<f32> {
        let (l, floor) = self.around(v3(x, feet, z));
        l.iter().filter(|b| b.a.min(b.b) > 0.22 && self.under(b, feet - 0.16, floor) && b.contact(x, z, 0.05).is_some()).map(|b| floor.unwrap_or_else(|| self.foot(b)) + b.h).max_by(f32::total_cmp)
    }
    /// The same as `walk` for someone whose feet are at a height: low things below them are not in the way.
    pub fn pass(&self, p: &mut Vec3, x: f32, z: f32, r: f32, feet: f32) -> bool {
        // A step shorter than the collider radius cannot cross a thin wall.
        let stride = (r * 0.72).clamp(0.035, 0.30);
        let n = (x.hypot(z) / stride).ceil().max(1.0);
        let mut hit = false;
        for _ in 0..n as usize {
            let from = *p;
            p.x += x / n;
            p.z += z / n;
            // Resolve corners iteratively. Requery the cell after large corrections.
            for _ in 0..4 {
                let mut moved = false;
                let (l, floor) = self.around(*p);
                for b in l {
                    if let Some((dx, dz)) = b.contact(p.x, p.z, r) {
                        if self.under(b, feet, floor) {
                            continue;
                        }
                        hit = true;
                        p.x += dx;
                        p.z += dz;
                        moved |= dx*dx + dz*dz > 1e-9;
                    }
                }
                if !moved { break; }
            }
            // The sea floor crosses WATER at shore=-11. Allow about one
            // metre of wading, sliding along the local coastline at the limit.
            if p.x < DEPTH && p.x.abs().max(p.z.abs()) > 1000. {
                let coast = |x: f32, z: f32| shore(x as f64, z as f64) as f32 + 13.0;
                let depth = coast(p.x, p.z);
                if depth < 0.0 {
                    hit = true;
                    let u = (coast(p.x + 0.1, p.z) - coast(p.x - 0.1, p.z)) * 5.;
                    let v = (coast(p.x, p.z + 0.1) - coast(p.x, p.z - 0.1)) * 5.;
                    let correction = (0.001 - depth) / (u*u + v*v).max(0.01);
                    p.x += u * correction;
                    p.z += v * correction;
                    if coast(p.x, p.z) < -0.003 || self.blocked(p.x, p.z, r) || (*p - from).flat() > stride * 1.1 {
                        *p = from;
                    }
                }
            }
        }
        hit
    }
    /// How far the camera can pull back before a wall gets in the way.
    pub fn clear(&self, from: Vec3, to: Vec3, r: f32) -> f32 {
        let n = ((to - from).len() / 0.15).ceil().max(1.0);
        for i in 1..=n as usize {
            let t = i as f32 / n;
            let p = from.lerp(to, t);
            let touches = |point: Vec3| point.y < self.footing(point) + 0.15
                || self.steps(point.x, point.z).is_some_and(|y| point.y > y + wells::HIGH - 0.15)
                || {
                    let (l, floor) = self.around(point);
                    l.iter().any(|b| b.h > 2.2 && b.contact(point.x, point.z, r).is_some() && point.y < floor.unwrap_or_else(|| self.foot(b)) + b.h)
                };
            if touches(p) {
                let (mut lo, mut hi) = ((i - 1) as f32 / n, t);
                for _ in 0..4 {
                    let mid = (lo + hi) * 0.5;
                    if touches(from.lerp(to, mid)) { hi = mid; } else { lo = mid; }
                }
                return lo;
            }
        }
        1.0
    }
}

/// The camp of the outcasts, hidden in the wild.
pub const HOLLOW: (f32, f32, f32) = (-430.0, 110.0, 17.0);
/// East of here lies nothing but rooms: castles from within, and the dungeons.
pub const DEPTH: f32 = lore::wells::DEPTH;
/// Where the floors of the dungeons are laid out, one at a time.
pub const PIT: f32 = lore::wells::PIT;
/// Distance to safe ground, and the way out of it.
pub fn sanctuary(x: f32, z: f32) -> (f32, Vec3) {
    let d = haven(x, z);
    if d > 12.0 {
        return (d, Vec3::ZERO);
    }
    (d, v3(haven(x + 0.5, z) - haven(x - 0.5, z), 0., haven(x, z + 0.5) - haven(x, z - 0.5)).norm())
}
/// Which people rule over the town here, if there is one.
pub fn city_at(x: f32, z: f32, m: f32) -> Option<&'static str> {
    if in_city(x, z, m) {
        return Some("empire");
    }
    SEATS.iter().find(|c| (x - c.x as f32).hypot(z - c.z as f32) < c.r as f32 + m).map(|c| realm_id(c.realm))
}
pub fn realm_id(r: Realm) -> &'static str {
    match r {
        Realm::Empire => "empire",
        Realm::Dwarf => "dwarf",
        Realm::Elf => "elf",
        Realm::Beast => "beast",
        Realm::Human => "human",
    }
}
/// Distance to the nearest town or village. Below zero is inside, where no monster goes.
pub fn haven(x: f32, z: f32) -> f32 {
    let dx = (CITY.x0 - 6.0 - x).max(x - CITY.x1 - 6.0);
    let dz = (CITY.back - 6.0 - z).max(z - CITY.z1 - 6.0);
    let mut d = if dx <= 0.0 && dz <= 0.0 { dx.max(dz) } else { dx.max(0.0).hypot(dz.max(0.0)) };
    if x > DEPTH {
        return 99.0;
    }
    for (i, s) in STOPS.iter().enumerate() {
        let far = (x - s.x as f32).hypot(z - s.z as f32);
        d = d.min(far - 25.0);
        // and as far out as they are going to build, with a few steps around it
        if far < 75.0 {
            d = d.min(lore::sites::gap(x, z) - 4.0).min(far - lore::sites::ring(i).map_or(0.0, |r| r.r + 1.0));
        }
    }
    d = d.min((x - HOLLOW.0).hypot(z - HOLLOW.1) - 25.0);
    // whatever players have built is a little of a haven too
    d = d.min(lore::estates::gap(x, z) - 6.0);
    for s in &SEATS {
        d = d.min((x - s.x as f32).hypot(z - s.z as f32) - s.r as f32 - 5.0);
    }
    for y in &YARDS {
        d = d.min((x - y[0]).hypot(z - y[1]) - 18.0);
    }
    d
}
pub fn zone(x: f32, z: f32) -> &'static str {
    let near = |a: f64, b: f64, r: f64| (x as f64 - a).hypot(z as f64 - b) < r;
    if let Some(c) = CAMPS.iter().find(|c| near(c.x, c.z, c.r + 6.0)) {
        return c.name;
    }
    if yard_at(x, z, 0.0).is_some() {
        return "Training Yard";
    }
    if in_city(x, z, 0.0) {
        if let Some(h) = hall_at(x, z) {
            return h.name;
        }
        if (x - ARENA[0]).hypot(z - ARENA[1]) < ARENA[2] {
            return "The Arena";
        }
        return if z < -152.0 { "King’s Castle" } else { "Lightholm" };
    }
    if let Some(s) = SEATS.iter().find(|s| near(s.x, s.z, s.r + 6.0)) {
        return s.name;
    }
    let r = x.hypot(z);
    if r < 245.0 {
        return match () {
            _ if x > 60.0 && z < -60.0 => "Crystal Grove",
            _ if x < -60.0 && z < 90.0 => "Westwood",
            _ if x > 90.0 => "Sun Coast",
            _ => "Windmeadow",
        };
    }
    let reach = if r < 600.0 { 260.0 } else { 85.0 };
    let best = SHRINES[7..].iter().map(|s| (s.0, (s.1 - x).hypot(s.2 - z))).filter(|s| s.1 < reach).min_by(|a, b| a.1.total_cmp(&b.1));
    best.map_or_else(
        || match biome(x as f64, z as f64) {
            Biome::Snow => "The Northern Snows",
            Biome::Deep => "The Deepwood",
            Biome::Meadow => "The Open Meadows",
            Biome::Mint => "The Blossom Downs",
            Biome::Wheat => "The Golden Fields",
            Biome::Autumn => "The Amber Hills",
            Biome::Elven => "The Silver Forest",
            Biome::Savanna => "The Rukhara Plains",
            Biome::Coast => "Lastlight Heath",
        },
        |b| b.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outer_land_and_river_beds() {
        for x in [-2800.,2800.] {
            for z in [-2800.,2800.] {
                assert!(shore(x,z)>0.);
                assert_eq!(road(x,z), FAR);
            }
        }
        assert!(soil64(2490.,0.) < WATER as f64 - 1.);
        assert!(soil64(620.,2910.) < WATER as f64 - 3.);
        assert!(soil64(0.,-2326.) < WATER as f64 - 1.);
    }
    #[test]
    fn kharad_has_more_land_than_elowyn() {
        let (mut kharad, mut elowyn) = (0, 0);
        for x in -70..70 {
            for z in -70..70 {
                let (x, z) = (x as f64 * 40., z as f64 * 40.);
                if shore(x, z) < 0. { continue; }
                match realm_at(x, z) {
                    Realm::Dwarf => kharad += 1,
                    Realm::Elf => elowyn += 1,
                    _ => {}
                }
            }
        }
        assert!(kharad > elowyn && elowyn > 0);
    }
    /// The first game wrote down its ground in 900 places. The continent must not have moved.
    #[test]
    fn the_continent_is_the_same() {
        for l in include_str!("samples.txt").lines() {
            let p: Vec<&str> = l.split(' ').collect();
            let n: Vec<f64> = p[..4].iter().map(|v| v.parse().unwrap()).collect();
            // The south-western extension and its new approach road change these samples.
            let extension = (n[0] + 1540.).hypot(n[1] - 1540.) < 1310.;
            let approach = n[0] < -480. && n[1] > 910. && n[1] < 1660. && n[0] > -1560.;
            if n[0].hypot(n[1]) > 1550. || extension || approach || (n[0]+878.).hypot(n[1]-624.)<80. {
                assert!(soil64(n[0], n[1]).is_finite());
                assert!(road(n[0], n[1]) <= n[3] + 0.02);
                continue;
            }
            assert!((bare(n[0], n[1]) - n[2]).abs() < 0.02, "height at {l}: {}", bare(n[0], n[1]));
            assert!((road(n[0], n[1]) - n[3]).abs() < 0.02, "road at {l}: {}", road(n[0], n[1]));
            assert_eq!(format!("{:?}", biome(n[0], n[1])).to_lowercase(), p[4], "nature at {l}");
        }
    }
    #[test]
    fn khazrun_has_a_flat_home_and_high_ridges() {
        let h=soil(-1570.,1570.);
        assert!((h-soil(-1570.,1588.)).abs()<0.1);
        let mut peaks=0;
        for i in -28..=28 { for j in -28..=28 {
            if soil(-1570.+i as f32*10.,1570.+j as f32*10.)>48. {peaks+=1;}
        }}
        assert!(peaks>100);
        assert!(soil(-890.,624.)>soil(-911.,624.)+10.);
    }
    #[test]
    fn circular_corners_and_thin_walls() {
        let mut s = Solids::default();
        s.block(Block { x: 12., z: 12., a: 0.01, b: 1., h: 3., round: false });
        assert!(!s.blocked(12.36, 13.35, 0.4));
        assert!(s.blocked(12.21, 13.2, 0.4));
        let mut p = v3(6., 0., 12.);
        assert!(s.walk(&mut p, 13., 0., 0.08));
        assert!((p.x - 11.91).abs() < 0.001);
        assert!(s.blocked(12., 12., 0.));
        let floor = s.height(12., 12.);
        assert!(s.hits_solid(v3(12.09, floor + 3.06, 12.), 0.1));
        assert!(!s.hits_solid(v3(12., floor + 3.2, 12.), 0.1));
        assert!(!s.hits_solid(v3(12., floor - 0.2, 12.), 0.1));
        let a = v3(11., floor+1., 12.);
        let b = v3(13., floor+1., 12.);
        assert!(!s.sight(a,b) && !s.sight(b,a));
        assert!(s.sight(a+Vec3::Y*4., b+Vec3::Y*4.));
        assert!(s.sight(a,v3(11.9,floor+1.,12.)));
        s.block(Block { x: 16., z: 12., a: 0.3, b: 0.3, h: 4., round: true });
        let y = s.height(16.,12.) + 1.;
        assert!(!s.sight(v3(15.,y,12.),v3(17.,y,12.)));
    }
    #[test]
    fn wading_reaches_water_but_stops_before_deep_sea() {
        let s = Solids::default();
        let mut p = v3(3400., 0., 0.);
        while shore(p.x as f64,0.) > 6. { p.x += 1.; }
        assert!(s.walk(&mut p, 35., 0., 0.35));
        let h = s.height(p.x, p.z);
        assert!(h < WATER && h >= WATER - 1.01, "coast {p:?}, height {h}");
        let at = p;
        s.walk(&mut p, -1., 0., 0.35);
        assert!(p.x < at.x - 0.8);
    }
    #[test]
    fn fences_can_be_jumped_and_crates_stood_on() {
        let mut s = Solids::default();
        s.block(Block { x: 160.0, z: 200.0, a: 0.1, b: 5.0, h: 1.2, round: false });
        s.block(Block { x: 170.0, z: 200.0, a: 0.6, b: 0.6, h: 1.0, round: false });
        s.block(Block { x: 180.0, z: 200.0, a: 0.1, b: 5.0, h: 3.0, round: false });
        let foot = soil(160.0, 200.0);
        let try_it = |x: f32, feet: f32| {
            let mut p = v3(x - 1.5, 0., 200.0);
            s.pass(&mut p, 3.0, 0., 0.36, feet);
            p.x > x
        };
        // on foot and after a single hop it stands in the way, after two jumps it does not
        assert!(!try_it(160.0, foot) && !try_it(160.0, foot + 0.7) && try_it(160.0, foot + 1.0));
        assert!(!try_it(180.0, soil(180.0, 200.0) + 1.5), "a wall stays a wall");
        let top = soil(170.0, 200.0) + 1.0;
        assert_eq!(s.perch(170.0, 200.0, top), Some(top));
        assert_eq!(s.perch(170.0, 200.0, top - 0.5), None);
        assert_eq!(s.perch(160.0, 200.0, top + 1.0), None, "nobody balances on a fence");
    }
    #[test]
    fn walls_stop_and_let_slide() {
        let mut s = Solids::default();
        s.block(Block { x: 160.0, z: 200.0, a: 2.0, b: 5.0, h: 3.0, round: false });
        let mut p = v3(156.0, 0.0, 200.0);
        assert!(s.walk(&mut p, 5.0, 1.0, 0.4));
        assert!((p.x - 157.6).abs() < 1e-3 && (p.z - 201.0).abs() < 1e-3, "{p:?}");
    }
}
#[cfg(test)]
mod slopes {
    use super::*;
    #[test]
    #[ignore]
    fn how_steep() {
        for (i, r) in ROADS.iter().enumerate() {
            let l = (r[2] - r[0]).hypot(r[3] - r[1]);
            let n = (l / 2.0).ceil().max(1.0) as usize;
            let at = |k: usize| { let t = k as f64 / n as f64; (r[0] + (r[2] - r[0]) * t, r[1] + (r[3] - r[1]) * t) };
            let mut worst = (0.0, 0.0, 0.0);
            for k in 0..n {
                let (a, b) = (at(k), at(k + 1));
                let g = (soil64(b.0, b.1) - soil64(a.0, a.1)).abs() / (l / n as f64);
                if g > worst.0 { worst = (g, a.0, a.1); }
                if PEAKS.iter().chain(&RANGES).any(|h| (a.0 - h.x).hypot(a.1 - h.z) < h.flat + h.slope * 0.8) { worst.0 = -9.0; break; }
            }
            if worst.0 > 0.26 { println!("road {i} {:.0?} grade {:.2} at {:.0} {:.0}", r, worst.0, worst.1, worst.2); }
        }
        for s in &SEATS {
            println!("{} {:.1}", s.name, soil64(s.x, s.z));
            for a in 0..8 {
                let (u, v) = (a as f64 * 0.785398).sin_cos();
                let l: Vec<String> = (0..12).map(|k| s.r + k as f64 * 5.0).map(|d| format!("{:.1}", soil64(s.x + u * d, s.z + v * d))).collect();
                println!("  {:>4} {}", a * 45, l.join(" "));
            }
        }
    }
}
