//! Trade. Every town has buyers with a purse and shelves of their own: the kitchen, the apothecary, the smithy, and
//! in the capital the Guild, which takes everything as long as the money lasts. The townsfolk buy and bring in goods too.

use super::craft::{is_food, is_metal, is_potion};
use super::kinds::*;
use super::*;
use crate::world::data::SEATS;
use crate::world::map::{in_city, SHOPS_OF};

/// Seconds in one hour of trade.
const HOUR: f64 = 45.0;
/// Purse at the start, income each hour, and the most it holds.
fn purse_of(kind: &str) -> (f64, f64, f64) {
    match kind {
        "kitchen" => (700.0, 46.0, 3500.0),
        "apothecary" => (1500.0, 85.0, 9000.0),
        k if goods(k).is_some() => (260.0, 24.0, 1200.0),
        "smithy" => (4000.0, 160.0, 60000.0),
        _ => (6000.0, 0.0, 1e9),
    }
}
pub fn shop_name(kind: &str) -> &'static str {
    match kind {
        "kitchen" => "The kitchen",
        "apothecary" => "The apothecary",
        "smithy" => "The smithy",
        "fruit" => "The fruit stall",
        "greens" => "The greengrocer",
        "fishery" => "The fish stall",
        "bakery" => "The baker",
        "dairy" => "The cheese stall",
        "pots" => "The potter",
        "flowers" => "The flower stall",
        "stewpot" => "The stew pot",
        _ => "The Guild",
    }
}
pub fn takes(kind: &str, id: &str) -> bool {
    match kind {
        "kitchen" => is_food(id),
        "apothecary" => is_potion(id) || matches!(id, "herb" | "shroom" | "jelly" | "rune"),
        "smithy" => is_metal(id),
        // a fish seller buys fish
        "fishery" => item(id).is_some_and(|i| i.kind == "fish"),
        k => goods(k).is_none_or(|l| l.iter().any(|g| g.0 == id)),
    }
}
/// A stall on the market sells what lies on its table, and nothing else: what it has, and how many when it is full.
pub fn goods(kind: &str) -> Option<&'static [(&'static str, u32)]> {
    Some(match kind {
        "fruit" => &[("apple", 14), ("pear", 10), ("orange", 8), ("plum", 10), ("grapes", 6), ("berries", 5)],
        "greens" => &[("carrot", 12), ("potato", 14), ("cabbage", 8), ("onion", 10), ("button", 8), ("spice", 3)],
        "fishery" => &[("roach", 7), ("perch", 5), ("trout", 4), ("pike", 2), ("salmon", 1), ("fish_h", 2)],
        "bakery" => &[("bread", 12), ("tart", 3), ("pie", 2), ("pancakes", 2), ("toast", 3), ("flour", 8)],
        "dairy" => &[("cheese", 9), ("milk", 8), ("egg", 14), ("honey", 6)],
        "pots" => &[("water", 10), ("cider", 6), ("honey", 3), ("milk", 3)],
        "flowers" => &[("posy", 8), ("herb", 6), ("tea", 4), ("honey", 3)],
        "stewpot" => &[("stew", 8), ("broth", 4), ("bread", 6), ("ale", 9), ("onion", 5), ("potato", 6)],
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
fn size(city: &str) -> f64 {
    match city {
        "empire" => 2.4,
        "elf" | "beast" | "human" => 1.5,
        _ => 1.0,
    }
}
/// What the kitchen of a town is known for.
fn specials(city: &str) -> &'static [&'static str] {
    match city {
        "elf" | "lunareth" => &["salad", "tea", "sorbet", "dumplings"],
        "beast" => &["curry", "noodles", "shroom_s", "fish_h"],
        "human" => &["chowder", "riceballs", "tea", "potato_b"],
        _ => &["pie", "pancakes", "tart", "broth", "omelette"],
    }
}
const PANTRY: [&str; 10] = ["potato", "carrot", "egg", "flour", "milk", "cheese", "button", "honey", "spice", "rice"];
const COOKED: [&str; 5] = ["small_c", "game_c", "small_c", "wolf_c", "fish_c"];
const BREWED: [&str; 24] = ["potion", "energy", "mana", "mana", "antidote", "might", "swift", "ember", "iron_p", "potion2", "mana2", "mystery", "mystery", "giggle", "fizz", "charm", "cloud", "tiny_p", "float", "mischief", "thunder", "giant_p", "honey_p", "hiccup"];

impl Play {
    pub fn town(&self) -> &'static str {
        let p = self.men[0].pos;
        town_id(p.x, p.z, 10.0)
    }
    /// The key of a buyer's books, opened with some goods the first time.
    fn books(&mut self, kind: &str, city: &str) -> String {
        let city = if kind == "guild" { "empire" } else { city };
        let k = format!("{city}.{kind}");
        if kind == "apothecary" && !self.s.on(&format!("energy.stock.{k}")) {
            self.s.set(&format!("stock.{k}.energy"), 6.);
            self.s.set(&format!("energy.stock.{k}"), 1.);
        }
        if self.s.on(&format!("open.{k}")) {
            return k;
        }
        self.s.set(&format!("open.{k}"), 1.0);
        self.s.set(&format!("store.{k}"), (purse_of(kind).0 * size(city)).round());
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
            self.s.set(&format!("stock.{k}.{id}"), n as f64);
        }
        k
    }
    fn stock_at(&self, k: &str, id: &str) -> f32 {
        self.s.f(&format!("stock.{k}.{id}"))
    }
    /// What a buyer in this town has on the shelf.
    pub fn stock_of(&mut self, kind: &str) -> Vec<(String, u32)> {
        let k = self.books(kind, self.town());
        let mut l: Vec<(String, u32)> = self.s.all(&format!("stock.{k}.")).filter(|(_, n)| *n > 0.0).map(|(id, n)| (id.to_string(), n as u32)).filter(|(id, _)| gear_of(id).is_some() || item(id).is_some()).collect();
        l.sort_by_key(|(id, _)| (id.split('~').next().unwrap_or("").to_string(), grade_of(id)));
        l
    }
    pub fn purse(&mut self, kind: &str) -> f64 {
        let k = self.books(kind, self.town());
        self.s.get(&format!("store.{k}"))
    }
    /// Scarce goods cost more, heaps cost less.
    pub fn buy_price(&mut self, kind: &str, id: &str) -> u32 {
        let k = self.books(kind, self.town());
        let base = if price(id) > 0 { price(id) as f32 } else { worth(id) as f32 * 2.1 };
        ((base * (1.35 - self.stock_at(&k, id) * 0.05).clamp(0.85, 1.35)).round() as u32).max(1)
    }
    pub fn sell_price(&mut self, kind: &str, id: &str) -> u32 {
        let k = self.books(kind, self.town());
        let d = if kind == "guild" { 0.85 } else { (1.3 - self.stock_at(&k, id) * 0.07).clamp(0.55, 1.3) };
        let own = matches!((kind, self.men[0].cls.id), ("apothecary", "alchemist") | ("kitchen", "hunter") | ("smithy", "smith"));
        ((worth(id) as f32 * d * if own { 1.15 } else { 1.0 }).round() as u32).max(1)
    }
    /// Sells some. Gives how many the buyer could pay for, and what it came to.
    pub fn sell_to(&mut self, kind: &str, id: &str, n: u32) -> (u32, u32) {
        let k = self.books(kind, self.town());
        let (mut sold, mut sum) = (0, 0);
        while sold < n && self.s.have(id) > 0 {
            let c = self.sell_price(kind, id);
            if self.s.get(&format!("store.{k}")) < c as f64 {
                break;
            }
            self.s.add(&format!("store.{k}"), -(c as f64));
            self.s.add("gold", c as f64);
            self.give(id, -1);
            self.s.add(&format!("stock.{k}.{id}"), 1.0);
            sold += 1;
            sum += c;
        }
        if sold > 0 {
            self.snd("coin", None, 1.0);
            if kind == "apothecary" && is_potion(id) || kind != "guild" && is_food(id) || kind == "smithy" && gear_of(id).is_some() {
                self.s.add("deed.supplied", sold as f64);
            }
            self.store();
        }
        (sold, sum)
    }
    pub fn buy_from(&mut self, kind: &str, id: &str, n: u32) -> u32 {
        let k = self.books(kind, self.town());
        let mut got = 0;
        while got < n && self.stock_at(&k, id) > 0.0 {
            let c = self.buy_price(kind, id) as f64;
            if self.s.get("gold") < c {
                break;
            }
            self.s.add("gold", -c);
            self.s.add(&format!("store.{k}"), c);
            self.s.add(&format!("stock.{k}.{id}"), -1.0);
            self.supply(id, 1);
            got += 1;
        }
        if got > 0 {
            self.snd("coin", None, 1.0);
            self.store();
        }
        got
    }
    fn restore(&mut self, k: &str, id: &str, cap: f32, n: f64) {
        if self.stock_at(k, id) < cap {
            self.s.add(&format!("stock.{k}.{id}"), n);
        }
    }
    /// One hour of trade everywhere.
    pub fn trade_hour(&mut self) {
        let shops: Vec<String> = self.s.all("open.").map(|(k, _)| k.to_string()).collect();
        for k in &shops {
            let Some((city, kind)) = k.split_once('.') else { continue };
            let (_, income, cap) = purse_of(kind);
            let big = size(city);
            let gold = (self.s.get(&format!("store.{k}")) + (income * big).round()).min(cap * big);
            self.s.set(&format!("store.{k}"), gold);
            match kind {
                "kitchen" => {
                    self.restore(k, "bread", 10.0, 2.0);
                    self.restore(k, "ale", 10.0, 2.0);
                    self.restore(k, "apple", 10.0, 1.0);
                    if self.rng.f() < 0.5 {
                        self.restore(k, "stew", 5.0, 1.0);
                    }
                    if self.rng.f() < 0.4 {
                        let id = COOKED[self.rng.below(5)];
                        self.restore(k, id, 3.0, 1.0);
                    }
                    for _ in 0..3 {
                        let id = PANTRY[self.rng.below(10)];
                        self.restore(k, id, 9.0, 2.0);
                    }
                    if self.rng.f() < 0.6 {
                        let l = specials(city);
                        let id = l[self.rng.below(l.len())];
                        self.restore(k, id, 3.0, 1.0);
                    }
                }
                "apothecary" if self.rng.f() < 0.55 => {
                    let id = BREWED[self.rng.below(BREWED.len())];
                    if self.s.level() + 3 >= item(id).map_or(1, |i| i.lv) {
                        let thin = self.rng.f() < 0.72;
                        self.restore(k, &if thin { format!("{id}~0") } else { id.into() }, 4.0, 1.0);
                    }
                }
                "smithy" if self.rng.f() < 0.6 => {
                    let id = ["copper", "coal", "iron", "coal"][self.rng.below(4)];
                    self.restore(k, id, 8.0, 1.0);
                }
                // a cart comes in with some of everything
                kind => for &(id, full) in goods(kind).unwrap_or(&[]) {
                    if self.rng.f() < 0.55 {
                        self.restore(k, id, full as f32, 1.0 + (full / 5) as f64);
                    }
                },
            }
            // the townsfolk buy most of what lies out
            if kind != "guild" {
                let l: Vec<String> = self.s.all(&format!("stock.{k}.")).map(|i| i.0.to_string()).collect();
                for _ in 0..(2.0 + big).ceil() as usize {
                    if l.is_empty() || self.rng.f() > 0.4 {
                        continue;
                    }
                    let id = &l[self.rng.below(l.len())];
                    if self.stock_at(k, id) > 0.0 {
                        let c = if price(id) > 0 { price(id) as f64 } else { worth(id) as f64 * 1.6 }.round().min(400.0);
                        let g = (self.s.get(&format!("store.{k}")) + c).min(cap * big);
                        self.s.set(&format!("store.{k}"), g);
                        self.s.add(&format!("stock.{k}.{id}"), -1.0);
                    }
                }
            }
        }
        // the Guild sells on to those who can pay
        let g = self.books("guild", "empire");
        let mut l: Vec<String> = self.s.all(&format!("stock.{g}.")).filter(|i| i.1 > 0.0).map(|i| i.0.to_string()).collect();
        l.sort_by_key(|id| std::cmp::Reverse(worth(id)));
        let mut sold = 0;
        for id in &l {
            for k in &shops {
                if sold >= 5 || k == &g || self.stock_at(&g, id) < 1.0 || !takes(k.split('.').nth(1).unwrap_or(""), id) {
                    continue;
                }
                let c = (worth(id) as f64 * 1.12).round();
                if self.s.get(&format!("store.{k}")) > c * 1.4 {
                    self.s.add(&format!("store.{k}"), -c);
                    self.s.add(&format!("store.{g}"), c);
                    self.s.add(&format!("stock.{g}.{id}"), -1.0);
                    self.s.add(&format!("stock.{k}.{id}"), 1.0);
                    sold += 1;
                }
            }
        }
        // rare things go to collectors from abroad, now and then
        if let Some(id) = l.first().filter(|_| self.rng.f() < 0.25) {
            if self.stock_at(&g, id) >= 1.0 {
                self.s.add(&format!("store.{g}"), (worth(id) as f64 * 1.2).round());
                self.s.add(&format!("stock.{g}.{id}"), -1.0);
            }
        }
        if self.s.get(&format!("store.{g}")) < 1200.0 {
            self.s.add(&format!("store.{g}"), 90.0);
        }
        self.shops_hour();
    }
    pub fn trade_update(&mut self, dt: f32) {
        for k in ["kitchen", "apothecary", "smithy", "guild"] {
            if self.keeps_shop() && !self.s.on(&format!("open.empire.{k}")) {
                self.books(k, "empire");
            }
        }
        // on a server one of those who are there does this for everybody
        if self.keeps_shop() && self.s.add("trade.t", dt as f64) > HOUR {
            self.s.add("trade.t", -HOUR);
            self.trade_hour();
        }
    }
}
