//! The wagons, one for each village and one for a merchant in each town. A journey is a few numbers in the world's books, and
//! where a wagon is follows from them for everybody: `cart.12.t` when it set out, `g` where to, `u` whether it has unloaded,
//! `f` and `a` whether and when somebody attacked it, and `cart.12.load.flour` what lies on it.
//!
//! After all of them come the coaches (`COACHES`), which take people from one town to the next and back, all day long.

use crate::books::Books;
use crate::goods::*;
use crate::kinds::*;
use crate::routes::{self, way, PLACES, VILLAGES};
use crate::sites;
use crate::trade::stock;

/// Seconds in a day, metres in a second at a walk and at a gallop, and seconds at the other end.
const DAY: f64 = 1500.0;
pub const PACE: f32 = 2.5;
pub const GALLOP: f32 = 7.5;
pub const STAY: f32 = 96.0;
/// So long it takes to harness the horse and climb up, and so long the horses run when something is after them.
pub const HITCH: f32 = 12.0;
pub const FRIGHT: f32 = 14.0;
/// Merchants go no farther than this, and villagers no farther than they have to.
const REACH: f32 = 3000.0;
/// How far to the right of the middle one drives, and how far from it one stands. That is the circle one turns in, too.
const LANE: f32 = 1.35;
const SIDE: f32 = 3.4;
const TURN: f32 = std::f32::consts::PI * SIDE;
/// How much goes on a wagon.
pub const LOAD_FULL: f64 = LOAD;
/// Between those who wait outside of the same gate.
const QUEUE: f32 = 10.0;

