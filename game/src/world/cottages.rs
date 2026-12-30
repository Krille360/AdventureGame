//! What people build themselves: the houses on the plots in `lore::sites`, and in `hamlet.rs` what a village gets besides
//! them. Each is put together of pieces in the order in which they are made, from the first spade in the ground to the
//! lantern by the door, so that a house which is not finished is the same one with the rest left out: nothing is sent to
//! the card again as it grows.
use super::hamlet;
use super::steading;
use super::*;
use ink::render::Scene;
use lore::sites::{along, kind, parts, phase, site, work, Kind, Phase, HALF, HOUSE, JOBS, PLOT, SITES, SQUARE, STALL};

/// From the floor to the eaves, and how thick the walls are.
const HIGH: f32 = 2.75;
const THICK: f32 = 0.2;
/// Half the door, and how high it is.
const DOOR: [f32; 2] = [0.56, 2.08];
/// The windows: half as wide, from where and to where.
const PANE: [f32; 3] = [0.46, 0.98, 1.98];
/// The platform one stands on to lay a roof: how far out from the wall, how wide, how high above the floor, and half as long.
pub const SCAFFOLD: [f32; 4] = [0.78, 0.86, 1.30, 3.1];

/// Where a job is done: the middle of the floor and how it is turned. A square and a palisade have the well in the middle.
pub fn frame(n: usize) -> ([f32; 3], u8) {
    static ALL: OnceLock<Vec<([f32; 3], u8)>> = OnceLock::new();
    // those of players come and go, and are looked up by where they stand
    type Own = HashMap<usize, (lore::sites::Site, ([f32; 3], u8))>;
    static OWN: std::sync::RwLock<Option<Own>> = std::sync::RwLock::new(None);
    let on = |s: &lore::sites::Site, mid: [f32; 2], half: [f32; 2], up: f32| {
        let c = s.at(mid[0], mid[1]);
        let y = (-3..=3).flat_map(|i| (-3..=3).map(move |j| (i, j))).map(|(i, j)| {
            let q = s.at(mid[0] + half[0] * i as f32 / 3.0, mid[1] + half[1] * j as f32 / 3.0);
            soil(q[0], q[1])
        }).fold(f32::MIN, f32::max) + up;
        ([c[0], y, c[1]], s.turn)
    };
    if n >= JOBS {
        let (k, s) = lore::estates::own(n);
        if let Some(q) = OWN.read().unwrap().as_ref().and_then(|l| l.get(&n)).filter(|q| q.0 == s) {
            return q.1;
        }
        let q = if k == Kind::House { on(&s, HOUSE, HALF, 0.26) } else { ([s.x, soil(s.x, s.z), s.z], s.turn) };
        OWN.write().unwrap().get_or_insert_default().insert(n, (s, q));
        return q;
    }
    ALL.get_or_init(|| (0..JOBS).map(|n| {
        match kind(n) {
            // the floor is a step above the highest ground under it
            (Kind::House, n) => on(&SITES[n], HOUSE, HALF, 0.26),
            (Kind::Store, v) if lore::sites::store(v).is_some() => on(lore::sites::store(v).unwrap(), [0.0; 2], [STALL[0] - 0.4, STALL[1] - 0.4], 0.05),
            (_, v) => { let c = &lore::lands::STOPS[v]; ([c.x as f32, soil(c.x as f32, c.z as f32), c.z as f32], 0) }
        }
    }).collect())[n]
}
pub fn floor(n: usize) -> f32 {
    frame(n).0[1]
}
/// Somewhere by what is being built, seen from the middle of its floor.
pub fn spot(n: usize, p: Vec3) -> Vec3 {
    let (c, turn) = frame(n);
    let (sin, cos) = [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)][turn as usize % 4];
    v3(c[0] + p.x * cos + p.z * sin, c[1] + p.y, c[2] - p.x * sin + p.z * cos)
}
/// Which way it looks.
pub fn yaw(n: usize) -> f32 {
    frame(n).1 as f32 * PI * 0.5
}
/// In whose land it is built, and so in what manner.
pub(super) fn realm(n: usize) -> Realm {
    if n < JOBS {
        return hamlet::realm(n);
    }
    let (c, _) = frame(n);
    realm_at(c[0] as f64, c[2] as f64)
}
pub(super) fn seed(n: usize) -> u32 {
    let (c, _) = frame(n);
    ((c[0] * 7.0) as i32 as u32).wrapping_mul(2654435761) ^ ((c[2] * 5.0) as i32 as u32).wrapping_mul(40503) ^ (n as u32 * 97)
}
/// How long the street is from the steps before a house to the road, the square or the street that is there already: from
/// where to where, seen from the middle of the floor.
pub fn lane(n: usize) -> [f32; 2] {
    if n >= JOBS {
        // out in the country it is a few steps of trodden earth
        let q = spot(n, v3(0., 0., HALF[1] + 0.9));
        let from = HALF[1] + 0.42 + 0.27 * steps(floor(n) - soil(q.x, q.z)) as f32;
        return [from, from + 2.4];
    }
    lanes()[n].0
}
/// Whether that street is laid with stones: only where the one it leads to is. Otherwise it is a trodden path with gravel on
/// it, of the same earth as the road.
pub fn paved(n: usize) -> bool {
    n < JOBS && lanes()[n].1
}
fn lanes() -> &'static [([f32; 2], bool)] {
    static ALL: OnceLock<Vec<([f32; 2], bool)>> = OnceLock::new();
    ALL.get_or_init(|| (0..SITES.len()).map(|n| {
        let p = SITES[n].place as usize;
        let q = spot(n, v3(0., 0., HALF[1] + 0.9));
        let from = HALF[1] + 0.42 + 0.27 * steps(floor(n) - soil(q.x, q.z)) as f32;
        let on_stones = |z: f32| {
            let q = spot(n, v3(0., 0., z));
            match p {
                0 => street(q.x, q.z) < 0.1,
                p if p < lore::routes::VILLAGES => seat_street(&lore::lands::SEATS[p - 1], q.x as f64, q.z as f64) < 0.1 && lore::lands::SEATS[p - 1].realm != Realm::Beast,
                _ => false,
            }
        };
        let end = (0..60).map(|i| from + i as f32 * 0.25).find(|z| {
            let q = spot(n, v3(0., 0., *z));
            match p {
                0 => street(q.x, q.z) < 0.1,
                p if p < lore::routes::VILLAGES => seat_street(&lore::lands::SEATS[p - 1], q.x as f64, q.z as f64) < 0.1 || road(q.x as f64, q.z as f64) < 3.4,
                p => { let c = &lore::lands::STOPS[p - lore::routes::VILLAGES]; road(q.x as f64, q.z as f64) < 3.4 || (q.x - c.x as f32).hypot(q.z - c.z as f32) < SQUARE + 0.3 }
            }
        });
        let to = end.unwrap_or(from + 2.0).max(from + 0.5);
        ([from, to], on_stones(to + 0.3))
    }).collect())
}
/// How many steps there are from the ground up to a door that is so high.
fn steps(high: f32) -> usize {
    (high / 0.20).ceil().clamp(1.0, 7.0) as usize
}
/// On which side the chimney stands.
fn hearth(n: usize) -> f32 {
    if seed(n) >> 4 & 1 == 0 { 1.0 } else { -1.0 }
}

