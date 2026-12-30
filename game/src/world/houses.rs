//! The large houses in the towns: the Adventure Guild's, the Merchant Guild's and the inns. `lore::places::HOUSES` says where
//! they stand and what they are for, and all of them have the same plan: a hall on the ground floor with stairs along its
//! back wall, and four rooms above it. Here they are built, each in the manner of its land, and here it says what is in them.
//! One walks in through the door and up the stairs, and nothing of it is another place than where it is seen.
use super::*;
use crate::world::map::Loft;
use lore::places::{House, Use, BEDS, CLERK, DOORS, FLIGHT, FOOT, HOLE, HOUSE, HOUSES, JUT, LEAF, LOW, ROOMS as CHAMBERS, TREAD, SLIM, TREADS, TALL, THICK, THIN, TOP, UP};
use lore::rooms::{furniture, Piece};

/// Half the way in, and how high it is.
const DOOR: [f32; 2] = [0.98, 2.62];
/// How high the doors upstairs are.
const INNER: f32 = 2.18;
/// Where the fireplaces stand, one above the other: against the wall to the left.
const HEARTH: f32 = -0.9;
/// The walls of the upper floor to the outside, seen from the middle of the house: to both sides, back and front.
const WIDE: f32 = HOUSE[0] + JUT;
const BACK: f32 = HOUSE[1];
const FRONT: f32 = HOUSE[1] + JUT;
/// From the floor of the hall to the eaves.
const EAVES: f32 = UP + TALL;
/// The tables of an inn, and how far from the middle of one its guests sit.
const TABLES: [[f32; 2]; 6] = [[-5.7, 4.0], [-4.6, 0.75], [3.3, 4.05], [6.6, 4.05], [6.5, 0.6], [3.2, 0.75]];
const SEAT: f32 = 1.24;

/// The floor of the hall: level with the highest ground under it.
pub fn floor(h: &House) -> f32 {
    static FLOORS: OnceLock<[f32; HOUSES.len()]> = OnceLock::new();
    let all = FLOORS.get_or_init(|| std::array::from_fn(|i| {
        let h = &HOUSES[i];
        let [a, b] = h.half();
        (-3..=3).flat_map(|i| (-3..=3).map(move |j| (i, j))).map(|(i, j)| soil(h.x + a * i as f32 / 3.0, h.z + b * j as f32 / 3.0)).fold(f32::MIN, f32::max) + 0.10
    }));
    all[lore::places::number_of(h)]
}
/// Under their roofs: the height of the floor, and how far up the ceiling is.
pub(super) fn shelter(x: f32, z: f32) -> Option<(f32, f32)> {
    lore::places::house_at(x, z).map(|h| (floor(h), LOW))
}
/// Where the notes hang on the board of the Guild, and which way they look.
pub fn pinboard(h: &House) -> (Vec3, f32) {
    let q = h.at(-HOUSE[0] + THICK + 0.19, 3.9);
    (v3(q[0], floor(h) + 1.72, q[1]), h.yaw() + PI * 0.5)
}
/// The same for somebody who may be upstairs.
pub fn shelter_of(p: Vec3) -> Option<(f32, f32)> {
    let h = lore::places::house_at(p.x, p.z)?;
    let y = floor(h);
    Some(if p.y > y + UP - 1.0 { (y + UP, TALL) } else { (y, LOW) })
}
/// How high the ceiling is over somebody in one of them. Where the stairs come up it is the one of the upper floor.
pub fn lid(p: Vec3) -> Option<f32> {
    let h = lore::places::house_at(p.x, p.z)?;
    let ([u, v], y) = (h.seen(p.x, p.z), floor(h));
    let open = (HOLE..TOP).contains(&u) && v < FLIGHT[1];
    Some(y + if open || p.y > y + UP - 1.0 { EAVES } else { LOW })
}

