//! What people do all day. Everybody wants something: company, goods, a rest, or something to look at. It grows until they
//! go and see to it, and how fast depends on who they are. They stand in line at a counter, gather in rings and take turns
//! to talk, warm their hands, work with pauses, look at whoever speaks, and go on when they are done.

use super::folk::*;
use super::minds::*;
use super::people::*;
use super::steps::Go;
use super::*;
use crate::tunes::{now, Kind as Tone};
use crate::actors::{anim::Clip, clips::*, face, gestures::*};

const FIRESIDE: [&str; 6] = ["Move over. Toes first.", "Who put a wet log on?", "I could stay here until spring.", "It is not cold. I am just being polite to the fire.", "Do not poke it. It knows what it is doing.", "One more minute. I said that an hour ago."];
const QUEUE: [&str; 6] = ["Is this the queue, or are we all lost?", "I was here first. In spirit.", "He is paying in turnips. This will take a while.", "I only need one thing.", "They always open the other counter when I leave.", "No pushing. We are not geese."];
const TUNE: [&str; 5] = ["Play the one about the goose!", "My foot is tapping. I did not ask it to.", "Again! From the sad part!", "He knows four songs. This is the good one.", "I cried a little. It was the dust."];
const BYE: [&str; 8] = ["Well. The soup will not burn itself.", "Same time tomorrow?", "Give my best to the cat.", "I should go. I was on my way somewhere, I think.", "Mind how you go.", "Right. Turnips.", "We should do this more often. Or less.", "If anyone asks, I was working."];
const BUY: [&str; 9] = ["The usual, please.", "How much? For THAT?", "Do you have it in brown?", "My husband sent me. I do not know what it is called.", "Is it fresh? Is it supposed to move?", "I will take two. No. One. No. Two.", "It is a gift. For somebody I do not like.", "Can I pay on Thursday?", "The last one broke. I may have thrown it."];
const SELL: [&str; 7] = ["Coming right up.", "For you? Same price as everyone.", "Mind the wet floor.", "You said that last week.", "No refunds. Not after last time.", "Finest in Eldoria. I checked.", "Next!"];
const NEW: [&str; 5] = ["Anyway. Have you heard?", "Changing the subject.", "That reminds me of nothing at all.", "Speaking of which.", "Never mind that."];

/// Company, goods, rest, wonder and warmth.
const COMPANY: usize = 0;
const GOODS: usize = 1;
const REST: usize = 2;
const WONDER: usize = 3;
const WARMTH: usize = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Aim {
    /// A counter, and the keeper behind it.
    Shop(u32),
    Sight,
    Tune,
    Fire,
    /// Through a door, for a while.
    Home,
    Square,
    /// Something that has to be seen to in the grass.
    Chore,
    /// A few steps to somewhere else.
    Step,
}
/// Something somebody has set their mind on.
#[derive(Clone)]
pub(super) struct Plan {
    pub aim: Aim,
    pub at: Vec3,
    pub face: Vec3,
    /// How long until they give up getting there, and then how long until they are done.
    t: f32,
    stay: f32,
    pub here: bool,
    /// When they joined the queue.
    since: f32,
    said: u8,
    front: f32,
}
impl Plan {
    fn new(aim: Aim, at: Vec3, face: Vec3, stay: f32) -> Plan {
        Plan { aim, at, face, t: 75.0, stay, here: false, since: f32::MAX, said: 0, front: 0.0 }
    }
}
/// How somebody spends the day.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Kind {
    /// Goes about the streets.
    Walker,
    /// Has a place, a craft or a chair.
    Rooted,
    /// Lives here and does as they like.
    Loose,
}
/// What a craft asks of the hands.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Trade {
    Hands,
    Music,
    Seat,
    /// Sits, and raises a mug now and then.
    Merry,
    /// Cheers for those in the ring.
    Crowd,
    #[default]
    None,
}
#[derive(Default)]
pub struct Life {
    trade: Trade,
    /// Which way they face at their place.
    pub(super) front: f32,
    wants: [f32; 5],
    pub(super) plan: Option<Plan>,
    /// The conversation they are in.
    pub(super) talk: Option<u32>,
    /// Whom they walk beside, for how much longer, and on which side.
    pal: Option<(u32, f32, f32)>,
    /// The street corner they are on their way to.
    bound: usize,
    /// At work, and how long until that changes.
    working: bool,
    shift: f32,
    beat: f32,
    /// How long the hero has had their attention. Below zero they have had enough for now.
    heeds: f32,
    /// Where the eyes wander when there is nothing to look at: aside, down, and for how long.
    glance: (f32, f32, f32),
    /// Which way they stand.
    pub(super) facing: f32,
    /// Until the next small gesture, the next thought and the next greeting.
    idle: f32,
    ponder: f32,
    greet: f32,
    /// When to stop something that would go on by itself.
    until: f32,
    /// How many errands in a row led nowhere.
    tries: u32,
}
impl Life {
    pub(super) fn new(d: &F, bench: bool, m: &Mind, r: &mut Rng, yaw: f32) -> Life {
        let mut l = Life { trade: trade(d, bench), front: yaw, facing: yaw, shift: r.range(0.0, 8.0), idle: r.range(0.5, 7.0), ponder: r.range(1.0, 9.0), greet: r.range(0.0, 9.0), bound: usize::MAX, working: r.f() < 0.7, ..Default::default() };
        for w in &mut l.wants {
            *w = r.f() * 0.9;
        }
        l.wants[COMPANY] += m.warm * 0.3;
        l
    }
}
/// Two to four people who stand in a ring and talk.
pub struct Talk {
    id: u32,
    at: Vec3,
    /// Who, and where in the ring.
    who: Vec<(u32, f32)>,
    r: f32,
    /// Somebody who does not leave their post for it.
    host: Option<u32>,
    pub(super) speaker: u32,
    turn: f32,
    left: f32,
    said: u32,
    topic: usize,
    view: f32,
    wait: f32,
    react: f32,
}
const BREAK: &[&Clip] = &[&LOOK, &STRETCH, &INSPECT, &THINK, &LOOK];
const SHIVER: &[&Clip] = &[&LOOK, &STRETCH, &THINK, &INSPECT, &WARM];
const RING: [f32; 5] = [0.78, 0.78, 0.78, 0.94, 1.1];

/// A craft needs something to work at, a mug a chair, and applause something to clap for. Whoever has none of it has the
/// day off, and does as they like.
fn trade(d: &F, bench: bool) -> Trade {
    match d.job {
        "wipe" | "write" if bench || d.keeper => Trade::Hands,
        "stir" | "smith" => Trade::Hands,
        "lute" => Trade::Music,
        "sitchair" => Trade::Seat,
        "toast" if d.sit => Trade::Merry,
        "clapping" | "cheer" if d.sit => Trade::Crowd,
        _ => Trade::None,
    }
}
/// What somebody who makes music plays on.
fn instrument(d: &F) -> Tone {
    match d.name {
        "Harpist" => Tone::Harp,
        "Drummer" => Tone::Drum,
        "Star Reader" => Tone::Flute,
        _ => Tone::Lute,
    }
}
/// The places people in Khazrun and in the outlaws' camp go between.
fn haunts(f: &Folk) -> &'static [(f32, f32)] {
    if f.hollow {
        &[(-436., 107.), (-433., 115.), (-426., 115.), (-424., 109.), (-428., 104.), (-435., 104.)]
    } else if f.realm == "dwarf" {
        &[(-1582., 1587.), (-1586., 1577.), (-1586., 1562.), (-1576., 1551.), (-1563., 1551.), (-1554., 1562.), (-1554., 1577.), (-1558., 1587.), (-1570., 1582.)]
    } else {
        &[]
    }
}
/// The next corner on the shortest way along the streets.
fn hop(net: &Net, from: usize, to: usize) -> usize {
    let n = net.at;
    let mut far = vec![usize::MAX; n.len()];
    let mut l = std::collections::VecDeque::from([to]);
    far[to] = 0;
    while let Some(k) = l.pop_front() {
        for j in n[k].3 {
            if far[*j] == usize::MAX {
                far[*j] = far[k] + 1;
                l.push_back(*j);
            }
        }
    }
    n[from].3.iter().copied().min_by_key(|j| far[*j]).unwrap_or(from)
}
/// Gestures that go well with walking.
fn on_the_go(c: &'static Clip) -> bool {
    [&NOD, &WAVE, &TALK1, &TALK2, &LOOK, &LAUGH, &POINT, &SHRUG, &HURT].iter().any(|k| std::ptr::eq(*k, c))
}

