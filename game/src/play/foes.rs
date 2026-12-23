//! Monsters: how they look, when they notice someone, and what they do about it.

use crate::actors::{anim::*, beasts::*, body::*, clips, gear::Weapon, hair::Style, outfit::*, person::*, rig::*};
use crate::sound::Bank;
use crate::world::map::*;
use ink::render::*;
use ink::*;
use std::rc::Rc;

pub struct Attack {
    pub clip: &'static Clip,
    pub speed: f32,
    /// How near it has to be to begin, how far the blow reaches and how wide it is.
    pub range: f32,
    pub reach: f32,
    pub half: f32,
    pub dmg: f32,
    pub rest: f32,
    pub lunge: f32,
    pub push: f32,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sort {
    Slime,
    Wolf,
    Goblin,
    Orc,
    Bandit,
    Warden,
}
pub struct Kind {
    pub sort: Sort,
    pub name: &'static str,
    pub max: f32,
    pub r: f32,
    pub tall: f32,
    pub speed: f32,
    pub sight: f32,
    pub xp: u32,
    pub gold: u32,
    pub weight: f32,
    pub weapon: Option<Weapon>,
    pub blood: u32,
    pub attacks: &'static [Attack],
}
const fn blow(clip: &'static Clip, speed: f32, range: f32, reach: f32, half: f32, dmg: f32, rest: f32, lunge: f32, push: f32) -> Attack {
    Attack { clip, speed, range, reach, half, dmg, rest, lunge, push }
}
pub static KINDS: [Kind; 6] = [
    Kind { sort: Sort::Slime, name: "Crowned Slime", max: 62., r: 0.7, tall: 1.2, speed: 2.7, sight: 12., xp: 12, gold: 6, weight: 0.8, weapon: None, blood: 0x6fb2d6, attacks: &[blow(&clips::LEAPSLAM, 1.35, 4.2, 1.6, 4.0, 10., 1.6, 3.4, 5.)] },
    Kind { sort: Sort::Wolf, name: "Rime Wolf", max: 120., r: 0.6, tall: 1.2, speed: 7.2, sight: 18., xp: 28, gold: 9, weight: 1.0, weapon: None, blood: 0x9a3038, attacks: &[blow(&clips::LUNGE, 0.62, 5.6, 1.6, 1.2, 18., 2.1, 4.4, 5.), blow(&clips::STAB, 1.0, 2.1, 1.7, 0.9, 13., 1.1, 0.5, 2.)] },
    Kind { sort: Sort::Goblin, name: "Goblin", max: 105., r: 0.45, tall: 1.25, speed: 5.4, sight: 16., xp: 30, gold: 13, weight: 0.8, weapon: Some(Weapon::Dagger), blood: 0x5f7a35, attacks: &[blow(&clips::STAB, 1.0, 2.6, 1.8, 0.7, 15., 1.3, 0.9, 2.), blow(&clips::CHOP, 1.35, 2.2, 1.8, 0.9, 19., 1.7, 0.5, 4.)] },
    Kind { sort: Sort::Orc, name: "Orc Warrior", max: 300., r: 0.6, tall: 2.1, speed: 4.5, sight: 17., xp: 70, gold: 24, weight: 1.7, weapon: Some(Weapon::Axe), blood: 0x74302f, attacks: &[blow(&clips::CHOP, 1.0, 3.2, 2.7, 0.65, 30., 2.0, 1.1, 6.), blow(&clips::SWEEP, 1.0, 2.9, 2.6, 1.35, 25., 2.0, 0.6, 7.)] },
    Kind { sort: Sort::Bandit, name: "Redscarf Bandit", max: 190., r: 0.45, tall: 1.8, speed: 5.4, sight: 17., xp: 52, gold: 30, weight: 1.1, weapon: Some(Weapon::Sword), blood: 0x9a3038, attacks: &[blow(&clips::SLASH1, 0.72, 2.6, 2.3, 1.1, 20., 1.4, 0.9, 3.), blow(&clips::SLASH3, 0.75, 2.8, 2.4, 0.8, 28., 2.0, 1.1, 5.)] },
    Kind { sort: Sort::Warden, name: "Rune Warden", max: 620., r: 1.0, tall: 2.7, speed: 2.5, sight: 15., xp: 160, gold: 60, weight: 3.4, weapon: None, blood: 0x77707f, attacks: &[blow(&clips::SLAM, 0.55, 3.6, 4.4, 4.0, 36., 2.6, 0.4, 9.), blow(&clips::SWEEP, 0.72, 3.2, 3.4, 1.4, 30., 2.2, 0.3, 8.)] },
];
pub fn kind(s: Sort) -> &'static Kind {
    KINDS.iter().find(|k| k.sort == s).unwrap()
}
/// How the people among the monsters look. Three of each, so that a camp is not a mirror.
pub fn looks() -> Vec<(Sort, bool, Look)> {
    let mut o = Vec::new();
    for i in 0..3usize {
        let f = i == 1;
        o.push((
            Sort::Goblin,
            false,
            Look { build: Build { female: f, race: Race::Goblin, muscle: 0.3, bust: 0.3, nose: 0.8, ears: 0.6 + 0.2 * i as f32, jaw: 0.4, ..Default::default() }, skin: hex([0x9cc05a, 0x86b060, 0xaab84e][i]), hair: hex([0x3a3038, 0x8a3a30, 0x4a4038][i]), iris: hex(0xd8a020), style: [Style::Wild, Style::Ponytail, Style::Bald][i], outfit: Outfit::Raider, main: hex([0x6a4a34, 0x5a5a3a, 0x7a4034][i]), second: hex(0x4a3a30), seed: 40 + i as u32, ..Default::default() },
        ));
        o.push((
            Sort::Orc,
            false,
            Look { build: Build { female: f, race: Race::Orc, muscle: 0.9, bust: 0.5, jaw: 0.75, hips: 0.5, ..Default::default() }, skin: hex([0x7f9e5a, 0x92a866, 0x6f8f62][i]), hair: hex([0x2a2028, 0x4a2a20, 0x8a8078][i]), iris: hex(0xc03a28), style: [Style::Swept, Style::Braid, Style::Bald][i], outfit: Outfit::Raider, main: hex([0x7a3f34, 0x5a4a3a, 0x6a3030][i]), second: hex(0x4a3a34), tall: 0.4 + 0.2 * i as f32, seed: 50 + i as u32, ..Default::default() },
        ));
        o.push((
            Sort::Bandit,
            false,
            Look { build: Build { female: i != 0, muscle: 0.5, ..Default::default() }, skin: hex([0xe8b890, 0xf2cba8, 0xb07a54][i]), hair: hex([0x3a2a24, 0xb93a34, 0x2a2430][i]), iris: hex(0x6a5a3a), style: [Style::Short, Style::Ponytail, Style::Bob][i], outfit: Outfit::Ranger, main: hex(0x5a4a48), second: hex(0xa53038), seed: 60 + i as u32, ..Default::default() },
        ));
    }
    // those who give the orders
    o.push((Sort::Orc, true, Look { build: Build { female: false, race: Race::Orc, muscle: 1.0, jaw: 0.9, ..Default::default() }, skin: hex(0x6f8a4e), hair: hex(0x8a2a20), iris: hex(0xff5a28), style: Style::Wild, outfit: Outfit::Guard, main: hex(0x5a2a28), second: hex(0x2a2028), tall: 1.0, seed: 70, ..Default::default() }));
    o.push((Sort::Goblin, true, Look { build: Build { female: false, race: Race::Goblin, muscle: 0.6, nose: 1.0, ears: 1.0, ..Default::default() }, skin: hex(0x7fae4a), hair: hex(0xd8d0c0), iris: hex(0xff8a20), style: Style::Wild, outfit: Outfit::Knight, main: hex(0x7a5276), second: hex(0xa53038), tall: 1.0, seed: 71, ..Default::default() }));
    o.push((Sort::Bandit, true, Look { build: Build { female: true, muscle: 0.6, bust: 0.6, ..Default::default() }, skin: hex(0xf2cba8), hair: hex(0xc83a30), iris: hex(0x3f9a6a), style: Style::Long, outfit: Outfit::Traveller, main: hex(0x8a2430), second: hex(0x2a2430), lips: 0.8, tilt: 0.8, seed: 72, ..Default::default() }));
    o
}

