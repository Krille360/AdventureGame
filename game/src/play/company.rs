//! How companions keep up with whoever they follow, and what adventurers do between their fights:
//! they carve what they have brought down, pitch a camp for the night, and clear it away when they leave.

use super::fighter::*;
use super::fx::*;
use super::kinds::*;
use super::*;
use crate::actors::clips::*;

/// The speed that a full wish means for those who think for themselves, in a hurry or not.
pub const PACE: f32 = 7.6;
pub const HASTE: f32 = 10.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    /// On the way to a good place.
    Walk,
    Pitch,
    Light,
    Rest,
    Douse,
    Pack,
}
/// The camp of an adventurer: a fire, a tent, and somebody who takes both along when they go.
pub struct Bivouac {
    pub who: usize,
    pub fire: Vec3,
    pub tent: Vec3,
    pub yaw: f32,
    pub lit: bool,
    pub up: bool,
    pub stage: Stage,
    t: f32,
    rest: f32,
    /// Made to sleep in, not only to catch one's breath.
    night: bool,
    /// How long one has been taking it down.
    work: f32,
}
impl Bivouac {
    /// Where one sits, a step from the fire with the tent at one's shoulder.
    pub fn seat(&self) -> Vec3 {
        self.fire + Vec3::heading(self.yaw + PI * 0.62) * 1.55
    }
    /// In front of the tent.
    fn step(&self) -> Vec3 {
        self.tent + Vec3::heading(self.yaw) * 1.9
    }
    /// Somebody else takes over in the middle of it all.
    pub fn resume(&mut self) {
        (self.stage, self.t, self.work) = (if self.up { Stage::Rest } else { Stage::Walk }, 0.0, 0.0);
    }
    pub fn covers(&self, x: f32, z: f32, y: f32) -> bool {
        self.up && (x - self.tent.x).hypot(z - self.tent.z) < 1.7 && y < self.tent.y + 2.2
    }
}
/// How a follower is moving: whether they have settled down, how fast they are going, and how long they have stood.
#[derive(Clone, Copy, Default)]
pub struct Tag {
    pub rest: bool,
    pub speed: f32,
    pub idle: f32,
    /// Which place beside the leader is theirs, and which way they were going last.
    place: usize,
    way: f32,
}
impl Tag {
    pub fn turned(&mut self, by: f32) {
        self.way += by;
    }
    /// Comes round in a curve, and slows down for it.
    fn bend(&mut self, ease: f32, y: f32, dt: f32) -> (f32, f32) {
        self.way += turn(self.way, y).clamp(-6.5 * dt, 6.5 * dt);
        (ease * (1.0 - 0.7 * (turn(self.way, y).abs() / 1.6).min(1.0)), self.way)
    }
}
/// To the right and behind, for one companion after another.
const PLACES: [(f32, f32); 5] = [(1.25, 1.75), (-1.30, 1.95), (0.15, 3.3), (1.9, 3.5), (-1.9, 3.6)];
/// Who takes which place, so that they have as little as possible to walk and nobody crosses in front of another. `now` is
/// the places they have already: they only change when it is worth it.
fn settle(l: &[(f32, f32)], now: &[usize]) -> Vec<usize> {
    fn go(l: &[(f32, f32)], now: &[usize], used: &mut Vec<usize>, sum: f32, best: &mut (f32, Vec<usize>)) {
        let i = used.len();
        if sum >= best.0 {
            return;
        }
        if i == l.len() {
            *best = (sum, used.clone());
            return;
        }
        for k in 0..l.len() {
            if used.contains(&k) {
                continue;
            }
            let (x, z) = PLACES[k];
            let d = (l[i].0 - x).hypot(l[i].1 + z);
            used.push(k);
            go(l, now, used, sum + d * d + if now[i] == k { 0.0 } else { 1.8 }, best);
            used.pop();
        }
    }
    let mut best = (f32::MAX, (0..l.len()).collect());
    go(l, now, &mut Vec::new(), 0.0, &mut best);
    best.1
}
#[test]
fn companions_keep_their_side_when_the_leader_turns() {
    // both stand where they belong
    assert_eq!(settle(&[(1.2, -1.8), (-1.3, -1.9)], &[0, 1]), [0, 1]);
    // the leader has turned right round: right is left now, and they trade places instead of crossing
    assert_eq!(settle(&[(-1.2, 1.8), (1.3, 1.9)], &[0, 1]), [1, 0]);
    // almost the same either way: nobody changes
    assert_eq!(settle(&[(0.1, -2.0), (0.0, -2.1)], &[1, 0]), [1, 0]);
}
const FED: [&str; 6] = ["That will keep until morning.", "Nothing goes to waste.", "Good hide. Bad attitude.", "The Guild pays by the claw.", "Hold still. Ah. You are.", "Dinner, and a new pair of boots."];
const PITCHED: [&str; 5] = ["This will do for tonight.", "Dry ground. I will take it.", "Four pegs. I packed three.", "Fire first. Then feelings.", "If it rains, I was never here."];
const PACKED: [&str; 5] = ["Leave nothing but footprints.", "Right. Back to work.", "Fire out, tent down, boots on.", "Nobody will know I slept here.", "Up. The slimes will not hit themselves."];