impl Folk {
    pub(super) fn kind(&self) -> Kind {
        let d = self.d;
        if !d.walk.is_empty() {
            Kind::Walker
        } else if d.keeper || d.sit || self.life.trade != Trade::None || d.y != 0.0 || !d.ruler.is_empty() {
            Kind::Rooted
        } else {
            Kind::Loose
        }
    }
    /// How far from home they go of their own accord.
    fn reach(&self) -> f32 {
        if self.role != Role::Guard && (self.hollow || self.realm == "dwarf") {
            32.0
        } else if self.d.named || !self.d.court.is_empty() || indoors(self.c.home.x, self.c.home.z).is_some() {
            // those who are asked for have to be where people look for them
            3.2
        } else {
            26.0
        }
    }
    /// May leave the workbench for a while.
    fn breaks(&self) -> bool {
        let d = self.d;
        !d.keeper && !d.always && !d.sit && !d.named && d.court.is_empty() && d.y == 0.0 && self.life.trade == Trade::Hands && self.role == Role::Plain && self.life.tries < 3 && indoors(self.c.home.x, self.c.home.z).is_none()
    }
    /// Goes home when it is late.
    pub(super) fn sleeps(&self) -> bool {
        match self.kind() {
            Kind::Walker => true,
            Kind::Loose => self.reach() > 20.0 && self.realm != "dwarf" && !self.hollow,
            Kind::Rooted => self.breaks(),
        }
    }
    /// What their hands do over and over, which nobody has to be told of.
    pub fn craft(&self) -> Option<&'static Clip> {
        match self.life.trade {
            Trade::Hands => job(self.d.job),
            Trade::Music => Some(match instrument(self.d) {
                Tone::Harp => &HARPING,
                Tone::Flute => &PIPING,
                Tone::Drum => &DRUMMING,
                Tone::Lute => &STRUM,
            }),
            Trade::Seat | Trade::Merry => Some(&SITCHAIR),
            _ => None,
        }
    }
    /// What they hold in the right hand, or play on.
    pub(super) fn prop(&self) -> &'static str {
        if !self.carries.is_empty() {
            return self.carries;
        }
        match (self.life.trade, self.d.job) {
            // spread out on the table, or hanging from the hand
            (Trade::Hands, "wipe") => if self.anim().is_some_and(|a| a.playing(&SCRUB) && a.since() > 0.4) { "hand.cloth" } else { "hand.rag" },
            (Trade::Hands, "write") => "hand.pen",
            (Trade::Hands, "stir") => "hand.ladle",
            (Trade::Hands, "smith") => "hand.hammer",
            (Trade::Music, _) => match instrument(self.d) {
                Tone::Harp => "hand.harp",
                Tone::Flute => "hand.flute",
                Tone::Drum => "hand.drum",
                Tone::Lute => "hand.lute",
            },
            (Trade::Merry, _) if self.anim().is_some_and(|a| a.playing(&SUP) && a.t > 0.25 && a.t < 3.1) => "mug",
            _ => "",
        }
    }
    fn anim(&self) -> Option<&crate::actors::anim::Anim> {
        if let Form::Person(p) = &self.form { Some(&p.anim) } else { None }
    }
    /// A gesture, if the hands are free.
    fn gesture(&mut self, c: &'static Clip) -> bool {
        if !self.still() {
            return false;
        }
        self.play(c, 1.0);
        self.life.until = 0.0;
        true
    }
    /// Everything they meant to do.
    pub(super) fn drop_all(&mut self) {
        (self.life.plan, self.life.pal, self.porch) = (None, None, None);
        self.life.talk = None;
    }
    pub(super) fn corner(&self) -> usize {
        let (n, p) = (NETS[self.net].at, self.c.pos);
        (0..n.len()).min_by(|a, b| (n[*a].1 - p.x).hypot(n[*a].2 - p.z).total_cmp(&(n[*b].1 - p.x).hypot(n[*b].2 - p.z))).unwrap_or(0)
    }
    /// Where they are put when they cannot get out of somewhere.
    pub(super) fn route_start(&mut self) -> Vec3 {
        if self.kind() != Kind::Walker {
            return self.c.home;
        }
        let k = self.corner();
        (self.at, self.next) = (k, k);
        let n = NETS[self.net].at[k];
        v3(n.1, self.c.pos.y, n.2)
    }
    /// What they are up to, in a word, for those who are not bound to a place.
    pub(super) fn errand_name(&self) -> Option<&'static str> {
        if self.role == Role::Guard || self.kind() == Kind::Rooted && !self.breaks() {
            return None;
        }
        Some(if self.hidden() { "indoors" } else if self.life.talk.is_some() { "company" } else if self.life.pal.is_some() { "a walk together" } else if let Some(p) = &self.life.plan {
            match (p.here, p.aim) {
                (false, Aim::Step) => "a few steps",
                (false, _) => "an errand",
                (_, Aim::Shop(_)) => "a counter",
                (_, Aim::Sight | Aim::Tune) => "a sight",
                (_, Aim::Chore) => "a chore",
                (_, Aim::Fire) => "a fire",
                (_, Aim::Home) => "a door",
                _ => "standing about",
            }
        } else if self.steps.v > 0.2 { "walking" } else { match self.kind() { Kind::Rooted => "work", _ => "standing about" } })
    }
    /// Free to do something else, or doing something that can wait.
    fn at_leisure(&self) -> bool {
        self.role == Role::Plain && self.state == Calm::Calm && self.c.active && !self.c.dead && !self.hidden() && self.ghost.is_none() && self.foe == Who::None && self.porch.is_none() && !self.heed && self.life.talk.is_none() && self.life.pal.is_none()
            && self.life.plan.as_ref().is_none_or(|p| p.here && matches!(p.aim, Aim::Square | Aim::Sight | Aim::Fire | Aim::Step))
            && match self.kind() {
                Kind::Rooted => self.breaks() && (self.c.home - self.c.pos).flat() < 0.8,
                _ => true,
            }
    }
}

impl Play {
    /// Close enough to the hero for words to be heard.
    fn in_earshot(&self, p: Vec3) -> bool {
        (p - self.men[0].pos).flat() < 26.0
    }
    fn occupied(&self, me: u32, q: Vec3) -> bool {
        self.folk.iter().any(|o| o.c.id != me && !o.c.dead && !o.hidden() && ((o.c.pos - q).flat() < 0.9 && o.vel.flat() < 0.3 || o.life.plan.as_ref().is_some_and(|p| (p.at - q).flat() < 0.9))) || self.men.iter().any(|m| m.alive && (m.pos - q).flat() < 0.9)
            || self.talks.iter().any(|t| !t.who.iter().any(|w| w.0 == me) && (t.at - q).flat() < t.r + 0.7)
    }
    /// There is room to stand here, on the same floor and under the same roof or none.
    fn stands(&self, me: &Folk, q: Vec3) -> bool {
        !self.w.solids.blocked(q.x, q.z, 0.42) && indoors(q.x, q.z).is_some() == indoors(me.c.home.x, me.c.home.z).is_some() && (q.x > DEPTH || self.height(q.x, q.z) > WATER) && (self.height(q.x, q.z) - me.c.pos.y + me.d.y).abs() < 3.0
    }
    /// A place in a ring around something.
    fn around(&mut self, i: usize, at: Vec3, r: f32, mid: f32, wide: f32) -> Option<Vec3> {
        for _ in 0..9 {
            let q = at + Vec3::heading(mid + (self.rng.f() * 2.0 - 1.0) * wide) * (r + self.rng.f() * 0.6);
            if self.stands(&self.folk[i], q) && !self.occupied(self.folk[i].c.id, q) {
                return Some(v3(q.x, self.height(q.x, q.z), q.z));
            }
        }
        None
    }
    fn within(&self, i: usize, q: Vec3) -> bool {
        let f = &self.folk[i];
        if f.kind() == Kind::Walker { (q - f.c.pos).flat() < 52.0 } else { (q - f.c.home).flat() < f.reach() }
    }