/// What they are built of in each land.
struct Style {
    realm: Realm,
    wall: Rgb,
    plaster: u8,
    post: Rgb,
    base: Rgb,
    roof: Rgb,
    ridge: Rgb,
    door: Rgb,
    shutter: Rgb,
    /// From the eaves up to the ridge, over one half of the house: how far from the middle, and how high above the walls.
    line: &'static [[f32; 2]],
    /// How far the roof goes past the gables.
    over: f32,
}
fn style(n: usize) -> Style {
    let k = seed(n);
    let one = |l: &[u32], by: u32| hex(l[(k >> by) as usize % l.len()]);
    match realm(n) {
        Realm::Elf => Style {
            realm: Realm::Elf, wall: one(&[0xdfd9e2, 0xd9dcdf, 0xe4dccf], 3), plaster: mat::PLAIN, post: hex(0xc9a24e), base: hex(0xb4b9c4), roof: one(&[0x1f7480, 0x2f7f6e, 0x31698c], 7), ridge: GOLD,
            door: one(&[0x8a6446, 0x5f7a5c], 9), shutter: GOLD, line: &[[3.62, -0.24], [2.75, 0.30], [1.72, 1.10], [0.80, 2.15], [0., 3.45]], over: 0.62,
        },
        Realm::Beast => Style {
            realm: Realm::Beast, wall: one(&[0x8a6450, 0x9a7354, 0x7d5a48], 3), plaster: mat::PLAIN, post: hex(0x4e3029), base: hex(0x8a7568), roof: one(&[0xe8d287, 0xd9bd74, 0xcfa35e], 7), ridge: hex(0x5d3a30),
            door: one(&[0x6a4334, 0x7a3a30], 9), shutter: hex(0x6a4334), line: &[[3.80, -0.62], [2.75, 0.42], [1.80, 1.42], [0.88, 2.36], [0., 3.18]], over: 0.80,
        },
        Realm::Dwarf => Style {
            realm: Realm::Dwarf, wall: hex(0x5d5a66), plaster: mat::STONE, post: hex(0x4a4753), base: hex(0x403e49), roof: one(&[0x4f4a55, 0x5a4a48], 7), ridge: hex(0xc07a48),
            door: hex(0x7a3f30), shutter: hex(0xb46739), line: &[[3.40, -0.12], [2.60, 0.36], [1.75, 0.82], [0.88, 1.20], [0., 1.46]], over: 0.40,
        },
        r => Style {
            realm: r, wall: one(&[0xe9dfc9, 0xe3d5bb, 0xe7dccf, 0xdccbb0], 3), plaster: mat::PLAIN, post: one(&[0x5a3a33, 0x6b4334], 5), base: hex(0x8d8892),
            roof: if r == Realm::Human { one(&[0x2f4c86, 0x3b5f8f], 7) } else { one(&[0xa8683c, 0x2f4c86, 0x8f4a38, 0x9c6a44], 7) }, ridge: one(&[0x5a3a33, 0x6b4334], 5),
            door: one(&[0x7a3d38, 0x4f7a72, 0x3f5a86, 0x7a5236], 9), shutter: one(&[0x3f5a86, 0x7a4a34, 0x5f7a52, 0x8f4a38], 11), line: &[[3.42, -0.52], [2.60, 0.28], [1.75, 1.13], [0.88, 1.98], [0., 2.86]], over: 0.52,
        },
    }
}

