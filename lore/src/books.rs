//! Numbers and words under names: a saved hero, the world's memory, or both in one when somebody plays alone.

use std::collections::BTreeMap;

pub trait Books {
    fn get(&self, k: &str) -> f64;
    fn set(&mut self, k: &str, v: f64);
    fn word(&self, k: &str) -> &str;
    fn say(&mut self, k: &str, v: &str);
    /// All numbers whose names begin so, with the rest of the name.
    fn list(&self, start: &str) -> Vec<(String, f64)>;
    /// Forgets every number and word whose name begins so.
    fn forget(&mut self, start: &str);

    fn add(&mut self, k: &str, v: f64) -> f64 {
        let n = self.get(k) + v;
        self.set(k, n);
        n
    }
    fn on(&self, k: &str) -> bool {
        self.get(k) > 0.0
    }
    fn u(&self, k: &str) -> u32 {
        self.get(k).max(0.0) as u32
    }
}

/// A saved game as the server reads it: how somebody looks, line by line, and what is remembered about them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hero {
    pub name: String,
    pub look: Vec<String>,
    pub n: BTreeMap<String, f64>,
    pub t: BTreeMap<String, String>,
}
/// The lines a figure is written in.
const LOOK: [&str; 11] = ["body", "bust", "shape", "face", "features", "extra", "marks", "dress", "tailoring", "wear", "colours"];
/// The lines of a figure in a text, and nothing else that stands there.
pub fn look(t: &str) -> String {
    t.lines().filter(|l| figure(l)).take(LINES).map(|l| format!("{l}\n")).collect()
}
fn figure(line: &str) -> bool {
    LOOK.contains(&line.split(' ').next().unwrap_or_default()) && line.len() < 600
}
/// A figure has no more lines than this.
const LINES: usize = 24;
/// More names than this no hero has ever had.
const MOST: usize = 40_000;

impl Books for Hero {
    fn get(&self, k: &str) -> f64 {
        self.n.get(k).copied().unwrap_or(0.0)
    }
    fn set(&mut self, k: &str, v: f64) {
        if v == 0.0 || !v.is_finite() {
            self.n.remove(k);
        } else {
            self.n.insert(k.into(), v);
        }
    }
    fn word(&self, k: &str) -> &str {
        self.t.get(k).map_or("", |v| v)
    }
    fn say(&mut self, k: &str, v: &str) {
        if v.is_empty() {
            self.t.remove(k);
        } else {
            self.t.insert(k.into(), v.into());
        }
    }
    fn list(&self, start: &str) -> Vec<(String, f64)> {
        self.n.range(start.to_string()..).take_while(|k| k.0.starts_with(start)).map(|(k, v)| (k[start.len()..].to_string(), *v)).collect()
    }
    fn forget(&mut self, start: &str) {
        self.n.retain(|k, _| !k.starts_with(start));
        self.t.retain(|k, _| !k.starts_with(start));
    }
}
/// The home waystone of a new character, shared with the client.
pub fn home_stone(people: &str) -> usize {
    let name = match people {
        "elf" => "Sylvanor",
        "beast" => "Thornfang",
        "dwarf" => "Khazrun",
        "demon" | "orc" => "Cinderhollow",
        _ => "Lightholm",
    };
    crate::lands::SHRINES.iter().position(|s| s.0 == name).unwrap_or(0)
}

impl Hero {
    /// Somebody who has just been thought of.
    pub fn fresh(name: &str, cls: &str, people: &str) -> Hero {
        let mut h = Hero { name: name.into(), ..Default::default() };
        for (k, v) in [("gold", 60.), ("bag.potion", 3.), ("food", 100.), ("water", 100.), ("warmth", 100.), ("clock", 0.08), ("pact", 1.), ("pvp", 1.)] {
            h.set(k, v);
        }
        h.set(&format!("found.{}", home_stone(people)), 1.);
        for (k, v) in [("cls", cls), ("people", people), ("rank", "F"), ("quick.0", "potion"), ("quick.1", "mana")] {
            h.say(k, v);
        }
        h
    }
    pub fn read(t: &str) -> Option<Hero> {
        let mut h = Hero::default();
        let mut l = t.lines();
        l.next()?.strip_prefix("eldoria ")?.parse::<u32>().ok()?;
        for line in l {
            let (k, v) = line.split_once(' ').unwrap_or((line, ""));
            match k {
                "name" if h.name.is_empty() => h.name = v.into(),
                "#" => {
                    if let Some((k, v)) = v.split_once(' ') {
                        if let Some(v) = v.parse::<f64>().ok().filter(|v| v.is_finite()) {
                            h.set(k, v);
                        }
                    }
                }
                "=" => {
                    if let Some((k, v)) = v.split_once(' ') {
                        h.say(k, v);
                    }
                }
                _ if figure(line) && h.look.len() < LINES => h.look.push(line.into()),
                _ => {}
            }
            if h.n.len() + h.t.len() > MOST {
                return None;
            }
        }
        if !h.list("tent.").is_empty() {
            let now = crate::deeds::wall_time();
            if !h.on("tent.until") {
                h.set("tent.until", now + 7200.);
            } else if h.get("tent.until") <= now {
                h.forget("tent.");
            }
        }
        // Preserve the status of established adventurers from before enrolment.
        if h.on("done") || h.on("rank") || !h.list("job.").is_empty() {
            h.set("adventurer", 1.0);
        }
        (!h.name.is_empty()).then_some(h)
    }
    pub fn text(&self) -> String {
        let mut o = format!("eldoria 11\nname {}\n", self.name.replace('\n', " "));
        for l in &self.look {
            o += l;
            o.push('\n');
        }
        for (k, v) in &self.n {
            o += &format!("# {k} {v}\n");
        }
        for (k, v) in &self.t {
            o += &format!("= {k} {}\n", v.replace('\n', " "));
        }
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_hero_is_written_as_it_was_read() {
        let mut h = Hero::fresh("Åsa", "mage", "elf");
        h.look = vec!["body 1 2 3".into(), "wear 4 5".into()];
        h.say("slot.mage.z", "mage.lance");
        assert_eq!(Hero::read(&h.text()), Some(h.clone()));
        assert_eq!(h.list("bag."), [("potion".to_string(), 3.0)]);
        assert!(Hero::read("rubbish").is_none() && Hero::read("eldoria 11\n# gold 5").is_none());
        // what is no number, and lines nobody knows, are left out
        assert_eq!(Hero::read("eldoria 11\nname A\n# gold NaN\nevil 1\n# x inf").unwrap(), Hero { name: "A".into(), ..Default::default() });
    }
}