    // ---------- what to do next ----------
    /// The wants grow. Who they are decides which of them grows fastest.
    fn want(&mut self, i: usize, dt: f32) {
        let (cold, late, wet) = (self.sky.cold, self.night, self.sky.rain > 0.3);
        let f = &mut self.folk[i];
        let m = &f.mind;
        let near = |a: f32, b: f32, k: f32| 1.0 / lerp(a, b, k);
        let rates = [near(150.0, 45.0, m.warm), near(300.0, 110.0, m.greed), near(420.0, 170.0, (m.age as f32 / 90.0).min(1.0)) * (1.0 + late), near(240.0, 90.0, (m.wit + m.open) * 0.5), if cold > 0.3 || late > 0.3 { near(400.0, 90.0, cold.max(late * 0.8)) } else { 0.0 }];
        for (w, r) in f.life.wants.iter_mut().zip(rates) {
            *w = (*w + r * dt * if wet { 0.4 } else { 1.0 }).min(1.4);
        }
    }
    /// Sees to what is missing most. Says whether there was anything to be done about it.
    fn think(&mut self, i: usize) -> bool {
        let w = self.folk[i].life.wants;
        let mut l = [COMPANY, GOODS, REST, WONDER, WARMTH];
        l.sort_by(|a, b| w[*b].total_cmp(&w[*a]));
        for k in l {
            if w[k] < 0.62 {
                break;
            }
            let found = match k {
                COMPANY => self.gather(i),
                GOODS => self.shops(i),
                REST => self.rests(i),
                WONDER => self.wonders(i),
                _ => self.warms(i),
            };
            if found {
                return true;
            }
            // nothing of the kind about: they think of something else for a while
            self.folk[i].life.wants[k] = 0.35;
        }
        false
    }
    fn sets_out(&mut self, i: usize, p: Plan) -> bool {
        let f = &mut self.folk[i];
        f.life.plan = Some(p);
        f.pause = 0.0;
        if !f.still() {
            f.stop();
        }
        true
    }
    /// Where the customers of somebody stand: the first in front of the counter, and the others behind.
    fn front(&self, at: Vec3, yaw: f32) -> f32 {
        let d = Vec3::heading(yaw);
        let shut = |k: f32| self.w.solids.blocked(at.x + d.x * k, at.z + d.z * k, 0.36);
        let l: Vec<f32> = (2..20).map(|k| k as f32 * 0.25).collect();
        // whatever they stand behind comes first
        let from = l.iter().rev().find(|k| **k < 3.4 && shut(**k)).map_or(1.5, |k| k + 0.2);
        l.iter().copied().find(|k| *k >= from && !shut(*k)).unwrap_or(4.0).max(1.4)
    }
    fn queue_spot(&self, at: Vec3, yaw: f32, front: f32, n: usize) -> Vec3 {
        let first = at + Vec3::heading(yaw) * front;
        if n == 0 {
            return first;
        }
        for a in [0.0, 0.4, -0.4, 0.8, -0.8, 1.2, -1.2] {
            let q = first + Vec3::heading(yaw + a) * (n as f32 * 1.15);
            if !self.w.solids.blocked(q.x, q.z, 0.4) {
                return q;
            }
        }
        first + Vec3::heading(yaw) * (n as f32 * 1.15)
    }
    fn shops(&mut self, i: usize) -> bool {
        let l: Vec<(u32, Vec3, f32)> = self.folk.iter().filter(|k| k.d.keeper && k.c.active && !k.c.dead && !k.hidden() && !k.d.shop.is_empty() && !matches!(k.d.shop, "steward" | "master" | "arena" | "trainer" | "lessons" | "reception" | "stable" | "lodge" | "broker"))
            .filter(|k| self.within(i, k.c.home) && (k.c.pos - k.c.home).flat() < 0.8)
            .filter(|k| self.folk.iter().filter(|o| o.life.plan.as_ref().is_some_and(|q| q.aim == Aim::Shop(k.c.id))).count() < 3).map(|k| (k.c.id, k.c.home, k.life.front)).collect();
        if l.is_empty() {
            return false;
        }
        let (id, at, yaw) = l[self.rng.below(l.len())];
        let front = self.front(at, yaw);
        let stay = self.rng.range(6.0, 11.0);
        let q = self.queue_spot(at, yaw, front, 0);
        self.sets_out(i, Plan { front, ..Plan::new(Aim::Shop(id), q, at, stay) })
    }
    fn wonders(&mut self, i: usize) -> bool {
        let mut l: Vec<(Aim, Vec3, f32, f32, f32)> = Vec::new();
        for b in self.w.built.basins.iter().filter(|b| self.within(i, b.pos)) {
            l.push((Aim::Sight, b.pos, b.r + 0.7, 0.0, PI));
        }
        for o in self.folk.iter().filter(|o| o.life.trade == Trade::Music && o.c.active && !o.c.dead && self.within(i, o.c.pos)) {
            // whoever plays draws more than water that falls
            for _ in 0..2 {
                l.push((Aim::Tune, o.c.pos, 2.3, o.life.front, 1.1));
            }
        }
        for h in haunts(&self.folk[i]) {
            l.push((Aim::Square, v3(h.0, 0., h.1), 0.3, 0.0, PI));
        }
        // or what somebody else makes
        for o in self.folk.iter().filter(|o| matches!(o.d.job, "smith" | "stir") && o.c.active && !o.c.dead && self.within(i, o.c.pos)) {
            l.push((Aim::Sight, o.c.pos, 2.6, o.life.front, 0.9));
        }
        // out in the country there is always something to see to
        let f = &self.folk[i];
        if f.kind() == Kind::Loose && f.reach() > 20.0 && city_at(f.c.home.x, f.c.home.z, 8.0).is_none() && !f.hollow && f.realm != "dwarf" {
            for _ in 0..2 {
                l.push((Aim::Chore, f.c.home, 9.0 + (self.time * 0.7).sin().abs() * 11.0, 0.0, PI));
            }
        }
        if l.is_empty() {
            return self.squares(i);
        }
        let (aim, at, r, mid, wide) = l[self.rng.below(l.len())];
        let stay = self.rng.range(9.0, 24.0);
        self.around(i, at, r, mid, wide).is_some_and(|q| self.sets_out(i, Plan::new(aim, q, at, stay)))
    }
    fn warms(&mut self, i: usize) -> bool {
        let p = self.folk[i].c.pos;
        let l: Vec<(Vec3, f32)> = self.w.built.fires.iter().filter(|f| !f.hearth && f.camp.is_empty() && self.within(i, f.pos)).map(|f| (f.pos, f.size)).collect();
        let Some((at, size)) = l.into_iter().min_by(|a, b| (a.0 - p).flat().total_cmp(&(b.0 - p).flat())) else { return false };
        let stay = self.rng.range(15.0, 45.0);
        self.around(i, at, size.max(0.4) + 0.95, 0.0, PI).is_some_and(|q| self.sets_out(i, Plan::new(Aim::Fire, q, at, stay)))
    }
    fn rests(&mut self, i: usize) -> bool {
        let f = &self.folk[i];
        if f.sleeps() && self.rng.f() < 0.6 {
            if let Some(q) = self.refuge(i, None, 45.0).filter(|q| self.within(i, *q)) {
                let stay = self.rng.range(15.0, 50.0);
                return self.sets_out(i, Plan::new(Aim::Home, q, q, stay));
            }
        }
        if (self.night > 0.3 || self.sky.cold > 0.4) && self.warms(i) {
            return true;
        }
        self.squares(i)
    }
    /// The middle of the town, where one meets people.
    fn squares(&mut self, i: usize) -> bool {
        let (p, realm) = (self.folk[i].c.pos, self.folk[i].realm);
        let mid = SEATS.iter().find(|c| (c.x as f32 - p.x).hypot(c.z as f32 - p.z) < c.r as f32 + 10.0).map(|c| (v3(c.x as f32, p.y, c.z as f32), c.core as f32 * 0.7)).or((realm == "empire" && in_city(p.x, p.z, 0.0)).then_some((v3(0., p.y, 10.), 6.5)))
            .or(self.w.built.fires.iter().find(|f| f.village && self.within(i, f.pos)).map(|f| (f.pos, 4.5)));
        let Some((c, r)) = mid.filter(|m| self.within(i, m.0)) else { return false };
        let stay = self.rng.range(9.0, 22.0);
        self.around(i, c, r, 0.0, PI).is_some_and(|q| self.sets_out(i, Plan::new(Aim::Square, q, c, stay)))
    }

