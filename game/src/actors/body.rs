//! The body as one formula. Clothes are the same formula a little farther out,
//! which is why nothing can poke through and no seam can open.
//!
//! Everyone is a grown-up. Sculpted with the arms held out and the palms facing in.

use super::rig::*;
use ink::sculpt::*;
use ink::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Race {
    Human,
    Elf,
    Orc,
    Goblin,
    Demon,
    Beast,
    Dwarf,
}
pub const RACES: [Race; 7] = [Race::Human, Race::Elf, Race::Orc, Race::Goblin, Race::Demon, Race::Beast, Race::Dwarf];
/// What the clothes do to a bust. All but the first are what a garment does; which one depends on how it is sewn.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Hold {
    /// Held where it is.
    #[default]
    Held,
    /// Nothing holds it: lower, softer, a little apart.
    Free,
    /// Carried from below, full on top.
    Lifted,
    /// Pushed up and together.
    Pressed,
    /// A band straight across, that it swells over.
    Band,
    /// Each side for itself, with room between.
    Apart,
    /// Bound flat.
    Flat,
}
pub const HOLDS: [Hold; 7] = [Hold::Held, Hold::Free, Hold::Lifted, Hold::Pressed, Hold::Band, Hold::Apart, Hold::Flat];
/// The same in numbers, as parts of the radius.
#[derive(Clone, Copy)]
struct Grip {
    /// Outwards, upwards, forwards.
    by: Vec3,
    /// How wide, tall and deep it becomes.
    size: Vec3,
    /// How far up it tapers, and how much it leans back on its way there.
    tall: f32,
    slope: f32,
    /// How softly it goes over into the ribs, in metres.
    soft: f32,
    /// Where cloth that carries it ends, above its middle, and how much it swells over that edge.
    brim: f32,
    swell: f32,
}
impl Hold {
    /// Fraction of free motion left by the support.
    pub fn give(self) -> f32 {
        match self {
            Hold::Free => 1.0,
            Hold::Apart => 0.76,
            Hold::Held => 0.62,
            Hold::Lifted => 0.42,
            Hold::Band => 0.34,
            Hold::Pressed => 0.28,
            Hold::Flat => 0.05,
        }
    }
    fn grip(self) -> Grip {
        let g = |x: f32, y: f32, z: f32, size: (f32, f32, f32), tall: f32, slope: f32, soft: f32, brim: f32, swell: f32| Grip { by: v3(x, y, z), size: v3(size.0, size.1, size.2), tall, slope, soft, brim, swell };
        match self {
            Hold::Held => g(0.0, 0.0, 0.0, (1.0, 1.0, 1.0), 0.55, 0.26, 0.020, 0.83, 0.0),
            Hold::Free => g(0.10, -0.20, -0.02, (1.02, 1.05, 0.97), 0.90, 0.42, 0.024, 0.86, 0.0),
            Hold::Lifted => g(-0.07, 0.24, 0.05, (0.99, 0.93, 1.02), 0.34, 0.06, 0.017, 0.58, 0.060),
            Hold::Pressed => g(-0.25, 0.20, 0.10, (0.97, 0.96, 1.05), 0.36, 0.04, 0.013, 0.50, 0.085),
            Hold::Band => g(-0.05, 0.02, -0.10, (1.08, 0.93, 0.86), 0.42, 0.10, 0.018, 0.46, 0.095),
            Hold::Apart => g(0.17, 0.02, 0.02, (0.94, 1.0, 1.0), 0.50, 0.22, 0.012, 0.83, 0.0),
            Hold::Flat => g(0.04, 0.06, -0.20, (1.12, 1.06, 0.62), 0.60, 0.20, 0.034, 1.05, 0.0),
        }
    }
}
impl Race {
    /// Whether the ears are those of a human. All others have long ones with a point.
    pub fn round_eared(self) -> bool {
        matches!(self, Race::Human | Race::Beast | Race::Dwarf)
    }
}
/// What the shape of someone depends on. All of it lies between 0 and 1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Build {
    pub female: bool,
    pub race: Race,
    pub bust: f32,
    pub bust_width: f32,
    pub projection: f32,
    pub spacing: f32,
    pub drape: f32,
    pub muscle: f32,
    pub hips: f32,
    pub seat: f32,
    pub jaw: f32,
    pub cheeks: f32,
    pub nose: f32,
    /// How high it sits, whatever its size.
    pub nose_y: f32,
    pub ears: f32,
    pub ear_length: f32,
    /// How long and how pointed the chin is, and how wide and big the head.
    pub chin: f32,
    pub point: f32,
    pub width: f32,
    pub head: f32,
    /// How far apart the eyes are, and how high eyes and mouth sit.
    pub gap: f32,
    pub eye_y: f32,
    pub mouth_y: f32,
    /// Slender or broad, on the whole.
    pub wide: f32,
    pub waist: f32,
    /// Local widths, independent of overall build and bust volume.
    pub ribcage: f32,
    pub thigh_width: f32,
    pub calf_width: f32,
    pub genital_size: f32,
    pub stature: f32,
    /// The face of an animal.
    pub muzzle: bool,
    /// How the clothes hold the bust, and whether they end on it so that it swells over the edge.
    pub hold: Hold,
    pub edge: bool,
}
impl Default for Build {
    fn default() -> Self {
        Build { female: true, race: Race::Human, bust: 0.45, bust_width: 0.5, projection: 0.5, spacing: 0.5, drape: 0.5, muscle: 0.35, hips: 0.5, seat: 0.5, jaw: 0.5, cheeks: 0.5, nose: 0.4, nose_y: 0.5, ears: 0.5, ear_length: 0.5, chin: 0.5, point: 0.5, width: 0.5, head: 0.5, gap: 0.5, eye_y: 0.5, mouth_y: 0.5, wide: 0.5, waist: 0.5, ribcage: 0.5, thigh_width: 0.5, calf_width: 0.5, genital_size: 0.5, stature: 0.0, muzzle: false, hold: Hold::Held, edge: false }
    }
}

impl Build {
    pub fn head_scale(&self) -> f32 {
        let big = match self.race {
            Race::Goblin => 1.35,
            Race::Orc => 1.06,
            _ if self.female => 1.21,
            _ => 1.17,
        };
        big * (0.95 + self.head * 0.20 + self.head * self.head * 0.09)
    }
    /// How much further down everything sits in a longer face.
    fn down(&self) -> f32 {
        (if self.female { 0.0 } else { 0.0065 }) + if matches!(self.race, Race::Orc | Race::Goblin) { 0.006 } else { 0.0 }
    }
    /// How high the tip of the nose and the line between the lips are, in the head's own measure. However either of them is
    /// moved there is an upper lip between them.
    pub fn nose_and_mouth(&self) -> (f32, f32) {
        let mouth = -0.0600 - self.down() * 0.8 + (self.mouth_y - 0.5) * 0.013 - (self.chin - 0.5) * 0.016 * 0.35;
        let nose = -0.0430 - self.down() * 0.6;
        // where it always was it may stay, also in a face whose mouth is right below it
        (nose + ((self.nose_y - 0.5) * 0.012).max((mouth + 0.0095 - nose).min(0.0)), mouth)
    }
}
/// A smooth curve through points, tabled so that it can be asked millions of times.
struct Curve<const N: usize> {
    lo: f32,
    k: f32,
    v: Vec<[f32; N]>,
}
impl<const N: usize> Curve<N> {
    fn new(p: &[(f32, [f32; N])]) -> Self {
        const M: usize = 400;
        let (lo, hi) = (p[0].0, p[p.len() - 1].0);
        let v = (0..=M).map(|i| {
            let x = lo + (hi - lo) * i as f32 / M as f32;
            let n = p.iter().position(|q| q.0 >= x).unwrap_or(p.len() - 1).max(1);
            let (a, b, c, d) = (p[n.saturating_sub(2)], p[n - 1], p[n], p[(n + 1).min(p.len() - 1)]);
            let h = c.0 - b.0;
            let t = (x - b.0) / h;
            let (t2, t3) = (t * t, t * t * t);
            std::array::from_fn(|j| {
                let m0 = (c.1[j] - a.1[j]) / (c.0 - a.0) * h;
                let m1 = (d.1[j] - b.1[j]) / (d.0 - b.0) * h;
                (2. * t3 - 3. * t2 + 1.) * b.1[j] + (t3 - 2. * t2 + t) * m0 + (3. * t2 - 2. * t3) * c.1[j] + (t3 - t2) * m1
            })
        });
        Curve { lo, k: M as f32 / (hi - lo), v: v.collect() }
    }
    fn at(&self, x: f32) -> [f32; N] {
        let u = ((x - self.lo) * self.k).clamp(0.0, (self.v.len() - 1) as f32 - 0.001);
        let (i, f) = (u as usize, u.fract());
        std::array::from_fn(|j| self.v[i][j] + (self.v[i + 1][j] - self.v[i][j]) * f)
    }
}

