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

/// A house of the Adventure Guild or an inn, in a town whose own houses have none. `turn` counts quarter turns, as in
/// `Hall`: 0 opens south, 1 east, 2 north, 3 west. All of them have the same size.
pub struct House {
    pub name: &'static str,
    pub town: &'static str,
    pub realm: Realm,
    /// Otherwise it belongs to the Guild.
    pub inn: bool,
    pub x: f32,
    pub z: f32,
    pub turn: u8,
}
/// Half the width and half the depth of them, to the outside of the walls.
pub const HOUSE: [f32; 2] = [6.0, 5.25];
pub static HOUSES: [House; 6] = [
    House { name: "Adventure Guild", town: "Sylvanor", realm: Realm::Elf, inn: false, x: 1061.2, z: -499., turn: 3 },
    House { name: "The Silver Bough", town: "Sylvanor", realm: Realm::Elf, inn: true, x: 1038.8, z: -499., turn: 1 },
    House { name: "Adventure Guild", town: "Lunareth", realm: Realm::Elf, inn: false, x: 1058.2, z: -1221., turn: 3 },
    House { name: "The Quiet Tide", town: "Lunareth", realm: Realm::Elf, inn: true, x: 1037.8, z: -1221., turn: 1 },
    House { name: "Adventure Guild", town: "Khazrun", realm: Realm::Dwarf, inn: false, x: -1558.6, z: 1608., turn: 3 },
    House { name: "The Warm Anvil", town: "Khazrun", realm: Realm::Dwarf, inn: true, x: -1558.6, z: 1532., turn: 3 },
];
/// Where the beds of those inns stand, as `House::at` has it.
pub const BEDS: [[f32; 2]; 3] = [[4.35, -3.95], [4.35, -1.75], [4.35, 3.95]];
impl House {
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
    /// Half of it along `x` and along `z`.
    pub fn half(&self) -> [f32; 2] {
        if self.turn % 2 == 0 { HOUSE } else { [HOUSE[1], HOUSE[0]] }
    }
    pub fn has(&self, x: f32, z: f32, m: f32) -> bool {
        let [a, b] = self.half();
        (x - self.x).abs() < a + m && (z - self.z).abs() < b + m
    }
}
/// The one of those houses that a point lies in, inside of its walls.
pub fn house_at(x: f32, z: f32) -> Option<&'static House> {
    HOUSES.iter().find(|h| h.has(x, z, -0.2))
}
/// Whether somebody stands by a bed that can be rented there.
pub fn by_a_bed(x: f32, z: f32) -> Option<&'static House> {
    HOUSES.iter().filter(|h| h.inn).find(|h| BEDS.iter().any(|b| {
        let p = h.at(b[0], b[1]);
        (p[0] - x).hypot(p[1] - z) < 2.3
    }))
}

/// Where the Guild is met outside of the capital: at a board, or at the desk in a house of its own. The server goes by
/// them too. The first of a people is where they are sent.
pub const BRANCHES: [(&str, &str, f32, f32); 5] = [
    ("elf", "Sylvanor", 1062.1, -499.),
    ("elf", "Lunareth", 1059.1, -1221.),
    ("beast", "Thornfang", 1033., 807.),
    ("dwarf", "Khazrun", -1557.7, 1608.),
    ("orc", "Cinderhollow", -419., 105.),
];

pub fn home_branch(people: &str) -> Option<(&'static str, f32, f32)> {
    let race = if people == "demon" { "orc" } else { people };
    BRANCHES.iter().find(|b| b.0 == race).map(|b| (b.1, b.2, b.3))
}

#[cfg(test)]
mod told {
    use super::*;
    #[test]
    fn the_guild_has_its_desk_in_every_house_of_its_own() {
        for h in HOUSES.iter().filter(|h| !h.inn) {
            let p = h.at(0.0, -0.9);
            assert!(BRANCHES.iter().any(|b| b.1 == h.town && (b.2 - p[0]).hypot(b.3 - p[1]) < 0.01), "{}: the desk should be at {p:?}", h.town);
        }
        for h in &HOUSES {
            assert!(house_at(h.x, h.z).is_some_and(|o| o.town == h.town && o.inn == h.inn));
            let seat = crate::lands::SEATS.iter().find(|s| s.name == h.town).unwrap();
            assert!(seat.realm == h.realm && (h.x - seat.x as f32).hypot(h.z - seat.z as f32) < seat.r as f32);
        }
    }
}
