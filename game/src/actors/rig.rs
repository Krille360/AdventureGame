//! The bones of a figure. Everyone shares them, which is why everyone can share movements.

use ink::*;

pub const HIPS: usize = 0;
pub const CHEST: usize = 1;
pub const NECK: usize = 2;
pub const HEAD: usize = 3;
pub const ARM_L: usize = 4;
pub const FORE_L: usize = 5;
pub const HAND_L: usize = 6;
pub const FING_L: usize = 7;
pub const TIP_L: usize = 8;
pub const THUMB_L: usize = 9;
pub const ARM_R: usize = 10;
pub const FORE_R: usize = 11;
pub const HAND_R: usize = 12;
pub const FING_R: usize = 13;
pub const TIP_R: usize = 14;
pub const THUMB_R: usize = 15;
pub const LEG_L: usize = 16;
pub const SHIN_L: usize = 17;
pub const FOOT_L: usize = 18;
pub const LEG_R: usize = 19;
pub const SHIN_R: usize = 20;
pub const FOOT_R: usize = 21;
pub const WEAPON: usize = 22;
// Translating children share their parent's bind pose. Keep animation indices stable.
pub const BUST_L: usize = 23;
pub const BUST_R: usize = 24;
pub const SEAT_L: usize = 25;
pub const SEAT_R: usize = 26;
/// Chains of bones for hair and tails start here.
pub const LOOSE: usize = 27;
pub const BONES: usize = 48;

pub const PARENT: [usize; LOOSE] =
    [usize::MAX, HIPS, CHEST, NECK, CHEST, ARM_L, FORE_L, HAND_L, FING_L, HAND_L, CHEST, ARM_R, FORE_R, HAND_R, FING_R, HAND_R, HIPS, LEG_L, SHIN_L, HIPS, LEG_R, SHIN_R, HAND_R, CHEST, CHEST, HIPS, HIPS];

/// How far the arms and legs are held out while the figure is sculpted.
pub const ARM_OUT: f32 = 0.62;
pub const LEG_OUT: f32 = 0.045;

/// The measurements of one figure, in metres.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub hip: Vec3,
    pub chest: f32,
    pub neck: f32,
    pub head: f32,
    pub shoulder: Vec3,
    pub upper: f32,
    pub fore: f32,
    pub thigh: f32,
    pub shin: f32,
}
#[derive(Clone)]
pub struct Rig {
    pub at: Frame,
    /// Where each bone sits in its parent when nothing is turned.
    pub rest: [Vec3; LOOSE],
    /// From the sculpture to each bone.
    pub inv: [Mat4; LOOSE],
}
impl Rig {
    pub fn new(at: Frame) -> Rig {
        let mut rest = [Vec3::ZERO; LOOSE];
        rest[HIPS] = v3(0.0, at.hip.y, 0.0);
        rest[CHEST] = v3(0.0, at.chest - at.hip.y, 0.0);
        rest[NECK] = v3(0.0, at.neck - at.chest, -0.012);
        rest[HEAD] = v3(0.0, at.head - at.neck, 0.0);
        for (s, arm, leg) in [(1.0, ARM_L, LEG_L), (-1.0, ARM_R, LEG_R)] {
            rest[arm] = v3(s * at.shoulder.x, at.shoulder.y - at.chest, at.shoulder.z);
            rest[arm + 1] = v3(0.0, -at.upper, 0.0);
            rest[arm + 2] = v3(0.0, -at.fore, 0.0);
            rest[arm + 3] = v3(0.0, -0.084 * (at.fore / 0.255), 0.0);
            rest[arm + 4] = v3(0.0, -0.040, 0.0);
            rest[arm + 5] = v3(-s * 0.004, -0.024, 0.024);
            rest[leg] = v3(s * at.hip.x, 0.0, 0.0);
            rest[leg + 1] = v3(0.0, -at.thigh, 0.0);
            rest[leg + 2] = v3(0.0, -at.shin, 0.0);
        }
        rest[WEAPON] = v3(0.014, -0.082, 0.0);
        let mut rig = Rig { at, rest, inv: [Mat4::ID; LOOSE] };
        let mut pose = [Quat::ID; LOOSE];
        for (s, arm, leg) in [(1.0, ARM_L, LEG_L), (-1.0, ARM_R, LEG_R)] {
            pose[arm] = Quat::axis(v3(0., 0., 1.), s * ARM_OUT);
            pose[leg] = Quat::axis(v3(0., 0., 1.), s * LEG_OUT);
            pose[leg + 2] = Quat::axis(v3(0., 0., 1.), -s * LEG_OUT);
        }
        rig.inv = rig.solve(&pose, Vec3::ZERO, Mat4::ID).map(|m| m.inv_rigid());
        rig
    }
    /// Places of all bones for a pose. `shift` moves the hips.
    pub fn solve(&self, pose: &[Quat; LOOSE], shift: Vec3, root: Mat4) -> [Mat4; LOOSE] {
        let mut m = [Mat4::ID; LOOSE];
        for i in 0..LOOSE {
            let t = self.rest[i] + if i == HIPS { shift } else { Vec3::ZERO };
            let l = Mat4::trs(t, pose[i], Vec3::ONE);
            m[i] = if i == HIPS { root * l } else { m[PARENT[i]] * l };
        }
        m
    }
}