/// All of a house, and after which corner each piece of it ends.
pub(super) struct Plan {
    pub b: Builder,
    pub ends: Vec<u32>,
    /// Which pieces belong to each part of the work, in the order of `lore::sites::parts`.
    pub parts: Vec<std::ops::Range<usize>>,
}
/// A stretch of wall: which side of the house, and from where to where along it, seen from outside.
const STRETCHES: [(usize, f32, f32); 6] = [(0, -HALF[0], 0.0), (0, 0.0, HALF[0]), (1, -HALF[1], HALF[1]), (2, -HALF[0], 0.0), (2, 0.0, HALF[0]), (3, -HALF[1], HALF[1])];
/// Outside of one side of the house: x runs along it, and z points away from it.
fn face(k: usize) -> Mat4 {
    let q = Quat::axis(Vec3::Y, k as f32 * PI * 0.5);
    let out = if k.is_multiple_of(2) { HALF[1] } else { HALF[0] };
    Mat4::trs(q.rot(v3(0., 0., out)), q, Vec3::ONE)
}
/// Where the windows are on each side, from the middle of it.
fn windows(n: usize, k: usize) -> &'static [f32] {
    match k {
        0 => &[-1.95, 1.95],
        2 => &[-1.6, 1.6],
        1 if hearth(n) < 0.0 => &[0.0],
        3 if hearth(n) > 0.0 => &[0.0],
        _ => &[],
    }
}
fn house(n: usize) -> Plan {
    let s = style(n);
    let mut b = Builder::new();
    let mut ends: Vec<u32> = Vec::new();
    let mut parts: Vec<std::ops::Range<usize>> = vec![0..0; 7];
    let mid = spot(n, Vec3::ZERO);
    let ground = |p: Vec3| { let q = spot(n, p); soil(q.x, q.z) - mid.y };
    b.push(Mat4::trs(mid, Quat::axis(Vec3::Y, yaw(n)), Vec3::ONE));
    let mut dice = Rng::new(seed(n) | 1);
    macro_rules! piece {
        ($($t:tt)*) => {{ $($t)*; ends.push(b.idx.len() as u32); }};
    }
    // ---------- a trench for the foot of the walls ----------
    let earth = hex(0x6d4c38);
    for k in 0..4 {
        piece!({
            let long = if k % 2 == 0 { HALF[0] } else { HALF[1] } + 0.34;
            let m = face(k);
            b.next();
            let steps = 9;
            for i in 0..steps {
                for (j, (z0, z1)) in [(-0.42f32, -0.1f32), (-0.1, 0.22), (0.22, 0.42)].into_iter().enumerate() {
                    let at = |i: usize, z: f32, high: f32| {
                        let p = m.point(v3(-long + long * 2.0 * i as f32 / steps as f32, 0., z));
                        v3(p.x, ground(p) + high, p.z)
                    };
                    // the earth lies in a bank along the outer edge
                    let h = |e: usize, i: usize| [0.02, 0.05, 0.15 + 0.05 * ((i * 5 + k) % 3) as f32, 0.02][e];
                    b.quad([at(i, z0, h(j, i)), at(i, z1, h(j + 1, i)), at(i + 1, z1, h(j + 1, i + 1)), at(i + 1, z0, h(j, i + 1))], earth.lit(0.9 + 0.07 * ((i * 3 + j + k) % 4) as f32), mat::PLAIN);
                }
            }
        });
    }
    parts[0] = 0..ends.len();
    // ---------- the foot ----------
    for course in 0..2 {
        for (k, from, to) in STRETCHES {
            piece!({
                b.push(face(k));
                let count = ((to - from) / 0.72).round().max(1.0) as usize;
                let wide = (to - from) / count as f32;
                for i in 0..count {
                    let x = from + wide * (i as f32 + 0.5);
                    let low = ground(face(k).point(v3(x, 0., 0.1))) - 0.25;
                    let (top, foot) = if course == 0 { (-0.24, low.min(-0.6)) } else { (0.02, -0.24) };
                    let rows = ((top - foot) / 0.46).ceil().max(1.0) as usize;
                    let h = (top - foot) / rows as f32;
                    for r in 0..rows {
                        let nudge = if (r + course) % 2 == 0 { 0.0 } else { wide * 0.12 };
                        let jut = 0.015 * dice.f();
                        b.next().cube(v3(x + nudge * 0.5, foot + h * (r as f32 + 0.5), -THICK * 0.5 + 0.05 + jut), v3(wide - 0.018, h - 0.014, THICK + 0.22), s.base.lit(0.9 + 0.16 * dice.f()), mat::STONE);
                    }
                }
                b.pop();
            });
        }
    }
    for half in [1.0f32, -1.0] {
        piece!({
            for i in 0..7 {
                let l = HALF[1] / 7.0;
                let c = if s.realm == Realm::Dwarf { s.base.lit(1.25 + 0.05 * (i % 3) as f32) } else { hex(0xa87f58).lit(0.92 + 0.05 * ((i * 5) % 3) as f32) };
                b.next().cube(v3(0., -0.03, half * l * (i as f32 + 0.5)), v3(HALF[0] * 2.0 - 0.1, 0.07, l - 0.014), c, if s.realm == Realm::Dwarf { mat::STONE } else { mat::WOOD });
            }
        });
    }
    parts[1] = parts[0].end..ends.len();
    // ---------- the frame ----------
    let stone = s.realm == Realm::Dwarf;
    let beam = if stone { mat::STONE } else if s.realm == Realm::Elf { mat::METAL } else { mat::WOOD };
    let [w, d] = HALF;
    let foot = 0.02;
    for (x, z) in [(-w, d), (-DOOR[0] - 0.1, d), (DOOR[0] + 0.1, d), (w, d), (w, 0.0), (w, -d), (0.0, -d), (-w, -d), (-w, 0.0)] {
        piece!({
            let p = v3(x - x.signum() * 0.10 * (x.abs() == w) as u8 as f32, 0., z - z.signum() * 0.10 * (z != 0.0) as u8 as f32);
            let corner = x.abs() == w && z.abs() == d;
            match s.realm {
                Realm::Elf => {
                    let r = if corner { 0.17 } else { 0.10 };
                    b.next().lathe(p, &[(r * 1.4, foot), (r * 1.4, 0.24), (r, 0.36), (r * 0.86, HIGH * 0.6), (r, HIGH - 0.3), (r * 1.5, HIGH - 0.04)], 12, if corner { s.wall.lit(1.05) } else { s.post }, if corner { mat::PLAIN } else { mat::METAL });
                    if corner {
                        for y in [0.38, HIGH - 0.34] {
                            b.next().lathe(p, &[(r, y - 0.03), (r * 1.24, y), (r, y + 0.03)], 12, GOLD, mat::METAL);
                        }
                    }
                }
                Realm::Beast => {
                    b.next().bar(v3(p.x, foot, p.z), v3(p.x, HIGH, p.z), if corner { 0.17 } else { 0.12 }, if corner { 0.145 } else { 0.10 }, 9, s.post.lit(0.95 + 0.1 * dice.f()), mat::WOOD);
                }
                Realm::Dwarf => {
                    let t = if corner { 0.62 } else { 0.34 };
                    for i in 0..4 {
                        let h = (HIGH + 0.05) / 4.0;
                        let t = t - 0.03 * i as f32;
                        b.next().cube(v3(p.x, h * (i as f32 + 0.5), p.z), v3(t, h - 0.016, t), s.post.lit(0.95 + 0.07 * ((i * 3) % 2) as f32), mat::STONE);
                    }
                    if corner {
                        b.next().cube(v3(p.x, HIGH - 0.02, p.z), v3(t + 0.08, 0.12, t + 0.08), s.ridge, mat::METAL);
                    }
                }
                _ => {
                    let t = if corner { 0.26 } else { 0.18 };
                    b.next().cube(v3(p.x, HIGH * 0.5, p.z), v3(t, HIGH, t), s.post.lit(0.94 + 0.12 * dice.f()), mat::WOOD);
                }
            }
        });
    }
    // the beams on top of them, and what holds the corners square
    for k in 0..4 {
        piece!({
            b.push(face(k));
            let long = if k % 2 == 0 { w } else { d };
            b.next().cube(v3(0., HIGH - 0.09, -0.10), v3(long * 2.0 + 0.12, 0.20, 0.22), if stone { s.ridge } else { s.post.lit(1.04) }, if stone { mat::METAL } else { beam });
            if !stone && s.realm != Realm::Elf {
                for e in [-1.0f32, 1.0] {
                    b.next().bar(v3(e * (long - 0.86), HIGH - 0.16, -0.045), v3(e * (long - 0.12), HIGH - 0.98, -0.045), 0.062, 0.062, 4, s.post, mat::WOOD);
                }
            }
            b.pop();
        });
    }
    // and what the roof lies on: pairs of rafters, and the ridge
    let top = s.line[s.line.len() - 1][1];
    for i in 0..5 {
        piece!({
            let x = -w + 0.12 + (w * 2.0 - 0.24) * i as f32 / 4.0;
            let c = if stone { hex(0x5a4236) } else { s.post };
            for z in [-1.0f32, 1.0] {
                for l in s.line.windows(2) {
                    b.next().bar(v3(x, HIGH + l[0][1] - 0.10, z * l[0][0]), v3(x, HIGH + l[1][1] - 0.10, z * l[1][0]), 0.075, 0.07, 5, c, mat::WOOD);
                }
            }
            let y = top * 0.46;
            let reach = s.line.windows(2).find(|l| l[1][1] > y).map_or(1.2, |l| l[0][0] + (l[1][0] - l[0][0]) * (y - l[0][1]) / (l[1][1] - l[0][1]));
            b.next().bar(v3(x, HIGH + y - 0.1, -reach), v3(x, HIGH + y - 0.1, reach), 0.06, 0.06, 5, c, mat::WOOD);
        });
    }
    piece!(b.next().bar(v3(-w - s.over + 0.1, HIGH + top - 0.12, 0.), v3(w + s.over - 0.1, HIGH + top - 0.12, 0.), 0.085, 0.085, 7, if stone { hex(0x5a4236) } else { s.post }, mat::WOOD));
    parts[2] = parts[1].end..ends.len();
    // ---------- the walls, from the bottom up ----------
    let bands = [foot, PANE[1], PANE[2], HIGH - 0.16];
    for band in 0..3 {
        for (k, from, to) in STRETCHES {
            piece!({
                b.push(face(k));
                // whatever is not wall here
                let mut cuts: Vec<[f32; 2]> = Vec::new();
                if band == 1 {
                    cuts.extend(windows(n, k).iter().map(|x| [x - PANE[0], x + PANE[0]]));
                }
                if k == 0 && band < 2 {
                    cuts.push([-DOOR[0], DOOR[0]]);
                }
                cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
                let (y0, y1) = (bands[band], bands[band + 1]);
                let mut at = from;
                let wall = |b: &mut Builder, x0: f32, x1: f32, y0: f32, y1: f32| {
                    if x1 - x0 < 0.02 { return; }
                    match s.realm {
                        Realm::Dwarf => {
                            let rows = ((y1 - y0) / 0.46).round().max(1.0) as usize;
                            for r in 0..rows {
                                let h = (y1 - y0) / rows as f32;
                                b.next().cube(v3((x0 + x1) * 0.5, y0 + h * (r as f32 + 0.5), -0.12), v3(x1 - x0, h - 0.014, THICK + 0.02 * ((r + band) % 2) as f32), s.wall.lit(0.93 + 0.05 * ((r * 7 + band * 3 + k) % 4) as f32), mat::STONE);
                            }
                        }
                        Realm::Human => {
                            // boards that lie over each other
                            let rows = ((y1 - y0) / 0.24).round().max(1.0) as usize;
                            for r in 0..rows {
                                let h = (y1 - y0) / rows as f32;
                                b.next().block(v3((x0 + x1) * 0.5, y0 + h * (r as f32 + 0.5), -0.105), v3(x1 - x0, h + 0.03, 0.05), v3(0.10, 0., 0.), s.wall.lit(0.90 + 0.045 * ((r * 5 + band * 3 + k) % 4) as f32), mat::WOOD);
                            }
                            b.next().cube(v3((x0 + x1) * 0.5, (y0 + y1) * 0.5, -0.165), v3(x1 - x0, y1 - y0, 0.06), s.wall.lit(0.8), mat::PLAIN);
                        }
                        _ => {
                            b.next().cube(v3((x0 + x1) * 0.5, (y0 + y1) * 0.5, -0.115), v3(x1 - x0, y1 - y0 + 0.004, 0.14), s.wall, s.plaster);
                        }
                    }
                };
                for c in cuts.iter().filter(|c| c[1] > from && c[0] < to) {
                    wall(&mut b, at, c[0].min(to), y0, y1);
                    if k == 0 && c[1] - c[0] > 1.0 && band == 1 {
                        // over the door there is wall again
                        wall(&mut b, c[0].max(from), c[1].min(to), DOOR[1].min(y1), y1);
                    }
                    at = c[1].max(from);
                }
                wall(&mut b, at, to, y0, y1);
                if band == 0 && s.realm == Realm::Empire {
                    b.next().cube(v3((from + to) * 0.5, 0.10, -0.08), v3(to - from, 0.17, 0.2), s.post, mat::WOOD);
                }
                if band == 1 && s.realm == Realm::Elf {
                    b.next().cube(v3((from + to) * 0.5, y1 + 0.03, -0.035), v3(to - from, 0.05, 0.05), GOLD, mat::METAL);
                }
                b.pop();
            });
        }
    }
    // the gables, with a light in each
    for e in [1.0f32, -1.0] {
        piece!({
            let x = e * (w - 0.115);
            let (m, c) = if s.realm == Realm::Human { (mat::WOOD, s.wall.lit(0.95)) } else { (s.plaster, s.wall.lit(0.98)) };
            for z in [-1.0f32, 1.0] {
                for l in s.line.windows(2) {
                    let (z0, z1) = (l[0][0].min(d - 0.05), l[1][0].min(d - 0.05));
                    if z0 - z1 < 0.02 { continue; }
                    let y = |q: f32| HIGH + l[0][1] + (l[1][1] - l[0][1]) * (q - l[0][0]) / (l[1][0] - l[0][0]) - 0.05;
                    for o in [-0.07f32, 0.07] {
                        let q = [v3(x + o, HIGH - 0.17, z * z1), v3(x + o, HIGH - 0.17, z * z0), v3(x + o, y(z0).max(HIGH - 0.17), z * z0), v3(x + o, y(z1), z * z1)];
                        b.next().quad(if o * z < 0.0 { q } else { [q[3], q[2], q[1], q[0]] }, c, m);
                    }
                }
            }
            let eye = v3(e * w, HIGH + top * 0.36, 0.);
            b.push(Mat4::trs(eye, Quat::axis(Vec3::Y, e * PI * 0.5), Vec3::ONE));
            if matches!(s.realm, Realm::Elf | Realm::Dwarf) {
                b.push(Mat4::trs(Vec3::ZERO, Quat::axis(v3(1., 0., 0.), PI * 0.5), Vec3::ONE));
                b.next().lathe(Vec3::ZERO, &[(0.36, 0.0), (0., 0.0)], 18, hex(0xffd793), mat::WINDOW);
                b.next().lathe(Vec3::ZERO, &[(0.36, -0.06), (0.36, 0.05), (0.46, 0.05), (0.46, -0.06)], 18, s.ridge, mat::METAL);
                b.pop();
            } else {
                b.next().cube(v3(0., 0., -0.02), v3(0.62, 0.66, 0.05), hex(0xffd793), mat::WINDOW);
                for (p, q) in [(v3(-0.34, 0., 0.), v3(0.09, 0.80, 0.10)), (v3(0.34, 0., 0.), v3(0.09, 0.80, 0.10)), (v3(0., -0.37, 0.02), v3(0.84, 0.09, 0.15)), (v3(0., 0.37, 0.), v3(0.76, 0.09, 0.11)), (v3(0., 0., 0.), v3(0.05, 0.68, 0.08)), (v3(0., 0., 0.), v3(0.66, 0.05, 0.08))] {
                    b.next().cube(p, q, s.post, mat::WOOD);
                }
                if s.realm == Realm::Empire {
                    for z in [-1.0f32, 1.0] {
                        b.next().bar(v3(z * 0.42, -top * 0.36, -0.02), v3(z * 0.42, top * 0.16, -0.02), 0.06, 0.06, 4, s.post, mat::WOOD);
                    }
                }
            }
            b.pop();
        });
    }
    parts[3] = parts[2].end..ends.len();
    // ---------- the roof, from the eaves up, first towards the street ----------
    let thatch = s.realm == Realm::Beast;
    for z in [1.0f32, -1.0] {
        for (i, l) in s.line.windows(2).enumerate() {
            for half in [-1.0f32, 1.0] {
                piece!({
                    let (p, q) = (v3(0., HIGH + l[0][1], z * l[0][0]), v3(0., HIGH + l[1][1], z * l[1][0]));
                    let tilt = Quat::axis(v3(1., 0., 0.), z * (q.y - p.y).atan2((q.z - p.z).abs()));
                    // a roof of the elves draws in towards the ridge
                    let long = w + s.over - if s.realm == Realm::Elf { 0.13 * i as f32 } else { 0.0 };
                    let deep = (q - p).len();
                    let c = s.roof.lit(0.94 + 0.04 * ((i * 2 + (z > 0.0) as usize) % 3) as f32);
                    let up = tilt.rot(Vec3::Y);
                    // where the two halves meet one sees nothing of it: neither has an end there, and the tiles go on
                    let one = (40 + i * 3 + (z > 0.0) as usize * 20) as u8;
                    let lap = 0.01;
                    let own = 0.4 + i as f32 * 0.137 - if half < 0.0 { (long - lap) / 40.0 } else { 0.0 };
                    let mid = v3(half * (long - lap) * 0.5, 0., 0.);
                    b.part = one;
                    if thatch {
                        // bundles of straw: each row begins above the end of the one below, and its edge is not cut
                        let (a, e) = (p + up * 0.24, q + up * 0.07);
                        let tilt = Quat::axis(v3(1., 0., 0.), z * (e.y - a.y).atan2((e.z - a.z).abs()));
                        b.sawn((a + e) * 0.5 + mid, tilt, v3(long + lap, 0.20, (e - a).len() + 0.10), c, mat::PLAIN, own, -half);
                        let count = 11;
                        let down = (a - e).norm();
                        for j in 0..count {
                            let wide = long / count as f32;
                            let drop = 0.10 + 0.05 * ((j * 7 + i * 3 + (half > 0.0) as usize) % 4) as f32;
                            b.part = one + 1;
                            b.hewn(a + down * (drop * 0.5) - up * 0.01 + v3(half * wide * (j as f32 + 0.5), 0., 0.), tilt, v3(wide - 0.006, 0.17, drop), c.lit(0.80 + 0.045 * ((j * 5 + i) % 4) as f32), mat::PLAIN, j as f32 * 0.07);
                        }
                    } else {
                        b.sawn((p + q) * 0.5 + up * 0.04 + mid, tilt, v3(long + lap, 0.10, deep + 0.07), c, mat::ROOF, own, -half);
                    }
                    // the board at the end of it
                    let r = if thatch { 0.05 } else { 0.075 };
                    let x = half * (long + 0.01);
                    let next = half * (long - if s.realm == Realm::Elf { 0.13 } else { 0.0 } + 0.01);
                    b.next().bar(v3(x, p.y + 0.05, p.z), v3(next, q.y + 0.05, q.z), r, r, 6, s.ridge, if matches!(s.realm, Realm::Elf | Realm::Dwarf) { mat::METAL } else { mat::WOOD });
                });
            }
        }
    }
    piece!({
        let long = w + s.over - if s.realm == Realm::Elf { 0.52 } else { 0.0 };
        let y = HIGH + top + 0.10;
        let m = if matches!(s.realm, Realm::Elf | Realm::Dwarf) { mat::METAL } else { mat::WOOD };
        if thatch {
            b.next().hewn(v3(0., y + 0.10, 0.), Quat::ID, v3(long * 2.0 - 0.02, 0.24, 0.46), s.roof.lit(0.84), mat::PLAIN, 0.4);
            for i in 0..6 {
                let x = (i as f32 - 2.5) * long * 0.33;
                b.next().bar(v3(x, y - 0.12, -0.36), v3(x, y + 0.27, 0.), 0.035, 0.035, 5, s.post, mat::WOOD);
                b.next().bar(v3(x, y - 0.12, 0.36), v3(x, y + 0.27, 0.), 0.035, 0.035, 5, s.post, mat::WOOD);
            }
            for e in [-1.0f32, 1.0] {
                for z in [-1.0f32, 1.0] {
                    b.next().bar(v3(e * (long - 0.12), y - 0.55, z * 0.62), v3(e * (long - 0.02), y + 0.85, -z * 0.42), 0.055, 0.035, 6, s.post, mat::WOOD);
                }
            }
        } else {
            b.next().bar(v3(-long - 0.03, y - 0.02, 0.), v3(long + 0.03, y - 0.02, 0.), 0.11, 0.11, 8, s.ridge, m);
            for e in [-1.0f32, 1.0] {
                if s.realm == Realm::Elf {
                    // it ends in a tip that bends upwards
                    let tip = |t: f32| v3(e * (long + 0.55 * t), y + 0.50 * t * t, 0.);
                    for i in 0..4 {
                        let (a, z) = (i as f32 / 4.0, (i + 1) as f32 / 4.0);
                        b.next().bar(tip(a), tip(z), 0.10 * (1.0 - a * 0.8), 0.10 * (1.0 - z * 0.8), 7, GOLD, mat::METAL);
                    }
                }
            }
        }
    });
    parts[4] = parts[3].end..ends.len();
    // ---------- and what makes it a home ----------
    let side = hearth(n);
    let smoke = HIGH + top + if stone { 0.95 } else { 0.55 };
    let out = side * (w + 0.30);
    for part in 0..3 {
        piece!({
            let (from, to, wide) = [(ground(v3(out, 0., 0.)) - 0.2, 1.3, 1.36f32), (1.3, HIGH + 0.5, 0.96), (HIGH + 0.5, smoke, 0.74)][part];
            let rows = ((to - from) / 0.42).ceil() as usize;
            let h = (to - from) / rows as f32;
            for r in 0..rows {
                b.next().cube(v3(out, from + h * (r as f32 + 0.5), 0.), v3(0.62, h - 0.012, wide + 0.03 * (r % 2) as f32), s.base.lit(0.92 + 0.05 * ((r * 5 + part) % 3) as f32), mat::STONE);
            }
            if part == 2 {
                b.next().cube(v3(out, to + 0.05, 0.), v3(0.80, 0.13, 0.92), s.base.lit(1.1), mat::STONE);
                b.next().cube(v3(out, to + 0.13, 0.), v3(0.40, 0.08, 0.46), hex(0x17131c), mat::PLAIN);
            }
        });
    }
    // steps up to the door
    piece!({
        let low = ground(v3(0., 0., d + 0.9));
        let count = steps(-low);
        for i in 0..count {
            let y = -0.10 - i as f32 * (-low - 0.06).max(0.1) / count as f32;
            b.next().cube(v3(0., (y + low - 0.3) * 0.5, d + 0.24 + 0.27 * i as f32), v3(1.7, y - low + 0.3, 0.32), s.base.lit(1.02 + 0.05 * (i % 2) as f32), mat::STONE);
        }
    });
    piece!({
        // the door in its frame
        let c = s.door;
        for x in [-1.0f32, 1.0] {
            b.next().cube(v3(x * (DOOR[0] + 0.04), DOOR[1] * 0.5, d - 0.06), v3(0.12, DOOR[1] + 0.04, 0.26), s.post, beam);
        }
        b.next().cube(v3(0., DOOR[1] + 0.06, d - 0.05), v3(DOOR[0] * 2.0 + 0.36, 0.14, 0.30), if stone { s.ridge } else { s.post }, if stone { mat::METAL } else { beam });
        for i in 0..5 {
            let l = DOOR[0] * 2.0 / 5.0;
            b.next().cube(v3(-DOOR[0] + l * (i as f32 + 0.5), DOOR[1] * 0.5, d - 0.10), v3(l - 0.008, DOOR[1] - 0.02, 0.07), c.lit(0.95 + 0.05 * ((i * 3) % 3) as f32), mat::WOOD);
        }
        for y in [0.36, 1.68] {
            b.next().cube(v3(-0.08, y, d - 0.055), v3(DOOR[0] * 1.5, 0.07, 0.03), hex(0x4a4650), mat::METAL);
        }
        b.next().ball(v3(DOOR[0] - 0.16, 1.02, d - 0.03), Vec3::ONE * 0.05, if s.realm == Realm::Elf { GOLD } else { hex(0x8b8f98) }, mat::METAL, 8);
    });
    for k in 0..4 {
        if windows(n, k).is_empty() { continue; }
        piece!({
            b.push(face(k));
            for x in windows(n, k) {
                let (r, y, h) = (PANE[0], (PANE[1] + PANE[2]) * 0.5, PANE[2] - PANE[1]);
                b.next().cube(v3(*x, y, -0.11), v3(r * 2.0, h, 0.04), hex(0xffd793), mat::WINDOW);
                let (c, m) = if stone { (s.ridge, mat::METAL) } else { (s.post, beam) };
                for e in [-1.0f32, 1.0] {
                    b.next().cube(v3(x + e * (r + 0.03), y, -0.07), v3(0.09, h + 0.12, 0.22), c, m);
                }
                b.next().cube(v3(*x, PANE[1] - 0.04, -0.02), v3(r * 2.0 + 0.30, 0.09, 0.30), c, m);
                b.next().cube(v3(*x, PANE[2] + 0.04, -0.05), v3(r * 2.0 + 0.22, 0.09, 0.24), c, m);
                b.next().cube(v3(*x, y, -0.085), v3(0.05, h, 0.05), c, m);
                b.next().cube(v3(*x, y + 0.08, -0.085), v3(r * 2.0, 0.05, 0.05), c, m);
                if matches!(s.realm, Realm::Empire | Realm::Human) {
                    for e in [-1.0f32, 1.0] {
                        b.next().block(v3(x + e * (r * 1.5 + 0.10), y, 0.015), v3(r * 0.92, h + 0.02, 0.045), v3(0., -e * 0.08, 0.), s.shutter, mat::WOOD);
                        for q in [-0.30f32, 0.30] {
                            b.next().block(v3(x + e * (r * 1.5 + 0.10), y + q, 0.045), v3(r * 0.90, 0.06, 0.03), v3(0., -e * 0.08, 0.), s.shutter.lit(0.82), mat::WOOD);
                        }
                    }
                }
                if k == 0 && s.realm != Realm::Dwarf {
                    // flowers in a box under it
                    b.next().cube(v3(*x, PANE[1] - 0.17, 0.12), v3(r * 2.0 + 0.1, 0.18, 0.20), s.post.lit(1.15), mat::WOOD);
                    for i in 0..7 {
                        let p = v3(x - r + r * 2.0 * i as f32 / 6.0, PANE[1] - 0.04 + 0.03 * ((i * 3) % 3) as f32, 0.12 + 0.04 * ((i * 5) % 3) as f32 - 0.04);
                        b.next().ball(p - Vec3::Y * 0.02, Vec3::ONE * 0.085, hex(0x5f8f4e), mat::LEAVES, 5);
                        b.next().ball(p + v3(0., 0.07, 0.03), Vec3::ONE * 0.045, hex([0xd9574f, 0xf0c04e, 0xe88aa0, 0xf4eee2][(i + n) % 4]), mat::PLAIN, 5);
                    }
                }
            }
            b.pop();
        });
    }
    piece!({
        // a lantern by the door
        let p = lantern();
        b.next().bar(v3(p.x, p.y + 0.24, d), v3(p.x, p.y + 0.24, p.z), 0.022, 0.022, 6, hex(0x3f3a45), mat::METAL);
        b.next().bar(v3(p.x, p.y + 0.02, d), v3(p.x, p.y + 0.22, p.z - 0.06), 0.016, 0.016, 6, hex(0x3f3a45), mat::METAL);
        b.next().cube(p, v3(0.15, 0.20, 0.15), hex(0xffe0a0), mat::LAMP);
        b.next().cube(p + v3(0., 0.12, 0.), v3(0.22, 0.04, 0.22), hex(0x3f3a45), mat::METAL);
        b.next().cube(p - v3(0., 0.12, 0.), v3(0.19, 0.04, 0.19), hex(0x3f3a45), mat::METAL);
        for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            b.next().cube(p + v3(x * 0.082, 0., z * 0.082), v3(0.022, 0.22, 0.022), hex(0x3f3a45), mat::METAL);
        }
    });
    parts[5] = parts[4].end..ends.len();
    // ---------- a street of its own, from the steps to where everybody goes ----------
    let [from, to] = lane(n);
    let rows = ((to - from) / 0.50).round().max(1.0) as usize;
    let l = (to - from) / rows as f32;
    for row in 0..rows {
        if !paved(n) {
            piece!(trodden_earth(&mut b, n, [from + l * row as f32, from + l * (row + 1) as f32], &ground, &mut dice, s.base));
            continue;
        }
        piece!({
            // three flat stones in a row, now and then two, and no two alike
            let count = 2 + (dice.f() < 0.7) as usize;
            let mut x = -0.78;
            for i in 0..count {
                let wide = if i + 1 == count { 0.78 - x } else { 1.56 / count as f32 * dice.range(0.82, 1.18) };
                let p = v3(x + wide * 0.5, 0., from + l * (row as f32 + 0.5));
                x += wide;
                let (a, z) = (ground(p - v3(0., 0., l * 0.5)), ground(p + v3(0., 0., l * 0.5)));
                b.next().hewn(v3(p.x, (a + z) * 0.5 - 0.02, p.z), Quat::axis(v3(1., 0., 0.), -((z - a) / l).atan()), v3(wide - 0.045, 0.13, l - 0.045), s.base.lit(dice.range(1.02, 1.22)), mat::ROCK, dice.f());
            }
        });
    }
    parts[6] = parts[5].end..ends.len();
    // ---------- once they live there ----------
    garden(&mut b, n, &s, &ground);
    ends.push(b.idx.len() as u32);
    b.pop();
    Plan { b, ends, parts }
}
/// A step of a path of bare earth, drawn like the roads: its edges fray into the grass, and there is gravel on it.
fn trodden_earth(b: &mut Builder, n: usize, z: [f32; 2], ground: &dyn Fn(Vec3) -> f32, dice: &mut Rng, stone: Rgb) {
    const HALF_WIDE: f32 = 0.92;
    const X: [f32; 9] = [-1.75, -1.3, -0.95, -0.5, 0.0, 0.5, 0.95, 1.3, 1.75];
    let first = b.verts.len();
    // a little above the ground in the middle, and below it where the grass begins
    let at = |x: f32, z: f32| v3(x, ground(v3(x, 0., z)) + 0.055 - 0.10 * ease(1.0, 1.75, x.abs()), z);
    for x in X.windows(2) {
        b.quad([at(x[0], z[0]), at(x[0], z[1]), at(x[1], z[1]), at(x[1], z[0])], stone, mat::GROUND);
    }
    let (c, side) = (spot(n, Vec3::ZERO), Quat::axis(Vec3::Y, yaw(n)).rot(v3(1., 0., 0.)));
    for v in &mut b.verts[first..] {
        let (q, e) = (v.pos, 0.4);
        let up = v3(soil(q.x - e, q.z) - soil(q.x + e, q.z), 2.0 * e, soil(q.x, q.z - e) - soil(q.x, q.z + e)).norm();
        let k = super::super::ground::colour(q.x as f64, q.z as f64, q.y as f64);
        // the ground is painted by how far it is to the middle of a road, and one frays two metres and eighty from there
        let d = 2.8 + ((q - c).dot(side).abs() - HALF_WIDE) * 2.4;
        *v = ink::mesh::vert(q, up, k, mat::GROUND, 0);
        v.normal[3] = (d / 12.0 * 127.0).clamp(-127.0, 127.0) as i8;
    }
    // gravel, and a larger stone at the edge now and then
    for _ in 0..4 {
        let (x, z) = (dice.range(-0.8, 0.8), dice.range(z[0], z[1]));
        let k = dice.range(0.020, 0.045);
        b.next().ball(v3(x, ground(v3(x, 0., z)) + 0.06, z), v3(k, k * 0.6, k * 0.85), stone.lit(dice.range(0.82, 1.1)), mat::ROCK, 4);
    }
    if dice.f() < 0.6 {
        let (x, z) = (dice.range(0.92, 1.12) * if dice.f() < 0.5 { 1.0 } else { -1.0 }, dice.range(z[0], z[1]));
        let k = dice.range(0.12, 0.2);
        b.next().hewn(v3(x, ground(v3(x, 0., z)) + 0.03, z), Quat::axis(Vec3::Y, dice.range(0.0, 3.0)), v3(k, 0.10, k * 0.8), stone.lit(dice.range(0.9, 1.1)), mat::ROCK, dice.f());
    }
}
/// Where the lantern hangs, seen from the middle of the floor.
fn lantern() -> Vec3 {
    v3(DOOR[0] + 0.52, 1.98, HALF[1] + 0.26)
}
/// Where the stones, the saw and the wood were there is a kitchen garden and a pile of firewood afterwards.
fn garden(b: &mut Builder, n: usize, s: &Style, ground: &dyn Fn(Vec3) -> f32) {
    let at = |x: f32, z: f32| v3(x - HOUSE[0], ground(v3(x - HOUSE[0], 0., z - HOUSE[1])), z - HOUSE[1]);
    // the fence, with an opening towards the street
    let (x0, x1, z0, z1) = (2.75f32, PLOT[0] - 0.12, -PLOT[1] + 0.7, 2.6f32);
    let line = [(x1, z1), (x1, z0), (x0, z0)];
    let c = if s.realm == Realm::Elf { hex(0xe6e0d6) } else { hex(0x8a6446) };
    for q in line.windows(2) {
        let count = ((q[1].0 - q[0].0).hypot(q[1].1 - q[0].1) / 1.05).round() as usize;
        let p = |i: usize| at(q[0].0 + (q[1].0 - q[0].0) * i as f32 / count as f32, q[0].1 + (q[1].1 - q[0].1) * i as f32 / count as f32);
        for i in 0..count {
            b.next().cube(p(i) + v3(0., 0.36, 0.), v3(0.09, 0.96, 0.09), c.lit(0.95), mat::WOOD);
            for y in [0.38, 0.68] {
                b.next().bar(p(i) + v3(0., y, 0.), p(i + 1) + v3(0., y, 0.), 0.032, 0.032, 5, c, mat::WOOD);
            }
        }
    }
    b.next().cube(at(x0, z0) + v3(0., 0.36, 0.), v3(0.09, 0.96, 0.09), c.lit(0.95), mat::WOOD);
    // two beds with something green in rows
    for (i, x) in [3.55f32, 4.65].into_iter().enumerate() {
        let (a, z) = (at(x, -2.9), at(x, 0.4));
        b.next().hewn((a + z) * 0.5 + v3(0., 0.03, 0.), Quat::axis(v3(1., 0., 0.), -((z.y - a.y) / (z.z - a.z)).atan()), v3(0.72, 0.16, 3.4), hex(0x5a3f30), mat::PLAIN, 0.3);
        for j in 0..8 {
            let p = at(x + 0.05 * ((j * 7 % 3) as f32 - 1.0), -2.75 + j as f32 * 0.43);
            let big = (n + i) % 2 == 0;
            b.next().ball(p + v3(0., if big { 0.19 } else { 0.16 }, 0.), if big { v3(0.17, 0.14, 0.17) } else { v3(0.12, 0.13, 0.12) }, hex(if big { 0x7fae5e } else { 0x5f9a4e }).lit(0.95 + 0.05 * (j % 3) as f32), mat::LEAVES, 8);
            if !big {
                b.next().ball(p + v3(0.03, 0.24, 0.05), Vec3::ONE * 0.05, hex(0xd9574f), mat::PLAIN, 6);
            }
        }
    }
    // firewood under the eaves
    let side = -hearth(n);
    for r in 0..4 {
        for i in 0..7 - r {
            let z = -1.0 + 0.17 * i as f32 + 0.085 * r as f32 - 0.55;
            let y = ground(v3(side * (HALF[0] + 0.32), 0., z)).max(ground(v3(side * (HALF[0] + 0.32), 0., -1.0)));
            b.next().bar(v3(side * (HALF[0] + 0.10), y + 0.07 + 0.15 * r as f32, z), v3(side * (HALF[0] + 0.56), y + 0.07 + 0.15 * r as f32, z), 0.082, 0.078, 8, hex(0x7a5140).lit(0.9 + 0.05 * ((i * 3 + r) % 4) as f32), mat::WOOD);
        }
    }
    // and a barrel for the rain at the corner
    let p = v3(-side * 2.95, 0., HALF[1] + 0.40);
    let y = ground(p);
    b.next().lathe(v3(p.x, y - 0.05, p.z), &[(0.24, 0.0), (0.30, 0.24), (0.31, 0.44), (0.29, 0.66), (0.25, 0.86), (0.0, 0.84)], 16, hex(0x94683f), mat::WOOD);
    for q in [0.16f32, 0.70] {
        b.next().lathe(v3(p.x, y + q - 0.05, p.z), &[(0.285, 0.0), (0.302, 0.03), (0.285, 0.06)], 16, hex(0x58555e), mat::METAL);
    }
}
fn plan(n: usize) -> Plan {
    match kind(n) {
        (Kind::House, n) => house(n),
        (Kind::Store, _) => hamlet::store(n),
        (Kind::Square, v) => hamlet::square(n, v),
        (Kind::Wall, v) => hamlet::palisade(n, v),
        (k, _) => steading::plan(n, k),
    }
}
/// How many pieces there are after so many strokes, and all there is when it is finished.
fn pieces(n: usize, l: &[std::ops::Range<usize>], ends: usize, w: u32) -> usize {
    if w >= work(n) {
        return ends;
    }
    let k = phase(n, w);
    let r = &l[parts(n).iter().position(|p| p.0 == k).unwrap()];
    r.start + (along(n, k, w) * r.len() as f32) as usize
}

