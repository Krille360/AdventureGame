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
pub const MARKET: [f32; 3] = [-82., -19., 11.];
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
pub const GAOL: [f32; 4] = [34., -62., 7., 6.];
pub const CHAPEL: [f32; 4] = [82., -19., 9., 14.];
pub const PARK: [f32; 4] = [-82., 34., 17., 15.];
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

/// Branch boards in the starting settlements. Also used by the server.
pub const BRANCHES: [(&str, &str, f32, f32); 4] = [
    ("elf", "Sylvanor", 1042., -533.),
    ("beast", "Thornfang", 1033., 807.),
    ("dwarf", "Khazrun", -1581., 1581.),
    ("orc", "Cinderhollow", -419., 105.),
];

pub fn home_branch(people: &str) -> Option<(&'static str, f32, f32)> {
    let race = if people == "demon" { "orc" } else { people };
    BRANCHES.iter().find(|b| b.0 == race).map(|b| (b.1, b.2, b.3))
}
