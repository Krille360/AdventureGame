//! Looks at everybody for a while and counts what does not look right: legs that walk without getting anywhere, people who
//! push against things, turn on the spot, stand about for no reason, or whose hands jump. For scripts that try things out.

use super::*;
use crate::actors::{anim::Clip, rig};
use std::collections::HashMap;

/// What is remembered about somebody from one moment to the next.
#[derive(Default)]
struct Track {
    name: String,
    at: Vec3,
    /// Where they were half a second ago, and how far they have come since on the ground and in their legs.
    from: Vec3,
    span: f32,
    legs: f32,
    asked: f32,
    yaw: f32,
    /// How far they have turned in all, and what came of it.
    turned: f32,
    faced: f32,
    whirl: f32,
    hands: [[Vec3; 2]; 2],
    seen: u32,
    clip: Option<(&'static Clip, f32)>,
    since: f32,
    blank: f32,
    bad: [f32; KINDS],
    /// The greatest jump: how far, which hand, how long the movement was that was played, how far it had come, and whether
    /// there was a wall within reach.
    worst: (f32, usize, f32, f32, bool),
}
const KINDS: usize = 10;
const NAMES: [&str; KINDS] = ["legs run on the spot", "slides on still legs", "pushes without moving", "whirls about", "stands about blankly", "hand jumps", "clip starts over", "inside a wall", "inside somebody", "snaps round at once"];
/// Counted in seconds, or else in times.
const TIMES: [bool; KINDS] = [false, false, false, false, false, true, true, false, false, true];

#[derive(Default)]
pub struct Study {
    who: HashMap<u32, Track>,
    time: f32,
    people: f32,
    /// How everybody spends their time: walking, busy with something, talking, behind a door, and none of these.
    days: [f32; 5],
    /// What those who are free to do as they like have set their minds on.
    aims: HashMap<&'static str, f32>,
}
impl Study {
    fn look(&mut self, dt: f32, id: u32, name: &str, p: &Person, at: Vec3, yaw: f32, asked: f32, spare: bool) {
        let t = self.who.entry(id).or_default();
        let hand = |b: usize| Quat::axis(Vec3::Y, -p.yaw).rot(p.at(b, Vec3::ZERO) - p.pos);
        let hands = [hand(rig::HAND_L), hand(rig::HAND_R)];
        if t.seen == 0 || (t.at - at).flat() > 2.0 {
            let bad = t.bad;
            *t = Track { name: name.into(), at, from: at, yaw, hands: [[hands[0]; 2], [hands[1]; 2]], seen: 1, clip: p.anim.clip.map(|c| (c, p.anim.t)), bad, worst: t.worst, ..Default::default() };
            return;
        }
        t.seen += 1;
        let went = (t.at - at).flat() / dt.max(1e-4);
        t.at = at;
        // half a second at a time, so that one short step does not count
        t.span += dt;
        t.legs += p.anim.pace() * dt;
        t.asked += asked * dt;
        if t.span >= 0.5 {
            let (way, legs, asked) = ((at - t.from).flat() / t.span, t.legs / t.span, t.asked / t.span);
            t.bad[0] += if legs > 0.6 && way < legs * 0.4 { t.span } else { 0.0 };
            t.bad[1] += if way > 0.5 && legs < way * 0.35 { t.span } else { 0.0 };
            t.bad[2] += if asked > 0.4 && way < asked * 0.3 { t.span } else { 0.0 };
            (t.from, t.span, t.legs, t.asked) = (at, 0.0, 0.0, 0.0);
        }
        let d = turn(t.yaw, yaw);
        t.bad[9] += (d.abs() > 0.55) as u32 as f32;
        t.yaw = yaw;
        t.turned += d.abs();
        t.faced += d;
        t.whirl += dt;
        if t.whirl >= 1.0 {
            t.bad[3] += if t.turned > 4.5 || t.turned - t.faced.abs() > 1.3 { t.whirl } else { 0.0 };
            (t.turned, t.faced, t.whirl) = (0.0, 0.0, 0.0);
        }
        t.blank = if spare && went < 0.1 && p.anim.clip.is_none() { t.blank + dt } else { 0.0 };
        if t.blank > 4.0 {
            t.bad[4] += dt;
        }
        for (h, now) in hands.into_iter().enumerate() {
            let [a, b] = t.hands[h];
            // a hand on its way somewhere keeps its speed. One that glitches does not
            let jerk = (now - b * 2.0 + a).len();
            let strikes = p.anim.clip.is_some_and(|c| c.hit > 0.0);
            if t.seen > 4 && jerk > 0.11 && !strikes {
                t.bad[5] += 1.0;
                if jerk > t.worst.0 {
                    t.worst = (jerk, h, p.anim.clip.map_or(0.0, |c| c.dur), p.anim.t, p.walls[0].is_some());
                }
            }
            t.hands[h] = [b, now];
        }
        t.since += dt;
        let clip = p.anim.clip.map(|c| (c, p.anim.t));
        match (t.clip, clip) {
            (Some((a, s)), Some((b, u))) if std::ptr::eq(a, b) => t.bad[6] += (u < s && !a.repeat && s < a.dur * 0.8) as u32 as f32,
            (Some((a, s)), None) if s < a.dur * 0.5 && t.since < 0.5 => t.bad[6] += 1.0,
            (None, Some(_)) => t.since = 0.0,
            _ => {}
        }
        t.clip = clip;
    }
    pub fn report(&self) -> String {
        let minutes = self.people / 60.0;
        let mut o = format!("{:.0} s, {:.1} minutes of people\n", self.time, minutes);
        let all: f32 = self.days.iter().sum::<f32>().max(1e-3);
        for (n, v) in ["walks", "busy", "talks", "at home", "nothing"].iter().zip(self.days) {
            o += &format!("  {n} {:.0} %", v / all * 100.0);
        }
        o.push('\n');
        let all: f32 = self.aims.values().sum::<f32>().max(1e-3);
        let mut l: Vec<_> = self.aims.iter().collect();
        l.sort_by(|a, b| b.1.total_cmp(a.1));
        o += &format!("  of the free: {}\n", l.iter().map(|(k, v)| format!("{k} {:.0} %", **v / all * 100.0)).collect::<Vec<_>>().join("  "));
        for k in 0..KINDS {
            let sum: f32 = self.who.values().map(|t| t.bad[k]).sum();
            let mut l: Vec<&Track> = self.who.values().filter(|t| t.bad[k] > 0.0).collect();
            l.sort_by(|a, b| b.bad[k].total_cmp(&a.bad[k]));
            let who: Vec<String> = l.iter().take(4).map(|t| format!("{} {:.0} at {:.0} {:.0}", t.name, t.bad[k], t.at.x, t.at.z)).collect();
            o += &format!("  {:<24}{:>8.2} {} a minute, {} of {}  ({})\n", NAMES[k], sum / minutes.max(1e-3), if TIMES[k] { "times" } else { "s" }, l.len(), self.who.len(), who.join(", "));
        }
        let mut l: Vec<&Track> = self.who.values().filter(|t| t.bad[5] > 0.0).collect();
        l.sort_by(|a, b| b.bad[5].total_cmp(&a.bad[5]));
        for t in l.iter().take(12) {
            let (far, h, dur, at, wall) = t.worst;
            o += &format!("    {} {:.0} times, worst {:.2} m, {} hand, movement of {dur:.2} s at {at:.2}{}\n", t.name, t.bad[5], far, ["left", "right"][h], if wall { ", by a wall" } else { "" });
        }
        o
    }
}
impl Play {
    /// How many are up to what.
    pub fn pastimes(&self) -> String {
        let mut l: HashMap<&str, usize> = HashMap::new();
        for k in self.folk.iter().filter(|f| f.c.active && !f.c.dead).filter_map(|f| f.errand_name()) {
            *l.entry(k).or_default() += 1;
        }
        format!("{l:?}")
    }
    /// The nearest one who is up to something, and where to stand to see them without a wall in between.
    pub fn somebody(&self, what: &str, far: f32, up: f32, side: f32) -> Option<(Vec3, Vec3)> {
        let hero = self.men[0].pos;
        let mut l: Vec<&folk::Folk> = self.folk.iter().filter(|f| f.c.active && !f.hidden() && !f.c.dead && (f.errand_name() == Some(what) || what == "umbrella" && f.umbrella.is_some() || what == "toiler" && f.toils && f.vel.flat() < 0.2 || f.d.name == what || f.d.job == what && f.d.job.len() > 1)).collect();
        l.sort_by(|a, b| (a.c.pos - hero).flat().total_cmp(&(b.c.pos - hero).flat()));
        l.into_iter().find_map(|f| {
            let to = f.c.pos + v3(0., 1.15, 0.);
            (0..12).map(|k| f.c.yaw + side + k as f32 * 0.52).map(|y| {
                let q = f.c.pos + Vec3::heading(y) * far;
                v3(q.x, self.w.solids.height(q.x, q.z).max(f.c.pos.y - 1.0) + up, q.z)
            }).find(|e| !self.w.solids.blocked(e.x, e.z, 0.4) && self.w.solids.sight(*e, to)).map(|e| (e, to))
        })
    }
    /// One moment more.
    pub fn study_folk(&mut self, s: &mut Study, dt: f32) {
        self.studied = true;
        s.time += dt;
        let hero = self.men[0].pos;
        for i in 0..self.folk.len() {
            let f = &self.folk[i];
            if f.c.dead || (f.c.pos - hero).flat() > 80.0 {
                continue;
            }
            s.people += dt;
            let went = f.vel.flat() > 0.2;
            let busy = matches!(&f.form, Form::Person(p) if p.anim.clip.is_some());
            s.days[if f.hidden() { 3 } else if went { 0 } else if f.line.is_some() { 2 } else if busy { 1 } else { 4 }] += dt;
            if let Some(k) = f.errand_name() {
                *s.aims.entry(k).or_default() += dt;
            }
            if !f.c.active || f.hidden() {
                s.who.entry(f.c.id).or_default().seen = 0;
                continue;
            }
            let Form::Person(p) = &f.form else { continue };
            let loose = !f.d.keeper && !f.d.sit && !f.d.always && f.role != folk::Role::Guard && f.d.job.is_empty();
            s.look(dt, f.c.id, &f.d.name.to_string(), p, f.c.pos, f.c.yaw, f.vel.flat(), loose);
            let t = s.who.get_mut(&f.c.id).unwrap();
            if !f.d.keeper && f.d.job.is_empty() && f.d.y == 0.0 && self.w.solids.blocked(f.c.pos.x, f.c.pos.z, 0.08) {
                t.bad[7] += dt;
            }
            if self.folk.iter().any(|o| o.c.id != f.c.id && o.c.active && !o.c.dead && !o.hidden() && (o.c.pos - f.c.pos).flat() < 0.45) {
                t.bad[8] += dt;
            }
        }
        for f in self.men.iter().skip(1).filter(|f| f.alive && f.helper.is_none() && f.mount.is_none() && (f.pos - hero).flat() < 60.0) {
            let Form::Person(p) = &f.form else { continue };
            s.people += dt;
            // blows and leaps are meant to be sudden
            if f.busy() || f.foe != Who::None {
                s.who.entry(f.id).or_default().seen = 0;
                continue;
            }
            s.look(dt, f.id, &format!("*{}", f.name), p, f.pos, f.yaw, f.vel.flat(), false);
        }
    }
}
