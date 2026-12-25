//! Playing with others. The server says who is there and whose program moves which monsters.
//!
//! Every program works out its own hero and nothing else about them is believed. Other players are figures that go
//! where they are said to be and repeat the skills they are said to use, without those doing any damage here. A
//! monster is moved by one program at a time. For the others it is a ghost: it follows what is heard about it, it can
//! hurt whoever sits here, and blows against it are sent to where it lives.

use super::combat::*;
use super::depths::number;
#[cfg(test)]
use super::depths::DUNGEONS;
use super::fighter::*;
use super::foes::*;
use super::*;
use crate::actors::clips::*;
use crate::ui::*;
use ink::ui::*;
use std::collections::{BTreeMap, HashSet};
use std::time::Instant;
use wire::{aim, blow, doing, link::*, mood, Hear, Say};

/// Numbers of groups: lone monsters have that of their lair, then come camps, then the floors of dungeons.
const CAMP: u32 = 100_000;
const FLOOR: u32 = 200_000;
/// Numbers of monsters: lairs again, those below ground, and those that were called up by others.
const BELOW: u32 = 300_000;
const EACH: u32 = 1000;
pub const BROOD: u32 = 1 << 31;
/// How far away others still have to see what one's monsters do.
const SIGHT: f32 = 300.0;
const INKED: u32 = 0x241d2e;
const PAPER: u32 = 0xefe6d2;
const GOLD: u32 = 0xf3dfa8;

/// Movements by number. New ones go last, so that both sides mean the same.
static CLIPS: [&Clip; 69] = [&SLASH1, &SLASH2, &SLASH3, &LUNGE, &SPIN, &PARRY, &SKYFALL, &HEAVY1, &HEAVY2, &BASH, &CHARGE, &ROAR, &DRAW, &LOOSE, &BOLT1, &BOLT2, &RAISE, &SLAM, &CHANNEL, &THROW, &DROP, &CLAP, &EAT, &DRINK, &CHOPWOOD, &SAWING, &MINE, &PICK, &GATHER, &CAST, &ANGLE, &REEL, &BUTCHER, &ROLL, &HURT, &STUN, &DIE, &CHOP, &SWEEP, &STAB, &HURL, &LEAPSLAM, &RISING, &SHOOTBOW, &FLIP, &LAND, &RIDE, &WAVE, &NOD, &TALK1, &TALK2, &SALUTE, &LOOK, &STRETCH, &TWIRL, &INSPECT, &COWER, &SMITH, &STIR, &WRITE, &WIPE, &CHEER, &CLAPPING, &LAUGH, &SITCHAIR, &TOAST, &LUTE, &DIE2, &SIT];
const STOP: u8 = 255;

/// The last that was heard of a monster.
pub struct Ghost {
    pos: Vec3,
    vel: Vec3,
    yaw: f32,
    air: f32,
    age: f32,
}
struct Peer {
    card: wire::Card,
    look: Look,
    at: Option<wire::Move>,
    /// The fighter that stands for them, while they are in the same place.
    man: Option<u32>,
    ms: u16,
}
struct Line {
    who: String,
    text: String,
    age: f32,
}
pub struct Online {
    pub link: Link,
    pub me: u16,
    pub server: String,
    pvp: bool,
    name: String,
    peers: BTreeMap<u16, Peer>,
    /// The groups one has said to be near, and those one moves.
    near: HashSet<u32>,
    own: HashSet<u32>,
    /// Who is dead and until when.
    until: HashMap<u32, f32>,
    chat: Vec<Line>,
    pub typing: Option<String>,
    age: f32,
    move_t: f32,
    beast_t: f32,
    den_t: f32,
    ping_t: f32,
    pinged: Option<Instant>,
    ms: u32,
    card: Option<wire::Card>,
    /// The movement of the body that was seen last, how far it had come, and whether others were told.
    clip: (usize, f32, bool),
}
impl Online {
    pub fn new(link: Link, w: Welcome) -> Online {
        let mut chat = vec![Line { who: String::new(), text: format!("You are on {}. Enter to write, Tab to see who is here.", w.server), age: 0.0 }];
        if !w.motd.is_empty() {
            chat.push(Line { who: w.server.clone(), text: w.motd, age: 0.0 });
        }
        Online { link, me: w.you, server: w.server, pvp: w.pvp, name: w.name, peers: BTreeMap::new(), near: HashSet::new(), own: HashSet::new(), until: HashMap::new(), chat, typing: None, age: 0.0, move_t: 0.0, beast_t: 0.0, den_t: 0.0, ping_t: 0.0, pinged: None, ms: 0, card: None, clip: (0, 0.0, false) }
    }
    fn note(&mut self, who: &str, text: String) {
        self.chat.push(Line { who: who.into(), text, age: 0.0 });
        if self.chat.len() > 60 {
            self.chat.remove(0);
        }
    }
}
fn a3(v: Vec3) -> [f32; 3] {
    [v.x, v.y, v.z]
}
fn vec(v: [f32; 3]) -> Vec3 {
    v3(v[0], v[1], v[2])
}
/// Which group a lair belongs to: a camp stands together.
fn group_of(i: usize) -> u32 {
    let l = &LAIRS[i];
    if l.camp.is_empty() { i as u32 } else { CAMP + CAMPS.iter().position(|c| c.id == l.camp).unwrap_or(0) as u32 }
}
/// The name of a skill as this program knows it.
fn skill(id: &str) -> Option<&'static str> {
    if let Some(t) = tome(id) {
        return Some(t.id);
    }
    if matches!(id, "hunter.knife") {
        return Some("hunter.knife");
    }
    if id == "alchemist.swap" {
        return Some("alchemist.swap");
    }
    CLASSES.iter().flat_map(|c| [basic(c.id), dodge(c.id)]).find(|s| *s == id)
}
/// What can be in the hands. Anything unknown is nothing.
fn held(t: &str) -> &'static str {
    const L: [&str; 16] = ["tool.rod", "tool.axe", "tool.saw", "tool.pickaxe", "tool.knife", "knife", "none", "bottle", "bowl", "mug", "waterskin", "meat", "slice", "jug", "leaf", "apple"];
    L.into_iter().find(|k| *k == t).or_else(|| data::ITEMS.iter().map(|i| i.id).chain(data::ITEMS.iter().map(|i| i.kind)).find(|k| *k == t)).unwrap_or("")
}
/// The figure in a card, whatever else somebody may have written there.
fn figure(c: &wire::Card) -> Look {
    let t: String = c.look.lines().filter(|l| !l.starts_with(['#', '=']) && !l.starts_with("name ")).fold(String::new(), |t, l| t + l + "\n");
    Save::parse(&format!("eldoria 11\n{t}")).look
}
pub fn card(s: &Save) -> wire::Card {
    let c = s.cls();
    wire::Card { name: s.name.clone(), class: c.into(), level: s.level() as u16, weapon: s.gear(c, 'w') as u8, armour: s.gear(c, 'a') as u8, might: s.power(c), look: look_text(&s.look) }
}

