//! Small gestures that were not in the first game: what people do with their hands while they listen, wait and think.

use super::anim::{Clip, Ease::*, Key};
use super::rig::*;

type Set = &'static [(usize, [f32; 3])];
const fn key(t: f32, pose: Set) -> Key {
    Key { t, ease: Smooth, drop: 0., set: false, pose }
}
const fn calm(dur: f32, keys: &'static [Key]) -> Clip {
    Clip { dur, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 0., spin: [0., 0., 0.], keys }
}
/// Hands to the fire, and then rubbed.
pub static WARM: Clip = calm(6.4, &[
    key(0., &[]),
    key(0.7, &[(CHEST, [0.13, 0., 0.]), (HEAD, [0.12, 0., 0.]), (ARM_R, [-0.80, 0., -0.02]), (FORE_R, [-0.62, 0., 0.]), (HAND_R, [-0.45, 0., 0.]), (ARM_L, [-0.80, 0., 0.02]), (FORE_L, [-0.62, 0., 0.]), (HAND_L, [-0.45, 0., 0.])]),
    key(3.0, &[(CHEST, [0.15, 0.03, 0.]), (HEAD, [0.14, 0., 0.]), (ARM_R, [-0.86, 0., -0.05]), (FORE_R, [-0.54, 0., 0.]), (HAND_R, [-0.50, 0., 0.]), (ARM_L, [-0.76, 0., 0.05]), (FORE_L, [-0.66, 0., 0.]), (HAND_L, [-0.40, 0., 0.])]),
    key(3.7, &[(CHEST, [0.10, 0., 0.]), (HEAD, [0.16, 0., 0.]), (ARM_R, [-0.62, 0.30, 0.]), (FORE_R, [-1.30, 0., 0.10]), (ARM_L, [-0.62, -0.30, 0.]), (FORE_L, [-1.30, 0., -0.10])]),
    key(4.1, &[(CHEST, [0.10, 0., 0.]), (HEAD, [0.16, 0., 0.]), (ARM_R, [-0.72, 0.30, 0.]), (FORE_R, [-1.22, 0., 0.10]), (ARM_L, [-0.54, -0.30, 0.]), (FORE_L, [-1.38, 0., -0.10])]),
    key(4.5, &[(CHEST, [0.10, 0., 0.]), (HEAD, [0.16, 0., 0.]), (ARM_R, [-0.54, 0.30, 0.]), (FORE_R, [-1.38, 0., 0.10]), (ARM_L, [-0.72, -0.30, 0.]), (FORE_L, [-1.22, 0., -0.10])]),
    key(5.4, &[(CHEST, [0.13, 0., 0.]), (HEAD, [0.12, 0., 0.]), (ARM_R, [-0.80, 0., -0.02]), (FORE_R, [-0.62, 0., 0.]), (HAND_R, [-0.45, 0., 0.]), (ARM_L, [-0.80, 0., 0.02]), (FORE_L, [-0.62, 0., 0.]), (HAND_L, [-0.45, 0., 0.])]),
    key(6.4, &[]),
]);
/// A hand at the chin and the other under the elbow.
pub static THINK: Clip = calm(4.6, &[
    key(0., &[]),
    key(0.7, &[(CHEST, [0.03, 0.05, 0.]), (HEAD, [0.10, 0.12, 0.07]), (ARM_R, [-0.46, 0.36, 0.04]), (FORE_R, [-2.26, 0., 0.]), (HAND_R, [0.25, 0., 0.]), (ARM_L, [-0.34, -0.55, -0.06]), (FORE_L, [-1.42, 0., -0.10])]),
    key(2.4, &[(CHEST, [0.03, 0.08, 0.]), (HEAD, [0.02, 0.22, 0.10]), (ARM_R, [-0.46, 0.36, 0.04]), (FORE_R, [-2.26, 0., 0.]), (HAND_R, [0.25, 0., 0.]), (ARM_L, [-0.34, -0.55, -0.06]), (FORE_L, [-1.42, 0., -0.10])]),
    key(3.7, &[(CHEST, [0.04, 0., 0.]), (HEAD, [0.14, -0.10, 0.02]), (ARM_R, [-0.46, 0.36, 0.04]), (FORE_R, [-2.26, 0., 0.]), (HAND_R, [0.25, 0., 0.]), (ARM_L, [-0.34, -0.55, -0.06]), (FORE_L, [-1.42, 0., -0.10])]),
    key(4.6, &[]),
]);
pub static SHRUG: Clip = calm(1.5, &[
    key(0., &[]),
    key(0.35, &[(CHEST, [-0.04, 0., 0.]), (HEAD, [-0.04, 0., 0.16]), (ARM_R, [-0.30, 0., -0.42]), (FORE_R, [-1.20, 0., -0.55]), (ARM_L, [-0.30, 0., 0.42]), (FORE_L, [-1.20, 0., 0.55])]),
    key(0.9, &[(CHEST, [-0.04, 0., 0.]), (HEAD, [0., 0., 0.18]), (ARM_R, [-0.32, 0., -0.45]), (FORE_R, [-1.24, 0., -0.58]), (ARM_L, [-0.32, 0., 0.45]), (FORE_L, [-1.24, 0., 0.58])]),
    key(1.5, &[]),
]);
/// Over there! With a bent elbow and an open hand, the way one shows somebody the way.
pub static POINT: Clip = calm(2.0, &[
    key(0., &[]),
    key(0.4, &[(CHEST, [0., -0.12, 0.]), (HEAD, [-0.02, -0.16, 0.]), (ARM_R, [-0.42, 0., -0.42]), (FORE_R, [-1.02, 0., -0.50]), (HAND_R, [0., 0., -0.20])]),
    key(1.4, &[(CHEST, [0., -0.14, 0.]), (HEAD, [-0.02, 0.16, 0.]), (ARM_R, [-0.46, 0., -0.46]), (FORE_R, [-0.96, 0., -0.56]), (HAND_R, [0., 0., -0.26])]),
    key(2.0, &[]),
]);
pub static BOW: Clip = calm(1.9, &[
    key(0., &[]),
    key(0.6, &[(CHEST, [0.52, 0., 0.]), (HEAD, [0.26, 0., 0.]), (ARM_R, [-0.62, 0.42, 0.]), (FORE_R, [-1.30, 0., 0.])]),
    key(1.1, &[(CHEST, [0.52, 0., 0.]), (HEAD, [0.26, 0., 0.]), (ARM_R, [-0.62, 0.42, 0.]), (FORE_R, [-1.30, 0., 0.])]),
    key(1.9, &[]),
]);
/// Polite applause, a few claps.
pub static CLAPPED: Clip = calm(2.2, &[
    key(0., &[]),
    key(0.4, &[(ARM_R, [-0.66, 0., -0.06]), (FORE_R, [-1.18, 0., 0.12]), (ARM_L, [-0.66, 0., 0.06]), (FORE_L, [-1.18, 0., -0.12])]),
    key(0.6, &[(ARM_R, [-0.66, 0.30, -0.06]), (FORE_R, [-1.18, 0., 0.42]), (ARM_L, [-0.66, -0.30, 0.06]), (FORE_L, [-1.18, 0., -0.42])]),
    key(0.8, &[(ARM_R, [-0.66, 0., -0.06]), (FORE_R, [-1.18, 0., 0.12]), (ARM_L, [-0.66, 0., 0.06]), (FORE_L, [-1.18, 0., -0.12])]),
    key(1.0, &[(ARM_R, [-0.66, 0.30, -0.06]), (FORE_R, [-1.18, 0., 0.42]), (ARM_L, [-0.66, -0.30, 0.06]), (FORE_L, [-1.18, 0., -0.42])]),
    key(1.2, &[(ARM_R, [-0.66, 0., -0.06]), (FORE_R, [-1.18, 0., 0.12]), (ARM_L, [-0.66, 0., 0.06]), (FORE_L, [-1.18, 0., -0.12])]),
    key(1.4, &[(ARM_R, [-0.66, 0.30, -0.06]), (FORE_R, [-1.18, 0., 0.42]), (ARM_L, [-0.66, -0.30, 0.06]), (FORE_L, [-1.18, 0., -0.42])]),
    key(2.2, &[]),
]);
/// Down on one knee, busy with something that grows.
pub static TEND: Clip = calm(6.0, &[
    key(0., &[]),
    Key { t: 0.9, ease: Smooth, drop: -0.42, set: true, pose: KNEEL },
    Key { t: 1.6, ease: Smooth, drop: -0.42, set: true, pose: PLUCK },
    Key { t: 2.3, ease: Smooth, drop: -0.42, set: true, pose: KNEEL },
    Key { t: 3.0, ease: Smooth, drop: -0.43, set: true, pose: PLUCK },
    Key { t: 3.8, ease: Smooth, drop: -0.42, set: true, pose: KNEEL },
    Key { t: 4.5, ease: Smooth, drop: -0.43, set: true, pose: PLUCK },
    Key { t: 5.0, ease: Smooth, drop: -0.42, set: true, pose: KNEEL },
    key(6.0, &[]),
]);
/// On one knee with the hands on the other, for as long as somebody stays there.
pub static KNEELING: Clip = Clip { dur: 0.9, hit: -1., trail: [0., 0.], hold: true, repeat: false, flip: 0., fall: 0., spin: [0., 0., 0.], keys: &[
    key(0., &[]),
    Key { t: 0.9, ease: Smooth, drop: -0.42, set: true, pose: &[(CHEST, [0.10, 0., 0.]), (HEAD, [0.04, 0., 0.]), (ARM_L, [-0.62, -0.10, 0.]), (FORE_L, [-0.72, 0., 0.]), (HAND_L, [-0.30, 0., 0.]), (ARM_R, [-0.70, 0.42, -0.05]), (FORE_R, [-0.86, 0., 0.]), (HAND_R, [-0.20, 0., 0.]), (LEG_L, [-1.4, 0., 0.]), (SHIN_L, [1.45, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [1.6, 0., 0.])] },
] };
const KNEEL: Set = &[(CHEST, [0.55, 0., 0.]), (HEAD, [0.22, 0., 0.]), (ARM_L, [-0.95, 0., 0.]), (FORE_L, [-0.55, 0., 0.]), (ARM_R, [-0.90, 0., -0.05]), (FORE_R, [-0.60, 0., 0.]), (LEG_L, [-1.4, 0., 0.]), (SHIN_L, [1.7, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [1.6, 0., 0.])];
const PLUCK: Set = &[(CHEST, [0.78, 0.06, 0.]), (HEAD, [0.16, 0., 0.]), (ARM_L, [-1.05, 0.12, 0.]), (FORE_L, [-0.30, 0., 0.]), (ARM_R, [-1.12, -0.12, -0.05]), (FORE_R, [-0.22, 0., 0.]), (LEG_L, [-1.4, 0., 0.]), (SHIN_L, [1.7, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [1.6, 0., 0.])];
/// Plays a lute: the elbow over its body, the hand on the strings, and the other round the neck.
pub static STRUM: Clip = Clip { dur: 1.0, hit: 0.25, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0., spin: [0., 0., 0.], keys: &[
    Key { t: 0., ease: Smooth, drop: 0., set: false, pose: DOWN },
    Key { t: 0.25, ease: Smooth, drop: 0.012, set: false, pose: UP },
    Key { t: 0.5, ease: Smooth, drop: 0., set: false, pose: DOWN },
    Key { t: 0.75, ease: Smooth, drop: 0.012, set: false, pose: UP },
    Key { t: 1.0, ease: Smooth, drop: 0., set: false, pose: DOWN },
] };
const DOWN: Set = &[(CHEST, [0.05, 0.10, -0.03]), (HEAD, [0.14, 0.18, -0.07]), (ARM_R, [-0.22, 0.95, -0.22]), (FORE_R, [-1.42, 0., 0.]), (HAND_R, [0.20, 0., 0.]), (ARM_L, [-0.50, 0.05, 0.42]), (FORE_L, [-1.62, 0., 0.]), (HAND_L, [-0.1, 0., 0.])];
const UP: Set = &[(CHEST, [0.05, 0.10, 0.03]), (HEAD, [0.10, 0.18, 0.07]), (ARM_R, [-0.27, 0.95, -0.22]), (FORE_R, [-1.56, 0., 0.]), (HAND_R, [-0.15, 0., 0.]), (ARM_L, [-0.50, 0.05, 0.42]), (FORE_L, [-1.62, 0., 0.]), (HAND_L, [-0.1, 0., 0.])];
/// Hammer and anvil. The head comes down before the hand has stopped.
pub static FORGE: Clip = Clip { dur: 1.25, hit: 0.62, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0., spin: [0., 0., 0.], keys: &[
    Key { t: 0., ease: Smooth, drop: 0., set: false, pose: REST },
    Key { t: 0.45, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.02, -0.16, 0.]), (ARM_R, [-1.75, 0.05, -0.18]), (FORE_R, [-1.25, 0., 0.]), (WEAPON, [0.95, 0., 0.]), (ARM_L, [-0.72, 0., -0.05]), (FORE_L, [-0.62, 0., 0.]), (HEAD, [0.26, 0.10, 0.])] },
    Key { t: 0.62, ease: Snap, drop: 0., set: false, pose: &[(CHEST, [0.30, 0.10, 0.]), (ARM_R, [-0.78, 0.18, 0.02]), (FORE_R, [-0.38, 0., 0.]), (WEAPON, [2.25, 0., 0.]), (ARM_L, [-0.72, 0., -0.05]), (FORE_L, [-0.62, 0., 0.]), (HEAD, [0.32, -0.04, 0.])] },
    Key { t: 0.78, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.26, 0.08, 0.]), (ARM_R, [-0.90, 0.16, 0.02]), (FORE_R, [-0.50, 0., 0.]), (WEAPON, [2.05, 0., 0.]), (ARM_L, [-0.72, 0., -0.05]), (FORE_L, [-0.62, 0., 0.]), (HEAD, [0.32, -0.04, 0.])] },
    Key { t: 1.25, ease: Smooth, drop: 0., set: false, pose: REST },
] };
const REST: Set = &[(CHEST, [0.18, 0., 0.]), (ARM_R, [-0.95, 0.12, 0.]), (FORE_R, [-0.72, 0., 0.]), (WEAPON, [1.70, 0., 0.]), (ARM_L, [-0.72, 0., -0.05]), (FORE_L, [-0.62, 0., 0.]), (HEAD, [0.30, 0., 0.])];
/// A cloth over a table, round and round.
pub static SCRUB: Clip = Clip { dur: 1.5, hit: 0.75, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0., spin: [0., 0., 0.], keys: &[
    Key { t: 0., ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.24, 0.02, 0.]), (HEAD, [0.24, 0., 0.]), (ARM_R, [-0.78, 0.02, 0.]), (FORE_R, [-0.42, 0., 0.]), (HAND_R, [-0.42, 0., 0.]), (ARM_L, [-0.52, 0., 0.10]), (FORE_L, [-0.46, 0., 0.]), (HAND_L, [-0.50, 0., 0.])] },
    Key { t: 0.375, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.26, 0.10, 0.]), (HEAD, [0.24, 0.06, 0.]), (ARM_R, [-0.96, 0.22, 0.]), (FORE_R, [-0.24, 0., 0.]), (HAND_R, [-0.42, 0., 0.]), (ARM_L, [-0.52, 0., 0.10]), (FORE_L, [-0.46, 0., 0.]), (HAND_L, [-0.50, 0., 0.])] },
    Key { t: 0.75, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.24, 0.02, 0.]), (HEAD, [0.24, 0.02, 0.]), (ARM_R, [-0.82, 0.36, 0.]), (FORE_R, [-0.42, 0., 0.]), (HAND_R, [-0.42, 0., 0.]), (ARM_L, [-0.52, 0., 0.10]), (FORE_L, [-0.46, 0., 0.]), (HAND_L, [-0.50, 0., 0.])] },
    Key { t: 1.125, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.21, -0.04, 0.]), (HEAD, [0.24, -0.04, 0.]), (ARM_R, [-0.62, 0.16, 0.]), (FORE_R, [-0.62, 0., 0.]), (HAND_R, [-0.42, 0., 0.]), (ARM_L, [-0.52, 0., 0.10]), (FORE_L, [-0.46, 0., 0.]), (HAND_L, [-0.50, 0., 0.])] },
    Key { t: 1.5, ease: Smooth, drop: 0., set: false, pose: &[(CHEST, [0.24, 0.02, 0.]), (HEAD, [0.24, 0., 0.]), (ARM_R, [-0.78, 0.02, 0.]), (FORE_R, [-0.42, 0., 0.]), (HAND_R, [-0.42, 0., 0.]), (ARM_L, [-0.52, 0., 0.10]), (FORE_L, [-0.46, 0., 0.]), (HAND_L, [-0.50, 0., 0.])] },
] };
/// Writes on a table: the hand goes along the line in small movements, and back to the next one.
pub static PEN: Clip = Clip { dur: 3.6, hit: 1.8, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0., spin: [0., 0., 0.], keys: &[
    Key { t: 0., ease: Smooth, drop: 0., set: false, pose: LINE0 },
    Key { t: 0.6, ease: Smooth, drop: 0., set: false, pose: LINE1 },
    Key { t: 1.1, ease: Smooth, drop: 0., set: false, pose: LINE2 },
    Key { t: 1.6, ease: Smooth, drop: 0., set: false, pose: LINE1 },
    Key { t: 2.2, ease: Smooth, drop: 0., set: false, pose: LINE3 },
    Key { t: 2.8, ease: Smooth, drop: 0., set: false, pose: LINE2 },
    Key { t: 3.6, ease: Smooth, drop: 0., set: false, pose: LINE0 },
] };
const LINE0: Set = &[(CHEST, [0.22, 0., 0.]), (HEAD, [0.32, 0.07, 0.03]), (ARM_R, [-0.62, 0.46, 0.]), (FORE_R, [-0.92, 0., 0.]), (HAND_R, [0.10, 0., 0.]), (ARM_L, [-0.60, -0.42, 0.]), (FORE_L, [-0.88, 0., 0.]), (HAND_L, [-0.25, 0., 0.])];
const LINE1: Set = &[(CHEST, [0.22, 0., 0.]), (HEAD, [0.33, 0.02, 0.03]), (ARM_R, [-0.64, 0.38, 0.]), (FORE_R, [-0.88, 0., 0.]), (HAND_R, [0.02, 0., 0.]), (ARM_L, [-0.60, -0.42, 0.]), (FORE_L, [-0.88, 0., 0.]), (HAND_L, [-0.25, 0., 0.])];
const LINE2: Set = &[(CHEST, [0.22, 0., 0.]), (HEAD, [0.32, -0.02, 0.03]), (ARM_R, [-0.62, 0.31, 0.]), (FORE_R, [-0.93, 0., 0.]), (HAND_R, [0.12, 0., 0.]), (ARM_L, [-0.60, -0.42, 0.]), (FORE_L, [-0.88, 0., 0.]), (HAND_L, [-0.25, 0., 0.])];
const LINE3: Set = &[(CHEST, [0.22, 0., 0.]), (HEAD, [0.33, -0.05, 0.02]), (ARM_R, [-0.65, 0.24, 0.]), (FORE_R, [-0.87, 0., 0.]), (HAND_R, [0.02, 0., 0.]), (ARM_L, [-0.60, -0.42, 0.]), (FORE_L, [-0.88, 0., 0.]), (HAND_L, [-0.25, 0., 0.])];
/// A mug at the table: up, a word to the others, a good mouthful, and down again.
pub static SUP: Clip = calm(3.4, &[
    Key { t: 0., ease: Smooth, drop: -0.38, set: true, pose: SEATED },
    Key { t: 0.7, ease: Smooth, drop: -0.38, set: true, pose: &[(CHEST, [0.02, 0., 0.]), (ARM_R, [-1.20, 0.10, -0.05]), (FORE_R, [-0.95, 0., 0.]), (HAND_R, [0.1, 0., 0.]), (ARM_L, [-0.7, 0., 0.1]), (FORE_L, [-0.8, 0., 0.]), (LEG_L, [-1.5, 0., 0.1]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [-1.5, 0., -0.1]), (SHIN_R, [1.5, 0., 0.])] },
    Key { t: 1.5, ease: Smooth, drop: -0.38, set: true, pose: &[(CHEST, [-0.03, 0., 0.]), (HEAD, [-0.14, -0.05, 0.]), (ARM_R, [-0.92, 0.62, 0.10]), (FORE_R, [-2.06, 0., 0.]), (HAND_R, [-0.1, 0., 0.]), (ARM_L, [-0.7, 0., 0.1]), (FORE_L, [-0.8, 0., 0.]), (LEG_L, [-1.5, 0., 0.1]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [-1.5, 0., -0.1]), (SHIN_R, [1.5, 0., 0.])] },
    Key { t: 2.4, ease: Smooth, drop: -0.38, set: true, pose: &[(CHEST, [-0.06, 0., 0.]), (HEAD, [-0.26, -0.05, 0.]), (ARM_R, [-1.04, 0.62, 0.10]), (FORE_R, [-2.10, 0., 0.]), (HAND_R, [-0.2, 0., 0.]), (ARM_L, [-0.7, 0., 0.1]), (FORE_L, [-0.8, 0., 0.]), (LEG_L, [-1.5, 0., 0.1]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [-1.5, 0., -0.1]), (SHIN_R, [1.5, 0., 0.])] },
    Key { t: 3.4, ease: Smooth, drop: -0.38, set: true, pose: SEATED },
]);
const SEATED: Set = &[(CHEST, [0.05, 0., 0.]), (ARM_R, [-0.9, 0., -0.05]), (FORE_R, [-0.7, 0., 0.]), (ARM_L, [-0.7, 0., 0.1]), (FORE_L, [-0.8, 0., 0.]), (LEG_L, [-1.5, 0., 0.1]), (SHIN_L, [1.5, 0., 0.]), (LEG_R, [-1.5, 0., -0.1]), (SHIN_R, [1.5, 0., 0.])];
/// Lies there, comes to, props up on the elbows, gets a knee under and stands. It begins on the ground, where a fall ends.
pub static RISE: Clip = Clip { dur: 4.5, hit: -1., trail: [0., 0.], hold: false, repeat: false, flip: 0., fall: 2., spin: [0., 0., 0.], keys: &[
    Key { t: 0., ease: Smooth, drop: 0., set: true, pose: FLAT },
    Key { t: 1.6, ease: Smooth, drop: 0., set: true, pose: FLAT },
    Key { t: 1.95, ease: Smooth, drop: 0., set: true, pose: &[(CHEST, [0.10, 0., 0.]), (HEAD, [0.42, -0.1, 0.]), (ARM_R, [0.25, 0., -0.70]), (FORE_R, [-1.10, 0., 0.]), (ARM_L, [0.10, 0., 0.65]), (FORE_L, [-0.90, 0., 0.]), (LEG_L, [-0.55, 0., 0.12]), (SHIN_L, [0.95, 0., 0.]), (LEG_R, [-0.15, 0., -0.12]), (SHIN_R, [0.30, 0., 0.]), (WEAPON, [1.6, 0., 0.4])] },
    Key { t: 2.6, ease: Smooth, drop: -0.60, set: true, pose: &[(CHEST, [0.70, 0.10, 0.]), (HEAD, [0.30, 0., 0.]), (ARM_R, [0.55, 0., -0.45]), (FORE_R, [-0.45, 0., 0.]), (ARM_L, [-0.55, 0., 0.25]), (FORE_L, [-0.75, 0., 0.]), (LEG_L, [-1.55, 0., 0.10]), (SHIN_L, [1.85, 0., 0.]), (LEG_R, [-0.95, 0., -0.08]), (SHIN_R, [1.75, 0., 0.]), (WEAPON, [1.2, 0., 0.2])] },
    Key { t: 3.15, ease: Smooth, drop: -0.42, set: true, pose: &[(CHEST, [0.62, 0.12, 0.]), (HEAD, [0.10, 0., 0.]), (ARM_R, [-0.35, 0., -0.12]), (FORE_R, [-0.35, 0., 0.]), (ARM_L, [-0.85, 0., 0.05]), (FORE_L, [-0.75, 0., 0.]), (LEG_L, [-1.4, 0., 0.]), (SHIN_L, [1.7, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [1.6, 0., 0.]), (WEAPON, [1.0, 0., 0.])] },
    Key { t: 3.5, ease: Smooth, drop: -0.40, set: true, pose: &[(CHEST, [0.55, 0.06, 0.]), (HEAD, [-0.12, 0., 0.]), (ARM_R, [-0.30, 0., -0.12]), (FORE_R, [-0.35, 0., 0.]), (ARM_L, [-0.95, 0., 0.02]), (FORE_L, [-0.62, 0., 0.]), (LEG_L, [-1.4, 0., 0.]), (SHIN_L, [1.7, 0., 0.]), (LEG_R, [0.1, 0., 0.]), (SHIN_R, [1.6, 0., 0.]), (WEAPON, [0.8, 0., 0.])] },
    Key { t: 4.5, ease: Smooth, drop: 0., set: false, pose: &[] },
] };
const FLAT: Set = &[(CHEST, [-0.12, 0., 0.]), (HEAD, [-0.2, 0.3, 0.]), (ARM_R, [-0.4, 0., -1.3]), (ARM_L, [-0.2, 0., 1.2]), (LEG_L, [-0.25, 0., 0.15]), (SHIN_L, [0.35, 0., 0.]), (LEG_R, [0.05, 0., -0.2]), (WEAPON, [2.2, 0., 0.8])];
/// A small harp against the chest: one hand and then the other among the strings.
pub static HARPING: Clip = Clip { dur: 1.6, hit: 0.4, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0., spin: [0., 0., 0.], keys: &[
    Key { t: 0., ease: Smooth, drop: 0., set: false, pose: PLUCK_R },
    Key { t: 0.4, ease: Smooth, drop: 0., set: false, pose: PLUCK_N },
    Key { t: 0.8, ease: Smooth, drop: 0., set: false, pose: PLUCK_L },
    Key { t: 1.2, ease: Smooth, drop: 0., set: false, pose: PLUCK_N },
    Key { t: 1.6, ease: Smooth, drop: 0., set: false, pose: PLUCK_R },
] };
const PLUCK_N: Set = &[(CHEST, [0.02, 0., 0.]), (HEAD, [0.14, 0.10, 0.04]), (ARM_R, [-0.62, 0.42, -0.06]), (FORE_R, [-1.32, 0., 0.]), (HAND_R, [0.10, 0., 0.]), (ARM_L, [-0.72, -0.42, 0.06]), (FORE_L, [-1.22, 0., 0.]), (HAND_L, [0.10, 0., 0.])];
const PLUCK_R: Set = &[(CHEST, [0.02, 0.03, 0.]), (HEAD, [0.16, 0.13, 0.06]), (ARM_R, [-0.70, 0.46, -0.06]), (FORE_R, [-1.44, 0., 0.]), (HAND_R, [-0.18, 0., 0.]), (ARM_L, [-0.70, -0.40, 0.06]), (FORE_L, [-1.18, 0., 0.]), (HAND_L, [0.16, 0., 0.])];
const PLUCK_L: Set = &[(CHEST, [0.02, -0.03, 0.]), (HEAD, [0.12, 0.07, 0.02]), (ARM_R, [-0.60, 0.40, -0.06]), (FORE_R, [-1.26, 0., 0.]), (HAND_R, [0.16, 0., 0.]), (ARM_L, [-0.80, -0.46, 0.06]), (FORE_L, [-1.34, 0., 0.]), (HAND_L, [-0.18, 0., 0.])];
/// A flute straight out from the lips, with both hands on it.
pub static PIPING: Clip = Clip { dur: 2.8, hit: 0.7, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0., spin: [0., 0., 0.], keys: &[
    Key { t: 0., ease: Smooth, drop: 0., set: false, pose: PIPE_A },
    Key { t: 1.4, ease: Smooth, drop: 0., set: false, pose: PIPE_B },
    Key { t: 2.8, ease: Smooth, drop: 0., set: false, pose: PIPE_A },
] };
const PIPE_A: Set = &[(CHEST, [-0.02, 0.05, 0.02]), (HEAD, [0.10, 0., 0.03]), (ARM_R, [-0.52, 0.56, -0.04]), (FORE_R, [-1.72, 0., 0.]), (HAND_R, [0.12, 0., 0.]), (ARM_L, [-0.66, -0.58, 0.04]), (FORE_L, [-1.92, 0., 0.]), (HAND_L, [0.12, 0., 0.])];
const PIPE_B: Set = &[(CHEST, [0.03, -0.05, -0.02]), (HEAD, [0.15, 0., -0.03]), (ARM_R, [-0.56, 0.56, -0.04]), (FORE_R, [-1.70, 0., 0.]), (HAND_R, [0.05, 0., 0.]), (ARM_L, [-0.70, -0.58, 0.04]), (FORE_L, [-1.90, 0., 0.]), (HAND_L, [0.05, 0., 0.])];
/// A drum in the left hand and the right one on the skin.
pub static DRUMMING: Clip = Clip { dur: 0.57, hit: 0.12, trail: [0., 0.], hold: false, repeat: true, flip: 0., fall: 0., spin: [0., 0., 0.], keys: &[
    Key { t: 0., ease: Smooth, drop: 0., set: false, pose: BEAT_OUT },
    Key { t: 0.14, ease: Snap, drop: -0.012, set: false, pose: BEAT_ON },
    Key { t: 0.34, ease: Smooth, drop: 0.008, set: false, pose: BEAT_OUT },
    Key { t: 0.57, ease: Smooth, drop: 0., set: false, pose: BEAT_OUT },
] };
const BEAT_OUT: Set = &[(CHEST, [0.04, 0.10, 0.02]), (HEAD, [0.05, 0., 0.05]), (ARM_R, [-0.66, 0.22, -0.16]), (FORE_R, [-1.28, 0., 0.]), (HAND_R, [-0.20, 0., 0.]), (ARM_L, [-0.72, -0.10, 0.10]), (FORE_L, [-1.42, 0., 0.]), (HAND_L, [0., 0., 0.])];
const BEAT_ON: Set = &[(CHEST, [0.06, 0.14, 0.02]), (HEAD, [0.11, 0., 0.05]), (ARM_R, [-0.72, 0.52, -0.10]), (FORE_R, [-1.30, 0., 0.]), (HAND_R, [0.25, 0., 0.]), (ARM_L, [-0.74, -0.12, 0.10]), (FORE_L, [-1.44, 0., 0.]), (HAND_L, [0., 0., 0.])];

/// Nobody holds out one stiff arm with a flat hand, forwards or upwards: that is a greeting that does not belong in here.
/// Whoever waves, points or toasts does it with a bent elbow. With both arms up it is joy, and with something in the hand
/// it is work.
#[test]
fn nobody_raises_a_stiff_arm() {
    use super::anim::{Anim, Gait, Stance};
    use super::clips::*;
    use ink::*;
    let people = [&WAVE, &NOD, &TALK1, &TALK2, &SALUTE, &LOOK, &STRETCH, &INSPECT, &COWER, &CHEER, &CLAPPING, &LAUGH, &TOAST, &SITCHAIR, &SIT, &STUN, &HURT, &DROP,
        &WARM, &THINK, &SHRUG, &POINT, &BOW, &CLAPPED, &TEND, &SUP, &KNEELING, &TAKE, &SETDOWN];
    for (n, c) in people.into_iter().enumerate() {
        for (female, speed) in [(true, 0.0), (false, 0.0), (true, 2.0)] {
            let mut a = Anim::new(female, Stance::None, 0.3);
            a.play(c, 1.0);
            let (dt, mut held) = (1.0 / 60.0, [0.0f32; 2]);
            for i in 0..(c.dur * 60.0) as usize {
                let (q, ..) = a.update(dt, i as f32 * dt, Gait { speed, ..Default::default() });
                let chest = q[HIPS] * q[CHEST];
                // how high the upper arm points, and how straight the arm is
                let arm = |b: usize| {
                    let (up, fore) = (chest * q[b], chest * q[b] * q[b + 1]);
                    let (u, f) = (up.rot(-Vec3::Y), fore.rot(-Vec3::Y));
                    (u.y.min(f.y), u.dot(f))
                };
                let (l, r) = (arm(ARM_L), arm(ARM_R));
                for (k, (one, other)) in [(l, r), (r, l)].into_iter().enumerate() {
                    let stiff = one.0 > -0.26 && one.1 > 0.88 && other.0 < -0.26;
                    held[k] = if stiff { held[k] + dt } else { 0.0 };
                    assert!(held[k] < 0.12, "gesture {n} holds out a stiff arm at {:.2} s", i as f32 * dt);
                }
            }
        }
    }
}
