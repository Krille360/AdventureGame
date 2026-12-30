//! What shops have, what they pay and what they ask, and what it takes to make things oneself.

use crate::kinds::*;
use crate::lands::SEATS;
use crate::places::{in_city, SHOPS_OF};

pub fn is_food(id: &str) -> bool {
    gear_of(id).is_none() && item(id).is_some_and(|i| i.kind != "potion" && (i.heal > 0.0 || matches!(i.id, "potato" | "egg" | "flour" | "rice" | "spice")))
}
pub fn is_potion(id: &str) -> bool {
    item(id).is_some_and(|i| i.kind == "potion")
}
pub fn is_metal(id: &str) -> bool {
    gear_of(id).is_some() || item(id).is_some_and(|i| i.kind == "ore" || matches!(i.id, "gem" | "scale"))
}
/// Ore, coal, and hides or logs. Grows with the tier, and with the manner it is made in.
pub fn forge_need(n: usize, slot: char) -> Vec<(&'static str, u32)> {
    let t = crate::arms::tier(n);
    let more = crate::arms::manner(slot, n).needs;
    let u = t as u32;
    let mut n = vec![(ORE[t], 3 + (t as f32 * 1.1) as u32 + if slot == 'a' { 2 } else { 0 }), ("coal", 2 + u / 2)];
    n.push(if slot == 'a' { ("hide", 2 + u / 3) } else { ("log", 1 + u / 4) });
    if t == 6 || t > 11 {
        n.push(("scale", if t == 13 { 12 } else if t == 12 { 6 } else { 3 }));
    }
    if t > 7 {
        n.push(("gem", u - 6));
    }
    for (id, k) in more {
        match n.iter_mut().find(|q| q.0 == *id) { Some(q) => q.1 += k, None => n.push((id, *k)) }
    }
    n
}
/// How skilled a smith has to be. Whatever is not made in the plain manner takes a little more.
pub fn forge_level(n: usize) -> u32 {
    ((crate::arms::tier(n) as f32 - 1.0) * 1.7 + if n >= crate::arms::TIERS { 2.0 } else { 0.0 }).round().clamp(0.0, 20.0) as u32
}
/// Seconds in one hour of trade.
pub const HOUR: f64 = 45.0;
/// Purse at the start, income each hour, and the most it holds.
pub fn purse_of(kind: &str) -> (f64, f64, f64) {
    match kind {
        "kitchen" => (700.0, 46.0, 3500.0),
        "apothecary" => (1500.0, 85.0, 9000.0),
        k if goods(k).is_some() => (260.0, 24.0, 1200.0),
        "smithy" => (4000.0, 160.0, 60000.0),
        // what the village itself can spare, and nothing comes of its own accord
        "store" => (80.0, 0.0, 600.0),
        _ => (6000.0, 0.0, 1e9),
    }
}
/// What houses, stores, squares and palisades are built of.
pub const BUILT_OF: [&str; 2] = ["log", "stone"];
/// The name a village keeps the books of its store under, and which village a name belongs to.
pub fn village_id(v: usize) -> &'static str {
    static ALL: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    &ALL.get_or_init(|| (0..crate::goods::VILLAGES_HANDS).map(|v| format!("v{}", v + crate::routes::VILLAGES)).collect())[v]
}
pub fn village_of(city: &str) -> Option<usize> {
    (0..crate::goods::VILLAGES_HANDS).find(|v| village_id(*v) == city)
}
pub fn takes(kind: &str, id: &str) -> bool {
    if kind == "store" {
        return BUILT_OF.contains(&id) || crate::goods::LARDER.iter().any(|l| l.0 == id);
    }
    // whoever brings what a shop works with is always welcome
    !matches!(kind, "flowers" | "stewpot" | "pots") && (buys(kind, id) || crate::goods::uses(kind, id))
}
/// What belongs to a trade, and is sold on as it is.
fn buys(kind: &str, id: &str) -> bool {
    match kind {
        "flowers" | "stewpot" | "pots" => false,
        "kitchen" => is_food(id),
        "apothecary" => is_potion(id) || matches!(id, "herb" | "shroom" | "jelly" | "rune"),
        "smithy" => is_metal(id),
        // a fish seller buys fish
        "fishery" => item(id).is_some_and(|i| i.kind == "fish"),
        k => goods(k).is_none_or(|l| l.iter().any(|g| g.0 == id)),
    }
}
/// Nobody sells what does not belong to their trade, even if some of it is left on a shelf from before. The Guild sells on
/// whatever it is brought.
pub fn sells(kind: &str, id: &str) -> bool {
    if kind == "store" {
        // whatever some village grows, and what it has fetched from town. What lies there is another matter
        return crate::goods::CROFTS.iter().any(|c| c.contains(&id)) || crate::goods::LARDER.iter().any(|l| l.0 == id);
    }
    match goods(kind) {
        Some(l) => l.iter().any(|g| g.0 == id) || buys(kind, id),
        None => kind == "guild" || buys(kind, id),
    }
}
/// A stall on the market sells what lies on its table, and nothing else: what it has, and how many when it is full.
pub fn goods(kind: &str) -> Option<&'static [(&'static str, u32)]> {
    Some(match kind {
        "fruit" => &[("apple", 14), ("pear", 10), ("orange", 8), ("plum", 10), ("grapes", 6), ("berries", 5)],
        "greens" => &[("carrot", 12), ("potato", 14), ("cabbage", 8), ("onion", 10), ("button", 8), ("spice", 3)],
        "fishery" => &[("roach", 7), ("perch", 5), ("trout", 4), ("pike", 2), ("salmon", 1), ("fish_h", 2)],
        "bakery" => &[("bread", 12), ("tart", 3), ("pie", 2), ("pancakes", 2), ("toast", 3), ("flour", 8)],
        "dairy" => &[("cheese", 9), ("milk", 8), ("egg", 14)],
        "pots" => &[("water", 10), ("cider", 6), ("honey", 3), ("milk", 3)],
        "flowers" => &[("posy", 8), ("herb", 6), ("tea", 4)],
        "stewpot" => &[("stew", 8), ("broth", 4), ("bread", 6), ("ale", 9)],
        _ => return None,
    })
}
/// Which town one is in, by the name its shops go under.
pub fn town_id(x: f32, z: f32, m: f32) -> &'static str {
    if in_city(x, z, m) {
        return "empire";
    }
    SEATS.iter().position(|c| (x - c.x as f32).hypot(z - c.z as f32) < c.r as f32 + m).map_or("empire", |i| SHOPS_OF[i])
}
pub fn size(city: &str) -> f64 {
    match city {
        "empire" => 2.4,
        "elf" | "beast" | "human" => 1.5,
        _ => 1.0,
    }
}
/// What the kitchen of a town is known for.
pub fn specials(city: &str) -> &'static [&'static str] {
    match city {
        "elf" | "lunareth" => &["salad", "tea", "sorbet", "dumplings"],
        "beast" => &["curry", "noodles", "shroom_s", "fish_h"],
        "human" => &["chowder", "riceballs", "tea", "potato_b"],
        _ => &["pie", "pancakes", "tart", "broth", "omelette"],
    }
}
pub const PANTRY: [&str; 10] = ["potato", "carrot", "egg", "flour", "milk", "cheese", "button", "honey", "spice", "rice"];
pub const COOKED: [&str; 5] = ["small_c", "game_c", "small_c", "wolf_c", "fish_c"];
pub const BREWED: [&str; 24] = ["potion", "energy", "mana", "mana", "antidote", "might", "swift", "ember", "iron_p", "potion2", "mana2", "mystery", "mystery", "giggle", "fizz", "charm", "cloud", "tiny_p", "float", "mischief", "thunder", "giant_p", "honey_p", "hiccup"];

