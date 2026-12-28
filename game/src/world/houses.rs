//! The houses of the Adventure Guild and the inns, in the towns of the elves and the dwarves. Those towns had a board out
//! in the street and nowhere to sleep. `lore::places::HOUSES` says where they stand; here they are built, and here it says
//! what is in them. One walks in through the door, as into the inn at Lightholm.
use super::*;
use lore::places::{House, BEDS, HOUSE, HOUSES};
use lore::rooms::{furniture, Piece};

/// From the floor to the ceiling.
pub const HIGH: f32 = 3.62;
const THICK: f32 = 0.36;
/// Half the way in, and how high it is.
const DOOR: [f32; 2] = [0.98, 2.62];
/// The wall between the common room of an inn and its beds, and the way through it.
const PARTED: f32 = 1.92;
const THROUGH: [f32; 2] = [-0.62, 1.34];
/// Where the hearth of an inn stands: against the wall to the left.
const HEARTH: [f32; 2] = [-5.18, 0.95];
/// The tables of an inn, and how far from the middle of one its guests sit.
const TABLES: [[f32; 2]; 2] = [[-3.45, 3.25], [-1.5, 1.05]];
const SEAT: f32 = 1.24;

/// Its floor: level with the highest ground under it.
pub fn floor(h: &House) -> f32 {
    static FLOORS: OnceLock<[f32; HOUSES.len()]> = OnceLock::new();
    let all = FLOORS.get_or_init(|| std::array::from_fn(|i| {
        let h = &HOUSES[i];
        let [a, b] = h.half();
        (-3..=3).flat_map(|i| (-3..=3).map(move |j| (i, j))).map(|(i, j)| soil(h.x + a * i as f32 / 3.0, h.z + b * j as f32 / 3.0)).fold(f32::MIN, f32::max) + 0.10
    }));
    all[HOUSES.iter().position(|q| q.x == h.x && q.z == h.z).unwrap_or(0)]
}
/// Under their roofs: the height of the floor, and how far up the ceiling is.
pub(super) fn shelter(x: f32, z: f32) -> Option<(f32, f32)> {
    lore::places::house_at(x, z).map(|h| (floor(h), HIGH))
}

type Set = &'static [(&'static str, f32, f32, f32, f32)];
const RIGHT: f32 = -PI * 0.5;
const LEFT: f32 = PI * 0.5;
/// What, where, which way it faces and how high it hangs, below zero for whatever knows that by itself.
const GUILD: Set = &[
    ("counter", -1.3, -1.9, 0., -1.), ("counter", 1.3, -1.9, 0., -1.), ("books", -2.05, -1.95, 0.4, 1.12), ("candles", 1.15, -2.0, 0., 1.12),
    ("bookcase", -1.75, -4.56, 0., -1.), ("bookcase", 1.75, -4.56, 0., -1.), ("banner", 0., -4.86, 0., 2.0),
    ("chest", -4.9, -4.3, 0.35, -1.), ("rack", 5.32, -2.55, RIGHT, -1.), ("rack", 5.32, 0.05, RIGHT, -1.), ("stand", 4.85, -4.2, -0.6, -1.),
    ("trophy", 5.62, -1.25, RIGHT, 2.55), ("long", 3.35, 2.75, 0., -1.), ("bench", 3.35, 1.72, 0., -1.), ("bench", 3.35, 3.78, PI, -1.), ("candles", 3.0, 2.75, 0., 0.98),
    ("rug", 0., 1.25, 0., -1.), ("armchair", -4.75, 1.35, LEFT + 0.2, -1.), ("side", -5.2, 2.3, 0., -1.), ("globe", -5.1, 4.35, 0., -1.),
    ("plant", 5.15, 4.4, 0., -1.), ("plant", -1.75, 4.45, 0., -1.), ("chandelier", 0., 0.35, 0., -1.), ("hanglamp", 3.35, 2.75, 0., -1.),
];
const INN: Set = &[
    ("corner", -4.25, -1.9, 0., -1.), ("counter", -1.65, -1.9, 0., -1.), ("candles", -1.0, -1.95, 0., 1.12), ("wine", -4.75, -4.58, 0., -1.), ("shelf", -2.75, -4.58, 0., -1.),
    ("barrel", -0.95, -4.42, 0., -1.), ("barrel", 0.0, -4.45, 0.7, -1.), ("barrel", 1.35, -4.3, 0.3, -1.), ("hearth", HEARTH[0], HEARTH[1], LEFT, -1.),
    ("table", TABLES[0][0], TABLES[0][1], 0., -1.), ("table", TABLES[1][0], TABLES[1][1], 0., -1.), ("candles", TABLES[0][0], TABLES[0][1], 0., 0.98), ("vase", TABLES[1][0], TABLES[1][1], 0., 0.98),
    ("bed", BEDS[0][0], BEDS[0][1], RIGHT, -1.), ("bed", BEDS[1][0], BEDS[1][1], RIGHT, -1.), ("bed", BEDS[2][0], BEDS[2][1], RIGHT, -1.),
    ("side", 5.25, -2.85, 0., -1.), ("candles", 5.25, -2.85, 0., 0.68), ("wardrobe", 5.2, 1.7, RIGHT, -1.), ("runner", 2.75, 0.3, 0., -1.), ("chest", 5.2, 2.72, RIGHT, -1.),
    ("painting", PARTED - 0.09, -2.5, RIGHT, 1.9), ("plant", 1.35, 4.35, 0., -1.), ("hanglamp", -2.1, 2.2, 0., -1.), ("hanglamp", -2.1, -1.3, 0., -1.), ("hanglamp", 3.6, 0.3, 0., -1.),
];
/// The stools round the tables of an inn: where, and which way whoever sits there looks.
fn stools() -> impl Iterator<Item = (Vec3, f32)> {
    TABLES.iter().enumerate().flat_map(|(t, p)| (0..4).map(move |k| {
        let d = Vec3::heading(k as f32 * PI * 0.5 + 0.75 + t as f32 * 0.25);
        (v3(p[0], 0., p[1]) - d * SEAT, d.yaw())
    }))
}
/// Everything that stands in one of them, in its own measure, with the wood and the cloth of the land.
pub fn inside(h: &House) -> impl Iterator<Item = Piece> {
    let inn = h.inn;
    let (wood, cloth) = match (h.realm, h.inn) {
        (Realm::Elf, false) => (2, 6),
        (Realm::Elf, true) => (2, 2),
        (_, false) => (1, 0),
        _ => (1, 4),
    };
    let list = if h.inn { INN } else { GUILD };
    list.iter().map(|&(id, x, z, r, y)| (id, x, z, r, y)).chain(stools().filter(move |_| inn).map(|(p, r)| ("stool", p.x, p.z, r, -1.0))).filter_map(move |(id, x, z, r, y)| {
        let k = furniture(id)?;
        let f = &lore::rooms::FURNITURE[k];
        let y = if f.hang { HIGH } else if y >= 0.0 { y } else { f.on_wall.max(0.0) };
        Some(Piece { k, x, z, r, y, w: wood, c: cloth })
    })
}

