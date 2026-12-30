//! Playing with others. The server keeps the heroes and what the world remembers, and says who moves what.
//!
//! Every program works out its own hero, and nothing else about them is believed. Everything else that moves, be it a
//! monster, a deer, a dragon, a baker or an adventurer, is moved by one program at a time. For the others it is a
//! ghost: it follows what is heard about it, it can hurt whoever sits here, and blows against it are sent to where it
//! lives. Whoever moves it can change at any time.
//!
//! - `men`: other players, and those who go about like players: companions, adventurers, opponents in the ring
//! - `beasts`: monsters, animals and dragons
//! - `souls`: people in towns
//! - `world`: shops, quests, trees, chests, tents: whatever stays when one has left
//! - `table`: who is here, what they say, parties and duels

mod beasts;
pub mod double;
mod men;
mod souls;
mod table;
mod trial;
mod world;

use super::combat::*;
use super::depths::number;
use super::fighter::*;
use super::foes::*;
use super::*;
use crate::actors::{clips::*, gestures::*};
use std::collections::{BTreeMap, HashSet};
use std::time::Instant;
use wire::{aim, doing, link::*, Hear, Say};

pub use men::card;
pub use souls::Told;
pub use world::plant;

use lore::prey::{group_of, BELOW, BROOD, EACH, FLOOR, HERD, RIVAL, SOUL, WYRM};
/// How far away others still have to see what one's monsters do, and one's townsfolk.
const SIGHT: f32 = 300.0;
const CLOSE: f32 = 120.0;

/// Movements by number. New ones go last, so that both sides mean the same.
static CLIPS: [&Clip; 80] = [&SLASH1, &SLASH2, &SLASH3, &LUNGE, &SPIN, &PARRY, &SKYFALL, &HEAVY1, &HEAVY2, &BASH, &CHARGE, &ROAR, &DRAW, &LOOSE, &BOLT1, &BOLT2, &RAISE, &SLAM, &CHANNEL, &THROW, &DROP, &CLAP, &EAT, &DRINK, &CHOPWOOD, &SAWING, &MINE, &PICK, &GATHER, &CAST, &ANGLE, &REEL, &BUTCHER, &ROLL, &HURT, &STUN, &DIE, &CHOP, &SWEEP, &STAB, &HURL, &LEAPSLAM, &RISING, &SHOOTBOW, &FLIP, &LAND, &RIDE, &WAVE, &NOD, &TALK1, &TALK2, &SALUTE, &LOOK, &STRETCH, &TWIRL, &INSPECT, &COWER, &SMITH, &STIR, &WRITE, &WIPE, &CHEER, &CLAPPING, &LAUGH, &SITCHAIR, &TOAST, &LUTE, &DIE2, &SIT, &WARM, &THINK, &SHRUG, &POINT, &BOW, &CLAPPED, &TEND, &SUP, &RISE, &TAKE, &SETDOWN];
const STOP: u8 = 255;
fn clip_no(c: &'static Clip) -> Option<u8> {
    CLIPS.iter().position(|k| std::ptr::eq(*k, c)).map(|i| i as u8)
}