pub struct Body {
    pub b: Build,
    pub(super) ear_root: Vec3,
    pub at: Frame,
    /// Height above the hips: half width, depth forwards, depth backwards.
    trunk: Curve<3>,
    /// Along the limb: radius, how far forward its middle lies.
    arm: Curve<2>,
    leg: Curve<2>,
    /// The outline of a face by height: half width, how far forward it reaches, where it is widest, and how deep it is behind that.
    oval: Curve<4>,
    bust: (Vec3, f32),
    grip: Grip,
    seat: (Vec3, f32),
    arm_dir: (f32, f32),
    leg_dir: (f32, f32),
    /// How much muscle there really is: up to 1 for most, and near 2 for those who do little else than lift things.
    pub bulk: f32,
    /// Middle of the head.
    pub skull: Vec3,
    pub big: f32,
}
/// Where a point lies on the body, for deciding where a garment ends.
#[derive(Clone, Copy)]
pub struct Spot {
    /// The point, with x always positive.
    pub p: Vec3,
    /// Height above the hips.
    pub y: f32,
    /// Metres along the arm and the leg, below zero on the trunk.
    pub arm: f32,
    pub leg: f32,
    /// How far outside the arm it lies, for sleeves that must not catch on anything else.
    pub off: f32,
    /// Distance out through the armhole, below zero on the trunk.
    pub hole: f32,
    /// 0 straight ahead, pi straight back.
    pub round: f32,
    /// The true side: 1 left, -1 right.
    pub side: f32,
}

