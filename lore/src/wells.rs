//! The stairs down into the dungeons, and between their floors. All of them are built alike: a flight down, a turn, a
//! short flight, another turn, and a last flight to a door.
//!
//! The floors lie far to the east of the land, so every stairwell stands in two places at once: where one goes in at the
//! top, and where one comes out at the bottom. Half way down, where neither door can be seen, whoever walks there goes on
//! in the other one. Both have the very same steps, so there is nothing to notice.
//!
//! Places in a stairwell are told from the middle of the upper door: `x` to the side, `y` up, `z` straight in.

use crate::prey::number;
use crate::tables::DUNGEONS;
use std::sync::LazyLock;

pub const RISE: f32 = 0.18;
pub const RUN: f32 = 0.28;
/// Steps in each flight.
pub const STEPS: [u32; 3] = [17, 14, 17];
/// Half the way across.
pub const HALF: f32 = 1.45;
/// Level ground inside a door.
pub const SILL: f32 = 0.3;
/// How long a landing is.
pub const TURN: f32 = 2.6;
/// From the steps to the ceiling.
pub const HIGH: f32 = 3.35;
/// Where the first landing begins, and where it ends.
pub const NEAR: f32 = SILL + (STEPS[0] - 1) as f32 * RUN;
pub const BACK: f32 = NEAR + TURN;
/// Where the second landing begins and ends, to the side.
pub const LAND: f32 = HALF + (STEPS[1] - 1) as f32 * RUN;
pub const EDGE: f32 = LAND + 2.0 * HALF;
/// The lower door.
pub const OUT: [f32; 3] = [LAND + HALF, -((STEPS[0] + STEPS[1] + STEPS[2]) as f32 * RISE), BACK + NEAR];
/// The middle of it all. Turned half way round it, the way down is the way up.
pub const MID: [f32; 3] = [OUT[0] * 0.5, OUT[1] * 0.5, OUT[2] * 0.5];
/// How far past the middle one goes before the other place counts, so that nobody goes to and fro when they stand there.
pub const SLACK: f32 = 0.3;
/// How much of the last flight there is out in the land, for those who are a few steps behind.
pub const SPARE: f32 = 1.6;
/// How thick the walls are.
pub const WALL: f32 = 0.5;

/// Where a stairwell stands: its upper door, and how many quarter turns it is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub at: [f32; 3],
    pub turn: u8,
}
impl Frame {
    /// Turned as this one is, from the inside out.
    pub fn turned(&self, x: f32, z: f32) -> (f32, f32) {
        match self.turn & 3 {
            0 => (x, z),
            1 => (z, -x),
            2 => (-x, -z),
            _ => (-z, x),
        }
    }
    pub fn world(&self, p: [f32; 3]) -> [f32; 3] {
        let (x, z) = self.turned(p[0], p[2]);
        [self.at[0] + x, self.at[1] + p[1], self.at[2] + z]
    }
    pub fn local(&self, p: [f32; 3]) -> [f32; 3] {
        let (x, z) = (p[0] - self.at[0], p[2] - self.at[2]);
        let (x, z) = Frame { at: self.at, turn: (4 - (self.turn & 3)) & 3 }.turned(x, z);
        [x, p[1] - self.at[1], z]
    }
    /// The one whose lower door is here, for somebody who comes out facing the way that is turned to.
    const fn ending(door: [f32; 3], turn: u8) -> Frame {
        // only two ways are needed below ground
        let s = if turn == 0 { 1.0 } else { -1.0 };
        Frame { at: [door[0] - OUT[0] * s, door[1] - OUT[1], door[2] - OUT[2] * s], turn }
    }
}
/// One end of a stairwell, and where that is: 0 for the open world, otherwise the number of a floor and one more.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct End {
    pub place: u16,
    pub frame: Frame,
    pub lower: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Well {
    pub upper: End,
    pub lower: End,
}
/// The doors in the open world, in the order of `DUNGEONS`. The ground in front of them is level.
pub const GATES: [Frame; 6] = [
    Frame { at: [-71.196, 1.05, 229.0], turn: 0 },
    Frame { at: [-326.27, 1.45, -332.87], turn: 3 },
    Frame { at: [-908.75, 8.75, 624.16], turn: 1 },
    Frame { at: [490., 5., -785.], turn: 0 },
    Frame { at: [1272., 1.6, 766.], turn: 2 },
    Frame { at: [-1088., 9.4, -756.], turn: 3 },
];
/// How high the floors lie, and where the wall is that one comes out of.
pub const FLOOR: f32 = 4.0;
pub const DEPTH: f32 = 4200.;
pub const PIT: f32 = DEPTH + 260.;
const START: [f32; 3] = [PIT + 78., FLOOR, 70.];
/// The door behind the guardian: how far in, and how far to the east on every floor.
const REAR: f32 = -70.;