// ---------- the books of the shops ----------
use crate::books::Books;
use crate::rooms::*;

/// The key of a buyer's books, opened with some goods the first time.
pub fn open_books(b: &mut impl Books, kind: &str, city: &str) -> String {
    let city = if kind == "guild" { "empire" } else { city };
    let k = format!("{city}.{kind}");
    if kind == "apothecary" && !b.on(&format!("energy.stock.{k}")) {
        b.set(&format!("stock.{k}.energy"), 6.);
        b.set(&format!("energy.stock.{k}"), 1.);
    }
    if b.on(&format!("open.{k}")) {
        return k;
    }
    b.set(&format!("open.{k}"), 1.0);
    b.set(&format!("store.{k}"), (purse_of(kind).0 * size(city)).round());
    let rice = matches!(city, "beast" | "human");
    let l: Vec<(&str, u32)> = match kind {
        "kitchen" => {
            let mut l = vec![("bread", 9), ("apple", 10), ("ale", 10), ("stew", 4), ("small_c", 3), ("potato", 8), ("carrot", 8), ("egg", 8), ("flour", 5), ("milk", 5), ("cheese", 4), ("button", 6), ("honey", 3), ("spice", if city == "beast" { 8 } else { 2 }), ("rice", if rice { 7 } else { 2 }), ("toast", 2)];
            l.extend(specials(city).iter().map(|s| (*s, 2)));
            l
        }
        "apothecary" => vec![("potion~0", 4), ("potion", 3), ("mana~0", 3), ("mana", 2), ("antidote", 3), ("might~0", 2), ("ember", 2), ("swift", 1), ("mystery", 3), ("giggle", 2), ("fizz", 2), ("charm", 1), ("cloud", 1), ("tiny_p~0", 1)],
        "smithy" => vec![("iron", 3), ("copper", 5), ("coal", 8)],
        k => goods(k).unwrap_or(&[]).to_vec(),
    };
    for (id, n) in l {
        b.set(&format!("stock.{k}.{id}"), n as f64);
    }
    k
}
pub fn stock(b: &impl Books, k: &str, id: &str) -> f32 {
    b.get(&format!("stock.{k}.{id}")) as f32
}
/// Scarce goods cost more, heaps cost less.
pub fn buy_price(b: &impl Books, k: &str, id: &str) -> u32 {
    let base = if price(id) > 0 { price(id) as f32 } else { worth(id) as f32 * 2.1 };
    ((base * (1.35 - stock(b, k, id) * 0.05).clamp(0.85, 1.35)).round() as u32).max(1)
}
/// What they give for it. A craftsman gets more from those who know the trade.
pub fn sell_price(b: &impl Books, k: &str, kind: &str, id: &str, cls: &str, merchant: bool) -> u32 {
    let d = if kind == "guild" {
        if merchant { 1.10 } else { 0.85 }
    } else if goods(kind).is_some() {
        (0.65 - stock(b, k, id) * 0.025).clamp(0.30, 0.65)
    } else {
        (1.3 - stock(b, k, id) * 0.07).clamp(0.55, 1.3)
    };
    let own = matches!((kind, cls), ("apothecary", "alchemist") | ("kitchen", "hunter") | ("smithy", "smith"));
    ((worth(id) as f32 * d * if own { 1.15 } else { 1.0 }).round() as u32).max(1)
}
/// One hour of trade everywhere. `level` decides which potions are brewed.
pub fn trade_hour(b: &mut impl Books, level: u32, roll: &mut dyn FnMut() -> f32) {
    let below = |r: &mut dyn FnMut() -> f32, n: usize| ((r() * n as f32) as usize).min(n - 1);
    let shops: Vec<String> = b.list("open.").into_iter().map(|k| k.0).collect();
    for k in &shops {
        let Some((city, kind)) = k.split_once('.') else { continue };
        if kind == "store" {
            continue;
        }
        let (_, income, cap) = purse_of(kind);
        let big = size(city);
        let gold = (b.get(&format!("store.{k}")) + (income * big).round()).min(cap * big);
        b.set(&format!("store.{k}"), gold);
        if !crate::goods::shops(city).contains(&kind) {
            continue;
        }
        crate::goods::work(b, kind, city, level, roll);
        // the townsfolk buy most of what lies out, but a potion or a sack of coal is not for every day
        if kind != "guild" {
            let eager = if matches!(kind, "apothecary" | "smithy") { 0.1 } else { 0.4 };
            let l: Vec<String> = b.list(&format!("stock.{k}.")).into_iter().map(|i| i.0).filter(|id| sells(kind, id)).collect();
            for _ in 0..(2.0 + big).ceil() as usize {
                if l.is_empty() || roll() > eager {
                    continue;
                }
                let id = &l[below(roll, l.len())];
                if stock(b, k, id) > 0.0 {
                    let c = if price(id) > 0 { price(id) as f64 } else { worth(id) as f64 * 1.6 }.round().min(400.0);
                    let g = (b.get(&format!("store.{k}")) + c).min(cap * big);
                    b.set(&format!("store.{k}"), g);
                    b.add(&format!("stock.{k}.{id}"), -1.0);
                }
            }
        }
    }
    // the Guild sells on to those who can pay
    let g = open_books(b, "guild", "empire");
    let mut l: Vec<String> = b.list(&format!("stock.{g}.")).into_iter().filter(|i| i.1 > 0.0).map(|i| i.0).collect();
    l.sort_by_key(|id| std::cmp::Reverse(worth(id)));
    let mut sold = 0;
    for id in &l {
        for k in &shops {
            if sold >= 5 || k == &g || k.ends_with(".store") || stock(b, &g, id) < 1.0 || !takes(k.split('.').nth(1).unwrap_or(""), id) {
                continue;
            }
            let c = (worth(id) as f64 * 1.12).round();
            if b.get(&format!("store.{k}")) > c * 1.4 {
                b.add(&format!("store.{k}"), -c);
                b.add(&format!("store.{g}"), c);
                b.add(&format!("stock.{g}.{id}"), -1.0);
                b.add(&format!("stock.{k}.{id}"), 1.0);
                sold += 1;
            }
        }
    }
    // rare things go to collectors from abroad, now and then
    if let Some(id) = l.first().filter(|_| roll() < 0.25) {
        if stock(b, &g, id) >= 1.0 {
            b.add(&format!("store.{g}"), (worth(id) as f64 * 1.2).round());
            b.add(&format!("stock.{g}.{id}"), -1.0);
        }
    }
    if b.get(&format!("store.{g}")) < 1200.0 {
        b.add(&format!("store.{g}"), 90.0);
    }
}