impl Body {
    pub fn new(b: Build) -> Body {
        let f = b.female;
        // the last half of the slider reaches much further than the first
        let m = (b.muscle + (b.muscle - 0.5).max(0.0) * 1.5 + if b.race == Race::Orc { 0.5 } else { 0.0 }).min(2.0);
        let slim = m.min(1.0);
        let h = b.hips - 0.5;
        let s = if f { b.seat } else { b.seat * 0.5 };
        let mut at = if f {
            Frame { hip: v3(0.086 + h * 0.012, 0.955, 0.), chest: 1.225, neck: 1.500, head: 1.560, shoulder: v3(0.142 + m * 0.014, 1.436, -0.012), upper: 0.285, fore: 0.255, thigh: 0.445, shin: 0.430 }
        } else {
            Frame { hip: v3(0.088 + h * 0.012, 0.985, 0.), chest: 1.275, neck: 1.585, head: 1.648, shoulder: v3(0.176 + m * 0.027, 1.492, -0.012), upper: 0.310, fore: 0.272, thigh: 0.460, shin: 0.445 }
        };
        let dwarf = b.race == Race::Dwarf;
        if dwarf { at.hip.x *= 1.14; at.shoulder.x *= 1.19; at.upper *= 0.94; at.fore *= 0.95; }
        let leg = b.stature * 0.15 - if dwarf { 0.095 } else { 0. };
        at.thigh += leg * 0.52;
        at.shin += leg * 0.48;
        at.hip.y += leg;
        at.chest += leg;
        at.shoulder.y += leg;
        at.neck += leg;
        at.head += leg;
        // the last half of these two sliders reaches much further than the first
        let full = b.bust + (b.bust - 0.4).max(0.0) * 1.5;
        let s = s + (s - 0.45).max(0.0) * 1.7;
        let trunk = if f {
            Curve::new(&[
                (-0.105, [0.030, 0.026, 0.036]),
                (-0.080, [0.078, 0.058, 0.072]),
                (-0.040, [0.140 + h * 0.030, 0.082, 0.094 + h * 0.016]),
                (0.030, [0.160 + h * 0.052 + s * 0.010, 0.088, 0.102 + h * 0.020]),
                (0.100, [0.145 + h * 0.033, 0.084, 0.084]),
                (0.190, [0.104 + slim * 0.012, 0.074, 0.066]),
                (0.260, [0.106 + slim * 0.012, 0.076, 0.066]),
                (0.340, [0.121 + m * 0.016, 0.084, 0.077]),
                (0.430, [0.136 + m * 0.020, 0.082, 0.085]),
                (0.480, [0.134 + m * 0.020, 0.070, 0.082]),
                (0.515, [0.110 + m * 0.014, 0.056, 0.070]),
                (0.540, [0.076, 0.048, 0.058]),
                (0.565, [0.050, 0.043, 0.050]),
            ])
        } else {
            Curve::new(&[
                (-0.105, [0.030, 0.026, 0.036]),
                (-0.080, [0.080, 0.056, 0.066]),
                (-0.040, [0.132, 0.080, 0.088]),
                (0.040, [0.140 + slim * 0.010, 0.086, 0.096]),
                (0.130, [0.132 + slim * 0.010, 0.086, 0.084]),
                (0.230, [0.128 + slim * 0.014, 0.086, 0.080]),
                (0.330, [0.146 + m * 0.026, 0.094 + m * 0.004, 0.092 + m * 0.010]),
                (0.430, [0.166 + m * 0.034, 0.098, 0.102 + m * 0.018]),
                (0.505, [0.168 + m * 0.034, 0.088, 0.102 + m * 0.018]),
                (0.550, [0.146 + m * 0.026, 0.068, 0.084 + m * 0.010]),
                (0.585, [0.100 + m * 0.012, 0.056, 0.066]),
                (0.620, [0.060, 0.052, 0.056]),
            ])
        };
        let l = at.upper + at.fore;
        let u = at.upper;
        let arm = if f {
            Curve::new(&[(-0.02, [0.046 + m * 0.010, 0.]), (0.03, [0.0475 + m * 0.011, 0.]), (0.085, [0.0445 + m * 0.009, 0.002]), (0.145, [0.0410 + m * 0.013, 0.003]), (u - 0.05, [0.0345 + m * 0.006, 0.]), (u, [0.0335 + m * 0.004, -0.002]), (u + 0.075, [0.0360 + m * 0.008, 0.]), (l - 0.09, [0.0265 + m * 0.003, 0.]), (l, [0.0220, 0.])])
        } else {
            Curve::new(&[(-0.02, [0.056 + m * 0.018, 0.]), (0.04, [0.0600 + m * 0.022, 0.]), (0.105, [0.0550 + m * 0.017, 0.003]), (0.170, [0.0510 + m * 0.023, 0.006]), (u - 0.05, [0.0430 + m * 0.010, 0.]), (u, [0.0415 + m * 0.007, -0.002]), (u + 0.075, [0.0460 + m * 0.013, 0.]), (l - 0.09, [0.0335 + m * 0.008, 0.]), (l, [0.0285 + m * 0.002, 0.])])
        };
        let k = at.thigh;
        let l = at.thigh + at.shin;
        let leg = if f {
            Curve::new(&[(-0.02, [0.082 + h * 0.014, -0.004]), (0.05, [0.0910 + h * 0.010 + s * 0.006, -0.006]), (0.12, [0.0870 + s * 0.006, -0.002]), (0.24, [0.0750 + m * 0.006, 0.004]), (k - 0.07, [0.0550 + m * 0.004, 0.005]), (k, [0.0485 + m * 0.003, 0.004]), (k + 0.05, [0.0465 + m * 0.003, -0.003]), (k + 0.13, [0.0525 + m * 0.008, -0.012]), (k + 0.27, [0.0375 + m * 0.003, -0.007]), (l - 0.03, [0.0275, -0.002]), (l + 0.02, [0.0285, 0.])])
        } else {
            Curve::new(&[(-0.02, [0.078 + m * 0.010, 0.]), (0.06, [0.0830 + m * 0.014, 0.]), (0.13, [0.0820 + m * 0.019, 0.004]), (0.25, [0.0750 + m * 0.018, 0.007]), (k - 0.06, [0.0610 + m * 0.008, 0.005]), (k, [0.0560 + m * 0.005, 0.003]), (k + 0.05, [0.0535 + m * 0.005, -0.004]), (k + 0.14, [0.0595 + m * 0.017, -0.012]), (k + 0.28, [0.0450 + m * 0.006, -0.007]), (l - 0.03, [0.0330, -0.002]), (l + 0.02, [0.0340, 0.])])
        };
        let bust = if f { (v3(0.0590 + full * 0.0090, 0.402 - full * 0.013, 0.050 + full * 0.020), 0.0510 + full * 0.0325) } else { (v3(0.074 + m * 0.010, 0.420, 0.044 + m * 0.012), 0.070 + m * 0.010) };
        let (mut centre, radius) = bust;
        centre.x += (b.ribcage - 0.5) * 0.016;
        let bust = (centre, radius);
        let mut grip = b.hold.grip();
        let bust = if f {
            let (mut c, r) = bust;
            let give = b.hold.give();
            let load = (0.25 + 0.75 * b.bust) * give;
            let drop = load * (b.drape - 0.35);
            c += grip.by * r;
            c.x += (b.spacing - 0.5) * 0.032 * (0.42 + 0.58 * give);
            c.y -= r * 0.64 * drop;
            // Keep the root attached to the ribs as the lower pole descends.
            grip.size.x *= 1.0 + 0.28 * (b.bust_width - 0.5);
            grip.size.z *= 1.0 + 0.32 * (b.projection - 0.5) * (0.5 + 0.5 * give);
            grip.size.y *= 1.0 + 0.18 * drop;
            grip.tall += 0.52 * drop;
            grip.slope += 0.21 * drop;
            (c, r)
        } else { bust };
        let seat = (v3(0.0625 + s * 0.0085 + h * 0.008, -0.022 - s * 0.009, -0.040 - s * 0.016), if f { 0.0780 } else { 0.064 } + s * 0.0225);
        let big = b.head_scale();
        // slender or broad: everything but the bones
        let stout = (if dwarf { 1.15 } else { 1.0 }) + (b.wide - 0.5) * if f { 0.20 } else { 0.24 };
        let mut trunk = trunk;
        trunk.v.iter_mut().for_each(|v| *v = [v[0] * (1.0 + (stout - 1.0) * 0.8), v[1] * stout, v[2] * stout]);
        let (lo, step) = (trunk.lo, 1. / trunk.k);
        for (i,v) in trunk.v.iter_mut().enumerate() {
            let y = lo + i as f32 * step;
            let ribs = (b.ribcage - 0.5) * ease(0.245, 0.385, y) * ease(0.555, 0.445, y);
            v[0] *= 1. + 0.31*ribs;
            if !f { v[0] *= 1. + 0.34*h*bump(y, 0.028, 0.093); }
            let taper = (b.waist - 0.5) * bump(y, 0.206, 0.104);
            v[0] *= 1. + 0.42*taper;
            v[1] *= 1. + 0.22*taper;
            v[2] *= 1. + 0.18*taper;
        }
        let (mut arm, mut leg) = (arm, leg);
        arm.v.iter_mut().for_each(|v| v[0] *= stout);
        // Blend to the original radius at the knee and the ankle.
        for (i, section) in leg.v.iter_mut().enumerate() {
            let t = leg.lo + i as f32 / leg.k;
            let thigh = ease(-0.02, 0.12, t) * ease(k, k - 0.17, t);
            let calf = ease(k, k + 0.12, t) * ease(l - 0.035, k + 0.17, t);
            section[0] *= (1.0 + (stout - 1.0) * 0.7)
                * (1.0 + 0.36 * (b.thigh_width - 0.5) * thigh + 0.44 * (b.calf_width - 0.5) * calf);
        }
        let oval = Curve::new(&[
            (-0.0885, [0.0050, 0.0665, 0.0560, 0.012]),
            (-0.0845, [0.0155, 0.0725, 0.0520, 0.018]),
            (-0.0790, [0.0240, 0.0762, 0.0460, 0.024]),
            (-0.0690, [0.0385, 0.0785, 0.0330, 0.030]),
            (-0.0570, [0.0545, 0.0802, 0.0190, 0.034]),
            (-0.0430, [0.0665, 0.0820, 0.0080, 0.038]),
            (-0.0270, [0.0730, 0.0838, 0.0010, 0.042]),
            (-0.0100, [0.0742, 0.0850, -0.0030, 0.046]),
            (0.0080, [0.0742, 0.0858, -0.0060, 0.050]),
            (0.0400, [0.0705, 0.0825, -0.0090, 0.050]),
        ]);
        let mut body = Body { ear_root: Vec3::ZERO, b, at, trunk, arm, leg, oval, bust, grip, seat, arm_dir: ARM_OUT.sin_cos(), leg_dir: LEG_OUT.sin_cos(), bulk: m, skull: v3(0., at.head + if f { 0.0840 } else { 0.0950 } * big, 0.006), big };
        // Follow the temple, including cheek, jaw and width changes.
        let mut root = body.skull + v3(0.076*body.girth(), -0.020, -0.013)*big;
        for _ in 0..6 { root.x -= body.face(root); }
        body.ear_root = root;
        body
    }
    /// The arm seen from its shoulder: x outwards, y along it upwards.
    pub fn to_arm(&self, p: Vec3) -> Vec3 {
        let (s, c) = self.arm_dir;
        let q = p - self.at.shoulder;
        v3(q.x * c + q.y * s, -q.x * s + q.y * c, q.z)
    }
    pub fn to_leg(&self, p: Vec3) -> Vec3 {
        let (s, c) = self.leg_dir;
        let q = p - self.at.hip;
        v3(q.x * c + q.y * s, -q.x * s + q.y * c, q.z)
    }
    /// Signed distance to the plane that divides arm from trunk, positive on the arm.
    fn armpit(&self, q: Vec3) -> f32 {
        let (s, c) = (ARM_OUT * 0.5).sin_cos();
        (q.x - self.at.shoulder.x + 0.012) * c + (q.y - self.at.shoulder.y + 0.095) * s
    }
    pub fn spot(&self, p: Vec3) -> Spot {
        let q = v3(p.x.abs(), p.y, p.z);
        let (a, l) = (self.to_arm(q), self.to_leg(q));
        Spot { off: a.x.hypot(a.z) - self.arm_at(-a.y), hole: self.armpit(q), p: q, y: p.y - self.at.hip.y, arm: { let d = self.armpit(q); (-a.y).min(if d > 0.0 { d * 12.0 } else { d * 3.0 }) }, leg: if p.y < self.at.hip.y { -l.y } else { self.at.hip.y - p.y }, round: q.x.atan2(p.z), side: p.x.signum() }
    }
    /// Moves a place at the back out to a hand's thickness from the trunk, in the measures the body was sculpted in.
    pub fn off_back(&self, p: Vec3, gap: f32) -> Vec3 {
        let y = p.y - self.at.hip.y;
        if y > self.at.shoulder.y - self.at.hip.y + 0.05 || y < -0.20 {
            return p;
        }
        let [w, _, b] = self.trunk.at(y);
        let (w, b) = (w + gap, b + gap);
        let u = p.x / w;
        if p.z >= 0.0 || u.abs() >= 1.0 {
            return p;
        }
        // straight back, along the outline between an ellipse and a box
        let z = -b * (1.0 - u.abs().powf(2.6)).max(0.0).powf(1.0 / 2.6);
        if p.z > z { v3(p.x, p.y, z) } else { p }
    }
    fn trunk(&self, p: Vec3, snug: f32) -> f32 {
        let y = p.y - self.at.hip.y;
        let [w, f, b] = self.trunk.at(y);
        let d = if p.z > 0.0 { f } else { b };
        let (u, v) = (p.x / w, p.z / d);
        // between an ellipse and a box, the way a ribcage is
        let l = (u.powi(2) + v.powi(2)).sqrt();
        let n = (u.powi(4) + v.powi(4)).sqrt().sqrt();
        let r = l * 0.72 + n * 0.28;
        let mut o = (r - 1.0) * w.min(d) * (p.x.hypot(p.z) / (l * w.min(d)).max(1e-5)).clamp(1.0, 1.6);
        let top = self.trunk.lo + (self.trunk.v.len() - 1) as f32 / self.trunk.k;
        o = cut(o * 0.93, (y - top).max(self.trunk.lo - y), 0.012);
        if self.b.female {
            let (c, r) = self.bust;
            let c = v3(c.x, c.y + self.at.hip.y, c.z);
            // Round the join across the sternum, especially under fabric.
            let bridge = 0.0035 + snug * 0.65;
            let q = v3((p.x * p.x + bridge * bridge).sqrt(), p.y, p.z) - c;
            // Blend into the upper chest and carry more volume below the centre.
            let drop = (q.y / r).clamp(-1.0, 1.0);
            let weight = self.b.hold.give() * (0.4 + self.b.drape * 0.6);
            let q = v3(q.x * (1.0 + (0.05 + 0.055 * weight) * drop), q.y,
                q.z * (1.0 + (0.065 + 0.085 * weight) * drop));
            let g = &self.grip;
            let up = if q.y > 0.0 { 1.0 + g.tall * ease(0.0, r, q.y) } else { 1.0 };
            // Ease into the slope above the apex. The upper pole fans out
            // towards the shoulder, while the lower pole settles inwards.
            let rise = q.y.max(0.0);
            let slope = rise * g.slope * ease(0.0, r * 0.65, rise);
            let outward = r * 0.12 * drop * ease(0.0, 0.050, p.x);
            let radii = v3(r * (1.02 - (r - 0.07).max(0.0) * 3.0), r,
                r * (0.97 + self.b.bust * 0.12)).scale(g.size);
            let e = egg(v3(q.x - outward, q.y / up, q.z + slope), Vec3::ZERO, radii);
            // soft flesh gives way under an edge and swells over it
            let e = if self.b.edge && g.swell > 0.0 {
                let v = y - self.brim(p.x);
                e - r * g.swell * ease(0.0, 0.05, p.z) * (bump(v, r * 0.26, r * 0.34) - 0.55 * bump(v, -r * 0.05, r * 0.16))
            } else {
                e
            };
            let centre = ease(0.024, 0., p.x) * ease(0.020, 0., snug);
            let blend = g.soft * lerp(0.78, 1.22, ease(-r * 0.65, r * 0.55, q.y));
            o = melt(o, e, blend * (1. - 0.46 * centre) + snug * 1.15);
            // Give touching surfaces a shallow crease, fading out as they separate.
            if centre > 0. && p.z > 0.06 {
                let contact = ease(0., 0.025, radii.x - c.x) * ease(0.06, 0.10, p.z);
                o += 0.003 * centre * contact * bump(p.x, 0., 0.005) * bump(drop, 0., 0.72);
            }
        } else {
            let (c, r) = self.bust;
            let c = v3(c.x, c.y + self.at.hip.y, c.z);
            o = melt(o, egg(p, c, v3(r, r * 0.66, r * 0.72)), 0.03 + snug);
            if snug < 0.01 {
                // the line between the two halves of the chest
                o += 0.0050 * ease(0.03, 0.07, p.z) * self.bulk * bump(p.x, 0.0, 0.010) * ease(0.30, 0.35, y) * ease(0.44, 0.40, y);
            }
        }
        if snug < 0.01 && p.z > 0.0 {
            o -= self.belly(p.x, y, w) * ease(0.02, 0.06, p.z);
        }
        // shoulders slope from the neck, and the back has its blades and spine
        let a = self.at.shoulder;
        let n = self.at.neck;
        let much = (self.bulk - 0.6).max(0.0) * if self.b.female { 0.5 } else { 1.0 };
        o = melt(o, rod(v3(0.020 + much * 0.006, n + 0.010 + much * 0.012, -0.018), v3(a.x - 0.010, a.y + 0.008, a.z), 0.030 + much * 0.006, 0.034 + self.bulk.min(1.4) * 0.010).dist(p), 0.045);
        if snug < 0.01 {
            o += 0.0050 * bump(p.x, 0.0, 0.012) * ease(-0.03, -0.06, p.z) * ease(0.05, 0.12, y) * ease(0.50, 0.42, y);
            // The shoulder blades widen towards the shoulders. The back muscles
            // taper towards the waist and leave the centre of the spine clear.
            if p.z < -0.02 && (0.10..0.51).contains(&y) {
                let x = p.x / w;
                let back = ease(-0.02, -0.062, p.z) * ease(0.01, 0., snug);
                let blade = bump(x, 0.46 + 0.86 * (y - 0.35), 0.24) * bump(y, 0.401, 0.064);
                let lat = bump(x, 0.37 + 1.15 * (y - 0.18), 0.27) * bump(y, 0.285, 0.090);
                let relief = (0.0035 + 0.0015 * self.bulk) * blade + 0.003 * self.bulk * lat;
                o -= back * relief * ease(0.10, 0.18, y) * ease(0.51, 0.45, y);
            }
            let v = self.collar();
            o = melt(o, rod(v3(0.014, v - 0.010, 0.050), v3(a.x - 0.030, a.y + 0.034, 0.022), 0.0055, 0.006).dist(p), 0.016);
            o += 0.0045 * bump(p.x, 0.0, 0.009) * bump(p.y, v - 0.004, 0.010) * ease(0.02, 0.04, p.z);
        }
        if snug < 0.01 {
            // the hollow of the navel. Its edge and the shade in it are drawn point by point: see `scene.frag`
            let y = self.navel();
            let deep = self.trunk.at(y)[1];
            o = cut(o, -egg(p, v3(0., self.at.hip.y + y, deep + 0.001), v3(0.0050, 0.0080, 0.0125)), 0.007);
        }
        o
    }
    /// How high over the hips the navel sits.
    pub fn navel(&self) -> f32 {
        if self.b.female { 0.128 } else { 0.136 }
    }
    /// How far the muscles of the belly stand out, in metres: two columns of cushions with a seam down the middle, and the
    /// slanting ones that hold the waist beside them. Each is round all over, so that light finds a way across it. On most
    /// people there is only a hint of them.
    fn belly(&self, x: f32, y: f32, w: f32) -> f32 {
        let m = self.bulk;
        let (hard, k) = if self.b.female { (0.0014 * ease(0.2, 0.7, m) + 0.0046 * ease(0.65, 1.5, m), 1.0) } else { (0.0026 * ease(0.15, 0.5, m) + 0.0074 * ease(0.4, 1.4, m), 1.07) };
        if hard < 1e-4 || !(0.0..0.40).contains(&y) {
            return 0.0;
        }
        let y = y / k;
        // broadest under the ribs, and narrower on the way down
        let half = w * (0.30 + 0.09 * ease(0.03, 0.30, y));
        // the seams across lie a little lower towards the sides, and none of the cushions has corners
        let u = (x - half * 0.5) / (half * 0.5);
        let v = y + 0.007 * (x / half).min(1.2);
        let cushion = |a: f32, b: f32| (1.0 - (u.abs().powf(2.3) + ((v - (a + b) * 0.5) / ((b - a) * 0.5)).abs().powf(2.3)) * 0.92).max(0.0).powf(1.25);
        let rows = 0.55 * cushion(0.022, 0.121) + cushion(0.139, 0.194) + cushion(0.196, 0.252) + 0.85 * cushion(0.254, 0.316);
        // from the ribs forward and down to the hips, with a furrow above the hip on whoever is really strong
        let side = 0.85 * bump(x, w * (0.70 - 0.55 * (y - 0.16)), w * 0.24) * ease(0.05, 0.11, y) * ease(0.31, 0.22, y);
        let furrow = 0.6 * bump(x, w * (0.30 + 3.2 * (y - 0.03)), 0.016) * ease(0.02, 0.045, y) * ease(0.115, 0.085, y);
        hard * (rows + side - furrow)
    }
    fn collar(&self) -> f32 {
        self.at.neck - 0.028
    }
    /// The bottom, which moves with the thighs and therefore lies between trunk and leg.
    fn rear(&self, p: Vec3, snug: f32) -> f32 {
        let (c, r) = self.seat;
        let c = v3(c.x, c.y + self.at.hip.y, c.z);
        // The gluteal mass broadens towards the hip and tapers into
        // the thigh. Fabric bridges the centre line more than skin.
        let bridge = 0.009 + snug * 0.65;
        let q = v3((p.x * p.x + bridge * bridge).sqrt(), p.y, p.z) - c;
        let h = (q.y / r).clamp(-1.0, 1.0);
        let side = ease(0.0, 0.060, p.x);
        let x = q.x - side * r * 0.10 * h;
        let y = if q.y > 0.0 { q.y / 1.37 } else { q.y };
        let z = q.z - r * 0.14 * h.max(0.0).powi(2);
        egg(v3(x, y, z), Vec3::ZERO, v3(r * (0.98 + 0.06 * h), r * 1.04, r * 1.05))
    }
    /// Thickness of the arm at a distance from the shoulder.
    pub fn arm_at(&self, t: f32) -> f32 {
        self.arm.at(t)[0]
    }
    pub fn arm(&self, q: Vec3) -> f32 {
        let t = -q.y;
        let l = self.at.upper + self.at.fore;
        let [r, z] = self.arm.at(t);
        let flat = 1.0 - 0.22 * ease(self.at.upper + 0.08, l, t);
        let d = (q.x / flat).hypot(q.z - z) - r;
        let mut d = d * flat.max(0.86);
        if t > 0. && t < l {
            let u = t / self.at.upper;
            let front = ease(-0.01, 0.035, q.z - z);
            let biceps = bump(u, 0.57, 0.24) * bump(q.x, -0.006, 0.035);
            let triceps = bump(u, 0.47, 0.32) * bump(q.x, 0.011, 0.042);
            d -= self.bulk * ease(0., 0.06, t) * (0.006 * front * biceps
                + 0.004 * (1. - front) * triceps) * ease(1., 0.82, u);
        }
        let top = if t < 0.0 { v3(q.x, t * 1.05, q.z - self.arm.at(0.0)[1]).len() - self.arm_at(0.0) } else { d };
        cut(if t < 0.0 { top } else { d }, t - l - 0.012, 0.012)
    }
    /// Palm, four fingers and a thumb. The palm looks inwards.
    pub fn hand(&self, q: Vec3) -> f32 {
        let l = self.at.upper + self.at.fore;
        let k = if self.b.female { 1.0 } else { 1.13 };
        let p = v3(q.x, q.y + l, q.z) * (1.0 / k);
        let mut o = melt(slab(p, v3(0.001, -0.050, 0.000), v3(0.0125, 0.040, 0.034), 0.012), rod(v3(0., 0.02, 0.), v3(0., -0.03, 0.002), 0.021, 0.018).flat(v3(0.80, 1., 1.)).dist(p), 0.018);
        o = melt(o, egg(p, v3(-0.007, -0.034, 0.021), v3(0.011, 0.026, 0.014)), 0.014);
        for (i, (z, len)) in [(0.0265, 0.070), (0.0088, 0.078), (-0.0088, 0.073), (-0.0255, 0.057)].into_iter().enumerate() {
            let fan = 1.0 + 0.17 * (i as f32 - 1.5).abs() * 0.5;
            let a = v3(0.002, -0.084, z);
            let b = v3(0.000, -0.090 - len * 0.52, z * (1.0 + 0.10 * fan));
            let c = v3(-0.004, -0.090 - len, z * (1.0 + 0.19 * fan));
            let r = if i == 3 { 0.0066 } else { 0.0074 };
            let fing = melt(rod(a, b, r * 1.10, r).dist(p), rod(b, c, r * 1.02, r * 0.78).dist(p), 0.003);
            o = melt(o, fing, 0.006);
        }
        let (a, b, c) = (v3(-0.006, -0.026, 0.026), v3(-0.012, -0.054, 0.047), v3(-0.013, -0.082, 0.056));
        let th = melt(rod(a, b, 0.0125, 0.0092).dist(p), rod(b, c, 0.0090, 0.0066).dist(p), 0.004);
        melt(o, th, 0.010) * k
    }
    /// Radius for cloth collision at the fullest part of the upper thigh.
    pub(super) fn thigh_radius(&self) -> f32 {
        let [radius, forward] = self.leg.at(0.135);
        radius + forward.abs()
    }
    pub(super) fn leg_reach(&self, t: f32) -> f32 {
        let [radius, forward] = self.leg.at(t);
        radius + forward.abs()
    }
    pub fn leg(&self, q: Vec3) -> f32 {
        let t = -q.y;
        let k = self.at.thigh;
        let [r, z] = self.leg.at(t);
        // flatter on the inside so that there is room between the thighs
        let room = (self.at.hip.x - 0.008) / r.max(0.01);
        let x = if q.x < 0.0 { q.x / room.min(1.0) } else { q.x };
        let mut d = (x.hypot(q.z - z) - r) * 0.96;
        if t > 0. && t < k + self.at.shin {
            let front = ease(-0.018, 0.04, q.z - z);
            let quad = bump(t / k, 0.50, 0.26) * bump(q.x, 0.012, 0.042)
                + 0.72 * bump(t / k, 0.79, 0.12) * bump(q.x, -0.027, 0.026);
            // The inner head of the calf extends further down the shin.
            let v = (t - k) / self.at.shin;
            let calf = bump(v, 0.36, 0.22) * bump(q.x, -0.021, 0.024)
                + 0.83 * bump(v, 0.29, 0.20) * bump(q.x, 0.022, 0.025);
            d -= self.bulk * (0.005 * front * quad * ease(0., 0.10, t) * ease(k, k - 0.055, t)
                + 0.004 * (1. - front) * calf * ease(0., 0.13, v) * ease(1., 0.72, v));
        }
        d = melt(d, egg(v3(q.x, t, q.z), v3(0.0, k - 0.004, z + r * 0.52), v3(0.024, 0.032, r * 0.62)), 0.014);
        d += 0.0030 * bump(t, k + 0.040, 0.012) * bump(q.x, 0.0, 0.03) * ease(0.0, 0.03, q.z);
        cut(d, t - k - self.at.shin - 0.03, 0.02)
    }
    /// The bare foot, in the world: the sole stands on the ground.
    pub fn foot(&self, p: Vec3) -> f32 {
        let x = self.foot_x();
        let k = if self.b.female { 1.0 } else { 1.10 };
        let q = v3(p.x - x, p.y, p.z) * (1.0 / k);
        let q = v3(q.x - q.z.max(0.0) * 0.10, q.y, q.z);
        let mut o = rod(v3(0., 0.075, -0.004), v3(0., 0.034, -0.030), 0.030, 0.030).dist(q);
        o = melt(o, rod(v3(0., 0.058, 0.010), v3(0.003, 0.022, 0.120), 0.033, 0.026).flat(v3(1.18, 1., 1.)).dist(q), 0.03);
        for (i, (x, z, r)) in [(-0.021, 0.163, 0.0125), (-0.003, 0.166, 0.0092), (0.011, 0.160, 0.0086), (0.0235, 0.152, 0.0080), (0.034, 0.142, 0.0076)].into_iter().enumerate() {
            let _ = i;
            o = melt(o, rod(v3(x * 0.9, 0.018, 0.118), v3(x, 0.010, z), r * 1.25, r).dist(q), 0.008);
        }
        cut(o, -q.y, 0.008) * k
    }
    /// Height above the hips where the bust ends and the ribs begin. Whatever covers it must reach below this.
    pub fn low(&self) -> f32 {
        self.bust.0.y - self.bust.1 * self.grip.size.y
    }
    /// The upper edge of cloth that ends on the bust, above the hips: an arch over each side, a dip between them.
    pub fn brim(&self, x: f32) -> f32 {
        let (c, r) = self.bust;
        let x = x.abs();
        c.y + r * (self.grip.brim + 0.10 * bump(x, c.x, r * 0.8)) - 0.030 * bump(x, 0.0, 0.040)
    }
    /// How full the bust is: its middle and radius.
    pub fn chest(&self) -> (Vec3, f32) {
        self.bust
    }
    /// The middle of the bottom on the left side, from the hips, and its radius.
    pub fn rump(&self) -> (Vec3, f32) {
        self.seat
    }
    pub fn foot_x(&self) -> f32 {
        self.at.hip.x + (self.at.thigh + self.at.shin) * self.leg_dir.0
    }
    fn neck(&self, p: Vec3) -> f32 {
        let thick = if self.b.race == Race::Dwarf { 0.005 } else { 0.0 };
        let r = if self.b.female { 0.0325 + (self.bulk - 0.6).max(0.0) * 0.004 } else { 0.0500 + self.bulk * 0.006 } + thick;
        let n = self.at.neck;
        let c = self.skull;
        let mut o = rod(v3(0., n - 0.03, -0.014), v3(0., c.y - 0.01, -0.020), r * 1.06, r).dist(p);
        if !self.b.female {
            o = melt(o, egg(p, v3(0., n + 0.035, r * 0.74), v3(0.009, 0.014, 0.010)), 0.012);
        }
        // the two cords from behind the ears down to the pit of the throat
        melt(o, rod(v3(r + 0.0015, c.y - 0.045, -0.024), v3(0.010, self.collar() + 0.004, 0.032), 0.0075, 0.0060).dist(p), 0.022)
    }
    /// The head without ears and neck. x is always positive here.
    pub(super) fn face(&self, p: Vec3) -> f32 {
        let q = (p - self.skull) * (1.0 / self.big);
        let b = &self.b;
        // a wider head is wider everywhere, also where the ears sit
        let wide = self.girth();
        let q = v3(q.x / wide, q.y, q.z);
        let long = (b.chin - 0.5) * 0.016;
        let blunt = (0.5 - b.point) * 0.012 - if b.muzzle { 0.0 } else { 0.0022 };
        let apart = (b.gap - 0.5) * 0.006;
        let lift = (b.eye_y - 0.5) * 0.008;
        let f = b.female;
        let beast = matches!(b.race, Race::Orc | Race::Goblin);
        // dwarves are hewn and not drawn: a broad nose, heavy brows, wide cheekbones and a jaw to match. Their women less so
        let hewn = if b.race != Race::Dwarf || b.muzzle { 0.0 } else if f { 0.50 } else { 1.0 };
        let j = (b.jaw - 0.5) * 0.019 + if beast { 0.012 } else { 0.0 } + 0.0065 * hewn;
        // men have a longer face and more jaw, everyone else a short one that narrows to a small chin
        let w = if f { 0.0 } else { 0.0035 };
        let down = b.down();
        let (ny, ly) = b.nose_and_mouth();
        let mut o = egg(q, v3(0., 0.030, -0.014), v3(0.0800 + w * 0.4, 0.0935, 0.0985));
        // the face is drawn the way one would draw its outline: so wide and so deep at every height,
        // round over the cheeks and then quickly in to a small chin
        let c = (b.cheeks - 0.5) * 0.016 + 0.0050 * hewn;
        let y = if q.y < 0.0 { q.y * 0.0885 / (0.0885 + down + long) } else { q.y };
        let [half, front, mid, back] = self.oval.at(y);
        let low = ease(-0.026, -0.060, y);
        let half = half + w * (0.4 + 0.9 * low * ease(-0.087, -0.074, y)) + j * bump(y, -0.050, 0.030) + c * bump(y, -0.028, 0.026) + (blunt * 0.9 + w * 0.5 + if beast { 0.004 } else { 0.0 } + 0.0060 * hewn) * ease(-0.046, -0.074, y) * ease(-0.0885, -0.080, y);
        let z = q.z - mid;
        let d = if z > 0.0 { front - mid } else { back };
        let (u, v) = (q.x / half, z / d);
        let l = u.hypot(v);
        let r = l * 0.74 + (u.powi(4) + v.powi(4)).sqrt().sqrt() * 0.26;
        let m = half.min(d);
        let e = (r - 1.0) * m * (q.x.hypot(z) / (l * m).max(1e-5)).clamp(1.0, 1.5) * 0.86;
        let e = cut(e, (y - 0.040).max(-0.0875 - y), 0.012);
        o = melt(o, e, 0.022);
        // the shallow beds the eyes are painted in, so that they stay flat from the side as well
        o = melt(o, rod(v3(0.010, 0.0080, 0.0825), v3(0.0500, 0.0060, 0.0640), if f { 0.0030 } else { 0.0056 } + 0.0030 * hewn, 0.0030 + 0.0014 * hewn).dist(q), 0.018);
        o = cut(o, -egg(q, v3(0.0360 + apart, -0.0215 + lift, 0.1015), v3(0.0280, 0.0180, 0.0170)), 0.020);
        // a small nose with its tip a little up: a narrow ridge, a round tip, and a wing on either side of it. Each of them
        // has an edge of its own that catches the light, so that one sees it from the front as well
        let n = (b.nose - 0.4) * 0.006 + if f { 0.0 } else { 0.0030 } + 0.0052 * hewn;
        let (root, tip) = (v3(0., -0.0200 + (ny + 0.0430 + down * 0.6) * 0.5, 0.0822), v3(0., ny + 0.0012 - n * 0.3, 0.0908 + n));
        // Nothing here is thinner than the net the head is caught in, or there would be holes in it.
        // Behind the ridge it is broader, all the way in to the beds of the eyes: a ridge by itself would be a bridge over them.
        o = melt(o, rod(root - v3(0., 0., 0.0072), tip - v3(0., 0., 0.0098 + n * 0.3), 0.0044 + n * 0.3, 0.0060 + n * 0.4).dist(q), 0.0070);
        o = melt(o, rod(root, tip, 0.0026 + n * 0.3, 0.0036 + n * 0.4).dist(q), 0.0072);
        o = melt(o, egg(q, v3(0., ny - n * 0.3, 0.0905 + n), v3(0.0050 + n * 0.45, 0.0044 + n * 0.3, 0.0050 + n * 0.3)), 0.0050);
        o = melt(o, egg(q, v3(0.0052 + n * 0.6, ny - 0.0010, 0.0852 + n * 0.5), v3(0.0042 + n * 0.4, 0.0038 + n * 0.2, 0.0060)), 0.0052);
        if hewn > 0.0 {
            // the bridge is wide, and the tip round as a plum
            o = melt(o, rod(v3(0., -0.0180, 0.0810), v3(0., ny + 0.004, 0.0880 + n * 0.8), 0.0030 + 0.0022 * hewn, 0.0040 + 0.0030 * hewn).dist(q), 0.010);
            o = melt(o, egg(q, v3(0., ny - 0.0005, 0.0885 + n * 0.8), v3(0.0060 + 0.0048 * hewn, 0.0046 + 0.0028 * hewn, 0.0060 + 0.0030 * hewn)), 0.0060);
        }
        if beast {
            o = melt(o, egg(q, v3(0., ny + 0.002, 0.088), v3(0.017, 0.012, 0.016 + if b.race == Race::Goblin { 0.020 } else { 0.0 })), 0.016);
        }
        // hardly any lips, and the soft point of the chin
        o = melt(o, rod(v3(0., ly, 0.0790), v3(0.0080, ly - 0.0006, 0.0765), 0.0016, 0.0006).dist(q), 0.0050);
        o = melt(o, rod(v3(0., ly - 0.0056, 0.0778), v3(0.0060, ly - 0.0052, 0.0755), 0.0020, 0.0008).dist(q), 0.0050);
        if b.muzzle {
            // the short snout of an animal, with cheeks where the whiskers grow
            o = melt(o, rod(v3(0., -0.044, 0.060), v3(0., -0.054, 0.112), 0.030, 0.019).dist(q), 0.020);
            o = melt(o, egg(q, v3(0.0125, -0.057, 0.108), v3(0.0150, 0.0125, 0.0150)), 0.008);
            o = melt(o, egg(q, v3(0., -0.078, 0.090), v3(0.0150, 0.0085, 0.0180)), 0.010);
            o = melt(o, egg(q, v3(0., -0.038, 0.122), v3(0.0105, 0.0068, 0.0070)), 0.004);
        }
        o * self.big
    }
    /// How wide the head is, compared to the usual.
    pub fn girth(&self) -> f32 {
        1.0 + (self.b.width - 0.5) * 0.27
    }
    pub fn head(&self, p: Vec3) -> f32 {
        let q = v3(p.x.abs(), p.y, p.z);
        let d = self.face(q);
        if d > 0.12 {
            return d - 0.02;
        }
        melt(d, self.neck(q), 0.024)
    }
    /// The whole body. `snug` over zero is how cloth spans hollows instead of following them.
    pub fn skin(&self, p: Vec3, snug: f32) -> f32 {
        self.skin_layer(p, snug, false)
    }
    pub(super) fn skin_layer(&self, p: Vec3, snug: f32, covered: bool) -> f32 {
        // Warp the sampling point before evaluating the joined surface. This
        // keeps the fold continuous across the trunk, seat and upper legs.
        let mut sample = p;
        if !covered && snug == 0. && p.z < 0. {
            sample.z -= self.rear_detail(p).0;
        }
        let mut surface = self.surface(sample, snug);
        if snug != 0. { return surface; }
        let y = p.y - self.at.hip.y;
        if y < 0.02 && covered { return surface; }
        if !self.b.female && p.x.abs() < 0.11 && (-0.25..0.10).contains(&y) && p.z > -0.035 {
            let (shaft, glans, scrotum) = self.male_forms(v3(p.x, y, p.z));
            surface = melt(surface, melt(melt(shaft, glans, 0.002), scrotum, 0.004), 0.009);
        }
        surface - self.relief(p)
    }