/// Something near by that people have built or are building.
pub struct Cottage {
    pub n: usize,
    mesh: gl::Mesh,
    ends: Vec<u32>,
    parts: Vec<std::ops::Range<usize>>,
    shown: usize,
    centre: Vec3,
    radius: f32,
    walls: Walls,
}
/// All there is to know of it before it is sent to the card. This takes a while, and can be done in the background.
pub struct Ready {
    p: Plan,
    centre: Vec3,
    radius: f32,
    walls: Walls,
}
pub fn ready(n: usize) -> Ready {
    let p = plan(n);
    let (lo, hi) = p.b.verts.iter().fold((Vec3::ONE * 1e9, Vec3::ONE * -1e9), |(l, h), v| (l.min(v.pos), h.max(v.pos)));
    let walls = if kind(n).0 == Kind::House { Walls::of(&p.b.verts, &p.b.idx, true) } else { Walls::default() };
    Ready { walls, centre: (lo + hi) * 0.5, radius: (hi - lo).len() * 0.5, p }
}
impl Cottage {
    pub fn new(n: usize, w: u32, r: Ready) -> Cottage {
        let mut c = Cottage { n, walls: r.walls, mesh: r.p.b.upload(), ends: r.p.ends, parts: r.p.parts, shown: 0, centre: r.centre, radius: r.radius };
        c.grown(w);
        c
    }
    /// So many strokes have been done.
    pub fn grown(&mut self, w: u32) {
        self.shown = pieces(self.n, &self.parts, self.ends.len(), w);
        self.mesh.count = self.shown.checked_sub(1).map_or(0, |i| self.ends[i] as usize);
    }
    fn whole(&self) -> bool {
        self.shown == self.ends.len()
    }
    pub fn veil(&self, v: &mut Veil, f: &Frustum, eye: Vec3, but: &impl Fn(Vec3) -> bool) {
        if self.whole() && kind(self.n).0 == Kind::House && (self.centre - eye).len() - self.radius < 130.0 && f.sees(self.centre, self.radius) {
            v.hang(&self.walls, but);
        }
    }
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>, eye: Vec3) {
        if self.mesh.count == 0 || (self.centre - eye).len() - self.radius > s.graphics.horizon().min(FAR) {
            return;
        }
        let (visible, shadow) = (s.sees(self.centre, self.radius), s.casts(self.centre, self.radius));
        let item = Fixed { mesh: &self.mesh, model: Mat4::ID, centre: self.centre, radius: self.radius, shadow, two_sided: true, flash: [0.0; 4] };
        if visible {
            s.fixed.push(item);
        } else if shadow {
            s.casters.push(item);
        }
    }
}
/// So far away they can still be seen.
pub const FAR: f32 = 420.0;