// ---------- shops of one's own ----------
pub fn lot_key(l: usize) -> String {
    format!("lot.{}", LOTS[l].id)
}
pub fn lot(id: &str) -> Option<usize> {
    LOTS.iter().position(|l| l.id == id)
}
pub fn shelves(b: &impl Books, l: usize) -> Vec<(String, u32)> {
    b.list(&format!("goods.{}.", LOTS[l].id)).into_iter().filter(|g| g.1 > 0.0).map(|g| (g.0, g.1 as u32)).collect()
}
pub fn room(items: &[Piece]) -> u32 {
    items.iter().map(|i| i.def().room).sum()
}
/// What a floor or the paper on a wall costs, and how much more pleasant it makes a room.
pub fn finish(t: &[(&str, &str, u32, f32)], id: &str) -> (f64, f32) {
    t.iter().find(|f| f.0 == id).map_or((0.0, 0.0), |f| (f.2 as f64, f.3))
}
/// How inviting it is: every further piece of the same kind counts a little less.
pub fn charm(b: &impl Books, l: usize, items: &[Piece]) -> f32 {
    let k = lot_key(l);
    let mut seen = [0u32; FURNITURE.len()];
    let mut sum = finish(&FLOORS, b.word(&format!("{k}.floor"))).1 + finish(&WALLS, b.word(&format!("{k}.wall"))).1;
    for i in items {
        seen[i.k] += 1;
        sum += i.def().charm / (1.0 + seen[i.k] as f32 * 0.35);
    }
    sum
}
pub fn shelf_price(b: &impl Books, l: usize, id: &str) -> u32 {
    let base = if price(id) > 0 { price(id) as f32 * 0.85 } else { worth(id) as f32 * 1.3 };
    ((base * b.get(&format!("{}.markup", lot_key(l))) as f32).round() as u32).max(1)
}
/// Money in the till, and a line in the book.
pub fn sold(b: &mut impl Books, l: usize, id: &str, c: u32) {
    let k = lot_key(l);
    b.add(&format!("{k}.till"), c as f64);
    let log = format!("{k}.log");
    let new = std::iter::once(format!("{}|{c}", item_name(id))).chain(b.word(&log).split(';').filter(|t| !t.is_empty()).map(String::from)).take(8).collect::<Vec<_>>().join(";");
    b.say(&log, &new);
}
/// Customers look in. How inviting it is decides how many, and the prices how many buy. Gives how many bought
/// something, and for how much.
pub fn customers(b: &mut impl Books, l: usize, items: &[Piece], dark: bool, roll: &mut dyn FnMut() -> f32) -> (u32, u32) {
    let k = lot_key(l);
    let kinds = shelves(b, l).len();
    if !b.on(&k) || kinds == 0 || !items.iter().any(|i| matches!(i.def().id, "counter" | "corner")) {
        return (0, 0);
    }
    let guests = if LOTS[l].city == "empire" { 1.6 } else { 0.9 } + charm(b, l, items) * 0.07 + (kinds as f32 * 0.22).min(2.0) - if dark { 1.2 } else { 0.0 };
    let markup = b.get(&format!("{k}.markup")) as f32;
    let (mut n, mut sum, mut i) = (0, 0, 0.0);
    while i < guests && roll() <= guests - i {
        i += 1.0;
        let have = shelves(b, l);
        if have.is_empty() {
            break;
        }
        let id = have[((roll() * have.len() as f32) as usize).min(have.len() - 1)].0.clone();
        let c = shelf_price(b, l, &id);
        let rich = if c > 20000 { 0.12 } else if c > 2000 { 0.35 } else { 1.0 };
        if roll() > (1.55 - markup * 0.62).clamp(0.06, 0.95) * rich {
            continue;
        }
        b.add(&format!("goods.{}.{id}", LOTS[l].id), -1.0);
        sold(b, l, &id, c);
        (n, sum) = (n + 1, sum + c);
    }
    (n, sum)
}
/// What came of it when the rent was due.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rent {
    /// Paid, so much of it from the tenant's own purse.
    Paid(f64),
    /// So much was there, and it was not enough. The locks are changed after so many days more.
    Owing(f64, u32),
    /// The landlord has had enough.
    Out(f64),
}
/// Rent is due once every day, from the till first and then from the purse. Three days in debt and the locks are
/// changed. Nothing happens on a day that is paid already.
pub fn rent_day(b: &mut impl Books, l: usize, purse: f64) -> Option<Rent> {
    let (k, day) = (lot_key(l), b.get("day"));
    if !b.on(&k) || b.get(&format!("{k}.paid")) >= day {
        return None;
    }
    b.set(&format!("{k}.paid"), day);
    let due = LOTS[l].rent as f64;
    let till = b.get(&format!("{k}.till")).clamp(0.0, due);
    b.add(&format!("{k}.till"), -till);
    let own = purse.clamp(0.0, due - till).floor();
    if till + own >= due {
        b.set(&format!("{k}.debt"), 0.0);
        return Some(Rent::Paid(own));
    }
    let d = b.add(&format!("{k}.debt"), 1.0);
    Some(if d >= 3.0 { Rent::Out(own) } else { Rent::Owing(own, 3 - d as u32) })
}
/// The lease is over: everything in the shop is forgotten. Gives what stood on the shelves and what lay in the till.
pub fn vacate(b: &mut impl Books, l: usize) -> (Vec<(String, u32)>, f64) {
    let k = lot_key(l);
    let left = (shelves(b, l), b.get(&format!("{k}.till")).max(0.0));
    b.set(&k, 0.0);
    b.forget(&format!("{k}."));
    b.forget(&format!("goods.{}.", LOTS[l].id));
    left
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::books::Hero;
    #[test]
    fn everybody_sells_what_belongs_to_their_trade_and_nothing_else() {
        let mut b = Hero::default();
        let mut n = 7u32;
        for city in ["empire", "beast", "human", "goosegate"] {
            for kind in ["kitchen", "apothecary", "smithy", "fruit", "greens", "fishery", "bakery", "dairy", "pots", "flowers", "stewpot"] {
                open_books(&mut b, kind, city);
            }
        }
        // some weeks go by
        for _ in 0..400 {
            trade_hour(&mut b, 30, &mut || {
                n = n.wrapping_mul(1664525).wrapping_add(1013904223);
                (n >> 8) as f32 / (1u32 << 24) as f32
            });
        }
        for (k, _) in b.list("stock.") {
            let l: Vec<&str> = k.splitn(3, '.').collect();
            assert!(sells(l[1], l[2]) || crate::goods::uses(l[1], l[2]), "{} is with the {} in {}", l[2], l[1], l[0]);
        }
        for (kind, id) in [("fruit", "bread"), ("fruit", "carrot"), ("apothecary", "bread"), ("apothecary", "stew"), ("kitchen", "potion"), ("stewpot", "onion"), ("dairy", "honey"), ("smithy", "apple"), ("bakery", "apple")] {
            assert!(!sells(kind, id), "the {kind} has no business with {id}");
        }
    }
}
