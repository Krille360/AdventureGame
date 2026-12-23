//! The game itself: the hero, everyone else, and what happens when they meet.

pub mod folk;
pub mod foes;
pub mod fx;
pub mod hud;
pub mod talk;

use crate::actors::{anim::*, beasts::*, body::*, clips, gear::Weapon, hair, person::*, rig::*};
use crate::input::Input;
use crate::save::*;
use crate::sound::*;
use crate::world::{build::*, data::*, flora::*, ground::*, map::*, sky, town::Spots};
use foes::*;
use folk::*;
use fx::*;
use ink::audio::Audio;
use ink::mesh::*;
use ink::platform::key;
use ink::render::*;
use ink::ui::Col;
use ink::*;
use std::collections::HashMap;
use std::rc::Rc;

pub struct Job {
    pub title: &'static str,
    pub text: &'static str,
    pub goal: &'static str,
    pub prey: Sort,
    /// The name of the one that has to fall, or empty for any.
    pub boss: &'static str,
    pub n: u32,
    pub gold: u32,
    pub xp: u32,
    pub level: u32,
}
/// Work on the board in the Guild.
pub static JOBS: [Job; 7] = [
    Job { title: "Slime Season", text: "They are on the bridge again. They do not pay toll. Remove eight.", goal: "Defeat crowned slimes", prey: Sort::Slime, boss: "", n: 8, gold: 60, xp: 70, level: 1 },
    Job { title: "Teeth in the Dark", text: "Five wolves with frost on their breath and nothing in their stomachs.", goal: "Defeat rime wolves", prey: Sort::Wolf, boss: "", n: 5, gold: 95, xp: 130, level: 2 },
    Job { title: "Colander Trouble", text: "The goblins of the Warren have taken every pot in the eastern farms. Bring back quiet.", goal: "Defeat goblins", prey: Sort::Goblin, boss: "", n: 7, gold: 130, xp: 190, level: 3 },
    Job { title: "Chief Snagrat", text: "He signs his letters “King of Pots”. Goblin Warren, to the north-east.", goal: "Defeat Chief Snagrat", prey: Sort::Goblin, boss: "Chief Snagrat", n: 1, gold: 260, xp: 320, level: 4 },
    Job { title: "Red Scarves", text: "They rob travellers east of the city and are very polite about it.", goal: "Defeat bandits", prey: Sort::Bandit, boss: "", n: 6, gold: 240, xp: 300, level: 5 },
    Job { title: "Thirty Orcs, One Toothbrush", text: "Bloodtusk Warcamp, by the south road. Thin them out.", goal: "Defeat orc warriors", prey: Sort::Orc, boss: "", n: 6, gold: 360, xp: 460, level: 7 },
    Job { title: "General Bloodtusk", text: "He has a drum, a plan and no sense of humour. Bring friends or bring potions.", goal: "Defeat General Bloodtusk", prey: Sort::Orc, boss: "General Bloodtusk", n: 1, gold: 900, xp: 900, level: 9 },
];
pub const BLADES: [&str; 4] = ["Guild steel", "Ironheart edge", "Moon-forged", "Dawnbreaker"];
pub const ARMOUR: [&str; 4] = ["Travel clothes", "Hidden mail", "Runed lining", "Dragonweave"];
pub const PRICES: [u32; 3] = [120, 420, 1100];

pub struct Assets {
    pub slimes: Vec<gl::Mesh>,
    pub wolf: Beast,
    pub warden: gl::Mesh,
    pub warden_rig: Rc<Rig>,
    pub weapons: HashMap<Weapon, gl::Mesh>,
    pub scabbard: gl::Mesh,
    pub monsters: Vec<(Sort, bool, Rc<Cast>)>,
    pub folk: Vec<Rc<Cast>>,
    pub chest: gl::Mesh,
    pub lid: gl::Mesh,
    pub dummy: gl::Mesh,
    pub orb: gl::Mesh,
}
impl Assets {
    /// Draws what somebody of a calling carries. `out` means the blade is drawn.
    pub fn carry<'a>(&'a self, p: &Person, class: Class, out: bool, s: &mut Scene<'a>) {
        let mut put = |mesh: &'a gl::Mesh, model: Mat4| s.fixed.push(Fixed { mesh, model, centre: p.pos, radius: 2.5, shadow: true, two_sided: true, flash: [0.0; 4] });
        if class == Class::Mage {
            return put(&self.weapons[&Weapon::Staff], p.hold(WEAPON));
        }
        let hip = p.cast.rig.at.hip.x;
        // hangs at the left side, a little back, and swings with the hips
        let rest = p.hold(HIPS) * Mat4::trs(v3(0.150 + hip * 0.45, 0.115, 0.03), Quat::axis(v3(1., 0., 0.), PI + 0.62) * Quat::axis(v3(0., 0., 1.), 0.10), Vec3::ONE);
        put(&self.scabbard, rest);
        put(&self.weapons[&Weapon::Sword], if out { p.hold(WEAPON) } else { rest });
    }
    /// The quick part. The figures are filled in as they are finished.
    pub fn new() -> Assets {
        let mut stone = Build { female: false, muscle: 1.0, ..Default::default() };
        stone.jaw = 0.5;
        let rig = Rig::new(Body::new(stone).at);
        let wood = hex(0x8a5a3a);
        let gold = hex(0xdba544);
        let mut c = Builder::new();
        c.cube(v3(0., 0.25, 0.), v3(0.95, 0.50, 0.62), wood, mat::WOOD);
        for x in [-0.36, 0.36] {
            c.next().cube(v3(x, 0.25, 0.), v3(0.10, 0.53, 0.66), gold, mat::METAL);
        }
        c.next().cube(v3(0., 0.42, 0.32), v3(0.16, 0.18, 0.05), gold, mat::METAL);
        let mut l = Builder::new();
        l.push(Mat4::trs(v3(-0.475, 0., 0.31), Quat::axis(v3(0., 0., 1.), -PI / 2.0), Vec3::ONE));
        let half: Vec<(f32, f32)> = vec![(0.0, 0.0), (0.31, 0.0), (0.31, 0.95), (0.0, 0.95)];
        l.lathe(Vec3::ZERO, &half, 16, wood.lit(1.05), mat::WOOD);
        l.pop();
        for x in [-0.36, 0.36] {
            l.next().push(Mat4::trs(v3(x - 0.05, 0., 0.31), Quat::axis(v3(0., 0., 1.), -PI / 2.0), Vec3::ONE)).lathe(Vec3::ZERO, &[(0.0, 0.0), (0.33, 0.0), (0.33, 0.10), (0.0, 0.10)], 16, gold, mat::METAL).pop();
        }
        let mut d = Builder::new();
        d.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.36, 0.0), (0.34, 0.10), (0.06, 0.16), (0.06, 0.80), (0.0, 0.80)], 10, hex(0x6a4a3a), mat::WOOD);
        d.next().lathe(v3(0., 0.72, 0.), &[(0.0, 0.0), (0.20, 0.02), (0.26, 0.25), (0.25, 0.55), (0.10, 0.72), (0.0, 0.74)], 12, hex(0xd9bf7c), mat::CLOTH);
        d.next().ball(v3(0., 1.62, 0.), v3(0.15, 0.17, 0.15), hex(0xe2cb8c), mat::CLOTH, 8);
        d.next().bar(v3(-0.62, 1.30, 0.), v3(0.62, 1.30, 0.), 0.07, 0.07, 7, hex(0xc9ae6a), mat::CLOTH);
        for y in [0.95, 1.22] {
            d.next().lathe(v3(0., y, 0.), &[(0.24, 0.0), (0.275, 0.02), (0.24, 0.05)], 12, hex(0x7a5038), mat::WOOD);
        }
        let mut o = Builder::new();
        o.ball(Vec3::ZERO, Vec3::ONE, Rgb(255, 255, 255), mat::GLOW, 8);
        Assets {
            slimes: [0x5b9ec4, 0x6bb0a0, 0x8f86c9].map(|c| slime(hex(c))).into(),
            wolf: wolf(),
            warden: golem(&rig),
            warden_rig: Rc::new(rig),
            weapons: [Weapon::Sword, Weapon::Staff, Weapon::Axe, Weapon::Spear, Weapon::Dagger, Weapon::Club].into_iter().map(|w| (w, w.build())).collect(),
            scabbard: crate::actors::gear::scabbard(),
            monsters: Vec::new(),
            folk: Vec::new(),
            chest: c.upload(),
            lid: l.upload(),
            dummy: d.upload(),
            orb: o.upload(),
        }
    }
}
pub struct World {
    pub still: Vec<Still>,
    pub solids: Solids,
    pub ground: Ground,
    pub flora: Flora,
    pub spots: Spots,
    pub lamps: Vec<Vec3>,
    pub chimneys: Vec<Vec3>,
    pub labels: Vec<(Vec3, &'static str, &'static str)>,
    /// How far each dummy leans just now.
    pub dummies: Vec<(Vec3, f32, f32)>,
}
impl World {
    pub fn new() -> World {
        let (mut k, spots) = crate::world::town::build();
        let take = |v: &mut Vec<Vec3>| std::mem::take(v);
        let (lamps, chimneys) = (take(&mut k.lamps), take(&mut k.chimneys));
        let labels = std::mem::take(&mut k.labels);
        let trees = std::mem::take(&mut k.trees);
        let (still, mut solids) = k.finish();
        for c in &CHESTS {
            solids.block(Block { x: c[0], z: c[1], a: 0.5, b: 0.5, h: 0.7, round: true });
        }
        for d in &spots.dummies {
            solids.block(Block { x: d.x, z: d.z, a: 0.35, b: 0.35, h: 1.7, round: true });
        }
        let dummies = spots.dummies.iter().map(|p| (*p, 0.0, 0.0)).collect();
        World { still, solids, ground: Ground::new(), flora: Flora::new(trees), spots, lamps, chimneys, labels, dummies }
    }
}

