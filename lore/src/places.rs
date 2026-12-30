//! Where things lie on the continent, as far as one has to know it to say who is where.

/// Edges of the capital: west, east, north, south, and the back wall of the castle.
pub struct City {
    pub x0: f32,
    pub x1: f32,
    pub z0: f32,
    pub z1: f32,
    pub back: f32,
    pub h: f32,
}
pub const CITY: City = City { x0: -150., x1: 150., z0: -150., z1: 158., back: -268., h: 1.2 };
/// Round places: x, z, radius.
pub const PLAZA: [f32; 3] = [0., 10., 19.];
pub const ARENA: [f32; 3] = [-33., 81., 15.];
/// Square places: x, z, half width, half depth.
pub const YARD: [f32; 4] = [31., 80., 17., 15.];
/// The training yards: the capital's, and then one for each city in the order of `SEATS`.
pub const YARDS: [[f32; 4]; 10] = [
    YARD,
    [1015., -555., 10.5, 9.],
    [1025., 830., 9., 8.],
    [1526., -66., 10.5, 9.],
    [-538., -1216., 10.5, 9.],
    [-1076., 289., 10.5, 9.],
    [-514., 904., 10.5, 9.],
    [320., 777., 10.5, 9.],
    [980., -1281., 10.5, 9.],
    [-1593., 1606., 9., 8.],
];
/// Which yard a point lies in, or no further than so many metres from.
pub fn yard_at(x: f32, z: f32, m: f32) -> Option<usize> {
    YARDS.iter().position(|y| (x - y[0]).abs() < y[2] + m && (z - y[1]).abs() < y[3] + m)
}
pub const STABLE: [f32; 4] = [76., 24., 11., 8.];
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Realm {
    Empire,
    Elf,
    Beast,
    Human,
    Dwarf,
}
#[derive(Clone, Copy)]
pub struct Hill {
    pub x: f64,
    pub z: f64,
    pub h: f64,
    pub flat: f64,
    pub slope: f64,
}
pub struct Seat {
    pub name: &'static str,
    pub realm: Realm,
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub core: f64,
}
pub struct Stop {
    pub name: &'static str,
    pub realm: Realm,
    pub x: f64,
    pub z: f64,
}
pub struct Camp {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub boss: &'static str,
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub count: usize,
}
/// A building one can walk into. `turn` counts quarter turns: 0 opens south, 1 east, 2 north, 3 west.
pub struct Hall {
    pub id: &'static str,
    pub name: &'static str,
    pub sub: &'static str,
    pub x: f32,
    pub z: f32,
    pub w: f32,
    pub d: f32,
    pub h: f32,
    pub up: f32,
    pub turn: u8,
    pub roof: u32,
    pub wall: u32,
}
impl Hall {
    /// Half width and half depth as they lie on the map.
    pub fn half(&self) -> (f32, f32) {
        if self.turn % 2 == 1 {
            (self.d * 0.5, self.w * 0.5)
        } else {
            (self.w * 0.5, self.d * 0.5)
        }
    }
    pub fn yaw(&self) -> f32 {
        self.turn as f32 * std::f32::consts::FRAC_PI_2
    }
}
/// The food stalls of the towns that have no market, in the order of `SEATS`: their name, where the middle of the table is
/// and which way it faces. Khazrun has the Copper Kettle.
pub const LARDERS: [(&str, f32, f32, f32); 8] = {
    use std::f32::consts::{FRAC_PI_2, PI};
    [
        ("The Dew Table", 1041., -547.5, FRAC_PI_2),
        ("The Big Pan", 1049., 792.5, -FRAC_PI_2),
        ("The Last Loaf", 1566.5, 40., PI),
        ("The Warm Ladle", -619., -1205.5, FRAC_PI_2),
        ("The Full Goose", -1139., 263.5, -FRAC_PI_2),
        ("The Barley Sack", -567., 983.5, FRAC_PI_2),
        ("The Midnight Snack", 401., 751.5, -FRAC_PI_2),
        ("The Salt Basket", 1039., -1270.5, FRAC_PI_2),
    ]
};
/// The names under which the shops of each large town keep their books, in the order of `SEATS`.
pub const SHOPS_OF: [&str; 9] = ["elf", "beast", "human", "wintermere", "goosegate", "barley-cross", "whitby-hollow", "lunareth", "dwarf"];
pub fn in_city(x: f32, z: f32, m: f32) -> bool {
    x > CITY.x0 - m && x < CITY.x1 + m && z > CITY.back - m && z < CITY.z1 + m
}

