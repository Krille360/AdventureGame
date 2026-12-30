//! People who build houses. When a village or a town does well somebody wants to move there (`lore::sites`), and then those
//! who live there go to a plot that is free and build: they dig, lay the stones of the foot, raise the frame, close the walls,
//! climb up to lay the roof, hang a lantern by the door and lay stones from there to the street. The house grows piece by
//! piece under their hands, and when it is done a couple moves in and stays. A village that has grown gets a store, a square
//! laid with stones and a palisade in the same way, by the same people.
//!
//! What nobody sees is decided once a second (`rounds`). Near a player a stroke is only done by somebody who stands there and
//! does it.
use super::errands::Round;
use super::folk::{Calm, Folk, F};
use super::haul::{place_of, DRIVERS};
use super::people::PEOPLE;
use super::steps::{Go, Steps};
use super::*;
use crate::actors::clips::*;
use crate::actors::gestures::FORGE;
use crate::world::built::cottages::{self, frame, spot, Cottage, SCAFFOLD};
use crate::world::built::hamlet::{self, Bit};
use crate::world::map::Block;
use lore::routes::{name, PLACES};
use lore::estates;
use lore::sites::{self, along, key, kind, phase, place, work, Kind, Phase, Works, HALF, JOBS, SITES, SQUARE, STROKE};
use lore::Books;
use std::sync::OnceLock;

const DAY: f64 = needs::DAY as f64;
/// When they work, as parts of a day, and how long somebody waits with beginning, in seconds.
const HOURS: std::ops::Range<f64> = 0.02..0.47;
const IDLE: f64 = 90.0;
/// How many build a house together, and how many move in.
const CREW: usize = 3;
pub const FAMILY: usize = 2;
/// Seconds until everybody does something else, and for one walk from the heap to the wall and back.
const SHIFT: f64 = 72.0;
const CARRY: f64 = 18.0;
/// How far up from the ground the ladder stands from the end of the platform, and how fast one climbs.
const LADDER: f32 = 0.85;
const CLIMB: f32 = 1.1;

/// The first of those who move into new houses. Two for each plot, and after them those
/// who keep the stores, one for each village.
pub const NEWCOMERS: usize = DRIVERS + PLACES;
pub const KEEPERS: usize = NEWCOMERS + SITES.len() * FAMILY;
/// Whoever works in the large houses of the towns (`lore::places::HOUSES`) or sits there, last of all.
pub const STAFF: usize = KEEPERS + PLACES - lore::routes::VILLAGES;
/// The job that has to be finished before somebody lives there who is not there from the beginning.
pub fn home_of(i: usize) -> Option<usize> {
    if i >= STAFF {
        return None;
    }
    if i >= KEEPERS {
        return Some(sites::job(Kind::Store, i - KEEPERS));
    }
    i.checked_sub(NEWCOMERS).map(|k| k / FAMILY)
}
/// Whether somebody lives in the world yet: whoever moves into a house does so when it is finished.
pub fn here(b: &impl Books, i: usize) -> bool {
    home_of(i).is_none_or(|n| sites::built(b, n))
}
/// Those who do each job: who lives nearest to it and has no counter, no title and nobody to wait on.
pub fn crew(n: usize) -> &'static [usize] {
    static ALL: OnceLock<Vec<Vec<usize>>> = OnceLock::new();
    &ALL.get_or_init(|| {
        const FINE: [&str; 15] = ["Courtier", "Noble", "Page", "Envoy", "Clerk", "Scholar", "Scribe", "Retired Hero", "Musician", "Cartographer", "Harpist", "Drummer", "Shaman", "Star Reader", "Lamplighter"];
        let free = |d: &F| [d.title, d.shop, d.role, d.stance, d.ruler, d.court, d.elder].iter().all(|t| t.is_empty()) && !(d.keeper || d.named || d.always || d.sit || d.hollow) && !FINE.contains(&d.name);
        let mut homes = vec![Vec::new(); PLACES];
        for i in (0..DRIVERS).filter(|i| free(&PEOPLE[*i]) && !town::twins()[*i]) {
            homes[place_of(i).unwrap_or(0)].push(i);
        }
        (0..JOBS).map(|n| {
            let mut l = homes[place(n)].clone();
            let c = frame(n).0;
            let far = |i: &usize| (PEOPLE[*i].x - c[0]).hypot(PEOPLE[*i].z - c[2]);
            l.sort_by(|a, b| far(a).total_cmp(&far(b)));
            l.truncate(CREW);
            l
        }).collect()
    })[n]
}
/// The jobs somebody may have to do, and as which of those who do them.
fn jobs(i: usize) -> &'static [(usize, usize)] {
    static ALL: OnceLock<HashMap<usize, Vec<(usize, usize)>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut l: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
        for n in 0..JOBS {
            crew(n).iter().enumerate().for_each(|(j, i)| l.entry(*i).or_default().push((n, j)));
        }
        l
    }).get(&i).map_or(&[], |l| l)
}
/// Whether somebody is needed where a house is being built, and has no time to go anywhere else.
pub fn employed(b: &impl Books, i: usize) -> bool {
    jobs(i).iter().any(|(n, _)| sites::works(b, *n).is_some_and(|w| w.lacks().is_none()))
}
fn dead(b: &impl Books, i: usize, day: f64) -> bool {
    let k = Play::ident(&PEOPLE[i]);
    b.on(&format!("{k}.n")) && day < b.get(&k)
}
/// Where they are at work just now, for whoever asks whether anybody sees it.
pub fn scene_of(n: usize, w: u32) -> [f32; 2] {
    let c = match kind(n) {
        (Kind::Wall, v) => hamlet::on_ring(v, step_of(v, w), 0.0),
        _ => spot(n, Vec3::ZERO),
    };
    [c.x, c.z]
}
/// The step of a palisade that is next.
fn step_of(v: usize, w: u32) -> f32 {
    let l = hamlet::bits(v);
    match l.get(hamlet::bit_at(v, w).min(l.len().max(1) - 1)) {
        Some(Bit::Stakes(i)) => *i as f32,
        Some(Bit::Gate(i, _)) => *i as f32 - 0.5,
        None => 0.0,
    }
}
/// Begins to build where somebody wants to live, and goes on with it where nobody looks. Gives what is worth a line in the log.
pub fn rounds(b: &mut impl Books, r: &mut Round) -> Vec<String> {
    let mut told = Vec::new();
    let (day, hour) = (r.now.floor(), r.now.fract());
    if !HOURS.contains(&hour) {
        return told;
    }
    for p in 0..PLACES {
        let Some(n) = sites::busy(b, p) else {
            if (r.roll)() < r.dt / IDLE {
                if let Some(n) = sites::begin(b, p, r.now) {
                    let c = frame(n).0;
                    told.push(format!("in {} they begin to build {} at {:.0} {:.0}", name(p), called(n), c[0], c[2]));
                }
            }
            continue;
        };
        if sites::works(b, n).is_none_or(|w| w.lacks().is_some() || (r.seen)(scene_of(n, w.w))) {
            continue;
        }
        for i in crew(n) {
            if (r.roll)() < r.dt * STROKE && !dead(b, *i, day) && !b.on(&format!("errand.{i}.t")) && sites::stroke(b, n, r.now) {
                told.push(done(n));
                break;
            }
        }
    }
    told
}
pub fn called(n: usize) -> &'static str {
    match kind(n).0 { Kind::House => "a house", Kind::Store => "a store", Kind::Square => "a square", Kind::Wall => "a palisade", _ => "something" }
}
/// What is said of something that is finished.
fn done(n: usize) -> String {
    let c = frame(n).0;
    format!("{} in {} is finished at {:.0} {:.0}{}", called(n), name(place(n)), c[0], c[2], if kind(n).0 == Kind::House { ", and somebody moves in" } else { "" })
}