    // ---------- company ----------
    /// Finds somebody to talk to, or a ring with room for one more.
    fn gather(&mut self, i: usize) -> bool {
        let f = &self.folk[i];
        if !f.at_leisure() && f.life.plan.is_some() {
            return false;
        }
        let (p, id, far) = (f.c.pos, f.c.id, if f.reach() < 10.0 { 6.0 } else { 13.0 });
        if self.sky.rain > 0.4 && indoors(p.x, p.z).is_none() {
            return false;
        }
        // one more in the ring
        if let Some(k) = (0..self.talks.len()).find(|k| {
            let t = &self.talks[*k];
            t.who.len() < 4 && t.left > 7.0 && (t.at - p).flat() < far && self.within(i, t.at) && (t.at.y - p.y).abs() < 1.5
        }) {
            if self.ring(k, Some(id)) {
                let n = self.talks[k].id;
                let f = &mut self.folk[i];
                (f.life.talk, f.life.plan) = (Some(n), None);
                return true;
            }
        }
        let j = (0..self.folk.len()).filter(|j| *j != i && self.folk[*j].at_leisure() && self.folk[*j].life.wants[COMPANY] > 0.3).map(|j| (j, (self.folk[j].c.pos - p).flat())).filter(|(j, d)| *d < far && (self.folk[*j].c.pos.y - p.y).abs() < 1.5 && self.w.ways.clear(&self.w.solids, p, self.folk[*j].c.pos, true)).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0);
        let Some(j) = j else { return false };
        // whoever has work to do is visited, otherwise they meet half way, and not in the middle of the street
        let (a, b) = (&self.folk[i], &self.folk[j]);
        let host = [a, b].into_iter().find(|f| f.kind() == Kind::Rooted);
        let (q, y) = (b.c.pos, (b.c.pos - p).yaw());
        let (host_id, host_at) = (host.map(|h| h.c.id), host.map(|h| h.c.pos));
        let tries: Vec<Vec3> = if let Some(h) = host {
            [0.0f32, 0.7, -0.7, 1.4, -1.4].iter().map(|k| h.c.pos + Vec3::heading(h.life.front + k) * RING[2]).collect()
        } else {
            let still = b.vel.flat() < 0.3 && b.life.plan.is_some();
            let mid = if still { q + (p - q).norm() * RING[2] } else { (p + q) * 0.5 };
            let side = Vec3::heading(y - PI * 0.5);
            [0.0f32, 1.4, -1.4, 2.4, -2.4].iter().map(|k| mid + side * *k).collect()
        };
        let n = self.fresh();
        for at in tries {
            if !self.within(i, at) || !self.within(j, at) || self.talks.iter().any(|t| (t.at - at).flat() < 3.0) {
                continue;
            }
            let (ia, ib) = (self.folk[i].c.id, self.folk[j].c.id);
            let at = v3(at.x, self.height(at.x, at.z), at.z);
            let ang = |q: Vec3| (q - at).yaw();
            let left = self.rng.range(14.0, 38.0);
            let first = if self.rng.f() < 0.5 { ia } else { ib };
            let a = ang(host_at.unwrap_or(p));
            let (one, two) = if host_id == Some(ib) { (ib, ia) } else { (ia, ib) };
            self.talks.push(Talk { id: n, at, who: vec![(one, a), (two, a + PI)], r: RING[2], host: host_id, speaker: first, turn: 0.4, left, said: 0, topic: 0, view: 0.0, wait: 0.0, react: 1.5 });
            let k = self.talks.len() - 1;
            if !self.ring(k, None) {
                self.talks.pop();
                continue;
            }
            for f in [i, j] {
                let f = &mut self.folk[f];
                (f.life.talk, f.life.plan) = (Some(n), None);
                f.pause = 0.0;
            }
            return true;
        }
        false
    }
    fn chair(t: &Talk, a: f32, r: f32) -> Vec3 {
        t.at + Vec3::heading(a) * r
    }
    /// Spreads those who talk evenly round the ring, with one more if somebody comes. Says whether there is room.
    fn ring(&mut self, k: usize, more: Option<u32>) -> bool {
        let t = &self.talks[k];
        let mut l = t.who.clone();
        if let Some(id) = more {
            let Some(f) = self.folk.iter().find(|f| f.c.id == id) else { return false };
            l.push((id, (f.c.pos - t.at).yaw()));
        }
        // the one who cannot move, or else the first, keeps their place. The others stand in the order they came from
        let fixed = t.host.and_then(|h| l.iter().position(|w| w.0 == h)).unwrap_or(0);
        let base = l[fixed].1;
        l.swap(0, fixed);
        l[1..].sort_by(|a, b| (a.1 - base).rem_euclid(TAU).total_cmp(&(b.1 - base).rem_euclid(TAU)));
        let (n, r) = (l.len(), RING[l.len().min(4)]);
        let turns: &[f32] = if t.host.is_some() || t.said > 0 { &[0.0] } else { &[0.0, 0.5, -0.5, 1.0, -1.0, 1.57] };
        for a in turns {
            for (m, w) in l.iter_mut().enumerate() {
                w.1 = base + a + m as f32 * TAU / n as f32;
            }
            let ok = l.iter().enumerate().all(|(m, w)| {
                let q = Self::chair(t, w.1, r);
                m == 0 && t.host.is_some() || !self.w.solids.blocked(q.x, q.z, 0.32)
            });
            if ok {
                let t = &mut self.talks[k];
                (t.who, t.r) = (l, r);
                return true;
            }
        }
        false
    }
    /// One moment in every conversation.
    pub(super) fn talks_update(&mut self, dt: f32) {
        let mut k = 0;
        while k < self.talks.len() {
            let id = self.talks[k].id;
            let folk = &self.folk;
            let was = self.talks[k].who.len();
            let who = |w: u32| folk.iter().position(|f| f.c.id == w);
            let mut l = self.talks[k].who.clone();
            l.retain(|w| who(w.0).is_some_and(|i| {
                let f = &folk[i];
                f.life.talk == Some(id) && f.state == Calm::Calm && !f.c.dead && !f.hidden() && f.ghost.is_none() && f.porch.is_none() && f.c.active
            }));
            self.talks[k].who = l;
            let n = self.talks[k].who.len();
            if n < was && n >= 2 {
                self.ring(k, None);
            }
            let mut over = n < 2;
            if !over {
                over = self.talk_moment(k, dt);
            }
            if over {
                let t = self.talks.remove(k);
                for f in self.folk.iter_mut().filter(|f| f.life.talk == Some(t.id)) {
                    f.life.talk = None;
                    f.life.ponder = 8.0;
                    f.life.facing = f.c.yaw;
                    f.pause = 0.3 + (f.c.id as f32 * 1.9).sin().abs() * 1.4;
                    (f.at, f.next) = { let k = f.corner(); (k, k) };
                }
                continue;
            }
            k += 1;
        }
    }
    fn talk_moment(&mut self, k: usize, dt: f32) -> bool {
        let t = &self.talks[k];
        let l: Vec<(usize, Vec3)> = t.who.iter().filter_map(|w| Some((self.folk.iter().position(|f| f.c.id == w.0)?, if Some(w.0) == t.host { self.folk.iter().find(|f| f.c.id == w.0)?.c.home } else { Self::chair(t, w.1, t.r) }))).collect();
        let there: Vec<usize> = l.iter().filter(|(i, q)| (self.folk[*i].c.pos - *q).flat() < 0.75).map(|q| q.0).collect();
        let t = &mut self.talks[k];
        if there.len() < 2 {
            // they are still on their way to each other
            t.wait += dt;
            return t.wait > 16.0;
        }
        t.wait = 0.0;
        t.left -= dt;
        t.turn -= dt;
        t.react -= dt;
        let (at, speaker) = (t.at, t.speaker);
        if t.turn < 0.0 {
            if t.left < 0.0 {
                self.part(k, &there);
                return true;
            }
            let others: Vec<usize> = there.iter().copied().filter(|i| self.folk[*i].c.id != speaker).collect();
            let i = if self.talks[k].said == 0 { there.iter().copied().find(|i| self.folk[*i].c.id == speaker).unwrap_or(there[0]) } else if others.is_empty() { there[0] } else { others[self.rng.below(others.len())] };
            self.speaks(k, i);
        } else if t.react < 0.0 {
            // the others nod, laugh, or think about it
            t.react = 1.6 + (self.time * 3.1).sin().abs() * 2.6;
            let close = self.talks[k].view;
            let l: Vec<usize> = there.into_iter().filter(|i| self.folk[*i].c.id != speaker).collect();
            if !l.is_empty() {
                let i = l[self.rng.below(l.len())];
                let agree = self.folk[i].mind.views[self.talks[k].topic] * close;
                let r = self.rng.f();
                let c: &'static Clip = if agree < -0.08 { if r < 0.5 { &SHRUG } else { &THINK } } else if r < 0.55 { &NOD } else if r < 0.75 { &LAUGH } else { &THINK };
                let glad = std::ptr::eq(c, &LAUGH);
                if self.folk[i].gesture(c) && glad && self.in_earshot(at) {
                    self.folk[i].express(face::GLAD, 1.6);
                }
            }
        }
        false
    }
    /// Somebody's turn.
    fn speaks(&mut self, k: usize, i: usize) {
        let near = self.in_earshot(self.folk[i].c.pos);
        let r = [self.rng.f(), self.rng.f(), self.rng.range(3.4, 5.0)];
        let (said, topic, view) = (self.talks[k].said, self.talks[k].topic, self.talks[k].view);
        let m = &self.folk[i].mind;
        // the first says what they think of something they care about, the others answer, and after a while it is something else
        let fresh = said == 0 || said % 4 == 3 && r[0] < 0.7;
        let (topic, text, mood) = if fresh {
            let l: Vec<usize> = (0..m.views.len()).filter(|t| m.views[*t].abs() > 0.25 && *t != topic).collect();
            let t = if l.is_empty() { super::minds::topic("weather") } else { l[self.rng.below(l.len())] };
            let m = &self.folk[i].mind;
            let text = if said > 0 && r[1] < 0.25 { self.pick(&NEW) } else { self.opinion(m, t) };
            (t, text, 0)
        } else {
            let agree = m.views[topic] * view;
            if agree < -0.08 && r[0] < 0.6 {
                (topic, self.pick(&["No. No, I cannot agree with that.", "You always say that. You are always wrong.", "Who told you that?", "That is one way to see it. The wrong way."]), 1)
            } else if agree > 0.02 && r[0] < 0.5 {
                (topic, self.pick(&["That is what I keep saying!", "Exactly. Exactly that.", "You took the words out of my mouth.", "My mother said the same. Louder."]), 2)
            } else {
                (topic, self.opinion(m, topic), 0)
            }
        };
        let view = self.folk[i].mind.views[topic];
        let t = &mut self.talks[k];
        (t.speaker, t.turn, t.topic, t.view, t.react) = (self.folk[i].c.id, r[2], topic, view, 1.0 + r[1]);
        t.said += 1;
        let c: &'static Clip = match mood {
            1 => if r[1] < 0.5 { &TALK2 } else { &SHRUG },
            2 => if r[1] < 0.6 { &TALK1 } else { &LAUGH },
            _ => [&TALK1, &TALK2, &TALK1, &POINT, &SHRUG][(r[1] * 5.0) as usize % 5],
        };
        let f = &mut self.folk[i];
        if !f.still() && !f.life.working {
            f.stop();
        }
        f.play(c, 1.0);
        if near {
            f.say(text, r[2] - 0.3);
            if mood > 0 {
                f.express(if mood == 1 { face::ANGRY } else { face::GLAD }, 1.8);
            }
        } else if let Some(p) = f.person() {
            p.anim.mouth.murmur(2.4);
        }
    }
    /// They have said what there was to say.
    fn part(&mut self, k: usize, there: &[usize]) {
        let t = self.pick(&BYE);
        let n = self.rng.below(there.len().max(1));
        for (m, i) in there.iter().enumerate() {
            let r = self.rng.f();
            let near = self.in_earshot(self.folk[*i].c.pos);
            let f = &mut self.folk[*i];
            f.life.wants[COMPANY] = 0.0;
            let c: &'static Clip = if !f.d.court.is_empty() || f.realm == "elf" && r < 0.5 { &BOW } else if r < 0.6 { &WAVE } else { &NOD };
            if !f.still() {
                f.stop();
            }
            f.play(c, 1.0);
            if m == n && near {
                f.say(t, 2.8);
            }
        }
        // and sometimes two of them go the same way
        let walk = there.iter().all(|i| self.folk[*i].kind() == Kind::Walker);
        if let (true, 2, [a, b]) = (walk, self.talks[k].who.len(), there) {
            if self.rng.f() < 0.45 && self.sky.rain < 0.3 {
                let (lead, time, side) = (self.folk[*a].c.id, self.rng.range(20.0, 55.0), if self.rng.f() < 0.5 { 1.0 } else { -1.0 });
                self.folk[*b].life.pal = Some((lead, time, side));
            }
        }
    }
    /// Somebody's place in the ring.
    fn converse(&mut self, i: usize, dt: f32) -> Option<Go> {
        let f = &self.folk[i];
        let n = f.life.talk?;
        let Some(t) = self.talks.iter().find(|t| t.id == n) else {
            self.folk[i].life.talk = None;
            return None;
        };
        let id = f.c.id;
        let a = t.who.iter().find(|w| w.0 == id)?.1;
        let (p, mid, speaker, host) = (f.c.pos, t.at, t.speaker, t.host == Some(id));
        let q = if host { f.c.home } else { Self::chair(t, a, t.r) };
        let gap = (q - p).flat();
        let near = f.vel.flat() < 0.1;
        if gap > if near { 0.6 } else { 0.16 } {
            let v = (f.d.pace * 1.05).min(0.4 + gap * 1.5);
            let y = if gap > 1.0 { self.walks(i, q, dt) } else { (q - p).yaw() };
            return Some(Go { snug: gap < 1.6, near: gap < 0.7, ..Go::walk(v, y) });
        }
        if self.folk[i].life.working {
            // the brush can wait
            let f = &mut self.folk[i];
            f.life.working = false;
            f.stop();
        }
        // towards the middle, a little more towards whoever speaks
        let to = self.folk.iter().find(|o| o.c.id == speaker && speaker != id).map_or(mid, |o| mid.lerp(o.c.pos, 0.5));
        Some(Go::stand((to - p).yaw()))
    }

    // ---------- a day ----------
    /// What somebody does who is neither afraid nor on their way in from the rain.
    pub(super) fn live(&mut self, i: usize, dt: f32, near: f32, hero: Vec3) -> Go {
        self.want(i, dt);
        let (time, f) = (self.time, &mut self.folk[i]);
        if f.life.until > 0.0 && time > f.life.until {
            f.life.until = 0.0;
            f.stop();
        }
        if near > 14.0 {
            f.met = false;
        }
        if near > 7.5 {
            f.life.heeds = 0.0;
        }
        // chairs and thrones are not left
        if f.life.talk.is_some() {
            if let Some(go) = self.converse(i, dt) {
                return go;
            }
        }
        if self.folk[i].life.plan.is_some() {
            return self.errand(i, dt);
        }
        match self.folk[i].kind() {
            Kind::Walker => self.stroll(i, dt, near, hero),
            Kind::Rooted => self.post(i, dt, near, hero),
            Kind::Loose => self.loiter(i, dt, near, hero),
        }
    }
    /// A small gesture now and then, of those that fit.
    fn fidget(&mut self, i: usize, dt: f32, l: &[&'static Clip]) {
        let f = &mut self.folk[i];
        f.life.idle -= dt;
        if f.life.idle > 0.0 || !f.still() || f.steps.v > 0.3 {
            return;
        }
        f.life.idle = self.rng.range(3.5, 9.0);
        let c = l[self.rng.below(l.len())];
        self.folk[i].gesture(c);
    }
    fn give_way_to_life(&mut self, i: usize, what: usize) {
        self.folk[i].life.wants[what] = 0.0;
        self.folk[i].life.tries = 0;
    }
    /// Another errand, another door, another corner.
    pub(super) fn give_up(&mut self, i: usize) {
        let r = self.rng.f();
        let f = &mut self.folk[i];
        f.life.tries += f.life.plan.is_some() as u32;
        f.life.plan = None;
        f.porch = None;
        f.life.pal = None;
        if f.kind() == Kind::Walker && f.state == Calm::Calm {
            f.at = f.corner();
            let l = NETS[f.net].at[f.at].3;
            f.next = l[(r * l.len() as f32) as usize % l.len()];
            f.life.bound = usize::MAX;
        }
    }
    /// On the way to something, or in the middle of it.
    fn errand(&mut self, i: usize, dt: f32) -> Go {
        let Some(mut q) = self.folk[i].life.plan.take() else { return Go::stand(self.folk[i].c.yaw) };
        let (p, id, yaw, pace) = (self.folk[i].c.pos, self.folk[i].c.id, self.folk[i].c.yaw, self.folk[i].d.pace);
        q.t -= dt;
        let mut ahead = 0;
        if let Aim::Shop(k) = q.aim {
            let Some(o) = self.folk.iter().find(|o| o.c.id == k && o.c.active && !o.c.dead && !o.hidden() && o.state == Calm::Calm) else {
                return Go::stand(yaw);
            };
            // whoever came first is served first, and the others move up when it is their turn
            let (at, face) = (o.c.home, o.life.front);
            ahead = self.folk.iter().filter(|o| o.c.id != id && o.life.plan.as_ref().is_some_and(|w| w.aim == q.aim && (w.since < q.since || w.since == q.since && w.since < f32::MAX && o.c.id < id))).count();
            q.at = self.queue_spot(at, face, q.front, ahead);
            q.face = if ahead == 0 { at } else { self.queue_spot(at, face, q.front, ahead - 1) };
            if q.since == f32::MAX && (q.at - p).flat() < 2.2 {
                q.since = self.time;
            }
        }
        let gap = (q.at - p).flat();
        if gap > if q.here { 0.7 } else { 0.22 } {
            if q.t < 0.0 || self.folk[i].nav.no_nearer(p) {
                if gap < 1.8 && !matches!(q.aim, Aim::Shop(_)) {
                    // near enough
                    q.at = p;
                } else {
                    self.folk[i].life.tries += 1;
                    self.folk[i].nav.again();
                    self.folk[i].pause = 1.0;
                    return Go::stand(yaw);
                }
            } else {
                let y = if gap > 0.8 { self.walks(i, q.at, dt) } else { (q.at - p).yaw() };
                let v = (pace * self.briskly(i)).min(0.35 + gap * 1.4);
                self.folk[i].life.plan = Some(q);
                return Go { snug: gap < 1.8, near: gap < 0.7, ..Go::walk(v, y) };
            }
        }
        if !q.here {
            (q.here, q.t) = (true, q.stay);
            self.folk[i].life.idle = 0.6;
        }
        let near = self.in_earshot(p);
        let y = if (q.face - p).flat() > 0.3 { (q.face - p).yaw() } else { yaw };
        let r = [self.rng.f(), self.rng.f()];
        match q.aim {
            Aim::Shop(_) if ahead > 0 => {
                // waits, and not for ever
                q.t = q.stay;
                if q.said == 0 && near && r[0] < dt * 0.06 {
                    q.said = 3;
                    let t = self.pick(&QUEUE);
                    self.folk[i].say(t, 3.4);
                }
                self.fidget(i, dt, &[&LOOK, &THINK, &STRETCH, &NOD]);
                if self.time - q.since > 50.0 {
                    self.folk[i].gesture(&SHRUG);
                    self.give_way_to_life(i, GOODS);
                    return Go::stand(y);
                }
            }
            Aim::Shop(k) => {
                if q.said != 1 {
                    q.said = 1;
                    let (a, b) = (self.pick(&BUY), self.pick(&SELL));
                    let f = &mut self.folk[i];
                    if !f.still() {
                        f.stop();
                    }
                    f.play(if r[0] < 0.4 { &POINT } else { &TALK2 }, 1.0);
                    if near {
                        f.say(a, 3.4);
                    }
                    if let Some(k) = self.folk.iter_mut().find(|f| f.c.id == k && f.ghost.is_none()) {
                        k.reply = Some((2.8, b, false));
                    }
                }
                self.fidget(i, dt, &[&NOD, &INSPECT, &THINK]);
            }
            Aim::Fire => {
                if q.said == 0 && near && r[0] < dt * 0.05 {
                    q.said = 1;
                    let t = self.pick(&FIRESIDE);
                    self.folk[i].say(t, 3.4);
                }
                self.fidget(i, dt, &[&WARM, &WARM, &WARM, &LOOK, &STRETCH]);
            }
            Aim::Tune => {
                if q.said == 0 && near && r[0] < dt * 0.06 {
                    q.said = 1;
                    let t = self.pick(&TUNE);
                    self.folk[i].say(t, 3.0);
                }
                if self.folk[i].still() && r[1] < dt * 0.14 {
                    let f = &mut self.folk[i];
                    f.play(&CLAPPING, 1.0);
                    f.life.until = self.time + 1.8 + r[0] * 2.0;
                }
                self.fidget(i, dt, &[&NOD, &LOOK, &LAUGH, &NOD]);
            }
            Aim::Chore => {
                self.fidget(i, dt, &[&TEND, &TEND, &STRETCH]);
            }
            Aim::Sight => self.fidget(i, dt, &[&LOOK, &INSPECT, &THINK, &STRETCH, &POINT]),
            Aim::Home => {
                // in for a while, and out again
                self.give_way_to_life(i, REST);
                self.goes_in(i, q.at, q.stay);
                return Go::stand(self.folk[i].c.yaw);
            }
            Aim::Square | Aim::Step => {
                self.fidget(i, dt, &[&LOOK, &STRETCH, &THINK, &LOOK, &INSPECT]);
                if q.aim == Aim::Square && r[0] < dt * 0.2 && self.folk[i].life.wants[COMPANY] > 0.4 {
                    self.folk[i].life.plan = Some(q.clone());
                    if self.gather(i) {
                        return Go::stand(y);
                    }
                }
            }
        }
        if q.t > 0.0 {
            let y = if matches!(q.aim, Aim::Step) { self.folk[i].life.facing } else { y };
            self.folk[i].life.plan = Some(q);
            return Go::stand(y);
        }
        // done
        match q.aim {
            Aim::Shop(_) => {
                self.give_way_to_life(i, GOODS);
                self.folk[i].gesture(&NOD);
            }
            Aim::Fire => {
                self.give_way_to_life(i, WARMTH);
                self.folk[i].life.wants[REST] *= 0.4;
            }
            Aim::Sight | Aim::Tune | Aim::Chore => self.give_way_to_life(i, WONDER),
            Aim::Square => {
                self.folk[i].life.wants[REST] *= 0.3;
                self.folk[i].life.wants[WONDER] *= 0.6;
            }
            _ => {}
        }
        let f = &mut self.folk[i];
        f.life.facing = y;
        if f.kind() == Kind::Walker {
            let k = f.corner();
            (f.at, f.next, f.life.bound) = (k, k, usize::MAX);
        }
        Go::stand(y)
    }
    /// How fast they walk: the old take their time, and nobody dawdles in the rain without an umbrella.
    fn briskly(&self, i: usize) -> f32 {
        let f = &self.folk[i];
        let own = 0.9 + (f.c.id as f32 * 1.7).sin().abs() * 0.22 - if f.mind.kin != 1 && f.mind.age > 60 { 0.16 } else { 0.0 };
        own * if self.sky.rain > 0.3 && f.umbrella.is_none() { 1.45 } else { 1.0 }
    }
    /// Along the streets to somewhere.
    pub(super) fn stride(&mut self, i: usize, v: f32, dt: f32) -> Go {
        let r = [self.rng.f(), self.rng.range(1.6, 5.0), self.rng.f()];
        let f = &mut self.folk[i];
        let n = NETS[f.net].at;
        let g = n[f.next];
        let p = f.c.pos;
        let a = (g.1 - p.x).atan2(g.2 - p.z);
        let mut to = v3(g.1 + a.cos() * f.side, p.y, g.2 - a.sin() * f.side);
        if self.w.solids.blocked(to.x, to.z, 0.5) {
            to = v3(g.1, p.y, g.2);
        }
        let f = &mut self.folk[i];
        if (to - p).flat() < 1.3 + v * 0.3 || f.nav.no_nearer(p) {
            f.at = f.next;
            if f.life.bound >= n.len() || f.at == f.life.bound {
                // there. And now?
                if f.life.bound < n.len() && r[2] < 0.6 {
                    f.pause = r[1];
                    f.life.facing = f.c.yaw;
                }
                let mut k = (r[0] * n.len() as f32) as usize % n.len();
                if k == f.at || (n[k].1 - p.x).hypot(n[k].2 - p.z) < 18.0 {
                    k = (k + n.len() / 2) % n.len();
                }
                f.life.bound = k;
                f.life.ponder = 0.0;
            }
            f.next = hop(&NETS[f.net], f.at, f.life.bound);
        }
        Go::walk(v, self.walks(i, to, dt))
    }
    fn stroll(&mut self, i: usize, dt: f32, near: f32, hero: Vec3) -> Go {
        let f = &mut self.folk[i];
        let (p, yaw) = (f.c.pos, f.c.yaw);
        f.life.ponder -= dt;
        f.life.greet -= dt;
        if f.life.ponder < 0.0 && near < 85.0 {
            f.life.ponder = 2.5 + (p.x * 0.7 + p.z).sin().abs() * 3.0;
            if self.think(i) {
                return Go::stand(yaw);
            }
        }
        if let Some(go) = self.beside(i, dt) {
            return go;
        }
        let f = &mut self.folk[i];
        f.pause -= dt;
        if f.pause > 0.0 {
            self.fidget(i, dt, &[&LOOK, &STRETCH, &THINK]);
            return Go::stand(self.folk[i].life.facing);
        }
        if near < 7.0 && self.rng.f() < dt * 0.4 && self.regard(&self.folk[i]) < -50.0 {
            // rather another street
            let t = self.remark(i);
            let f = &mut self.folk[i];
            f.say(t, 2.6);
            (f.next, f.life.bound) = (f.at, usize::MAX);
        }
        self.passes(i, near, hero);
        let v = self.folk[i].d.pace * self.briskly(i);
        self.stride(i, v, dt)
    }
    /// A nod or a wave to somebody one meets.
    fn passes(&mut self, i: usize, near: f32, hero: Vec3) {
        let f = &self.folk[i];
        if f.life.greet > 0.0 || !f.still() {
            return;
        }
        let (p, id) = (f.c.pos, f.c.id);
        let d = Vec3::heading(f.c.yaw);
        let meets = |q: Vec3| {
            let w = q - p;
            let l = w.flat();
            l < 3.6 && l > 0.9 && w.dot(d) > l * 0.6
        };
        let r = self.rng.f();
        if near < 3.6 && !f.met && meets(hero) && self.men[0].alive && self.men[0].hidden <= 0.0 {
            let like = self.regard(f);
            let f = &mut self.folk[i];
            (f.met, f.life.greet) = (true, 6.0);
            if like > 5.0 {
                f.gesture(if r < 0.35 { &WAVE } else { &NOD });
            }
            return;
        }
        let o = self.folk.iter().position(|o| o.c.id != id && o.c.active && !o.c.dead && !o.hidden() && o.state == Calm::Calm && meets(o.c.pos) && Vec3::heading(o.c.yaw).dot(d) < -0.3);
        if let Some(j) = o {
            self.folk[i].life.greet = 7.0 + r * 16.0;
            if r < 0.65 {
                self.folk[i].gesture(if r < 0.2 { &WAVE } else { &NOD });
                let o = &mut self.folk[j];
                if o.ghost.is_none() && o.life.greet < 3.0 {
                    o.life.greet = 7.0;
                    o.gesture(&NOD);
                }
            }
        } else {
            self.folk[i].life.greet = 0.3;
        }
    }
    /// Walks beside a friend.
    fn beside(&mut self, i: usize, dt: f32) -> Option<Go> {
        let (lead, t, side) = self.folk[i].life.pal?;
        let p = self.folk[i].c.pos;
        let o = self.folk.iter().find(|o| o.c.id == lead && o.at_leisure() && o.life.plan.is_none() && (o.c.pos - p).flat() < 9.0);
        let Some((at, y, v, who, pause)) = o.filter(|_| t > 0.0).map(|o| (o.c.pos, o.c.yaw, o.vel.flat(), o.who(), o.pause)) else {
            let f = &mut self.folk[i];
            let k = f.corner();
            (f.life.pal, f.at, f.next, f.life.bound) = (None, k, k, usize::MAX);
            return None;
        };
        self.folk[i].life.pal = Some((lead, t - dt, side));
        let right = v3(-y.cos(), 0., y.sin());
        let mut q = at + right * (side * 0.92) + Vec3::heading(y) * (v * 0.25);
        if self.w.solids.blocked(q.x, q.z, 0.34) {
            // no room beside: a step behind
            q = at - Vec3::heading(y) * 1.1;
        }
        let gap = (q - p).flat();
        if v < 0.2 && gap < 1.0 {
            self.folk[i].life.facing = (at - p).yaw();
            self.fidget(i, dt, &[&TALK1, &TALK2, &NOD, &LAUGH]);
            return Some(Go::stand((at - p).yaw()));
        }
        let r = self.rng.f();
        if pause <= 0.0 && r < dt * 0.22 {
            let c: [&'static Clip; 4] = [&TALK1, &TALK2, &NOD, &LAUGH];
            let c = c[self.rng.below(4)];
            self.folk[i].gesture(c);
        }
        let along = Vec3::heading(y).dot(q - p);
        let pace = (v + along * 1.1).clamp(0.4, 3.2);
        let y = if gap > 2.2 { self.walks(i, q, dt) } else { (Vec3::heading(y) * 1.6 + (q - p)).yaw() };
        Some(Go { but: who, snug: gap < 2.2, near: gap < 0.5 && v < 0.4, ..Go::walk(pace.min(0.5 + gap * 1.6 + v), y) })
    }

    // ---------- at their post ----------
    /// Whoever wants something of somebody who stands at a counter or a bench: the hero, or the first in line.
    fn guest(&mut self, i: usize, dt: f32, near: f32, hero: Vec3) -> Option<Vec3> {
        let f = &self.folk[i];
        let id = f.c.id;
        if !f.d.sit && f.life.trade != Trade::Music && !(f.d.always && f.life.trade == Trade::Hands) && self.men[0].alive && self.men[0].hidden <= 0.0 && near < if f.life.heeds > 0.0 { 4.8 } else { 3.4 } && f.life.heeds >= 0.0 {
            let r = self.rng.f();
            let like = self.regard(&self.folk[i]);
            let f = &mut self.folk[i];
            f.life.heeds += dt;
            if f.life.heeds > 15.0 {
                // it seems they only want to look
                f.life.heeds = -1.0;
                return None;
            }
            if !f.met {
                f.met = true;
                if like > -20.0 || f.d.keeper {
                    f.stop();
                    f.play(if r < 0.4 { &WAVE } else { &NOD }, 1.0);
                }
            }
            return Some(hero);
        }
        if !f.d.keeper {
            return None;
        }
        self.folk.iter().find(|o| o.life.plan.as_ref().is_some_and(|p| p.here && p.aim == Aim::Shop(id) && p.said == 1)).map(|o| o.c.pos)
    }
    /// Stands in place: a craft, a customer, applause.
    fn post(&mut self, i: usize, dt: f32, near: f32, hero: Vec3) -> Go {
        let f = &mut self.folk[i];
        let (p, home) = (f.c.pos, f.c.home);
        let gap = (home - p).flat();
        if f.d.y == 0.0 && gap > if f.away { 0.09 } else { 0.7 } {
            // back to one's place after having been chased or rained off, or after a break
            if !f.away {
                f.away = true;
                f.life.working = false;
                f.stop();
            }
            let v = 1.9f32.min(0.4 + gap * 1.5);
            if gap < 1.4 || gap < 5.0 && f.nav.no_nearer(p) {
                // the last bit lies behind the bench or the counter
                return Go { through: true, ..Go::walk(v.min(1.3), (home - p).yaw()) };
            }
            return Go::walk(v, self.walks(i, home, dt));
        }
        f.away = false;
        f.life.ponder -= dt;
        if f.life.ponder < 0.0 && f.breaks() && near > 6.0 {
            f.life.ponder = 9.0 + (p.x + p.z).sin().abs() * 14.0;
            // now and then the work has to wait
            if f.life.wants.iter().any(|w| *w > 0.9) && self.rng.f() < 0.6 && self.think(i) {
                self.folk[i].life.working = false;
                self.folk[i].stop();
                return Go::stand(self.folk[i].c.yaw);
            }
        }
        if let Some(q) = self.guest(i, dt, near, hero) {
            let f = &mut self.folk[i];
            if f.life.working {
                f.life.working = false;
                f.life.shift = 2.0;
                f.stop();
            }
            self.fidget(i, dt, &[&NOD, &TALK1, &THINK, &TALK2]);
            return Go::stand((q - p).yaw());
        }
        self.work(i, dt, true);
        Go::stand(self.folk[i].life.front)
    }
    /// The hands at work, with a pause now and then. `own` is somebody this program moves.
    pub(super) fn work(&mut self, i: usize, dt: f32, own: bool) {
        let k = self.folk[i].life.trade;
        let r = [self.rng.f(), self.rng.f()];
        let time = self.time;
        let f = &mut self.folk[i];
        let c = f.craft();
        f.life.shift -= dt;
        match (k, c) {
            (Trade::Music, Some(c)) => {
                let rate = self.plays(i).is_some() as u32 as f32;
                let f = &mut self.folk[i];
                f.life.working = rate > 0.0;
                if let Some(p) = f.person() {
                    p.anim.keep_at(c);
                    // between two songs the lute stays where it is, and the hands lie still on it
                    p.anim.rate = damp(p.anim.rate, rate, 6.0, dt);
                }
            }
            (Trade::Hands, Some(c)) => {
                if f.life.working {
                    if f.still() {
                        if let Some(p) = f.person() {
                            p.anim.keep_at(c);
                        }
                    }
                    if f.life.shift < 0.0 {
                        (f.life.working, f.life.shift, f.life.idle) = (false, lerp(2.2, 6.0, r[0]), 0.7);
                        f.stop();
                    }
                } else if f.life.shift < 0.0 && f.still() {
                    (f.life.working, f.life.shift) = (true, lerp(7.0, 18.0, r[0]));
                } else if own {
                    self.fidget(i, dt, BREAK);
                }
                // the hammer rings when it lands, and not when a clock says so
                let f = &mut self.folk[i];
                let t = f.anim().filter(|a| a.playing(c)).map_or(0.0, |a| a.t);
                let lands = f.d.job == "smith" && f.life.beat < c.hit && t >= c.hit;
                f.life.beat = t;
                if lands {
                    let p = f.c.pos + Vec3::heading(f.c.yaw) * 0.8 + v3(0., 1.0, 0.);
                    self.snd("anvil", Some(p), 0.5);
                    self.fx.spark(p, 0xffd27a, 9, 4.0, 0.04, 0.3, None);
                }
            }
            (Trade::Seat | Trade::Merry, _) => {
                if f.still() {
                    let mug = k == Trade::Merry && own && f.life.shift < 0.0;
                    if mug {
                        f.life.shift = lerp(5.0, 15.0, r[0]);
                    }
                    f.play(if mug { &SUP } else { &SITCHAIR }, 1.0);
                } else if k == Trade::Merry && own && f.life.shift < 0.0 && f.playing(&SITCHAIR) {
                    f.life.shift = lerp(5.0, 15.0, r[0]);
                    f.play(&SUP, 1.0);
                }
            }
            (Trade::Crowd, Some(c)) if own => {
                if f.life.shift < 0.0 {
                    f.life.working = !f.life.working;
                    f.life.shift = if f.life.working { lerp(2.0, 5.5, r[0]) } else { lerp(2.5, 9.0, r[0]) };
                    if f.life.working {
                        f.play(if r[1] < 0.7 { c } else if std::ptr::eq(c, &CHEER) { &CLAPPING } else { &CHEER }, 1.0);
                        f.life.until = time + f.life.shift;
                    }
                } else if !f.life.working {
                    self.fidget(i, dt, &[&LOOK, &LAUGH, &NOD, &POINT]);
                }
            }
            (Trade::None, _) if own => self.fidget(i, dt, &[&LOOK, &INSPECT, &STRETCH, &THINK]),
            _ => {}
        }
    }
    /// Somebody who lives here and has nothing special to do.
    fn loiter(&mut self, i: usize, dt: f32, near: f32, hero: Vec3) -> Go {
        let f = &mut self.folk[i];
        let (p, home, reach) = (f.c.pos, f.c.home, f.reach());
        let gap = (home - p).flat();
        if gap > reach + 2.0 || f.away && gap > 0.8 {
            f.away = !f.nav.no_nearer(p) || gap > reach + 2.0;
            let v = (f.d.pace * 1.1).min(0.4 + gap);
            return Go::walk(v, self.walks(i, home, dt));
        }
        f.away = false;
        f.life.ponder -= dt;
        // the hero comes up: they have a face, and one looks at it
        if let Some(q) = self.guest(i, dt, near, hero) {
            self.fidget(i, dt, &[&NOD, &THINK, &LOOK]);
            self.folk[i].life.facing = (q - p).yaw();
            return Go::stand((q - p).yaw());
        }
        let f = &mut self.folk[i];
        f.pause -= dt;
        if f.pause > 0.0 {
            let cold = self.sky.cold > 0.5;
            self.fidget(i, dt, if cold { SHIVER } else { BREAK });
            return Go::stand(self.folk[i].life.facing);
        }
        let r = [self.rng.f(), self.rng.f(), self.rng.f(), self.rng.f()];
        // whoever is looked for stays where they are when somebody comes
        let calm = self.folk[i].d.named && near < 7.0;
        if self.folk[i].life.ponder < 0.0 && !calm {
            self.folk[i].life.ponder = 4.0 + r[0] * 5.0;
            if self.think(i) {
                return Go::stand(self.folk[i].c.yaw);
            }
        }
        if r[0] < 0.6 && !calm {
            // a few steps to somewhere else
            let q = home + Vec3::heading(r[1] * TAU) * (r[2].sqrt() * reach.min(7.0));
            let q = v3(q.x, self.height(q.x, q.z), q.z);
            let id = self.folk[i].c.id;
            if (q - p).flat() > 0.9 && self.stands(&self.folk[i], q) && !self.occupied(id, q) && self.w.ways.clear(&self.w.solids, p, q, true) {
                self.folk[i].life.facing = if self.folk[i].d.named { self.folk[i].life.front + (r[3] - 0.5) * 1.6 } else { r[3] * TAU };
                return if self.sets_out(i, Plan::new(Aim::Step, q, q, 5.0 + r[3] * 9.0)) { self.errand(i, dt) } else { Go::stand(0.0) };
            }
        }
        let f = &mut self.folk[i];
        f.pause = 4.0 + r[1] * 7.0;
        f.life.facing = f.life.front + (r[2] - 0.5) * 2.2;
        Go::stand(f.life.facing)
    }

    // ---------- music ----------
    /// What a musician plays just now and how far they have come in it, if they do. It goes by the hour of the world.
    pub(super) fn plays(&self, i: usize) -> Option<(usize, f32)> {
        let f = &self.folk[i];
        if f.life.trade != Trade::Music || !f.c.active || f.c.dead || f.hidden() || f.state != Calm::Calm {
            return None;
        }
        now(instrument(f.d), f.i, (self.s.get("day") + self.s.get("clock")) * needs::DAY as f64)
    }
    /// All the music within hearing: who, which tune, how far they have come, where, and whether it is in the same room.
    pub fn concert(&self) -> Vec<(u32, usize, f32, Vec3, bool)> {
        let me = self.men[0].pos;
        let room = |p: Vec3| indoors(p.x, p.z).is_some();
        (0..self.folk.len()).filter(|i| (self.folk[*i].c.pos - me).flat() < 60.0).filter_map(|i| self.plays(i).map(|(t, at)| (self.folk[i].c.id, t, at, self.folk[i].c.pos, room(self.folk[i].c.pos) == room(me)))).collect()
    }

    // ---------- eyes ----------
    /// Where the head turns: to whoever one talks to, to the hero who comes up, to somebody who says something, or here and
    /// there. The body has its own direction.
    pub(super) fn looks_about(&mut self, i: usize, dt: f32) {
        let f = &self.folk[i];
        let (p, id, yaw) = (f.c.pos, f.c.id, f.c.yaw);
        if f.anim().is_none() {
            return;
        }
        let hero = &self.men[0];
        let near = (hero.pos - p).flat();
        let head = |o: &Folk| o.c.pos + v3(0., o.c.height * 0.88, 0.);
        let front = |q: Vec3, most: f32| turn(yaw, (q - p).yaw()).abs() < most;
        let walks = f.steps.v > 0.4;
        let find = |id: u32| self.folk.iter().find(|o| o.c.id == id);
        let mut to: Option<Vec3> = None;
        if f.c.dead || f.state == Calm::Cower {
        } else if f.heed {
            to = Some(hero.pos + v3(0., hero.height * 0.88, 0.));
        } else if let Some(m) = self.mark(f.foe) {
            to = Some(m.pos + v3(0., 1.5, 0.));
        } else if let Some(t) = f.life.talk.and_then(|t| self.talks.iter().find(|q| q.id == t)) {
            // at whoever speaks, and whoever speaks looks from one to the next
            let o = if t.speaker != id { t.speaker } else {
                let l: Vec<u32> = t.who.iter().map(|w| w.0).filter(|w| *w != id).collect();
                l[((self.time * 0.6) as usize + id as usize) % l.len().max(1)]
            };
            to = find(o).map(head);
        } else if let Some(o) = f.life.pal.and_then(|q| find(q.0)).filter(|_| (self.time * 0.35 + id as f32).sin() > 0.2) {
            to = Some(head(o));
        } else if let Some(Plan { aim: Aim::Shop(k), here: true, .. }) = f.life.plan {
            to = find(k).map(head);
        } else if near < 5.0 && f.state == Calm::Calm && hero.alive && hero.hidden <= 0.0 && front(hero.pos, 1.45) && !f.life.working && (f.life.heeds > 0.0 || (self.time * 0.27 + id as f32 * 1.3).sin() > if walks { 0.55 } else { -0.1 }) {
            to = Some(hero.pos + v3(0., hero.height * 0.88, 0.));
        } else if !f.life.working {
            // somebody near says something
            to = self.folk.iter().filter(|o| o.c.id != id && o.line.is_some() && o.c.active && (o.c.pos - p).flat() < 4.5 && (o.c.pos - p).flat() > 0.3 && front(o.c.pos, 1.2)).min_by(|a, b| (a.c.pos - p).flat().total_cmp(&(b.c.pos - p).flat())).map(head);
        }
        let eye = p + v3(0., f.c.height * 0.88, 0.);
        let (guard, ghost) = (f.role == Role::Guard, f.ghost.is_some());
        let r = [self.rng.f(), self.rng.f(), self.rng.f()];
        let f = &mut self.folk[i];
        let want = if let Some(q) = to {
            let d = q - eye;
            [turn(yaw, d.yaw()).clamp(-1.15, 1.15), (-d.y).atan2(d.flat().max(0.3)).clamp(-0.35, 0.42)]
        } else {
            let g = &mut f.life.glance;
            g.2 -= dt;
            if g.2 < 0.0 {
                // a guard keeps watch to both sides. Whoever walks looks mostly where they are going
                let wide = if guard { 0.95 } else if walks || f.life.working || ghost && f.steps.v > 0.4 { 0.22 } else { 0.7 };
                *g = ((r[0] * 2.0 - 1.0) * wide * if r[2] < 0.35 { 0.15 } else { 1.0 }, (r[1] - 0.45) * 0.16, 1.2 + r[2] * 3.4);
            }
            [g.0, g.1]
        };
        if let Some(p) = f.person() {
            for k in 0..2 {
                p.anim.look[k] = damp(p.anim.look[k], want[k], if to.is_some() { 5.5 } else { 3.4 }, dt);
            }
        }
    }
    /// Hands that are busy with something that only goes standing are let go before one walks off.
    pub(super) fn frees_hands(&mut self, i: usize) {
        let f = &mut self.folk[i];
        if f.anim().is_some_and(|a| a.clip.is_some_and(|c| !on_the_go(c) && c.fall == 0.0)) {
            f.stop();
            f.life.until = 0.0;
        }
        f.life.working = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_corner_is_reached_along_the_streets() {
        for n in &NETS {
            for to in 0..n.at.len() {
                for from in 0..n.at.len() {
                    let (mut k, mut steps) = (from, 0);
                    while k != to {
                        k = hop(n, k, to);
                        steps += 1;
                        assert!(steps <= n.at.len(), "{} from {from} to {to}", n.id);
                    }
                }
            }
        }
    }
}