pub enum Form {
    Slime { mesh: usize, hop: f32 },
    Wolf { phase: f32, turn: [Vec3; W_BONES], bones: Vec<Mat4> },
    Person(Box<Person>),
    Warden { rig: Rc<Rig>, anim: Box<Anim>, bones: Vec<Mat4> },
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mind {
    Idle,
    Chase,
    /// Which attack, how long it has lasted, and whether it has landed.
    Strike(usize, f32, bool),
    Reel(f32),
    Dead(f32),
}
pub struct Foe {
    pub kind: &'static Kind,
    pub form: Form,
    pub name: String,
    pub boss: bool,
    pub camp: Option<usize>,
    pub pos: Vec3,
    pub yaw: f32,
    pub life: f32,
    pub max: f32,
    pub mind: Mind,
    pub home: Vec3,
    goal: Vec3,
    wait: f32,
    pub push: Vec3,
    pub flash: f32,
    pub seen: f32,
    pub late: f32,
    speed: f32,
    seed: f32,
    size: f32,
    chill: f32,
    side: f32,
}
/// What a foe wants done to the world after its turn.
pub enum Deed {
    Blow { from: Vec3, dmg: f32, push: f32, foe: usize },
}
impl Foe {
    pub fn new(k: &'static Kind, form: Form, pos: Vec3, r: &mut Rng) -> Foe {
        let seed = r.f();
        Foe { kind: k, form, name: k.name.into(), boss: false, camp: None, pos, yaw: r.f() * TAU, life: k.max, max: k.max, mind: Mind::Idle, home: pos, goal: pos, wait: r.f() * 4.0, push: Vec3::ZERO, flash: 0.0, seen: 0.0, late: 1.0, speed: 0.0, seed, size: 1.0, chill: 0.0, side: if seed > 0.5 { 1.0 } else { -1.0 } }
    }
    pub fn lead(mut self, name: &str) -> Foe {
        self.boss = true;
        self.name = name.into();
        self.max *= 4.2;
        self.life = self.max;
        self.size = 1.16;
        if let Form::Person(p) = &mut self.form {
            p.scale *= 1.16;
        }
        self
    }
    pub fn dead(&self) -> bool {
        matches!(self.mind, Mind::Dead(_))
    }
    pub fn mid(&self) -> Vec3 {
        self.pos + v3(0., self.kind.tall * 0.55 * self.size, 0.)
    }
    pub fn head(&self) -> Vec3 {
        self.pos + v3(0., self.kind.tall * self.size + 0.35, 0.)
    }
    pub fn chill(&mut self, t: f32) {
        self.chill = self.chill.max(t);
    }
    pub fn stagger(&mut self, t: f32) {
        if !self.dead() {
            self.mind = Mind::Reel(t);
            if let Some(a) = self.anim() {
                a.play(if t > 0.8 { &clips::STUN } else { &clips::HURT }, 1.0);
            }
        }
    }
    fn anim(&mut self) -> Option<&mut Anim> {
        match &mut self.form {
            Form::Person(p) => Some(&mut p.anim),
            Form::Warden { anim, .. } => Some(anim),
            _ => None,
        }
    }
    /// Takes a blow. Says whether it was the last.
    pub fn hurt(&mut self, dmg: f32, from: Vec3, push: f32, heavy: bool) -> bool {
        if self.dead() {
            return false;
        }
        self.life -= dmg;
        self.flash = 0.12;
        self.seen = 6.0;
        let d = (self.pos - from).scale(v3(1., 0., 1.)).norm();
        self.push += d * (push / self.kind.weight);
        if self.life <= 0.0 {
            self.life = 0.0;
            self.mind = Mind::Dead(0.0);
            if let Some(a) = self.anim() {
                a.play(&clips::DIE, 1.0);
            }
            return true;
        }
        if self.mind == Mind::Idle {
            self.mind = Mind::Chase;
        }
        let firm = self.boss || self.kind.weight > 1.5;
        if heavy || !firm && matches!(self.mind, Mind::Chase) {
            self.stagger(if heavy && !self.boss { 0.55 } else { 0.28 });
        }
        false
    }
    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, dt: f32, time: f32, i: usize, hero: Option<Vec3>, world: &Solids, near: &[(Vec3, f32)], wind: Vec3, watched: bool, deeds: &mut Vec<Deed>, noise: &mut dyn FnMut(&dyn Fn(&Bank) -> crate::sound::Wave, Vec3, f32, f32)) {
        self.flash -= dt;
        self.seen -= dt;
        self.chill -= dt;
        self.late = damp(self.late, self.life / self.max, 3.0, dt).max(self.life / self.max);
        let dt = if self.chill > 0.0 && !self.dead() { dt * 0.45 } else { dt };
        let to = hero.map(|h| h - self.pos);
        let far = to.map_or(999.0, |t| t.flat());
        let mut want = 0.0f32;
        let mut face = self.yaw;
        match self.mind {
            Mind::Idle => {
                self.wait -= dt;
                if far < self.kind.sight && haven(self.pos.x, self.pos.z) > 0.5 {
                    self.mind = Mind::Chase;
                    self.seen = 5.0;
                    let (g, p) = (self.kind.sort, self.pos);
                    noise(&|b| if g == Sort::Slime { b.squish.clone() } else if g == Sort::Warden { b.stone.clone() } else { b.growl.clone() }, p, 0.6, 1.0 + (self.seed - 0.5) * 0.3);
                }
                let d = self.goal - self.pos;
                if d.flat() > 0.6 {
                    want = self.kind.speed * 0.30;
                    face = d.yaw();
                } else if self.wait < 0.0 {
                    self.wait = 3.0 + self.seed * 5.0;
                    let a = time * 1.7 + self.seed * 20.0;
                    self.goal = self.home + v3(a.sin(), 0., a.cos()) * (1.5 + 4.0 * self.seed);
                }
            }
            Mind::Chase => {
                self.wait -= dt;
                let strayed = (self.pos - self.home).flat();
                if hero.is_none() || far > self.kind.sight * 2.4 || strayed > 48.0 || haven(self.pos.x, self.pos.z) < 0.5 {
                    self.mind = Mind::Idle;
                    self.goal = self.home;
                    self.wait = 6.0;
                } else if let Some(t) = to {
                    face = t.yaw();
                    let ready = self.wait <= 0.0;
                    let pick = self.kind.attacks.iter().position(|a| far < a.range * 0.92 + self.kind.r * 0.5 && (a.range < 3.0 || far > 1.6 || self.kind.attacks.len() == 1));
                    if let (true, Some(a)) = (ready, pick) {
                        let a = if self.kind.attacks.len() > 1 && far < 2.4 && (time * 3.7 + self.seed * 9.0).sin() > 0.2 { 1 } else { a };
                        self.mind = Mind::Strike(a, 0.0, false);
                        let k = &self.kind.attacks[a];
                        if let Some(n) = self.anim() {
                            n.play(k.clip, k.speed);
                        }
                    } else if ready || far > 5.5 {
                        want = self.kind.speed;
                    } else {
                        // waiting for its turn: circle at a distance
                        let ring = 3.4;
                        want = self.kind.speed * 0.42;
                        let out = if far < ring { 2.2 } else { 1.1 };
                        face += self.side * out;
                    }
                }
            }
            Mind::Strike(a, t, landed) => {
                let k = &self.kind.attacks[a];
                let t = t + dt * k.speed;
                let hit = k.clip.hit;
                if let Some(q) = to.filter(|_| t < hit * 0.8) {
                    let f = q.yaw();
                    self.yaw += turn(self.yaw, f).clamp(-3.4 * dt, 3.4 * dt);
                }
                face = self.yaw;
                if t > hit * 0.62 && t < hit {
                    // the leap covers what is left, but does not go through its prey
                    let room = (far - 1.1).max(0.0);
                    let v = (k.lunge / (hit * 0.38 / k.speed)).min(room / dt.max(1e-3));
                    let d = Vec3::heading(self.yaw) * v * dt;
                    world.walk(&mut self.pos, d.x, d.z, 0.4);
                }
                self.mind = Mind::Strike(a, t, landed || t >= hit);
                if t >= hit && !landed {
                    let (s, p) = (self.kind.sort, self.pos);
                    noise(&|b| match s { Sort::Slime => b.squish.clone(), Sort::Warden => b.boom.clone(), _ => b.swing[0].clone() }, p, 0.7, 0.9 + self.seed * 0.2);
                    if let Some(q) = to {
                        let off = turn(self.yaw, q.yaw()).abs();
                        if q.flat() < k.reach * self.size + 0.35 && off < k.half && q.y.abs() < 1.7 {
                            let m = if self.boss { 1.35 } else { 1.0 };
                            deeds.push(Deed::Blow { from: self.pos, dmg: k.dmg * m, push: k.push, foe: i });
                        }
                    }
                }
                if t > k.clip.dur {
                    self.mind = Mind::Chase;
                    self.wait = k.rest * (0.7 + self.seed * 0.7);
                    self.side = -self.side;
                }
            }
            Mind::Reel(t) => {
                self.mind = if t > dt { Mind::Reel(t - dt) } else { Mind::Chase };
                if t <= dt {
                    if let Some(a) = self.anim() {
                        a.clip = None;
                    }
                }
            }
            Mind::Dead(t) => self.mind = Mind::Dead(t + dt),
        }
        self.speed = damp(self.speed, want, 7.0, dt);
        if want > 0.0 {
            self.yaw += turn(self.yaw, face) * (1.0 - (-8.0 * dt).exp());
        }
        let mut step = Vec3::heading(self.yaw) * self.speed * dt + self.push * dt;
        self.push *= (-6.0 * dt).exp();
        if !self.dead() {
            for (q, r) in near {
                let d = self.pos - *q;
                let l = d.flat();
                let room = r + self.kind.r;
                if l > 0.01 && l < room {
                    step += v3(d.x / l, 0., d.z / l) * ((room - l) * 3.0 * dt);
                }
            }
        }
        let before = self.pos;
        if world.walk(&mut self.pos, step.x, step.z, self.kind.r * 0.6) && want > 0.0 && (self.pos - before).flat() < step.flat() * 0.3 {
            // stuck: feel along the wall
            self.yaw += self.side * 2.4 * dt * 6.0;
        }
        self.pos.y = world.height(self.pos.x, self.pos.z);
        let gone = if let Mind::Dead(t) = self.mind { (t - 3.0).max(0.0) * 0.5 } else { 0.0 };
        let feet = self.pos - v3(0., gone, 0.);
        let speed = self.speed;
        let flash = if self.flash > 0.0 { [1.0, 1.0, 1.0, 0.75] } else if self.chill > 0.0 { [0.55, 0.80, 1.0, 0.35] } else { [0.0; 4] };
        let ready = !matches!(self.mind, Mind::Idle | Mind::Dead(_));
        match &mut self.form {
            Form::Slime { hop, .. } => {
                *hop += dt * if speed > 0.4 { 6.5 } else { 2.4 };
            }
            Form::Person(p) => {
                p.pos = feet;
                p.yaw = self.yaw;
                p.flash = flash;
                p.anim.humour = if ready { crate::actors::face::ANGRY } else { 0 };
                p.anim.grip = !matches!(self.mind, Mind::Dead(_));
                p.update(dt, time, Gait { speed, ready, ..Default::default() }, wind, watched);
            }
            Form::Warden { rig, anim, bones } => {
                let (pose, shift, whole) = anim.update(dt, time, Gait { speed: speed * 0.8, ready, ..Default::default() });
                let k = 1.36 * self.size;
                let m = rig.solve(&pose, shift, Mat4::trs(feet, Quat::axis(Vec3::Y, self.yaw) * whole, Vec3::ONE * k));
                *bones = m.iter().zip(&rig.inv).map(|(m, i)| *m * *i).collect();
                bones.resize(BONES, Mat4::ID);
            }
            Form::Wolf { phase, turn: t, .. } => {
                *phase += dt * (3.0 + speed * 1.55);
                let run = ((speed - 1.0) / 5.0).clamp(0.0, 1.0);
                let m = (speed / 1.6).min(1.0);
                let mut q = [Vec3::ZERO; W_BONES];
                let s = |o: f32| (*phase + o).sin();
                // a trot that becomes a gallop
                let legs = [0.0, lerp(PI, 0.7, run), lerp(PI, 3.4, run), lerp(0.0, 4.1, run)];
                for (i, o) in legs.into_iter().enumerate() {
                    let (a, c) = (s(o), (*phase + o).cos());
                    let k = lerp(0.45, 0.85, run) * m;
                    q[W_LEGS + i * 2].x = a * k + if i < 2 { 0.0 } else { 0.05 };
                    q[W_LEGS + i * 2 + 1].x = (c.max(0.0) * 1.1 + 0.05) * m * if i < 2 { 1.0 } else { -0.8 };
                }
                q[W_BODY].x = s(0.6) * 0.13 * run;
                q[W_CHEST].x = -s(0.6) * 0.15 * run;
                q[W_NECK].x = 0.35 * m + (time * 1.7 + self.seed * 9.0).sin() * 0.05;
                q[W_HEAD].x = -0.25 * m;
                q[W_TAIL].x = -0.35 * m;
                q[W_TAIL].y = (time * 3.0 + self.seed * 7.0).sin() * 0.25;
                q[W_TAIL2].y = (time * 3.0 + self.seed * 7.0 - 0.8).sin() * 0.3;
                if let Mind::Strike(a, now, _) = self.mind {
                    // crouch, spring, snap
                    let k = &self.kind.attacks[a];
                    let u = now / k.clip.hit;
                    let (crouch, leap) = (ease(0.0, 0.55, u) * ease(0.85, 0.6, u), ease(0.6, 0.95, u) * ease(2.2, 1.2, u));
                    q[W_BODY].x += crouch * 0.22 - leap * 0.30;
                    q[W_NECK].x += crouch * 0.5 - leap * 0.7;
                    q[W_HEAD].x += -crouch * 0.4 + leap * 0.5;
                    for i in 0..2 {
                        q[W_LEGS + i * 2].x += -leap * 1.1 - crouch * 0.4;
                        q[W_LEGS + 4 + i * 2].x += leap * 0.8 + crouch * 0.3;
                    }
                }
                if matches!(self.mind, Mind::Dead(_)) {
                    q = [Vec3::ZERO; W_BONES];
                    q[W_NECK].x = 0.5;
                }
                for (a, b) in t.iter_mut().zip(q) {
                    *a = a.lerp(b, 1.0 - (-16.0 * dt).exp());
                }
            }
        }
    }
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>, a: &'a super::Assets, time: f32, eye: Vec3) {
        let flash = if self.flash > 0.0 { [1.0, 1.0, 1.0, 0.75] } else if self.chill > 0.0 { [0.55, 0.80, 1.0, 0.35] } else { [0.0; 4] };
        let gone = if let Mind::Dead(t) = self.mind { t } else { 0.0 };
        let feet = self.pos - v3(0., (gone - 3.0).max(0.0) * 0.5, 0.);
        match &self.form {
            Form::Slime { mesh, hop } => {
                // squash and stretch
                let (mut up, mut tall) = (hop.sin().max(0.0) * 0.16, 1.0 + hop.sin() * 0.11);
                if let Mind::Strike(_, t, _) = self.mind {
                    let hit = self.kind.attacks[0].clip.hit;
                    let u = t / hit;
                    let crouch = ease(0.0, 0.35, u) * ease(0.55, 0.40, u);
                    let fly = ((u - 0.45) / 0.55).clamp(0.0, 1.0);
                    up = (fly * PI).sin() * 1.7;
                    tall = 1.0 - crouch * 0.42 + (fly * PI).sin() * 0.28 - bump(u, 1.06, 0.10) * 0.45;
                }
                if gone > 0.0 {
                    tall = lerp(1.0, 0.12, ease(0.0, 0.35, gone));
                    up = 0.0;
                }
                let w = 0.86 / tall.max(0.1).sqrt();
                let m = Mat4::trs(feet + v3(0., up, 0.), Quat::axis(Vec3::Y, self.yaw), v3(w.min(1.8), tall * 0.86, w.min(1.8)));
                s.fixed.push(Fixed { mesh: &a.slimes[*mesh], model: m, centre: self.mid(), radius: 1.6, shadow: true, two_sided: false, flash });
            }
            Form::Person(p) => {
                p.draw(s, time, eye);
                if let Some(w) = self.kind.weapon {
                    let k = if self.boss && w == Weapon::Dagger { Weapon::Club } else { w };
                    let m = p.hold(WEAPON) * Mat4::trs(Vec3::ZERO, Quat::ID, Vec3::ONE * if self.kind.sort == Sort::Goblin { 1.3 } else { 1.0 });
                    s.fixed.push(Fixed { mesh: &a.weapons[&k], model: m, centre: self.mid(), radius: 2.0, shadow: true, two_sided: true, flash });
                }
            }
            Form::Warden { bones, .. } => {
                if !bones.is_empty() {
                    s.figures.push(Figure { mesh: &a.warden, bones: bones.clone(), face: None, mood: [1.0, 1.0, 0.0, 0.0], flash, centre: self.mid() });
                }
            }
            Form::Wolf { turn: t, .. } => {
                let lie = ease(0.0, 0.4, gone);
                let root = Mat4::trs(feet + v3(0., lie * 0.16, 0.), Quat::axis(Vec3::Y, self.yaw) * Quat::axis(v3(0., 0., 1.), lie * 1.45), Vec3::ONE * 1.12);
                let up = if let Mind::Strike(0, now, _) = self.mind { bump(now / self.kind.attacks[0].clip.hit, 0.85, 0.2) * 0.45 } else { 0.0 };
                s.figures.push(Figure { mesh: &a.wolf.mesh, bones: a.wolf.solve(t, Mat4::at(v3(0., up, 0.)) * root), face: None, mood: [1.0, 1.0, 0.0, 0.0], flash, centre: self.mid() });
            }
        }
    }
}