/// What they are built of, in each land.
struct Style {
    wall: Rgb,
    base: Rgb,
    trim: Rgb,
    roof: Rgb,
    ridge: Rgb,
    elf: bool,
}
impl Style {
    fn of(h: &House) -> Style {
        match (h.realm, h.town) {
            (Realm::Elf, "Lunareth") => Style { wall: hex(0xeceae2), base: hex(0xb9c0bf), trim: hex(0x7f98a0), roof: hex(0x2f7f8e), ridge: GOLD, elf: true },
            (Realm::Elf, _) => Style { wall: hex(0xe8e2cc), base: hex(0xb7c4ba), trim: hex(0x5d7a62), roof: hex(0x2f7a70), ridge: GOLD, elf: true },
            _ => Style { wall: hex(0x65616b), base: hex(0x4d4a55), trim: hex(0xb46739), roof: hex(0x8a4a33), ridge: hex(0xb46739), elf: false },
        }
    }
    /// From the ridge down to the eaves, over one half of the house: how far out and how high above the ceiling.
    fn roof(&self) -> &'static [[f32; 2]] {
        if self.elf {
            &[[0., 5.3], [0.95, 3.75], [2.1, 2.45], [3.5, 1.4], [5.0, 0.62], [6.25, 0.34]]
        } else {
            &[[0., 2.75], [2.0, 2.35], [3.9, 1.55], [5.1, 0.72], [5.95, 0.02]]
        }
    }
}
/// Holes in a wall: the middle, half the width, from where and to where.
const WINDOWS: [[f32; 2]; 2] = [[-3.6, 0.72], [3.6, 0.72]];
const HIGH_ONES: [[f32; 2]; 2] = [[-3.3, 0.62], [3.3, 0.62]];

