//! Where a village or a town can grow, and how it goes with the houses that people build there.
//!
//! When a place does well somebody wants to move there, and if there is wood and stone in the barn those who live there begin
//! to build. How far they have come is a few numbers in the world's books: `site.12-0.t` when they began on the first plot of
//! place 12, `w` how many strokes of work have been done, `log` and `stone` what has been carried there, and `d` the day the
//! house was finished, for ever. `site.want.23` says how near it is that somebody wants to move to a place. Only the server changes them.
use crate::books::Books;
use crate::goods::{barn, shops, wares, CROFTS};
use crate::routes::{PLACES, VILLAGES};
use crate::trade::{size, stock, HOUR};

include!("plots.rs");

/// A plot that is free for a house. Whoever stands in the door looks along `turn`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// Which place it belongs to, as `routes` counts them.
    pub place: u8,
    pub x: f32,
    pub z: f32,
    pub turn: u8,
}
/// Half of a plot: along the front of the house, and from the street to the back.
pub const PLOT: [f32; 2] = [5.6, 4.6];
/// Where the middle of the house is on its plot, and half of the house.
pub const HOUSE: [f32; 2] = [-1.7, -0.6];
pub const HALF: [f32; 2] = [3.4, 2.8];
impl Site {
    pub fn yaw(&self) -> f32 {
        self.turn as f32 * std::f32::consts::FRAC_PI_2
    }
    /// Somewhere on the plot, seen from its middle: to the side and towards the street.
    pub fn at(&self, u: f32, v: f32) -> [f32; 2] {
        let (sin, cos) = [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)][self.turn as usize % 4];
        [self.x + u * cos + v * sin, self.z - u * sin + v * cos]
    }
    /// How far outside of the plot a point is, or how deep in it, below zero.
    pub fn gap(&self, x: f32, z: f32) -> f32 {
        let (a, b) = if self.turn.is_multiple_of(2) { (PLOT[0], PLOT[1]) } else { (PLOT[1], PLOT[0]) };
        ((x - self.x).abs() - a).max((z - self.z).abs() - b)
    }
    /// In front of the door.
    pub fn porch(&self) -> [f32; 2] {
        self.at(HOUSE[0], HOUSE[1] + HALF[1] + 0.85)
    }
}
/// Which plots a place has.
pub fn of(p: usize) -> std::ops::Range<usize> {
    let a = SITES.partition_point(|s| (s.place as usize) < p);
    a..SITES.partition_point(|s| (s.place as usize) <= p)
}
/// How far it is to the nearest plot of the places around, for whoever sows trees and lays out boulders.
pub fn gap(x: f32, z: f32) -> f32 {
    SITES.iter().filter(|s| (s.x - x).abs() < 20.0 && (s.z - z).abs() < 20.0).map(|s| s.gap(x, z)).fold(f32::MAX, f32::min)
}

/// What is done after what, until so many strokes, and how many logs and stones it takes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd)]
pub enum Phase {
    Digging,
    Footing,
    Frame,
    Walls,
    Roof,
    Finish,
}
const PHASES: [(Phase, u32, u32, u32); 6] = [
    (Phase::Digging, 14, 0, 0),
    (Phase::Footing, 54, 0, 16),
    (Phase::Frame, 96, 14, 0),
    (Phase::Walls, 150, 12, 0),
    (Phase::Roof, 210, 12, 0),
    (Phase::Finish, WORK, 2, 4),
];
/// How many strokes there are to a house, and how likely it is that whoever works there does one in a second.
pub const WORK: u32 = 240;
pub const STROKE: f64 = 0.05;
/// How many logs and stones may lie beside a house that is being built, and how many are carried there in an hour.
const HEAP: [u32; 2] = [16, 12];
const CARRIED: u32 = 6;
/// What has to lie in the barn before anybody begins.
const FIRST: [u32; 2] = [8, 6];
/// How much wood and stone for building a town keeps at most, and how much a village keeps for itself.
pub const YARD: f64 = 28.0;
pub const RESERVE: [(&str, f64); 2] = [("log", 12.0), ("stone", 10.0)];

