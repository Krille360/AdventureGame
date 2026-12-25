//! The story, the board at the Guild, ranks, and what one is paid.

use super::data::*;
use super::kinds::*;
use super::*;
use crate::world::data::{CAMPS, CHESTS, SEATS, SHRINES};

pub const LADDER: [&str; 9] = ["F", "E", "D", "C", "B", "A", "S", "SS", "SSS"];
/// Standing and level asked for each rank after F.
const NEED: [(u32, u32); 5] = [(30, 3), (130, 7), (420, 12), (1300, 19), (3600, 27)];
const STANDING: [u32; 9] = [10, 25, 60, 140, 320, 700, 1400, 2200, 3000];
const PAY: [(u32, u32); 9] = [(60, 300), (500, 2000), (2500, 10000), (12000, 50000), (40000, 100000), (90000, 175000), (180000, 230000), (200000, 240000), (220000, 250000)];
const XP: [f32; 9] = [90.0, 170.0, 360.0, 800.0, 1700.0, 3400.0, 5200.0, 6800.0, 9000.0];
const LASTING: [&str; 5] = ["gates", "chests", "animals", "arena", "rulers"];

pub fn step(rank: &str) -> usize {
    LADDER.iter().position(|r| *r == rank).unwrap_or(0)
}
fn pay(rank: &str, k: f32) -> u32 {
    let (a, b) = PAY[step(rank)];
    let v = a as f32 + (b - a) as f32 * k.clamp(0.0, 1.0);
    let q = if v > 50000.0 { 5000.0 } else if v > 5000.0 { 500.0 } else if v > 500.0 { 50.0 } else { 5.0 };
    b.min(((v / q).round() * q) as u32)
}
#[derive(Clone)]
pub struct Quest {
    pub id: u32,
    pub title: String,
    pub npc: &'static str,
    pub text: &'static str,
    pub action: String,
    pub key: &'static str,
    pub n: u32,
    pub gold: u32,
    pub rank: &'static str,
    pub lv: u32,
    pub k: f32,
    pub bounty: bool,
}
impl Quest {
    /// Experience follows how hard it is, not how well it pays.
    pub fn xp(&self) -> f32 {
        (XP[step(self.rank)] * (0.8 + self.k * 0.5)).round()
    }
}
fn of(j: &Job) -> Quest {
    Quest { id: j.id, title: j.title.into(), npc: j.npc, text: j.text, action: j.action.into(), key: j.key, n: j.n, gold: j.gold, rank: j.rank, lv: j.lv, k: j.k, bounty: false }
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
        let r = self.s.u("rank") as usize;
        let (a, b) = *NEED.get(r)?;
        Some((LADDER[r + 1], a, b, self.s.u("standing") >= a && self.s.level() >= b))
    }
    pub fn promote(&mut self) {
        if !self.progress().is_some_and(|p| p.3) {
            return;
        }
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
        self.written(id, self.s.u(&format!("{k}.h")), self.s.u(&format!("{k}.n")), self.s.u(&format!("{k}.g")))
    }
    /// A bounty as it stands on a note: which hunt, how many, and what it pays.
    pub fn written(&self, id: u32, hunt: u32, n: u32, gold: u32) -> Option<Quest> {
        let h = HUNTS.get((hunt as usize).checked_sub(1)?)?;
        Some(Quest { id, title: format!("Bounty: {}", h.1), npc: h.5, text: h.6, action: format!("Hunt {}", h.1), key: h.0, n, gold, rank: h.3, lv: h.4, k: 0.3, bounty: true })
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
        if self.s.u("serial") < 100 {
            self.s.set("serial", 100.0);
        }
        loop {
            let have = self.bounties();
            let (lv, r) = (self.s.level(), step(self.rank()));
            // everybody finds something to do on the board, but it is not endless
            let fits = |b: &&Quest| self.net.is_none() || b.lv <= lv + 2 && step(b.rank) + 2 >= r;
            if have.iter().filter(fits).count() >= 5 || have.len() >= 40 {
                return;
            }
            let l: Vec<usize> = (0..HUNTS.len()).filter(|i| HUNTS[*i].4 <= lv + 2 && step(HUNTS[*i].3) + 2 >= r && !have.iter().any(|b| b.key == HUNTS[*i].0)).collect();
            if l.is_empty() {
                return;
            }
            let i = l[self.rng.below(l.len())];
            let h = &HUNTS[i];
            let x = 0.1 + self.rng.f() * 0.35 + (lv as f32 * 0.02).min(0.5);
            let rich = self.rng.f() < 0.25;
            let id = self.s.add("serial", 1.0) as u32 - 1;
            // notes nobody has wanted for a long time are taken down
            if let Some(old) = id.checked_sub(60).filter(|_| self.net.is_some()) {
                self.s.forget(&format!("bounty.{old}."));
            }
            self.s.set(&format!("bounty.{id}.h"), i as f64 + 1.0);
            self.s.set(&format!("bounty.{id}.n"), if rich { (h.2 as f32 * 1.6).round() } else { h.2 as f32 } as f64);
            self.s.set(&format!("bounty.{id}.g"), pay(h.3, x + if rich { 0.3 } else { 0.0 }) as f64);
        }
    }
    pub fn find_quest(&self, id: u32) -> Option<Quest> {
        JOBS.iter().find(|j| j.id == id).map(of).or_else(|| self.bounty(id))
    }
    pub fn accepted(&self) -> Vec<Quest> {
        self.s.all("job.").filter_map(|(k, _)| k.parse().ok()).filter_map(|i| self.find_quest(i)).collect()
    }
    /// The notes that hang there now.
    pub fn board(&mut self) -> Vec<Quest> {
        self.refill();
        let lv = self.s.level();
        let mut l: Vec<Quest> = JOBS.iter().map(of).filter(|j| j.lv <= lv + 5 && !self.s.on(&format!("contract.{}", j.id))).chain(self.bounties()).filter(|j| !self.s.on(&format!("job.{}", j.id))).collect();
        l.sort_by_key(|j| step(j.rank));
        l
    }
    fn tally(&self, key: &str) -> f64 {
        let s = &self.s;
        if let Some(o) = key.strip_prefix("ore:") {
            return s.get(&format!("bag.{o}"));
        }
        if key.starts_with("boss:") {
            return s.get(&format!("deed.{key}"));
        }
        let total = |k: &str| s.get(&format!("total.{k}"));
        match key {
            "gates" => s.all("found.").count() as f64,
            "chests" => s.all("chest.").count() as f64,
            "animals" => s.all("sketch.").count() as f64,
            "eaten" | "arena" => s.get(key),
            "rulers" => ["elf", "beast", "human"].iter().filter(|r| s.on(&format!("met.{r}"))).count() as f64,
            "d0" | "d1" | "d2" => s.get(&format!("slain.{}", &key[1..])),
            _ if CAMPS.iter().any(|c| c.id == key) => s.get(&format!("camps.{key}")),
            _ => total(key) + match key {
                "orc" => total("orcspear"),
                "goblin" => total("goblinthrower"),
                "bandit" => total("banditarcher"),
                _ => 0.0,
            },
        }
    }
    pub fn count(&self, c: &Quest) -> u32 {
        let base = if LASTING.contains(&c.key) || c.key.starts_with("ore:") { 0.0 } else { self.s.get(&format!("job.{}", c.id)) - 1.0 };
        ((self.tally(c.key) - base.max(0.0)).max(0.0) as u32).min(c.n)
    }
    pub fn ready(&self, c: &Quest) -> bool {
        self.count(c) >= c.n
    }
    pub fn accept(&mut self, c: &Quest) -> bool {
        if self.accepted().len() >= 5 || !self.allowed(c.rank) {
            return false;
        }
        let v = self.tally(c.key) + 1.0;
        if c.bounty && self.net.is_some() {
            let k = self.note_key(c.id);
            let of = |w: &str| self.s.u(&format!("{k}.{w}"));
            let (h, n, g) = (of("h"), of("n"), of("g"));
            self.copy_note(c.id, h, n, g);
        }
        self.s.set(&format!("job.{}", c.id), v);
        self.s.set("track", c.id as f64 + 1.0);
        self.store();
        true
    }
    pub fn abandon(&mut self, id: u32) {
        self.s.set(&format!("job.{id}"), 0.0);
        self.s.forget(&format!("taken.{id}."));
        if self.s.u("track") == id + 1 {
            self.s.set("track", 0.0);
        }
        self.store();
    }
    /// Pays out. Gives the experience it was worth.
    pub fn claim(&mut self, c: &Quest) -> f32 {
        self.s.set(&format!("job.{}", c.id), 0.0);
        if c.bounty {
            self.s.forget(&format!("bounty.{}.", c.id));
            self.s.forget(&format!("taken.{}.", c.id));
        } else {
            self.s.set(&format!("contract.{}", c.id), 1.0);
        }
        if let Some(o) = c.key.strip_prefix("ore:") {
            self.give(o, -(c.n as i32));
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
        xp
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
    fn nearest_herd(&self, wanted: impl Fn(&str) -> bool) -> Option<Vec3> {
        let p = self.men[0].pos;
        HERDS.iter().filter(|h| wanted(h.0)).map(|h| v3(h.1, 0., h.2)).min_by(|a, b| (*a - p).flat().total_cmp(&(*b - p).flat()))
    }
    pub fn mira(&self) -> Vec3 {
        if self.outcast() { self.w.built.spot("hollow.posts.broker").pos } else { self.w.built.spot("guild.mira").pos }
    }
    /// Where the marker points. Below ground, with something to do above it, it points at the stairs.
    pub fn goal(&self) -> Option<Vec3> {
        let t = self.target()?;
        match &self.deep {
            Some(d) if t.x < DEPTH => Some(d.up),
            _ => Some(t),
        }
    }
    fn target(&self) -> Option<Vec3> {
        let me = self.men[0].pos;
        let close = |l: &mut dyn Iterator<Item = Vec3>| l.min_by(|a, b| (*a - me).flat().total_cmp(&(*b - me).flat()));
        let spot = |k: &str| self.w.built.spot(k).pos;
        let desk = if self.outcast() { spot("hollow.posts.broker") } else { spot("guild.desk") };
        let chest = || close(&mut CHESTS.iter().enumerate().filter(|(i, _)| !self.s.on(&format!("chest.{i}"))).map(|(_, c)| v3(c[0], 0., c[1])));
        if let Some(c) = self.active() {
            if self.ready(&c) {
                return Some(desk);
            }
            return match c.key {
                "gates" => close(&mut SHRINES.iter().enumerate().filter(|(i, _)| !self.s.on(&format!("found.{i}"))).map(|(_, s)| v3(s.1 + 3.0, 0., s.2))),
                "chests" => chest(),
                "arena" => Some(spot("arenaKeeper")),
                "animals" => self.nearest_herd(|n| matches!(n, "hare" | "fox" | "deer") && !self.s.on(&format!("sketch.{n}"))),
                "eaten" => self.nearest_herd(|_| true),
                "rulers" => close(&mut ["elf", "beast", "human"].iter().filter(|r| !self.s.on(&format!("met.{r}"))).map(|r| spot(&format!("courts.{r}.{}", if self.s.on(&format!("pass.{r}")) { "ruler" } else { "steward" })))),
                "d0" | "d1" | "d2" => self.wyrm_at(c.key[1..].parse().unwrap_or(0)),
                k if k.contains(':') => self.deep_goal(k),
                k => CAMPS.iter().find(|c| c.id == k).map(|c| v3(c.x as f32, 0., c.z as f32)).or_else(|| self.nearest_lair(k)),
            };
        }
        let s = &self.s;
        match s.u("quest") {
            1 if s.u("kills") < 3 => self.nearest_lair("slime"),
            2 if !s.on("run") => self.nearest_lair("golem"),
            3 if !s.on("win") => self.wyrm_at(3),
            4 => chest(),
            q => Some(if q < 2 || self.outcast() { self.mira() } else { spot("throne.leon") }),
        }
    }
    pub fn wyrm_at(&self, i: usize) -> Option<Vec3> {
        self.foes.iter().find(|f| matches!(&f.sort, super::foes::Sort::Dragon(d) if d.i == i)).map(|f| f.c.pos)
    }
    /// The task in the corner: name and what is left to do.
    pub fn tracker(&self) -> (String, String) {
        let hollow = self.outcast();
        if let Some(c) = self.active() {
            let line = if !self.ready(&c) { format!("{}  {} / {}", c.action, self.count(&c), c.n) } else if hollow { "Collect your reward from Rook in Cinderhollow".into() } else { "Collect your reward from Elsie at the Guild".into() };
            return (c.title, line);
        }
        let s = &self.s;
        let q = s.u("quest").min(4) as usize;
        let title = ["A Zero at the Guild", "Three Stolen Crowns", "The Knight’s Secret", "Wrath of the Dragon", "Hero of Eldoria"][q];
        let opened = s.all("chest.").count();
        let line = match q {
            0 if hollow => "Talk to Rook in Cinderhollow".into(),
            0 => "Find Mira inside the Adventure Guild".into(),
            1 if s.u("kills") < 3 => format!("Defeat crowned slimes  {} / 3", s.u("kills")),
            1 if hollow => "Tell Rook it is done".into(),
            1 => "Report back to Mira".into(),
            2 if s.on("run") => "Bring the rune to Sir Leon at the castle".into(),
            2 => "Defeat a Rune Warden".into(),
            3 if s.on("win") => "Return to Sir Leon".into(),
            3 => "Face Vesper on Ash Mountain · SSS".into(),
            _ if opened >= CHESTS.len() => "Every chest found".into(),
            _ => format!("Find chests  {opened} / {}", CHESTS.len()),
        };
        (title.into(), line)
    }
    pub fn advance(&mut self, q: u32, gold: u32) {
        self.s.set("quest", q as f64);
        self.s.add("gold", gold as f64);
        self.store();
        self.snd("quest", None, 1.0);
        self.tell(format!("+{gold} gold"));
    }
    pub fn seat(id: &str) -> Option<&'static crate::world::map::Seat> {
        SEATS.iter().find(|s| s.name == id)
    }
}