static ALL: LazyLock<Vec<Well>> = LazyLock::new(|| {
    let mut l = Vec::new();
    for (d, q) in DUNGEONS.iter().enumerate() {
        let last = q.floors.len();
        let gate = End { place: 0, frame: GATES[d], lower: false };
        for f in 0..=last {
            let hall = |_: usize| [START[0], FLOOR, REAR];
            let upper = if f == 0 || f == last { gate } else { End { place: number(d, f - 1) as u16 + 1, frame: Frame { at: hall(f - 1), turn: 2 }, lower: false } };
            // behind the last guardian there is a way up and out again
            let lower = if f == last {
                End { place: number(d, f - 1) as u16 + 1, frame: Frame::ending(hall(f - 1), 0), lower: true }
            } else {
                End { place: number(d, f) as u16 + 1, frame: Frame::ending(START, 2), lower: true }
            };
            l.push(Well { upper, lower });
        }
    }
    l
});
pub fn all() -> &'static [Well] {
    &ALL
}
/// How high it is there, along the line on which feet go down the steps.
pub fn floor(x: f32, z: f32) -> f32 {
    let down = |d: f32, n: u32| (d / RUN + 0.5).clamp(0.0, n as f32);
    let n = if z < NEAR && x < HALF {
        down(z - SILL, STEPS[0])
    } else if z <= BACK {
        // the first landing reaches a little way in under the steps that lead to it, and the second in under those that go on
        down(z - SILL, STEPS[0]).max(if x > HALF { STEPS[0] as f32 } else { 0.0 }) + down(x - HALF, STEPS[1]) + if x > LAND { down(z - BACK, STEPS[2]) } else { 0.0 }
    } else {
        (STEPS[0] + STEPS[1]) as f32 + down(z - BACK, STEPS[2])
    };
    -n * RISE
}
/// Whether that is on the stairs.
pub fn covers(x: f32, z: f32) -> bool {
    x.abs() < HALF && (0.0..BACK).contains(&z) || (-HALF..EDGE).contains(&x) && (NEAR..BACK).contains(&z) || (LAND..EDGE).contains(&x) && (NEAR..OUT[2]).contains(&z)
}
/// A square on the ground: its middle, and half as far as it goes to each side.
pub type Square = [f32; 4];
fn square([x0, x1, z0, z1]: [f32; 4]) -> Square {
    [(x0 + x1) * 0.5, (z0 + z1) * 0.5, (x1 - x0) * 0.5, (z1 - z0) * 0.5]
}
impl End {
    /// Below ground there is room for all of a stairwell at either end. Out in the land the last flight would come out
    /// behind the hill, and there is only the beginning of it: nobody gets any further there.
    fn whole(&self) -> bool {
        self.place != 0
    }
    /// How far in they go here.
    pub fn end(&self) -> f32 {
        if self.whole() { OUT[2] } else { BACK + SPARE }
    }
    /// Whether that is on the part of the stairs that is here.
    pub fn has(&self, x: f32, z: f32) -> bool {
        covers(x, z) && z < self.end()
    }
    /// What has to be dug away for them.
    pub fn ways(&self) -> Vec<Square> {
        let (a, z) = (if self.lower { 0.0 } else { -1.2 }, if self.lower { 1.2 } else { 0.0 });
        [[-HALF, HALF, a, BACK], [-HALF, EDGE, NEAR, BACK], [LAND, EDGE, NEAR, self.end() + z]].map(square).to_vec()
    }
    /// The walls around them.
    pub fn walls(&self) -> Vec<Square> {
        let (a, b, z) = (HALF + WALL, EDGE + WALL, self.end());
        // the end that is not here is walled up
        let shut = if self.lower { [-a, a, -WALL, 0.0] } else { [LAND - WALL, b, z, z + WALL] };
        [[-a, -HALF, 0.0, BACK + WALL], [HALF, a, 0.0, NEAR], [HALF, b, NEAR - WALL, NEAR], [-a, LAND, BACK, BACK + WALL], [LAND - WALL, LAND, BACK, z], [EDGE, b, NEAR - WALL, z], shut].map(square).to_vec()
    }
    /// The middle of the door that is at this end, and how many quarter turns the way in through it is turned.
    pub fn door(&self) -> ([f32; 3], u8) {
        if self.lower { (self.frame.world(OUT), (self.frame.turn + 2) & 3) } else { (self.frame.at, self.frame.turn) }
    }
    /// Whether that door is the one behind a guardian.
    pub fn guarded(&self) -> bool {
        self.whole() && self.door().0[2] < 0.0
    }
    /// How far in from that door somebody is, as one walks.
    pub fn along(&self, q: [f32; 3]) -> f32 {
        let (x, z) = if self.lower { (OUT[0] - q[0], OUT[2] - q[2]) } else { (q[0], q[2]) };
        if z < NEAR && x < HALF { z } else if x < LAND { MID[2] + x.max(0.0) } else { MID[2] + OUT[0] + (z - MID[2]).max(0.0) }
    }
    /// Whether somebody there is past the middle, and belongs to the other end.
    pub fn past(&self, q: [f32; 3]) -> bool {
        let d = q[0] - MID[0];
        if self.lower { d < -SLACK } else { d > SLACK }
    }
    /// Where on these stairs somebody is.
    pub fn on(&self, p: [f32; 3]) -> Option<[f32; 3]> {
        let q = self.frame.local(p);
        (self.has(q[0], q[2]) && (q[1] - floor(q[0], q[2])).abs() < HIGH).then_some(q)
    }
}
impl Well {
    pub fn end(&self, lower: bool) -> &End {
        if lower { &self.lower } else { &self.upper }
    }
    /// From one end to the other: where the same spot is there, and how many quarter turns one is turned.
    pub fn over(&self, from_lower: bool, p: [f32; 3]) -> ([f32; 3], u8) {
        let (a, b) = (self.end(from_lower), self.end(!from_lower));
        (b.frame.world(a.frame.local(p)), (b.frame.turn + 4 - a.frame.turn) & 3)
    }
}
/// Somebody on the stairs, as they are seen from another place that the same stairs lead to. There may be two ways up
/// to a gate, but only one from any place to any other.
pub fn seen_from(here: u16, place: u16, p: [f32; 3]) -> Option<([f32; 3], u8)> {
    if here == place {
        return None;
    }
    all().iter().find_map(|w| {
        let lower = if w.lower.place == place && w.upper.place == here { true } else if w.upper.place == place && w.lower.place == here { false } else { return None };
        w.end(lower).on(p).map(|_| w.over(lower, p))
    })
}
/// How far it is between two who may be at different ends of the same stairs.
pub fn apart(a: (u16, [f32; 3]), b: (u16, [f32; 3])) -> f32 {
    let flat = |p: [f32; 3], q: [f32; 3]| (p[0] - q[0]).hypot(p[2] - q[2]);
    if a.0 == b.0 {
        return flat(a.1, b.1);
    }
    let one = seen_from(b.0, a.0, a.1).map(|q| flat(q.0, b.1));
    let two = seen_from(a.0, b.0, b.1).map(|q| flat(a.1, q.0));
    one.into_iter().chain(two).fold(f32::MAX, f32::min)
}