impl Play {
    /// Which way the hero has been walking lately. Unlike where they look, it does not swing about.
    pub fn trail_update(&mut self, dt: f32) {
        let h = &self.men[0];
        if h.vel.flat() > 0.8 {
            let d = turn(self.trailing, h.vel.yaw());
            self.trailing += d * (1.0 - (-3.2 * dt).exp());
        }
    }
    /// A companion with nothing to fight: a couple of steps behind and to the side, at the leader's own pace,
    /// out of the way when the leader turns, and standing still when nobody is going anywhere.
    pub fn tag_along(&mut self, id: u32, dt: f32) -> Option<Vec3> {
        let hero = &self.men[0];
        let (lead, hs, ride) = (hero.pos, hero.vel.flat(), hero.mount.is_some());
        let h = self.trailing;
        let (fw, right) = (Vec3::heading(h), v3(-h.cos(), 0., h.sin()));
        let l: Vec<&Fighter> = self.men.iter().filter(|m| m.id > 0 && m.helper.is_none() && m.rogue == Who::None && self.buddy != Some(m.id) && (m.mate.is_some() || m.follow > self.time)).take(PLACES.len()).collect();
        let n = l.iter().position(|m| m.id == id).unwrap_or(0);
        let place = if l.len() < 2 { n } else {
            let at: Vec<(f32, f32)> = l.iter().map(|m| m.pos - lead).map(|d| (d.dot(right), d.dot(fw))).collect();
            settle(&at, &l.iter().map(|m| m.tag.place.min(l.len() - 1)).collect::<Vec<_>>())[n]
        };
        let (ox, oz) = PLACES[place.min(4)];
        let (ox, oz) = if ride { (ox * 1.7, oz * 2.0) } else { (ox, oz) };
        let f = self.m(id);
        let (p, top, mut tag) = (f.pos, f.cls.speed, f.tag);
        tag.place = place;
        // the place beside the leader, or right behind where there is no room beside
        let free = |s: &Play, q: Vec3| !s.w.solids.shut(q, 0.35);
        let slot = [lead + right * ox - fw * oz, lead + right * (ox * 0.35) - fw * oz, lead - fw * (oz + 0.6)].into_iter().find(|q| free(self, *q)).unwrap_or(lead);
        // whoever is on another floor of the same house is not near, wherever they stand on the map
        let floors = (lead.y - p.y).abs() > 1.6 && self.w.solids.house(lead.x, lead.z).or(self.w.solids.house(p.x, p.z)).is_some();
        let gap = (slot - p).flat().max(if floors { 6.0 } else { 0.0 });
        let rel = v3(p.x - lead.x, 0., p.z - lead.z);
        let (along, aside, d) = if floors { (-6.0, 0.0, 6.0) } else { (rel.dot(fw), rel.dot(right), rel.len()) };
        tag.idle += dt;
        let base = |hurry: bool| if hurry { HASTE } else { PACE } * top;
        // the leader is walking towards somebody who stands in the way: a step to the side, and let them pass
        let walking = hs > 0.5;
        if walking && along > -0.4 && along < 4.5 && aside.abs() < 1.35 && d < 5.0 {
            let s = if aside.abs() > 0.15 { aside.signum() } else if place == 1 { -1.0 } else { 1.0 };
            let y = (right * s - fw * 0.25).yaw();
            let y = self.w.ways.feel(&self.w.solids, p, y);
            tag.speed = damp(tag.speed, (hs * 0.8).clamp(2.2, 4.6), 9.0, dt);
            (tag.rest, tag.idle) = (false, 0.0);
            let k = tag.speed / base(false);
            let f = self.mm(id);
            (f.tag, f.hurry) = (tag, false);
            return Some(Vec3::heading(y) * k.min(1.0));
        }
        // beside or ahead of a leader who comes this way: wait until they have gone by
        let wait = walking && along > 0.3 && d < 6.0;
        if tag.rest {
            tag.rest = if walking { wait || gap < 0.9 } else { d < 4.4 + place as f32 * 0.5 && d > 0.85 };
        } else {
            tag.rest = wait || !walking && (gap < 0.5 || d < 3.1 + place as f32 * 0.6 && d > 1.25 && along < 1.0);
        }
        let want = if tag.rest { 0.0 } else if walking { (hs + (gap - 0.35) * 1.25).clamp(0.0, 14.0) } else { (1.25 + (gap - 0.5) * 0.75).clamp(1.2, 9.5) };
        tag.speed = damp(tag.speed, want, if tag.rest { 9.0 } else { 5.0 }, dt);
        // whoever is slow on their feet runs harder to keep up with a running leader
        let hurry = gap > 13.0 || tag.speed > base(false) * 0.97;
        if tag.speed < 0.25 {
            // at ease: looks where the leader looks, and now and then somewhere else
            let look = self.men[0].yaw;
            let r = [self.rng.f(), self.rng.f()];
            let f = self.mm(id);
            if tag.idle > 1.4 && f.alive && !f.busy() {
                let to = if tag.idle % 11.0 < 7.0 { look } else { (lead - p).yaw() };
                f.yaw += turn(f.yaw, to) * (1.0 - (-2.6 * dt).exp());
                if tag.idle > 6.0 && r[0] < dt * 0.10 && f.person().is_some_and(|p| p.anim.clip.is_none()) {
                    f.play([&LOOK, &STRETCH, &NOD, &INSPECT][(r[1] * 4.0) as usize % 4], 1.0);
                }
            }
            tag.way = f.yaw;
            (f.tag, f.hurry) = (tag, false);
            return None;
        }
        tag.idle = 0.0;
        let y = if gap > 1.8 {
            let mut n = std::mem::take(&mut self.mm(id).nav);
            let y = self.w.ways.steer(&self.w.solids, &mut n, p, slot, dt);
            self.mm(id).nav = n;
            y
        } else {
            (slot - p).yaw()
        };
        // not through people, and not from side to side
        let (ease, y) = self.wend(Who::Man(id), p, tag.speed, y, Who::Man(0));
        let (ease, y) = tag.bend(ease, y, dt);
        let f = self.mm(id);
        (f.tag, f.hurry) = (tag, hurry);
        Some(Vec3::heading(y) * (tag.speed / base(hurry)).min(1.0) * ease)
    }
    /// An adventurer on their own business. They walk in towns, stride along the roads and only run from a fight.
    pub fn amble(&mut self, id: u32, dt: f32) -> Option<Vec3> {
        let f = self.m(id);
        let (p, to, top, mut tag, shy) = (f.pos, f.hop_goal, f.cls.speed, f.tag, f.shy > self.time);
        let d = v3(to.x - p.x, 0., to.z - p.z);
        let gap = d.len();
        let own = 0.92 + (id as f32 * 1.7).sin() * 0.10;
        let want = if gap < if tag.rest { 0.95 } else { 0.5 } { 0.0 } else if shy { 7.4 } else if haven(p.x, p.z) < 0.0 || gap < 9.0 { (2.45 * own).min(0.6 + gap * 1.4) } else { 4.7 * own };
        tag.rest = want == 0.0;
        tag.speed = damp(tag.speed, want, 5.0, dt);
        tag.idle = if tag.rest { tag.idle + dt } else { 0.0 };
        self.mm(id).tag = tag;
        self.mm(id).hurry = false;
        if tag.speed < 0.2 || gap < 0.2 {
            let f = self.mm(id);
            f.tag.way = f.yaw;
            return None;
        }
        let y = if gap > 1.5 {
            let mut n = std::mem::take(&mut self.mm(id).nav);
            let y = self.w.ways.steer(&self.w.solids, &mut n, p, to, dt);
            self.mm(id).nav = n;
            y
        } else {
            d.yaw()
        };
        let (ease, y) = self.wend(Who::Man(id), p, tag.speed, y, Who::None);
        let (ease, y) = self.mm(id).tag.bend(ease, y, dt);
        Some(Vec3::heading(y) * (tag.speed / (PACE * top)).min(1.0) * ease)
    }

