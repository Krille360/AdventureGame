//! Common sense for townsfolk: in out of the rain, away from monsters, round each other in the street,
//! and nobody inside a wall or inside somebody else.

use super::folk::*;
use super::foes::Sort;
use super::kinds::*;
use super::people::*;
use super::*;
use std::sync::OnceLock;

const EEK: [&str; 8] = ["Monster! Inside, everyone!", "Run! Leave the cabbages!", "It has TEETH!", "Guards! GUARDS!", "Bolt the door!", "Not again! Not on a market day!", "Get the children in!", "I am too slow for this!"];
const OVER: [&str; 5] = ["Is it gone?", "You first. No, you.", "I was not hiding. I was checking the cellar.", "My soup went cold for that.", "Somebody ought to do something. Somebody else."];
const WET: [&str; 6] = ["Not on the good hat!", "My knees were right!", "In, in, in!", "The washing! THE WASHING!", "Lovely. Soup for the garden.", "I just swept!"];

/// Those who were written down twice. They would stand inside each other and walk in step for ever.
pub fn twins() -> &'static [bool] {
    static T: OnceLock<Vec<bool>> = OnceLock::new();
    T.get_or_init(|| {
        PEOPLE.iter().enumerate().map(|(i, p)| PEOPLE[..i].iter().any(|q| q.name == p.name && q.realm == p.realm && q.walk == p.walk && q.shop == p.shop && (q.x - p.x).hypot(q.z - p.z) < 0.1)).collect()
    })
}
/// What keeps someone behind a door.
#[derive(Clone, Copy, Default)]
pub struct Shelter {
    /// How long until they dare to come out, or feel like it.
    pub wait: f32,
    /// In there because of something with teeth.
    pub scared: bool,
}
/// Notices when somebody pushes against something without getting anywhere.
#[derive(Clone, Copy, Default)]
pub struct Stuck {
    at: Vec3,
    t: f32,
    n: u32,
}