/// What one of the large houses in the towns is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Use {
    Guild,
    Merchants,
    Inn,
}
/// A large house in a town: the Adventure Guild's, the Merchant Guild's or an inn. `turn` counts quarter turns, as in `Hall`:
/// 0 opens south, 1 east, 2 north, 3 west. All of them are built to the same plan, with two floors.
///
/// A place in one of them is told from its middle, as `House::at` has it: `u` to the right for somebody who comes in, and
/// `v` towards the door.
pub struct House {
    pub name: &'static str,
    pub town: &'static str,
    pub realm: Realm,
    pub what: Use,
    pub x: f32,
    pub z: f32,
    pub turn: u8,
}
/// Half the width and half the depth of the ground floor, to the outside of the walls.
pub const HOUSE: [f32; 2] = [8.8, 6.1];
/// The upper floor reaches out so far over the street and to both sides.
pub const JUT: f32 = 0.45;
/// How thick the walls are, on the ground and above.
pub const THICK: f32 = 0.36;
pub const THIN: f32 = 0.24;
/// The stairs run along the back wall: from here to there, and between those two lines.
pub const FOOT: f32 = -7.05;
pub const TREADS: u32 = 21;
pub const TREAD: f32 = 0.28;
pub const TOP: f32 = FOOT + TREADS as f32 * TREAD;
pub const FLIGHT: [f32; 2] = [-HOUSE[1] + THICK, -3.9];
/// How high the upper floor is above the lower one, and from each of them to its ceiling.
pub const UP: f32 = TREADS as f32 * 0.18;
pub const LOW: f32 = 3.46;
pub const TALL: f32 = 3.1;
/// The hole in the floor above the stairs begins here.
pub const HOLE: f32 = -5.0;
const RIGHT: f32 = HOUSE[0] + JUT - THIN;
const FRONT: f32 = HOUSE[1] + JUT - THIN;
/// How thick the walls between the rooms are.
pub const SLIM: f32 = 0.14;
/// The rooms of the upper floor, to the inside of their walls: from and to in `u`, and from and to in `v`. The first is as large
/// as a whole inn used to be.
pub const ROOMS: [[f32; 4]; 4] = {
    let deep = (FRONT - FLIGHT[0] - 2.0 * SLIM) / 3.0;
    [
        [-RIGHT, 2.39, FLIGHT[1] + SLIM, FRONT],
        [4.09, RIGHT, FLIGHT[0], FLIGHT[0] + deep],
        [4.09, RIGHT, FLIGHT[0] + deep + SLIM, FLIGHT[0] + 2.0 * deep + SLIM],
        [4.09, RIGHT, FRONT - deep, FRONT],
    ]
};
/// Half the width of a door up there, and the middle of each: in the wall along `v` for the first, and along `u` for the others.
pub const LEAF: f32 = 0.52;
pub const DOORS: [[f32; 2]; 4] = [[0.6, FLIGHT[1] + SLIM * 0.5], [4.02, -3.3], [4.02, 0.3], [4.02, 4.35]];
/// Where the beds of an inn stand, and in which room. Two in each.
pub const BEDS: [(usize, f32, f32); 8] = [(0, -7.7, 2.6), (0, -7.7, 5.1), (1, 7.76, -4.86), (1, 7.76, -2.6), (2, 7.76, -0.75), (2, 7.76, 1.35), (3, 7.76, 3.3), (3, 7.76, 5.42)];
/// What a night in each room costs, and in the guest tent at Cinderhollow.
pub const RENT: [u32; 4] = [120, 40, 40, 40];
pub const TENT: ([f32; 2], u32) = ([-435., 123.], 40);
/// The name under which the world remembers how long a room is let: `room.3-1.t` for the second room of the fourth house.
pub fn room_key(house: usize, room: usize) -> String {
    format!("room.{house}-{room}")
}
/// Where one stands at the desk, and where whoever sits behind it is.
pub const DESK: [f32; 2] = [0.0, -0.9];
pub const CLERK: [f32; 2] = [0.0, -2.9];
/// The same for the master of a guild, upstairs in the large room, and the way they look: towards the door.
pub const AUDIENCE: [f32; 2] = [-3.3, 1.7];
pub const MASTER: [f32; 2] = [-3.3, 4.3];
/// The room of the guildmaster of Lightholm.
pub const OFFICE: [f32; 2] = [2660., 0.];
use Realm::{Beast, Dwarf, Elf, Empire, Human};
use Use::{Guild, Inn, Merchants};
const fn house(town: &'static str, realm: Realm, what: Use, name: &'static str, x: f32, z: f32, turn: u8) -> House {
    House { name, town, realm, what, x, z, turn }
}
/// Their order never changes, and new ones come last: that is how somebody's room is known. Lightholm has the old house of the
/// Guild.
pub static HOUSES: [House; 29] = [
    house("Sylvanor", Elf, Guild, "Adventure Guild", 1060., -506., 3),
    house("Sylvanor", Elf, Inn, "The Silver Bough", 1040., -507., 1),
    house("Lunareth", Elf, Guild, "Adventure Guild", 1060., -1222., 2),
    house("Lunareth", Elf, Inn, "The Quiet Tide", 1036., -1222., 2),
    house("Khazrun", Dwarf, Guild, "Adventure Guild", -1560., 1603., 3),
    house("Khazrun", Dwarf, Inn, "The Warm Anvil", -1560., 1537., 3),
    house("Lightholm", Empire, Inn, "The Sleeping Griffin", 33., 21.2, 2),
    house("Lightholm", Empire, Merchants, "Merchant Guild", -25., -22., 2),
    house("Sylvanor", Elf, Merchants, "Merchant Guild", 1036., -477., 2),
    house("Thornfang", Beast, Guild, "Adventure Guild", 1019., 771., 2),
    house("Thornfang", Beast, Inn, "The Painted Tusk", 1061., 771., 2),
    house("Thornfang", Beast, Merchants, "Merchant Guild", 1030., 860., 1),
    house("Lastlight Keep", Human, Guild, "Adventure Guild", 1548., 53., 0),
    house("Lastlight Keep", Human, Inn, "The Lamp in the Window", 1583., 42., 1),
    house("Lastlight Keep", Human, Merchants, "Merchant Guild", 1537.8, 17., 3),
    house("Wintermere", Empire, Guild, "Adventure Guild", -622., -1154., 2),
    house("Wintermere", Empire, Inn, "The Frozen Kettle", -654., -1186., 1),
    house("Wintermere", Empire, Merchants, "Merchant Guild", -654., -1210., 1),
    house("Goosegate", Empire, Guild, "Adventure Guild", -1160., 315., 2),
    house("Goosegate", Empire, Inn, "The Down Pillow", -1192., 283., 1),
    house("Goosegate", Empire, Merchants, "Merchant Guild", -1192., 259., 1),
    house("Barley Cross", Empire, Guild, "Adventure Guild", -570., 1035., 2),
    house("Barley Cross", Empire, Inn, "The Third Sheaf", -602., 979., 1),
    house("Barley Cross", Empire, Merchants, "Merchant Guild", -514., 1003., 3),
    house("Whitby Hollow", Empire, Guild, "Adventure Guild", 380., 803., 2),
    house("Whitby Hollow", Empire, Inn, "The Salt and Candle", 348., 771., 1),
    house("Whitby Hollow", Empire, Merchants, "Merchant Guild", 348., 747., 1),
    house("Lunareth", Elf, Merchants, "Merchant Guild", 1007., -1251., 1),
    house("Khazrun", Dwarf, Merchants, "Merchant Guild", -1560., 1638., 3),
];
/// How many people work in them or sit there, besides those who were there from the beginning.
pub const STAFF: usize = 53;
impl House {
    pub fn inn(&self) -> bool {
        self.what == Inn
    }
    pub fn yaw(&self) -> f32 {
        self.turn as f32 * std::f32::consts::FRAC_PI_2
    }
    /// A place in it: so far to the right of the middle, for somebody who comes in, and so far towards the door.
    pub fn at(&self, u: f32, v: f32) -> [f32; 2] {
        match self.turn % 4 {
            0 => [self.x + u, self.z + v],
            1 => [self.x + v, self.z - u],
            2 => [self.x - u, self.z - v],
            _ => [self.x - v, self.z + u],
        }
    }
    /// The other way round: where a point on the map is, seen from its middle.
    pub fn seen(&self, x: f32, z: f32) -> [f32; 2] {
        let (x, z) = (x - self.x, z - self.z);
        match self.turn % 4 {
            0 => [x, z],
            1 => [-z, x],
            2 => [-x, -z],
            _ => [z, -x],
        }
    }
    /// Half of it along `x` and along `z`.
    pub fn half(&self) -> [f32; 2] {
        if self.turn % 2 == 0 { HOUSE } else { [HOUSE[1], HOUSE[0]] }
    }
    pub fn has(&self, x: f32, z: f32, m: f32) -> bool {
        let [a, b] = self.half();
        (x - self.x).abs() < a + m && (z - self.z).abs() < b + m
    }
    /// Whether somebody is in one of the rooms upstairs, going by where they are on the map.
    pub fn in_room(&self, n: usize, x: f32, z: f32, m: f32) -> bool {
        let [u, v] = self.seen(x, z);
        ROOMS.get(n).is_some_and(|r| u > r[0] - m && u < r[1] + m && v > r[2] - m && v < r[3] + m)
    }
}
/// The one of those houses that a point lies in, inside of its walls.
pub fn house_at(x: f32, z: f32) -> Option<&'static House> {
    HOUSES.iter().find(|h| h.has(x, z, -0.2))
}
/// Which one of them it is.
pub fn number_of(h: &House) -> usize {
    HOUSES.iter().position(|q| std::ptr::eq(q, h)).unwrap_or(0)
}
/// Which room somebody is in who stands by one of the beds that can be rented there.
pub fn by_a_bed(x: f32, z: f32) -> Option<(&'static House, usize)> {
    HOUSES.iter().filter(|h| h.inn()).find_map(|h| BEDS.iter().find(|b| {
        let p = h.at(b.1, b.2);
        (p[0] - x).hypot(p[1] - z) < 2.3 && h.in_room(b.0, x, z, 0.1)
    }).map(|b| (h, b.0)))
}

