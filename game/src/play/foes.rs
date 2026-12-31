//! Monsters: when they notice someone, how they fight together, and what they do when it goes badly.
//! Animals, dragons and the dummies of the training yard are kept in the same list.

use super::combat::*;
use super::dragon::Drakon;
use super::fighter::*;
use super::fx::*;
use super::kinds::*;
use super::nav::Nav;
use super::*;
use crate::actors::clips::{self, *};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Idle,
    Fight,
    Seek,
    Return,
    Flee,
}
/// An attack under way.
#[derive(Clone)]
pub struct Atk {
    pub i: usize,
    pub on: Who,
    pub t: f32,
    pub hit: f32,
    pub dur: f32,
    pub sp: f32,
    pub fired: bool,
    pub hold: f32,
    pub glint: bool,
    pub jump: bool,
    pub land: Vec3,
    pub pulses: Vec<f32>,
}
#[derive(Clone, Copy)]
pub struct Leap {
    pub t: f32,
    pub d: f32,
    pub h: f32,
    pub v: Vec3,
}
pub enum Sort {
    Monster(&'static Kind),
    Animal(Box<wild::Beastly>),
    Dragon(Box<Drakon>),
    Dummy(Box<yard::Dummy>),
}
pub struct Foe {
    pub c: Creature,
    pub vel: Vec3,
    pub sort: Sort,
    pub form: Form,
    pub look: Option<Look>,
    pub scale: f32,
    /// The model it holds, and in which colour.
    pub holds: &'static str,
    pub state: State,
    pub t: f32,
    pub cds: Vec<f32>,
    pub wait: f32,
    pub side: f32,
    arc: f32,
    pub los: bool,
    eye: f32,
    pub wit: i32,
    nerve: f32,
    pub force: f32,
    pub tier: i32,
    pub camp: &'static str,
    post: &'static str,
    facing: f32,
    goal: Option<Vec3>,
    lost: f32,
    blind: f32,
    last: Vec3,
    pub focus: Who,
    pub atk: Option<Atk>,
    pub fly: Option<Leap>,
    nimble: f32,
    saw: u32,
    cried: bool,
    drank: bool,
    sipping: f32,
    tired: f32,
    mend: f32,
    pub respawn: f32,
    pub born: u32,
    pub deep: bool,
    pub guardian: bool,
    pub prowler: bool,
    /// It has no home and goes its own way.
    pub stray: Option<strays::Stray>,
    /// It has come with others to plunder a town.
    pub raid: Option<siege::Raid>,
    pub grudge: bool,
    rally_t: f32,
    rallied: bool,
    leader: bool,
    nav: Nav,
    step_t: f32,
    pub scare: Who,
    howl: f32,
    revel: f32,
    prey: u32,
    hunger: f32,
    turn: f32,
    /// Which note about it lies in the world.
    pub lair: Option<usize>,
    /// An alarm that has not reached it yet.
    news: Option<(f32, Who)>,
    pub gone: bool,
    /// Its number and its group on a server, or nought if it lives only here.
    pub key: u32,
    pub group: u32,
    /// Another player's program moves it. This is what was heard last.
    pub ghost: Option<Box<online::Ghost>>,
}
impl Foe {
    pub fn bare(c: Creature, sort: Sort) -> Foe {
        Foe {
            c, vel: Vec3::ZERO, sort, form: Form::None, look: None, scale: 1.0, holds: "", state: State::Idle, t: 0.0, cds: vec![], wait: 0.0, side: 1.0, arc: 0.6, los: true, eye: 0.0, wit: 0, nerve: 1.0, force: 1.0, tier: 0, camp: "", post: "", facing: 0.0, goal: None, lost: 0.0, blind: 0.0, last: Vec3::ZERO, focus: Who::None, atk: None, fly: None,
            nimble: 1.0, saw: 0, cried: false, drank: false, sipping: 0.0, tired: 0.0, mend: 0.0, respawn: 95.0, born: 0, deep: false, guardian: false, prowler: false, stray: None, raid: None, grudge: false, rally_t: 14.0, rallied: false, leader: false, nav: Nav::default(), step_t: 0.0, scare: Who::None, howl: 0.0, revel: 0.0, prey: 0, hunger: 0.0, turn: 6.0, lair: None, news: None, gone: false, key: 0, group: 0, ghost: None,
        }
    }
    pub fn who(&self) -> Who {
        Who::Foe(self.c.id)
    }
    /// It has something to do while nothing happens, and looks that way.
    pub fn post_at(&mut self, post: &'static str, facing: f32) {
        (self.post, self.facing, self.c.yaw) = (post, facing, facing);
    }
    pub fn kind(&self) -> Option<&'static Kind> {
        if let Sort::Monster(k) = self.sort { Some(k) } else { None }
    }
    pub fn is(&self, k: &str) -> bool {
        self.kind().is_some_and(|q| q.id == k)
    }
    pub fn fighting(&self) -> bool {
        match &self.sort {
            Sort::Monster(_) => self.state == State::Fight,
            Sort::Dragon(d) => d.angry(),
            _ => false,
        }
    }
    /// Those nobody has to defend themselves against.
    pub fn harmless(&self) -> bool {
        match &self.sort {
            Sort::Animal(a) => !a.brave(),
            Sort::Dummy(_) => false,
            Sort::Dragon(d) => !d.angry() && !d.sparring,
            _ => false,
        }
    }
    pub fn school(&self) -> &'static str {
        match &self.sort {
            Sort::Dummy(d) => if d.target { "target" } else { "dummy" },
            Sort::Dragon(_) => "boss",
            _ if self.c.boss => "boss",
            _ => "wild",
        }
    }
    pub fn interrupt(&mut self) {
        if self.atk.is_some() && !self.c.boss {
            self.atk = None;
            self.stop();
            self.wait = 0.5;
        }
    }
    /// What it does just now, as a duellist sees it.
    pub fn doing(&self) -> i32 {
        if self.atk.as_ref().is_some_and(|a| a.t < a.hit) { 1 } else if self.c.st.stun > 0.0 { 2 } else { 0 }
    }
    pub fn anim(&mut self) -> Option<&mut Anim> {
        match &mut self.form {
            Form::Person(p) => Some(&mut p.anim),
            Form::Puppet(p) => p.anim.as_deref_mut(),
            Form::None => None,
        }
    }
    pub fn play(&mut self, c: &'static Clip, rate: f32) {
        if let Some(a) = self.anim() {
            a.play(c, rate);
        }
    }
    pub fn playing(&self, c: &'static Clip) -> bool {
        match &self.form {
            Form::Person(p) => p.anim.playing(c),
            Form::Puppet(p) => p.anim.as_ref().is_some_and(|a| a.playing(c)),
            Form::None => false,
        }
    }
    pub fn stop(&mut self) {
        if let Some(a) = self.anim() {
            a.clip = None;
        }
    }
    pub fn express(&mut self, m: usize, t: f32) {
        if let Some(a) = self.anim() {
            a.mood = m;
            a.mood_for = t;
        }
    }
    fn idle_clip(&self) -> bool {
        [&SIT, &CHEER, &LAUGH, &LOOK, &STRETCH, &TALK1].into_iter().any(|c| self.playing(c))
    }
}
/// A clip by the name it has in the tables.
pub fn clip(n: &str) -> &'static Clip {
    match n {
        "slash1" => &SLASH1,
        "slash2" => &SLASH2,
        "slash3" => &SLASH3,
        "lunge" => &LUNGE,
        "spin" => &SPIN,
        "stab" => &STAB,
        "chop" => &CHOP,
        "sweep" => &SWEEP,
        "slam" => &SLAM,
        "hurl" => &HURL,
        "throw" => &THROW,
        "shootbow" => &SHOOTBOW,
        "bash" => &BASH,
        "leapslam" => &LEAPSLAM,
        "roar" => &ROAR,
        "raise" => &RAISE,
        "bolt1" => &BOLT1,
        "bolt2" => &BOLT2,
        _ => &STAB,
    }
}
fn at_hit(c: &Clip) -> f32 {
    if c.hit > 0.0 { c.hit } else { 0.36 }
}
/// Model, colour, size and stance of those who are not people.
fn puppet(kind: &str, r: &mut Rng) -> Option<(&'static str, usize, f32)> {
    Some(match kind {
        "dewslime" => ("slime", 0, 1.18),
        "amberfang" => ("wolf", 0, 1.25),
        "gravehound" => ("wolf", 0, 1.38),
        "paleguard" => ("skeletonhelm", 0, 1.25),
        "riftbull" => ("minotaur", 0, 1.24),
        "cinderwisp" => ("wraith", 1, 1.52),
        "thornhare" => ("hare", 0, 2.45),
        "briarboar" => ("boar", 0, 1.25),
        "slagling" => ("slime", 0, 1.67),
        "brassguard" => ("golemrune", 0, 1.28),
        "frostfang" => ("wolf", 0, 1.56),
        "hoarfrost" => ("golemcrystal", 0, 1.36),
        "slime" => ("slime", r.below(3), 0.88),
        "slimeking" => ("slime", 3, 3.4),
        "wolf" => ("wolf", 0, 1.0),
        "golem" => ("golemrune", 0, 1.0),
        "crystal" => ("golemcrystal", 0, 1.0),
        "crystaltitan" => ("golemcrystal", 0, 1.8),
        "obsidian" => ("golemobsidian", 0, 2.2),
        "spider" => ("spider", 0, 1.0),
        "broodqueen" => ("broodqueen", 0, 1.0),
        "wraith" => ("wraith", 0, 1.0),
        "weeper" => ("wraith", 1, 2.0),
        "skeleton" => (if r.f() < 0.4 { "skeletonhelm" } else { "skeleton" }, 0, 1.0),
        "skeletonarcher" => ("skeletonarcher", 0, 1.0),
        "bonelord" => ("bonelord", 0, 1.0),
        "cantor" => ("cantor", 0, 1.0),
        "lich" => ("lich", 0, 1.0),
        "minotaur" => ("minotaur", 0, 1.0),
        "gorehorn" => ("minotaur", 1, 2.0 / 1.45),
        "asterion" => ("asterion", 0, 1.0),
        _ => return None,
    })
}
/// The people among them: how they look, how large they are, and what they hold.
fn person(kind: &str, r: &mut Rng) -> (Look, f32, &'static str) {
    let i = r.below(4);
    let f = i % 2 == 1;
    let b = Build { female: f, ..Default::default() };
    let d = Look::default();
    let goblin = |i: usize| Look { build: Build { race: Race::Goblin, muscle: 0.3, bust: 0.3, nose: 0.8, ears: 0.5 + 0.12 * i as f32, jaw: 0.4, ..b }, skin: hex([0x9cc05a, 0x86b060, 0xaab84e, 0x8fae58][i]), hair: hex([0x3a3038, 0x8a3a30, 0x4a4038, 0xc9b06a][i]), iris: hex(0xd8a020), style: [Style::Wild, Style::Ponytail, Style::Bald, Style::Bun][i], outfit: Outfit::Raider, main: hex([0x6a4a34, 0x5a5a3a, 0x7a4034, 0x4a5a4a][i]), second: hex(0x4a3a30), seed: 40 + i as u32, ..d };
    let orc = |i: usize| Look { build: Build { race: Race::Orc, muscle: if f { 0.6 } else { 0.95 }, bust: 0.55, jaw: if f { 0.45 } else { 0.75 }, hips: 0.6, ..b }, skin: hex([0x7f9e5a, 0x92a866, 0x6f8f62, 0x8f9a5c][i]), hair: hex([0x2a2028, 0x4a2a20, 0x8a8078, 0x6b3a2a][i]), iris: hex([0xc03a28, 0xe0b94c, 0xd9803a, 0xc0453f][i]), style: [Style::Swept, Style::Braid, Style::Bald, Style::Ponytail][i], outfit: Outfit::Raider, main: hex([0x7a3f34, 0x5a4a3a, 0x6a3030, 0x4a4a3a][i]), second: hex(0x4a3a34), tall: 0.3 + 0.2 * i as f32, seed: 50 + i as u32, ..d };
    let demon = |i: usize| Look { build: Build { race: Race::Demon, muscle: 0.7, bust: 0.7, hips: 0.6, seat: 0.6, ..b }, skin: hex([0xb85a5a, 0xd88a80, 0x8a5a86, 0xa86a9a][i]), hair: hex([0x2a1f28, 0xf0e8f0, 0x3a2030, 0x7a2030][i]), iris: hex(0xffc030), style: [Style::Swept, Style::Long, Style::Wild, Style::Braid][i], outfit: Outfit::Knight, main: hex(0x4a1f34), second: hex(0x7a2030), tall: 0.8, extra: Extra { horns: 1.0, ..Default::default() }, seed: 80 + i as u32, ..d };
    match kind {
        "goblin" => (goblin(i), 1.0, "dagger"),
        "goblinthrower" => (Look { outfit: Outfit::Villager, main: hex(0x5a6a3a), ..goblin(i) }, 1.0, "flask"),
        "orc" => (orc(i), 1.12, "axe"),
        "orcspear" => (orc(i), 1.12, "spear"),
        "chief" => (Look { build: Build { female: false, race: Race::Goblin, muscle: 0.6, nose: 1.0, ears: 1.0, ..b }, skin: hex(0x7fae4a), hair: hex(0xd8d0c0), iris: hex(0xff8a20), style: Style::Wild, outfit: Outfit::Knight, main: hex(0x7a5276), second: hex(0xa53038), tall: 1.0, extra: Extra { crown: true, ..Default::default() }, seed: 71, ..d }, 1.75, "axe"),
        "general" => (Look { build: Build { female: false, race: Race::Orc, muscle: 1.0, jaw: 0.9, ..b }, skin: hex(0x6f8a4e), hair: hex(0x8a2a20), iris: hex(0xff5a28), style: Style::Wild, outfit: Outfit::Guard, main: hex(0x5a2a28), second: hex(0x2a2028), tall: 1.0, seed: 70, ..d }, 1.6, "greataxe"),
        "banditarcher" => (Look { build: Build { muscle: 0.5, bust: 0.5, ..b }, skin: hex([0xe8b890, 0xf2cba8, 0xb07a54, 0xf0c8a0][i]), hair: hex([0x3a2a24, 0xb93a34, 0x2a2430, 0xc98a5a][i]), iris: hex(0x6a5a3a), style: [Style::Short, Style::Ponytail, Style::Wild, Style::Braid][i], outfit: Outfit::Ranger, main: hex(0x4d5548), second: hex(0xc0453f), seed: 90 + i as u32, ..d }, 1.0, "bow0"),
        "banditking" => (Look { build: Build { female: true, muscle: 0.6, bust: 0.65, hips: 0.6, seat: 0.6, ..b }, skin: hex(0xf2cba8), hair: hex(0xb0403d), iris: hex(0xd9a441), style: Style::Long, outfit: Outfit::Traveller, main: hex(0x7c2f38), second: hex(0x2f2a3d), lips: 0.8, tilt: 0.8, tall: 0.9, seed: 72, ..d }, 1.18, "sword4"),
        "demon" => (demon(i), 1.12, "sword5"),
        "malgrath" => (Look { build: Build { female: false, race: Race::Demon, muscle: 1.0, ..b }, skin: hex(0x9a4a50), hair: hex(0x2a1f28), iris: hex(0xff5030), style: Style::Long, outfit: Outfit::Knight, main: hex(0x2a1428), second: hex(0x5a1430), tall: 1.0, extra: Extra { horns: 1.6, ..Default::default() }, seed: 86, ..d }, 1.75, "sword9"),
        "heart" => (Look { build: Build { female: true, race: Race::Demon, muscle: 0.4, bust: 0.9, hips: 0.8, seat: 0.8, ..b }, skin: hex(0xf0d0d8), hair: hex(0xf4f0f8), iris: hex(0xff3050), style: Style::Long, outfit: Outfit::Gown, main: hex(0x3a1030), second: hex(0xc02a4a), lips: 0.9, tilt: 0.9, tall: 1.0, extra: Extra { horns: 1.5, crown: true, ..Default::default() }, seed: 87, ..d }, 1.6, "sword11"),
        _ => (Look { build: Build { muscle: 0.5, bust: 0.5, ..b }, skin: hex([0xe8b890, 0xf2cba8, 0xb07a54, 0xe0b088][i]), hair: hex([0x3a2a24, 0xb93a34, 0x2a2430, 0x6b4538][i]), iris: hex(0x6a5a3a), style: [Style::Short, Style::Ponytail, Style::Swept, Style::Bob][i], outfit: [Outfit::Traveller, Outfit::Miss, Outfit::Ranger, Outfit::Traveller][i], main: hex([0x5b4a3d, 0x5a4450, 0x4d5548, 0x5a4a48][i]), second: hex(0xc0453f), extra: Extra { beard: [2, 0, 1, 3][i % 4], ..Default::default() }, seed: 60 + i as u32, ..d }, 1.0, "sword0"),
    }
}

