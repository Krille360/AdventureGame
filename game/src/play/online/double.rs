//! What the server has in place of a player's own program. Everybody who moves in the world but the players themselves,
//! monsters, dragons, deer, bakers and adventurers, is moved on the server, by the very same rules as in the game: for
//! every player there is a world without pictures, where a double stands exactly where the player stands. Around it
//! people come out of their houses and wolves out of their dens. The players are told what they do, as far as they can
//! see, and what they do to them comes back as blows and deals.

use super::*;
use wire::{deal, DOUBLE};

/// How often a double's world moves on.
pub const STEP: f32 = 1.0 / 30.0;

impl Play {
    /// Whether this is a world on the server, where nobody looks.
    pub fn is_double(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.double.is_some())
    }
    /// Whether the server moves everybody here. A double moves them itself.
    pub fn kept(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.kept)
    }
    /// The player's own companions stay with the player. A double has nobody of its own.
    pub fn stand_in(&mut self) {
        self.men.truncate(1);
        for i in 0..3 {
            self.s.put(&format!("team.{i}"), 0.0);
        }
        self.foes.retain(|f| !matches!(f.sort, Sort::Dummy(_)));
        self.open = Page::None;
        let of = self.net.as_ref().and_then(|n| n.double);
        self.men[0].peer = of;
        self.quiet();
    }
    /// Nobody hears or sees what is only for those who look and listen.
    fn quiet(&mut self) {
        self.out.clear();
        self.cries.clear();
        self.fx.clear();
        self.notices.clear();
        self.gains.clear();
        self.later.clear();
        (self.toast, self.said, self.banner, self.open) = (None, None, None, Page::None);
        (self.shake, self.pain, self.dim, self.fallen, self.knocked) = (0.0, 0.0, 0.0, 0.0, None);
    }
    /// One moment in a double's world.
    pub fn double(&mut self, dt: f32) {
        self.listen();
        self.time += dt;
        self.s.add("age", dt as f64);
        self.w.ways.refresh();
        let t = self.time;
        self.hazards.retain(|h| h.2 > t);
        self.weather(dt);
        self.umbrellas();
        self.follow_player();
        self.remote(0, dt);
        self.men[0].alive |= self.men[0].life > 0.0;
        self.crowd_up();
        self.party_update(dt);
        self.camps_update(dt);
        self.foes_update(dt);
        self.folk_update(dt);
        self.press_apart();
        self.leaves_update(dt);
        self.fly(dt);
        self.night_hunt(dt);
        self.strays_update(dt);
        self.siege_update(dt);
        self.wrath(dt);
        self.clock(dt);
        // whoever is spoken to waits as long as something is heard of it
        self.host_t -= dt;
        if self.host_t < 0.0 {
            self.host = None;
        }
        let p = self.men[0].pos;
        if p.x < DEPTH {
            self.w.flora.update(p, &mut self.w.solids, 1);
        }
        self.quiet();
        self.report(dt);
    }
    /// Goes below ground and comes up again when the player does.
    fn follow_player(&mut self) {
        let here = self.whereabouts();
        let Some(at) = self.net.as_ref().and_then(|n| n.peers.get(&n.double?)?.at.clone()) else { return };
        if at.place == here {
            return;
        }
        match (at.place as usize).checked_sub(1).and_then(lore::prey::floor) {
            Some((d, f)) => self.lay(d, f, true),
            None => self.raze(),
        }
        let p = vec(at.pos);
        self.men[0].pos = p;
        self.men[0].net = Some(Box::new((p, Vec3::ZERO, at.yaw, at.air, 0.0)));
        self.arrive();
        self.quiet();
    }
    /// The player's books as the server has them. What the world remembers is not in them.
    pub(super) fn books_are(&mut self, text: &str) {
        let mut s = Save::parse(text).abroad();
        for (k, v) in self.s.all("").filter(|k| wire::world::number(k.0)) {
            s.put(k, v);
        }
        for (k, v) in self.s.words("").filter(|k| wire::world::word(k.0)) {
            s.say_quietly(k, v);
        }
        for k in ["clock", "day", "sky", "age", "sky.left"] {
            s.put(k, self.s.get(k));
        }
        for i in 0..3 {
            s.put(&format!("team.{i}"), 0.0);
        }
        self.s = s;
    }
    /// A player wants something from somebody the server moves. For a dragon and an adventurer it is told by their
    /// numbers, for people in towns as well.
    pub fn deal(&mut self, key: u32, what: u8, v: f32) {
        if self.kept() {
            self.outbox.push(Say::Deal { key, group: key, what, v });
        }
    }
    /// The other way round: something the player has to be told about somebody who is moved here.
    pub fn outcome(&mut self, key: u32, what: u8, v: f32) {
        if self.is_double() {
            self.outbox.push(Say::Deal { key, group: key, what, v });
        }
    }
    pub(super) fn dealt(&mut self, key: u32, what: u8, v: f32) {
        let wyrm = (WYRM..WYRM + 8).contains(&key).then(|| (key - WYRM) as usize);
        let rival = (RIVAL..RIVAL + party::RIVALS.len() as u32).contains(&key).then(|| (key - RIVAL) as usize);
        if !self.is_double() {
            return match (what, wyrm) {
                (deal::SPARRED, Some(k)) => self.after_trial(k, v > 0.5),
                (deal::RAID, _) => self.raid_seen(v as usize),
                (deal::BURNT, _) => self.raid_heard(v as usize / 16, v as usize % 16),
                _ => {}
            };
        }
        match (what, wyrm, rival) {
            (deal::HEED, None, None) => {
                if let Some(i) = self.resident(key).filter(|i| self.folk[*i].ghost.is_none()) {
                    self.host = Some(self.folk[i].c.id);
                    self.host_t = 2.6;
                    let (me, f) = (self.men[0].pos, &mut self.folk[i]);
                    if f.d.job.is_empty() && !f.d.sit && !f.d.keeper {
                        f.c.yaw = (me - f.c.pos).yaw();
                    }
                }
            }
            (deal::HEED, None, Some(i)) => self.attends(i),
            (deal::LEAD, None, None) => {
                if let Some(i) = self.resident(key).filter(|i| self.folk[*i].ghost.is_none()) {
                    self.lead_on(i, v.clamp(0.0, 9.0) as usize);
                }
            }
            (deal::FOLLOW, None, Some(i)) => {
                if let Some(id) = self.lives[i].f {
                    self.mm(id).follow = self.time + v.clamp(-1.0, 900.0);
                }
            }
            (deal::PLEASE, Some(k), _) => self.please(k, v.clamp(-100.0, 100.0)),
            (deal::PEACE, Some(_), _) => self.call_off(),
            (deal::PROVOKE, Some(k), _) => {
                if self.drake_of(k).is_some_and(|f| f.1.ghost.is_none()) {
                    self.provoke(k);
                }
            }
            (deal::SPAR, Some(k), _) => {
                if let Some((i, _)) = self.drake_of(k).filter(|f| f.1.ghost.is_none() && !f.1.c.dead) {
                    self.spar(i);
                }
            }
            _ => {}
        }
    }
    /// What a double may say. It has no purse, and nothing it does is worth anything to itself.
    pub(in crate::play) fn may_be_told(m: &Say) -> bool {
        match m {
            Say::Set { key, .. } | Say::Add { key, .. } => wire::world::number(key) && (wire::world::free(key) || wire::world::seen(key)),
            Say::Deed { .. } | Say::Save { .. } | Say::Word { .. } | Say::Open { .. } | Say::Camp { .. } | Say::Move { .. } | Say::Card { .. } | Say::Bury { .. } | Say::Claim { .. } | Say::Chat { .. } | Say::Voice { .. } => false,
            _ => true,
        }
    }
}

