//! Where goods come from. Every village grows or gathers something, wagons take it to the towns, and what is on a counter
//! there has been made out of it, by the same recipes that everybody else goes by.

use crate::books::Books;
use crate::kinds::*;
use crate::routes::{PLACES, VILLAGES};
use crate::places::SHOPS_OF;
use crate::trade::{goods, is_food, is_potion, size, specials, stock, BREWED};

/// What the land around each village gives, in the order of `STOPS`.
pub static CROFTS: [&[&str]; 34] = [
    &["game", "small", "jelly", "hide"],
    &["flour", "potato", "carrot", "egg"],
    &["iron", "coal", "copper", "hide"],
    &["log", "berries", "honey", "button"],
    &["log", "button", "shroom", "bark"],
    &["roach", "perch", "trout", "orange"],
    &["herb", "shroom", "leaf", "berries"],
    &["apple", "pear", "honey", "cider"],
    &["potato", "onion", "coal", "wolf"],
    &["trout", "iron", "grapes", "berries"],
    &["milk", "cheese", "egg", "carrot"],
    &["flour", "onion", "egg", "small"],
    &["iron", "coal", "potato", "small"],
    &["coal", "copper", "potato", "cabbage"],
    &["milk", "cheese", "jelly", "small"],
    &["salmon", "game", "hide", "jelly"],
    &["flour", "milk", "plum", "cabbage"],
    &["apple", "grapes", "potato", "posy"],
    &["roach", "pike", "orange", "rice"],
    &["flour", "carrot", "egg", "milk"],
    &["flour", "apple", "button", "log"],
    &["copper", "iron", "coal", "onion"],
    &["log", "game", "honey", "berries"],
    &["potato", "cabbage", "egg", "jelly"],
    &["herb", "coal", "grapes", "trout"],
    &["trout", "shroom", "plum", "honey"],
    &["flour", "herb", "berries", "milk"],
    &["shroom", "herb", "pear", "posy"],
    &["rice", "spice", "game", "jelly"],
    &["flour", "spice", "small", "egg"],
    &["game", "wolf", "jelly", "hide"],
    &["rice", "spice", "milk", "button"],
    &["flour", "potato", "egg", "cheese"],
    &["perch", "salmon", "orange", "jelly"],
];
/// What people in the villages buy in town, and use up themselves.
pub const LARDER: [(&str, u32); 3] = [("bread", 5), ("ale", 5), ("potion~0", 1)];
/// How many villages there are.
pub const VILLAGES_HANDS: usize = PLACES - VILLAGES;
/// How much of one thing a barn holds, and how much goes on a wagon.
pub const BARN: f64 = 24.0;
pub const LOAD: f64 = 60.0;

