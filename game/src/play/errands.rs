//! Those who live in the villages have work to do out of doors. In the morning they set out for wood, herbs and stone, and
//! come back with it. Where they go there are wolves and worse, and some of them are attacked. Whoever gets away runs home
//! and tells the Guild, which hangs up a note about just that. Whoever does not is buried, and after a few days somebody
//! else moves in.
//!
//! A journey is four numbers among those the world remembers: when somebody set out, by which lair they work, what has
//! become of them, and when that was. From them everybody works out where somebody is, whether anybody looks or not. What
//! nobody sees is decided here (`rounds`, which the server calls once a second). Close to a player it happens for real: they
//! walk there, monsters see them, and what comes of it is written into the same numbers.

use super::data::*;
use super::folk::F;
use super::steps::Go;
use super::people::{LOOKS, PEOPLE};
use super::*;
use crate::actors::clips::*;
use crate::world::map::{soil, WATER};
use lore::lands::{SEATS, STOPS};
use lore::{wagons, Books};
use std::sync::OnceLock;

/// Seconds in a day, and how fast they walk and run, in metres a second.
const DAY: f64 = needs::DAY as f64;
const PACE: f32 = 1.7;
const FLIGHT: f32 = 4.2;
/// How long they work at least, and how much longer it can take.
const SHIFT: (f32, f32) = (110.0, 110.0);
/// The hours at which they set out, as parts of a day, and how long they wait with it, in seconds.
const MORNING: std::ops::Range<f64> = 0.01..0.30;
const IDLE: f64 = 260.0;
/// How many of a hundred journeys that nobody sees go wrong, and how many of those cost a life.
const RISK: f64 = 0.06;
const DEADLY: f64 = 0.25;
/// Notes of this kind that hang on the board at the same time.
const NOTES: usize = 6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Trade {
    Wood,
    Herbs,
    Stone,
}
impl Trade {
    pub fn tool(self) -> &'static str {
        match self { Trade::Wood => "tool.axe", Trade::Herbs => "", Trade::Stone => "tool.pickaxe" }
    }
    pub fn clip(self) -> &'static Clip {
        match self { Trade::Wood => &CHOPWOOD, Trade::Herbs => &GATHER, Trade::Stone => &MINE }
    }
}
/// Somebody with such work: who among all people, what they do, and the lairs they work by.
pub struct Worker {
    pub i: usize,
    pub trade: Trade,
    pub home: [f32; 2],
    pub lairs: Vec<usize>,
}
/// Which of the hunts on the board a monster belongs to.
pub(super) fn hunt(kind: &str) -> Option<usize> {
    let k = match kind { "goblinthrower" => "goblin", "banditarcher" => "bandit", "orcspear" => "orc", k => k };
    HUNTS.iter().position(|h| h.0 == k)
}
/// Where somebody works by a lair: on their own side of it, a little to one side, and dry.
fn site(home: [f32; 2], lair: usize, seed: f32) -> [f32; 2] {
    let l = &LAIRS[lair];
    let a = (home[0] - l.x).atan2(home[1] - l.z) + (seed * 7.31).fract() * 1.2 - 0.6;
    let r = 16.0 + (seed * 3.17).fract() * 11.0;
    [l.x + a.sin() * r, l.z + a.cos() * r]
}
pub fn workers() -> &'static [Worker] {
    static ALL: OnceLock<Vec<Worker>> = OnceLock::new();
    ALL.get_or_init(|| {
        // whoever has a counter, a chair, a round to go or a title has something to do already
        let idle = |d: &F| [d.title, d.shop, d.role, d.walk, d.job, d.stance, d.ruler, d.court, d.elder].iter().all(|t| t.is_empty()) && !(d.keeper || d.named || d.always || d.sit || d.hollow) && (d.name == "Villager" || d.realm == "dwarf");
        PEOPLE.iter().enumerate().filter(|(i, d)| idle(d) && !town::twins()[*i]).filter_map(|(i, d)| {
            let home = [d.x, d.z];
            let far = |l: &Lair| (l.x - d.x).hypot(l.z - d.z);
            let mut lairs: Vec<usize> = LAIRS.iter().enumerate().filter(|(n, l)| {
                let s = site(home, *n, 0.5);
                l.camp.is_empty() && !l.boss && hunt(l.kind).is_some() && (62.0..190.0).contains(&far(l)) && soil(s[0], s[1]) > WATER + 0.5
            }).map(|q| q.0).collect();
            lairs.sort_by(|a, b| far(&LAIRS[*a]).total_cmp(&far(&LAIRS[*b])));
            lairs.truncate(5);
            (!lairs.is_empty()).then(|| Worker { i, trade: [Trade::Wood, Trade::Herbs, Trade::Stone][if d.realm == "dwarf" { 2 } else { i % 3 }], home, lairs })
        }).collect()
    })
}
pub fn worker(i: usize) -> Option<&'static Worker> {
    static AT: OnceLock<HashMap<usize, usize>> = OnceLock::new();
    AT.get_or_init(|| workers().iter().enumerate().map(|(n, w)| (w.i, n)).collect()).get(&i).map(|n| &workers()[*n])
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    Going,
    Working,
    Returning,
    /// Something was after them, and they run home.
    Running,
    Fallen,
    /// At home again.
    Done,
}
/// How it goes for somebody who is out.
#[derive(Clone, Copy, Debug)]
pub struct Trip {
    pub stage: Stage,
    /// Where they should be by now, and where they work.
    pub at: [f32; 2],
    pub site: [f32; 2],
    pub lair: usize,
    pub chased: bool,
}
fn key(i: usize, what: &str) -> String {
    format!("errand.{i}.{what}")
}
/// Where somebody is on their way, if they are out. `now` is the day and the hour as one number.
pub fn trip(w: &Worker, b: &impl Books, now: f64) -> Option<Trip> {
    let t = b.get(&key(w.i, "t"));
    if t <= 0.0 {
        return None;
    }
    let lair = (b.u(&key(w.i, "l")) as usize).checked_sub(1).filter(|l| *l < LAIRS.len())?;
    let seed = (t * 977.0).fract() as f32;
    let site = site(w.home, lair, seed);
    let way = (site[0] - w.home[0]).hypot(site[1] - w.home[1]);
    let on = |k: f32| [w.home[0] + (site[0] - w.home[0]) * k, w.home[1] + (site[1] - w.home[1]) * k];
    let shift = SHIFT.0 + SHIFT.1 * (seed * 5.0).fract();
    let plain = |now: f64| {
        let s = ((now - t) * DAY).max(0.0) as f32;
        let (out, work) = (way / PACE, way / PACE + shift);
        if s < out { (Stage::Going, s / out) } else if s < work { (Stage::Working, 1.0) } else if s < work + out { (Stage::Returning, 1.0 - (s - work) / out) } else { (Stage::Done, 0.0) }
    };
    let (stage, k) = match b.u(&key(w.i, "f")) {
        0 => plain(now),
        1 => {
            let a = b.get(&key(w.i, "a"));
            let k = plain(a).1 - ((now - a) * DAY) as f32 * FLIGHT / way.max(1.0);
            if k > 0.0 { (Stage::Running, k) } else { (Stage::Done, 0.0) }
        }
        _ => (Stage::Fallen, plain(b.get(&key(w.i, "a"))).1),
    };
    Some(Trip { stage, at: on(k), site, lair, chased: b.u(&key(w.i, "f")) == 1 })
}

