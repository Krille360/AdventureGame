//! Movements. A figure always stands, walks, runs or flies, and on top of that plays clips:
//! a few key poses with a clear wind-up, a fast hit and a heavy follow-through.

use super::rig::*;
use ink::*;

#[derive(Clone, Copy)]
pub enum Ease {
    Smooth,
    /// Fast at once, then braking.
    Snap,
    /// Slowly gathering strength.
    Pull,
}
pub struct Key {
    pub t: f32,
    pub ease: Ease,
    pub drop: f32,
    pub set: bool,
    pub pose: &'static [(usize, [f32; 3])],
}
pub struct Clip {
    pub dur: f32,
    pub hit: f32,
    pub trail: [f32; 2],
    pub hold: bool,
    pub repeat: bool,
    pub flip: f32,
    pub fall: f32,
    /// From, to and how many turns.
    pub spin: [f32; 3],
    pub keys: &'static [Key],
}

pub type Pose = [[f32; 3]; LOOSE];
/// Where a weapon is while nobody needs it: at the hip, on the back with its head up, or on the back across the quiver.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rest {
    Hip,
    Knight,
    /// How big its head is, and whether there is a shield as well.
    Hammer { size: f32, shield: bool },
    Bow,
}
/// How someone holds themselves when nothing happens, depending on what they carry.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stance {
    None,
    Sword,
    Staff,
    Axe,
    Spear,
}
/// What somebody makes music on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Plays {
    Lute,
    Harp,
    Flute,
    Drum,
}
/// Where the hands are when somebody has put them somewhere on themselves.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hands {
    OnHips,
    Crossed,
}
/// What the legs are up to.
#[derive(Clone, Copy, Default)]
pub struct Gait {
    pub speed: f32,
    /// How much quicker the steps go round than for somebody of usual height: short legs take more of them. Whether it is
    /// a walk, a jog or a run is told by the speed alone, however long the legs are.
    pub haste: f32,
    pub air: bool,
    /// 0 at ease, 1 behind a raised guard.
    pub guard: f32,
    /// Ready to fight.
    pub ready: bool,
}
impl Gait {
    /// How somebody goes who is so many times as tall as most.
    pub fn of(speed: f32, stature: f32) -> Gait {
        Gait { speed, haste: stature.clamp(0.4, 2.5).powf(-0.6) - 1.0, ..Default::default() }
    }
}
/// How often the legs go round at a speed, in radians a second. One step is half a turn.
pub fn cadence(speed: f32) -> f32 {
    // the steps of a jog are quicker and shorter than those on either side of it
    let jog = ease(3.1, 3.7, speed) * (1.0 - ease(4.9, 6.6, speed));
    if speed > 0.05 { 5.2 * speed.powf(0.36) * (1.0 + 0.07 * jog) } else { 0.0 }
}
/// One full step cycle of one leg, from the heel touching down to the same heel touching down again.
/// Degrees: how far the thigh reaches forward, how far the knee bends, and how the sole lies
/// (toes up is less than zero).
struct Cycle {
    hip: &'static [(f32, f32)],
    knee: &'static [(f32, f32)],
    foot: &'static [(f32, f32)],
    /// When the toes leave the ground.
    off: f32,
}
/// Upright, with a leg that is all but straight when it takes the weight.
const STROLL: Cycle = Cycle {
    hip: &[(0.0, 29.0), (0.10, 24.0), (0.20, 15.0), (0.30, 4.5), (0.40, -5.5), (0.50, -14.0), (0.58, -13.0), (0.66, -1.0), (0.76, 18.0), (0.86, 30.0), (0.94, 32.0)],
    knee: &[(0.0, 3.0), (0.09, 11.0), (0.17, 14.0), (0.28, 8.0), (0.40, 3.0), (0.50, 8.0), (0.60, 35.0), (0.69, 58.0), (0.76, 57.0), (0.86, 31.0), (0.95, 5.0)],
    foot: &[(0.0, -20.0), (0.08, -4.0), (0.13, 0.0), (0.24, 0.0), (0.35, 0.0), (0.44, 7.0), (0.52, 22.0), (0.60, 50.0), (0.70, 50.0), (0.80, 21.0), (0.90, -9.0)],
    off: 0.60,
};
/// An easy jog: soft knees that stay low, short steps, and a little hop from one foot to the other.
const JOG: Cycle = Cycle {
    hip: &[(0.0, 27.0), (0.10, 20.0), (0.20, 7.0), (0.31, -9.0), (0.40, -18.0), (0.49, -14.0), (0.60, 3.0), (0.72, 24.0), (0.83, 34.0), (0.93, 32.0)],
    knee: &[(0.0, 12.0), (0.10, 27.0), (0.20, 25.0), (0.31, 12.0), (0.40, 17.0), (0.49, 46.0), (0.59, 74.0), (0.69, 74.0), (0.81, 46.0), (0.93, 16.0)],
    foot: &[(0.0, -7.0), (0.06, 0.0), (0.17, 1.0), (0.27, 13.0), (0.36, 36.0), (0.44, 54.0), (0.56, 72.0), (0.69, 57.0), (0.82, 19.0), (0.93, -5.0)],
    off: 0.41,
};
/// A real run: the knee comes up, the heel goes to the seat, and both feet leave the ground.
const RACE: Cycle = Cycle {
    hip: &[(0.0, 37.0), (0.10, 27.0), (0.20, 10.0), (0.32, -13.0), (0.40, -23.0), (0.50, -17.0), (0.62, 12.0), (0.75, 47.0), (0.85, 57.0), (0.94, 48.0)],
    knee: &[(0.0, 13.0), (0.10, 33.0), (0.20, 29.0), (0.32, 12.0), (0.40, 18.0), (0.50, 62.0), (0.62, 104.0), (0.75, 99.0), (0.87, 52.0), (0.95, 18.0)],
    foot: &[(0.0, -4.0), (0.06, 0.0), (0.16, 2.0), (0.27, 20.0), (0.35, 46.0), (0.42, 64.0), (0.54, 96.0), (0.67, 80.0), (0.80, 34.0), (0.91, 0.0)],
    off: 0.40,
};
/// A value on a closed curve through its points.
fn round(k: &[(f32, f32)], u: f32) -> f32 {
    let n = k.len();
    let u = u.rem_euclid(1.0);
    let i = k.iter().rposition(|q| q.0 <= u).unwrap_or(n - 1);
    let at = |j: isize| {
        let j = i as isize + j;
        let turns = j.div_euclid(n as isize);
        let q = k[j.rem_euclid(n as isize) as usize];
        (q.0 + turns as f32, q.1)
    };
    let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
    let w = c.0 - b.0;
    let t = (u - b.0) / w;
    let (m0, m1) = ((c.1 - a.1) / (c.0 - a.0) * w, (d.1 - b.1) / (d.0 - b.0) * w);
    let (t2, t3) = (t * t, t * t * t);
    b.1 * (2.0 * t3 - 3.0 * t2 + 1.0) + m0 * (t3 - 2.0 * t2 + t) + c.1 * (3.0 * t2 - 2.0 * t3) + m1 * (t3 - t2)
}
/// Moves something towards where it should be the way a body does: it gathers speed, and brakes before it is there. `w` is
/// how quick that goes. It is exact for any length of time, so that a slow computer sees the same movement.
fn spring(x: &mut f32, v: &mut f32, to: f32, w: f32, dt: f32) {
    let d = *x - to;
    let k = (*v + w * d) * dt;
    let e = (-w * dt).exp();
    *x = to + (d + k) * e;
    *v = (*v - w * k) * e;
}
impl Clip {
    /// A blow, a leap or a fall, where being late would be seen. Everything else is somebody who moves at their ease.
    fn sharp(&self) -> bool {
        self.trail[1] > 0.0 || self.flip != 0.0 || self.fall != 0.0 && self.fall < 2.0 || self.spin[2] != 0.0 || self.hit > 0.0 && !self.repeat
    }
}
pub struct Anim {
    pub female: bool,
    pub stance: Stance,
    cur: Pose,
    /// How fast each of them is turning.
    vel: Pose,
    vfree: [f32; LOOSE],
    vdrop: f32,
    /// How long ago what one does now began, or what one did ended.
    since: f32,
    busy: bool,
    calm: bool,
    /// Begins again when it is over, for as long as somebody keeps at it.
    pub again: bool,
    /// How far they have fallen over just now.
    pub felled: f32,
    phase: f32,
    /// The speed the legs keep up with, which follows the true one closely.
    pace: f32,
    /// How much of the stride shows in each bone. A clip that needs a bone takes it over.
    free: [f32; LOOSE],
    aloft: f32,
    /// How far both feet are off the ground in the middle of a running step.
    pub hop: f32,
    own: f32,
    pub clip: Option<&'static Clip>,
    pub t: f32,
    pub rate: f32,
    side: f32,
    sway: f32,
    drop: f32,
    pub blink: f32,
    /// An expression that passes, and how long it has left.
    pub mood: usize,
    pub mood_for: f32,
    /// The one it goes back to.
    pub humour: usize,
    pub talking: f32,
    /// Where to look, in radians away from straight ahead: to the left, and down.
    pub look: [f32; 2],
    /// How far the head has turned for that, and what is left for the eyes. They are there first.
    turned: [f32; 2],
    pub gaze: [f32; 2],
    pub grip: bool,
    pub left_grip: bool,
    /// The instrument they hold. Where it is and where the hands go on it is said in `Person::instrument`.
    pub plays: Option<Plays>,
    /// Hands on the hips or arms crossed, and how far they have come there.
    pub hands: Option<Hands>,
    pub put: f32,
    /// Stands straight, with the weight on both feet and both arms alike.
    pub plain: bool,
    pub bow: bool,
    pub quiver_empty: bool,
    pub pitch: f32,
    pub bite_offset: f32,
    /// How far what is in the right hand goes on behind the hand and in front of it.
    pub shaft: [f32; 2],
    /// How far a weapon has been put away: 0 in the hand, 1 where it rests. From the middle on it hangs there.
    pub stow: f32,
    /// Where that is.
    pub rest: Rest,
    /// How far down from the hand a staff reaches, for whoever walks with one.
    pub cane: f32,
    /// A sword hangs at the left hip, or the empty scabbard.
    pub sheath: bool,
    /// What is carried on the back over a cape: nothing, a quiver or a shield.
    pub load: u8,
    /// How far the lips are from the middle of a mug: they go to its rim.
    pub rim: f32,
    pub knife: bool,
    pub dining: bool,
    pub release_pull: f32,
    pub handle: f32,
    /// Leans into a turn at speed.
    pub lean: f32,
    /// How far the left hand holds something up, such as an umbrella.
    pub carry: f32,
    /// How far both hands hold something in front of the belt, such as a crate.
    pub burden: f32,
    /// How far the arms are held out to clear a wide skirt.
    pub spread: f32,
    /// Set for one frame when a foot lands.
    pub step: bool,
}
impl Anim {
    pub fn new(female: bool, stance: Stance, seed: f32) -> Anim {
        Anim { female, stance, cur: [[0.0; 3]; LOOSE], vel: [[0.0; 3]; LOOSE], vfree: [0.0; LOOSE], vdrop: 0.0, since: 9.0, busy: false, calm: false, again: false, felled: 0.0, phase: seed * 6.0, pace: 0.0, free: [1.0; LOOSE], aloft: 0.0, hop: 0.0, own: seed * 40.0, clip: None, t: 0.0, rate: 1.0, side: 1.0, sway: 0.0, drop: 0.0, blink: 1.0 + seed * 3.0, mood: 0, mood_for: 0.0, humour: 0, talking: 0.0, look: [0.0; 2], turned: [0.0; 2], gaze: [0.0; 2], grip: stance != Stance::None, left_grip: false, plays: None, hands: None, put: 0.0, plain: false, bow:false, quiver_empty:false, pitch:0., bite_offset:0.065, rim:0., shaft:[0.; 2], sheath:false, stow: 0.0, rest: Rest::Hip, cane: 0.0, load:0, knife:false, dining:false, release_pull:1., handle: 0.016, lean: 0.0, carry: 0.0, burden: 0.0, spread: 0.0, step: false }
    }
    pub fn play(&mut self, c: &'static Clip, rate: f32) {
        if std::ptr::eq(c,&super::clips::LOOSE) {
            self.release_pull=if self.playing(&super::clips::DRAW) {self.archery().1} else {1.};
        }
        self.clip = Some(c);
        self.t = 0.0;
        self.rate = rate;
        self.since = 0.0;
        self.again = false;
    }
    /// Does something over and over, without letting the arms fall in between.
    pub fn keep_at(&mut self, c: &'static Clip) {
        if !self.playing(c) {
            self.play(c, 1.0);
        }
        self.again = true;
    }
    pub fn playing(&self, c: &'static Clip) -> bool {
        self.clip.is_some_and(|k| std::ptr::eq(k, c))
    }
    /// Raise, string tension and release follow-through in clip time.
    pub fn archery(&self) -> (f32,f32,f32) {
        use super::clips;
        if self.playing(&clips::DRAW) {
            (ease(0.08,0.34,self.t),ease(0.34,0.64,self.t),0.)
        } else if self.playing(&clips::LOOSE) {
            (1.-ease(0.12,0.40,self.t),self.release_pull*(1.-ease(0.,0.065,self.t)),self.release_pull*ease(0.,0.08,self.t))
        } else { (0.,0.,0.) }
    }
    /// Puts a weapon away or takes it out again, without the hand going there if it is needed for something else.
    pub fn put_away(&mut self, away: bool, at_once: bool, dt: f32) {
        self.stow = if at_once { away as u8 as f32 } else if away { (self.stow + dt / 0.68).min(1.0) } else { (self.stow - dt / 0.34).max(0.0) };
    }
    pub fn stowed(&self) -> bool {
        self.stow > 0.5
    }
    /// How a staff goes along with the steps, for whoever leans on it: how far ahead its foot is, and how far off the ground.
    /// It is set down with the left foot, stays there while one walks past it, and is swung ahead again.
    pub(super) fn cane_goes(&self) -> (f32, f32) {
        let v = self.pace;
        let far = 0.30 * ease(0.1, 1.6, v);
        let u = (self.phase / TAU + 0.52).rem_euclid(1.0);
        const DOWN: f32 = 0.62;
        if u < DOWN {
            (far * (1.0 - 2.0 * u / DOWN), 0.0)
        } else {
            let k = (u - DOWN) / (1.0 - DOWN);
            (-far * (k * PI).cos(), 0.075 * (k * PI).sin() * ease(0.1, 1.2, v))
        }
    }
    /// How long they have been at what they do.
    pub fn since(&self) -> f32 {
        self.since
    }
    /// The speed the legs go at.
    pub fn pace(&self) -> f32 {
        self.pace
    }
    /// The blade leaves a streak just now.
    pub fn trailing(&self) -> bool {
        self.clip.is_some_and(|c| self.t > c.trail[0] && self.t < c.trail[1])
    }
    /// The expression to show.
    pub fn face(&self, time: f32) -> usize {
        use super::face::*;
        if self.clip.is_some_and(|c| c.fall > 0.0 && (c.fall < 2.0 || self.t < 1.5)) {
            return SHUT;
        }
        if self.mood_for > 0.0 {
            return self.mood;
        }
        if self.blink < 0.0 {
            return SHUT;
        }
        if self.talking > 0.0 && (time * 12.0 + self.own).sin() > 0.0 {
            return TALK;
        }
        self.humour
    }
    /// Moves everything on and gives turns for each bone, a shift of the hips and a turn of the whole.
    pub fn update(&mut self, dt: f32, time: f32, g: Gait) -> ([Quat; LOOSE], Vec3, Quat) {
        self.mood_for -= dt;
        self.talking -= dt;
        self.blink -= dt;
        if self.blink < -0.11 {
            self.blink = 1.6 + ((time * 7.3 + self.own).sin() * 0.5 + 0.5) * 3.8;
        }
        self.pace = damp(self.pace, if g.air { self.pace } else { g.speed }, 11.0, dt);
        let v = self.pace;
        // how much one walks at all, and how close that is to a run
        let m = ease(0.06, 0.55, v);
        let run = ((v - 3.0) / 4.0).clamp(0.0, 1.0);
        let before = self.phase;
        if v > 0.15 && !g.air {
            self.phase += dt * cadence(v) * (1.0 + g.haste);
        }
        // a heel comes down each time a leg has gone round
        self.step = v > 0.5 && !g.air && ((before + PI * 0.5) / PI).floor() != ((self.phase + PI * 0.5) / PI).floor();
        self.phase %= TAU * 64.0;
        self.aloft = damp(self.aloft, g.air as u8 as f32, 16.0, dt);
        // A shorter inhale and a slower release. Blend into a faster
        // rhythm with pace without restarting the cycle when a step ends.
        let phase = time * 2.1 + self.own;
        let rest = (phase + 0.18 * phase.sin()).sin();
        let breath = lerp(rest, (phase * 1.54).sin() * 1.28, run);
        let mut t: Pose = [[0.0; 3]; LOOSE];
        let mut add = |b: usize, x: f32, y: f32, z: f32| {
            t[b][0] += x;
            t[b][1] += y;
            t[b][2] += z;
        };
        let out = (if self.female { 0.19f32 } else { 0.22 }).max(self.spread);
        add(ARM_L, 0.03, 0.0, out);
        add(ARM_R, 0.03, 0.0, -out);
        add(FORE_L, -0.29, 0.0, 0.0);
        add(FORE_R, -0.29, 0.0, 0.0);
        // Slow, independent shifts keep relaxed shoulders and wrists alive.
        let idle = (1.0 - m) * if g.ready || g.air { 0.0 } else { 1.0 };
        let relax = if self.plain { 0.0 } else { (time * 0.83 + self.own).sin() };
        add(ARM_L, idle * (0.035 + 0.025 * relax), 0.0, idle * 0.025 * relax);
        add(ARM_R, idle * (0.035 - 0.020 * relax), 0.0, idle * 0.025 * relax);
        add(HAND_L, 0.0, idle * 0.035 * relax, idle * 0.025);
        add(HAND_R, 0.0, -idle * 0.030 * relax, -idle * 0.025);
        match self.stance {
            Stance::Axe => {
                // Carry the head outboard, elbow flexed, away from the shield.
                add(ARM_R, -0.31, -0.14, -0.32);
                add(FORE_R, -0.67, 0., 0.);
                add(WEAPON, 1.26, 0., 0.39);
                if g.ready {
                    add(ARM_L, -0.22, 0.05, 0.23);
                    add(FORE_L, -0.49, 0., 0.);
                }
            }
            Stance::Sword if matches!(self.rest, Rest::Knight) => {
                // Keep the longer blade outside the shield and the sight line.
                add(ARM_R, -0.29, -0.14, -0.30);
                add(FORE_R, -0.65, 0., 0.);
                add(WEAPON, 1.24, 0., 0.46);
                add(ARM_L, -0.22, 0.05, 0.23);
                add(FORE_L, -0.49, 0., 0.);
            }
            Stance::Sword if g.ready => {
                add(ARM_R, -0.35, -0.10, -0.12);
                add(FORE_R, -0.75, 0.0, 0.0);
                // leaning out from the body, so that a big head does not hide the face behind it
                add(WEAPON, 1.45, 0.0, 0.55);
                add(ARM_L, -0.15, 0.0, 0.12);
                add(FORE_L, -0.45, 0.0, 0.0);
                add(CHEST, 0.06, 0.18, 0.0);
                add(HEAD, 0.0, -0.16, 0.0);
            }
            Stance::Sword => add(WEAPON, 0.62, 0.0, 0.10),
            Stance::Staff | Stance::Spear => {
                add(ARM_R, -0.42, 0.0, -0.16);
                add(FORE_R, -0.86, 0.0, 0.0);
                add(WEAPON, 1.57, 0.0, 0.0);
            }
            Stance::None => {}
        }
        add(CHEST, 0.02 + breath * 0.014, 0.0, 0.0);
        add(HEAD, -breath * 0.010, 0.0, 0.0);
        let mut y = 0.0;
        // the stride itself is worked out beside the pose, and is not smoothed: a knee that lags is a knee that never straightens
        let (stride, bob) = self.stride(v, run, m, g.ready);
        // at rest the weight is on one leg, the hip goes out and the other knee softens
        let mut sway = 0.0;
        if m < 1.0 && !g.air && !g.ready && g.guard == 0.0 && !self.plain {
            let to = if (time * 0.13 + self.own).sin() > 0.0 { 1.0 } else { -1.0 };
            self.side = damp(self.side, to, 1.6, dt);
            let q = (1.0 - m) * if self.female { 1.0 } else { 0.5 };
            let (d, roll) = (self.side, 0.070 * self.side * q);
            sway = 0.034 * d * q;
            add(HIPS, 0.0, -0.09 * d * q, -roll);
            let turned = roll - sway * 0.95;
            let wide = if self.female { 0.020 } else { 0.070 } * q;
            add(LEG_L, 0.0, 0.07 * d * q, turned + wide);
            add(LEG_R, 0.0, 0.07 * d * q, turned - wide);
            let n = if self.side > 0.0 { LEG_L } else { LEG_R };
            let k = d.abs() * q;
            add(n, -0.16 * k, 0.20 * d * k, 0.0);
            add(n + 1, 0.23 * k, 0.0, 0.0);
            add(n + 2, -0.07 * k, 0.0, 0.0);
            add(CHEST, -0.03 * q, 0.06 * d * q, roll * 1.25);
            add(HEAD, 0.02 * q, 0.03 * d * q, -roll * 0.5);
        } else {
            self.side = damp(self.side, 0.0, 6.0, dt);
        }
        if g.ready && m < 1.0 {
            let q = 1.0 - m;
            add(LEG_L, -0.32 * q, 0.10, 0.08 * q);
            add(SHIN_L, 0.36 * q, 0.0, 0.0);
            add(LEG_R, 0.20 * q, -0.25 * q, -0.12 * q);
            add(SHIN_R, 0.24 * q, 0.0, 0.0);
            add(FOOT_R, -0.20 * q, 0.0, 0.0);
            y -= 0.045 * q;
        }
        if g.air {
            // over a hurdle at speed the front leg reaches out, from a standstill the knees only come up
            t[LEG_R] = [-0.75 - 0.35 * run, 0.0, 0.0];
            t[SHIN_R] = [1.10, 0.0, 0.0];
            t[LEG_L] = [0.22, 0.0, 0.0];
            t[SHIN_L] = [0.70, 0.0, 0.0];
            t[ARM_L][0] -= 0.4;
            t[ARM_L][2] += 0.75;
            t[ARM_R][2] -= 0.45;
        }
        // The eyes go first and as far as is comfortable, and the head does the rest a little later.
        for i in 0..2 {
            let ease = [0.27, 0.17][i];
            let head = self.look[i] - ease * (self.look[i] / ease).tanh();
            self.turned[i] = damp(self.turned[i], head, 8.5, dt);
            self.gaze[i] = (self.look[i] - self.turned[i]).clamp(-super::face::TURNS[i], super::face::TURNS[i]);
        }
        t[HEAD][1] += self.turned[0] * 0.62;
        t[NECK][1] += self.turned[0] * 0.38;
        t[HEAD][0] += self.turned[1] * 0.80;
        t[NECK][0] += self.turned[1] * 0.20;
        // hands: at ease, or closed around something
        let run_hand = 0.8 * ease(0.2, 1.0, run).max(0.7 * ease(3.1, 3.9, v));
        for (h, sgn, grip) in [(HAND_L, 1.0, self.left_grip), (HAND_R, -1.0, self.grip)] {
            let clock = time + self.own + sgn * 3.71;
            let cycle = (clock / 9.0).floor();
            let peak = 2.0 + 5.0 * (cycle * 37.17 + self.own + sgn).sin().abs();
            let close = (1.0 - ((clock - cycle * 9.0 - peak) / 0.94).powi(2)).max(0.0).powi(2);
            let curl = idle * if self.plain { 0.15 } else { 0.15 + 0.07 * (clock * 1.7).sin() + 0.74 * close };
            let spread = if h == HAND_R { ((self.handle - 0.012) / 0.024).clamp(0.,1.) } else { 0.2 };
            let (a, b) = if grip { (1.25 - 0.47 * spread, 1.48 - 0.29 * spread) } else { (0.31 + run_hand + curl, 0.42 + run_hand + curl * 0.93) };
            // fingers bend towards the palm, which looks inwards
            t[h + 1] = [0.0, 0.0, -sgn * a];
            t[h + 2] = [0.0, 0.0, -sgn * b];
            t[h + 3] = if grip { [0.10, sgn * 0.35, -sgn * 0.55] } else { [0.0, 0.0, -sgn * (0.13 + curl * 0.42)] };
        }
        let hands = t;
        let mut show = [1.0f32; LOOSE];
        // at ease a body has weight. Only blows go as fast as they are drawn
        let (mut ease_w, mut sharp) = (16.0, false);
        self.since += dt;
        if self.clip.is_some() {
            self.busy = self.clip.is_some_and(|c| !c.sharp());
        } else if std::mem::take(&mut self.busy) {
            // whatever the arms were up to, they come down in their own time
            self.since = 0.0;
            self.calm = true;
        }
        let (mut spin, mut flip, mut fall) = (0.0, 0.0, 0.0f32);
        if let Some(k) = self.clip {
            self.t += dt * self.rate;
            if self.t >= k.dur && (k.repeat || self.again && !k.hold) {
                self.t %= k.dur;
            }
            if self.t >= k.dur && !k.hold {
                self.clip = None;
            } else {
                let keys = k.keys;
                let now = self.t.min(keys[keys.len() - 1].t);
                let i = keys.iter().position(|q| q.t >= now).unwrap_or(keys.len() - 1).max(1);
                let (a, b) = (&keys[i - 1], &keys[i]);
                let u = ((now - a.t) / (b.t - a.t).max(1e-4)).clamp(0.0, 1.0);
                let u = match b.ease {
                    Ease::Smooth => u * u * (3.0 - 2.0 * u),
                    Ease::Snap => 1.0 - (1.0 - u).powi(4),
                    Ease::Pull => u * u,
                };
                y += lerp(a.drop, b.drop, u);
                let legs = if k.flip != 0.0 || k.fall != 0.0 { 1.0 } else { 1.0 - m * 0.75 };
                let base = t;
                for bone in 0..LOOSE {
                    let f = |k: &Key| k.pose.iter().find(|p| p.0 == bone).map(|p| p.1);
                    let (p, q) = (f(a), f(b));
                    if p.is_none() && q.is_none() {
                        continue;
                    }
                    let part = p.is_some() as u8 as f32 * (1.0 - u) + q.is_some() as u8 as f32 * u;
                    let (p, q) = (p.unwrap_or(base[bone]), q.unwrap_or(base[bone]));
                    let w = if (LEG_L..WEAPON).contains(&bone) { legs } else { 1.0 };
                    show[bone] = 1.0 - w * part;
                    for j in 0..3 {
                        t[bone][j] = lerp(base[bone][j], lerp(p[j], q[j], u), w);
                    }
                }
                sharp = k.sharp();
                // the first movement towards a craft is no part of it yet
                ease_w = if k.hit > 0.0 { lerp(10.0, 30.0, ease(0.15, 0.7, self.since)) } else { lerp(11.0, 17.0, ease(0.1, 0.5, self.since)) };
                self.calm = false;
                if k.spin[2] != 0.0 {
                    spin = ease(k.spin[0], k.spin[1], self.t) * TAU * k.spin[2];
                }
                if k.flip != 0.0 {
                    let u = ease(0.06 * k.dur, 0.94 * k.dur, self.t);
                    flip = u * TAU * k.flip;
                    // Tuck through the middle of the rotation, then extend to land.
                    let tuck = (u * PI).sin().max(0.0) * k.flip.abs().min(1.0);
                    t[LEG_L][0] -= 0.42 * tuck;
                    t[LEG_R][0] -= 0.42 * tuck;
                    t[SHIN_L][0] += 0.48 * tuck;
                    t[SHIN_R][0] += 0.48 * tuck;
                    t[ARM_L][0] -= 0.35 * tuck;
                    t[ARM_R][0] -= 0.35 * tuck;
                }
                if k.fall != 0.0 {
                    // two is somebody who lies there already, and gets up
                    fall = if k.fall == 2.0 { 1.0 - ease(2.25, 3.05, self.t) } else { ease(0.15, 0.75, self.t).powi(2) * k.fall };
                }
            }
        }
        if self.calm && !g.ready && !g.air {
            ease_w = lerp(9.0, 16.0, ease(0.2, 0.8, self.since));
        }
        t[HIPS][2] += self.lean;
        if self.carry > 0.01 {
            let k = self.carry;
            // roughly where the arm goes, and a closed fist. The shaft itself is taken hold of in `Person::update`
            for (b, v) in [(ARM_L, [-0.35, 0.0, 0.10]), (FORE_L, [-1.75, 0.0, 0.0]), (HAND_L, [0.0, 0.0, 0.0]), (HAND_L + 1, [0.0, 0.0, -1.25]), (HAND_L + 2, [0.0, 0.0, -1.48]), (HAND_L + 3, [0.10, 0.35, -0.55])] {
                for j in 0..3 {
                    t[b][j] = lerp(t[b][j], v[j], k);
                }
            }
        }
        // Attack clips can turn the wrist, but fingers retain their grip.
        for (h, closed) in [(HAND_L,self.left_grip), (HAND_R,self.grip)] {
            if closed { t[h+1..=h+3].copy_from_slice(&hands[h+1..=h+3]); }
        }
        for b in [ARM_L, FORE_L, HAND_L] {
            show[b] *= 1.0 - self.carry;
        }
        if self.burden > 0.01 {
            for b in [ARM_L, FORE_L, HAND_L, ARM_R, FORE_R, HAND_R] {
                show[b] *= 1.0 - self.burden;
            }
            // whoever carries something heavy leans back against it
            if self.clip.is_none() {
                t[CHEST][0] = lerp(t[CHEST][0], -0.07, self.burden);
            }
        }
        if self.left_grip && !self.bow && self.clip.is_none() {
            show[ARM_L] = 0.25;
            show[FORE_L] = 0.0;
            t[ARM_L][0] = -0.37;
            t[FORE_L][0] = -1.13;
            t[ARM_L][2] = 0.24;
        }
        if self.bow {
            let (raise,draw,release) = self.archery();
            if raise > 0. {
                t[CHEST][1] = -0.62*raise;
                t[HEAD][1] = 0.59*raise;
                t[HEAD][0] = -self.pitch*raise*0.68;
                let curl = if self.playing(&super::clips::DRAW) { ease(0.095,0.14,self.t) } else { raise*draw*(1.-release) };
                t[FING_R][2] = 0.34+curl*0.72;
                t[TIP_R][2] = 0.42+curl*0.93;
            }
        }
        let mut q = [Quat::ID; LOOSE];
        for b in 0..LOOSE {
            for j in 0..3 {
                if sharp {
                    let was = self.cur[b][j];
                    self.cur[b][j] = damp(was, t[b][j], 34.0, dt);
                    // what is left of the swing when the blow is over
                    self.vel[b][j] = ((self.cur[b][j] - was) / dt.max(1e-3)).clamp(-9.0, 9.0) * 0.5;
                } else {
                    spring(&mut self.cur[b][j], &mut self.vel[b][j], t[b][j], ease_w, dt);
                }
            }
            if sharp {
                (self.free[b], self.vfree[b]) = (damp(self.free[b], show[b], 34.0, dt), 0.0);
            } else {
                spring(&mut self.free[b], &mut self.vfree[b], show[b], ease_w, dt);
            }
            let k = self.free[b] * (1.0 - self.aloft);
            let (c, w) = (self.cur[b], stride[b]);
            q[b] = Quat::euler(v3(c[0] + w[0] * k, c[1] + w[1] * k, c[2] + w[2] * k));
        }
        let k = self.free[LEG_L].min(self.free[LEG_R]) * (1.0 - self.aloft);
        self.hop = bob[2] * k;
        if sharp {
            (self.drop, self.vdrop) = (damp(self.drop, y, 34.0, dt), 0.0);
        } else {
            spring(&mut self.drop, &mut self.vdrop, y, ease_w.min(16.0), dt);
        }
        self.sway = damp(self.sway, sway, 9.0, dt);
        self.felled = fall.abs();
        let whole = Quat::axis(Vec3::Y, spin) * Quat::axis(v3(1., 0., 0.), flip - fall * 1.48);
        (q, v3(self.sway + bob[0] * k, self.drop + bob[1] * k, 0.0), whole)
    }
    /// Opposite arms and legs. Gives turns to add to the pose, and how the hips go: sideways, down, and up between two running steps.
    fn stride(&self, v: f32, run: f32, m: f32, ready: bool) -> (Pose, [f32; 3]) {
        let mut o: Pose = [[0.0; 3]; LOOSE];
        if m <= 0.0 {
            return (o, [0.0; 3]);
        }
        let female = self.female;
        // short steps when one ambles, full ones from a brisk walk and up
        let size = m * (v / 2.7).min(1.0).powf(0.55);
        // where between two gaits: 0 to 1 from a walk to a jog, 1 to 2 from a jog to a run. Nobody spends long in between
        let gear = if v < 4.8 { ease(3.1, 3.7, v) } else { 1.0 + ease(4.9, 6.6, v) };
        let (slow, fast, k) = if gear < 1.0 { (&STROLL, &JOG, gear) } else { (&JOG, &RACE, gear - 1.0) };
        let deg = PI / 180.0;
        let lean = (0.022 + 0.060 * run + 0.055 * (gear - 1.0).max(0.0)) * m;
        let uu = self.phase / TAU + 0.25;
        let mut low = 0.0f32;
        for (leg, u) in [(LEG_R, uu), (LEG_L, uu + 0.5)] {
            let get = |f: fn(&Cycle) -> &'static [(f32, f32)]| lerp(round(f(slow), u), round(f(fast), u), k) * deg * size;
            let (hip, knee, foot) = (get(|c| c.hip), get(|c| c.knee).max(0.0), get(|c| c.foot));
            let thigh = -hip;
            o[leg][0] = thigh - lean;
            o[leg + 1][0] = knee;
            o[leg + 2][0] = foot - thigh - knee;
            // how far below the hips this foot reaches, for those whose feet nobody holds to the ground
            low = low.max(0.5 * thigh.cos() + 0.5 * (thigh + knee).cos());
        }
        let wave = |at: f32| ((uu - at) * TAU).cos();
        // the right leg is in front when this is 1, and the weight is on the right foot when that is
        let (ahead, weight) = (wave(0.98), wave(0.30));
        let twist = lerp(0.075, 0.11, run) * if female { 1.25 } else { 1.0 } * size;
        let list = if female { 0.062 } else { 0.034 } * size;
        let turn = lerp(0.075, 0.13, run) * size;
        o[HIPS] = [lean, twist * ahead, -list * weight];
        o[LEG_L][2] = list * weight * 0.8;
        o[LEG_R][2] = list * weight * 0.8;
        // the shoulders go the other way, and the head goes neither
        o[CHEST] = [(0.010 + 0.085 * run) * m, -(twist + turn) * ahead, list * weight * 1.05];
        o[NECK] = [-lean * 0.5 - 0.035 * run, turn * ahead * 0.35, 0.0];
        o[HEAD] = [-lean * 0.5 - 0.050 * run, turn * ahead * 0.60, 0.0];
        // arms swing from the shoulder: farther back than forward, and the elbow closes on the way up
        let staff = matches!(self.stance, Stance::Staff | Stance::Spear);
        let calm = if ready { 0.45 } else { 1.0 };
        let swing = (lerp(0.36, 0.54, gear.min(1.0)) + 0.18 * (gear - 1.0).max(0.0)) * size * calm;
        let bend = (0.02 + 1.02 * gear.min(1.0) + 0.42 * (gear - 1.0).max(0.0)) * m;
        for (arm, s, front) in [(ARM_L, 1.0, ahead), (ARM_R, -1.0, -ahead)] {
            let loaded = (self.stance == Stance::Axe || matches!(self.rest, Rest::Knight) && self.stance == Stance::Sword) && (arm == ARM_R || self.left_grip);
            let steady = if loaded { 0.14 } else if arm == ARM_R && staff { 0.28 } else { 1.0 };
            let tense = if loaded { 0.08 } else if arm == ARM_R && staff || ready { 0.25 } else { 1.0 };
            o[arm][0] = (0.05 + 0.13 * run - swing * front) * steady * m;
            // the hands come in towards the middle in a run
            o[arm][1] = -s * 0.16 * gear.min(1.0) * m * tense;
            o[arm][2] = s * 0.05 * run * tense;
            o[arm + 1][0] = -(bend * tense + (0.19 + 0.16 * run) * (0.5 + 0.5 * front) * size * steady);
            o[arm + 2][0] = -0.10 * front * size * steady;
        }
        // both feet are in the air from the moment one leaves until the other lands
        let off = lerp(slow.off, fast.off, k);
        let mut hop = 0.0f32;
        if off < 0.5 {
            let gap = 0.5 - off + 0.05;
            let t = (((uu * 2.0).rem_euclid(1.0) * 0.5 - (off - 0.03)) / gap).clamp(0.0, 1.0);
            hop = (t * PI).sin() * gap * 0.34 * size;
        }
        (o, [-0.017 * weight * size * (1.0 - 0.6 * run), (low - 1.0) * 0.80 + hop, hop])
    }
}