/// The last that was heard of somebody another program moves.
pub struct Ghost {
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub air: f32,
    pub age: f32,
}
struct Peer {
    card: wire::Card,
    look: Look,
    at: Option<wire::Move>,
    /// The fighter that stands for them, while they are in the same place.
    man: Option<u32>,
    ms: u16,
    /// Their fire and their tent.
    camp: Vec<(Vec3, bool, f32)>,
}
pub struct Online {
    pub link: Link,
    pub me: u32,
    pub server: String,
    pvp: bool,
    wild: bool,
    pub name: String,
    peers: BTreeMap<u32, Peer>,
    /// The groups one has said to be near, and those one moves.
    near: HashSet<u32>,
    own: HashSet<u32>,
    /// When one last asked to move a group.
    asked: HashMap<u32, f32>,
    /// Who is dead and until when.
    until: HashMap<u32, f32>,
    chat: Vec<table::Line>,
    pub typing: Option<String>,
    /// Everybody in the party, oneself included, or nobody.
    party: Vec<u32>,
    duel: Option<u32>,
    /// Who has asked for something: who, whether it is a duel, and how long ago.
    asks: Vec<(u32, bool, f32)>,
    /// Quests the others in the party have shown.
    offers: Vec<(u32, wire::Quest)>,
    /// Whether one keeps the shops going.
    /// Everything that was ever said by somebody else's townsfolk, once.
    lines: HashMap<String, &'static str>,
    age: f32,
    move_t: f32,
    fig_t: f32,
    beast_t: f32,
    soul_t: f32,
    life_t: f32,
    /// When something was last heard of anybody who lives in the world.
    news_t: f32,
    den_t: f32,
    ping_t: f32,
    save_t: f32,
    pinged: Option<Instant>,
    ms: u32,
    card: Option<wire::Card>,
    camp: Option<(Vec<f32>, Vec<f32>)>,
    /// Whether the server moves everybody but the players.
    kept: bool,
    /// Whose double this is, if it is one.
    double: Option<u32>,
    /// What the others say with their voices, as it came: who, and whether they are near. Whoever plays it takes it from here.
    pub voices: Vec<(u32, bool, Vec<u8>)>,
    /// Those one does not want to hear.
    pub muted: HashSet<u32>,
    /// What the server made of what one said to somebody in the world, once it has.
    pub heard: Option<String>,
    /// Whether voices are passed on here, and whether people hear what is said to them.
    pub can: (bool, bool),
}
/// What a server tells when one enters its world.
#[derive(Default)]
pub struct Arrival {
    pub you: u32,
    pub name: String,
    pub numbers: Vec<(String, f64)>,
    pub words: Vec<(String, String)>,
    pub clock: f64,
    pub day: f64,
    pub sky: u8,
}
impl Arrival {
    /// Collects what is said until one is in. Gives whether that was the last of it.
    pub fn hears(&mut self, m: Hear) -> bool {
        match m {
            Hear::Numbers { list } => self.numbers.extend(list),
            Hear::Words { list } => self.words.extend(list),
            Hear::Entered { you, name, clock, day, sky } => {
                (self.you, self.name, self.clock, self.day, self.sky) = (you, name, clock, day, sky);
                return true;
            }
            _ => {}
        }
        false
    }
    /// The hero, in a world with a memory of its own.
    pub fn hero(&self, text: &str) -> Save {
        let mut s = Save::parse(text).abroad();
        for (k, v) in self.numbers.iter().filter(|n| wire::world::number(&n.0)) {
            s.put(k, *v);
        }
        for (k, v) in self.words.iter().filter(|n| wire::world::word(&n.0)) {
            s.say_quietly(k, v);
        }
        s.put("clock", self.clock.clamp(0.0, 0.99999));
        s.put("day", self.day.max(0.0));
        s.put("sky", self.sky.min(4) as f64);
        s
    }
}
impl Online {
    /// Where one is and whom one is near is told at once.
    pub(super) fn hurry(&mut self) {
        (self.move_t, self.den_t) = (0.0, 0.0);
    }
    /// How it stands with the server, in a line, for the log.
    pub fn standing(&self) -> String {
        format!("on {} as {}, {} ms away, {} others, near {} groups and moving {}, party {:?}, duel {:?}{}", self.server, self.name, self.ms, self.peers.len(), self.near.len(), self.own.len(), self.party, self.duel, self.link.over.as_ref().map_or(String::new(), |w| format!(", and the line is broken: {w}")))
    }
    pub fn new(link: Link, w: &Welcome, a: &Arrival) -> Online {
        let mut n = Online { link, me: a.you, server: w.server.clone(), pvp: w.pvp, wild: w.wild, name: a.name.clone(), peers: BTreeMap::new(), near: HashSet::new(), own: HashSet::new(), asked: HashMap::new(), until: HashMap::new(), chat: Vec::new(), typing: None, party: Vec::new(), duel: None, asks: Vec::new(), offers: Vec::new(), lines: HashMap::new(), age: 0.0, move_t: 0.0, fig_t: 0.0, beast_t: 0.0, soul_t: 0.0, life_t: 0.0, news_t: f32::MIN, den_t: 0.0, ping_t: 0.0, save_t: 1.0, pinged: None, ms: 0, card: None, camp: None, kept: false, double: None, voices: Vec::new(), muted: HashSet::new(), heard: None, can: (false, false) };
        n.note("", format!("You are on {}. Enter to write, Tab to see who is here.", w.server));
        if !w.motd.is_empty() {
            n.note(&w.server, w.motd.clone());
        }
        n
    }
    /// A number for something that is only here because one plays.
    pub fn own_key(&self, id: u32) -> (u32, u32) {
        // a double and its player call up things of their own, with numbers of their own
        let me = if self.double.is_some() { self.me ^ 0x10000 } else { self.me };
        (BROOD | (me & 0x1ffff) << 14 | id & 0x3fff, wire::PERSONAL + self.me)
    }
    fn mine(&self, group: u32) -> bool {
        self.own.contains(&group) || group == wire::PERSONAL + self.me
    }
    /// The words a townsperson of somebody else's says. There are not many different ones.
    fn line(&mut self, t: String) -> &'static str {
        if let Some(l) = self.lines.get(&t) {
            return l;
        }
        if self.lines.len() > 5000 {
            return "…";
        }
        let l: &'static str = Box::leak(t.clone().into_boxed_str());
        self.lines.insert(t, l);
        l
    }
}
fn a3(v: Vec3) -> [f32; 3] {
    [v.x, v.y, v.z]
}
fn vec(v: [f32; 3]) -> Vec3 {
    v3(v[0], v[1], v[2])
}