/// What `rounds` has to be told by whoever keeps the world.
pub struct Round<'a> {
    pub now: f64,
    /// Seconds since the last time.
    pub dt: f64,
    pub roll: &'a mut dyn FnMut() -> f64,
    /// Whether a player is so close to a place that what happens there happens for real.
    pub seen: &'a dyn Fn([f32; 2]) -> bool,
    /// Whether there is anybody at home in a lair.
    pub alive: &'a dyn Fn(usize) -> bool,
}
/// Sends people out, and decides what becomes of those nobody sees. Gives what is worth a line in the log.
pub fn rounds(b: &mut impl Books, r: &mut Round) -> Vec<String> {
    let mut told = Vec::new();
    let (day, hour) = (r.now.floor(), r.now.fract());
    for w in workers() {
        let d = &PEOPLE[w.i];
        let grave = Play::ident(d);
        let place = village(w.i);
        let Some(t) = trip(w, b, r.now) else {
            let busy = !masons::here(b, w.i) || masons::employed(b, w.i);
            let buried = b.on(&format!("{grave}.n")) && day < b.get(&grave);
            // whoever has had to run for it stays at home until the next morning
            let shaken = day < b.get(&key(w.i, "r"));
            if buried || busy || shaken || !MORNING.contains(&hour) || (r.roll)() > r.dt / IDLE {
                continue;
            }
            let lair = w.lairs[((r.roll)() * w.lairs.len() as f64) as usize % w.lairs.len()];
            b.set(&key(w.i, "l"), lair as f64 + 1.0);
            b.set(&key(w.i, "t"), r.now);
            b.set(&key(w.i, "r"), 0.0);
            continue;
        };
        let lair = &LAIRS[t.lair];
        match t.stage {
            Stage::Working if (r.alive)(t.lair) && !(r.seen)(t.at) && (r.roll)() < r.dt * RISK * lore::tribes::danger(b, t.at[0], t.at[1], r.now) / (SHIFT.0 + SHIFT.1 * 0.5) as f64 => {
                let dies = (r.roll)() < DEADLY;
                b.set(&key(w.i, "a"), r.now);
                b.set(&key(w.i, "f"), if dies { 2.0 } else { 1.0 });
                if dies {
                    b.set(&grave, day + 4.0);
                    b.add(&format!("{grave}.n"), 1.0);
                }
                told.push(format!("{} of {place} was attacked by {} at {:.0} {:.0}, and {}", d.name, lair.kind, t.at[0], t.at[1], if dies { "is dead" } else { "got away" }));
            }
            Stage::Done | Stage::Fallen => {
                // what they found goes into the barn, unless they let go of it on the way
                if let Some(p) = super::haul::place_of(w.i).filter(|_| t.stage == Stage::Done && !t.chased) {
                    lore::goods::bring(b, p, w.trade as usize);
                }
                for k in ["t", "l", "f", "a"] {
                    b.set(&key(w.i, k), 0.0);
                }
                if t.stage == Stage::Done && t.chased {
                    b.set(&key(w.i, "r"), day + 1.0);
                }
                if t.stage == Stage::Done && t.chased && report(b, w.i, t.lair, r.roll) {
                    told.push(format!("{} of {place} has told the Guild about the {} at {:.0} {:.0}", d.name, lair.kind, lair.x, lair.z));
                }
            }
            _ => {}
        }
    }
    told
}
/// The Guild hangs up a note about what somebody has seen, unless there is one about it already.
pub(super) fn report(b: &mut impl Books, i: usize, lair: usize, roll: &mut dyn FnMut() -> f64) -> bool {
    let Some(h) = hunt(LAIRS[lair].kind) else { return false };
    if b.u("serial") < 100 {
        b.set("serial", 100.0);
    }
    let last = b.u("serial");
    let have: Vec<u32> = (last.saturating_sub(60).max(100)..last).filter(|i| b.on(&format!("bounty.{i}.w"))).collect();
    if have.len() >= NOTES || have.iter().any(|i| b.u(&format!("bounty.{i}.l")) as usize == lair + 1) {
        return false;
    }
    let id = b.add("serial", 1.0) as u32 - 1;
    if let Some(old) = id.checked_sub(60) {
        b.forget(&format!("bounty.{old}."));
    }
    let soul = b.get(&format!("{}.n", Play::ident(&PEOPLE[i])));
    let n = 3.0 + (roll() * 3.0).floor();
    let gold = lore::tables::pay(HUNTS[h].3, 0.35 + roll() as f32 * 0.35) as f64;
    for (k, v) in [("h", h as f64 + 1.0), ("n", n), ("g", gold), ("w", i as f64 + 1.0), ("l", lair as f64 + 1.0), ("s", soul)] {
        b.set(&format!("bounty.{id}.{k}"), v);
    }
    true
}