    // ---------- the knife ----------
    /// Walks to what they have brought down and carves it. Says whether that is what they are doing.
    pub fn carves(&mut self, i: usize, id: u32, dt: f32) -> bool {
        let f = self.m(id);
        if f.foe != Who::None || f.rogue != Who::None || !f.alive || f.in_bout {
            self.lives[i].carve = None;
            return false;
        }
        let p = f.pos;
        if let Some((prey, t)) = self.lives[i].carve {
            let t = t + dt;
            let was = t - dt;
            let Some(e) = self.foe(prey).filter(|e| e.c.dead && !e.c.carved) else {
                self.lives[i].carve = None;
                return false;
            };
            let (at, r, blood) = (e.c.pos, e.c.r, e.c.blood);
            let d = (at - p).flat();
            if d > 1.1 + r {
                // too far still, and not for ever
                self.mm(id).hop_goal = at;
                self.lives[i].carve = if self.lives[i].dull > 14.0 { None } else { Some((prey, 0.0)) };
                self.lives[i].dull += dt;
                return true;
            }
            if was <= 0.0 {
                let y = (at - p).yaw();
                self.act(id, "do.butcher", &BUTCHER, Do { face: Some(y), walk: 0.0, still: true, lock: 1.45, ..Default::default() });
                self.mm(id).tool = "knife";
            }
            self.mm(id).hop_goal = p;
            for k in [0.4, 0.76, 1.12] {
                if was < k && t >= k {
                    self.snd("butcher", Some(p), 0.7);
                    self.fx.chunk(at + v3(0., 0.5, 0.), blood, 5, 3.0, 0.07, 0.6);
                }
            }
            if t < 1.45 {
                self.lives[i].carve = Some((prey, t));
                return true;
            }
            let lv = self.rival_level(i) as f32;
            if let Some(e) = self.foes.iter_mut().find(|e| e.c.id == prey) {
                (e.c.carved, e.c.corpse) = (true, 1.2);
            }
            self.fx.puff(at, &[0xd8cfbf], Cloud { n: 8, size: 0.35, ..Default::default() });
            self.lives[i].carve = None;
            self.lives[i].dull = 0.0;
            self.lives[i].spoils += 1;
            let line = self.rng.f() < 0.4;
            let t = self.pick(&FED);
            let f = self.mm(id);
            f.tool = "";
            if line {
                f.line = Some((t, 3.2));
            }
            self.grow(i, 5.0 + lv * 1.5);
            return true;
        }
        // whatever lies near and was not the hero's work
        let prey = self.foes.iter().filter(|e| e.kind().is_some() && e.c.lootable() && e.c.by_me < e.c.max * 0.5 && (e.c.pos - p).flat() < 24.0).filter(|e| !self.lives.iter().any(|l| l.carve.is_some_and(|c| c.0 == e.c.id))).min_by(|a, b| (a.c.pos - p).flat().total_cmp(&(b.c.pos - p).flat())).map(|e| e.c.id);
        let Some(prey) = prey else { return false };
        // not while others of its kind are still about
        if self.foes.iter().any(|e| e.fighting() && !e.c.dead && (e.c.pos - p).flat() < 16.0) {
            return false;
        }
        self.lives[i].dull = 0.0;
        self.lives[i].carve = Some((prey, 0.0));
        true
    }