impl Play {
    pub fn is_peer(&self, w: Who) -> bool {
        self.net.is_some() && matches!(w, Who::Man(i) if i != 0 && self.men.iter().any(|m| m.id == i && m.peer.is_some()))
    }
    /// Whether players can hurt each other here.
    pub fn duels(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.pvp)
    }
    /// Where one is, as a number: 0 for the open world.
    fn whereabouts(&self) -> u16 {
        self.deep.as_ref().map_or(0, |d| number(d.d, d.f) as u16 + 1)
    }
    fn man_of(&self, id: u16) -> Option<u32> {
        self.net.as_ref()?.peers.get(&id)?.man
    }
    fn outward(&self, w: Who) -> (u8, u32) {
        let me = self.net.as_ref().map_or(0, |n| n.me);
        match w {
            Who::Man(i) => match self.m(i).peer {
                Some(p) => (aim::PLAYER, p as u32),
                // companions are only seen here: whoever goes for them goes for their leader
                None => (aim::PLAYER, me as u32),
            },
            Who::Foe(i) => self.foe(i).filter(|f| f.key != 0).map_or((aim::NOBODY, 0), |f| (aim::FOE, f.key)),
            _ => (aim::NOBODY, 0),
        }
    }
    fn inward(&self, (k, n): (u8, u32)) -> Who {
        match k {
            aim::PLAYER if self.net.as_ref().is_some_and(|q| q.me as u32 == n) => Who::Man(0),
            aim::PLAYER => self.man_of(n as u16).map_or(Who::None, Who::Man),
            aim::FOE => self.foes.iter().find(|f| f.key == n).map_or(Who::None, |f| f.who()),
            _ => Who::None,
        }
    }
    fn keyed(&self, key: u32) -> Option<usize> {
        (key != 0).then(|| self.foes.iter().position(|f| f.key == key))?
    }

    // ---------- what is told ----------
    /// A skill the hero is about to use, as it has to be repeated elsewhere.
    pub fn casting(&self, id: &str, drawn: f32) -> wire::Cast {
        let f = &self.men[0];
        let at = self.mark(f.target).map_or(f.aim_at, |m| m.mid());
        let w = f.wish.unwrap_or(Vec3::ZERO);
        wire::Cast { skill: id.into(), pos: a3(f.pos), yaw: f.yaw, aim_yaw: f.aim_yaw, aim_at: a3(at), on: self.outward(f.target), wish: [w.x, w.z], m: f.m, combo: if f.combo_t > 0.0 { f.combo as u8 } else { 0 }, brew: f.brew as u8, drawn }
    }
    pub fn show_cast(&mut self, cast: wire::Cast) {
        if self.net.is_some() {
            self.outbox.push(Say::Cast { cast });
        }
    }
    /// One's own monster begins an attack.
    pub fn show_attack(&mut self, i: usize, t: &Atk) {
        let f = &self.foes[i];
        if self.net.is_none() || f.key == 0 || f.ghost.is_some() {
            return;
        }
        let what = wire::Assault { key: f.key, group: f.group, attack: t.i as u8, on: self.outward(t.on), hold: t.hold, land: a3(t.land) };
        self.outbox.push(Say::Assault { what });
    }
    /// A monster has died here. Whoever moves it tells the rest and says when another comes.
    pub fn slain(&mut self, i: usize, by: Who) {
        let by = match by {
            Who::Man(m) => self.m(m).peer.or(self.net.as_ref().map(|n| n.me)).unwrap_or(0),
            _ => 0,
        };
        let time = self.time;
        let f = &mut self.foes[i];
        if f.ghost.is_some() {
            return;
        }
        let secs = if f.key >= BELOW { 600.0 } else if !f.camp.is_empty() { 420.0 } else { 95.0 };
        f.respawn = if f.key >= BELOW { 1e9 } else { secs };
        let (key, group) = (f.key, f.group);
        if let Some(n) = &mut self.net {
            n.until.insert(key, time + secs);
        }
        self.outbox.push(Say::Slain { key, group, by, secs });
    }
    /// The hero strikes a monster that lives in another program. What it does is seen at once, and counted there.
    pub fn hit_ghost(&mut self, id: u32, n: f32, o: Hit) -> Option<f32> {
        // other adventurers of the Guild are different ones for everybody, so theirs do not count
        if !matches!(o.src, Who::Man(i) if self.m(i).rival.is_none() && self.m(i).peer.is_none()) {
            return None;
        }
        let i = self.foes.iter().position(|f| f.c.id == id)?;
        let f = &mut self.foes[i];
        if f.c.dead {
            return None;
        }
        let sent = n.max(0.0);
        let n = (n * (1.0 - f.c.armor)).round().max(1.0);
        let c = &mut f.c;
        c.by_me += n;
        c.hp = (c.hp - n).max(1.0);
        c.last_hit = self.time;
        let mut at = o.at.unwrap_or(c.pos + v3(0., (c.height * 0.55).min(3.4), 0.));
        if let (None, Some(d)) = (o.at, o.dir) {
            at -= d * (c.r.min(2.4) * 0.7);
        }
        if !o.dot {
            c.flash = 1.0;
        }
        let (p, blood, voice, size, key, group) = (c.pos, c.blood, c.voice, c.size, f.key, f.group);
        self.fx.pop(at + v3(0., 0.4, 0.), format!("{n}"), if o.crit { "crit" } else if o.dot { "dot" } else if o.heavy { "big" } else { "" });
        if !o.dot {
            self.fx.hit(at, if o.crit { 0xffd76a } else { 0xfff2d0 }, o.heavy || o.crit, o.dir, Some(blood));
            self.snd(if voice == "golem" { "stone" } else if voice == "slime" { "squish" } else if o.heavy { "hitHeavy" } else { "hit" }, Some(p), 1.0);
            if self.rng.f() < 0.55 || o.heavy {
                self.voice(voice, "hurt", p, size);
            }
        }
        let mut flags = 0;
        for (on, b) in [(o.dot, blow::DOT), (o.crit, blow::CRIT), (o.heavy, blow::HEAVY), (o.taunt, blow::TAUNT), (o.skill, blow::SKILL), (o.arrow, blow::ARROW), (o.flask, blow::FLASK)] {
            if on {
                flags |= b;
            }
        }
        let elem = match o.elem { Elem::None => 0, Elem::Fire => 1, Elem::Ice => 2, Elem::Shock => 3, Elem::Acid => 4 };
        self.outbox.push(Say::Blow { blow: wire::Blow { key, group, n: sent, dir: a3(o.dir.unwrap_or(Vec3::ZERO)), kb: o.kb, stun: o.stun, elem, freeze: o.freeze, root: o.root, lift: o.lift, flags } });
        Some(n)
    }
    /// At the end of every moment: where one is, what one's monsters do, and how one looks.
    pub fn report(&mut self, dt: f32) {
        if self.net.is_none() {
            return;
        }
        self.homes(dt);
        self.gestures();
        let place = self.whereabouts();
        let said = std::mem::take(&mut self.outbox);
        let mut l = Vec::new();
        let Some(n) = &mut self.net else { return };
        said.into_iter().for_each(|m| n.link.say(m));
        n.age += dt;
        n.chat.iter_mut().for_each(|c| c.age += dt);
        for t in [&mut n.move_t, &mut n.beast_t, &mut n.ping_t] {
            *t -= dt;
        }
        if n.ping_t <= 0.0 {
            n.ping_t = 2.0;
            n.pinged = Some(Instant::now());
            l.push(Say::Ping { t: n.ms.max(1) });
            let c = wire::Card { name: n.name.clone(), ..card(&self.s) };
            if n.card.as_ref() != Some(&c) {
                n.card = Some(c.clone());
                l.push(Say::Card { card: c });
            }
        }
        if n.move_t <= 0.0 {
            n.move_t = 0.05;
            let h = &self.men[0];
            let mut flags = 0;
            for (on, b) in [(h.alive, doing::ALIVE), (h.guard > 0.5, doing::GUARD), (h.calm < 5.0, doing::FIGHT), (h.sprint, doing::SPRINT), (h.rush, doing::RUSH), (h.buff("skywalk"), doing::FLOAT), (h.hidden > 0.0, doing::HIDDEN)] {
                if on {
                    flags |= b;
                }
            }
            let horse = if h.mount.is_some() { party::HORSES.iter().find(|q| q.id == self.s.word("horse")).map_or(0, |q| q.colour as u8) } else { 255 };
            let umbrella = h.umbrella.and_then(|u| data::UMBRELLAS.iter().position(|q| q.0 == u)).map_or(255, |i| i as u8);
            l.push(Say::Move { at: wire::Move { place, pos: a3(h.pos), vel: [h.vel.x, h.vel.z], air: h.air, yaw: h.yaw, aim_yaw: h.aim_yaw, aim_at: a3(h.aim_at), life: h.life, max: h.max, flags, horse, umbrella, tool: h.tool.into(), eats: h.eats.into(), sips: h.sips } });
        }
        if n.beast_t <= 0.0 {
            n.beast_t = 0.1;
            let me = self.men[0].pos;
            if n.peers.values().any(|p| p.at.as_ref().is_some_and(|a| a.place == place && (vec(a.pos) - me).flat() < SIGHT)) {
                let all: Vec<wire::Beast> = self.foes.iter().filter(|f| f.key != 0 && f.ghost.is_none() && f.c.active && !f.c.dead).filter_map(beast).collect();
                for b in all.chunks(100) {
                    l.push(Say::Beasts { place, beasts: b.to_vec() });
                }
            }
        }
        l.into_iter().for_each(|m| n.link.say(m));
    }
    /// Tells of movements that no skill explains: bread, a flip, a fall.
    fn gestures(&mut self) {
        let h = &self.men[0];
        let skill = h.action.as_ref().is_some_and(|a| a.skill.is_empty() || !a.skill.starts_with("do."));
        let now = h.person().and_then(|p| p.anim.clip.map(|c| (c, p.anim.t, p.anim.rate)));
        let Some(n) = &mut self.net else { return };
        let Some((c, t, rate)) = now else {
            if n.clip.2 {
                self.outbox.push(Say::Gesture { clip: STOP, rate: 1.0 });
            }
            n.clip = (0, 0.0, false);
            return;
        };
        let p = c as *const Clip as usize;
        if p == n.clip.0 && t >= n.clip.1 {
            n.clip.1 = t;
            return;
        }
        let shown = [&DRAW, &LOOSE, &RIDE].iter().any(|k| std::ptr::eq(*k as *const Clip, c));
        let i = CLIPS.iter().position(|k| std::ptr::eq(*k, c)).filter(|_| !skill && !shown);
        if let Some(i) = i {
            self.outbox.push(Say::Gesture { clip: i as u8, rate });
        }
        n.clip = (p, t, i.is_some());
    }

    // ---------- where monsters live ----------
    /// Says which lairs one is near, and fills those one has been given.
    fn homes(&mut self, dt: f32) {
        let time = self.time;
        let p = self.men[0].pos;
        let floor = self.deep.as_ref().map(|d| number(d.d, d.f) as u32);
        let Some(n) = &mut self.net else { return };
        n.den_t -= dt;
        if n.den_t > 0.0 {
            return;
        }
        n.den_t = 0.15;
        let mut want: HashMap<u32, [f32; 2]> = HashMap::new();
        if let Some(f) = floor {
            want.insert(FLOOR + f, [p.x, p.z]);
        } else if p.x < DEPTH {
            for (i, l) in LAIRS.iter().enumerate() {
                let g = group_of(i);
                let far = if l.camp.is_empty() { 135.0 } else { 175.0 } + if n.near.contains(&g) { 55.0 } else { 0.0 };
                if (l.x - p.x).hypot(l.z - p.z) < far {
                    let at = camp(l.camp).map_or([l.x, l.z], |c| [c.x as f32, c.z as f32]);
                    want.insert(g, at);
                }
            }
        }
        let gone: Vec<u32> = n.near.iter().copied().filter(|g| !want.contains_key(g)).collect();
        for g in &gone {
            n.near.remove(g);
            n.own.remove(g);
            self.outbox.push(Say::Far { group: *g });
        }
        for (g, at) in want {
            if n.near.insert(g) {
                self.outbox.push(Say::Near { group: g, at });
            }
        }
        if !gone.is_empty() {
            self.foes.retain(|f| f.key == 0 || !gone.contains(&f.group));
        }
        if floor.is_some() {
            return;
        }
        // a few at a time, the nearest first, as when one plays alone
        let here: HashSet<u32> = self.foes.iter().map(|f| f.key).collect();
        let n = self.net.as_ref().unwrap();
        let mut l: Vec<(f32, usize)> = LAIRS.iter().enumerate().filter_map(|(i, l)| {
            let d = (l.x - p.x).hypot(l.z - p.z);
            let key = i as u32 + 1;
            (d < if l.camp.is_empty() { 135.0 } else { 175.0 } && n.own.contains(&group_of(i)) && !here.contains(&key) && n.until.get(&key).is_none_or(|t| *t <= time)).then_some((d, i))
        }).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, i) in l.into_iter().take(3) {
            let l = &LAIRS[i];
            self.bring(i as u32 + 1, group_of(i), l.kind, v3(l.x, 0., l.z), l.tier);
        }
    }
    /// Makes a monster with a number. It looks the same to everybody.
    fn bring(&mut self, key: u32, group: u32, kind: &str, at: Vec3, tier: i32) -> usize {
        let own = std::mem::replace(&mut self.rng, Rng::new(key.wrapping_mul(7919) | 1));
        let i = self.spawn(kind, at.x, at.z, tier);
        self.rng = own;
        let f = &mut self.foes[i];
        (f.key, f.group) = (key, group);
        if key & BROOD != 0 {
            f.born = 1;
            f.c.xp /= 4;
            f.c.gold = 0;
        } else if key < BELOW {
            f.settle(key as usize - 1);
            let l = &LAIRS[key as usize - 1];
            (f.c.home.x, f.c.home.z) = (l.x, l.z);
        }
        f.deep = group >= FLOOR;
        let id = f.c.id;
        if let Some(d) = self.deep.as_mut().filter(|_| key & BROOD == 0 && key >= BELOW) {
            let k = ((key - BELOW) % EACH) as usize;
            if let Some(m) = d.mobs.get(k) {
                (f.c.home.x, f.c.home.z) = (m.1, m.2);
            }
            if tier > 1 {
                f.c.name = f.kind().unwrap().name.into();
            }
            if k + 1 == d.mobs.len() {
                f.guardian = true;
                d.boss = id;
            }
        }
        i
    }
    /// What the server knows of a group one has come near.
    fn assigned(&mut self, group: u32, mine: bool, dead: Vec<(u32, f32)>) {
        let time = self.time;
        let Some(n) = self.net.as_mut().filter(|n| n.near.contains(&group)) else { return };
        for (k, t) in &dead {
            n.until.insert(*k, time + t);
        }
        if mine { n.own.insert(group) } else { n.own.remove(&group) };
        for f in self.foes.iter_mut().filter(|f| f.key != 0 && f.group == group && !f.c.dead) {
            f.haunted((!mine).then_some(Ghost { pos: f.c.pos, vel: Vec3::ZERO, yaw: f.c.yaw, air: f.c.air, age: 0.0 }));
        }
        let Some(d) = self.deep.as_mut().filter(|d| FLOOR + number(d.d, d.f) as u32 == group) else { return };
        let first = BELOW + (group - FLOOR) * EACH;
        let last = d.mobs.len() - 1;
        // others were here before and have opened the way
        if dead.iter().any(|k| k.0 == first + last as u32) {
            d.clear = true;
        }
        if !mine {
            return;
        }
        let (tier, mobs) = (d.floor().k, d.mobs.clone());
        for (k, (kind, x, z)) in mobs.iter().enumerate() {
            let key = first + k as u32;
            if self.keyed(key).is_none() && !dead.iter().any(|q| q.0 == key) {
                let i = self.bring(key, group, kind, v3(*x, 0., *z), if k == last { 0 } else { tier });
                if k == last {
                    self.foes[i].c.yaw = 0.0;
                }
            }
        }
    }

    // ---------- what is heard ----------
    pub fn listen(&mut self, dt: f32) {
        let Some(n) = &mut self.net else { return };
        let l: Vec<Hear> = std::iter::from_fn(|| n.link.hear()).take(4000).collect();
        self.wired = true;
        l.into_iter().for_each(|m| self.heard(m));
        self.wired = false;
        // figures are only here for those in the same place
        let place = self.whereabouts();
        let away: Vec<u16> = self.net.as_ref().unwrap().peers.iter().filter(|p| p.1.man.is_some() && p.1.at.as_ref().is_none_or(|a| a.place != place)).map(|p| *p.0).collect();
        away.into_iter().for_each(|id| self.vanish(id));
        let _ = dt;
    }
    fn heard(&mut self, m: Hear) {
        let place = self.whereabouts();
        match m {
            Hear::Join { id, card } => {
                let look = figure(&card);
                let Some(n) = &mut self.net else { return };
                match n.peers.get_mut(&id) {
                    Some(p) => {
                        p.card = card;
                        p.look = look;
                        if let Some(m) = p.man {
                            self.dress(id, m);
                        }
                    }
                    None => {
                        // those who were here first are listed at once
                        if n.age > 1.5 {
                            n.note("", format!("{} has arrived.", card.name));
                        }
                        n.peers.insert(id, Peer { card, look, at: None, man: None, ms: 0 });
                    }
                }
            }
            Hear::Leave { id } => {
                self.vanish(id);
                let Some(n) = &mut self.net else { return };
                if let Some(p) = n.peers.remove(&id) {
                    n.note("", format!("{} has left.", p.card.name));
                }
            }
            Hear::Moves { at } => {
                for (id, a) in at {
                    let Some(p) = self.net.as_mut().and_then(|n| n.peers.get_mut(&id)) else { continue };
                    p.at = Some(a.clone());
                    if a.place != place {
                        continue;
                    }
                    let m = p.man.unwrap_or_else(|| self.embodied(id, &a));
                    self.moved(m, a);
                }
            }
            Hear::Cast { id, cast } => self.repeat(id, cast),
            Hear::Gesture { id, clip, rate } => {
                let Some(m) = self.man_of(id) else { return };
                let f = self.mm(m);
                match CLIPS.get(clip as usize) {
                    Some(c) => f.play(c, rate.clamp(0.1, 5.0)),
                    None => f.stop(),
                }
            }
            Hear::Yours { group, dead } => self.assigned(group, true, dead),
            Hear::NotYours { group, dead } => self.assigned(group, false, dead),
            Hear::Beasts { beasts } => beasts.into_iter().for_each(|b| self.sighted(b)),
            Hear::Assault { what } => self.assaulted(what),
            Hear::Slain { key, by } => {
                let time = self.time;
                let me = self.net.as_ref().is_some_and(|n| n.me == by);
                let src = if me { Who::Man(0) } else { self.man_of(by).map_or(Who::None, Who::Man) };
                if let Some(n) = &mut self.net {
                    // until the server says more, nobody new is expected here for a while
                    n.until.insert(key, time + 95.0);
                }
                if let Some(i) = self.keyed(key).filter(|i| self.foes[*i].ghost.is_some()) {
                    let w = self.foes[i].who();
                    self.die(w, Hit { src, ..Default::default() });
                }
            }
            Hear::Blow { id, blow: b } => {
                let (Some(m), Some(i)) = (self.man_of(id), self.keyed(b.key)) else { return };
                if self.foes[i].ghost.is_some() || self.foes[i].c.dead {
                    return;
                }
                let on = |k: u16| b.flags & k != 0;
                let dir = vec(b.dir);
                let elem = [Elem::None, Elem::Fire, Elem::Ice, Elem::Shock, Elem::Acid][(b.elem as usize).min(4)];
                let o = Hit { src: Who::Man(m), dir: (dir.flat() > 0.01).then(|| dir.norm()), kb: b.kb.clamp(0., 40.), stun: b.stun.clamp(0., 10.), elem, freeze: b.freeze.clamp(0., 10.), root: b.root.clamp(0., 10.), lift: b.lift.clamp(0., 20.), dot: on(blow::DOT), crit: on(blow::CRIT), heavy: on(blow::HEAVY), taunt: on(blow::TAUNT), skill: on(blow::SKILL), arrow: on(blow::ARROW), flask: on(blow::FLASK), ..Default::default() };
                let w = self.foes[i].who();
                self.take(w, b.n.clamp(0.0, 1e6), o);
            }
            Hear::Stagger { key, secs } => {
                if let Some(i) = self.keyed(key).filter(|i| self.foes[*i].ghost.is_none()) {
                    let w = self.foes[i].who();
                    self.stagger(w, secs);
                }
            }
            Hear::Chat { id, text } => {
                let Some(n) = &mut self.net else { return };
                let who = if id == n.me { n.name.clone() } else { n.peers.get(&id).map_or(n.server.clone(), |p| p.card.name.clone()) };
                n.note(&who, text);
                self.snd("page", None, 0.4);
            }
            Hear::World { clock, sky } => self.world_is(clock, sky),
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
            Hear::Welcome { .. } | Hear::Refused { .. } => {}
        }
    }
    /// The hour and the weather are the same for everybody.
    pub fn world_is(&mut self, clock: f64, sky: u8) {
        let was = self.s.get("clock");
        let clock = clock.clamp(0.0, 0.99999);
        self.s.set("clock", clock);
        if was - clock > 0.5 {
            self.dawn();
        }
        let sky = sky.min(4) as usize;
        if self.sky.kind != sky {
            self.weather_turns(sky, false);
        }
    }

    // ---------- other players ----------
    fn embodied(&mut self, id: u16, a: &wire::Move) -> u32 {
        let m = self.fresh();
        let Some(p) = self.net.as_mut().and_then(|n| n.peers.get_mut(&id)) else { return m };
        p.man = Some(m);
        let mut f = Fighter::new(m, &p.card.name, class(&p.card.class).id, p.look, false, p.card.level as u32);
        f.peer = Some(id);
        f.pos = vec(a.pos);
        f.yaw = a.yaw;
        self.men.push(f);
        self.dress(id, m);
        m
    }
    fn vanish(&mut self, id: u16) {
        let Some(m) = self.net.as_mut().and_then(|n| n.peers.get_mut(&id)).and_then(|p| p.man.take()) else { return };
        self.men.retain(|f| f.id != m && !(f.helper.is_some() && f.owner == m));
        // what they threw would otherwise belong to nobody, and nobody is the hero
        self.shots.retain(|s| s.src != Who::Man(m));
        let marks: Vec<u32> = self.zones.iter().filter(|z| z.owner == m).map(|z| z.mark).collect();
        marks.into_iter().for_each(|k| self.fx.kill(k));
        self.zones.retain(|z| z.owner != m);
    }
    /// Level, clothes and weapon as they are now.
    fn dress(&mut self, id: u16, m: u32) {
        let Some(p) = self.net.as_ref().and_then(|n| n.peers.get(&id)) else { return };
        let (c, look) = (p.card.clone(), p.look);
        let f = self.mm(m);
        if f.id != m {
            return;
        }
        f.name = c.name;
        f.look = look;
        f.cls = class(&c.class);
        f.level = (c.level as u32).clamp(1, 60);
        f.tiers = [c.weapon, c.armour].map(|t| (t as usize).min(COST.len() - 1));
        f.might = c.might.clamp(0.01, 100.0);
    }
    fn moved(&mut self, m: u32, a: wire::Move) {
        let horse = self.a.models.get("horse");
        let f = self.mm(m);
        if f.id != m {
            return;
        }
        let on = |k: u16| a.flags & k != 0;
        let up = on(doing::ALIVE);
        if up && !f.alive {
            f.stop();
        }
        f.alive = up;
        (f.life, f.max) = (a.life.max(0.0), a.max.max(1.0));
        (f.aim_yaw, f.aim_at) = (a.aim_yaw, vec(a.aim_at));
        f.guard = if on(doing::GUARD) { 1.0 } else { 0.0 };
        // a skill has just been seen, or the weapon is out for some other reason
        if on(doing::FIGHT) { f.calm = f.calm.min(4.0) } else { f.calm = f.calm.max(9.0) }
        (f.sprint, f.rush) = (on(doing::SPRINT), on(doing::RUSH));
        f.hidden = if on(doing::HIDDEN) { 0.4 } else { 0.0 };
        if on(doing::FLOAT) {
            f.buffs.insert("skywalk", 0.5);
        }
        f.umbrella = data::UMBRELLAS.get(a.umbrella as usize).map(|u| u.0);
        (f.tool, f.eats, f.sips) = (held(&a.tool), held(&a.eats), a.sips);
        if (a.horse != 255) != f.mount.is_some() {
            f.mount = (a.horse != 255).then(|| Box::new(Puppet::new(horse, (a.horse as usize).min(3), 1.0, 0.3)));
            f.stop();
        }
        f.net = Some(Box::new((vec(a.pos), v3(a.vel[0], 0., a.vel[1]), a.yaw, a.air, 0.0)));
    }
    /// One moment for somebody else's hero.
    pub fn remote(&mut self, id: u32, dt: f32) {
        let calm = (self.shake, self.dim, self.fx.speed);
        let f = self.mm(id);
        for t in [&mut f.immune, &mut f.stun, &mut f.slow, &mut f.parry, &mut f.combo_t, &mut f.hidden] {
            *t -= dt;
        }
        f.calm += dt;
        f.buffs.values_mut().for_each(|b| *b -= dt);
        f.buffs.retain(|_, b| *b > 0.0);
        f.flash = (f.flash - dt * 7.0).max(0.0);
        if let Some(d) = &mut f.draw {
            *d += dt;
        }
        // what happens during a skill, just as for the hero
        if let Some(a) = &mut f.action {
            a.t += dt;
        }
        loop {
            let f = self.mm(id);
            let Some(a) = &mut f.action else { break };
            if a.events.first().is_none_or(|e| a.t < e.0) {
                break;
            }
            let (e, skill) = (a.events.remove(0).1, a.skill);
            self.deed(id, skill, e);
        }
        let f = self.mm(id);
        f.action.take_if(|a| a.t >= a.dur);
        f.dash = None;
        f.push = Vec3::ZERO;
        f.vy = 0.0;
        if let Some(n) = &mut f.net {
            n.4 += dt;
            // a little ahead of what was heard, but not for long if nothing more comes
            let to = n.0 + n.1 * n.4.min(0.2);
            let k = 1.0 - (-14.0 * dt).exp();
            f.pos = if (to - f.pos).len() > 8.0 { to } else { f.pos.lerp(to, k) };
            f.vel = if n.4 > 1.0 { Vec3::ZERO } else { n.1 };
            f.air = n.3;
            f.yaw += turn(f.yaw, n.2) * k;
        }
        let big = if f.buff("giant") { 1.55 } else if f.buff("tiny") { 0.42 } else { 1.0 };
        f.hop.y = damp(if f.hop.y == 0.0 { 1.0 } else { f.hop.y }, big, 7.0, dt);
        f.r = 0.4 * big;
        f.height = 2.2 * big * f.look.stature_ratio();
        // their great blows do not shake one's own eyes
        (self.shake, self.dim, self.fx.speed) = calm;
        let up = self.m(id).alive;
        self.stand(id, dt, up);
    }
    /// Somebody else has used a skill.
    fn repeat(&mut self, id: u16, c: wire::Cast) {
        let (Some(m), Some(k)) = (self.man_of(id), skill(&c.skill)) else { return };
        if !self.men.iter().any(|f| f.id == m && f.alive) {
            return;
        }
        let on = self.inward(c.on);
        let calm = (self.shake, self.dim, self.fx.speed);
        let f = self.mm(m);
        (f.yaw, f.aim_yaw, f.aim_at) = (c.yaw, c.aim_yaw, vec(c.aim_at));
        f.target = on;
        f.wish = Some(v3(c.wish[0], 0., c.wish[1])).filter(|w| w.flat() > 0.01);
        f.stun = 0.0;
        f.calm = 0.0;
        if c.drawn >= 0.0 {
            f.draw = Some(c.drawn);
            self.loose(m);
        } else {
            f.m = c.m.clamp(0.0, 100.0);
            (f.combo, f.combo_t) = ((c.combo as usize).min(8), 1.0);
            f.brew = c.brew as usize;
            f.using = k;
            f.casts += 1;
            if (f.pos - vec(c.pos)).len() < 8.0 {
                f.pos = vec(c.pos);
            }
            self.use_skill(m, k);
        }
        (self.shake, self.dim, self.fx.speed) = calm;
    }

    // ---------- other players' monsters ----------
    fn sighted(&mut self, b: wire::Beast) {
        if b.key == 0 || self.net.as_ref().is_none_or(|n| !n.near.contains(&b.group) || n.own.contains(&b.group)) {
            return;
        }
        if b.key & BROOD == 0 && b.key < BELOW && b.key as usize > LAIRS.len() {
            return;
        }
        let pos = vec(b.pos);
        let mut i = self.keyed(b.key);
        // the old one still lies there, but another has taken its place
        if let Some(j) = i.filter(|j| self.foes[*j].c.dead) {
            self.foes.remove(j);
            i = None;
        }
        let i = i.unwrap_or_else(|| {
            let i = self.bring(b.key, b.group, data::TYPES[(b.kind as usize).min(data::TYPES.len() - 1)].id, pos, b.tier.min(8) as i32);
            let f = &mut self.foes[i];
            f.c.pos = pos;
            f.c.yaw = b.yaw;
            i
        });
        let f = &mut self.foes[i];
        let on = |k: u16| b.flags & k != 0;
        f.ghost = Some(Box::new(Ghost { pos, vel: v3(b.vel[0], 0., b.vel[1]), yaw: b.yaw, air: b.air.max(0.0), age: 0.0 }));
        f.c.active = true;
        f.state = if on(mood::FIGHT) { State::Fight } else { State::Idle };
        (f.c.hp, f.c.max) = (b.hp.max(1.0), b.max.max(1.0));
        let s = &mut f.c.st;
        for (v, k) in [(&mut s.stun, mood::STUN), (&mut s.slow, mood::SLOW), (&mut s.frozen, mood::FROZEN), (&mut s.burn, mood::BURN), (&mut s.acid, mood::ACID), (&mut s.rage, mood::RAGE), (&mut s.hare, mood::HARE)] {
            *v = if on(k) { 0.35 } else { 0.0 };
        }
    }
    fn assaulted(&mut self, a: wire::Assault) {
        let Some(i) = self.keyed(a.key).filter(|i| self.foes[*i].ghost.is_some() && !self.foes[*i].c.dead) else { return };
        let Some(k) = self.foes[i].kind().filter(|k| (a.attack as usize) < k.attacks.len()) else { return };
        let on = self.inward(a.on);
        let land = vec(a.land);
        let m = self.mark(on).unwrap_or(Mark { who: on, pos: land, vel: Vec3::ZERO, r: 0.4, height: 2.0, boss: false, weight: 1.0 });
        // where it lands was decided by whoever moves it
        let leap = k.attacks[a.attack as usize].leap;
        self.begin(i, a.attack as usize, if leap { Mark { pos: land, vel: Vec3::ZERO, ..m } } else { m });
        if let Some(t) = &mut self.foes[i].atk {
            t.hold = a.hold.clamp(0.0, 2.0);
        }
    }
    /// One moment for a monster that lives in another program.
    pub fn haunt(&mut self, i: usize, dt: f32) {
        let hero = self.men[0].pos;
        let far = (self.foes[i].c.pos - hero).flat();
        if self.foes[i].c.dead {
            self.foes[i].respawn = 1e9;
            self.corpse(i, dt, far);
            let f = &mut self.foes[i];
            f.gone = f.c.corpse <= 0.0;
            return;
        }
        let f = &mut self.foes[i];
        let Some(g) = &mut f.ghost else { return };
        g.age += dt;
        // nothing has been heard for a while: it is out of sight for the others, or their line is bad
        if g.age > 1.5 {
            f.c.active = false;
            f.atk = None;
            f.gone = g.age > 5.0;
            return;
        }
        let to = g.pos + g.vel * g.age.min(0.25);
        let k = 1.0 - (-11.0 * dt).exp();
        let (yaw, vel) = (g.yaw, g.vel);
        f.c.pos = if (to - f.c.pos).flat() > 7.0 { to } else { f.c.pos.lerp(to, k) };
        f.c.air = lerp(f.c.air, g.air, k);
        f.c.yaw += turn(f.c.yaw, yaw) * k;
        f.vel = vel;
        f.c.status(dt);
        let w = f.who();
        self.smoulder(w, dt);
        let (p, y) = (self.foes[i].c.pos, self.foes[i].c.yaw);
        if let Some(t) = &self.foes[i].atk {
            let m = self.mark(t.on).unwrap_or(Mark { who: Who::None, pos: t.land, vel: Vec3::ZERO, r: 0.4, height: 2.0, boss: false, weight: 1.0 });
            self.attacking(i, dt, m);
        }
        // the blow falls here as well, but where it goes is decided elsewhere
        let f = &mut self.foes[i];
        f.fly = None;
        (f.c.pos, f.c.yaw) = (p, y);
        if f.c.st.frozen <= 0.0 {
            self.pose(i, dt, vel.flat());
        }
    }
}
fn beast(f: &Foe) -> Option<wire::Beast> {
    let kind = data::TYPES.iter().position(|k| f.kind().is_some_and(|q| q.id == k.id))? as u8;
    let s = &f.c.st;
    let mut flags = 0;
    for (on, b) in [(f.state == State::Fight, mood::FIGHT), (s.stun > 0.0, mood::STUN), (s.slow > 0.0, mood::SLOW), (s.frozen > 0.0, mood::FROZEN), (s.burn > 0.0, mood::BURN), (s.acid > 0.0, mood::ACID), (s.rage > 0.0, mood::RAGE), (s.hare > 0.0, mood::HARE)] {
        if on {
            flags |= b;
        }
    }
    Some(wire::Beast { key: f.key, group: f.group, kind, tier: f.tier.max(0) as u8, pos: a3(f.c.pos), vel: [f.vel.x, f.vel.z], air: f.c.air, yaw: f.c.yaw, hp: f.c.hp, max: f.c.max, flags })
}