    /// Depth and local shade of the gluteal cleft and anal recess.
    /// Both follow the pelvis, independent of the two leg bones.
    pub(super) fn rear_detail(&self, p: Vec3) -> (f32, f32) {
        let y = p.y - self.at.hip.y;
        if p.z >= -0.008 || p.x.abs() >= 0.044 || !(-0.115..0.085).contains(&y) {
            return (0., 0.);
        }
        let (c, r) = self.seat;
        let centre = c.y - 0.46 * r;
        let back = ease(-0.008, -0.049, p.z);
        let length = ease(centre - 0.026, centre, y) * ease(0.081, 0.010, y);
        let width = 0.011 + 0.005 * ease(centre, 0.045, y);
        let fold = length * bump(p.x, 0., width);
        let d = p.x.hypot((y - centre) * 0.9);
        let recess = bump(d, 0., 0.0048);
        let rim = bump(d, 0.007, 0.0026);
        let depth = (0.008 + 0.036 * r) * fold + 0.005 * recess - 0.0013 * rim;
        (back * depth, back * (0.10 * fold + 0.38 * recess + 0.07 * rim))
    }

    // Distances in pelvic coordinates. Use the same boundaries for pigment
    // and geometry, including the slight asymmetry of the scrotum.
    fn male_forms(&self, q: Vec3) -> (f32, f32, f32) {
        let size = 0.78 + 0.44 * self.b.genital_size;
        let root = v3(0., -0.049, 0.066);
        let bend = v3(0., -0.063, 0.089);
        let end = bend + v3(0., -0.060, 0.009) * size;
        let shaft = melt(rod(root, bend, 0.016, 0.015 * size).dist(q),
            rod(bend, end, 0.015 * size, 0.012 * size).dist(q), 0.005);
        let glans = egg(q, end + v3(0., -0.005, 0.) * size, v3(0.015, 0.018, 0.015) * size);
        let lobe = |side: f32| egg(q, v3(0.011 * side, -0.100 - 0.003 * side, 0.059),
            v3(0.018, 0.032, 0.023));
        (shaft, glans, melt(lobe(-1.), lobe(1.), 0.005))
    }