pub struct Hero {
    pub who: Person,
    pub class: Class,
    pub life: f32,
    pub max: f32,
    pub mana: f32,
    pub wind: f32,
    pub cool: [f32; 3],
    pub late: f32,
    vy: f32,
    pub air: bool,
    vel: Vec3,
    combo: usize,
    again: bool,
    landed: bool,
    since: f32,
    skill: Option<usize>,
    dodge: f32,
    dodge_dir: Vec3,
    pub guard: f32,
    guard_at: f32,
    push: Vec3,
    pub dead: f32,
    calm: f32,
    dash: (Vec3, f32),
}
pub struct Shot {
    p: Vec3,
    v: Vec3,
    life: f32,
    dmg: f32,
    r: f32,
    size: f32,
    c: Rgb,
    chill: bool,
}
pub struct View {
    pub yaw: f32,
    pub pitch: f32,
    pub far: f32,
    now: f32,
    pub shake: f32,
    pivot: Vec3,
    pub fov: f32,
}
pub enum Near {
    Folk(usize),
    Board,
    Chest(usize),
}
pub struct Play {
    pub save: Save,
    pub hero: Hero,
    pub foes: Vec<Foe>,
    pub folk: Vec<Folk>,
    shots: Vec<Shot>,
    pub fx: Fx,
    pub view: View,
    pub time: f32,
    pub hour: f32,
    pub near: Option<Near>,
    /// Lines that appear in the middle for a moment.
    pub tells: Vec<(String, f32)>,
    pub banner: Option<(String, String, f32)>,
    pub zone: &'static str,
    pub talk: Option<talk::Talk>,
    pub open: hud::Page,
    pub hitstop: f32,
    rng: Rng,
    grow: f32,
    spawn: f32,
    camps: HashMap<usize, f32>,
    chimney: f32,
    saved: f32,
    music: Vec<(u32, f32)>,
    nature: [(u32, f32); 3],
    step: usize,
    pub fight: f32,
    chat: f32,
    pub mini: hud::Mini,
}
fn full(level: u32, class: Class, armour: u32) -> f32 {
    let base = if class == Class::Swordsman { 130.0 } else { 100.0 };
    base + 15.0 * (level - 1) as f32 + 25.0 * armour as f32
}
pub fn need(level: u32) -> u32 {
    40 + level * level * 22
}
type Noise<'a> = (&'a Audio, &'a Bank, f32);