// ---------- what it says on the note ----------
/// Who somebody is, for the log.
pub fn told(i: usize) -> String {
    PEOPLE.get(i).map_or(String::new(), |d| format!("{} of {}", d.name, village(i)))
}
/// The village somebody lives in.
fn village(i: usize) -> &'static str {
    let d = &PEOPLE[i];
    let far = |x: f64, z: f64| (x as f32 - d.x).hypot(z as f32 - d.z);
    STOPS.iter().map(|s| (far(s.x, s.z), s.name)).chain(SEATS.iter().map(|s| (far(s.x, s.z), s.name))).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1
}
/// Which way one place lies from another. North is where the snow is.
fn quarter(from: [f32; 2], to: [f32; 2]) -> &'static str {
    let a = (to[0] - from[0]).atan2(from[1] - to[1]);
    ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"][((a / (PI * 0.25)).round() as i32).rem_euclid(8) as usize]
}
pub struct Tale {
    pub title: String,
    pub who: String,
    pub text: String,
}
/// What somebody has to tell about a lair. `first` is their name, and `seed` picks the words.
pub(super) fn tale(i: usize, lair: usize, first: &str, seed: u32) -> Option<Tale> {
    let l = LAIRS.get(lair)?;
    let (place, they) = (village(i), HUNTS[hunt(l.kind)?].1);
    let Some(w) = worker(i) else { return Some(waylaid(l, place, they, first, seed, super::haul::wagon_of(i).is_none())) };
    let way = quarter(w.home, [l.x, l.z]);
    let (work, thing) = match w.trade {
        Trade::Wood => (format!("I was cutting wood {way} of {place} when {they} came out from between the trees."), "axe"),
        Trade::Herbs => (format!("I was on my knees picking herbs {way} of {place}, and when I looked up there were {they}."), "basket"),
        Trade::Stone => (format!("I was breaking stone {way} of {place}, and {they} did not care for the noise."), "pickaxe"),
    };
    let end = match seed % 5 {
        0 => format!("I ran. My {thing} is still there."),
        1 => "I can run faster than I thought. I would rather not find out again.".into(),
        2 => "We need to go back there tomorrow. Please go today.".into(),
        3 => "Next time it may be somebody who runs slower than I do.".into(),
        _ => format!("Nobody dares to go there now, and the {} will not wait.", match w.trade { Trade::Wood => "winter", Trade::Herbs => "herbs", Trade::Stone => "mason" }),
    };
    let short = match HUNTS[hunt(l.kind)?].0 { "slime" => "Slimes", "wolf" => "Wolves", "goblin" => "Goblins", "bandit" => "Bandits", "orc" => "Orcs", "golem" => "Wardens", _ => "Monsters" };
    Some(Tale { title: format!("{short} near {place}"), who: format!("{first} of {place}"), text: format!("“{work} {end}”") })
}

