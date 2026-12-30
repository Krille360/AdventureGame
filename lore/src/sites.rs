//! Where a village or a town can grow, and how it goes with what people build there.
//!
//! When a place does well somebody wants to move there, and if there is wood and stone in the barn those who live there build
//! them a house, with a street to its door. A village that has grown gets more than houses: somewhere to buy and sell, stones
//! to walk on around the well, and in the end a palisade. All of that is a job, and jobs have numbers: first the houses, in
//! the order of `SITES`, and then one store, one square and one palisade for each village.
//!
//! How far they have come is a few numbers in the world's books: `site.12-0.t` when they began on the first house of place 12,
//! `w` how many strokes of work have been done, `log` and `stone` what has been carried there, and `d` the day it was
//! finished, for ever. `site.12-store`, `-square` and `-wall` are the others. `site.want.23` says how near it is that a place
//! wants something more. Only the server changes them.
use crate::books::Books;
use crate::goods::{barn, shops, wares, CROFTS, VILLAGES_HANDS as VILLAGES_ALL};
use crate::routes::{PLACES, VILLAGES};
use crate::trade::{size, stock, HOUR};
use std::sync::OnceLock;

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
/// A palisade around a village: how far from its middle, and what there is all around, from the north against the sun as
/// `sin` and `cos` have it, a step at a time: `#` stakes, `.` a gate, and `~` nothing, because there is water or a cliff.
pub struct Ring {
    pub r: f32,
    pub steps: &'static str,
}
/// Half of a plot: along the front of the house, and from the street to the back.
pub const PLOT: [f32; 2] = [5.6, 4.6];
/// The same for a store.
pub const STALL: [f32; 2] = [3.1, 2.5];
/// Where the middle of the house is on its plot, and half of the house.
pub const HOUSE: [f32; 2] = [-1.7, -0.6];
pub const HALF: [f32; 2] = [3.4, 2.8];
/// How far from the well the square is paved.
pub const SQUARE: f32 = 9.6;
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
        self.beyond(PLOT, x, z)
    }
    pub fn beyond(&self, half: [f32; 2], x: f32, z: f32) -> f32 {
        let (a, b) = if self.turn.is_multiple_of(2) { (half[0], half[1]) } else { (half[1], half[0]) };
        ((x - self.x).abs() - a).max((z - self.z).abs() - b)
    }
    /// In front of the door.
    pub fn porch(&self) -> [f32; 2] {
        self.at(HOUSE[0], HOUSE[1] + HALF[1] + 0.85)
    }
}
/// Which plots for houses a place has.
pub fn of(p: usize) -> std::ops::Range<usize> {
    let a = SITES.partition_point(|s| (s.place as usize) < p);
    a..SITES.partition_point(|s| (s.place as usize) <= p)
}
/// How far it is to the nearest plot of the places around, for whoever sows trees and lays out boulders.
pub fn gap(x: f32, z: f32) -> f32 {
    let near = |s: &&Site| (s.x - x).abs() < 20.0 && (s.z - z).abs() < 20.0;
    SITES.iter().filter(near).map(|s| s.gap(x, z)).chain(STORES.iter().filter(near).map(|s| s.beyond(STALL, x, z))).fold(f32::MAX, f32::min)
}

// ---------- jobs ----------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    House,
    Store,
    Square,
    Wall,
    /// What players set up for themselves besides houses (`estates`).
    Fence,
    Gate,
    Well,
    Lantern,
}
/// How many jobs there are.
pub const JOBS: usize = SITES.len() + 3 * VILLAGES_ALL;
/// What a job is, and for a store, a square and a palisade which village it is for. Those of players come after all the others.
pub fn kind(n: usize) -> (Kind, usize) {
    if n >= JOBS {
        return (crate::estates::own(n).0, n);
    }
    match n.checked_sub(SITES.len()) {
        None => (Kind::House, n),
        Some(k) => ([Kind::Store, Kind::Square, Kind::Wall][k / VILLAGES_ALL], k % VILLAGES_ALL),
    }
}
/// The plot of a house, or of whatever a player builds.
pub fn site(n: usize) -> Site {
    if n >= JOBS { crate::estates::own(n).1 } else { SITES[n] }
}
/// The place somebody builds for, and none for a player.
pub fn place(n: usize) -> usize {
    if n >= JOBS {
        return PLACES;
    }
    match kind(n) {
        (Kind::House, n) => SITES[n].place as usize,
        (_, v) => VILLAGES + v,
    }
}
/// The job of a kind that a village has.
pub fn job(k: Kind, v: usize) -> usize {
    SITES.len() + VILLAGES_ALL * match k { Kind::Store => 0, Kind::Square => 1, _ => 2 } + v
}
/// Where the store of a village is going to be, if there is room for one.
pub fn store(v: usize) -> Option<&'static Site> {
    STORES.iter().find(|s| s.place as usize == VILLAGES + v)
}
pub fn ring(v: usize) -> Option<&'static Ring> {
    RINGS.get(v).filter(|r| !r.steps.is_empty())
}
/// Everything a place will ever build, in the order in which it is wanted.
pub fn order(p: usize) -> &'static [usize] {
    static ALL: OnceLock<Vec<Vec<usize>>> = OnceLock::new();
    &ALL.get_or_init(|| (0..PLACES).map(|p| {
        let mut l: Vec<usize> = of(p).collect();
        if let Some(v) = p.checked_sub(VILLAGES) {
            // a store after the first house, stones on the square after the second, and a palisade around all of it
            if store(v).is_some() {
                l.insert(1.min(l.len()), job(Kind::Store, v));
            }
            l.insert(3.min(l.len()), job(Kind::Square, v));
            if ring(v).is_some() {
                l.push(job(Kind::Wall, v));
            }
        }
        l
    }).collect())[p]
}