impl Play {
    pub fn new(save: Save, cast: Rc<Cast>, a: &Assets, w: &World) -> Play {
        let mut rng = Rng::new((save.xp + save.gold * 7 + 3) | 1);
        let mut who = Person::new(cast, if save.class == Class::Mage { Stance::Staff } else { Stance::Sword }, 0.3);
        let p = save.pos;
        who.pos = v3(p[0], w.solids.height(p[0], p[1]), p[1]);
        who.yaw = PI;
        let max = full(save.level, save.class, save.armour);
        let pivot = who.pos + v3(0., 1.5, 0.);
        let folk = settle(&a.folk, &w.spots, &mut rng);
        let hero = Hero { who, class: save.class, life: max, max, mana: 100.0, wind: 100.0, cool: [0.0; 3], late: 1.0, vy: 0.0, air: false, vel: Vec3::ZERO, combo: 0, again: false, landed: true, since: 9.0, skill: None, dodge: 0.0, dodge_dir: Vec3::ZERO, guard: 0.0, guard_at: 0.0, push: Vec3::ZERO, dead: 0.0, calm: 9.0, dash: (Vec3::ZERO, 0.0) };
        let hour = save.hour;
        Play {
            save,
            hero,
            foes: Vec::new(),
            folk,
            shots: Vec::new(),
            fx: Fx::new(),
            view: View { yaw: PI, pitch: -0.16, far: 4.4, now: 4.4, shake: 0.0, pivot, fov: 0.95 },
            time: 0.0,
            hour,
            near: None,
            tells: Vec::new(),
            banner: None,
            zone: "",
            talk: None,
            open: hud::Page::None,
            hitstop: 0.0,
            rng,
            grow: 0.0,
            spawn: 0.0,
            camps: HashMap::new(),
            chimney: 0.0,
            saved: 20.0,
            music: Vec::new(),
            nature: [(0, 0.0); 3],
            step: 0,
            fight: 0.0,
            chat: 0.0,
            mini: hud::Mini::default(),
        }
    }
    pub fn tell(&mut self, s: impl Into<String>) {
        self.tells.push((s.into(), 4.2));
        if self.tells.len() > 4 {
            self.tells.remove(0);
        }
    }
    pub fn store(&mut self) {
        let p = self.hero.who.pos;
        self.save.pos = [p.x, p.z];
        self.save.hour = self.hour;
        self.save.write();
    }
    fn noise(&self, n: Noise, w: &Wave, at: Vec3, gain: f32, rate: f32) {
        let d = at - self.view.pivot;
        let l = d.len();
        if l > 42.0 {
            return;
        }
        let right = v3(-self.view.yaw.cos(), 0., self.view.yaw.sin());
        let pan = if l > 1.0 { d.dot(right) / l * 0.8 } else { 0.0 };
        n.0.play(w, gain * n.2 / (1.0 + l * 0.13), pan, rate);
    }
    fn power(&self) -> f32 {
        let s = &self.save;
        (if s.class == Class::Swordsman { 23.0 } else { 20.0 }) * (1.0 + 0.10 * (s.level - 1) as f32) * (1.0 + 0.22 * s.blade as f32)
    }
    pub fn learn(&mut self, xp: u32, n: Noise) {
        self.save.xp += xp;
        while self.save.xp >= need(self.save.level) && self.save.level < 60 {
            self.save.xp -= need(self.save.level);
            self.save.level += 1;
            let h = &mut self.hero;
            h.max = full(self.save.level, self.save.class, self.save.armour);
            h.life = h.max;
            h.mana = 100.0;
            let p = h.who.pos;
            self.banner = Some((format!("Level {}", self.save.level), "Life restored. You hit harder.".into(), 3.2));
            self.fx.ring(p, hex(0xffe08a), 2.2, 26);
            for i in 0..26 {
                let a = i as f32 * 2.4;
                self.fx.drift(p + v3(a.sin() * 0.7, 0.1, a.cos() * 0.7), v3(0., 1.6 + (i % 5) as f32 * 0.4, 0.), 0.12, 0.0, -0.4, 1.3, hex(0xffe08a), 1.0, Shape::Spark);
            }
            n.0.play(&n.1.level, 0.6 * n.2, 0.0, 1.0);
        }
    }
    /// The nearest foe in front of the hero, as the camera sees it.
    fn aim(&self, reach: f32, wide: f32) -> Option<usize> {
        let p = self.hero.who.pos;
        let score = |f: &Foe| {
            let d = f.pos - p;
            let off = turn(self.view.yaw, d.yaw()).abs();
            let l = d.flat() - f.kind.r;
            (l < reach && off < wide).then_some(l + off * 2.6)
        };
        self.foes.iter().enumerate().filter(|f| !f.1.dead()).filter_map(|(i, f)| score(f).map(|s| (i, s))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|f| f.0)
    }
    /// Damage to everyone within a shape. Gives how many were hit.
    #[allow(clippy::too_many_arguments)]
    fn strike(&mut self, from: Vec3, yaw: f32, reach: f32, half: f32, dmg: f32, push: f32, heavy: bool, chill: bool, n: Noise, w: &mut World) -> usize {
        let mut hit = 0;
        for i in 0..self.foes.len() {
            let f = &self.foes[i];
            let d = f.pos - from;
            if f.dead() || d.flat() > reach + f.kind.r || d.y.abs() > 2.6 || half < 3.0 && d.flat() > 0.7 && turn(yaw, d.yaw()).abs() > half {
                continue;
            }
            hit += 1;
            self.wound(i, dmg, from, push, heavy, chill, n);
        }
        for d in &mut w.dummies {
            let q = d.0 - from;
            if q.flat() < reach + 0.4 && (half >= 3.0 || turn(yaw, q.yaw()).abs() < half) {
                hit += 1;
                d.1 = 0.5;
                d.2 = q.yaw();
                let p = d.0 + v3(0., 1.2, 0.);
                self.fx.pop(p + v3(0., 0.7, 0.), format!("{}", dmg.round()), [1.0, 0.95, 0.8, 1.0], 30.0);
                self.fx.puff(p, hex(0xe8d08a), 5, 0.18, 1.6);
                self.noise(n, &n.1.hit[0], p, 0.6, 1.0);
            }
        }
        if hit > 0 {
            self.hitstop = if heavy { 0.085 } else { 0.045 };
            self.view.shake = self.view.shake.max(if heavy { 0.30 } else { 0.12 });
        }
        hit
    }
    #[allow(clippy::too_many_arguments)]
    fn wound(&mut self, i: usize, dmg: f32, from: Vec3, push: f32, heavy: bool, chill: bool, n: Noise) {
        let crit = self.rng.f() < 0.12;
        let dmg = dmg * self.rng.range(0.92, 1.08) * if crit { 1.8 } else { 1.0 };
        let f = &mut self.foes[i];
        if chill {
            f.chill(2.6);
        }
        let last = f.hurt(dmg, from, push, heavy || crit);
        let (mid, head, blood, sort) = (f.mid(), f.head(), hex(f.kind.blood), f.kind.sort);
        self.fight = 6.0;
        self.fx.burst(mid, if chill { hex(0x9fe0ff) } else { hex(0xfff0c0) }, if heavy { 0.75 } else { 0.5 });
        self.fx.sparks(mid, blood.mix(hex(0xffffff), 0.25), if heavy { 12 } else { 7 }, 4.5);
        self.fx.pop(head, format!("{}{}", dmg.round(), if crit { "!" } else { "" }), if crit { [1.0, 0.62, 0.22, 1.0] } else { [1.0, 0.97, 0.88, 1.0] }, if crit { 46.0 } else { 32.0 });
        let r = self.rng.range(0.9, 1.12);
        self.noise(n, &n.1.hit[(r * 100.0) as usize % 2], mid, 0.9, r);
        if sort == Sort::Slime {
            self.noise(n, &n.1.squish, mid, 0.5, r);
        } else if sort == Sort::Warden {
            self.noise(n, &n.1.stone, mid, 0.5, r * 1.3);
        }
        if last {
            self.felled(i, n);
        }
    }
    fn felled(&mut self, i: usize, n: Noise) {
        let f = &self.foes[i];
        let (k, name, boss, p, camp) = (f.kind, f.name.clone(), f.boss, f.mid(), f.camp);
        let m = if boss { 5 } else { 1 };
        let gold = (k.gold as f32 * self.rng.range(0.7, 1.4)) as u32 * m;
        self.save.gold += gold;
        self.fx.puff(p, hex(k.blood), 14, 0.35, 2.4);
        self.fx.pop(p + v3(0., 1.0, 0.), format!("+{} xp", k.xp * m), [0.62, 0.86, 1.0, 1.0], 26.0);
        self.noise(n, &n.1.coin, p, 0.5, 1.0);
        if self.rng.f() < 0.07 || boss {
            self.save.potions += 1;
            self.tell("Found a healing potion");
        }
        if let (true, Some(c)) = (boss, camp) {
            self.camps.insert(c, self.time + 900.0);
        }
        self.learn(k.xp * m, n);
        // the story
        if self.save.quest == 1 && k.sort == Sort::Slime && self.save.count < 3 {
            self.save.count += 1;
            self.tell(if self.save.count < 3 { format!("Stolen crowns: {} of 3", self.save.count) } else { "All three crowns. Report back to Mira.".into() });
            if self.save.count == 3 {
                n.0.play(&n.1.quest, 0.5 * n.2, 0.0, 1.0);
            }
        }
        if self.save.quest == 2 && k.sort == Sort::Warden && self.save.count == 0 {
            self.save.count = 1;
            self.tell("The rune comes loose. Bring it to Sir Leon at the castle.");
            n.0.play(&n.1.quest, 0.5 * n.2, 0.0, 1.0);
        }
        if let Some((j, c)) = &mut self.save.job {
            let job = &JOBS[*j];
            if job.prey == k.sort && (job.boss.is_empty() || job.boss == name) && *c < job.n {
                *c += 1;
                let line = if *c < job.n { format!("{}: {} of {}", job.title, c, job.n) } else { format!("{} is done. Collect the reward at the board.", job.title) };
                if *c == job.n {
                    n.0.play(&n.1.quest, 0.5 * n.2, 0.0, 1.0);
                }
                self.tell(line);
            }
        }
    }
    fn hurt_hero(&mut self, dmg: f32, from: Vec3, push: f32, foe: Option<usize>, n: Noise) {
        let h = &mut self.hero;
        if h.dead > 0.0 || h.dodge > 0.08 {
            if h.dodge > 0.08 && h.dead == 0.0 {
                let p = h.who.pos + v3(0., 2.0, 0.);
                self.fx.pop(p, "Dodged".into(), [0.75, 0.95, 1.0, 1.0], 26.0);
            }
            return;
        }
        let d = from - h.who.pos;
        let facing = turn(h.who.yaw, d.yaw()).abs() < 1.3;
        let p = h.who.pos + v3(0., 1.3, 0.);
        let mut dmg = dmg * (1.0 - 0.09 * self.save.armour as f32);
        if h.guard > 0.5 && facing {
            if self.time - h.guard_at < 0.24 {
                // just in time: nothing gets through and the other one reels
                self.fx.burst(p + d.norm() * 0.6, hex(0xfff3b0), 1.0);
                self.fx.sparks(p + d.norm() * 0.6, hex(0xffe08a), 16, 6.0);
                self.noise(n, &n.1.parry, p, 1.0, 1.0);
                if let Some(f) = foe {
                    self.foes[f].stagger(1.3);
                }
                self.hero.mana = (self.hero.mana + 20.0).min(100.0);
                self.hitstop = 0.11;
                self.fx.pop(p + v3(0., 0.9, 0.), "Parry!".into(), [1.0, 0.9, 0.5, 1.0], 38.0);
                return;
            }
            dmg *= 0.25;
            self.fx.sparks(p + d.norm() * 0.5, hex(0xffe08a), 6, 4.0);
            self.noise(n, &n.1.parry, p, 0.5, 0.8);
        }
        let h = &mut self.hero;
        h.life -= dmg;
        h.calm = 0.0;
        h.push -= v3(d.x, 0., d.z).norm() * push;
        h.who.flash = [1.0, 0.35, 0.30, 0.6];
        h.who.anim.mood = crate::actors::face::PAIN;
        h.who.anim.mood_for = 0.5;
        if h.guard < 0.5 && h.skill.is_none() && dmg > 6.0 {
            h.who.anim.play(&clips::HURT, 1.0);
            h.landed = true;
            h.again = false;
        }
        self.view.shake = self.view.shake.max(0.35);
        self.fight = 7.0;
        self.fx.pop(p + v3(0., 0.8, 0.), format!("{}", dmg.round()), [1.0, 0.36, 0.32, 1.0], 34.0);
        let female = self.save.look.build.female;
        self.noise(n, if female { &n.1.hurt } else { &n.1.grunt }, p, 0.7, 1.0);
        if self.hero.life <= 0.0 {
            self.hero.life = 0.0;
            self.hero.dead = 0.01;
            self.hero.guard = 0.0;
            self.hero.skill = None;
            self.hero.who.anim.play(&clips::DIE, 1.0);
            n.0.play(&n.1.death, 0.8 * n.2, 0.0, 1.0);
        }
    }
    pub fn drink(&mut self, n: Noise) {
        if self.hero.dead > 0.0 {
            return;
        }
        if self.save.potions == 0 {
            return self.tell("No potions left. Doctor Verdigris sells more.");
        }
        if self.hero.life >= self.hero.max - 1.0 {
            return self.tell("You are already in full health.");
        }
        self.save.potions -= 1;
        let heal = 45.0 + self.hero.max * 0.35;
        self.hero.life = (self.hero.life + heal).min(self.hero.max);
        let p = self.hero.who.pos;
        for i in 0..14 {
            let a = i as f32 * 2.4;
            self.fx.drift(p + v3(a.sin() * 0.5, 0.3, a.cos() * 0.5), v3(0., 1.5, 0.), 0.10, 0.0, -0.2, 0.9, hex(0x8af0a0), 1.0, Shape::Spark);
        }
        self.fx.pop(p + v3(0., 2.0, 0.), format!("+{}", heal.round()), [0.55, 1.0, 0.62, 1.0], 34.0);
        n.0.play(&n.1.drink, 0.6 * n.2, 0.0, 1.0);
    }
    fn rise(&mut self, w: &World) {
        let lost = self.save.gold * 8 / 100;
        self.save.gold -= lost;
        let g = w.spots.counters.iter().find(|c| c.0 == "guild").map_or(v3(0., CITY.h, 34.), |c| c.2);
        let h = &mut self.hero;
        h.who.pos = v3(g.x + 3.0, CITY.h, g.z);
        h.who.yaw = PI / 2.0;
        h.who.anim.clip = None;
        h.life = h.max;
        h.mana = 100.0;
        h.dead = 0.0;
        h.air = false;
        h.vy = 0.0;
        h.push = Vec3::ZERO;
        self.view.yaw = PI / 2.0;
        self.view.pivot = h.who.pos + v3(0., 1.5, 0.);
        self.foes.clear();
        self.tell(if lost > 0 { format!("Mira drags you home to the Guild. {lost} gold went to the healer.") } else { "Mira drags you home to the Guild.".into() });
        self.store();
    }

