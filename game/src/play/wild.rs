//! Wild animals. They graze, run when they are hunted, and can be carved up.

use super::combat::*;
use super::fighter::*;
use super::foes::*;
use super::kinds::*;
use super::nav::Nav;
use super::*;

pub struct Breed {
    pub name: &'static str,
    pub model: &'static str,
    max: f32,
    r: f32,
    voice: &'static str,
    speed: f32,
    shy: f32,
    yields: &'static [(&'static str, u32, u32)],
    xp: u32,
    weight: f32,
}
pub static BREEDS: [Breed; 4] = [
    Breed { name: "Deer", model: "deer", max: 85., r: 0.7, voice: "deer", speed: 8.2, shy: 12., yields: &[("game", 2, 3), ("hide", 1, 1)], xp: 14, weight: 1.0 },
    Breed { name: "Fox", model: "fox", max: 45., r: 0.45, voice: "fox", speed: 7.8, shy: 8., yields: &[("small", 1, 1), ("hide", 1, 1)], xp: 9, weight: 1.0 },
    Breed { name: "Hare", model: "hare", max: 22., r: 0.35, voice: "hare", speed: 8.4, shy: 6., yields: &[("small", 1, 1)], xp: 5, weight: 1.0 },
    Breed { name: "Boar", model: "boar", max: 190., r: 0.75, voice: "boar", speed: 6.6, shy: 0., yields: &[("game", 3, 4), ("hide", 1, 2)], xp: 26, weight: 1.6 },
];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Graze,
    Walk,
    Flee,
    Alert,
    Curious,
    Warn,
    Hunt,
    Charge,
}
pub struct Beastly {
    pub b: &'static Breed,
    mode: Mode,
    t: f32,
    nerve: f32,
    tame: f32,
    zig: f32,
    away: f32,
    scare: Who,
    foe: Who,
    trust: f32,
    sense: f32,
    still: f32,
    goal: Option<Vec3>,
    prey: u32,
    stalk: bool,
    fed: f32,
    cd: f32,
    wind: f32,
    rush: f32,
    done: bool,
    nav: Nav,
    /// How it holds itself just now.
    pub shown: Act,
}
impl Beastly {
    pub fn brave(&self) -> bool {
        self.b.shy == 0.0
    }
}
impl Play {
    pub fn stock(&mut self, name: &str, x: f32, z: f32, lair: Option<usize>) {
        if self.w.solids.blocked(x, z, 1.0) {
            if let Some(l) = lair {
                self.dens[l].gone = true;
            }
            return;
        }
        let b = BREEDS.iter().find(|b| b.name == name).unwrap_or(&BREEDS[0]);
        let id = self.fresh();
        let mut c = Creature::new(id, b.name, v3(x, self.height(x, z), z), b.max);
        (c.r, c.voice, c.weight, c.xp) = (b.r, b.voice, b.weight, b.xp);
        c.yields = b.yields.to_vec();
        c.yaw = self.rng.range(0., TAU);
        let r = &mut self.rng;
        let beast = Beastly { b, mode: Mode::Graze, t: r.range(0., 4.), nerve: r.range(0.65, 1.4), tame: r.f(), zig: r.f() * 6.0, away: 0.0, scare: Who::None, foe: Who::None, trust: 0.0, sense: r.f() * 0.2, still: 0.0, goal: None, prey: 0, stalk: false, fed: 0.0, cd: 0.0, wind: 0.0, rush: 0.0, done: false, nav: Nav::default(), shown: Act::default() };
        let seed = r.f();
        let mut f = Foe::bare(c, Sort::Animal(Box::new(beast)));
        let p = Puppet::new(self.a.models.get(b.model), 0, 1.0, seed);
        f.c.height = p.height();
        f.form = Form::Puppet(Box::new(p));
        f.lair = lair;
        self.foes.push(f);
    }
    fn beast(&mut self, i: usize) -> &mut Beastly {
        match &mut self.foes[i].sort {
            Sort::Animal(b) => b,
            _ => unreachable!(),
        }
    }
    fn bolt(&mut self, i: usize, from: Who, t: f32) {
        let q = self.pos_of(from).unwrap_or(self.men[0].pos);
        let p = self.foes[i].c.pos;
        let r = [self.rng.range(-0.3, 0.3), self.rng.f()];
        let b = self.beast(i);
        if b.mode != Mode::Flee {
            b.away = (p - q).yaw() + r[0];
            if r[1] < 0.5 {
                self.cry(i, "alert");
            }
        }
        let b = self.beast(i);
        (b.mode, b.t, b.scare) = (Mode::Flee, t, from);
    }
    pub fn animal_hurt(&mut self, i: usize, by: Who) {
        let p = self.foes[i].c.pos;
        let brave = self.beast(i).brave();
        self.beast(i).trust = 0.0;
        if brave {
            let b = self.beast(i);
            (b.mode, b.foe) = (Mode::Charge, by);
        } else {
            self.bolt(i, by, 7.0);
        }
        for j in 0..self.foes.len() {
            if j == i || self.foes[j].c.dead || !matches!(self.foes[j].sort, Sort::Animal(_)) || (self.foes[j].c.pos - p).flat() > 16.0 {
                continue;
            }
            if self.beast(j).brave() {
                if brave {
                    let b = self.beast(j);
                    (b.mode, b.foe) = (Mode::Charge, by);
                }
            } else {
                self.bolt(j, by, 5.0);
            }
        }
    }
    /// The nearest thing to be afraid of. Sound and movement count for more than distance.
    fn danger(&self, i: usize) -> (Who, f32) {
        let f = &self.foes[i];
        let Sort::Animal(b) = &f.sort else { return (Who::None, 0.0) };
        let mut best = (Who::None, 0.0);
        let mut feel = |w: Who, p: Vec3, reach: f32| {
            let v = reach * b.nerve / (p - f.c.pos).flat().max(0.5);
            if v > best.1 {
                best = (w, v);
            }
        };
        for m in self.men.iter().filter(|m| m.alive && m.hidden <= 0.0) {
            let s = m.vel.flat();
            feel(m.who(), m.pos, b.b.shy * if s > 6.5 || m.mount.is_some() { 1.15 } else if s > 1.0 { 0.62 } else { 0.3 } * (1.0 - 0.6 * b.trust));
        }
        for e in self.foes.iter().filter(|e| !e.c.dead && e.c.active) {
            if e.is("wolf") {
                feel(e.who(), e.c.pos, b.b.shy * 0.9);
            } else if let (Sort::Animal(q), "Hare") = (&e.sort, b.b.name) {
                if q.b.name == "Fox" {
                    feel(e.who(), e.c.pos, if q.prey == f.c.id && q.stalk { 2.4 } else { 5.0 });
                }
            }
        }
        best
    }
    pub fn animal(&mut self, i: usize, dt: f32) {
        let hero = self.men[0].pos;
        let far = (self.foes[i].c.pos - hero).flat();
        if self.foes[i].c.dead {
            if self.net.is_none() {
                self.foes[i].respawn = self.foes[i].respawn.min(140.0);
            }
            return self.corpse(i, dt, far);
        }
        if self.foes[i].ghost.is_some() {
            return self.haunt(i, dt);
        }
        if self.eyes(self.foes[i].c.pos) > 68.0 {
            self.foes[i].c.active = false;
            return;
        }
        self.foes[i].c.active = true;
        let w = self.foes[i].who();
        self.smoulder(w, dt);
        if self.foes[i].c.dead {
            return;
        }
        let (time, night) = (self.time, self.night);
        let go = self.foes[i].c.status(dt);
        let (p, home, yaw, id) = (self.foes[i].c.pos, self.foes[i].c.home, self.foes[i].c.yaw, self.foes[i].c.id);
        let name = self.beast(i).b.name;
        let herd: Vec<usize> = if name == "Deer" { (0..self.foes.len()).filter(|j| *j != i && !self.foes[*j].c.dead && matches!(&self.foes[*j].sort, Sort::Animal(b) if b.b.name == "Deer") && (self.foes[*j].c.home - home).flat() < 9.0 && (self.foes[*j].c.pos - p).flat() < 40.0).collect() } else { vec![] };
        let r = [self.rng.f(), self.rng.f(), self.rng.f(), self.rng.f(), self.rng.f()];
        let quiet = self.men[0].vel.flat() < 0.2 && !self.men[0].busy();
        self.beast(i).t -= dt;
        self.beast(i).sense -= dt;
        if self.beast(i).sense < 0.0 {
            self.beast(i).sense = 0.2;
            if !self.beast(i).brave() {
                let (by, k) = self.danger(i);
                let mode = self.beast(i).mode;
                if k > 1.0 {
                    self.bolt(i, by, 2.4 + r[0] * 1.6);
                    let away = self.beast(i).away;
                    for j in &herd {
                        if self.beast(*j).mode != Mode::Flee {
                            self.bolt(*j, by, 3.0);
                            self.beast(*j).away = away;
                        }
                    }
                } else if k > 0.55 && mode != Mode::Flee && mode != Mode::Alert {
                    let b = self.beast(i);
                    (b.mode, b.t, b.scare) = (Mode::Alert, 1.5 + r[0] * 1.5, by);
                    for j in &herd {
                        let b = self.beast(*j);
                        if b.mode == Mode::Graze && r[1] < 0.7 {
                            (b.mode, b.t, b.scare) = (Mode::Alert, 2.0, by);
                        }
                    }
                }
            } else if self.beast(i).mode != Mode::Charge {
                // the boar warns first: it snorts and scrapes. Whoever backs off is spared the rest
                let nerve = self.beast(i).nerve;
                let near = self.men.iter().find(|m| m.alive && m.hidden <= 0.0 && (m.pos - p).flat() < 5.5 * nerve).map(|m| m.who());
                let b = self.beast(i);
                if let Some(w) = near {
                    if b.mode != Mode::Warn {
                        (b.mode, b.foe, b.t) = (Mode::Warn, w, 2.1);
                        self.cry(i, "alert");
                    }
                } else if b.mode == Mode::Warn {
                    b.mode = Mode::Graze;
                }
            }
            // the fox stalks hares
            if name == "Fox" && self.beast(i).mode == Mode::Graze && self.beast(i).fed < time && r[2] < 0.06 {
                let h = self.foes.iter().find(|a| matches!(&a.sort, Sort::Animal(b) if b.b.name == "Hare") && !a.c.dead && a.c.active && (a.c.pos - p).flat() < 20.0).map(|a| a.c.id);
                if let Some(h) = h {
                    let b = self.beast(i);
                    (b.prey, b.mode, b.t) = (h, Mode::Hunt, 14.0);
                }
            }
            // the curious one comes closer to someone who stands quite still
            let b = self.beast(i);
            b.still = if quiet { b.still + 0.2 } else { 0.0 };
            if b.tame > 0.62 && !b.brave() && b.still > 5.0 && far < 22.0 && far > 4.0 && !matches!(b.mode, Mode::Flee | Mode::Hunt) {
                (b.mode, b.t) = (Mode::Curious, 6.0);
            }
        }
        let (mut v, mut y) = (0.0f32, yaw);
        let mut act = Act { hurt: (self.foes[i].c.st.stun > 0.0) as u8 as f32, ..Default::default() };
        let hare = self.foes[i].c.st.hare > 0.0;
        if go > 0.0 || hare {
            let b = self.beast(i);
            let (top, scare, foe) = (b.b.speed, b.scare, b.foe);
            match self.beast(i).mode {
                Mode::Flee => {
                    let from = self.pos_of(scare).filter(|q| (*q - p).flat() < 26.0);
                    let b = self.beast(i);
                    v = top;
                    if let Some(q) = from {
                        b.away += turn(b.away, (p - q).yaw()) * (dt * 2.2).min(1.0);
                    }
                    y = b.away + if name == "Hare" { (time * 4.2 + b.zig).sin().signum() * 0.75 } else { (time * 1.3 + b.zig).sin() * 0.18 };
                    let mut c = Vec3::ZERO;
                    for j in &herd {
                        if self.beast(*j).mode == Mode::Flee {
                            c += Vec3::heading(self.foes[*j].c.yaw);
                        }
                    }
                    if c.len() > 0.1 {
                        y += turn(y, c.yaw()) * 0.45;
                    }
                    y = self.w.ways.feel(&self.w.solids, p, y);
                    let b = self.beast(i);
                    if b.t < 0.0 {
                        (b.mode, b.t) = (Mode::Alert, 2.5);
                    }
                }
                Mode::Alert => {
                    if let Some(q) = self.pos_of(scare) {
                        y = (q - p).yaw();
                    }
                    let b = self.beast(i);
                    if b.t < 0.0 {
                        (b.mode, b.goal, b.t) = (Mode::Walk, Some(home), 6.0);
                    }
                }
                Mode::Curious => {
                    y = (hero - p).yaw();
                    let b = self.beast(i);
                    if far > 3.2 {
                        v = if (time * 0.8 + b.zig).sin() > -0.2 { 1.1 } else { 0.0 };
                    } else {
                        act.graze = 1.0;
                        b.trust = (b.trust + dt * 0.05).min(1.0);
                    }
                    if b.t < 0.0 || b.still == 0.0 {
                        b.mode = Mode::Graze;
                    }
                }
                Mode::Warn => {
                    let q = self.pos_of(foe).unwrap_or(hero);
                    y = (q - p).yaw();
                    act.crouch = 0.5 + 0.5 * (time * 9.0).sin();
                    act.bite = 0.3;
                    if self.beast(i).t < 0.0 {
                        self.beast(i).mode = Mode::Charge;
                    }
                }
                Mode::Hunt => {
                    let q = self.beast(i).prey;
                    let h = self.foes.iter().position(|a| a.c.id == q && !a.c.dead && (a.c.pos - p).flat() < 26.0);
                    let b = self.beast(i);
                    if let (Some(h), true) = (h, b.t > 0.0) {
                        let at = self.foes[h].c.pos;
                        let runs = self.beast(h).mode == Mode::Flee;
                        let d = (at - p).flat();
                        let mut n = std::mem::take(&mut self.beast(i).nav);
                        y = self.w.ways.steer(&self.w.solids, &mut n, p, at, dt);
                        let b = self.beast(i);
                        b.nav = n;
                        b.stalk = d > 5.0 && !runs;
                        if b.stalk {
                            v = 1.7;
                            act.crouch = 0.7;
                        } else {
                            v = top * 1.08;
                            if d < 1.0 {
                                (b.fed, b.mode, b.stalk) = (time + 120.0, Mode::Graze, false);
                                act.bite = 1.0;
                                self.take(Who::Foe(q), 40.0, Hit { src: Who::Foe(id), ..Default::default() });
                                self.snd("munch", Some(p), 1.0);
                            }
                        }
                    } else {
                        (b.mode, b.stalk) = (Mode::Graze, false);
                    }
                }
                Mode::Charge => {
                    let m = self.mark(foe).or_else(|| self.mark(Who::Man(0)));
                    if let Some(m) = m {
                        let d = (m.pos - p).flat();
                        y = (m.pos - p).yaw();
                        let off = turn(yaw, y).abs();
                        let b = self.beast(i);
                        b.cd -= dt;
                        if b.rush > 0.0 {
                            b.rush -= dt;
                            v = 11.0;
                            y = yaw + turn(yaw, y) * dt * 1.6;
                            act.bite = 0.6;
                            if !b.done && d < 1.7 {
                                (b.done, b.rush) = (true, 0.1);
                                if let Who::Man(q) = m.who {
                                    self.hurt(q, 20.0, Hit { src: Who::Foe(id), kb: 9.0, ..Default::default() });
                                }
                            }
                        } else if b.cd <= 0.0 && d < 8.0 {
                            act.crouch = 1.0;
                            b.wind += dt;
                            if b.wind > 0.6 && off < 0.3 {
                                (b.wind, b.cd, b.rush, b.done) = (0.0, 2.0, 0.7, false);
                                self.cry(i, "attack");
                            }
                        } else {
                            v = if d > 4.0 { 5.0 } else { 0.0 };
                        }
                        let weak = self.foes[i].c.hp < self.foes[i].c.max * 0.25;
                        let b = self.beast(i);
                        if d > 24.0 || (p - home).flat() > 45.0 {
                            (b.mode, b.goal) = (Mode::Walk, Some(home));
                        }
                        if weak && b.nerve > 1.0 {
                            (b.mode, b.away, b.t) = (Mode::Flee, (p - m.pos).yaw(), 6.0);
                        }
                    } else {
                        let b = self.beast(i);
                        (b.mode, b.goal) = (Mode::Walk, Some(home));
                    }
                }
                Mode::Graze | Mode::Walk => {
                    // at night they lie down, and one of the herd keeps watch
                    if night > 0.6 && (herd.is_empty() || herd[0] < i) {
                        act.crouch = 1.0;
                    } else {
                        let lead = herd.first().filter(|j| **j < i).map(|j| self.foes[*j].c.pos);
                        let b = self.beast(i);
                        if b.t < 0.0 {
                            b.t = 3.0 + r[0] * 5.0;
                            if r[1] < 0.55 {
                                (b.mode, b.goal) = (Mode::Graze, None);
                            } else {
                                b.mode = Mode::Walk;
                                b.goal = Some(lead.unwrap_or(home) + Vec3::heading(r[2] * TAU) * if lead.is_some() { 2.0 + r[3] * 3.0 } else { 11.0 });
                            }
                        }
                        match b.goal {
                            Some(g) if (g - p).flat() > 1.0 => {
                                v = if (g - p).flat() > 14.0 { 3.0 } else { 1.5 };
                                let mut n = std::mem::take(&mut b.nav);
                                y = self.w.ways.steer(&self.w.solids, &mut n, p, g, dt);
                                self.beast(i).nav = n;
                            }
                            _ => act.graze = if (b.t * 0.7 + home.x).sin() > -0.4 { 1.0 } else { 0.0 },
                        }
                    }
                }
            }
        }
        let f = &mut self.foes[i];
        f.c.yaw += turn(f.c.yaw, y) * (1.0 - (-7.0 * dt).exp());
        let m = Vec3::heading(f.c.yaw) * (v * go);
        f.vel = m;
        f.c.physics(dt, m, &self.w.solids);
        act.speed = v * go;
        if let Sort::Animal(b) = &mut f.sort {
            b.shown = act;
        }
        let (pos, yaw) = (f.c.pos, f.c.yaw);
        if let Form::Puppet(p) = &mut f.form {
            p.beast(dt, time, pos, yaw, act);
        }
    }
}
