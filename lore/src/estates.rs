//! What players build for themselves, out in the country: houses, palisades, gates, wells and lanterns. It goes by the same
//! books and the same strokes as what the villagers build (`sites`), and each has a number of its own after all of theirs.
//! In the world's books it is `own.17.x`, `z` and `r` (what it is and which way it looks), `own.17.by` says whose it is and
//! `own.17.name` which family lives there, and only the server writes any of it.
//!
//! Where houses of two families stand together a town begins, and gets its name (`names`): `town.2.x`, `z`, `n` and `.name`.
//! Three towns that are not far from each other are a land: `land.2.name`.

use crate::books::Books;
use crate::data::LAIRS;
use crate::lands::{CAMPS, PEAKS, SEATS, SHRINES, STOPS};
use crate::names::{self, Lie};
use crate::places::in_city;
use crate::sites::{self, Kind, Site, JOBS, PLOT};
use std::collections::BTreeMap;
use std::sync::RwLock;

/// So many there can be in a world, so many of them somebody's, and so many that are not finished yet.
pub const MOST: usize = 400;
pub const EACH: usize = 40;
pub const OPEN: usize = 4;
/// All there is to a thing one can build: what it is called, what it is good for, and half of the room it takes.
pub struct Wares {
    pub kind: Kind,
    pub id: &'static str,
    pub name: &'static str,
    pub what: &'static str,
    pub half: [f32; 2],
}
pub const ALL: [Wares; 5] = [
    Wares { kind: Kind::House, id: "house", name: "House", what: "A home with your family’s name on it. You can rest there. Where two families live side by side, a town begins.", half: PLOT },
    Wares { kind: Kind::Fence, id: "palisade", name: "Palisade", what: "Five metres of stakes. Set the next one at its end and it fits.", half: [2.4, 0.42] },
    Wares { kind: Kind::Gate, id: "gate", name: "Gate", what: "A way through the palisade, with a lantern on each post.", half: [2.4, 0.55] },
    Wares { kind: Kind::Well, id: "well", name: "Well", what: "Clean water, for whoever comes by.", half: [1.5, 1.5] },
    Wares { kind: Kind::Lantern, id: "lantern", name: "Lantern post", what: "Lights when it grows dark.", half: [0.45, 0.45] },
];
pub fn wares(k: Kind) -> &'static Wares {
    ALL.iter().find(|w| w.kind == k).unwrap_or(&ALL[0])
}
pub fn half(k: Kind) -> [f32; 2] {
    wares(k).half
}

/// Where they stand. Whoever draws, digs or walks there asks for it by number, and it is written down here once whenever the
/// world's books say something new.
static OWN: RwLock<BTreeMap<usize, (Kind, Site)>> = RwLock::new(BTreeMap::new());
pub fn own(n: usize) -> (Kind, Site) {
    OWN.read().unwrap().get(&n).copied().unwrap_or((Kind::Lantern, Site { place: NOWHERE, x: 0.0, z: 0.0, turn: 0 }))
}
pub fn put(n: usize, what: Option<(Kind, Site)>) {
    let mut l = OWN.write().unwrap();
    match what {
        Some(w) => l.insert(n, w),
        None => l.remove(&n),
    };
}
/// Nothing at all, before somebody steps into another world.
pub fn forget() {
    OWN.write().unwrap().clear();
}
/// Those near a point: how far it is to the nearest.
pub fn gap(x: f32, z: f32) -> f32 {
    OWN.read().unwrap().values().filter(|(_, s)| (s.x - x).abs() < 20.0 && (s.z - z).abs() < 20.0).map(|(k, s)| s.beyond(half(*k), x, z)).fold(f32::MAX, f32::min)
}
/// The place of a plot that belongs to no village.
pub const NOWHERE: u8 = 255;