type Set = &'static [(&'static str, f32, f32, f32, f32)];
const RIGHT: f32 = -PI * 0.5;
const LEFT: f32 = PI * 0.5;
/// What, where, which way it faces and how high it hangs, below zero for whatever knows that by itself.
const GUILD: Set = &[
    ("counter", -1.3, -1.9, 0., -1.), ("counter", 1.3, -1.9, 0., -1.), ("books", -2.05, -1.95, 0.4, 1.12), ("candles", 1.15, -2.0, 0., 1.12), ("rug", 0., 1.6, 0., -1.),
    ("bookcase", 0.2, -5.46, 0., -1.), ("bookcase", 2.2, -5.46, 0., -1.), ("bookcase", 4.2, -5.46, 0., -1.), ("side", 5.6, -5.4, 0., -1.), ("statue", 5.6, -5.4, 0., 0.68), ("chest", 7.6, -5.2, -0.3, -1.),
    ("rack", 8.14, -2.6, RIGHT, -1.), ("rack", 8.14, 2.2, RIGHT, -1.), ("stand", 7.9, 4.8, -2.2, -1.), ("trophy", 8.16, 0.2, RIGHT, 2.3), ("banner", 8.39, -4.4, RIGHT, 2.0),
    ("long", 4.6, 3.9, 0., -1.), ("bench", 4.6, 2.88, 0., -1.), ("bench", 4.6, 4.92, PI, -1.), ("candles", 4.2, 3.9, 0., 0.98), ("long", 5.0, -0.6, 0., -1.), ("bench", 5.0, -1.62, 0., -1.), ("bench", 5.0, 0.42, PI, -1.), ("tea", 5.4, -0.6, 0.4, 0.98),
    ("hearth", -8.06, HEARTH, LEFT, -1.), ("armchair", -6.5, -1.7, RIGHT - 0.35, -1.), ("armchair", -6.5, 0.1, RIGHT + 0.35, -1.), ("hide", -6.6, -0.8, LEFT, -1.),
    ("table", -5.4, 3.6, 0., -1.), ("vase", -5.4, 3.6, 0., 0.98), ("globe", -8.0, 5.3, 0., -1.), ("plant", 1.9, 5.3, 0., -1.), ("plant", -1.9, 5.3, 0., -1.), ("brollies", -8.1, 2.0, 0., -1.),
    ("chandelier", 0., 1.4, 0., -1.), ("hanglamp", 4.6, 3.9, 0., -1.), ("hanglamp", 5.0, -0.6, 0., -1.), ("hanglamp", -5.4, 3.6, 0., -1.), ("hanglamp", -4.0, -1.9, 0., -1.),
];
const MERCHANTS: Set = &[
    ("corner", -1.3, -1.9, 0., -1.), ("counter", 1.3, -1.9, 0., -1.), ("books", -2.1, -1.95, 0.3, 1.12), ("candles", 2.2, -2.0, 0., 1.12), ("rug", 0., 1.6, 0., -1.),
    ("shelf", 0.4, -5.44, 0., -1.), ("shelf", 2.7, -5.44, 0., -1.), ("wine", 4.7, -5.46, 0., -1.), ("barrel", 5.95, -5.3, 0., -1.), ("barrel", 6.92, -5.15, 0.6, -1.), ("barrel", 7.95, -5.2, 0.2, -1.),
    ("display", 4.3, -1.4, 0., -1.), ("display", 6.9, -1.4, 0., -1.), ("display", 4.3, 1.6, 0., -1.), ("crates", 6.9, 1.6, 0., -1.), ("crates", 7.94, 4.6, RIGHT, -1.), ("mannequin", 4.3, 4.9, PI, -1.), ("rack", 8.14, -3.4, RIGHT, -1.),
    ("hearth", -8.06, HEARTH, LEFT, -1.), ("sofa", -5.95, -0.9, RIGHT, -1.), ("low", -7.0, -0.9, LEFT, -1.), ("tea", -7.0, -0.9, 0.3, 0.38),
    ("desk", -5.6, 3.4, 0., -1.), ("chair", -5.6, 2.5, 0., -1.), ("books", -5.2, 3.4, 0.2, 0.88), ("cabinet", -8.12, 3.0, LEFT, -1.), ("clock", -8.3, 4.8, LEFT, 2.1), ("crates", -3.6, 5.2, PI, -1.),
    ("plant", 1.9, 5.3, 0., -1.), ("plant", -1.9, 5.3, 0., -1.), ("banner", 8.39, 0.2, RIGHT, 2.0),
    ("chandelier", 0., 1.4, 0., -1.), ("hanglamp", 5.6, 0.1, 0., -1.), ("hanglamp", 5.6, 4.2, 0., -1.), ("hanglamp", -5.6, 3.4, 0., -1.), ("hanglamp", -4.0, -1.9, 0., -1.),
];
const INN: Set = &[
    ("corner", -1.3, -1.9, 0., -1.), ("counter", 1.3, -1.9, 0., -1.), ("counter", -3.9, -1.9, 0., -1.), ("books", -0.6, -1.95, 0.3, 1.12), ("candles", 2.2, -2.0, 0., 1.12), ("vase", -4.7, -1.95, 0., 1.12), ("rug", 0., 1.7, 0., -1.),
    ("wine", -0.2, -5.46, 0., -1.), ("shelf", 1.8, -5.44, 0., -1.), ("shelf", 4.1, -5.44, 0., -1.), ("stove", 6.2, -5.14, 0., -1.), ("barrel", 7.55, -5.25, 0.1, -1.), ("barrel", 7.9, -4.25, 0.1, -1.), ("long", 5.4, -2.9, 0., -1.), ("tea", 5.0, -2.9, 0.4, 0.98),
    ("hearth", -8.06, HEARTH, LEFT, -1.), ("hide", -6.9, HEARTH, LEFT, -1.),
    ("table", TABLES[0][0], TABLES[0][1], 0., -1.), ("table", TABLES[1][0], TABLES[1][1], 0., -1.), ("table", TABLES[2][0], TABLES[2][1], 0., -1.), ("table", TABLES[3][0], TABLES[3][1], 0., -1.), ("table", TABLES[4][0], TABLES[4][1], 0., -1.), ("table", TABLES[5][0], TABLES[5][1], 0., -1.),
    ("candles", TABLES[0][0], TABLES[0][1], 0., 0.98), ("vase", TABLES[1][0], TABLES[1][1], 0., 0.98), ("candles", TABLES[2][0], TABLES[2][1], 0., 0.98), ("tea", TABLES[3][0], TABLES[3][1], 0.5, 0.98), ("candles", TABLES[4][0], TABLES[4][1], 0., 0.98),
    ("lute", -2.4, 5.2, PI, -1.), ("plant", 1.7, 5.4, 0., -1.), ("trophy", 8.16, -1.2, RIGHT, 2.3), ("painting", 8.38, 2.35, RIGHT, 1.9),
    ("chandelier", 0., 1.6, 0., -1.), ("hanglamp", -5.2, 2.4, 0., -1.), ("hanglamp", 5.0, 2.4, 0., -1.), ("hanglamp", -2.6, -2.9, 0., -1.), ("hanglamp", 4.6, -3.9, 0., -1.),
];
/// The same for the upper floor.
const LODGINGS: Set = &[
    // the large room
    ("side", -8.66, 3.85, 0., -1.), ("candles", -8.66, 3.85, 0., 0.68), ("hearth", -8.63, HEARTH, LEFT, -1.), ("sofa", -5.6, HEARTH, RIGHT, -1.), ("low", -6.7, HEARTH, LEFT, -1.), ("tea", -6.7, HEARTH, 0.2, 0.38),
    ("rug", -3.4, 2.9, 0., -1.), ("table", -2.9, 3.1, 0., -1.), ("vase", -2.9, 3.1, 0., 0.98), ("chair", -2.9, 1.95, 0., -1.), ("chair", -2.9, 4.25, PI, -1.), ("chair", -4.05, 3.1, LEFT, -1.), ("chair", -1.75, 3.1, RIGHT, -1.),
    ("wardrobe", 2.03, 1.2, RIGHT, -1.), ("cabinet", 2.07, 3.2, RIGHT, -1.), ("mirror", 2.36, 4.7, RIGHT, 1.65), ("desk", 0.4, 5.84, PI, -1.), ("chair", 0.4, 5.1, 0., -1.), ("bookcase", -3.2, -3.48, 0., -1.), ("plant", -8.6, -3.3, 0., -1.), ("palm", 1.9, 5.85, 0., -1.),
    ("painting", -1.4, -3.74, 0., 1.7), ("chandelier", -3.2, 2.4, 0., -1.), ("hanglamp", -6.6, HEARTH, 0., -1.), ("sconce", 2.3, -1.0, RIGHT, 1.8),
    // and three smaller ones
    ("side", 8.68, -3.73, 0., -1.), ("candles", 8.68, -3.73, 0., 0.68), ("wardrobe", 5.0, -5.36, 0., -1.), ("round", 5.7, -3.3, 0., -1.), ("chest", 5.95, -2.2, PI, -1.), ("hanglamp", 5.8, -3.7, 0., -1.),
    ("side", 8.68, 0.3, 0., -1.), ("candles", 8.68, 0.3, 0., 0.68), ("wardrobe", 5.0, -1.29, 0., -1.), ("round", 5.7, 0.5, 0., -1.), ("chest", 5.95, 1.86, PI, -1.), ("hanglamp", 5.8, 0.3, 0., -1.),
    ("side", 8.68, 4.36, 0., -1.), ("candles", 8.68, 4.36, 0., 0.68), ("wardrobe", 5.0, 2.77, 0., -1.), ("round", 5.7, 4.4, 0., -1.), ("chest", 5.95, 5.92, PI, -1.), ("hanglamp", 5.8, 4.3, 0., -1.),
    // the way there
    ("runner", 3.24, 0.6, 0., -1.), ("runner", 3.24, 4.2, 0., -1.), ("plant", 3.6, 5.95, 0., -1.), ("sconce", 2.6, -1.6, LEFT, 1.8), ("sconce", 2.6, 3.0, LEFT, 1.8), ("hanglamp", 1.6, -4.8, 0., -1.), ("portrait", 2.55, 0.7, LEFT, 1.7),
];
const OFFICE: Set = &[
    // where the master sits
    ("desk", -3.3, 3.2, PI, -1.), ("books", -3.9, 3.2, 0.3, 0.88), ("candles", -2.75, 3.25, 0., 0.88), ("rug", -3.3, 2.0, 0., -1.), ("armchair", -4.6, 0.7, 0.35, -1.), ("armchair", -2.0, 0.7, -0.35, -1.),
    ("bookcase", -8.72, 1.9, LEFT, -1.), ("bookcase", -8.72, 5.3, LEFT, -1.), ("statue", -8.6, 3.6, LEFT, -1.), ("hearth", -8.63, HEARTH, LEFT, -1.), ("sofa", -6.2, HEARTH, RIGHT, -1.), ("hide", -7.4, HEARTH, LEFT, -1.),
    ("banner", -5.4, 6.27, PI, 2.0), ("banner", -1.2, 6.27, PI, 2.0), ("long", 0.7, 2.6, LEFT, -1.), ("chair", -0.25, 2.0, LEFT, -1.), ("chair", -0.25, 3.2, LEFT, -1.), ("chair", 1.65, 2.0, RIGHT, -1.), ("chair", 1.65, 3.2, RIGHT, -1.), ("globe", 1.9, -0.6, 0., -1.),
    ("cabinet", -3.0, -3.44, 0., -1.), ("chest", -5.0, -3.36, 0., -1.), ("portrait", -3.0, -3.74, 0., 1.9), ("palm", 1.9, 5.8, 0., -1.), ("plant", -8.6, -3.3, 0., -1.),
    ("chandelier", -3.3, 1.6, 0., -1.), ("hanglamp", 0.7, 2.6, 0., -1.), ("sconce", 2.3, -1.6, RIGHT, 1.8),
    // the way there
    ("runner", 3.24, 0.6, 0., -1.), ("runner", 3.24, 4.2, 0., -1.), ("plant", 3.6, 5.95, 0., -1.), ("sconce", 2.6, -1.6, LEFT, 1.8), ("sconce", 2.6, 3.0, LEFT, 1.8), ("hanglamp", 1.6, -4.8, 0., -1.),
];
/// What the three smaller rooms are used for where nobody sleeps for money: by the Guild, and by the merchants.
const BUNKS: Set = &[
    ("bed", 7.76, -4.86, RIGHT, -1.), ("bed", 7.76, -2.6, RIGHT, -1.), ("chest", 5.2, -5.3, 0., -1.), ("round", 5.7, -3.3, 0., -1.), ("hanglamp", 5.8, -3.7, 0., -1.),
    ("rack", 8.7, 0.3, RIGHT, -1.), ("rack", 7.0, 1.94, PI, -1.), ("stand", 7.4, -1.2, 0., -1.), ("stand", 6.2, -1.2, 0., -1.), ("chest", 5.0, -1.3, 0., -1.), ("hanglamp", 6.4, 0.3, 0., -1.),
    ("bookcase", 6.0, 2.67, 0., -1.), ("bookcase", 7.9, 2.67, 0., -1.), ("table", 6.8, 4.6, 0., -1.), ("books", 6.8, 4.6, 0.4, 0.98), ("chair", 6.8, 5.7, PI, -1.), ("hanglamp", 6.4, 4.4, 0., -1.),
];
const COUNTING: Set = &[
    ("desk", 7.0, -3.8, RIGHT, -1.), ("chair", 7.9, -3.8, RIGHT, -1.), ("books", 7.0, -3.4, 0.3, 0.88), ("chest", 8.4, -5.3, 0., -1.), ("chest", 7.1, -5.36, 0., -1.), ("chest", 5.8, -5.36, 0., -1.), ("cabinet", 5.6, -2.16, PI, -1.), ("hanglamp", 6.0, -3.7, 0., -1.),
    ("shelf", 8.68, 0.3, RIGHT, -1.), ("crates", 5.2, -1.15, 0., -1.), ("barrel", 7.4, -1.25, 0., -1.), ("barrel", 6.6, 1.68, 0.5, -1.), ("barrel", 7.7, 1.75, 0.1, -1.), ("hanglamp", 6.2, 0.3, 0., -1.),
    ("bed", 7.76, 3.3, RIGHT, -1.), ("side", 8.68, 4.6, 0., -1.), ("candles", 8.68, 4.6, 0., 0.68), ("wardrobe", 5.0, 2.77, 0., -1.), ("armchair", 7.6, 5.7, PI, -1.), ("round", 5.9, 4.6, 0., -1.), ("hanglamp", 6.0, 4.3, 0., -1.),
];
/// The stools round the tables of an inn: where, and which way whoever sits there looks.
fn stools() -> impl Iterator<Item = (Vec3, f32)> {
    TABLES.iter().enumerate().flat_map(|(t, p)| (0..4).map(move |k| {
        let d = Vec3::heading(k as f32 * PI * 0.5 + 0.75 + t as f32 * 0.25);
        (v3(p[0], 0., p[1]) - d * SEAT, d.yaw())
    }))
}
/// Everything that stands in one of them, in its own measure, with the wood and the cloth of the land. What stands on the upper
/// floor is that much higher.
pub fn inside(h: &House) -> impl Iterator<Item = Piece> {
    let (wood, cloth) = match (h.realm, h.what) {
        (Realm::Elf, Use::Inn) => (2, 2),
        (Realm::Elf, _) => (2, 6),
        (Realm::Beast, Use::Inn) => (0, 4),
        (Realm::Beast, _) => (0, 0),
        (Realm::Human, Use::Inn) => (0, 2),
        (_, Use::Inn) => (1, 4),
        (_, Use::Merchants) => (1, 2),
        _ => (1, 0),
    };
    let (below, above, more): (Set, Set, Set) = match h.what {
        Use::Inn => (INN, LODGINGS, &[]),
        Use::Guild => (GUILD, OFFICE, BUNKS),
        Use::Merchants => (MERCHANTS, OFFICE, COUNTING),
    };
    let inn = h.inn();
    let beds = BEDS.iter().filter(move |_| inn).map(|b| ("bed", b.1, b.2, if b.0 == 0 { LEFT } else { RIGHT }, -1.0));
    let put = move |(id, x, z, r, y): (&'static str, f32, f32, f32, f32), up: bool| {
        let k = furniture(id)?;
        let f = &lore::rooms::FURNITURE[k];
        let y = if f.hang { if up { TALL } else { LOW } } else if y >= 0.0 { y } else { f.on_wall.max(0.0) };
        Some(Piece { k, x, z, r, y: y + if up { UP } else { 0.0 }, w: wood, c: cloth })
    };
    below.iter().copied().chain(stools().filter(move |_| inn).map(|(p, r)| ("stool", p.x, p.z, r, -1.0))).filter_map(move |q| put(q, false))
        .chain(above.iter().chain(more).copied().chain(beds).filter_map(move |q| put(q, true)))
}

/// What they are built of, in each land.
struct Style {
    realm: Realm,
    /// The wall of the hall and of the floor above it, and what each is made of.
    wall: Rgb,
    stuff: u8,
    upper: Rgb,
    plaster: u8,
    base: Rgb,
    trim: Rgb,
    roof: Rgb,
    ridge: Rgb,
    door: Rgb,
}
impl Style {
    fn of(h: &House) -> Style {
        let k = lore::places::number_of(h);
        match (h.realm, h.town) {
            (Realm::Elf, "Lunareth") => Style { realm: Realm::Elf, wall: hex(0xeceae2), stuff: mat::PLAIN, upper: hex(0xf1efe8), plaster: mat::PLAIN, base: hex(0xb9c0bf), trim: hex(0x7f98a0), roof: hex(0x2f7f8e), ridge: GOLD, door: hex(0x8a6a48) },
            (Realm::Elf, _) => Style { realm: Realm::Elf, wall: hex(0xe8e2cc), stuff: mat::PLAIN, upper: hex(0xefe9d6), plaster: mat::PLAIN, base: hex(0xb7c4ba), trim: hex(0x5d7a62), roof: hex(0x2f7a70), ridge: GOLD, door: hex(0x8a6a48) },
            (Realm::Dwarf, _) => Style { realm: Realm::Dwarf, wall: hex(0x65616b), stuff: mat::STONE, upper: hex(0x6d6872), plaster: mat::STONE, base: hex(0x4d4a55), trim: hex(0xb46739), roof: hex(0x8a4a33), ridge: hex(0xb46739), door: hex(0x5a3f33) },
            (Realm::Beast, _) => Style { realm: Realm::Beast, wall: hex(0x9a7354), stuff: mat::CLAY, upper: hex(0xb08a63), plaster: mat::PLAIN, base: hex(0x8a7568), trim: hex(0x4e3029), roof: [hex(0xe0c67c), hex(0xd2b066)][k % 2], ridge: hex(0x5d3a30), door: hex(0x6a4334) },
            (Realm::Human, _) => Style { realm: Realm::Human, wall: hex(0x9da0aa), stuff: mat::STONE, upper: hex(0xe3dccf), plaster: mat::PLAIN, base: hex(0x777a86), trim: hex(0x54403a), roof: [hex(0x2f4c86), hex(0x3b5f8f), hex(0x365279)][k % 3], ridge: hex(0x54403a), door: hex(0x3f5a86) },
            _ => {
                let roof = match h.what { Use::Guild => [0x35507f, 0x2f4c86], Use::Inn => [0xa8643c, 0x9c5a36], Use::Merchants => [0x7a3f3a, 0x8f4a38] };
                Style { realm: Realm::Empire, wall: [hex(0xe9dcc0), hex(0xe3d5bb)][k % 2], stuff: mat::PLAIN, upper: [hex(0xecdfc6), hex(0xe7dccf)][k % 2], plaster: mat::PLAIN, base: hex(0x8d8892), trim: [hex(0x5a3a33), hex(0x6b4334)][k % 2], roof: hex(roof[k % 2]), ridge: hex(0x4f332c), door: hex(0x7a5236) }
            }
        }
    }
    fn elf(&self) -> bool {
        self.realm == Realm::Elf
    }
    /// Posts and beams of wood in the walls.
    fn timber(&self) -> bool {
        matches!(self.realm, Realm::Empire | Realm::Human | Realm::Beast)
    }
    fn beam(&self) -> u8 {
        if self.realm == Realm::Dwarf { mat::METAL } else { mat::WOOD }
    }
    /// From the ridge down to the eaves, over one half of the house: how far out and how high above the ceiling.
    fn roof(&self) -> &'static [[f32; 2]] {
        match self.realm {
            Realm::Elf => &[[0., 5.6], [1.1, 4.0], [2.45, 2.6], [4.1, 1.45], [5.9, 0.60], [7.35, 0.24]],
            Realm::Dwarf => &[[0., 2.9], [2.3, 2.45], [4.5, 1.62], [5.95, 0.72], [7.0, -0.04]],
            Realm::Beast => &[[0., 4.6], [1.4, 3.9], [3.2, 2.55], [5.0, 1.15], [6.6, 0.0], [7.5, -0.55]],
            _ => &[[0., 4.9], [1.7, 3.55], [3.5, 2.10], [5.3, 0.74], [6.6, -0.10], [7.2, -0.36]],
        }
    }
    /// How far it goes past the gables.
    fn over(&self) -> f32 {
        if self.elf() { 0.85 } else if self.realm == Realm::Beast { 0.75 } else { 0.5 }
    }
    /// The middle between front and back, as the roof has it.
    fn mid(&self) -> f32 {
        JUT * 0.5
    }
}
/// The windows on each side, seen from outside, on the ground and above: where the middle is and half the width. The sides are
/// the front, the right one as one comes in, the back and the left one.
const BELOW: [&[[f32; 2]]; 4] = [&[[-6.3, 0.72], [-3.6, 0.72], [3.6, 0.72], [6.3, 0.72]], &[[-3.7, 0.62], [1.2, 0.62]], &[[-6.9, 0.55], [-3.2, 0.55]], &[[3.6, 0.62]]];
const ABOVE: [&[[f32; 2]]; 4] = [&[[-7.4, 0.62], [-4.9, 0.62], [-2.4, 0.62], [0.4, 0.62], [3.24, 0.42], [6.5, 0.62]], &[[-4.36, 0.55], [-0.3, 0.55], [3.73, 0.55]], &[[-6.5, 0.55], [-1.3, 0.55]], &[[3.85, 0.62]]];