// ---------- what they do ----------
/// What somebody does just now where a house is being built.
#[derive(Clone, Copy)]
pub struct Chore {
    pub n: usize,
    /// Where they stand, seen from the middle of the floor, and what they look at.
    at: [f32; 2],
    face: [f32; 2],
    clip: Option<&'static Clip>,
    pub tool: &'static str,
    /// What they carry on their shoulder: a log or a stone.
    pub load: &'static str,
    /// Up on the platform: towards the street, or behind the house.
    pub up: Option<bool>,
}
/// What lies about where they build, seen from the middle of the floor, and half of the room each takes.
#[derive(Clone, Copy, Default)]
struct Lies {
    logs: Option<[f32; 4]>,
    stones: Option<[f32; 4]>,
    trestle: Option<[f32; 4]>,
}
/// `nook` is a place that is free, for whoever builds something that has no yard of its own.
fn lies(n: usize, w: u32, nook: [f32; 2]) -> Lies {
    match kind(n).0 {
        Kind::House => Lies { logs: (phase(n, w) != Phase::Paving).then_some([6.45, -0.9, 0.48, 0.9]), stones: Some([6.35, -3.05, 0.6, 0.5]), trestle: Some([6.15, 2.35, 0.8, 0.28]) },
        Kind::Store => Lies { logs: Some([-1.25, -0.40, 0.48, 0.9]), trestle: Some([1.30, -0.50, 0.8, 0.28]), stones: None },
        Kind::Square => Lies { stones: Some([nook[0], nook[1], 0.6, 0.5]), ..Lies::default() },
        Kind::Wall => Lies { logs: Some([nook[0], nook[1], 0.48, 0.9]), ..Lies::default() },
        // what is small has its heap behind it
        Kind::Fence | Kind::Gate => Lies { logs: Some([0.0, -1.5, 0.48, 0.9]), stones: (kind(n).0 == Kind::Gate).then_some([1.6, -1.5, 0.6, 0.5]), trestle: None },
        Kind::Well => Lies { logs: Some([-2.6, -0.4, 0.48, 0.9]), stones: Some([2.6, -0.4, 0.6, 0.5]), trestle: None },
        Kind::Lantern => Lies { logs: Some([-1.3, 0.0, 0.48, 0.9]), stones: Some([1.3, 0.0, 0.6, 0.5]), trestle: None },
    }
}
/// So far along the walls, from the corner to the left of the door and round against the sun: where one stands, and what is
/// in front of one. `half` is half of what stands there.
fn beside(half: [f32; 2], k: f32) -> ([f32; 2], [f32; 2]) {
    let [w, d] = half;
    let mut s = k.rem_euclid(1.0) * (w + d) * 4.0;
    let off = 0.78;
    for (from, dir, out, long) in [([-w, d], [1.0, 0.0], [0.0, 1.0], w * 2.0), ([w, d], [0.0, -1.0], [1.0, 0.0], d * 2.0), ([w, -d], [-1.0, 0.0], [0.0, -1.0], w * 2.0), ([-w, -d], [0.0, 1.0], [-1.0, 0.0], d * 2.0)] {
        if s < long {
            let q = [from[0] + dir[0] * s, from[1] + dir[1] * s];
            return ([q[0] + out[0] * off, q[1] + out[1] * off], q);
        }
        s -= long;
    }
    ([-w, d + off], [-w, d])
}
/// A little to one side of where somebody works, and nearer to a heap than they are, for whoever brings them something.
fn by_them(c: &Chore, heap: [f32; 2]) -> ([f32; 2], [f32; 2]) {
    let d = [c.face[0] - c.at[0], c.face[1] - c.at[1]];
    let l = d[0].hypot(d[1]).max(0.01);
    let side = [d[1] / l * 1.15, -d[0] / l * 1.15];
    let q = [1.0f32, -1.0].map(|k| [c.at[0] + side[0] * k, c.at[1] + side[1] * k]);
    let far = |q: &[f32; 2]| (q[0] - heap[0]).hypot(q[1] - heap[1]);
    let q = if far(&q[0]) < far(&q[1]) { q[0] } else { q[1] };
    (q, [q[0] + d[0], q[1] + d[1]])
}
/// What one of those who build has to do now. `now` is the day and the hour as one number.
fn chore(w: &Works, j: usize, now: f64, nook: [f32; 2]) -> Chore {
    let n = w.n;
    let t = now * DAY;
    let role = ((t / SHIFT) as usize + j) % CREW;
    let part = w.phase();
    let k = along(n, part, w.w);
    let c = |at: [f32; 2], face: [f32; 2], clip: &'static Clip, tool: &'static str| Chore { n, at, face, clip: Some(clip), tool, load: "", up: None };
    let round = |half: [f32; 2], k: f32, clip: &'static Clip, tool: &'static str| { let (a, f) = beside(half, k); c(a, f, clip, tool) };
    let things = lies(n, w.w, nook);
    const SHED: [f32; 2] = [2.55, 1.75];
    // the one whose work one sees the most of, and the one beside them
    let (wall, second) = match (kind(n), part) {
        ((Kind::House, _), Phase::Digging) => (round(HALF, k, &MINE, "tool.pickaxe"), Some(round(HALF, k + 0.4, &MINE, "tool.pickaxe"))),
        ((Kind::House, _), Phase::Footing) => (round(HALF, k * 2.0, &GATHER, ""), None),
        ((Kind::House, _), Phase::Frame) => (round(HALF, k * 2.0, &FORGE, "hand.hammer"), None),
        ((Kind::House, _), Phase::Walls) => (round(HALF, k * 3.0, &FORGE, "hand.hammer"), None),
        ((Kind::House, _), Phase::Roof) => {
            let front = k < 0.5;
            let z = if front { 1.0 } else { -1.0 };
            let x = if (k * 17.0) as usize % 2 == 0 { -1.5 } else { 1.5 };
            (Chore { up: Some(front), ..c([x, z * (HALF[1] + SCAFFOLD[0])], [x, 0.0], &FORGE, "hand.hammer") }, None)
        }
        // the door and all that is around it, and then the stones that lead to it
        ((Kind::House, _), Phase::Finish) => { let x = [-1.3, 1.3, 0.55][(k * 5.0) as usize % 3]; (c([x, HALF[1] + 0.95], [x, HALF[1]], &FORGE, "hand.hammer"), None) }
        ((Kind::House, h), _) => {
            let [from, to] = cottages::lane(h);
            let z = from + (to - from) * k;
            (c([1.25, z], [0.2, z], &GATHER, ""), Some(c([-1.25, (z + 0.8).min(to)], [-0.2, (z + 0.8).min(to)], &GATHER, "")))
        }
        ((Kind::Store, _), Phase::Digging) => (round(SHED, k, &MINE, "tool.pickaxe"), Some(round(SHED, k + 0.4, &MINE, "tool.pickaxe"))),
        ((Kind::Store, _), Phase::Finish) => { let x = [-1.1, 0.2, 1.2][(k * 5.0) as usize % 3]; (c([x, SHED[1] + 0.85], [x, SHED[1]], &FORGE, "hand.hammer"), None) }
        ((Kind::Store, _), _) => (round(SHED, k * 2.0, &FORGE, "hand.hammer"), None),
        ((Kind::Square, _), Phase::Digging) => {
            let on = |a: f32, r: f32| [a.sin() * r, a.cos() * r];
            let a = k * TAU;
            (c(on(a, SQUARE - 0.7), on(a, SQUARE + 0.3), &MINE, "tool.pickaxe"), Some(c(on(a + 2.2, SQUARE - 0.7), on(a + 2.2, SQUARE + 0.3), &MINE, "tool.pickaxe")))
        }
        ((Kind::Square, v), _) => {
            let l = hamlet::stones(v);
            let mid = spot(n, Vec3::ZERO);
            let lay = |k: f32| {
                let q = &l[((l.len() as f32 * k) as usize).min(l.len() - 1)];
                let p = (q[0] + q[1] + q[2] + q[3]) * 0.25 - mid;
                // one kneels on what is not laid yet
                let r = p.flat().max(0.2);
                c([p.x * (r + 0.75) / r, p.z * (r + 0.75) / r], [p.x, p.z], &GATHER, "")
            };
            (lay(k), Some(lay((k + 0.05).min(1.0))))
        }
        ((Kind::Wall, v), _) => {
            let mid = spot(n, Vec3::ZERO);
            let s = step_of(v, w.w);
            let at = |s: f32, out: f32| { let p = hamlet::on_ring(v, s, out) - mid; [p.x, p.z] };
            (c(at(s, -1.0), at(s, 0.0), &FORGE, "hand.hammer"), Some(c([nook[0], nook[1] - 1.75], [nook[0], nook[1] - 0.8], &CHOPWOOD, "tool.axe")))
        }
        // what players build is nobody else's work
        _ => (round(SHED, k, &FORGE, "hand.hammer"), None),
    };
    match role {
        0 => wall,
        1 => second.unwrap_or_else(|| match (part, things.stones, things.trestle) {
            (Phase::Footing, Some(s), _) => c([s[0] - 1.35, s[1] + 0.25], [s[0], s[1]], &MINE, "tool.pickaxe"),
            // the store is built around the trestle, and there is more room behind it
            (_, _, Some(t)) => { let z = if kind(n).0 == Kind::Store { -0.88 } else { 0.88 }; c([t[0], t[1] + z], [t[0], t[1]], &SAWING, "tool.saw") }
            _ => wall,
        }),
        _ if part == Phase::Digging => match kind(n).0 {
            Kind::House => round(HALF, k + 0.7, &GATHER, ""),
            Kind::Store => round(SHED, k + 0.7, &GATHER, ""),
            _ => { let a = (k + 0.7) * TAU; c([a.sin() * (SQUARE - 0.7), a.cos() * (SQUARE - 0.7)], [a.sin() * SQUARE, a.cos() * SQUARE], &GATHER, "") }
        },
        _ => {
            // from the heap to the wall, and back for more
            let q = (t / CARRY).fract();
            let stone = matches!(part, Phase::Footing | Phase::Paving);
            let (heap, what) = match (stone, things.stones, things.logs) {
                (true, Some(s), _) => ([s[0] - 1.15, s[1] - 0.2], "stone"),
                (_, _, Some(l)) => ([l[0] - if kind(n).0 == Kind::Store { -0.95 } else { 0.98 }, l[1] + 0.3], "log"),
                _ => (wall.at, ""),
            };
            let load = if (0.36..0.86).contains(&q) { what } else { "" };
            if !(0.42..0.92).contains(&q) {
                let to = if kind(n).0 == Kind::Store { -2.0 } else { 2.0 };
                return Chore { load, ..c(heap, [heap[0] + to, heap[1]], &GATHER, "") };
            }
            let (a, f) = match wall.up {
                // whoever is up there gets it handed from below, a little beside the ladder
                Some(front) => { let z = if front { 1.0 } else { -1.0 }; ([1.2, z * (HALF[1] + SCAFFOLD[0] + 0.95)], [1.2, 0.0]) }
                None => by_them(&wall, heap),
            };
            Chore { load, ..c(a, f, &GATHER, "") }
        }
    }
}

