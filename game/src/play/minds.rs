//! Everyone is somebody: a temper, opinions and a memory of you. The mind is worked out from where someone lives,
//! so that the same baker is the same baker tomorrow. Only what has changed is kept.

use super::kinds::*;
use super::words::*;
use super::*;

pub const KIN: [&str; 5] = ["human", "elf", "beast", "orc", "demon"];
const OF: [&str; 5] = ["humans", "elves", "beastfolk", "orcs", "demons"];
#[derive(Clone)]
pub struct Mind {
    pub key: String,
    pub kin: usize,
    pub first: String,
    pub job: String,
    pub plain: bool,
    pub views: Vec<f32>,
    pub warm: f32,
    pub bold: f32,
    pub wit: f32,
    pub greed: f32,
    pub open: f32,
    pub quirk: &'static str,
    pub age: u32,
}
/// How the peoples see each other: middle and spread. Each one of them may differ a good deal.
fn bias(kin: usize, topic: &str) -> (f32, f32) {
    let t: &[(&str, f32, f32)] = match kin {
        1 => &[("humans", -0.42, 0.78), ("beastfolk", -0.12, 0.5), ("elves", 0.5, 0.4), ("orcs", -0.74, 0.3), ("demons", -0.92, 0.22)],
        2 => &[("humans", -0.38, 0.8), ("elves", -0.2, 0.5), ("beastfolk", 0.6, 0.3), ("orcs", -0.55, 0.42), ("demons", -0.82, 0.28)],
        3 => &[("orcs", 0.4, 0.5), ("humans", -0.1, 0.7), ("elves", -0.35, 0.5), ("beastfolk", 0.2, 0.5), ("demons", 0.3, 0.4)],
        4 => &[("demons", 0.5, 0.3), ("orcs", 0.35, 0.3), ("humans", -0.2, 0.5), ("elves", -0.35, 0.5), ("beastfolk", 0.0, 0.5)],
        _ => &[("elves", 0.12, 0.55), ("beastfolk", 0.02, 0.55), ("humans", 0.3, 0.4), ("orcs", -0.72, 0.34), ("demons", -0.88, 0.26)],
    };
    t.iter().find(|q| q.0 == topic).map_or((0.05, 0.8), |q| (q.1, q.2))
}
pub fn hash(t: &str) -> u32 {
    (t.chars().fold(7u64, |h, c| (h * 31 + c as u64) % 2147483647) as u32).max(1)
}
#[allow(clippy::too_many_arguments)]
pub fn mind(realm: &str, name: &str, x: f32, z: f32, soul: u32, kin: usize, female: bool, plain: bool, title: &str, guard: bool, s: &Save) -> Mind {
    let mut key = format!("{realm}|{}|{}|{}", name.replace(' ', "_"), x.round(), z.round());
    if soul > 0 {
        key += &format!("|{soul}");
    }
    let mut r = Rng::new(hash(&key));
    let old: Vec<f32> = s.word(&format!("views.{key}")).split(' ').filter_map(|v| v.parse().ok()).collect();
    let mut views: Vec<f32> = TOPICS.iter().map(|t| {
        let (a, b) = bias(kin, t.id);
        (a + (r.f() + r.f() + r.f() - 1.5) / 1.5 * b * 1.5).clamp(-1.0, 1.0)
    }).collect();
    for (i, t) in TOPICS.iter().enumerate() {
        if t.id == "ruler" && guard {
            views[i] = views[i].max(0.1);
        }
        if t.id == "magic" && kin == 1 {
            views[i] = views[i].max(-0.1);
        }
    }
    if old.len() == views.len() {
        views = old;
    }
    let names: Vec<&&str> = NAMES[kin].iter().enumerate().filter(|(i, _)| i % 2 == female as usize).map(|n| n.1).collect();
    let first = if plain { names[r.below(names.len())].to_string() } else { name.to_string() };
    let (warm, bold, wit, greed, open) = (r.f(), r.f(), r.f(), r.f(), r.f());
    Mind { key, kin, first, job: if plain { name } else { title }.to_string(), plain, views, warm, bold, wit, greed, open, quirk: QUIRKS[r.below(QUIRKS.len())], age: if kin == 1 { 90 + (r.f() * 610.0) as u32 } else { 19 + (r.f() * 55.0) as u32 } }
}
pub fn topic(id: &str) -> usize {
    TOPICS.iter().position(|t| t.id == id).unwrap_or(0)
}
pub fn mood(r: f32) -> usize {
    if r < -45.0 { 0 } else if r < -12.0 { 1 } else if r < 38.0 { 2 } else { 3 }
}
pub fn mood_name(r: f32) -> &'static str {
    match r {
        r if r < -70.0 => "Despises you",
        r if r < -45.0 => "Hostile",
        r if r < -12.0 => "Wary",
        r if r < 15.0 => "Neutral",
        r if r < 38.0 => "Friendly",
        r if r < 70.0 => "Fond of you",
        _ => "A true friend",
    }
}
/// For, neither or against.
pub fn stand(v: f32) -> usize {
    if v > 0.22 { 0 } else if v < -0.22 { 2 } else { 1 }
}
impl Play {
    pub fn people(&self) -> usize {
        KIN.iter().position(|k| *k == self.s.word("people")).unwrap_or(0)
    }
    pub fn outcast(&self) -> bool {
        matches!(self.s.word("people"), "orc" | "demon")
    }
    pub fn repute(&self, realm: &str) -> f32 {
        self.s.f(&format!("repute.{realm}"))
    }
    pub fn fame(&mut self, realm: &str, d: f32) {
        let v = (self.repute(realm) + d).clamp(-100.0, 100.0);
        self.s.set(&format!("repute.{realm}"), v as f64);
    }
    /// How good a name an outcast needs before the guards of a land leave them alone.
    pub fn pardoned(&self, realm: &str) -> bool {
        self.repute(realm) >= 30.0
    }
    pub fn known(&self, f: &Folk) -> bool {
        !f.mind.plain || self.s.on(&format!("met.{}", f.mind.key))
    }
    pub fn name_of(&self, f: &Folk) -> String {
        let m = &f.mind;
        if f.role == folk::Role::Guard && !self.known(f) {
            return f.c.name.clone();
        }
        if !m.plain {
            f.c.name.clone()
        } else if self.known(f) {
            format!("{}, {}", m.first, m.job)
        } else {
            m.job.clone()
        }
    }
    /// What someone thinks of the hero just now, -100 to 100. Prejudice wears off as they get to know each other.
    pub fn regard(&self, f: &Folk) -> f32 {
        let m = &f.mind;
        let mine = self.s.f(&format!("bond.{}", m.key));
        let known = (self.s.f(&format!("met.{}", m.key)) / 8.0).min(1.0);
        if f.hollow {
            return (if self.outcast() { 30.0 } else { -4.0 } + (m.warm - 0.4) * 26.0 + mine).clamp(-100.0, 100.0);
        }
        let bad = if self.s.f(&format!("debts.{}", f.realm)) > 0.0 { 25.0 } else { 0.0 };
        (m.views[topic(OF[self.people()])] * 62.0 * (1.0 - known * 0.6) + (m.warm - 0.4) * 26.0 + self.repute(f.realm) * 0.45 + mine - bad).clamp(-100.0, 100.0)
    }
    /// Changes how someone feels. The face shows it at once.
    pub fn feel(&mut self, i: usize, d: f32) {
        let k = format!("bond.{}", self.folk[i].mind.key);
        let v = (self.s.f(&k) + d).clamp(-100.0, 100.0);
        self.s.set(&k, v as f64);
        self.folk[i].express(if d > 0.0 { crate::actors::face::GLAD } else if d < -6.0 { crate::actors::face::ANGRY } else { 0 }, 1.6);
    }
    pub fn meet(&mut self, i: usize) {
        let k = format!("met.{}", self.folk[i].mind.key);
        self.s.add(&k, 1.0);
    }
    pub fn greeting(&mut self, i: usize) -> &'static str {
        let l = HELLO[mood(self.regard(&self.folk[i]))][self.folk[i].mind.kin];
        l[self.rng.below(l.len())]
    }
    /// An opinion in words. The same person sticks to the same answer.
    pub fn opinion(&self, m: &Mind, t: usize) -> &'static str {
        let l = TOPICS[t].says[stand(m.views[t])];
        l[hash(&format!("{}{}", m.key, TOPICS[t].id)) as usize % l.len()]
    }
    /// People with an open mind can change it. Says whether the opinion turned.
    pub fn sway(&mut self, i: usize, t: usize, d: f32) -> bool {
        let r = self.rng.f();
        let m = &mut self.folk[i].mind;
        let was = stand(m.views[t]);
        if r > m.open * 0.8 + 0.1 {
            return false;
        }
        m.views[t] = (m.views[t] + d).clamp(-1.0, 1.0);
        let (k, v) = (format!("views.{}", m.key), m.views.iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(" "));
        let now = stand(m.views[t]);
        self.s.say(&k, &v);
        now != was
    }
    pub fn pick(&mut self, l: &[&'static str]) -> &'static str {
        l[self.rng.below(l.len())]
    }
    /// What someone says as the hero walks past.
    pub fn remark(&mut self, i: usize) -> &'static str {
        let r = self.regard(&self.folk[i]);
        let bold = self.folk[i].mind.bold;
        let (h, wet, windy, cold) = (&self.men[0], self.sky.rain > 0.3, self.sky.gust > 6.0, self.sky.cold > 0.5);
        let (horse, dry, low) = (h.mount.is_some(), h.umbrella.is_some(), h.life < h.max * 0.35);
        let g = self.rng.f();
        if horse && g < 0.4 {
            return if bold > 0.5 { "Get that horse off the pavement!" } else { "Beautiful animal. Does it bite?" };
        }
        if wet && g < 0.4 {
            return if dry { self.pick(&["Lovely umbrella. Mine left with my husband.", "You came prepared. I respect that.", "Is there room for one more under there?"]) } else { self.pick(&["You are dripping on my shoes.", "The Draper sells umbrellas. Just saying.", "Good weather, if you are a turnip."]) };
        }
        if windy && g < 0.25 {
            return self.pick(&["Hold on to your hat!", "The wind took my washing. All of it.", "My skirt is trying to leave without me."]);
        }
        if low && r > -30.0 && g < 0.7 {
            return self.pick(&["You are bleeding on the street.", "Sit down before you fall down.", "The Cauldron sells red bottles. Buy a red bottle."]);
        }
        if cold && g < 0.3 {
            return self.pick(&["Cold enough to crack a bell.", "Blow on your fingers. Then keep walking.", "I can see my own words today."]);
        }
        if self.s.f("arena") > 2.0 && g < 0.25 {
            return if r > 0.0 { "I saw you in the ring! Well. I saw dust, and then you." } else { "So you can fight. So can geese." };
        }
        if self.rng.f() < 0.55 {
            return self.greeting(i);
        }
        let t = self.rng.below(TOPICS.len());
        self.opinion(&self.folk[i].mind, t)
    }
    /// Those who see a spell or a drawn blade in town take it differently.
    pub fn gawk(&mut self, i: usize) {
        let m = &self.folk[i].mind;
        let magic = matches!(self.men[0].cls.id, "mage" | "alchemist");
        let like = if magic { m.views[topic("magic")] } else { m.bold - 0.5 };
        let t = if like > 0.1 {
            self.pick(&["Ooh! Do it again!", "Now THAT is a trick.", "Did you see that?!"])
        } else if like < -0.2 {
            self.pick(&["Not near the thatch!", "Put that away!", "Not in front of my cat!"])
        } else {
            self.pick(&["Hm.", "Showing off again.", "Adventurers."])
        };
        self.folk[i].express(if like > 0.1 { crate::actors::face::GLAD } else { 0 }, 2.0);
        self.folk[i].say(t, 3.0);
    }
    /// Two who meet: one says what they think and the other answers. They agree, or they do not.
    pub fn banter(&mut self, a: usize, b: usize) -> f32 {
        let ts: Vec<usize> = (0..TOPICS.len()).filter(|t| self.folk[a].mind.views[*t].abs() > 0.25).collect();
        let t = if ts.is_empty() { topic("weather") } else { ts[self.rng.below(ts.len())] };
        let k = self.folk[a].mind.views[t] * self.folk[b].mind.views[t];
        let (one, other) = (self.opinion(&self.folk[a].mind, t), self.opinion(&self.folk[b].mind, t));
        let reply = if k < -0.08 { self.pick(&["No. No, I cannot agree with that.", "You always say that. You are always wrong."]) } else if k > 0.02 { self.pick(&["That is what I keep saying!", "Exactly. Exactly that.", "You took the words out of my mouth. Give them back."]) } else { self.pick(&["If you say so.", "Hm. Never thought about it."]) };
        let reply = if self.rng.f() < 0.33 && k < 0.02 { other } else { reply };
        self.folk[a].say(one, 4.2);
        self.folk[a].play(&crate::actors::clips::TALK1, 1.0);
        self.folk[b].reply = Some((2.9, reply, k < -0.08));
        if k < -0.08 { 6.0 } else { 9.0 }
    }
}
/// The direction from one place to another, in words.
pub fn towards(a: Vec3, b: Vec3) -> &'static str {
    let y = (b - a).yaw();
    let i = ((PI - y) / (PI / 4.0)).round() as i32;
    ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"][i.rem_euclid(8) as usize]
}