impl Play {
    /// Who and what is here, for testing.
    pub fn summary(&self) -> String {
        let Some(n) = &self.net else { return "alone".into() };
        let men: Vec<String> = self.men.iter().filter(|m| m.peer.is_some()).map(|m| format!("{} at {:.1} {:.1} life {:.0} doing {:?}", m.name, m.pos.x, m.pos.z, m.life, m.action.as_ref().map(|a| a.skill))).collect();
        let f = |ghost: bool| self.foes.iter().filter(|f| f.key != 0 && f.ghost.is_some() == ghost && f.c.active).map(|f| format!("{}:{}{:.0}@{:.0},{:.0}", f.key, if f.c.dead { "dead " } else { "" }, f.c.hp, f.c.pos.x, f.c.pos.z)).collect::<Vec<_>>();
        format!("{}: near {} own {} | players {men:?} | mine {:?} | ghosts {:?} | chat {:?}", n.name, n.near.len(), n.own.len(), f(false), f(true), n.chat.iter().map(|c| format!("{}:{}", c.who, c.text)).collect::<Vec<_>>())
    }
}

// ---------- what is written and who is there ----------
impl Online {
    /// Reads the keyboard while one writes. Gives whether the keys were meant for that.
    pub fn write(&mut self, input: &crate::input::Input, may: bool) -> bool {
        use ink::platform::key;
        let Some(t) = &mut self.typing else {
            if may && input.hit.contains(&key::ENTER) {
                self.typing = Some(String::new());
                return true;
            }
            return false;
        };
        if input.hit.contains(&key::BACKSPACE) {
            t.pop();
        }
        for c in input.text.chars().filter(|c| !c.is_control()) {
            if t.chars().count() < wire::LINE {
                t.push(c);
            }
        }
        if input.hit.contains(&key::ENTER) || !may {
            let t = wire::clean(t, wire::LINE);
            self.typing = None;
            if !t.is_empty() && may {
                self.link.say(Say::Chat { text: t });
            }
        } else if input.hit.contains(&key::ESC) {
            self.typing = None;
        }
        true
    }
    pub fn draw(&self, ui: &mut Ui, list: bool, time: f32) {
        let paper = tint(PAPER, 1.0);
        let (x, wide) = (24.0, (ui.w * 0.34).clamp(300.0, 460.0));
        let mut y = ui.h - 172.0;
        if let Some(t) = &self.typing {
            let r = rect(x, y - 30.0, wide, 30.0);
            ui.fill(r, tint(INKED, 0.95));
            ui.fill(rect(r.x, r.y, 3.0, r.h), tint(GOLD, 1.0));
            // the end of a long line is what one is writing
            let mut from = 0;
            while ui.width(BODY, 14.0, &t[from..]) > wide - 30.0 {
                from += t[from..].chars().next().map_or(1, char::len_utf8);
            }
            let w = ui.text(r.x + 12.0, r.y + 20.0, BODY, 14.0, Align::Left, paper, &t[from..]);
            if (time * 2.0).fract() < 0.5 {
                ui.fill(rect(r.x + 13.0 + w, r.y + 7.0, 1.5, 16.0), paper);
            }
            y -= 38.0;
        }
        let mut n = 0;
        for l in self.chat.iter().rev() {
            let see = if self.typing.is_some() { 1.0 } else { ((12.0 - l.age) / 1.5).clamp(0.0, 1.0) };
            if see <= 0.0 || n >= 9 {
                break;
            }
            let t = if l.who.is_empty() { l.text.clone() } else { format!("{}: {}", l.who, l.text) };
            let rows = ui.wrap(BODY, 14.0, wide - 20.0, &t);
            n += rows.len();
            let h = rows.len() as f32 * 19.0 + 4.0;
            y -= h + 2.0;
            ui.fade = see;
            ui.sideways(rect(x, y, wide, h), tint(INKED, 0.78), tint(INKED, 0.0));
            for (i, t) in rows.iter().enumerate() {
                ui.label(x + 8.0, y + 16.0 + i as f32 * 19.0, BODY, 14.0, Align::Left, if l.who.is_empty() { tint(GOLD, 1.0) } else { paper }, t);
            }
            ui.fade = 1.0;
        }
        if !list {
            return;
        }
        let mut l: Vec<(String, u16, &str, u32)> = self.peers.values().map(|p| (p.card.name.clone(), p.card.level, class(&p.card.class).name, p.ms as u32)).collect();
        l.sort();
        if let Some(c) = &self.card {
            l.insert(0, (format!("{} (you)", self.name), c.level, class(&c.class).name, self.ms));
        }
        let (w, h) = (560.0f32.min(ui.w - 40.0), 66.0 + l.len() as f32 * 27.0);
        let r = rect((ui.w - w) * 0.5, (ui.h * 0.16).min((ui.h - h).max(0.0) * 0.5), w, h);
        ui.fill(r, tint(INKED, 0.94));
        ui.fill(rect(r.x, r.y, w, 3.0), tint(GOLD, 1.0));
        ui.text(r.x + 22.0, r.y + 36.0, HEAD_F, 20.0, Align::Left, paper, &self.server);
        ui.text(r.x + w - 22.0, r.y + 35.0, BODY, 13.0, Align::Right, tint(GOLD, 1.0), &format!("{} here", l.len()));
        for (i, (name, level, cls, ms)) in l.iter().enumerate() {
            let y = r.y + 70.0 + i as f32 * 27.0;
            ui.text(r.x + 22.0, y, BOLD, 14.5, Align::Left, paper, name);
            ui.text(r.x + w * 0.56, y, BODY, 13.5, Align::Left, tint(0xd9cdb8, 1.0), &format!("Level {level} {cls}"));
            if *ms > 0 {
                ui.text(r.x + w - 22.0, y, BODY, 13.5, Align::Right, tint(if *ms > 180 { 0xff9b7d } else { 0xb5e29a }, 1.0), &format!("{ms} ms"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_do_not_run_into_each_other() {
        assert!((LAIRS.len() as u32) < CAMP && CAMP + (CAMPS.len() as u32) < FLOOR);
        let floors: usize = DUNGEONS.iter().map(|d| d.floors.len()).sum();
        assert!(FLOOR + (floors as u32) < BELOW && BELOW + floors as u32 * EACH < BROOD);
        // the server lets nobody be near more than 256 groups
        let most = LAIRS.iter().map(|a| {
            LAIRS.iter().enumerate().filter(|(_, b)| (a.x - b.x).hypot(a.z - b.z) < 230.0).map(|(i, _)| group_of(i)).collect::<HashSet<_>>().len()
        }).max().unwrap();
        assert!(most < 256, "{most}");
    }
    #[test]
    fn a_figure_travels_whole_and_brings_nothing_else() {
        let mut s = Save::fresh("Åsa", "mage", "elf");
        s.look.build.bust = 0.7;
        s.look.wear.top = 3;
        let mut c = card(&s);
        assert!(figure(&c) == Save::parse(&s.text()).look);
        assert!(c.look.len() < 4000);
        c.look += "name x\n# gold 9\nbody NaN 99 7\nnonsense\n";
        figure(&c);
    }
    #[test]
    fn every_skill_is_known_by_name() {
        for t in &data::LIBRARY {
            assert_eq!(skill(t.id), Some(t.id));
        }
        for c in &CLASSES {
            assert!(skill(basic(c.id)).is_some() && skill(dodge(c.id)).is_some());
        }
        assert_eq!(skill("mage.everything"), None);
        assert_eq!((held("tool.rod"), held("bottle"), held("a sword of ten thousand truths")), ("tool.rod", "bottle", ""));
    }
}