/// What people call a heap of something.
pub fn heap(id: &str) -> &'static str {
    match id.split('~').next().unwrap_or(id) {
        "game" => "venison", "small" => "small game", "wolf" => "wolf meat", "hide" => "hides", "jelly" => "slime jelly", "flour" => "flour", "rice" => "rice",
        "spice" => "fire peppers", "potato" => "potatoes", "carrot" => "carrots", "onion" => "onions", "cabbage" => "cabbages", "button" => "mushrooms",
        "apple" => "apples", "pear" => "pears", "plum" => "plums", "orange" => "oranges", "grapes" => "grapes", "berries" => "berries", "honey" => "honey",
        "egg" => "eggs", "milk" => "milk", "cheese" => "cheese", "cider" => "cider", "roach" => "roach", "perch" => "perch", "trout" => "trout", "pike" => "pike",
        "salmon" => "salmon", "posy" => "flowers", "herb" => "moonwort", "shroom" => "glowcaps", "leaf" => "leaves", "log" => "firewood", "stick" => "sticks",
        "bark" => "bark", "coal" => "coal", "copper" => "copper ore", "iron" => "iron ore", "stone" => "stone", "bread" => "bread", "ale" => "ale", "potion" => "potions",
        _ => "odds and ends",
    }
}
/// The name a place's shops go under, for the capital and the towns.
pub fn city(p: usize) -> &'static str {
    if p == 0 { "empire" } else { SHOPS_OF[p - 1] }
}
/// The counters there really are in a town. The books of the others lie open too, and nobody has ever seen them.
pub fn shops(city: &str) -> &'static [&'static str] {
    match city {
        "empire" => &["kitchen", "apothecary", "smithy", "fruit", "greens", "fishery", "bakery", "dairy", "pots", "flowers", "stewpot"],
        "dwarf" => &["kitchen", "apothecary", "smithy", "stewpot", "bakery"],
        _ => &["kitchen", "apothecary", "smithy"],
    }
}
/// What a shop is supplied with, and how much of it there is room for. Much of it stays in the back room.
pub fn wares(kind: &str) -> &'static [(&'static str, u32)] {
    match kind {
        "kitchen" => &[("flour", 10), ("potato", 9), ("carrot", 9), ("egg", 9), ("milk", 8), ("cheese", 6), ("button", 7), ("honey", 5), ("spice", 5), ("rice", 6), ("apple", 10), ("berries", 6), ("onion", 4), ("small", 5), ("game", 4), ("perch", 3), ("trout", 3), ("herb", 4), ("leaf", 3), ("log", 7)],
        "bakery" => &[("flour", 14), ("egg", 6), ("milk", 4), ("honey", 4), ("berries", 7), ("potato", 3), ("small", 4), ("cheese", 4), ("log", 8)],
        "stewpot" => &[("potato", 8), ("carrot", 6), ("onion", 5), ("small", 6), ("flour", 6), ("log", 6)],
        "apothecary" => &[("herb", 16), ("shroom", 8), ("berries", 9), ("leaf", 6), ("jelly", 6), ("honey", 4), ("button", 4), ("bark", 4), ("milk", 2), ("coal", 3), ("egg", 2), ("carrot", 3), ("spice", 3), ("wolf", 2), ("small", 1)],
        "smithy" => &[("coal", 14), ("copper", 10), ("iron", 8), ("log", 8), ("hide", 5)],
        "fishery" => &[("roach", 7), ("perch", 5), ("trout", 5), ("pike", 3), ("salmon", 2), ("herb", 3), ("log", 2)],
        "flowers" => &[("posy", 8), ("herb", 8), ("honey", 3)],
        "pots" => &[("cider", 6), ("honey", 4), ("milk", 4)],
        "fruit" | "greens" | "dairy" => goods(kind).unwrap_or(&[]),
        _ => &[],
    }
}
/// Whether a shop can use something for its own work.
pub fn uses(kind: &str, id: &str) -> bool {
    wares(kind).iter().any(|w| w.0 == id)
}
/// How many more of something a shop has room for.
pub fn room(b: &impl Books, city: &str, kind: &str, id: &str) -> f64 {
    let full = wares(kind).iter().find(|w| w.0 == id).map_or(0.0, |w| (w.1 as f64 * size(city)).round());
    (full - stock(b, &format!("{city}.{kind}"), id) as f64).max(0.0)
}
/// What is made in a shop: what comes out, how many of it, out of what, and how many there may lie at the most.
struct Make {
    id: &'static str,
    n: f64,
    need: &'static [(&'static str, u32)],
    full: f64,
}
/// What cooks and bakers do that nobody else has a recipe for.
const COMMON: [(&str, f64, &[(&str, u32)]); 9] = [
    ("bread", 4.0, &[("flour", 1)]),
    ("ale", 4.0, &[("flour", 1)]),
    ("stew", 2.0, &[("@meat", 1), ("potato", 1), ("carrot", 1)]),
    ("small_c", 1.0, &[("small", 1)]),
    ("game_c", 1.0, &[("game", 1)]),
    ("wolf_c", 1.0, &[("wolf", 1)]),
    ("fish_c", 1.0, &[("@fish", 1)]),
    ("energy", 2.0, &[("berries", 1), ("honey", 1)]),
    ("water", 3.0, &[]),
];
fn recipe(id: &'static str, full: f64) -> Option<Make> {
    if let Some(c) = COMMON.iter().find(|c| c.0 == id) {
        return Some(Make { id, n: c.1, need: c.2, full });
    }
    let r = DISHES.iter().chain(&BREWS).find(|r| r.id == id)?;
    Some(Make { id, n: r.n as f64, need: r.need, full })
}
fn menu(kind: &str, city: &str) -> Vec<Make> {
    let l: Vec<(&'static str, f64)> = match kind {
        "kitchen" => [("bread", 10.0), ("ale", 10.0), ("stew", 5.0), ("toast", 3.0), ("small_c", 3.0), ("game_c", 2.0), ("wolf_c", 2.0), ("fish_c", 3.0)].into_iter().chain(specials(city).iter().map(|s| (*s, 3.0))).collect(),
        "bakery" => vec![("bread", 12.0), ("tart", 3.0), ("pie", 2.0), ("pancakes", 2.0), ("toast", 3.0)],
        "stewpot" => vec![("stew", 8.0), ("broth", 4.0), ("bread", 6.0), ("ale", 9.0)],
        "fishery" => vec![("fish_h", 2.0)],
        "flowers" => vec![("tea", 4.0)],
        "pots" => vec![("water", 10.0)],
        _ => vec![],
    };
    l.into_iter().filter_map(|(id, full)| recipe(id, full)).collect()
}
/// One of what somebody has in a shop that will do: any raw meat, or any fish that is not worth a feast. A stick comes from the firewood.
fn found(b: &impl Books, k: &str, id: &str, n: u32) -> Option<String> {
    let has = |id: &str| stock(b, k, id) >= n as f32;
    match id {
        "@meat" => ["small", "game", "wolf"].into_iter().find(|i| has(i)).map(String::from),
        "@fish" => ["roach", "perch", "trout", "pike"].into_iter().find(|i| has(i)).map(String::from),
        "stick" => (stock(b, k, "log") >= 1.0).then(String::new),
        id => has(id).then(|| id.to_string()),
    }
}
/// Makes one thing in a shop if everything it takes is there. Gives whether it was.
fn make(b: &mut impl Books, k: &str, m: &Make, thin: bool, roll: &mut dyn FnMut() -> f32) -> bool {
    let brew = is_potion(m.id);
    // a watered-down potion takes the first half of what a proper one does
    let need: Vec<(&str, u32)> = m.need.iter().map(|n| (n.0, if thin { n.1.div_ceil(2) } else { n.1 })).collect();
    let fire = !brew && !m.need.is_empty() && m.id != "ale";
    if fire && stock(b, k, "log") < 1.0 {
        return false;
    }
    let Some(l) = need.iter().map(|n| Some((found(b, k, n.0, n.1)?, n.1))).collect::<Option<Vec<_>>>() else { return false };
    for (id, n) in l.iter().filter(|l| !l.0.is_empty()) {
        b.add(&format!("stock.{k}.{id}"), -(*n as f64));
    }
    if fire && roll() < 0.12 {
        b.add(&format!("stock.{k}.log"), -1.0);
    }
    let id = if thin { format!("{}~0", m.id) } else { m.id.into() };
    b.add(&format!("stock.{k}.{id}"), m.n);
    true
}
/// What everybody makes in an hour out of what they have. `level` decides which potions are brewed.
pub fn work(b: &mut impl Books, kind: &str, city: &str, level: u32, roll: &mut dyn FnMut() -> f32) {
    let k = format!("{city}.{kind}");
    let big = size(city);
    if kind == "apothecary" {
        for _ in 0..big.round() as usize {
            // what everybody asks for comes first, and now and then something else
            let usual = ["potion", "mana", "antidote", "energy"].into_iter().map(|id| (stock(b, &k, id) + stock(b, &k, &format!("{id}~0")) + roll(), id)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            let id = if usual.0 < 3.0 || roll() < 0.3 { usual.1 } else { BREWED[((roll() * BREWED.len() as f32) as usize).min(BREWED.len() - 1)] };
            let thin = roll() < 0.6;
            let name = if thin { format!("{id}~0") } else { id.to_string() };
            if roll() < 0.75 && level + 3 >= item(id).map_or(1, |i| i.lv) && stock(b, &k, &name) < 4.0 {
                if let Some(m) = recipe(id, 4.0) {
                    make(b, &k, &m, thin, roll);
                }
            }
        }
    }
    // the emptiest place on the counter is filled first
    let l = menu(kind, city);
    let mut left = (big * 2.0).round() as usize;
    let mut order: Vec<(f64, usize)> = l.iter().enumerate().map(|(i, m)| (stock(b, &k, m.id) as f64 / (m.full * big.max(1.0)) + roll() as f64 * 0.15, i)).filter(|o| o.0 < 0.8).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, i) in order {
        if left == 0 {
            break;
        }
        left -= make(b, &k, &l[i], false, roll) as usize;
    }
    if kind == "smithy" {
        forge(b, city, roll);
    }
    // every apothecary has a bed of moonwort behind the house
    if kind == "apothecary" && roll() < 0.4 && stock(b, &k, "herb") < 6.0 {
        b.add(&format!("stock.{k}.herb"), 1.0);
    }
    // no village lies near Khazrun. There are terraces on the mountain, mushrooms grow in the old galleries, and in the new ones
    // they dig for coal and ore
    if city == "dwarf" {
        for (id, most) in [("flour", 5.0), ("potato", 5.0), ("carrot", 5.0), ("button", 5.0), ("coal", 14.0), ("iron", 10.0), ("copper", 10.0)] {
            if uses(kind, id) && roll() < if kind == "smithy" { 0.7 } else { 0.4 } && stock(b, &k, id) < most {
                b.add(&format!("stock.{k}.{id}"), 1.0);
            }
        }
    }
    // and somebody always has something in the garden, when there is nothing else
    for (id, _) in wares(kind) {
        if (is_food(id) || matches!(*id, "herb" | "log")) && stock(b, &k, id) < 1.0 && roll() < 0.12 {
            b.add(&format!("stock.{k}.{id}"), 1.0);
        }
    }
}
/// The smiths turn iron or copper and coal into steel, and once a day it is decided by how much of it there is what lies on the
/// rack. With nothing at all they still have what is left from before.
fn forge(b: &mut impl Books, city: &str, roll: &mut dyn FnMut() -> f32) {
    let (k, steel) = (format!("{city}.smithy"), format!("store.{city}.smithy.steel"));
    let day = b.get("day") + 1.0;
    let made = format!("store.{city}.smithy.made");
    if b.get(&made) != day {
        // the first day everything is as it always was
        let have = if b.on(&made) { b.get(&steel) } else { FORGED };
        b.set(&made, day);
        b.set(&format!("store.{city}.smithy.rack"), (40.0 + 60.0 * (have / FORGED).min(1.0)).round());
        b.set(&steel, (have - FORGED).max(0.0));
    }
    let ore = ["iron", "copper"].into_iter().find(|id| stock(b, &k, id) >= 1.0);
    if let Some(ore) = ore.filter(|_| stock(b, &k, "coal") >= 1.0 && roll() < 0.55 && b.get(&steel) < FORGED * 1.5) {
        b.add(&format!("stock.{k}.{ore}"), -1.0);
        if roll() < 0.6 {
            b.add(&format!("stock.{k}.coal"), -1.0);
        }
        b.add(&steel, 1.0);
    }
}
/// So much steel fills the rack of a smith for a day.
const FORGED: f64 = 10.0;
/// What lies in the barn of a village.
pub fn barn(p: usize) -> String {
    format!("barn.{p}.")
}
/// The barns have something in them from the first day.
pub fn fill_barns(b: &mut impl Books) {
    if !b.list("barn.").is_empty() {
        return;
    }
    for p in VILLAGES..PLACES {
        for (i, id) in CROFTS[p - VILLAGES].iter().enumerate() {
            b.set(&format!("{}{id}", barn(p)), (9 + (p * 7 + i * 5) % 10) as f64);
        }
        b.set(&format!("{}purse", barn(p)), 60.0);
    }
    for p in 0..VILLAGES {
        b.set(&format!("{}purse", barn(p)), 500.0);
    }
}
/// An hour of work in the villages. `hands` is how many there are at home in each, from the first village on.
pub fn harvest(b: &mut impl Books, hands: &[u32], roll: &mut dyn FnMut() -> f32) {
    for (i, n) in hands.iter().enumerate() {
        let k = barn(VILLAGES + i);
        for _ in 0..*n {
            if roll() > 0.42 {
                continue;
            }
            // whatever there is least of
            let l = CROFTS[i];
            let id = l.iter().map(|id| (b.get(&format!("{k}{id}")) + roll() as f64 * 5.0, id)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
            if b.get(&format!("{k}{id}")) < BARN {
                b.add(&format!("{k}{id}"), 1.0);
            }
        }
        for (id, _) in LARDER {
            if roll() < 0.12 && b.get(&format!("{k}{id}")) >= 1.0 {
                b.add(&format!("{k}{id}"), -1.0);
            }
        }
    }
}
/// An hour in the stores of the villages. What the village can spare is laid on the counter, what somebody has sold there goes
/// into the barn, and there is as much in the till as the village can afford.
pub fn mind_the_stores(b: &mut impl Books, roll: &mut dyn FnMut() -> f32) {
    use crate::sites::{built, job, Kind};
    for (v, crofts) in CROFTS.iter().enumerate() {
        if crate::sites::store(v).is_none() || !built(b, job(Kind::Store, v)) {
            continue;
        }
        let k = crate::trade::open_books(b, "store", crate::trade::village_id(v));
        let barn = barn(VILLAGES + v);
        for id in crate::trade::BUILT_OF.into_iter().chain(LARDER.iter().map(|l| l.0)).chain(crofts.iter().copied()) {
            let (shelf, heap) = (format!("stock.{k}.{id}"), format!("{barn}{id}"));
            let sold = crofts.contains(&id) || matches!(id, "bread" | "ale");
            let most = if sold { 6.0 } else { 0.0 };
            let (here, there) = (b.get(&shelf), b.get(&heap));
            if here > most {
                b.add(&shelf, most - here);
                b.add(&heap, here - most);
            } else if sold && here < most && there >= 6.0 && roll() < 0.7 {
                b.add(&shelf, 1.0);
                b.add(&heap, -1.0);
            }
        }
        // the till is filled from what the wagon has earned, and emptied when there is too much in it
        let (till, purse) = (b.get(&format!("store.{k}")), b.get(&format!("{barn}purse")));
        let part = if till < 120.0 { (120.0 - till).min((purse - 40.0).max(0.0)).floor() } else if till > 300.0 { 300.0 - till } else { 0.0 };
        if part != 0.0 {
            b.add(&format!("store.{k}"), part);
            b.add(&format!("{barn}purse"), -part);
        }
    }
}
/// What somebody carries home who has been out for wood, for herbs or for stone, in that order.
pub fn gathered(trade: usize) -> &'static [(&'static str, u32)] {
    match trade {
        0 => &[("log", 7), ("stick", 4), ("bark", 3), ("leaf", 2)],
        1 => &[("herb", 7), ("shroom", 3), ("leaf", 3), ("berries", 3)],
        _ => &[("coal", 5), ("copper", 4), ("iron", 3), ("stone", 4)],
    }
}
/// Somebody is home with what they found. In a village it goes into the barn, and in a town to whoever can use it.
pub fn bring(b: &mut impl Books, p: usize, trade: usize) -> u32 {
    let mut n = 0.0;
    for &(id, k) in gathered(trade) {
        let k = k as f64;
        if p >= VILLAGES {
            let to = format!("{}{id}", barn(p));
            let k = k.min(BARN - b.get(&to));
            if k > 0.0 {
                b.add(&to, k);
                n += k;
            }
        } else {
            for kind in shops(city(p)).iter().filter(|q| uses(q, id)).take(1) {
                let k = k.min(room(b, city(p), kind, id));
                b.add(&format!("stock.{}.{kind}.{id}", city(p)), k);
                n += k;
            }
            // and stone is for whoever builds
            if id == "stone" && crate::sites::grows(b, p) {
                let k = k.min(crate::sites::YARD - b.get(&format!("{}{id}", barn(p)))).max(0.0);
                b.add(&format!("{}{id}", barn(p)), k);
                n += k;
            }
        }
    }
    n as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn everything_that_is_made_can_be_made_from_what_somebody_has() {
        let all: Vec<&str> = CROFTS.iter().flat_map(|c| c.iter().copied()).chain((0..3).flat_map(|t| gathered(t).iter().map(|g| g.0))).collect();
        for id in all.iter().copied().chain(LARDER.iter().map(|l| l.0)) {
            assert!(item(id).is_some() && heap(id) != "odds and ends", "{id}");
        }
        for p in 0..VILLAGES {
            for kind in shops(city(p)) {
                for (id, _) in wares(kind) {
                    assert!(all.contains(id), "nobody grows or finds any {id} for the {kind}");
                }
                for m in menu(kind, city(p)) {
                    for (id, _) in m.need {
                        let ok = match *id { "@meat" => uses(kind, "small"), "@fish" => ["roach", "perch", "trout"].iter().any(|f| uses(kind, f)), "stick" => uses(kind, "log"), id => uses(kind, id) || menu(kind, city(p)).iter().any(|o| o.id == id) };
                        // what players bring in goes into the pot as well
                        assert!(ok || matches!(*id, "wolf"), "the {kind} in {} has no {id} for {}", city(p), m.id);
                    }
                }
            }
        }
    }
    #[test]
    fn nothing_comes_from_nowhere_in_a_village_store() {
        use crate::books::Hero;
        use crate::sites::{finish, job, store, Kind};
        let mut b = Hero::default();
        let v = (0..VILLAGES_HANDS).find(|v| store(*v).is_some()).unwrap();
        let (barn, food) = (barn(VILLAGES + v), CROFTS[v][0]);
        let k = crate::trade::open_books(&mut b, "store", crate::trade::village_id(v));
        let (shelf, heap, till, purse) = (format!("stock.{k}.{food}"), format!("{barn}{food}"), format!("store.{k}"), format!("{barn}purse"));
        b.set(&heap, 40.0);
        b.set(&purse, 500.0);
        let gold = b.get(&till) + b.get(&purse);
        let hours = |b: &mut Hero, n: usize| (0..n).for_each(|_| mind_the_stores(b, &mut || 0.3));
        hours(&mut b, 9);
        assert_eq!((b.get(&shelf), b.get(&heap)), (0.0, 40.0), "nobody has built it yet");
        finish(&mut b, job(Kind::Store, v), 1.0);
        hours(&mut b, 9);
        assert_eq!((b.get(&shelf), b.get(&heap)), (6.0, 34.0));
        // somebody has sold them wood, and it is for those who build
        b.add(&format!("stock.{k}.log"), 5.0);
        hours(&mut b, 1);
        assert_eq!((b.get(&format!("stock.{k}.log")), b.get(&format!("{barn}log"))), (0.0, 5.0));
        // and what is in the till comes from the village, or goes to it
        b.add(&till, 400.0);
        hours(&mut b, 1);
        assert_eq!((b.get(&till), b.get(&till) + b.get(&purse)), (300.0, gold + 400.0));
    }
}