/// The lamps of something that is finished.
pub fn lamps(n: usize) -> Vec<Lamp> {
    match kind(n) {
        (Kind::House, n) => vec![Lamp::out(spot(n, lantern()))],
        (Kind::Store, _) => vec![Lamp::out(spot(n, hamlet::STORE_LAMP))],
        (Kind::Square, _) => Vec::new(),
        (Kind::Wall, v) => hamlet::gate_lamps(v).into_iter().map(Lamp::out).collect(),
        (k, _) => steading::lamps(n, k).into_iter().map(Lamp::out).collect(),
    }
}
/// Where the smoke of a house comes out.
pub fn chimney(n: usize) -> Option<Vec3> {
    let (Kind::House, n) = kind(n) else { return None };
    let s = style(n);
    let top = s.line[s.line.len() - 1][1];
    Some(spot(n, v3(hearth(n) * (HALF[0] + 0.30), HIGH + top + if s.realm == Realm::Dwarf { 1.1 } else { 0.7 }, 0.)))
}
/// Something that lies along the map, seen from the middle of a floor: `a` and `b` are half of it, and it is so high above the floor.
pub(super) fn along_it(n: usize, p: Vec3, a: f32, b: f32, h: f32) -> Block {
    let q = spot(n, p);
    let (a, b) = if frame(n).1.is_multiple_of(2) { (a, b) } else { (b, a) };
    // it stands on the ground in its middle, and that may lie lower than the floor
    Block { x: q.x, z: q.z, a, b, h: h + floor(n) - soil(q.x, q.z), round: false }
}
/// What one walks into, as much as there is of it by now.
pub fn blocks(n: usize, w: u32) -> Vec<Block> {
    match kind(n) {
        (Kind::House, _) => {}
        (Kind::Store, _) => return hamlet::store_blocks(n, w),
        (Kind::Square, _) => return Vec::new(),
        (Kind::Wall, v) => return hamlet::wall_blocks(n, v, w),
        (k, _) => return steading::blocks(n, k, w),
    }
    let done = w >= work(n);
    let part = phase(n, w);
    if part == Phase::Digging {
        return Vec::new();
    }
    let along = |p: Vec3, a: f32, b: f32, h: f32| along_it(n, p, a, b, h);
    let top = match part { Phase::Footing => 0.02, Phase::Frame => HIGH, _ => HIGH + 2.0 };
    let mut l = vec![along(Vec3::ZERO, HALF[0], HALF[1], top)];
    if done || matches!(part, Phase::Finish | Phase::Paving) {
        l.push(along(v3(hearth(n) * (HALF[0] + 0.30), 0., 0.), 0.33, 0.66, HIGH + 2.0));
    }
    if done {
        // the garden has a fence, and by the wall lies the firewood
        for (x, z, a, b) in [(PLOT[0] - 0.12, (2.6 - PLOT[1] + 0.7) * 0.5, 0.06, (2.6 + PLOT[1] - 0.7) * 0.5), ((2.75 + PLOT[0] - 0.12) * 0.5, -PLOT[1] + 0.7, (PLOT[0] - 0.12 - 2.75) * 0.5, 0.06)] {
            l.push(Block { h: 0.9, ..along(v3(x - HOUSE[0], 0., z - HOUSE[1]), a, b, 0.0) });
        }
        l.push(Block { h: 0.6, ..along(v3(-hearth(n) * (HALF[0] + 0.33), 0., -1.05), 0.26, 0.6, 0.0) });
        l.push(Block { h: 0.85, ..along(v3(hearth(n) * 2.95, 0., HALF[1] + 0.40), 0.28, 0.28, 0.0) });
    }
    l
}
/// Where no grass grows any more: what is dug up, and the way to it.
pub fn trodden(n: usize) -> Vec<Slab> {
    let side = Quat::axis(Vec3::Y, yaw(n)).rot(v3(1., 0., 0.));
    let c = spot(n, Vec3::ZERO);
    match kind(n) {
        (Kind::House, k) => {
            let c = site(k).at(-0.4, -0.3);
            let [from, to] = lane(k);
            let q = spot(n, v3(0., 0., (from + to) * 0.5));
            vec![Slab { x: c[0], z: c[1], a: PLOT[0] - 0.5, b: PLOT[1] - 0.6, side, round: false }, Slab { x: q.x, z: q.z, a: 0.85, b: (to - from) * 0.5 + 0.1, side, round: false }]
        }
        (Kind::Store, _) => vec![Slab { x: c.x, z: c.z, a: STALL[0] - 0.1, b: STALL[1] + 0.5, side, round: false }],
        (Kind::Square, _) => vec![Slab { x: c.x, z: c.z, a: SQUARE + 0.2, b: 0.0, side, round: true }],
        (Kind::Wall, _) => Vec::new(),
        (k, _) => { let [a, b] = lore::estates::half(k); vec![Slab { x: c.x, z: c.z, a: a + 0.1, b: b + 0.1, side, round: false }] }
    }
}