// ---------- in the world ----------
/// What the world has been told of what people build, and what of it is near enough to be seen.
#[derive(Default)]
pub struct Homes {
    /// How far each of them has come, as it stands in the world: one more than its strokes, or nought for nothing.
    known: Vec<u32>,
    blocks: Vec<Vec<Block>>,
    pub near: Vec<Cottage>,
    /// One that is made ready to be seen, in the background.
    coming: Option<(usize, std::sync::mpsc::Receiver<cottages::Ready>)>,
    /// Where the heap lies for those jobs that have no yard, and for which part of a palisade.
    nooks: HashMap<(usize, usize), [f32; 2]>,
    /// Says which of them are finished, for the map: another number when another one is.
    pub mark: u64,
    t: f32,
}
impl Homes {
    /// What is finished, as one sees it from above.
    pub fn standing(&self) -> Vec<Block> {
        self.known.iter().zip(&self.blocks).enumerate().filter(|(n, k)| *k.0 > work(*n)).flat_map(|(n, k)| match kind(n).0 {
            Kind::House => {
                // what is no height is painted as paved ground, and less than that as a road
                let ([from, to], turn) = (cottages::lane(n), frame(n).1.is_multiple_of(2));
                let (q, half) = (spot(n, v3(0., 0., (from + to) * 0.5)), (to - from) * 0.5);
                k.1.iter().take(1).copied().chain([Block { x: q.x, z: q.z, a: if turn { 0.85 } else { half }, b: if turn { half } else { 0.85 }, h: if cottages::paved(n) { 0.0 } else { -1.0 }, round: false }]).collect()
            }
            Kind::Square => vec![Block { x: frame(n).0[0], z: frame(n).0[2], a: SQUARE, b: SQUARE, h: 0.0, round: true }],
            Kind::Store => { let c = frame(n); let (a, b) = if c.1.is_multiple_of(2) { (2.7, 2.0) } else { (2.0, 2.7) }; vec![Block { x: c.0[0], z: c.0[2], a, b, h: 3.0, round: false }] }
            _ => k.1.clone(),
        }).collect()
    }
}
/// How far out from its middle something reaches.
fn reach(n: usize) -> f32 {
    if let (Kind::Wall, v) = kind(n) { sites::ring(v).map_or(0.0, |r| r.r) } else { 0.0 }
}
/// Up on the platform or on the way there: on which plot and which side of the house, and how far along the way.
#[derive(Clone, Copy, Debug, Default)]
pub struct Perch {
    n: usize,
    front: bool,
    s: f32,
}
impl Play {
    /// How it goes with the house on a plot.
    pub fn works(&self, n: usize) -> Option<Works> {
        sites::works(&self.s, n)
    }
    /// What one of all people has to do where a house is being built, if it is their time to be there.
    pub fn chore_of(&self, i: usize) -> Option<Chore> {
        let l = jobs(i);
        // most of them have nothing to do with any house, and that is quickly seen
        if !l.iter().any(|(n, _)| self.homes.known.get(*n).is_some_and(|k| (1..=work(*n)).contains(k))) || !HOURS.contains(&self.s.get("clock")) || self.sky.rain > 0.34 && !self.sky.snow || self.sky.rain > 0.75 {
            return None;
        }
        let (n, w, j) = l.iter().find_map(|(n, j)| Some((*n, self.works(*n)?, *j)))?;
        (w.lacks().is_none() && self.trip_of(i).is_none()).then(|| chore(&w, j, self.today(), self.nook(n, w.w)))
    }
    fn beside_it(&self, n: usize, p: [f32; 2]) -> Vec3 {
        let q = spot(n, v3(p[0], 0., p[1]));
        v3(q.x, self.height(q.x, q.z), q.z)
    }
    /// A place that is free for a heap of stones by the square, or of logs a few steps inside of the palisade, seen from the well.
    fn nook(&self, n: usize, w: u32) -> [f32; 2] {
        let k = nook_of(n, w);
        self.homes.nooks.get(&(n, k)).copied().unwrap_or_else(|| self.find_nook(n, k))
    }
    fn find_nook(&self, n: usize, k: usize) -> [f32; 2] {
        let c = spot(n, Vec3::ZERO);
        let open = |p: Vec3| {
            !self.w.solids.blocked(p.x, p.z, 1.5) && !self.w.solids.flooded(p.x, p.z, 0.0) && crate::world::map::road(p.x as f64, p.z as f64) > 5.4 && sites::gap(p.x, p.z) > 1.0
                && !PEOPLE.iter().any(|d| (d.x - p.x).abs() < 1.4 && (d.z - p.z).abs() < 1.4)
        };
        let l: Vec<Vec3> = match kind(n) {
            (Kind::Square, _) => (0..60).map(|i| c + Vec3::heading(i as f32 * 1.7) * (SQUARE + 1.4 + i as f32 * 0.05)).collect(),
            (Kind::Wall, v) => {
                let l = hamlet::bits(v);
                let s = match l[(k * STRETCH + STRETCH / 2).min(l.len() - 1)] { Bit::Stakes(i) | Bit::Gate(i, _) => i as f32 };
                (0..40).map(|i| hamlet::on_ring(v, s + (i / 4) as f32 * if i % 8 < 4 { 0.7 } else { -0.7 }, -3.4 - (i % 4) as f32)).collect()
            }
            _ => return [0.0; 2],
        };
        let p = l.iter().find(|p| open(**p)).unwrap_or(&l[0]);
        [p.x - c.x, p.z - c.z]
    }
    /// Where somebody stands who builds, for whoever comes into sight.
    pub fn builds_at(&self, i: usize) -> Option<[f32; 2]> {
        let c = self.chore_of(i)?;
        let q = match c.up { Some(front) => self.beside_it(c.n, ladder(front)), None => self.beside_it(c.n, c.at) };
        Some([q.x, q.z])
    }
    /// The world as it is by now: houses that grow, and stand in the way. Whoever has just come gets all of them at once.
    pub(super) fn homes_update(&mut self, dt: f32) {
        let mut h = std::mem::take(&mut self.homes);
        h.t -= dt;
        if h.t <= 0.0 {
            h.t = 0.4;
            // those of the villagers, and after them whatever players build
            let all = JOBS + estates::count(&self.s);
            if h.known.len() < all {
                h.known.resize(all, 0);
                h.blocks.resize(all, Vec::new());
            }
            for n in JOBS..h.known.len() {
                let what = estates::read(&self.s, n - JOBS);
                let was = estates::own(n);
                if what == Some(was) { continue; }
                if h.known[n] > 0 {
                    // it is gone, and perhaps something else stands there by now
                    self.stands_now(&mut h, n, 0);
                    estates::put(n, None);
                    h.near.retain(|c| c.n != n);
                    if h.coming.as_ref().is_some_and(|c| c.0 == n) { h.coming = None; }
                    self.w.flora.regrow([was.1.x, was.1.z], &mut self.w.solids);
                }
                if what.is_some() { estates::put(n, what); }
            }
            for n in 0..h.known.len() {
                if n >= JOBS && estates::read(&self.s, n - JOBS).is_none() { continue; }
                let now = if sites::built(&self.s, n) { work(n) + 1 } else { self.works(n).map_or(0, |w| w.w + 1) };
                if now != h.known[n] {
                    self.stands_now(&mut h, n, now);
                }
            }
            if !ink::gl::is_blind() {
                let eye = self.men[0].pos;
                let far = |n: usize| { let q = frame(n).0; (q[0] - eye.x).hypot(q[2] - eye.z) - reach(n) };
                h.near.retain(|c| h.known[c.n] > 0 && far(c.n) < cottages::FAR + 60.0);
                if let Some((n, r)) = &h.coming {
                    match r.try_recv() {
                        Ok(c) => {
                            if h.known[*n] > 0 {
                                h.near.push(Cottage::new(*n, h.known[*n] - 1, c));
                            }
                            h.coming = None;
                        }
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => h.coming = None,
                        Err(_) => {}
                    }
                }
                // the nearest first, one at a time and in the background, unless one has just arrived
                let mut l: Vec<usize> = (0..h.known.len()).filter(|n| h.known[*n] > 0 && far(*n) < cottages::FAR + 20.0 && !h.near.iter().any(|c| c.n == *n)).collect();
                l.sort_by(|a, b| far(*a).total_cmp(&far(*b)));
                if self.time < 1.0 {
                    h.coming = None;
                    h.near.extend(l.into_iter().map(|n| Cottage::new(n, h.known[n] - 1, cottages::ready(n))));
                } else if let Some(n) = l.first().copied().filter(|_| h.coming.is_none()) {
                    let (give, take) = std::sync::mpsc::channel();
                    ink::platform::aside(move || drop(give.send(cottages::ready(n))));
                    h.coming = Some((n, take));
                }
            }
        }
        self.homes = h;
    }
    /// A house has come farther, or is gone, and the world is changed to fit.
    fn stands_now(&mut self, h: &mut Homes, n: usize, now: u32) {
        let was = std::mem::replace(&mut h.known[n], now);
        let all = work(n);
        if was == 0 && now > 0 {
            // the grass goes, and where one works it does not grow back
            for q in cottages::trodden(n) {
                self.w.solids.pave(q);
                self.w.flora.mown(v3(q.x, 0., q.z), q.a.max(q.b) + 1.0);
            }
            if n >= JOBS {
                let c = frame(n).0;
                self.w.flora.clear_plot([c[0], c[2]], &mut self.w.solids);
            }
        }
        let strokes = now.saturating_sub(1);
        if let (Kind::Wall, v) = kind(n) {
            // whatever tree stands where the next stakes go is felled
            let (c, r) = (frame(n).0, reach(n));
            let done = if now == 0 { 0.0 } else if now > all { 1.0 } else { ((hamlet::bit_at(v, strokes) + 3) as f32 / hamlet::bits(v).len() as f32).min(1.0) };
            let from = match hamlet::bits(v).first() { Some(Bit::Stakes(i) | Bit::Gate(i, _)) => *i as f32 / sites::ring(v).map_or(1, |r| r.steps.len()) as f32, None => 0.0 };
            self.w.flora.clear_ring([c[0], c[2]], r, from, done, &mut self.w.solids);
            if now > 0 && now <= all {
                let k = nook_of(n, strokes);
                if !h.nooks.contains_key(&(n, k)) {
                    let q = self.find_nook(n, k);
                    h.nooks.insert((n, k), q);
                }
            }
        } else if kind(n).0 == Kind::Square && !h.nooks.contains_key(&(n, 0)) {
            let q = self.find_nook(n, 0);
            h.nooks.insert((n, 0), q);
        }
        let mut l = if now == 0 { Vec::new() } else { cottages::blocks(n, strokes) };
        if (1..=all).contains(&now) {
            let nook = h.nooks.get(&(n, nook_of(n, strokes))).copied().unwrap_or_default();
            l.extend(heaps(n, strokes, nook));
        }
        // only what has changed is put down again: a palisade is long
        let same = l.iter().zip(&h.blocks[n]).take_while(|(a, b)| a.x == b.x && a.z == b.z && a.h == b.h).count();
        if same < l.len() || same < h.blocks[n].len() {
            h.blocks[n][same..].iter().for_each(|b| self.w.solids.unblock_small(b.x, b.z));
            l[same..].iter().for_each(|b| self.w.solids.block(*b));
            h.blocks[n] = l;
            self.w.ways.forget();
        }
        let (before, after) = (was > all, now > all);
        if before != after {
            h.mark ^= (n as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            let (lamps, smoke) = (cottages::lamps(n), cottages::chimney(n));
            let w = &mut self.w.built;
            w.lamps.retain(|l| !lamps.iter().any(|q| (l.pos - q.pos).len() < 0.1));
            w.chimneys.retain(|p| smoke.is_none_or(|s| (*p - s).len() > 0.1));
            if after {
                w.lamps.extend(lamps);
                w.chimneys.extend(smoke);
            }
            match kind(n) {
                (Kind::House, k) => {
                    let q = sites::site(k).porch();
                    let porch = v3(q[0], self.w.solids.height(q[0], q[1]), q[1]);
                    self.w.built.porches.retain(|p| (*p - porch).flat() > 0.1);
                    if after {
                        self.w.built.porches.push(porch);
                    }
                }
                // from now on one goes in and out through the gates
                (Kind::Wall, v) => self.w.ways.fence(frame(n).0, reach(n), after.then(|| hamlet::gates(v))),
                _ => {}
            }
        }
        if let Some(c) = h.near.iter_mut().find(|c| c.n == n) {
            c.grown(now.max(1) - 1);
        }
    }
    /// How they stand up there: first up the ladder, then along the boards. `s` is how far they have come.
    fn perched(&self, p: Perch) -> (Vec3, f32, bool) {
        let foot = self.beside_it(p.n, ladder(p.front));
        let z = if p.front { 1.0 } else { -1.0 } * (HALF[1] + SCAFFOLD[0]);
        let top = spot(p.n, v3(SCAFFOLD[3] - 0.15, SCAFFOLD[2] + 0.03, z));
        let long = (top - foot).len();
        let along = spot(p.n, Vec3::ZERO) - spot(p.n, v3(1., 0., 0.));
        if p.s < long {
            (foot.lerp(top, p.s / long), (top - foot).yaw(), true)
        } else {
            (top + along * (p.s - long), along.yaw(), false)
        }
    }
    /// How far it is up the ladder, and along the boards to where somebody has to be.
    fn way_up(&self, c: &Chore, front: bool) -> f32 {
        let foot = self.beside_it(c.n, ladder(front));
        let top = spot(c.n, v3(SCAFFOLD[3] - 0.15, SCAFFOLD[2] + 0.03, if front { 1.0 } else { -1.0 } * (HALF[1] + SCAFFOLD[0])));
        (top - foot).len() + SCAFFOLD[3] - 0.15 - c.at[0]
    }
    /// Whoever lays a roof climbs up to it, and down again afterwards. Gives whether they are on the ladder or up there.
    pub(super) fn mounts(&mut self, i: usize, dt: f32) -> bool {
        let f = &self.folk[i];
        if f.perch.is_none() && (jobs(f.i).is_empty() || f.c.dead || f.state != Calm::Calm || f.indoors) {
            return false;
        }
        let c = self.chore_of(f.i).filter(|c| c.up.is_some());
        let Some(mut p) = f.perch.or_else(|| {
            let c = c?;
            let front = c.up?;
            let foot = self.beside_it(c.n, ladder(front));
            if (foot - f.c.pos).flat() < 0.8 {
                return Some(Perch { n: c.n, front, s: 0.0 });
            }
            // whoever comes into sight may have been up there for a while
            let end = self.way_up(&c, front);
            let there = self.perched(Perch { n: c.n, front, s: end }).0;
            ((there - f.c.pos).flat() < 1.6 && f.ghost.is_some()).then_some(Perch { n: c.n, front, s: end })
        }) else { return false };
        let to = c.filter(|c| c.n == p.n && c.up == Some(p.front)).map_or(0.0, |c| self.way_up(&c, p.front));
        let gap = to - p.s;
        let speed = if gap.abs() > 0.04 { CLIMB } else { 0.0 };
        p.s += gap.clamp(-speed * dt, speed * dt);
        if to == 0.0 && p.s < 0.05 {
            let f = &mut self.folk[i];
            f.perch = None;
            f.stop();
            return false;
        }
        let (at, ahead, ladder) = self.perched(p);
        let hero = self.men[0].pos;
        let house = spot(p.n, Vec3::ZERO);
        // down a ladder one goes backwards, and at work one looks at the roof
        let yaw = if speed == 0.0 { let q = spot(p.n, v3(0., 0., if p.front { 1.0 } else { -1.0 })); (house - q).yaw() } else if ladder || gap > 0.0 { ahead } else { ahead + PI };
        let mine = self.folk[i].ghost.is_none();
        let f = &mut self.folk[i];
        f.perch = Some(p);
        f.c.pos = at;
        f.c.yaw += turn(f.c.yaw, yaw) * (1.0 - (-8.0 * dt).exp());
        f.vel = Vec3::ZERO;
        f.steps = Steps::default();
        if speed > 0.0 {
            f.steps.v = if ladder { 0.6 } else { speed };
            f.steps.pace(f.steps.v, dt);
        }
        f.c.active = (at - hero).flat() < 90.0;
        f.c.status(dt);
        if let Some(l) = &mut f.line {
            l.1 -= dt;
        }
        f.line.take_if(|l| l.1 <= 0.0);
        if speed > 0.0 {
            if f.playing(&FORGE) {
                f.stop();
            }
        } else if f.still() {
            f.play(&FORGE, 1.0);
        }
        let works = speed == 0.0 && f.playing(&FORGE);
        let w = f.who();
        self.smoulder(w, dt);
        self.stand_up(i, dt);
        if mine && works {
            self.a_stroke(p.n, dt);
        }
        true
    }
    /// The next step of somebody who builds.
    pub(super) fn builds(&mut self, i: usize, dt: f32) -> Option<Go> {
        let c = self.chore_of(self.folk[i].i)?;
        let p = self.folk[i].c.pos;
        let (to, face) = match c.up {
            Some(front) => { let q = self.beside_it(c.n, ladder(front)); (q, q) }
            None => (self.beside_it(c.n, c.at), self.beside_it(c.n, c.face)),
        };
        self.folk[i].away = true;
        let there = (to - p).flat();
        if there > if self.folk[i].still() { 0.35 } else { 0.8 } {
            let f = &mut self.folk[i];
            if let Some(q) = c.clip.filter(|q| f.playing(q)) {
                let _ = q;
                f.stop();
            }
            // whoever cannot get any closer makes do with where they are
            if there < 2.4 && f.nav.no_nearer(p) && c.up.is_none() {
                return Some(self.toils_at(i, &c, face, dt));
            }
            let y = self.walks(i, to, dt);
            return Some(Go { snug: true, ..Go::walk(if there < 1.2 { 0.6 + there } else { 1.9 }, y) });
        }
        if c.up.is_some() {
            return Some(Go::stand(self.folk[i].c.yaw));
        }
        Some(self.toils_at(i, &c, face, dt))
    }
    fn toils_at(&mut self, i: usize, c: &Chore, face: Vec3, dt: f32) -> Go {
        let f = &mut self.folk[i];
        if let Some(q) = c.clip.filter(|_| f.still()) {
            f.play(q, 0.9);
        }
        let yaw = (face - f.c.pos).yaw();
        if !f.still() {
            self.a_stroke(c.n, dt);
        }
        Go::stand(yaw)
    }
    /// Somebody works. Now and then that is a stroke that counts, in the world that decides.
    fn a_stroke(&mut self, n: usize, dt: f32) {
        if self.rng.f() as f64 > dt as f64 * STROKE {
            return;
        }
        let now = self.today();
        if sites::stroke(&mut self.s, n, now) {
            put("house", &done(n));
        }
    }
    /// What they have to say about it.
    pub fn about_the_house(&self, f: &Folk) -> Option<String> {
        if let Some(n) = home_of(f.i).filter(|_| f.i < KEEPERS) {
            let days = (self.s.get("day") - self.s.get(&key(n, "d"))).max(0.0) as u32;
            return (days < 12).then(|| match days {
                0 => "We have only just carried our things in. Mind the paint.".into(),
                1 => "Our first night under this roof. It did not leak, and I listened.".into(),
                d if f.i.is_multiple_of(2) => format!("We have lived here for {d} days. I know every beam by its name."),
                d => format!("It is {d} days since the lantern was hung up. Somebody lit it for us the first evening."),
            });
        }
        let (n, w) = jobs(f.i).iter().find_map(|(n, _)| Some((*n, self.works(*n)?)))?;
        let at = name(place(n));
        if let Some(id) = w.lacks() {
            let what = if id == "log" { "wood" } else { "stone" };
            let from = if self.s.get(&format!("{}{id}", lore::goods::barn(place(n)))) >= 1.0 { "There is more in the barn, and somebody has to carry it." } else if place(n) >= lore::routes::VILLAGES { "There is none left in the barn. Whoever brings us some is paid for it at the store, if we have one." } else { "There is none left. It has to come from the woods, or on a wagon." };
            return Some(format!("We cannot go on without {what}. {from}"));
        }
        Some(match (kind(n).0, w.phase()) {
            (Kind::House, Phase::Digging) => format!("Somebody wants to move to {at}, and there is no bed left. So we dig."),
            (Kind::House, Phase::Footing) => "The foot has to be stone. What stands on wood alone stands for one winter.".into(),
            (Kind::House, Phase::Frame) => "Hold on to that post, would you? No? Then stand a little farther away from it.".into(),
            (Kind::House, Phase::Walls) => "You can see where the kitchen is going to be. I have already burned my tongue there.".into(),
            (Kind::House, Phase::Roof) => "The roof is the last thing one wants to do and the first thing one misses.".into(),
            (Kind::House, Phase::Finish) => "The door, the steps, a lantern. Then somebody lives here, and we begin to complain about them.".into(),
            (Kind::House, _) => "A house without a street is a shed. A few more stones, and nobody has to wade to the door in spring.".into(),
            (Kind::Store, _) => format!("{at} is getting a store. No more walking to town for a loaf, and no more walking home with half of it."),
            (Kind::Square, _) => "Stones around the well. My mother fell in the mud here, and so did hers. It ends with me.".into(),
            (Kind::Wall, _) => format!("There is enough in {at} by now for somebody to want to take it. So we put stakes around it."),
            _ => return None,
        })
    }
    /// What the village one is in needs for what it builds, for whoever stands at the counter of its store.
    pub(super) fn needed_here(&self) -> Option<String> {
        let p = self.men[0].pos;
        let far = |s: &lore::places::Stop| (s.x as f32 - p.x).hypot(s.z as f32 - p.z);
        let v = lore::lands::STOPS.iter().enumerate().min_by(|a, b| far(a.1).total_cmp(&far(b.1)))?.0;
        let n = sites::busy(&self.s, lore::routes::VILLAGES + v).or_else(|| sites::next(&self.s, lore::routes::VILLAGES + v))?;
        let all = sites::used(n, work(n));
        let l: Vec<String> = [("log", "logs", 0), ("stone", "stones", 1)].into_iter().filter_map(|(id, what, i)| {
            let have = self.s.u(&key(n, id)) + self.s.u(&format!("{}{id}", lore::goods::barn(place(n))));
            (all[i] > have).then(|| format!("{} {what}", all[i] - have))
        }).collect();
        let what = called(n);
        Some(if l.is_empty() { format!("They have what it takes for {what}.") } else { format!("They want to build {what}, and could use {} more.", l.join(" and ")) })
    }
    /// Which of those who build there climbs just now, or walks about with something on their shoulder, for testing.
    pub fn who_builds(&self, n: usize, climbs: bool) -> Option<usize> {
        crew(n).iter().position(|i| self.folk.iter().any(|f| f.i == *i && if climbs { f.perch.is_some_and(|p| (0.9..1.6).contains(&p.s)) } else { !f.loaded.is_empty() && f.steps.v > 0.8 }))
    }
    /// How far a house has come, and what there is to go on with, for testing: so many strokes, or finished.
    pub fn half_built(&mut self, n: usize, w: u32) {
        let now = self.today();
        self.homes.t = 0.0;
        if w >= work(n) {
            return sites::finish(&mut self.s, n, now);
        }
        let all = sites::used(n, work(n));
        let gone = sites::used(n, w);
        for (k, v) in [("d", 0.0), ("t", now), ("w", w as f64), ("log", all[0].min(gone[0] + 14) as f64), ("stone", all[1].min(gone[1] + 11) as f64)] {
            self.s.set(&key(n, k), v);
        }
        self.homes.t = 0.0;
    }
    /// The houses that people have built or are building, drawn.
    pub(super) fn draw_homes<'a>(&'a self, s: &mut Scene<'a>, eye: Vec3) {
        for c in &self.homes.near {
            c.draw(s, eye);
            let Some(w) = self.works(c.n).filter(|w| { let q = scene_of(c.n, w.w); (q[0] - eye.x).hypot(q[1] - eye.z) < 140.0 }) else { continue };
            self.draw_yard(s, c.n, &w);
        }
        for f in self.folk.iter().filter(|f| matches!(f.loaded, "log" | "stone") && f.c.active && !f.c.dead && !f.hidden() && (f.c.pos - eye).flat() < 70.0) {
            let super::fighter::Form::Person(p) = &f.form else { continue };
            if p.anim.carry < 0.3 {
                continue;
            }
            let k = &self.a.yard;
            // the left hand holds on to it, as it does an umbrella
            let across = Quat::axis(Vec3::Y, p.yaw).rot(v3(1., 0., 0.));
            let (hand, _) = p.grasp();
            let m = if f.loaded == "log" {
                let q = p.pos + v3(0., 1.56 * p.scale, 0.) + across * 0.20;
                Mat4::trs(q, Quat::axis(Vec3::Y, p.yaw + 0.10) * Quat::axis(v3(1., 0., 0.), -0.10), Vec3::ONE)
            } else {
                Mat4::trs(hand + v3(0., 0.02, 0.) - across * 0.02, Quat::axis(Vec3::Y, p.yaw), Vec3::ONE * 0.8)
            };
            self.a.model(s, if f.loaded == "log" { &k.log } else { &k.stone }, m, p.pos + Vec3::Y, 1.6);
        }
    }
    fn draw_yard<'a>(&'a self, s: &mut Scene<'a>, n: usize, w: &Works) {
        let k = &self.a.yard;
        let q = scene_of(n, w.w);
        let mid = v3(q[0], self.height(q[0], q[1]), q[1]);
        if !s.sees(mid, 13.0) && !s.casts(mid, 13.0) {
            return;
        }
        let turn = Quat::axis(Vec3::Y, cottages::yaw(n));
        let things = lies(n, w.w, self.nook(n, w.w));
        let on = |x: f32, z: f32, y: f32| { let q = spot(n, v3(x, 0., z)); v3(q.x, crate::world::map::soil(q.x, q.z) + y, q.z) };
        let own = |i: usize| ((i * 37 + n * 11) % 17) as f32 / 17.0 - 0.5;
        // pegs and a string show where the walls are going to be
        let half = match kind(n).0 { Kind::House if w.w < 60 => Some(HALF), Kind::Store if w.w < 14 => Some([2.4, 1.6]), _ => None };
        if let Some(half) = half {
            for (x, z) in [(-1.0f32, 1.0f32), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                let p = on(x * (half[0] + 0.55), z * (half[1] + 0.55), 0.0);
                self.a.model(s, &k.peg, Mat4::at(p), p, 0.6);
                let q = if x == z { on(x * (half[0] + 0.55), -z * (half[1] + 0.55), 0.0) } else { on(-x * (half[0] + 0.55), z * (half[1] + 0.55), 0.0) };
                self.a.model(s, &k.string, haul::stick(p + Vec3::Y * 0.42, q + Vec3::Y * 0.42, 1.0), p, 7.0);
            }
        }
        // the logs in a heap, each on two others
        let (mut row, mut i) = (0, 0);
        while let Some(q) = things.logs.filter(|_| i < w.log.min(21)) {
            for j in 0..6u32.saturating_sub(row) {
                if i >= w.log.min(21) { break }
                let x = (j as f32 - (5 - row) as f32 * 0.5) * 0.185;
                let p = on(q[0], q[1], 0.0) + turn.rot(v3(x, 0.10 + row as f32 * 0.16, own(i as usize) * 0.12));
                self.a.model(s, &k.log, Mat4::trs(p, turn * Quat::axis(v3(0., 0., 1.), i as f32 * 1.7), Vec3::ONE), p, 1.2);
                i += 1;
            }
            row += 1;
        }
        for (i, q) in things.stones.into_iter().flat_map(|q| (0..w.stone.min(18) as usize).map(move |i| (i, q))) {
            let (c, r, h) = (i % 3, (i / 3) % 3, i / 9);
            let p = on(q[0], q[1], 0.0) + turn.rot(v3((c as f32 - 1.0) * 0.40 + own(i) * 0.05, 0.12 + h as f32 * 0.25, (r as f32 - 1.0) * 0.33 + own(i + 5) * 0.05));
            self.a.model(s, &k.stone, Mat4::trs(p, turn * Quat::axis(Vec3::Y, own(i) * 0.5), Vec3::ONE), p, 0.4);
        }
        if let Some(q) = things.trestle {
            let p = on(q[0], q[1], 0.0);
            self.a.model(s, &k.trestle, Mat4::trs(p, turn, Vec3::ONE), p, 1.4);
            if matches!(w.phase(), Phase::Digging | Phase::Footing | Phase::Paving) {
                return;
            }
            self.a.model(s, &k.log, Mat4::trs(p + v3(0., 0.99, 0.), turn * Quat::axis(Vec3::Y, PI * 0.5), Vec3::ONE), p, 1.4);
        }
        if let Some(front) = scaffold(n, w.w) {
            let z = if front { 1.0 } else { -1.0 } * (HALF[1] + SCAFFOLD[0]);
            let deck = spot(n, v3(0., SCAFFOLD[2], z));
            self.a.model(s, &k.boards, Mat4::trs(deck, turn, Vec3::ONE), deck, 3.6);
            for x in [-1.0f32, 0.0, 1.0] {
                for e in [-1.0f32, 1.0] {
                    let (x, z) = (x * (SCAFFOLD[3] - 0.12), z + e * (SCAFFOLD[1] * 0.5 - 0.08));
                    let (a, b) = (on(x, z, -0.1), spot(n, v3(x, SCAFFOLD[2] + if e * (if front { 1.0 } else { -1.0 }) > 0.0 { 0.95 } else { 0.0 }, z)));
                    self.a.model(s, &k.pole, haul::stick(a, b, 1.0), a, 3.0);
                }
            }
            let out = z + (SCAFFOLD[1] * 0.5 - 0.08) * if front { 1.0 } else { -1.0 };
            let (a, b) = (spot(n, v3(-SCAFFOLD[3], SCAFFOLD[2] + 0.88, out)), spot(n, v3(SCAFFOLD[3], SCAFFOLD[2] + 0.88, out)));
            self.a.model(s, &k.pole, haul::stick(a, b, 0.8), a, 6.5);
            // a ladder, as long as it has to be
            let foot = self.beside_it(n, ladder(front));
            let top = spot(n, v3(SCAFFOLD[3] - 0.02, SCAFFOLD[2] + 0.70, z));
            let d = top - foot;
            let side = turn.rot(v3(0., 0., 1.));
            for e in [-0.24f32, 0.24] {
                self.a.model(s, &k.pole, haul::stick(foot + side * e, top + side * e, 0.8), foot, 3.0);
            }
            let steps = (d.len() / 0.32) as usize;
            for i in 1..steps {
                let p = foot + d * (i as f32 / steps as f32);
                self.a.model(s, &k.pole, haul::stick(p - side * 0.24, p + side * 0.24, 0.55), p, 0.5);
            }
        }
    }
}
/// So many pieces of a palisade are put up from the same heap.
const STRETCH: usize = 14;
fn nook_of(n: usize, w: u32) -> usize {
    if let (Kind::Wall, v) = kind(n) { hamlet::bit_at(v, w) / STRETCH } else { 0 }
}
/// What lies about while they build: the heaps, the trestle, and what one climbs up on.
fn heaps(n: usize, w: u32, nook: [f32; 2]) -> Vec<Block> {
    let at = |[x, z, a, b]: [f32; 4], h: f32| {
        let q = spot(n, v3(x, 0., z));
        let (a, b) = if frame(n).1.is_multiple_of(2) { (a, b) } else { (b, a) };
        Block { x: q.x, z: q.z, a, b, h, round: false }
    };
    let things = lies(n, w, nook);
    let mut l: Vec<Block> = [(things.logs, 0.7), (things.stones, 0.6), (things.trestle, 1.0)].into_iter().filter_map(|(q, h)| Some(at(q?, h))).collect();
    if let Some(front) = scaffold(n, w) {
        let z = if front { 1.0 } else { -1.0 } * (HALF[1] + SCAFFOLD[0]);
        let q = spot(n, v3(0., 0., z));
        l.push(at([0.0, z, SCAFFOLD[3], SCAFFOLD[1] * 0.5], cottages::floor(n) + SCAFFOLD[2] - crate::world::map::soil(q.x, q.z)));
    }
    l
}
/// The foot of the ladder, seen from the middle of the floor.
fn ladder(front: bool) -> [f32; 2] {
    [SCAFFOLD[3] + LADDER, if front { 1.0 } else { -1.0 } * (HALF[1] + SCAFFOLD[0])]
}
/// On which side there is something to climb up on, if there is any.
fn scaffold(n: usize, w: u32) -> Option<bool> {
    (kind(n).0 == Kind::House && phase(n, w) == Phase::Roof).then(|| along(n, Phase::Roof, w) < 0.5)
}