#[cfg(test)]
mod told {
    use super::*;
    #[test]
    fn a_stairwell_is_the_same_both_ways() {
        assert_eq!(all().len(), DUNGEONS.iter().map(|d| d.floors.len() + 1).sum::<usize>());
        // half way round the middle it looks the same
        for i in -40..80 {
            for j in 0..130 {
                let (x, z) = (i as f32 * 0.1 + 0.03, j as f32 * 0.1 + 0.03);
                if !covers(x, z) {
                    continue;
                }
                let (a, b) = (floor(x, z), OUT[1] - floor(OUT[0] - x, OUT[2] - z));
                assert!((a - b).abs() < 1e-3, "{x} {z}: {a} and {b}");
            }
        }
        assert_eq!(floor(0.0, 0.0), 0.0);
        assert!((floor(OUT[0], OUT[2]) - OUT[1]).abs() < 1e-4 && (floor(MID[0], MID[2]) - MID[1]).abs() < 1e-4);
    }
    #[test]
    fn one_walks_down_without_a_jolt() {
        let line = [[0.0, 0.0], [0.0, MID[2]], [OUT[0], MID[2]], [OUT[0], OUT[2]]];
        let mut was = 0.0;
        for w in line.windows(2) {
            for i in 0..=400 {
                let t = i as f32 / 400.0;
                let (x, z) = (w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t);
                assert!(covers(x, z) || z >= OUT[2], "{x} {z}");
                let h = floor(x, z);
                assert!((h - was).abs() < 0.02 && h <= was + 1e-6, "from {was} to {h} at {x} {z}");
                was = h;
            }
        }
        assert!((was - OUT[1]).abs() < 1e-4);
    }
    #[test]
    fn both_ends_lead_to_each_other() {
        for w in all() {
            let mid = w.upper.frame.world(MID);
            let (q, turn) = w.over(false, mid);
            assert_eq!(turn, (w.lower.frame.turn + 4 - w.upper.frame.turn) & 3);
            assert!(w.lower.on(q).is_some(), "{w:?}");
            let (back, _) = w.over(true, q);
            assert!((0..3).all(|i| (back[i] - mid[i]).abs() < 1e-3), "{back:?} {mid:?}");
            // two who stand on either side of the middle see each other there
            assert!(apart((w.upper.place, mid), (w.lower.place, q)) < 0.01);
            let door = w.lower.frame.world(OUT);
            assert!(apart((w.upper.place, mid), (w.lower.place, door)) < 9.0);
            // and nobody else does
            assert!(seen_from(w.upper.place, w.lower.place, [door[0], door[1], door[2] + 20.0]).is_none());
            assert_eq!(w.lower.frame.world(OUT)[1], FLOOR);
            assert!(w.upper.along(MID) - w.lower.along(MID) < 1e-3 && !w.upper.past(MID) && !w.lower.past(MID));
            assert!(w.upper.past(OUT) && w.lower.past([0.0; 3]) && !w.upper.past([0.0; 3]) && !w.lower.past(OUT));
        }
        assert_eq!(apart((0, [0.0; 3]), (3, [0.0; 3])), f32::MAX);
    }
}