/// What is told of a wagon that something came for on the road: by whoever drove it, or by somebody who has waited for it at home.
fn waylaid(l: &Lair, place: &str, they: &str, first: &str, seed: u32, lost: bool) -> Tale {
    let far = |x: f64, z: f64| (x as f32 - l.x).hypot(z as f32 - l.z);
    let by = STOPS.iter().map(|s| (far(s.x, s.z), s.name)).chain(SEATS.iter().map(|s| (far(s.x, s.z), s.name))).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
    let end = match seed % 4 {
        0 => "Half the load lies in the ditch, and there it stays until somebody has cleared the road.",
        1 => "The horse ran, and I let her. She is the clever one of us.",
        2 => "There is bread in the shops because wagons get through. This one nearly did not.",
        _ => "Nobody wants to drive there now. Ask in the shops how long that will do.",
    };
    let short = match HUNTS[hunt(l.kind).unwrap_or(0)].0 { "slime" => "Slimes", "wolf" => "Wolves", "goblin" => "Goblins", "bandit" => "Bandits", "orc" => "Orcs", _ => "Wardens" };
    if lost {
        let end = match seed % 3 {
            0 => "Nobody has climbed down from it. We have sent for a new horse, and we do not know whom to send with it.",
            1 => "Whoever drove it is not coming home. Somebody has to see to it that the next one does.",
            _ => "There is still a plate on the table for whoever drove it.",
        };
        return Tale { title: format!("{short} by the road near {by}"), who: format!("{first} of {place}"), text: format!("“Our wagon stands by the road near {by}, and {they} were seen there. {end}”") };
    }
    Tale { title: format!("{short} by the road near {by}"), who: format!("{first} of {place}"), text: format!("“The wagon of {place} was on the road near {by} when {they} came for it. {end}”") }
}
/// The lair a monster comes from: its own, if it has one, and otherwise the nearest of its kind.
pub(super) fn lair_of(kind: &str, key: u32, at: [f32; 2]) -> Option<usize> {
    let far = |l: &Lair| (l.x - at[0]).hypot(l.z - at[1]);
    (key as usize).checked_sub(1).filter(|l| LAIRS.get(*l).is_some_and(|l| hunt(l.kind) == hunt(kind))).or_else(|| LAIRS.iter().enumerate().filter(|l| l.1.camp.is_empty() && hunt(l.1.kind) == hunt(kind) && far(l.1) < 600.0).min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|l| l.0))
}