/// What lies and stands about where a house is being built.
pub struct Yard {
    log: ink::gl::Mesh,
    stone: ink::gl::Mesh,
    peg: ink::gl::Mesh,
    string: ink::gl::Mesh,
    trestle: ink::gl::Mesh,
    boards: ink::gl::Mesh,
    pole: ink::gl::Mesh,
}
impl Yard {
    pub fn new() -> Yard {
        let oak = hex(0x9a7050);
        let make = |f: &dyn Fn(&mut Builder)| {
            let mut b = Builder::new();
            f(&mut b);
            b.upload()
        };
        Yard {
            log: make(&|b| {
                b.next().bar(v3(0., 0., -0.86), v3(0., 0., 0.86), 0.092, 0.086, 10, hex(0x7a5140), mat::WOOD);
                for z in [-0.862f32, 0.862] {
                    b.next().bar(v3(0., 0., z), v3(0., 0., z + z.signum() * 0.004), 0.074, 0.074, 10, hex(0xcfa678), mat::WOOD);
                }
            }),
            stone: make(&|b| {
                b.next().block(Vec3::ZERO, v3(0.36, 0.23, 0.29), v3(0.03, 0.1, 0.02), hex(0x8d8892), mat::STONE);
            }),
            peg: make(&|b| {
                b.next().bar(v3(0., -0.1, 0.), v3(0., 0.55, 0.), 0.028, 0.024, 6, oak, mat::WOOD);
            }),
            string: make(&|b| {
                b.next().bar(Vec3::ZERO, v3(0., 0., 1.), 0.008, 0.008, 4, hex(0xe9dfc4), mat::CLOTH);
            }),
            trestle: make(&|b| {
                for x in [-0.45f32, 0.45] {
                    for z in [-1.0f32, 1.0] {
                        b.next().bar(v3(x, -0.05, z * 0.33), v3(x, 1.08, -z * 0.10), 0.035, 0.032, 6, oak, mat::WOOD);
                    }
                }
                b.next().bar(v3(-0.45, 0.36, 0.), v3(0.45, 0.36, 0.), 0.03, 0.03, 6, oak.lit(0.9), mat::WOOD);
                // what falls from the saw
                for i in 0..14 {
                    let a = i as f32 * 2.4;
                    b.next().block(v3(a.sin() * 0.05 * i as f32, 0.03, a.cos() * 0.035 * i as f32), v3(0.09, 0.02, 0.05), v3(0., a, 0.1), hex(0xd9b384), mat::WOOD);
                }
            }),
            boards: make(&|b| {
                for i in 0..4 {
                    let z = (i as f32 - 1.5) * 0.21;
                    b.next().cube(v3(0.03 * (i % 2) as f32, 0., z), v3(SCAFFOLD[3] * 2.0, 0.05, 0.195), oak.lit(0.95 + 0.05 * (i % 3) as f32), mat::WOOD);
                }
                for x in [-1.0f32, 0.0, 1.0] {
                    b.next().bar(v3(x * (SCAFFOLD[3] - 0.12), -0.07, -SCAFFOLD[1] * 0.5), v3(x * (SCAFFOLD[3] - 0.12), -0.07, SCAFFOLD[1] * 0.5), 0.04, 0.04, 6, oak.lit(0.85), mat::WOOD);
                }
            }),
            pole: make(&|b| {
                b.next().bar(Vec3::ZERO, v3(0., 0., 1.), 0.045, 0.04, 7, oak, mat::WOOD);
            }),
        }
    }
}

