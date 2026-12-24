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
/// How someone holds themselves when nothing happens, depending on what they carry.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stance {
    None,
    Sword,
    Staff,
    Axe,
    Spear,
}
/// What the legs are up to.
#[derive(Clone, Copy, Default)]
pub struct Gait {
    pub speed: f32,
    pub air: bool,
    /// 0 at ease, 1 behind a raised guard.
    pub guard: f32,
    /// Ready to fight.
    pub ready: bool,
}
pub struct Anim {
    pub female: bool,
    pub stance: Stance,
    cur: Pose,
    phase: f32,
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
    /// Where to look, in radians away from straight ahead.
    pub look: [f32; 2],
    pub grip: bool,
    pub left_grip: bool,
    pub bow: bool,
    pub quiver_empty: bool,
    pub pitch: f32,
    pub bite_offset: f32,
    pub knife: bool,
    pub dining: bool,
    pub release_pull: f32,
    pub handle: f32,
    /// Leans into a turn at speed.
    pub lean: f32,
    /// How far the left hand holds something up, such as an umbrella.
    pub carry: f32,
    /// How far the arms are held out to clear a wide skirt.
    pub spread: f32,
    /// Set for one frame when a foot lands.
    pub step: bool,
}
impl Anim {
    pub fn new(female: bool, stance: Stance, seed: f32) -> Anim {
        Anim { female, stance, cur: [[0.0; 3]; LOOSE], phase: seed * 6.0, own: seed * 40.0, clip: None, t: 0.0, rate: 1.0, side: 1.0, sway: 0.0, drop: 0.0, blink: 1.0 + seed * 3.0, mood: 0, mood_for: 0.0, humour: 0, talking: 0.0, look: [0.0; 2], grip: stance != Stance::None, left_grip: false, bow:false, quiver_empty:false, pitch:0., bite_offset:0.065, knife:false, dining:false, release_pull:1., handle: 0.016, lean: 0.0, carry: 0.0, spread: 0.0, step: false }
    }
    pub fn play(&mut self, c: &'static Clip, rate: f32) {
        if std::ptr::eq(c,&super::clips::LOOSE) {
            self.release_pull=if self.playing(&super::clips::DRAW) {self.archery().1} else {1.};
        }
        self.clip = Some(c);
        self.t = 0.0;
        self.rate = rate;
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
    /// The blade leaves a streak just now.
    pub fn trailing(&self) -> bool {
        self.clip.is_some_and(|c| self.t > c.trail[0] && self.t < c.trail[1])
    }
    /// The expression to show.
    pub fn face(&self, time: f32) -> usize {
        use super::face::*;
        if self.clip.is_some_and(|c| c.fall > 0.0) {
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
        let m = (g.speed / 2.8).min(1.0);
        let run = ((g.speed - 2.7) / 2.6).clamp(0.0, 1.0);
        let before = self.phase;
        if g.speed > 0.2 && !g.air {
            self.phase += dt * ((3.0 + g.speed * 1.47).min(12.0));
        }
        self.step = g.speed > 0.5 && !g.air && (before / PI).floor() != (self.phase / PI).floor();
        let (s, c) = self.phase.sin_cos();
        let breath = (time * 2.1 + self.own).sin();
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
        let relax = (time * 0.83 + self.own).sin();
        add(ARM_L, idle * (0.035 + 0.025 * relax), 0.0, idle * 0.025 * relax);
        add(ARM_R, idle * (0.035 - 0.020 * relax), 0.0, idle * 0.025 * relax);
        add(HAND_L, 0.0, idle * 0.035 * relax, idle * 0.025);
        add(HAND_R, 0.0, -idle * 0.030 * relax, -idle * 0.025);
        match self.stance {
            Stance::Sword | Stance::Axe if g.ready => {
                add(ARM_R, -0.35, -0.10, -0.12);
                add(FORE_R, -0.75, 0.0, 0.0);
                // leaning out from the body, so that a big head does not hide the face behind it
                add(WEAPON, 1.45, 0.0, 0.55);
                add(ARM_L, -0.15, 0.0, 0.12);
                add(FORE_L, -0.45, 0.0, 0.0);
                add(CHEST, 0.06, 0.18, 0.0);
                add(HEAD, 0.0, -0.16, 0.0);
            }
            Stance::Sword | Stance::Axe => add(WEAPON, 0.62, 0.0, 0.10),
            Stance::Staff | Stance::Spear => {
                add(ARM_R, -0.42, 0.0, -0.16);
                add(FORE_R, -0.86, 0.0, 0.0);
                add(WEAPON, 1.57, 0.0, 0.0);
            }
            Stance::None => {}
        }
        // walking and running: opposite arms and legs, knees that bend on the way forward
        // Solve each leg from the ankle path. Keep the sole level on
        // contact, roll off the toes and flex the knee on the return.
        for (leg, phase) in [(LEG_R,self.phase),(LEG_L,self.phase+PI)] {
            let u = (phase / TAU + 0.25).rem_euclid(1.0);
            let support = lerp(0.58,0.40,run);
            let t = ((u-support)/(1.0-support)).max(0.0);
            let sweep = if u < support { 1.0 - 2.0*u/support } else { -1.0 + 2.0*t*t*(3.0-2.0*t) };
            let lift = (PI*t).sin().powi(2) * (1.25 - 0.5*t);
            let reach = sweep * (0.36 + 0.105*run) * m;
            let drop = 0.998 - m * (0.023 + 0.092*sweep*sweep + lift*(0.092+0.21*run));
            let knee = 2.0 * reach.hypot(drop).min(0.9997).acos();
            let thigh = -reach.atan2(drop) - knee*0.5 - run*0.05;
            let roll = m * ((0.24+run*0.46)*bump(u,support,0.10) - 0.105*bump(u,0.94,0.06));
            add(leg, thigh, 0., 0.);
            add(leg+1, knee, 0., 0.);
            add(leg+2, roll-thigh-knee-run*0.05, 0., 0.);
        }
        let steady = if self.stance == Stance::Staff || self.stance == Stance::Spear { 0.35 } else { 1.0 };
        add(ARM_R, -s * (0.25 + run * 0.24) * m * steady, 0.0, 0.0);
        add(ARM_L, s * (0.26 + run * 0.26) * m, 0.0, 0.0);
        add(FORE_L, -run * 0.61 * m, 0.0, 0.0);
        add(FORE_R, -run * 0.55 * m * steady, 0.0, 0.0);
        add(HIPS, run * 0.05, s * 0.075 * m, c * if self.female { 0.055 } else { 0.025 } * m);
        add(CHEST, 0.02 + m * 0.04 + run * 0.18 + breath * 0.014, -s * 0.115 * m, -c * if self.female { 0.050 } else { 0.022 } * m);
        add(NECK, -run * 0.10, 0.0, 0.0);
        add(HEAD, -run * 0.09 - breath * 0.010, s * 0.08 * m, 0.0);
        let mut y = if m > 0.0 { (c.abs() * (0.029 + run * 0.025) - 0.014 - 0.012 * run) * m } else { 0.0 };
        // at rest the weight is on one leg, the hip goes out and the other knee softens
        let mut sway = 0.0;
        if m < 1.0 && !g.air && !g.ready && g.guard == 0.0 {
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
            t[LEG_R] = [-0.75, 0.0, 0.0];
            t[SHIN_R] = [1.10, 0.0, 0.0];
            t[LEG_L] = [0.22, 0.0, 0.0];
            t[SHIN_L] = [0.70, 0.0, 0.0];
            t[ARM_L][0] -= 0.4;
            t[ARM_L][2] += 0.75;
            t[ARM_R][2] -= 0.45;
        }
        t[HEAD][1] += self.look[0] * 0.65;
        t[NECK][1] += self.look[0] * 0.35;
        t[HEAD][0] += self.look[1];
        // hands: at ease, or closed around something
        let run_hand = 0.8 * run;
        for (h, sgn, grip) in [(HAND_L, 1.0, self.left_grip), (HAND_R, -1.0, self.grip)] {
            let clock = time + self.own + sgn * 3.71;
            let cycle = (clock / 9.0).floor();
            let peak = 2.0 + 5.0 * (cycle * 37.17 + self.own + sgn).sin().abs();
            let close = (1.0 - ((clock - cycle * 9.0 - peak) / 0.94).powi(2)).max(0.0).powi(2);
            let curl = idle * (0.15 + 0.07 * (clock * 1.7).sin() + 0.74 * close);
            let spread = if h == HAND_R { ((self.handle - 0.012) / 0.024).clamp(0.,1.) } else { 0.2 };
            let (a, b) = if grip { (1.25 - 0.47 * spread, 1.48 - 0.29 * spread) } else { (0.31 + run_hand + curl, 0.42 + run_hand + curl * 0.93) };
            // fingers bend towards the palm, which looks inwards
            t[h + 1] = [0.0, 0.0, -sgn * a];
            t[h + 2] = [0.0, 0.0, -sgn * b];
            t[h + 3] = if grip { [0.10, sgn * 0.35, -sgn * 0.55] } else { [0.0, 0.0, -sgn * (0.13 + curl * 0.42)] };
        }
        let hands = t;
        let (mut rate, mut spin, mut flip, mut fall) = (15.0, 0.0, 0.0, 0.0f32);
        if let Some(k) = self.clip {
            self.t += dt * self.rate;
            if self.t >= k.dur && k.repeat {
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
                let legs = 1.0 - m * 0.75;
                let base = t;
                for bone in 0..LOOSE {
                    let f = |k: &Key| k.pose.iter().find(|p| p.0 == bone).map(|p| p.1);
                    let (p, q) = (f(a), f(b));
                    if p.is_none() && q.is_none() {
                        continue;
                    }
                    let (p, q) = (p.unwrap_or(base[bone]), q.unwrap_or(base[bone]));
                    let w = if (LEG_L..WEAPON).contains(&bone) { legs } else { 1.0 };
                    for j in 0..3 {
                        t[bone][j] = lerp(base[bone][j], lerp(p[j], q[j], u), w);
                    }
                }
                rate = 34.0;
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
                    fall = ease(0.15, 0.75, self.t).powi(2) * k.fall;
                }
            }
        }
        t[HIPS][2] += self.lean;
        if self.carry > 0.01 {
            let k = self.carry;
            for (b, v) in [(ARM_L, [-0.62, -0.25, 0.10]), (FORE_L, [-1.75, 0.0, 0.0]), (HAND_L, [0.25, 0.0, 0.0]), (HAND_L + 1, [0.0, 0.0, -1.25]), (HAND_L + 2, [0.0, 0.0, -1.35]), (HAND_L + 3, [0.10, 0.35, -0.55])] {
                for j in 0..3 {
                    t[b][j] = lerp(t[b][j], v[j], k);
                }
            }
        }
        // Attack clips can turn the wrist, but fingers retain their grip.
        for (h, closed) in [(HAND_L,self.left_grip), (HAND_R,self.grip)] {
            if closed { t[h+1..=h+3].copy_from_slice(&hands[h+1..=h+3]); }
        }
        if self.left_grip && !self.bow && self.clip.is_none() {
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
                self.cur[b][j] = damp(self.cur[b][j], t[b][j], rate, dt);
            }
            q[b] = Quat::euler(v3(self.cur[b][0], self.cur[b][1], self.cur[b][2]));
        }
        self.drop = damp(self.drop, y, rate, dt);
        self.sway = damp(self.sway, sway, 9.0, dt);
        let whole = Quat::axis(Vec3::Y, spin) * Quat::axis(v3(1., 0., 0.), flip - fall * 1.48);
        (q, v3(self.sway, self.drop, 0.0), whole)
    }
}