/// A stretch of wall with holes in it for windows and a door, as seen from the outside: `w` is half its length, `x` runs along
/// it, and it goes from the floor to `high`.
struct Side<'a> {
    w: f32,
    high: f32,
    deep: f32,
    sill: f32,
    top: f32,
    holes: &'a [[f32; 2]],
    door: bool,
    up: bool,
    seed: usize,
}
fn side(b: &mut Builder, s: &Style, q: Side) {
    let Side { w, high, deep, sill, top, holes, door, up, seed } = q;
    let (wall, stuff) = if up { (s.upper, s.plaster) } else { (s.wall, s.stuff) };
    let mut cuts: Vec<[f32; 4]> = holes.iter().map(|h| [h[0] - h[1], h[0] + h[1], sill, top]).collect();
    if door {
        cuts.push([-DOOR[0], DOOR[0], 0.0, DOOR[1]]);
    }
    cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut slab = |x0: f32, x1: f32, y0: f32, y1: f32| {
        if x1 - x0 < 0.01 || y1 - y0 < 0.01 { return; }
        if stuff != mat::STONE {
            b.next().cube(v3((x0 + x1) * 0.5, (y0 + y1) * 0.5, 0.), v3(x1 - x0, y1 - y0, deep), wall, stuff);
            return;
        }
        // big stones, each course its own
        let rows = ((y1 - y0) / 0.62).round().max(1.0) as usize;
        for r in 0..rows {
            let h = (y1 - y0) / rows as f32;
            let t = 0.93 + 0.05 * ((r * 7 + seed * 3 + (x0 * 2.0).abs() as usize) % 4) as f32;
            b.next().cube(v3((x0 + x1) * 0.5, y0 + h * (r as f32 + 0.5), 0.), v3(x1 - x0, h - 0.014, deep - 0.02 + 0.02 * ((r + seed) % 2) as f32), wall.lit(t), mat::STONE);
        }
    };
    let mut from = -w;
    for c in &cuts {
        slab(from, c[0], 0.0, high);
        slab(c[0], c[1], 0.0, c[2]);
        slab(c[0], c[1], c[3], high);
        from = c[1];
    }
    slab(from, w, 0.0, high);
    let out = deep * 0.5;
    if !up {
        // a foot of stone
        let mut from = -w;
        for (a, z) in door.then_some((-DOOR[0], DOOR[0])).into_iter().chain([(w, w)]) {
            b.next().cube(v3((from + a) * 0.5, 0.24, out + 0.02), v3(a - from, 0.52, 0.12), s.base, mat::STONE);
            from = z;
        }
    }
    b.next().cube(v3(0., high - 0.10, out + 0.03), v3(w * 2.0 + 0.1, 0.20, 0.14), s.trim, s.beam());
    if up {
        b.next().cube(v3(0., 0.08, out + 0.03), v3(w * 2.0 + 0.1, 0.20, 0.14), s.trim, s.beam());
    }
    if s.timber() && (up || s.realm != Realm::Human) {
        // posts between the windows, a rail under them, and a slanting brace in every field that has no window
        let low = if up { 0.18 } else { 0.50 };
        let mut posts: Vec<f32> = vec![-w + 0.09, w - 0.09];
        for h in holes { posts.extend([h[0] - h[1] - 0.20, h[0] + h[1] + 0.20]); }
        if door { posts.extend([-DOOR[0] - 0.62, DOOR[0] + 0.62]); }
        posts.sort_by(f32::total_cmp);
        posts.dedup_by(|a, b| (*a - *b).abs() < 0.24);
        for (i, x) in posts.iter().enumerate() {
            b.next().hewn(v3(*x, (low + high - 0.2) * 0.5, out + 0.02), Quat::ID, v3(0.17, high - 0.2 - low, 0.10), s.trim.lit(0.94 + 0.06 * (i % 2) as f32), mat::WOOD, i as f32 * 0.31);
        }
        for (i, l) in posts.windows(2).enumerate() {
            let (x0, x1) = (l[0] + 0.08, l[1] - 0.08);
            let mid = (x0 + x1) * 0.5;
            if door && mid.abs() < DOOR[0] + 0.5 || x1 - x0 < 0.5 { continue; }
            let hole = holes.iter().any(|h| (h[0] - mid).abs() < h[1]);
            let y = sill - 0.12;
            if !hole {
                b.next().cube(v3(mid, y, out + 0.02), v3(x1 - x0, 0.13, 0.09), s.trim, mat::WOOD);
                let (y0, y1) = (y + 0.06, high - 0.2);
                let l = if (i + seed) % 2 == 0 { [v3(x0 + 0.05, y0, out), v3(x1 - 0.05, y1, out)] } else { [v3(x1 - 0.05, y0, out), v3(x0 + 0.05, y1, out)] };
                let d = l[1] - l[0];
                b.next().hewn((l[0] + l[1]) * 0.5 + v3(0., 0., 0.015), Quat::axis(v3(0., 0., 1.), -(d.x.atan2(d.y))), v3(0.14, d.len() - 0.05, 0.08), s.trim.lit(1.05), mat::WOOD, 0.7);
            }
            if x1 - x0 > 1.0 && y - low > 0.35 {
                b.next().cube(v3(mid, (low + y) * 0.5, out + 0.015), v3(0.13, y - low - 0.1, 0.08), s.trim, mat::WOOD);
            }
        }
    }
    for (i, h) in holes.iter().enumerate() {
        let (x, r) = (h[0], h[1]);
        b.next().cube(v3(x, (sill + top) * 0.5, 0.), v3(r * 2.0, top - sill, 0.05), hex(0xffd793), mat::WINDOW);
        let (c, m) = (s.trim, s.beam());
        for k in [-1.0, 1.0] {
            b.next().cube(v3(x + k * (r + 0.04), (sill + top) * 0.5, 0.04), v3(0.10, top - sill + 0.12, deep + 0.10), c, m);
        }
        b.next().cube(v3(x, sill - 0.05, 0.06), v3(r * 2.0 + 0.34, 0.12, deep + 0.22), c, m);
        b.next().cube(v3(x, (sill + top) * 0.5, 0.), v3(0.07, top - sill, 0.12), c, m);
        b.next().cube(v3(x, sill + (top - sill) * 0.62, 0.), v3(r * 2.0, 0.07, 0.12), c, m);
        match s.realm {
            Realm::Elf => {
                // two boughs that lean against each other over it
                for k in [-1.0, 1.0] {
                    b.next().bar(v3(x + k * (r + 0.12), top - 0.06, out + 0.05), v3(x, top + 0.42, out + 0.05), 0.055, 0.045, 6, GOLD, mat::METAL);
                }
                b.next().cube(v3(x, top + 0.02, 0.04), v3(r * 2.0 + 0.2, 0.10, deep + 0.10), c, m);
            }
            Realm::Dwarf => { b.next().cube(v3(x, top + 0.17, 0.04), v3(r * 2.0 + 0.44, 0.34, deep + 0.16), s.base, mat::STONE); }
            _ => {
                b.next().cube(v3(x, top + 0.05, 0.05), v3(r * 2.0 + 0.30, 0.14, deep + 0.18), c, m);
                if up && r > 0.5 {
                    // a box with flowers under it
                    b.next().cube(v3(x, sill - 0.20, out + 0.17), v3(r * 1.9, 0.22, 0.26), s.trim.lit(1.2), mat::WOOD);
                    for j in 0..6 {
                        let p = v3(x + r * 1.7 * (j as f32 / 5.0 - 0.5), sill - 0.04 + 0.03 * (j % 2) as f32, out + 0.17 + 0.05 * ((j * 3 % 2) as f32 - 0.5));
                        b.next().ball(p, v3(0.13, 0.12, 0.13), hex(0x5f8a4a).lit(0.92 + 0.06 * (j % 3) as f32), mat::LEAVES, 5);
                        b.next().ball(p + v3(0.02, 0.10, 0.05), Vec3::ONE * 0.055, [hex(0xd8566a), hex(0xf0c04e), hex(0xe9e4f2)][(i + j + seed) % 3], mat::CLOTH, 5);
                    }
                }
            }
        }
    }
}
/// The way each side of the house looks, how far out it is on the ground and above, and half as far as it goes along it.
const SIDES: [(f32, [f32; 2], [f32; 2]); 4] = [
    (0.0, [HOUSE[1], FRONT], [HOUSE[0], WIDE]),
    (PI * 0.5, [HOUSE[0], WIDE], [HOUSE[1] - THICK, (FRONT + BACK) * 0.5 - THIN]),
    (PI, [HOUSE[1], BACK], [HOUSE[0], WIDE]),
    (-PI * 0.5, [HOUSE[0], WIDE], [HOUSE[1] - THICK, (FRONT + BACK) * 0.5 - THIN]),
];
/// The stones from the flags before the door out to the street, if there is grass between them: where each lies in the measure
/// of the house, and how high above its floor.
fn way_out(h: &House) -> Vec<Vec3> {
    let seat = lore::lands::SEATS.iter().find(|s| s.name == h.town);
    (0..12).map(|i| {
        let v = HOUSE[1] + 2.12 + i as f32 * 0.58;
        let q = h.at(0.0, v);
        (v3(0., soil(q[0], q[1]) - floor(h), v), seat.map_or_else(|| street(q[0], q[1]), |s| seat_street(s, q[0] as f64, q[1] as f64) as f32))
    }).take_while(|q| q.1 > -0.1).map(|q| q.0).collect()
}
fn shell(s: &Style, h: &House) -> Builder {
    let [w, d] = HOUSE;
    let mut b = Builder::new();
    // what it stands on, down past the lowest ground, and three wide flags out from the door
    b.next().cube(v3(0., -0.84, 0.), v3(w * 2.0 + 0.36, 1.60, d * 2.0 + 0.36), s.base.lit(0.86), mat::STONE);
    for i in 0..3 {
        b.next().cube(v3(0., -0.44 - i as f32 * 0.075, d + 0.52 + i as f32 * 0.52), v3(3.4 - i as f32 * 0.24, 0.80, 0.54), s.base.lit(0.96 + 0.05 * (i % 2) as f32), mat::STONE);
    }
    for (i, p) in way_out(h).into_iter().enumerate() {
        // two or three to a row, never with the joints in one line
        let l: &[(f32, f32)] = if i % 2 == 0 { &[(-0.72, 1.30), (0.66, 1.42)] } else { &[(-1.02, 0.72), (-0.02, 1.20), (1.02, 0.80)] };
        for (j, (x, wide)) in l.iter().enumerate() {
            b.next().cube(v3(*x, p.y - 0.12, p.z), v3(*wide, 0.30, 0.53), s.base.lit(0.92 + 0.05 * ((i * 3 + j * 2) % 4) as f32), mat::STONE);
        }
    }
    for (k, (yaw, out, half)) in SIDES.into_iter().enumerate() {
        let q = Quat::axis(Vec3::Y, yaw);
        for up in [false, true] {
            let (deep, i) = if up { (THIN, 1) } else { (THICK, 0) };
            // upstairs the sides lie a little further towards the street, because only the front reaches out
            let aside = if up && k % 2 == 1 { v3(0., 0., s.mid()) } else { Vec3::ZERO };
            b.push(Mat4::trs(q.rot(v3(0., 0., out[i] - deep * 0.5)) + aside + Vec3::Y * if up { UP } else { 0.0 }, q, Vec3::ONE));
            let (sill, top) = if up { if k == 0 { (0.90, 2.25) } else { (1.05, 2.25) } } else { [(0.95, 2.45), (1.42, 2.62), (1.60, 2.62), (1.42, 2.62)][k] };
            // the window at the end of the upper floor's side is counted from the middle of the house
            let holes: Vec<[f32; 2]> = if up { ABOVE[k] } else { BELOW[k] }.iter().map(|h| [h[0] + if up && k == 1 { s.mid() } else if up && k == 3 { -s.mid() } else { 0.0 }, h[1]]).collect();
            side(&mut b, s, Side { w: half[i], high: if up { TALL } else { LOW + 0.02 }, deep, sill, top, holes: &holes, door: !up && k == 0, up, seed: k + 2 * up as usize });
            b.pop();
        }
    }
    // the floor between, which reaches out over the street on the ends of its beams
    let m = s.mid();
    for (x0, x1, z0, z1) in [(-WIDE, HOLE - 0.03, -BACK, FLIGHT[1] + 0.03), (TOP, WIDE, -BACK, FLIGHT[1] + 0.03), (HOLE - 0.03, TOP, -BACK, FLIGHT[0]), (-WIDE, WIDE, FLIGHT[1] + 0.03, FRONT)] {
        b.next().cube(v3((x0 + x1) * 0.5, (LOW + UP) * 0.5, (z0 + z1) * 0.5), v3(x1 - x0, UP - LOW - 0.02, z1 - z0), s.trim.lit(0.9), s.beam());
    }
    for i in 0..13 {
        let x = -w + 0.2 + (w * 2.0 - 0.4) * i as f32 / 12.0;
        b.next().hewn(v3(x, LOW - 0.10, d + JUT * 0.5), Quat::ID, v3(0.20, 0.22, JUT + 0.16), s.trim.lit(1.08), s.beam(), i as f32 * 0.17);
    }
    for i in 0..9 {
        let z = -d + 0.3 + (d * 2.0 - 0.6) * i as f32 / 8.0;
        for e in [-1.0f32, 1.0] {
            b.next().hewn(v3(e * (w + JUT * 0.5), LOW - 0.10, z), Quat::ID, v3(JUT + 0.16, 0.22, 0.20), s.trim.lit(1.08), s.beam(), i as f32 * 0.23);
        }
    }
    // the corners
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        for up in [false, true] {
            let (w, d, y, high) = if up { (WIDE, if z > 0.0 { FRONT } else { BACK }, UP, TALL) } else { (w, d, 0.0, LOW) };
            let p = v3(x * (w - 0.08), y, z * (d - 0.08));
            match s.realm {
                Realm::Elf => {
                    b.next().lathe(p, &[(0.30, -0.05), (0.30, 0.42), (0.19, 0.56), (0.155, 1.7), (0.17, high - 0.5), (0.27, high - 0.18), (0.30, high + 0.02)], 14, s.wall.lit(1.03), mat::PLAIN);
                    for y in [0.56, high - 0.5] {
                        b.next().lathe(p, &[(0.17, y - 0.04), (0.215, y), (0.17, y + 0.04)], 14, GOLD, mat::METAL);
                    }
                }
                Realm::Dwarf => {
                    for r in 0..5 {
                        let h = (high + 0.1) / 5.0;
                        b.next().cube(p + Vec3::Y * (h * (r as f32 + 0.5) - 0.05), v3(0.80 - 0.04 * r as f32, h - 0.02, 0.80 - 0.04 * r as f32), s.base.lit(0.94 + 0.06 * (r % 2) as f32), mat::STONE);
                    }
                    b.next().cube(p + Vec3::Y * (high + 0.02), v3(0.90, 0.16, 0.90), s.trim, mat::METAL);
                }
                Realm::Beast => {
                    // a trunk with rings round it, and a tusk that points out at the top
                    b.next().bar(p - Vec3::Y * 0.05, p + Vec3::Y * (high + 0.05), 0.24, 0.20, 9, s.trim, mat::WOOD);
                    for y in [0.7, high - 0.6] {
                        b.next().lathe(p, &[(0.23, y - 0.07), (0.28, y), (0.23, y + 0.07)], 9, hex(0xb8433a), mat::CLOTH);
                    }
                    if up {
                        let out = v3(x, 0., z) * 0.7;
                        for i in 0..4 {
                            let at = |t: f32| p + Vec3::Y * (high - 0.3 + 0.75 * t * t) + out * (0.9 * t);
                            b.next().bar(at(i as f32 / 4.0), at((i + 1) as f32 / 4.0), 0.13 * (1.0 - i as f32 * 0.22), 0.13 * (1.0 - (i + 1) as f32 * 0.22), 8, hex(0xf0e6cf), mat::PLAIN);
                        }
                    }
                }
                _ if !up && s.realm == Realm::Human => {
                    for r in 0..6 {
                        let h = (high + 0.05) / 6.0;
                        let k = if r % 2 == 0 { v3(0.66, 0., 0.46) } else { v3(0.46, 0., 0.66) };
                        b.next().cube(p + Vec3::Y * (h * (r as f32 + 0.5) - 0.05), v3(k.x, h - 0.02, k.z), s.base.lit(0.96 + 0.06 * (r % 2) as f32), mat::STONE);
                    }
                }
                _ => { b.next().hewn(p + Vec3::Y * (high * 0.5), Quat::ID, v3(0.32, high + 0.06, 0.32), s.trim, mat::WOOD, x * 0.3 + z * 0.1); }
            }
        }
    }
    // around the door, and its two leaves, which stand open
    let face = d + 0.02;
    match s.realm {
        Realm::Elf => {
            for k in [-1.0f32, 1.0] {
                b.next().lathe(v3(k * (DOOR[0] + 0.20), 0., face + 0.06), &[(0.17, -0.1), (0.17, 0.3), (0.10, 0.42), (0.085, 1.7), (0.10, 2.5), (0.17, 2.72)], 12, s.wall.lit(1.05), mat::PLAIN);
                let arc = |i: usize| {
                    let a = i as f32 / 6.0;
                    v3(k * (DOOR[0] + 0.20) * (1.0 - a).powf(0.72), 2.70 + 0.62 * a.powf(0.8), face + 0.10)
                };
                for i in 0..6 {
                    b.next().bar(arc(i), arc(i + 1), 0.062, 0.056, 7, GOLD, mat::METAL);
                }
            }
            b.next().cube(v3(0., DOOR[1] + 0.07, d - THICK * 0.5), v3(DOOR[0] * 2.0 + 0.3, 0.16, THICK + 0.14), s.trim, mat::WOOD);
        }
        Realm::Dwarf | Realm::Human => {
            for k in [-1.0f32, 1.0] {
                b.next().cube(v3(k * (DOOR[0] + 0.24), 1.32, face), v3(0.46, 2.64, 0.44), s.base, mat::STONE);
                for y in [0.7, 1.95] {
                    b.next().cube(v3(k * (DOOR[0] + 0.24), y, face), v3(0.50, 0.13, 0.48), s.trim, s.beam());
                }
            }
            b.next().cube(v3(0., DOOR[1] + 0.24, face), v3(DOOR[0] * 2.0 + 1.2, 0.46, 0.52), s.base.lit(1.08), mat::STONE);
            b.next().cube(v3(0., DOOR[1] + 0.02, d - THICK * 0.5), v3(DOOR[0] * 2.0 + 0.1, 0.10, THICK + 0.1), s.trim, s.beam());
        }
        _ => {
            for k in [-1.0f32, 1.0] {
                b.next().hewn(v3(k * (DOOR[0] + 0.15), DOOR[1] * 0.5, face), Quat::ID, v3(0.30, DOOR[1] + 0.06, 0.40), s.trim, mat::WOOD, 0.2 + k * 0.1);
                // and a brace up to the beam over it
                b.next().bar(v3(k * (DOOR[0] + 0.15), DOOR[1] - 0.55, face + 0.12), v3(k * (DOOR[0] + 0.15), LOW - 0.16, face + JUT + 0.04), 0.075, 0.075, 6, s.trim, mat::WOOD);
            }
            b.next().hewn(v3(0., DOOR[1] + 0.14, face), Quat::ID, v3(DOOR[0] * 2.0 + 0.9, 0.30, 0.44), s.trim, mat::WOOD, 0.6);
        }
    }
    for k in [-1.0f32, 1.0] {
        b.push(Mat4::trs(v3(k * DOOR[0], 0.02, d - THICK), Quat::axis(Vec3::Y, k * 1.75), Vec3::ONE));
        let l = DOOR[0] - 0.02;
        b.next().cube(v3(-k * l * 0.5, DOOR[1] * 0.5, 0.), v3(l, DOOR[1] - 0.05, 0.08), s.door, mat::WOOD);
        for y in [0.42, 2.1] {
            b.next().cube(v3(-k * l * 0.5, y, 0.), v3(l * 0.94, 0.09, 0.12), if s.timber() { hex(0x4a4a55) } else { s.ridge }, mat::METAL);
        }
        for z in [0.10, -0.10] {
            b.next().ball(v3(-k * (l - 0.14), 1.15, z), Vec3::ONE * 0.055, if s.timber() { GOLD } else { s.ridge }, mat::METAL, 8);
        }
        b.pop();
    }
    // the roof: the same line on both sides, from the ridge down past the walls
    let line = s.roof();
    let wave = if s.elf() { 0.9 } else { 0.0 };
    let long = WIDE * 2.0 + s.over() * 2.0;
    let stuff = if s.realm == Realm::Beast { mat::CLAY } else { mat::ROOF };
    let edge = if s.timber() { mat::WOOD } else { mat::METAL };
    let reach = |i: usize| long - wave * (1.0 - i.min(4) as f32 / 4.0);
    for k in [-1.0f32, 1.0] {
        for (i, l) in line.windows(2).enumerate() {
            let (p, q) = (v3(0., EAVES + l[0][1], m + k * l[0][0]), v3(0., EAVES + l[1][1], m + k * l[1][0]));
            let tilt = Quat::axis(v3(1., 0., 0.), k * (p.y - q.y).atan2((q.z - p.z).abs()));
            b.next().hewn((p + q) * 0.5, tilt, v3(reach(i), if s.realm == Realm::Beast { 0.26 } else { 0.13 }, (q - p).len() + 0.10), s.roof.lit(0.95 + 0.035 * (i % 3) as f32), stuff, i as f32 * 0.137 + k);
        }
        // the boards at each end
        for e in [-1.0f32, 1.0] {
            for (i, l) in line.windows(2).enumerate() {
                b.next().bar(v3(e * reach(i) * 0.5, EAVES + l[0][1] + 0.05, m + k * l[0][0]), v3(e * reach(i + 1) * 0.5, EAVES + l[1][1] + 0.05, m + k * l[1][0]), 0.10, 0.10, 6, s.ridge, edge);
            }
        }
        if !s.elf() {
            // bands over it: of copper, or of rope and poles
            for j in -2..=2 {
                if s.realm != Realm::Dwarf && s.realm != Realm::Beast { continue; }
                for l in line.windows(2) {
                    let r = if s.realm == Realm::Beast { 0.06 } else { 0.075 };
                    let y = if s.realm == Realm::Beast { 0.14 } else { 0.05 };
                    b.next().bar(v3(j as f32 * 4.0, EAVES + l[0][1] + y, m + k * l[0][0]), v3(j as f32 * 4.0, EAVES + l[1][1] + y, m + k * l[1][0]), r, r, 5, s.ridge, edge);
                }
            }
        }
    }
    let top = line[0][1] + EAVES;
    let tip = reach(0) * 0.5;
    b.next().bar(v3(-tip - 0.05, top + 0.06, m), v3(tip + 0.05, top + 0.06, m), 0.14, 0.14, 8, s.ridge, edge);
    for e in [-1.0f32, 1.0] {
        match s.realm {
            Realm::Elf => {
                // it ends in a tip that bends upwards
                let horn = |t: f32| v3(e * (tip + 0.95 * t), top + 0.06 + 0.85 * t * t, m);
                for i in 0..5 {
                    let (a, z) = (i as f32 / 5.0, (i + 1) as f32 / 5.0);
                    b.next().bar(horn(a), horn(z), 0.13 * (1.0 - a * 0.8), 0.13 * (1.0 - z * 0.8), 7, s.ridge, mat::METAL);
                }
            }
            Realm::Beast => {
                // two tusks that cross
                for k in [-1.0f32, 1.0] {
                    let horn = |t: f32| v3(e * (tip + 0.05), top - 0.25 + 1.25 * t, m + k * (-0.35 + 1.05 * t * t));
                    for i in 0..5 {
                        let (a, z) = (i as f32 / 5.0, (i + 1) as f32 / 5.0);
                        b.next().bar(horn(a), horn(z), 0.12 * (1.0 - a * 0.8), 0.12 * (1.0 - z * 0.8), 7, hex(0xf0e6cf), mat::PLAIN);
                    }
                }
            }
            Realm::Dwarf => { b.next().block(v3(e * tip, top + 0.16, m), v3(0.5, 0.5, 0.5), v3(0., PI * 0.25, 0.), s.ridge, mat::METAL); }
            _ => { b.next().lathe(v3(e * tip, top + 0.10, m), &[(0.13, 0.), (0.13, 0.10), (0.05, 0.16), (0.10, 0.30), (0.10, 0.38), (0., 0.80)], 8, s.ridge, mat::METAL); }
        }
        // the gable
        let x = e * (WIDE - THIN * 0.5);
        for k in [-1.0f32, 1.0] {
            for l in line.windows(2) {
                let most = if k > 0.0 { FRONT - m } else { BACK + m } - 0.05;
                let (z0, z1) = (l[0][0].min(most), l[1][0].min(most));
                if z1 - z0 < 0.02 { continue; }
                let at = |z: f32| EAVES + l[0][1] + (l[1][1] - l[0][1]) * (z - l[0][0]) / (l[1][0] - l[0][0]) - 0.04;
                if at(z1) < EAVES { continue; }
                for o in [-0.5f32, 0.5] {
                    let q = [v3(x + o * THIN, EAVES - 0.02, m + k * z0), v3(x + o * THIN, EAVES - 0.02, m + k * z1), v3(x + o * THIN, at(z1), m + k * z1), v3(x + o * THIN, at(z0), m + k * z0)];
                    b.next().quad(if o * k < 0.0 { q } else { [q[3], q[2], q[1], q[0]] }, s.upper.lit(0.98), s.plaster);
                }
            }
        }
        if s.timber() {
            // posts and a cross beam in it
            let y = EAVES + 1.45;
            b.next().cube(v3(e * (WIDE + 0.02), y, m), v3(0.10, 0.18, 7.0), s.trim, mat::WOOD);
            for z in [-3.2f32, -1.6, 1.6, 3.2] {
                let up = line.windows(2).find(|l| z.abs() <= l[1][0]).map_or(0.0, |l| l[0][1] + (l[1][1] - l[0][1]) * (z.abs() - l[0][0]) / (l[1][0] - l[0][0]));
                b.next().cube(v3(e * (WIDE + 0.02), EAVES + up * 0.5 - 0.05, m + z), v3(0.10, up - 0.1, 0.16), s.trim, mat::WOOD);
            }
        }
        // with a round light in it
        let eye = v3(e * (WIDE + 0.02), EAVES + if s.elf() { 1.45 } else if s.timber() { 2.35 } else { 1.05 }, m);
        b.push(Mat4::trs(eye, Quat::axis(v3(0., 0., 1.), -e * PI * 0.5), Vec3::ONE));
        b.next().lathe(Vec3::ZERO, &[(0.50, 0.03), (0., 0.03)], 20, hex(0xffd793), mat::WINDOW);
        b.next().lathe(Vec3::ZERO, &[(0.50, -0.02), (0.50, 0.08), (0.62, 0.08), (0.62, -0.02)], 20, s.ridge, edge);
        b.pop();
        for a in [0.0, PI * 0.5] {
            let v = v3(0., a.sin(), a.cos()) * 0.50;
            b.next().bar(eye + v3(e * 0.05, 0., 0.) - v, eye + v3(e * 0.05, 0., 0.) + v, 0.03, 0.03, 5, s.ridge, edge);
        }
    }
    // the chimney of both fireplaces, outside of the wall and past the ridge
    let (x, z) = (-WIDE - 0.24, HEARTH);
    let stone = if s.elf() { s.base } else { s.base.lit(0.94) };
    let rows = ((top - 0.3) / 0.62) as usize + 1;
    for r in 0..rows {
        let y = -0.6 + r as f32 * 0.62;
        let (k, l) = if r < 6 { (1.45, 1.25) } else { (0.98, 0.76) };
        b.next().cube(v3(x + (l - 0.76) * 0.5, y + 0.31, z), v3(l, 0.605, k + 0.03 * (r % 2) as f32), stone.lit(0.92 + 0.06 * ((r * 5) % 3) as f32), mat::STONE);
    }
    let y = -0.6 + rows as f32 * 0.62;
    b.next().cube(v3(x, y + 0.08, z), v3(0.96, 0.18, 1.20), stone.lit(1.1), mat::STONE);
    b.next().cube(v3(x, y + 0.19, z), v3(0.52, 0.10, 0.66), hex(0x17131c), mat::PLAIN);
    // a gable of its own in the middle of the front, with a sign in it that says what the house is
    let (rise, half, foot) = match s.realm { Realm::Elf => (3.1, 2.1, 0.42), Realm::Dwarf => (2.0, 2.2, 0.22), _ => (2.9, 2.15, 0.20) };
    let (peak, foot, out) = (EAVES + rise, EAVES + foot, FRONT + if s.elf() { 1.0 } else { 0.55 });
    let deep = FRONT - 3.6;
    for k in [-1.0f32, 1.0] {
        let bend: &[[f32; 2]] = match s.realm { Realm::Elf => &[[0., 1.], [0.30, 0.58], [0.64, 0.23], [1., 0.]], Realm::Dwarf => &[[0., 1.], [0.55, 0.72], [1., 0.]], _ => &[[0., 1.], [0.55, 0.46], [1., 0.]] };
        for (i, l) in bend.windows(2).enumerate() {
            let at = |q: [f32; 2]| v3(k * q[0] * half, foot + (peak - foot) * q[1], (deep + out) * 0.5);
            let (p, q) = (at(l[0]), at(l[1]));
            let tilt = Quat::axis(v3(0., 0., 1.), -k * (p.y - q.y).atan2((q.x - p.x).abs()));
            b.next().hewn((p + q) * 0.5, tilt, v3((q - p).len() + 0.08, 0.11, out - deep), s.roof.lit(1.02 + 0.03 * (i % 2) as f32), stuff, 0.4 + i as f32 * 0.2);
            b.next().bar(v3(p.x, p.y + 0.03, out), v3(q.x, q.y + 0.03, out), 0.085, 0.085, 6, s.ridge, edge);
            // the wall under it
            let z = FRONT - 0.02;
            let c = [v3(p.x, EAVES - 0.02, z), v3(q.x, EAVES - 0.02, z), v3(q.x, q.y - 0.05, z), v3(p.x, p.y - 0.05, z)];
            b.next().quad(if k > 0.0 { c } else { [c[1], c[0], c[3], c[2]] }, s.upper.lit(1.01), s.plaster);
        }
    }
    b.next().bar(v3(0., peak + 0.05, deep), v3(0., peak + 0.05, out + 0.05), 0.10, 0.10, 7, s.ridge, edge);
    emblem(&mut b, s, h.what, v3(0., foot + (peak - foot) * 0.36 + 0.10, FRONT + 0.02), if s.realm == Realm::Dwarf { 0.8 } else { 1.0 });
    b
}
/// What hangs over the door: a jug with foam on it, a shield with two swords, or a pair of scales.
fn emblem(b: &mut Builder, s: &Style, what: Use, mark: Vec3, k: f32) {
    let metal = if s.timber() { GOLD } else { s.ridge };
    match what {
        Use::Inn => {
            b.next().lathe(mark + v3(-0.04, -0.34 * k, 0.12), &[(0., 0.), (0.25 * k, 0.), (0.27 * k, 0.08 * k), (0.23 * k, 0.12 * k), (0.23 * k, 0.52 * k), (0.26 * k, 0.56 * k)], 14, metal, mat::METAL);
            for i in 0..5 {
                let a = i as f32 * TAU / 5.0;
                b.next().ball(mark + v3(-0.04 + a.sin() * 0.13 * k, 0.25 * k, 0.12 + a.cos() * 0.12 * k), Vec3::ONE * 0.13 * k, hex(0xf6efdc), mat::PLAIN, 6);
            }
            for i in 0..5 {
                let at = |i: usize| { let a = -1.2 + i as f32 * 0.48; mark + v3(0.20 * k + a.cos() * 0.20 * k, -0.06 * k + a.sin() * 0.19 * k, 0.12) };
                b.next().bar(at(i), at(i + 1), 0.035 * k, 0.035 * k, 6, metal, mat::METAL);
            }
        }
        Use::Guild => {
            b.push(Mat4::trs(mark, Quat::axis(v3(1., 0., 0.), PI * 0.5), Vec3::ONE * 0.92 * k));
            b.next().lathe(Vec3::ZERO, &[(0.40, 0.07), (0.30, 0.12), (0., 0.16)], 22, match s.realm { Realm::Elf => hex(0x2f6f66), Realm::Beast | Realm::Dwarf => hex(0x7c2f38), _ => hex(0x35507f) }, mat::PLAIN);
            b.next().lathe(Vec3::ZERO, &[(0.40, 0.03), (0.46, 0.05), (0.46, 0.11), (0.39, 0.12)], 22, metal, mat::METAL);
            b.next().ball(v3(0., 0.15, 0.), v3(0.10, 0.07, 0.10), metal, mat::METAL, 8);
            b.pop();
            for e in [-1.0f32, 1.0] {
                let up = v3(e * 0.70, 0.72, 0.).norm();
                let (hilt, tip) = (mark - up * 0.62 * k + v3(0., 0., 0.05), mark + up * 0.80 * k + v3(0., 0., 0.05));
                b.next().bar(hilt, tip, 0.045 * k, 0.012, 4, hex(0xc9d2da), mat::METAL);
                b.next().bar(hilt - up * 0.20 * k, hilt, 0.03 * k, 0.03 * k, 6, hex(0x6a4a34), mat::WOOD);
                let across = v3(up.y, -up.x, 0.) * 0.15 * k;
                b.next().bar(hilt - across, hilt + across, 0.03 * k, 0.03 * k, 6, metal, mat::METAL);
            }
        }
        Use::Merchants => {
            let c = mark + v3(0., 0.02, 0.12);
            b.next().bar(c - Vec3::Y * 0.42 * k, c + Vec3::Y * 0.44 * k, 0.045 * k, 0.03 * k, 8, metal, mat::METAL);
            b.next().bar(c - Vec3::Y * 0.44 * k - v3(0.24 * k, 0., 0.), c - Vec3::Y * 0.44 * k + v3(0.24 * k, 0., 0.), 0.045 * k, 0.045 * k, 6, metal, mat::METAL);
            b.next().ball(c + Vec3::Y * 0.48 * k, Vec3::ONE * 0.07 * k, metal, mat::METAL, 7);
            let arm = [c + v3(-0.55 * k, 0.28 * k, 0.), c + v3(0.55 * k, 0.40 * k, 0.)];
            b.next().bar(arm[0], arm[1], 0.032 * k, 0.032 * k, 6, metal, mat::METAL);
            for (i, a) in arm.into_iter().enumerate() {
                let pan = a - Vec3::Y * 0.44 * k;
                for x in [-0.20, 0.20] { b.next().bar(a, pan + v3(x * k, 0., 0.), 0.010, 0.010, 4, metal, mat::METAL); }
                b.next().lathe(pan, &[(0., -0.09 * k), (0.15 * k, -0.06 * k), (0.23 * k, 0.), (0.20 * k, 0.)], 12, metal, mat::METAL);
                // gold in the one, and a sack in the other
                if i == 0 { for j in 0..4 { b.next().ball(pan + v3((j as f32 - 1.5) * 0.08 * k, 0.02 + 0.03 * (j % 2) as f32, 0.02), v3(0.07, 0.04, 0.07) * k, hex(0xffd257), mat::METAL, 6); } }
                else { b.next().ball(pan + Vec3::Y * 0.08 * k, v3(0.13, 0.13, 0.11) * k, hex(0xb08a5e), mat::CLOTH, 7); }
            }
        }
    }
}
/// The floors, the ceilings, the stairs and the walls between the rooms.
fn room(s: &Style, h: &House) -> Builder {
    let mut b = Builder::new();
    let boards = match s.realm { Realm::Elf => hex(0xc09a6c), Realm::Dwarf => hex(0x6d6975), Realm::Beast => hex(0x9c6a48), Realm::Human => hex(0x8f7560), _ => hex(0x8a5c42) };
    let dwarf = s.realm == Realm::Dwarf;
    // a floor of boards, or of slabs in the hall of the dwarves
    let mut lay = |x0: f32, x1: f32, z0: f32, z1: f32, y: f32, slabs: bool| {
        let n = ((z1 - z0) / 0.72).round().max(1.0) as usize;
        for i in 0..n {
            let l = (z1 - z0) / n as f32;
            let z = z0 + l * (i as f32 + 0.5);
            let m = if slabs { ((x1 - x0) / 1.3).round().max(1.0) as usize } else { ((x1 - x0) / 4.6).round().max(1.0) as usize };
            for j in 0..m {
                let k = (x1 - x0) / m as f32;
                // the ends of the boards do not lie in a row
                let shift = |j: usize| if slabs || j == 0 || j == m { 0.0 } else { 0.7 * ((i % 3) as f32 - 1.0) };
                let (a, e) = (x0 + k * j as f32 + shift(j), x0 + k * (j + 1) as f32 + shift(j + 1));
                b.next().cube(v3((a + e) * 0.5, y - 0.02, z), v3(e - a - 0.012, 0.08, l - 0.012), if dwarf && !slabs { hex(0x6a4c3a) } else { boards }.lit(0.93 + 0.04 * ((i * 5 + j * 3) % 4) as f32), if slabs { mat::STONE } else { mat::WOOD });
            }
        }
    };
    let (w, d) = (HOUSE[0] - THICK, HOUSE[1] - THICK);
    lay(-w, w, -d, d, 0.0, dwarf);
    let (rw, rf) = (WIDE - THIN, FRONT - THIN);
    lay(-rw, rw, FLIGHT[1], rf, UP, false);
    lay(TOP, rw, FLIGHT[0], FLIGHT[1], UP, false);
    b.next().cube(v3(0., -0.02, HOUSE[1] - THICK * 0.5), v3(DOOR[0] * 2.0, 0.08, THICK + 0.1), boards.lit(0.85), if dwarf { mat::STONE } else { mat::WOOD });
    if dwarf {
        // something to stand on, or nobody would see who is behind the counter
        b.next().cube(v3(CLERK[0], 0.16, CLERK[1] - 0.1), v3(1.7, 0.36, 1.1), hex(0x6a4a34), mat::WOOD);
        for k in [-0.7, 0.7] {
            b.next().cube(v3(CLERK[0] + k, 0.17, CLERK[1] - 0.1), v3(0.10, 0.38, 1.14), hex(0xb46739), mat::METAL);
        }
    }
    let trim = if s.elf() { s.trim } else if dwarf { hex(0x4a372f) } else { s.trim.lit(0.95) };
    let c = match s.realm { Realm::Elf => hex(0xd9c49c), Realm::Dwarf => hex(0x5a4236), Realm::Beast => hex(0x8a6a4c), Realm::Human => hex(0x7d6a5a), _ => hex(0x7e6250) };
    // the ceilings and what carries them
    for (x0, x1, z0, z1) in [(-w, HOLE, -d, FLIGHT[1]), (TOP, w, -d, FLIGHT[1]), (-w, w, FLIGHT[1], d)] {
        b.next().cube(v3((x0 + x1) * 0.5, LOW + 0.03, (z0 + z1) * 0.5), v3(x1 - x0, 0.06, z1 - z0), c, mat::WOOD);
    }
    for i in 0..6 {
        let x = -w + w * 2.0 * (i as f32 + 0.5) / 6.0;
        b.next().cube(v3(x, LOW - 0.10, (FLIGHT[1] + d) * 0.5), v3(0.22, 0.22, d - FLIGHT[1]), c.lit(0.72), mat::WOOD);
    }
    b.next().cube(v3(0., LOW - 0.10, FLIGHT[1] + 0.08), v3(w * 2.0, 0.24, 0.22), c.lit(0.66), mat::WOOD);
    b.next().cube(v3(0., LOW - 0.08, 1.4), v3(w * 2.0, 0.15, 0.26), c.lit(0.66), mat::WOOD);
    b.next().cube(v3(0., EAVES + 0.05, s.mid()), v3(WIDE * 2.0, 0.10, FRONT + BACK), c, mat::WOOD);
    for (x, r) in [(-6.2, 0), (-3.3, 0), (-0.4, 0), (5.7, 1), (7.4, 1)] {
        let (z0, z1) = if r == 0 { (CHAMBERS[0][2], rf) } else { (FLIGHT[0], rf) };
        b.next().cube(v3(x, EAVES - 0.08, (z0 + z1) * 0.5), v3(0.18, 0.18, z1 - z0), c.lit(0.72), mat::WOOD);
    }
    // a rail round the walls, and a foot
    for (y, h, t) in [(0.10, 0.20, 0.0), (1.18, 0.09, 0.0), (UP + 0.09, 0.18, UP)] {
        let (w, d0, d1) = if t > 0.0 { (rw, FLIGHT[0], rf) } else { (w, -d, d) };
        for k in [-1.0f32, 1.0] {
            b.next().cube(v3(k * (w - 0.03), y, (d0 + d1) * 0.5), v3(0.06, h, d1 - d0), trim, mat::WOOD);
            if t == 0.0 { b.next().cube(v3(k * (w + DOOR[0]) * 0.5, y.min(0.80), d1 - 0.03), v3(w - DOOR[0], h, 0.06), trim, mat::WOOD); }
        }
        let from = if t > 0.0 { TOP } else if y > 1.0 { TOP + 0.1 } else { FOOT - 1.39 };
        b.next().cube(v3((from + w) * 0.5, y, d0 + 0.03), v3(w - from, h, 0.06), trim, mat::WOOD);
        if t > 0.0 { b.next().cube(v3(0., y, d1 - 0.03), v3(w * 2.0, h, 0.06), trim, mat::WOOD); }
    }
    // the stairs: solid steps with a string along them, a rail with posts to the hall, and one along the wall
    let (z0, z1) = (FLIGHT[0], FLIGHT[1]);
    let rise = UP / TREADS as f32;
    let step = if dwarf { hex(0x5d5863) } else { boards.lit(0.92) };
    let stuff = if dwarf { mat::STONE } else { mat::WOOD };
    for i in 0..TREADS {
        let (x, y) = (FOOT + (i as f32 + 0.5) * TREAD, (i as f32 + 0.62) * rise);
        b.next().cube(v3(x, y * 0.5 - 0.03, (z0 + z1) * 0.5 - 0.05), v3(TREAD, y - 0.06, z1 - z0 - 0.10), step.lit(0.74), stuff);
        b.next().cube(v3(x - 0.02, y - 0.03, (z0 + z1) * 0.5 - 0.04), v3(TREAD + 0.05, 0.06, z1 - z0 - 0.06), step.lit(1.0 + 0.05 * (i % 2) as f32), stuff);
    }
    let line = |t: f32| v3(FOOT + (TOP - FOOT) * t, UP * t, 0.);
    let slope = UP.atan2(TOP - FOOT);
    let long = (TOP - FOOT).hypot(UP);
    b.next().hewn(line(0.5) + v3(0., -0.02, z1 - 0.03), Quat::axis(v3(0., 0., 1.), slope), v3(long, 0.34, 0.08), trim, mat::WOOD, 0.3);
    // the part of the rail that is under the ceiling of the hall
    let most = (LOW - 1.0) / UP;
    for (z, from, to) in [(z1 - 0.03, 0.0, most), (z0 + 0.09, 0.02, 0.98)] {
        let (p, q) = (line(from) + v3(0., 0.95, z), line(to) + v3(0., 0.95, z));
        b.next().bar(p, q, 0.045, 0.045, 8, if s.elf() { GOLD } else { trim.lit(1.15) }, if s.elf() || dwarf { mat::METAL } else { mat::WOOD });
    }
    for i in 0..14 {
        let t = i as f32 / 20.0;
        if t > most { break; }
        let p = line(t) + v3(0.06, 0., z1 - 0.03);
        if s.elf() {
            b.next().lathe(p, &[(0.03, 0.1), (0.03, 0.40), (0.055, 0.50), (0.03, 0.60), (0.03, 0.94)], 7, s.wall, mat::PLAIN);
        } else {
            b.next().cube(p + Vec3::Y * 0.55, v3(0.06, 0.80, 0.06), trim.lit(1.05), if dwarf { mat::METAL } else { mat::WOOD });
        }
    }
    let post = line(0.0) + v3(-0.06, 0., z1 - 0.03);
    b.next().cube(post + Vec3::Y * 0.58, v3(0.16, 1.16, 0.16), trim, mat::WOOD);
    b.next().ball(post + Vec3::Y * 1.24, Vec3::ONE * 0.10, if s.elf() { GOLD } else { trim.lit(1.2) }, if s.elf() || dwarf { mat::METAL } else { mat::WOOD }, 8);
    // the walls between the rooms, with a way through each: from where to where, and the door in it
    let wall = s.upper.lit(0.97);
    let plaster = s.plaster;
    let mut part = |along: bool, at: f32, from: f32, to: f32, y0: f32, y1: f32, door: &[f32]| {
        let mut slab = |a: f32, e: f32, y0: f32, y1: f32| {
            if e - a < 0.01 { return; }
            let (c, l) = ((a + e) * 0.5, e - a);
            let (p, q) = if along { (v3(c, (y0 + y1) * 0.5, at), v3(l, y1 - y0, SLIM)) } else { (v3(at, (y0 + y1) * 0.5, c), v3(SLIM, y1 - y0, l)) };
            b.next().cube(p, q, wall, plaster);
        };
        let mut a = from;
        for q in door {
            slab(a, q - LEAF, y0, y1);
            slab(q - LEAF, q + LEAF, UP + INNER, y1);
            a = q + LEAF;
        }
        slab(a, to, y0, y1);
        for q in door {
            for k in [-1.0f32, 1.0] {
                let e = q + k * (LEAF + 0.02);
                let (p, q) = if along { (v3(e, UP + INNER * 0.5, at), v3(0.10, INNER, SLIM + 0.10)) } else { (v3(at, UP + INNER * 0.5, e), v3(SLIM + 0.10, INNER, 0.10)) };
                b.next().cube(p, q, trim, mat::WOOD);
            }
            let (p, q) = if along { (v3(*q, UP + INNER + 0.05, at), v3(LEAF * 2.0 + 0.26, 0.13, SLIM + 0.12)) } else { (v3(at, UP + INNER + 0.05, *q), v3(SLIM + 0.12, 0.13, LEAF * 2.0 + 0.26)) };
            b.next().cube(p, q, trim, mat::WOOD);
        }
        // a rail along the foot of it, on both sides
        let mut a = from;
        for (e, z) in door.iter().map(|q| (q - LEAF - 0.07, q + LEAF + 0.07)).chain([(to, to)]) {
            let (c, l) = ((a + e) * 0.5, e - a);
            let (p, q) = if along { (v3(c, UP + 0.09, at), v3(l, 0.18, SLIM + 0.05)) } else { (v3(at, UP + 0.09, c), v3(SLIM + 0.05, 0.18, l)) };
            if l > 0.05 { b.next().cube(p, q, trim, mat::WOOD); }
            a = z;
        }
    };
    let t = SLIM * 0.5;
    part(true, DOORS[0][1], HOLE - SLIM, 2.53, UP, EAVES, &[DOORS[0][0]]);
    part(true, DOORS[0][1], -rw, HOLE - SLIM, UP, EAVES, &[]);
    // over the stairs it reaches down to the ceiling of the hall
    part(true, DOORS[0][1], HOLE, TOP, LOW - 0.02, UP + 0.02, &[]);
    part(false, CHAMBERS[0][1] + t, CHAMBERS[0][2] - SLIM, rf, UP, EAVES, &[]);
    part(false, DOORS[1][0], FLIGHT[0], rf, UP, EAVES, &[DOORS[1][1], DOORS[2][1], DOORS[3][1]]);
    part(true, CHAMBERS[1][3] + t, CHAMBERS[1][0], rw, UP, EAVES, &[]);
    part(true, CHAMBERS[2][3] + t, CHAMBERS[1][0], rw, UP, EAVES, &[]);
    part(false, HOLE - t, FLIGHT[0], FLIGHT[1], LOW, EAVES, &[]);
    // and what closes the stairs below, where they have come up through the ceiling
    b.next().cube(v3(TOP + 0.05, LOW * 0.5, (z0 + z1) * 0.5), v3(0.10, LOW, z1 - z0), s.wall.lit(0.97), s.stuff);
    if h.what == Use::Guild {
        // the board with everything the Guild wants done, on the wall by the way to the stairs
        let q = v3(-w + 0.07, 1.72, 3.9);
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
    if h.inn() {
        // the keys of the rooms on their hooks, behind the counter
        let q = v3(-2.6, 1.75, z1 + 0.06);
        b.next().cube(q, v3(1.5, 0.62, 0.05), trim.lit(1.25), mat::WOOD);
        for i in 0..4 {
            let p = q + v3(-0.54 + i as f32 * 0.36, 0.12, 0.04);
            b.next().ball(p, Vec3::ONE * 0.022, GOLD, mat::METAL, 6);
            b.next().bar(p, p - Vec3::Y * 0.26, 0.012, 0.012, 5, GOLD, mat::METAL);
            b.next().ball(p - Vec3::Y * 0.10, v3(0.05, 0.05, 0.015), GOLD, mat::METAL, 7);
            b.next().cube(p - v3(-0.02, 0.24, 0.), v3(0.05, 0.05, 0.012), GOLD, mat::METAL);
        }
    }
    b
}
/// The door of a room upstairs, hung on its hinge in the origin, with the leaf along x.
pub fn leaf() -> Builder {
    let mut b = Builder::new();
    let (l, wood) = (LEAF * 2.0 - 0.04, hex(0x8a5a3e));
    b.next().cube(v3(l * 0.5, INNER * 0.5, 0.), v3(l, INNER - 0.04, 0.06), wood, mat::WOOD);
    for (y, h) in [(0.62, 0.86), (1.62, 0.80)] {
        b.next().cube(v3(l * 0.5, y, 0.), v3(l - 0.30, h, 0.085), wood.lit(1.14), mat::WOOD);
    }
    for y in [0.30, 1.88] {
        b.next().cube(v3(0.16, y, 0.), v3(0.30, 0.06, 0.09), hex(0x4a4a55), mat::METAL);
    }
    for z in [-0.075f32, 0.075] {
        b.next().ball(v3(l - 0.11, 1.04, z), Vec3::ONE * 0.045, GOLD, mat::METAL, 8);
        b.next().cube(v3(l - 0.11, 0.93, z * 0.6), v3(0.07, 0.14, 0.02), GOLD, mat::METAL);
    }
    b
}
/// Where the door of a room hangs, and which way its leaf lies when it is shut, in the measure of the house.
pub fn hinge(n: usize) -> (Vec3, f32) {
    let [u, v] = DOORS[n];
    if n == 0 { (v3(u - LEAF + 0.02, UP + 0.02, v), 0.0) } else { (v3(u, UP + 0.02, v + LEAF - 0.02), PI * 0.5) }
}
/// How wide the doors open: into the rooms.
pub const AJAR: f32 = 1.65;
/// What one bumps into upstairs when a door is shut.
pub fn bar(h: &House, n: usize) -> Block {
    let [u, v] = DOORS[n];
    let p = h.at(u, v);
    let (a, b) = if (n == 0) == (h.turn % 2 == 0) { (LEAF, SLIM * 0.5) } else { (SLIM * 0.5, LEAF) };
    Block { x: p[0], z: p[1], a, b, h: INNER, round: false }
}
/// The floor above, with the way there and everything that stands on it.
fn above(h: &House, y: f32) -> Loft {
    // a square of the house as it lies on the map
    let square = |u0: f32, u1: f32, v0: f32, v1: f32| {
        let (p, q) = (h.at(u0, v0), h.at(u1, v1));
        [p[0].min(q[0]), p[0].max(q[0]), p[1].min(q[1]), p[1].max(q[1])]
    };
    let mut walls: Vec<Block> = Vec::new();
    let mut wall = |u0: f32, u1: f32, v0: f32, v1: f32, high: f32| {
        let [x0, x1, z0, z1] = square(u0, u1, v0, v1);
        walls.push(Block { x: (x0 + x1) * 0.5, z: (z0 + z1) * 0.5, a: (x1 - x0) * 0.5, b: (z1 - z0) * 0.5, h: high, round: false });
    };
    let (rw, rf, t) = (WIDE - THIN, FRONT - THIN, SLIM * 0.5);
    for (u0, u1, v0, v1) in [
        (-WIDE, WIDE, rf, FRONT + 0.4), (-WIDE, WIDE, -BACK - 0.4, FLIGHT[0]), (-WIDE - 0.4, -rw, -BACK, FRONT), (rw, WIDE + 0.4, -BACK, FRONT),
        // between the rooms
        (-rw, DOORS[0][0] - LEAF, FLIGHT[1], FLIGHT[1] + SLIM), (DOORS[0][0] + LEAF, 2.53, FLIGHT[1], FLIGHT[1] + SLIM), (2.39, 2.53, FLIGHT[1], rf),
        (4.02 - t, 4.02 + t, FLIGHT[0], DOORS[1][1] - LEAF), (4.02 - t, 4.02 + t, DOORS[1][1] + LEAF, DOORS[2][1] - LEAF), (4.02 - t, 4.02 + t, DOORS[2][1] + LEAF, DOORS[3][1] - LEAF), (4.02 - t, 4.02 + t, DOORS[3][1] + LEAF, rf),
        (4.02, rw, CHAMBERS[1][3], CHAMBERS[2][2]), (4.02, rw, CHAMBERS[2][3], CHAMBERS[3][2]), (-rw, HOLE, FLIGHT[0], FLIGHT[1]),
    ] {
        wall(u0, u1, v0, v1, TALL);
    }
    for p in inside(h).filter(|p| p.y >= UP - 0.01) {
        if let Some((a, b, high)) = bulk(&p) { wall(p.x - a, p.x + a, p.z - b, p.z + b, high); }
    }
    let [x0, x1, z0, z1] = square(FOOT, TOP, FLIGHT[0], FLIGHT[1]);
    let (from, to) = (h.at(FOOT, 0.0), h.at(TOP, 0.0));
    let across = h.turn % 2 == 0;
    // the ramp is written from west to east or from north to south, whichever way it climbs
    let rises = if across { to[0] > from[0] } else { to[1] > from[1] };
    let flight = Deck { x0, x1, z0, z1, h0: if rises { y } else { y + UP }, h1: if rises { y + UP } else { y }, across };
    let mid = (FLIGHT[0] + FLIGHT[1]) * 0.5;
    let at = |u: f32, v: f32, up: f32| { let q = h.at(u, v); v3(q[0], y + up, q[1]) };
    let nook = -(HOUSE[0] - THICK) + 0.70;
    let mut parts = vec![[0.0; 4], square(-HOUSE[0], FOOT, FLIGHT[0], FLIGHT[1]), square(FOOT, TOP, FLIGHT[0], FLIGHT[1]), square(TOP, 2.53, FLIGHT[0], FLIGHT[1]), square(2.53, 3.95, FLIGHT[0], rf)];
    parts.extend(CHAMBERS.iter().map(|r| square(r[0], r[1], r[2], r[3])));
    let mut doors = vec![
        (0, 1, at(nook, FLIGHT[1] + 0.8, 0.0), at(nook, mid, 0.0)),
        (1, 2, at(nook, mid, 0.0), at(FOOT + 0.7, mid, 0.4)),
        (2, 3, at(TOP - 0.5, mid, UP - 0.3), at(TOP + 0.6, mid, UP)),
        (3, 4, at(2.0, mid, UP), at(3.24, mid, UP)),
        (3, 5, at(DOORS[0][0], mid + 0.2, UP), at(DOORS[0][0], DOORS[0][1] + 0.7, UP)),
    ];
    doors.extend((1..4).map(|n| (4, 5 + n, at(3.24, DOORS[n][1], UP), at(DOORS[n][0] + 0.7, DOORS[n][1], UP))));
    Loft { area: [h.x, h.z, h.half()[0] + JUT, h.half()[1] + JUT], low: y, high: y + UP, tall: TALL, flight, hole: square(HOLE, TOP, FLIGHT[0], FLIGHT[1]), parts, doors, walls }
}
/// What one bumps into of a piece of furniture: half of it each way, and how high it is.
fn bulk(p: &Piece) -> Option<(f32, f32, f32)> {
    let f = p.def();
    if f.flat || f.hang || f.small || f.on_wall >= 0.0 || matches!(f.id, "stool" | "chair") { return None; }
    let (sin, cos) = (p.r.sin().abs(), p.r.cos().abs());
    Some((f.size[0] * cos + f.size[1] * sin, f.size[0] * sin + f.size[1] * cos, if f.top > 0.0 { f.top } else { 1.2 }))
}
/// What they put into the world besides themselves.
pub(super) struct Things<'a> {
    pub signs: &'a mut Vec<(String, String, [f32; 6])>,
    pub lamps: &'a mut Vec<Lamp>,
    pub fires: &'a mut Vec<Fire>,
    pub chimneys: &'a mut Vec<Vec3>,
    pub spots: &'a mut HashMap<String, Spot>,
}
pub(super) fn build(solids: &mut Solids, to: Things) -> Vec<Still> {
    let Things { signs, lamps, fires, chimneys, spots } = to;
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
        let up = EAVES + 1.0;
        wall(-w, w, -d, -d + THICK, up);
        wall(-w, -w + THICK, -d + THICK, d - THICK, up);
        wall(w - THICK, w, -d + THICK, d - THICK, up);
        wall(-w, -DOOR[0], d - THICK, d, up);
        wall(DOOR[0], w, d - THICK, d, up);
        wall(-w - 0.86, -w, HEARTH - 0.74, HEARTH + 0.74, EAVES + 4.0);
        // along the stairs, as high as the rail there, and what closes them at the upper end
        for i in 0..6 {
            let u = |i: i32| FOOT + (TOP - FOOT) * i as f32 / 6.0;
            wall(u(i), u(i + 1), FLIGHT[1] - 0.06, FLIGHT[1], (UP * (i as f32 + 0.5) / 6.0 + 0.98).min(LOW));
        }
        wall(TOP, TOP + 0.10, FLIGHT[0], FLIGHT[1], LOW);
        for p in inside(h).filter(|p| p.y < UP - 0.01) {
            if let Some((a, b, high)) = bulk(&p) { wall(p.x - a, p.x + a, p.z - b, p.z + b, high); }
        }
        solids.raise(above(h, y));
        let [a, b] = h.half();
        solids.pave(Slab { x: h.x, z: h.z, a: a + 0.3, b: b + 0.3, side: v3(1., 0., 0.), round: false });
        solids.deck(Deck { x0: h.x - a - 0.18, x1: h.x + a + 0.18, z0: h.z - b - 0.18, z1: h.z + b + 0.18, h0: y, h1: y, across: false });
        // the flags before the door go down a little at a time
        for i in 0..3 {
            let p = put(v3(0., -0.04 - i as f32 * 0.075, d + 0.52 + i as f32 * 0.52));
            let (a, b) = if h.turn % 2 == 0 { (1.7, 0.27) } else { (0.27, 1.7) };
            solids.deck(Deck { x0: p.x - a, x1: p.x + a, z0: p.z - b, z1: p.z + b, h0: p.y, h1: p.y, across: false });
            solids.pave(Slab { x: p.x, z: p.z, a, b, side: v3(1., 0., 0.), round: false });
        }
        for q in way_out(h) {
            let p = put(q);
            let (a, b) = if h.turn % 2 == 0 { (1.42, 0.3) } else { (0.3, 1.42) };
            solids.pave(Slab { x: p.x, z: p.z, a, b, side: v3(1., 0., 0.), round: false });
        }
        // a lamp shines in its own room only
        let within = |p: Vec3| {
            let q = put(p);
            let r = if p.y < UP { [-w + THICK, w - THICK, -d + THICK, d - THICK] } else {
                CHAMBERS.iter().copied().find(|r| p.x > r[0] && p.x < r[1] && p.z > r[2] && p.z < r[3]).unwrap_or(if p.x > 2.53 { [2.53, 3.95, FLIGHT[0], FRONT - THIN] } else { [HOLE, 3.95, FLIGHT[0], FLIGHT[1]] })
            };
            let (a, e) = (h.at(r[0], r[2]), h.at(r[1], r[3]));
            // the widths are told in quarters of a metre, and the light ends within the walls and not on their very face
            let side = |i: usize| {
                let w = (a[i] - e[i]).abs();
                let full = ((w + 0.1) * 4.0).ceil() * 0.25;
                (a[i].min(e[i]) - (full - w) * 0.5, full + 0.01)
            };
            let ((x, wide), (z, deep)) = (side(0), side(1));
            Lamp { pos: q, street: false, room: [x, z, wide, deep, if p.y < UP { LOW } else { EAVES } - p.y] }
        };
        for p in inside(h) {
            let f = p.def();
            if f.hang || f.id == "sconce" { lamps.push(within(v3(p.x, p.y + f.lamp, p.z))); }
            if f.id == "hearth" {
                fires.push(Fire { pos: put(v3(p.x + 0.12, p.y + 0.40, p.z)), size: 0.34, hearth: true, village: false, camp: String::new() });
                lamps.push(within(v3(p.x + 0.7, p.y + 0.9, p.z)));
            }
        }
        // two lanterns by the door
        for k in [-1.0f32, 1.0] {
            lamps.push(Lamp::out(put(v3(k * 2.0, 2.16, d + 0.62))));
        }
        let board = put(v3(0., UP + 0.36, FRONT + 0.10));
        let what = match h.what { Use::Inn => "Food, drink and rooms", Use::Guild => "Contracts and rewards", Use::Merchants => "Goods bought from every trade" };
        signs.push((h.name.into(), what.into(), [board.x, board.y, board.z, h.yaw(), 3.6, 0.82]));
        chimneys.push(put(v3(-WIDE - 0.24, s.roof()[0][1] + EAVES + 0.9, HEARTH)));
        if h.inn() {
            for (p, yaw) in stools() {
                spots.insert(format!("inn.seats.{seats}"), Spot { pos: put(p), yaw: yaw + h.yaw(), r: 0.0 });
                seats += 1;
            }
        }
        if gl::is_blind() { continue; }
        let whole = Mat4::trs(v3(h.x, y, h.z), turn, Vec3::ONE);
        let mut b = Builder::new();
        b.push(whole);
        let one = shell(&s, h);
        b.append(&one.verts, &one.idx);
        for k in [-1.0f32, 1.0] {
            let p = v3(k * 2.0, 2.16, d + 0.34);
            let c = if s.timber() { hex(0x3f3a44) } else { s.ridge };
            b.next().bar(p + v3(0., 0.42, -0.36), p + v3(0., 0.42, 0.04), 0.03, 0.025, 6, c, mat::METAL);
            b.next().bar(p + v3(0., 0.42, 0.), p + v3(0., 0.24, 0.), 0.012, 0.012, 5, c, mat::METAL);
            b.next().lathe(p, &[(0., -0.24), (0.13, -0.21), (0.13, -0.17)], 6, c, mat::METAL);
            b.next().lathe(p, &[(0.11, -0.17), (0.14, 0.12)], 6, hex(0xffd27a), mat::LAMP);
            b.next().lathe(p, &[(0.17, 0.12), (0.15, 0.17), (0., 0.27)], 6, c, mat::METAL);
        }
        b.pop();
        out.push(Still::new(b, 260., true));
        let mut b = Builder::new();
        b.push(whole);
        let one = room(&s, h);
        b.append(&one.verts, &one.idx);
        b.pop();
        out.push(Still::new(b, 46., true));
    }
    out
}