    // Outer and inner labia follow the same arch as the central fold.
    fn folds(&self, x: f32, y: f32, z: f32) -> (f32, f32, f32) {
        let extent = ease(0.012, 0.042, z) * ease(-0.035, -0.065, y) * ease(-0.112, -0.091, y);
        let arch = bump(y, -0.073, 0.025);
        let outer = (0.005 + 0.009 * arch) * (1. + 0.09 * self.b.hips);
        let inner = 0.002 + 0.0035 * arch;
        (extent * bump(x, outer, 0.0075), extent * bump(x, inner, 0.0034),
            extent * bump(x, 0., 0.003))
    }

    pub(super) fn pelvic_tone(&self, p: Vec3) -> (f32, f32) {
        let y = p.y - self.at.hip.y;
        if p.z < 0.012 || p.x.abs() > 0.06 || !(-0.19..-0.025).contains(&y) {
            return (0., 0.);
        }
        if self.b.female {
            let (outer, inner, fold) = self.folds(p.x.abs(), y, p.z);
            (0.24 * outer + 0.60 * inner, 0.52 * fold + 0.11 * inner)
        } else {
            let (shaft, glans, sac) = self.male_forms(v3(p.x, y, p.z));
            let blend = ease(-0.035, -0.068, y) * ease(0.020, 0.046, p.z);
            let tip = ease(0.002, -0.002, glans - shaft) * ease(0.004, 0., glans);
            (blend * (0.18 * ease(0.006, 0., shaft) + 0.45 * tip),
                blend * 0.24 * ease(0.006, 0., sac))
        }
    }
    // The paint and the relief must follow the same landmarks as support changes.
    pub(super) fn chest_detail(&self, x: f32, y: f32) -> (f32, f32) {
        let (c, r) = self.bust;
        let dx = x - c.x - r * (0.07 + 0.06 * self.b.spacing);
        let dy = y - c.y + r * (0.04 + 0.15 * self.b.drape * self.b.hold.give());
        let radius = if self.b.female { 0.010 + 0.082 * r } else { 0.007 + 0.05*r };
        (dx.hypot(dy * 0.94), radius)
    }
    /// Fine anatomical relief in metres. Only fitted fabrics pick up a fraction
    /// of it. Sample the same landmarks as the underlying sculpture.
    pub fn relief(&self, p: Vec3) -> f32 {
        let y = p.y - self.at.hip.y;
        let x = p.x.abs();
        if p.z < 0.012 {
            return 0.0;
        }
        let (c, _) = self.bust;
        if (y - c.y).abs() < 0.07 && (x - c.x).abs() < 0.065 {
            let (d, radius) = self.chest_detail(x, y);
            let base = 0.0016 * bump(d, 0., radius * 1.16);
            let tip = 0.0031 * ease(radius * 0.43, radius * 0.11, d);
            return ease(0.055, 0.083, p.z) * (base + tip);
        }
        if self.b.female && x < 0.055 && (-0.14..0.02).contains(&y) {
            let (outer, inner, fold) = self.folds(x, y, p.z);
            let mound = 0.0035 * bump(x, 0., 0.030) * bump(y, -0.043, 0.023);
            return mound * ease(0.018, 0.052, p.z) + 0.005 * outer + 0.0026 * inner - 0.002 * fold;
        }
        0.0
    }
    fn surface(&self, p: Vec3, snug: f32) -> f32 {
        let q = v3(p.x.abs(), p.y, p.z);
        let y = q.y - self.at.hip.y;
        let mut o = if y > -0.25 { self.trunk(q, snug) } else { 1.0 };
        if y < 0.25 {
            let l = self.to_leg(q);
            let g = self.leg(l);
            // the crease between leg and belly is soft, the one under the bottom rounder
            let leg = melt(cut(g, l.y - 0.05, 0.06), self.rear(q, snug), 0.040 + snug);
            o = melt(o, leg, 0.035 + snug * 0.8);
            if q.y < 0.20 {
                o = melt(o, self.foot(q), 0.025);
            }
        }
        if y > 0.0 || q.x > 0.15 {
            let a = self.to_arm(q);
            let mut arm = self.arm(a);
            if -a.y > self.at.upper + self.at.fore - 0.06 {
                arm = melt(arm, self.hand(a), 0.012);
            }
            o = melt(o, arm, 0.042 + snug * 0.8);
        }
        if q.y > self.at.neck - 0.10 {
            o = melt(o, self.neck(q), 0.034);
            if q.y > self.at.neck {
                o = melt(o, self.head(q), 0.010);
            }
        }
        o
    }
    /// How much each bone holds a point. Depends only on the place, so cloth and skin always move alike.
    pub fn weights(&self, p: Vec3) -> ([u8; 4], [u8; 4]) {
        let mut w = [0f32; LOOSE];
        let left = p.x >= 0.0;
        let q = v3(p.x.abs(), p.y, p.z);
        let at = &self.at;
        let (arm, leg) = if left { (ARM_L, LEG_L) } else { (ARM_R, LEG_R) };
        let a = self.to_arm(q);
        let l = self.to_leg(q);
        // trunk
        let c = ease(at.chest - 0.13, at.chest + 0.05, p.y);
        let n = ease(at.neck - 0.045, at.neck + 0.030, p.y);
        let h = ease(at.neck + 0.020, at.head + 0.030, p.y + (q.z * 0.25));
        w[HIPS] = 1.0 - c;
        w[CHEST] = c * (1.0 - n);
        w[NECK] = c * n * (1.0 - h);
        w[HEAD] = c * n * h;
        // arm: the plane through the armpit, softly, so that chest and shoulder blade follow a little
        // Keep the front of the ribcage with the torso when drawing a bow.
        let chest = ease(0.026,0.065,q.z) * ease(at.shoulder.y+0.022,at.shoulder.y-0.022,q.y)
            * ease(at.shoulder.x+0.02,at.shoulder.x-0.031,q.x);
        let g = ease(-0.050, 0.055, self.armpit(q)) * (1.0 - n) * (1.0 - chest);
        if g > 0.0 {
            w.iter_mut().for_each(|v| *v *= 1.0 - g);
            let t = -a.y;
            let e = ease(at.upper - 0.050, at.upper + 0.050, t);
            let l = at.upper + at.fore;
            let hnd = ease(l - 0.030, l + 0.018, t);
            let f = t - l;
            let thumb = ease(0.028, 0.042, a.z) * ease(0.014, 0.040, f)
                * ease(0.006, -0.005, a.x) * ease(0.112, 0.092, f);
            let k = if self.b.female { 1.0 } else { 1.13 };
            let fing = ease(0.073 * k, 0.091 * k, f);
            let tip = ease(0.110 * k, 0.130 * k, f);
            w[arm] += g * (1.0 - e);
            w[arm + 1] += g * e * (1.0 - hnd);
            let hand = g * e * hnd;
            w[arm + 5] += hand * thumb;
            w[arm + 3] += hand * (1.0 - thumb) * fing * (1.0 - tip);
            w[arm + 4] += hand * (1.0 - thumb) * fing * tip;
            w[arm + 2] += hand * (1.0 - thumb) * (1.0 - fing);
        }
        // leg: from the crease in front up over the hip at the side
        let t = -l.y;
        let g = ease(-0.075, 0.085, t + 0.35 * (q.x - at.hip.x) - if p.z > 0.0 { 0.0 } else { p.z * 0.30 }) * ease(0.0, 0.03, q.x + (t - 0.09).max(0.0));
        // Keep the central pelvic surface on the pelvis through a long stride.
        let centre = ease(0.046, 0.022, q.x) * ease(0.017, 0.048, q.z)
            * ease(0.0, 0.045, t) * ease(0.23, 0.17, t);
        let g = g * (1. - centre);
        if g > 0.0 && p.y < at.hip.y + 0.2 && a.x < -0.075 - ease(0.1, 0.5, -a.y) * 0.05 {
            w.iter_mut().for_each(|v| *v *= 1.0 - g);
            let e = ease(at.thigh - 0.060, at.thigh + 0.055, t);
            let f = ease(at.thigh + at.shin - 0.035, at.thigh + at.shin + 0.025, t);
            w[leg] += g * (1.0 - e);
            w[leg + 1] += g * e * (1.0 - f);
            w[leg + 2] += g * e * f;
        }
        // Transfer weight only from its parent so the rest pose and limb blends are preserved.
        let y = q.y - at.hip.y;
        let split = ease(0.0, 0.035, q.x);
        if self.b.female && q.z > 0.055 && y > 0.14 {
            let (m, r) = self.bust;
            let t = (q.x - m.x).hypot(y - m.y) / r;
            let k = split * ease(1.38, 0.25, t) * ease(0.055, m.z + r * 0.72, q.z);
            let weight = w[CHEST] * k;
            w[if left { BUST_L } else { BUST_R }] = weight;
            w[CHEST] -= weight;
        } else if q.z < -0.045 && y < 0.14 {
            let (m, r) = self.seat;
            let t = (q.x - m.x).hypot(y - m.y) / r;
            let k = split * ease(1.32, 0.22, t) * ease(-0.045, m.z - r * 0.72, q.z);
            let weight = w[HIPS] * k;
            w[if left { SEAT_L } else { SEAT_R }] = weight;
            w[HIPS] -= weight;
        }
        pack_weights(&w)
    }
}
/// The four strongest, as bytes that add up to 255.
pub fn pack_weights(w: &[f32]) -> ([u8; 4], [u8; 4]) {
    let mut best = [(0f32, 0usize); 4];
    for (i, &v) in w.iter().enumerate() {
        if v > best[3].0 {
            best[3] = (v, i);
            best.sort_by(|a, b| b.0.total_cmp(&a.0));
        }
    }
    let sum: f32 = best.iter().map(|b| b.0).sum::<f32>().max(1e-6);
    let mut o = best.map(|b| (b.0 / sum * 255.0).round() as i32);
    o[0] += 255 - o.iter().sum::<i32>();
    (best.map(|b| b.1 as u8), o.map(|v| v as u8))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rear_fold_tracks_the_seat_and_leaves_clothing_unchanged() {
        for race in RACES {
            for female in [false, true] {
                for seat in [0., 0.5, 1.] {
                    let b = Body::new(Build { race, female, seat, ..Default::default() });
                    let (c, r) = b.seat;
                    let y = b.at.hip.y + c.y - 0.46 * r;
                    let surface = |covered| {
                        let (mut lo, mut hi) = (-0.24, 0.);
                        for _ in 0..18 {
                            let z = (lo + hi) * 0.5;
                            if b.skin_layer(v3(0., y, z), 0., covered) > 0. { lo = z; } else { hi = z; }
                        }
                        v3(0., y, hi)
                    };
                    let p = surface(false);
                    let cloth = surface(true);
                    assert!(p.z > cloth.z + 0.004 && p.z < -0.008, "{race:?} {female} {seat} {p:?} {cloth:?}");
                    assert!(b.skin(p, 0.).abs() < 0.0001);
                    assert_eq!(b.skin_layer(p, 0., true), b.surface(p, 0.));
                    assert_eq!(b.skin(p, 0.02), b.surface(p, 0.02));
                    assert!(b.rear_detail(p).1 > b.rear_detail(p + v3(0.01, 0., 0.)).1);
                }
            }
        }
    }

    #[test]
    fn uncovered_detail_and_colour_follow_the_same_surface() {
        for race in RACES {
            for genital_size in [0., 1.] {
                let b = Body::new(Build { race, female: true, genital_size, ..Default::default() });
                let tone = |x| b.pelvic_tone(v3(x, b.at.hip.y - 0.073, 0.06));
                assert!(tone(0.0055).0 > tone(0.014).0 && tone(0.014).0 > tone(0.04).0);
                assert!(tone(0.).1 > tone(0.0055).1);
                assert_eq!(tone(-0.0055), tone(0.0055));
                let b = Body::new(Build { race, female: false, genital_size, ..Default::default() });
                let p = v3(0., b.at.hip.y-0.090, 0.093);
                assert!(b.skin(p, 0.) < 0.);
                assert!(b.skin_layer(p, 0., true) > b.skin(p, 0.));
                assert!(b.pelvic_tone(p).0 > 0.);
                assert!(b.male_forms(v3(0.011,-0.103,0.059)).2 < 0.);
            }
        }
    }

    #[test]
    fn pelvic_centre_does_not_split_between_the_legs() {
        for female in [false, true] {
            let b = Body::new(Build { female, ..Default::default() });
            for x in [-0.015, 0., 0.015] {
                let (bones, weights) = b.weights(v3(x, b.at.hip.y - 0.11, 0.068));
                assert_eq!((bones[0] as usize, weights[0]), (HIPS, 255));
            }
        }
    }

    #[test]
    fn navel_is_recessed_and_chest_relief_tracks_the_body() {
        for female in [false, true] {
            for waist in [0., 0.5, 1.] {
                let b = Body::new(Build { female, waist, ribcage: 1. - waist, ..Default::default() });
                let y = b.navel();
                let z = b.trunk.at(y)[1];
                let p = v3(0., b.at.hip.y + y, z);
                assert!(b.skin(p, 0.) > b.skin(p + v3(0.012, 0., 0.), 0.) + 0.003);
                let (c, r) = b.chest();
                let p = v3(c.x + r * 0.1, b.at.hip.y + c.y - r * (0.04 + 0.075 * b.b.hold.give()), 0.11);
                assert!(b.relief(p) > 0.003);
                assert_eq!(b.relief(v3(p.x, p.y, -p.z)), 0.);
            }
        }
    }

    #[test]
    fn five_widths_work_for_both_bodies() {
        for female in [false, true] {
            let build = Build { female, ..Default::default() };
            let base = Body::new(build);
            for i in 0..5 {
                let mut b = build;
                *[&mut b.ribcage, &mut b.waist, &mut b.hips, &mut b.thigh_width, &mut b.calf_width][i] = 1.;
                let wide = Body::new(b);
                let widths = |body: &Body| [
                    body.trunk.at(0.40)[0], body.trunk.at(0.206)[0], body.trunk.at(0.03)[0],
                    body.leg.at(0.18)[0], body.leg.at(body.at.thigh + 0.135)[0],
                ];
                assert!(widths(&wide)[i] > widths(&base)[i] + 0.005);
                assert_eq!(base.chest().1, wide.chest().1);
                assert!((base.leg.at(base.at.thigh)[0] - wide.leg.at(wide.at.thigh)[0]).abs() < 0.00001);
            }
        }
    }

    #[test]
    fn four_fingers_follow_the_tip_joints() {
        for female in [true,false] {
            let b = Body::new(Build { female, ..Default::default() });
            let (sin,cos) = ARM_OUT.sin_cos();
            let scale = if female { 1.0 } else { 1.13 };
            for z in [0.0265,0.0088,-0.0088,-0.0255] {
                let t = b.at.upper+b.at.fore+0.14*scale;
                let p = b.at.shoulder+v3(sin*t,-cos*t,z*scale);
                for (side,bone) in [(1.0,TIP_L),(-1.0,TIP_R)] {
                    let (ids,w) = b.weights(v3(p.x*side,p.y,p.z));
                    assert_eq!(ids[0],bone as u8);
                    assert!(w[0]>200);
                }
            }
        }
    }
    /// Everybody's face at its utmost: the size and height of the nose, the height of the mouth and the length of the chin.
    pub(crate) fn faces() -> impl Iterator<Item = Build> {
        let races = [Race::Human, Race::Elf, Race::Orc, Race::Goblin, Race::Demon, Race::Beast, Race::Dwarf];
        races.into_iter().flat_map(|race| (0..32).map(move |i| {
            let at = |k: u32| (i >> k & 1) as f32;
            Build { race, female: i & 1 == 0, nose: at(1), nose_y: at(2), mouth_y: at(3), chin: at(4), ..Default::default() }
        }))
    }
    #[test]
    fn every_nose_grows_out_of_the_face_and_stays_above_the_mouth() {
        for build in faces() {
            let (nose, mouth) = build.nose_and_mouth();
            assert!(nose > mouth + 0.007, "{build:?}");
            let b = Body::new(build);
            for i in 0..=24 {
                let y = lerp(-0.012, nose - 0.002, i as f32 / 24.0);
                for x in [0.0, 0.002, 0.004] {
                    // from inside and outwards there is one way out, and nothing beyond it
                    let out: Vec<bool> = (0..90).map(|j| b.face(b.skull + v3(x, y, 0.040 + j as f32 * 0.001) * b.big) > 0.0).collect();
                    assert!(!out[0] && out[89] && out.windows(2).filter(|w| w[0] != w[1]).count() == 1, "{build:?} is open at {x} {y}");
                }
            }
        }
    }
    #[test]
    fn a_nose_goes_up_and_down_without_growing() {
        for female in [true, false] {
            let front = |nose, nose_y| {
                let b = Body::new(Build { female, nose, nose_y, ..Default::default() });
                let out = |y: f32| (0..130).map(|j| 0.050 + j as f32 * 0.0005).find(|z| b.face(b.skull + v3(0., y, *z) * b.big) > 0.0).unwrap();
                (0..60).map(|i| -0.070 + i as f32 * 0.001).map(|y| (y, out(y))).filter(|p| p.0 < -0.020).fold((0.0, 0.0), |a, p| if p.1 > a.1 { p } else { a })
            };
            let (low, usual, high) = (front(0.4, 0.0), front(0.4, 0.5), front(0.4, 1.0));
            assert!(low.0 < usual.0 - 0.003 && high.0 > usual.0 + 0.003, "{low:?} {usual:?} {high:?}");
            assert!((low.1 - high.1).abs() < 0.0015, "{low:?} {high:?}");
            assert!(front(1.0, 0.5).1 > front(0.0, 0.5).1 + 0.003);
        }
    }
    #[test]
    fn a_belly_has_muscles_that_stand_out_and_a_navel_that_goes_in() {
        let out = |b: &Body, x: f32, y: f32| (0..400).map(|i| 0.03 + i as f32 * 0.0005).find(|z| b.skin(v3(x, b.at.hip.y + y, *z), 0.0) > 0.0).unwrap();
        for female in [true, false] {
            let body = |muscle| Body::new(Build { female, muscle, ..Default::default() });
            let k = if female { 1.0 } else { 1.07 };
            // from the seam between two cushions up on to one of them
            let rise = |b: &Body| out(b, 0.022, 0.224 * k) - (out(b, 0.0, 0.224 * k) + out(b, 0.022, 0.1945 * k)) * 0.5;
            let (weak, strong) = (body(0.0), body(1.0));
            assert!(rise(&strong) > rise(&weak) + if female { 0.0025 } else { 0.0045 }, "{female}: {} and {}", rise(&weak), rise(&strong));
            for b in [weak, strong] {
                let y = b.navel();
                assert!(out(&b, 0.0, y) < out(&b, 0.016, y) - 0.004, "{female}: nothing goes in at the navel");
            }
        }
    }
    #[test]
    fn soft_weights_and_support_follow_the_shape() {
        let shape = |bust, drape, hold| Body::new(Build { bust, drape, hold, ..Build::default() });
        let drop = |size, hold| shape(size, 0., hold).chest().0.y - shape(size, 1., hold).chest().0.y;
        assert!(drop(0.9, Hold::Free) > drop(0.2, Hold::Free));
        assert!(drop(0.9, Hold::Free) > drop(0.9, Hold::Band));
        let b = shape(0.6, 0.5, Hold::Held);
        for ((m, r), bone, dir) in [(b.chest(), BUST_L, 1.), (b.rump(), SEAT_L, -1.)] {
            for sign in [-1., 1.] {
                let (ids, weights) = b.weights(v3(m.x * sign, b.at.hip.y + m.y, m.z + dir * r));
                assert!(ids.contains(&((bone + usize::from(sign < 0.)) as u8)));
                assert_eq!(weights.iter().map(|&v| v as u16).sum::<u16>(), 255);
            }
        }
    }
    /// The sculptor skips what looks far away, so a formula must never jump.
    #[test]
    fn the_formula_is_smooth() {
        for female in [true, false] {
            let b = Body::new(Build { female, ..Default::default() });
            let mut r = Rng::new(3);
            let mut bad = 0;
            for _ in 0..400_000 {
                let p = v3(r.range(-0.3, 0.3), r.range(0.8, 1.6), r.range(-0.2, 0.25));
                let d = v3(r.range(-1., 1.), r.range(-1., 1.), r.range(-1., 1.)).norm() * 0.004;
                for snug in [0.0, 0.06] {
                    let (f, g) = (b.skin(p, snug), b.skin(p + d, snug));
                    if (f - g).abs() > 0.004 * 3.0 && f.abs() < 0.05 {
                        bad += 1;
                        if bad < 12 {
                            eprintln!("{female} {snug} {p:?} {f} {g}");
                        }
                    }
                }
            }
            assert!(bad < 4, "{bad} jumps");
        }
    }
}