/// One side of the house, as seen from the outside: `w` is half its length, and `x` runs along it.
fn side(b: &mut Builder, s: &Style, w: f32, sill: f32, top: f32, holes: &[[f32; 2]], door: bool, seed: usize) {
    let mut cuts: Vec<[f32; 4]> = holes.iter().map(|h| [h[0] - h[1], h[0] + h[1], sill, top]).collect();
    if door {
        cuts.push([-DOOR[0], DOOR[0], 0.0, DOOR[1]]);
    }
    cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut slab = |x0: f32, x1: f32, y0: f32, y1: f32| {
        if x1 - x0 < 0.01 || y1 - y0 < 0.01 { return; }
        if s.elf {
            b.next().cube(v3((x0 + x1) * 0.5, (y0 + y1) * 0.5, 0.), v3(x1 - x0, y1 - y0, THICK), s.wall, mat::PLAIN);
            return;
        }
        // big stones, each course its own
        let rows = ((y1 - y0) / 0.62).round().max(1.0) as usize;
        for r in 0..rows {
            let h = (y1 - y0) / rows as f32;
            let t = 0.93 + 0.05 * ((r * 7 + seed * 3 + (x0 * 2.0).abs() as usize) % 4) as f32;
            b.next().cube(v3((x0 + x1) * 0.5, y0 + h * (r as f32 + 0.5), 0.), v3(x1 - x0, h - 0.014, THICK - 0.02 + 0.02 * ((r + seed) % 2) as f32), s.wall.lit(t), mat::STONE);
        }
    };
    let mut from = -w;
    for c in &cuts {
        slab(from, c[0], 0.0, HIGH);
        slab(c[0], c[1], 0.0, c[2]);
        slab(c[0], c[1], c[3], HIGH);
        from = c[1];
    }
    slab(from, w, 0.0, HIGH);
    // a foot of stone, and a rail under the eaves
    let out = THICK * 0.5;
    let mut from = -w;
    for (a, z) in door.then_some((-DOOR[0], DOOR[0])).into_iter().chain([(w, w)]) {
        b.next().cube(v3((from + a) * 0.5, 0.24, out + 0.02), v3(a - from, 0.52, 0.12), s.base, mat::STONE);
        from = z;
    }
    b.next().cube(v3(0., HIGH - 0.10, out + 0.03), v3(w * 2.0 + 0.1, 0.20, 0.14), s.trim, if s.elf { mat::WOOD } else { mat::METAL });
    for h in holes {
        let (x, r) = (h[0], h[1]);
        b.next().cube(v3(x, (sill + top) * 0.5, 0.), v3(r * 2.0, top - sill, 0.05), hex(0xffd793), mat::WINDOW);
        let (c, m) = if s.elf { (s.trim, mat::WOOD) } else { (s.trim, mat::METAL) };
        for k in [-1.0, 1.0] {
            b.next().cube(v3(x + k * (r + 0.04), (sill + top) * 0.5, 0.04), v3(0.10, top - sill + 0.12, THICK + 0.10), c, m);
        }
        b.next().cube(v3(x, sill - 0.05, 0.06), v3(r * 2.0 + 0.34, 0.12, THICK + 0.22), c, m);
        b.next().cube(v3(x, (sill + top) * 0.5, 0.), v3(0.07, top - sill, 0.12), c, m);
        b.next().cube(v3(x, sill + (top - sill) * 0.62, 0.), v3(r * 2.0, 0.07, 0.12), c, m);
        if s.elf {
            // two boughs that lean against each other over it
            for k in [-1.0, 1.0] {
                b.next().bar(v3(x + k * (r + 0.12), top - 0.06, out + 0.05), v3(x, top + 0.42, out + 0.05), 0.055, 0.045, 6, GOLD, mat::METAL);
            }
            b.next().cube(v3(x, top + 0.02, 0.04), v3(r * 2.0 + 0.2, 0.10, THICK + 0.10), c, m);
        } else {
            b.next().cube(v3(x, top + 0.17, 0.04), v3(r * 2.0 + 0.44, 0.34, THICK + 0.16), s.base, mat::STONE);
        }
    }
}
fn shell(s: &Style, inn: bool) -> Builder {
    let [w, d] = HOUSE;
    let mut b = Builder::new();
    // what it stands on, down past the lowest ground, and three wide flags out from the door
    b.next().cube(v3(0., -0.64, 0.), v3(w * 2.0 + 0.36, 1.20, d * 2.0 + 0.36), s.base.lit(0.86), mat::STONE);
    for i in 0..3 {
        b.next().cube(v3(0., -0.44 - i as f32 * 0.075, d + 0.52 + i as f32 * 0.52), v3(3.4 - i as f32 * 0.24, 0.80, 0.54), s.base.lit(0.96 + 0.05 * (i % 2) as f32), mat::STONE);
    }
    let front = |yaw: f32, out: f32| Mat4::trs(Quat::axis(Vec3::Y, yaw).rot(v3(0., 0., out - THICK * 0.5)), Quat::axis(Vec3::Y, yaw), Vec3::ONE);
    let short = d - THICK;
    for (k, (yaw, out, half, sill, top, holes, door)) in [
        (0.0, d, w, 0.95, 2.45, &WINDOWS, true),
        (PI * 0.5, w, short, 1.42, 2.72, &HIGH_ONES, false),
        (PI, d, w, 1.95, 2.85, &WINDOWS, false),
        (-PI * 0.5, w, short, 1.42, 2.72, &HIGH_ONES, false),
    ].into_iter().enumerate() {
        b.push(front(yaw, out));
        side(&mut b, s, half, sill, top, holes, door, k);
        b.pop();
    }
    // the corners
    for (x, z) in [(-w, -d), (w, -d), (-w, d), (w, d)] {
        let p = v3(x - x.signum() * 0.08, 0., z - z.signum() * 0.08);
        if s.elf {
            b.next().lathe(p, &[(0.30, -0.05), (0.30, 0.42), (0.19, 0.56), (0.155, 1.9), (0.17, HIGH - 0.5), (0.27, HIGH - 0.18), (0.30, HIGH + 0.02)], 14, s.wall.lit(1.03), mat::PLAIN);
            for y in [0.56, HIGH - 0.5] {
                b.next().lathe(p, &[(0.17, y - 0.04), (0.215, y), (0.17, y + 0.04)], 14, GOLD, mat::METAL);
            }
        } else {
            for r in 0..5 {
                let h = (HIGH + 0.1) / 5.0;
                b.next().cube(p + Vec3::Y * (h * (r as f32 + 0.5) - 0.05), v3(0.86 - 0.05 * r as f32, h - 0.02, 0.86 - 0.05 * r as f32), s.base.lit(0.94 + 0.06 * (r % 2) as f32), mat::STONE);
            }
            b.next().cube(p + Vec3::Y * (HIGH + 0.02), v3(0.98, 0.16, 0.98), s.trim, mat::METAL);
        }
    }
    // around the door, and its two leaves, which stand open
    let face = d + 0.02;
    if s.elf {
        for k in [-1.0f32, 1.0] {
            b.next().lathe(v3(k * (DOOR[0] + 0.20), 0., face + 0.06), &[(0.17, -0.1), (0.17, 0.3), (0.10, 0.42), (0.085, 1.7), (0.10, 2.5), (0.17, 2.72)], 12, s.wall.lit(1.05), mat::PLAIN);
            let arc = |i: usize| {
                let a = i as f32 / 6.0;
                v3(k * (DOOR[0] + 0.20) * (1.0 - a).powf(0.72), 2.70 + 0.92 * a.powf(0.8), face + 0.10)
            };
            for i in 0..6 {
                b.next().bar(arc(i), arc(i + 1), 0.062, 0.056, 7, GOLD, mat::METAL);
            }
        }
        b.next().cube(v3(0., DOOR[1] + 0.07, d - THICK * 0.5), v3(DOOR[0] * 2.0 + 0.3, 0.16, THICK + 0.14), s.trim, mat::WOOD);
    } else {
        for k in [-1.0f32, 1.0] {
            b.next().cube(v3(k * (DOOR[0] + 0.24), 1.32, face), v3(0.46, 2.64, 0.44), s.base, mat::STONE);
            for y in [0.7, 1.95] {
                b.next().cube(v3(k * (DOOR[0] + 0.24), y, face), v3(0.50, 0.13, 0.48), s.trim, mat::METAL);
            }
        }
        b.next().cube(v3(0., DOOR[1] + 0.24, face), v3(DOOR[0] * 2.0 + 1.2, 0.46, 0.52), s.base.lit(1.08), mat::STONE);
        b.next().cube(v3(0., DOOR[1] + 0.02, d - THICK * 0.5), v3(DOOR[0] * 2.0 + 0.1, 0.10, THICK + 0.1), s.trim, mat::METAL);
    }
    for k in [-1.0f32, 1.0] {
        b.push(Mat4::trs(v3(k * DOOR[0], 0.02, d - THICK), Quat::axis(Vec3::Y, k * 1.75), Vec3::ONE));
        let l = DOOR[0] - 0.02;
        b.next().cube(v3(-k * l * 0.5, DOOR[1] * 0.5, 0.), v3(l, DOOR[1] - 0.05, 0.08), if s.elf { hex(0x8a6a48) } else { hex(0x5a3f33) }, mat::WOOD);
        for y in [0.42, 2.1] {
            b.next().cube(v3(-k * l * 0.5, y, 0.), v3(l * 0.94, 0.09, 0.12), s.ridge, mat::METAL);
        }
        b.next().ball(v3(-k * (l - 0.14), 1.15, 0.10), Vec3::ONE * 0.055, s.ridge, mat::METAL, 8);
        b.next().ball(v3(-k * (l - 0.14), 1.15, -0.10), Vec3::ONE * 0.055, s.ridge, mat::METAL, 8);
        b.pop();
    }
    // the roof: the same line on both sides, from the ridge down past the walls
    let line = s.roof();
    let long = w * 2.0 + if s.elf { 1.7 } else { 1.0 };
    for k in [-1.0f32, 1.0] {
        for (i, l) in line.windows(2).enumerate() {
            let (p, q) = (v3(0., HIGH + l[0][1], k * l[0][0]), v3(0., HIGH + l[1][1], k * l[1][0]));
            let tilt = Quat::axis(v3(1., 0., 0.), k * (p.y - q.y).atan2((q.z - p.z).abs()));
            let wide = long - if s.elf { 0.9 * (1.0 - i as f32 / 4.0) } else { 0.0 };
            b.next().hewn((p + q) * 0.5, tilt, v3(wide, 0.13, (q - p).len() + 0.10), s.roof.lit(0.95 + 0.035 * (i % 3) as f32), mat::ROOF, i as f32 * 0.137 + k);
        }
        // the boards at each end
        for e in [-1.0f32, 1.0] {
            for (i, l) in line.windows(2).enumerate() {
                let x = |i: usize| e * (long - if s.elf { 0.9 * (1.0 - i.min(4) as f32 / 4.0) } else { 0.0 }) * 0.5;
                b.next().bar(v3(x(i), HIGH + l[0][1] + 0.05, k * l[0][0]), v3(x(i), HIGH + l[1][1] + 0.05, k * l[1][0]), 0.10, 0.10, 6, s.ridge, mat::METAL);
            }
        }
        if !s.elf {
            // bands of copper over it
            for j in -2..=2 {
                for l in line.windows(2) {
                    b.next().bar(v3(j as f32 * 2.6, HIGH + l[0][1] + 0.05, k * l[0][0]), v3(j as f32 * 2.6, HIGH + l[1][1] + 0.05, k * l[1][0]), 0.075, 0.075, 5, s.ridge, mat::METAL);
                }
            }
        }
    }
    let top = line[0][1] + HIGH;
    let reach = if s.elf { (long - 0.9) * 0.5 } else { long * 0.5 };
    b.next().bar(v3(-reach - 0.05, top + 0.06, 0.), v3(reach + 0.05, top + 0.06, 0.), 0.13, 0.13, 8, s.ridge, mat::METAL);
    for e in [-1.0f32, 1.0] {
        if s.elf {
            // it ends in a tip that bends upwards
            let tip = |t: f32| v3(e * (reach + 0.85 * t), top + 0.06 + 0.75 * t * t, 0.);
            for i in 0..5 {
                let (a, z) = (i as f32 / 5.0, (i + 1) as f32 / 5.0);
                b.next().bar(tip(a), tip(z), 0.12 * (1.0 - a * 0.8), 0.12 * (1.0 - z * 0.8), 7, s.ridge, mat::METAL);
            }
        } else {
            b.next().block(v3(e * reach, top + 0.16, 0.), v3(0.5, 0.5, 0.5), v3(0., PI * 0.25, 0.), s.ridge, mat::METAL);
        }
        // the gable
        let x = e * (w - THICK * 0.5);
        for k in [-1.0f32, 1.0] {
            for l in line.windows(2) {
                let (z0, z1) = (l[0][0].min(d - 0.1), l[1][0].min(d - 0.1));
                if z1 - z0 < 0.02 { continue; }
                let at = |z: f32| HIGH + l[0][1] + (l[1][1] - l[0][1]) * (z - l[0][0]) / (l[1][0] - l[0][0]) - 0.04;
                for o in [-0.5f32, 0.5] {
                    let q = [v3(x + o * THICK, HIGH - 0.02, k * z0), v3(x + o * THICK, HIGH - 0.02, k * z1), v3(x + o * THICK, at(z1), k * z1), v3(x + o * THICK, at(z0), k * z0)];
                    b.next().quad(if o * k < 0.0 { q } else { [q[3], q[2], q[1], q[0]] }, s.wall.lit(0.98), if s.elf { mat::PLAIN } else { mat::STONE });
                }
            }
        }
        // with a round light in it
        let eye = v3(e * (w + 0.02), HIGH + if s.elf { 1.25 } else { 0.95 }, 0.);
        b.push(Mat4::trs(eye, Quat::axis(v3(0., 0., 1.), -e * PI * 0.5), Vec3::ONE));
        b.next().lathe(Vec3::ZERO, &[(0.50, 0.03), (0., 0.03)], 20, hex(0xffd793), mat::WINDOW);
        b.next().lathe(Vec3::ZERO, &[(0.50, -0.02), (0.50, 0.08), (0.62, 0.08), (0.62, -0.02)], 20, s.ridge, mat::METAL);
        b.pop();
        for a in [0.0, PI * 0.5] {
            let v = v3(0., a.sin(), a.cos()) * 0.50;
            b.next().bar(eye + v3(e * 0.05, 0., 0.) - v, eye + v3(e * 0.05, 0., 0.) + v, 0.03, 0.03, 5, s.ridge, mat::METAL);
        }
    }
    if inn {
        // the chimney of the hearth, outside of the wall and past the eaves
        let (x, z) = (-w - 0.30, HEARTH[1]);
        for r in 0..13 {
            let y = -0.6 + r as f32 * 0.62;
            let k = if r < 5 { 1.35 } else { 0.92 };
            b.next().cube(v3(x, y + 0.31, z), v3(0.72, 0.605, k + 0.03 * (r % 2) as f32), s.base.lit(0.92 + 0.06 * ((r * 5) % 3) as f32), mat::STONE);
        }
        b.next().cube(v3(x, 7.55, z), v3(0.92, 0.18, 1.14), s.base.lit(1.1), mat::STONE);
        b.next().cube(v3(x, 7.66, z), v3(0.50, 0.10, 0.62), hex(0x17131c), mat::PLAIN);
    }
    // a gable of its own over the door, where the name hangs
    let (rise, out, half) = if s.elf { (2.55, d + 1.10, 1.95) } else { (1.75, d + 0.82, 2.05) };
    let (peak, foot) = (HIGH + rise, HIGH + if s.elf { 0.42 } else { 0.30 });
    let deep = d - 3.1;
    for k in [-1.0f32, 1.0] {
        let bend: &[[f32; 2]] = if s.elf { &[[0., 1.], [0.30, 0.58], [0.64, 0.23], [1., 0.]] } else { &[[0., 1.], [0.55, 0.72], [1., 0.]] };
        for (i, l) in bend.windows(2).enumerate() {
            let at = |q: [f32; 2]| v3(k * q[0] * half, foot + (peak - foot) * q[1], (deep + out) * 0.5);
            let (p, q) = (at(l[0]), at(l[1]));
            let tilt = Quat::axis(v3(0., 0., 1.), -k * (p.y - q.y).atan2((q.x - p.x).abs()));
            b.next().hewn((p + q) * 0.5, tilt, v3((q - p).len() + 0.08, 0.11, out - deep), s.roof.lit(1.02 + 0.03 * (i % 2) as f32), mat::ROOF, 0.4 + i as f32 * 0.2);
            b.next().bar(v3(p.x, p.y + 0.03, out), v3(q.x, q.y + 0.03, out), 0.085, 0.085, 6, s.ridge, mat::METAL);
            // the wall under it
            let z = d - 0.02;
            let c = [v3(p.x, HIGH - 0.02, z), v3(q.x, HIGH - 0.02, z), v3(q.x, q.y - 0.05, z), v3(p.x, p.y - 0.05, z)];
            b.next().quad(if k > 0.0 { c } else { [c[1], c[0], c[3], c[2]] }, s.wall.lit(1.01), if s.elf { mat::PLAIN } else { mat::STONE });
        }
    }
    b.next().bar(v3(0., peak + 0.05, deep), v3(0., peak + 0.05, out + 0.05), 0.10, 0.10, 7, s.ridge, mat::METAL);
    let mark = v3(0., foot + (peak - foot) * 0.40 + 0.12, d + 0.02);
    b.push(Mat4::trs(mark, Quat::axis(v3(1., 0., 0.), PI * 0.5), Vec3::ONE * if s.elf { 0.95 } else { 0.72 }));
    if inn {
        // a jug with foam on it
        b.pop();
        let k = if s.elf { 1.0 } else { 0.78 };
        b.next().lathe(mark + v3(-0.04, -0.34 * k, 0.12), &[(0., 0.), (0.25 * k, 0.), (0.27 * k, 0.08 * k), (0.23 * k, 0.12 * k), (0.23 * k, 0.52 * k), (0.26 * k, 0.56 * k)], 14, s.ridge, mat::METAL);
        for i in 0..5 {
            let a = i as f32 * TAU / 5.0;
            b.next().ball(mark + v3(-0.04 + a.sin() * 0.13 * k, 0.25 * k, 0.12 + a.cos() * 0.12 * k), Vec3::ONE * 0.13 * k, hex(0xf6efdc), mat::PLAIN, 6);
        }
        for i in 0..5 {
            let at = |i: usize| { let a = -1.2 + i as f32 * 0.48; mark + v3(0.20 * k + a.cos() * 0.20 * k, -0.06 * k + a.sin() * 0.19 * k, 0.12) };
            b.next().bar(at(i), at(i + 1), 0.035 * k, 0.035 * k, 6, s.ridge, mat::METAL);
        }
    } else {
        // a shield, and two swords crossed behind it
        b.next().lathe(Vec3::ZERO, &[(0.40, 0.07), (0.30, 0.12), (0., 0.16)], 22, if s.elf { hex(0x2f6f66) } else { hex(0x7c2f38) }, mat::PLAIN);
        b.next().lathe(Vec3::ZERO, &[(0.40, 0.03), (0.46, 0.05), (0.46, 0.11), (0.39, 0.12)], 22, s.ridge, mat::METAL);
        b.next().ball(v3(0., 0.15, 0.), v3(0.10, 0.07, 0.10), s.ridge, mat::METAL, 8);
        b.pop();
        let k = if s.elf { 0.95 } else { 0.72 };
        for e in [-1.0f32, 1.0] {
            let up = v3(e * 0.70, 0.72, 0.).norm();
            let (hilt, tip) = (mark - up * 0.62 * k + v3(0., 0., 0.05), mark + up * 0.80 * k + v3(0., 0., 0.05));
            b.next().bar(hilt, tip, 0.045 * k, 0.012, 4, hex(0xc9d2da), mat::METAL);
            b.next().bar(hilt - up * 0.20 * k, hilt, 0.03 * k, 0.03 * k, 6, hex(0x6a4a34), mat::WOOD);
            let across = v3(up.y, -up.x, 0.) * 0.15 * k;
            b.next().bar(hilt - across, hilt + across, 0.03 * k, 0.03 * k, 6, s.ridge, mat::METAL);
        }
    }
    b
}
fn room(s: &Style, inn: bool) -> Builder {
    let [w, d] = [HOUSE[0] - THICK, HOUSE[1] - THICK];
    let mut b = Builder::new();
    let boards = if s.elf { hex(0xc09a6c) } else { hex(0x6d6975) };
    // the floor
    let n = 14;
    for i in 0..n {
        let l = d * 2.0 / n as f32;
        let z = -d + l * (i as f32 + 0.5);
        if s.elf {
            b.next().cube(v3(0., -0.02, z), v3(w * 2.0, 0.08, l - 0.012), boards.lit(0.95 + 0.04 * ((i * 5) % 3) as f32), mat::WOOD);
        } else {
            for j in 0..8 {
                let k = w * 2.0 / 8.0;
                b.next().cube(v3(-w + k * (j as f32 + 0.5), -0.02, z), v3(k - 0.018, 0.08, l - 0.018), boards.lit(0.92 + 0.05 * ((i * 5 + j * 3) % 4) as f32), mat::STONE);
            }
        }
    }
    b.next().cube(v3(0., -0.02, HOUSE[1] - THICK * 0.5), v3(DOOR[0] * 2.0, 0.08, THICK + 0.1), boards.lit(0.85), if s.elf { mat::WOOD } else { mat::STONE });
    if !s.elf {
        // something to stand on, or nobody would see who is behind the counter
        let x = if inn { -3.0 } else { 0.0 };
        b.next().cube(v3(x, 0.16, -3.0), v3(1.7, 0.36, 1.1), hex(0x6a4a34), mat::WOOD);
        for k in [-0.7, 0.7] {
            b.next().cube(v3(x + k, 0.17, -3.0), v3(0.10, 0.38, 1.14), hex(0xb46739), mat::METAL);
        }
    }
    // the ceiling and what carries it
    let c = if s.elf { hex(0xd9c49c) } else { hex(0x5a4236) };
    b.next().cube(v3(0., HIGH + 0.06, 0.), v3(w * 2.0 + THICK, 0.12, d * 2.0 + THICK), c, mat::WOOD);
    for i in 0..5 {
        let x = -w + w * 2.0 * (i as f32 + 0.5) / 5.0;
        b.next().cube(v3(x, HIGH - 0.10, 0.), v3(0.22, 0.22, d * 2.0), c.lit(0.72), mat::WOOD);
    }
    b.next().cube(v3(0., HIGH - 0.08, 0.), v3(w * 2.0, 0.15, 0.26), c.lit(0.66), mat::WOOD);
    // a rail round the walls, and a foot
    let trim = if s.elf { s.trim } else { hex(0x4a372f) };
    for (y, h) in [(0.10, 0.20), (1.18, 0.09)] {
        b.next().cube(v3(0., y, -d + 0.03), v3(w * 2.0, h, 0.06), trim, mat::WOOD);
        for k in [-1.0f32, 1.0] {
            b.next().cube(v3(k * (w - 0.03), y, 0.), v3(0.06, h, d * 2.0), trim, mat::WOOD);
            b.next().cube(v3(k * (w + DOOR[0]) * 0.5, y.min(0.80), d - 0.03), v3(w - DOOR[0], h, 0.06), trim, mat::WOOD);
        }
    }
    if inn {
        let t = 0.14;
        let wall = s.wall.lit(0.97);
        for (z0, z1, y0) in [(-d, THROUGH[0], 0.0), (THROUGH[0], THROUGH[1], 2.30), (THROUGH[1], d, 0.0)] {
            b.next().cube(v3(PARTED, (y0 + HIGH) * 0.5, (z0 + z1) * 0.5), v3(t, HIGH - y0, z1 - z0), wall, if s.elf { mat::PLAIN } else { mat::STONE });
        }
        for z in THROUGH {
            b.next().cube(v3(PARTED, 1.17, z), v3(t + 0.10, 2.34, 0.12), trim, mat::WOOD);
        }
        b.next().cube(v3(PARTED, 2.34, (THROUGH[0] + THROUGH[1]) * 0.5), v3(t + 0.12, 0.13, THROUGH[1] - THROUGH[0] + 0.24), trim, mat::WOOD);
        // a curtain in the doorway, drawn aside
        for i in 0..4 {
            b.next().ball(v3(PARTED, 1.28 - 0.03 * i as f32, THROUGH[0] + 0.14 + i as f32 * 0.085), v3(0.07, 1.02, 0.06), if s.elf { hex(0x3f8a80) } else { hex(0xa9602f) }.lit(0.9 + 0.07 * (i % 2) as f32), mat::CLOTH, 7);
        }
    } else {
        // the board with everything the Guild wants done
        let q = v3(-w + 0.07, 1.72, -1.3);
        b.push(Mat4::trs(q, Quat::axis(Vec3::Y, PI * 0.5), Vec3::ONE));
        b.next().cube(Vec3::ZERO, v3(2.5, 1.5, 0.10), hex(0x7a5238), mat::WOOD);
        for (x, y, sx, sy) in [(0., 0.79, 2.72, 0.11), (0., -0.79, 2.72, 0.11), (-1.30, 0., 0.11, 1.68), (1.30, 0., 0.11, 1.68)] {
            b.next().cube(v3(x, y, 0.03), v3(sx, sy, 0.14), hex(0x4f3325), mat::WOOD);
        }
        for i in 0..11 {
            let (x, y) = ((i % 4) as f32 * 0.60 - 0.90 + 0.10 * (i / 4) as f32, 0.46 - (i / 4) as f32 * 0.46);
            let lean = (i as f32 * 2.3).sin() * 0.10;
            b.next().block(v3(x, y, 0.065), v3(0.42, 0.38 + 0.03 * (i % 3) as f32, 0.012), v3(0., 0., lean), [hex(0xefd591), hex(0xf3e6c2), hex(0xe2c98a)][i % 3], mat::CLOTH);
            b.next().ball(v3(x, y + 0.15, 0.085), Vec3::ONE * 0.028, if i % 3 == 0 { hex(0xa93a3f) } else { hex(0x8a7a4a) }, mat::METAL, 6);
            for l in 0..3 {
                b.next().block(v3(x + lean * 0.1, y + 0.05 - l as f32 * 0.075, 0.074), v3(0.28 - 0.05 * (l % 2) as f32, 0.018, 0.006), v3(0., 0., lean), hex(0x6a5038), mat::PLAIN);
            }
        }
        b.pop();
    }
    b
}
pub(super) fn build(solids: &mut Solids, signs: &mut Vec<(String, String, [f32; 6])>, lamps: &mut Vec<Lamp>, fires: &mut Vec<Fire>, chimneys: &mut Vec<Vec3>, spots: &mut HashMap<String, Spot>) -> Vec<Still> {
    let mut out = Vec::new();
    let mut seats = (0..).take_while(|i| spots.contains_key(&format!("inn.seats.{i}"))).count();
    for h in &HOUSES {
        let s = Style::of(h);
        let y = floor(h);
        let turn = Quat::axis(Vec3::Y, h.yaw());
        let put = |p: Vec3| {
            let q = h.at(p.x, p.z);
            v3(q[0], y + p.y, q[1])
        };
        let [w, d] = HOUSE;
        let mut wall = |x0: f32, x1: f32, z0: f32, z1: f32, high: f32| {
            let p = put(v3((x0 + x1) * 0.5, 0., (z0 + z1) * 0.5));
            let (a, b) = ((x1 - x0) * 0.5, (z1 - z0) * 0.5);
            let (a, b) = if h.turn % 2 == 0 { (a, b) } else { (b, a) };
            solids.block(Block { x: p.x, z: p.z, a, b, h: high, round: false });
        };
        // the walls, all but the door
        let up = HIGH + 0.6;
        wall(-w, w, -d, -d + THICK, up);
        wall(-w, -w + THICK, -d + THICK, d - THICK, up);
        wall(w - THICK, w, -d + THICK, d - THICK, up);
        wall(-w, -DOOR[0], d - THICK, d, up);
        wall(DOOR[0], w, d - THICK, d, up);
        if h.inn {
            wall(PARTED - 0.07, PARTED + 0.07, -d + THICK, THROUGH[0], HIGH);
            wall(PARTED - 0.07, PARTED + 0.07, THROUGH[1], d - THICK, HIGH);
            wall(-w - 0.66, -w, HEARTH[1] - 0.68, HEARTH[1] + 0.68, 7.4);
        }
        for p in inside(h) {
            let f = p.def();
            if f.flat || f.hang || f.small || f.on_wall >= 0.0 || f.id == "stool" { continue; }
            let (sin, cos) = (p.r.sin().abs(), p.r.cos().abs());
            let (a, b) = (f.size[0] * cos + f.size[1] * sin, f.size[0] * sin + f.size[1] * cos);
            wall(p.x - a, p.x + a, p.z - b, p.z + b, if f.top > 0.0 { f.top } else { 1.2 });
        }
        let [a, b] = h.half();
        solids.pave(Slab { x: h.x, z: h.z, a: a + 0.3, b: b + 0.3, side: v3(1., 0., 0.), round: false });
        solids.deck(Deck { x0: h.x - a - 0.18, x1: h.x + a + 0.18, z0: h.z - b - 0.18, z1: h.z + b + 0.18, h0: y, h1: y });
        // the flags before the door go down a little at a time
        for i in 0..3 {
            let p = put(v3(0., -0.04 - i as f32 * 0.075, d + 0.52 + i as f32 * 0.52));
            let (a, b) = if h.turn % 2 == 0 { (1.7, 0.27) } else { (0.27, 1.7) };
            solids.deck(Deck { x0: p.x - a, x1: p.x + a, z0: p.z - b, z1: p.z + b, h0: p.y, h1: p.y });
            solids.pave(Slab { x: p.x, z: p.z, a, b, side: v3(1., 0., 0.), round: false });
        }
        let within = |p: Vec3| {
            let q = put(p);
            Lamp { pos: q, street: false, room: [h.x - a + 0.2, h.z - b + 0.2, a * 2.0 - 0.4, b * 2.0 - 0.4, HIGH - p.y] }
        };
        for p in inside(h).filter(|p| p.def().hang) {
            lamps.push(within(v3(p.x, p.y + p.def().lamp, p.z)));
        }
        // two lanterns by the door
        for k in [-1.0f32, 1.0] {
            lamps.push(Lamp::out(put(v3(k * 1.72, 2.16, d + 0.62))));
        }
        let board = put(v3(0., if s.elf { 4.10 } else { 3.86 }, d + if s.elf { 1.17 } else { 0.90 }));
        signs.push((h.name.into(), if h.inn { "Food, drink and a bed" } else { "Contracts and rewards" }.into(), [board.x, board.y, board.z, h.yaw(), 3.0, 0.74]));
        if h.inn {
            let p = put(v3(HEARTH[0] + 0.12, 0.40, HEARTH[1]));
            lamps.push(within(v3(HEARTH[0] + 0.7, 0.9, HEARTH[1])));
            fires.push(Fire { pos: p, size: 0.34, hearth: true, village: false, camp: String::new() });
            chimneys.push(put(v3(-w - 0.30, 7.8, HEARTH[1])));
            for (p, yaw) in stools() {
                spots.insert(format!("inn.seats.{seats}"), Spot { pos: put(p), yaw: yaw + h.yaw(), r: 0.0 });
                seats += 1;
            }
        }
        if gl::is_blind() { continue; }
        let mut b = Builder::new();
        b.push(Mat4::trs(v3(h.x, y, h.z), turn, Vec3::ONE));
        let one = shell(&s, h.inn);
        b.append(&one.verts, &one.idx);
        for k in [-1.0f32, 1.0] {
            let p = v3(k * 1.72, 2.16, d + 0.34);
            b.next().bar(p + v3(0., 0.42, -0.36), p + v3(0., 0.42, 0.04), 0.03, 0.025, 6, s.ridge, mat::METAL);
            b.next().bar(p + v3(0., 0.42, 0.), p + v3(0., 0.24, 0.), 0.012, 0.012, 5, s.ridge, mat::METAL);
            b.next().lathe(p, &[(0., -0.24), (0.13, -0.21), (0.13, -0.17)], 6, s.ridge, mat::METAL);
            b.next().lathe(p, &[(0.11, -0.17), (0.14, 0.12)], 6, hex(0xffd27a), mat::LAMP);
            b.next().lathe(p, &[(0.17, 0.12), (0.15, 0.17), (0., 0.27)], 6, s.ridge, mat::METAL);
        }
        // what the name hangs on
        if s.elf {
            for k in [-1.0f32, 1.0] {
                b.next().bar(v3(k * 1.2, 4.50, d - 0.1), v3(k * 1.2, 4.40, d + 1.12), 0.04, 0.035, 6, GOLD, mat::METAL);
            }
        }
        b.pop();
        out.push(Still::new(b, 240., true));
        let mut b = Builder::new();
        b.push(Mat4::trs(v3(h.x, y, h.z), turn, Vec3::ONE));
        let one = room(&s, h.inn);
        b.append(&one.verts, &one.idx);
        b.pop();
        out.push(Still::new(b, 46., true));
    }
    out
}