pub fn phase(w: u32) -> Phase {
    PHASES.iter().find(|p| w < p.1).map_or(Phase::Finish, |p| p.0)
}
/// How far along a phase is after so many strokes: from nought to one.
pub fn along(p: Phase, w: u32) -> f32 {
    let i = p as usize;
    let from = if i == 0 { 0 } else { PHASES[i - 1].1 };
    ((w as f32 - from as f32) / (PHASES[i].1 - from) as f32).clamp(0.0, 1.0)
}
/// How many logs and stones are in the house after so many strokes.
pub fn used(w: u32) -> [u32; 2] {
    let mut o = [0, 0];
    for &(p, _, log, stone) in &PHASES {
        let k = along(p, w);
        o[0] += (log as f32 * k).ceil() as u32;
        o[1] += (stone as f32 * k).ceil() as u32;
    }
    o
}
/// What something about a house is called in the world's books. It goes by the place and by which of its plots it is, so that a
/// place can be given more of them without anybody's house going somewhere else.
pub fn key(n: usize, what: &str) -> String {
    let p = SITES[n].place as usize;
    format!("site.{p}-{}.{what}", n - of(p).start)
}
/// A house that is being built: the strokes so far, and the logs and stones that lie beside it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Works {
    pub w: u32,
    pub log: u32,
    pub stone: u32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Free,
    Works(Works),
    Built,
}
pub fn built(b: &impl Books, n: usize) -> bool {
    b.on(&key(n, "d"))
}
pub fn works(b: &impl Books, n: usize) -> Option<Works> {
    if !b.on(&key(n, "t")) {
        return None;
    }
    let w = b.u(&key(n, "w"));
    let gone = used(w);
    Some(Works { w, log: b.u(&key(n, "log")).saturating_sub(gone[0]), stone: b.u(&key(n, "stone")).saturating_sub(gone[1]) })
}
pub fn state(b: &impl Books, n: usize) -> State {
    if built(b, n) { State::Built } else { works(b, n).map_or(State::Free, State::Works) }
}
impl Works {
    /// What there has to be more of before anybody can go on.
    pub fn lacks(&self) -> Option<&'static str> {
        let (now, then) = (used(self.w), used(self.w + 1));
        if then[0] - now[0] > self.log { Some("log") } else if then[1] - now[1] > self.stone { Some("stone") } else { None }
    }
}
/// The house a place is busy with.
pub fn busy(b: &impl Books, p: usize) -> Option<usize> {
    of(p).find(|n| b.on(&key(*n, "t")))
}
/// The next plot that anybody would build on.
pub fn next(b: &impl Books, p: usize) -> Option<usize> {
    of(p).find(|n| !built(b, *n) && !b.on(&key(*n, "t")))
}
/// Whether a place needs wood and stone of its own, now or before long.
pub fn grows(b: &impl Books, p: usize) -> bool {
    of(p).any(|n| !built(b, n))
}
pub fn want(p: usize) -> String {
    format!("site.want.{p}")
}
/// How well a place does: how much of what it grows, or cooks with, there is, from nought to one.
pub fn plenty(b: &impl Books, p: usize) -> f64 {
    let l: Vec<f64> = if p >= VILLAGES {
        CROFTS[p - VILLAGES].iter().map(|id| b.get(&format!("{}{id}", barn(p))) / 8.0).collect()
    } else {
        let c = crate::goods::city(p);
        shops(c).iter().filter(|k| matches!(**k, "kitchen" | "bakery")).flat_map(|k| wares(k).iter().map(move |w| (k, w))).map(|(k, w)| stock(b, &format!("{c}.{k}"), w.0) as f64 / (w.1 as f64 * size(c) * 0.5)).collect()
    };
    l.iter().map(|k| k.min(1.0)).sum::<f64>() / l.len().max(1) as f64
}
/// How many days it takes until somebody wants to move to a place that does well, when so many houses have been built there.
/// Some places are more to people's liking than others.
fn days(p: usize, houses: usize) -> f64 {
    (12.0 + ((p * 29) % 13) as f64) * 2.5f64.powi(houses as i32)
}
/// An hour in all places: somebody is more and more tempted to move there, and what a house is waiting for is carried from
/// the barn to where it is being built.
pub fn hour(b: &mut impl Books, roll: &mut dyn FnMut() -> f32) {
    let first = !b.on("site.open");
    if first {
        b.set("site.open", 1.0);
    }
    for p in 0..PLACES {
        let all = of(p);
        if all.is_empty() {
            continue;
        }
        if first {
            // not everybody begins on the same day
            b.set(&want(p), (roll() as f64 * 0.9).min(0.9));
            for (id, n) in RESERVE {
                let k = format!("{}{id}", barn(p));
                b.set(&k, b.get(&k).max(n));
            }
        }
        if !grows(b, p) {
            continue;
        }
        // somebody always has a tree to fell and a field with stones in it
        for (id, n) in RESERVE {
            let k = format!("{}{id}", barn(p));
            if roll() < 0.12 && b.get(&k) < n {
                b.add(&k, 1.0);
            }
        }
        if let Some(n) = busy(b, p) {
            let (pile, all) = (works(b, n).unwrap(), used(WORK));
            for (i, (id, have)) in [("log", pile.log), ("stone", pile.stone)].into_iter().enumerate() {
                let (k, to) = (format!("{}{id}", barn(p)), key(n, id));
                let part = CARRIED.min(HEAP[i].saturating_sub(have)).min(all[i].saturating_sub(b.u(&to))).min(b.u(&k));
                if part > 0 {
                    b.add(&k, -(part as f64));
                    b.add(&to, part as f64);
                }
            }
        } else {
            let k = want(p);
            let houses = all.filter(|n| built(b, *n)).count();
            let more = plenty(b, p) * (0.5 + roll() as f64) * HOUR as f64 / 1500.0 / days(p, houses);
            b.set(&k, (b.get(&k) + more).min(1.0));
        }
    }
}
/// Begins to build in a place where somebody wants to live, if there is what it takes. Gives on which plot.
pub fn begin(b: &mut impl Books, p: usize, now: f64) -> Option<usize> {
    if b.get(&want(p)) < 1.0 || busy(b, p).is_some() || RESERVE.iter().zip(FIRST).any(|(r, n)| b.u(&format!("{}{}", barn(p), r.0)) < n) {
        return None;
    }
    let n = next(b, p)?;
    b.set(&key(n, "t"), now);
    b.set(&want(p), 0.0);
    // whoever moves there pays for it
    b.add(&format!("{}purse", barn(p)), 100.0);
    Some(n)
}
/// One stroke of work, if everything it takes lies there. Gives whether the house is finished with it.
pub fn stroke(b: &mut impl Books, n: usize, now: f64) -> bool {
    let Some(s) = works(b, n).filter(|s| s.lacks().is_none()) else { return false };
    b.set(&key(n, "w"), s.w as f64 + 1.0);
    if s.w + 1 < WORK {
        return false;
    }
    finish(b, n, now);
    true
}
/// The house stands there, and from now on only that is remembered.
pub fn finish(b: &mut impl Books, n: usize, now: f64) {
    for k in ["t", "w", "log", "stone"] {
        b.set(&key(n, k), 0.0);
    }
    b.set(&key(n, "d"), now.floor().max(1.0));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::books::Hero;
    #[test]
    fn plots_lie_in_order_and_apart() {
        assert!(SITES.windows(2).all(|s| s[0].place <= s[1].place));
        assert_eq!((0..PLACES).map(|p| of(p).len()).sum::<usize>(), SITES.len());
        for (i, s) in SITES.iter().enumerate() {
            let q = s.at(PLOT[0] - 0.1, PLOT[1] - 0.1);
            assert!(s.gap(q[0], q[1]) < 0.0 && s.gap(s.at(PLOT[0] + 1.0, 0.0)[0], s.at(PLOT[0] + 1.0, 0.0)[1]) > 0.9);
            for o in &SITES[..i] {
                for k in 0..25 {
                    let q = s.at(PLOT[0] * ((k % 5) as f32 / 2.0 - 1.0), PLOT[1] * ((k / 5) as f32 / 2.0 - 1.0));
                    assert!(o.gap(q[0], q[1]) > 0.5, "{s:?} and {o:?}");
                }
            }
        }
    }
    #[test]
    fn a_house_takes_what_it_takes_and_no_more() {
        assert_eq!(used(0), [0, 0]);
        let all = used(WORK);
        assert_eq!(all, [PHASES.iter().map(|p| p.2).sum(), PHASES.iter().map(|p| p.3).sum()]);
        assert!((0..WORK).all(|w| used(w)[0] <= used(w + 1)[0] && used(w)[1] <= used(w + 1)[1]));
        let mut b = Hero::default();
        b.set(&want(40), 1.0);
        assert!(begin(&mut b, 40, 3.2).is_none(), "nobody builds of nothing");
        let n = of(40).start;
        b.set("barn.40.log", 100.0);
        b.set("barn.40.stone", 100.0);
        assert_eq!(begin(&mut b, 40, 3.2), Some(n));
        assert!(begin(&mut b, 40, 3.2).is_none() && works(&b, n) == Some(Works { w: 0, log: 0, stone: 0 }));
        // digging needs nothing, and then there have to be stones
        for _ in 0..WORK {
            stroke(&mut b, n, 3.3);
        }
        assert_eq!((works(&b, n).unwrap().w, works(&b, n).unwrap().lacks()), (14, Some("stone")));
        let mut done = false;
        for h in 0..400 {
            hour(&mut b, &mut || 0.99);
            for _ in 0..10 {
                let s = works(&b, n);
                assert!(s.is_none_or(|s| s.log <= HEAP[0] && s.stone <= HEAP[1]));
                done |= stroke(&mut b, n, 4.0 + h as f64 / 33.0);
            }
            if done { break }
        }
        assert!(done && built(&b, n) && state(&b, n) == State::Built);
        assert_eq!([100 - b.u("barn.40.log"), 100 - b.u("barn.40.stone")], all);
        assert_eq!(b.list(&key(n, "")).into_iter().filter(|l| l.1 != 0.0).count(), 1);
        assert_eq!(next(&b, 40), Some(n + 1).filter(|n| of(40).contains(n)));
    }
    /// A place that has nothing does not grow, and one that does well grows slower and slower.
    #[test]
    fn who_does_well_grows() {
        let p = (VILLAGES..PLACES).find(|p| of(*p).len() == 3).unwrap();
        let grow = |full: f64| {
            let mut b = Hero::default();
            let mut l = vec![];
            b.set("site.open", 1.0);
            for h in 0..(33 * 400) {
                for id in CROFTS[p - VILLAGES] {
                    b.set(&format!("{}{id}", barn(p)), full);
                }
                hour(&mut b, &mut || 0.5);
                if b.get(&want(p)) >= 1.0 {
                    let n = next(&b, p).unwrap();
                    b.set(&want(p), 0.0);
                    finish(&mut b, n, 1.0);
                    l.push(h / 33);
                }
            }
            l
        };
        assert!(grow(0.0).is_empty());
        let l = grow(20.0);
        println!("{l:?}");
        assert!(l.len() == 3 && (10..26).contains(&l[0]) && l[1] - l[0] > 2 * l[0] && l[2] - l[1] > 2 * (l[1] - l[0]));
    }
}