#[cfg(test)]
mod told {
    use super::*;
    /// Everything has something new for nearly every stroke, and all of it in the end.
    #[test]
    fn a_house_grows_piece_by_piece() {
        gl::blind();
        let mut most = [0; 4];
        for n in (0..lore::sites::JOBS).filter(|n| lore::sites::order(lore::sites::place(*n)).contains(n)) {
            let p = plan(n);
            let all = p.ends.len();
            assert!(p.ends.windows(2).all(|e| e[0] < e[1]), "an empty piece in {:?}", kind(n));
            assert_eq!((p.parts.len(), p.parts.last().unwrap().end + 1), (parts(n).len(), all), "{:?}", kind(n));
            let l: Vec<usize> = (0..=work(n)).map(|w| pieces(n, &p.parts, all, w)).collect();
            assert!(l[0] == 0 && l.windows(2).all(|q| q[0] <= q[1] && q[1] - q[0] <= 3) && *l.last().unwrap() == all, "{:?}: {l:?}", kind(n));
            let k = kind(n).0 as usize;
            most[k] = most[k].max(p.b.verts.len());
            // and none of a house lies outside of its plot, but for what hangs over and the way to it
            if let (Kind::House, k) = kind(n) {
                let [_, to] = lane(k);
                let front = SITES[k].at(HOUSE[0], HOUSE[1] + to);
                for v in &p.b.verts {
                    let by = [front, SITES[k].porch()].iter().map(|q| (q[0] - v.pos.x).abs().min((q[1] - v.pos.z).abs())).fold(9.0, f32::min);
                    assert!(SITES[k].gap(v.pos.x, v.pos.z) < 0.9 || by < if paved(k) { 0.95 } else { 1.8 }, "plot {k}: {:?}", v.pos);
                }
            }
        }
        println!("corners at most: {most:?}");
        assert!(most[0] < 26_000 && most[1] < 16_000 && most[2] < 12_000 && most[3] < 48_000, "{most:?}");
    }
}