pub fn key(id: usize, what: &str) -> String {
    format!("own.{id}.{what}")
}
/// What stands under a number in the books, if anything does.
pub fn read(b: &impl Books, id: usize) -> Option<(Kind, Site)> {
    let r = (b.u(&key(id, "r")) as usize).checked_sub(1)?;
    Some((ALL.get(r / 4)?.kind, Site { place: NOWHERE, x: b.get(&key(id, "x")) as f32, z: b.get(&key(id, "z")) as f32, turn: (r % 4) as u8 }))
}
/// All of them, and one more than the highest number there is.
pub fn all(b: &impl Books) -> impl Iterator<Item = (usize, Kind, Site)> + '_ {
    (0..b.u("own.n") as usize).filter_map(move |i| read(b, i).map(|q| (i, q.0, q.1)))
}
pub fn owner(b: &impl Books, id: usize) -> String {
    b.word(&key(id, "by")).to_string()
}
/// Whether something of the one kind may stand so near the other. Stakes stand end to end, and nothing else does.
fn apart(a: (Kind, &Site), b: (Kind, &Site)) -> bool {
    let row = |k: Kind| matches!(k, Kind::Fence | Kind::Gate);
    let size = |(k, s): (Kind, &Site)| { let h = half(k); if s.turn % 2 == 0 { h } else { [h[1], h[0]] } };
    let (p, q) = (size(a), size(b));
    let gap = ((a.1.x - b.1.x).abs() - p[0] - q[0]).max((a.1.z - b.1.z).abs() - p[1] - q[1]);
    gap > if row(a.0) && row(b.0) { if a.1.turn % 2 == b.1.turn % 2 { -0.12 } else { -0.95 } } else if matches!(a.0, Kind::House) && matches!(b.0, Kind::House) { 1.2 } else { 0.25 }
}
/// Whether there is room for something, as far as the map goes: not in a town or a village, where they build themselves, not
/// where something dangerous lives, and not on somebody else's ground. What the ground is like is for others to say.
pub fn room_for(b: &impl Books, k: Kind, s: &Site) -> Result<(), &'static str> {
    let far = |x: f64, z: f64| (s.x - x as f32).hypot(s.z - z as f32);
    if s.x.abs().max(s.z.abs()) > 3700.0 || !s.x.is_finite() || !s.z.is_finite() { return Err("Nobody lives out there."); }
    if in_city(s.x, s.z, 40.0) || SEATS.iter().any(|q| far(q.x, q.z) < q.r as f32 + 30.0) { return Err("That ground belongs to the town. Farther out it belongs to whoever builds on it."); }
    if STOPS.iter().any(|q| far(q.x, q.z) < 72.0) { return Err("That ground belongs to the village. Farther out it belongs to whoever builds on it."); }
    if CAMPS.iter().any(|q| far(q.x, q.z) < q.r as f32 + 34.0) || LAIRS.iter().any(|q| far(q.x as f64, q.z as f64) < 40.0) { return Err("Too near a lair. They would be in the kitchen by the evening."); }
    if PEAKS.iter().any(|q| far(q.x, q.z) < 90.0) { return Err("A dragon lives here. It does not want neighbours."); }
    if SHRINES.iter().any(|q| far(q.1 as f64, q.2 as f64) < 14.0) || crate::wells::GATES.iter().any(|g| far(g.at[0] as f64, g.at[2] as f64) < 36.0) { return Err("This place is older than you, and should be left as it is."); }
    if all(b).any(|(_, o, q)| !apart((k, s), (o, &q))) { return Err("Something is built there already."); }
    Ok(())
}
/// Marks out a plot. Gives its number.
pub fn found(b: &mut impl Books, by: &str, family: &str, k: Kind, s: Site, now: f64) -> Result<usize, &'static str> {
    room_for(b, k, &s)?;
    let mine: Vec<usize> = all(b).filter(|q| owner(b, q.0) == by).map(|q| q.0).collect();
    if mine.len() >= EACH { return Err("You have as much as one can look after."); }
    if mine.iter().filter(|i| b.on(&key(**i, "t"))).count() >= OPEN { return Err("Finish what you have begun first."); }
    let id = (0..MOST).find(|i| read(b, *i).is_none()).ok_or("There is no room for more in this world.")?;
    let r = ALL.iter().position(|w| w.kind == k).unwrap_or(0) * 4 + s.turn as usize % 4 + 1;
    for (what, v) in [("x", s.x as f64), ("z", s.z as f64), ("r", r as f64), ("t", now.max(0.01)), ("w", 0.0), ("log", 0.0), ("stone", 0.0), ("d", 0.0)] {
        b.set(&key(id, what), v);
    }
    b.say(&key(id, "by"), by);
    b.say(&key(id, "name"), family);
    if b.u("own.n") as usize <= id { b.set("own.n", id as f64 + 1.0); }
    put(JOBS + id, Some((k, s)));
    Ok(id)
}
/// How many there may be numbers for.
pub fn count(b: &impl Books) -> usize {
    (b.u("own.n") as usize).min(MOST)
}
/// Takes it down again. Gives the logs and stones that can still be used: half of them.
pub fn raze(b: &mut impl Books, id: usize) -> [u32; 2] {
    let n = JOBS + id;
    put(n, read(b, id));
    let l = match sites::works(b, n) {
        Some(_) => [b.u(&key(id, "log")), b.u(&key(id, "stone"))],
        None => sites::used(n, sites::work(n)).map(|v| v / 2),
    };
    for what in ["x", "z", "r", "t", "w", "log", "stone", "d"] {
        b.set(&key(id, what), 0.0);
    }
    b.say(&key(id, "by"), "");
    b.say(&key(id, "name"), "");
    put(n, None);
    l
}
/// How much more of something a job takes than has been brought.
pub fn lacks(b: &impl Books, id: usize) -> [u32; 2] {
    let n = JOBS + id;
    let all = sites::used(n, sites::work(n));
    [all[0].saturating_sub(b.u(&key(id, "log"))), all[1].saturating_sub(b.u(&key(id, "stone")))]
}