/// What is done after what.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd)]
pub enum Phase {
    Digging,
    Footing,
    Frame,
    Walls,
    Roof,
    Finish,
    /// Stones from a door to the street, or around the well.
    Paving,
    /// Stakes, one beside the other.
    Stakes,
}
/// A part of a job: until so many strokes, and how many logs and stones it takes.
pub type Part = (Phase, u32, u32, u32);
const HOUSE_PARTS: [Part; 7] = [
    (Phase::Digging, 14, 0, 0),
    (Phase::Footing, 54, 0, 16),
    (Phase::Frame, 96, 14, 0),
    (Phase::Walls, 150, 12, 0),
    (Phase::Roof, 210, 12, 0),
    (Phase::Finish, 240, 2, 4),
    (Phase::Paving, 270, 0, 6),
];
const STORE_PARTS: [Part; 4] = [(Phase::Digging, 8, 0, 0), (Phase::Frame, 40, 8, 0), (Phase::Roof, 74, 8, 0), (Phase::Finish, 96, 4, 0)];
const FENCE_PARTS: [Part; 1] = [(Phase::Stakes, 15, 5, 0)];
const GATE_PARTS: [Part; 2] = [(Phase::Footing, 9, 0, 4), (Phase::Frame, 30, 8, 0)];
const WELL_PARTS: [Part; 4] = [(Phase::Digging, 18, 0, 0), (Phase::Footing, 48, 0, 14), (Phase::Frame, 66, 4, 0), (Phase::Roof, 84, 3, 0)];
const LANTERN_PARTS: [Part; 2] = [(Phase::Footing, 6, 0, 2), (Phase::Frame, 15, 2, 0)];
const SQUARE_PARTS: [Part; 2] = [(Phase::Digging, 16, 0, 0), (Phase::Paving, 150, 0, 34)];
/// The parts of something that a player builds.
pub fn parts_of(k: Kind) -> &'static [Part] {
    match k {
        Kind::Fence => &FENCE_PARTS,
        Kind::Gate => &GATE_PARTS,
        Kind::Well => &WELL_PARTS,
        Kind::Lantern => &LANTERN_PARTS,
        _ => &HOUSE_PARTS,
    }
}
/// The parts of a job.
pub fn parts(n: usize) -> &'static [Part] {
    static WALLS: OnceLock<Vec<[Part; 1]>> = OnceLock::new();
    match kind(n) {
        (Kind::House, _) => &HOUSE_PARTS,
        (Kind::Store, _) => &STORE_PARTS,
        (Kind::Square, _) => &SQUARE_PARTS,
        (Kind::Wall, v) => &WALLS.get_or_init(|| RINGS.iter().map(|r| {
            // two strokes for each step, and three logs for four of them
            let long = r.steps.bytes().filter(|b| *b == b'#').count() as u32;
            [(Phase::Stakes, (long * 2).max(1), long * 3 / 4, 0)]
        }).collect())[v],
        (k, _) => parts_of(k),
    }
}
/// How many strokes there are to a job.
pub fn work(n: usize) -> u32 {
    parts(n).last().map_or(0, |p| p.1)
}
/// How likely it is that whoever works does a stroke in a second.
pub const STROKE: f64 = 0.05;
/// How many logs and stones may lie beside what is being built, and how many are carried there in an hour.
const HEAP: [u32; 2] = [16, 12];
const CARRIED: u32 = 6;
/// What has to lie in the barn before anybody begins, if it takes any.
const FIRST: [u32; 2] = [8, 6];
/// How much wood and stone for building a town keeps at most, and how much a village keeps for itself.
pub const YARD: f64 = 28.0;
pub const RESERVE: [(&str, f64); 2] = [("log", 12.0), ("stone", 10.0)];

