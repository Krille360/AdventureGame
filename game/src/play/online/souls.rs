//! People in towns. Everybody who lives there is a group of their own: whoever is nearest moves them, and whoever
//! talks to them.

use super::*;
use super::folk::{Calm, Role};
use super::men::news;
use super::people::PEOPLE;

const STATES: [Calm; 3] = [Calm::Calm, Calm::Flee, Calm::Cower];
const HOME: u8 = 3;
/// How long somebody lies where they fell before the place is free for another.
const LAID_OUT: f32 = 160.0;
/// Whoever is there is spoken of every other second. So long without a word, while others are spoken of, and they have gone.
const SILENT: f32 = 5.0;

/// What others were told last about somebody.
#[derive(Default)]
pub struct Told {
    pos: Vec3,
    yaw: f32,
    state: u8,
    foe: (u8, u32),
    hp: f32,
    t: f32,
    pub(super) clip: (usize, f32, bool),
    line: (usize, f32),
}

impl Folk {
    pub fn key(&self) -> u32 {
        SOUL + self.i as u32
    }
}
impl Play {
    pub(super) fn resident(&self, key: u32) -> Option<usize> {
        if !(SOUL..SOUL + PEOPLE.len() as u32).contains(&key) {
            return None;
        }
        self.folk.iter().position(|f| f.key() == key)
    }
    /// Somebody has come into view. Until it is known who moves them they only stand there.
    pub fn stranger(&self, i: usize, c: &Creature) -> Option<Box<Ghost>> {
        self.net.as_ref().filter(|n| !n.own.contains(&(SOUL + i as u32))).map(|_| Box::new(Ghost::of(c)))
    }
    pub(super) fn resident_is(&mut self, group: u32, mine: bool) {
        let Some(i) = self.resident(group) else { return };
        let f = &mut self.folk[i];
        if mine {
            f.ghost = None;
            f.foe = Who::None;
        } else if f.ghost.is_none() {
            f.forget_plans();
            f.ghost = Some(Box::new(Ghost::of(&f.c)));
        }
    }
    /// One wants to talk to somebody.
    pub fn address(&mut self, i: usize) {
        if self.folk[i].ghost.is_some() {
            let g = self.folk[i].key();
            self.take_over(g);
        }
    }

    // ---------- what is told ----------
    pub(super) fn tell_souls(&mut self) -> Vec<Say> {
        let time = self.time;
        let mut l = Vec::new();
        let mut souls = Vec::new();
        for i in 0..self.folk.len() {
            let f = &self.folk[i];
            if f.ghost.is_some() || f.c.dead || !self.watched(f.c.pos, CLOSE) {
                continue;
            }
            let state = if f.hidden() { HOME } else { STATES.iter().position(|s| *s == f.state).unwrap_or(0) as u8 };
            let (key, foe) = (f.key(), self.outward(f.foe));
            let f = &mut self.folk[i];
            let now = f.person().and_then(|p| p.anim.clip.map(|c| (c, p.anim.t, p.anim.rate)));
            let work = f.craft();
            if let Some(m) = news(&mut f.sent.clip, now, |c| work.is_some_and(|w| std::ptr::eq(w, *c))) {
                l.push(Say::Gesture { key, group: key, clip: m.0, rate: m.1 });
            }
            // words that have just been said
            let line = f.line.map_or((0, 0.0), |l| (l.0.as_ptr() as usize, l.1));
            if let Some((t, _)) = f.line.filter(|_| line.0 != f.sent.line.0 || line.1 > f.sent.line.1) {
                l.push(Say::Line { key, group: key, text: t.into() });
            }
            f.sent.line = line;
            let (c, s) = (&f.c, &mut f.sent);
            // most stand still most of the time
            if (c.pos - s.pos).flat() < 0.04 && turn(c.yaw, s.yaw).abs() < 0.05 && s.state == state && s.foe == foe && s.hp == c.hp && time - s.t < 2.0 {
                continue;
            }
            (s.pos, s.yaw, s.state, s.foe, s.hp, s.t) = (c.pos, c.yaw, state, foe, c.hp, time);
            souls.push(wire::Soul { key, pos: a3(c.pos), yaw: c.yaw, speed: f.vel.flat(), state, foe, hp: c.hp, max: c.max });
        }
        l.extend(souls.chunks(200).map(|s| Say::Souls { souls: s.to_vec() }));
        l
    }
    /// One's own guard strikes.
    pub fn show_guard(&mut self, i: usize, sweep: bool) {
        let f = &self.folk[i];
        if self.net.is_some() && f.ghost.is_none() {
            let what = wire::Assault { key: f.key(), group: f.key(), attack: sweep as u8, on: self.outward(f.foe), hold: 0.0, land: a3(f.c.pos) };
            self.outbox.push(Say::Assault { what });
        }
    }
    /// Somebody who lives in a town has died, and is mourned everywhere.
    pub fn buried(&mut self, i: usize, by: Who) {
        let f = &self.folk[i];
        if self.net.is_some() && f.ghost.is_none() {
            let key = f.key();
            self.tell_death(key, key, by, LAID_OUT);
        }
    }