#[cfg(test)]
mod told {
    use super::*;
    /// One walks in from the street, up to the desk and to every bed, and finds the floor where it is drawn.
    #[test]
    fn one_can_walk_into_all_of_them() {
        gl::blind();
        let f = crate::ui::fonts();
        let w = Built::new(&f[2], &f[0], &mut |_| {});
        for h in &HOUSES {
            let y = floor(h);
            let free = |u: f32, v: f32| {
                let p = h.at(u, v);
                !w.solids.blocked(p[0], p[1], 0.34)
            };
            for k in 0..=30 {
                let v = HOUSE[1] + 4.5 - k as f32 * 0.25;
                assert!(free(0.0, v) && free(0.35, v), "{} in {}: something is in the way {v} m from the middle", h.name, h.town);
            }
            // and from there by steps of a hand's breadth to whatever is offered
            let side = 0.2;
            let mut seen = std::collections::HashSet::from([(0i32, 15i32)]);
            let mut next = vec![(0i32, 15i32)];
            while let Some((i, j)) = next.pop() {
                for q in [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)] {
                    let (u, v) = (q.0 as f32 * side, q.1 as f32 * side);
                    if u.abs() < HOUSE[0] && v.abs() < HOUSE[1] && !seen.contains(&q) && free(u, v) {
                        seen.insert(q);
                        next.push(q);
                    }
                }
            }
            let near = |u: f32, v: f32, r: f32| seen.iter().any(|q| (q.0 as f32 * side - u).hypot(q.1 as f32 * side - v) < r);
            if h.inn {
                for b in BEDS {
                    assert!(near(b[0], b[1], 2.0), "{}: nobody gets to the bed at {b:?}", h.name);
                }
                assert!(near(-3.0, -1.0, 0.4), "{}: nobody gets to the counter", h.name);
            } else {
                assert!(near(0.0, -0.9, 0.3) && near(-4.6, -1.3, 0.4), "{}: nobody gets to the desk or the board", h.town);
            }
            let p = h.at(0.0, 0.0);
            assert_eq!(w.solids.height(p[0], p[1]), y);
            assert!(indoors(p[0], p[1]).is_some());
            let q = h.at(0.0, HOUSE[1] + 3.2);
            assert!((w.solids.height(q[0], q[1]) - y).abs() < 0.8, "{} in {}: {} m from the ground to the floor", h.name, h.town, y - w.solids.height(q[0], q[1]));
        }
        assert_eq!(w.row("inn.seats").len(), 12 + 8 * HOUSES.iter().filter(|h| h.inn).count());
    }
}
