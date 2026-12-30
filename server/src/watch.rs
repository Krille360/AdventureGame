//! Keeps an eye on what the games say. How a fight goes is worked out where it is fought, so the server cannot know
//! that a blow really fell. But it knows what everybody carries, how far they can have run and how long it takes
//! at the very least to bring something down, and nobody gets more than that.

use lore::deeds::{kept, kept_word, Mind};
use lore::growth;
use lore::prey::Prey;
use lore::{Books, Hero};
use std::collections::HashMap;
use std::time::Instant;
use wire::{Card, Move};

/// So much doubt, and somebody has to leave.
pub const ENOUGH: f32 = 100.0;
/// How fast doubt is forgotten, each second.
const FORGIVEN: f32 = 0.25;
/// How far a skill can throw somebody, and how long a line can be silent before the way that was run is doubted.
const DASH: f32 = 16.0;
const SILENCE: f32 = 7.0;

/// What is known about a monster that somebody moves.
#[derive(Clone, Debug, Default)]
pub struct Seen {
    pub kind: u8,
    pub tier: u8,
    pub at: [f32; 2],
    /// When it was first hurt or angry, unless it has calmed down since.
    pub since: Option<f64>,
    /// What others than the one who moves it have done to it.
    pub hits: HashMap<u32, f32>,
}
/// Everything the server knows about a hero who is in the world.
pub struct Watch {
    pub hero: Hero,
    pub mind: Mind,
    /// Monsters of nobody's home that this one moves.
    pub stray: HashMap<u32, Seen>,
    pub doubt: f32,
    when: Instant,
    /// Metres one can have come since one was last seen.
    way: f32,
    seen: Instant,
    at: Option<[f32; 3]>,
    /// The last place under the open sky.
    pub sky: Option<[f32; 2]>,
    jumps: f32,
    /// Set while somebody is on the way to where they have been sent.
    pass: Option<Instant>,
}
/// Where somebody can turn up all at once: in a town, or at a waystone they have woken.
fn haven(h: &Hero, to: [f32; 2]) -> bool {
    let near = |x: f32, z: f32, r: f32| (to[0] - x).hypot(to[1] - z) < r;
    lore::places::in_city(to[0], to[1], 40.0)
        || lore::lands::SEATS.iter().any(|s| near(s.x as f32, s.z as f32, s.r as f32 + 60.0))
        || h.list("found.").iter().any(|(i, _)| i.parse::<usize>().ok().and_then(|i| lore::lands::SHRINES.get(i)).is_some_and(|s| near(s.1, s.2, 30.0)))
}
impl Watch {
    pub fn new(hero: Hero) -> Watch {
        let now = Instant::now();
        Watch { hero, mind: Mind::default(), stray: HashMap::new(), doubt: 0.0, when: now, way: 30.0, seen: now, at: None, sky: None, jumps: 6.0, pass: None }
    }
    /// Something was said that cannot be so. Gives whether it is enough.
    pub fn suspect(&mut self, n: f32) -> bool {
        self.doubt = (self.doubt - self.when.elapsed().as_secs_f32() * FORGIVEN).max(0.0) + n;
        self.when = Instant::now();
        self.doubt >= ENOUGH
    }
    /// How much doubt is left just now.
    pub fn trouble(&self) -> f32 {
        (self.doubt - self.when.elapsed().as_secs_f32() * FORGIVEN).max(0.0)
    }
    /// Whoever runs the server has put them somewhere else.
    pub fn sent(&mut self, to: [f32; 3]) {
        (self.at, self.sky, self.way) = (Some(to), Some([to[0], to[2]]), 40.0);
        // and they need a moment to get there
        self.pass = Some(Instant::now());
    }
    /// The fastest somebody can be, in metres a second.
    fn pace(&self) -> f32 {
        let horse = !self.hero.list("horses.").is_empty();
        let quick = 1.0 + (growth::stat(&self.hero, "agi") * 0.004).min(0.25);
        // light feet and enchanted boots, which are no use to a horse, and then a quickening potion
        let run = 7.7 * quick * lore::arms::manner('a', growth::gear(&self.hero, growth::cls(&self.hero).id, 'a')).quick.max(1.0) * if self.hero.on("boots") { 1.12 } else { 1.0 };
        run.max(if horse { 18.0 } else { 0.0 }) * 1.15 * 1.25
    }
    /// Somebody says where they are. Gives where they have to go back to if they cannot be there.
    pub fn moves(&mut self, m: &mut Move) -> Result<(), [f32; 3]> {
        let now = Instant::now();
        let dt = now.duration_since(self.seen).as_secs_f32();
        self.seen = now;
        let pace = self.pace();
        self.way = (self.way + dt * pace).min(pace * SILENCE + DASH);
        self.jumps = (self.jumps + dt * 0.2).min(6.0);
        let most = growth::life(&self.hero) * 1.6;
        m.max = m.max.clamp(1.0, most);
        m.life = m.life.clamp(0.0, m.max);
        let to = [m.pos[0], m.pos[2]];
        // whoever goes down to a dungeon comes to the other end of the same stairs half way, and has not moved by that
        let walked = self.at.map_or(0.0, |a| lore::wells::apart((self.mind.place, a), (m.place, m.pos)));
        let stairs = self.mind.place != m.place && walked > self.way;
        let gone = if self.mind.place != m.place && !stairs { walked } else { self.at.map_or(0.0, |a| (a[0] - to[0]).hypot(a[2] - to[1])) };
        if self.pass.is_some_and(|p| p.elapsed().as_secs() < 5) && gone > 60.0 {
            // the game has not heard of it yet
            return Ok(());
        }
        if let Some(was) = self.at.filter(|_| stairs || gone > self.way) {
            // through a door, a waystone or the hands of the law
            let ok = if stairs {
                // one comes up again where one went down
                m.place != 0 || self.sky.is_none_or(|s| (s[0] - to[0]).hypot(s[1] - to[1]) < 90.0) || haven(&self.hero, to)
            } else {
                m.place == 0 && (haven(&self.hero, to) || to[0] > lore::wells::DEPTH || was[0] > lore::wells::DEPTH) || m.place != 0 && gone < 160.0
            };
            if !ok || self.jumps < 1.0 {
                return Err(was);
            }
            self.jumps -= 1.0;
            self.way = pace + DASH;
        } else {
            self.way -= gone;
        }
        self.at = Some(m.pos);
        self.mind.pos = to;
        self.mind.place = m.place;
        if m.place == 0 && to[0] < lore::wells::DEPTH {
            self.sky = Some(to);
        }
        Ok(())
    }
    /// How somebody is seen by the others: as the server knows them, and not as they say.
    pub fn card(&self, c: &mut Card) {
        let (h, k) = (&self.hero, growth::cls(&self.hero).id);
        c.class = k.into();
        c.level = growth::level(h) as u16;
        // 255 is for empty hands, and for no armour
        let on = |s| if growth::dons(h, s) { growth::gear(h, k, s) as u8 } else { u8::MAX };
        (c.weapon, c.armour) = (on('w'), on('a'));
        c.might = growth::power(h, k);
    }
    /// What the game wants written down. Only what is nobody else's business is taken as it stands. Gives those numbers
    /// and words that were not what they should be.
    #[allow(clippy::type_complexity)]
    pub fn save(&mut self, new: Hero) -> (Vec<(String, f64)>, Vec<(String, String)>) {
        let h = &mut self.hero;
        let mut n = Vec::new();
        for (k, v) in h.n.iter().filter(|k| kept(k.0)) {
            // sums of small steps need not end on the very same number
            if (new.get(k) - v).abs() > 0.02 {
                n.push((k.clone(), *v));
            }
        }
        n.extend(new.n.keys().filter(|k| kept(k) && !h.n.contains_key(*k)).map(|k| (k.clone(), 0.0)));
        let mut t: Vec<(String, String)> = h.t.iter().filter(|(k, v)| kept_word(k) && new.word(k) != *v).map(|(k, v)| (k.clone(), v.clone())).collect();
        t.extend(new.t.keys().filter(|k| kept_word(k) && !h.t.contains_key(*k)).map(|k| (k.clone(), String::new())));
        h.n.retain(|k, _| kept(k));
        h.t.retain(|k, _| kept_word(k));
        h.n.extend(new.n.into_iter().filter(|k| !kept(&k.0) && !wire::world::number(&k.0) && k.0.len() < 160));
        h.t.extend(new.t.into_iter().filter(|k| !kept_word(&k.0) && !wire::world::word(&k.0) && k.0.len() < 160));
        if !new.look.is_empty() {
            h.look = new.look;
        }
        (n, t)
    }
    /// Those who leave are where they were last seen, whatever their game says.
    pub fn settle(&mut self) {
        let Some([x, z]) = self.sky else { return };
        if (self.hero.get("x") as f32 - x).hypot(self.hero.get("z") as f32 - z) > 120.0 {
            self.hero.set("x", x as f64);
            self.hero.set("z", z as f64);
        }
    }
}
/// Whether these, together, can have brought it down in so many seconds. Friends who go along count for half.
pub fn possible<'a>(prey: &Prey, l: impl Iterator<Item = &'a Hero>, secs: f64) -> bool {
    let can: f32 = l.map(|h| {
        let (blow, second) = growth::force(h);
        (blow * 1.5 + second * (secs as f32 + 1.5)) * (1.5 + h.list("team.").len().min(3) as f32 * 0.5)
    }).sum();
    prey.max <= can
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(x: f32, z: f32) -> Move {
        Move { place: 0, pos: [x, 0.0, z], vel: [0.0; 2], air: 0.0, yaw: 0.0, aim_yaw: 0.0, aim_at: [0.0; 3], life: 9e9, max: 9e9, flags: 1, horse: 255, umbrella: 255, wanted: 255, tool: String::new(), eats: String::new(), sips: 0 }
    }
    #[test]
    fn nobody_is_everywhere_at_once() {
        let mut w = Watch::new(Hero::fresh("Bo", "mage", "elf"));
        let mut m = at(600.0, 600.0);
        w.moves(&mut m).unwrap();
        assert!(m.max < 500.0 && m.life <= m.max, "nobody has that much life");
        w.moves(&mut at(604.0, 600.0)).unwrap();
        // across the land in no time
        assert_eq!(w.moves(&mut at(900.0, 600.0)), Err([604.0, 0.0, 600.0]));
        w.moves(&mut at(606.0, 600.0)).unwrap();
        // and the coast far to the east is land like any other
        let mut e = Watch::new(Hero::fresh("Bo", "mage", "elf"));
        e.moves(&mut at(2600.0, 300.0)).unwrap();
        assert_eq!(e.moves(&mut at(900.0, 600.0)), Err([2600.0, 0.0, 300.0]));
        assert!(e.sky.is_some());
        // home through a waystone, but only one that has been woken
        let n = lore::lands::SHRINES.iter().position(|s| s.1.hypot(s.2) > 500.0 && !haven(&w.hero, [s.1, s.2])).unwrap();
        let s = &lore::lands::SHRINES[n];
        assert!(w.moves(&mut at(s.1, s.2 + 2.0)).is_err());
        w.hero.set(&format!("found.{n}"), 1.0);
        w.moves(&mut at(s.1, s.2 + 2.0)).unwrap();
        // and nobody jumps all day long
        assert!((0..20).any(|i| w.moves(&mut at(if i % 2 == 0 { 0.0 } else { s.1 }, if i % 2 == 0 { 0.0 } else { s.2 })).is_err()));
    }
    #[test]
    fn what_is_worth_something_is_not_taken_from_the_game() {
        let mut w = Watch::new(Hero::fresh("Bo", "mage", "elf"));
        let mut h = w.hero.clone();
        for (k, v) in [("gold", 1e9), ("bag.dragon", 5.0), ("learned.mage.lance", 1.0), ("food", 40.0), ("stock.empire.kitchen.bread", 5.0)] {
            h.set(k, v);
        }
        h.say("gift.mage.lance", "S");
        h.say("quick.3", "bread");
        let (n, t) = w.save(h);
        assert_eq!(n, [("gold".to_string(), 60.0), ("bag.dragon".into(), 0.0), ("learned.mage.lance".into(), 0.0)]);
        assert_eq!(t, [("gift.mage.lance".to_string(), String::new())]);
        assert_eq!((w.hero.get("gold"), w.hero.get("food"), w.hero.word("quick.3")), (60.0, 40.0, "bread"));
        assert!(!w.hero.n.contains_key("bag.dragon") && !w.hero.n.contains_key("stock.empire.kitchen.bread"));
    }
    #[test]
    fn dragons_take_their_time() {
        let mut h = Hero::fresh("Bo", "mage", "elf");
        let wyrm = lore::prey::prey(lore::prey::WYRM, 0, 0).unwrap();
        let slime = lore::prey::prey(1, 0, 0).unwrap();
        assert!(possible(&slime, [&h].into_iter(), 0.0));
        assert!(!possible(&wyrm, [&h].into_iter(), 5.0));
        // the strongest there can be does it in less than a minute
        h.set("exp", growth::xp_for(60));
        h.set("gear.mage.w", 13.0);
        assert!(possible(&wyrm, [&h].into_iter(), 40.0));
    }
}