    // ---------- what is heard ----------
    pub(super) fn soul(&mut self, s: wire::Soul) {
        if self.net.as_ref().is_none_or(|n| n.own.contains(&s.key)) {
            return;
        }
        let foe = self.inward(s.foe);
        let Some(i) = self.resident(s.key).or_else(|| self.comes_from_afar(s.key, vec(s.pos))) else { return };
        let f = &mut self.folk[i];
        if f.c.dead {
            return;
        }
        let pos = vec(s.pos);
        let was = f.state;
        f.ghost = Some(Box::new(Ghost { pos, vel: Vec3::heading(s.yaw) * s.speed.clamp(0.0, 12.0), yaw: s.yaw, air: 0.0, age: 0.0 }));
        f.within(s.state == HOME);
        f.lost = false;
        f.state = STATES.get(s.state as usize).copied().unwrap_or(Calm::Calm);
        if was != f.state && f.state == Calm::Calm {
            f.stop();
        }
        f.foe = foe;
        (f.c.hp, f.c.max) = (s.hp.max(1.0), s.max.max(1.0));
    }
    /// Somebody who lives far from here has walked all the way, and is seen for the first time.
    fn comes_from_afar(&mut self, key: u32, at: Vec3) -> Option<usize> {
        let i = key.checked_sub(SOUL)? as usize;
        if !(at - self.men[0].pos).flat().lt(&88.0) || self.out_there.get(i) != Some(&false) || super::town::twins()[i] {
            return None;
        }
        self.out_there[i] = true;
        self.appear(i);
        let k = self.resident(key)?;
        self.folk[k].c.pos = at;
        Some(k)
    }
    pub(super) fn guard_strikes(&mut self, a: wire::Assault) {
        let on = self.inward(a.on);
        let Some(i) = self.resident(a.key).filter(|i| self.folk[*i].ghost.is_some() && self.folk[*i].role == Role::Guard) else { return };
        let f = &mut self.folk[i];
        f.foe = on;
        f.strikes(a.attack == 1);
        let p = f.c.pos;
        self.voice("human", "attack", p, 1.0);
    }