#[cfg(test)]
mod told {
    use super::*;
    use lore::books::Hero;
    /// The world by itself for a long time, by the same steps as on the server: places grow out of what they have, and slower
    /// and slower, and the shops have as much as before.
    #[test]
    fn villages_and_towns_grow_by_themselves() {
        let mut b = Hero::default();
        let mut r = Rng::new(48);
        for p in 0..lore::routes::VILLAGES {
            for k in lore::goods::shops(lore::goods::city(p)) {
                lore::trade::open_books(&mut b, k, lore::goods::city(p));
            }
        }
        lore::goods::fill_barns(&mut b);
        let mut told = Vec::new();
        let mut stood = Vec::new();
        let (step, days) = (3, 60);
        for t in (0..(needs::DAY as usize * days)).step_by(step) {
            let now = 1.0 + t as f64 / DAY;
            b.n.insert("day".into(), now.floor());
            if t % 45 == 0 {
                haul::hour(&mut b, &mut || r.f());
                lore::trade::trade_hour(&mut b, 10, &mut || r.f());
            }
            let mut round = Round { now, dt: step as f64, roll: &mut || r.f() as f64, seen: &|_| false, alive: &|_| true };
            errands::rounds(&mut b, &mut round);
            haul::rounds(&mut b, &mut round);
            told.extend(rounds(&mut b, &mut round));
            if t % (needs::DAY as usize * 10) == 0 {
                stood.push(((0..JOBS).filter(|n| sites::built(&b, *n)).count(), (0..PLACES).filter(|p| sites::busy(&b, *p).is_some()).count()));
            }
        }
        for t in told.iter().take(6) { println!("{t}"); }
        println!("finished and begun every ten days: {stood:?}, {} in the end", (0..JOBS).filter(|n| sites::built(&b, *n)).count());
        for p in 0..PLACES {
            let l = |id: &str| b.get(&format!("{}{id}", lore::goods::barn(p)));
            println!("{}: {} of {} done, {:.2} on the way, {} logs, {} stones, {} gold, does {:.2}, {:?}", name(p), sites::order(p).iter().filter(|n| sites::built(&b, **n)).count(), sites::order(p).len(), b.get(&sites::want(p)), l("log"), l("stone"), l("purse"), sites::plenty(&b, p), sites::busy(&b, p).and_then(|n| sites::works(&b, n)));
        }
        let all = (0..JOBS).filter(|n| sites::built(&b, *n)).count();
        assert!((30..80).contains(&all), "{all} houses in {days} days");
        assert!(stood[1].0 > 2 && stood[1].0 < 40, "{stood:?}");
        // nobody has been waiting for wood or stone all the time
        let grown = (0..PLACES).filter(|p| sites::order(*p).iter().any(|n| sites::built(&b, *n))).count();
        assert!(grown >= 30, "only {grown} places have grown");
    }
}
