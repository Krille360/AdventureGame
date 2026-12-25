//! Everything the six classes can do. `use_skill` starts something, `deed` is what happens during the
//! movement, and shots and zones carry on from there.

use super::combat::*;
use super::fighter::*;
use super::fx::*;
use super::kinds::*;
use super::*;
use crate::actors::clips::*;

const EMBERS: [u32; 3] = [0xfff0b0, 0xf2a03d, 0xd2553a];
const ARCANE: [u32; 3] = [0xc5b3f0, 0x8fb8f0, 0xffffff];
const LIGHT: u32 = 0xfff6d8;

impl Play {
    /// Towards the target if there is one, otherwise where the camera points.
    fn aim_point(&self, id: u32) -> Vec3 {
        self.mark(self.m(id).target).map_or(self.m(id).aim_at, |m| m.mid())
    }
    fn aim_from(&self, id: u32) -> (Vec3, Vec3) {
        let o = self.m(id).muzzle();
        (o, (self.aim_point(id) - o).norm())
    }
    fn bow_aim(&mut self, id: u32, power: f32) -> (Vec3,Vec3) {
        let (origin, mut dir) = self.aim_from(id);
        if id == 0 {
            let spread = self.s.spread(power);
            let angle = self.rng.f()*TAU;
            let radius = self.rng.f().sqrt()*spread;
            let right = dir.cross(Vec3::Y).norm();
            let up = right.cross(dir);
            dir = (dir + (right*angle.cos()+up*angle.sin())*radius).norm();
        }
        (origin,dir)
    }
    /// A place on the ground, no farther away than one can reach.
    pub fn ground_aim(&self, id: u32, reach: f32) -> Vec3 {
        let f = self.m(id);
        let p = self.mark(f.target).map_or(f.aim_at, |m| m.pos);
        let d = p - f.pos;
        let l = d.flat();
        let p = if l > reach { f.pos + v3(d.x, 0., d.z) * (reach / l) } else { p };
        self.ground(p)
    }
    /// Turns to the nearest one in front and steps closer.
    fn engage(&mut self, id: u32, reach: f32) -> f32 {
        let f = self.m(id);
        let (p, yaw, mine) = (f.pos, f.aim_yaw, f.target);
        let best = self
            .prey(id)
            .into_iter()
            .filter(|w| *w == mine || !matches!(w, Who::Folk(_)))
            .filter_map(|w| self.mark(w))
            .filter_map(|m| {
                let (d, off) = ((m.pos - p).flat() - m.r, turn(yaw, (m.pos - p).yaw()).abs());
                (d < reach + 2.2 && off < 1.25).then_some((d + off * 2.0, m))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let (yaw, d) = best.map_or((yaw, 9.0), |(_, m)| ((m.pos - p).yaw(), (m.pos - p).flat() - m.r));
        if d > 1.1 && d <= reach + 1.0 && self.m(id).wish.is_none() {
            self.mm(id).dash_to(yaw, (d - 1.0).clamp(0.5, 1.7), 0.13);
        }
        yaw
    }
    fn s_(&mut self, id: u32, n: &'static str, k: f32) {
        let p = self.m(id).pos;
        self.snd(n, Some(p), k);
    }
    #[allow(clippy::too_many_arguments)]
    fn cut(&mut self, id: u32, r: f32, tilt: f32, c: u32, flip: f32, arc: f32, width: f32, life: f32, h: f32) {
        let (p, y) = (self.m(id).pos, self.m(id).yaw);
        self.fx.crescent(p, y, r, tilt, c, life, flip, h, arc, width);
    }
    fn step(&mut self, id: u32, d: f32, t: f32, immune: f32, roll: bool, skill: &'static str) {
        let f = self.mm(id);
        let yaw = if skill == "swordsman.dodge" { f.yaw } else { f.wish.filter(|w| w.flat() > 0.1).map_or(f.yaw, |w| w.yaw()) };
        f.buffer = None;
        f.stop();
        f.action = None;
        f.guard = 0.0;
        f.dash_to(yaw, d, t);
        f.immune = f.immune.max(immune);
        let p = f.pos;
        if roll {
            self.act(id, skill, &ROLL, Do { face: Some(yaw), lock: t + 0.1, walk: 0.4, ..Default::default() });
        } else {
            f.yaw = yaw;
        }
        self.snd("dash", Some(p), 1.0);
        self.fx.puff(p, &[0xe5dcc6], Cloud { n: 7, size: 0.24, speed: 2.0, ..Default::default() });
        if id == 0 {
            self.fx.speed = 0.35;
        }
    }
    /// Friends within reach: companions, and wounded townsfolk.
    fn mates(&self, id: u32, r: f32) -> Vec<Who> {
        let p = self.m(id).pos;
        let mut l: Vec<Who> = self.men.iter().filter(|a| a.alive && a.rogue == Who::None && a.helper.is_none() && (a.id == id || (a.pos - p).flat() < r)).map(|a| a.who()).collect();
        // where players fight each other, a blessing is for oneself
        let own = self.m(id).peer.is_none();
        l.retain(|w| *w == Who::Man(id) || if own { !self.quarrel(*w) } else { !self.quarrel(Who::Man(id)) || self.is_peer(*w) });
        l.extend(self.folk.iter().filter(|a| a.c.active && !a.c.dead && a.c.hp < a.c.max && a.foe == Who::None && (a.c.pos - p).flat() < r).map(|a| a.who()));
        l
    }
    fn men_near(&self, p: Vec3, r: f32) -> Vec<u32> {
        self.men.iter().filter(|a| a.alive && a.rogue == Who::None && a.helper.is_none() && (a.pos - p).flat() < r).map(|a| a.id).collect()
    }
    /// Lays a blessing on everyone nearby, with a sign on the ground under each.
    fn enhance(&mut self, id: u32, r: f32, c: u32, put: &[(&'static str, f32)]) {
        for w in self.mates(id, r) {
            let Who::Man(i) = w else { continue };
            for (b, t) in put {
                self.mm(i).buffs.insert(b, *t);
            }
            let p = self.m(i).pos;
            self.rune(p, 1.7, c, 1.4, Paint::Magic, 0.8);
            self.fx.pillar(p, 0.75, 4.0, c, 0.6);
        }
    }
    fn dim(&mut self, t: f32) {
        self.dim = self.dim.max(t);
    }
    fn wait_zone(&mut self, kind: &'static str, id: u32, p: Vec3, life: f32) {
        self.zone(Zone { kind, owner: id, pos: p, life, every: 99.0, yaw: self.m(id).yaw, ..Default::default() });
    }
    fn burn_pool(&mut self, id: u32, p: Vec3, r: f32, life: f32) {
        let mark = self.pool(p, r, 0xd2653a, life);
        self.zone(Zone { kind: "fire", owner: id, pos: p, r, life, every: 0.5, mark, ..Default::default() });
    }
    fn deny(&mut self, id: u32, t: &'static str) -> bool {
        if id == 0 {
            let p = self.m(0).pos;
            self.popup(p, t, "dim");
        }
        false
    }

    /// Starts a skill. Says no if there is nothing to use it on.
    pub fn use_skill(&mut self, id: u32, skill: &'static str) -> bool {
        let k = skill;
        let d = Do::default;
        let f = self.m(id);
        let (pos, yaw, aim, target, combo_t, combo, max) = (f.pos, f.yaw, f.aim_yaw, f.target, f.combo_t, f.combo, f.max);
        let combo = if combo_t > 0.0 { combo } else { 0 };
        let _ = yaw;
        match k {
            // ================= Swordsman =================
            "swordsman.lmb" => {
                let y = self.engage(id, 2.6);
                let f = self.mm(id);
                f.combo = (combo + 1) % 3;
                f.combo_t = 1.0;
                let last = combo == 2;
                self.act(id, k, [&SLASH1, &SLASH2, &SLASH3][combo], Do { face: Some(y), lock: if last { 0.5 } else { 0.27 }, walk: 0.2, at: vec![(if last { 0.27 } else { 0.13 }, combo as u8)], ..d() });
            }
            "swordsman.rmb" => {
                self.act(id, k, &PARRY, Do { lock: 0.34, walk: 0.1, ..d() });
                self.mm(id).parry = 0.3;
                self.s_(id, "swing", 0.5);
            }
            "swordsman.z" => {
                let y = self.mark(target).map_or(aim, |m| (m.pos - pos).yaw());
                self.mm(id).dash_to(y, 9.0, 0.17);
                self.act(id, k, &LUNGE, Do { face: Some(y), lock: 0.34, walk: 0.0, immune: 0.4, ..d() });
                self.s_(id, "dash", 1.0);
                self.s_(id, "swingHeavy", 1.0);
                self.fx.speed = 0.8;
                self.zone(Zone { kind: "flash", owner: id, pos, spot: pos, tied: true, life: 0.2, every: 0.016, ..Default::default() });
            }
            "swordsman.x" => self.act(id, k, &SPIN, Do { lock: 0.85, walk: 0.75, armor: true, at: vec![(0.1, 0), (0.33, 1), (0.56, 2), (0.78, 3)], ..d() }),
            "swordsman.c" => {
                self.mm(id).buffs.insert("haste", 8.0);
                self.act(id, k, &ROAR, Do { speed: 1.8, lock: 0.35, ..d() });
                self.s_(id, "cast", 1.0);
                self.rune(pos, 2.0, 0xe08a6a, 0.8, Paint::Magic, 0.8);
                self.fx.pillar(pos, 0.9, 3.5, 0xe08a6a, 0.5);
            }
            "swordsman.q" => {
                let y = self.engage(id, 5.0);
                self.mm(id).vy = 13.0;
                self.act(id, k, &SKYFALL, Do { face: Some(y), lock: 1.05, walk: 0.3, immune: 1.1, at: vec![(0.05, 0), (0.62, 1), (0.74, 2)], ..d() });
            }
            "swordsman.dodge" => self.step(id, 5.2, 0.15, 0.28, false, k),
            "swordsman.wave" => self.act(id, k, &SLASH3, Do { lock: 0.42, walk: 0.2, speed: 1.2, at: vec![(0.22, 0)], ..d() }),
            "swordsman.fangs" => {
                let y = self.engage(id, 5.0);
                self.mm(id).dash_to(y, 4.0, 0.14);
                self.act(id, k, &SLASH1, Do { face: Some(y), lock: 0.75, walk: 0.1, armor: true, immune: 0.25, at: vec![(0.12, 0), (0.34, 1), (0.6, 2)], ..d() });
            }
            "swordsman.moon" => {
                let y = self.engage(id, 2.8);
                self.act(id, k, &RISING, Do { face: Some(y), lock: 0.4, walk: 0.0, at: vec![(0.14, 0)], ..d() });
            }
            "swordsman.cuts" => {
                let l = self.round(id, pos, 15.0);
                if l.is_empty() {
                    return self.deny(id, "No enemies near");
                }
                self.act(id, k, &LUNGE, Do { lock: 1.7, speed: 0.4, walk: 0.0, immune: 1.9, ..d() });
                self.mm(id).hidden = 1.6;
                self.dim(1.6);
                self.s_(id, "blink", 1.0);
                self.zone(Zone { kind: "cuts", owner: id, pos, spot: pos, life: 1.6, every: 0.1, hit: l.iter().map(|m| m.who).collect(), ..Default::default() });
            }
            // ================= Heavy Knight =================
            "knight.lmb" => {
                if self.m(id).guard > 0.5 {
                    let y = self.engage(id, 1.6);
                    self.act(id, k, &BASH, Do { face: Some(y), lock: 0.42, armor: true, at: vec![(0.2, 9)], ..d() });
                    return true;
                }
                let y = self.engage(id, 2.8);
                let f = self.mm(id);
                let i = combo % 2;
                f.combo = (i + 1) % 2;
                f.combo_t = 1.6;
                let second = i == 1;
                self.act(id, k, if second { &HEAVY2 } else { &HEAVY1 }, Do { face: Some(y), lock: if second { 0.95 } else { 0.72 }, walk: 0.15, armor: true, at: if second { vec![(0.4, 0), (0.58, 2)] } else { vec![(0.28, 0), (0.46, 1)] }, ..d() });
            }
            "knight.rmb" => self.s_(id, "land", 1.0),
            "knight.z" => {
                self.mm(id).dash = Some((Vec3::heading(aim) * 17.0, 0.7));
                self.act(id, k, &CHARGE, Do { face: Some(aim), lock: 0.74, walk: 0.0, armor: true, immune: 0.3, ..d() });
                self.s_(id, "dash", 1.0);
                self.zone(Zone { kind: "charge", owner: id, pos, yaw: aim, tied: true, life: 0.7, every: 0.03, ..Default::default() });
            }
            "knight.x" => {
                let y = self.engage(id, 3.0);
                self.act(id, k, &HEAVY2, Do { face: Some(y), lock: 1.0, walk: 0.0, armor: true, at: vec![(0.58, 0)], ..d() });
            }
            "knight.c" => self.act(id, k, &ROAR, Do { lock: 0.7, armor: true, at: vec![(0.32, 0)], ..d() }),
            "knight.q" => {
                let p = self.ground_aim(id, 12.0);
                self.act(id, k, &RAISE, Do { lock: 0.9, walk: 0.0, armor: true, speed: 0.8, ..d() });
                self.s_(id, "cast", 1.0);
                self.rune(p, 7.0, 0xf0c987, 1.7, Paint::Magic, 0.8);
                let y = self.m(id).yaw;
                self.fx.things.push(Thing { prop: Prop::Judge, p: p + v3(0., 2.2, 0.), q: Quat::axis(Vec3::Y, y + PI / 2.0), s: Vec3::ONE, c: hex(0xf3d48f), glow: -0.85, t: 0.0, life: 1.5, motion: Motion::Drop(15.0, 0.69) });
                self.wait_zone("judge", id, p, 1.04);
            }
            "knight.dodge" => {
                let y = self.m(id).wish.filter(|w| w.flat() > 0.1).map_or(aim, |w| w.yaw());
                let f = self.mm(id);
                f.guard = 0.0;
                f.dash_to(y, 4.0, 0.22);
                self.act(id, k, &CHARGE, Do { face: Some(y), lock: 0.32, walk: 0.0, speed: 2.2, armor: true, immune: 0.16, at: vec![(0.44, 0)], ..d() });
                self.s_(id, "dash", 1.0);
            }
            "knight.lionroar" => self.act(id, k, &ROAR, Do { lock: 0.9, walk: 0.0, armor: true, at: vec![(0.32, 0)], ..d() }),
            "knight.disc" => self.act(id, k, &HURL, Do { speed: 1.5, lock: 0.5, walk: 0.1, armor: true, at: vec![(0.37, 0)], ..d() }),
            "knight.banner" => self.act(id, k, &SLAM, Do { lock: 0.6, walk: 0.0, armor: true, at: vec![(0.36, 0)], ..d() }),
            // ================= Hunter =================
            "hunter.knife" => {
                self.act(id,k,&SLASH1,Do { lock:0.32, walk:0.85, at:vec![(0.15,0)], ..d() });
            }
            "hunter.lmb" => {
                let speed = if id==0 { self.s.bow_speed() } else { 0.95 };
                self.act(id, k, &DRAW, Do { speed, lock: 0.0, walk: 1.0, ..d() });
                self.mm(id).draw = Some(0.0);
                self.s_(id, "draw", 0.6);
            }
            "hunter.rmb" | "hunter.x" | "hunter.bomb" | "hunter.volley" => {
                let speed = if id==0 { self.s.bow_speed() } else { 1. };
                self.act(id,k,&DRAW,Do {speed,lock:0.67,walk:0.62,at:vec![(0.64,0)],..d()});
                self.s_(id,"draw",0.6);
            }
            "hunter.z" => self.act(id, k, &DROP, Do { lock: 0.4, walk: 0.1, at: vec![(0.25, 0)], ..d() }),
            "hunter.c" => {
                let Some(t) = self.mark(target) else { return self.deny(id, "Aim at a target") };
                self.act(id, k, &BOLT2, Do { lock: 0.25, ..d() });
                self.voice("hare", "alert", pos, 0.8);
                let o = self.m(id).muzzle();
                self.shots.push(Shot { kind: ShotKind::Skill(k), src: Who::Man(id), pos: o, vel: (t.mid() - o).norm() * 26.0 + v3(0., 5., 0.), homing: target, steer: 7.0, r: 0.5, life: 4.0, ghost: true, prop: Prop::Falcon, ..Default::default() });
            }
            "hunter.q" => {
                let speed = if id==0 { self.s.bow_speed() } else { 1. };
                self.act(id, k, &DRAW, Do { speed, lock: 0.75, walk: 0.1, at: vec![(0.7, 0)], ..d() });
                self.s_(id, "draw", 1.0);
                self.s_(id, "cast", 1.0);
                self.rune(pos, 2.2, 0xf2a03d, 0.9, Paint::Magic, 0.8);
            }
            "hunter.dodge" => {
                self.mm(id).draw = None;
                self.step(id, 6.0, 0.3, 0.36, true, k);
                self.mm(id).gain(8.0);
            }
            "hunter.wolf" => {
                self.dismiss(id);
                self.act(id, k, &BOLT2, Do { lock: 0.4, ..d() });
                self.voice("wolf", "alert", pos, 1.0);
                let p = self.m(id).front(-3.0, 0.0);
                self.fx.puff(p + v3(0., 0.6, 0.), &[0xcbb99c], Cloud { n: 14, size: 0.5, speed: 2.0, ..Default::default() });
                self.call(id, Helper::Wolf, p);
            }
            // ================= Mage =================
            "mage.lmb" => {
                let f = self.mm(id);
                f.combo ^= 1;
                let c = f.combo & 1 == 1;
                self.act(id, k, if c { &BOLT1 } else { &BOLT2 }, Do { lock: 0.25, walk: 0.7, at: vec![(0.12, 0)], ..d() });
            }
            "mage.rmb" => {
                let first = self.mark(target).or_else(|| self.round(id, pos, 16.0).first().copied());
                let Some(t) = first.filter(|m| (m.pos - pos).flat() < 26.0 + m.r) else { return self.deny(id, "No target in reach") };
                self.act(id, k, &BOLT1, Do { lock: 0.32, face: Some((t.pos - pos).yaw()), at: vec![(0.12, 0)], ..d() });
                self.mm(id).near = t.who;
            }
            "mage.z" => self.act(id, k, &SLAM, Do { lock: 0.6, walk: 0.0, at: vec![(0.36, 0)], ..d() }),
            "mage.x" => {
                let p = self.ground_aim(id, 32.0);
                self.act(id, k, &RAISE, Do { lock: 0.75, walk: 0.0, ..d() });
                self.s_(id, "cast", 1.0);
                self.meteor(id, p, 5.0, 1.15);
            }
            "mage.c" => {
                self.mm(id).shield = max * 0.45;
                self.act(id, k, &RAISE, Do { lock: 0.3, speed: 1.6, walk: 0.5, ..d() });
                self.s_(id, "heal", 1.0);
                self.rune(pos, 1.9, 0x8fb8f0, 1.2, Paint::Magic, 0.8);
            }
            "mage.q" => {
                let c = self.ground_aim(id, 24.0);
                self.act(id, k, &CHANNEL, Do { lock: 2.1, walk: 0.0, armor: true, immune: 0.6, still: true, ..d() });
                self.s_(id, "cast", 1.4);
                self.rune(pos, 3.0, 0xc5b3f0, 2.6, Paint::Magic, 0.8);
                self.rune(c, 12.0, 0xc5b3f0, 4.0, Paint::Magic, 0.35);
                self.dim(3.4);
                self.zone(Zone { kind: "starfall", owner: id, pos: c, life: 3.7, every: 0.16, ..Default::default() });
            }
            "mage.dodge" => {
                let f = self.m(id);
                let delta = f.aim_at - pos;
                let range = delta.flat().min(8.0);
                if range < 0.35 { return self.deny(id, "Aim farther away"); }
                let dir = Vec3::heading(delta.yaw());
                let mut end = pos;
                let mut left = range;
                while left > 0.001 {
                    let step = left.min(0.16);
                    let mut q = end;
                    if self.w.solids.walk(&mut q, dir.x * step, dir.z * step, f.r * 0.9) { break; }
                    let landing = self.ground(q) + Vec3::Y * f.air;
                    if (landing.y - end.y).abs() > 0.60 { break; }
                    end = landing;
                    left -= step;
                }
                if (end-pos).flat() < 0.30 { return self.deny(id, "Blink blocked"); }
                self.s_(id, "blink", 1.0);
                let f = self.mm(id);
                f.action = None;
                f.dash = None;
                f.vel = Vec3::ZERO;
                f.pos = end;
                f.yaw = dir.yaw();
                f.immune = 0.3;
                for at in [pos,end] {
                    self.fx.puff(at + Vec3::Y, &ARCANE, Cloud { n: 16, size: 0.3, spread: 0.5, speed: 2.0, ..Default::default() });
                }
            }
            "mage.lance" => self.act(id, k, &BOLT1, Do { lock: 0.3, walk: 0.4, at: vec![(0.12, 0)], ..d() }),
            "mage.wall" => {
                let p = self.ground_aim(id, 20.0);
                self.mm(id).hop.z = 0.0;
                self.act(id, k, &RAISE, Do { lock: 0.55, walk: 0.0, ..d() });
                self.zone(Zone { kind: "wall", owner: id, pos: p, yaw: (p - pos).yaw(), life: 0.4, every: 99.0, ..Default::default() });
            }
            "mage.well" => {
                let p = self.ground_aim(id, 24.0);
                self.act(id, k, &RAISE, Do { lock: 0.6, walk: 0.0, ..d() });
                self.s_(id, "cast", 1.3);
                self.fx.things.push(Thing { prop: Prop::Orb, p: p + v3(0., 1.6, 0.), q: Quat::ID, s: Vec3::ONE * 0.9, c: hex(0x3a2a5a), glow: 0.4, t: 0.0, life: 3.1, motion: Motion::Grow });
                self.rune(p, 7.0, 0x9a7fe0, 3.1, Paint::Magic, 3.0);
                self.zone(Zone { kind: "well", owner: id, pos: p, life: 3.0, every: 0.5, ..Default::default() });
            }
            "mage.mend" => {
                self.act(id, k, &RAISE, Do { lock: 0.5, walk: 0.3, speed: 1.3, ..d() });
                self.s_(id, "heal", 1.2);
                let m = self.m(id).m;
                for i in self.men_near(pos, 9.0) {
                    let n = self.m(i).max * 0.3 * m;
                    self.heal(i, n, false);
                    let f = self.mm(i);
                    (f.burn, f.sick) = (0.0, 0.0);
                    let p = f.pos;
                    self.rune(p, 1.8, 0xa6d98f, 1.2, Paint::Magic, 0.8);
                    for _ in 0..7 {
                        self.fx.icon(p + v3(0., 1., 0.), Shape::Cross, 0xa6d98f, Icon { size: 0.4, spread: 0.8, life: 1.0, ..Default::default() });
                    }
                }
            }
            "mage.tempest" => {
                self.act(id, k, &CHANNEL, Do { lock: 0.8, speed: 1.6, walk: 0.0, immune: 0.4, ..d() });
                self.s_(id, "cast", 1.5);
                self.dim(7.0);
                self.zone(Zone { kind: "tempest", owner: id, pos, tied: true, life: 7.0, every: 0.24, ..Default::default() });
            }
            "mage.beam" => {
                let p = self.ground_aim(id, 26.0);
                self.act(id, k, &RAISE, Do { lock: 0.45, walk: 0.3, speed: 1.4, ..d() });
                self.s_(id, "cast", 1.3);
                self.dim(4.0);
                self.zone(Zone { kind: "beam", owner: id, pos: p, life: 4.0, every: 0.25, ..Default::default() });
            }
            "mage.renew" => {
                self.act(id, k, &BOLT2, Do { lock: 0.3, walk: 0.6, ..d() });
                self.s_(id, "heal", 0.9);
                for w in self.mates(id, 11.0) {
                    if let Who::Man(i) = w {
                        self.mm(i).buffs.insert("renew", 8.0);
                    } else if let Some(c) = self.creature(w) {
                        c.hp = (c.hp + c.max * 0.3).min(c.max);
                    }
                    let p = self.pos_of(w).unwrap_or(pos);
                    self.rune(p, 1.4, 0x8fdc9a, 1.4, Paint::Magic, 0.8);
                    for _ in 0..4 {
                        self.fx.icon(p + v3(0., 1., 0.), Shape::Cross, 0x8fdc9a, Icon { size: 0.34, spread: 0.7, life: 1.1, ..Default::default() });
                    }
                }
            }
            "mage.aegis" => {
                self.act(id, k, &RAISE, Do { lock: 0.4, speed: 1.5, walk: 0.4, ..d() });
                self.s_(id, "cast", 1.0);
                self.s_(id, "heal", 0.7);
                let m = self.m(id).m.min(2.0);
                for i in self.men_near(pos, 12.0) {
                    let f = self.mm(i);
                    f.shield = f.shield.max(f.max * 0.33 * m);
                    let p = f.pos;
                    self.rune(p, 1.8, 0x8fb8f0, 1.6, Paint::Magic, 0.8);
                    self.fx.pillar(p, 0.8, 3.0, 0xbfe3ff, 0.5);
                }
            }
            "mage.blessing" => {
                self.act(id, k, &RAISE, Do { lock: 0.45, speed: 1.4, walk: 0.3, ..d() });
                self.s_(id, "learn", 0.8);
                self.enhance(id, 12.0, 0xf0d27a, &[("might", 15.0), ("crit", 15.0)]);
            }
            "mage.swift" => {
                self.act(id, k, &BOLT1, Do { lock: 0.3, walk: 0.7, ..d() });
                self.s_(id, "dash", 1.2);
                self.enhance(id, 13.0, 0xbfe3ec, &[("haste2", 12.0), ("flow", 12.0)]);
            }
            "mage.purify" => {
                self.act(id, k, &CLAP, Do { lock: 0.5, walk: 0.2, speed: 1.6, ..d() });
                self.s_(id, "heal", 1.0);
                self.s_(id, "glass", 0.4);
                let m = self.m(id).m;
                for i in self.men_near(pos, 11.0) {
                    let f = self.mm(i);
                    (f.burn, f.sick, f.slow, f.stun) = (0.0, 0.0, 0.0, 0.0);
                    let (n, p) = (f.max * 0.12 * m, f.pos);
                    self.heal(i, n, false);
                    self.shock(p, 2.2, 0xffffff, 0.4);
                }
            }
            "mage.sanctuary" => {
                self.act(id, k, &CHANNEL, Do { lock: 0.8, speed: 1.6, walk: 0.0, immune: 0.5, ..d() });
                self.s_(id, "cast", 1.4);
                self.s_(id, "learn", 1.0);
                self.fx.things.push(Thing { prop: Prop::Dome, p: pos, q: Quat::ID, s: Vec3::ONE * 7.5, c: hex(0xfff2b8), glow: -0.22, t: 0.0, life: 9.0, motion: Motion::Still });
                self.rune(pos, 7.5, 0xf0d27a, 9.0, Paint::Magic, 0.3);
                self.zone(Zone { kind: "sanctuary", owner: id, pos, life: 9.0, every: 0.5, ..Default::default() });
            }
            "mage.edge" => {
                let f = self.mm(id);
                f.edge = (f.edge + 1) % 3;
                let i = f.edge;
                let (b, c, n, s) = [("kindled", 0xffb04a, "FIRE", "fire"), ("rimed", 0xbfe8f5, "FROST", "ice"), ("charged", 0xa8c8ff, "STORM", "zap")][i];
                self.act(id, k, &RAISE, Do { lock: 0.4, speed: 1.5, walk: 0.5, ..d() });
                self.s_(id, s, 1.1);
                for w in self.mates(id, 12.0) {
                    if let Who::Man(i) = w {
                        self.mm(i).buffs.retain(|b, _| !matches!(*b, "kindled" | "rimed" | "charged"));
                    }
                }
                self.enhance(id, 12.0, c, &[(b, 20.0)]);
                if id == 0 {
                    self.popup(pos, n, "gold");
                }
            }
            "mage.feather" => {
                self.act(id, k, &BOLT2, Do { lock: 0.3, walk: 0.7, ..d() });
                self.s_(id, "dash", 1.1);
                self.enhance(id, 12.0, 0xdff6ff, &[("feather", 25.0)]);
            }
            "mage.stone" => self.act(id, k, &SLAM, Do { lock: 0.5, walk: 0.2, speed: 1.4, at: vec![(0.3, 0)], ..d() }),
            "mage.growth" => {
                self.act(id, k, &RAISE, Do { lock: 0.5, speed: 1.3, walk: 0.3, ..d() });
                self.s_(id, "cast", 0.7);
                let t = match target {
                    Who::Man(i) if self.m(i).rogue == Who::None => i,
                    _ => id,
                };
                let f = self.mm(t);
                f.buffs.insert("giant", 14.0);
                f.buffs.insert("might", 14.0);
                f.buffs.remove("tiny");
                let p = f.pos;
                self.rune(p, 1.7, 0xf0b27a, 1.4, Paint::Magic, 0.8);
                self.fx.explode(p + v3(0., 1., 0.), 2.0, &[0xfff0d8, 0xf0b27a, 0xb5763f]);
            }
            "mage.hearth" => {
                self.zones.iter_mut().filter(|z| z.kind == "hearth" && z.owner == id).for_each(|z| z.gone = true);
                self.act(id, k, &BOLT1, Do { lock: 0.3, walk: 0.7, ..d() });
                self.s_(id, "fire", 0.6);
                self.s_(id, "learn", 0.5);
                self.zone(Zone { kind: "hearth", owner: id, pos, spot: pos, tied: true, life: 120.0, every: 0.5, ..Default::default() });
            }
            "mage.overload" => {
                self.act(id, k, &CHANNEL, Do { lock: 0.5, speed: 1.8, walk: 0.2, immune: 0.3, ..d() });
                self.s_(id, "cast", 1.6);
                self.mm(id).buffs.insert("overload", 9.0);
                self.dim(1.0);
                self.zone(Zone { kind: "overload", owner: id, pos, tied: true, life: 9.0, every: 0.16, ..Default::default() });
            }
            "mage.bubble" => {
                let t = self.mark(target).or_else(|| self.round(id, pos, 18.0).first().copied()).filter(|m| (m.pos - pos).flat() < 26.0);
                let Some(t) = t else { return self.deny(id, "No target in reach") };
                self.act(id, k, &BOLT1, Do { lock: 0.35, face: Some((t.pos - pos).yaw()), ..d() });
                self.s_(id, "bubble", 1.4);
                let heavy = t.boss || matches!(t.who, Who::Man(_));
                if heavy {
                    self.strike(id, t.who, 34.0, Hit { elem: Elem::Ice, ..Default::default() });
                } else {
                    self.stagger(t.who, 3.3);
                }
                self.zone(Zone { kind: "bubble", owner: id, pos: t.pos, target: t.who, r: t.height * 0.72, i: heavy as u32, life: if heavy { 0.5 } else { 3.2 }, every: 99.0, ..Default::default() });
            }
            "mage.swap" => {
                let Some(t) = self.mark(target).filter(|m| !m.boss && (m.pos - pos).flat() < 34.0) else { return self.deny(id, "Look at somebody") };
                if self.w.solids.blocked(t.pos.x, t.pos.z, 0.4) {
                    return false;
                }
                for o in [pos, t.pos] {
                    self.fx.puff(o + v3(0., 1., 0.), &ARCANE, Cloud { n: 18, size: 0.32, speed: 3.0, ..Default::default() });
                }
                self.s_(id, "blink", 1.2);
                let (a, b) = (self.ground(t.pos), self.ground(pos));
                if let Some(c) = self.creature(t.who) {
                    c.pos = b;
                }
                let f = self.mm(id);
                f.pos = a;
                f.immune = 0.5;
                f.yaw = (b - a).yaw();
                if id == 0 {
                    self.view.yaw = (b - a).yaw();
                }
                self.stagger(t.who, 1.8);
                self.strike(id, t.who, 30.0, Hit { stun: 1.2, ..Default::default() });
            }
            "mage.wisp" => {
                self.act(id, k, &BOLT2, Do { lock: 0.3, walk: 0.6, ..d() });
                self.s_(id, "cast", 0.9);
                self.zone(Zone { kind: "wisp", owner: id, pos, spot: pos, tied: true, life: 25.0, every: 0.85, ..Default::default() });
            }
            "mage.mirror" => {
                self.act(id, k, &CLAP, Do { lock: 0.45, speed: 1.6, walk: 0.3, ..d() });
                self.s_(id, "blink", 1.3);
                self.s_(id, "glass", 0.5);
                self.dismiss(id);
                for i in 0..3 {
                    let a = self.m(id).yaw + (i as f32 - 1.0) * 1.5;
                    let p = self.ground(pos + Vec3::heading(a) * 2.0);
                    self.fx.puff(p + v3(0., 1., 0.), &[0xcfd6ff, 0xffffff], Cloud { n: 12, size: 0.3, speed: 2.0, ..Default::default() });
                    self.call(id, Helper::Mirage, p);
                }
                self.mm(id).hidden = 2.2;
            }
            "mage.silence" => {
                self.act(id, k, &CHANNEL, Do { lock: 0.6, speed: 1.8, walk: 0.0, immune: 0.6, ..d() });
                self.s_(id, "cast", 1.6);
                self.s_(id, "glass", 1.2);
                self.fx.things.push(Thing { prop: Prop::Dome, p: pos, q: Quat::ID, s: Vec3::ONE * 19.0, c: hex(0xb9c4d8), glow: -0.22, t: 0.0, life: 5.0, motion: Motion::Still });
                self.rune(pos, 6.0, 0xdfe6f5, 5.0, Paint::Magic, -2.0);
                self.dim(5.0);
                for m in self.round(id, pos, 19.0) {
                    let t = if m.boss { 1.5 } else { 5.0 };
                    if let Some(c) = self.creature(m.who) {
                        c.st.frozen = t;
                        c.st.stun = t;
                    }
                }
            }
            // ================= Alchemist =================
            "alchemist.lmb" => {
                self.mm(id).hop.z = 0.0;
                self.act(id, k, &THROW, Do { lock: 0.32, walk: 0.6, at: vec![(0.17, 0)], ..d() });
            }
            "alchemist.swap" => {
                let me = (id == 0).then_some(&self.s);
                let l = self.m(id).brews(me);
                if l.len() < 2 {
                    return self.deny(id, "You only know Acid");
                }
                let f = self.mm(id);
                f.brew = (f.brew + 1) % l.len();
                let n = match l[f.brew] {
                    "acid" => "Acid",
                    "fire" => "Fire",
                    _ => "Frost",
                };
                self.s_(id, "bubble", 0.8);
                if id == 0 {
                    self.popup(pos, n, "dim");
                }
            }
            "alchemist.z" => self.act(id, k, &DROP, Do { lock: 0.4, at: vec![(0.25, 0)], ..d() }),
            "alchemist.x" => {
                self.dismiss(id);
                self.act(id, k, &DROP, Do { lock: 0.5, at: vec![(0.25, 0)], ..d() });
            }
            "alchemist.c" => {
                let Some(t) = self.mark(target).filter(|m| (m.pos - pos).flat() < 24.0 + m.r) else { return self.deny(id, "Aim at an enemy") };
                self.act(id, k, &CLAP, Do { lock: 0.8, walk: 0.0, at: vec![(0.5, 0)], ..d() });
                self.mm(id).near = t.who;
            }
            "alchemist.q" => {
                let p = self.ground_aim(id, 20.0);
                self.act(id, k, &CLAP, Do { lock: 1.1, walk: 0.0, armor: true, immune: 0.5, speed: 0.8, ..d() });
                self.s_(id, "cast", 1.5);
                self.rune(p, 9.0, 0xe3c35a, 3.4, Paint::Alchemy, 0.7);
                self.rune(p, 9.0 * 0.55, 0xd8a6e0, 3.4, Paint::Alchemy, -1.6);
                for (i, t) in [0.9, 1.6, 2.3, 3.2].into_iter().enumerate() {
                    self.zone(Zone { kind: "opus", owner: id, pos: p, r: 9.0, i: i as u32, life: t, every: 99.0, ..Default::default() });
                }
            }
            "alchemist.dodge" => {
                self.s_(id, "glass", 0.7);
                self.fx.puff(pos + v3(0., 0.8, 0.), &[0x8c8496, 0xb5adba, 0x6d6478], Cloud { n: 26, size: 0.75, speed: 3.0, spread: 0.5, life: 1.3, ..Default::default() });
                self.step(id, 6.5, 0.2, 0.4, false, k);
                self.mm(id).hidden = 1.6;
            }
            "alchemist.bloom" => self.act(id, k, &THROW, Do { lock: 0.4, walk: 0.3, at: vec![(0.17, 0)], ..d() }),
            "alchemist.cask" => self.act(id, k, &DROP, Do { lock: 0.4, at: vec![(0.25, 0)], ..d() }),
            "alchemist.mutagen" => self.act(id, k, &EAT, Do { speed: 1.8, lock: 0.6, at: vec![(0.5, 0)], ..d() }),
            // ================= Blacksmith =================
            "smith.lmb" => {
                let y = self.engage(id, 2.7);
                let f = self.mm(id);
                f.combo = (combo + 1) % 3;
                f.combo_t = 1.3;
                let last = combo == 2;
                self.act(id, k, if last { &HEAVY2 } else { &HEAVY1 }, Do { face: Some(y), speed: if last { 1.15 } else { 1.5 }, lock: if last { 0.9 } else { 0.66 }, walk: 0.2, armor: last, at: if last { vec![(0.4, 0), (0.58, 2)] } else { vec![(0.28, 0), (0.46, 1)] }, ..d() });
            }
            "smith.rmb" => self.act(id, k, &SLAM, Do { lock: 0.5, walk: 0.0, armor: true, at: vec![(0.36, 0)], ..d() }),
            "smith.z" => {
                let p = self.ground_aim(id, 18.0);
                self.act(id, k, &RAISE, Do { lock: 0.5, walk: 0.1, speed: 1.3, ..d() });
                self.s_(id, "cast", 0.7);
                self.rune(p, 3.4, 0xffb066, 0.9, Paint::Magic, 0.8);
                self.fx.thing(Prop::Anvil, p, Quat::axis(Vec3::Y, 1.0), 2.2, 0x5b5d68, 1.5, Motion::Drop(15.0, 0.4));
                self.wait_zone("anvil", id, p, 0.6);
            }
            "smith.x" => {
                let y = self.engage(id, 3.0);
                self.act(id, k, &HEAVY2, Do { face: Some(y), lock: 0.95, walk: 0.0, armor: true, at: vec![(0.58, 0)], ..d() });
            }
            "smith.c" => self.act(id, k, &ROAR, Do { lock: 0.6, armor: true, at: vec![(0.32, 0)], ..d() }),
            "smith.q" => {
                let p = self.ground_aim(id, 12.0);
                self.act(id, k, &RAISE, Do { lock: 1.0, walk: 0.0, armor: true, immune: 0.8, ..d() });
                self.s_(id, "cast", 1.4);
                self.dim(2.4);
                self.rune(p, 9.0, 0xffb066, 2.8, Paint::Magic, 0.6);
                for i in 0..5 {
                    self.zone(Zone { kind: "forge", owner: id, pos: p, i, life: 0.6 + i as f32 * 0.42, every: 99.0, ..Default::default() });
                }
            }
            "smith.dodge" => self.step(id, 5.4, 0.3, 0.34, true, k),
            _ => return false,
        }
        true
    }

    /// Something happens at a certain moment of a movement.
    pub fn deed(&mut self, id: u32, skill: &'static str, e: u8) {
        let f = self.m(id);
        let (pos, yaw, target, max) = (f.pos, f.yaw, f.target, f.max);
        let h = Hit::default;
        let k=skill;
        let arrows=Fighter::ammo(skill);
        if arrows>0 && skill!="hunter.lmb" {
            if id==0 && !self.s.shoot(arrows) { self.mm(id).stop(); return; }
            self.act(id,"",&LOOSE,Do {lock:0.22,walk:0.72,..Default::default()});
        }
        match skill {
            "hunter.release" => self.fire_bow(id,e as f32/255.),
            "hunter.rmb" => {
                self.s_(id, "arrow", 1.2);
                let (o, v) = self.bow_aim(id,1.);
                for a in [-0.11, 0.0, 0.11] {
                    self.arrow(id, o, Quat::axis(Vec3::Y, a).rot(v), 31.0, 60.0, 0xe3c35a, &[]);
                }
            }
            "hunter.volley" => {
                self.s_(id, "arrow", 1.4);
                self.s_(id, "cast", 0.8);
                let l = self.round(id, pos, 34.0);
                let (o, v) = self.bow_aim(id,1.);
                for i in 0..7usize {
                    let u = (Quat::axis(Vec3::Y, (i as f32 - 3.0) * 0.2).rot(v) + v3(0., 0.35 + (i % 2) as f32 * 0.15, 0.)).norm() * 30.0;
                    let homing = if i < 3 && target != Who::None { target } else { l.get(i % l.len().max(1)).map_or(Who::None, |m| m.who) };
                    self.shots.push(Shot { kind: ShotKind::Skill(k), src: Who::Man(id), pos: o, vel: u, homing, steer: 7.0, r: 0.4, life: 2.2, prop: Prop::Glow, colour: 0xdffaf4, trail: &[0xdffaf4, 0x8fe0d2], ..Default::default() });
                }
            }
            "hunter.bomb" => {
                self.s_(id, "arrow", 1.2);
                let (o, v) = self.bow_aim(id,1.);
                self.shots.push(Shot { kind: ShotKind::Skill(k), src: Who::Man(id), pos: o, vel: v * 48.0, g: 9.0, r: 0.35, life: 2.0, prop: Prop::Glow, colour: 0xf2a03d, trail: &[0xfff0b0, 0xf2a03d], ..Default::default() });
            }
            "hunter.x" => {
                let p = self.ground_aim(id, 34.0);
                let s = &self.w.solids;
                let mark = self.fx.warn(&|x, z| s.height(x, z), p, 5.5, 3.6, 0x8fae62, 0.5);
                self.zone(Zone { kind: "rain", owner: id, pos: p, life: 3.6, every: 0.27, mark, ..Default::default() });
                self.s_(id, "arrow", 1.3);
                let o = self.m(id).muzzle();
                for _ in 0..4 {
                    let x = self.rng.range(-2.0, 2.0);
                    self.fx.thing(Prop::Arrow, o, Quat::axis(v3(1., 0., 0.), -PI / 2.0), 1.0, 0xc5533f, 0.4, Motion::Up(v3(x, 26.0, x)));
                }
            }
            "swordsman.lmb" => {
                let last = e == 2;
                self.s_(id, if last { "swingHeavy" } else { "swing" }, 1.0);
                if last {
                    self.cut(id, 3.0, 1.35, 0xf7d9a0, 1.0, 2.9, 0.55, 0.22, 1.3);
                } else {
                    self.cut(id, 2.7, if e == 1 { 0.28 } else { -0.22 }, 0xe8f6ff, if e == 1 { -1.0 } else { 1.0 }, 2.6, 0.55, 0.22, 1.15);
                }
                let n = self.arc(id, if last { 2.9 } else { 2.6 }, if last { 0.9 } else { 1.15 }, if last { 44.0 } else { 23.0 }, Hit { heavy: last, kb: if last { 7.0 } else { 2.0 }, stun: if last { 0.5 } else { 0.12 }, ..h() });
                if last && n > 0 {
                    let p = self.m(id).front(1.8, 0.0);
                    self.shock(p, 2.2, 0xfff0cf, 0.42);
                }
            }
            "swordsman.x" => {
                self.s_(id, "swing", 1.2);
                self.fx.crescent(pos, yaw + e as f32 * 2.0, 3.4, 0.0, 0xcfe6f5, 0.26, 1.0, 1.15, 5.4, 0.4);
                self.area(id, pos, 3.2, 27.0, Hit { kb: 3.0, stun: 0.15, skill: true, ..h() });
                self.fx.puff(pos, &[0xe5dcc6], Cloud { n: 5, size: 0.25, speed: 4.0, ..Default::default() });
            }
            "swordsman.q" => match e {
                0 => self.s_(id, "jump", 1.0),
                1 => self.mm(id).vy = -30.0,
                _ => {
                    self.s_(id, "boom", 1.3);
                    self.s_(id, "swingHeavy", 1.5);
                    self.shake(0.7);
                    self.slowmo = 0.14;
                    self.fx.speed = 1.0;
                    self.shock(pos, 6.0, 0xf7d9a0, 0.42);
                    let p = self.m(id).front(2.0, 0.0);
                    self.area(id, p, 5.0, 150.0, Hit { heavy: true, kb: 12.0, stun: 1.2, skill: true, ..h() });
                    self.zone(Zone { kind: "edge", owner: id, pos, yaw, life: 0.75, every: 0.05, ..Default::default() });
                }
            },
            "swordsman.wave" => {
                let (o, v) = self.aim_from(id);
                self.s_(id, "swingHeavy", 1.3);
                self.shots.push(Shot { kind: ShotKind::Skill(skill), src: Who::Man(id), pos: o, vel: v * 30.0, r: 1.15, life: 0.85, pierce: true, prop: Prop::Wave, colour: 0xdff0f7, trail: &[0xcfe6f5, 0xffffff], ..Default::default() });
            }
            "swordsman.fangs" => {
                if e < 2 {
                    self.s_(id, "swingHeavy", 1.1);
                    self.cut(id, 3.1, if e == 0 { 0.85 } else { -0.85 }, 0xffd9a0, 1.0, 3.0, 0.55, 0.28, 1.4);
                    self.arc(id, 3.0, 1.1, 48.0, Hit { heavy: true, stun: 0.4, kb: 1.0, skill: true, ..h() });
                    return;
                }
                let p = self.m(id).front(1.8, 0.0);
                self.s_(id, "hitHeavy", 1.3);
                self.voice("wolf", "attack", pos, 1.2);
                self.fx.icon(p + v3(0., 1.3, 0.), Shape::Claw, 0xffd9a0, Icon { size: 4.0, life: 0.35, rise: 0.0, pop: true, ..Default::default() });
                self.shock(p, 3.4, 0xffd9a0, 0.3);
                self.shake(0.3);
                self.area(id, p, 2.8, 86.0, Hit { heavy: true, stun: 0.9, kb: 6.0, skill: true, ..h() });
            }
            "swordsman.moon" => {
                self.s_(id, "swingHeavy", 1.2);
                let f = self.mm(id);
                f.vy = 7.0;
                f.jumps = 1;
                self.cut(id, 3.2, -1.45, 0xf0e6c0, 1.0, 3.2, 0.55, 0.3, 1.7);
                self.arc(id, 3.1, 1.1, 58.0, Hit { heavy: true, lift: 10.0, kb: 1.0, stun: 0.9, skill: true, ..h() });
            }
            "knight.lmb" => match e {
                0 => self.s_(id, "swingHeavy", 1.2),
                1 => {
                    self.cut(id, 3.0, 0.0, 0xf0c987, 1.0, 3.0, 0.5, 0.22, 1.15);
                    self.arc(id, 2.9, 1.3, 48.0, Hit { heavy: true, kb: 9.0, stun: 0.5, ..h() });
                }
                2 => {
                    let p = self.m(id).front(2.1, 0.0);
                    self.shock(p, 3.0, 0xfff0cf, 0.42);
                    self.s_(id, "hitHeavy", 1.0);
                    self.shake(0.25);
                    self.area(id, p, 2.6, 78.0, Hit { heavy: true, kb: 6.0, stun: 0.9, ..h() });
                }
                _ => {
                    self.s_(id, "clang", 1.0);
                    if self.arc(id, 2.1, 0.9, 20.0, Hit { kb: 13.0, stun: 1.1, heavy: true, ..h() }) > 0 {
                        self.mm(id).gain(8.0);
                    }
                    self.cut(id, 2.0, 0.0, 0xf0dcae, 1.0, 1.7, 0.55, 0.16, 1.15);
                }
            },
            "knight.x" => {
                self.s_(id, "boom", 1.2);
                self.shake(0.55);
                self.zone(Zone { kind: "quake", owner: id, pos, yaw, life: 0.55, every: 0.055, ..Default::default() });
            }
            "knight.c" => {
                self.mm(id).buffs.insert("oath", 8.0);
                self.s_(id, "horn", 0.8);
                self.voice("human", "attack", pos, 1.4);
                self.shock(pos, 16.0, 0xf0c987, 0.7);
                self.rune(pos, 2.4, 0xe0b45c, 8.0, Paint::Magic, 0.5);
                for m in self.round(id, pos, 17.0) {
                    self.taunt(m.who, Who::Man(id), 8.0);
                    self.alert(m.who, Who::Man(id));
                    self.fx.icon(m.pos + v3(0., m.height + 0.4, 0.), Shape::Claw, 0xe2493c, Icon { size: 0.8, life: 0.8, pop: true, ..Default::default() });
                }
            }
            "knight.dodge" => {
                if self.arc(id, 1.8, 1.2, 16.0, Hit { kb: 11.0, stun: 0.5, skill: true, ..h() }) > 0 {
                    self.s_(id, "hitHeavy", 0.7);
                }
            }
            "knight.lionroar" => {
                self.voice("orc", "alert", pos, 0.8);
                self.s_(id, "horn", 0.5);
                self.shake(0.5);
                self.fx.speed = 0.6;
                for i in 1..5 {
                    let p = self.m(id).front(i as f32 * 2.3, 0.0);
                    self.shock(p, 1.5 + i as f32 * 1.1, 0xffd98a, 0.35 + i as f32 * 0.06);
                }
                let p = self.m(id).front(2.0, 1.4);
                self.fx.puff(p, &[0xffe9b8, 0xe8c98a], Cloud { n: 24, size: 0.6, speed: 8.0, ..Default::default() });
                self.arc(id, 11.0, 0.95, 62.0, Hit { heavy: true, stun: 1.7, kb: 15.0, skill: true, elem: Elem::None, ..h() });
            }
            "knight.disc" => {
                let (o, v) = self.aim_from(id);
                self.s_(id, "swingHeavy", 1.3);
                self.shots.push(Shot { kind: ShotKind::Skill(skill), src: Who::Man(id), pos: o, vel: v * 26.0, r: 0.7, life: 4.0, pierce: true, ghost: true, homing: target, steer: 12.0, prop: Prop::Shield, colour: 0x35507f, spin: 22.0, ..Default::default() });
            }
            "knight.banner" => {
                let p = self.ground(self.m(id).front(1.4, 0.0));
                self.s_(id, "hitHeavy", 1.0);
                self.snd("horn", Some(p), 0.7);
                self.shock(p, 9.0, 0xf0c987, 0.6);
                self.fx.thing(Prop::Banner, p, Quat::axis(Vec3::Y, yaw), 1.0, 0xa93a3f, 10.0, Motion::Still);
                self.rune(p, 9.0, 0xf0c987, 10.0, Paint::Magic, 0.2);
                self.zone(Zone { kind: "banner", owner: id, pos: p, life: 10.0, every: 0.5, ..Default::default() });
            }
            "hunter.knife" => {
                self.s_(id,"swing",0.7);
                self.arc(id,1.55,1.05,19.,Hit {kb:1.2, stun:0.09, ..h()});
            }
            "hunter.z" => {
                let p = self.ground(self.m(id).front(1.2, 0.0)) + v3(0., 0.08, 0.);
                self.snd("clang", Some(p), 0.4);
                self.zone(Zone { kind: "trap", owner: id, pos: p, life: 40.0, every: 0.05, ..Default::default() });
            }
            "hunter.q" => {
                let (o, v) = self.bow_aim(id,1.);

                self.s_(id, "arrow", 1.5);
                self.s_(id, "fire", 1.6);
                self.shake(0.4);
                self.fx.speed = 0.9;
                self.shots.push(Shot { kind: ShotKind::Skill("hunter.q"), src: Who::Man(id), pos: o, vel: v * 40.0, r: 1.5, life: 1.5, pierce: true, prop: Prop::Phoenix, ..Default::default() });
            }
            "mage.lmb" => {
                let (o, v) = self.aim_from(id);
                self.s_(id, "fire", 0.8);
                self.fx.icon(o, Shape::Burst, 0xffd99a, Icon { size: 0.9, life: 0.1, rise: 0.0, ..Default::default() });
                self.shots.push(Shot { kind: ShotKind::Skill(skill), src: Who::Man(id), pos: o, vel: v * 31.0, homing: target, steer: 6.0, r: 0.35, life: 1.8, size: 0.2, colour: 0xfff0b0, trail: &[0xf2a03d, 0xd2553a, 0xfff0b0], ..Default::default() });
            }
            "mage.rmb" => {
                let mut from = self.m(id).muzzle();
                let mut a = self.mark(self.m(id).near);
                let mut hit: Vec<Who> = Vec::new();
                for i in 0..5 {
                    let Some(t) = a else { break };
                    hit.push(t.who);
                    let to = t.mid();
                    self.fx.zap(from, to, 0x8fb8f0);
                    self.s_(id, "zap", 1.1 - i as f32 * 0.15);
                    self.strike(id, t.who, 46.0 * 0.82f32.powi(i), Hit { stun: 0.5, elem: Elem::Shock, ..h() });
                    from = to;
                    a = self.round(id, t.pos, 9.0).into_iter().find(|m| !hit.contains(&m.who));
                }
            }
            "mage.z" => {
                self.s_(id, "ice", 1.4);
                self.frost(pos, 6.0, 26, 0xbfe3ec);
                self.shock(pos, 7.0, 0xcfeaf0, 0.42);
                self.shake(0.25);
                self.area(id, pos, 6.5, 38.0, Hit { elem: Elem::Ice, freeze: 2.8, kb: 1.0, ..h() });
            }
            "mage.lance" => {
                let (o, v) = self.aim_from(id);
                self.s_(id, "ice", 1.0);
                self.shots.push(Shot { kind: ShotKind::Skill(skill), src: Who::Man(id), pos: o, vel: v * 54.0, r: 0.55, life: 1.0, pierce: true, prop: Prop::Spike, size: 1.0, colour: 0xdff3f7, trail: &[0xeef9fb, 0xbfe3ec], ..Default::default() });
            }
            "mage.stone" => {
                self.s_(id, "stone", 1.3);
                self.shake(0.15);
                self.enhance(id, 11.0, 0xc9b8a0, &[("stone", 14.0)]);
                for i in self.men_near(pos, 11.0) {
                    let p = self.m(i).pos + v3(0., 1., 0.);
                    self.fx.chunk(p, hex(0xa59c92), 10, 3.0, 0.1, 1.0);
                }
            }
            "alchemist.lmb" => {
                let p = self.ground_aim(id, 26.0);
                let l = self.m(id).brews((id == 0).then_some(&self.s));
                let b = l[self.m(id).brew % l.len()];
                let o = self.m(id).muzzle();
                let t = ((p - o).flat() / 24.0).clamp(0.28, 0.95);
                let up = if target != Who::None { 0.8 } else { 0.0 };
                let (c, n, trail): (u32, u32, &'static [u32]) = match b {
                    "acid" => (0x9fc84f, 0, &[0x9fc84f]),
                    "fire" => (0xe07a45, 1, &[0xe07a45]),
                    _ => (0x86c5df, 2, &[0x86c5df]),
                };
                self.s_(id, "swing", 0.7);
                self.shots.push(Shot { kind: ShotKind::Skill(skill), src: Who::Man(id), pos: o, vel: lob(o, p + v3(0., up, 0.), t, 20.0), g: 20.0, r: 0.35, life: 3.0, spin: 14.0, prop: Prop::Flask, colour: c, trail, n, ..Default::default() });
            }
            "alchemist.z" => {
                self.s_(id, "glass", 1.0);
                self.s_(id, "heal", 1.0);
                self.rune(pos, 4.5, 0x8fc987, 5.0, Paint::Alchemy, 0.4);
                self.zone(Zone { kind: "mist", owner: id, pos, life: 5.0, every: 0.6, ..Default::default() });
            }
            "alchemist.x" => {
                let p = self.ground(self.m(id).front(1.6, 0.0));
                self.s_(id, "bubble", 1.4);
                self.rune(p, 1.8, 0xb5d56a, 1.0, Paint::Alchemy, 0.8);
                self.fx.explode(p + v3(0., 0.5, 0.), 1.2, &[0xeef5c8, 0xb5d56a, 0x7e9f45]);
                self.call(id, Helper::Homunculus, p);
            }
            "alchemist.c" => {
                let w = self.m(id).near;
                if let Some(t) = self.mark(w) {
                    self.s_(id, "cast", 1.3);
                    self.rune(t.pos, 2.4 + t.r, 0xd8a6e0, 1.1, Paint::Alchemy, 3.0);
                    self.fx.pillar(t.pos, 0.8 + t.r, 6.0, 0xe6c3ea, 0.5);
                    self.transmute(id, w);
                }
            }
            "alchemist.bloom" => {
                let p = self.ground_aim(id, 16.0);
                self.s_(id, "heal", 1.0);
                self.s_(id, "bubble", 1.0);
                self.fx.thing(Prop::Bloom, p, Quat::ID, 1.0, 0xffffff, 8.0, Motion::Still);
                self.rune(p, 6.0, 0x8fe0d2, 8.0, Paint::Alchemy, 0.3);
                self.zone(Zone { kind: "bloom", owner: id, pos: p, life: 8.0, every: 0.8, ..Default::default() });
            }
            "alchemist.cask" => {
                let p = self.m(id).front(1.3, 0.0);
                self.s_(id, "land", 1.4);
                self.zone(Zone { kind: "cask", owner: id, pos: p, yaw: self.m(id).aim_yaw, life: 1.5, every: 0.03, ..Default::default() });
            }
            "alchemist.mutagen" => {
                self.s_(id, "bubble", 1.5);
                self.voice("orc", "alert", pos, 1.2);
                self.fx.explode(pos + v3(0., 1., 0.), 1.8, &[0xeef5c8, 0xb5d56a, 0x7e9f45]);
                let f = self.mm(id);
                for b in ["giant", "might", "hide"] {
                    f.buffs.insert(b, 12.0);
                }
            }
            "smith.lmb" => {
                if e == 0 {
                    return self.s_(id, "swingHeavy", 1.0);
                }
                let hot = if self.m(id).res > 40.0 { Elem::Fire } else { Elem::None };
                if e == 1 {
                    self.cut(id, 2.8, 0.0, 0xffb066, 1.0, 2.6, 0.4, 0.22, 1.15);
                    self.arc(id, 2.7, 1.2, 32.0, Hit { kb: 4.0, stun: 0.25, elem: hot, ..h() });
                    return;
                }
                let p = self.ground(self.m(id).front(1.9, 0.0));
                self.snd("anvil", Some(p), 1.0);
                self.fx.spark(p + v3(0., 0.3, 0.), 0xffd27a, 22, 8.0, 0.05, 0.35, None);
                self.shock(p, 2.8, 0xffb066, 0.42);
                self.area(id, p, 2.6, 62.0, Hit { heavy: true, kb: 5.0, stun: 0.7, elem: hot, ..h() });
                if hot == Elem::Fire {
                    self.burn_pool(id, p, 1.7, 2.5);
                }
            }
            "smith.rmb" => {
                self.s_(id, "bubble", 1.3);
                self.s_(id, "ice", 0.5);
                self.fx.puff(pos + v3(0., 0.8, 0.), &[0xe9eef0, 0xcfd8dc, 0xffffff], Cloud { n: 34, size: 0.9, speed: 5.0, spread: 0.6, life: 1.2, ..Default::default() });
                self.area(id, pos, 5.0, 24.0, Hit { stun: 0.8, kb: 5.0, skill: true, elem: Elem::Ice, ..h() });
                self.heal(id, max * 0.14, false);
                self.mm(id).burn = 0.0;
            }
            "smith.x" => {
                self.s_(id, "fire", 1.6);
                self.s_(id, "boom", 0.7);
                self.zone(Zone { kind: "molten", owner: id, pos, yaw, life: 0.7, every: 0.07, ..Default::default() });
            }
            "smith.c" => {
                self.s_(id, "anvil", 1.3);
                self.shock(pos, 8.0, 0xffb066, 0.6);
                self.enhance(id, 9.0, 0xffb066, &[("ward", 10.0), ("might", 10.0)]);
            }
            _ => self.odd_deed(id, skill, e),
        }
    }
    /// The hunter lets go of the string.
    pub fn loose(&mut self, id: u32) {
        let f = self.mm(id);
        let Some(h) = f.draw.take() else { return };
        if !f.alive || f.stun > 0.0 {
            return;
        }
        if self.on_stage(id) && (id != 0 || self.s.arrows() > 0) {
            let c = self.casting(id, "hunter.lmb", h);
            self.show_cast(c);
        }
        let f = self.mm(id);
        let k = ease(0.34,0.64,h.max(0.42));
        if let Some(a)=f.action.as_mut().filter(|a| a.skill=="hunter.lmb") {
            let when=0.42*a.dur/DRAW.dur;
            if a.t < when {
                a.skill="hunter.release";
                a.lock=when+0.02;
                a.events.push((when,(k*255.).round() as u8));
                return;
            }
        }
        self.fire_bow(id,k);
    }
    fn fire_bow(&mut self,id:u32,k:f32) {
        if id == 0 && !self.s.shoot(1) { self.mm(id).stop(); return; }
        let (o, mut v) = self.bow_aim(id,k);
        if let Some(t) = self.mark(self.m(id).target) {
            v.y += (t.pos - self.m(id).pos).flat() * 0.0011 / (0.5 + k);
        }
        self.act(id, "", &LOOSE, Do { lock: 0.16, walk: 0.8, ..Default::default() });
        self.s_(id, "arrow", 0.7 + k * 0.5);
        self.arrow(id, o, v.norm(), 26.0 + k * 50.0, 40.0 + k * 38.0, 0xc5533f, if k > 0.95 { &[0xf3ead0] } else { &[] });
        self.mm(id).cd.insert("lmb", 0.14);
        if k > 0.95 {
            self.shake(0.08);
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn arrow(&mut self, id: u32, o: Vec3, v: Vec3, dmg: f32, speed: f32, colour: u32, trail: &'static [u32]) {
        self.shots.push(Shot { kind: ShotKind::Skill("hunter.lmb"), src: Who::Man(id), pos: o, vel: v * speed, g: 6.0, r: 0.18, life: 3.0, dmg, prop: Prop::Arrow, colour, trail, stick: true, ..Default::default() });
    }
    fn dismiss(&mut self, id: u32) {
        for i in self.men.iter().filter(|f| f.helper.is_some() && f.owner == id && f.alive).map(|f| f.id).collect::<Vec<_>>() {
            self.end_helper(i);
        }
    }
    fn call(&mut self, id: u32, h: Helper, p: Vec3) {
        let (look, cls, level, max, yaw) = (self.m(id).look, self.m(id).cls.id, self.m(id).level, self.m(id).max, self.m(id).yaw);
        let i = self.fresh();
        let name = match h {
            Helper::Homunculus => "Homunculus",
            Helper::Wolf => "Grey Wolf",
            Helper::Mirage => "Mirror Image",
        };
        let mut f = Fighter::new(i, name, cls, look, true, level);
        f.helper = Some(h);
        f.owner = id;
        f.r = 0.5;
        f.height = if h == Helper::Mirage { 2.0 } else { 1.2 };
        f.max = max * if h == Helper::Mirage { 0.5 } else { 0.9 };
        f.life = f.max;
        f.helper_t = match h {
            Helper::Wolf => 30.0,
            Helper::Mirage => 12.0,
            _ => 22.0,
        };
        f.pos = self.ground(p);
        f.yaw = yaw;
        f.squash = 1.4;
        f.form = match h {
            Helper::Homunculus => Form::Puppet(Box::new(Puppet::new(self.a.models.get("slime"), 4, 0.75, 0.3))),
            Helper::Wolf => Form::Puppet(Box::new(Puppet::new(self.a.models.get("wolf"), 0, 1.15, 0.3))),
            Helper::Mirage => match self.m(id).person() {
                Some(p) => Form::Person(Box::new(Person::new(p.cast.clone(), Stance::Staff, 0.4))),
                None => Form::None,
            },
        };
        self.men.push(f);
    }
    fn meteor(&mut self, id: u32, p: Vec3, r: f32, delay: f32) {
        self.rune(p, r, 0xf0924a, delay + 0.15, Paint::Magic, 0.8);
        self.zone(Zone { kind: "meteor", owner: id, pos: p, r, life: delay, every: 99.0, ..Default::default() });
    }
    /// A flask breaks. Pools react with each other.
    fn splash(&mut self, id: u32, n: u32, p: Vec3, direct: Option<Who>) {
        let h = Hit::default;
        let near = self.zones.iter().position(|z| z.kind == "acid" && !z.gone && (z.pos - p).flat() < z.r + 1.6);
        self.snd("glass", Some(p), 0.9);
        if let Some(w) = direct {
            self.strike(id, w, 18.0, Hit { elem: [Elem::Acid, Elem::Fire, Elem::Ice][n as usize], flask: true, stun: 0.1, ..h() });
        }
        match n {
            0 => {
                self.snd("bubble", Some(p), 0.7);
                self.fx.puff(p + v3(0., 0.3, 0.), &[0xcfe48a, 0x9fc84f], Cloud { n: 9, size: 0.28, speed: 3.0, ..Default::default() });
                let old: Vec<usize> = self.zones.iter().enumerate().filter(|z| z.1.kind == "acid" && z.1.owner == id).map(|z| z.0).collect();
                if old.len() > 3 {
                    self.zones[old[0]].gone = true;
                }
                let mark = self.pool(p, 2.6, 0x9fc84f, 7.0);
                self.zone(Zone { kind: "acid", owner: id, pos: p, r: 2.6, life: 7.0, every: 0.5, mark, ..Default::default() });
            }
            1 => {
                if let Some(z) = near {
                    self.zones[z].gone = true;
                    let c = self.zones[z].pos;
                    self.snd("boom", Some(c), 1.2);
                    self.fx.explode(c + v3(0., 0.5, 0.), 3.6, &[0xfdf6c0, 0xc9dc62, 0xf0924a, 0x6b5a3d]);
                    self.shock(c, 6.0, 0xd8e58a, 0.45);
                    self.shake(0.45);
                    self.popup(c, "REACTION!", "gold");
                    self.area(id, c, 5.0, 98.0, Hit { heavy: true, elem: Elem::Fire, kb: 9.0, stun: 0.8, falloff: true, ..h() });
                } else {
                    self.snd("fire", Some(p), 1.0);
                    self.fx.fireball(p + v3(0., 0.3, 0.), 1.7);
                    self.area(id, p, 2.4, 26.0, Hit { elem: Elem::Fire, flask: true, kb: 3.0, ..h() });
                    self.burn_pool(id, p, 1.9, 3.5);
                }
            }
            _ => {
                self.snd("ice", Some(p), 0.8);
                if let Some(z) = near {
                    self.zones[z].gone = true;
                    let c = self.zones[z].pos;
                    self.frost(c, 4.0, 22, 0xcfe6b8);
                    self.popup(c, "CRYSTALLISE!", "gold");
                    self.area(id, c, 4.4, 42.0, Hit { elem: Elem::Ice, freeze: 3.4, ..h() });
                } else {
                    self.frost(p, 1.8, 8, 0xbfe3ec);
                    self.area(id, p, 2.6, 17.0, Hit { elem: Elem::Ice, flask: true, freeze: 0.5, ..h() });
                }
            }
        }
    }

    // ---------- shots ----------
    pub fn shot_flies(&mut self, p: &mut Shot) {
        let ShotKind::Skill(k) = p.kind else { return };
        match k {
            "knight.disc" => {
                let Who::Man(i) = p.src else { return };
                if p.back {
                    let to = self.m(i).mid();
                    p.vel = (to - p.pos).norm() * 30.0;
                    if (to - p.pos).len() < 1.4 {
                        p.t = 99.0;
                    }
                } else if p.homing == Who::None && p.t > 0.55 {
                    p.back = true;
                }
            }
            "hunter.q" => {
                for _ in 0..2 {
                    self.fx.streak(p.pos, &EMBERS, 0.45);
                }
            }
            _ => {}
        }
    }
    /// Something is in the way of a shot. Says whether it counts.
    pub fn shot_hits(&mut self, p: &mut Shot, m: &Mark) -> bool {
        let h = Hit::default;
        let k = match p.kind {
            ShotKind::Skill(k) => k,
            ShotKind::Foe(k) => {
                self.foe_shot_hits(p, k, m);
                return true;
            }
            ShotKind::Mend(_) => return false,
        };
        let Who::Man(id) = p.src else { return false };
        let at = Some(p.pos);
        match k {
            "hunter.lmb" => {
                let head = p.pos.y > m.pos.y + m.height * 0.8 && !m.boss;
                self.strike(id, m.who, p.dmg * if head { 1.6 } else { 1.0 }, Hit { arrow: true, kb: 2.0, stun: 0.12, heavy: head, at, ..h() });
                if head {
                    self.popup(m.pos, "HEADSHOT", "gold");
                }
            }
            "swordsman.wave" => {
                self.strike(id, m.who, 46.0, Hit { heavy: true, stun: 0.3, kb: 4.0, skill: true, ..h() });
            }
            "knight.disc" => {
                p.n += 1;
                self.s_(id, "clang", 1.0);
                self.strike(id, m.who, 46.0, Hit { heavy: true, stun: 0.8, kb: 4.0, skill: true, ..h() });
                p.hit.push(m.who);
                p.t = p.t.min(0.3);
                let next = (p.n < 4).then(|| self.round(id, m.pos, 12.0).into_iter().find(|q| !p.hit.contains(&q.who))).flatten();
                p.homing = next.map_or(Who::None, |q| q.who);
                p.back = next.is_none();
                if let Some(q) = next {
                    p.vel = (q.mid() - p.pos).norm() * 28.0;
                }
            }
            "hunter.c" => {
                if m.who != p.homing {
                    return false;
                }
                if let Some(c) = self.creature(m.who) {
                    c.marked = 12.0;
                    c.st.slow = c.st.slow.max(5.0);
                }
                self.strike(id, m.who, 24.0, Hit { stun: 0.3, ..h() });
                self.fx.icon(m.pos + v3(0., m.height + 0.6, 0.), Shape::Ring, 0xe2493c, Icon { size: 1.4, life: 0.8, pop: true, ..Default::default() });
            }
            "hunter.q" => {
                self.strike(id, m.who, 150.0, Hit { heavy: true, elem: Elem::Fire, kb: 5.0, stun: 0.6, ..h() });
            }
            "hunter.volley" => {
                self.strike(id, m.who, 34.0, Hit { arrow: true, stun: 0.15, kb: 1.0, at, ..h() });
                self.fx.icon(p.pos, Shape::Star, 0xdffaf4, Icon { size: 1.0, life: 0.2, rise: 0.0, ..Default::default() });
            }
            "hunter.bomb" => self.blast(id, p.pos),
            "mage.lmb" => {
                self.strike(id, m.who, 29.0, Hit { elem: Elem::Fire, kb: 3.0, stun: 0.16, at, ..h() });
                self.fx.fireball(p.pos, 0.8);
            }
            "mage.lance" => {
                self.strike(id, m.who, 58.0, Hit { elem: Elem::Ice, kb: 3.0, stun: 0.25, freeze: 0.7, at, ..h() });
            }
            "alchemist.lmb" => {
                let q = self.ground(p.pos);
                self.splash(id, p.n, q, Some(m.who));
            }
            "hiccup" => {
                self.strike(id, m.who, 24.0, Hit { elem: Elem::Fire, kb: 3.0, stun: 0.2, ..h() });
                self.fx.fireball(p.pos, 0.9);
            }
            _ => {}
        }
        true
    }
    pub fn shot_lands(&mut self, p: &mut Shot) {
        let k = match p.kind {
            ShotKind::Skill(k) => k,
            ShotKind::Foe(k) => return self.foe_shot_lands(p, k),
            ShotKind::Mend(w) => return self.mend_lands(p.pos, w),
        };
        let Who::Man(id) = p.src else { return };
        match k {
            "hunter.lmb" => self.snd("thunk", Some(p.pos), 0.6),
            "hunter.bomb" => self.blast(id, p.pos),
            "mage.lmb" | "hiccup" => self.fx.fireball(p.pos, 0.6),
            "mage.lance" => {
                self.fx.chunk(p.pos, hex(0xcfeaf0), 8, 5.0, 0.14, 1.0);
                self.snd("glass", Some(p.pos), 1.0);
            }
            "alchemist.lmb" => {
                let q = self.ground(p.pos);
                self.splash(id, p.n, q, None);
            }
            _ => {}
        }
    }
    pub fn shot_ends(&mut self, p: &Shot) {
        let (ShotKind::Skill(k), Who::Man(id)) = (p.kind, p.src) else { return };
        match k {
            "hunter.q" => {
                self.snd("boom", Some(p.pos), 1.4);
                self.fx.fireball(p.pos, 5.0);
                let g = self.ground(p.pos);
                self.shock(g, 7.0, 0xf5b45c, 0.5);
                self.area(id, p.pos, 6.5, 150.0, Hit { heavy: true, kb: 9.0, stun: 1.0, elem: Elem::Fire, falloff: true, ..Default::default() });
                self.shake(0.5);
            }
            "knight.disc" => self.mm(id).gain(6.0),
            _ => {}
        }
    }
    fn blast(&mut self, id: u32, p: Vec3) {
        self.snd("boom", Some(p), 1.1);
        self.fx.fireball(p, 3.0);
        let g = self.ground(p);
        self.shock(g, 4.6, 0xf5b45c, 0.4);
        self.shake(0.35);
        self.area(id, p, 4.4, 88.0, Hit { heavy: true, kb: 9.0, stun: 0.6, elem: Elem::Fire, falloff: true, ..Default::default() });
    }

    // ---------- zones ----------
    /// Beats of a zone.
    pub fn zone_ticks(&mut self, z: &mut Zone) {
        let id = z.owner;
        let h = Hit::default;
        let fresh = |s: &Play, z: &Zone, p: Vec3, r: f32| -> Vec<Mark> { s.prey(id).into_iter().filter(|w| !z.hit.contains(w)).filter_map(|w| s.mark(w)).filter(|m| (m.pos - p).flat() < m.r + r).collect() };
        let ahead = |s: &Play, z: &Zone, a: f32, b: f32| s.ground(z.pos + Vec3::heading(z.yaw) * (a + z.i as f32 * b));
        match z.kind {
            "fire" => {
                self.area(id, z.pos, z.r, 9.0, Hit { elem: Elem::Fire, dot: true, ..h() });
            }
            "acid" => {
                self.area(id, z.pos, z.r, 8.0, Hit { elem: Elem::Acid, dot: true, ..h() });
            }
            "flash" => {
                for m in fresh(self, z, z.pos, 1.7) {
                    z.hit.push(m.who);
                    self.strike(id, m.who, 52.0, Hit { heavy: true, stun: 0.5, skill: true, ..h() });
                }
            }
            "edge" => {
                z.i += 1;
                let p = ahead(self, z, 2.0, 1.9);
                self.fx.crescent(p, z.yaw, 2.6, 1.57, 0xf7d9a0, 0.3, 1.0, 1.2, 3.0, 0.55);
                self.fx.pillar(p, 0.7, 4.5, 0xffe9b8, 0.35);
                self.fx.chunk(p, hex(0x8d7c6b), 3, 5.0, 0.14, 1.0);
                for m in fresh(self, z, p, 2.3) {
                    z.hit.push(m.who);
                    self.strike(id, m.who, 135.0, Hit { heavy: true, kb: 9.0, stun: 1.0, skill: true, ..h() });
                }
            }
            "cuts" => {
                let l: Vec<Mark> = z.hit.iter().filter_map(|w| self.mark(*w)).collect();
                if l.is_empty() {
                    return;
                }
                let m = l[z.i as usize % l.len()];
                z.i += 1;
                let a = self.rng.f() * TAU;
                let from = self.m(id).pos + v3(0., 1.2, 0.);
                let p = self.ground(m.pos + Vec3::heading(a) * (m.r + 1.0));
                let f = self.mm(id);
                f.pos = p;
                f.yaw = a + PI;
                self.fx.bolt(from, p + v3(0., 1.2, 0.), 0xcfe6f5, 0.2, 0.0, 0.03, 2);
                let (y, t) = (self.rng.f() * TAU, self.rng.range(-1.0, 1.0));
                self.fx.crescent(m.pos, y, m.r + 1.8, t, 0xcfe6f5, 0.2, 1.0, 1.15, 2.6, 0.55);
                self.s_(id, "swing", 1.2);
                self.strike(id, m.who, 42.0, Hit { skill: true, stun: 0.3, ..h() });
            }
            "charge" => {
                self.fx.puff(z.pos, &[0xcbb99c], Cloud { n: 1, size: 0.35, ..Default::default() });
                for m in self.prey(id).into_iter().filter_map(|w| self.mark(w)).filter(|m| (m.pos - z.pos).flat() < m.r + 1.5).collect::<Vec<_>>() {
                    if !z.hit.contains(&m.who) {
                        z.hit.push(m.who);
                        self.strike(id, m.who, 26.0, Hit { stun: 0.8, skill: true, ..h() });
                    }
                    if !m.boss && m.r < 1.4 {
                        if let Some(c) = self.creature(m.who) {
                            c.push = Vec3::heading(z.yaw) * 19.0;
                        }
                    }
                }
            }
            "quake" => {
                z.i += 1;
                let p = ahead(self, z, 0.0, 1.5);
                let (a, b, c) = (self.rng.range(-0.5, 0.5), self.rng.range(-0.6, 0.6), self.rng.range(-0.5, 0.5));
                self.fx.things.push(Thing { prop: Prop::Rock, p: p + v3(0., 0.2, 0.), q: Quat::axis(Vec3::Y, z.yaw + b) * Quat::axis(v3(1., 0., 0.), a) * Quat::axis(v3(0., 0., 1.), c), s: v3(1.1, 1.7, 0.9), c: hex(0x85776c), glow: 0.0, t: 0.0, life: 1.5, motion: Motion::Grow });
                self.fx.chunk(p, hex(0x7d6e63), 5, 6.0, 0.2, 1.0);
                for m in fresh(self, z, p, 1.9) {
                    z.hit.push(m.who);
                    self.strike(id, m.who, 82.0, Hit { heavy: true, stun: 1.3, lift: 7.0, kb: 2.0, skill: true, ..h() });
                }
            }
            "molten" => {
                z.i += 1;
                let p = ahead(self, z, 0.0, 1.4);
                self.fx.pillar(p, 0.8, 1.6, 0xff9a4a, 0.4);
                self.fx.puff(p + v3(0., 0.4, 0.), &EMBERS, Cloud { n: 7, size: 0.5, speed: 2.5, rise: 2.0, ..Default::default() });
                if z.i % 2 == 1 {
                    self.burn_pool(id, p, 1.5, 3.0);
                }
                for m in fresh(self, z, p, 1.9) {
                    z.hit.push(m.who);
                    self.strike(id, m.who, 74.0, Hit { heavy: true, elem: Elem::Fire, stun: 0.5, kb: 5.0, skill: true, ..h() });
                }
            }
            "banner" => {
                for i in self.men_near(z.pos, 9.0) {
                    let n = self.m(i).max * 0.012;
                    self.heal(i, n, true);
                    self.mm(i).buffs.insert("might", 1.0);
                }
            }
            "trap" => {
                if z.t < 0.4 || z.i > 0 {
                    return;
                }
                let got = self.prey(id).into_iter().filter(|w| !matches!(w, Who::Folk(_))).filter_map(|w| self.mark(w)).find(|m| (m.pos - z.pos).flat() < m.r + 0.75 && m.pos.y - z.pos.y < 1.5);
                if let Some(m) = got {
                    z.i = 1;
                    z.life = z.t + 3.6;
                    self.snd("clang", Some(z.pos), 1.3);
                    self.strike(id, m.who, 58.0, Hit { stun: if m.boss { 0.6 } else { 3.5 }, root: 3.5, heavy: true, ..h() });
                }
            }
            "rain" => {
                if z.t < 0.5 {
                    return;
                }
                self.snd("thunk", Some(z.pos), 0.8);
                for _ in 0..5 {
                    let (a, r) = (self.rng.f() * TAU, self.rng.f().sqrt() * 5.4);
                    let p = self.ground(z.pos + Vec3::heading(a) * r);
                    self.fx.thing(Prop::Arrow, p + v3(0., 0.2, 0.), Quat::axis(v3(1., 0., 0.), PI / 2.0 - 0.12), 1.0, 0xc5533f, 1.3, Motion::Drop(14.0, 0.15));
                }
                self.area(id, z.pos, 5.5, 15.0, Hit { stun: 0.1, arrow: true, ..h() });
            }
            "starfall" => {
                if z.t < 0.7 {
                    return;
                }
                let l = self.round(id, z.pos, 12.0);
                let p = if !l.is_empty() && self.rng.f() < 0.75 {
                    let m = l[self.rng.below(l.len())];
                    m.pos + v3(self.rng.range(-1., 1.), 0., self.rng.range(-1., 1.))
                } else {
                    let (a, r) = (self.rng.f() * TAU, self.rng.f().sqrt() * 11.0);
                    z.pos + Vec3::heading(a) * r
                };
                let p = self.ground(p);
                self.fx.things.push(Thing { prop: Prop::Star, p, q: Quat::ID, s: Vec3::ONE * 0.9, c: hex(LIGHT), glow: 1.0, t: 0.0, life: 0.34, motion: Motion::From(p + v3(5., 20., 3.)) });
                self.wait_zone("star", id, p, 0.34);
            }
            "well" => {
                self.area(id, z.pos, 5.0, 9.0, Hit { dot: true, ..h() });
            }
            "tempest" => {
                if z.t < 0.5 {
                    return;
                }
                let l = self.round(id, z.pos, 13.0);
                let hit = (!l.is_empty()).then(|| l[self.rng.below(l.len())]);
                let q = hit.map_or_else(
                    || {
                        let a = self.rng.f() * TAU;
                        let r = self.rng.range(3., 9.);
                        z.pos + Vec3::heading(a) * r
                    },
                    |m| m.mid(),
                );
                let top = v3(q.x + self.rng.range(-2., 2.), z.pos.y + 11.0, q.z + self.rng.range(-2., 2.));
                self.fx.bolt(top, q, 0xa8c8ff, 0.18, 0.8, 0.09, 7);
                self.s_(id, "zap", 0.9);
                if let Some(m) = hit {
                    self.strike(id, m.who, 50.0, Hit { elem: Elem::Shock, stun: 0.35, ..h() });
                }
            }
            "beam" => {
                self.area(id, z.pos, 2.9, 17.0, Hit { dot: true, elem: Elem::Ice, ..h() });
                self.fx.pillar(z.pos, 2.5, 32.0, 0x9fd8ff, 0.35);
                self.fx.pillar(z.pos, 1.2, 32.0, 0xe8fbff, 0.35);
                self.s_(id, "zap", 0.25);
            }
            "sanctuary" => {
                let m = self.m(id).m;
                for i in self.men_near(z.pos, 7.5) {
                    let n = self.m(i).max * 0.035 * m;
                    self.heal(i, n, true);
                    self.mm(i).buffs.insert("ward", 1.0);
                }
                if z.t > 1.0 {
                    self.men.iter_mut().filter(|f| f.id != 0 && !f.alive && f.rogue == Who::None && f.helper.is_none() && (f.pos - z.pos).flat() < 7.5).for_each(|f| f.down_t = 0.0);
                }
                for m in self.round(id, z.pos, 7.5) {
                    self.strike(id, m.who, 9.0, Hit { dot: true, elem: Elem::Fire, ..h() });
                }
            }
            "hearth" => {
                for i in self.men_near(z.pos, 9.0) {
                    self.mm(i).buffs.insert("warm", 2.0);
                }
            }
            "overload" => {
                let a = Vec3::heading(self.rng.f() * TAU);
                self.fx.bolt(z.pos + a * 0.9 + v3(0., 0.2, 0.), z.pos - a * 0.4 + v3(0., 2.1, 0.), 0xc5b3f0, 0.16, 0.3, 0.03, 5);
            }
            "wisp" => {
                if let Some(m) = self.round(id, z.pos, 14.0).first().copied() {
                    self.fx.bolt(z.spot, m.mid(), 0xa8c8ff, 0.16, 0.4, 0.06, 6);
                    self.snd("zap", Some(z.spot), 0.5);
                    self.strike(id, m.who, 20.0, Hit { elem: Elem::Shock, stun: 0.12, dot: true, ..h() });
                }
            }
            "mist" => {
                for i in self.men_near(z.pos, 4.7) {
                    let n = self.m(i).max * 0.06;
                    self.heal(i, n, false);
                    let f = self.mm(i);
                    (f.burn, f.sick) = (0.0, 0.0);
                    let p = f.pos;
                    self.fx.icon(p + v3(0., 1.6, 0.), Shape::Cross, 0xa6d98f, Icon { spread: 0.4, ..Default::default() });
                }
            }
            "bloom" => {
                for i in self.men_near(z.pos, 6.0) {
                    let n = self.m(i).max * 0.045;
                    self.heal(i, n, false);
                }
                self.area(id, z.pos, 6.0, 10.0, Hit { dot: true, ..h() });
                for m in self.round(id, z.pos, 6.5) {
                    if let Some(c) = self.creature(m.who) {
                        c.st.root = c.st.root.max(if m.boss { 0.2 } else { 0.9 });
                    }
                }
            }
            "cask" => {
                if self.round(id, z.pos, 3.0).iter().any(|m| (m.pos - z.pos).flat() < m.r + 0.9) {
                    z.t = 9.0;
                }
            }
            _ => self.odd_ticks(z),
        }
    }
    /// What a zone does all the time: smoke, movement.
    pub fn zone_goes(&mut self, z: &mut Zone, dt: f32) {
        let id = z.owner;
        let ring = |s: &mut Play, rate: f32, r: f32| -> Option<Vec3> {
            (s.rng.f() < dt * rate).then(|| {
                let (a, d) = (s.rng.f() * TAU, s.rng.f() * r);
                s.ground(z.pos + Vec3::heading(a) * d)
            })
        };
        match z.kind {
            "fire" => {
                if let Some(p) = ring(self, 14.0, z.r) {
                    self.fx.puff(p + v3(0., 0.2, 0.), &EMBERS, Cloud { n: 1, size: 0.34, rise: 2.2, speed: 0.3, ..Default::default() });
                }
            }
            "well" => {
                for m in self.round(id, z.pos, 9.0) {
                    if !m.boss {
                        let v = (z.pos - m.pos).scale(v3(1., 0., 1.)).norm() * (dt * 42.0 / m.weight);
                        if let Some(c) = self.creature(m.who) {
                            c.push += v;
                        }
                    }
                }
                if self.rng.f() < dt * 40.0 {
                    let (a, r, y) = (self.rng.f() * TAU, self.rng.range(3., 7.), self.rng.range(0.3, 2.5));
                    self.fx.mote(z.pos + Vec3::heading(a) * r + v3(0., y, 0.), Vec3::heading(a) * -11.0, 0.06, r / 12.0, 0xc5b3f0);
                }
            }
            "tempest" => {
                if self.rng.f() < dt * 30.0 {
                    let (a, r, y) = (self.rng.f() * TAU, self.rng.range(4., 9.), self.rng.range(6., 8.));
                    self.fx.puff(z.pos + Vec3::heading(a) * r + v3(0., y, 0.), &[0x5b5878, 0x77739a], Cloud { n: 1, size: 1.2, speed: 0.5, rise: 0.0, life: 0.9, ..Default::default() });
                }
            }
            "beam" => {
                let q = self.ground_aim(id, 28.0);
                let d = v3(q.x - z.pos.x, 0., q.z - z.pos.z);
                let l = d.len();
                if l > 0.1 {
                    z.pos += d * ((11.0 * dt).min(l) / l);
                }
                z.pos = self.ground(z.pos);
            }
            "sanctuary" => {
                if let Some(p) = ring(self, 26.0, 7.5) {
                    self.fx.mote(p, v3(0., 2.4, 0.), 0.06, 1.3, 0xfff2b8);
                }
            }
            "mist" => {
                if let Some(p) = ring(self, 22.0, 4.2) {
                    self.fx.puff(p + v3(0., 0.3, 0.), &[0xcfe8b0, 0x8fc987], Cloud { n: 1, size: 0.4, rise: 1.0, speed: 0.3, life: 1.0, ..Default::default() });
                }
            }
            "bloom" => {
                if let Some(p) = ring(self, 12.0, 5.5) {
                    self.fx.mote(p, v3(0., 1.6, 0.), 0.07, 1.2, if z.i.is_multiple_of(2) { 0xbff3ea } else { 0xb9a6ff });
                    z.i += 1;
                }
            }
            "hearth" | "wisp" => {
                let (w, r, y) = if z.kind == "wisp" { (2.6, 1.5, 1.7) } else { (1.1, 1.3, 2.9) };
                let a = z.t * w;
                let to = z.pos + v3(a.sin() * r, y + (z.t * 2.3).sin() * 0.14, a.cos() * r);
                z.spot = z.spot.lerp(to, (dt * 6.0).min(1.0));
                if self.rng.f() < dt * 9.0 {
                    let v = v3(self.rng.range(-0.4, 0.4), 0.4, self.rng.range(-0.4, 0.4));
                    self.fx.mote(z.spot, v, 0.04, 0.6, if z.kind == "wisp" { 0xcfe0ff } else { 0xffe6a8 });
                }
            }
            "meteor" => {
                let t = (z.t / z.life).clamp(0.0, 1.0).powf(1.6);
                z.spot = (z.pos + v3(-9., 30., -7.)).lerp(z.pos, t);
                for _ in 0..2 {
                    self.fx.streak(z.spot, &[0xfff0b0, 0xf2a03d, 0xd2553a, 0x5b4350], 1.0);
                }
            }
            "bubble" => {
                if let Some(m) = self.mark(z.target) {
                    z.pos = m.pos;
                    if z.i == 0 {
                        let up = (z.t * 2.4).min(1.0) * 2.3 + (z.t * 3.0).sin() * 0.18;
                        if let Some(c) = self.creature(z.target) {
                            c.air = up;
                            c.vy = 0.0;
                        }
                    }
                }
            }
            "cask" => {
                let v = Vec3::heading(z.yaw) * 11.0 * dt;
                let mut p = z.pos;
                self.w.solids.walk(&mut p, v.x, v.z, 0.5);
                z.pos = self.ground(p);
            }
            _ => {}
        }
    }
    pub fn zone_ends(&mut self, z: &mut Zone) {
        let id = z.owner;
        let p = z.pos;
        let h = Hit::default;
        match z.kind {
            "flash" => {
                let b = self.m(id).pos;
                for k in [0.7, 1.1, 1.5] {
                    self.fx.bolt(z.spot + v3(0., k, 0.), b + v3(0., k, 0.), 0xcfe6f5, 0.22, 0.05, 0.025, 3);
                }
                if !z.hit.is_empty() {
                    self.slowmo = 0.1;
                }
            }
            "cuts" => {
                let q = self.ground(z.spot);
                self.mm(id).pos = q;
                self.s_(id, "parry", 1.0);
                self.slowmo = 0.2;
                for w in z.hit.clone() {
                    self.strike(id, w, 60.0, Hit { heavy: true, stun: 0.8, kb: 5.0, skill: true, ..h() });
                }
            }
            "charge" => {
                let p = self.ground(self.m(id).front(1.3, 0.0));
                self.shock(p, 3.6, 0xfff0cf, 0.42);
                self.s_(id, "hitHeavy", 1.3);
                self.shake(0.35);
                self.area(id, p, 3.0, 45.0, Hit { heavy: true, stun: 1.6, kb: 5.0, skill: true, ..h() });
            }
            "judge" => {
                self.snd("boom", Some(p), 1.7);
                self.shake(1.0);
                self.slowmo = 0.16;
                self.shock(p, 9.0, 0xffe2a0, 0.6);
                self.fx.explode(p + v3(0., 0.6, 0.), 4.0, &[0xfff4cf, 0xf0c987, 0xb98a52, 0x7d6e63]);
                self.fx.chunk(p, hex(0x7d6e63), 26, 11.0, 0.34, 1.6);
                self.area(id, p, 7.5, 290.0, Hit { heavy: true, stun: 2.4, kb: 10.0, lift: 9.0, falloff: true, skill: true, ..h() });
            }
            "wall" => {
                self.s_(id, "fire", 1.6);
                self.shock(p, 5.0, 0xf5b45c, 0.42);
                for i in -5..=5 {
                    let q = self.ground(p + v3(z.yaw.cos(), 0., -z.yaw.sin()) * (i as f32 * 1.1));
                    self.zone(Zone { kind: "fire", owner: id, pos: q, r: 1.2, life: 6.0, every: 0.5, ..Default::default() });
                }
            }
            "well" => {
                self.snd("boom", Some(p), 1.2);
                self.fx.explode(p + v3(0., 1.4, 0.), 3.4, &[0xf0e8ff, 0xb79cf0, 0x6d55a8, 0x3a2a5a]);
                self.shake(0.4);
                self.area(id, p, 6.0, 98.0, Hit { heavy: true, kb: 8.0, stun: 0.9, lift: 5.0, ..h() });
            }
            "meteor" => {
                self.snd("boom", Some(p), 1.5);
                self.fx.fireball(p + v3(0., 0.8, 0.), z.r * 0.9);
                self.shock(p, z.r * 1.4, 0xf5b45c, 0.5);
                self.fx.chunk(p, hex(0x5b4350), 16, 9.0, 0.3, 1.0);
                self.shake(0.6);
                self.area(id, p, z.r, 165.0, Hit { heavy: true, elem: Elem::Fire, stun: 1.0, kb: 9.0, lift: 4.0, falloff: true, ..h() });
                self.burn_pool(id, p, z.r * 0.7, 3.0);
            }
            "star" => {
                self.snd("hitHeavy", Some(p), 0.8);
                self.fx.icon(p + v3(0., 0.8, 0.), Shape::Star, LIGHT, Icon { size: 4.0, life: 0.2, rise: 0.0, ..Default::default() });
                self.shock(p, 2.4, 0xc5b3f0, 0.3);
                self.shake(0.16);
                self.area(id, p, 2.3, 44.0, Hit { stun: 0.4, kb: 3.0, ..h() });
            }
            "overload" => {
                let f = self.mm(id);
                f.res = 0.0;
                f.slow = f.slow.max(2.5);
                if id == 0 {
                    self.popup(p, "BURNT OUT", "dim");
                }
                self.fx.puff(p + v3(0., 1., 0.), &[0x9a8fb0, 0x6d6580], Cloud { n: 14, size: 0.4, speed: 2.0, ..Default::default() });
            }
            "bubble" => {
                self.snd("bubble", Some(p), 1.6);
                self.shock(p, 3.0, 0xbfe8ff, 0.3);
                self.fx.puff(p + v3(0., 1.2, 0.), &[0xffffff, 0xbfe8ff, 0xf0c8f0], Cloud { n: 18, size: 0.22, speed: 5.0, ..Default::default() });
                if z.i == 0 && self.mark(z.target).is_some() {
                    if let Some(c) = self.creature(z.target) {
                        c.vy = -14.0;
                    }
                    self.strike(id, z.target, 82.0, Hit { heavy: true, stun: 0.9, ..h() });
                }
            }
            "opus" => {
                let (c, e, d) = [(0x9fc84f, Elem::Acid, 45.0), (0x86c5df, Elem::Ice, 45.0), (0xe07a45, Elem::Fire, 60.0), (0xe3c35a, Elem::None, 190.0)][z.i as usize];
                let big = z.i == 3;
                self.snd(if big { "boom" } else if e == Elem::Ice { "ice" } else { "glass" }, Some(p), 1.4);
                self.shock(p, z.r, c, 0.5);
                if e == Elem::Ice {
                    self.frost(p, z.r * 0.8, 26, 0xbfe3ec);
                } else {
                    for _ in 0..if big { 9 } else { 6 } {
                        let (a, r) = (self.rng.f() * TAU, self.rng.f().sqrt() * z.r);
                        let q = self.ground(p + Vec3::heading(a) * r);
                        self.fx.pillar(q, if big { 1.0 } else { 0.6 }, if big { 9.0 } else { 4.0 }, c, 0.6);
                        self.fx.explode(q + v3(0., 0.5, 0.), if big { 1.8 } else { 1.1 }, &[0xfffbe0, c, c, 0x5b4350]);
                    }
                }
                self.shake(if big { 0.8 } else { 0.25 });
                self.area(id, p, z.r, d, Hit { elem: e, freeze: if e == Elem::Ice { 1.2 } else { 0.0 }, stun: if big { 1.5 } else { 0.3 }, heavy: big, kb: if big { 6.0 } else { 0.0 }, midas: true, ..h() });
            }
            "cask" => {
                self.snd("boom", Some(p), 1.3);
                self.snd("glass", Some(p), 1.0);
                self.fx.explode(p + v3(0., 0.6, 0.), 3.6, &[0xfdf6c0, 0xc9dc62, 0xe07a45, 0x5b4350]);
                self.shake(0.45);
                self.area(id, p, 5.0, 92.0, Hit { heavy: true, elem: Elem::Fire, kb: 8.0, stun: 0.8, falloff: true, ..h() });
                for i in 0..3 {
                    let q = self.ground(p + Vec3::heading(i as f32 * 2.1) * 2.2);
                    self.splash(id, 0, q, None);
                }
            }
            "anvil" => {
                self.snd("anvil", Some(p), 1.8);
                self.snd("boom", Some(p), 0.8);
                self.shake(0.4);
                self.shock(p, 4.4, 0xffe2a0, 0.42);
                self.fx.chunk(p, hex(0x7d6e63), 14, 8.0, 0.25, 1.0);
                self.area(id, p, 3.3, 120.0, Hit { heavy: true, stun: 1.6, kb: 4.0, skill: true, ..h() });
            }
            "forge" => {
                let i = z.i as f32;
                let (big, r) = (z.i == 4, 4.0 + i * 1.3);
                self.snd("anvil", Some(p), 1.2 + i * 0.3);
                self.snd("boom", Some(p), 0.5 + i * 0.3);
                self.shake(0.2 + i * 0.15);
                self.shock(p, r, if big { 0xfff0b0 } else { 0xff9a4a }, 0.5);
                self.fx.pillar(p, 1.0 + i * 0.5, 5.0 + i * 3.0, 0xffb066, 0.5);
                self.fx.explode(p + v3(0., 0.5, 0.), 1.5 + i * 0.8, &[0xfff0b0, 0xf2a03d, 0xd2553a, 0x5b4350]);
                self.fx.spark(p + v3(0., 0.5, 0.), 0xffd27a, 20 + z.i as usize * 8, 10.0, 0.06, 0.35, None);
                self.area(id, p, r, 60.0 + i * 38.0, Hit { heavy: true, elem: Elem::Fire, stun: if big { 1.8 } else { 0.4 }, kb: if big { 9.0 } else { 1.0 }, skill: true, ..h() });
                if big {
                    self.burn_pool(id, p, 6.0, 4.0);
                }
            }
            _ => self.odd_ends(z),
        }
    }
}