    // ---------- other players' townsfolk ----------
    /// One moment for somebody another program moves.
    pub fn shade(&mut self, i: usize, dt: f32) {
        let hero = self.men[0].pos;
        let near = (self.folk[i].c.pos - hero).flat();
        // as long as nothing at all is heard, everybody stays on the screen
        let news = self.net.as_ref().is_some_and(|n| n.age - n.news_t < 2.5);
        let f = &mut self.folk[i];
        let Some(g) = &mut f.ghost else { return };
        g.age += dt;
        f.lost |= news && g.age > SILENT;
        let to = g.pos + g.vel * g.age.min(0.35);
        let k = 1.0 - (-9.0 * dt).exp();
        let (yaw, speed) = (g.yaw, if g.age > 1.0 { 0.0 } else { g.vel.flat() });
        f.c.active = near < 88.0 && !f.hidden();
        let was = f.c.pos;
        f.c.pos = if (to - f.c.pos).flat() > 6.0 { to } else { f.c.pos.lerp(to, k) };
        // whoever is spoken to looks up, whoever moves them
        let y = if f.heed && !f.d.sit { (hero - f.c.pos).yaw() } else { yaw };
        f.c.yaw += (turn(f.c.yaw, y) * (1.0 - (-8.0 * dt).exp())).clamp(-7.0 * dt, 7.0 * dt);
        let moves = (f.c.pos - was).flat() / dt.max(1e-3);
        f.vel = Vec3::heading(yaw) * speed;
        // the legs go by the ground, whatever was heard about the speed
        f.steps.v = speed;
        f.steps.pace(if speed > 0.1 { moves.min(speed * 1.3) } else { 0.0 }, dt);
        f.c.status(dt);
        if let Some(l) = &mut f.line {
            l.1 -= dt;
        }
        f.line.take_if(|l| l.1 <= 0.0);
        if !f.c.active {
            return;
        }
        if speed < 0.1 && f.state == Calm::Calm && (f.c.home - f.c.pos).flat() < 1.2 {
            self.work(i, dt, false);
        }
        let f = &self.folk[i];
        let w = f.who();
        self.smoulder(w, dt);
        self.guard_swings(i, dt);
        self.stand_up(i, dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    fn play(x: f32, z: f32) -> Play {
        ink::gl::blind();
        let f = crate::ui::fonts();
        let mut s = Save::fresh("Ada", "knight", "human");
        s.set("clock", 0.4);
        let mut p = Play::new(s, World::new(&f[2], &f[0], &mut |_| {}), Rc::new(assets::Assets::new()));
        p.men[0].pos = v3(x, p.height(x, z), z);
        p
    }
    #[test]
    fn a_fright_passes() {
        let mut p = play(224.0, 345.0);
        (0..60).for_each(|_| p.folk_update(1.0 / 30.0));
        // somebody else's hero has struck one of them
        let i = p.folk.iter().position(|f| f.role == Role::Plain && !f.d.keeper && !f.d.named && !f.d.sit && !f.hidden() && !f.toils).unwrap();
        p.scene = Some((p.folk[i].c.pos, 6.0));
        p.foes.clear();
        p.folk_update(1.0 / 30.0);
        assert!(p.folk[i].state == Calm::Cower);
        for _ in 0..(30 * 12) {
            p.foes.clear();
            p.folk_update(1.0 / 30.0);
        }
        assert!(p.folk.iter().all(|f| f.state != Calm::Cower && !f.playing(&crate::actors::clips::COWER)), "somebody is still on their knees");
    }
    #[test]
    fn nobody_stands_where_nobody_is() {
        let mut p = play(224.0, 345.0);
        let (say, ear) = std::sync::mpsc::channel();
        p.connect(Online::new(Link::beside(|_| {}, ear), &Welcome::default(), &Arrival { you: 1, ..Arrival::default() }));
        let turn = |p: &mut Play, secs: f32, tells: &[(u32, Vec3)]| {
            for t in 0..(secs * 30.0) as usize {
                if t % 15 == 0 {
                    let souls = tells.iter().map(|(key, q)| wire::Soul { key: *key, pos: a3(*q), yaw: 0.0, speed: 0.0, state: 0, foe: (0, 0), hp: 50.0, max: 50.0 }).collect();
                    say.send(Ok(Hear::Souls { souls })).unwrap();
                }
                p.listen();
                p.net.as_mut().unwrap().age += 1.0 / 30.0;
                p.folk_update(1.0 / 30.0);
            }
        };
        turn(&mut p, 2.0, &[]);
        let l: Vec<(u32, Vec3)> = p.folk.iter().map(|f| (f.key(), f.c.pos)).collect();
        assert!(l.len() > 5);
        turn(&mut p, 9.0, &l);
        assert!(l.iter().all(|k| !p.folk[p.resident(k.0).unwrap()].lost), "whoever is spoken of is there");
        // the first one goes away, where nobody can see them any more
        turn(&mut p, 9.0, &l[1..]);
        let f = &p.folk[p.resident(l[0].0).unwrap()];
        assert!(f.hidden() && !f.c.active, "{} stands there and is not there", f.d.name);
        turn(&mut p, 1.0, &l);
        assert!(!p.folk[p.resident(l[0].0).unwrap()].hidden());
        // and somebody who lives in another town altogether comes walking
        let far = PEOPLE.iter().zip(super::town::twins()).position(|(d, t)| !t && (d.x - 224.0).hypot(d.z - 345.0) > 400.0 && d.walk.is_empty()).unwrap() as u32 + SOUL;
        assert!(p.resident(far).is_none());
        turn(&mut p, 1.0, &[(far, v3(228.0, 0., 345.0))]);
        let f = &p.folk[p.resident(far).expect("nobody comes")];
        assert!((f.c.pos - v3(228.0, 0., 345.0)).flat() < 1.0 && f.c.active);
    }
}
