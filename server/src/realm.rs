//! The world itself, as far as the server knows it: the hour, the weather, and what everybody shares.

use lore::Books;
use std::collections::{BTreeMap, BTreeSet};
use wire::*;

struct Sky {
    t: [f64; 2],
    next: &'static [(u8, f64)],
}
/// Clear, windy, overcast, rain and storm, as the game knows them.
const SKIES: [Sky; 5] = [
    Sky { t: [200., 420.], next: &[(1, 5.), (2, 4.)] },
    Sky { t: [120., 260.], next: &[(0, 4.), (2, 4.)] },
    Sky { t: [70., 170.], next: &[(3, 6.), (0, 3.), (1, 2.)] },
    Sky { t: [130., 280.], next: &[(2, 5.), (4, 3.), (0, 2.)] },
    Sky { t: [70., 150.], next: &[(3, 6.), (1, 2.)] },
];
pub const NAMES: [&str; 5] = ["clear", "windy", "overcast", "rain", "storm"];
/// No world holds more names than this. The game knows of about twenty thousand.
const MOST: usize = 100_000;

pub struct Realm {
    pub clock: f64,
    pub day: f64,
    pub sky: u8,
    left: f64,
    seed: u64,
    pub numbers: BTreeMap<String, f64>,
    pub words: BTreeMap<String, String>,
    /// Names of what has changed since everybody was last told.
    pub news: (BTreeSet<String>, BTreeSet<String>),
}
/// The same books the game keeps when somebody plays alone.
impl Books for Realm {
    fn get(&self, k: &str) -> f64 {
        if k == "day" { self.day } else { self.numbers.get(k).copied().unwrap_or(0.0) }
    }
    fn set(&mut self, k: &str, v: f64) {
        let v = if world::counted(k) { v.max(0.0) } else { v };
        if v == self.get(k) || !v.is_finite() || !world::number(k) || !self.numbers.contains_key(k) && self.numbers.len() >= MOST {
            return;
        }
        if v == 0.0 { self.numbers.remove(k) } else { self.numbers.insert(k.into(), v) };
        self.news.0.insert(k.into());
    }
    fn word(&self, k: &str) -> &str {
        self.words.get(k).map_or("", |v| v)
    }
    fn say(&mut self, k: &str, v: &str) {
        if v == self.word(k) || !world::word(k) || v.len() > 40_000 || !self.words.contains_key(k) && self.words.len() >= 1000 {
            return;
        }
        let v = v.replace(['\n', '\r'], " ");
        if v.is_empty() { self.words.remove(k) } else { self.words.insert(k.into(), v) };
        self.news.1.insert(k.into());
    }
    fn list(&self, start: &str) -> Vec<(String, f64)> {
        self.numbers.range(start.to_string()..).take_while(|k| k.0.starts_with(start)).map(|(k, v)| (k[start.len()..].to_string(), *v)).collect()
    }
    fn forget(&mut self, start: &str) {
        let l: Vec<String> = self.list(start).into_iter().map(|k| format!("{start}{}", k.0)).collect();
        l.iter().for_each(|k| self.set(k, 0.0));
        let l: Vec<String> = self.words.keys().filter(|k| k.starts_with(start)).cloned().collect();
        l.iter().for_each(|k| self.say(k, ""));
    }
}
impl Realm {
    pub fn new(seed: u64) -> Realm {
        // four hundred years ago a king and a dragon swore to leave each other in peace
        Realm { clock: 0.08, day: 0.0, sky: 0, left: 240.0, seed: seed | 1, numbers: BTreeMap::from([("pact".into(), 1.0)]), words: BTreeMap::new(), news: Default::default() }
    }
    fn random(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn text(&self) -> String {
        let mut o = format!("clock {}\nday {}\nsky {}\n", self.clock, self.day, self.sky);
        for (k, v) in &self.numbers {
            o += &format!("# {k} {v}\n");
        }
        for (k, v) in &self.words {
            o += &format!("= {k} {v}\n");
        }
        o
    }
    pub fn recall(&mut self, t: &str) {
        self.numbers.clear();
        // from before there was more to remember than the hour
        if !t.lines().any(|l| l.starts_with("day ")) {
            self.numbers.insert("pact".into(), 1.0);
        }
        for l in t.lines() {
            let Some((k, v)) = l.split_once(' ') else { continue };
            match k {
                "clock" => self.clock = v.parse().ok().filter(|v| (0.0..1.0).contains(v)).unwrap_or(self.clock),
                "day" => self.day = v.parse().ok().filter(|v: &f64| v.is_finite() && *v >= 0.0).unwrap_or(self.day),
                "sky" => self.sky = v.parse().ok().filter(|v| *v < 5).unwrap_or(self.sky),
                "#" => {
                    if let Some((k, Ok(v))) = v.split_once(' ').map(|(k, v)| (k, v.parse::<f64>())) {
                        if v.is_finite() && world::number(k) {
                            self.numbers.insert(k.into(), v);
                        }
                    }
                }
                "=" => {
                    if let Some((k, v)) = v.split_once(' ').filter(|(k, _)| world::word(k)) {
                        self.words.insert(k.into(), v.into());
                    }
                }
                _ => {}
            }
        }
    }
    /// Every shop there is has something on its shelves from the first day.
    pub fn open_shops(&mut self) {
        for city in ["empire"].iter().chain(&lore::places::SHOPS_OF) {
            for kind in ["kitchen", "apothecary", "smithy", "fruit", "greens", "fishery", "bakery", "dairy", "pots", "flowers", "stewpot"] {
                lore::trade::open_books(self, kind, city);
            }
        }
        lore::trade::open_books(self, "guild", "empire");
        lore::goods::fill_barns(self);
    }
    /// An hour of trade, in the towns and in the shops of those who are there.
    pub fn trade(&mut self, level: u32, open: &[usize]) {
        let mut seed = Realm::new(self.random().to_bits());
        let mut roll = || (seed.random() as f32).min(0.999_999);
        eldoria::play::haul::hour(self, &mut roll);
        lore::trade::trade_hour(self, level, &mut roll);
        let dark = (0.66..0.93).contains(&self.clock);
        for l in open {
            let items = lore::rooms::read_items(self.word(&format!("{}.items", lore::trade::lot_key(*l))));
            lore::trade::customers(self, *l, &items, dark, &mut roll);
        }
    }
    /// A fresh number between nought and one.
    pub fn roll(&mut self) -> f64 {
        self.random()
    }
    /// Positive real-time deadlines hide harvested caps. On regrowth keep
    /// the negated timestamp as the shared seed for the next position.
    pub fn regrow(&mut self, now: f64) {
        let due: Vec<_> = self.numbers.range("picked.".to_string()..)
            .take_while(|(k, _)| k.starts_with("picked."))
            .filter(|(_, t)| **t > 1e9 && **t <= now)
            .map(|(k, t)| (k.clone(), -*t)).collect();
        for (k, t) in due { self.set(&k, t); }
    }
    /// Time passes. Gives whether the weather has turned, and what is over since the sun came up.
    pub fn tick(&mut self, dt: f64) -> (bool, Vec<String>) {
        self.clock += dt / DAY;
        let mut gone = Vec::new();
        if self.clock >= 1.0 {
            self.clock = self.clock.fract();
            self.day += 1.0;
            let day = self.day;
            gone = self.numbers.iter().filter(|(k, v)| world::over(k, **v, day)).map(|(k, _)| k.clone()).collect();
            gone.iter().for_each(|k| { self.numbers.remove(k); });
        }
        self.left -= dt;
        let turns = self.left <= 0.0;
        if turns {
            let next = SKIES[self.sky as usize].next;
            let mut r = self.random() * next.iter().map(|n| n.1).sum::<f64>();
            let to = next.iter().find(|n| { r -= n.1; r < 0.0 }).unwrap_or(&next[0]).0;
            self.weather(to);
        }
        (turns, gone)
    }
    pub fn weather(&mut self, to: u8) {
        self.sky = to.min(4);
        let [a, b] = SKIES[self.sky as usize].t;
        self.left = a + (b - a) * self.random();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mushroom_deadlines_survive_dawn_and_turn_into_location_seeds() {
        let mut r = Realm::new(5);
        let key = "picked.0,0.1";
        r.set(key, 1_800_001_200.);
        r.tick(DAY);
        r.regrow(1_800_001_199.);
        assert_eq!(r.get(key), 1_800_001_200.);
        r.regrow(1_800_001_200.);
        r.tick(DAY);
        assert_eq!(r.get(key), -1_800_001_200.);
    }
    #[test]
    fn time_goes_round_and_everything_is_remembered() {
        let mut r = Realm::new(5);
        r.set("felled.1,1.4", 1.0);
        r.add("stock.empire.kitchen.bread", 4.0);
        r.say("lot.mill.name", "The Crooked\nSpoon");
        let mut gone = vec![];
        for _ in 0..40_000 {
            gone.extend(r.tick(0.05).1);
            assert!((0.0..1.0).contains(&r.clock) && r.sky < 5);
        }
        assert_eq!((r.day, gone), (1.0, vec!["felled.1,1.4".to_string()]));
        let mut k = Realm::new(9);
        k.recall(&r.text());
        assert_eq!((r.clock, r.day, r.sky, &r.numbers, &r.words), (k.clock, k.day, k.sky, &k.numbers, &k.words));
        assert_eq!(k.words["lot.mill.name"], "The Crooked Spoon");
        k.recall("clock 7\nday -1\nsky 88\n# gold 5\n# pact NaN\nrubbish");
        assert_eq!((k.clock, k.day, k.sky, k.numbers.len()), (r.clock, r.day, r.sky, 0));
        // a world from the first version of the server
        k.recall("clock 0.5\nsky 1\n");
        assert_eq!(k.numbers["pact"], 1.0);
    }
    #[test]
    fn only_what_is_shared_can_be_changed() {
        let mut r = Realm::new(5);
        r.set("gold", 5.0);
        r.set("rival.1.elo", f64::NAN);
        r.say("cls", "mage");
        assert!(r.numbers.len() == 1 && r.words.is_empty() && r.news.0.is_empty());
        r.add("stock.a.b", -3.0);
        assert_eq!(r.get("stock.a.b"), 0.0, "a shelf cannot be emptier than empty");
        r.add("stock.a.b", 3.0);
        r.say("lot.lot1.owner", "Bo");
        assert_eq!((r.news.0.len(), r.news.1.len()), (1, 1));
        r.forget("stock.a");
        assert!(r.numbers.len() == 1 && r.news.0.contains("stock.a.b"));
    }
    #[test]
    fn the_shops_are_open_and_trade_goes_on() {
        let mut r = Realm::new(5);
        r.open_shops();
        assert!(r.get("stock.empire.kitchen.bread") > 0.0 && r.get("store.empire.guild") > 1000.0);
        // the shelves are filled by the wagons, and by nothing else
        for i in 0..9000 {
            use eldoria::play::{errands::Round, haul};
            r.tick(1.0);
            let mut l: Vec<f64> = (0..200).map(|_| r.roll()).collect();
            let now = r.day + r.clock;
            haul::rounds(&mut r, &mut Round { now, dt: 1.0, roll: &mut || l.pop().unwrap_or(0.5), seen: &|_| false, alive: &|_| true });
            if i % 45 == 0 {
                r.trade(20, &[]);
            }
        }
        assert!(r.numbers.iter().all(|(k, v)| v.is_finite() && *v >= 0.0 && world::number(k)));
        assert!(r.list("stock.empire.fruit.").len() > 3);
    }
}
