//! The key poses of every movement.
use super::anim::{Clip, Ease::*, Key};
use super::rig::*;

pub static SLASH1: Clip = Clip {
    dur: 0.44, hit: 0.15, trail: [0.09, 0.26], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.09, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.05, -0.75, 0.]), (ARM_R, [0.1, -0.7, -1.35]), (FORE_R, [-0.5, 0., 0.]), (WEAPON, [2.7, 0., 0.]), (ARM_L, [-0.5, 0., 0.5]), (HIPS, [0., -0.3, 0.]), (LEG_R, [0.35, 0., 0.]), (LEG_L, [-0.3, 0., 0.])] },
        Key { t: 0.21, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [0.12, 0.75, 0.]), (ARM_R, [-0.15, 2.2, -1.4]), (FORE_R, [-0.15, 0., 0.]), (WEAPON, [2.95, 0., 0.]), (ARM_L, [0.5, 0., 0.7]), (HIPS, [0.05, 0.3, 0.]), (LEG_R, [-0.35, 0., 0.]), (LEG_L, [0.45, 0., 0.]), (SHIN_L, [0.2, 0., 0.])] },
        Key { t: 0.44, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.08, 0.5, 0.]), (ARM_R, [-0.2, 1.7, -1.1]), (WEAPON, [2.6, 0., 0.])] },
    ],
};
pub static SLASH2: Clip = Clip {
    dur: 0.42, hit: 0.13, trail: [0.07, 0.24], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-0.15, 2., -1.3]), (CHEST, [0.05, 0.6, 0.])] },
        Key { t: 0.07, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.05, 0.85, 0.]), (ARM_R, [-0.3, 2.5, -1.2]), (FORE_R, [-0.6, 0., 0.]), (WEAPON, [2.7, 0., 0.]), (LEG_L, [0.3, 0., 0.]), (LEG_R, [-0.3, 0., 0.])] },
        Key { t: 0.19, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [0.05, -0.7, 0.]), (ARM_R, [0.05, -0.5, -1.6]), (FORE_R, [-0.1, 0., 0.]), (WEAPON, [2.95, 0., 0.]), (ARM_L, [-0.7, 0., 0.35]), (HIPS, [0., -0.25, 0.]), (LEG_L, [-0.45, 0., 0.]), (LEG_R, [0.45, 0., 0.])] },
        Key { t: 0.42, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.05, -0.4, 0.]), (ARM_R, [0., -0.2, -1.2]), (WEAPON, [2.5, 0., 0.])] },
    ],
};
pub static SLASH3: Clip = Clip {
    dur: 0.66, hit: 0.27, trail: [0.2, 0.42], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.19, ease: Smooth, drop: 0.22, set: true, pose: &[(CHEST, [-0.32, -0.3, 0.]), (ARM_R, [-2.75, 0., -0.2]), (FORE_R, [-0.7, 0., 0.]), (WEAPON, [2.3, 0., 0.]), (ARM_L, [-2.4, 0., 0.35]), (FORE_L, [-0.8, 0., 0.]), (LEG_L, [-0.7, 0., 0.]), (SHIN_L, [1., 0., 0.]), (LEG_R, [0.25, 0., 0.])] },
        Key { t: 0.31, ease: Snap, drop: -0.2, set: true, pose: &[(CHEST, [0.6, 0.2, 0.]), (ARM_R, [-0.75, 0.1, -0.05]), (FORE_R, [-0.1, 0., 0.]), (WEAPON, [2.7, 0., 0.]), (ARM_L, [-0.8, 0., 0.1]), (FORE_L, [-0.4, 0., 0.]), (LEG_L, [-0.85, 0., 0.]), (SHIN_L, [0.95, 0., 0.]), (LEG_R, [0.65, 0., 0.]), (SHIN_R, [0.5, 0., 0.])] },
        Key { t: 0.46, ease: Smooth, drop: -0.18, set: true, pose: &[(CHEST, [0.55, 0.15, 0.]), (ARM_R, [-0.7, 0.1, 0.]), (WEAPON, [2.65, 0., 0.]), (LEG_L, [-0.8, 0., 0.]), (SHIN_L, [0.9, 0., 0.]), (LEG_R, [0.6, 0., 0.])] },
        Key { t: 0.66, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static LUNGE: Clip = Clip {
    dur: 0.5, hit: 0.1, trail: [0., 0.3], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.07, ease: Smooth, drop: -0.2, set: true, pose: &[(CHEST, [0.4, -0.9, 0.]), (ARM_R, [0.7, -0.4, -0.4]), (FORE_R, [-1.2, 0., 0.]), (WEAPON, [2.2, 0., 0.])] },
        Key { t: 0.17, ease: Snap, drop: -0.28, set: true, pose: &[(CHEST, [0.35, 0.8, 0.]), (ARM_R, [-1.5, 0.1, 0.]), (FORE_R, [0., 0., 0.]), (WEAPON, [3.1, 0., 0.]), (ARM_L, [0.8, 0., 0.5]), (LEG_L, [-1.1, 0., 0.]), (SHIN_L, [0.7, 0., 0.]), (LEG_R, [0.95, 0., 0.])] },
        Key { t: 0.36, ease: Smooth, drop: -0.25, set: true, pose: &[(CHEST, [0.3, 0.7, 0.]), (ARM_R, [-1.5, 0.1, 0.]), (WEAPON, [3.1, 0., 0.]), (LEG_L, [-1., 0., 0.]), (SHIN_L, [0.7, 0., 0.]), (LEG_R, [0.9, 0., 0.])] },
        Key { t: 0.5, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static SPIN: Clip = Clip {
    dur: 0.95, hit: -1., trail: [0.08, 0.88], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0.08, 0.85, 3.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.1, ease: Smooth, drop: -0.12, set: true, pose: &[(CHEST, [0.15, -0.4, 0.]), (ARM_R, [0., 0.4, -1.5]), (WEAPON, [3., 0., 0.]), (ARM_L, [0., 0., 1.3]), (LEG_L, [-0.4, 0., 0.15]), (SHIN_L, [0.5, 0., 0.]), (LEG_R, [0.35, 0., -0.15])] },
        Key { t: 0.82, ease: Smooth, drop: -0.12, set: true, pose: &[(CHEST, [0.15, -0.2, 0.]), (ARM_R, [0., 0.5, -1.5]), (WEAPON, [3., 0., 0.]), (ARM_L, [0., 0., 1.3]), (LEG_L, [-0.4, 0., 0.15]), (SHIN_L, [0.5, 0., 0.]), (LEG_R, [0.35, 0., -0.15])] },
        Key { t: 0.95, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static PARRY: Clip = Clip {
    dur: 0.5, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.05, ease: Snap, drop: -0.08, set: true, pose: &[(CHEST, [-0.05, 0.35, 0.]), (ARM_R, [-1.55, 0.75, -0.2]), (FORE_R, [-0.9, 0., 0.]), (WEAPON, [1.3, 0., 1.1]), (ARM_L, [-1.1, -0.3, 0.2]), (FORE_L, [-1.1, 0., 0.]), (LEG_L, [-0.35, 0., 0.]), (LEG_R, [0.35, 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: -0.08, set: true, pose: &[(CHEST, [-0.05, 0.35, 0.]), (ARM_R, [-1.5, 0.7, -0.2]), (FORE_R, [-0.9, 0., 0.]), (WEAPON, [1.3, 0., 1.1]), (ARM_L, [-1.1, -0.3, 0.2]), (FORE_L, [-1.1, 0., 0.]), (LEG_L, [-0.35, 0., 0.]), (LEG_R, [0.35, 0., 0.])] },
        Key { t: 0.5, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static SKYFALL: Clip = Clip {
    dur: 1.25, hit: 0.74, trail: [0.55, 0.95], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: -0.3, set: true, pose: &[(LEG_L, [-0.7, 0., 0.]), (SHIN_L, [1.2, 0., 0.]), (LEG_R, [-0.4, 0., 0.]), (SHIN_R, [1.1, 0., 0.]), (CHEST, [0.4, 0., 0.])] },
        Key { t: 0.18, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [-0.45, 0., 0.]), (ARM_R, [-2.9, 0., 0.1]), (FORE_R, [-0.5, 0., 0.]), (WEAPON, [2.6, 0., 0.]), (ARM_L, [-2.9, 0., -0.1]), (FORE_L, [-0.5, 0., 0.]), (LEG_L, [-0.9, 0., 0.]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [0.3, 0., 0.]), (SHIN_R, [0.8, 0., 0.])] },
        Key { t: 0.62, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [-0.55, 0., 0.]), (ARM_R, [-3.1, 0., 0.1]), (FORE_R, [-0.6, 0., 0.]), (WEAPON, [2.5, 0., 0.]), (ARM_L, [-3.1, 0., -0.1]), (LEG_L, [-1.1, 0., 0.]), (SHIN_L, [1.6, 0., 0.]), (SHIN_R, [1., 0., 0.])] },
        Key { t: 0.75, ease: Snap, drop: -0.38, set: true, pose: &[(CHEST, [0.75, 0., 0.]), (ARM_R, [-0.8, 0.1, 0.]), (FORE_R, [0., 0., 0.]), (WEAPON, [2.8, 0., 0.]), (ARM_L, [-0.8, 0., 0.]), (LEG_L, [-1.25, 0., 0.]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [0.7, 0., 0.]), (SHIN_R, [1.1, 0., 0.])] },
        Key { t: 1.02, ease: Smooth, drop: -0.36, set: true, pose: &[(CHEST, [0.7, 0., 0.]), (ARM_R, [-0.8, 0.1, 0.]), (WEAPON, [2.8, 0., 0.]), (LEG_L, [-1.2, 0., 0.]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [0.7, 0., 0.]), (SHIN_R, [1.1, 0., 0.])] },
        Key { t: 1.25, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static HEAVY1: Clip = Clip {
    dur: 0.95, hit: 0.46, trail: [0.36, 0.6], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.34, ease: Pull, drop: -0.05, set: true, pose: &[(CHEST, [-0.1, -1., 0.]), (ARM_R, [0.2, -0.9, -1.2]), (FORE_R, [-0.8, 0., 0.]), (WEAPON, [2.5, 0., 0.]), (ARM_L, [-1.1, 0., 0.2]), (FORE_L, [-1.2, 0., 0.]), (LEG_R, [0.45, 0., 0.]), (LEG_L, [-0.35, 0., 0.])] },
        // the arm with the shield swings back to balance it, and out of the way of the hammer
        Key { t: 0.52, ease: Snap, drop: -0.12, set: true, pose: &[(CHEST, [0.3, 0.9, 0.]), (ARM_R, [-0.1, 2.3, -1.25]), (FORE_R, [-0.1, 0., 0.]), (WEAPON, [2.9, 0., 0.]), (ARM_L, [0.6, 0., 0.6]), (FORE_L, [-0.35, 0., 0.]), (LEG_R, [-0.5, 0., 0.]), (LEG_L, [0.4, 0., 0.])] },
        Key { t: 0.72, ease: Smooth, drop: -0.1, set: true, pose: &[(CHEST, [0.25, 0.9, 0.]), (ARM_R, [-0.1, 2.2, -1.1]), (WEAPON, [2.8, 0., 0.]), (ARM_L, [0.6, 0., 0.6]), (FORE_L, [-0.35, 0., 0.])] },
        Key { t: 0.95, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static HEAVY2: Clip = Clip {
    dur: 1.1, hit: 0.58, trail: [0.48, 0.72], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0.7, 0.])] },
        Key { t: 0.44, ease: Pull, drop: 0.12, set: true, pose: &[(CHEST, [-0.45, -0.1, 0.]), (ARM_R, [-3., 0., -0.1]), (FORE_R, [-0.6, 0., 0.]), (WEAPON, [2.2, 0., 0.]), (ARM_L, [-1.5, 0., 0.4]), (FORE_L, [-1., 0., 0.]), (LEG_L, [-0.6, 0., 0.]), (SHIN_L, [0.8, 0., 0.])] },
        Key { t: 0.61, ease: Snap, drop: -0.3, set: true, pose: &[(CHEST, [0.75, 0.1, 0.]), (ARM_R, [-0.75, 0.1, 0.]), (FORE_R, [-0.05, 0., 0.]), (WEAPON, [2.75, 0., 0.]), (ARM_L, [-0.7, 0., 0.5]), (FORE_L, [-1., 0., 0.]), (LEG_L, [-1., 0., 0.]), (SHIN_L, [1.1, 0., 0.]), (LEG_R, [0.6, 0., 0.]), (SHIN_R, [0.8, 0., 0.])] },
        Key { t: 0.84, ease: Smooth, drop: -0.28, set: true, pose: &[(CHEST, [0.7, 0.1, 0.]), (ARM_R, [-0.75, 0.1, 0.]), (WEAPON, [2.7, 0., 0.]), (LEG_L, [-1., 0., 0.]), (SHIN_L, [1.1, 0., 0.]), (LEG_R, [0.6, 0., 0.]), (SHIN_R, [0.8, 0., 0.])] },
        Key { t: 1.1, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static BASH: Clip = Clip {
    dur: 0.6, hit: 0.2, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.13, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.1, -0.5, 0.]), (ARM_L, [-0.4, 0., 0.3]), (FORE_L, [-1.7, 0., 0.])] },
        Key { t: 0.22, ease: Snap, drop: -0.12, set: true, pose: &[(CHEST, [0.25, 0.9, 0.]), (ARM_L, [-1.6, 0., -0.1]), (FORE_L, [-0.5, 0., 0.]), (HIPS, [0., 0.3, 0.]), (LEG_L, [-0.7, 0., 0.]), (SHIN_L, [0.5, 0., 0.]), (LEG_R, [0.6, 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0.8, 0.]), (ARM_L, [-1.5, 0., -0.1]), (FORE_L, [-0.6, 0., 0.])] },
        Key { t: 0.6, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static CHARGE: Clip = Clip {
    dur: 0.8, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.08, ease: Snap, drop: -0.15, set: true, pose: &[(CHEST, [0.5, 0.5, 0.]), (ARM_L, [-1.5, 0., 0.]), (FORE_L, [-0.9, 0., 0.]), (ARM_R, [0.8, 0., -0.4])] },
        Key { t: 0.68, ease: Smooth, drop: -0.15, set: true, pose: &[(CHEST, [0.5, 0.5, 0.]), (ARM_L, [-1.5, 0., 0.]), (FORE_L, [-0.9, 0., 0.]), (ARM_R, [0.8, 0., -0.4])] },
        Key { t: 0.8, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static ROAR: Clip = Clip {
    dur: 1.1, hit: 0.35, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.25, ease: Pull, drop: -0.18, set: true, pose: &[(CHEST, [0.45, 0., 0.]), (HEAD, [0.35, 0., 0.]), (ARM_R, [-0.4, 0., -0.2]), (ARM_L, [-0.4, 0., 0.2])] },
        Key { t: 0.42, ease: Snap, drop: 0.02, set: true, pose: &[(CHEST, [-0.38, 0., 0.]), (HEAD, [-0.5, 0., 0.]), (ARM_R, [-0.1, 0., -1.35]), (FORE_R, [-0.9, 0., 0.]), (ARM_L, [-0.1, 0., 1.35]), (FORE_L, [-0.9, 0., 0.]), (LEG_L, [0., 0., 0.25]), (LEG_R, [0., 0., -0.25])] },
        Key { t: 0.9, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [-0.34, 0., 0.]), (HEAD, [-0.45, 0., 0.]), (ARM_R, [-0.1, 0., -1.3]), (FORE_R, [-0.9, 0., 0.]), (ARM_L, [-0.1, 0., 1.3]), (FORE_L, [-0.9, 0., 0.]), (LEG_L, [0., 0., 0.25]), (LEG_R, [0., 0., -0.25])] },
        Key { t: 1.1, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static DRAW: Clip = Clip {
    dur: 9., hit: -1., trail: [0., 0.], hold: true, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.12, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [0., -1.15, 0.]), (HEAD, [0., 1., 0.]), (ARM_L, [-0.05, 0., 1.5]), (FORE_L, [0., 0., 0.]), (WEAPON, [1.57, 0., -1.57]), (ARM_R, [-0.2, 0.9, -1.45]), (FORE_R, [-1.3, 0., 0.]), (LEG_L, [-0.25, 0., 0.1]), (LEG_R, [0.3, 0., -0.1])] },
        Key { t: 0.55, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0., -1.3, 0.]), (HEAD, [0., 1.15, 0.]), (ARM_L, [-0.05, 0., 1.52]), (WEAPON, [1.57, 0., -1.57]), (ARM_R, [0., -0.1, -1.5]), (FORE_R, [-2.3, 0., 0.]), (LEG_L, [-0.25, 0., 0.1]), (LEG_R, [0.35, 0., -0.1])] },
    ],
};
pub static LOOSE: Clip = Clip {
    dur: 0.4, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0., -1.3, 0.]), (HEAD, [0., 1.15, 0.]), (ARM_L, [-0.05, 0., 1.52]), (WEAPON, [1.57, 0., -1.57]), (ARM_R, [0., -0.1, -1.5]), (FORE_R, [-2.3, 0., 0.])] },
        Key { t: 0.08, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [-0.06, -1.45, 0.]), (HEAD, [0., 1.25, 0.]), (ARM_L, [-0.05, 0., 1.6]), (WEAPON, [1.75, 0., -1.57]), (ARM_R, [0.1, -0.7, -1.4]), (FORE_R, [-1.3, 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static BOLT1: Clip = Clip {
    dur: 0.4, hit: 0.12, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.08, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0., -0.5, 0.]), (ARM_R, [-1.2, 0., -0.5]), (FORE_R, [-1.4, 0., 0.]), (WEAPON, [2.1, 0., 0.])] },
        Key { t: 0.15, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [0.12, 0.35, 0.]), (ARM_R, [-1.6, 0., 0.]), (FORE_R, [-0.1, 0., 0.]), (WEAPON, [2.5, 0., 0.]), (ARM_L, [0.4, 0., 0.5]), (LEG_L, [-0.3, 0., 0.]), (LEG_R, [0.3, 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static BOLT2: Clip = Clip {
    dur: 0.4, hit: 0.12, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.08, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0., 0.5, 0.]), (ARM_L, [-1.1, 0., 0.4]), (FORE_L, [-1.6, 0., 0.])] },
        Key { t: 0.15, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [0.1, -0.45, 0.]), (ARM_L, [-1.65, 0., 0.]), (FORE_L, [0., 0., 0.]), (LEG_R, [-0.3, 0., 0.]), (LEG_L, [0.3, 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static RAISE: Clip = Clip {
    dur: 0.9, hit: 0.42, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.3, ease: Smooth, drop: 0.08, set: true, pose: &[(CHEST, [-0.25, 0., 0.]), (HEAD, [-0.3, 0., 0.]), (ARM_R, [-2.7, 0., -0.15]), (FORE_R, [-0.2, 0., 0.]), (WEAPON, [2.9, 0., 0.]), (ARM_L, [-1., 0., 0.9]), (FORE_L, [-0.6, 0., 0.])] },
        Key { t: 0.46, ease: Snap, drop: -0.06, set: true, pose: &[(CHEST, [0.3, 0., 0.]), (ARM_R, [-1.5, 0., -0.1]), (FORE_R, [0., 0., 0.]), (WEAPON, [2.2, 0., 0.]), (ARM_L, [-1.4, 0., 0.5])] },
        Key { t: 0.7, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.25, 0., 0.]), (ARM_R, [-1.5, 0., -0.1]), (WEAPON, [2.2, 0., 0.]), (ARM_L, [-1.3, 0., 0.5])] },
        Key { t: 0.9, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static SLAM: Clip = Clip {
    dur: 0.85, hit: 0.36, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.24, ease: Smooth, drop: 0.16, set: true, pose: &[(CHEST, [-0.2, 0., 0.]), (ARM_R, [-2.5, 0., 0.15]), (FORE_R, [-0.7, 0., 0.]), (WEAPON, [3., 0., 0.]), (ARM_L, [-2.3, 0., -0.15]), (FORE_L, [-0.7, 0., 0.])] },
        Key { t: 0.37, ease: Snap, drop: -0.22, set: true, pose: &[(CHEST, [0.35, 0., 0.]), (ARM_R, [-1.1, 0., 0.1]), (FORE_R, [-0.6, 0., 0.]), (WEAPON, [1.5, 0., 0.]), (ARM_L, [-1., 0., -0.1]), (FORE_L, [-0.6, 0., 0.]), (LEG_L, [-0.7, 0., 0.]), (SHIN_L, [0.9, 0., 0.]), (LEG_R, [-0.1, 0., 0.]), (SHIN_R, [0.7, 0., 0.])] },
        Key { t: 0.65, ease: Smooth, drop: -0.2, set: true, pose: &[(CHEST, [0.3, 0., 0.]), (ARM_R, [-1.1, 0., 0.1]), (FORE_R, [-0.6, 0., 0.]), (WEAPON, [1.5, 0., 0.]), (ARM_L, [-1., 0., -0.1]), (FORE_L, [-0.6, 0., 0.]), (LEG_L, [-0.7, 0., 0.]), (SHIN_L, [0.9, 0., 0.]), (SHIN_R, [0.6, 0., 0.])] },
        Key { t: 0.85, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static CHANNEL: Clip = Clip {
    dur: 2.4, hit: 0.7, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.3, ease: Smooth, drop: 0.35, set: true, pose: &[(CHEST, [-0.2, 0., 0.]), (HEAD, [-0.45, 0., 0.]), (ARM_R, [-2.9, 0., -0.2]), (FORE_R, [-0.1, 0., 0.]), (WEAPON, [3., 0., 0.]), (ARM_L, [-2.6, 0., 0.5]), (FORE_L, [-0.2, 0., 0.])] },
        Key { t: 2.1, ease: Smooth, drop: 0.42, set: true, pose: &[(CHEST, [-0.25, 0., 0.]), (HEAD, [-0.5, 0., 0.]), (ARM_R, [-3., 0., -0.25]), (FORE_R, [-0.1, 0., 0.]), (WEAPON, [3., 0., 0.]), (ARM_L, [-2.7, 0., 0.55]), (FORE_L, [-0.2, 0., 0.])] },
        Key { t: 2.4, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static THROW: Clip = Clip {
    dur: 0.46, hit: 0.17, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.11, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [-0.2, -0.7, 0.]), (ARM_R, [-2.4, -0.3, -0.5]), (FORE_R, [-1.3, 0., 0.]), (ARM_L, [-1.2, 0., 0.3]), (LEG_L, [-0.4, 0., 0.])] },
        Key { t: 0.2, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [0.35, 0.6, 0.]), (ARM_R, [-1.1, 0.3, 0.]), (FORE_R, [-0.1, 0., 0.]), (ARM_L, [0.5, 0., 0.4]), (LEG_R, [-0.3, 0., 0.]), (LEG_L, [0.2, 0., 0.])] },
        Key { t: 0.46, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static DROP: Clip = Clip {
    dur: 0.6, hit: 0.25, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.22, ease: Smooth, drop: -0.3, set: true, pose: &[(CHEST, [0.7, 0., 0.]), (ARM_R, [-1., 0., 0.]), (ARM_L, [-1., 0., 0.]), (LEG_L, [-1.1, 0., 0.]), (SHIN_L, [1.4, 0., 0.]), (LEG_R, [0.2, 0., 0.]), (SHIN_R, [1.1, 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: -0.28, set: true, pose: &[(CHEST, [0.6, 0., 0.]), (ARM_R, [-0.9, 0., 0.]), (ARM_L, [-0.9, 0., 0.]), (LEG_L, [-1.1, 0., 0.]), (SHIN_L, [1.4, 0., 0.]), (LEG_R, [0.2, 0., 0.]), (SHIN_R, [1.1, 0., 0.])] },
        Key { t: 0.6, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static CLAP: Clip = Clip {
    dur: 1.1, hit: 0.5, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.35, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [-0.15, 0., 0.]), (ARM_R, [-1.4, 0., -1.2]), (ARM_L, [-1.4, 0., 1.2])] },
        Key { t: 0.46, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [0.1, 0., 0.]), (ARM_R, [-1.45, 0.5, 0.1]), (FORE_R, [-0.5, 0., 0.]), (ARM_L, [-1.45, -0.5, -0.1]), (FORE_L, [-0.5, 0., 0.])] },
        Key { t: 0.62, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-1.4, 0.5, 0.1]), (FORE_R, [-0.5, 0., 0.]), (ARM_L, [-1.4, -0.5, -0.1]), (FORE_L, [-0.5, 0., 0.])] },
        Key { t: 0.72, ease: Snap, drop: -0.3, set: true, pose: &[(CHEST, [0.6, 0., 0.]), (ARM_R, [-0.9, 0., 0.]), (ARM_L, [-0.9, 0., 0.]), (LEG_L, [-1.1, 0., 0.]), (SHIN_L, [1.4, 0., 0.]), (SHIN_R, [1.1, 0., 0.])] },
        Key { t: 1.1, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static EAT: Clip = Clip {
    dur: 1.3, hit: 0.8, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.25, ease: Smooth, drop: 0., set: false, pose: &[(HEAD, [0.12, 0., 0.]), (ARM_R, [-0.5, 0., -0.26]), (FORE_R, [-1.35, 0., 0.])] },
        Key { t: 0.45, ease: Smooth, drop: 0., set: false, pose: &[(HEAD, [0.25, 0., 0.]), (ARM_R, [-0.60, 0., -0.3]), (FORE_R, [-1.65, 0., 0.])] },
        Key { t: 0.62, ease: Smooth, drop: 0., set: false, pose: &[(HEAD, [0.05, 0., 0.]), (ARM_R, [-0.55, 0., -0.26]), (FORE_R, [-1.6, 0., 0.])] },
        Key { t: 0.8, ease: Smooth, drop: 0., set: false, pose: &[(HEAD, [0.25, 0., 0.]), (ARM_R, [-0.60, 0., -0.3]), (FORE_R, [-1.65, 0., 0.])] },
        Key { t: 1.05, ease: Smooth, drop: 0., set: false, pose: &[(HEAD, [-0.1, 0., 0.]), (ARM_R, [-0.50, 0., -0.2]), (FORE_R, [-1.3, 0., 0.])] },
        Key { t: 1.3, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static DRINK: Clip = Clip {
    dur: 1.5, hit: 0.9, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.35, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [-0.04, 0., 0.]), (HEAD, [-0.06, 0., 0.])] },
        Key { t: 0.6, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [-0.1, 0., 0.]), (HEAD, [-0.3, 0., 0.])] },
        Key { t: 1.15, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [-0.12, 0., 0.]), (HEAD, [-0.36, 0., 0.])] },
        Key { t: 1.5, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static CHOPWOOD: Clip = Clip {
    dur: 1.05, hit: 0.52, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.1, -0.3, 0.]), (ARM_R, [-1., -0.3, -0.4]), (FORE_R, [-0.9, 0., 0.]), (WEAPON, [1.7, 0., 0.])] },
        Key { t: 0.34, ease: Pull, drop: 0., set: false, pose: &[(CHEST, [-0.05, -0.95, 0.]), (ARM_R, [-1.5, -1.1, -0.5]), (FORE_R, [-1., 0., 0.]), (WEAPON, [2.1, 0., 0.]), (ARM_L, [-1.1, 0.3, 0.2]), (FORE_L, [-1., 0., 0.]), (LEG_R, [0.3, 0., 0.]), (LEG_L, [-0.3, 0., 0.])] },
        Key { t: 0.52, ease: Snap, drop: -0.08, set: true, pose: &[(CHEST, [0.2, 0.55, 0.]), (ARM_R, [-1.35, 0.9, -0.2]), (FORE_R, [-0.2, 0., 0.]), (WEAPON, [2.5, 0., 0.]), (ARM_L, [-1., 0.2, 0.2]), (FORE_L, [-0.8, 0., 0.]), (LEG_R, [-0.2, 0., 0.]), (LEG_L, [0.3, 0., 0.])] },
        Key { t: 0.7, ease: Smooth, drop: -0.07, set: true, pose: &[(CHEST, [0.18, 0.5, 0.]), (ARM_R, [-1.3, 0.85, -0.2]), (FORE_R, [-0.25, 0., 0.]), (WEAPON, [2.45, 0., 0.])] },
        Key { t: 1.05, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.1, -0.3, 0.]), (ARM_R, [-1., -0.3, -0.4]), (FORE_R, [-0.9, 0., 0.]), (WEAPON, [1.7, 0., 0.])] },
    ],
};
pub static SAWING: Clip = Clip {
    dur: 0.7, hit: 0.35, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: -0.18, set: true, pose: &[(CHEST, [0.45, -0.2, 0.]), (HEAD, [0.1, 0., 0.]), (ARM_R, [-0.7, 0.1, 0.]), (FORE_R, [-1.3, 0., 0.]), (WEAPON, [2.7, 0., 0.]), (ARM_L, [-1.2, 0., 0.]), (FORE_L, [-0.5, 0., 0.]), (LEG_L, [-0.7, 0., 0.]), (SHIN_L, [0.9, 0., 0.]), (LEG_R, [0.3, 0., 0.]), (SHIN_R, [0.5, 0., 0.])] },
        Key { t: 0.35, ease: Smooth, drop: -0.18, set: true, pose: &[(CHEST, [0.45, 0.2, 0.]), (HEAD, [0.1, 0., 0.]), (ARM_R, [-1.35, 0.1, 0.]), (FORE_R, [-0.3, 0., 0.]), (WEAPON, [2.7, 0., 0.]), (ARM_L, [-1.2, 0., 0.]), (FORE_L, [-0.5, 0., 0.]), (LEG_L, [-0.7, 0., 0.]), (SHIN_L, [0.9, 0., 0.]), (LEG_R, [0.3, 0., 0.]), (SHIN_R, [0.5, 0., 0.])] },
        Key { t: 0.7, ease: Smooth, drop: -0.18, set: true, pose: &[(CHEST, [0.45, -0.2, 0.]), (HEAD, [0.1, 0., 0.]), (ARM_R, [-0.7, 0.1, 0.]), (FORE_R, [-1.3, 0., 0.]), (WEAPON, [2.7, 0., 0.]), (ARM_L, [-1.2, 0., 0.]), (FORE_L, [-0.5, 0., 0.]), (LEG_L, [-0.7, 0., 0.]), (SHIN_L, [0.9, 0., 0.]), (LEG_R, [0.3, 0., 0.]), (SHIN_R, [0.5, 0., 0.])] },
    ],
};
pub static MINE: Clip = Clip {
    dur: 1.1, hit: 0.55, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0., 0.]), (ARM_R, [-1., 0., 0.]), (FORE_R, [-0.8, 0., 0.]), (WEAPON, [1.6, 0., 0.]), (ARM_L, [-1., 0., -0.1]), (FORE_L, [-0.8, 0., 0.])] },
        Key { t: 0.36, ease: Pull, drop: 0., set: false, pose: &[(CHEST, [-0.3, -0.1, 0.]), (ARM_R, [-2.7, 0., -0.1]), (FORE_R, [-0.9, 0., 0.]), (WEAPON, [2., 0., 0.]), (ARM_L, [-2.5, 0., -0.1]), (FORE_L, [-1., 0., 0.])] },
        Key { t: 0.55, ease: Snap, drop: -0.16, set: true, pose: &[(CHEST, [0.6, 0.1, 0.]), (ARM_R, [-1., 0., 0.]), (FORE_R, [-0.2, 0., 0.]), (WEAPON, [2.4, 0., 0.]), (ARM_L, [-1., 0., -0.1]), (FORE_L, [-0.4, 0., 0.]), (LEG_L, [-0.5, 0., 0.]), (SHIN_L, [0.7, 0., 0.]), (LEG_R, [0.3, 0., 0.]), (SHIN_R, [0.4, 0., 0.])] },
        Key { t: 1.1, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0., 0.]), (ARM_R, [-1., 0., 0.]), (FORE_R, [-0.8, 0., 0.]), (WEAPON, [1.6, 0., 0.]), (ARM_L, [-1., 0., -0.1]), (FORE_L, [-0.8, 0., 0.])] },
    ],
};
pub static PICK: Clip = Clip {
    dur: 1.3, hit: 0.7, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [-0.05, 0.3, 0.]), (HEAD, [-0.3, 0.2, 0.]), (ARM_L, [-2.6, 0., 0.15]), (FORE_L, [-0.3, 0., 0.])] },
        Key { t: 0.7, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.1, 0.1, 0.]), (HEAD, [-0.1, 0.2, 0.]), (ARM_L, [-1.7, 0., 0.1]), (FORE_L, [-1.2, 0., 0.])] },
        Key { t: 1.3, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static GATHER: Clip = Clip {
    dur: 1.1, hit: 0.6, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.4, ease: Smooth, drop: -0.42, set: true, pose: &[(CHEST, [0.8, 0., 0.]), (HEAD, [0.2, 0., 0.]), (ARM_L, [-1.2, 0., 0.]), (FORE_L, [-0.2, 0., 0.]), (ARM_R, [0.2, 0., -0.3]), (LEG_L, [-1.4, 0., 0.]), (SHIN_L, [1.7, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [1.6, 0., 0.])] },
        Key { t: 0.65, ease: Smooth, drop: -0.42, set: true, pose: &[(CHEST, [0.8, 0.1, 0.]), (HEAD, [0.2, 0., 0.]), (ARM_L, [-1.3, 0.2, 0.]), (FORE_L, [-0.3, 0., 0.]), (ARM_R, [0.2, 0., -0.3]), (LEG_L, [-1.4, 0., 0.]), (SHIN_L, [1.7, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [1.6, 0., 0.])] },
        Key { t: 1.1, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static CAST: Clip = Clip {
    dur: 1., hit: 0.5, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.35, ease: Pull, drop: 0., set: false, pose: &[(CHEST, [-0.12, -0.3, 0.]), (ARM_R, [-2.5, 0., -0.2]), (FORE_R, [-1.2, 0., 0.]), (WEAPON, [1.2, 0., 0.])] },
        Key { t: 0.55, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [0.2, 0.15, 0.]), (ARM_R, [-1.3, 0., 0.]), (FORE_R, [-0.2, 0., 0.]), (WEAPON, [2.35, 0., 0.])] },
        Key { t: 1., ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-0.95, 0., 0.]), (FORE_R, [-0.75, 0., 0.]), (WEAPON, [2.35, 0., 0.]), (ARM_L, [-0.8, 0., -0.25]), (FORE_L, [-1., 0., 0.])] },
    ],
};
pub static ANGLE: Clip = Clip {
    dur: 3., hit: -1., trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.05, 0., 0.]), (HEAD, [0.12, 0., 0.]), (ARM_R, [-0.95, 0., 0.]), (FORE_R, [-0.75, 0., 0.]), (WEAPON, [2.35, 0., 0.]), (ARM_L, [-0.8, 0., -0.25]), (FORE_L, [-1., 0., 0.])] },
        Key { t: 1.5, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.05, 0., 0.]), (HEAD, [0.12, 0., 0.]), (ARM_R, [-0.99, 0., 0.]), (FORE_R, [-0.75, 0., 0.]), (WEAPON, [2.35, 0., 0.]), (ARM_L, [-0.8, 0., -0.25]), (FORE_L, [-1., 0., 0.])] },
        Key { t: 3., ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.05, 0., 0.]), (HEAD, [0.12, 0., 0.]), (ARM_R, [-0.95, 0., 0.]), (FORE_R, [-0.75, 0., 0.]), (WEAPON, [2.35, 0., 0.]), (ARM_L, [-0.8, 0., -0.25]), (FORE_L, [-1., 0., 0.])] },
    ],
};
pub static REEL: Clip = Clip {
    dur: 0.5, hit: -1., trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: -0.1, set: true, pose: &[(CHEST, [-0.22, -0.05, 0.]), (HEAD, [0.05, 0., 0.]), (ARM_R, [-1.45, 0., 0.]), (FORE_R, [-1., 0., 0.]), (WEAPON, [1.75, 0., 0.]), (ARM_L, [-1.05, 0., -0.25]), (FORE_L, [-1.15, 0., 0.]), (LEG_L, [-0.4, 0., 0.]), (SHIN_L, [0.5, 0., 0.]), (LEG_R, [0.3, 0., 0.]), (SHIN_R, [0.3, 0., 0.])] },
        Key { t: 0.25, ease: Smooth, drop: -0.1, set: true, pose: &[(CHEST, [-0.22, 0.1, 0.]), (HEAD, [0.05, 0., 0.]), (ARM_R, [-1.45, 0., 0.]), (FORE_R, [-1., 0., 0.]), (WEAPON, [1.75, 0., 0.]), (ARM_L, [-1.05, 0., -0.25]), (FORE_L, [-1.45, 0., 0.]), (LEG_L, [-0.4, 0., 0.]), (SHIN_L, [0.5, 0., 0.]), (LEG_R, [0.3, 0., 0.]), (SHIN_R, [0.3, 0., 0.])] },
        Key { t: 0.5, ease: Smooth, drop: -0.1, set: true, pose: &[(CHEST, [-0.22, -0.05, 0.]), (HEAD, [0.05, 0., 0.]), (ARM_R, [-1.45, 0., 0.]), (FORE_R, [-1., 0., 0.]), (WEAPON, [1.75, 0., 0.]), (ARM_L, [-1.05, 0., -0.25]), (FORE_L, [-1.15, 0., 0.]), (LEG_L, [-0.4, 0., 0.]), (SHIN_L, [0.5, 0., 0.]), (LEG_R, [0.3, 0., 0.]), (SHIN_R, [0.3, 0., 0.])] },
    ],
};
pub static BUTCHER: Clip = Clip {
    dur: 1.5, hit: 1.2, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.25, ease: Smooth, drop: -0.42, set: true, pose: &[(CHEST, [0.75, -0.25, 0.]), (HEAD, [0.2, 0., 0.]), (ARM_R, [-1.5, 0., -0.1]), (FORE_R, [-1.1, 0., 0.]), (WEAPON, [2.6, 0., 0.]), (ARM_L, [-0.9, 0., 0.]), (LEG_L, [-1.5, 0., 0.]), (SHIN_L, [1.7, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [1.7, 0., 0.])] },
        Key { t: 0.4, ease: Snap, drop: -0.42, set: true, pose: &[(CHEST, [0.85, 0.25, 0.]), (HEAD, [0.2, 0., 0.]), (ARM_R, [-0.8, 0.2, 0.]), (FORE_R, [-0.3, 0., 0.]), (WEAPON, [2.6, 0., 0.]), (ARM_L, [-0.9, 0., 0.]), (LEG_L, [-1.5, 0., 0.]), (SHIN_L, [1.7, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [1.7, 0., 0.])] },
        Key { t: 0.61, ease: Smooth, drop: -0.42, set: true, pose: &[(CHEST, [0.75, -0.25, 0.]), (HEAD, [0.2, 0., 0.]), (ARM_R, [-1.5, 0., -0.1]), (FORE_R, [-1.1, 0., 0.]), (WEAPON, [2.6, 0., 0.]), (ARM_L, [-0.9, 0., 0.]), (LEG_L, [-1.5, 0., 0.]), (SHIN_L, [1.7, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [1.7, 0., 0.])] },
        Key { t: 0.76, ease: Snap, drop: -0.42, set: true, pose: &[(CHEST, [0.85, 0.25, 0.]), (HEAD, [0.2, 0., 0.]), (ARM_R, [-0.8, 0.2, 0.]), (FORE_R, [-0.3, 0., 0.]), (WEAPON, [2.6, 0., 0.]), (ARM_L, [-0.9, 0., 0.]), (LEG_L, [-1.5, 0., 0.]), (SHIN_L, [1.7, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [1.7, 0., 0.])] },
        Key { t: 0.97, ease: Smooth, drop: -0.42, set: true, pose: &[(CHEST, [0.75, -0.25, 0.]), (HEAD, [0.2, 0., 0.]), (ARM_R, [-1.5, 0., -0.1]), (FORE_R, [-1.1, 0., 0.]), (WEAPON, [2.6, 0., 0.]), (ARM_L, [-0.9, 0., 0.]), (LEG_L, [-1.5, 0., 0.]), (SHIN_L, [1.7, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [1.7, 0., 0.])] },
        Key { t: 1.12, ease: Snap, drop: -0.42, set: true, pose: &[(CHEST, [0.85, 0.25, 0.]), (HEAD, [0.2, 0., 0.]), (ARM_R, [-0.8, 0.2, 0.]), (FORE_R, [-0.3, 0., 0.]), (WEAPON, [2.6, 0., 0.]), (ARM_L, [-0.9, 0., 0.]), (LEG_L, [-1.5, 0., 0.]), (SHIN_L, [1.7, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [1.7, 0., 0.])] },
        Key { t: 1.5, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static ROLL: Clip = Clip {
    dur: 0.5, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 1., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.08, ease: Snap, drop: -0.45, set: true, pose: &[(CHEST, [0.9, 0., 0.]), (HEAD, [0.6, 0., 0.]), (ARM_R, [-1.3, 0., 0.3]), (FORE_R, [-1.5, 0., 0.]), (ARM_L, [-1.3, 0., -0.3]), (FORE_L, [-1.5, 0., 0.]), (LEG_L, [-1.7, 0., 0.]), (SHIN_L, [2., 0., 0.]), (LEG_R, [-1.7, 0., 0.]), (SHIN_R, [2., 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: -0.45, set: true, pose: &[(CHEST, [0.9, 0., 0.]), (HEAD, [0.6, 0., 0.]), (ARM_R, [-1.3, 0., 0.3]), (FORE_R, [-1.5, 0., 0.]), (ARM_L, [-1.3, 0., -0.3]), (FORE_L, [-1.5, 0., 0.]), (LEG_L, [-1.7, 0., 0.]), (SHIN_L, [2., 0., 0.]), (LEG_R, [-1.7, 0., 0.]), (SHIN_R, [2., 0., 0.])] },
        Key { t: 0.5, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static HURT: Clip = Clip {
    dur: 0.32, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.06, ease: Snap, drop: -0.06, set: true, pose: &[(CHEST, [-0.4, 0.35, 0.]), (HEAD, [-0.35, 0.2, 0.2]), (ARM_R, [-0.5, 0., -0.7]), (ARM_L, [-0.4, 0., 0.8]), (LEG_L, [-0.3, 0., 0.]), (SHIN_L, [0.4, 0., 0.])] },
        Key { t: 0.32, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static STUN: Clip = Clip {
    dur: 1., hit: -1., trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: -0.1, set: true, pose: &[(CHEST, [0.35, 0.15, 0.1]), (HEAD, [0.35, 0., 0.3]), (ARM_R, [0.1, 0., -0.15]), (ARM_L, [0.1, 0., 0.15]), (LEG_L, [-0.3, 0., 0.]), (SHIN_L, [0.5, 0., 0.])] },
        Key { t: 0.5, ease: Smooth, drop: -0.1, set: true, pose: &[(CHEST, [0.35, -0.15, -0.1]), (HEAD, [0.35, 0., -0.3]), (ARM_R, [0.1, 0., -0.15]), (ARM_L, [0.1, 0., 0.15]), (LEG_L, [-0.3, 0., 0.]), (SHIN_L, [0.5, 0., 0.])] },
        Key { t: 1., ease: Smooth, drop: -0.1, set: true, pose: &[(CHEST, [0.35, 0.15, 0.1]), (HEAD, [0.35, 0., 0.3]), (ARM_R, [0.1, 0., -0.15]), (ARM_L, [0.1, 0., 0.15]), (LEG_L, [-0.3, 0., 0.]), (SHIN_L, [0.5, 0., 0.])] },
    ],
};
pub static DIE: Clip = Clip {
    dur: 1., hit: -1., trail: [0., 0.], hold: true, repeat: false, flip: 0., fall: 1.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.3, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [-0.35, 0.3, 0.]), (HEAD, [-0.4, 0., 0.]), (ARM_R, [-1.2, 0., -0.9]), (ARM_L, [-1., 0., 1.]), (LEG_L, [-0.5, 0., 0.]), (SHIN_L, [0.9, 0., 0.]), (LEG_R, [-0.2, 0., 0.]), (SHIN_R, [0.7, 0., 0.])] },
        Key { t: 0.75, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [-0.12, 0., 0.]), (HEAD, [-0.2, 0.3, 0.]), (ARM_R, [-0.4, 0., -1.3]), (ARM_L, [-0.2, 0., 1.2]), (LEG_L, [-0.25, 0., 0.15]), (SHIN_L, [0.35, 0., 0.]), (LEG_R, [0.05, 0., -0.2]), (WEAPON, [2.2, 0., 0.8])] },
    ],
};
pub static CHOP: Clip = Clip {
    dur: 1.05, hit: 0.56, trail: [0.47, 0.7], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.4, ease: Pull, drop: 0.08, set: true, pose: &[(CHEST, [-0.45, -0.35, 0.]), (HEAD, [0.2, 0., 0.]), (ARM_R, [-2.9, 0., -0.25]), (FORE_R, [-0.8, 0., 0.]), (WEAPON, [2.1, 0., 0.]), (ARM_L, [-1.3, 0., 0.5]), (FORE_L, [-0.8, 0., 0.]), (LEG_L, [-0.55, 0., 0.]), (SHIN_L, [0.7, 0., 0.])] },
        Key { t: 0.47, ease: Smooth, drop: 0.1, set: true, pose: &[(CHEST, [-0.5, -0.4, 0.]), (ARM_R, [-3., 0., -0.25]), (FORE_R, [-0.9, 0., 0.]), (WEAPON, [2.1, 0., 0.]), (ARM_L, [-1.4, 0., 0.5]), (FORE_L, [-0.8, 0., 0.]), (LEG_L, [-0.6, 0., 0.]), (SHIN_L, [0.7, 0., 0.])] },
        Key { t: 0.59, ease: Snap, drop: -0.24, set: true, pose: &[(CHEST, [0.75, 0.3, 0.]), (ARM_R, [-0.6, 0.2, 0.]), (FORE_R, [-0.05, 0., 0.]), (WEAPON, [2.75, 0., 0.]), (ARM_L, [0.5, 0., 0.5]), (LEG_L, [-0.7, 0., 0.]), (SHIN_L, [0.8, 0., 0.]), (LEG_R, [0.6, 0., 0.]), (SHIN_R, [0.4, 0., 0.])] },
        Key { t: 0.82, ease: Smooth, drop: -0.22, set: true, pose: &[(CHEST, [0.7, 0.3, 0.]), (ARM_R, [-0.55, 0.2, 0.]), (WEAPON, [2.7, 0., 0.]), (LEG_L, [-0.7, 0., 0.]), (SHIN_L, [0.8, 0., 0.]), (LEG_R, [0.6, 0., 0.])] },
        Key { t: 1.05, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static SWEEP: Clip = Clip {
    dur: 1.05, hit: 0.54, trail: [0.44, 0.72], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.42, ease: Pull, drop: -0.1, set: true, pose: &[(CHEST, [0.1, -1.15, 0.]), (HEAD, [0., 0.8, 0.]), (ARM_R, [0.1, -1., -1.25]), (FORE_R, [-0.6, 0., 0.]), (WEAPON, [2.8, 0., 0.]), (ARM_L, [-1.2, 0., 0.1]), (LEG_R, [0.5, 0., 0.]), (LEG_L, [-0.3, 0., 0.])] },
        Key { t: 0.62, ease: Snap, drop: -0.16, set: true, pose: &[(CHEST, [0.25, 1.1, 0.]), (ARM_R, [-0.1, 2.4, -1.3]), (FORE_R, [-0.05, 0., 0.]), (WEAPON, [3., 0., 0.]), (ARM_L, [0.4, 0., 0.9]), (LEG_R, [-0.5, 0., 0.]), (LEG_L, [0.5, 0., 0.])] },
        Key { t: 0.82, ease: Smooth, drop: -0.12, set: true, pose: &[(CHEST, [0.2, 1., 0.]), (ARM_R, [-0.1, 2.3, -1.2]), (WEAPON, [2.9, 0., 0.]), (ARM_L, [0.3, 0., 0.8])] },
        Key { t: 1.05, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static STAB: Clip = Clip {
    dur: 0.62, hit: 0.3, trail: [0.24, 0.4], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.22, ease: Smooth, drop: -0.2, set: true, pose: &[(CHEST, [0.3, -0.8, 0.]), (ARM_R, [0.7, 0., -0.4]), (FORE_R, [-1.7, 0., 0.]), (WEAPON, [2.4, 0., 0.]), (LEG_L, [-0.6, 0., 0.]), (SHIN_L, [0.9, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [0.7, 0., 0.])] },
        Key { t: 0.32, ease: Snap, drop: -0.18, set: true, pose: &[(CHEST, [0.45, 0.7, 0.]), (ARM_R, [-1.5, 0., 0.]), (FORE_R, [0., 0., 0.]), (WEAPON, [3., 0., 0.]), (ARM_L, [0.8, 0., 0.6]), (LEG_L, [-0.9, 0., 0.]), (SHIN_L, [0.5, 0., 0.]), (LEG_R, [0.8, 0., 0.])] },
        Key { t: 0.45, ease: Smooth, drop: -0.15, set: true, pose: &[(CHEST, [0.4, 0.6, 0.]), (ARM_R, [-1.4, 0., 0.]), (WEAPON, [3., 0., 0.])] },
        Key { t: 0.62, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static HURL: Clip = Clip {
    dur: 1., hit: 0.56, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.42, ease: Pull, drop: 0., set: false, pose: &[(CHEST, [-0.25, -1., 0.]), (HEAD, [0., 0.9, 0.]), (ARM_R, [-1.9, -0.4, -0.9]), (FORE_R, [-1.4, 0., 0.]), (WEAPON, [3.4, 0., 0.]), (ARM_L, [-1.4, 0., 0.4]), (LEG_R, [0.4, 0., 0.]), (LEG_L, [-0.6, 0., 0.]), (SHIN_L, [0.4, 0., 0.])] },
        Key { t: 0.58, ease: Snap, drop: -0.1, set: true, pose: &[(CHEST, [0.5, 0.8, 0.]), (ARM_R, [-1.1, 0.3, 0.]), (FORE_R, [0., 0., 0.]), (WEAPON, [2.9, 0., 0.]), (ARM_L, [0.6, 0., 0.5]), (LEG_R, [-0.3, 0., 0.]), (LEG_L, [0.4, 0., 0.])] },
        Key { t: 1., ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static LEAPSLAM: Clip = Clip {
    dur: 1.6, hit: 1.02, trail: [0.85, 1.2], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.35, ease: Smooth, drop: -0.4, set: true, pose: &[(CHEST, [0.6, 0., 0.]), (ARM_R, [0.5, 0., -0.5]), (ARM_L, [0.5, 0., 0.5]), (LEG_L, [-1.1, 0., 0.]), (SHIN_L, [1.6, 0., 0.]), (LEG_R, [-0.9, 0., 0.]), (SHIN_R, [1.6, 0., 0.])] },
        Key { t: 0.55, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [-0.5, 0., 0.]), (ARM_R, [-3., 0., 0.1]), (FORE_R, [-0.5, 0., 0.]), (WEAPON, [2.3, 0., 0.]), (ARM_L, [-3., 0., -0.1]), (FORE_L, [-0.5, 0., 0.]), (LEG_L, [-0.8, 0., 0.]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [0.2, 0., 0.]), (SHIN_R, [1.2, 0., 0.])] },
        Key { t: 0.92, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [-0.55, 0., 0.]), (ARM_R, [-3.1, 0., 0.1]), (FORE_R, [-0.6, 0., 0.]), (WEAPON, [2.3, 0., 0.]), (ARM_L, [-3.1, 0., -0.1]), (FORE_L, [-0.6, 0., 0.]), (LEG_L, [-1., 0., 0.]), (SHIN_L, [1.5, 0., 0.]), (SHIN_R, [1., 0., 0.])] },
        Key { t: 1.03, ease: Snap, drop: -0.35, set: true, pose: &[(CHEST, [0.8, 0., 0.]), (ARM_R, [-0.7, 0., 0.]), (WEAPON, [2.8, 0., 0.]), (ARM_L, [-0.7, 0., 0.]), (LEG_L, [-1.1, 0., 0.]), (SHIN_L, [1.3, 0., 0.]), (LEG_R, [0.6, 0., 0.]), (SHIN_R, [1., 0., 0.])] },
        Key { t: 1.35, ease: Smooth, drop: -0.32, set: true, pose: &[(CHEST, [0.75, 0., 0.]), (ARM_R, [-0.7, 0., 0.]), (WEAPON, [2.8, 0., 0.]), (ARM_L, [-0.7, 0., 0.]), (LEG_L, [-1.1, 0., 0.]), (SHIN_L, [1.3, 0., 0.]), (LEG_R, [0.6, 0., 0.]), (SHIN_R, [1., 0., 0.])] },
        Key { t: 1.6, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static RISING: Clip = Clip {
    dur: 0.62, hit: 0.14, trail: [0.06, 0.3], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: -0.3, set: true, pose: &[(LEG_L, [-0.8, 0., 0.]), (SHIN_L, [1.2, 0., 0.]), (CHEST, [0.5, -0.5, 0.]), (ARM_R, [0.6, -0.3, -0.5]), (WEAPON, [2.6, 0., 0.])] },
        Key { t: 0.2, ease: Snap, drop: 0.15, set: true, pose: &[(CHEST, [-0.4, 0.5, 0.]), (ARM_R, [-3., 0.2, -0.2]), (FORE_R, [0., 0., 0.]), (WEAPON, [3., 0., 0.]), (ARM_L, [0.4, 0., 0.8]), (LEG_L, [-0.9, 0., 0.]), (SHIN_L, [1.2, 0., 0.]), (LEG_R, [0.4, 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [-0.35, 0.4, 0.]), (ARM_R, [-2.9, 0.2, -0.2]), (WEAPON, [2.9, 0., 0.]), (LEG_L, [-0.8, 0., 0.]), (SHIN_L, [1.1, 0., 0.])] },
        Key { t: 0.62, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static SHOOTBOW: Clip = Clip {
    dur: 1.3, hit: 0.85, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.3, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0., -1.15, 0.]), (HEAD, [0., 1., 0.]), (ARM_L, [-0.05, 0., 1.5]), (FORE_L, [0., 0., 0.]), (WEAPON, [1.57, 0., -1.57]), (ARM_R, [-0.2, 0.9, -1.45]), (FORE_R, [-1.3, 0., 0.])] },
        Key { t: 0.8, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0., -1.3, 0.]), (HEAD, [0., 1.15, 0.]), (ARM_L, [-0.05, 0., 1.52]), (WEAPON, [1.57, 0., -1.57]), (ARM_R, [0., -0.1, -1.5]), (FORE_R, [-2.3, 0., 0.])] },
        Key { t: 0.9, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [-0.06, -1.4, 0.]), (HEAD, [0., 1.2, 0.]), (ARM_L, [-0.05, 0., 1.6]), (WEAPON, [1.7, 0., -1.57]), (ARM_R, [0.1, -0.7, -1.4]), (FORE_R, [-1.3, 0., 0.])] },
        Key { t: 1.3, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static FLIP: Clip = Clip {
    dur: 0.52, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 1., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.12, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [0.6, 0., 0.]), (ARM_R, [-1., 0., -0.6]), (ARM_L, [-1., 0., 0.6]), (LEG_L, [-1.6, 0., 0.1]), (SHIN_L, [1.9, 0., 0.]), (LEG_R, [-1.4, 0., -0.1]), (SHIN_R, [1.8, 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.4, 0., 0.]), (ARM_R, [-0.6, 0., -1.]), (ARM_L, [-0.6, 0., 1.]), (LEG_L, [-1.1, 0., 0.1]), (SHIN_L, [1.3, 0., 0.]), (LEG_R, [-0.9, 0., -0.1]), (SHIN_R, [1.2, 0., 0.])] },
        Key { t: 0.52, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static LAND: Clip = Clip {
    dur: 0.42, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.09, ease: Snap, drop: -0.42, set: true, pose: &[(CHEST, [0.6, 0., 0.]), (HEAD, [-0.3, 0., 0.]), (ARM_R, [0.4, 0., -0.9]), (ARM_L, [-0.7, 0., 0.5]), (FORE_L, [-0.4, 0., 0.]), (LEG_L, [-1.4, 0., 0.15]), (SHIN_L, [1.7, 0., 0.]), (LEG_R, [-0.5, 0., -0.15]), (SHIN_R, [1.6, 0., 0.])] },
        Key { t: 0.42, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static RIDE: Clip = Clip {
    dur: 9., hit: -1., trail: [0., 0.], hold: true, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-0.9, 0., 0.1]), (ARM_L, [-0.9, 0., -0.1]), (FORE_R, [-0.6, 0., 0.]), (FORE_L, [-0.6, 0., 0.]), (LEG_L, [-1.1, 0., 0.62]), (SHIN_L, [1.15, 0., 0.]), (LEG_R, [-1.1, 0., -0.62]), (SHIN_R, [1.15, 0., 0.]), (CHEST, [0.1, 0., 0.])] },
        Key { t: 0.3, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-0.9, 0., 0.1]), (ARM_L, [-0.9, 0., -0.1]), (FORE_R, [-0.6, 0., 0.]), (FORE_L, [-0.6, 0., 0.]), (LEG_L, [-1.1, 0., 0.62]), (SHIN_L, [1.15, 0., 0.]), (LEG_R, [-1.1, 0., -0.62]), (SHIN_R, [1.15, 0., 0.]), (CHEST, [0.1, 0., 0.])] },
    ],
};
/// The elbow stays low and well bent, and only the forearm goes back and forth. See `nobody_raises_a_stiff_arm`.
pub static WAVE: Clip = Clip {
    dur: 1.5, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.25, ease: Smooth, drop: 0., set: false, pose: &[(ARM_L, [-0.42, 0., 1.02]), (FORE_L, [-0.35, 0., 2.68]), (HAND_L, [0., 0., 0.27]), (HEAD, [0., 0., -0.12])] },
        Key { t: 0.42, ease: Smooth, drop: 0., set: false, pose: &[(ARM_L, [-0.42, 0., 1.02]), (FORE_L, [-0.35, 0., 2.10]), (HAND_L, [0., 0., -0.25]), (HEAD, [0., 0., -0.12])] },
        Key { t: 0.57, ease: Smooth, drop: 0., set: false, pose: &[(ARM_L, [-0.42, 0., 1.02]), (FORE_L, [-0.35, 0., 2.68]), (HAND_L, [0., 0., 0.27]), (HEAD, [0., 0., -0.12])] },
        Key { t: 0.72, ease: Smooth, drop: 0., set: false, pose: &[(ARM_L, [-0.42, 0., 1.02]), (FORE_L, [-0.35, 0., 2.10]), (HAND_L, [0., 0., -0.25]), (HEAD, [0., 0., -0.12])] },
        Key { t: 0.87, ease: Smooth, drop: 0., set: false, pose: &[(ARM_L, [-0.42, 0., 1.02]), (FORE_L, [-0.35, 0., 2.68]), (HAND_L, [0., 0., 0.27]), (HEAD, [0., 0., -0.12])] },
        Key { t: 1.02, ease: Smooth, drop: 0., set: false, pose: &[(ARM_L, [-0.42, 0., 1.02]), (FORE_L, [-0.35, 0., 2.10]), (HAND_L, [0., 0., -0.25]), (HEAD, [0., 0., -0.12])] },
        Key { t: 1.17, ease: Smooth, drop: 0., set: false, pose: &[(ARM_L, [-0.42, 0., 1.02]), (FORE_L, [-0.35, 0., 2.62]), (HAND_L, [0., 0., 0.22]), (HEAD, [0., 0., -0.12])] },
        Key { t: 1.5, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static NOD: Clip = Clip {
    dur: 0.9, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.2, ease: Smooth, drop: 0., set: false, pose: &[(HEAD, [0.35, 0., 0.]), (CHEST, [0.06, 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[(HEAD, [-0.05, 0., 0.])] },
        Key { t: 0.6, ease: Smooth, drop: 0., set: false, pose: &[(HEAD, [0.28, 0., 0.])] },
        Key { t: 0.9, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static TALK1: Clip = Clip {
    dur: 2.6, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-0.8, 0., -0.4]), (FORE_R, [-1.1, 0., -0.4]), (ARM_L, [-0.8, 0., 0.4]), (FORE_L, [-1.1, 0., 0.4]), (HEAD, [-0.08, 0.15, 0.])] },
        Key { t: 0.9, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-0.6, 0., -0.3]), (FORE_R, [-1.4, 0., 0.]), (ARM_L, [-0.9, 0., 0.7]), (FORE_L, [-0.8, 0., 0.4]), (HEAD, [0.05, -0.2, 0.08])] },
        Key { t: 1.5, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-1., 0., -0.6]), (FORE_R, [-0.8, 0., -0.4]), (ARM_L, [-0.4, 0., 0.2]), (HEAD, [-0.1, 0.1, -0.08])] },
        Key { t: 2.1, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-0.7, 0., -0.2]), (FORE_R, [-1.3, 0., 0.]), (ARM_L, [-0.7, 0., 0.3]), (FORE_L, [-1.2, 0., 0.]), (HEAD, [0.12, 0., 0.])] },
        Key { t: 2.6, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static TALK2: Clip = Clip {
    dur: 2.2, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.35, ease: Smooth, drop: 0., set: false, pose: &[(ARM_L, [-1.3, 0., 0.1]), (FORE_L, [-1.2, 0., 0.]), (CHEST, [0.04, 0.15, 0.]), (HEAD, [0.1, -0.1, 0.])] },
        Key { t: 0.9, ease: Smooth, drop: 0., set: false, pose: &[(ARM_L, [-1.5, 0., 0.3]), (FORE_L, [-0.5, 0., 0.]), (HEAD, [-0.1, 0.1, 0.])] },
        Key { t: 1.4, ease: Smooth, drop: 0., set: false, pose: &[(ARM_L, [-1.2, 0., 0.]), (FORE_L, [-1.4, 0., 0.]), (HEAD, [0., 0., 0.15])] },
        Key { t: 2.2, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static SALUTE: Clip = Clip {
    dur: 1.3, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.18, ease: Snap, drop: 0., set: false, pose: &[(ARM_L, [-1.9, 0., 0.75]), (FORE_L, [-2.1, 0., -0.2]), (CHEST, [-0.06, 0., 0.])] },
        Key { t: 1., ease: Smooth, drop: 0., set: false, pose: &[(ARM_L, [-1.9, 0., 0.75]), (FORE_L, [-2.1, 0., -0.2]), (CHEST, [-0.06, 0., 0.])] },
        Key { t: 1.3, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static LOOK: Clip = Clip {
    dur: 2.8, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.5, ease: Smooth, drop: 0., set: false, pose: &[(HEAD, [-0.05, 0.75, 0.]), (CHEST, [0., 0.2, 0.])] },
        Key { t: 1.2, ease: Smooth, drop: 0., set: false, pose: &[(HEAD, [0.05, 0.8, 0.]), (CHEST, [0., 0.2, 0.])] },
        Key { t: 1.8, ease: Smooth, drop: 0., set: false, pose: &[(HEAD, [-0.05, -0.7, 0.]), (CHEST, [0., -0.2, 0.])] },
        Key { t: 2.4, ease: Smooth, drop: 0., set: false, pose: &[(HEAD, [0.05, -0.7, 0.]), (CHEST, [0., -0.2, 0.])] },
        Key { t: 2.8, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static STRETCH: Clip = Clip {
    dur: 2.2, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.6, ease: Smooth, drop: 0.05, set: true, pose: &[(ARM_R, [-2.9, 0., -0.3]), (ARM_L, [-2.9, 0., 0.3]), (FORE_R, [-0.4, 0., 0.5]), (FORE_L, [-0.4, 0., -0.5]), (CHEST, [-0.3, 0., 0.]), (HEAD, [-0.35, 0., 0.])] },
        Key { t: 1.3, ease: Smooth, drop: 0.06, set: true, pose: &[(ARM_R, [-3., 0., -0.4]), (ARM_L, [-3., 0., 0.4]), (CHEST, [-0.35, 0., 0.15]), (HEAD, [-0.35, 0., 0.])] },
        Key { t: 2.2, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static TWIRL: Clip = Clip {
    dur: 1.1, hit: -1., trail: [0.15, 0.8], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.2, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-1.2, 0., -0.85]), (FORE_R, [-0.4, 0., 0.]), (WEAPON, [1.2, 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-1.2, 0., -0.85]), (FORE_R, [-0.4, 0., 0.]), (WEAPON, [4.3, 0., 0.])] },
        Key { t: 0.65, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-1.2, 0., -0.85]), (FORE_R, [-0.4, 0., 0.]), (WEAPON, [7.48, 0., 0.])] },
        Key { t: 0.85, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-0.6, 0., -0.6]), (WEAPON, [8.2, 0., 0.])] },
        Key { t: 0.86, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-0.6, 0., -0.6]), (WEAPON, [1.92, 0., 0.])] },
        Key { t: 1.1, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static INSPECT: Clip = Clip {
    dur: 2.2, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-1.4, 0.4, 0.]), (FORE_R, [-0.9, 0., 0.]), (WEAPON, [1.4, 0., 0.3]), (HEAD, [0.25, -0.25, 0.])] },
        Key { t: 1.6, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-1.4, 0.3, 0.]), (FORE_R, [-1., 0., 0.]), (WEAPON, [1.7, 0., 0.1]), (HEAD, [0.3, -0.2, 0.])] },
        Key { t: 2.2, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static COWER: Clip = Clip {
    dur: 9., hit: -1., trail: [0., 0.], hold: true, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.3, ease: Snap, drop: -0.4, set: true, pose: &[(CHEST, [0.6, 0., 0.]), (HEAD, [0.5, 0., 0.]), (ARM_R, [-2.4, 0., 0.4]), (FORE_R, [-1.9, 0., 0.]), (ARM_L, [-2.4, 0., -0.4]), (FORE_L, [-1.9, 0., 0.]), (LEG_L, [-1.4, 0., 0.]), (SHIN_L, [1.9, 0., 0.]), (LEG_R, [-1.1, 0., 0.]), (SHIN_R, [1.9, 0., 0.])] },
    ],
};
pub static SMITH: Clip = Clip {
    dur: 1.1, hit: 0.55, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.25, 0., 0.]), (ARM_R, [-1.1, 0., 0.]), (FORE_R, [-0.4, 0., 0.]), (ARM_L, [-0.9, 0., -0.1]), (FORE_L, [-0.6, 0., 0.]), (HEAD, [0.3, 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [-0.08, -0.25, 0.]), (ARM_R, [-2.5, 0., -0.2]), (FORE_R, [-0.8, 0., 0.]), (ARM_L, [-0.9, 0., -0.1]), (FORE_L, [-0.6, 0., 0.]), (HEAD, [0.2, 0., 0.])] },
        Key { t: 0.55, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [0.4, 0.15, 0.]), (ARM_R, [-0.95, 0., 0.]), (FORE_R, [-0.15, 0., 0.]), (ARM_L, [-0.9, 0., -0.1]), (FORE_L, [-0.6, 0., 0.]), (HEAD, [0.35, 0., 0.])] },
        Key { t: 1.1, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.25, 0., 0.]), (ARM_R, [-1.1, 0., 0.]), (FORE_R, [-0.4, 0., 0.]), (ARM_L, [-0.9, 0., -0.1]), (FORE_L, [-0.6, 0., 0.]), (HEAD, [0.3, 0., 0.])] },
    ],
};
pub static STIR: Clip = Clip {
    dur: 1.8, hit: 0.9, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.25, 0., 0.]), (HEAD, [0.3, 0., 0.]), (ARM_R, [-1.15, 0.2, 0.]), (FORE_R, [-0.6, 0., 0.]), (ARM_L, [-0.4, 0., 0.3])] },
        Key { t: 0.45, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.25, 0.2, 0.]), (HEAD, [0.3, 0., 0.]), (ARM_R, [-1., 0., 0.]), (FORE_R, [-0.6, 0., 0.]), (ARM_L, [-0.4, 0., 0.3])] },
        Key { t: 0.9, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.25, 0., 0.]), (HEAD, [0.3, 0., 0.]), (ARM_R, [-0.85, -0.2, 0.]), (FORE_R, [-0.6, 0., 0.]), (ARM_L, [-0.4, 0., 0.3])] },
        Key { t: 1.35, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.25, -0.2, 0.]), (HEAD, [0.3, 0., 0.]), (ARM_R, [-1., 0., 0.]), (FORE_R, [-0.6, 0., 0.]), (ARM_L, [-0.4, 0., 0.3])] },
        Key { t: 1.8, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.25, 0., 0.]), (HEAD, [0.3, 0., 0.]), (ARM_R, [-1.15, 0.2, 0.]), (FORE_R, [-0.6, 0., 0.]), (ARM_L, [-0.4, 0., 0.3])] },
    ],
};
pub static WRITE: Clip = Clip {
    dur: 2.4, hit: 1., trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0., 0.]), (HEAD, [0.38, 0., 0.]), (ARM_R, [-1.05, 0., 0.05]), (FORE_R, [-0.75, 0., 0.]), (ARM_L, [-0.95, 0., -0.15]), (FORE_L, [-0.6, 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0., 0.]), (HEAD, [0.38, 0.06, 0.]), (ARM_R, [-1.05, 0.12, 0.05]), (FORE_R, [-0.67, 0., 0.]), (ARM_L, [-0.95, 0., -0.15]), (FORE_L, [-0.6, 0., 0.])] },
        Key { t: 0.8, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0., 0.]), (HEAD, [0.38, -0.04, 0.]), (ARM_R, [-1.05, 0.02, 0.05]), (FORE_R, [-0.75, 0., 0.]), (ARM_L, [-0.95, 0., -0.15]), (FORE_L, [-0.6, 0., 0.])] },
        Key { t: 1.2, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0., 0.]), (HEAD, [0.38, 0.08, 0.]), (ARM_R, [-1.05, 0.15, 0.05]), (FORE_R, [-0.67, 0., 0.]), (ARM_L, [-0.95, 0., -0.15]), (FORE_L, [-0.6, 0., 0.])] },
        Key { t: 1.6, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0., 0.]), (HEAD, [0.38, 0., 0.]), (ARM_R, [-1.05, 0.05, 0.05]), (FORE_R, [-0.75, 0., 0.]), (ARM_L, [-0.95, 0., -0.15]), (FORE_L, [-0.6, 0., 0.])] },
        Key { t: 2.4, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0., 0.]), (HEAD, [0.38, 0., 0.]), (ARM_R, [-1.05, 0., 0.05]), (FORE_R, [-0.67, 0., 0.]), (ARM_L, [-0.95, 0., -0.15]), (FORE_L, [-0.6, 0., 0.])] },
    ],
};
pub static WIPE: Clip = Clip {
    dur: 1.6, hit: 0.8, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0., 0.]), (ARM_R, [-1.1, -0.4, 0.]), (FORE_R, [-0.4, 0., 0.]), (ARM_L, [-0.3, 0., 0.3]), (HEAD, [0.2, 0., 0.])] },
        Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0.15, 0.]), (ARM_R, [-1.1, 0., 0.]), (FORE_R, [-0.4, 0., 0.]), (ARM_L, [-0.3, 0., 0.3]), (HEAD, [0.2, 0., 0.])] },
        Key { t: 0.8, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0., 0.]), (ARM_R, [-1.1, 0.4, 0.]), (FORE_R, [-0.4, 0., 0.]), (ARM_L, [-0.3, 0., 0.3]), (HEAD, [0.2, 0., 0.])] },
        Key { t: 1.2, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, -0.15, 0.]), (ARM_R, [-1.1, 0., 0.]), (FORE_R, [-0.4, 0., 0.]), (ARM_L, [-0.3, 0., 0.3]), (HEAD, [0.2, 0., 0.])] },
        Key { t: 1.6, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.2, 0., 0.]), (ARM_R, [-1.1, -0.4, 0.]), (FORE_R, [-0.4, 0., 0.]), (ARM_L, [-0.3, 0., 0.3]), (HEAD, [0.2, 0., 0.])] },
    ],
};
pub static CHEER: Clip = Clip {
    dur: 1.3, hit: 0.3, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: -0.06, set: true, pose: &[(ARM_R, [-2.2, 0., -0.35]), (FORE_R, [-1.2, 0., 0.]), (ARM_L, [-2.2, 0., 0.35]), (FORE_L, [-1.2, 0., 0.]), (HEAD, [-0.2, 0., 0.])] },
        Key { t: 0.32, ease: Smooth, drop: 0.14, set: true, pose: &[(ARM_R, [-3., 0., -0.35]), (FORE_R, [-0.1, 0., 0.]), (ARM_L, [-3., 0., 0.35]), (FORE_L, [-0.1, 0., 0.]), (HEAD, [-0.2, 0., 0.])] },
        Key { t: 0.65, ease: Smooth, drop: -0.06, set: true, pose: &[(ARM_R, [-2.2, 0., -0.35]), (FORE_R, [-1.2, 0., 0.]), (ARM_L, [-2.2, 0., 0.35]), (FORE_L, [-1.2, 0., 0.]), (HEAD, [-0.2, 0., 0.])] },
        Key { t: 0.98, ease: Smooth, drop: 0.14, set: true, pose: &[(ARM_R, [-3., 0., -0.35]), (FORE_R, [-0.1, 0., 0.]), (ARM_L, [-3., 0., 0.35]), (FORE_L, [-0.1, 0., 0.]), (HEAD, [-0.2, 0., 0.])] },
        Key { t: 1.3, ease: Smooth, drop: -0.06, set: true, pose: &[(ARM_R, [-2.2, 0., -0.35]), (FORE_R, [-1.2, 0., 0.]), (ARM_L, [-2.2, 0., 0.35]), (FORE_L, [-1.2, 0., 0.]), (HEAD, [-0.2, 0., 0.])] },
    ],
};
pub static CLAPPING: Clip = Clip {
    dur: 0.6, hit: 0.15, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-1.2, 0., -0.1]), (FORE_R, [-1., 0., 0.1]), (ARM_L, [-1.2, 0., 0.1]), (FORE_L, [-1., 0., -0.1])] },
        Key { t: 0.15, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-1.2, 0.35, -0.1]), (FORE_R, [-1., 0., 0.5]), (ARM_L, [-1.2, -0.35, 0.1]), (FORE_L, [-1., 0., -0.5])] },
        Key { t: 0.3, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-1.2, 0., -0.1]), (FORE_R, [-1., 0., 0.1]), (ARM_L, [-1.2, 0., 0.1]), (FORE_L, [-1., 0., -0.1])] },
        Key { t: 0.6, ease: Smooth, drop: 0., set: false, pose: &[(ARM_R, [-1.2, 0., -0.1]), (FORE_R, [-1., 0., 0.1]), (ARM_L, [-1.2, 0., 0.1]), (FORE_L, [-1., 0., -0.1])] },
    ],
};
pub static LAUGH: Clip = Clip {
    dur: 1.4, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.2, ease: Smooth, drop: 0.03, set: true, pose: &[(CHEST, [-0.3, 0., 0.]), (HEAD, [-0.35, 0., 0.]), (ARM_R, [-0.6, 0., -0.3]), (FORE_R, [-1.4, 0., 0.]), (ARM_L, [-0.6, 0., 0.3]), (FORE_L, [-1.4, 0., 0.])] },
        Key { t: 0.36, ease: Smooth, drop: -0.04, set: true, pose: &[(CHEST, [-0.12, 0., 0.]), (HEAD, [-0.2, 0., 0.]), (ARM_R, [-0.6, 0., -0.3]), (FORE_R, [-1.4, 0., 0.]), (ARM_L, [-0.6, 0., 0.3]), (FORE_L, [-1.4, 0., 0.])] },
        Key { t: 0.55, ease: Smooth, drop: 0.03, set: true, pose: &[(CHEST, [-0.3, 0., 0.]), (HEAD, [-0.35, 0., 0.]), (ARM_R, [-0.6, 0., -0.3]), (FORE_R, [-1.4, 0., 0.]), (ARM_L, [-0.6, 0., 0.3]), (FORE_L, [-1.4, 0., 0.])] },
        Key { t: 0.71, ease: Smooth, drop: -0.04, set: true, pose: &[(CHEST, [-0.12, 0., 0.]), (HEAD, [-0.2, 0., 0.]), (ARM_R, [-0.6, 0., -0.3]), (FORE_R, [-1.4, 0., 0.]), (ARM_L, [-0.6, 0., 0.3]), (FORE_L, [-1.4, 0., 0.])] },
        Key { t: 0.9, ease: Smooth, drop: 0.03, set: true, pose: &[(CHEST, [-0.3, 0., 0.]), (HEAD, [-0.35, 0., 0.]), (ARM_R, [-0.6, 0., -0.3]), (FORE_R, [-1.4, 0., 0.]), (ARM_L, [-0.6, 0., 0.3]), (FORE_L, [-1.4, 0., 0.])] },
        Key { t: 1.06, ease: Smooth, drop: -0.04, set: true, pose: &[(CHEST, [-0.12, 0., 0.]), (HEAD, [-0.2, 0., 0.]), (ARM_R, [-0.6, 0., -0.3]), (FORE_R, [-1.4, 0., 0.]), (ARM_L, [-0.6, 0., 0.3]), (FORE_L, [-1.4, 0., 0.])] },
        Key { t: 1.4, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
pub static SITCHAIR: Clip = Clip {
    dur: 9., hit: -1., trail: [0., 0.], hold: true, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.3, ease: Smooth, drop: -0.38, set: true, pose: &[(CHEST, [0.05, 0., 0.]), (ARM_R, [-0.9, 0., -0.05]), (FORE_R, [-0.7, 0., 0.]), (ARM_L, [-0.7, 0., 0.1]), (FORE_L, [-0.8, 0., 0.]), (LEG_L, [-1.5, 0., 0.1]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [-1.5, 0., -0.1]), (SHIN_R, [1.5, 0., 0.])] },
    ],
};
pub static TOAST: Clip = Clip {
    dur: 2.4, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: -0.38, set: true, pose: &[(LEG_L, [-1.5, 0., 0.1]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [-1.5, 0., -0.1]), (SHIN_R, [1.5, 0., 0.])] },
        Key { t: 0.5, ease: Smooth, drop: -0.38, set: true, pose: &[(ARM_R, [-1.25, 0., -0.1]), (FORE_R, [-1.25, 0., 0.]), (LEG_L, [-1.5, 0., 0.1]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [-1.5, 0., -0.1]), (SHIN_R, [1.5, 0., 0.])] },
        Key { t: 1.1, ease: Smooth, drop: -0.38, set: true, pose: &[(ARM_R, [-1.5, 0., 0.3]), (FORE_R, [-1.9, 0., 0.]), (HEAD, [-0.35, 0., 0.]), (LEG_L, [-1.5, 0., 0.1]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [-1.5, 0., -0.1]), (SHIN_R, [1.5, 0., 0.])] },
        Key { t: 1.8, ease: Smooth, drop: -0.38, set: true, pose: &[(ARM_R, [-1.5, 0., 0.3]), (FORE_R, [-1.9, 0., 0.]), (HEAD, [-0.4, 0., 0.]), (LEG_L, [-1.5, 0., 0.1]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [-1.5, 0., -0.1]), (SHIN_R, [1.5, 0., 0.])] },
        Key { t: 2.4, ease: Smooth, drop: -0.38, set: true, pose: &[(LEG_L, [-1.5, 0., 0.1]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [-1.5, 0., -0.1]), (SHIN_R, [1.5, 0., 0.])] },
    ],
};
pub static LUTE: Clip = Clip {
    dur: 1., hit: 0.25, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: true, pose: &[(CHEST, [0.05, 0.2, -0.05]), (HEAD, [0.1, 0.2, -0.12]), (ARM_R, [-0.75, 0.5, 0.3]), (FORE_R, [-1.45, 0., 0.]), (ARM_L, [-0.9, 0., 0.7]), (FORE_L, [-1.3, 0., 0.])] },
        Key { t: 0.25, ease: Smooth, drop: 0.02, set: true, pose: &[(CHEST, [0.05, 0.2, 0.05]), (HEAD, [0.1, 0.2, 0.12]), (ARM_R, [-0.75, 0.5, 0.1]), (FORE_R, [-1.45, 0., 0.]), (ARM_L, [-0.9, 0., 0.7]), (FORE_L, [-1.3, 0., 0.])] },
        Key { t: 0.5, ease: Smooth, drop: 0., set: true, pose: &[(CHEST, [0.05, 0.2, -0.05]), (HEAD, [0.1, 0.2, -0.12]), (ARM_R, [-0.75, 0.5, 0.3]), (FORE_R, [-1.45, 0., 0.]), (ARM_L, [-0.9, 0., 0.7]), (FORE_L, [-1.3, 0., 0.])] },
        Key { t: 0.75, ease: Smooth, drop: 0.02, set: true, pose: &[(CHEST, [0.05, 0.2, 0.05]), (HEAD, [0.1, 0.2, 0.12]), (ARM_R, [-0.75, 0.5, 0.1]), (FORE_R, [-1.45, 0., 0.]), (ARM_L, [-0.9, 0., 0.7]), (FORE_L, [-1.3, 0., 0.])] },
        Key { t: 1., ease: Smooth, drop: 0., set: true, pose: &[(CHEST, [0.05, 0.2, -0.05]), (HEAD, [0.1, 0.2, -0.12]), (ARM_R, [-0.75, 0.5, 0.3]), (FORE_R, [-1.45, 0., 0.]), (ARM_L, [-0.9, 0., 0.7]), (FORE_L, [-1.3, 0., 0.])] },
    ],
};
pub static DIE2: Clip = Clip {
    dur: 1., hit: -1., trail: [0., 0.], hold: true, repeat: false, flip: 0., fall: -1.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.25, ease: Smooth, drop: -0.35, set: true, pose: &[(CHEST, [0.5, -0.2, 0.]), (HEAD, [0.4, 0., 0.]), (ARM_R, [-0.7, 0., -0.4]), (ARM_L, [-0.8, 0., 0.3]), (LEG_L, [-0.8, 0., 0.]), (SHIN_L, [1.4, 0., 0.]), (LEG_R, [-0.4, 0., 0.]), (SHIN_R, [1.3, 0., 0.])] },
        Key { t: 0.8, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.1, 0., 0.]), (HEAD, [0.1, 0.5, 0.]), (ARM_R, [-1.9, 0., -0.6]), (ARM_L, [-2.2, 0., 0.5]), (LEG_L, [0.05, 0., 0.1]), (SHIN_L, [0.2, 0., 0.]), (LEG_R, [0.1, 0., -0.15]), (WEAPON, [2.2, 0., 0.8])] },
    ],
};
pub static SIT: Clip = Clip {
    dur: 9., hit: -1., trail: [0., 0.], hold: true, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.4, ease: Smooth, drop: -0.55, set: true, pose: &[(CHEST, [0.25, 0., 0.]), (ARM_R, [-0.8, 0., -0.1]), (FORE_R, [-0.7, 0., 0.]), (ARM_L, [-0.8, 0., 0.1]), (FORE_L, [-0.7, 0., 0.]), (LEG_L, [-1.6, 0., 0.2]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [-1.6, 0., -0.2]), (SHIN_R, [1.5, 0., 0.])] },
    ],
};
/// Both hands into a wagon, and something out of it or onto it. The knees stay as they are.
pub static TAKE: Clip = Clip {
    dur: 1.5, hit: 0.75, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.55, ease: Smooth, drop: -0.04, set: false, pose: &[(CHEST, [0.52, 0., 0.]), (HEAD, [0.12, 0., 0.]), (ARM_R, [-1.45, 0.1, -0.05]), (FORE_R, [-0.42, 0., 0.]), (ARM_L, [-1.45, -0.1, 0.05]), (FORE_L, [-0.42, 0., 0.]), (LEG_L, [-0.35, 0., 0.]), (SHIN_L, [0.3, 0., 0.]), (LEG_R, [0.14, 0., 0.]), (SHIN_R, [0.12, 0., 0.])] },
        Key { t: 0.85, ease: Smooth, drop: -0.05, set: false, pose: &[(CHEST, [0.5, 0., 0.]), (HEAD, [0.15, 0., 0.]), (ARM_R, [-1.4, 0.12, -0.05]), (FORE_R, [-0.5, 0., 0.]), (ARM_L, [-1.4, -0.12, 0.05]), (FORE_L, [-0.5, 0., 0.]), (LEG_L, [-0.35, 0., 0.]), (SHIN_L, [0.32, 0., 0.]), (LEG_R, [0.14, 0., 0.]), (SHIN_R, [0.12, 0., 0.])] },
        Key { t: 1.5, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
/// Down with bent knees and a straight back, to put something on the ground or to take it from there.
pub static SETDOWN: Clip = Clip {
    dur: 1.6, hit: 0.8, trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0.,
    spin: [0., 0., 0.],
    keys: &[
        Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[] },
        Key { t: 0.65, ease: Smooth, drop: -0.30, set: false, pose: &[(CHEST, [0.72, 0., 0.]), (HEAD, [0.05, 0., 0.]), (ARM_R, [-0.95, 0.1, -0.05]), (FORE_R, [-0.35, 0., 0.]), (ARM_L, [-0.95, -0.1, 0.05]), (FORE_L, [-0.35, 0., 0.]), (LEG_L, [-1.25, 0., 0.12]), (SHIN_L, [1.45, 0., 0.]), (LEG_R, [-0.75, 0., -0.12]), (SHIN_R, [1.35, 0., 0.])] },
        Key { t: 0.95, ease: Smooth, drop: -0.30, set: false, pose: &[(CHEST, [0.74, 0., 0.]), (HEAD, [0.05, 0., 0.]), (ARM_R, [-0.95, 0.14, -0.05]), (FORE_R, [-0.3, 0., 0.]), (ARM_L, [-0.95, -0.14, 0.05]), (FORE_L, [-0.3, 0., 0.]), (LEG_L, [-1.25, 0., 0.12]), (SHIN_L, [1.45, 0., 0.]), (LEG_R, [-0.75, 0., -0.12]), (SHIN_R, [1.35, 0., 0.])] },
        Key { t: 1.6, ease: Smooth, drop: 0., set: false, pose: &[] },
    ],
};