pub fn phase(n: usize, w: u32) -> Phase {
    let l = parts(n);
    l.iter().find(|p| w < p.1).unwrap_or(&l[l.len() - 1]).0
}
/// How far along a part of a job is after so many strokes: from nought to one. What it does not have is over before it began.
pub fn along(n: usize, p: Phase, w: u32) -> f32 {
    let l = parts(n);
    let Some(i) = l.iter().position(|q| q.0 == p) else { return 1.0 };
    let from = if i == 0 { 0 } else { l[i - 1].1 };
    ((w as f32 - from as f32) / (l[i].1 - from) as f32).clamp(0.0, 1.0)
}
/// How many logs and stones are in it after so many strokes.
pub fn used(n: usize, w: u32) -> [u32; 2] {
    let (mut o, mut from) = ([0, 0], 0);
    for &(_, to, log, stone) in parts(n) {
        let k = ((w as f32 - from as f32) / (to - from) as f32).clamp(0.0, 1.0);
        o[0] += (log as f32 * k).ceil() as u32;
        o[1] += (stone as f32 * k).ceil() as u32;
        from = to;
    }
    o
}
/// What something about a job is called in the world's books. A house goes by the place and by which of its plots it is, so
/// that a place can be given more of them without anybody's house going somewhere else.
pub fn key(n: usize, what: &str) -> String {
    if let Some(id) = n.checked_sub(JOBS) {
        return crate::estates::key(id, what);
    }
    let p = place(n);
    match kind(n) {
        (Kind::House, n) => format!("site.{p}-{}.{what}", n - of(p).start),
        (Kind::Store, _) => format!("site.{p}-store.{what}"),
        (Kind::Square, _) => format!("site.{p}-square.{what}"),
        _ => format!("site.{p}-wall.{what}"),
    }
}
/// A job that has been begun: the strokes so far, and the logs and stones that lie beside it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Works {
    pub n: usize,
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
    let w = b.u(&key(n, "w")).min(work(n) - 1);
    let gone = used(n, w);
    Some(Works { n, w, log: b.u(&key(n, "log")).saturating_sub(gone[0]), stone: b.u(&key(n, "stone")).saturating_sub(gone[1]) })
}
pub fn state(b: &impl Books, n: usize) -> State {
    if built(b, n) { State::Built } else { works(b, n).map_or(State::Free, State::Works) }
}
impl Works {
    /// What there has to be more of before anybody can go on.
    pub fn lacks(&self) -> Option<&'static str> {
        let (now, then) = (used(self.n, self.w), used(self.n, self.w + 1));
        if then[0] - now[0] > self.log { Some("log") } else if then[1] - now[1] > self.stone { Some("stone") } else { None }
    }
    pub fn phase(&self) -> Phase {
        phase(self.n, self.w)
    }
}
/// What a place is busy with.
pub fn busy(b: &impl Books, p: usize) -> Option<usize> {
    order(p).iter().copied().find(|n| b.on(&key(*n, "t")))
}
/// The next thing that anybody would begin with.
pub fn next(b: &impl Books, p: usize) -> Option<usize> {
    order(p).iter().copied().find(|n| !built(b, *n) && !b.on(&key(*n, "t")))
}
/// Whether a place needs wood and stone of its own, now or before long.
pub fn grows(b: &impl Books, p: usize) -> bool {
    order(p).iter().any(|n| !built(b, *n))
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
/// How many days it takes until a place that does well wants something more, when so much has been built there. Some places
/// are more to people's liking than others.
fn days(p: usize, done: usize) -> f64 {
    (12.0 + ((p * 29) % 13) as f64) * 1.6f64.powi(done as i32)
}
/// An hour in all places: somebody is more and more tempted to move there, and what a job is waiting for is carried from
/// the barn to where they build.
pub fn hour(b: &mut impl Books, roll: &mut dyn FnMut() -> f32) {
    crate::goods::mind_the_stores(b, roll);
    let first = !b.on("site.open");
    if first {
        b.set("site.open", 1.0);
    }
    for p in 0..PLACES {
        let all = order(p);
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
            let (pile, all) = (works(b, n).unwrap(), used(n, work(n)));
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
            let done = all.iter().filter(|n| built(b, **n)).count();
            let more = plenty(b, p) * (0.5 + roll() as f64) * HOUR as f64 / 1500.0 / days(p, done);
            b.set(&k, (b.get(&k) + more).min(1.0));
        }
    }
}
/// Begins to build in a place that wants something, if there is what it takes. Gives what.
pub fn begin(b: &mut impl Books, p: usize, now: f64) -> Option<usize> {
    if b.get(&want(p)) < 1.0 || busy(b, p).is_some() {
        return None;
    }
    let n = next(b, p)?;
    let all = used(n, work(n));
    if (0..2).any(|i| all[i] > 0 && b.u(&format!("{}{}", barn(p), RESERVE[i].0)) < FIRST[i]) {
        return None;
    }
    b.set(&key(n, "t"), now);
    b.set(&want(p), 0.0);
    // whoever moves there pays for it
    if kind(n).0 == Kind::House {
        b.add(&format!("{}purse", barn(p)), 100.0);
    }
    Some(n)
}
/// One stroke of work, if everything it takes lies there. Gives whether the job is done with it.
pub fn stroke(b: &mut impl Books, n: usize, now: f64) -> bool {
    let Some(s) = works(b, n).filter(|s| s.lacks().is_none()) else { return false };
    b.set(&key(n, "w"), s.w as f64 + 1.0);
    if s.w + 1 < work(n) {
        return false;
    }
    finish(b, n, now);
    true
}
/// It stands there, and from now on only that is remembered.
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
        for n in (0..JOBS).filter(|n| order(place(*n)).contains(n)) {
            let l = parts(n);
            assert_eq!(used(n, 0), [0, 0]);
            assert_eq!(used(n, work(n)), [l.iter().map(|p| p.2).sum::<u32>(), l.iter().map(|p| p.3).sum()]);
            assert!((0..work(n)).all(|w| { let (a, b) = (used(n, w), used(n, w + 1)); a[0] <= b[0] && a[1] <= b[1] && b[0] - a[0] <= 1 && b[1] - a[1] <= 1 }));
        }
        let mut b = Hero::default();
        b.set(&want(40), 1.0);
        assert!(begin(&mut b, 40, 3.2).is_none(), "nobody builds of nothing");
        let n = of(40).start;
        let all = used(n, work(n));
        b.set("barn.40.log", 100.0);
        b.set("barn.40.stone", 100.0);
        assert_eq!(begin(&mut b, 40, 3.2), Some(n));
        assert!(begin(&mut b, 40, 3.2).is_none() && works(&b, n) == Some(Works { n, w: 0, log: 0, stone: 0 }));
        // digging needs nothing, and then there have to be stones
        for _ in 0..work(n) {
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
        assert_eq!(next(&b, 40), order(40).get(1).copied());
    }
    /// A place that has nothing does not grow, and one that does well grows slower and slower, and gets everything in the end.
    #[test]
    fn who_does_well_grows() {
        let p = (VILLAGES..PLACES).find(|p| of(*p).len() == 3 && order(*p).len() == 6).unwrap();
        let grow = |full: f64| {
            let mut b = Hero::default();
            let mut l = vec![];
            b.set("site.open", 1.0);
            for h in 0..(33 * 600) {
                for id in CROFTS[p - VILLAGES] {
                    b.set(&format!("{}{id}", barn(p)), full);
                }
                hour(&mut b, &mut || 0.5);
                if b.get(&want(p)) >= 1.0 {
                    let n = next(&b, p).unwrap();
                    b.set(&want(p), 0.0);
                    finish(&mut b, n, 1.0);
                    l.push((h / 33, kind(n).0));
                }
            }
            l
        };
        assert!(grow(0.0).is_empty());
        let l = grow(20.0);
        println!("{l:?}");
        assert_eq!(l.iter().map(|q| q.1).collect::<Vec<_>>(), [Kind::House, Kind::Store, Kind::House, Kind::Square, Kind::House, Kind::Wall]);
        assert!((10..26).contains(&l[0].0) && (1..5).all(|i| l[i + 1].0 - l[i].0 > l[i].0 - l[i - 1].0));
    }
    #[test]
    fn jobs_have_names_of_their_own() {
        let mut all: Vec<String> = (0..JOBS).map(|n| key(n, "d")).collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), JOBS);
        for p in 0..PLACES {
            assert!(order(p).iter().all(|n| place(*n) == p));
        }
        assert_eq!(key(of(12).start, "w"), "site.12-0.w");
    }
}