/// What the stage is asked to do.
pub enum Cue {
    /// Somebody has come into the world: their number, their hero, and all the world remembers.
    Enter { id: u32, hero: String, welcome: Box<Welcome>, arrival: Box<Arrival>, ear: std::sync::mpsc::Receiver<Result<Hear, String>> },
    Leave { id: u32 },
}
/// What comes from there.
pub enum News {
    Say(u32, Say),
    /// Something went wrong in somebody's world, and it is gone.
    Fell(u32),
    /// A line for the log.
    Note(String),
}
/// Everybody's doubles, in one thread. Runs until nobody can ask it for anything any more.
pub fn stage(cues: std::sync::mpsc::Receiver<Cue>, tell: impl Fn(News) + Send + Sync + Clone + 'static) {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    ink::gl::blind();
    let began = Instant::now();
    let fonts = crate::ui::fonts();
    let mould = World::new(&fonts[2], &fonts[0], &mut |_| {});
    let assets = Rc::new(assets::Assets::new());
    tell(News::Note(format!("The world is ready after {:.1} s, and everybody in it is moved from here", began.elapsed().as_secs_f32())));
    let mut all: BTreeMap<u32, Play> = BTreeMap::new();
    let step = std::time::Duration::from_secs_f32(STEP);
    let mut next = Instant::now() + step;
    let (mut spent, mut worst, mut turns, mut since) = (0.0f32, 0.0f32, 0u32, Instant::now());
    loop {
        // with nobody there, there is nothing to do but wait
        let cue = if all.is_empty() { cues.recv().map_err(|_| ()).map(Some) } else {
            match cues.recv_timeout(next.saturating_duration_since(Instant::now())) {
                Ok(c) => Ok(Some(c)),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Ok(None),
                Err(_) => Err(()),
            }
        };
        match cue {
            Err(()) => return,
            Ok(Some(Cue::Leave { id })) => drop(all.remove(&id)),
            Ok(Some(Cue::Enter { id, hero, welcome, arrival, ear })) => {
                let (say, me) = (tell.clone(), id | DOUBLE);
                let made = catch_unwind(AssertUnwindSafe(|| {
                    let s = arrival.hero(&hero);
                    let mut p = Play::new(s, mould.again(), assets.clone());
                    let mut n = Online::new(Link::beside(move |m| say(News::Say(me, m)), ear), &welcome, &arrival);
                    (n.me, n.double) = (me, Some(id));
                    p.connect(n);
                    p.stand_in();
                    // the first word tells the server that somebody is here
                    p.outbox.push(Say::Ping { t: 0 });
                    p
                }));
                match made {
                    Ok(p) => drop(all.insert(id, p)),
                    Err(_) => tell(News::Fell(id | DOUBLE)),
                }
                if all.len() == 1 {
                    next = Instant::now();
                }
            }
            Ok(None) => {}
        }
        let now = Instant::now();
        if now < next {
            continue;
        }
        // a computer that cannot keep up lets time go slower rather than taking great leaps
        let dt = ((now - next).as_secs_f32() + STEP).min(0.1);
        let ids: Vec<u32> = all.keys().copied().collect();
        for id in ids {
            let Some(p) = all.get_mut(&id) else { continue };
            let over = p.net.as_ref().is_none_or(|n| n.link.over.is_some());
            if over || catch_unwind(AssertUnwindSafe(|| p.double(dt))).is_err() {
                // what is left of it may be in any state: better not to touch it
                if let Some(p) = all.remove(&id) {
                    let _ = catch_unwind(AssertUnwindSafe(|| drop(p)));
                }
                if !over {
                    tell(News::Fell(id | DOUBLE));
                }
            }
        }
        let took = now.elapsed().as_secs_f32();
        (spent, worst, turns) = (spent + took, worst.max(took), turns + 1);
        if since.elapsed().as_secs() >= 60 && !all.is_empty() {
            let l: Vec<String> = all.values().map(|p| p.bearings()).collect();
            tell(News::Note(format!("{} worlds, {:.1} ms a moment, the worst {:.1}: {}", all.len(), spent * 1000.0 / turns.max(1) as f32, worst * 1000.0, l.join("; "))));
            (spent, worst, turns, since) = (0.0, 0.0, 0, Instant::now());
        }
        next = (next + step).max(now);
    }
}