impl Play {
    pub fn fresh(&mut self) -> u32 {
        self.ids += 1;
        self.ids
    }
    pub fn spawn(&mut self, kind_: &str, x: f32, z: f32, tier: i32) -> usize {
        let k = kind(kind_);
        let id = self.fresh();
        let t = tier as f32;
        let title = if k.boss || tier == 0 { "" } else if tier == 1 { "Seasoned " } else { "Elder " };
        let p = v3(x, self.height(x, z), z);
        let mut c = Creature::new(id, &format!("{title}{}", k.name), p, (k.max * (1.0 + t * 0.5)).round());
        c.r = k.r;
        c.weight = k.weight;
        c.armor = k.armor;
        c.voice = k.voice;
        c.size = k.size;
        c.blood = hex(k.blood);
        c.boss = k.boss;
        c.yields = k.yields.to_vec();
        c.xp = (k.xp as f32 * (1.0 + t * 0.65)).round() as u32;
        c.gold = (k.gold as f32 * (1.0 + t * 0.6)).round() as u32;
        c.yaw = self.rng.range(0.0, TAU);
        let mut f = Foe::bare(c, Sort::Monster(k));
        let r = &mut self.rng;
        if let Some((m, colour, s)) = puppet(k.id, r) {
            let model = self.a.models.get(m);
            f.scale = s;
            let mut p = Puppet::new(model, colour, s, r.f());
            if let (Some(a), false) = (&mut p.anim, k.stance.is_empty()) {
                a.stance = stance_of(k.stance);
            }
            f.c.height = p.height();
            f.form = Form::Puppet(Box::new(p));
        } else {
            let (look, s, holds) = person(k.id, r);
            f.look = Some(look);
            f.scale = s;
            f.holds = holds;
            f.c.height = 1.85 * s * look.scale();
        }
        f.cds = vec![0.0; k.attacks.len()];
        f.side = if r.f() < 0.5 { 1.0 } else { -1.0 };
        f.arc = r.range(0.35, 0.95);
        f.eye = r.range(0.0, 0.3);
        f.wit = (k.wit + (tier > 1) as i32).min(5);
        f.nerve = r.range(0.7, 1.35);
        f.t = r.range(0.0, 3.0);
        f.force = 1.0 + t * 0.28;
        f.tier = tier;
        f.leader = k.leader;
        self.foes.push(f);
        self.foes.len() - 1
    }
    /// Orcs leave an orc alone and the Abyss leaves a demon alone, until someone starts a fight.
    pub fn kindred(&self, f: &Foe) -> bool {
        if f.grudge {
            return false;
        }
        let Some(k) = f.kind() else { return false };
        match self.s.word("people") {
            "orc" => matches!(k.id, "orc" | "orcspear" | "general") && self.s.f(&format!("grudge.{}", f.camp)) < self.s.f("age"),
            "demon" => matches!(k.id, "demon" | "wraith" | "heart"),
            _ => false,
        }
    }
    /// It has noticed someone.
    pub fn alert(&mut self, w: Who, by: Who) {
        if let Who::Foe(id) = w {
            if let Some(i) = self.foes.iter().position(|f| f.c.id == id) {
                self.rouse(i, by, false);
            }
        }
    }
    pub fn rouse(&mut self, i: usize, by: Who, quiet: bool) {
        let f = &self.foes[i];
        if f.ghost.is_some() || f.c.dead || f.kind().is_none() || matches!(f.state, State::Fight | State::Flee) || f.state == State::Return && !quiet && f.camp.is_empty() {
            return;
        }
        if f.raid.is_none() && self.pos_of(by).is_some_and(|p| self.safe(p)) || self.runs_off(f) {
            return;
        }
        let (wait, roar) = (self.rng.range(0.2, 0.9), self.rng.f() < 0.5);
        let f = &mut self.foes[i];
        f.state = State::Fight;
        f.lost = 0.0;
        f.wait = wait;
        f.focus = by;
        if f.playing(&SIT) {
            f.stop();
        }
        if quiet {
            return;
        }
        if !f.c.boss && roar {
            f.play(if f.kind().is_some_and(|k| k.stance == "axe") { &ROAR } else { &NOD }, 1.5);
        }
        let (p, h, voice, size, camp, id) = (f.c.pos, f.c.height, f.c.voice, f.c.size, f.camp, f.c.id);
        let kind = f.kind().unwrap().id;
        self.voice(voice, "alert", p, size);
        self.fx.pop(p + v3(0., h + 0.5, 0.), "!", "alarm");
        let mut boss = None;
        for (j, a) in self.foes.iter_mut().enumerate() {
            if a.c.id == id || a.c.dead {
                continue;
            }
            let d = (a.c.pos - p).flat();
            if !camp.is_empty() && a.camp == camp {
                if a.leader {
                    boss = Some(j);
                }
                if d < 60.0 {
                    a.news = Some((0.2 + d * 0.045, by));
                }
            } else if a.is(kind) && d < 13.0 {
                a.news = Some((0.0, by));
            }
        }
        if let Some(j) = boss {
            self.rally(j, true);
        }
    }
    /// A general commands the troops.
    fn rally(&mut self, i: usize, first: bool) {
        let f = &mut self.foes[i];
        if f.c.dead || first && f.rallied {
            return;
        }
        f.rallied = true;
        f.rally_t = 21.0;
        f.state = State::Fight;
        f.lost = 0.0;
        f.atk = None;
        f.play(&ROAR, 0.75);
        f.wait = 1.5;
        let (p, name, camp, voice, size, focus, queen) = (f.c.pos, f.c.name.clone(), f.camp, f.c.voice, f.c.size, f.focus, f.is("banditking"));
        self.snd("horn", Some(p), 1.5);
        self.voice(voice, "alert", p, size);
        self.shock(p, 14.0, 0xe2694c, 0.8);
        self.shake(0.25);
        let l: &[&str] = match (first, queen) {
            (true, true) => &["“A guest! Relieve them of everything.”"],
            (true, false) => &["“INTRUDERS! To arms!”", "“Meat has walked into the camp!”"],
            (false, true) => &["“Redscarves! Earn your share!”", "“Cut their purse strings first!”"],
            _ => &["“ALL OF YOU! CHARGE!”", "“Surround them, you slugs!”", "“No one eats until they are dead!”"],
        };
        let t = l[self.rng.below(l.len())];
        self.proclaim(name, t);
        let on = if focus == Who::None { Who::Man(0) } else { focus };
        for j in 0..self.foes.len() {
            if j != i && self.foes[j].camp == camp && !self.foes[j].c.dead && self.foes[j].state != State::Flee {
                self.rouse(j, on, true);
                if !first {
                    let c = &mut self.foes[j].c;
                    c.st.rage = c.st.rage.max(8.0);
                    c.hp = (c.hp + c.max * 0.15).min(c.max);
                }
            }
        }
    }
    /// Whoever can fence meets some blows from the front. How much of a blow gets through.
    pub fn guarded(&mut self, w: Who, o: &Hit) -> f32 {
        let Who::Foe(id) = w else { return 1.0 };
        let Some(i) = self.foes.iter().position(|f| f.c.id == id) else { return 1.0 };
        let from = self.pos_of(o.src);
        let (r, now) = (self.rng.f(), self.time);
        let f = &mut self.foes[i];
        if let Sort::Dragon(d) = &f.sort {
            return d.guarded(&f.c);
        }
        let Some(k) = f.kind() else { return 1.0 };
        let Some(q) = from else { return 1.0 };
        if f.wit < 3 || k.keep > 0.0 || f.atk.is_some() || f.state != State::Fight || o.dot || o.heavy || f.c.st.stun > 0.0 || f.tired > now || turn(f.c.yaw, (q - f.c.pos).yaw()).abs() > 0.9 || r > 0.16 + f.wit as f32 * 0.05 {
            return 1.0;
        }
        f.tired = now + 1.75;
        f.wait = 0.32;
        f.play(&PARRY, 1.4);
        let (p, y, h) = (f.c.pos, f.c.yaw, f.c.height);
        self.snd("clang", Some(p), 0.8);
        self.fx.spark(p + v3(y.sin() * 0.6, h * 0.6, y.cos() * 0.6), 0xffe6a8, 9, 6.0, 0.05, 0.35, None);
        self.fx.pop(p + v3(0., h, 0.), "Blocked", "dim");
        0.18
    }
    /// What someone does about being hurt.
    pub fn wounded(&mut self, w: Who, n: f32, o: &Hit) {
        match w {
            Who::Foe(id) => {
                let Some(i) = self.foes.iter().position(|f| f.c.id == id) else { return };
                match self.foes[i].sort {
                    Sort::Dragon(_) => return self.dragon_hurt(i, n, o),
                    Sort::Animal(_) => return self.animal_hurt(i, o.src),
                    Sort::Dummy(_) => return self.dummy_hurt(i, o),
                    Sort::Monster(_) => {}
                }
                if o.src == Who::Man(0) && self.kindred(&self.foes[i]) {
                    let (p, camp) = (self.foes[i].c.pos, self.foes[i].camp);
                    self.foes.iter_mut().filter(|f| f.c.id == id || (f.c.pos - p).flat() < 26.0 || !camp.is_empty() && f.camp == camp).for_each(|f| f.grudge = true);
                    if !camp.is_empty() {
                        let t = self.s.get("age") + 240.0;
                        self.s.set(&format!("grudge.{camp}"), t);
                    }
                }
                if o.src != Who::None && self.foes[i].state != State::Flee {
                    self.rouse(i, o.src, false);
                    let f = &mut self.foes[i];
                    if f.atk.is_none() && !f.playing(&PARRY) && !f.c.boss && f.c.hp > 0.0 && (o.heavy || f.c.st.stun > 0.22) {
                        f.play(&HURT, 1.0);
                    }
                }
            }
            Who::Folk(_) => self.folk_hurt(w, n, o),
            _ => {}
        }
    }
    /// Someone breathes their last.
    pub fn die(&mut self, w: Who, o: Hit) {
        let boss;
        {
            let Some(c) = self.creature(w) else { return };
            if c.dead {
                return;
            }
            c.dead = true;
            c.hp = 0.0;
            c.dead_t = 0.0;
            c.st = States::default();
            c.taunt.0 = Who::None;
            boss = c.boss;
            let (v, p, s) = (c.voice, c.pos, c.size);
            self.voice(v, "die", p, s);
        }
        self.shake(if boss { 0.5 } else { 0.08 });
        if let Who::Folk(_) = w {
            return self.folk_dies(w, o);
        }
        let Who::Foe(id) = w else { return };
        let Some(i) = self.foes.iter().position(|f| f.c.id == id) else { return };
        let second = self.rng.f() < 0.5;
        // online everyone who did their part has the whole reward, and nobody else has any
        let earned = self.earned(i, o.src);
        if self.net.is_some() {
            self.slain(i, o.src);
        }
        let key = self.foes[i].key;
        self.s.why(format!("kill {key}"));
        match self.foes[i].sort {
            Sort::Dragon(_) => self.dragon_dies(i, earned),
            Sort::Animal(_) => {
                self.foes[i].c.corpse = lore::prey::CARVING;
                self.foes[i].c.air = 0.0;
            }
            Sort::Dummy(_) => return,
            Sort::Monster(_) => {
                let shared = self.net.is_some();
                let f = &mut self.foes[i];
                f.c.air = 0.0;
                f.atk = None;
                f.fly = None;
                f.play(if second { &DIE } else { &DIE2 }, 1.0);
                f.express(crate::actors::face::SHUT, 99.0);
                f.c.corpse = lore::prey::CARVING;
                f.respawn = if shared || !f.camp.is_empty() || f.deep || f.born > 0 { 1e9 } else { lore::prey::CARVING };
                let (camp, leader, deep) = (f.camp, f.leader, f.deep);
                if deep {
                    self.deep_death(id, earned);
                }
                if leader && !camp.is_empty() {
                    let t = self.s.get("age");
                    self.s.set(&format!("fallen.{camp}"), t);
                    if earned {
                        self.s.add(&format!("camps.{camp}"), 1.0);
                    }
                    for f in self.foes.iter_mut().filter(|f| f.camp == camp && !f.c.dead) {
                        f.interrupt();
                        f.state = State::Flee;
                        f.t = 3.0 + (f.c.id % 5) as f32 * 0.8;
                        f.c.hp = f.c.hp.min(f.c.max * 0.55);
                        f.express(crate::actors::face::PAIN, 5.0);
                    }
                    self.tell("Their leader has fallen. The rest are panicking!");
                }
            }
        }
        if earned {
            let mine = self.net.is_none() || matches!(o.src, Who::Man(_)) && !self.is_peer(o.src);
            // it belongs to the same deed, which is over when the hero has been saved
            lore::sieges::beat(&mut self.s, self.siege.as_ref(), key);
            let t = self.tribes().find(|t| t.index(key).is_some()).copied();
            lore::tribes::beat(&mut self.s, t.as_ref());
            self.on_kill(id, Hit { src: if mine { o.src } else { Who::Man(0) }, ..o });
        }
        self.s.why("");
    }