impl Play {
    /// Something dangerous near a place, and how near.
    fn menace(&self, p: Vec3) -> Option<(Who, Vec3, f32)> {
        self.foes.iter().filter(|e| e.c.active && !e.c.dead && !e.harmless()).filter_map(|e| {
            let d = (e.c.pos - p).flat() - e.c.r;
            let reach = match &e.sort {
                Sort::Monster(k) => (if e.fighting() { 24.0 } else { 15.0 }) + if k.boss { 8.0 } else { 0.0 },
                Sort::Dragon(_) => 55.0,
                Sort::Animal(_) => 5.0,
                Sort::Dummy(_) => return None,
            };
            (d < reach && (e.c.pos.y - p.y).abs() < 30.0).then_some((e.who(), e.c.pos, d))
        }).min_by(|a, b| a.2.total_cmp(&b.2))
    }
    /// Looks around now and then. Whoever is no fighter runs when a monster comes.
    pub(super) fn wary(&mut self, i: usize, dt: f32) {
        let f = &mut self.folk[i];
        f.sense -= dt;
        if f.sense > 0.0 || f.role == Role::Guard || f.state == Calm::Flee {
            return;
        }
        let p = f.c.pos;
        f.sense = 0.32 + (p.x * 3.7 + p.z).sin().abs() * 0.2;
        let Some((who, at, d)) = self.menace(p) else { return };
        // behind a wall one only hears it, and that takes it being close
        if d > 9.0 && !self.w.solids.sight(p + v3(0., 1.6, 0.), at + v3(0., 1.2, 0.)) {
            return;
        }
        // under a roof one stays where one is
        if indoors(p.x, p.z).is_some() {
            return;
        }
        let r = self.rng.f();
        let t = self.pick(&EEK);
        let f = &mut self.folk[i];
        f.state = Calm::Flee;
        f.t = 7.0;
        f.told = false;
        f.threat = who;
        f.plan = None;
        f.pause = 0.0;
        f.porch = None;
        f.stop();
        f.express(crate::actors::face::PAIN, 5.0);
        if r < 0.45 {
            f.say(t, 2.8);
        }
    }
    /// The door to make for. Not everybody takes the same one, and nobody runs towards what they run from.
    pub(super) fn refuge(&self, i: usize, from: Option<Vec3>, far: f32) -> Option<Vec3> {
        let f = &self.folk[i];
        let p = f.c.pos;
        let mut l: Vec<(f32, Vec3)> = self.w.built.porches.iter().filter_map(|q| {
            let d = (*q - p).flat();
            if d > far {
                return None;
            }
            if let Some(m) = from {
                let (to, away) = ((*q - p).norm(), (m - p).norm());
                if (m - *q).flat() < d + 3.0 || to.dot(away) > 0.55 && d > 3.0 {
                    return None;
                }
            }
            // a door that others are on their way to is a little farther off
            let busy = self.folk.iter().filter(|o| o.c.id != f.c.id && !o.hidden() && o.porch.is_some_and(|o| (o - *q).flat() < 0.5)).count();
            Some((d + busy as f32 * 5.0, *q))
        }).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        l.first().map(|q| q.1)
    }
    /// Behind a door already. Says whether they stay there.
    pub(super) fn stays_in(&mut self, i: usize, dt: f32) -> bool {
        let night = self.night > 0.35 && !self.folk[i].d.walk.is_empty();
        let wet = self.sky.rain > 0.3 && !self.sky.snow || self.sky.rain > 0.75;
        let f = &self.folk[i];
        let (door, scared) = (f.c.pos, f.shelter.scared);
        if scared && self.menace(door).is_some() {
            self.folk[i].shelter.wait = 6.0 + (door.x * 1.3).sin().abs() * 9.0;
            return true;
        }
        if night || wet {
            // they come out one by one afterwards, not all at the stroke of the last drop
            self.folk[i].shelter.wait = 2.0 + (self.folk[i].c.id as f32 * 7.31).sin().abs() * 24.0;
            return true;
        }
        self.folk[i].shelter.wait -= dt;
        if self.folk[i].shelter.wait > 0.0 {
            return true;
        }
        // not out into somebody who stands on the step
        if self.folk.iter().any(|o| o.c.active && !o.hidden() && !o.c.dead && (o.c.pos - door).flat() < 0.9) || (self.men[0].pos - door).flat() < 0.9 {
            return true;
        }
        let t = self.pick(&OVER);
        let near = (self.men[0].pos - door).flat() < 26.0;
        if near {
            self.snd("door", Some(door), 0.5);
        }
        let f = &mut self.folk[i];
        f.shelter = Shelter::default();
        f.sense = 0.5;
        if scared && near {
            f.say(t, 3.0);
        }
        false
    }
    /// Reasons to go in: it is late, or it pours and there is no umbrella to stand under.
    pub(super) fn wants_in(&self, i: usize) -> bool {
        let f = &self.folk[i];
        if f.role == Role::Guard || f.d.keeper || f.d.named || !f.d.ruler.is_empty() || !f.d.court.is_empty() || indoors(f.c.pos.x, f.c.pos.z).is_some() || f.c.pos.x > DEPTH {
            return false;
        }
        let late = self.night > 0.55 && !f.owl && !f.d.walk.is_empty();
        let pours = if self.sky.snow { self.sky.rain > 0.8 } else { self.sky.rain > if f.umbrella.is_some() { 0.80 } else { 0.34 } };
        late || pours
    }
    /// Goes to a door and through it. In the rain one does not stroll.
    pub(super) fn homeward(&mut self, i: usize, dt: f32) -> Option<(f32, f32)> {
        let wet = self.sky.rain > 0.34;
        let p = self.folk[i].c.pos;
        // a moment to look up at the sky first: not everybody starts at once
        let f = &mut self.folk[i];
        if f.porch.is_none() {
            f.shelter.wait += dt;
            if f.shelter.wait < (f.c.id as f32 * 3.17).sin().abs() * if wet { 4.0 } else { 14.0 } {
                return None;
            }
        }
        if self.folk[i].porch.is_none() {
            let to = self.refuge(i, None, 70.0)?;
            let r = self.rng.f();
            let t = self.pick(&WET);
            let f = &mut self.folk[i];
            f.porch = Some(to);
            f.plan = None;
            f.stop();
            if wet && r < 0.25 {
                f.say(t, 2.6);
            }
        }
        let q = self.folk[i].porch?;
        if (q - p).flat() < 1.25 {
            let f = &mut self.folk[i];
            f.indoors = true;
            f.shelter = Shelter { wait: 5.0, scared: false };
            f.c.pos = v3(q.x, p.y, q.z);
            if (p - self.men[0].pos).flat() < 30.0 {
                self.snd("door", Some(p), 0.5);
            }
            return Some((0.0, self.folk[i].c.yaw));
        }
        let own = 0.9 + (self.folk[i].c.id as f32 * 1.7).sin().abs() * 0.25;
        Some((if wet { 4.4 } else { 2.2 } * own, self.walks(i, q, dt)))
    }
    /// Runs: through a door if there is one the right way, otherwise to a guard, otherwise just away.
    pub(super) fn runs(&mut self, i: usize, dt: f32, hero: Vec3) -> (f32, f32) {
        let threat = self.folk[i].threat;
        let beast = matches!(threat, Who::Foe(_));
        let gone = beast && self.mark(threat).is_none();
        let from = self.pos_of(threat).unwrap_or(hero);
        let p = self.folk[i].c.pos;
        let near = (p - from).flat();
        if beast {
            if self.folk[i].porch.is_none() && !gone {
                self.folk[i].porch = self.refuge(i, Some(from), 46.0);
            }
            if let Some(q) = self.folk[i].porch {
                let f = &mut self.folk[i];
                if (q - p).flat() < 1.25 {
                    f.indoors = true;
                    f.shelter = Shelter { wait: 12.0, scared: true };
                    f.state = Calm::Calm;
                    f.threat = Who::None;
                    f.c.pos = v3(q.x, p.y, q.z);
                    if (p - hero).flat() < 40.0 {
                        self.snd("door", Some(p), 0.9);
                    }
                    return (0.0, self.folk[i].c.yaw);
                }
                f.t -= dt;
                if f.t < -14.0 || gone && f.t < 3.0 {
                    f.state = Calm::Calm;
                    f.porch = None;
                }
                return (5.8, self.walks(i, q, dt));
            }
        }
        let g = self.folk.iter().filter(|q| q.role == Role::Guard && !q.c.dead && q.c.active).map(|q| (q.c.pos, (q.c.pos - p).flat())).min_by(|a, b| a.1.total_cmp(&b.1));
        let y = match g {
            Some((q, d)) if d < 40.0 && (q - from).flat() > 3.0 && (!beast || (q - p).norm().dot((from - p).norm()) < 0.5) => {
                if d < 4.0 && !self.folk[i].told {
                    self.folk[i].told = true;
                    let t = if beast { self.pick(&["There! It is behind me!", "Do something! You have a spear!"]) } else { self.pick(&["That one! There!", "Guard! Over there!"]) };
                    self.folk[i].say(t, 3.0);
                }
                // behind the guard, not onto his toes
                let behind = q + (q - from).norm() * 2.6;
                self.walks(i, behind, dt)
            }
            _ => {
                let y = (p - from).yaw() + (self.time * 2.0 + self.folk[i].c.home.x).sin() * 0.35;
                self.w.ways.feel(&self.w.solids, p, y)
            }
        };
        let f = &mut self.folk[i];
        f.t -= dt;
        if f.t < 0.0 {
            // no resting while it is still about
            if beast && !gone && near < 24.0 {
                f.t = 3.0;
            } else {
                f.state = Calm::Calm;
                f.threat = Who::None;
                f.porch = None;
            }
        }
        (5.6, y)
    }
    /// Keeps to the right when somebody comes the other way, and steps aside for a hero in a hurry.
    pub(super) fn courteous(&self, i: usize, v: f32, y: f32) -> (f32, f32) {
        let f = &self.folk[i];
        let p = f.c.pos;
        let ahead = Vec3::heading(y);
        let mut best: Option<(f32, f32)> = None;
        for o in self.folk.iter().filter(|o| o.c.id != f.c.id && o.c.active && !o.c.dead && !o.hidden()) {
            let d = v3(o.c.pos.x - p.x, 0., o.c.pos.z - p.z);
            let l = d.len();
            if l > 1.9 || l < 0.01 {
                continue;
            }
            let front = d.dot(ahead) / l;
            if front > 0.45 && best.is_none_or(|b| l < b.0) {
                // the same way as oneself: a little slower. Towards one: round to the right
                let with = o.vel.flat() > 0.3 && o.vel.norm().dot(ahead) > 0.5;
                best = Some((l, if with { 0.0 } else { -0.75 * (1.0 - l / 1.9) - 0.12 }));
            }
        }
        match best {
            Some((l, t)) if t == 0.0 => (v * (l / 1.6).clamp(0.45, 1.0), y),
            Some((_, t)) => {
                let y2 = y + t;
                let q = p + Vec3::heading(y2) * 0.9;
                if self.w.solids.blocked(q.x, q.z, 0.3) { (v * 0.8, y - t) } else { (v, y2) }
            }
            None => (v, y),
        }
    }
    /// Somebody who has pushed against the same thing for a long while thinks again, or turns up where there is room.
    pub(super) fn unstick(&mut self, i: usize, wants: bool, dt: f32) {
        let seen = self.needs_pose(self.folk[i].c.pos, 2.0) && (self.folk[i].c.pos - self.men[0].pos).flat() < 45.0;
        let f = &mut self.folk[i];
        if !wants {
            f.stuck = Stuck { at: f.c.pos, ..Default::default() };
            return;
        }
        f.stuck.t += dt;
        if f.stuck.t < 2.4 {
            return;
        }
        let moved = (f.c.pos - f.stuck.at).flat();
        f.stuck = Stuck { at: f.c.pos, t: 0.0, n: if moved < 0.5 { f.stuck.n + 1 } else { 0 } };
        if f.stuck.n == 0 {
            return;
        }
        // another way, another errand, another door
        f.plan = None;
        f.porch = None;
        if f.state == Calm::Calm && !f.d.walk.is_empty() {
            let n = NETS[f.net].at;
            let links = n[f.at].3;
            f.next = links[f.stuck.n as usize % links.len()];
        }
        if f.stuck.n >= 3 && !seen {
            let p = f.c.pos;
            let to = if f.d.walk.is_empty() { f.c.home } else {
                let n = NETS[f.net].at;
                let b = (0..n.len()).min_by(|a, b| (n[*a].1 - p.x).hypot(n[*a].2 - p.z).total_cmp(&(n[*b].1 - p.x).hypot(n[*b].2 - p.z))).unwrap_or(0);
                (f.at, f.next) = (b, n[b].3[0]);
                v3(n[b].1, p.y, n[b].2)
            };
            let q = self.free_place(to, 0.38);
            let f = &mut self.folk[i];
            f.c.pos = q;
            f.stuck = Stuck { at: q, ..Default::default() };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nobody_stands_twice_in_the_same_place() {
        let t = twins();
        assert!(t.iter().filter(|t| **t).count() >= 35, "the table still has its doubles");
        let guards: Vec<&F> = PEOPLE.iter().zip(t).filter(|(p, t)| p.role == "guard" && p.walk.is_empty() && !**t).map(|p| p.0).collect();
        for (i, a) in guards.iter().enumerate() {
            for b in &guards[..i] {
                assert!((a.x - b.x).hypot(a.z - b.z) > 0.9, "two guards at {} {}", a.x, a.z);
            }
        }
    }
}
