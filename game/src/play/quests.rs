//! The board at the Guild, ranks, and what one is paid. Every note is about something that is so in the world just now.

use lore::tables::{NEED, STANDING};
pub use lore::tables::{step, LADDER};
use super::data::*;
use super::*;
use crate::world::data::{CAMPS};

#[derive(Clone)]
pub struct Quest {
    pub id: u32,
    pub title: String,
    pub npc: String,
    pub text: String,
    pub action: String,
    pub key: &'static str,
    pub n: u32,
    pub gold: u32,
    pub rank: &'static str,
    pub lv: u32,
    pub k: f32,
}
impl Quest {
    /// Experience follows how hard it is, not how well it pays.
    pub fn xp(&self) -> f32 {
        lore::prey::quest_xp(self.rank, self.k)
    }
}
pub struct Trial(pub &'static str, pub bool, pub String);

impl Play {
    pub fn rank(&self) -> &'static str {
        LADDER[(self.s.u("rank") as usize).min(6)]
    }
    /// One step above one's own rank, and S and above from rank A.
    pub fn allowed(&self, rank: &str) -> bool {
        let r = self.s.u("rank") as usize;
        if step(rank) <= 5 { step(rank) <= r + 1 } else { r >= 5 }
    }
    /// The next rank, standing needed, level needed, and whether it is time.
    pub fn progress(&self) -> Option<(&'static str, u32, u32, bool)> {
        if !self.s.on("adventurer") { return None; }
        let r = self.s.u("rank") as usize;
        let (a, b) = *NEED.get(r)?;
        Some((LADDER[r + 1], a, b, self.s.u("standing") >= a && self.s.level() >= b))
    }
    pub fn promote(&mut self) {
        if !self.progress().is_some_and(|p| p.3) {
            return;
        }
        self.s.why("promote");
        self.s.add("rank", 1.0);
        self.store();
        self.snd("level", None, 1.0);
        let r = self.rank();
        self.notice("Promotion", &[format!("Your guild card now says rank {r}."), "Better quests hang on the board. So do worse ideas.".into()]);
    }
    /// What the guildmaster asks for the last letter. All of it at once.
    pub fn trials(&self) -> Vec<Trial> {
        let s = &self.s;
        let count = |name, n: u32, of: u32| Trial(name, n >= of, format!("{n} / {of}"));
        let bottoms = super::depths::DUNGEONS.iter().filter(|d| s.on(&format!("conquered.{}", d.id))).count() as u32;
        let dragons = (0..8).filter(|i| s.on(&format!("slain.{i}")) || s.get(&format!("wyrm.{i}.r")) > 28.0).count() as u32;
        vec![
            Trial("Hold rank A", s.u("rank") >= 5, String::new()),
            Trial("Reach level 45", s.level() >= 45, String::new()),
            count("Finish 50 quests", s.u("done"), 50),
            count("Finish 8 quests of rank A or higher", s.u("deed.high"), 8),
            count("Finish 2 quests of rank SS or higher", s.u("deed.ss"), 2),
            count("Reach the bottom of every dungeon", bottoms, 3),
            count("Slay or befriend 3 dragons", dragons, 3),
            count("Win the arena championship", s.u("arena"), 6),
            Trial("Owe nothing to any crown", !s.all("debts.").any(|d| d.1 > 0.0), String::new()),
        ]
    }
    pub fn crown_s(&mut self) -> bool {
        if self.s.u("rank") >= 6 || !self.trials().iter().all(|t| t.1) {
            return false;
        }
        self.s.why("crown");
        self.s.set("rank", 6.0);
        self.store();
        self.snd("learn", None, 1.0);
        self.snd("level", None, 1.0);
        let p = self.men[0].pos;
        self.fx.pillar(p, 1.6, 12.0, 0xf0c25a, 1.6);
        let n = self.s.name.clone();
        self.notice("Rank S", &[format!("{n} is an S-rank adventurer of Eldoria."), "There are four others. They have all been told to be nice to you.".into()]);
        true
    }

    // ---------- the board ----------
    /// Where a bounty is written: on the board, or on the copy one has in one's pocket. On a server somebody else may
    /// have taken the note down in the meantime.
    pub fn note_key(&self, id: u32) -> String {
        if self.s.on(&format!("taken.{id}.h")) { format!("taken.{id}") } else { format!("bounty.{id}") }
    }
    fn bounty(&self, id: u32) -> Option<Quest> {
        let k = self.note_key(id);
        let q = self.written(id, self.s.u(&format!("{k}.h")), self.s.u(&format!("{k}.n")), self.s.u(&format!("{k}.g")))?;
        if let Some(p) = (self.s.u(&format!("{k}.p")) as usize).checked_sub(1).filter(|p| *p < lore::routes::PLACES) {
            return Some(needed(q, p));
        }
        // somebody is behind it who has seen it with their own eyes
        Some(match self.told_by(&k, id) {
            Some(t) => Quest { title: t.title, npc: t.who, text: t.text, ..q },
            None => q,
        })
    }
    /// A bounty as it stands on a note: which hunt, how many, and what it pays.
    pub fn written(&self, id: u32, hunt: u32, n: u32, gold: u32) -> Option<Quest> {
        let h = HUNTS.get((hunt as usize).checked_sub(1)?)?;
        let (title, action) = if h.0.starts_with("ore:") {
            (format!("Needed: {}", h.1), format!("Bring {} to the Guild", h.1))
        } else if h.2 == 1 {
            (format!("Wanted: {}", h.1), format!("Defeat {}", h.1))
        } else {
            (format!("Bounty: {}", h.1), format!("Hunt {}", h.1))
        };
        Some(Quest { id, title, npc: h.5.into(), text: h.6.into(), action, key: h.0, n, gold, rank: h.3, lv: h.4, k: 0.3 })
    }
    /// Copies a note, so that it is still there when the one on the board is gone.
    pub fn copy_note(&mut self, id: u32, hunt: u32, n: u32, gold: u32) {
        for (k, v) in [("h", hunt), ("n", n), ("g", gold)] {
            self.s.set(&format!("taken.{id}.{k}"), v as f64);
        }
    }
    fn bounties(&self) -> Vec<Quest> {
        let last = self.s.u("serial");
        (last.saturating_sub(60).max(100)..last.max(100)).filter(|i| self.s.on(&format!("bounty.{i}.h"))).filter_map(|i| self.bounty(i)).collect()
    }
    fn refill(&mut self) {
        // on a server it is the server who hangs up the notes
        if self.net.is_none() {
            let (lv, r, rng) = (self.s.level(), step(self.rank()), &mut self.rng);
            lore::prey::fill_board(&mut self.s, lv, r, false, &mut || rng.f());
        }
    }
    pub fn find_quest(&self, id: u32) -> Option<Quest> {
        self.bounty(id)
    }
    pub fn accepted(&self) -> Vec<Quest> {
        self.s.all("job.").filter_map(|(k, _)| k.parse().ok()).filter_map(|i| self.find_quest(i)).collect()
    }
    /// The notes that hang there now.
    pub fn board(&mut self) -> Vec<Quest> {
        self.refill();
        let mut l: Vec<Quest> = self.bounties().into_iter().filter(|j| !self.s.on(&format!("job.{}", j.id))).collect();
        l.sort_by_key(|j| step(j.rank));
        l
    }
    fn tally(&self, key: &str) -> f64 {
        lore::prey::tally(&self.s, key)
    }
    pub fn count(&self, c: &Quest) -> u32 {
        lore::prey::count(&self.s, c.id, c.key, c.n)
    }
    pub fn ready(&self, c: &Quest) -> bool {
        self.count(c) >= c.n
    }
    pub fn accept(&mut self, c: &Quest) -> bool {
        if !self.s.on("adventurer") { return false; }
        if self.accepted().len() >= 5 || !self.allowed(c.rank) {
            return false;
        }
        let v = self.tally(c.key) + 1.0;
        self.s.why(format!("accept {}", c.id));
        if self.net.is_some() {
            let k = self.note_key(c.id);
            let of = |w: &str| self.s.u(&format!("{k}.{w}"));
            let (h, n, g) = (of("h"), of("n"), of("g"));
            self.copy_note(c.id, h, n, g);
            // and who wrote it, about which lair
            for w in lore::prey::BEHIND {
                let v = self.s.get(&format!("{k}.{w}"));
                if v != 0.0 {
                    self.s.set(&format!("taken.{}.{w}", c.id), v);
                }
            }
        }
        self.s.set(&format!("job.{}", c.id), v);
        self.s.set("track", c.id as f64 + 1.0);
        self.store();
        true
    }
    pub fn abandon(&mut self, id: u32) {
        self.s.why("");
        self.s.set(&format!("job.{id}"), 0.0);
        self.s.forget(&format!("taken.{id}."));
        if self.s.u("track") == id + 1 {
            self.s.set("track", 0.0);
        }
        self.store();
    }
    /// Pays out. Gives the experience it was worth.
    pub fn claim(&mut self, c: &Quest) -> f32 {
        if !self.s.on("adventurer") { return 0.; }
        self.s.why(format!("claim {}", c.id));
        self.s.set(&format!("job.{}", c.id), 0.0);
        let place = self.s.u(&format!("{}.p", self.note_key(c.id))) as usize;
        self.s.forget(&format!("bounty.{}.", c.id));
        self.s.forget(&format!("taken.{}.", c.id));
        if let Some(o) = c.key.strip_prefix("ore:") {
            self.give(o, -(c.n as i32));
            if place > 0 && self.net.is_none() {
                lore::prey::deliver(&mut self.s, place - 1, o, c.n as f64);
            }
        }
        self.s.add("done", 1.0);
        self.s.add("standing", STANDING[step(c.rank)] as f64);
        if step(c.rank) >= 5 {
            self.s.add("deed.high", 1.0);
        }
        if step(c.rank) >= 7 {
            self.s.add("deed.ss", 1.0);
            if !self.s.on("upstairs") {
                self.s.set("upstairs", 1.0);
            }
        }
        self.s.add("gold", c.gold as f64);
        let xp = c.xp();
        self.earn(xp);
        if self.s.u("track") == c.id + 1 {
            let next = self.accepted().first().map_or(0.0, |q| q.id as f64 + 1.0);
            self.s.set("track", next);
        }
        self.snd("quest", None, 1.0);
        self.store();
        xp / self.sharers() as f32
    }
    pub fn active(&self) -> Option<Quest> {
        let id = self.s.u("track").checked_sub(1)?;
        self.s.on(&format!("job.{id}")).then(|| self.find_quest(id)).flatten()
    }

    // ---------- where to go ----------
    fn nearest_lair(&self, kind: &str) -> Option<Vec3> {
        let p = self.men[0].pos;
        LAIRS.iter().filter(|l| l.kind == kind && l.camp.is_empty()).map(|l| v3(l.x, 0., l.z)).min_by(|a, b| (*a - p).flat().total_cmp(&(*b - p).flat()))
    }
    pub fn branch(&self) -> Option<(&'static str, Vec3)> {
        lore::places::home_branch(self.s.word("people")).map(|(name,x,z)| (name,v3(x,soil(x,z),z)))
    }
    pub fn mira(&self) -> Vec3 {
        self.branch().map_or_else(||self.w.built.spot("guild.mira").pos, |b|b.1)
    }
    /// Where the marker points. Below ground, with something to do above it, it points at the stairs.
    pub fn goal(&self) -> Option<Vec3> {
        let t = self.target()?;
        match &self.deep {
            // on the way up it points to where they end
            Some(_) if t.x < DEPTH && self.on_stairs(self.men[0].pos) => self.w.solids.shaft(self.men[0].pos).map(|(s, _)| v3(s.frame.at[0], s.frame.at[1], s.frame.at[2])),
            Some(d) if t.x < DEPTH => Some(d.up),
            _ => Some(t),
        }
    }
    fn target(&self) -> Option<Vec3> {
        self.target_of(self.active().as_ref())
    }
    /// Where one has to go for a note, or for the story.
    pub fn target_of(&self, note: Option<&Quest>) -> Option<Vec3> {
        let spot = |k: &str| self.w.built.spot(k).pos;
        let desk = self.branch().map_or_else(||spot("guild.desk"), |b|b.1);
        if let Some(c) = note {
            if self.ready(c) {
                return Some(desk);
            }
            return match c.key {
                "ore:log" | "ore:stone" | "ore:herb" | "ore:shroom" | "ore:flour" => None,
                "d0" | "d1" | "d2" => self.wyrm_at(c.key[1..].parse().unwrap_or(0)),
                k if k.contains(':') => self.deep_goal(k),
                _ if self.source(&self.note_key(c.id)).is_some() => self.source(&self.note_key(c.id)).map(|l| v3(LAIRS[l].x, 0., LAIRS[l].z)),
                k => CAMPS.iter().find(|c| c.id == k).map(|c| v3(c.x as f32, 0., c.z as f32)).or_else(|| self.nearest_lair(k)),
            };
        }
        None
    }
    pub fn wyrm_at(&self, i: usize) -> Option<Vec3> {
        self.foes.iter().find(|f| matches!(&f.sort, super::foes::Sort::Dragon(d) if d.i == i)).map(|f| f.c.pos)
    }
    /// The other notes one has taken, with how far one has come with each.
    pub fn pocket(&self) -> Vec<(String, String, bool)> {
        let track = self.s.u("track");
        self.accepted().into_iter().filter(|q| q.id + 1 != track).map(|q| {
            let done = self.ready(&q);
            let n = if done { "Finished".into() } else { format!("{} / {}", self.count(&q), q.n) };
            (q.title.to_string(), n, done)
        }).collect()
    }
    /// The task in the corner: its name and what is left to do. Nothing, if one has taken on nothing.
    pub fn tracker(&self) -> Option<(String, String)> {
        let c = self.active()?;
        let line = if !self.ready(&c) {
            format!("{}  {} / {}", c.action, self.count(&c), c.n)
        } else if let Some((town, _)) = self.branch() {
            format!("Collect your reward at the Guild in {town}")
        } else {
            "Collect your reward from Elsie at the Guild".into()
        };
        Some((c.title, line))
    }
}
/// A note about something that is missing somewhere: who asks for it, and what they say.
fn needed(q: Quest, place: usize) -> Quest {
    let at = lore::routes::name(place);
    let pick = |l: &[&str]| l[q.id as usize % l.len()].to_string();
    let (npc, text) = match q.key {
        "ore:log" => (format!("The builders of {at}"), pick(&["“We have a roof to lay, and nothing to lay it on. The saw is hungry.”", "“Four of us stand around a hole and look at it. With logs it would be a house.”", "“We could wait for the wagon. We have waited for the wagon.”"])),
        "ore:stone" => (format!("The builders of {at}"), pick(&["“What stands on wood alone stands for one winter. We need stone for the foot.”", "“The mason sits on the last stone we have. He says it is his.”"])),
        "ore:flour" => (format!("The baker in {at}"), pick(&["“No flour, no bread. No bread, no peace. I give it until Thursday.”", "“I have made a loaf out of what was left. Nobody has asked for a second slice.”"])),
        "ore:herb" | "ore:shroom" => (format!("The apothecary in {at}"), pick(&["“Three people cough in my shop, and I have nothing to give them but a chair.”", "“The shelf is empty. I have painted a bottle on the wall so that people do not worry.”"])),
        _ => (format!("The smith in {at}"), pick(&["“The forge is cold. It has not been cold since my father lit it.”", "“I have six orders for swords, and enough for a spoon.”", "“No wagon has come through for days, and the guards want their blades back.”"])),
    };
    Quest { title: format!("{at} is out of {}", q.key.strip_prefix("ore:").map_or("", |id| if id == "log" { "wood" } else if id == "shroom" { "mushrooms" } else if id == "herb" { "herbs" } else { id })), npc, text, ..q }
}