// ---------- towns and lands ----------
/// How near each other houses have to be to be a town, how far its name goes, and how near each other towns have to be to be
/// a land.
const TOGETHER: f32 = 90.0;
pub const REACH: f32 = 130.0;
const ABROAD: f32 = 1100.0;
pub struct Town {
    pub id: usize,
    pub name: String,
    pub x: f32,
    pub z: f32,
    /// How many houses there are.
    pub n: u32,
}
pub fn towns(b: &impl Books) -> impl Iterator<Item = Town> + '_ {
    (0..b.u("town.n") as usize).filter(|i| b.on(&format!("town.{i}.n"))).map(|i| Town { id: i, name: b.word(&format!("town.{i}.name")).to_string(), x: b.get(&format!("town.{i}.x")) as f32, z: b.get(&format!("town.{i}.z")) as f32, n: b.u(&format!("town.{i}.n")) })
}
/// Which land a town lies in, by its oldest town, and what that land is called.
pub fn land_of(b: &impl Books, town: usize) -> Option<(usize, String)> {
    let k = (b.u(&format!("town.{town}.land")) as usize).checked_sub(1)?;
    Some((k, b.word(&format!("land.{k}.name")).to_string())).filter(|l| !l.1.is_empty())
}
/// Looks at what stands: whether two families have become neighbours, and three towns a land. `lie` says what the ground is
/// like. Gives what there is to tell.
pub fn settle(b: &mut impl Books, lie: &dyn Fn(f32, f32) -> Lie) -> Vec<String> {
    let mut told = Vec::new();
    let homes: Vec<(usize, Site, String)> = all(b).filter(|q| q.1 == Kind::House && b.on(&key(q.0, "d"))).map(|q| (q.0, q.2, b.word(&key(q.0, "name")).to_string())).collect();
    let mut l: Vec<Town> = towns(b).collect();
    // how many live in each, and one where nobody does is no town any more
    for t in &mut l {
        let n = homes.iter().filter(|h| (h.1.x - t.x).hypot(h.1.z - t.z) < REACH).count() as u32;
        if n != t.n {
            t.n = n;
            b.set(&format!("town.{}.n", t.id), n as f64);
            if n == 0 {
                told.push(format!("Nobody lives in {} any more", t.name));
                b.say(&format!("town.{}.name", t.id), "");
                b.set(&format!("town.{}.land", t.id), 0.0);
            }
        }
    }
    l.retain(|t| t.n > 0);
    let free = |l: &[Town], s: &Site| l.iter().all(|t| (s.x - t.x).hypot(s.z - t.z) >= REACH);
    for h in &homes {
        if !free(&l, &h.1) { continue; }
        let near: Vec<&(usize, Site, String)> = homes.iter().filter(|o| (o.1.x - h.1.x).hypot(o.1.z - h.1.z) < TOGETHER && free(&l, &o.1)).collect();
        let mut families: Vec<&str> = Vec::new();
        for o in &near {
            if !o.2.is_empty() && !families.iter().any(|f| f.eq_ignore_ascii_case(&o.2)) { families.push(&o.2); }
        }
        if families.len() < 2 { continue; }
        let k = near.len() as f32;
        let (x, z) = (near.iter().map(|o| o.1.x).sum::<f32>() / k, near.iter().map(|o| o.1.z).sum::<f32>() / k);
        let name = {
            let taken: Vec<&str> = (0..crate::routes::PLACES).map(|p| crate::routes::name(p) as &str).chain(l.iter().map(|t| t.name.as_str())).collect();
            names::town(&families, lie(x, z), (x * 3.0) as i32 as u32 ^ (z * 7.0) as i32 as u32, &taken)
        };
        let id = (0..).find(|i| !b.on(&format!("town.{i}.n"))).unwrap_or(0);
        for (what, v) in [("x", x as f64), ("z", z as f64), ("n", k as f64), ("land", 0.0)] { b.set(&format!("town.{id}.{what}"), v); }
        b.say(&format!("town.{id}.name"), &name);
        if b.u("town.n") as usize <= id { b.set("town.n", id as f64 + 1.0); }
        told.push(format!("The families {} have founded a town: {name}", families.join(" and ")));
        l.push(Town { id, name, x, z, n: near.len() as u32 });
    }
    // three towns that are not far from each other
    l.sort_by_key(|t| t.id);
    for i in 0..l.len() {
        if b.on(&format!("town.{}.land", l[i].id)) { continue; }
        let near: Vec<&Town> = l.iter().filter(|o| (o.x - l[i].x).hypot(o.z - l[i].z) < ABROAD).collect();
        // a land that is there already takes a new town in
        if let Some(k) = near.iter().find_map(|o| Some(b.u(&format!("town.{}.land", o.id))).filter(|k| *k > 0)) {
            b.set(&format!("town.{}.land", l[i].id), k as f64);
            continue;
        }
        if near.len() < 3 { continue; }
        let id = near[0].id;
        let taken: Vec<String> = (0..b.u("town.n")).map(|k| b.word(&format!("land.{k}.name")).to_string()).filter(|t| !t.is_empty()).chain(["Elowyn", "Rukhara", "Kharad", "Lastlight", "Eldoria"].map(String::from)).collect();
        let name = names::land(&near.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), id as u32 ^ near[1].id as u32 * 31, &taken.iter().map(|t| t.as_str()).collect::<Vec<_>>());
        b.say(&format!("land.{id}.name"), &name);
        for o in &near { b.set(&format!("town.{}.land", o.id), id as f64 + 1.0); }
        told.push(format!("{} are a land of their own now: {name}", near.iter().map(|t| t.name.as_str()).collect::<Vec<_>>().join(", ")));
    }
    told
}