    // ---------- the whole crowd ----------
    pub fn foes_update(&mut self, dt: f32) {
        self.study(dt);
        self.dens(dt);
        self.tokens.clear();
        for f in &self.foes {
            if let Some(a) = f.atk.as_ref().filter(|a| !f.c.boss && f.kind().is_some_and(|k| k.attacks[a.i].ranged.is_empty())) {
                *self.tokens.entry(a.on).or_insert(0) += 1;
            }
        }
        for i in 0..self.foes.len() {
            match self.foes[i].sort {
                Sort::Monster(_) => self.monster(i, dt),
                Sort::Animal(_) => self.animal(i, dt),
                Sort::Dragon(_) => self.dragon(i, dt),
                Sort::Dummy(_) => self.dummy(i, dt),
            }
        }
        self.foes.retain(|f| !f.gone);
    }
    /// Whom it goes for. The clever ones pick the weak and the wizards.
    fn quarry(&mut self, i: usize) -> Option<Mark> {
        let f = &self.foes[i];
        if let Some(m) = self.mark(f.c.taunt.0) {
            return Some(m);
        }
        let kin = self.kindred(f);
        // walls and streets keep nobody out who has come for what is behind them
        let raid = f.raid.is_some();
        if self.runs_off(f) {
            return None;
        }
        let mut best = (1e9, Who::None);
        for m in &self.men {
            // whoever is being chased is only out of reach once they are well in among the houses
            let chased = f.state == State::Fight && f.focus == m.who() && !f.prowler && haven(m.pos.x, m.pos.z) > -11.0 && city_at(m.pos.x, m.pos.z, 8.0).is_none();
            if !m.alive || m.hidden > 0.0 || m.rogue != Who::None || self.safe(m.pos) && !chased && !raid || kin && m.id == 0 {
                continue;
            }
            let mut d = (m.pos - f.c.pos).flat() - if f.focus == m.who() { 2.5 } else { 0.0 } + if m.ai { 2.0 } else { 0.0 };
            if f.wit > 2 {
                d -= (1.0 - m.life / m.max) * 5.0 + if matches!(m.cls.id, "mage" | "alchemist") { 2.5 } else { 0.0 } + if m.playing(&EAT) { 4.0 } else { 0.0 };
            }
            if d < best.0 {
                best = (d, m.who());
            }
        }
        // somebody from a village who works out here is easier prey than most, if they are near enough
        // three of a host keep a guard busy, and the rest go past
        let busy = |w: Who| self.foes.iter().filter(|e| e.raid.is_some() && !e.c.dead && e.state == State::Fight && e.focus == w && e.c.id != f.c.id).count() >= 3;
        let guards = raid && f.kind().is_some_and(|k| k.keep == 0.0);
        for m in self.folk.iter().filter(|m| (m.toils || guards && m.role == folk::Role::Guard && !busy(m.who())) && m.c.active && !m.c.dead && !m.hidden()) {
            let chased = f.state == State::Fight && f.focus == m.who();
            let d = (m.c.pos - f.c.pos).flat() + if chased { 1.0 } else { 4.0 };
            if d < best.0 && d < if chased { 44.0 } else { 26.0 } && (raid || !self.safe(m.c.pos)) {
                best = (d, m.who());
            }
        }
        self.foes[i].focus = best.1;
        self.mark(best.1)
    }
    fn sees(&mut self, i: usize, m: Option<Mark>, dt: f32) -> bool {
        let Some(m) = m else {
            self.foes[i].los = false;
            return false;
        };
        let f = &mut self.foes[i];
        f.eye -= dt;
        if f.eye < 0.0 {
            f.eye = 0.28;
            let p = f.c.pos;
            let c = (m.pos - p).flat() < 4.0 || self.w.ways.clear(&self.w.solids, p, m.pos, true);
            self.foes[i].los = c;
        }
        self.foes[i].los
    }
    pub(super) fn steer(&mut self, i: usize, to: Vec3, dt: f32) -> f32 {
        let mut n = std::mem::take(&mut self.foes[i].nav);
        let y = self.w.ways.steer(&self.w.solids, &mut n, self.foes[i].c.pos, to, dt);
        self.foes[i].nav = n;
        y
    }
    pub fn cry(&mut self, i: usize, what: &'static str) {
        let c = &self.foes[i].c;
        let (v, p, s) = (c.voice, c.pos, c.size);
        self.voice(v, what, p, s);
    }
    fn above(&mut self, i: usize, t: impl Into<String>, k: &'static str) {
        let c = &self.foes[i].c;
        let p = c.pos + v3(0., c.height + 0.5, 0.);
        self.fx.pop(p, t, k);
    }
    fn monster(&mut self, i: usize, dt: f32) {
        if self.foes[i].ghost.is_some() {
            return self.haunt(i, dt);
        }
        let hero = self.men[0].pos;
        let far = (self.foes[i].c.pos - hero).flat();
        if self.foes[i].c.dead {
            return self.corpse(i, dt, far);
        }
        let eyes = self.eyes(self.foes[i].c.pos);
        let f = &mut self.foes[i];
        let k = f.kind().unwrap();
        if eyes > if f.raid.is_some() { 400.0 } else if !f.camp.is_empty() || lore::tribes::group(f.group).is_some() { 100.0 } else if f.deep { 60.0 } else { 74.0 } {
            // others of its kind may have called for it after it was left alone
            f.c.active = false;
            if f.state != State::Idle {
                f.state = State::Idle;
                f.c.hp = f.c.max;
                f.c.pos = f.c.home;
            }
            return;
        }
        f.c.active = true;
        if let Some((t, by)) = f.news {
            f.news = if t > 0.0 { Some((t - dt, by)) } else { None };
            if t <= 0.0 {
                self.rouse(i, by, true);
            }
        }
        let w = self.foes[i].who();
        self.smoulder(w, dt);
        let f = &mut self.foes[i];
        if f.c.dead {
            return;
        }
        let go = f.c.status(dt);
        f.cds.iter_mut().for_each(|c| *c -= dt);
        f.mend -= dt;
        f.wait -= dt;
        f.nimble -= dt;
        f.howl -= dt;
        f.squash_down(dt);
        let mut v = Vec3::ZERO;
        let mut face = f.c.yaw;
        let sight = k.sight;
        let time = self.time;
        if f.c.st.hare > 0.0 {
            // it hops about as a hare for a while
            let y = (f.c.pos - hero).yaw() + (time * 2.0).sin() * 0.9;
            f.c.yaw = y;
            f.c.physics(dt, Vec3::heading(y) * 3.0, &self.w.solids);
            return self.pose(i, dt, 3.0);
        }
        if go > 0.0 {
            if self.foes[i].raid.is_some() && (self.foes[i].state == State::Return || self.runs_off(&self.foes[i])) {
                // there is no lair to go back to
                self.foes[i].state = State::Idle;
            }
            let m = if matches!(self.foes[i].state, State::Fight | State::Idle) { self.quarry(i) } else { None };
            match self.foes[i].state {
                State::Idle => {
                    let mut seen = false;
                    if let Some(m) = m {
                        let loud = match m.who {
                            Who::Man(id) => {
                                let q = self.m(id);
                                let s = q.vel.flat();
                                if q.mount.is_some() || s > 7.0 { 0.8 } else if s > 1.0 { 0.5 } else { 0.3 }
                            }
                            _ => 0.5,
                        };
                        let c = &self.foes[i].c;
                        let d = m.pos - c.pos;
                        let wide = turn(c.yaw, d.yaw()).abs() < 1.2;
                        seen = d.flat() < sight * if wide { 1.0 } else { loud } && self.sees(i, Some(m), dt);
                        if let Some(q) = camp(self.foes[i].camp) {
                            seen &= (m.pos.x - q.x as f32).hypot(m.pos.z - q.z as f32) < q.r as f32 + 14.0;
                        }
                    }
                    if seen && self.foes[i].raid.as_ref().is_none_or(|r| r.deaf <= 0.0) {
                        self.rouse(i, m.unwrap().who, false);
                    } else if self.foes[i].raid.is_some() {
                        (v, face) = self.marches(i, dt);
                    } else {
                        (v, face) = self.idling(i, dt);
                    }
                }
                State::Fight => {
                    let q = camp(self.foes[i].camp);
                    let f = &self.foes[i];
                    let lair = q.map_or(f.c.home, |c| v3(c.x as f32, 0., c.z as f32));
                    let reach = q.map_or(if f.raid.is_some() { f32::MAX } else if f.deep { 90.0 } else { 38.0 }, |c| c.r as f32 + 34.0);
                    let los = self.sees(i, m, dt);
                    let f = &mut self.foes[i];
                    if let (Some(m), true) = (m, los) {
                        f.last = m.pos;
                        f.blind = 0.0;
                    } else {
                        f.blind += dt;
                    }
                    if f.blind > 3.0 && f.atk.is_none() && !f.c.boss && m.is_none_or(|m| (m.pos - f.c.pos).flat() > 7.0) {
                        f.state = State::Seek;
                        f.t = 7.0;
                        f.stop();
                    } else if !self.worth_it(i, dt) {
                        self.foes[i].state = State::Return;
                    } else if self.shaken(i, m) {
                    } else if m.is_none() || (self.foes[i].c.pos - lair).flat() > reach {
                        let f = &mut self.foes[i];
                        f.lost += dt;
                        if f.lost > if m.is_some() { 0.4 } else { 1.6 } {
                            f.state = State::Return;
                            f.atk = None;
                            f.stop();
                        }
                    } else {
                        let m = m.unwrap();
                        let f = &mut self.foes[i];
                        f.lost = 0.0;
                        let slow = if f.c.st.slow > 0.0 { 0.6 } else { 1.0 };
                        (v, face) = if f.atk.is_some() { self.attacking(i, dt * slow, m) } else { self.approach(i, dt, m) };
                    }
                }
                State::Seek => {
                    self.foes[i].t -= dt;
                    let m = self.quarry(i);
                    let l = self.foes[i].last;
                    let p = self.foes[i].c.pos;
                    if m.is_some_and(|m| (m.pos - p).flat() < sight * 1.1) && self.sees(i, m, dt) {
                        self.foes[i].state = State::Fight;
                        self.foes[i].blind = 0.0;
                        self.above(i, "!", "alarm");
                    } else if (p - l).flat() > 1.6 && self.foes[i].t > 0.0 {
                        face = self.steer(i, l, dt);
                        v = Vec3::heading(face) * k.speed * 0.7;
                    } else {
                        let f = &mut self.foes[i];
                        face = f.c.yaw + (time * 1.6 + f.c.home.x).sin() * 0.05;
                        if f.anim().is_some_and(|a| a.clip.is_none()) {
                            f.play(&LOOK, 1.0);
                        }
                        if f.t < 0.0 {
                            f.state = State::Return;
                            f.stop();
                        }
                    }
                }
                State::Flee => {
                    let from = self.pos_of(self.foes[i].scare).unwrap_or(hero);
                    let f = &mut self.foes[i];
                    f.t -= dt;
                    let y = (f.c.pos - from).yaw() + (time * 3.0 + f.c.home.x).sin() * 0.5;
                    let p = f.c.pos;
                    face = self.w.ways.feel(&self.w.solids, p, y);
                    v = Vec3::heading(face) * k.speed * 1.25;
                    let f = &mut self.foes[i];
                    if f.t < 0.0 {
                        f.state = State::Return;
                    }
                }
                State::Return => {
                    let f = &mut self.foes[i];
                    f.c.hp = (f.c.hp + f.c.max * 0.25 * dt).min(f.c.max);
                    let home = f.c.home;
                    if (f.c.pos - home).flat() < 1.5 {
                        f.state = State::Idle;
                    } else {
                        face = self.steer(i, home, dt);
                        v = Vec3::heading(face) * k.speed * 1.2;
                    }
                }
            }
            v += self.apart(i);
            v *= go;
        } else if self.foes[i].atk.is_some() && !k.boss {
            self.foes[i].atk = None;
        }
        // towns are safe ground, and so is the middle of a village. Something in hot pursuit comes in between the
        // outer houses for a moment, though, and that is when people run for their doors
        let p = self.foes[i].c.pos;
        let (d, n) = sanctuary(p.x, p.z);
        let bold = self.foes[i].state == State::Fight && !self.foes[i].prowler && city_at(p.x, p.z, 8.0).is_none();
        let d = d + if bold { 9.0 } else { 0.0 };
        if d < 1.5 && !self.foes[i].deep && self.foes[i].raid.is_none() {
            v += n * ((1.5 - d) * 5.0 + 1.0);
            let f = &mut self.foes[i];
            if d < -0.5 {
                f.c.pos += n * (dt * 9.0);
            }
            if f.state == State::Fight && !f.c.boss {
                f.lost += dt * 0.5;
            }
        }
        let f = &mut self.foes[i];
        if let Some(l) = &mut f.fly {
            l.t += dt;
            let u = (l.t / l.d).min(1.0);
            f.c.vy = 0.0;
            f.c.pos.y -= f.c.air;
            f.c.air = (u * PI).sin().max(0.0) * l.h;
            f.c.pos.y += f.c.air;
            v = l.v;
            if u >= 1.0 {
                f.fly = None;
            }
        }
        let rate = if f.atk.is_some() { f.turn } else { 8.0 };
        f.c.physics(dt, v, &self.w.solids);
        f.vel = v;
        f.c.yaw += turn(f.c.yaw, face) * (1.0 - (-rate * dt).exp());
        let speed = v.flat();
        if f.c.st.frozen <= 0.0 {
            self.pose(i, dt, speed);
        }
        let f = &mut self.foes[i];
        if f.c.weight > 3.0 && speed > 1.0 {
            f.step_t += dt * speed;
            if f.step_t > 3.4 {
                f.step_t = 0.0;
                let p = f.c.pos;
                self.snd("stomp", Some(p), 1.0);
                if far < 14.0 {
                    self.shake(0.08);
                }
            }
        }
    }
    /// Keeps a flock from standing in one spot, and everyone outside everyone else.
    fn apart(&self, i: usize) -> Vec3 {
        let f = &self.foes[i];
        let mut v = Vec3::ZERO;
        if f.atk.is_none() {
            for o in &self.foes {
                if o.c.id == f.c.id || o.c.dead || !o.c.active || matches!(o.sort, Sort::Dragon(_)) {
                    continue;
                }
                let d = f.c.pos - o.c.pos;
                let (l, m) = (d.flat(), f.c.r + o.c.r + 0.35);
                if l < m && l > 0.001 {
                    v += v3(d.x, 0., d.z) * ((m - l) * 6.0 / l);
                }
            }
        }
        if f.fly.is_none() {
            for o in self.men.iter().filter(|o| o.alive) {
                let d = f.c.pos - o.pos;
                let (l, m) = (d.flat().max(0.01), f.c.r + o.r + 0.25);
                if l < m {
                    v += v3(d.x, 0., d.z) * ((m - l) * 14.0 / l);
                }
            }
        }
        v
    }
    /// Quick enough to step aside from a blow that is on its way. Badly hurt ones back off once and call for help.
    fn shaken(&mut self, i: usize, m: Option<Mark>) -> bool {
        let Some(m) = m else { return false };
        let f = &self.foes[i];
        let k = f.kind().unwrap();
        if f.c.boss || f.atk.is_some() {
            return false;
        }
        let p = f.c.pos;
        if f.nimble < 0.0 && f.fly.is_none() && matches!(k.id, "wolf" | "goblin" | "goblinthrower" | "bandit" | "banditarcher") {
            if let Who::Man(id) = m.who {
                let q = self.m(id);
                let swing = q.action.as_ref().is_some_and(|a| a.t < 0.2) && q.casts != f.saw && (m.pos - p).flat() < 5.0 && turn(q.yaw, (p - m.pos).yaw()).abs() < 0.6;
                let casts = q.casts;
                if swing {
                    let (a, b) = (self.rng.f(), self.rng.f());
                    let f = &mut self.foes[i];
                    f.saw = casts;
                    if a < if f.tier > 0 { 0.42 } else { 0.26 } {
                        f.nimble = 2.2;
                        let y = (m.pos - p).yaw() + f.side * 1.9;
                        f.side *= -1.0;
                        f.fly = Some(Leap { t: 0.0, d: 0.28, h: 0.4, v: Vec3::heading(y) * 9.0 });
                        f.play(if b < 0.5 { &FLIP } else { &LOOK }, 2.0);
                        self.snd("dash", Some(p), 0.5);
                        self.fx.puff(p, &[0xcbb99c], Cloud { n: 5, size: 0.25, ..Default::default() });
                    }
                }
            }
        }
        let f = &self.foes[i];
        if !f.cried && f.c.hp < f.c.max * 0.24 && k.circle > 0.0 && k.voice != "orc" {
            let id = f.c.id;
            let pal: Vec<usize> = (0..self.foes.len()).filter(|j| {
                let e = &self.foes[*j];
                e.c.id != id && !e.c.dead && e.kind().is_some() && e.state != State::Fight && (e.c.pos - p).flat() < 34.0
            }).collect();
            self.foes[i].cried = true;
            if !pal.is_empty() {
                for j in pal {
                    self.rouse(j, m.who, true);
                }
                let f = &mut self.foes[i];
                f.scare = m.who;
                f.state = State::Flee;
                f.t = 2.4;
                self.above(i, "Help!", "dim");
                self.cry(i, "alert");
                return true;
            }
        }
        false
    }
    /// The clever ones drink, mend each other and step out of the way of an arrow.
    fn cunning(&mut self, i: usize, m: Mark, d: f32) -> bool {
        let f = &mut self.foes[i];
        let k = f.kind().unwrap();
        if f.wit < 3 || f.atk.is_some() || f.fly.is_some() {
            return false;
        }
        let (p, h, wit) = (f.c.pos, f.c.height, f.wit);
        if !f.c.boss && !f.drank && f.c.hp < f.c.max * 0.38 && d > 5.0 && k.voice == "human" {
            f.drank = true;
            f.play(&EAT, 1.1);
            f.sipping = 1.1;
            self.above(i, "Drinking", "dim");
        }
        if k.id == "goblinthrower" && self.foes[i].mend <= 0.0 {
            let id = self.foes[i].c.id;
            let pal = self.foes.iter().find(|e| e.c.id != id && !e.c.dead && e.c.active && e.kind().is_some() && e.c.hp < e.c.max * 0.5 && (e.c.pos - p).flat() < 14.0).map(|e| (e.c.id, e.c.pos));
            if let Some((q, at)) = pal {
                let f = &mut self.foes[i];
                f.mend = 9.0;
                f.wait = 0.8;
                f.play(&THROW, 1.0);
                let o = p + v3(0., 1.2, 0.);
                self.shots.push(Shot { kind: ShotKind::Mend(q), src: Who::Foe(id), mine: false, pos: o, vel: lob(o, at, 0.7, 17.0), g: 17.0, r: 0.1, life: 1.2, prop: Prop::Flask, colour: 0xd9737c, ..Default::default() });
                return true;
            }
        }
        if self.foes[i].nimble < 0.4 && self.threat(p, self.foes[i].c.r, 0.42) && self.rng.f() < wit as f32 * 0.13 {
            let f = &mut self.foes[i];
            f.nimble = 1.6;
            let y = (m.pos - p).yaw() + f.side * 1.6;
            f.side *= -1.0;
            f.fly = Some(Leap { t: 0.0, d: 0.26, h: 0.25, v: Vec3::heading(y) * 8.0 });
            self.snd("dash", Some(p), 0.4);
        }
        let _ = h;
        false
    }
    fn idling(&mut self, i: usize, dt: f32) -> (Vec3, f32) {
        let time = self.time;
        let f = &mut self.foes[i];
        let k = f.kind().unwrap();
        f.t -= dt;
        let (p, home) = (f.c.pos, f.c.home);
        // wolves hunt their own dinner
        if k.id == "wolf" && f.hunger < time {
            let mut q = f.prey;
            if q == 0 && self.rng.f() < dt * 0.3 {
                q = self.foes.iter().find(|a| matches!(&a.sort, Sort::Animal(b) if !b.brave()) && !a.c.dead && a.c.active && (a.c.pos - p).flat() < 17.0).map_or(0, |a| a.c.id);
            }
            let at = self.foes.iter().find(|a| a.c.id == q && !a.c.dead && (a.c.pos - home).flat() < 45.0).map(|a| a.c.pos);
            self.foes[i].prey = if at.is_some() { q } else { 0 };
            if let Some(at) = at {
                let y = self.steer(i, at, dt);
                if (at - p).flat() < 1.5 {
                    let src = self.foes[i].who();
                    self.take(Who::Foe(q), 30.0, Hit { src, stun: 0.3, ..Default::default() });
                    self.snd("munch", Some(p), 1.0);
                    let dead = self.foe(q).is_none_or(|a| a.c.dead);
                    self.foes[i].hunger = time + if dead { 90.0 } else { 1.2 };
                }
                return (Vec3::heading(y) * k.speed, y);
            }
        }
        let r = [self.rng.f(), self.rng.f(), self.rng.f(), self.rng.f()];
        let f = &mut self.foes[i];
        if f.post == "fire" {
            let y = camp(f.camp).map_or(f.facing, |c| (v3(c.x as f32, 0., c.z as f32) - p).yaw());
            if (p - home).flat() < 1.0 {
                f.c.yaw = y;
                if !f.playing(&SIT) {
                    f.play(&SIT, 1.0);
                }
                return (Vec3::ZERO, y);
            }
        }
        if k.id == "wolf" && f.goal.is_none() && r[0] < dt * 0.05 {
            f.howl = 2.2;
            self.voice("wolf", "alert", p, 1.0);
        }
        let f = &mut self.foes[i];
        if f.post == "camp" && f.goal.is_none() && r[0] < dt * 0.16 && f.anim().is_some_and(|a| a.clip.is_none()) {
            let q: [&'static Clip; 5] = [&LAUGH, &CHEER, &LOOK, &STRETCH, &TALK1];
            let c = q[(r[1] * 5.0) as usize % 5];
            f.play(c, 1.0);
            f.revel = if std::ptr::eq(c, &CHEER) { 3.0 } else { 0.0 };
            if std::ptr::eq(c, &LAUGH) {
                let v = f.c.voice;
                self.voice(v, "attack", p, 1.2);
            }
        }
        let f = &mut self.foes[i];
        if f.revel > 0.0 {
            f.revel -= dt;
            if f.revel <= 0.0 {
                f.stop();
            }
        }
        if f.post == "guard" && (p - home).flat() < 0.8 {
            return (Vec3::ZERO, f.facing + (time * 0.5 + home.x).sin() * 0.6);
        }
        if f.t <= 0.0 {
            f.t = 2.5 + r[1] * 3.5;
            let (a, d) = (r[2] * TAU, 1.0 + r[3] * if f.post.is_empty() { 7.0 } else { 4.0 });
            f.goal = if r[0] < 0.35 { None } else { Some(home + Vec3::heading(a) * d) };
        }
        let g = if matches!(f.post, "fire" | "guard") { Some(home) } else { f.goal };
        match g {
            Some(g) if (g - p).flat() > 0.7 => {
                let y = self.steer(i, g, dt);
                (Vec3::heading(y) * k.speed * 0.32, y)
            }
            _ => (Vec3::ZERO, self.foes[i].c.yaw),
        }
    }
    fn approach(&mut self, i: usize, dt: f32, m: Mark) -> (Vec3, f32) {
        let k = self.foes[i].kind().unwrap();
        let p = self.foes[i].c.pos;
        let d = (m.pos - p).flat() - m.r;
        let way = self.steer(i, m.pos, dt);
        let round = self.foes[i].nav.detour();
        let y = if round { way } else { (m.pos - p).yaw() };
        let f = &mut self.foes[i];
        let facing = turn(f.c.yaw, y).abs() < 0.5;
        if f.leader && !f.camp.is_empty() {
            f.rally_t -= dt;
            if f.rally_t <= 0.0 && d > 3.0 {
                self.rally(i, false);
                return (Vec3::ZERO, y);
            }
        }
        let f = &mut self.foes[i];
        let ahead = Vec3::heading(y);
        if f.sipping > 0.0 {
            f.sipping -= dt;
            if f.sipping <= 0.0 {
                let n = (f.c.max * 0.35).round();
                f.c.hp = (f.c.hp + n).min(f.c.max);
                self.popup(p, format!("+{n}"), "heal");
                self.snd("bubble", Some(p), 1.0);
            }
            return (ahead * (-k.speed * 0.4), y);
        }
        if self.cunning(i, m, d) {
            return (Vec3::ZERO, y);
        }
        let eats = matches!(m.who, Who::Man(id) if self.m(id).playing(&EAT));
        let f = &mut self.foes[i];
        if f.wit > 2 && eats && d < 7.0 {
            f.wait = f.wait.min(0.05); // whoever drinks gets no peace
        }
        if round {
            return (ahead * k.speed, y);
        }
        let busy = self.tokens.get(&m.who).copied().unwrap_or(0);
        let f = &self.foes[i];
        if f.wait <= 0.0 && facing && (f.los || k.keep == 0.0) {
            let ok: Vec<usize> = (0..k.attacks.len()).filter(|j| {
                let a = &k.attacks[*j];
                f.cds[*j] <= 0.0 && d < a.range + if a.ranged.is_empty() { f.c.r * 0.3 } else { 0.0 } && d > a.min
            }).collect();
            if !ok.is_empty() && (f.c.boss || !k.attacks[ok[0]].ranged.is_empty() || busy < 3 || f.c.st.rage > 0.0 && busy < 6) {
                let j = if f.wit > 1 { self.choose(k.id, k.attacks, &ok) } else { ok[self.rng.below(ok.len())] };
                self.begin(i, j, m);
                return (Vec3::ZERO, y);
            }
        }
        let r = self.rng.f();
        let v = k.speed;
        let across = |s: f32| v3(y.cos() * s, 0., -y.sin() * s);
        if k.keep > 0.0 {
            let f = &mut self.foes[i];
            if r < dt * 0.3 {
                f.side *= -1.0;
            }
            let back = if d < k.keep * 0.6 { -1.0 } else if d > k.keep * 1.35 { 1.0 } else { 0.0 };
            return ((ahead * back + across(f.side * 0.45)) * (v * 0.8), y);
        }
        let reach = k.attacks.iter().filter(|a| a.ranged.is_empty() && a.min == 0.0).map(|a| a.range).fold(99.0, f32::min) * 0.8;
        let reach = if reach > 50.0 { 2.0 } else { reach };
        if k.circle > 0.0 && busy >= 3 && d < k.circle + 1.5 {
            // wait for one's turn, in a ring around the prey
            let f = &mut self.foes[i];
            if r < dt * 0.25 {
                f.side *= -1.0;
            }
            let q = ((d - k.circle) * 0.7).clamp(-1.0, 1.0);
            return ((ahead * q + across(f.side * 0.8)) * (v * 0.5), y);
        }
        if d > reach {
            // the flock spreads out and comes from all sides, the clever one from behind
            let f = &self.foes[i];
            let mob: Vec<u32> = if k.circle > 0.0 || f.wit > 1 { self.foes.iter().filter(|e| e.state == State::Fight && !e.c.dead && e.c.active && e.kind().is_some_and(|k| k.keep == 0.0) && e.focus == m.who && (e.c.pos - m.pos).flat() < 13.0).map(|e| e.c.id).collect() } else { vec![] };
            if let (Some(n), true) = (mob.iter().position(|e| *e == f.c.id), mob.len() > 1 && d < 11.0) {
                let base = self.yaw_of(m.who) + PI;
                let a = base + (n as f32 - (mob.len() - 1) as f32 / 2.0) * (TAU / mob.len() as f32).min(1.5);
                let q = m.pos + Vec3::heading(a) * (reach + m.r) - p;
                if q.flat() > 1.2 {
                    let mut g = q.yaw();
                    if turn(y, g).abs() < 0.5 && d < reach + 2.5 && turn(a, (p - m.pos).yaw()).abs() > 1.0 {
                        g = y + f.side * 1.2;
                    }
                    return (Vec3::heading(g) * v, y);
                }
            }
            let q = if mob.len() > 1 { y + f.side * f.arc * ((d - reach) / 7.0).clamp(0.0, 1.0) } else { y };
            return (Vec3::heading(q) * v, y);
        }
        let f = &self.foes[i];
        if f.wait > 0.0 && k.circle > 0.0 {
            return (across(f.side * 0.35) * v, y);
        }
        (Vec3::ZERO, y)
    }
    pub fn yaw_of(&self, w: Who) -> f32 {
        match w {
            Who::Man(i) => self.m(i).yaw,
            Who::Folk(i) => self.folk.iter().find(|f| f.c.id == i).map_or(0.0, |f| f.c.yaw),
            Who::Foe(i) => self.foe(i).map_or(0.0, |f| f.c.yaw),
            _ => 0.0,
        }
    }
    pub(super) fn begin(&mut self, i: usize, j: usize, m: Mark) {
        // for a ghost it is another program that decides
        if self.foes[i].ghost.is_some() && !self.wired {
            return;
        }
        let k = self.foes[i].kind().unwrap();
        let a = &k.attacks[j];
        let dodges = self.s.f("habit.dodge");
        let (r, r2) = (self.rng.f(), self.rng.range(0.22, 0.45));
        let f = &mut self.foes[i];
        let sp = if a.speed > 0.0 { a.speed } else { 1.0 } * if f.c.st.rage > 0.0 { 1.18 } else { 1.0 };
        let (hit, dur) = if a.clip.is_empty() { (a.hit, a.dur) } else { (at_hit(clip(a.clip)), clip(a.clip).dur) };
        let hold = if f.wit > 2 && a.ranged.is_empty() && !a.leap && !a.whirl && r < dodges * 0.16 * f.wit as f32 { r2 } else { 0.0 };
        let mut t = Atk { i: j, on: m.who, t: 0.0, hit: hit / sp, dur: dur / sp, sp, fired: false, hold, glint: false, jump: false, land: m.pos, pulses: vec![] };
        if !a.clip.is_empty() {
            f.play(clip(a.clip), sp);
        }
        f.express(crate::actors::face::ANGRY, t.dur);
        if a.whirl {
            t.pulses = [0.25, 0.5, 0.75, 1.0].map(|k| k * t.dur * 0.85).to_vec();
        }
        let p = f.c.pos;
        if a.ranged.is_empty() && !f.c.boss {
            *self.tokens.entry(m.who).or_insert(0) += 1;
        }
        self.cry(i, "attack");
        if a.leap {
            let mut q = m.pos + m.vel * 0.35;
            let (d, n) = sanctuary(q.x, q.z);
            if d < 2.0 && !self.foes[i].deep {
                q += n * (2.0 - d);
            }
            t.land = self.ground(q);
            self.warn(t.land, a.reach, t.hit);
        } else if a.warn {
            self.warn(p, a.reach, t.hit);
        }
        self.show_attack(i, &t);
        self.foes[i].atk = Some(t);
    }
    pub(super) fn attacking(&mut self, i: usize, dt: f32, m: Mark) -> (Vec3, f32) {
        let k = self.foes[i].kind().unwrap();
        let f = &mut self.foes[i];
        let mut t = f.atk.take().unwrap();
        let a = &k.attacks[t.i];
        let mut dt = dt;
        if t.hold > 0.0 && t.t > t.hit - 0.36 {
            t.hold -= dt;
            let rate = if t.hold <= 0.0 { t.sp } else { 0.06 };
            if let Some(a) = f.anim() {
                a.rate = rate;
            }
            dt *= 0.06;
        }
        t.t += dt;
        let to = self.mark(t.on).unwrap_or(m);
        let f = &mut self.foes[i];
        let p = f.c.pos;
        let y = (to.pos - p).yaw();
        let before = t.t < t.hit - 0.16;
        let mut v = Vec3::ZERO;
        let face = if before { y } else { f.c.yaw };
        f.turn = if before { if f.c.boss { 5.0 } else { 4.0 } } else { 0.5 };
        let yaw = f.c.yaw;
        let boss = f.c.boss;
        // a glint just before it lands, readable even in a crowd
        if !t.glint && t.t > t.hit - 0.3 {
            t.glint = true;
            let q = match &f.form {
                Form::Person(q) => q.at(WEAPON, v3(0., k.blade[1], 0.)),
                Form::Puppet(q) if q.model.rig.is_some() && k.blade[1] > 0.0 => q.point("wpn", v3(0., k.blade[1], 0.)),
                _ => p + v3(yaw.sin() * f.c.r, f.c.height * 0.8, yaw.cos() * f.c.r),
            };
            self.fx.icon(q, Shape::Star, if a.ranged.is_empty() { 0xff8a6a } else { 0xffe08a }, Icon { size: if boss { 2.0 } else { 1.0 }, life: 0.22, rise: 0.0, turn: 6.0, pop: true, ..Default::default() });
        }
        if a.leap && !t.jump && t.t > t.hit * 0.4 {
            t.jump = true;
            let d = t.hit * 0.6;
            let q = t.land - p;
            self.foes[i].fly = Some(Leap { t: 0.0, d, h: 3.0 + q.flat() * 0.16, v: v3(q.x, 0., q.z) * (1.0 / d) });
            self.snd("dash", Some(p), 1.4);
            self.fx.puff(p, &[0xcbb99c], Cloud { n: 10, size: 0.5, speed: 3.0, ..Default::default() });
        }
        if a.clip.is_empty() {
            if !t.jump && t.t > t.hit - 0.34 {
                t.jump = true;
                let l = ((to.pos - p).flat() - 0.8).max(0.0).min(a.range);
                if a.lunge > 0.0 {
                    let h = if k.voice == "slime" { 1.7 * if boss { 2.4 } else { 1.0 } } else { 0.6 };
                    self.foes[i].fly = Some(Leap { t: 0.0, d: 0.34, h, v: Vec3::heading(yaw) * (l / 0.34) });
                }
            }
        } else if a.lunge > 0.0 && t.t > t.hit - 0.17 && t.t < t.hit {
            v = Vec3::heading(yaw) * (a.lunge / 0.17);
        }
        if a.whirl {
            v = Vec3::heading(y) * (k.speed * 0.75);
            while t.pulses.first().is_some_and(|q| t.t > *q) {
                t.pulses.remove(0);
                self.snd("swingHeavy", Some(p), 1.0);
                self.reach(i, a);
            }
        } else if !t.fired && t.t >= t.hit {
            t.fired = true;
            match a.ranged {
                "" => {
                    if !a.clip.is_empty() {
                        self.snd("swingHeavy", Some(p), 0.8);
                    }
                    self.reach(i, a);
                    if a.shock != 0.0 {
                        let all = a.shock < 0.0;
                        let q = if all || a.leap { p } else { p + Vec3::heading(yaw) * (a.reach * 0.75) };
                        let q = self.ground(q);
                        self.shock(q, if all { a.reach } else { a.shock }, 0xfff0cf, 0.42);
                        self.snd(if boss || all { "boom" } else { "thunk" }, Some(p), 0.8);
                        let d = (p - self.men[0].pos).flat();
                        if k.weight > 2.0 {
                            self.shake((0.5 - d * 0.03).clamp(0.0, 1.0));
                        }
                    }
                }
                "soul" | "web" | "summon" => self.sorcery(i, a, to),
                _ => self.fire(i, a, to),
            }
        }
        if t.t >= t.dur {
            let (r1, r2, r3) = (self.rng.range(0.85, 1.25), self.rng.range(0.25, 0.8), self.rng.f());
            let f = &mut self.foes[i];
            f.cds[t.i] = a.cd * r1;
            f.wait = r2 * if boss { 0.7 } else { 1.0 };
            let n = (!a.chain.is_empty() && r3 < 0.6).then(|| k.attacks.iter().position(|q| q.clip == a.chain)).flatten();
            if let Some(n) = n.filter(|n| (to.pos - p).flat() < k.attacks[*n].range + 2.0) {
                self.begin(i, n, to);
            }
        } else if self.foes[i].atk.is_none() && !self.foes[i].c.dead && (self.foes[i].c.st.stun <= 0.0 || boss) {
            self.foes[i].atk = Some(t);
        }
        (v, face)
    }
    fn reach(&mut self, i: usize, a: &'static Attack) {
        let f = &self.foes[i];
        let k = f.kind().unwrap();
        let dmg = a.dmg * f.force * if f.c.st.rage > 0.0 { 1.2 } else { 1.0 };
        let (p, yaw, src, wit) = (f.c.pos, f.c.yaw, f.who(), f.wit);
        let near = self.pos_of(f.focus).is_some_and(|q| (q - p).flat() < 12.0);
        let mut hits = 0;
        for m in self.men.iter().filter(|m| m.alive && m.rogue == Who::None).filter_map(|m| self.mark(m.who())).collect::<Vec<_>>() {
            let d = (m.pos - p).flat();
            if d > a.reach + m.r || turn(yaw, (m.pos - p).yaw()).abs() > a.half && d > 0.9 || m.pos.y - p.y > if a.jumpable { 1.0 } else { 2.4 } {
                continue;
            }
            let Who::Man(id) = m.who else { continue };
            let n = dmg * self.rng.range(0.9, 1.1);
            if self.hurt(id, n, Hit { src, kb: a.kb, stun: if a.dmg > 40.0 { 0.45 } else { 0.0 }, ..Default::default() }) == Got::Hit {
                hits += 1;
                if id == 0 {
                    self.ease("habit.dodge", 0.0, 0.1);
                }
            }
        }
        // whoever moves the monster decides whether somebody who works out here is hit
        if self.foes[i].ghost.is_none() {
            let raid = self.foes[i].raid.is_some();
            for m in self.folk.iter().filter(|m| (m.toils || raid && m.role == folk::Role::Guard) && !m.c.dead && !m.hidden()).filter_map(|m| self.mark(m.who())).collect::<Vec<_>>() {
                let d = (m.pos - p).flat();
                if d <= a.reach + m.r && (turn(yaw, (m.pos - p).yaw()).abs() <= a.half || d <= 0.9) && m.pos.y - p.y <= 2.4 {
                    let n = if raid { self.wound(m.who, k.boss) } else { dmg * 0.9 };
                    self.take(m.who, n, Hit { src, kb: a.kb, ..Default::default() });
                }
            }
        }
        if wit > 1 && near {
            self.teach(k.id, if a.clip.is_empty() { a.id } else { a.clip }, hits > 0);
        }
    }
    fn fire(&mut self, i: usize, a: &'static Attack, m: Mark) {
        let f = &self.foes[i];
        let (p, y, src, dmg) = (f.c.pos, f.c.yaw, f.who(), a.dmg * f.force);
        let o = p + v3(y.sin() * 0.8, f.c.height * 0.75, y.cos() * 0.8);
        let d = (m.pos - o).flat();
        let t = (d / match a.ranged { "spear" => 24.0, "arrow" => 36.0, _ => 15.0 }).clamp(0.15, 1.3);
        let dart = matches!(a.ranged, "spear" | "arrow");
        let g = if dart { 9.0 } else { 17.0 };
        let to = m.pos + m.vel * (t * 0.7) + v3(0., 0.9, 0.);
        self.snd(if a.ranged == "arrow" { "arrow" } else { "swing" }, Some(p), 1.0);
        let (prop, colour, size) = match a.ranged {
            "rock" => (Prop::Rock, 0x77707f, 0.9),
            "flask" => (Prop::Flask, 0xb7d14f, 1.0),
            "arrow" => (Prop::Arrow, 0xffffff, 1.0),
            _ => (Prop::Spear, 0xffffff, 1.0),
        };
        self.shots.push(Shot { kind: ShotKind::Foe(a.ranged), src, mine: false, pos: o, vel: lob(o, to, t, g), g, r: 0.25, life: 4.0, dmg, prop, colour, size, spin: if dart { 0.0 } else { 9.0 }, stick: dart, ..Default::default() });
    }
    /// Souls, webs, and those who are called up through the floor.
    fn sorcery(&mut self, i: usize, a: &'static Attack, m: Mark) {
        let f = &self.foes[i];
        let (p, y, src, r, id, tier, deep, dmg, h) = (f.c.pos, f.c.yaw, f.who(), f.c.r, f.c.id, f.tier, f.deep, a.dmg * f.force, f.c.height);
        let blood = f.kind().unwrap().blood;
        if a.ranged == "summon" {
            if self.foes[i].ghost.is_some() {
                return;
            }
            let group = self.foes[i].group;
            let (kind, n) = a.brood;
            let kin = self.foes.iter().filter(|e| e.born == id && !e.c.dead).count() as u32;
            self.snd("horn", Some(p), 0.6);
            self.shock(p, 7.0, 0xb48aff, 0.8);
            for q in 0..n {
                if kin + q >= n + 2 {
                    break;
                }
                let b = y + (q as f32 - (n - 1) as f32 / 2.0) * 0.8;
                let at = p + Vec3::heading(b) * (r + 3.4);
                if self.w.solids.blocked(at.x, at.z, 0.6) {
                    continue;
                }
                let j = self.spawn(kind, at.x, at.z, (tier - 1).max(0));
                let e = &mut self.foes[j];
                e.deep = deep;
                e.born = id;
                e.respawn = 1e9;
                e.c.xp /= 4;
                e.c.gold = 0;
                e.c.active = true;
                e.group = group;
                if let Some(n) = self.net.as_ref().filter(|_| group != 0) {
                    e.key = n.own_key(e.c.id).0;
                }
                let q = e.c.pos;
                self.fx.pillar(q, 0.8, 4.0, 0xb48aff, 0.7);
                self.rouse(j, m.who, true);
            }
            return;
        }
        let web = a.ranged == "web";
        self.snd(if web { "swing" } else { "ice" }, Some(p), 0.8);
        let o = p + v3(y.sin() * r, h * 0.62, y.cos() * r);
        let fan = a.fan.max(1);
        for q in 0..fan {
            let sp = if web { 15.0 } else { 13.5 };
            let t = (m.pos - o).flat() / sp;
            let g = (m.pos + m.vel * (t * 0.5) - o).yaw() + (q as f32 - (fan - 1) as f32 / 2.0) * 0.2;
            let v = Vec3::heading(g) * sp + v3(0., (m.pos.y + 1.0 - o.y) / t.max(0.3), 0.);
            self.shots.push(Shot { kind: ShotKind::Foe(a.ranged), src, mine: false, pos: o, vel: v, r: 0.34, life: 3.2, dmg, prop: if web { Prop::Web } else { Prop::Orb }, size: if web { 1.0 } else { 0.26 }, colour: if web { 0xe6e0f0 } else { blood }, trail: if web { &[] } else { &[0xffffff, 0xb48aff] }, spin: 7.0, ..Default::default() });
        }
    }
    /// A monster's shot has reached someone.
    pub fn foe_shot_hits(&mut self, p: &mut Shot, kind: &'static str, m: &Mark) {
        let Who::Man(id) = m.who else { return };
        let from = Some(p.pos - p.vel * 0.05);
        let mut h = Hit { src: p.src, at: from, kb: 5.0, ..Default::default() };
        match kind {
            "arrow" | "spear" => {
                self.hurt(id, p.dmg, h);
            }
            "web" => {
                h.kb = 0.0;
                self.hurt(id, p.dmg, h);
                let f = self.mm(id);
                f.slow = f.slow.max(2.6);
                self.fx.puff(p.pos, &[0xe6e0f0], Cloud { n: 10, size: 0.3, ..Default::default() });
            }
            "soul" => {
                h.kb = 4.0;
                self.hurt(id, p.dmg, h);
                self.fx.explode(p.pos, 1.0, &[p.colour, 0xffffff]);
            }
            _ => self.foe_shot_lands(p, kind),
        }
    }
    pub fn foe_shot_lands(&mut self, p: &mut Shot, kind: &'static str) {
        let q = self.ground(p.pos);
        match kind {
            "arrow" | "spear" => return self.snd("thunk", Some(p.pos), 0.6),
            "web" | "soul" => return self.fx.puff(p.pos, &[p.colour], Cloud { n: 6, size: 0.25, ..Default::default() }),
            "ball" => return self.fireball_lands(p),
            "rock" => {
                self.snd("stone", Some(q), 1.3);
                self.shock(q, 2.6, 0xfff0cf, 0.42);
                self.fx.chunk(q, hex(0x77707f), 10, 5.0, 0.2, 1.0);
            }
            _ => {
                self.snd("glass", Some(q), 1.0);
                self.fx.puff(q + v3(0., 0.5, 0.), &[0xb7d14f, 0x7f9a3a], Cloud { n: 14, size: 0.5, speed: 3.0, ..Default::default() });
            }
        }
        for id in self.near_men(q, 2.4, 1.6) {
            self.hurt(id, p.dmg, Hit { src: p.src, at: Some(q), kb: 5.0, poison: kind == "flask", ..Default::default() });
        }
    }
    /// Fighters near a place, whatever side they are on, who are not high up in the air.
    pub fn near_men(&self, q: Vec3, r: f32, up: f32) -> Vec<u32> {
        self.men.iter().filter(|m| m.alive && m.rogue == Who::None && (m.pos - q).flat() < r && m.pos.y - q.y < up).map(|m| m.id).collect()
    }
    pub fn mend_lands(&mut self, p: Vec3, id: u32) {
        self.snd("glass", Some(p), 0.6);
        let Some(f) = self.foes.iter_mut().find(|f| f.c.id == id && !f.c.dead) else { return };
        let n = (f.c.max * 0.3).round();
        f.c.hp = (f.c.hp + n).min(f.c.max);
        let q = f.c.pos;
        self.popup(q, format!("+{n}"), "heal");
        self.fx.puff(q + v3(0., 1., 0.), &[0xe8a0a8, 0xf3d0c8], Cloud { n: 10, size: 0.3, ..Default::default() });
    }
    /// The dead lie where they fell for a while. Then others come.
    pub fn corpse(&mut self, i: usize, dt: f32, far: f32) {
        let f = &mut self.foes[i];
        f.respawn -= dt;
        f.c.dead_t += dt;
        f.c.flash = (f.c.flash - dt * 8.0).max(0.0);
        if f.c.corpse > 0.0 {
            f.c.corpse -= dt;
            f.c.active = far < 80.0;
            if f.c.dead_t < 4.0 { f.c.physics(dt, Vec3::ZERO, &self.w.solids); }
            if f.c.corpse < 1.2 {
                f.c.pos.y -= (1.2 - f.c.corpse) * 1.1;
            }
            let p = f.c.pos;
            if f.c.corpse <= 0.0 && f.c.active {
                self.fx.puff(p, &[0xd8cfbf], Cloud { n: 6, size: 0.3, ..Default::default() });
                self.foes[i].c.active = false;
            }
            if far < 80.0 {
                self.pose(i, dt, 0.0);
            }
        } else if f.respawn > 9e8 {
            f.gone = f.lair.is_none() || f.key != 0;
        } else if f.respawn <= 0.0 && far > 34.0 {
            self.revive(i);
        }
    }
    pub fn revive(&mut self, i: usize) {
        let f = &mut self.foes[i];
        f.c.dead = false;
        f.c.by_me = 0.0;
        f.c.carved = false;
        f.c.hp = f.c.max;
        f.state = State::Idle;
        f.c.st = States::default();
        f.rallied = false;
        f.rally_t = 14.0;
        f.stop();
        f.express(0, 0.0);
        f.c.push = Vec3::ZERO;
        f.c.pos = f.c.home;
        f.c.active = false;
        f.cried = false;
        f.drank = false;
        let p = self.ground(self.foes[i].c.pos);
        self.foes[i].c.pos = p;
    }
    /// Moves the figure.
    pub fn pose(&mut self, i: usize, dt: f32, speed: f32) {
        let actor = &self.foes[i];
        if !self.needs_pose(actor.c.pos, actor.c.height + actor.c.r + 1.)
            && actor.atk.is_none() && !actor.c.dead { return; }
        let time = self.time;
        let eye = self.fx.eye;
        let wind = self.wind;
        let a = self.a.clone();
        let at = self.foes[i].c.pos;
        let walls = if self.foes[i].look.is_some() && !self.foes[i].c.dead && (at - eye).flat() < 22.0 { self.w.solids.beside(at, 1.7) } else { Default::default() };
        let f = &mut self.foes[i];
        if let (Form::None, Some(l)) = (&f.form, &f.look) {
            if let Some(c) = a.cast(l, f.c.boss as u8) {
                let st = f.kind().map_or(Stance::None, |k| stance_of(k.stance));
                let mut p = Person::new(c, st, f.nerve);
                if f.c.dead {
                    p.anim.play(&DIE, 9.0);
                }
                f.form = Form::Person(Box::new(p));
            }
        }
        if let (Sort::Animal(b), Form::Puppet(p)) = (&f.sort, &mut f.form) {
            // deer and boars are no monsters, and lie down all the same when they are dead
            return p.beast(dt, time, f.c.pos, f.c.yaw, Act { speed, dead: f.c.dead, ..if f.c.dead { Act::default() } else { b.shown } });
        }
        let Some(k) = f.kind() else { return };
        let (pos, yaw, atk) = (f.c.pos, f.c.yaw, f.atk.clone());
        if f.c.st.stun <= 0.0 && f.state == State::Fight && f.idle_clip() {
            f.stop();
        }
        if f.anim().is_some() && !f.c.dead {
            let (stun, on) = (f.c.st.stun > 0.0, f.playing(&STUN));
            if stun && !on && !f.playing(&HURT) {
                f.play(&STUN, 1.0);
            } else if !stun && on {
                f.stop();
            }
        }
        let stride = k.stride.max(1.0);
        let gait = Gait { speed: speed / stride, air: f.c.air > 0.6 && atk.is_none(), ready: f.state == State::Fight, ..Default::default() };
        let (up, stun, howl, dead, fight) = (f.fly.is_some(), f.c.st.stun > 0.0, f.howl > 0.0, f.c.dead, f.state == State::Fight);
        let mut blade = None;
        match &mut f.form {
            Form::Person(p) => {
                p.pos = pos;
                p.yaw = yaw;
                p.scale = p.cast.look.scale() * f.scale;
                p.flash = f.c.tint();
                p.anim.humour = if fight { crate::actors::face::ANGRY } else { 0 };
                let near = (pos - eye).flat() < 22.0;
                p.seen_from((pos - eye).flat());
                p.walls = walls;
                p.anim.shaft = [0.0, k.blade[1]];
                p.update(dt, time, gait, wind, near);
                if p.anim.trailing() && k.blade[1] > 0.0 && near {
                    blade = Some((p.at(WEAPON, v3(0., k.blade[0], 0.)), p.at(WEAPON, v3(0., k.blade[1], 0.))));
                }
            }
            Form::Puppet(p) => match k.voice {
                "slime" => {
                    let sq = atk.as_ref().map_or(0.0, |a| {
                        let q = a.t / a.hit;
                        if q < 0.55 { 1.0 - q * 0.75 } else if a.t < a.hit { 1.55 } else { 0.5 }
                    });
                    p.slime(dt, pos, yaw, Act { speed, squash: sq, dead, ..Default::default() });
                }
                _ if p.anim.is_some() => {
                    p.walk(dt, time, pos, yaw, gait);
                    let trailing = p.anim.as_ref().is_some_and(|a| a.trailing());
                    if trailing && k.blade[1] > 0.0 {
                        blade = Some((p.point("wpn", v3(0., k.blade[0], 0.)), p.point("wpn", v3(0., k.blade[1], 0.))));
                    }
                }
                _ => {
                    let q = atk.as_ref().map_or(0.0, |a| a.t / a.hit);
                    let leap = atk.as_ref().is_some_and(|a| k.attacks[a.i].id == "pounce");
                    let act = Act { speed: if atk.is_some() { 0.0 } else { speed }, crouch: if atk.is_some() && q < 0.5 { if leap { 1.0 } else { 0.35 } } else { 0.0 }, bite: if let Some(a) = &atk { if q > 0.3 && a.t < a.hit + 0.06 { 1.0 } else { 0.0 } } else if fight { 0.18 } else { 0.0 }, up: up as u8 as f32, hurt: stun as u8 as f32, howl: howl as u8 as f32, dead, ..Default::default() };
                    match k.id {
                        "spider" | "broodqueen" => p.spider(dt, pos, yaw, act),
                        "wraith" | "weeper" | "cinderwisp" => p.wraith(dt, pos, yaw, act),
                        _ => p.beast(dt, time, pos, yaw, act),
                    }
                }
            },
            Form::None => {}
        }
        if let Some((a, b)) = blade {
            let id = self.foes[i].c.id;
            self.fx.blade(id, hex(if k.boss { 0xf3b59a } else { 0xe8dccb }), a, b);
        }
    }

    // ---------- what they learn about you ----------
    fn ease(&mut self, k: &str, v: f32, a: f32) {
        let o = self.s.f(k);
        self.s.set(k, (((o + (v - o) * a) * 1000.0).round() / 1000.0) as f64);
    }
    /// How often you dodge, to which side, and whether you hide behind your shield.
    fn study(&mut self, dt: f32) {
        let p = &self.men[0];
        let q = self.pos_of(p.last_foe).filter(|q| (*q - p.pos).flat() < 20.0).or_else(|| self.pos_of(p.target));
        let Some(q) = q.filter(|_| p.calm < 6.0) else { return };
        let roll = p.playing(&clips::ROLL) && p.dash.is_some();
        let d = (p.pos - q).flat();
        let side = p.dash.map_or(0.0, |v| turn((q - p.pos).yaw(), v.0.yaw())).signum();
        let guard = p.guard > 0.5;
        if roll && !self.rolled {
            self.ease("habit.dodge", 1.0, 0.16);
            self.ease("habit.side", side, 0.22);
        }
        self.rolled = roll;
        self.ease("habit.guard", guard as u8 as f32, dt * 0.12);
        self.ease("habit.far", ((d - 3.0) / 12.0).clamp(0.0, 1.0), dt * 0.1);
    }
    fn lore(&self, kind: &str, id: &str) -> f32 {
        let v = self.s.f(&format!("lore.{kind}.{id}"));
        if v == 0.0 { 1.0 } else { v }
    }
    /// Every kind remembers which attacks tend to land.
    fn teach(&mut self, kind: &str, id: &str, hit: bool) {
        let v = (self.lore(kind, id) * if hit { 1.12 } else { 0.93 }).clamp(0.4, 2.5);
        self.s.set(&format!("lore.{kind}.{id}"), ((v * 100.0).round() / 100.0) as f64);
    }
    fn choose(&mut self, kind: &str, a: &[Attack], l: &[usize]) -> usize {
        let w: Vec<f32> = l.iter().map(|i| self.lore(kind, if a[*i].clip.is_empty() { a[*i].id } else { a[*i].clip })).collect();
        let mut r = self.rng.f() * w.iter().sum::<f32>();
        for (i, w) in l.iter().zip(&w) {
            r -= w;
            if r <= 0.0 {
                return *i;
            }
        }
        l[0]
    }

    // ---------- lairs ----------
    /// Everything that lives in the world is a light note until somebody comes near.
    fn dens(&mut self, dt: f32) {
        self.den_t -= dt;
        if self.den_t > 0.0 {
            return;
        }
        self.den_t = 0.15;
        let p = self.men[0].pos;
        if self.dens.is_empty() {
            self.dens = vec![Den::default(); LAIRS.len() + HERDS.len()];
        }
        let time = self.time;
        // those left behind are put away again
        for i in 0..self.foes.len() {
            let f = &self.foes[i];
            let Some(l) = f.lair.filter(|_| self.net.is_none()) else { continue };
            let far = if !f.camp.is_empty() { 235.0 } else if l >= LAIRS.len() { 130.0 } else { 185.0 };
            if (f.c.pos - p).flat() > far && (f.state != State::Fight || f.c.dead) {
                let d = &mut self.dens[l];
                d.out = false;
                if f.c.dead {
                    if !f.camp.is_empty() {
                        d.gone = true;
                    } else {
                        d.until = time + f.respawn.clamp(0.0, 200.0);
                    }
                }
                self.foes[i].gone = true;
            }
        }
        if p.x > crate::world::map::DEPTH {
            return;
        }
        let mut near: Vec<(f32, usize)> = Vec::new();
        for (i, l) in LAIRS.iter().enumerate().filter(|_| self.net.is_none()) {
            let d = (l.x - p.x).hypot(l.z - p.z);
            if d < if l.camp.is_empty() { 135.0 } else { 175.0 } && !self.dens[i].out && !self.dens[i].gone && self.dens[i].until <= time {
                near.push((d, i));
            }
        }
        for (i, l) in HERDS.iter().enumerate().filter(|_| self.net.is_none()) {
            let i = i + LAIRS.len();
            let d = (l.1 - p.x).hypot(l.2 - p.z);
            if d < 95.0 && !self.dens[i].out && !self.dens[i].gone && self.dens[i].until <= time {
                near.push((d, i));
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, i) in near.into_iter().take(3) {
            self.dens[i].out = true;
            if i >= LAIRS.len() {
                let (n, x, z) = HERDS[i - LAIRS.len()];
                self.stock(n, x, z, Some(i));
                continue;
            }
            let l = &LAIRS[i];
            let j = self.spawn(l.kind, l.x, l.z, l.tier);
            self.foes[j].settle(i);
        }
        // camps fill up again when one has been away long enough
        let age = self.s.get("age");
        for c in &CAMPS {
            let k = format!("fallen.{}", c.id);
            let t = self.s.get(&k);
            if t > 0.0 && age - t > 420.0 && (c.x as f32 - p.x).hypot(c.z as f32 - p.z) > 130.0 {
                self.s.set(&k, 0.0);
                for (i, l) in LAIRS.iter().enumerate().filter(|l| l.1.camp == c.id) {
                    self.dens[i].gone = false;
                    let _ = l;
                }
                for i in 0..self.foes.len() {
                    if self.foes[i].camp == c.id && self.foes[i].c.dead {
                        self.revive(i);
                    }
                }
            }
        }
    }
}
impl Foe {
    /// It lives here, with whatever belongs to the place.
    pub(super) fn settle(&mut self, i: usize) {
        let l = &LAIRS[i];
        self.lair = Some(i);
        if !l.camp.is_empty() {
            self.camp = l.camp;
            self.post = l.post;
            self.facing = l.facing;
            self.c.yaw = l.yaw;
            if !l.name.is_empty() {
                self.c.name = l.name.into();
            }
        }
    }
    /// Another program moves it from now on, or this one does again.
    pub(super) fn haunted(&mut self, g: Option<online::Ghost>) {
        self.atk = None;
        self.fly = None;
        self.news = None;
        self.ghost = g.map(Box::new);
    }
    fn squash_down(&mut self, dt: f32) {
        self.sipping = self.sipping.max(0.0);
        let _ = dt;
    }
}
#[derive(Clone, Default)]
pub struct Den {
    pub out: bool,
    pub gone: bool,
    pub until: f32,
}
pub fn camp(id: &str) -> Option<&'static Camp> {
    CAMPS.iter().find(|c| c.id == id)
}