    /// One moment of the world. `busy` means a window is open and the hands are elsewhere.
    pub fn update(&mut self, dt: f32, input: &Input, busy: bool, w: &mut World, a: &Assets, n: Noise) {
        let real = dt;
        let dt = if self.hitstop > 0.0 {
            self.hitstop -= dt;
            dt * 0.06
        } else {
            dt
        };
        self.time += dt;
        self.hour = (self.hour + dt / 60.0) % 24.0;
        self.fight -= dt;
        self.chat = if self.talk.is_some() { (self.chat + real * 2.6).min(1.0) } else { 0.0 };
        let wind = v3(0.8 + 0.7 * (self.time * 0.43).sin(), 0.0, 0.45 + 0.5 * (self.time * 0.31).cos());
        let free = !busy && self.hero.dead == 0.0;
        if !busy {
            self.view.yaw -= input.look[0] * 0.0024;
            self.view.pitch = (self.view.pitch - input.look[1] * 0.0021).clamp(-1.35, 1.05);
            self.view.far = (self.view.far - input.wheel * 0.45).clamp(1.7, 9.0);
        }
        self.steer(dt, input, free, w, n);
        self.fight(dt, input, free, w, n);
        let p = self.hero.who.pos;
        let h = &mut self.hero;
        let ready = self.fight > 0.0;
        let gait = Gait { speed: h.vel.flat(), air: h.air, guard: h.guard, ready };
        h.who.anim.grip = ready || h.who.anim.clip.is_some_and(|c| c.hit > 0.0) || h.class == Class::Mage;
        h.who.anim.stance = if h.class == Class::Mage { Stance::Staff } else if ready || h.guard > 0.1 { Stance::Sword } else { Stance::None };
        for f in &mut h.who.flash {
            *f = damp(*f, 0.0, 12.0, dt);
        }
        h.who.update(dt, self.time, gait, wind - h.vel * 0.55, true);
        if h.who.anim.step && !h.air {
            self.step += 1;
            let stone = in_city(p.x, p.z, 0.0) && street(p.x, p.z) < 0.3 || hall_at(p.x, p.z).is_some();
            let s = if stone { &n.1.step } else { &n.1.grass };
            let r = 0.92 + 0.16 * self.rng.f();
            self.noise(n, &s[self.step % 2], p, 0.38, r);
            if gait.speed > 6.5 && !stone {
                self.fx.puff(p + v3(0., 0.1, 0.), hex(0xd8c8a0), 2, 0.12, 0.5);
            }
        }
        if self.hero.who.anim.trailing() && self.hero.class == Class::Swordsman {
            let (e0, e1) = Weapon::Sword.edge();
            let (a, b) = (self.hero.who.at(WEAPON, v3(0., e0, 0.)), self.hero.who.at(WEAPON, v3(0., e1, 0.)));
            self.fx.blade(a, b);
        }
        for d in &mut w.dummies {
            d.1 = (d.1 - dt).max(0.0);
        }
        self.others(dt, w, a, wind, n);
        self.fly(dt, w, n);
        self.moods(dt, w, n);
        self.fx.eye = self.camera().eye;
        self.fx.update(dt);
        self.look(real, w);
        self.touch(input, free, w, n);
        self.tells.iter_mut().for_each(|t| t.1 -= real);
        self.tells.retain(|t| t.1 > 0.0);
        if let Some(b) = &mut self.banner {
            b.2 -= real;
            if b.2 < 0.0 {
                self.banner = None;
            }
        }
        let z = zone(p.x, p.z);
        if z != self.zone {
            // a new name on the map, unless something more important is shown
            if self.banner.is_none() && !z.is_empty() {
                self.banner = Some((z.into(), if haven(p.x, p.z) < 0.0 { "Safe ground".into() } else { String::new() }, 2.6));
            }
            self.zone = z;
        }
        if self.hero.dead > 0.0 {
            self.hero.dead += real;
            if self.hero.dead > 4.6 {
                self.rise(w);
            }
        }
        self.saved -= real;
        if self.saved < 0.0 && self.fight <= 0.0 && self.hero.dead == 0.0 && !self.hero.air {
            self.saved = 25.0;
            self.store();
        }
        self.grow -= real;
        if self.grow < 0.0 {
            self.grow = 0.35;
            w.flora.update(p, &mut w.solids, 1);
        }
        w.ground.update(p, false);
    }
    fn steer(&mut self, dt: f32, input: &Input, free: bool, w: &World, n: Noise) {
        let h = &mut self.hero;
        let (f, r) = (Vec3::heading(self.view.yaw), v3(-self.view.yaw.cos(), 0., self.view.yaw.sin()));
        let [x, z] = if free { input.axis() } else { [0.0; 2] };
        let mut want = f * z + r * x;
        let run = free && input.held.contains(&key::LSHIFT) && h.wind > 1.0 && h.guard < 0.5 && z > -0.1;
        let wade = h.who.pos.y < WATER - 0.35;
        let mut top = if run { 8.4 } else { 5.0 };
        if wade {
            top *= 0.55;
        }
        if h.guard > 0.3 {
            top = 2.2;
        }
        let striking = h.who.anim.clip.is_some_and(|c| c.hit > 0.0 && h.who.anim.t < c.dur * 0.72);
        if striking {
            top = if h.air { 3.0 } else { 1.0 };
        }
        want *= top;
        if run && want.flat() > 1.0 {
            h.wind = (h.wind - 9.0 * dt).max(0.0);
        } else {
            h.wind = (h.wind + 24.0 * dt).min(100.0);
        }
        // roll out of the way
        if free && input.hit.contains(&key::F) && h.dodge <= 0.0 && h.wind > 18.0 && !h.air {
            h.wind -= 18.0;
            h.dodge = 0.46;
            h.dodge_dir = if want.flat() > 0.1 { want.norm() } else { Vec3::heading(h.who.yaw) * -1.0 };
            let back = want.flat() <= 0.1;
            if !back {
                h.who.yaw = h.dodge_dir.yaw();
            }
            h.who.anim.play(if back { &clips::FLIP } else { &clips::ROLL }, 1.0);
            h.skill = None;
            h.landed = true;
            h.again = false;
            let p = h.who.pos;
            self.noise(n, &n.1.roll, p, 0.7, 1.0);
            self.fx.puff(p + v3(0., 0.15, 0.), hex(0xd8c8a0), 6, 0.22, 1.2);
        }
        let h = &mut self.hero;
        let k = if h.air { 2.2 } else { 11.0 };
        if h.dodge > 0.0 {
            h.dodge -= dt;
            h.vel = h.dodge_dir * lerp(4.0, 11.5, (h.dodge / 0.46).clamp(0.0, 1.0));
        } else {
            h.vel = h.vel.lerp(want, 1.0 - (-k * dt).exp());
        }
        if h.dash.1 > 0.0 {
            h.dash.1 -= dt;
            let v = h.dash.0 * dt;
            w.solids.walk(&mut h.who.pos, v.x, v.z, 0.36);
        }
        if free && input.hit.contains(&key::SPACE) && !h.air && h.dodge <= 0.0 && !striking {
            h.vy = 6.6;
            h.air = true;
            let p = h.who.pos;
            self.noise(n, &n.1.swing[1], p, 0.25, 0.7);
        }
        let h = &mut self.hero;
        let v = (h.vel + h.push) * dt;
        h.push *= (-7.0 * dt).exp();
        w.solids.walk(&mut h.who.pos, v.x, v.z, 0.36);
        // nobody walks through anybody
        for f in self.foes.iter().filter(|f| !f.dead()) {
            let d = h.who.pos - f.pos;
            let (l, room) = (d.flat(), f.kind.r * 0.75 + 0.32);
            if l < room && l > 0.01 && d.y.abs() < 1.5 && h.dodge <= 0.0 {
                let q = d * ((room - l) / l);
                w.solids.walk(&mut h.who.pos, q.x, q.z, 0.36);
            }
        }
        let g = w.solids.height(h.who.pos.x, h.who.pos.z);
        if h.air {
            h.vy -= 18.0 * dt;
            h.who.pos.y += h.vy * dt;
            if h.who.pos.y <= g {
                h.who.pos.y = g;
                h.air = false;
                let fast = -h.vy;
                h.vy = 0.0;
                if fast > 5.0 && h.skill.is_none() {
                    h.who.anim.play(&clips::LAND, 1.5);
                    let p = h.who.pos;
                    self.fx.puff(p + v3(0., 0.1, 0.), hex(0xd8c8a0), 5, 0.2, 1.0);
                    self.noise(n, &n.1.step[0], p, 0.7, 0.8);
                }
            }
        } else if g < h.who.pos.y - 0.6 {
            h.air = true;
            h.vy = 0.0;
        } else {
            h.who.pos.y = damp(h.who.pos.y, g, 22.0, dt);
        }
        let h = &mut self.hero;
        if h.dodge <= 0.0 && !striking {
            let to = if h.guard > 0.3 { Some(self.view.yaw) } else if want.flat() > 0.3 { Some(want.yaw()) } else { None };
            if let Some(y) = to {
                h.who.yaw += turn(h.who.yaw, y) * (1.0 - (-13.0 * dt).exp());
            }
        }
        // the head turns to where the camera looks, as far as a neck goes
        let off = turn(h.who.yaw, self.view.yaw);
        let look = if off.abs() < 1.5 && self.fight <= 0.0 { off.clamp(-0.8, 0.8) } else { 0.0 };
        h.who.anim.look[0] = damp(h.who.anim.look[0], look, 5.0, dt);
        h.who.anim.look[1] = damp(h.who.anim.look[1], if look != 0.0 { (-self.view.pitch * 0.5).clamp(-0.4, 0.4) } else { 0.0 }, 5.0, dt);
    }
    fn fight(&mut self, dt: f32, input: &Input, free: bool, w: &mut World, n: Noise) {
        let sword = self.hero.class == Class::Swordsman;
        {
            let h = &mut self.hero;
            h.calm += dt;
            h.since += dt;
            for c in &mut h.cool {
                *c = (*c - dt).max(0.0);
            }
            h.mana = (h.mana + dt * if sword { 6.5 } else { 9.0 }).min(100.0);
            if h.calm > 6.0 && h.dead == 0.0 {
                h.life = (h.life + h.max * 0.035 * dt).min(h.max);
            }
            h.late = damp(h.late, h.life / h.max, 3.0, dt).max(h.life / h.max);
            let g = free && input.buttons[1] && h.skill.is_none() && h.dodge <= 0.0;
            if g && h.guard < 0.1 {
                h.guard_at = self.time;
            }
            h.guard = damp(h.guard, g as u8 as f32, 18.0, dt);
        }
        if free && input.hit.contains(&key::H) {
            self.drink(n);
        }
        let power = self.power();
        // new blows
        if free && input.pressed[0] && self.hero.dodge <= 0.12 && self.hero.skill.is_none() {
            let busy = self.hero.who.anim.clip.is_some_and(|c| c.hit > 0.0) && self.hero.since < 9.0;
            if busy && !(self.hero.landed && self.hero.who.anim.t > self.hero.who.anim.clip.map_or(0.0, |c| c.dur * 0.62)) {
                self.hero.again = true;
            } else {
                self.swing(n);
            }
        }
        for (i, k) in [key::Z, key::X, key::C].into_iter().enumerate() {
            if free && input.hit.contains(&k) && self.hero.skill.is_none() && self.hero.dodge <= 0.0 {
                self.cast(i, n);
            }
        }
        // where the running clip lands
        let Some(clip) = self.hero.who.anim.clip.filter(|c| c.hit > 0.0 || c.spin[2] > 0.0) else {
            self.hero.skill = None;
            return;
        };
        let t = self.hero.who.anim.t;
        let (p, yaw) = (self.hero.who.pos, self.hero.who.yaw);
        if let Some(s) = self.hero.skill {
            match (sword, s) {
                (true, 1) => {
                    // the whirl cuts several times on its way around
                    if t > 0.12 + self.hero.combo as f32 * 0.20 && self.hero.combo < 4 {
                        self.hero.combo += 1;
                        self.strike(p, yaw, 2.7, 4.0, power * 0.85, 3.0, false, false, n, w);
                        self.noise(n, &n.1.swing[0], p, 0.8, 1.2);
                    }
                }
                _ if t >= clip.hit && !self.hero.landed => {
                    self.hero.landed = true;
                    match (sword, s) {
                        (true, 0) => {
                            let r = self.strike(p, yaw, 3.6, 0.75, power * 2.0, 7.0, true, false, n, w);
                            self.view.shake = self.view.shake.max(if r > 0 { 0.4 } else { 0.1 });
                        }
                        (true, _) => {
                            self.strike(p + Vec3::heading(yaw) * 1.2, yaw, 4.2, 4.0, power * 2.9, 8.0, true, false, n, w);
                            let q = p + Vec3::heading(yaw) * 1.2;
                            self.fx.ring(q, hex(0xe8d8b0), 4.2, 30);
                            self.fx.ring(q, hex(0xffe08a), 2.6, 18);
                            self.noise(n, &n.1.boom, q, 1.0, 1.0);
                            self.view.shake = 0.7;
                        }
                        (false, 0) => {
                            self.strike(p, yaw, 5.2, 4.0, power * 1.5, 5.0, true, true, n, w);
                            self.fx.ring(p, hex(0x9fe0ff), 5.2, 36);
                            for i in 0..40 {
                                let a = i as f32 * 2.399;
                                let d = 5.0 * ((i as f32 + 0.5) / 40.0).sqrt();
                                self.fx.drift(p + v3(a.sin() * d, 0.15, a.cos() * d), v3(0., 1.4, 0.), 0.20, -0.1, 0.8, 0.8, hex(0xc8f0ff), 0.95, Shape::Spark);
                            }
                            self.noise(n, &n.1.parry, p, 0.8, 0.6);
                            self.noise(n, &n.1.boom, p, 0.6, 1.5);
                        }
                        (false, 1) => {
                            let from = self.muzzle();
                            let v = self.toward(from, 30.0) * 15.0;
                            self.shots.push(Shot { p: from, v, life: 2.4, dmg: power * 3.0, r: 3.4, size: 0.34, c: hex(0xff8a3c), chill: false });
                            self.noise(n, &n.1.cast, p, 1.0, 0.7);
                        }
                        (false, _) => {
                            // lightning on up to four of them
                            let mut list: Vec<(f32, usize)> = self.foes.iter().enumerate().filter(|f| !f.1.dead()).map(|(i, f)| ((f.pos - p).flat(), i)).filter(|f| f.0 < 17.0).collect();
                            list.sort_by(|a, b| a.0.total_cmp(&b.0));
                            if list.is_empty() {
                                self.tell("Nothing near enough for lightning.");
                                self.hero.cool[2] = 1.0;
                                self.hero.mana += 45.0;
                            }
                            for (_, i) in list.into_iter().take(4) {
                                let q = self.foes[i].mid();
                                self.fx.bolt(q);
                                self.fx.burst(q, hex(0xcfe0ff), 1.3);
                                self.wound(i, power * 2.2, p, 4.0, true, false, n);
                            }
                            self.noise(n, &n.1.boom, p, 0.9, 1.25);
                            self.view.shake = 0.5;
                        }
                    }
                }
                _ => {}
            }
            return;
        }
        if t >= clip.hit && !self.hero.landed && self.hero.since < 9.0 {
            self.hero.landed = true;
            if sword {
                let m = [1.0, 1.1, 1.75][self.hero.combo];
                let half = [1.25, 1.25, 0.8][self.hero.combo];
                self.strike(p, yaw, 2.45, half, power * m, [2.6, 2.6, 6.5][self.hero.combo], self.hero.combo == 2, false, n, w);
            } else {
                let from = self.muzzle();
                let v = self.toward(from, 26.0) * 25.0;
                self.shots.push(Shot { p: from, v, life: 1.3, dmg: power, r: 0.0, size: 0.15, c: hex(0x7fd6ff), chill: false });
                self.fx.burst(from, hex(0x7fd6ff), 0.35);
                self.noise(n, &n.1.cast, p, 0.5, 1.3);
            }
        }
        if self.hero.again && self.hero.landed && t > clip.dur * 0.60 {
            self.swing(n);
        }
    }
    fn muzzle(&self) -> Vec3 {
        self.hero.who.at(WEAPON, v3(0., 1.08, 0.))
    }
    /// Straight at whatever is aimed at, or where the camera looks.
    fn toward(&self, from: Vec3, reach: f32) -> Vec3 {
        if let Some(i) = self.aim(reach, 0.38) {
            return (self.foes[i].mid() - from).norm();
        }
        let v = &self.view;
        let d = v3(v.yaw.sin() * v.pitch.cos(), v.pitch.sin(), v.yaw.cos() * v.pitch.cos());
        (self.view.pivot + d * 22.0 - from).norm()
    }
    fn face_foe(&mut self, reach: f32) {
        let mut yaw = self.view.yaw;
        let mut step = 0.35;
        if let Some(i) = self.aim(reach, 1.3) {
            let d = self.foes[i].pos - self.hero.who.pos;
            yaw = d.yaw();
            step = (d.flat() - self.foes[i].kind.r - 0.9).clamp(0.0, 1.7);
        }
        self.hero.who.yaw = yaw;
        self.hero.dash = (Vec3::heading(yaw) * (step / 0.13), 0.13);
    }
    fn swing(&mut self, n: Noise) {
        let sword = self.hero.class == Class::Swordsman;
        let h = &mut self.hero;
        h.combo = if h.since < 0.95 { (h.combo + 1) % if sword { 3 } else { 2 } } else { 0 };
        h.since = 0.0;
        h.again = false;
        h.landed = false;
        let c = h.combo;
        if sword {
            self.face_foe(4.4);
            self.fx.trail_colour = [hex(0xbfe4ff), hex(0xbfe4ff), hex(0xffdf8a)][c];
            self.hero.who.anim.play([&clips::SLASH1, &clips::SLASH2, &clips::SLASH3][c], 1.0);
        } else {
            self.hero.who.yaw = self.aim(26.0, 0.38).map_or(self.view.yaw, |i| (self.foes[i].pos - self.hero.who.pos).yaw());
            self.hero.who.anim.play([&clips::BOLT1, &clips::BOLT2][c], 1.0);
        }
        self.fight = self.fight.max(2.2);
        let p = self.hero.who.pos;
        if sword {
            self.noise(n, &n.1.swing[c % 2], p, 0.7, [1.0, 1.08, 0.82][c]);
        }
    }
    fn cast(&mut self, i: usize, n: Noise) {
        let sword = self.hero.class == Class::Swordsman;
        let (cost, cool) = [[(20.0, 3.5), (32.0, 6.0), (50.0, 12.0)], [(26.0, 5.0), (34.0, 4.5), (45.0, 9.0)]][!sword as usize][i];
        if self.hero.cool[i] > 0.0 {
            return;
        }
        if self.hero.mana < cost {
            return self.tell(if sword { "Not enough spirit." } else { "Not enough mana." });
        }
        self.hero.mana -= cost;
        self.hero.cool[i] = cool;
        self.hero.skill = Some(i);
        self.hero.landed = false;
        self.hero.again = false;
        self.hero.combo = 0;
        self.fight = self.fight.max(3.0);
        let p = self.hero.who.pos;
        if sword {
            self.face_foe(7.0);
            self.fx.trail_colour = [hex(0xffb070), hex(0x9fe0ff), hex(0xffe08a)][i];
            let c: &'static Clip = [&clips::LUNGE, &clips::SPIN, &clips::SKYFALL][i];
            self.hero.who.anim.play(c, 1.0);
            let yaw = self.hero.who.yaw;
            match i {
                0 => self.hero.dash = (Vec3::heading(yaw) * 26.0, 0.17),
                1 => self.hero.dash = (Vec3::heading(yaw) * 4.0, 0.8),
                _ => {
                    self.hero.vy = 8.0;
                    self.hero.air = true;
                    self.hero.dash = (Vec3::heading(yaw) * 4.4, 0.6);
                }
            }
            self.noise(n, &n.1.swing[1], p, 0.9, 0.75);
        } else {
            self.hero.who.yaw = self.view.yaw;
            let c: &'static Clip = [&clips::SLAM, &clips::RAISE, &clips::CHANNEL][i];
            self.hero.who.anim.play(c, [1.3, 1.3, 1.7][i]);
            self.noise(n, &n.1.cast, p, 0.7, [0.8, 0.9, 1.1][i]);
        }
    }
    fn fly(&mut self, dt: f32, w: &World, n: Noise) {
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|s| {
            s.life -= dt;
            let steps = 3;
            for _ in 0..steps {
                s.p += s.v * (dt / steps as f32);
                let hit = self.foes.iter().position(|f| !f.dead() && (f.mid() - s.p).flat() < f.kind.r + 0.25 && (s.p.y - f.pos.y) < f.kind.tall * 1.15 && s.p.y > f.pos.y - 0.2);
                let wall = s.p.y < w.solids.height(s.p.x, s.p.z) || w.solids.near(s.p.x, s.p.z).iter().any(|b| s.p.y < soil(b.x, b.z) + b.h && (s.p.x - b.x).abs() < b.a && (s.p.z - b.z).abs() < b.b);
                if hit.is_some() || wall || s.life < 0.0 {
                    let from = s.p - s.v * 0.05;
                    if s.r > 0.0 {
                        for i in 0..self.foes.len() {
                            if !self.foes[i].dead() && (self.foes[i].mid() - s.p).len() < s.r + self.foes[i].kind.r {
                                self.wound(i, s.dmg, from, 6.0, true, s.chill, n);
                            }
                        }
                        self.fx.burst(s.p, hex(0xffd08a), 2.2);
                        self.fx.puff(s.p, hex(0xff8a3c), 18, 0.7, 3.2);
                        self.fx.puff(s.p, hex(0x6a5a5a), 8, 0.8, 1.8);
                        self.fx.sparks(s.p, hex(0xffc060), 22, 8.0);
                        self.noise(n, &n.1.boom, s.p, 1.0, 1.0);
                        self.view.shake = self.view.shake.max(0.5);
                    } else if let Some(i) = hit {
                        self.wound(i, s.dmg, from, 2.0, false, s.chill, n);
                    } else {
                        self.fx.sparks(s.p, s.c, 6, 3.0);
                    }
                    return false;
                }
            }
            let big = s.r > 0.0;
            self.fx.drift(s.p, s.v * -0.04, s.size * if big { 1.5 } else { 1.2 }, -0.6, 0.0, if big { 0.45 } else { 0.24 }, s.c, 0.8, if big { Shape::Puff } else { Shape::Spark });
            true
        });
        shots.append(&mut self.shots);
        self.shots = shots;
    }
    fn others(&mut self, dt: f32, w: &World, a: &Assets, wind: Vec3, n: Noise) {
        let p = self.hero.who.pos;
        let hero = (self.hero.dead == 0.0 && haven(p.x, p.z) > -1.0).then_some(p);
        let near: Vec<(Vec3, f32)> = self.foes.iter().filter(|f| !f.dead()).map(|f| (f.pos, f.kind.r * 0.8)).collect();
        let mut deeds = Vec::new();
        let mut foes = std::mem::take(&mut self.foes);
        for (i, f) in foes.iter_mut().enumerate() {
            let far = (f.pos - p).flat();
            let mut noise = |pick: &dyn Fn(&Bank) -> Wave, at: Vec3, g: f32, r: f32| self.noise(n, &pick(n.1), at, g, r);
            f.update(dt, self.time, i, hero, &w.solids, &near, wind, far < 13.0, &mut deeds, &mut noise);
            if matches!(f.mind, Mind::Chase | Mind::Strike(..)) && far < 22.0 {
                self.fight = self.fight.max(2.0);
            }
        }
        self.foes = foes;
        for d in deeds {
            let Deed::Blow { from, dmg, push, foe } = d;
            self.hurt_hero(dmg, from, push, Some(foe), n);
        }
        self.foes.retain(|f| !matches!(f.mind, Mind::Dead(t) if t > 5.0) && (f.pos - p).flat() < 150.0);
        self.spawn -= dt;
        if self.spawn < 0.0 {
            self.spawn = 1.1;
            self.populate(w, a);
        }
        let mut folk = std::mem::take(&mut self.folk);
        for f in &mut folk {
            f.update(dt, self.time, p, &w.solids, wind, &mut self.rng, self.fight > 0.0);
        }
        self.folk = folk;
    }
    fn make(&mut self, a: &Assets, s: Sort, boss: bool, p: Vec3) -> Option<Foe> {
        let k = kind(s);
        let form = match s {
            Sort::Slime => Form::Slime { mesh: self.rng.below(a.slimes.len()), hop: self.rng.f() * 6.0 },
            Sort::Wolf => Form::Wolf { phase: self.rng.f() * 6.0, turn: [Vec3::ZERO; W_BONES], bones: Vec::new() },
            Sort::Warden => Form::Warden { rig: a.warden_rig.clone(), anim: Box::new(Anim::new(false, Stance::None, self.rng.f())), bones: Vec::new() },
            _ => {
                let l: Vec<&Rc<Cast>> = a.monsters.iter().filter(|m| m.0 == s && m.1 == boss).map(|m| &m.2).collect();
                if l.is_empty() {
                    return None;
                }
                let c = l[self.rng.below(l.len())].clone();
                let st = if s == Sort::Orc { Stance::Axe } else { Stance::Sword };
                Form::Person(Box::new(Person::new(c, st, self.rng.f())))
            }
        };
        Some(Foe::new(k, form, p, &mut self.rng))
    }
    /// Keeps the wilds inhabited: camps where they are marked, and strays in between.
    fn populate(&mut self, w: &World, a: &Assets) {
        let p = self.hero.who.pos;
        for (i, c) in CAMPS.iter().enumerate() {
            let d = (c.x as f32 - p.x).hypot(c.z as f32 - p.z);
            let there = self.foes.iter().filter(|f| f.camp == Some(i)).count();
            if d < 105.0 && there == 0 && self.camps.get(&i).is_none_or(|t| *t < self.time) {
                self.camps.insert(i, self.time + 240.0);
                let s = match c.kind {
                    "orc" => Sort::Orc,
                    "goblin" => Sort::Goblin,
                    _ => Sort::Bandit,
                };
                for j in 0..(c.count / 3).clamp(5, 9) {
                    let ang = j as f32 * 2.399;
                    let r = c.r as f32 * self.rng.range(0.2, 0.75);
                    let (x, z) = (c.x as f32 + ang.sin() * r, c.z as f32 + ang.cos() * r);
                    if let Some(mut f) = self.make(a, s, false, v3(x, w.solids.height(x, z), z)) {
                        f.camp = Some(i);
                        self.foes.push(f);
                    }
                }
                let (x, z) = (c.x as f32, c.z as f32 - 2.4);
                if let Some(f) = self.make(a, s, true, v3(x, w.solids.height(x, z), z)) {
                    let mut f = f.lead(c.boss);
                    f.camp = Some(i);
                    self.foes.push(f);
                }
            } else if there > 0 {
                self.camps.insert(i, self.camps.get(&i).copied().unwrap_or(0.0).max(self.time + 200.0));
            }
        }
        let strays = self.foes.iter().filter(|f| f.camp.is_none() && !f.dead()).count();
        if strays >= 9 {
            return;
        }
        let ang = self.rng.f() * TAU;
        let d = self.rng.range(34.0, 66.0);
        let (x, z) = (p.x + ang.sin() * d, p.z + ang.cos() * d);
        let h = soil(x, z);
        if haven(x, z) < 14.0 || h < WATER + 0.6 || w.solids.blocked(x, z, 1.5) || shore(x as f64, z as f64) < 14.0 || CAMPS.iter().any(|c| (c.x as f32 - x).hypot(c.z as f32 - z) < c.r as f32 + 10.0) {
            return;
        }
        let home = x.hypot(z);
        let night = !(5.5..20.5).contains(&self.hour);
        // the farther from the capital, the worse the company
        let t = self.rng.f() + (home / 900.0).min(0.9);
        let grove = x > 60.0 && z < -60.0 && home < 330.0;
        let b = biome(x as f64, z as f64);
        let s = if grove && self.rng.f() < 0.34 {
            Sort::Warden
        } else if home < 260.0 && !night {
            if self.rng.f() < 0.80 { Sort::Slime } else { Sort::Wolf }
        } else if night || b == Biome::Snow || b == Biome::Deep {
            if self.rng.f() < 0.65 { Sort::Wolf } else { Sort::Goblin }
        } else {
            match () {
                _ if t < 0.5 => Sort::Slime,
                _ if t < 0.8 => Sort::Wolf,
                _ if t < 1.1 => Sort::Goblin,
                _ if t < 1.35 => Sort::Bandit,
                _ if t < 1.7 => Sort::Orc,
                _ => Sort::Warden,
            }
        };
        let pack = match s {
            Sort::Wolf => 1 + self.rng.below(3),
            Sort::Goblin | Sort::Slime => 1 + self.rng.below(3),
            _ => 1,
        };
        for j in 0..pack {
            let q = v3(x + j as f32 * 1.6, 0., z + (j % 2) as f32 * 1.8);
            let q = v3(q.x, w.solids.height(q.x, q.z), q.z);
            if let Some(f) = self.make(a, s, false, q) {
                self.foes.push(f);
            }
        }
    }
    /// Smoke, leaves, fireflies, the fountain, and what one hears.
    fn moods(&mut self, dt: f32, w: &World, n: Noise) {
        let p = self.hero.who.pos;
        let night = sky::env(self.hour, 0.0).night;
        self.chimney -= dt;
        if self.chimney < 0.0 {
            self.chimney = 0.11;
            for c in &w.chimneys {
                if (*c - p).flat() < 85.0 && self.rng.f() < 0.17 {
                    let s = self.rng.range(0.25, 0.45);
                    self.fx.drift(*c, v3(0.5, 1.1, 0.25), s, 0.42, -0.1, 3.6, hex(0xd4cecc), 0.42, Shape::Puff);
                }
            }
            for f in &w.spots.fire {
                if (*f - p).flat() < 40.0 {
                    let s = self.rng.range(0.10, 0.22);
                    self.fx.drift(*f + v3(self.rng.range(-0.25, 0.25), -0.3, self.rng.range(-0.25, 0.25)), v3(0., 1.6, 0.), s, -0.10, -0.6, 0.8, hex(0xffa040), 0.85, Shape::Puff);
                }
            }
            let d = v3(PLAZA[0], CITY.h, PLAZA[1]);
            if (d - p).flat() < 55.0 {
                for i in 0..8 {
                    let a = i as f32 / 8.0 * TAU;
                    self.fx.drift(d + v3(0., 4.0, 0.), v3(a.sin() * 1.15, 2.4, a.cos() * 1.15), 0.075, 0.05, 6.5, 0.95, hex(0xd8f0ff), 0.8, Shape::Puff);
                    self.fx.drift(d + v3(a.sin() * 1.9, 2.45, a.cos() * 1.9), v3(a.sin() * 0.9, 0.3, a.cos() * 0.9), 0.085, 0.08, 6.0, 0.8, hex(0xc4e6fa), 0.75, Shape::Puff);
                }
            }
            if hall_at(p.x, p.z).is_none() {
                let (x, z) = (p.x + self.rng.range(-16., 16.), p.z + self.rng.range(-16., 16.));
                let y = soil(x, z);
                if night > 0.5 {
                    self.fx.drift(v3(x, y + self.rng.range(0.4, 1.8), z), v3(self.rng.range(-0.4, 0.4), 0.15, self.rng.range(-0.4, 0.4)), 0.055, 0.0, -0.02, 2.6, hex(0xf6f3a0), 1.0, Shape::Spark);
                } else {
                    let c = match biome(x as f64, z as f64) {
                        Biome::Autumn | Biome::Wheat => hex(0xd89a4a),
                        Biome::Snow => hex(0xffffff),
                        Biome::Mint => hex(0xf4b8c4),
                        _ => hex(0xa8c86a),
                    };
                    self.fx.drift(v3(x, y + self.rng.range(2.5, 6.0), z), v3(0.9, -0.5, 0.5), 0.055, 0.0, 0.10, 4.5, c, 0.9, Shape::Puff);
                }
            }
        }
        // tunes fade into each other
        if self.music.is_empty() {
            for i in 0..4 {
                match n.1.tune(i) {
                    Some(t) => self.music.push((n.0.repeat(&t, 0.0), 0.0)),
                    None => {
                        self.music.clear();
                        break;
                    }
                }
            }
        }
        let which = if self.fight > 0.0 && self.foes.iter().any(|f| matches!(f.mind, Mind::Chase | Mind::Strike(..))) {
            3
        } else if night > 0.6 {
            2
        } else if in_city(p.x, p.z, 10.0) {
            0
        } else {
            1
        };
        for (i, m) in self.music.iter_mut().enumerate() {
            m.1 = damp(m.1, if i == which { 1.0 } else { 0.0 }, if i == 3 { 1.4 } else { 0.6 }, dt);
            n.0.gain(m.0, m.1 * 0.55 * n.2);
        }
        let inside = hall_at(p.x, p.z).is_some();
        let calls = [(&n.1.wind, if inside { 0.04 } else { 0.16 + (p.y * 0.006).clamp(0.0, 0.3) }), (&n.1.birds, if inside { 0.1 } else { 1.0 - night }), (&n.1.crickets, if inside { 0.0 } else { night })];
        for (s, (wave, g)) in self.nature.iter_mut().zip(calls) {
            if s.0 == 0 {
                s.0 = n.0.repeat(wave, 0.0);
            }
            s.1 = damp(s.1, g, 1.0, dt);
            n.0.gain(s.0, s.1 * n.2);
        }
    }
    /// Silences everything that repeats, when the game is left.
    pub fn hush(&self, a: &Audio) {
        self.music.iter().for_each(|m| a.stop(m.0));
        self.nature.iter().for_each(|m| a.stop(m.0));
    }
    fn look(&mut self, dt: f32, w: &World) {
        let tall = self.hero.who.cast.body.skull.y * self.hero.who.scale;
        let v = &mut self.view;
        let p = self.hero.who.pos + v3(0., tall - 0.10, 0.);
        let k = 1.0 - (-18.0 * dt).exp();
        v.pivot = if (v.pivot - p).len() > 6.0 { p } else { v3(lerp(v.pivot.x, p.x, k), lerp(v.pivot.y, p.y, k * 0.6), lerp(v.pivot.z, p.z, k)) };
        let d = v3(v.yaw.sin() * v.pitch.cos(), v.pitch.sin(), v.yaw.cos() * v.pitch.cos());
        let right = v3(-v.yaw.cos(), 0., v.yaw.sin());
        let side = v.pivot + right * 0.42 * (v.far / 4.4).min(1.2);
        let t = w.solids.clear(v.pivot, side, 0.18);
        let side = v.pivot.lerp(side, t);
        let want = v.far * w.solids.clear(side, side - d * v.far, 0.22);
        v.now = if want < v.now { damp(v.now, want, 26.0, dt) } else { damp(v.now, want, 4.0, dt) };
        v.shake = damp(v.shake, 0.0, 7.0, dt);
        let sprint = ((self.hero.vel.flat() - 5.5) / 3.0).clamp(0.0, 1.0);
        v.fov = damp(v.fov, 0.95 + sprint * 0.10, 5.0, dt);
    }
    pub fn camera(&self) -> Camera {
        let c = self.walk_camera();
        let Some(t) = self.talk.as_ref().filter(|_| self.chat > 0.0) else { return c };
        // beside the hero, looking at whoever speaks
        let f = &self.folk[t.who].who;
        let (a, b) = (self.hero.who.pos, f.pos);
        let d = (b - a).scale(v3(1., 0., 1.)).norm();
        let side = v3(-d.z, 0., d.x);
        let head = b + v3(0., f.cast.body.skull.y * f.scale - 0.02, 0.);
        let eye = head - d * 1.55 + side * 0.62 + v3(0., 0.06, 0.);
        // the paper covers the lower part, so she stands a little above the middle
        let to = head + v3(0., -0.24, 0.) + side * 0.05;
        let k = ease(0.0, 1.0, self.chat);
        Camera { eye: c.eye.lerp(eye, k), to: c.to.lerp(to, k), fov: lerp(c.fov, 0.72, k) }
    }
    fn walk_camera(&self) -> Camera {
        let v = &self.view;
        let d = v3(v.yaw.sin() * v.pitch.cos(), v.pitch.sin(), v.yaw.cos() * v.pitch.cos());
        let right = v3(-v.yaw.cos(), 0., v.yaw.sin());
        let t = self.time * 46.0;
        let s = v.shake * v.shake * 0.22;
        let shake = right * (t.sin() * s) + v3(0., (t * 1.3).cos() * s, 0.);
        let c = v.pivot + right * 0.42 * (v.far / 4.4).min(1.2) * (v.now / v.far).min(1.0) + shake;
        Camera { eye: c - d * v.now.max(0.35), to: c + d, fov: v.fov }
    }
    fn touch(&mut self, input: &Input, free: bool, w: &World, n: Noise) {
        let p = self.hero.who.pos;
        let mut best = 2.9;
        self.near = None;
        for (i, f) in self.folk.iter().enumerate() {
            let d = (f.who.pos - p).flat();
            // a counter between two people is no hindrance to a chat
            let reach = if matches!(f.role, Role::Keeper(_)) { d - 1.2 } else { d };
            if reach < best {
                best = reach;
                self.near = Some(Near::Folk(i));
            }
        }
        if let Some(g) = HALLS.iter().find(|h| h.id == "guild") {
            // the board hangs on the long wall
            let q = Quat::axis(Vec3::Y, g.yaw()).rot(v3(-g.w * 0.5 + 1.2, 0., 1.0));
            let d = (q.x + g.x - p.x).hypot(q.z + g.z - p.z);
            if d < best.min(2.4) {
                best = d;
                self.near = Some(Near::Board);
            }
        }
        for (i, c) in CHESTS.iter().enumerate() {
            let d = (c[0] - p.x).hypot(c[1] - p.z);
            if d < best.min(2.2) && !self.save.chests.contains(&i) {
                best = d;
                self.near = Some(Near::Chest(i));
            }
        }
        let _ = w;
        if !free || !input.hit.contains(&key::E) {
            return;
        }
        match self.near {
            Some(Near::Folk(i)) => self.start_talk(i, n),
            Some(Near::Board) => {
                self.open = hud::Page::Board;
                n.0.play(&n.1.click, 0.5 * n.2, 0.0, 1.0);
            }
            Some(Near::Chest(i)) => {
                self.save.chests.insert(i);
                let gold = 18 + self.rng.below(40) as u32 + (CHESTS[i][0].hypot(CHESTS[i][1]) * 0.05) as u32;
                self.save.gold += gold;
                let luck = self.rng.f() < 0.45;
                if luck {
                    self.save.potions += 1;
                }
                self.tell(if luck { format!("The chest held {gold} gold and a potion") } else { format!("The chest held {gold} gold") });
                let q = v3(CHESTS[i][0], soil(CHESTS[i][0], CHESTS[i][1]) + 0.6, CHESTS[i][1]);
                self.fx.sparks(q, hex(0xffe08a), 22, 3.4);
                self.learn(15, n);
                n.0.play(&n.1.coin, 0.8 * n.2, 0.0, 1.0);
                self.store();
            }
            None => {}
        }
    }

    pub fn env(&self, w: &World) -> Env {
        let mut e = sky::env(self.hour, self.time);
        let p = self.hero.who.pos;
        let inside = hall_at(p.x, p.z).is_some();
        let mut l: Vec<Vec3> = w.lamps.iter().filter(|q| (**q - p).flat() < 46.0).copied().collect();
        l.sort_by(|a, b| (*a - p).len().total_cmp(&(*b - p).len()));
        let by_day: f32 = if inside { 0.62 } else { 0.0 };
        e.lamps = l.iter().take(7).map(|q| [q.x, q.y, q.z, if inside { 13.0 } else { 8.5 } * by_day.max(e.night)]).filter(|q| q[3] > 0.1).collect();
        for s in &self.shots {
            e.lamps.insert(0, [s.p.x, s.p.y, s.p.z, if s.r > 0.0 { 8.0 } else { 4.0 }]);
        }
        e.lamps.truncate(8);
        if inside {
            // light that has bounced around a room
            e.shade = e.shade.lerp(v3(0.93, 0.85, 0.78), 0.75);
        }
        e.push = [p.x, p.y, p.z, 0.9];
        let h = &self.hero;
        e.hurt = if h.dead > 0.0 { 1.0 } else { ease(0.34, 0.08, h.life / h.max) * (0.62 + 0.25 * (self.time * 4.0).sin()) };
        e
    }
    pub fn scene<'a>(&'a self, w: &'a World, a: &'a Assets, eye: Vec3) -> Scene<'a> {
        let mut s = Scene { focus: self.hero.who.pos, ..Default::default() };
        w.ground.draw(&mut s);
        w.flora.draw(&mut s);
        for q in &w.still {
            q.draw(&mut s, eye, 900.0);
        }
        // too close to see past, the hero steps out of the picture
        let close = (eye - self.view.pivot).len() < 0.55 || self.talk.is_some() && self.chat > 0.3;
        if !close {
            self.hero.who.draw(&mut s, self.time, eye);
            self.arms(&self.hero, a, &mut s);
        }
        for f in &self.folk {
            if (f.who.pos - eye).flat() < 80.0 {
                f.who.draw(&mut s, self.time, eye);
                if f.role == Role::Guard {
                    s.fixed.push(Fixed { mesh: &a.weapons[&Weapon::Spear], model: f.who.hold(WEAPON), centre: f.who.pos, radius: 2.5, shadow: true, two_sided: true, flash: [0.0; 4] });
                }
            }
        }
        for f in &self.foes {
            f.draw(&mut s, a, self.time, eye);
        }
        for q in &self.shots {
            let mut c = [q.c.0 as f32 / 255.0, q.c.1 as f32 / 255.0, q.c.2 as f32 / 255.0, 0.65];
            c[0] = c[0].min(1.0);
            s.fixed.push(Fixed { mesh: &a.orb, model: Mat4::trs(q.p, Quat::ID, Vec3::ONE * q.size), centre: q.p, radius: 1.0, shadow: false, two_sided: false, flash: c });
        }
        for (i, c) in CHESTS.iter().enumerate() {
            let p = v3(c[0], 0., c[1]);
            if (p - eye).flat() > 70.0 {
                continue;
            }
            let p = v3(c[0], w.solids.height(c[0], c[1]), c[1]);
            let yaw = i as f32 * 1.7;
            let open = self.save.chests.contains(&i);
            let m = Mat4::trs(p, Quat::axis(Vec3::Y, yaw), Vec3::ONE);
            let lid = m * Mat4::trs(v3(0., 0.50, -0.31), Quat::axis(v3(1., 0., 0.), if open { -1.9 } else { 0.0 }), v3(1.0, 0.75, 1.0));
            for (mesh, model) in [(&a.chest, m), (&a.lid, lid)] {
                s.fixed.push(Fixed { mesh, model, centre: p, radius: 1.5, shadow: true, two_sided: true, flash: [0.0; 4] });
            }
        }
        for d in &w.dummies {
            let k = (d.1 * 22.0).sin() * d.1 * 0.7;
            let m = Mat4::trs(d.0, Quat::axis(Vec3::Y, d.2) * Quat::axis(v3(1., 0., 0.), k), Vec3::ONE);
            s.fixed.push(Fixed { mesh: &a.dummy, model: m, centre: d.0, radius: 2.0, shadow: true, two_sided: false, flash: [0.0; 4] });
        }
        self.fx.draw(&mut s, eye);
        s
    }
    /// The weapon: in the hand when it is needed, otherwise in its scabbard.
    fn arms<'a>(&'a self, h: &'a Hero, a: &'a Assets, s: &mut Scene<'a>) {
        a.carry(&h.who, h.class, h.who.anim.grip, s);
    }
    /// What to do next, in a few words, and where.
    pub fn quest(&self) -> (&'static str, String, Option<Vec3>) {
        let s = &self.save;
        let at = |r: Role| self.folk.iter().find(|f| f.role == r).map(|f| f.who.pos);
        match (s.quest, s.count) {
            (0, _) => ("A Zero at the Guild", "Find Mira inside the Adventure Guild".into(), at(Role::Mira)),
            (1, c) if c < 3 => ("Three Stolen Crowns", format!("Defeat crowned slimes outside the walls  {c} / 3"), Some(v3(0., 0., 205.))),
            (1, _) => ("Three Stolen Crowns", "Report back to Mira".into(), at(Role::Mira)),
            (2, 0) => ("The Knight’s Secret", "Defeat a Rune Warden in Crystal Grove".into(), Some(v3(210., 0., -118.))),
            (2, _) => ("The Knight’s Secret", "Bring the rune to Sir Leon at the castle".into(), at(Role::Leon)),
            _ => ("Wrath of the Dragon", "Vesper has not moved to this version yet. Take work from the board!".into(), None),
        }
    }
    pub fn style_name(&self) -> &'static str {
        hair::STYLES.iter().find(|s| s.0 == self.save.look.style).map_or("", |s| s.1)
    }
    pub fn colour(&self) -> Col {
        [1.0; 4]
    }
}