impl Play {
    /// The world is ready, and from now on it is shared.
    pub fn connect(&mut self, n: Online) {
        self.net = Some(Box::new(n));
        self.furnish_world();
        // those who were put in their places while nobody else was here wait until somebody says who moves them
        self.folk.clear();
        self.out_there.iter_mut().for_each(|o| *o = false);
        self.folk_t = 0.0;
        self.foes.retain(|f| f.lair.is_none());
        for f in &mut self.foes {
            if let Sort::Dragon(d) = &f.sort {
                (f.key, f.group) = (WYRM + d.i as u32, WYRM + d.i as u32);
                f.c.dead = false;
                f.c.corpse = 0.0;
                let g = Ghost::of(&f.c);
                f.haunted(Some(g));
            }
        }
        for i in 0..self.lives.len() {
            if let Some(id) = self.lives[i].f.take() {
                self.men.retain(|m| m.id != id);
            }
        }
        self.bivouacs.clear();
    }
    pub fn is_peer(&self, w: Who) -> bool {
        self.net.is_some() && matches!(w, Who::Man(i) if self.men.iter().any(|m| m.id == i && m.peer.is_some()))
    }
    /// Whether another program moves somebody.
    pub fn elsewhere(&self, w: Who) -> bool {
        self.net.is_some() && match w {
            Who::Man(_) => self.is_peer(w),
            Who::Foe(i) => self.foe(i).is_some_and(|f| f.ghost.is_some()),
            Who::Folk(i) => self.folk.iter().any(|f| f.c.id == i && f.ghost.is_some()),
            Who::None => false,
        }
    }
    /// Whether a player and somebody else's hero can hurt each other: in a duel, or where everybody may.
    pub fn quarrel(&self, w: Who) -> bool {
        let Some(n) = &self.net else { return false };
        let Who::Man(i) = w else { return false };
        let Some(m) = self.men.iter().find(|m| m.id == i) else { return false };
        // companions and adventurers stay out of it
        // out in the wild there is no law. In towns there is, unless whoever runs the server says otherwise
        let wild = || n.wild && !self.safe(self.men[0].pos) && !self.safe(m.pos);
        m.peer.is_some_and(|p| m.key == 0 && (n.duel == Some(p) || n.duel.is_none() && !n.party.contains(&p) && (n.pvp || wild())))
    }
    /// In the middle of a duel with another player.
    pub fn in_duel(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.duel.is_some())
    }
    /// Whether somebody else's hero is in the same party.
    fn ally(&self, w: Who) -> bool {
        let (Some(n), Who::Man(i)) = (&self.net, w) else { return false };
        self.men.iter().find(|m| m.id == i).and_then(|m| m.peer).is_some_and(|p| n.party.contains(&p))
    }
    /// Whether one has done one's part in somebody's death, or somebody in one's party has.
    pub fn earned(&self, i: usize, src: Who) -> bool {
        let f = &self.foes[i];
        self.net.is_none() || f.key == 0 || f.c.by_me > f.c.max * 0.05 || self.ally(src) && (f.c.pos - self.men[0].pos).flat() < 90.0
    }
    /// Said so loudly that everybody near hears it.
    pub fn proclaim(&mut self, who: impl Into<String>, t: impl Into<String>) {
        let (who, t) = (who.into(), t.into());
        if self.net.is_some() && !self.is_double() {
            self.outbox.push(Say::Shout { who: who.clone(), text: t.clone() });
        }
        self.shout(who, t);
    }
    /// Where one is, as a number: 0 for the open world.
    pub fn whereabouts(&self) -> u16 {
        self.deep.as_ref().map_or(0, |d| number(d.d, d.f) as u16 + 1)
    }
    fn man_of(&self, id: u32) -> Option<u32> {
        self.net.as_ref()?.peers.get(&id)?.man
    }
    fn outward(&self, w: Who) -> (u8, u32) {
        let me = self.net.as_ref().map_or(0, |n| n.me);
        match w {
            Who::Man(i) => {
                let m = self.m(i);
                match m.peer {
                    _ if m.key != 0 => (aim::LIFE, m.key),
                    Some(p) => (aim::PLAYER, p),
                    // what somebody has called up is only seen here: whoever goes for it goes for them
                    None => (aim::PLAYER, me),
                }
            }
            Who::Foe(i) => self.foe(i).filter(|f| f.key != 0).map_or((aim::NOBODY, 0), |f| (aim::LIFE, f.key)),
            Who::Folk(i) => self.folk.iter().find(|f| f.c.id == i).map_or((aim::NOBODY, 0), |f| (aim::LIFE, f.key())),
            Who::None => (aim::NOBODY, 0),
        }
    }
    fn inward(&self, (k, n): (u8, u32)) -> Who {
        match k {
            aim::PLAYER if self.net.as_ref().is_some_and(|q| q.me == n) => Who::Man(0),
            aim::PLAYER => self.man_of(n).map_or(Who::None, Who::Man),
            aim::LIFE => {
                let man = self.men.iter().find(|m| m.key == n && n != 0).map(|m| m.who());
                man.or_else(|| self.keyed(n).map(|i| self.foes[i].who())).or_else(|| self.resident(n).map(|i| self.folk[i].who())).unwrap_or(Who::None)
            }
            _ => Who::None,
        }
    }
    fn keyed(&self, key: u32) -> Option<usize> {
        (key != 0).then(|| self.foes.iter().position(|f| f.key == key))?
    }
    /// How far away the nearest player is.
    pub fn eyes(&self, p: Vec3) -> f32 {
        let online = self.net.is_some();
        self.men.iter().filter(|m| m.id == 0 || online && m.peer.is_some() && m.key == 0).map(|m| (m.pos - p).flat()).fold(f32::MAX, f32::min)
    }
    /// Asks to be the one who moves somebody.
    pub fn take_over(&mut self, group: u32) {
        let time = self.time;
        let Some(n) = &mut self.net else { return };
        if n.double.is_some() || n.mine(group) || !n.near.contains(&group) || n.asked.get(&group).is_some_and(|t| time - t < 1.0) {
            return;
        }
        n.asked.insert(group, time);
        if n.kept {
            // the server goes on moving them, and only has to know that somebody stands there
            return self.deal(group, wire::deal::HEED, 0.0);
        }
        self.outbox.push(Say::Claim { group });
    }
    /// Whether anybody else is close enough to a place to see what goes on there.
    fn watched(&self, p: Vec3, r: f32) -> bool {
        let here = self.whereabouts();
        self.net.as_ref().is_some_and(|n| n.peers.values().any(|q| q.at.as_ref().is_some_and(|a| lore::wells::apart((a.place, a.pos), (here, a3(p))) < r)))
    }

    // ---------- what is told ----------
    /// At the end of every moment: where one is, what one's monsters do, and how one looks.
    pub fn report(&mut self, dt: f32) {
        if self.net.is_none() {
            return;
        }
        self.homes(dt);
        self.gestures();
        let place = self.whereabouts();
        let near = self.watched(self.men[0].pos, SIGHT);
        // whoever one speaks with is told so again and again, for as long as it lasts
        if let Some(i) = self.host.filter(|_| self.kept() && self.open != Page::None).and_then(|h| self.folk.iter().position(|f| f.c.id == h)) {
            self.address(i);
        }
        let mut l = std::mem::take(&mut self.outbox);
        if let Some(a) = &mut self.s.away {
            l.append(&mut a.news);
        }
        // whatever was being done is over with the moment
        self.s.why("");
        let n = self.net.as_mut().unwrap();
        n.age += dt;
        n.chat.iter_mut().for_each(|c| c.age += dt);
        n.asks.iter_mut().for_each(|a| a.2 += dt);
        n.asks.retain(|a| a.2 < 60.0);
        for t in [&mut n.move_t, &mut n.fig_t, &mut n.beast_t, &mut n.soul_t, &mut n.life_t, &mut n.ping_t, &mut n.save_t] {
            *t -= dt;
        }
        let due = |t: &mut f32, every: f32| {
            let d = *t <= 0.0;
            if d {
                *t = every;
            }
            d
        };
        let double = n.double.is_some();
        let (moves, figs, beasts, souls, lives, ping) = (due(&mut n.move_t, 0.05), due(&mut n.fig_t, 0.1), due(&mut n.beast_t, 0.1), due(&mut n.soul_t, 0.2), due(&mut n.life_t, 1.0), due(&mut n.ping_t, 2.0));
        if ping && !double {
            n.pinged = Some(Instant::now());
            l.push(Say::Ping { t: n.ms.max(1) });
            let c = wire::Card { name: n.name.clone(), ..card(&self.s) };
            if n.card.as_ref() != Some(&c) {
                n.card = Some(c.clone());
                l.push(Say::Card { card: c });
            }
        }
        let save = n.save_t <= 0.0;
        if save && self.s.away.as_ref().is_some_and(|a| a.due.replace(false)) {
            n.save_t = 1.0;
            l.push(Say::Save { text: self.s.text() });
        }
        if moves && !double {
            l.push(Say::Move { at: self.move_of(0, place) });
        }
        if ping && !double {
            l.extend(self.tell_camp());
        }
        if beasts {
            l.extend(self.tell_beasts(near));
        }
        if near {
            if figs {
                l.extend(self.tell_figs(place));
            }
            if souls {
                l.extend(self.tell_souls());
            }
        }
        if lives {
            l.extend(self.tell_lives());
        }
        let n = self.net.as_ref().unwrap();
        l.into_iter().filter(|m| !double || Play::may_be_told(m)).for_each(|m| n.link.say(m));
    }
    /// Goodbye: everything that has not been told yet, and the hero for the last time.
    pub fn part_ways(&mut self) {
        // nobody runs from their own death, and nobody dies of it twice
        if self.fallen > 0.0 && self.men[0].down_t < 1e8 {
            let by = self.undoing();
            self.s.bury(&by);
        }
        self.store();
        let mut l = std::mem::take(&mut self.outbox);
        if let Some(a) = &mut self.s.away {
            l.append(&mut a.news);
        }
        l.push(Say::Quit { text: self.s.text() });
        if let Some(n) = &self.net {
            l.into_iter().for_each(|m| n.link.say(m));
        }
    }

    // ---------- where they live ----------
    /// Says whom one is near, and fills those lairs one has been given.
    fn homes(&mut self, dt: f32) {
        let p = self.men[0].pos;
        let floor = self.deep.as_ref().map(|d| number(d.d, d.f) as u32);
        let tribes = self.tribes_near(p, |g| self.net.as_ref().is_some_and(|n| n.near.contains(&g)));
        let raiders = self.raiders_near(p, self.net.as_ref().is_some_and(|n| n.near.contains(&lore::sieges::GROUP)));
        let Some(n) = &mut self.net else { return };
        n.den_t -= dt;
        if n.den_t > 0.0 {
            return;
        }
        n.den_t = 0.15;
        // dragons and adventurers are always somebody's business, wherever they are
        let mut want: HashMap<u32, [f32; 2]> = PEAKS.iter().enumerate().map(|(i, h)| (WYRM + i as u32, [h.x as f32, h.z as f32])).chain(self.lives.iter().enumerate().map(|(i, l)| (RIVAL + i as u32, [l.x, l.z]))).collect();
        want.extend(self.folk.iter().map(|f| (f.key(), [f.c.pos.x, f.c.pos.z])));
        if let Some(f) = floor {
            want.insert(FLOOR + f, [p.x, p.z]);
        } else if p.x < DEPTH {
            for (i, l) in LAIRS.iter().enumerate() {
                let g = group_of(i);
                let far = if l.camp.is_empty() { 135.0 } else { 175.0 } + if n.near.contains(&g) { 55.0 } else { 0.0 };
                if (l.x - p.x).hypot(l.z - p.z) < far {
                    let at = foes::camp(l.camp).map_or([l.x, l.z], |c| [c.x as f32, c.z as f32]);
                    want.insert(g, at);
                }
            }
            for (i, h) in HERDS.iter().enumerate() {
                let g = HERD + i as u32;
                if (h.1 - p.x).hypot(h.2 - p.z) < 95.0 + if n.near.contains(&g) { 40.0 } else { 0.0 } {
                    want.insert(g, [h.1, h.2]);
                }
            }
            want.extend(tribes);
            if let Some(at) = raiders {
                want.insert(lore::sieges::GROUP, at);
            }
        }
        let gone: Vec<u32> = n.near.iter().copied().filter(|g| !want.contains_key(g)).collect();
        for g in &gone {
            n.near.remove(g);
            n.own.remove(g);
        }
        let new: Vec<(u32, [f32; 2])> = want.into_iter().filter(|(g, _)| n.near.insert(*g)).collect();
        if !gone.is_empty() {
            self.foes.retain(|f| f.key == 0 || !gone.contains(&f.group));
            self.outbox.push(Say::Far { list: gone });
        }
        if !new.is_empty() {
            self.outbox.push(Say::Near { list: new });
        }
        self.fill_dens(floor.is_some());
        self.give_back();
    }
    /// What the server knows of a group one has come near, or that has changed hands.
    fn assigned(&mut self, group: u32, mine: bool, dead: Vec<(u32, f32)>) {
        let time = self.time;
        let Some(n) = self.net.as_mut().filter(|n| n.near.contains(&group)) else { return };
        for (k, t) in &dead {
            n.until.insert(*k, time + t);
        }
        if mine { n.own.insert(group) } else { n.own.remove(&group) };
        match group {
            lore::sieges::GROUP => self.beasts_are(group, mine, &dead),
            g if lore::tribes::group(g).is_some() => self.beasts_are(group, mine, &dead),
            RIVAL.. => self.adventurer_is(group, mine),
            SOUL.. => self.resident_is(group, mine),
            _ => self.beasts_are(group, mine, &dead),
        }
    }

    // ---------- what is heard ----------
    pub fn listen(&mut self) {
        let Some(n) = &mut self.net else { return };
        let l: Vec<Hear> = std::iter::from_fn(|| n.link.hear()).take(4000).collect();
        self.wired = true;
        l.into_iter().for_each(|m| self.heard(m));
        self.wired = false;
        self.scatter();
    }
    fn heard(&mut self, m: Hear) {
        if let (Hear::Lives { .. } | Hear::Beasts { .. } | Hear::Souls { .. }, Some(n)) = (&m, &mut self.net) {
            n.news_t = n.age;
        }
        match m {
            Hear::Join { id, card } => self.arrives(id, card),
            Hear::Leave { id } => {
                self.vanish(id);
                self.figs_gone(|f| f.peer == Some(id));
                self.strike_camp(id);
                let Some(n) = &mut self.net else { return };
                n.asks.retain(|a| a.0 != id);
                if let Some(p) = n.peers.remove(&id) {
                    n.note("", format!("{} has left.", p.card.name));
                }
            }
            Hear::Moves { at } => at.into_iter().for_each(|(id, a)| self.walks_to(id, a)),
            Hear::Figs { id, figs } => figs.into_iter().for_each(|f| self.fig(id, f)),
            Hear::Lives { lives } => lives.into_iter().for_each(|l| self.life_is(l)),
            Hear::Cast { id, cast } => self.repeat(id, cast),
            Hear::Gesture { id, key, clip, rate } => self.moves_so(id, key, clip, rate),
            Hear::Yours { groups } => groups.into_iter().for_each(|(g, d)| self.assigned(g, true, d)),
            Hear::NotYours { groups } => groups.into_iter().for_each(|(g, d)| self.assigned(g, false, d)),
            Hear::Beasts { beasts } => beasts.into_iter().for_each(|b| self.sighted(b)),
            Hear::Souls { souls } => souls.into_iter().for_each(|s| self.soul(s)),
            Hear::Assault { what } => self.assaulted(what),
            Hear::Slain { key, by } => {
                let me = self.net.as_ref().is_some_and(|n| n.me == by);
                let src = if me { Who::Man(0) } else { self.man_of(by).map_or(Who::None, Who::Man) };
                self.has_died(key, src);
            }
            Hear::Blow { id, blow } => self.struck(id, blow),
            Hear::Stagger { key, secs } => {
                if let Some(i) = self.keyed(key).filter(|i| self.foes[*i].ghost.is_none()) {
                    let w = self.foes[i].who();
                    self.stagger(w, secs);
                }
            }
            Hear::Line { key, text } => {
                let Some(n) = &mut self.net else { return };
                let t = n.line(text);
                if let Some(i) = self.resident(key).filter(|i| self.folk[*i].ghost.is_some()) {
                    self.folk[i].say(t, 3.6);
                } else if let Some(f) = self.men.iter_mut().find(|m| m.key == key && m.peer.is_some()) {
                    f.line = Some((t, 3.6));
                }
            }
            Hear::Shout { who, text } => self.shout(who, text),
            Hear::Voice { id, near, sound } => {
                if let Some(n) = self.net.as_mut().filter(|n| !n.muted.contains(&id) && n.voices.len() < 200) {
                    n.voices.push((id, near, sound));
                }
            }
            Hear::Heard { text } => {
                if let Some(n) = &mut self.net {
                    n.heard = Some(text);
                }
            }
            Hear::Voices { on, ears } => {
                if let Some(n) = &mut self.net {
                    n.can = (on, ears);
                }
            }
            Hear::Chat { id, text } => {
                let Some(n) = &mut self.net else { return };
                let who = if id == 0 { n.server.clone() } else { n.called(id) };
                // those one can see move their lips to it
                let man = if id == n.me { Some(0) } else { n.peers.get(&id).and_then(|p| p.man) };
                if let Some(p) = man.and_then(|m| self.men.iter_mut().find(|f| f.id == m)).and_then(|f| f.person_mut()) {
                    p.anim.mouth.say(&text, 12.0);
                }
                n.note(&who, text);
                self.snd("page", None, 0.4);
            }
            Hear::Sorry { why } => {
                self.tell(why.clone());
                if let Some(n) = &mut self.net {
                    n.note("", why);
                }
            }
            Hear::Saved { ok } => {
                if let Some(n) = self.net.as_mut().filter(|_| !ok) {
                    n.note("", "The server could not write your hero down. It tries again.".into());
                    self.s.write();
                }
            }
            Hear::World { clock, day, sky } => self.world_is(clock, day, sky),
            Hear::Numbers { list } => list.into_iter().for_each(|(k, v)| self.number_is(&k, v)),
            Hear::Words { list } => list.into_iter().for_each(|(k, v)| self.word_is(&k, &v)),
            Hear::Open { id, what } => self.opened(id, &what),
            Hear::Camp { id, fire, tent } => self.camp_of(id, &fire, &tent),
            Hear::Truth { numbers, words } => self.truth(numbers, words),
            Hear::Share { xp } => {
                let xp = xp.clamp(0.0, 1e7);
                self.learnt(|s| s.put("exp", s.get("exp") + xp));
                let k = "XP from your party";
                match self.gains.iter_mut().rev().find(|g| g.0.ends_with(k)) {
                    // many small ones become one
                    Some(g) => *g = (format!("+{} {k}", g.0.trim_start_matches('+').split(' ').next().and_then(|n| n.parse::<f64>().ok()).unwrap_or(0.0) + xp.round()), 3.0),
                    None => self.loot(k.into(), xp.round() as u32, ""),
                }
            }
            Hear::Back { pos } => {
                self.place(0, pos[0], pos[2]);
                self.arrive();
            }
            Hear::Rent { lot, own, left } => {
                let Some(q) = furniture::LOTS.get(lot as usize) else { return };
                // it may be gone from the books already
                let name = format!("your shop in {}", q.place);
                self.landlord(&name, q.rent, match left {
                    255 => shop::Rent::Paid(own),
                    0 => shop::Rent::Out(own),
                    n => shop::Rent::Owing(own, n as u32),
                });
            }
            Hear::Pong { t } => {
                let Some(n) = &mut self.net else { return };
                if let Some(at) = n.pinged.take_if(|_| t > 0) {
                    n.ms = at.elapsed().as_millis().clamp(1, 9999) as u32;
                }
            }
            Hear::Pings { ms } => {
                let Some(n) = &mut self.net else { return };
                for (id, v) in ms {
                    if let Some(p) = n.peers.get_mut(&id) {
                        p.ms = v;
                    }
                }
            }
            Hear::Party { members } => self.party_is(members),
            Hear::Invite { from, duel } => self.invited(from, duel),
            Hear::Duel { with, on, won } => self.duel_is(with, on, won),
            Hear::Offer { from, quest } => self.offered(from, quest),
            Hear::Kept { on } => {
                let Some(n) = &mut self.net else { return };
                n.kept = on;
                put("server", if on { "the server moves everybody here" } else { "the server moves nobody here: whoever is nearest does" });
            }
            Hear::Deal { key, what, v, .. } => self.dealt(key, what, v),
            Hear::Hero { text, .. } if self.is_double() => self.books_are(&text),
            Hear::Closing {} => {
                self.store();
                self.s.write();
                if let Some(n) = &mut self.net {
                    n.save_t = 0.0;
                }
            }
            Hear::Door { .. } | Hear::Refused { .. } | Hear::Welcome { .. } | Hear::Hero { .. } | Hear::Gone { .. } | Hear::Preset { .. } | Hear::Ready {} | Hear::Entered { .. } => {}
        }
    }
    /// The server has other numbers in its books than the game, and the server is right.
    fn truth(&mut self, numbers: Vec<(String, f64)>, words: Vec<(String, String)>) {
        let level = self.s.level();
        let tent = numbers.iter().any(|(k, _)| k.starts_with("tent."));
        for (k, v) in numbers.into_iter().filter(|k| lore::deeds::kept(&k.0) && k.1.is_finite()) {
            self.s.put(&k, v);
        }
        if tent { self.sync_tent(); }
        for (k, v) in words.into_iter().filter(|k| lore::deeds::kept_word(&k.0)) {
            self.s.say_quietly(&k, &v);
        }
        self.men[0].level = self.s.level();
        if self.s.level() != level {
            self.men[0].life = self.men[0].life.min(self.men[0].max);
        }
        self.refit();
        self.s.write();
    }
    /// The hour and the weather are the same for everybody.
    fn world_is(&mut self, clock: f64, day: f64, sky: u8) {
        self.s.put("clock", clock.clamp(0.0, 0.99999));
        if day.is_finite() {
            self.s.put("day", day.max(0.0));
        }
        let sky = sky.min(4) as usize;
        if self.sky.kind != sky {
            self.weather_turns(sky, false);
        }
    }
}
impl Ghost {
    pub fn of(c: &Creature) -> Ghost {
        Ghost { pos: c.pos, vel: Vec3::ZERO, yaw: c.yaw, air: c.air, age: 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::depths::DUNGEONS;
    use super::people::PEOPLE;
    #[test]
    fn numbers_do_not_run_into_each_other() {
        assert!((LAIRS.len() as u32) < lore::prey::CAMP && lore::prey::CAMP + (CAMPS.len() as u32) < FLOOR);
        let floors: usize = DUNGEONS.iter().map(|d| d.floors.len()).sum();
        assert!(FLOOR + (floors as u32) < BELOW && BELOW + floors as u32 * EACH < HERD);
        assert!(HERD + (HERDS.len() as u32) < WYRM && SOUL + (PEOPLE.len() as u32) < RIVAL && RIVAL + (party::RIVALS.len() as u32) < wire::PERSONAL);
        // the server lets nobody be near more than two thousand groups
        let most = LAIRS.iter().map(|a| {
            LAIRS.iter().enumerate().filter(|(_, b)| (a.x - b.x).hypot(a.z - b.z) < 230.0).map(|(i, _)| group_of(i)).collect::<HashSet<_>>().len()
        }).max().unwrap();
        assert!(most + PEOPLE.len() < 1500, "{most}");
    }
    #[test]
    fn a_hero_arrives_in_a_world_with_a_memory() {
        let mut home = Save::fresh("Åsa", "mage", "elf");
        home.set("stock.empire.kitchen.bread", 9.0);
        home.set("lot.mill", 1.0);
        let mut a = Arrival::default();
        assert!(!a.hears(Hear::Numbers { list: vec![("stock.empire.kitchen.bread".into(), 2.0), ("gold".into(), 9e9)] }));
        assert!(!a.hears(Hear::Words { list: vec![("lot.forge.owner".into(), "Bo".into())] }));
        assert!(a.hears(Hear::Entered { you: 3, name: "Åsa".into(), clock: 0.5, day: 12.0, sky: 1 }));
        let mut s = a.hero(&home.text());
        assert_eq!((s.u("gold"), s.get("stock.empire.kitchen.bread"), s.get("lot.mill"), s.get("day"), s.word("lot.forge.owner")), (60, 2.0, 0.0, 12.0, "Bo"));
        // what is worth something is told with a reason, and every deed by itself. The rest of the world is not one's own
        // to change, but for a few things
        for c in [4.0, 5.0] {
            s.why("buy kitchen empire bread");
            s.add("gold", -c);
            s.add("stock.empire.kitchen.bread", -1.0);
            s.add("bag.bread", 1.0);
        }
        s.why("");
        s.add("gold", 14.0);
        s.set("pact", 1.0);
        s.set("clock", 0.6);
        s.say("lot.forge.owner", "");
        s.set("food", 40.0);
        s.fits("lot1");
        s.add("gold", -160.0);
        s.say("lot.lot1.items", "shelf,0,0,0,0,0,0");
        s.fits("lot1");
        s.say("lot.lot1.items", "shelf,1,0,0,0,0,0");
        let news = std::mem::take(&mut s.away.as_mut().unwrap().news);
        let deed = |why: &str, list: &[(&str, f64)], words: &[(&str, &str)]| Say::Deed { why: why.into(), list: list.iter().map(|(k, v)| (k.to_string(), *v)).collect(), words: words.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() };
        assert_eq!(news, [
            deed("buy kitchen empire bread", &[("gold", -4.0), ("bag.bread", 1.0)], &[]),
            deed("buy kitchen empire bread", &[("gold", -5.0), ("bag.bread", 1.0)], &[]),
            deed("", &[("gold", 14.0)], &[]),
            Say::Set { key: "pact".into(), v: 1.0 },
            deed("furnish lot1", &[("gold", -160.0)], &[("lot.lot1.items", "shelf,1,0,0,0,0,0")]),
        ]);
        s.set("gold", 65.0);
        let t = Save::parse(&s.text());
        assert_eq!((t.u("gold"), t.get("stock.empire.kitchen.bread"), t.get("day")), (65, 0.0, 0.0));
        assert!(s.write() && s.away.as_ref().unwrap().due.get());
    }
}
