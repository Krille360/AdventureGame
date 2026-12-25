//! The world itself, as far as the server knows it: the hour, the weather, and what everybody shares.

use std::collections::BTreeMap;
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
}
impl Realm {
    pub fn new(seed: u64) -> Realm {
        // four hundred years ago a king and a dragon swore to leave each other in peace
        Realm { clock: 0.08, day: 0.0, sky: 0, left: 240.0, seed: seed | 1, numbers: BTreeMap::from([("pact".into(), 1.0)]), words: BTreeMap::new() }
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
    /// Changes a number. Gives what it has become, or nothing if that is not allowed.
    pub fn set(&mut self, k: &str, v: f64, more: bool) -> Option<f64> {
        if !world::number(k) || !world::free(k) || !self.numbers.contains_key(k) && self.numbers.len() >= MOST {
            return None;
        }
        let v = v + if more { self.numbers.get(k).copied().unwrap_or(0.0) } else { 0.0 };
        let v = if world::counted(k) { v.max(0.0) } else { v };
        if !v.is_finite() {
            return None;
        }
        if v == 0.0 { self.numbers.remove(k) } else { self.numbers.insert(k.into(), v) };
        Some(v)
    }
    pub fn say(&mut self, k: &str, t: &str) -> Option<String> {
        if !world::word(k) || !world::free(k) || t.len() > 40_000 || !self.words.contains_key(k) && self.words.len() >= 1000 {
            return None;
        }
        let t = t.replace(['\n', '\r'], " ");
        if t.is_empty() { self.words.remove(k) } else { self.words.insert(k.into(), t.clone()) };
        Some(t)
    }
    /// The shops somebody rented stand empty again. Gives the names of everything that is gone.
    pub fn vacate(&mut self, who: &str) -> (Vec<String>, Vec<String>) {
        let lots: Vec<String> = self.words.iter().filter(|(k, v)| k.ends_with(".owner") && *v == who).filter_map(|(k, _)| k.strip_prefix("lot.")?.strip_suffix(".owner").map(String::from)).collect();
        let hers = |k: &str| lots.iter().any(|l| {
            let of = |t: &str| k.strip_prefix(t).and_then(|k| k.strip_prefix(l.as_str())).is_some_and(|r| r.is_empty() || r.starts_with('.'));
            of("lot.") || of("goods.")
        });
        let n: Vec<String> = self.numbers.keys().filter(|k| hers(k)).cloned().collect();
        let w: Vec<String> = self.words.keys().filter(|k| hers(k)).cloned().collect();
        n.iter().for_each(|k| { self.numbers.remove(k); });
        w.iter().for_each(|k| { self.words.remove(k); });
        (n, w)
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
    fn time_goes_round_and_everything_is_remembered() {
        let mut r = Realm::new(5);
        r.set("felled.1,1.4", 1.0, false).unwrap();
        r.set("stock.empire.kitchen.bread", 4.0, true).unwrap();
        r.say("lot.mill.name", "The Crooked\nSpoon").unwrap();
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
        assert_eq!(r.set("gold", 5.0, false), None);
        assert_eq!(r.set("day", 5.0, false), None);
        assert_eq!(r.set("stock.a.b", -3.0, true), Some(0.0), "a shelf cannot be emptier than empty");
        assert_eq!(r.set("rival.1.elo", f64::MAX, true).and_then(|_| r.set("rival.1.elo", f64::MAX, true)), None);
        assert_eq!(r.say("cls", "mage"), None);
    }
    #[test]
    fn a_shop_is_let_again() {
        let mut r = Realm::new(5);
        for (l, o) in [("mill", "Mira"), ("mill2", "Bo")] {
            r.set(&format!("lot.{l}"), 1.0, false);
            r.set(&format!("goods.{l}.bread"), 3.0, false);
            r.say(&format!("lot.{l}.owner"), o);
        }
        let (n, w) = r.vacate("Mira");
        assert_eq!((n, w), (vec!["goods.mill.bread".to_string(), "lot.mill".into()], vec!["lot.mill.owner".to_string()]));
        assert!(r.numbers.contains_key("goods.mill2.bread"));
    }
}
