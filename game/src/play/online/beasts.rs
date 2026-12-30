//! Monsters, animals and dragons, one's own and other players'.

use super::*;
use super::dragon::{Way, MOVES};
use super::wild::BREEDS;
use crate::actors::models::{Act, Drake};
use wire::{blow, mood};

/// Kinds as they are written: monsters come first, then animals, then dragons.
const ANIMAL: u8 = 100;
const DRAGON: u8 = 200;
const WAYS: [Way; 5] = [Way::Sleep, Way::Wake, Way::Parley, Way::Retreat, Way::Fight];
/// Seconds until a dragon that has fallen is back on its peak. Vesper only needs to lick her wounds.
use lore::prey::{ABSENT, SULKING};

/// Everything a dragon does with its body, in a row, and the other way round.
fn posture(d: &Drake) -> [f32; 24] {
    [d.speed, d.fold, d.flap, d.look[0], d.look[1], d.jaw, d.rear, d.crouch, d.tail, d.sleep, d.dead, d.fly, d.lunge, d.claw, d.dive, d.rate, d.shake, d.yawn, d.stretch, d.scratch, d.stalk, d.wingslam, d.throat, d.twist]
}
fn drake(l: &[f32]) -> Drake {
    let n = |i: usize| l.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.0).clamp(-30.0, 30.0);
    Drake { speed: n(0), fold: n(1), flap: n(2), look: [n(3), n(4)], jaw: n(5), rear: n(6), crouch: n(7), tail: n(8), sleep: n(9), dead: n(10), fly: n(11), lunge: n(12), claw: n(13), dive: n(14), rate: n(15).max(0.5), shake: n(16), yawn: n(17), stretch: n(18), scratch: n(19), stalk: n(20), wingslam: n(21), throat: n(22), twist: n(23) }
}
fn beast(f: &Foe) -> Option<wire::Beast> {
    let (kind, act) = match &f.sort {
        Sort::Monster(q) => (data::TYPES.iter().position(|k| q.id == k.id)? as u8, f.raid.as_ref().map_or(vec![], |r| r.act())),
        Sort::Animal(b) => (ANIMAL + BREEDS.iter().position(|k| std::ptr::eq(k, b.b))? as u8, vec![b.shown.graze, b.shown.crouch, b.shown.bite]),
        Sort::Dragon(d) => {
            let mut l = vec![WAYS.iter().position(|w| *w == d.way)? as f32, d.phase as f32, d.down(), d.sparring as u8 as f32, d.raiding() as u8 as f32];
            l.extend(d.peak_at());
            l.extend(posture(&d.shown));
            (DRAGON + d.i as u8, l)
        }
        Sort::Dummy(_) => return None,
    };
    let s = &f.c.st;
    let mut flags = 0;
    for (on, b) in [(f.state == State::Fight, mood::FIGHT), (s.stun > 0.0, mood::STUN), (s.slow > 0.0, mood::SLOW), (s.frozen > 0.0, mood::FROZEN), (s.burn > 0.0, mood::BURN), (s.acid > 0.0, mood::ACID), (s.rage > 0.0, mood::RAGE), (s.hare > 0.0, mood::HARE)] {
        if on {
            flags |= b;
        }
    }
    Some(wire::Beast { key: f.key, group: f.group, kind, tier: f.tier.max(0) as u8, pos: a3(f.c.pos), vel: [f.vel.x, f.vel.z], air: f.c.air, yaw: f.c.yaw, hp: f.c.hp, max: f.c.max, flags, act })
}

