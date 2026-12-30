//! How people walk: they gather speed and slow down, turn before they set off, see a collision coming and give way in good
//! time, and notice when they are getting nowhere. Their legs go as fast as they do, and not as fast as they would like.

use super::*;

/// Somebody others have to walk around.
#[derive(Clone, Copy)]
pub(super) struct Body {
    pub who: Who,
    pub pos: Vec3,
    pub vel: Vec3,
    pub r: f32,
}
/// Where to, for the next moment.
#[derive(Clone, Copy)]
pub(super) struct Go {
    pub v: f32,
    pub y: f32,
    /// Somebody they mean to keep close to.
    pub but: Who,
    /// The last steps to a place among others, where one does not keep one's distance.
    pub snug: bool,
    /// Almost there: one steps sideways or backwards rather than going round in a circle for it.
    pub near: bool,
    /// Behind a counter or a bench, where there is no proper way in.
    pub through: bool,
}
impl Go {
    pub fn stand(y: f32) -> Go {
        Go { v: 0.0, y, but: Who::None, snug: false, near: false, through: false }
    }
    pub fn walk(v: f32, y: f32) -> Go {
        Go { v, ..Go::stand(y) }
    }
}
#[derive(Clone, Default)]
pub struct Steps {
    /// How fast one is going, and how far one has turned aside for others.
    pub v: f32,
    pub aside: f32,
    /// The same, but as somebody does it who sways and does not jerk.
    lean: f32,
    /// What the legs do.
    pub legs: f32,
    /// How far one has come of what one wanted, for a second at a time.
    from: Vec3,
    span: f32,
    asked: f32,
    /// How many of them have led nowhere, one after the other.
    pub balked: u32,
    /// A step to the side, or back: which way, and for how long.
    pub detour: Option<(f32, f32)>,
    /// How long one has stood and let others by.
    pub waited: f32,
    /// There is something in the way, and nobody has found the way round it yet.
    pub held: bool,
}
/// How far ahead one looks, in seconds.
const SOON: f32 = 2.4;
/// How far one is from others at least, on the way and at the end of it.
const ROOM: f32 = 0.52;
const CLOSE: f32 = 0.30;