/// Where the Guild is met outside of the capital: at the desk in a house of its own, or at a table. The server goes by
/// them too. The first of a people is where they are sent.
pub const BRANCHES: [(&str, &str, f32, f32); 10] = {
    const fn desk(people: &'static str, i: usize) -> (&'static str, &'static str, f32, f32) {
        let h = &HOUSES[i];
        // so far in from the middle, towards the door
        let (x, z) = match h.turn { 0 => (h.x, h.z + DESK[1]), 1 => (h.x + DESK[1], h.z), 2 => (h.x, h.z - DESK[1]), _ => (h.x - DESK[1], h.z) };
        (people, h.town, x, z)
    }
    [desk("elf", 0), desk("elf", 2), desk("beast", 9), desk("dwarf", 4), ("orc", "Cinderhollow", -419., 105.),
        desk("", 12), desk("", 15), desk("", 18), desk("", 21), desk("", 24)]
};

pub fn home_branch(people: &str) -> Option<(&'static str, f32, f32)> {
    let race = if people == "demon" { "orc" } else { people };
    BRANCHES.iter().find(|b| b.0 == race).map(|b| (b.1, b.2, b.3))
}

#[cfg(test)]
mod told {
    use super::*;
    #[test]
    fn every_town_has_its_houses() {
        for h in HOUSES.iter().filter(|h| h.what == Guild) {
            let p = h.at(DESK[0], DESK[1]);
            assert!(BRANCHES.iter().any(|b| b.1 == h.town && (b.2 - p[0]).hypot(b.3 - p[1]) < 0.01), "{}: the desk should be at {p:?}", h.town);
        }
        for h in &HOUSES {
            assert!(house_at(h.x, h.z).is_some_and(|o| std::ptr::eq(o, h)));
            if h.town != "Lightholm" {
                let seat = crate::lands::SEATS.iter().find(|s| s.name == h.town).unwrap();
                assert!(seat.realm == h.realm && (h.x - seat.x as f32).hypot(h.z - seat.z as f32) < seat.r as f32);
            }
            for (u, v) in [(1.0, 2.0), (-3.0, 0.5)] {
                let p = h.at(u, v);
                let q = h.seen(p[0], p[1]);
                assert!((q[0] - u).abs() + (q[1] - v).abs() < 1e-3);
            }
        }
        for town in crate::lands::SEATS.iter().map(|s| s.name).chain(["Lightholm"]) {
            for what in [Guild, Inn, Merchants] {
                let n = HOUSES.iter().filter(|h| h.town == town && h.what == what).count();
                assert_eq!(n, (town != "Lightholm" || what != Guild) as usize, "{what:?} in {town}");
            }
        }
    }
    #[test]
    fn there_are_two_beds_in_every_room() {
        for (n, r) in ROOMS.iter().enumerate() {
            assert!(r[1] - r[0] > 3.5 && r[3] - r[2] > 3.5);
            assert_eq!(BEDS.iter().filter(|b| b.0 == n && b.1 > r[0] && b.1 < r[1] && b.2 > r[2] && b.2 < r[3]).count(), 2);
        }
        // the large one is as large as a whole inn was
        assert!((ROOMS[0][1] - ROOMS[0][0]) * (ROOMS[0][3] - ROOMS[0][2]) > 11.3 * 9.8);
        for h in HOUSES.iter().filter(|h| h.inn()) {
            for b in &BEDS {
                let p = h.at(b.1, b.2);
                assert!(by_a_bed(p[0], p[1]).is_some_and(|q| std::ptr::eq(q.0, h) && q.1 == b.0));
            }
        }
    }
}
