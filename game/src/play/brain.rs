//! The mind of those who duel. It learns by reward what pays off in every situation: how far away the other one is,
//! what they are doing, and how much life and strength is left. The ground was trained in thousands of matches in
//! the first game; from there it goes on learning from you.

use super::fighter::*;
use super::kinds::*;
use super::*;
use std::collections::HashMap;

pub const MOVES: [&str; 12] = ["close", "back", "left", "right", "lmb", "rmb", "z", "x", "c", "q", "dodge", "wait"];
type Row = [f32; 12];
struct Step {
    k: i32,
    a: usize,
    r: f32,
    n: i32,
    ok: [bool; 12],
}
#[derive(Default)]
pub struct Mind {
    t: f32,
    k: Option<i32>,
    a: usize,
    me: f32,
    foe: f32,
    who: Who,
    block: f32,
    trail: Vec<Step>,
}
#[derive(Default)]
pub struct Brains {
    tables: HashMap<&'static str, HashMap<i32, Row>>,
    seen: HashMap<(&'static str, i32, usize), f32>,
}
/// Common sense before anything is learned.
fn prior(cls: &str, k: i32, m: usize) -> f32 {
    let (r, foe) = (k / 32 % 5, k / 4 % 4);
    let far = matches!(cls, "hunter" | "mage" | "alchemist");
    match MOVES[m] {
        "lmb" => if far { if r < 1 { 0.5 } else { 2.0 } } else if r == 0 { 2.5 } else { -1.0 },
        "close" => if far { if r > 3 { 1.5 } else { -1.0 } } else if r > 0 { 1.6 } else { 0.0 },
        "back" => if far && r < 2 { 1.2 } else { -0.6 },
        "dodge" => if foe == 1 && r < 2 { 1.6 } else { -0.5 },
        "wait" => -0.8,
        "left" | "right" => if far { 0.5 } else { -0.1 },
        _ => if r < 3 { 1.0 } else { 0.0 },
    }
}
impl Brains {
    pub fn load(s: &Save) -> Brains {
        let mut b = Brains::default();
        let mut cls = "";
        for l in include_str!("instinct.txt").lines() {
            if let Some(c) = l.strip_prefix('@') {
                cls = class(c).id;
                continue;
            }
            let v: Vec<f32> = l.split(' ').filter_map(|x| x.parse().ok()).collect();
            if v.len() == 13 {
                b.tables.entry(cls).or_default().insert(v[0] as i32, std::array::from_fn(|i| v[i + 1] / 10.0));
            }
        }
        for (k, v) in s.words("brain.") {
            let Some((c, k)) = k.split_once('.') else { continue };
            let v: Vec<f32> = v.split(' ').filter_map(|x| x.parse().ok()).collect();
            if let (Ok(k), 12) = (k.parse(), v.len()) {
                b.tables.entry(class(c).id).or_default().insert(k, std::array::from_fn(|i| v[i] / 10.0));
            }
        }
        b
    }
    fn row(&mut self, cls: &'static str, k: i32) -> &mut Row {
        self.tables.entry(cls).or_default().entry(k).or_insert_with(|| std::array::from_fn(|m| prior(cls, k, m)))
    }
}
impl Play {
    /// The situation as a number: distance, what the other one does, own life and strength.
    fn sense(&self, id: u32, t: &combat::Mark) -> i32 {
        let f = self.m(id);
        let l = (t.pos - f.pos).flat() - t.r;
        let r = if l < 2.0 { 0 } else if l < 4.5 { 1 } else if l < 9.0 { 2 } else if l < 17.0 { 3 } else { 4 };
        let (does, far) = match t.who {
            Who::Man(i) => {
                let q = self.m(i);
                let hits = q.draw.is_some() || q.action.as_ref().is_some_and(|a| a.events.first().is_some_and(|e| a.t < e.0 + 0.02));
                (if q.guard > 0.5 { 3 } else if hits { 1 } else if q.stun > 0.0 || q.busy() { 2 } else { 0 }, q.far())
            }
            Who::Foe(i) => self.foe(i).map_or((0, false), |f| (f.doing(), false)),
            _ => (0, false),
        };
        (far as i32 * 5 + r) * 32 + does * 4 + (f.life < f.max * 0.4) as i32 * 2 + (f.res > f.pool * 0.45) as i32
    }
    fn can(&self, id: u32, m: usize, luck: bool) -> bool {
        if m < 4 || m == 11 {
            return true;
        }
        let f = self.m(id);
        let key = MOVES[m];
        let Some((_, k)) = self.skill_at(id, key) else { return false };
        f.cd.get(key).is_none_or(|c| *c <= 0.0) && f.res >= k.cost && !(key == "rmb" && f.is("alchemist") && luck)
    }
    fn digest(&mut self, id: u32, foe: Who, e: Step, end: f32) {
        let cls = self.m(id).cls.id;
        let next = if end != 0.0 { end } else { 0.88 * self.brains.row(cls, e.n).iter().zip(e.ok).filter(|q| q.1).map(|q| *q.0).fold(-1e9, f32::max) };
        let n = self.brains.seen.entry((cls, e.k, e.a)).or_insert(0.0);
        *n += 1.0;
        let k = (0.3 / (1.0 + *n * 0.05)).max(0.03);
        let w = self.brains.row(cls, e.k);
        w[e.a] = (w[e.a] + k * (e.r + next - w[e.a])).clamp(-40.0, 40.0);
        if foe == Who::Man(0) {
            let t = w.iter().map(|v| format!("{}", (v * 10.0).round())).collect::<Vec<_>>().join(" ");
            self.s.say(&format!("brain.{cls}.{}", e.k), &t);
        }
    }
    /// The last word when a match is over.
    pub fn verdict(&mut self, id: u32, foe: Who, won: bool) {
        let m = std::mem::take(&mut self.mm(id).mind);
        for (i, e) in m.trail.into_iter().enumerate() {
            self.digest(id, foe, e, if i > 0 { 0.0 } else if won { 12.0 } else { -12.0 });
        }
    }
    /// Fights for someone. `skill` from 0 to 1 is how often they do what they know is best. Gives where to walk.
    pub fn duelist(&mut self, id: u32, t: combat::Mark, dt: f32, skill: f32, learn: bool) -> Option<Vec3> {
        let f = self.m(id);
        let (pos, cls, far) = (f.pos, f.cls.id, f.far());
        let d = t.pos - pos;
        let y = d.yaw();
        let l = d.flat() - t.r;
        let lead = if cls == "hunter" { (l / 42.0).clamp(0.0, 0.6) } else { (l / 24.0).clamp(0.0, 0.7) * 0.7 };
        let f = self.mm(id);
        f.aim_yaw = y;
        f.target = t.who;
        f.aim_at = t.pos + t.vel * lead + v3(0., 1., 0.);
        if f.draw.is_some_and(|h| h > 0.72 || l < 2.5) {
            self.release(id, "lmb");
        }
        let f = self.mm(id);
        if f.held.contains_key("rmb") && cls == "knight" {
            f.mind.block -= dt;
            if f.mind.block < 0.0 {
                self.release(id, "rmb");
            }
        }
        self.mm(id).mind.t -= dt;
        if self.m(id).mind.t <= 0.0 {
            let k = self.sense(id, &t);
            let luck = self.rng.f() < 0.6;
            let ok: [bool; 12] = std::array::from_fn(|m| self.can(id, m, luck));
            let foe_life = match t.who {
                Who::Man(i) => (self.m(i).life, self.m(i).max),
                w => self.creature(w).map_or((1.0, 1.0), |c| (c.hp, c.max)),
            };
            let (life, max) = (self.m(id).life, self.m(id).max);
            let m = &mut self.mm(id).mind;
            // reward: damage done less damage taken, and a little against standing around
            if let (Some(pk), true) = (m.k, m.who == t.who) {
                let dealt = ((m.foe - foe_life.0) / foe_life.1 * 60.0).clamp(-4.0, 14.0);
                let taken = ((m.me - life) / max * 60.0).clamp(-4.0, 14.0);
                if learn {
                    let a = m.a;
                    m.trail.insert(0, Step { k: pk, a, r: -taken * 0.75 - 0.05, n: k, ok });
                    if m.trail.len() > 1 {
                        m.trail[1].r -= taken * 0.25;
                    }
                    let i = m.trail.iter().position(|e| e.a > 3 && e.a < 10).unwrap_or(0);
                    m.trail[i].r += dealt;
                    if m.trail.len() > 4 {
                        let e = m.trail.pop().unwrap();
                        self.digest(id, t.who, e, 0.0);
                    }
                }
            } else {
                m.trail.clear();
            }
            let q = *self.brains.row(cls, k);
            let mut a = 11;
            if self.rng.f() < 1.0 - skill {
                let l: Vec<usize> = (0..12).filter(|i| ok[*i]).collect();
                a = l[self.rng.below(l.len())];
            } else {
                let mut v = -1e9;
                for i in (0..12).filter(|i| ok[*i]) {
                    let x = q[i] + self.rng.f() * 0.15;
                    if x > v {
                        (v, a) = (x, i);
                    }
                }
            }
            let next = 0.28 * (0.85 + self.rng.f() * 0.3);
            let m = &mut self.mm(id).mind;
            (m.k, m.a, m.me, m.foe, m.who, m.t) = (Some(k), a, life, foe_life.0, t.who, next);
            if !self.m(id).busy() {
                match MOVES[a] {
                    "lmb" => {
                        self.press(id, "lmb");
                        if cls == "hunter" {
                            self.mm(id).mind.t = 0.85;
                        } else {
                            self.release(id, "lmb");
                        }
                    }
                    "rmb" if cls == "knight" => {
                        self.press(id, "rmb");
                        self.mm(id).mind.block = 0.55;
                    }
                    "dodge" => {
                        let mine = self.s.f("habit.side");
                        let side = if t.who == Who::Man(0) && mine.abs() > 0.2 { -mine.signum() } else if self.rng.f() < 0.5 { 1.0 } else { -1.0 };
                        let back = if far { -0.7 } else { 0.1 };
                        self.mm(id).wish = Some(v3(y.cos() * side + y.sin() * back, 0., -y.sin() * side + y.cos() * back));
                        self.press(id, "dodge");
                        self.release(id, "dodge");
                    }
                    k if a > 3 && a < 10 => {
                        self.press(id, k);
                        self.release(id, k);
                    }
                    _ => {}
                }
            }
        }
        if let Some((c, r)) = self.bout.as_ref().map(|b| b.ring) {
            if (pos - c).flat() > r - 1.2 {
                return Some((c - pos).scale(v3(1., 0., 1.)).norm());
            }
        }
        if l > 6.0 && !self.w.ways.clear(&self.w.solids, pos, t.pos, false) {
            let mut n = std::mem::take(&mut self.mm(id).nav);
            let w = self.w.ways.steer(&self.w.solids, &mut n, pos, t.pos, dt);
            self.mm(id).nav = n;
            return Some(Vec3::heading(w));
        }
        let go = |d: f32| Some(Vec3::heading(y + d));
        let k = self.m(id).mind.k.unwrap_or(0);
        match MOVES[self.m(id).mind.a] {
            "close" => if l > 0.9 { go(0.12) } else { None },
            "back" => go(PI * 0.92),
            "left" => go(if far { 1.7 } else { 1.25 }),
            "right" => go(if far { -1.7 } else { -1.25 }),
            "wait" => None,
            "lmb" => if far { go(if l < 6.0 { 2.4 } else if l > 16.0 { 0.5 } else if k % 2 == 1 { 1.6 } else { -1.6 }) } else if l > 1.1 { go(0.0) } else { None },
            _ => if !far && l > 1.4 { go(0.0) } else { None },
        }
    }
}