/// Which way to go among others, how fast, and how far that is turned aside. `free` says whether there is room somewhere.
pub(super) fn give_way(p: Vec3, v: f32, y: f32, was: f32, l: &[Body], room: f32, free: impl Fn(Vec3) -> bool) -> (f32, f32) {
    let near: Vec<(Vec3, Vec3, f32)> = l.iter().filter(|b| (b.pos.y - p.y).abs() < 1.7).map(|b| (v3(b.pos.x - p.x, 0., b.pos.z - p.z), b.vel, b.r + room)).filter(|b| b.0.len() < 1.2 + (v + b.1.flat()) * SOON).collect();
    let ahead = Vec3::heading(y);
    // whoever is behind, and not catching up, is their own business
    if near.iter().all(|b| b.0.dot(ahead) < -0.2 && b.1.dot(ahead) < v) {
        return (1.0, 0.0);
    }
    let mut best = (f32::MAX, 0.0, 0.0);
    for s in [1.0f32, 0.6, 0.0] {
        for a in [0.0f32, -0.22, 0.22, -0.48, 0.48, -0.8, 0.8, -1.2, 1.2, -1.7, 1.7] {
            if s == 0.0 && a != 0.0 {
                continue;
            }
            // to the right, if it is all the same
            let mut c = a.abs() * 0.62 + (1.0 - s) * 1.05 + (a - was).abs() * 0.42 + if a > 0.0 { 0.10 } else { 0.0 };
            let d = Vec3::heading(y + a);
            let mine = d * (v * s);
            for (at, vel, room) in &near {
                let w = *vel - mine;
                let t = (-at.dot(w) / w.dot(w).max(1e-3)).clamp(0.0, SOON);
                let gap = (*at + w * t).len();
                if gap < *room {
                    c += (1.0 - gap / room) * (1.25 - t / SOON) * 3.4;
                }
                // already too close: anything but closer
                if at.len() < *room && at.dot(d) > 0.1 && s > 0.0 {
                    c += 1.6;
                }
            }
            if a != 0.0 {
                c += [0.6, 1.2].iter().map(|k| if free(p + d * *k) { 0.0 } else { 1.5 }).sum::<f32>();
            }
            if c < best.0 {
                best = (c, s, a);
            }
        }
    }
    (best.1, best.2)
}
/// How far somebody gets who wants to go so far in one moment, when there are people in the way. They are as solid as
/// anything else: one is stopped where they stand and slides along their side, and no speed takes one through them.
pub(super) fn shoulder(me: Who, p: Vec3, step: Vec3, l: &[Body], all: bool) -> Vec3 {
    const R: f32 = 0.78;
    let mut s = v3(step.x, 0., step.z);
    for _ in 0..2 {
        for b in l {
            let d = v3(b.pos.x - p.x, 0., b.pos.z - p.z);
            if b.who == me || !(matches!(b.who, Who::Folk(_)) || all && matches!(b.who, Who::Man(_))) || d.x.abs() > 4.0 || d.z.abs() > 4.0 || (b.pos.y - p.y).abs() > 1.7 {
                continue;
            }
            let far = d.len();
            if far < 1e-3 {
                continue;
            }
            if far <= R + 1e-3 {
                // shoulder to shoulder already: anything but closer
                let n = d * (1.0 / far);
                s -= n * s.dot(n).max(0.0);
                continue;
            }
            let (a, k) = (s.dot(s), s.dot(d));
            let c = far * far - R * R;
            if a < 1e-10 || k <= 0.0 || k * k - a * c < 0.0 {
                continue;
            }
            let t = (k - (k * k - a * c).sqrt()) / a;
            if t < 1.0 {
                let n = (d - s * t) * (1.0 / R);
                let rest = s * (1.0 - t);
                s = s * t + rest - n * rest.dot(n).max(0.0);
            }
        }
    }
    v3(s.x, step.y, s.z)
}
/// What is left of a speed when something has pushed one back so far. Only what went against it is lost and the rest goes on
/// along its side: whatever took one there, a leap or a blow, nobody comes out of it faster than they went by themselves.
pub(super) fn stopped(v: Vec3, by: Vec3) -> Vec3 {
    let l = by.dot(by);
    if l > 1e-10 { v - by * (v.dot(by).min(0.0) / l) } else { v }
}
impl Steps {
    fn sway(&mut self, a: f32, dt: f32) -> f32 {
        self.aside = a;
        self.lean = damp(self.lean, a, 8.0, dt);
        self.lean
    }
    /// Turns and gathers speed. Gives the new heading.
    pub fn turn(&mut self, yaw: f32, want: f32, v: f32, dt: f32) -> f32 {
        let d = turn(yaw, want);
        // whoever walks turns with their steps, and whoever stands takes a moment to come round
        let most = (3.6 + self.v * 1.5).min(9.0) * dt;
        let yaw = yaw + (d * (1.0 - (-8.0 * dt).exp())).clamp(-most, most);
        // nobody sets off sideways
        let left = turn(yaw, want).abs();
        let v = v * if left > 1.9 { 0.0 } else { 1.0 - 0.8 * ease(0.7, 1.9, left) };
        let k = if v > self.v { if v > 3.5 { 9.0 } else { 4.2 } } else { 7.5 };
        self.v += (v - self.v).clamp(-k * dt, k * dt);
        yaw
    }
    /// The legs follow the ground that passes under them.
    pub fn pace(&mut self, v: f32, dt: f32) {
        self.legs = damp(self.legs, v, 14.0, dt);
        if self.legs < 0.04 {
            self.legs = 0.0;
        }
    }
    /// Adds up what came of it. Says when another second has led nowhere.
    pub fn count(&mut self, p: Vec3, asked: f32, dt: f32) -> bool {
        if asked < 0.3 {
            (self.from, self.span, self.asked) = (p, 0.0, 0.0);
            if asked == 0.0 {
                self.balked = 0;
            }
            return false;
        }
        if self.span == 0.0 {
            self.from = p;
        }
        self.span += dt;
        self.asked += asked * dt;
        if self.span < 1.0 {
            return false;
        }
        let way = (p - self.from).flat();
        let nowhere = way < self.asked * 0.3;
        self.balked = if nowhere { self.balked + 1 } else { self.balked.saturating_sub(1) };
        (self.from, self.span, self.asked) = (p, 0.0, 0.0);
        nowhere
    }
}
impl Play {
    /// Everybody there is to walk around, seen once for all.
    pub(super) fn crowd_up(&mut self) {
        let me = self.men[0].pos;
        let mut l = std::mem::take(&mut self.crowd);
        l.clear();
        for f in self.men.iter().filter(|f| f.alive && !f.gone) {
            // a horse needs room, and so does somebody in a hurry
            let v = f.vel.flat();
            l.push(Body { who: f.who(), pos: f.pos, vel: f.vel, r: if f.mount.is_some() { 1.1 } else { 0.38 + 0.03 * v.min(8.0) } });
        }
        for f in self.folk.iter().filter(|f| f.c.active && !f.c.dead && !f.hidden() && (f.c.pos - me).flat() < 95.0) {
            l.push(Body { who: f.who(), pos: f.c.pos, vel: f.vel, r: 0.36 });
        }
        for f in self.foes.iter().filter(|f| f.c.active && !f.c.dead && f.fly.is_none() && f.c.r < 2.0) {
            l.push(Body { who: f.who(), pos: f.c.pos, vel: Vec3::ZERO, r: f.c.r });
        }
        l.sort_by(|a, b| a.pos.x.total_cmp(&b.pos.x));
        self.crowd = l;
    }
    /// Those near enough to matter to somebody.
    pub(super) fn others(&self, me: Who, p: Vec3, but: Who) -> Vec<Body> {
        const FAR: f32 = 6.5;
        let a = self.crowd.partition_point(|b| b.pos.x < p.x - FAR);
        self.crowd[a..].iter().take_while(|b| b.pos.x <= p.x + FAR).filter(|b| b.who != me && b.who != but && (b.pos.z - p.z).abs() < FAR && (b.pos.y - p.y).abs() < 2.0).copied().collect()
    }
    /// The same for those who go by wishes: companions and adventurers. Gives how much of their speed is left, and the way.
    pub(super) fn wend(&self, me: Who, p: Vec3, v: f32, y: f32, but: Who) -> (f32, f32) {
        if v < 0.3 {
            return (1.0, y);
        }
        let l = self.others(me, p, but);
        let (s, a) = give_way(p, v, y, 0.0, &l, CLOSE, |q| !self.w.solids.shut(v3(q.x, p.y, q.z), 0.32));
        (s, y + a)
    }
    /// One moment on somebody's feet. `able` is how much of themselves they are, chilled or stunned.
    pub(super) fn tread(&mut self, i: usize, go: Go, able: f32, dt: f32) {
        let f = &self.folk[i];
        let (p, me, mut steps) = (f.c.pos, f.who(), f.steps.clone());
        let (mut v, mut y) = (go.v * able, go.y);
        let wants = v;
        if let Some((way, t)) = steps.detour {
            if v > 0.0 && !go.through {
                (v, y) = (v.clamp(1.2, 2.2), way);
            }
            steps.detour = (t > dt).then_some((way, t - dt));
        }
        if v > 0.05 && !go.through {
            if steps.held {
                v = 0.0;
            }
            let l = self.others(me, p, go.but);
            let (s, a) = give_way(p, v, y, steps.aside, &l, if go.snug { CLOSE } else { ROOM }, |q| !self.w.solids.shut(v3(q.x, p.y, q.z), 0.32));
            let a = steps.sway(a, dt);
            steps.waited = if s == 0.0 { steps.waited + dt } else { (steps.waited - dt).max(0.0) };
            // two who are too polite would stand there for ever
            let s = if steps.waited > 1.4 { s.max(0.5) } else { s };
            (v, y) = (v * s, y + a);
        } else {
            (steps.aside, steps.lean, steps.waited) = (0.0, 0.0, 0.0);
        }
        if v > 0.3 {
            self.frees_hands(i);
        }
        let f = &mut self.folk[i];
        f.c.yaw = if go.near && v > 0.0 {
            // the feet find their own way, and the body only follows as far as it has time to
            steps.v += (v - steps.v).clamp(-7.5 * dt, 4.2 * dt);
            f.c.yaw + (turn(f.c.yaw, y) * (1.0 - (-3.0 * dt).exp())).clamp(-2.4 * dt, 2.4 * dt)
        } else {
            steps.turn(f.c.yaw, y, v, dt)
        };
        let way = if go.near { y } else { f.c.yaw };
        if able == 0.0 {
            steps.v = 0.0;
        }
        if go.through {
            f.c.pos += Vec3::heading(y) * (steps.v * dt);
        } else if steps.v > 0.02 || f.c.push.len() > 0.1 || f.c.air > 0.0 {
            let up = f.d.y;
            let mv = Vec3::heading(way) * steps.v;
            f.c.physics(dt, mv, &self.w.solids);
            f.c.pos.y += up;
        }
        let f = &mut self.folk[i];
        let went = v3(f.c.pos.x - p.x, 0., f.c.pos.z - p.z) * (1.0 / dt.max(1e-3));
        let pace = went.len().min(steps.v * 1.15 + 0.05);
        f.vel = if pace > 0.05 { went.norm() * pace } else { Vec3::ZERO };
        steps.pace(pace, dt);
        let nowhere = steps.count(f.c.pos, if go.through { 0.0 } else { wants }, dt);
        f.steps = steps;
        if nowhere {
            self.think_again(i);
        }
    }
    /// A second has led nowhere: first another way, then a step aside, then something else to do.
    fn think_again(&mut self, i: usize) {
        let seen = self.needs_pose(self.folk[i].c.pos, 2.0) && (self.folk[i].c.pos - self.men[0].pos).flat() < 45.0;
        let f = &mut self.folk[i];
        let (p, yaw, n) = (f.c.pos, f.c.yaw, f.steps.balked);
        f.nav.again();
        if n == 2 || n == 4 {
            let side = if (p.x * 7.0 + p.z * 3.0).sin() > 0.0 { 1.0 } else { -1.0 } * if n == 4 { -1.0 } else { 1.0 };
            let y = self.w.ways.feel(&self.w.solids, p, yaw + side * 1.9);
            self.folk[i].steps.detour = Some((y, 0.7));
        }
        if n >= 3 {
            self.give_up(i);
        }
        if n >= 6 && !seen {
            let to = self.folk[i].route_start();
            let q = self.free_place(to, 0.38);
            let f = &mut self.folk[i];
            f.c.pos = q;
            f.steps = Steps::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// People on open ground, each on their way somewhere, for so many seconds. Gives how near any two of them came, and
    /// how far from their goals they ended up.
    fn act(mut l: Vec<(Vec3, Vec3)>, time: f32) -> (f32, f32) {
        let dt = 1.0 / 30.0;
        let mut s: Vec<Steps> = l.iter().map(|_| Steps::default()).collect();
        let mut yaw: Vec<f32> = l.iter().map(|q| (q.1 - q.0).yaw()).collect();
        let mut vel = vec![Vec3::ZERO; l.len()];
        let mut near = f32::MAX;
        for _ in 0..(time / dt) as usize {
            let bodies: Vec<Body> = l.iter().zip(&vel).enumerate().map(|(i, (q, v))| Body { who: Who::Folk(i as u32), pos: q.0, vel: *v, r: 0.36 }).collect();
            for i in 0..l.len() {
                let (p, to) = l[i];
                let gap = (to - p).flat();
                let v = if gap > 0.3 { 1.7f32.min(gap * 1.5) } else { 0.0 };
                let y = if v > 0.0 { (to - p).yaw() } else { yaw[i] };
                let others: Vec<Body> = bodies.iter().enumerate().filter(|b| b.0 != i).map(|b| *b.1).collect();
                let (k, a) = if v > 0.0 { give_way(p, v, y, s[i].aside, &others, ROOM, |_| true) } else { (1.0, 0.0) };
                let a = s[i].sway(a, dt);
                yaw[i] = s[i].turn(yaw[i], y + a, v * k, dt);
                vel[i] = Vec3::heading(yaw[i]) * s[i].v;
                l[i].0 += vel[i] * dt;
            }
            for i in 0..l.len() {
                for j in 0..i {
                    near = near.min((l[i].0 - l[j].0).flat());
                }
            }
        }
        (near, l.iter().map(|q| (q.0 - q.1).flat()).fold(0.0, f32::max))
    }
    #[test]
    fn people_pass_each_other_without_touching() {
        // face to face, right across, one overtaking, and four at a crossing
        for (name, l) in [
            ("face to face", vec![(v3(0., 0., 0.), v3(0., 0., 14.)), (v3(0.05, 0., 14.), v3(0., 0., 0.))]),
            ("across", vec![(v3(0., 0., 0.), v3(0., 0., 12.)), (v3(-6., 0., 6.), v3(6., 0., 6.))]),
            ("somebody stands there", vec![(v3(0., 0., 0.), v3(0., 0., 12.)), (v3(0.1, 0., 6.), v3(0.1, 0., 6.))]),
            ("four", vec![(v3(0., 0., 0.), v3(0., 0., 14.)), (v3(0., 0., 14.), v3(0., 0., 0.)), (v3(-7., 0., 7.), v3(7., 0., 7.)), (v3(7., 0., 7.), v3(-7., 0., 7.))]),
        ] {
            let (near, left) = act(l, 16.0);
            assert!(near > 0.55, "{name}: {near:.2} m apart");
            assert!(left < 0.6, "{name}: {left:.2} m left");
        }
    }
    #[test]
    fn nobody_starts_stops_or_turns_at_once() {
        let mut s = Steps::default();
        let (dt, mut yaw) = (1.0 / 60.0, 0.0f32);
        let (mut last, mut was) = (0.0, 0.0);
        for k in 0..240 {
            yaw = s.turn(yaw, if k < 120 { PI } else { 0.4 }, if k < 200 { 1.7 } else { 0.0 }, dt);
            assert!((s.v - last).abs() < 0.16 && (yaw - was).abs() < 0.12, "{} {}", s.v - last, yaw - was);
            (last, was) = (s.v, yaw);
        }
        assert!(s.v < 0.05);
    }
    #[test]
    fn nobody_goes_through_anybody_at_any_speed() {
        let l = [Body { who: Who::Folk(7), pos: v3(0., 0., 3.0), vel: Vec3::ZERO, r: 0.36 }, Body { who: Who::Folk(8), pos: v3(0.9, 0., 3.2), vel: Vec3::ZERO, r: 0.36 }];
        for pace in [0.04, 0.2, 0.7, 2.5, 6.0] {
            for side in [0.0, 0.1, 0.3, 0.6, 0.85] {
                let mut p = v3(side, 0., 0.);
                for _ in 0..200 {
                    p += shoulder(Who::Man(0), p, v3(0., 0., pace), &l, true);
                    for b in &l {
                        assert!((b.pos - p).flat() > 0.77, "{pace} {side}: {p:?}");
                    }
                }
            }
        }
        // out of the way one is left alone, and so is somebody who walks off
        assert_eq!(shoulder(Who::Man(0), v3(2.0, 0., 0.), v3(0., 0., 1.0), &l, true), v3(0., 0., 1.0));
        assert_eq!(shoulder(Who::Man(0), v3(0., 0., 2.3), v3(0., 0., -1.0), &l, true), v3(0., 0., -1.0));
    }
    #[test]
    fn a_leap_that_ends_against_somebody_leaves_no_speed_behind() {
        let l = [Body { who: Who::Folk(1), pos: v3(0.3, 0., 1.0), vel: Vec3::ZERO, r: 0.4 }];
        for dt in [0.0005f32, 0.004, 0.016, 0.06] {
            for walk in [v3(0., 0., 2.75), v3(5.4, 0., 0.), v3(-3., 0., 6.)] {
                // on the way there at a leap's speed, and all at once in somebody's way
                let step = v3(0., 0., 35.0) * dt;
                let mut p = Vec3::ZERO;
                for _ in 0..200 {
                    let went = shoulder(Who::Man(0), p, step, &l, true);
                    let left = stopped(walk, went - step);
                    assert!(left.flat() <= walk.flat() + 1e-3, "{} m/s from {} at {dt} s", left.flat(), walk.flat());
                    p += went;
                }
            }
        }
        // along a wall one goes on, and straight at it one stands
        assert!((stopped(v3(3., 0., 4.), v3(0., 0., -0.1)) - v3(3., 0., 0.)).len() < 1e-4);
        assert_eq!(stopped(v3(3., 0., 4.), v3(0., 0., 0.1)), v3(3., 0., 4.));
    }
    #[test]
    fn whoever_pushes_against_a_wall_notices() {
        let mut s = Steps::default();
        let l: Vec<bool> = (0..120).map(|_| s.count(Vec3::ZERO, 1.5, 1.0 / 30.0)).collect();
        assert!(l.iter().filter(|q| **q).count() >= 3 && s.balked >= 3);
        assert!(!s.count(Vec3::ZERO, 0.0, 0.1) && s.balked == 0);
    }
}