impl Play {
    /// The day and the hour as one number.
    pub fn today(&self) -> f64 {
        self.s.get("day") + self.s.get("clock")
    }
    /// Where one of all people is on their way, if they are out working.
    pub fn trip_of(&self, i: usize) -> Option<(&'static Worker, Trip)> {
        let w = worker(i)?;
        trip(w, &self.s, self.today()).filter(|t| !matches!(t.stage, Stage::Done | Stage::Fallen)).map(|t| (w, t))
    }
    /// What stands on a note that somebody is behind: their number, the lair, and what they tell.
    pub fn told_by(&self, note: &str, id: u32) -> Option<Tale> {
        let i = (self.s.u(&format!("{note}.w")) as usize).checked_sub(1).filter(|i| *i < PEOPLE.len())?;
        tale(i, self.source(note)?, &self.first_name(i, self.s.u(&format!("{note}.s"))), id)
    }
    pub fn source(&self, note: &str) -> Option<usize> {
        (self.s.u(&format!("{note}.l")) as usize).checked_sub(1).filter(|l| *l < LAIRS.len())
    }
    fn first_name(&self, i: usize, soul: u32) -> String {
        let d = &PEOPLE[i];
        let female = Play::look_of(d, soul).0.look(d.look as u32 + 200).build.female;
        let kin = match LOOKS[d.look].race { Race::Elf => 1, Race::Beast => 2, Race::Orc => 3, Race::Demon => 4, _ => 0 };
        minds::mind(d.realm, d.name, d.x, d.z, soul, kin, female, true, d.title, false, &self.s).first
    }
    /// Without a server the world is kept here.
    pub(super) fn errands_update(&mut self, dt: f32) {
        self.errand_t += dt;
        if self.net.is_some() || self.errand_t < 1.0 {
            return;
        }
        let me = self.men[0].pos;
        let now = self.today();
        let mut s = std::mem::take(&mut self.s);
        let rng = &mut self.rng;
        let mut r = Round { now, dt: self.errand_t as f64, roll: &mut || rng.f() as f64, seen: &|p| (p[0] - me.x).hypot(p[1] - me.z) < SEEN, alive: &|_| true };
        rounds(&mut s, &mut r);
        haul::rounds(&mut s, &mut r);
        masons::rounds(&mut s, &mut r);
        self.s = s;
        self.errand_t = 0.0;
        self.tribe_rounds();
    }
    /// Somebody is out since so many seconds, for testing. Gives how it goes for them.
    pub fn sent_out(&mut self, i: usize, secs: f32) -> Option<Trip> {
        let (w, now) = (worker(i)?, self.today());
        for (k, v) in [("l", w.lairs[0] as f64 + 1.0), ("t", now - secs as f64 / DAY), ("f", 0.0), ("a", 0.0)] {
            self.s.set(&key(i, k), v);
        }
        trip(w, &self.s, now)
    }
    /// Somebody who is out has met something with teeth, and will have something to tell.
    pub(super) fn chased(&mut self, i: usize, by: Who) {
        self.wagon_chased(i, by);
        let f = &self.folk[i];
        let Some((w, t)) = self.trip_of(f.i).filter(|_| f.ghost.is_none()) else { return };
        let Who::Foe(id) = by else { return };
        let Some(e) = self.foe(id) else { return };
        let Some(k) = e.kind().filter(|k| hunt(k.id).is_some()) else { return };
        if t.chased {
            return;
        }
        // the lair it came from, if it has one of its own, otherwise the one they knew about, and otherwise the nearest of its kind
        let own = (e.key as usize).checked_sub(1).filter(|l| LAIRS.get(*l).is_some_and(|l| hunt(l.kind) == hunt(k.id)));
        let lair = own.or((hunt(LAIRS[t.lair].kind) == hunt(k.id)).then_some(t.lair)).or_else(|| lair_of(k.id, e.key, t.at));
        let Some(lair) = lair else { return };
        let now = self.today();
        self.s.set(&key(w.i, "l"), lair as f64 + 1.0);
        self.s.set(&key(w.i, "a"), now);
        self.s.set(&key(w.i, "f"), 1.0);
    }
    /// And somebody did not come home.
    pub(super) fn lost(&mut self, i: usize) {
        self.wagon_lost(i);
        let f = &self.folk[i];
        if let Some((w, _)) = self.trip_of(f.i).filter(|_| f.ghost.is_none()) {
            let now = self.today();
            self.s.set(&key(w.i, "a"), now);
            self.s.set(&key(w.i, "f"), 2.0);
        }
    }
    /// What they carry and whether they are out, for whoever sees them.
    pub(super) fn dress_for_work(&mut self, i: usize) {
        let t = self.trip_of(self.folk[i].i);
        let drives = self.haul_of(self.folk[i].i).is_some_and(|h| h.stage != wagons::Stage::Lost);
        let chore = self.chore_of(self.folk[i].i);
        let wagon = super::haul::wagon_of(self.folk[i].i);
        let holds = drives && wagon.and_then(|n| self.rig(n)).and_then(|r| self.lugs(r)).is_some_and(|l| l.holds.is_some());
        let f = &mut self.folk[i];
        if (t.is_some() || drives) && !f.toils {
            f.drop_all();
        }
        f.toils = t.is_some() || drives;
        f.carries = t.filter(|(_, t)| !t.chased).map_or("", |(w, _)| w.trade.tool());
        f.loaded = if holds { "freight" } else { "" };
        if let Some(c) = chore.filter(|_| f.state == super::folk::Calm::Calm) {
            (f.carries, f.loaded) = (c.tool, c.load);
        }
        if t.is_none_or(|t| t.1.stage != Stage::Working) {
            f.spot = None;
        }
    }
    /// The next step of somebody who is out.
    pub(super) fn at_work(&mut self, i: usize, dt: f32) -> Option<Go> {
        let (w, t) = self.trip_of(self.folk[i].i)?;
        let p = self.folk[i].c.pos;
        let flat = |q: [f32; 2]| v3(q[0], p.y, q[1]);
        self.folk[i].away = true;
        if matches!(t.stage, Stage::Running | Stage::Returning) {
            let run = t.stage == Stage::Running;
            let f = &mut self.folk[i];
            if f.playing(w.trade.clip()) {
                f.stop();
            }
            if (flat(w.home) - p).flat() < 2.0 {
                return Some(Go::stand(self.folk[i].c.yaw));
            }
            if run && self.folk[i].line.is_none() && self.rng.f() < dt * 0.12 {
                let t = self.pick(&["The Guild has to hear of this!", "Do not go out there!", "They were right behind me!"]);
                self.folk[i].say(t, 3.0);
            }
            return Some(Go::walk(if run { FLIGHT } else { PACE }, self.walks(i, flat(w.home), dt)));
        }
        // the nearest thing of the kind they are after, or the ground
        if self.folk[i].spot.is_none() && (flat(t.site) - p).flat() < 9.0 {
            let q = flat(t.site);
            let stands = self.w.solids.near(q.x, q.z).iter().filter(|b| b.round && (0.12..1.6).contains(&b.a) && match w.trade { Trade::Wood => b.h > 2.0, Trade::Stone => (0.4..2.2).contains(&b.h), Trade::Herbs => false });
            let near = stands.map(|b| (v3(b.x, p.y, b.z), b.a)).min_by(|a, b| (a.0 - q).flat().total_cmp(&(b.0 - q).flat())).filter(|b| (b.0 - q).flat() < 10.0);
            let from = (flat(w.home) - near.map_or(q, |n| n.0)).norm();
            self.folk[i].spot = Some(near.map_or((q + from * 0.5, q), |(c, r)| (c + from * (r + 0.78), c)));
        }
        let (stand, face) = self.folk[i].spot.unwrap_or((flat(t.site), flat(t.site)));
        if (stand - p).flat() > if self.folk[i].still() { 0.7 } else { 1.3 } {
            let f = &mut self.folk[i];
            if f.playing(w.trade.clip()) {
                f.stop();
            }
            // whoever cannot get any closer makes do with where they are
            if t.stage == Stage::Working && (stand - p).flat() < 18.0 && f.nav.no_nearer(p) {
                f.spot = Some((p, stand));
            }
            return Some(Go::walk(PACE, self.walks(i, stand, dt)));
        }
        let f = &mut self.folk[i];
        if t.stage == Stage::Working && f.still() {
            f.play(w.trade.clip(), 0.9);
        }
        Some(Go::stand((face - p).yaw()))
    }
}
/// So close to a player, everything out there happens for real.
pub const SEEN: f32 = 150.0;