impl Play {
    // ---------- what is told ----------
    /// What one's monsters do. With nobody near only the server listens, and it wants to know who is fighting.
    pub(super) fn tell_beasts(&mut self, near: bool) -> Vec<Say> {
        // whatever came out of the night or out of nowhere belongs to whoever it came to
        let n = self.net.as_ref().unwrap();
        for f in self.foes.iter_mut().filter(|f| f.key == 0 && (f.prowler || f.stray.is_some())) {
            (f.key, f.group) = n.own_key(f.c.id);
        }
        let all: Vec<wire::Beast> = self.foes.iter().filter(|f| f.key != 0 && f.ghost.is_none() && f.c.active && !f.c.dead && (near || f.state == State::Fight || f.c.hp < f.c.max)).filter_map(beast).collect();
        all.chunks(100).map(|b| Say::Beasts { beasts: b.to_vec() }).collect()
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
    /// So does one's own dragon.
    pub fn show_move(&mut self, i: usize, name: &str, on: Who, feint: f32) {
        let f = &self.foes[i];
        let Some(attack) = MOVES.iter().position(|m| *m == name).filter(|_| self.net.is_some() && f.ghost.is_none()) else { return };
        let what = wire::Assault { key: f.key, group: f.group, attack: attack as u8, on: self.outward(on), hold: feint, land: a3(f.c.pos) };
        self.outbox.push(Say::Assault { what });
    }
    /// Something has died here. Whoever moves it tells the rest and says when another comes.
    pub fn slain(&mut self, i: usize, by: Who) {
        let time = self.time;
        let f = &mut self.foes[i];
        if f.ghost.is_some() || f.key == 0 {
            return;
        }
        let secs = match &f.sort {
            Sort::Dragon(d) if d.i == 3 => SULKING,
            Sort::Dragon(_) => ABSENT,
            // The corpse owns its lair key until the carving window ends.
            _ => lore::prey::CARVING,
        };
        f.respawn = 1e9;
        // it may have died before anybody was told that it was there
        let last = beast(f).filter(|_| f.key & BROOD != 0);
        let (key, group) = (f.key, f.group);
        if let Some(b) = last {
            self.outbox.push(Say::Beasts { beasts: vec![wire::Beast { hp: 0.0, ..b }] });
        }
        self.tell_death(key, group, by, secs);
        if let Some(n) = &mut self.net {
            n.until.insert(key, time + secs);
        }
    }
    pub(super) fn tell_death(&mut self, key: u32, group: u32, by: Who, secs: f32) {
        let by = match by {
            Who::Man(m) => self.m(m).peer.or(self.net.as_ref().map(|n| n.me)).unwrap_or(0),
            _ => 0,
        };
        self.outbox.push(Say::Slain { key, group, by, secs });
    }
    /// Somebody one moves strikes somebody another program moves. What it does is seen at once, and counted there.
    pub fn hit_ghost(&mut self, w: Who, n: f32, o: Hit) -> Option<f32> {
        // the hero and those who fight for them are answered for, and so are guards, adventurers and foxes
        let ours = match o.src {
            Who::Man(i) => { let m = self.m(i); m.peer.is_none() && m.rival.is_none() }
            _ => false,
        };
        let others = match o.src {
            Who::Man(i) => self.m(i).peer.is_none() && !ours,
            Who::Folk(i) => self.folk.iter().any(|f| f.c.id == i && f.ghost.is_none()),
            Who::Foe(i) => self.foe(i).is_some_and(|f| f.ghost.is_none() && matches!(f.sort, Sort::Animal(_))),
            Who::None => false,
        };
        if !ours && !others {
            return None;
        }
        let (key, group) = match w {
            Who::Foe(i) => self.foe(i).map(|f| (f.key, f.group))?,
            Who::Folk(i) => self.folk.iter().find(|f| f.c.id == i).map(|f| (f.key(), f.key()))?,
            _ => return None,
        };
        let time = self.time;
        let c = self.creature(w)?;
        if c.dead {
            return None;
        }
        let sent = n.max(0.0);
        let n = (n * (1.0 - c.armor)).round().max(1.0);
        if ours {
            c.by_me += n;
        }
        c.hp = (c.hp - n).max(1.0);
        c.last_hit = time;
        let mut at = o.at.unwrap_or(c.pos + v3(0., (c.height * 0.55).min(3.4), 0.));
        if let (None, Some(d)) = (o.at, o.dir) {
            at -= d * (c.r.min(2.4) * 0.7);
        }
        if !o.dot {
            c.flash = 1.0;
        }
        let (p, blood, voice, size) = (c.pos, c.blood, c.voice, c.size);
        self.fx.pop(at + v3(0., 0.4, 0.), format!("{n}"), if o.crit { "crit" } else if o.dot { "dot" } else if o.heavy { "big" } else { "" });
        if !o.dot {
            self.fx.hit(at, if o.crit { 0xffd76a } else { 0xfff2d0 }, o.heavy || o.crit, o.dir, Some(blood));
            self.snd(if voice == "golem" { "stone" } else if voice == "slime" { "squish" } else if o.heavy { "hitHeavy" } else { "hit" }, Some(p), 1.0);
            if self.rng.f() < 0.55 || o.heavy {
                self.voice(voice, "hurt", p, size);
            }
        }
        let mut flags = 0;
        for (on, b) in [(o.dot, blow::DOT), (o.crit, blow::CRIT), (o.heavy, blow::HEAVY), (o.taunt, blow::TAUNT), (o.skill, blow::SKILL), (o.arrow, blow::ARROW), (o.flask, blow::FLASK), (others, blow::OTHER)] {
            if on {
                flags |= b;
            }
        }
        let elem = match o.elem { Elem::None => 0, Elem::Fire => 1, Elem::Ice => 2, Elem::Shock => 3, Elem::Acid => 4 };
        self.outbox.push(Say::Blow { blow: wire::Blow { key, group, n: sent, dir: a3(o.dir.unwrap_or(Vec3::ZERO)), kb: o.kb, stun: o.stun, elem, freeze: o.freeze, root: o.root, lift: o.lift, flags } });
        // what they think of whoever struck them is worked out where that one sits
        if o.src == Who::Man(0) {
            match w {
                Who::Foe(_) => self.offend(w),
                _ => self.assault(o.src, w),
            }
        }
        Some(n)
    }
    /// The hero has struck a dragon of somebody else's.
    fn offend(&mut self, w: Who) {
        let time = self.time;
        let Who::Foe(id) = w else { return };
        let Some(Sort::Dragon(d)) = self.foes.iter_mut().find(|f| f.c.id == id).map(|f| &mut f.sort) else { return };
        if time - d.offended < 20.0 || !matches!(d.way, Way::Sleep | Way::Parley) {
            return;
        }
        d.offended = time;
        let (k, less) = (d.i, if d.way == Way::Sleep { -35.0 } else { -45.0 });
        self.please(k, less);
        if k == 4 {
            self.break_pact();
        }
    }
    /// Another player, or somebody they move, strikes something one moves.
    pub(super) fn struck(&mut self, id: u32, b: wire::Blow) {
        let on = |k: u16| b.flags & k != 0;
        let src = if on(blow::OTHER) { Who::None } else {
            // a blow from somebody one cannot even see
            let Some(m) = self.man_of(id) else { return };
            Who::Man(m)
        };
        let w = self.inward((aim::LIFE, b.key));
        if w == Who::None || matches!(w, Who::Man(_)) || self.elsewhere(w) || self.creature(w).is_none_or(|c| c.dead) {
            return;
        }
        let dir = vec(b.dir);
        let elem = [Elem::None, Elem::Fire, Elem::Ice, Elem::Shock, Elem::Acid][(b.elem as usize).min(4)];
        let o = Hit { src, dir: (dir.flat() > 0.01).then(|| dir.norm()), kb: b.kb.clamp(0., 40.), stun: b.stun.clamp(0., 10.), elem, freeze: b.freeze.clamp(0., 10.), root: b.root.clamp(0., 10.), lift: b.lift.clamp(0., 20.), dot: on(blow::DOT), crit: on(blow::CRIT), heavy: on(blow::HEAVY), taunt: on(blow::TAUNT), skill: on(blow::SKILL), arrow: on(blow::ARROW), flask: on(blow::FLASK), ..Default::default() };
        self.take(w, b.n.clamp(0.0, 1e6), o);
    }

    /// The dragon turns to whoever speaks to it.
    pub fn speak_to_dragon(&mut self, i: usize) {
        self.take_over(WYRM + i as u32);
    }

    // ---------- where they live ----------
    /// Fills the lairs one has been given, a few at a time and the nearest first, as when one plays alone.
    pub(super) fn fill_dens(&mut self, below: bool) {
        let time = self.time;
        let p = self.men[0].pos;
        let n = self.net.as_ref().unwrap();
        let gone = |key: u32| n.until.get(&key).is_some_and(|t| *t > time);
        // the dragons first: they are few, and they are never put away
        let back: Vec<usize> = self.foes.iter().enumerate().filter(|(_, f)| f.c.dead && f.ghost.is_none() && f.group >= WYRM && f.group < SOUL && !gone(f.key) && (f.c.pos - p).flat() > 120.0).map(|f| f.0).collect();
        let here: HashSet<u32> = self.foes.iter().map(|f| f.key).collect();
        let mut l: Vec<(f32, u32)> = Vec::new();
        if !below && p.x < DEPTH {
            for (i, l_) in LAIRS.iter().enumerate() {
                let (d, key) = ((l_.x - p.x).hypot(l_.z - p.z), i as u32 + 1);
                if d < if l_.camp.is_empty() { 135.0 } else { 175.0 } && (d > 34.0 || !n.until.contains_key(&key)) && n.own.contains(&group_of(i)) && !here.contains(&key) && !gone(key) {
                    l.push((d, key));
                }
            }
            for (i, h) in HERDS.iter().enumerate() {
                let (d, key) = ((h.1 - p.x).hypot(h.2 - p.z), HERD + i as u32);
                if d < 95.0 && (d > 34.0 || !n.until.contains_key(&key)) && n.own.contains(&key) && !here.contains(&key) && !gone(key) {
                    l.push((d, key));
                }
            }
        }
        back.into_iter().for_each(|i| self.returns(i));
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, key) in l.into_iter().take(3) {
            if key >= HERD {
                let h = HERDS[(key - HERD) as usize];
                if self.pasture(key, h.0, v3(h.1, 0., h.2)).is_none() {
                    // there is no room for it here, and there never will be
                    self.net.as_mut().unwrap().until.insert(key, f32::MAX);
                }
            } else {
                let i = key as usize - 1;
                let l = &LAIRS[i];
                self.bring(key, group_of(i), l.kind, v3(l.x, 0., l.z), l.tier);
            }
        }
    }
    /// A dragon is back on its peak.
    fn returns(&mut self, i: usize) {
        let k = (self.foes[i].key - WYRM) as usize;
        self.dragon_again(i);
        // whoever comes after Aurelion has sworn nothing, and has nothing to avenge
        if k == 4 && self.foes[i].ghost.is_none() && !self.s.on("pact") && !self.s.on("oathbroken") {
            self.s.set("pact", 1.0);
        }
    }
    fn pasture(&mut self, key: u32, breed: &str, at: Vec3) -> Option<usize> {
        let own = std::mem::replace(&mut self.rng, Rng::new(key.wrapping_mul(7919) | 1));
        let n = self.foes.len();
        self.stock(breed, at.x, at.z, None);
        self.rng = own;
        let f = self.foes.get_mut(n)?;
        (f.key, f.group) = (key, key);
        Some(n)
    }
    /// Makes a monster with a number. It looks the same to everybody.
    fn bring(&mut self, key: u32, group: u32, kind: &str, at: Vec3, tier: i32) -> usize {
        let own = std::mem::replace(&mut self.rng, Rng::new(key.wrapping_mul(7919) | 1));
        let i = self.spawn(kind, at.x, at.z, tier);
        self.rng = own;
        let f = &mut self.foes[i];
        (f.key, f.group) = (key, group);
        if key & BROOD == 0 && lore::sieges::one_of(key) {
            f.raid = Some(siege::Raid::new(self.siege.as_ref().and_then(|s| s.index(key)).unwrap_or(0)));
        } else if key & BROOD != 0 {
            f.born = 1;
            f.c.xp /= 4;
            f.c.gold = 0;
        } else if key < BELOW {
            f.settle(key as usize - 1);
            let l = &LAIRS[key as usize - 1];
            (f.c.home.x, f.c.home.z) = (l.x, l.z);
        }
        f.deep = (FLOOR..wire::ABOVE).contains(&group);
        let id = f.c.id;
        if let Some(d) = self.deep.as_mut().filter(|_| key & BROOD == 0 && (BELOW..HERD).contains(&key)) {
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
    pub(super) fn beasts_are(&mut self, group: u32, mine: bool, dead: &[(u32, f32)]) {
        for f in self.foes.iter_mut().filter(|f| f.key != 0 && f.group == group) {
            if matches!(f.sort, Sort::Dragon(_)) {
                // somebody may have slain it before one came
                if dead.iter().any(|d| d.0 == f.key) && !f.c.dead {
                    (f.c.dead, f.c.corpse, f.c.active) = (true, 0.0, false);
                }
            } else if f.c.dead {
                continue;
            }
            let g = Ghost::of(&f.c);
            f.haunted((!mine).then_some(g));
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
    /// Somebody who has come to plunder a town, with a number.
    pub fn raider(&mut self, key: u32, kind: &str, at: Vec3, tier: i32) -> usize {
        self.bring(key, lore::sieges::GROUP, kind, at, tier)
    }
    /// Somebody who lives in a settlement.
    pub fn settler(&mut self, key: u32, group: u32, kind: &str, at: Vec3, tier: i32) -> usize {
        self.bring(key, group, kind, at, tier)
    }
    /// Whether whoever had this number has fallen before, and somebody else is to take the place.
    pub fn known_dead(&self, key: u32) -> bool {
        self.net.as_ref().is_some_and(|n| n.until.contains_key(&key))
    }
    /// Whether whoever has this number is dead for now, as far as one has heard.
    pub fn has_fallen(&self, key: u32) -> bool {
        self.net.as_ref().is_some_and(|n| n.until.get(&key).is_some_and(|t| *t > self.time))
    }
    pub fn moves_group(&self, group: u32) -> bool {
        self.net.as_ref().is_some_and(|n| n.mine(group))
    }
    pub(super) fn sighted(&mut self, b: wire::Beast) {
        let Some(n) = &self.net else { return };
        // those who were called up by somebody belong to no place
        if b.key == 0 || n.mine(b.group) || b.group < wire::PERSONAL && !n.near.contains(&b.group) {
            return;
        }
        let fits = match b.kind {
            DRAGON.. => (WYRM..WYRM + 8).contains(&b.key),
            ANIMAL.. => (HERD..HERD + HERDS.len() as u32).contains(&b.key),
            _ => b.key & BROOD != 0 || lore::sieges::one_of(b.key) || lore::tribes::one_of(b.key) || (BELOW..HERD).contains(&b.key) || b.key as usize <= LAIRS.len(),
        };
        if !fits {
            return;
        }
        let pos = vec(b.pos);
        let mut i = self.keyed(b.key);
        // the old one still lies there, but another has taken its place
        if let Some(j) = i.filter(|j| self.foes[*j].c.dead) {
            if b.kind >= DRAGON {
                self.returns(j);
            } else {
                self.foes.remove(j);
                i = None;
            }
        }
        let i = match (i, b.kind) {
            (Some(i), _) => i,
            (None, DRAGON..) => return,
            (None, k) => {
                let i = if k >= ANIMAL {
                    let Some(i) = self.pasture(b.key, BREEDS[(k - ANIMAL) as usize % BREEDS.len()].name, pos) else { return };
                    i
                } else {
                    self.bring(b.key, b.group, data::TYPES[(k as usize).min(data::TYPES.len() - 1)].id, pos, b.tier.min(8) as i32)
                };
                let f = &mut self.foes[i];
                (f.c.pos, f.c.yaw) = (pos, b.yaw);
                if b.group >= wire::PERSONAL && f.kind().is_some_and(|k| k.id == "wolf") {
                    // it comes out of the night, and for somebody
                    f.c.name = "Night Stalker".into();
                    if (pos - self.men[0].pos).flat() < 40.0 && !self.is_double() {
                        self.voice("wolf", "alert", pos, 0.7);
                        self.hint("night", "Something is hunting you. Fire keeps the night away.");
                    }
                }
                i
            }
        };
        let near = (pos - self.men[0].pos).flat() < 60.0;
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
        let a = |i: usize| b.act.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.0);
        match &mut f.sort {
            Sort::Monster(_) => {
                if let Some(r) = &mut f.raid {
                    r.sack = a(0) > 0.0;
                    if a(1) > 0.0 && !f.playing(&crate::actors::clips::TAKE) {
                        f.play(&crate::actors::clips::TAKE, 1.0);
                    }
                }
            }
            Sort::Animal(q) => q.shown = Act { graze: a(0).clamp(0., 1.), crouch: a(1).clamp(0., 1.), bite: a(2).clamp(0., 1.), ..Default::default() },
            Sort::Dragon(d) => {
                let was = d.down();
                let way = WAYS[a(0).max(0.0) as usize % WAYS.len()];
                d.heard(way, (a(1) as u32).clamp(1, 3), a(2), a(3) > 0.0, a(4) > 0.0, [a(5), a(6), a(7)]);
                d.shown = drake(b.act.get(8..).unwrap_or(&[]));
                if was <= 0.0 && a(2) > 0.0 && near {
                    self.tell("The dragon is down. Hit it with everything!");
                }
            }
            _ => {}
        }
    }
    pub(super) fn assaulted(&mut self, a: wire::Assault) {
        if self.resident(a.key).is_some() {
            return self.guard_strikes(a);
        }
        let Some(i) = self.keyed(a.key).filter(|i| self.foes[*i].ghost.is_some() && !self.foes[*i].c.dead) else { return };
        let on = self.inward(a.on);
        if let Sort::Dragon(_) = self.foes[i].sort {
            if let Some(name) = MOVES.get(a.attack as usize) {
                self.set_about(i, name, on, a.hold.clamp(0.0, 1.0));
            }
            return;
        }
        let Some(k) = self.foes[i].kind().filter(|k| (a.attack as usize) < k.attacks.len()) else { return };
        let land = vec(a.land);
        let m = self.mark(on).unwrap_or(Mark { who: on, pos: land, vel: Vec3::ZERO, r: 0.4, height: 2.0, boss: false, weight: 1.0 });
        // where it lands was decided by whoever moves it
        let leap = k.attacks[a.attack as usize].leap;
        self.begin(i, a.attack as usize, if leap { Mark { pos: land, vel: Vec3::ZERO, ..m } } else { m });
        if let Some(t) = &mut self.foes[i].atk {
            t.hold = a.hold.clamp(0.0, 2.0);
        }
    }
    pub(super) fn has_died(&mut self, key: u32, src: Who) {
        let time = self.time;
        if let Some(i) = self.resident(key) {
            if self.folk[i].ghost.is_some() {
                let w = self.folk[i].who();
                self.die(w, Hit { src, ..Default::default() });
            }
            return;
        }
        if let Some(n) = &mut self.net {
            // until the server says more, nobody new is expected here for a while
            n.until.insert(key, time + if (WYRM..SOUL).contains(&key) { SULKING } else { lore::prey::CARVING });
        }
        if let Some(i) = self.keyed(key).filter(|i| self.foes[*i].ghost.is_some()) {
            let w = self.foes[i].who();
            self.die(w, Hit { src, ..Default::default() });
        }
    }

    // ---------- other players' monsters ----------
    /// Follows what was heard. Says whether there is anything to follow.
    fn follow_ghost(&mut self, i: usize, dt: f32) -> bool {
        let f = &mut self.foes[i];
        let Some(g) = &mut f.ghost else { return false };
        g.age += dt;
        // nothing has been heard for a while: it is out of sight for the others, or their line is bad
        if g.age > 1.5 {
            f.c.active = false;
            f.atk = None;
            f.gone = g.age > 5.0 && !matches!(f.sort, Sort::Dragon(_));
            return false;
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
        true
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
        if !self.follow_ghost(i, dt) {
            return;
        }
        let (p, y, v) = (self.foes[i].c.pos, self.foes[i].c.yaw, self.foes[i].vel.flat());
        if let Sort::Animal(b) = &self.foes[i].sort {
            let act = Act { speed: v, hurt: (self.foes[i].c.st.stun > 0.0) as u8 as f32, ..b.shown };
            // a boar that runs somebody else's hero down may run down one's own
            if act.bite > 0.5 && v > 9.0 && (p - hero).flat() < 1.7 {
                let src = self.foes[i].who();
                self.hurt(0, 20.0, Hit { src, kb: 9.0, ..Default::default() });
            }
            let time = self.time;
            if let Form::Puppet(q) = &mut self.foes[i].form {
                q.beast(dt, time, p, y, act);
            }
            return;
        }
        if let Some(t) = &self.foes[i].atk {
            let m = self.mark(t.on).unwrap_or(Mark { who: Who::None, pos: t.land, vel: Vec3::ZERO, r: 0.4, height: 2.0, boss: false, weight: 1.0 });
            self.attacking(i, dt, m);
        }
        // the blow falls here as well, but where it goes is decided elsewhere
        let f = &mut self.foes[i];
        f.fly = None;
        (f.c.pos, f.c.yaw) = (p, y);
        if f.c.st.frozen <= 0.0 {
            self.pose(i, dt, v);
        }
    }
    /// And for a dragon. It breathes fire here as well, but thinks elsewhere.
    pub fn haunt_dragon(&mut self, i: usize, dt: f32) {
        if !self.follow_ghost(i, dt) {
            return;
        }
        let hero = self.men[0].pos;
        let (p, y, alt, speed) = (self.foes[i].c.pos, self.foes[i].c.yaw, self.foes[i].c.air, self.foes[i].vel.flat());
        let far = (p - hero).flat();
        let time = self.time;
        self.dragon_shadow(i, dt);
        let f = &mut self.foes[i];
        (f.c.pos, f.c.yaw, f.c.air) = (p, y, alt);
        let shown = {
            let Sort::Dragon(d) = &mut f.sort else { return };
            d.aloft(alt);
            d.shown
        };
        if let Form::Puppet(q) = &mut f.form {
            q.dragon(dt, time, Mat4::trs(p, Quat::axis(Vec3::Y, y), Vec3::ONE), shown);
        }
        self.dragon_steps(i, dt, speed, alt, far);
        // somebody wakes it, or wants to: the one who stands there talks to it
        let me = &self.men[0];
        if far < 24.0 && me.alive && me.hidden <= 0.0 && matches!(&self.foes[i].sort, Sort::Dragon(d) if d.way == Way::Sleep) {
            let g = self.foes[i].group;
            self.take_over(g);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_dragon_holds_itself_the_same_everywhere() {
        let d = Drake { speed: 3.0, look: [0.4, 0.2], wingslam: -1.0, twist: 0.16, rate: 22.0, tail: -1.1, ..Default::default() };
        assert_eq!(posture(&drake(&posture(&d))), posture(&d));
        let odd = drake(&[f32::NAN, 1e9]);
        assert!(odd.speed == 0.0 && odd.fold == 30.0 && odd.rate > 0.0);
        assert!(data::TYPES.len() < ANIMAL as usize && BREEDS.len() < (DRAGON - ANIMAL) as usize && dragon::WYRMS.len() == PEAKS.len());
    }
}