#[cfg(test)]
mod told {
    use super::*;
    /// One walks in from the street, up to the desk and to whatever is offered, and finds the floor where it is drawn.
    #[test]
    fn one_can_walk_into_all_of_them() {
        gl::blind();
        let f = crate::ui::fonts();
        let w = Built::new(&f[2], &f[0], &mut |_| {});
        let mut wrong = Vec::new();
        for h in &HOUSES {
            let y = floor(h);
            let free = |u: f32, v: f32| {
                let p = h.at(u, v);
                !w.solids.shut(v3(p[0], y, p[1]), 0.34)
            };
            for k in 0..=26 {
                let v = HOUSE[1] + 3.6 - k as f32 * 0.25;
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
            assert!(near(0.0, -0.9, 0.3) && near(CLERK[0], CLERK[1], 0.3), "{} in {}: nobody gets to the desk or behind it", h.name, h.town);
            assert!(near(-7.75, -4.8, 0.3) && near(FOOT + 0.4, -4.8, 0.3), "{} in {}: nobody gets to the stairs", h.name, h.town);
            if h.inn() {
                for (p, _) in stools() { assert!(near(p.x, p.z, 0.8), "{}: nobody gets to the stool at {p:?}", h.name); }
            } else if h.what == Use::Guild {
                assert!(near(-7.6, 3.9, 1.0), "{}: nobody gets to the board", h.town);
            }
            // nothing stands in anything else, on either floor
            let l: Vec<(Piece, (f32, f32, f32))> = inside(h).filter_map(|p| bulk(&p).map(|b| (p, b))).collect();
            for (i, (p, a)) in l.iter().enumerate() {
                let r = if p.y >= UP - 0.01 { [-WIDE + THIN, WIDE - THIN, -BACK + THICK, FRONT - THIN] } else { [-HOUSE[0] + THICK, HOUSE[0] - THICK, -BACK + THICK, HOUSE[1] - THICK] };
                if !(p.x - a.0 > r[0] - 0.06 && p.x + a.0 < r[1] + 0.06 && p.z - a.1 > r[2] - 0.06 && p.z + a.1 < r[3] + 0.06) { wrong.push(format!("{} in {}: a {} goes through the wall at {} {}", h.name, h.town, p.def().id, p.x, p.z)); }
                for (q, b) in &l[..i] {
                    let gap = ((p.x - q.x).abs() - a.0 - b.0).max((p.z - q.z).abs() - a.1 - b.1);
                    if !((p.y - q.y).abs() > 0.5 || gap > -0.12) { wrong.push(format!("{} in {}: a {} stands {:.2} m into a {} at {} {}", h.name, h.town, p.def().id, -gap, q.def().id, p.x, p.z)); }
                }
                if p.y >= UP - 0.01 {
                    let deep = CHAMBERS.iter().map(|r| (p.x - a.0 - r[0]).min(r[1] - p.x - a.0).min(p.z - a.1 - r[2]).min(r[3] - p.z - a.1)).fold(f32::MIN, f32::max);
                    let hall = p.x > 2.5 && p.x < 3.96 || p.z < FLIGHT[1];
                    if !(deep > -0.06 || hall) { wrong.push(format!("{} in {}: a {} goes through a wall upstairs at {} {}", h.name, h.town, p.def().id, p.x, p.z)); }
                }
            }
            let p = h.at(0.0, 0.0);
            assert_eq!(w.solids.height(p[0], p[1]), y);
            assert_eq!(w.solids.footing(v3(p[0], y + UP, p[1])), y + UP);
            assert!(indoors(p[0], p[1]).is_some());
            let q = h.at(0.0, HOUSE[1] + 3.2);
            assert!((w.solids.height(q[0], q[1]) - y).abs() < 1.1, "{} in {}: {} m from the ground to the floor", h.name, h.town, y - w.solids.height(q[0], q[1]));
        }
        wrong.sort();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        assert_eq!(w.row("inn.seats").len(), 24 * HOUSES.iter().filter(|h| h.inn()).count());
    }
}