#[cfg(test)]
mod told {
    use super::*;
    use crate::books::Hero;
    fn at(x: f32, z: f32) -> Site {
        Site { place: NOWHERE, x, z, turn: 0 }
    }
    /// Somewhere out in the country with nothing near.
    fn country() -> (f32, f32) {
        let b = Hero::default();
        (0..4000).map(|i| (-3000.0 + (i % 60) as f32 * 40.0, -2600.0 + (i / 60) as f32 * 40.0)).find(|(x, z)| (0..9).all(|k| room_for(&b, Kind::House, &at(x + (k % 3) as f32 * 60.0, z + (k / 3) as f32 * 60.0)).is_ok())).unwrap()
    }
    fn raise(b: &mut Hero, by: &str, family: &str, x: f32, z: f32) -> usize {
        let i = found(b, by, family, Kind::House, at(x, z), 1.0).unwrap();
        for k in ["t", "w"] { b.set(&key(i, k), 0.0); }
        b.set(&key(i, "d"), 1.0);
        i
    }
    #[test]
    fn nobody_builds_on_somebody_elses_ground() {
        let mut b = Hero::default();
        let (x, z) = country();
        assert!(room_for(&b, Kind::House, &at(0.0, 0.0)).is_err() && room_for(&b, Kind::House, &at(STOPS[3].x as f32 + 20.0, STOPS[3].z as f32)).is_err());
        let i = found(&mut b, "Ada", "Berg", Kind::House, at(x, z), 1.0).unwrap();
        assert!(found(&mut b, "Bo", "Lind", Kind::House, at(x + 8.0, z), 1.0).is_err());
        assert!(found(&mut b, "Bo", "Lind", Kind::House, at(x + 12.5, z), 1.0).is_ok());
        // stakes stand end to end, and at a corner
        assert!(found(&mut b, "Ada", "", Kind::Fence, at(x, z + 12.0), 1.0).is_ok());
        assert!(found(&mut b, "Ada", "", Kind::Fence, at(x + 2.0, z + 12.0), 1.0).is_err());
        assert!(found(&mut b, "Ada", "", Kind::Gate, at(x + 4.8, z + 12.0), 1.0).is_ok());
        let corner = Site { turn: 1, ..at(x - 2.4, z + 14.4) };
        assert!(found(&mut b, "Ada", "", Kind::Fence, corner, 1.0).is_ok());
        assert!(found(&mut b, "Ada", "", Kind::Well, at(x, z + 20.0), 1.0).is_err(), "four are begun already");
        assert_eq!((owner(&b, i).as_str(), b.word("own.0.name")), ("Ada", "Berg"));
        raze(&mut b, i);
        assert!(read(&b, i).is_none() && owner(&b, i).is_empty());
        assert_eq!(found(&mut b, "Ada", "", Kind::Well, at(x, z), 1.0), Ok(i), "the number is free again");
    }
    #[test]
    fn two_families_make_a_town_and_three_towns_a_land() {
        let mut b = Hero::default();
        let (x, z) = country();
        let lie = |_: f32, _: f32| Lie::Valley;
        let first = raise(&mut b, "Ada", "Berg", x, z);
        raise(&mut b, "Ada", "Berg", x + 30.0, z);
        assert!(settle(&mut b, &lie).is_empty() && towns(&b).count() == 0, "one family is no town");
        raise(&mut b, "Bo", "Lind", x, z + 30.0);
        let told = settle(&mut b, &lie);
        assert_eq!((told.len(), towns(&b).count()), (1, 1), "{told:?}");
        let t = towns(&b).next().unwrap();
        assert!(t.n == 3 && t.name.len() > 3, "{}", t.name);
        assert!(settle(&mut b, &lie).is_empty(), "it is told once");
        // two more, not far away
        let mut more = Vec::new();
        for (i, (dx, dz)) in [(400.0f32, 0.0f32), (0.0, 400.0), (400.0, 400.0), (-400.0, 0.0), (800.0, 200.0), (600.0, -300.0)].into_iter().enumerate() {
            let (x, z) = (x + dx, z + dz);
            if more.len() < 2 && room_for(&b, Kind::House, &at(x, z)).is_ok() && room_for(&b, Kind::House, &at(x + 20.0, z)).is_ok() {
                raise(&mut b, "Cy", ["Ek", "Holm", "Oakes", "Ask", "Marlow", "Tann"][i], x, z);
                raise(&mut b, "Di", ["Vik", "Dahl", "Stone", "Lund", "Pike", "Hart"][i], x + 20.0, z);
                more.push((x, z));
            }
        }
        let told = settle(&mut b, &lie);
        assert_eq!(told.len(), 3, "{told:?}");
        let lands: Vec<_> = towns(&b).map(|t| land_of(&b, t.id)).collect();
        assert!(lands.iter().all(|l| l.is_some() && *l == lands[0]), "{lands:?}");
        // and when everybody has gone it is no town any more
        for i in 0..3 { raze(&mut b, first + i); }
        assert_eq!(settle(&mut b, &lie).len(), 1);
        assert_eq!(towns(&b).count(), 2);
    }
}
