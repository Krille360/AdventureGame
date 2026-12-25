//! Trade. Every town has buyers with a purse and shelves of their own: the kitchen, the apothecary, the smithy, and
//! in the capital the Guild, which takes everything as long as the money lasts. The townsfolk buy and bring in goods too.

use super::craft::{is_food, is_potion};
pub use lore::trade::*;
use super::kinds::*;
use super::*;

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

impl Play {
    pub fn town(&self) -> &'static str {
        let p = self.men[0].pos;
        town_id(p.x, p.z, 10.0)
    }
    /// The key of a buyer's books, opened with some goods the first time. On a server they lie open already.
    fn books(&mut self, kind: &str, city: &str) -> String {
        if self.net.is_some() {
            return format!("{}.{kind}", if kind == "guild" { "empire" } else { city });
        }
        open_books(&mut self.s, kind, city)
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
        buy_price(&self.s, &k, id)
    }
    pub fn sell_price(&mut self, kind: &str, id: &str) -> u32 {
        let k = self.books(kind, self.town());
        sell_price(&self.s, &k, kind, id, self.men[0].cls.id, self.s.on("merchant"))
    }
    /// Sells some. Gives how many the buyer could pay for, and what it came to.
    pub fn sell_to(&mut self, kind: &str, id: &str, n: u32) -> (u32, u32) {
        let k = self.books(kind, self.town());
        if !takes(kind, id) || kind == "guild" && !self.s.on("adventurer") && !self.s.on("merchant") {
            return (0, 0);
        }
        let (mut sold, mut sum) = (0, 0);
        while sold < n && self.s.have(id) > 0 {
            let c = self.sell_price(kind, id);
            if self.s.get(&format!("store.{k}")) < c as f64 {
                break;
            }
            self.s.why(format!("sell {kind} {} {id}", k.split('.').next().unwrap()));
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
        while got < n && stock(&self.s, &k, id) > 0.0 {
            let c = self.buy_price(kind, id) as f64;
            if self.s.get("gold") < c {
                break;
            }
            self.s.why(format!("buy {kind} {} {id}", k.split('.').next().unwrap()));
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
    /// One hour of trade everywhere, and in one's own shops.
    pub fn trade_hour(&mut self) {
        let level = self.s.level();
        let rng = &mut self.rng;
        trade_hour(&mut self.s, level, &mut || rng.f());
        self.shops_hour();
    }
    pub fn trade_update(&mut self, dt: f32) {
        for k in ["kitchen", "apothecary", "smithy", "guild"] {
            if self.net.is_none() && !self.s.on(&format!("open.empire.{k}")) {
                self.books(k, "empire");
            }
        }
        // a server does this for everybody
        if self.net.is_none() && self.s.add("trade.t", dt as f64) > HOUR {
            self.s.add("trade.t", -HOUR);
            self.trade_hour();
        }
    }
}