    // ---------- camps ----------
    fn spot_for_camp(&mut self, near: Vec3) -> Option<(Vec3, Vec3, f32)> {
        for k in 0..60 {
            let a = k as f32 * 2.399 + self.rng.f();
            let fire = self.ground(near + Vec3::heading(a) * (2.5 + k as f32 * 0.32));
            let yaw = self.rng.f() * TAU;
            let tent = self.ground(fire - Vec3::heading(yaw) * 3.3);
            let bad = |s: &Play, q: Vec3, r: f32| s.w.solids.blocked(q.x, q.z, r) || q.y < WATER + 0.7 || road(q.x as f64, q.z as f64) < 6.5 || haven(q.x, q.z) < 12.0;
            if bad(self, fire, 1.5) || bad(self, tent, 1.9) || (fire.y - tent.y).abs() > 0.6 {
                continue;
            }
            let slope = [0.0, 1.57, 3.14, 4.71].iter().map(|b| self.ground(tent + Vec3::heading(*b) * 1.6).y).fold((1e9f32, -1e9f32), |m, y| (m.0.min(y), m.1.max(y)));
            if slope.1 - slope.0 > 0.7 {
                continue;
            }
            if CAMPS.iter().any(|c| (c.x as f32 - fire.x).hypot(c.z as f32 - fire.z) < c.r as f32 + 26.0) || self.bivouacs.iter().any(|b| (b.fire - fire).flat() < 9.0) {
                continue;
            }
            return Some((fire, tent, yaw));
        }
        None
    }
    /// Settles down for the night, or for a while after a long hunt.
    pub fn bivouac(&mut self, i: usize, night: bool) -> bool {
        if self.bivouacs.iter().any(|b| b.who == i) {
            return true;
        }
        let at = v3(self.lives[i].x, 0., self.lives[i].z);
        let Some((fire, tent, yaw)) = self.spot_for_camp(at) else { return false };
        self.bivouacs.push(Bivouac { who: i, fire, tent, yaw, lit: false, up: false, stage: Stage::Walk, t: 0.0, rest: 0.0, night, work: 0.0 });
        self.lives[i].task = "bivouac";
        true
    }
    fn raise_tent(&mut self, k: usize, up: bool) {
        let b = &mut self.bivouacs[k];
        if b.up == up {
            return;
        }
        b.up = up;
        let (p, yaw) = (b.tent, b.yaw);
        for q in [-1.0f32, 1.0] {
            let (x, z) = (p.x + yaw.cos() * q * 1.25, p.z - yaw.sin() * q * 1.25);
            if up {
                self.w.solids.block(Block { x, z, a: 0.28 + yaw.sin().abs() * 1.1, b: 0.28 + yaw.cos().abs() * 1.1, h: 1.85, round: false });
            } else {
                self.w.solids.unblock(x, z);
            }
        }
        self.w.ways.forget();
        self.snd("land", Some(p), 0.7);
        self.fx.puff(p + v3(0., 0.5, 0.), &[0xcbb99c], Cloud { n: 12, size: 0.45, speed: 1.8, ..Default::default() });
    }
    fn kindle(&mut self, k: usize, lit: bool) {
        let b = &mut self.bivouacs[k];
        if b.lit == lit {
            return;
        }
        b.lit = lit;
        let p = b.fire;
        if lit {
            self.snd("fire", Some(p), 0.8);
            self.fx.explode(p + v3(0., 0.3, 0.), 0.5, &[0xfff0b0, 0xf2a03d, 0xd2553a, 0x5b4350]);
        } else {
            self.snd("splash", Some(p), 0.3);
            self.fx.puff(p, &[0x9a94a0], Cloud { n: 12, size: 0.4, rise: 1.5, ..Default::default() });
        }
    }
    /// Kneels down and works with the hands for a moment.
    fn kneel(&mut self, id: u32, to: Vec3) {
        let y = (to - self.m(id).pos).yaw();
        self.act(id, "do.camp", &GATHER, Do { face: Some(y), walk: 0.0, still: true, speed: 0.72, ..Default::default() });
    }
    /// The camp of an adventurer somebody else looks after, as it was last heard of: where the fire and the tent are,
    /// which way it faces, whether it burns and whether the tent is up.
    pub fn mirror_camp(&mut self, i: usize, l: &[f32]) {
        let old = self.bivouacs.iter().position(|b| b.who == i);
        let [fx, fy, fz, tx, ty, tz, yaw, lit, up] = *l else {
            if let Some(k) = old {
                self.raise_tent(k, false);
                self.kindle(k, false);
                self.bivouacs.remove(k);
            }
            return;
        };
        if l.iter().any(|v| !v.is_finite()) {
            return;
        }
        let (fire, tent) = (v3(fx, fy, fz), v3(tx, ty, tz));
        let old = old.filter(|k| {
            let same = (self.bivouacs[*k].fire - fire).flat() < 0.1;
            if !same {
                self.raise_tent(*k, false);
                self.bivouacs.remove(*k);
            }
            same
        });
        let k = old.unwrap_or_else(|| {
            self.bivouacs.push(Bivouac { who: i, fire, tent, yaw, lit: false, up: false, stage: Stage::Rest, t: 0.0, rest: 0.0, night: self.night > 0.42, work: 0.0 });
            self.bivouacs.len() - 1
        });
        self.raise_tent(k, up > 0.0);
        self.kindle(k, lit > 0.0);
    }
    /// One moment in every camp. Those far away go on without being looked at.
    pub fn camps_update(&mut self, dt: f32) {
        let mut k = 0;
        while k < self.bivouacs.len() {
            let i = self.bivouacs[k].who;
            if self.looked_after(i) {
                k += 1;
                continue;
            }
            let id = self.lives[i].f.filter(|id| self.men.iter().any(|m| m.id == *id));
            let done = if self.lives[i].busy { true } else {
                match id {
                    Some(id) => self.camp_moment(k, id, dt),
                    None => {
                        // nobody is there to see it: only the hours pass
                        let morning = self.night < 0.3;
                        let b = &mut self.bivouacs[k];
                        b.rest += dt;
                        (b.lit, b.stage) = (true, Stage::Rest);
                        let over = b.rest > 60.0 && (!b.night || morning);
                        if !b.up {
                            self.raise_tent(k, true);
                        }
                        over
                    }
                }
            };
            if done {
                self.raise_tent(k, false);
                self.kindle(k, false);
                self.bivouacs.remove(k);
                if let Some(id) = id {
                    let f = self.mm(id);
                    (f.tool, f.eats) = ("", "");
                    if f.playing(&SIT) {
                        f.stop();
                    }
                }
                if !self.lives[i].busy {
                    self.lives[i].goal = None;
                }
                continue;
            }
            k += 1;
        }
    }
    fn camp_moment(&mut self, k: usize, id: u32, dt: f32) -> bool {
        let f = self.m(id);
        let (p, busy) = (f.pos, f.busy());
        // someone who has to fight, or was asked to come along, gets up from the fire
        let called = f.follow > self.time;
        if f.foe != Who::None || f.rogue != Who::None || !f.alive || f.shy > self.time {
            let f = self.mm(id);
            (f.tool, f.eats) = ("", "");
            if f.playing(&SIT) {
                f.stop();
            }
            return false;
        }
        let morning = self.night < 0.3;
        let dawn = self.bivouacs[k].rest > 45.0 && (!self.bivouacs[k].night || morning);
        let b = &mut self.bivouacs[k];
        b.t += dt;
        let (t, was, fire, tent, seat, step, stage) = (b.t, b.t - dt, b.fire, b.tent, b.seat(), b.step(), b.stage);
        let to = |s: &mut Play, q: Vec3| {
            s.mm(id).hop_goal = q;
            (q - p).flat() < 1.0
        };
        let turn_to = |s: &mut Play, stage: Stage| {
            let b = &mut s.bivouacs[k];
            (b.stage, b.t) = (stage, 0.0);
        };
        match stage {
            Stage::Walk => {
                if to(self, step) {
                    turn_to(self, Stage::Pitch);
                } else if t > 40.0 {
                    return true;
                }
            }
            Stage::Pitch => {
                self.mm(id).hop_goal = p;
                self.mm(id).tool = "none";
                if !busy && t < 3.2 {
                    self.kneel(id, tent);
                }
                if was < 3.2 && t >= 3.2 {
                    self.raise_tent(k, true);
                    let line = self.pick(&PITCHED);
                    self.mm(id).line = Some((line, 3.4));
                }
                if t > 4.0 {
                    turn_to(self, Stage::Light);
                }
            }
            Stage::Light => {
                let near = (fire - p).flat() < 1.9;
                if !near {
                    self.mm(id).hop_goal = fire + (p - fire).norm() * 1.3;
                    self.bivouacs[k].t = 0.0;
                    if t > 12.0 {
                        turn_to(self, Stage::Rest);
                    }
                } else {
                    self.mm(id).hop_goal = p;
                    if !busy && t < 1.6 {
                        self.kneel(id, fire);
                    }
                    if was < 1.6 && t >= 1.6 {
                        self.kindle(k, true);
                    }
                    if t > 2.4 {
                        turn_to(self, Stage::Rest);
                    }
                }
            }
            Stage::Rest => {
                self.bivouacs[k].rest += dt;
                if dawn || called {
                    let f = self.mm(id);
                    f.eats = "";
                    f.stop();
                    turn_to(self, Stage::Douse);
                    return false;
                }
                if !to(self, seat) && !self.m(id).playing(&SIT) {
                    return false;
                }
                self.mm(id).hop_goal = p;
                let y = (fire - p).yaw();
                let f = self.mm(id);
                f.yaw += turn(f.yaw, y) * (1.0 - (-6.0 * dt).exp());
                f.tool = "none";
                f.life = (f.life + f.max * 0.03 * dt).min(f.max);
                // down on the log itself, not only near it
                f.pos.x = damp(f.pos.x, seat.x, 5.0, dt);
                f.pos.z = damp(f.pos.z, seat.z, 5.0, dt);
                if !f.playing(&SIT) {
                    f.play(&SIT, 1.0);
                }
            }
            Stage::Douse => {
                if (fire - p).flat() > 2.1 {
                    self.mm(id).hop_goal = fire + (p - fire).norm() * 1.4;
                    self.bivouacs[k].t = if t > 10.0 { 1.2 } else { 0.0 };
                } else {
                    self.mm(id).hop_goal = p;
                    if !busy && t < 1.2 {
                        self.kneel(id, fire);
                    }
                }
                if was < 1.2 && self.bivouacs[k].t >= 1.2 {
                    self.kindle(k, false);
                }
                if t > 2.0 && !self.bivouacs[k].lit {
                    turn_to(self, Stage::Pack);
                }
            }
            Stage::Pack => {
                // the clock for the work itself starts when one is there
                if self.bivouacs[k].work == 0.0 && !to(self, step) && t < 12.0 {
                    return false;
                }
                self.mm(id).hop_goal = p;
                self.bivouacs[k].work += dt;
                let work = self.bivouacs[k].work;
                if !busy && work < 2.6 {
                    self.kneel(id, tent);
                }
                if work >= 2.6 && self.bivouacs[k].up {
                    self.raise_tent(k, false);
                    let line = self.pick(&PACKED);
                    self.mm(id).line = Some((line, 3.4));
                    self.mm(id).tool = "";
                }
                if work > 3.6 {
                    return true;
                }
            }
        }
        false
    }
}