/// The coaches: where each lives, and where it goes. Every town has one, and all of them together go everywhere.
pub const COACHES: [(usize, usize); 9] = [(1, 0), (2, 3), (3, 1), (4, 0), (5, 0), (6, 5), (7, 0), (8, 1), (9, 6)];
/// All wagons there are.
pub const ALL: usize = PLACES + COACHES.len();
/// A coach trots, waits so long at home, and turns and stands so far outside of where the merchant's wagon does that lives
/// there: that is the second place in the queue, and nobody else is given it.
const TROT: f32 = 5.0;
pub const REST: f32 = 130.0;
const ASIDE: u32 = 2;
/// No coach leaves after this hour, or before that.
const LAST: f64 = 0.74;
/// What it costs to go along, for each hundred metres.
const FARE: f32 = 1.6;
pub fn coach(n: usize) -> Option<(usize, usize)> {
    COACHES.get(n.checked_sub(PLACES)?).copied()
}
/// The place where a wagon lives.
pub fn home(n: usize) -> usize {
    coach(n).map_or(n, |c| c.0)
}
fn pace(n: usize) -> f32 {
    if n < PLACES { PACE } else { TROT }
}
fn aside(n: usize) -> f32 {
    if n < PLACES { 0.0 } else { ASIDE as f32 * QUEUE }
}
/// What somebody pays for a seat.
pub fn fare(n: usize) -> u32 {
    coach(n).and_then(|(a, b)| way(a, b)).map_or(0, |w| ((w.len() / 100.0 * FARE) as u32).max(5))
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    /// The driver climbs up.
    Hitching,
    Going,
    Unloading,
    Returning,
    /// Nobody holds the reins any more, and the wagon stands where it stood.
    Lost,
    Done,
}
#[derive(Clone, Copy, Debug)]
pub struct Haul {
    pub stage: Stage,
    pub home: usize,
    pub to: usize,
    /// How far it has come on its round: it turns, drives there, turns again and drives home.
    pub s: f32,
    /// Seconds since it came to stand, or since it was lost.
    pub t: f32,
    /// At a gallop, because something is after it.
    pub flees: bool,
    /// How far from the end of the road it stops, because others stand there.
    cut: f32,
    /// How fast it goes, and how far from the end of the road at home it turns.
    pub pace: f32,
    aside: f32,
}
pub fn key(n: usize, what: &str) -> String {
    format!("cart.{n}.{what}")
}
/// Somewhere on the round, and which way one looks there.
pub type Spot = ([f32; 2], [f32; 2]);
fn right(d: [f32; 2]) -> [f32; 2] {
    [-d[1], d[0]]
}
impl Haul {
    /// A wagon at home, that stands where it came in the last time.
    pub fn parked(n: usize, b: &impl Books) -> Option<Haul> {
        if let Some((home, to)) = coach(n) {
            return Some(Haul { stage: Stage::Done, home, to, s: 0.0, t: 0.0, flees: false, cut: 0.0, pace: TROT, aside: aside(n) });
        }
        let to = (b.u(&key(n, "p")) as usize).checked_sub(1).filter(|p| *p < PLACES && way(n, *p).is_some()).or_else(|| nearest(n))?;
        Some(Haul { stage: Stage::Done, home: n, to, s: 0.0, t: 0.0, flees: false, cut: 0.0, pace: PACE, aside: 0.0 })
    }
    /// How far it is to the other end, and how far the whole round is.
    fn legs(&self) -> Option<(f32, f32)> {
        let (a, b) = (way(self.home, self.to)?.len() - self.cut - self.aside, way(self.to, self.home)?.len() - self.cut - self.aside);
        Some((TURN + a, TURN + a + TURN + b))
    }
    /// Where something is that is so far along on the round, before its beginning and after its end as well.
    pub fn spot(&self, s: f32) -> Option<Spot> {
        let (there, back) = (way(self.home, self.to)?, way(self.to, self.home)?);
        let (half, all) = self.legs()?;
        // where the road begins and ends for it
        let (from, a, till) = (self.aside, self.aside + half - TURN, back.len() - self.aside);
        let s = if s > all { s - all } else { s };
        // on the road one keeps to the right, and at the ends to the side
        let lane = |w: &routes::Way, s: f32, from: f32, to: f32| {
            let k = ((s - from).min(to - s) / 14.0).clamp(0.0, 1.0);
            let lane = 0.25 + (LANE - 0.25) * w.width(s);
            let off = lane + (SIDE - lane) * (1.0 - k * k * (3.0 - 2.0 * k));
            let (p, d) = (w.at(s), w.dir(s));
            let r = right(d);
            ([p[0] + r[0] * off, p[1] + r[1] * off], d)
        };
        let round = |c: [f32; 2], d: [f32; 2], home: f32, phi: f32| {
            let (r, (sin, cos)) = (right(d), phi.sin_cos());
            let at = |u: f32, v: f32| [r[0] * u + d[0] * v, r[1] * u + d[1] * v];
            let (p, f) = (at(home * cos * SIDE, home * sin * SIDE), at(-home * sin, home * cos));
            ([c[0] + p[0], c[1] + p[1]], f)
        };
        Some(if s < 0.0 {
            lane(back, till + s, self.cut, till)
        } else if s < TURN {
            round(there.at(from), there.dir(from), -1.0, s / SIDE)
        } else if s < half {
            lane(there, from + s - TURN, from, a)
        } else if s < half + TURN {
            round(there.at(a), there.dir(a), 1.0, (s - half) / SIDE)
        } else {
            lane(back, s - half - TURN + self.cut, self.cut, till)
        })
    }
    /// How far it is to the other end, and once around.
    pub fn half(&self) -> f32 {
        self.legs().map_or(0.0, |l| l.0)
    }
    pub fn round(&self) -> f32 {
        self.legs().map_or(0.0, |l| l.1)
    }
    pub fn at(&self) -> [f32; 2] {
        self.spot(self.s).map_or([0.0; 2], |p| p.0)
    }
    /// Whether it rolls.
    pub fn moves(&self) -> bool {
        matches!(self.stage, Stage::Going | Stage::Returning)
    }
}
/// The town that is nearest by road.
pub fn nearest(n: usize) -> Option<usize> {
    (0..VILLAGES).filter(|t| *t != n).filter_map(|t| Some((way(n, t)?.len(), t))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|t| t.1)
}
/// A journey as it stands in the books, for whoever wants to know more than once where a wagon is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Trip {
    n: usize,
    home: usize,
    to: usize,
    cut: f32,
    t: f64,
    fright: Option<f64>,
    lost: Option<f64>,
}
impl Trip {
    pub fn read(n: usize, b: &impl Books) -> Option<Trip> {
        let t = b.get(&key(n, "t"));
        if t <= 0.0 {
            return None;
        }
        let to = (b.u(&key(n, "g")) as usize).checked_sub(1).filter(|g| *g < PLACES)?;
        way(home(n), to)?;
        let (f, a) = (b.u(&key(n, "f")), b.get(&key(n, "a")));
        Some(Trip { n, home: home(n), to, cut: b.u(&key(n, "q")) as f32 * QUEUE, t, fright: (f == 1).then_some(a), lost: (f == 2).then_some(a) })
    }
    /// How it goes. `now` is the day and the hour as one number.
    pub fn at(&self, now: f64) -> Option<Haul> {
        let pace = pace(self.n);
        let mut h = Haul { stage: Stage::Hitching, home: self.home, to: self.to, s: 0.0, t: 0.0, flees: false, cut: self.cut, pace, aside: aside(self.n) };
        let (half, all) = h.legs()?;
        let when = self.lost.map_or(now, |a| now.min(a));
        let secs = ((when - self.t).max(0.0) * DAY) as f32 - HITCH;
        // whoever is attacked goes faster for a while
        let since = self.fright.map_or(f32::MAX, |a| ((when - a) * DAY) as f32);
        let s = secs * pace + if since == f32::MAX { 0.0 } else { since.clamp(0.0, FRIGHT) * (GALLOP - pace) };
        h.flees = since < FRIGHT;
        let rest = STAY * pace;
        (h.stage, h.s, h.t) = if secs < 0.0 {
            (Stage::Hitching, 0.0, secs + HITCH)
        } else if s < half {
            (Stage::Going, s, 0.0)
        } else if s < half + rest {
            (Stage::Unloading, half, (s - half) / pace)
        } else if s < all + rest {
            (Stage::Returning, s - rest, 0.0)
        } else {
            (Stage::Done, all, 0.0)
        };
        if let Some(a) = self.lost {
            (h.stage, h.t, h.flees) = (Stage::Lost, ((now - a) * DAY) as f32, false);
        }
        Some(h)
    }
}
/// How it goes for a wagon that is out. `now` is the day and the hour as one number.
pub fn haul(n: usize, b: &impl Books, now: f64) -> Option<Haul> {
    Trip::read(n, b)?.at(now)
}
/// Something comes for the wagon, and the horse runs. What it has gained by an earlier fright it keeps.
pub fn frighten(b: &mut impl Books, n: usize, now: f64) {
    if b.u(&key(n, "f")) == 1 {
        let gained = ((now - b.get(&key(n, "a"))) * DAY).clamp(0.0, FRIGHT as f64) * ((GALLOP - pace(n)) / pace(n)) as f64;
        b.add(&key(n, "t"), -gained / DAY);
    }
    b.set(&key(n, "a"), now);
    b.set(&key(n, "f"), 1.0);
}
/// How long a whole journey takes, in seconds.
pub fn journey(n: usize, to: usize) -> Option<f32> {
    Some((way(home(n), to)?.len() + way(to, home(n))?.len() + 2.0 * TURN) / pace(n) + STAY + HITCH)
}
pub fn load(b: &impl Books, n: usize) -> Vec<(String, f64)> {
    b.list(&key(n, "load.")).into_iter().filter(|l| l.1 > 0.0).collect()
}
/// How much of something is on its way to a town already.
fn coming(b: &impl Books, to: usize, id: &str) -> f64 {
    (0..PLACES).filter(|n| b.u(&key(*n, "g")) as usize == to + 1 && !b.on(&key(*n, "u"))).map(|n| b.get(&key(n, &format!("load.{id}")))).sum()
}
/// How much more wood or stone for building a town has room for.
fn yard(b: &impl Books, to: usize, id: &str) -> f64 {
    if !BUILDING.contains(&id) || !sites::grows(b, to) {
        return 0.0;
    }
    let have = b.get(&format!("{}{id}", barn(to)));
    (sites::YARD - have - (coming(b, to, id) - shops(city(to)).iter().map(|k| room(b, city(to), k, id)).sum::<f64>()).max(0.0)).max(0.0)
}
/// What houses are built of.
const BUILDING: [&str; 2] = ["log", "stone"];
/// What a town has room for, all its shops together.
fn wanted(b: &impl Books, to: usize, id: &str) -> f64 {
    (shops(city(to)).iter().map(|k| room(b, city(to), k, id)).sum::<f64>() - coming(b, to, id)).max(0.0)
}
fn value(id: &str) -> f64 {
    (worth(id) as f64).clamp(1.0, 60.0)
}
type Cargo = Vec<(String, f64)>;
/// What a villager would take to a town, and what it is worth to go there.
fn offer(b: &impl Books, n: usize, to: usize) -> (Cargo, f64) {
    let mut left = LOAD;
    // a village that builds keeps some wood and stone for itself
    let keeps = |id: &str| if sites::grows(b, n) { sites::RESERVE.iter().find(|r| r.0 == id).map_or(0.0, |r| r.1) } else { 0.0 };
    let has = |id: &str| (b.get(&format!("{}{id}", barn(n))).floor() - keeps(id)).max(0.0);
    let mut l: Cargo = CROFTS[n - VILLAGES].iter().chain(&GATHERED).map(|id| (id.to_string(), has(id))).filter(|g| g.1 > 0.0).collect();
    l.sort_by(|a, b| a.0.cmp(&b.0));
    l.dedup_by(|a, b| a.0 == b.0);
    for g in &mut l {
        g.1 = g.1.min(wanted(b, to, &g.0)).min(left);
        left -= g.1;
    }
    // and if there is room left they take something to build with, for whoever builds in town
    for id in BUILDING {
        let had = l.iter().position(|g| g.0 == id);
        let k = (has(id) - had.map_or(0.0, |i| l[i].1)).min(yard(b, to, id)).min(left).min(14.0);
        if k >= 1.0 {
            left -= k;
            match had {
                Some(i) => l[i].1 += k,
                None => l.push((id.to_string(), k)),
            }
        }
    }
    l.retain(|g| g.1 >= 1.0);
    // flour is worth little and somebody needs it all the same
    let v = l.iter().map(|g| g.1 * (6.0 + value(&g.0))).sum();
    (l, v)
}
/// Whatever those who go out for wood, herbs and stone carry home.
pub const GATHERED: [&str; 10] = ["log", "bark", "herb", "leaf", "shroom", "berries", "coal", "copper", "iron", "stone"];
/// What a merchant with so much gold would buy in one town for another: where there is plenty of something, and little of it there.
fn bargain(b: &impl Books, from: usize, to: usize, mut purse: f64) -> (Cargo, f64) {
    let (mut l, mut v, mut left): (Cargo, f64, f64) = (vec![], 0.0, LOAD);
    let (here, there) = (city(from), city(to));
    // whatever is needed most comes first
    let mut all: Vec<(f64, &str, f64)> = Vec::new();
    for kind in shops(here) {
        for (id, full) in wares(kind) {
            let spare = (stock(b, &format!("{here}.{kind}"), id) as f64 - *full as f64 * crate::trade::size(here) * 0.45).floor();
            if spare < 1.0 || all.iter().any(|g| g.1 == *id) {
                continue;
            }
            let few = shops(there).iter().filter(|k| uses(k, id)).map(|k| stock(b, &format!("{there}.{k}"), id) as f64).sum::<f64>();
            let need = wanted(b, to, id);
            all.push((need / (few + need).max(1.0), id, spare.min(need - few * 0.6)));
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, id, k) in all {
        let c = value(id);
        let k = k.min(left).min((purse / c).floor()).floor();
        if k >= 1.0 {
            (left, purse, v) = (left - k, purse - k * c, v + k * (6.0 + c));
            l.push((id.to_string(), k));
        }
    }
    (l, v)
}
/// What the towns have too little of, the worst first: which town, what, and how much of it they would take. Those in `here`
/// know that of their own.
pub fn wants(b: &impl Books, here: usize) -> Vec<(usize, String, u32)> {
    let mut l: Vec<(f64, usize, String, u32)> = Vec::new();
    for to in (0..VILLAGES).filter(|t| *t != here) {
        let there = city(to);
        let mut best: Option<(f64, &str, f64)> = None;
        for kind in shops(there) {
            for (id, _) in wares(kind) {
                let few = shops(there).iter().filter(|k| uses(k, id)).map(|k| stock(b, &format!("{there}.{k}"), id) as f64).sum::<f64>();
                let need = wanted(b, to, id);
                let (bad, lacks) = ((need - few) / need.max(1.0) * (1.0 + value(id).max(1.0).ln()), (need - few).floor());
                if lacks >= 2.0 && best.as_ref().is_none_or(|q| bad > q.0) { best = Some((bad, id, lacks)); }
            }
        }
        if let Some((bad, id, n)) = best { l.push((bad, to, id.to_string(), n as u32)); }
    }
    l.sort_by(|a, b| b.0.total_cmp(&a.0));
    l.into_iter().map(|q| (q.1, q.2, q.3)).collect()
}
/// Buys what is on a list over the counter, from whoever in the town has it.
fn fetch(b: &mut impl Books, n: usize, from: usize, l: &Cargo) {
    for (id, k) in l {
        let mut k = *k;
        for kind in shops(city(from)).iter().filter(|q| uses(q, id)) {
            let s = format!("{}.{kind}", city(from));
            let part = k.min(stock(b, &s, id) as f64);
            b.add(&format!("stock.{s}.{id}"), -part);
            b.add(&format!("store.{s}"), part * value(id));
            b.add(&format!("{}purse", barn(n)), -part * value(id));
            b.add(&key(n, &format!("load.{id}")), part);
            k -= part;
        }
    }
}
/// Sells what lies on a wagon in a town. Gives how much was sold, and for how much.
fn sell(b: &mut impl Books, n: usize, to: usize) -> (u32, f64) {
    let there = city(to);
    let (mut sold, mut sum) = (0, 0.0);
    for (id, k) in load(b, n) {
        let mut k = k;
        let c = (value(&id) * if n < VILLAGES { 1.2 } else { 1.0 }).round();
        for kind in shops(there).iter().filter(|q| uses(q, &id)) {
            let s = format!("{there}.{kind}");
            let part = k.min(room(b, there, kind, &id)).min((b.get(&format!("store.{s}")) / c).floor());
            if part < 1.0 {
                continue;
            }
            b.add(&format!("stock.{s}.{id}"), part);
            b.add(&format!("store.{s}"), -part * c);
            b.add(&format!("{}purse", barn(n)), part * c);
            (k, sold, sum) = (k - part, sold + part as u32, sum + part * c);
        }
        // whoever builds takes the rest of the wood and the stone
        let (purse, heap) = (format!("{}purse", barn(to)), format!("{}{id}", barn(to)));
        if BUILDING.contains(&id.as_str()) && n >= VILLAGES && sites::grows(b, to) {
            let part = k.min(sites::YARD - b.get(&heap)).min(((b.get(&purse) - 60.0) / c).floor());
            if part >= 1.0 {
                b.add(&heap, part);
                b.add(&purse, -part * c);
                b.add(&format!("{}purse", barn(n)), part * c);
                (k, sold, sum) = (k - part, sold + part as u32, sum + part * c);
            }
        }
        b.set(&key(n, &format!("load.{id}")), k);
    }
    (sold, sum)
}
/// Where a wagon had better go, and with what. If somebody looks, it sets out from where it stands, and nowhere else.
pub fn plan(b: &impl Books, n: usize, seen: bool, most: f32) -> Option<(usize, Cargo)> {
    let mut best: (f64, usize, Cargo) = (0.0, 0, vec![]);
    let stands = Haul::parked(n, b)?.at();
    for to in (0..VILLAGES).filter(|t| *t != n) {
        let Some(w) = way(n, to).filter(|w| w.len() < REACH && journey(n, to).is_some_and(|t| t < most)) else { continue };
        let from = Haul { to, ..Haul::parked(n, b)? }.at();
        if seen && (from[0] - stands[0]).hypot(from[1] - stands[1]) > 1.5 {
            continue;
        }
        let (l, v) = if n < VILLAGES { bargain(b, n, to, b.get(&format!("{}purse", barn(n)))) } else { offer(b, n, to) };
        let score = v / (500.0 + w.len() as f64);
        if l.iter().map(|g| g.1).sum::<f64>() >= 14.0 && score > best.0 {
            best = (score, to, l);
        }
    }
    (best.0 > 0.0).then_some((best.1, best.2))
}
/// The first place in the queue outside of a town that is free, if the road there and back is clear when one goes now: at no
/// moment two wagons are too close, unless they are merely passing each other.
fn clear(b: &impl Books, n: usize, to: usize, now: f64) -> Option<u32> {
    let end = way(home(n), to)?.at(f32::MAX);
    let others: Vec<(Trip, u32)> = (0..ALL).filter(|o| *o != n).filter_map(|o| Some((Trip::read(o, b)?, b.u(&key(o, "q"))))).collect();
    let taken: Vec<u32> = others.iter().filter(|(o, _)| o.to == to && way(o.home, to).is_some_and(|w| { let q = w.at(f32::MAX); (q[0] - end[0]).hypot(q[1] - end[1]) < 12.0 })).map(|o| o.1).collect();
    // the first place belongs to the wagon that lives there, and one a little farther out to its coach
    let q = (1..9).find(|q| !taken.contains(q) && !(*q == ASIDE && COACHES.iter().any(|c| c.0 == to)))?;
    let me = Trip { n, home: home(n), to, cut: q as f32 * QUEUE, t: now, fright: None, lost: None };
    const STEP: usize = 3;
    let mine: Vec<(f64, Spot)> = (HITCH as usize..journey(n, to)? as usize).step_by(STEP).filter_map(|t| {
        let t = now + t as f64 / DAY;
        let h = me.at(t).filter(|h| h.stage != Stage::Done)?;
        Some((t, h.spot(h.s)?))
    }).collect();
    let bounds = |a: [f32; 4], p: [f32; 2]| [a[0].min(p[0]), a[1].min(p[1]), a[2].max(p[0]), a[3].max(p[1])];
    let mut mine_in = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    mine.iter().for_each(|m| mine_in = bounds(mine_in, m.1.0));
    let busy = others.iter().any(|(o, _)| {
        // whoever drives somewhere else altogether is out of the way
        let Some((c, d)) = way(o.home, o.to).zip(way(o.to, o.home)) else { return false };
        let k = c.around();
        let l = d.around();
        let far = |k: &[f32; 4]| k[0] > mine_in[2] + 8.0 || k[2] < mine_in[0] - 8.0 || k[1] > mine_in[3] + 8.0 || k[3] < mine_in[1] - 8.0;
        if far(k) && far(l) {
            return false;
        }
        mine.iter().any(|(t, (p, d))| {
            let Some((q, e)) = o.at(*t).filter(|h| h.stage != Stage::Done).and_then(|h| h.spot(h.s)) else { return false };
            let far = (p[0] - q[0]).hypot(p[1] - q[1]);
            far < if d[0] * e[0] + d[1] * e[1] > 0.3 { 9.0 } else { 2.2 }
        })
    });
    (!busy).then_some(q)
}
/// Loads a wagon and sends it off, if it can be back after so many seconds. Gives where to, and how much is on it.
pub fn set_out(b: &mut impl Books, n: usize, now: f64, seen: bool, most: f32) -> Option<(usize, u32)> {
    let (to, l) = plan(b, n, seen, most)?;
    let q = clear(b, n, to, now)?;
    if n < VILLAGES {
        fetch(b, n, n, &l);
    } else {
        for (id, k) in &l {
            b.add(&format!("{}{id}", barn(n)), -*k);
            b.set(&key(n, &format!("load.{id}")), *k);
        }
    }
    for (k, v) in [("g", to as f64 + 1.0), ("p", to as f64 + 1.0), ("t", now), ("q", q as f64), ("u", 0.0), ("f", 0.0), ("a", 0.0)] {
        b.set(&key(n, k), v);
    }
    Some((to, l.iter().map(|g| g.1 as u32).sum()))
}
/// Sends a coach on its way, if it has stood long enough and the road is clear. Gives where to.
pub fn coach_out(b: &mut impl Books, n: usize, now: f64) -> Option<usize> {
    let (_, to) = coach(n)?;
    if leaves_in(b, n, now)? > 0.0 { return None; }
    let q = clear(b, n, to, now)?;
    for (k, v) in [("g", to as f64 + 1.0), ("p", to as f64 + 1.0), ("t", now), ("q", q as f64), ("u", 1.0), ("f", 0.0), ("a", 0.0)] {
        b.set(&key(n, k), v);
    }
    Some(to)
}
/// It is home again, and stands there for a while.
pub fn coach_home(b: &mut impl Books, n: usize, now: f64) {
    forget(b, n);
    b.set(&key(n, "w"), now.max(0.001));
}
/// How long before a coach that is at home leaves, in seconds, as far as anybody can say. Nothing if it is out.
pub fn leaves_in(b: &impl Books, n: usize, now: f64) -> Option<f32> {
    coach(n)?;
    if b.get(&key(n, "t")) > 0.0 { return None; }
    let stood = (((now - b.get(&key(n, "w"))) * DAY) as f32).max(0.0);
    let night = if now.fract() > LAST { ((1.0 - now.fract()) * DAY) as f32 } else { 0.0 };
    Some((REST - stood).max(night).max(0.0))
}
/// When a coach leaves a town the next time and where it goes from there: how many seconds that is from now.
pub fn next(b: &impl Books, n: usize, from: usize, now: f64) -> Option<(usize, f32)> {
    let (at, to) = coach(n)?;
    let (there, back) = (way(at, to)?.len() / TROT, way(to, at)?.len() / TROT);
    let trip = Trip::read(n, b);
    let since = trip.map(|t| ((now - t.t) * DAY) as f32 - HITCH);
    if from == at {
        let whole = there + back + STAY + 4.0;
        return Some((to, match since { Some(s) => (whole - s).max(0.0) + REST, None => leaves_in(b, n, now)? }));
    }
    (from == to).then(|| (at, match since {
        Some(s) if s < there + STAY => there + STAY - s,
        Some(s) => (there + back + STAY - s).max(0.0) + REST + HITCH + there + STAY,
        None => leaves_in(b, n, now).unwrap_or(0.0) + HITCH + there + STAY,
    }))
}
/// The shops take what they have room for and can pay, and with the money one buys what is needed at home. Gives how much was
/// sold, and for how much.
pub fn unload(b: &mut impl Books, n: usize) -> (u32, f64) {
    let to = (b.u(&key(n, "g")) as usize).saturating_sub(1);
    let purse = format!("{}purse", barn(n));
    let (sold, sum) = sell(b, n, to);
    if n < VILLAGES {
        let (l, _) = bargain(b, to, n, b.get(&purse));
        fetch(b, n, to, &l);
    } else {
        for (id, most) in LARDER {
            for kind in ["bakery", "kitchen", "apothecary"] {
                let s = format!("{}.{kind}", city(to));
                let c = value(id) * 2.0;
                let k = (most as f64 - b.get(&format!("{}{id}", barn(n)))).min(stock(b, &s, id) as f64 - 2.0).min((b.get(&purse) / c).floor()).floor();
                if k >= 1.0 && !b.on(&key(n, &format!("load.{id}"))) {
                    b.add(&format!("stock.{s}.{id}"), -k);
                    b.add(&format!("store.{s}"), k * c);
                    b.add(&purse, -k * c);
                    b.set(&key(n, &format!("load.{id}")), k);
                }
            }
        }
        // whatever is missing at home for a house one can buy from those who build in town
        let grows = sites::grows(b, n);
        for (id, keep) in sites::RESERVE.into_iter().filter(|_| grows) {
            let (heap, c) = (format!("{}{id}", barn(to)), value(id));
            let short = keep * 1.5 - b.get(&format!("{}{id}", barn(n)));
            let k = short.min(b.get(&heap) - 8.0).min((b.get(&purse) / c).floor()).floor();
            if k >= 1.0 && !b.on(&key(n, &format!("load.{id}"))) {
                b.add(&heap, -k);
                b.add(&format!("{}purse", barn(to)), k * c);
                b.add(&purse, -k * c);
                b.set(&key(n, &format!("load.{id}")), k);
            }
        }
    }
    b.set(&key(n, "u"), 1.0);
    (sold, sum)
}
/// It is home again. A merchant sells what they bought abroad, and what is left goes into the barn, or on some shelf.
pub fn come_home(b: &mut impl Books, n: usize) {
    if n < VILLAGES {
        sell(b, n, n);
    }
    for (id, k) in load(b, n) {
        if n < VILLAGES {
            for kind in shops(city(n)).iter().filter(|q| uses(q, &id)).take(1) {
                b.add(&format!("stock.{}.{kind}.{id}", city(n)), k);
            }
        } else {
            b.add(&format!("{}{id}", barn(n)), k);
        }
    }
    forget(b, n);
}
/// Nothing is left of the journey but where it began.
pub fn forget(b: &mut impl Books, n: usize) {
    let p = b.get(&key(n, "p"));
    b.forget(&key(n, ""));
    b.set(&key(n, "p"), p);
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::books::Hero;
    use crate::trade::{open_books, sells, trade_hour, HOUR};
    /// Some weeks of the whole trade, without anybody playing. Gives how full each shop has been, and what never came.
    fn weeks(days: usize, idle: &[usize]) -> (Hero, std::collections::BTreeMap<String, (f64, f64)>, u32) {
        let mut b = Hero::default();
        let mut seed = 7u32;
        let mut roll = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / (1u32 << 24) as f32
        };
        for p in 0..VILLAGES {
            for k in shops(city(p)) {
                open_books(&mut b, k, city(p));
            }
        }
        fill_barns(&mut b);
        let mut full = std::collections::BTreeMap::new();
        let (mut hour, mut trips) = (0.0, 0);
        for step in 0..(days * 300) {
            let now = 1.0 + step as f64 / 300.0;
            b.n.insert("day".into(), now.floor());
            hour += 5.0;
            if hour >= HOUR {
                hour -= HOUR;
                harvest(&mut b, &[4; 34], &mut roll);
                trade_hour(&mut b, 12, &mut roll);
                if step > 600 {
                    for p in 0..VILLAGES {
                        for kind in shops(city(p)) {
                            for (id, n) in b.list(&format!("stock.{}.{kind}.", city(p))) {
                                assert!(n >= 0.0 && n.fract() == 0.0, "{n} of {id}");
                                let e: &mut (f64, f64) = full.entry(format!("{}.{kind}.{id}", city(p))).or_default();
                                e.0 += n;
                            }
                        }
                    }
                    full.entry("hours".into()).or_default().0 += 1.0;
                }
            }
            if step % 300 == 200 {
                // and those who go out come home
                for p in (VILLAGES..PLACES).chain([9; 5]) {
                    bring(&mut b, p, if p == 9 { 2 } else { p % 3 });
                }
            }
            for n in (0..PLACES).filter(|n| !idle.contains(n)) {
                match haul(n, &b, now) {
                    None if now.fract() < 0.4 && roll() < 0.05 => trips += set_out(&mut b, n, now, false, f32::MAX).is_some() as u32,
                    Some(h) if h.stage == Stage::Unloading && !b.on(&key(n, "u")) => drop(unload(&mut b, n)),
                    Some(h) if h.stage == Stage::Done => come_home(&mut b, n),
                    _ => {}
                }
            }
        }
        (b, full, trips)
    }
    #[test]
    fn the_towns_live_on_what_the_wagons_bring() {
        let (b, full, trips) = weeks(20, &[]);
        let hours = full["hours"].0;
        println!("{trips} journeys in 20 days");
        let mean = |k: &str| full.get(k).map_or(0.0, |f| f.0 / hours);
        for p in 0..VILLAGES {
            for kind in shops(city(p)) {
                let l: Vec<String> = full.iter().filter_map(|(k, _)| Some((k.strip_prefix(&format!("{}.{kind}.", city(p)))?, mean(k)))).map(|(id, n)| format!("{id} {n:.0}")).collect();
                println!("{} {kind} ({:.0} gold): {}", city(p), b.get(&format!("store.{}.{kind}", city(p))), l.join(", "));
            }
        }
        for p in 0..PLACES {
            println!("{}: {:?}", routes::name(p), b.list(&barn(p)));
        }
        println!("on the racks: {:?}", (0..VILLAGES).map(|p| (city(p), crate::equipment::supply(&b, city(p)))).collect::<Vec<_>>());
        assert!((0..VILLAGES).filter(|p| crate::equipment::supply(&b, city(*p)) > 80).count() >= 7);
        for p in 0..VILLAGES {
            for (kind, id) in [("kitchen", "bread"), ("kitchen", "ale"), ("kitchen", "apple"), ("apothecary", "herb"), ("smithy", "coal")] {
                assert!(mean(&format!("{}.{kind}.{id}", city(p))) >= 1.0, "there is hardly any {id} in {}", city(p));
            }
            let brewed: f64 = full.keys().filter(|k| k.starts_with(&format!("{}.apothecary.", city(p))) && k.contains("potion")).map(|k| mean(k)).sum();
            assert!(brewed > 0.5, "no potions in {}", city(p));
        }
        for (k, _) in b.list("stock.") {
            let l: Vec<&str> = k.splitn(3, '.').collect();
            assert!(sells(l[1], l[2]) || uses(l[1], l[2]), "what is {} to the {} in {}", l[2], l[1], l[0]);
        }
    }
    #[test]
    fn a_wagon_rolls_without_a_jerk() {
        for (n, to) in [(11, 0), (12, 0), (43, 3), (0, 8), (36, 1), (5, 0)] {
            let mut b = Hero::default();
            for (k, v) in [("g", to as f64 + 1.0), ("t", 1.0), ("q", 2.0)] {
                b.set(&key(n, k), v);
            }
            let all = journey(n, to).unwrap() - 2.0 * 2.0 * QUEUE / PACE;
            let mut last: Option<(Haul, Spot, Spot)> = None;
            let mut seen = vec![];
            for i in 0..(all as usize * 10) {
                let h = haul(n, &b, 1.0 + i as f64 / 10.0 / DAY).unwrap();
                if seen.last() != Some(&h.stage) {
                    seen.push(h.stage);
                }
                let (w, o) = (h.spot(h.s - 1.4).unwrap(), h.spot(h.s + 2.0).unwrap());
                let far = |a: &Spot, b: &Spot| (a.0[0] - b.0[0]).hypot(a.0[1] - b.0[1]);
                if let Some((q, a, c)) = &last {
                    for (x, y) in [(&w, a), (&o, c)] {
                        assert!(far(x, y) < 0.55, "{} to {}: a jump of {} m at {} of {:?}", routes::name(n), routes::name(to), far(x, y), q.s, q.stage);
                        let turn = x.1[0] * y.1[0] + x.1[1] * y.1[1];
                        assert!(turn > 0.94, "{} to {}: turns at once at {}", routes::name(n), routes::name(to), q.s);
                    }
                }
                // the horse is in front of the wagon
                let ahead = ((o.0[0] - w.0[0]) * w.1[0] + (o.0[1] - w.0[1]) * w.1[1], far(&o, &w));
                assert!(ahead.0 > 1.4 && ahead.1 < 5.0, "{ahead:?} at {} from {} to {}", h.s, routes::name(n), routes::name(to));
                last = Some((h, w, o));
            }
            assert_eq!(seen, [Stage::Hitching, Stage::Going, Stage::Unloading, Stage::Returning], "{all}");
            // and when something is after it, it goes on from where it was
            let now = 1.0 + 40.0 / DAY;
            let was = haul(n, &b, now).unwrap().s;
            frighten(&mut b, n, now);
            assert!((haul(n, &b, now).unwrap().s - was).abs() < 0.1 && (haul(n, &b, now + 10.0 / DAY).unwrap().s - was - 75.0).abs() < 1.0);
            let again = haul(n, &b, now + 30.0 / DAY).unwrap();
            frighten(&mut b, n, now + 30.0 / DAY);
            assert!((haul(n, &b, now + 30.0 / DAY).unwrap().s - again.s).abs() < 0.2 && !again.flees);
        }
    }
    #[test]
    fn the_coaches_go_all_day_and_the_board_tells_the_truth() {
        let mut b = Hero::default();
        let (mut left, mut told, mut wrong) = (vec![0; ALL], vec![None; ALL], 0);
        for s in 0..(DAY as usize * 2) {
            let now = 1.0 + s as f64 / DAY;
            for n in PLACES..ALL {
                let (home, to) = coach(n).unwrap();
                if s % 100 == 0 {
                    // what it says, and when it is so
                    let (t, secs) = next(&b, n, home, now).unwrap();
                    assert_eq!(t, to);
                    assert!(next(&b, n, to, now).unwrap().0 == home && next(&b, n, (home + 3) % VILLAGES, now).is_none_or(|q| q.0 != home || (home + 3) % VILLAGES == to));
                    if told[n].is_none() { told[n] = Some(s as f32 + secs); }
                }
                match haul(n, &b, now) {
                    Some(h) if h.stage == Stage::Done => coach_home(&mut b, n, now),
                    Some(_) => {}
                    None => if coach_out(&mut b, n, now).is_some() {
                        left[n] += 1;
                        if let Some(t) = told[n].take() { if (t - s as f32).abs() > 45.0 { wrong += 1; } }
                        assert!(now.fract() <= LAST + 0.001, "a coach leaves in the dark");
                    },
                }
            }
        }
        let l: Vec<i32> = left[PLACES..].to_vec();
        println!("journeys in two days: {l:?}, {wrong} times not as it was said");
        assert!(l.iter().all(|k| (3..12).contains(k)) && wrong <= l.iter().sum::<i32>() / 4);
        // two of them are never in the same place
        for (i, n) in (PLACES..ALL).enumerate() {
            assert!(fare(n) >= 5 && fare(n) < 40);
            for o in PLACES..PLACES + i {
                let (p, q) = (Haul::parked(n, &b).unwrap().at(), Haul::parked(o, &b).unwrap().at());
                assert!((p[0] - q[0]).hypot(p[1] - q[1]) > 20.0);
            }
        }
    }
    #[test]
    fn when_no_wagon_comes_the_shelves_are_empty() {
        let (_, with, _) = weeks(12, &[]);
        let (b, without, _) = weeks(12, &(0..PLACES).collect::<Vec<_>>());
        let sum = |l: &std::collections::BTreeMap<String, (f64, f64)>| l.iter().filter(|k| k.0 != "hours").map(|k| k.1.0).sum::<f64>() / l["hours"].0;
        println!("{:.0} things on the shelves, and {:.0} without wagons", sum(&with), sum(&without));
        assert!(sum(&without) < sum(&with) * 0.5);
        // the dwarves have a mine of their own
        assert!((0..VILLAGES).filter(|p| city(*p) != "dwarf").all(|p| crate::equipment::supply(&b, city(p)) < 60), "a smith without iron");
    }
}