#[cfg(test)]
mod told {
    use super::*;
    use lore::books::Hero;
    /// A little world that is nothing but books.
    fn days(b: &mut Hero, n: f64, seen: bool) -> Vec<String> {
        let mut r = Rng::new(7);
        let (mut now, mut l) = (b.get("day"), Vec::new());
        while now < b.get("day") + n {
            l.extend(rounds(b, &mut Round { now, dt: 1.0, roll: &mut || r.f() as f64, seen: &|_| seen, alive: &|_| true }));
            now += 1.0 / DAY;
        }
        b.set("day", now.floor());
        l
    }
    #[test]
    fn villagers_have_work_and_places_to_do_it() {
        assert!(workers().len() >= 40, "only {} have work", workers().len());
        for w in workers() {
            assert!(std::ptr::eq(worker(w.i).unwrap(), w));
            for l in &w.lairs {
                for s in 0..12 {
                    let q = site(w.home, *l, s as f32 / 12.0);
                    let near = (q[0] - LAIRS[*l].x).hypot(q[1] - LAIRS[*l].z);
                    assert!((15.0..28.0).contains(&near), "{near} m from the lair");
                }
            }
        }
    }
    #[test]
    fn a_day_out_is_a_way_there_work_and_a_way_home() {
        let w = &workers()[0];
        let mut b = Hero::default();
        assert!(trip(w, &b, 3.1).is_none());
        b.set(&key(w.i, "l"), w.lairs[0] as f64 + 1.0);
        b.set(&key(w.i, "t"), 3.1);
        let at = |b: &Hero, s: f64| trip(w, b, 3.1 + s / DAY).unwrap();
        let (mut last, mut seen) = (at(&b, 0.0), vec![Stage::Going]);
        for s in 1..700 {
            let t = at(&b, s as f64);
            let step = (t.at[0] - last.at[0]).hypot(t.at[1] - last.at[1]);
            assert!(step < PACE * 1.1, "{step} m in a second");
            if t.stage != last.stage { seen.push(t.stage) }
            last = t;
        }
        assert_eq!(seen, [Stage::Going, Stage::Working, Stage::Returning, Stage::Done]);
        // whoever is chased is home sooner, and whoever falls stays where they fell
        let half = (0..700).find(|s| at(&b, *s as f64).stage == Stage::Working).unwrap() as f64 + 5.0;
        let there = at(&b, half).at;
        b.set(&key(w.i, "a"), 3.1 + half / DAY);
        b.set(&key(w.i, "f"), 1.0);
        assert!(at(&b, half + 1.0).stage == Stage::Running && at(&b, half + 60.0).stage == Stage::Done);
        b.set(&key(w.i, "f"), 2.0);
        assert!(at(&b, half + 300.0).stage == Stage::Fallen && at(&b, half + 300.0).at == there);
    }
    #[test]
    fn what_happens_out_there_ends_up_on_the_board() {
        let mut b = Hero::default();
        b.set("day", 1.0);
        let l = days(&mut b, 12.0, false);
        let of = |t: &str| l.iter().filter(|q| q.contains(t)).count();
        assert!(of("got away") > 6 && of("is dead") > 0 && of("has told the Guild") > 2, "{l:#?}");
        let notes: Vec<u32> = (100..b.u("serial")).filter(|i| b.on(&format!("bounty.{i}.w"))).collect();
        assert!((1..=NOTES).contains(&notes.len()));
        for i in notes {
            let of = |k: &str| b.u(&format!("bounty.{i}.{k}")) as usize;
            let (w, lair, h) = (of("w") - 1, of("l") - 1, of("h") - 1);
            assert!(hunt(LAIRS[lair].kind) == Some(h) && worker(w).is_some() && (3..=5).contains(&of("n")) && of("g") > 0);
            let t = tale(w, lair, "Marta", i).unwrap();
            assert!(t.title.contains(village(w)) && t.who.starts_with("Marta of ") && t.text.contains(HUNTS[h].1) && t.text.ends_with('”'), "{}: {}", t.title, t.text);
        }
        // where somebody looks, only what they see happens
        let mut b = Hero::default();
        b.set("day", 1.0);
        assert!(days(&mut b, 3.0, true).is_empty());
        // nobody is out in the middle of the night
        assert!(workers().iter().all(|w| trip(w, &b, 3.8).is_none_or(|t| t.stage == Stage::Done)));
    }
    /// On a server it is the server's own world that sees it, and it has to be able to say so.
    #[test]
    fn what_the_servers_world_sees_reaches_its_books() {
        let mut s = crate::save::Save::fresh("Nobody", "hunter", "human").abroad();
        s.set("errand.83.f", 1.0);
        s.set("stock.empire.kitchen.bread", 9.0);
        let l = std::mem::take(&mut s.away.as_mut().unwrap().news);
        assert!(matches!(&l[..], [wire::Say::Set { key, v }] if key == "errand.83.f" && *v == 1.0), "{l:?}");
        assert!(l.iter().all(Play::may_be_told));
    }
    #[test]
    fn north_is_where_the_snow_is() {
        assert_eq!([[0., -9.], [9., -9.], [9., 0.], [0., 9.], [-9., 0.]].map(|q| quarter([0., 0.], q)), ["north", "north-east", "east", "south", "west"]);
    }
}
