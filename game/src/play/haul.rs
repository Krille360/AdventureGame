//! The wagons as they roll through the world: who drives them, what may happen to them on the way, and what they look like.
//! Where they are follows from the world's books (`lore::wagons`), for everybody alike. What nobody sees is decided once a
//! second (`rounds`), and near a player whatever is about sees the wagon and comes for it.
use super::data::*;
use super::errands::{hunt, report, Round};
use super::folk::{Calm, Folk};
use super::people::PEOPLE;
use super::steps::{Go, Steps};
use super::*;
use crate::actors::clips::*;
use crate::actors::gestures::TEND;
use crate::actors::models::{Act, Puppet};
use lore::goods::{barn, harvest, VILLAGES_HANDS};
use lore::routes::{name, PLACES, VILLAGES};
use lore::wagons::{self, haul, key, Haul, Stage, HITCH, STAY};
use lore::Books;

/// Seconds that somebody waits at home with setting out, one time and another.
const IDLE: f64 = 45.0;
/// How likely it is in a second that something comes for a wagon which nobody sees, where something lives by the road. How near
/// that has to be, and how many of those meetings cost a life.
const RISK: f64 = 0.00025;
const NEAR: f32 = 75.0;
const DEADLY: f64 = 0.2;
/// So long a wagon stands by the road that nobody drives any more, in seconds.
const LEFT: f32 = 500.0;

/// Finds out in the background how all wagons drive, so that nobody has to wait for it.
pub fn prepare() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| drop(std::thread::Builder::new().name("roads".into()).spawn(lore::routes::find_all)));
}
/// The first of those who drive a coach. Nobody comes after them.
pub const COACHMEN: usize = PEOPLE.len() - wagons::COACHES.len();
/// The first of those who drive a wagon with goods. After them come whoever moves into a new house or keeps a new store, and
/// whoever works in the large houses of the towns.
pub const DRIVERS: usize = COACHMEN - lore::places::STAFF - VILLAGES_HANDS - lore::sites::SITES.len() * masons::FAMILY - PLACES;
/// Whoever drives the wagon of a place.
pub fn driver(n: usize) -> usize {
    if n < PLACES { DRIVERS + n } else { COACHMEN + n - PLACES }
}
pub fn wagon_of(i: usize) -> Option<usize> {
    i.checked_sub(COACHMEN).map(|n| n + PLACES).or_else(|| i.checked_sub(DRIVERS).filter(|n| *n < PLACES))
}
/// Which place somebody lives in, by the numbers of `lore::routes`, if it is one.
pub fn place_of(i: usize) -> Option<usize> {
    let d = &PEOPLE[i];
    let far = |x: f64, z: f64| (x as f32 - d.x).hypot(z as f32 - d.z);
    lore::lands::SEATS.iter().position(|s| far(s.x, s.z) < s.r as f32 + 24.0).map(|p| p + 1).or_else(|| lore::lands::STOPS.iter().position(|s| far(s.x, s.z) < 45.0).map(|p| p + VILLAGES))
}
/// Whoever stands for a place, and misses a wagon that does not come home.
fn waits(n: usize) -> Option<usize> {
    let home = |i: &usize| *i < DRIVERS && place_of(*i).unwrap_or(0) == n;
    let all = || (0..DRIVERS).filter(home);
    all().find(|i| !PEOPLE[*i].elder.is_empty() || PEOPLE[*i].shop == "steward").or_else(|| all().find(|i| PEOPLE[*i].role.is_empty()))
}
fn dead(b: &impl Books, i: usize, day: f64) -> bool {
    let k = Play::ident(&PEOPLE[i]);
    b.on(&format!("{k}.n")) && day < b.get(&k)
}
/// An hour of work in the villages: everybody who lives and is at home does something in the fields or by the water.
pub fn hour(b: &mut impl Books, roll: &mut dyn FnMut() -> f32) {
    static HOMES: std::sync::OnceLock<Vec<Vec<usize>>> = std::sync::OnceLock::new();
    let homes = HOMES.get_or_init(|| {
        let mut l = vec![Vec::new(); PLACES - VILLAGES];
        for i in (0..PEOPLE.len()).filter(|i| wagon_of(*i).is_none() && PEOPLE[*i].elder.is_empty()) {
            if let Some(p) = place_of(i).and_then(|p| p.checked_sub(VILLAGES)) {
                l[p].push(i);
            }
        }
        l
    });
    let day = b.get("day");
    let hands: [u32; VILLAGES_HANDS] = std::array::from_fn(|v| homes[v].iter().filter(|i| masons::here(b, **i) && !dead(b, **i, day) && !b.on(&format!("errand.{i}.t"))).count() as u32);
    harvest(b, &hands, roll);
    lore::sites::hour(b, roll);
}
/// What lies on a wagon, in words: "12 flour, 9 eggs".
fn list(b: &impl Books, n: usize) -> String {
    let l: Vec<String> = wagons::load(b, n).iter().map(|(id, k)| format!("{k} {id}")).collect();
    if l.is_empty() { "nothing".into() } else { l.join(", ") }
}
/// Sends the wagons off, sells what they bring, and decides what becomes of those nobody sees. Gives what is worth a line in the log.
pub fn rounds(b: &mut impl Books, r: &mut Round) -> Vec<String> {
    let mut told = Vec::new();
    let (day, hour) = (r.now.floor(), r.now.fract());
    for n in 0..wagons::ALL {
        let i = driver(n);
        let coach = wagons::coach(n);
        let whose = || coach.map_or_else(|| format!("the wagon of {}", name(n)), |c| format!("the coach of {}", name(c.0)));
        let Some(h) = haul(n, b, r.now) else {
            if coach.is_some() {
                if !dead(b, i, day) {
                    wagons::coach_out(b, n, r.now);
                }
                continue;
            }
            // they mean to be home before it is dark, unless it is so far that they have to drive through the night
            if hour > 0.6 || (r.roll)() > r.dt / IDLE || dead(b, i, day) {
                continue;
            }
            let most = if hour < 0.12 { f32::MAX } else { ((0.74 - hour) * needs::DAY as f64) as f32 };
            let seen = Haul::parked(n, b).is_some_and(|h| (r.seen)(h.at()));
            if let Some((to, _)) = wagons::set_out(b, n, r.now, seen, most) {
                told.push(format!("the wagon of {} sets out for {} with {}", name(n), name(to), list(b, n)));
            }
            continue;
        };
        match h.stage {
            Stage::Unloading if !b.on(&key(n, "u")) && h.t > STAY * 0.5 => {
                let (k, sum) = wagons::unload(b, n);
                told.push(format!("the wagon of {} has sold {k} for {sum} gold in {} and goes home with {}", name(n), name(h.to), list(b, n)));
                if b.on(&key(n, "l")) {
                    // the Guild has a house there
                    warn(b, n, i, r.roll, &mut told);
                }
            }
            Stage::Done => {
                warn(b, n, i, r.roll, &mut told);
                if coach.is_some() { wagons::coach_home(b, n, r.now) } else { wagons::come_home(b, n) }
            }
            Stage::Lost if h.t > LEFT => {
                // somebody at home has waited for it, and goes to the Guild in the end
                warn(b, n, waits(wagons::home(n)).unwrap_or(i), r.roll, &mut told);
                wagons::forget(b, n);
            }
            Stage::Going | Stage::Returning if !h.flees && (r.roll)() < r.dt * RISK * { let p = h.at(); lore::tribes::danger(b, p[0], p[1], r.now) } => {
                let p = h.at();
                if (r.seen)(p) {
                    continue;
                }
                let far = |l: &Lair| (l.x - p[0]).hypot(l.z - p[1]);
                let Some((l, lair)) = LAIRS.iter().enumerate().filter(|(l, q)| q.camp.is_empty() && hunt(q.kind).is_some() && far(q) < NEAR && (r.alive)(*l)).min_by(|a, b| far(a.1).total_cmp(&far(b.1))) else { continue };
                let dies = (r.roll)() < DEADLY;
                // some of it falls off, or is taken
                for (id, k) in wagons::load(b, n) {
                    b.set(&key(n, &format!("load.{id}")), if dies { 0.0 } else { (k * 0.6).floor() });
                }
                b.set(&key(n, "l"), l as f64 + 1.0);
                if dies {
                    b.set(&key(n, "a"), r.now);
                    b.set(&key(n, "f"), 2.0);
                    let grave = Play::ident(&PEOPLE[i]);
                    b.set(&grave, day + 4.0);
                    b.add(&format!("{grave}.n"), 1.0);
                } else {
                    wagons::frighten(b, n, r.now);
                }
                told.push(format!("{} was attacked by {} at {:.0} {:.0}, and {}", whose(), lair.kind, p[0], p[1], if dies { "nobody drives it any more" } else { "got away" }));
            }
            _ => {}
        }
    }
    told
}
/// The Guild hears what came for a wagon, if anything did.
fn warn(b: &mut impl Books, n: usize, i: usize, roll: &mut dyn FnMut() -> f64, told: &mut Vec<String>) {
    let Some(l) = (b.u(&key(n, "l")) as usize).checked_sub(1).filter(|l| *l < LAIRS.len()) else { return };
    b.set(&key(n, "l"), 0.0);
    if report(b, i, l, roll) {
        told.push(format!("the Guild has been told what came for the wagon of {}: {}", name(wagons::home(n)), LAIRS[l].kind));
    }
}

// ---------- in the world ----------
/// How a wagon is built: the bench, the sides one climbs up from, and where one takes the goods off.
const BENCH: Vec3 = v3(0.0, 1.17, 0.92);
const STEP: f32 = 1.75;
const TAIL: f32 = -2.35;
/// How long it takes to lift something off or onto the wagon, and to put it down or pick it up, and when in that it changes hands.
const LIFT: f32 = 1.5;
const SET: f32 = 1.6;
const HALF: f32 = 0.55;
/// How far apart the wagon and the heap beside it are, and how fast one goes between them with full arms.
const LUG: f32 = 1.5;
/// So long before it leaves everything has to be on the wagon.
const READY: f32 = 9.0;
/// The wagon behind and the horse in front of the point that follows the road.
const BEHIND: f32 = 1.5;
const AHEAD: f32 = 2.1;

/// A wagon that is near enough to be seen.
pub struct Rig {
    pub n: usize,
    pub h: Haul,
    trip: Option<wagons::Trip>,
    /// Where it is on its round, as smoothly as it is drawn.
    s: f32,
    pub v: f32,
    /// How far the wheels have turned.
    roll: f32,
    pub at: Vec3,
    pub yaw: f32,
    pitch: f32,
    pub horse: Vec3,
    horse_yaw: f32,
    beast: Option<Box<Puppet>>,
    /// What lies on it: what sort of thing in each place, and how the light falls on it.
    pub freight: Vec<Freight>,
    looked: f32,
    /// Where it is in the way of others as long as it stands.
    pub stands: Vec<[f32; 2]>,
    /// Where the goods are put down that have been sold here, and what was on the wagon when it came.
    heap: Option<Vec3>,
    brought: Vec<Freight>,
}
/// What whoever drives is busy with at the other end of the road.
pub struct Lugs {
    to: Vec3,
    face: Vec3,
    clip: Option<&'static Clip>,
    /// What they hold in their arms.
    pub holds: Option<Freight>,
    /// How much of the freight is on the wagon, and how much of what was sold lies in the heap.
    pub aboard: usize,
    pub heaped: usize,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Freight {
    Sacks,
    Crate,
    Barrel,
    Logs,
    Ore,
    Bundle,
}
impl Freight {
    pub const ALL: [Freight; 6] = [Freight::Sacks, Freight::Crate, Freight::Barrel, Freight::Logs, Freight::Ore, Freight::Bundle];
    fn of(id: &str) -> Freight {
        match id {
            "log" | "stick" | "bark" => Freight::Logs,
            "coal" | "copper" | "iron" | "stone" => Freight::Ore,
            "flour" | "rice" | "spice" | "potato" | "onion" | "carrot" | "bread" => Freight::Sacks,
            "milk" | "honey" | "cider" | "ale" | "jelly" | "roach" | "perch" | "trout" | "pike" | "salmon" => Freight::Barrel,
            "hide" | "herb" | "leaf" | "posy" | "shroom" | "wolf" | "game" | "small" => Freight::Bundle,
            _ => Freight::Crate,
        }
    }
}
impl Rig {
    pub fn side(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.at + Quat::axis(Vec3::Y, self.yaw).rot(v3(x, y, z))
    }
    fn body(&self) -> Mat4 {
        Mat4::trs(self.at, Quat::axis(Vec3::Y, self.yaw) * Quat::axis(v3(1., 0., 0.), self.pitch), Vec3::ONE)
    }
    /// Somewhere on it, however it leans.
    pub fn on_it(&self, p: Vec3) -> Vec3 {
        self.body().point(p)
    }
    /// Where whoever drives sits.
    pub fn bench(&self) -> Vec3 {
        self.body().point(BENCH)
    }
}
impl Play {
    /// How it goes for the wagon of whoever this is, if it is theirs and out.
    pub fn haul_of(&self, i: usize) -> Option<Haul> {
        haul(wagon_of(i)?, &self.s, self.today()).filter(|h| h.stage != Stage::Done)
    }
    /// Where one of all people is when they are not at home: at work, or on a wagon.
    pub(super) fn afield(&self, i: usize) -> Option<[f32; 2]> {
        if wagon_of(i).is_some() { self.haul_of(i).filter(|h| h.stage != Stage::Lost).map(|h| h.at()) } else { self.trip_of(i).map(|t| t.1.at).or_else(|| self.builds_at(i)) }
    }
    pub fn rig(&self, n: usize) -> Option<&Rig> {
        self.rigs.iter().find(|r| r.n == n)
    }
    /// The wagons near by roll on.
    pub(super) fn hauls_update(&mut self, dt: f32) {
        let (me, now) = (self.men[0].pos, self.today());
        let below = self.below(me);
        let mut left = std::mem::take(&mut self.left);
        left.retain_mut(|h| {
            h.3 += dt;
            h.3 < 20.0 || (h.0 - me).flat() < 90.0 && self.needs_pose(h.0, 1.5)
        });
        self.left = left;
        let mut l = std::mem::take(&mut self.rigs);
        for r in &mut l {
            if below || (r.at - me).flat() >= 170.0 {
                self.wagon_goes(r);
            }
        }
        l.retain(|r| !below && (r.at - me).flat() < 170.0);
        self.rig_t -= dt;
        if !below && self.rig_t <= 0.0 {
            self.rig_t = 0.25;
            for n in 0..wagons::ALL {
                let trip = wagons::Trip::read(n, &self.s);
                // whoever has fallen by the road leaves the wagon there, and at home nothing stands as long as they are out
                let Some(h) = trip.and_then(|t| t.at(now)).filter(|h| h.stage != Stage::Done).or_else(|| Haul::parked(n, &self.s)) else { continue };
                let p = h.at();
                let far = (p[0] - me.x).hypot(p[1] - me.z);
                match l.iter_mut().find(|r| r.n == n) {
                    Some(r) => (r.h, r.trip) = (h, trip),
                    None if far < 150.0 => l.push(Rig { n, h, trip, s: h.s, v: 0.0, roll: 0.0, at: v3(p[0], 0., p[1]), yaw: 0.0, pitch: 0.0, horse: Vec3::ZERO, horse_yaw: 0.0, beast: None, freight: vec![], looked: 0.0, stands: vec![], heap: None, brought: vec![] }),
                    None => {}
                }
            }
        }
        for r in &mut l {
            if let Some(h) = r.trip.and_then(|t| t.at(now)).filter(|h| h.stage != Stage::Done) {
                r.h = h;
            }
        }
        for r in &mut l {
            // where the books say it is, but without a jerk when the clock is put right
            let was = r.s;
            if (r.h.s - r.s).abs() > 8.0 {
                r.s = r.h.s;
            } else {
                let v = if r.h.moves() { if r.h.flees { wagons::GALLOP } else { r.h.pace } } else { 0.0 };
                r.s += v * dt;
                r.s += (r.h.s - r.s) * (1.0 - (-3.0 * dt).exp());
            }
            let v = ((r.s - was) / dt.max(1e-3)).clamp(0.0, 12.0);
            r.v = if (r.s - was).abs() > 5.0 { 0.0 } else { damp(r.v, v, 8.0, dt) };
            r.roll += r.v * dt;
            let (Some((w, d)), Some((o, e))) = (r.h.spot(r.s - BEHIND), r.h.spot(r.s + AHEAD)) else { continue };
            let at = |p: [f32; 2], d: [f32; 2], k: f32| v3(p[0] + d[0] * k, 0., p[1] + d[1] * k);
            let (front, rear) = (at(w, d, 0.85), at(w, d, -0.85));
            let (a, b) = (self.height(front.x, front.z), self.height(rear.x, rear.z));
            r.at = v3(w[0], (a + b) * 0.5, w[1]);
            r.yaw = d[0].atan2(d[1]);
            r.pitch = ((b - a) / 1.7).atan();
            r.horse = v3(o[0], self.height(o[0], o[1]), o[1]);
            r.horse_yaw = e[0].atan2(e[1]);
            r.looked -= dt;
            if r.looked < 0.0 {
                r.looked = 1.0;
                let l = wagons::load(&self.s, r.n);
                // what there is most of takes most of the room
                let all: f64 = l.iter().map(|g| g.1).sum();
                let places = (all / lore::wagons::LOAD_FULL * 8.0).ceil().min(8.0) as usize;
                let mut l: Vec<(f64, Freight)> = l.iter().map(|g| (g.1, Freight::of(&g.0))).collect();
                l.sort_by(|a, b| b.0.total_cmp(&a.0));
                r.freight = (0..places).filter_map(|_| {
                    let g = l.iter_mut().max_by(|a, b| a.0.total_cmp(&b.0))?;
                    g.0 -= all / places as f64;
                    Some(g.1)
                }).collect();
                r.freight.sort_by_key(|f| *f as u8);
            }
            if !ink::gl::is_blind() && r.h.stage != Stage::Lost {
                let colour = (r.n * 7 + 3) % 4;
                let b = r.beast.get_or_insert_with(|| Box::new(Puppet::new(self.a.models.get("horse"), colour, 1.0, r.n as f32 * 0.13)));
                let rests = r.v < 0.1;
                b.beast(dt, self.time, r.horse, r.horse_yaw, Act { speed: r.v, graze: if rests && r.h.stage == Stage::Done && ((self.time + r.n as f32 * 5.0) * 0.13).sin() > 0.1 { 1.0 } else { 0.0 }, ..Default::default() });
            }
        }
        // people walk around a wagon that stands
        for r in &mut l {
            let still = !r.h.moves() && r.v < 0.05;
            if still && r.stands.is_empty() {
                let d = Vec3::heading(r.horse_yaw);
                let horse = [r.horse - d * 0.5, r.horse + d * 0.55].map(|p| (p, 0.45));
                let l: Vec<(Vec3, f32)> = [-0.95, 0.0, 0.95].iter().map(|z| (r.side(0.0, 0.0, *z), 0.85)).chain(horse.into_iter().filter(|_| r.h.stage != Stage::Lost)).collect();
                for (p, a) in l {
                    self.w.solids.block(crate::world::map::Block { x: p.x, z: p.z, a, b: a, h: 1.5, round: true });
                    r.stands.push([p.x, p.z]);
                }
                r.heap = None;
                if r.h.stage == Stage::Unloading {
                    r.brought = r.freight.clone();
                    // away from the road, behind the wagon or beside it, wherever there is room
                    let free = [(-3.6f32, -2.9f32), (-3.9, -1.2), (-2.6, -4.6), (0.0, -5.6), (-4.2, 0.6), (3.4, -3.6)].into_iter().map(|(x, z)| r.side(x, 0.0, z)).find(|q| !self.w.solids.blocked(q.x, q.z, 1.7));
                    r.heap = free.map(|q| v3(q.x, self.height(q.x, q.z), q.z));
                    if let Some(q) = r.heap {
                        self.w.solids.block(crate::world::map::Block { x: q.x, z: q.z, a: 0.62, b: 0.62, h: 1.0, round: true });
                        r.stands.push([q.x, q.z]);
                    }
                }
                self.w.ways.forget();
            } else if !still {
                self.wagon_goes(r);
            }
        }
        // hoofs and wheels
        for r in l.iter().filter(|r| r.v > 0.6 && (r.at - me).flat() < 40.0) {
            let step = 1.25;
            if ((r.roll - r.v * dt) / step).floor() != (r.roll / step).floor() {
                self.snd("hoof", Some(r.horse), if r.h.flees { 0.9 } else { 0.5 });
                if ((r.roll / step) as i32) % 5 == r.n as i32 % 5 {
                    self.snd("creak", Some(r.at), 0.45);
                }
            }
        }
        self.rigs = l;
    }
    /// It is no longer in the way where it stood.
    fn wagon_goes(&mut self, r: &mut Rig) {
        // what has been sold lies there until somebody has fetched it, which happens when nobody looks
        if let Some(q) = r.heap.take() {
            let l: Vec<Freight> = r.brought.iter().rev().take(r.brought.len().saturating_sub(r.freight.len())).copied().collect();
            if !l.is_empty() && !ink::gl::is_blind() {
                self.left.push((q, r.yaw, l, 0.0));
            }
        }
        if !r.stands.is_empty() {
            r.stands.drain(..).for_each(|q| self.w.solids.unblock_small(q[0], q[1]));
            self.w.ways.forget();
        }
    }
    /// Somebody who drives sits on the bench as long as the wagon rolls. Gives whether they do.
    pub(super) fn rides(&mut self, i: usize, dt: f32) -> bool {
        let Some(n) = wagon_of(self.folk[i].i) else { return false };
        let up = self.rig(n).filter(|r| r.h.moves() || r.h.stage == Stage::Hitching && r.h.t > HITCH - 1.5 || r.h.stage == Stage::Unloading && r.h.t > STAY - 1.5);
        let Some((seat, yaw, v, flees, on)) = up.map(|r| (r.bench(), r.yaw, r.v, r.h.flees, r.h.moves() && r.h.s > 4.0)) else {
            let f = &mut self.folk[i];
            if f.seat > 0.0 {
                // down again, on the side away from the road
                f.seat = 0.0;
                f.stop();
                if let Some(q) = self.rig(n).map(|r| r.side(-STEP, 0.0, 0.7)) {
                    self.folk[i].c.pos = v3(q.x, self.height(q.x, q.z), q.z);
                }
            }
            return false;
        };
        let hero = self.men[0].pos;
        let from = self.folk[i].c.pos;
        let f = &mut self.folk[i];
        // whoever comes into sight on the road has sat there for a while
        f.seat = if on { 1.0 } else { (f.seat + dt / 0.9).min(1.0) };
        let k = f.seat * f.seat * (3.0 - 2.0 * f.seat);
        f.c.pos = if f.seat >= 1.0 || (from - seat).flat() > 6.0 { seat } else { from.lerp(seat, k) };
        f.c.yaw += turn(f.c.yaw, yaw) * (1.0 - (-10.0 * dt).exp());
        f.vel = Vec3::heading(yaw) * v;
        f.steps = Steps::default();
        if matches!(f.state, Calm::Flee | Calm::Cower) {
            f.state = Calm::Calm;
        }
        f.c.active = (f.c.pos - hero).flat() < 90.0;
        f.c.status(dt);
        if let Some(l) = &mut f.line {
            l.1 -= dt;
        }
        f.line.take_if(|l| l.1 <= 0.0);
        if !f.playing(&SITCHAIR) && !f.c.dead {
            f.play(&SITCHAIR, 1.0);
        }
        if f.ghost.is_none() && flees && f.line.is_none() && self.rng.f() < dt * 0.25 {
            let t = self.pick(&["Run, girl! RUN!", "Hold on to something!", "Not my wagon! NOT MY WAGON!"]);
            self.folk[i].say(t, 3.0);
        }
        let w = self.folk[i].who();
        self.smoulder(w, dt);
        self.stand_up(i, dt);
        true
    }
    /// What whoever drives does on their own feet: harness the horse, and take the goods off.
    pub(super) fn loads(&mut self, i: usize, dt: f32) -> Option<Go> {
        let n = wagon_of(self.folk[i].i)?;
        let h = self.haul_of(self.folk[i].i)?;
        let r = self.rig(n)?;
        let up = (r.side(-STEP, 0.0, 0.9), r.side(0.0, 0.0, 0.9), None);
        let (to, face, clip) = match h.stage {
            Stage::Hitching => up,
            Stage::Unloading => self.lugs(r).map_or(up, |l| (l.to, l.face, l.clip)),
            _ => return None,
        };
        let p = self.folk[i].c.pos;
        self.folk[i].away = true;
        let ours = |f: &Folk| [&TAKE, &SETDOWN, &TEND].into_iter().any(|c| f.playing(c));
        let far = (to - p).flat();
        if far > if self.folk[i].still() { 0.30 } else { 0.7 } {
            if ours(&self.folk[i]) {
                self.folk[i].stop();
            }
            let y = self.walks(i, to, dt);
            return Some(Go { snug: true, ..Go::walk(2.2f32.min(0.4 + far * 2.0), y) });
        }
        let f = &mut self.folk[i];
        match clip {
            Some(c) if !f.playing(c) => f.play(c, 1.0),
            None if ours(f) => f.stop(),
            _ => {}
        }
        Some(Go::stand((face - p).yaw()))
    }
    /// What there is to do at a wagon that stands at the other end of the road: everything that has been sold is carried off,
    /// piece by piece, and then what goes home is carried on. It follows from the clock, so that everybody sees the same.
    pub fn lugs(&self, r: &Rig) -> Option<Lugs> {
        if r.h.stage != Stage::Unloading || r.h.t > STAY - READY + 1.0 {
            return None;
        }
        let tail = r.side(0.0, 0.0, TAIL);
        // a pat for the horse while there is nothing to carry
        let rest = |aboard: usize, heaped: usize| Lugs { to: r.side(-0.95, 0.0, 3.4), face: r.horse, clip: Some(&TEND), holds: None, aboard, heaped };
        let sold = self.s.on(&key(r.n, "u"));
        let Some(heap) = r.heap else { return Some(rest(r.freight.len(), 0)) };
        let by = heap + (tail - heap).norm() * 1.15;
        let walk = (tail - by).flat() / LUG;
        let round = LIFT + SET + walk * 2.0;
        let half = STAY * 0.5;
        // so many times there and back, with so much each time
        let plan = |n: usize, secs: f32| ((secs / round) as usize).clamp(1, n.max(1));
        let part = |n: usize, k: usize, all: usize| (n * k.min(all)).div_ceil(all);
        if r.h.t < half + 1.0 {
            let (n, t) = (r.freight.len(), (r.h.t - 2.5).max(0.0));
            if sold {
                return Some(rest(n, r.brought.len()));
            }
            let all = plan(n, half - 3.0);
            let (k, u) = ((t / round) as usize, t % round);
            if k >= all || n == 0 {
                return Some(rest(0, n));
            }
            let (took, put) = (u >= LIFT * HALF, u >= LIFT + walk + SET * HALF);
            let (aboard, heaped) = (n - part(n, k + took as usize, all), part(n, k + put as usize, all));
            let holds = (took && !put).then(|| r.freight[aboard.min(n - 1)]);
            let (to, face, clip) = if u < LIFT { (tail, r.at, Some(&TAKE)) } else if u < LIFT + walk { (by, heap, None) } else if u < LIFT + walk + SET { (by, heap, Some(&SETDOWN)) } else { (tail, r.at, None) };
            return Some(Lugs { to, face, clip, holds, aboard, heaped });
        }
        let (n, had, t) = (r.freight.len(), r.brought.len(), r.h.t - half - 1.0);
        let all = plan(n, half - READY - 1.0);
        let (k, u) = ((t / round) as usize, t % round);
        if !sold || k >= all || n == 0 {
            return Some(rest(if sold { n } else { 0 }, had.saturating_sub(if sold { n } else { 0 })));
        }
        let (took, put) = (u >= walk + SET * HALF, u >= walk * 2.0 + SET + LIFT * HALF);
        let aboard = part(n, k + put as usize, all);
        let holds = (took && !put).then(|| r.freight[aboard.min(n - 1)]);
        let (to, face, clip) = if u < walk { (by, heap, None) } else if u < walk + SET { (by, heap, Some(&SETDOWN)) } else if u < walk * 2.0 + SET { (tail, r.at, None) } else { (tail, r.at, Some(&TAKE)) };
        Some(Lugs { to, face, clip, holds, aboard, heaped: had.saturating_sub(part(n, k + took as usize, all)) })
    }
    /// Something with teeth has come for a wagon, or for whoever drives it.
    pub(super) fn wagon_chased(&mut self, i: usize, by: Who) {
        let f = &self.folk[i];
        let (Some(n), None) = (wagon_of(f.i), &f.ghost) else { return };
        let Some(h) = self.haul_of(f.i).filter(|h| !h.flees && h.moves()) else { return };
        let Who::Foe(id) = by else { return };
        let Some((k, key_)) = self.foe(id).and_then(|e| Some((e.kind().filter(|k| hunt(k.id).is_some())?, e.key))) else { return };
        let now = self.today();
        wagons::frighten(&mut self.s, n, now);
        if let Some(l) = errands::lair_of(k.id, key_, h.at()) {
            self.s.set(&key(n, "l"), l as f64 + 1.0);
        }
    }
    /// And nobody drives it any more.
    pub(super) fn wagon_lost(&mut self, i: usize) {
        let f = &self.folk[i];
        if let (Some(n), None, Some(_)) = (wagon_of(f.i), &f.ghost, self.haul_of(f.i)) {
            let now = self.today();
            self.s.set(&key(n, "a"), now);
            self.s.set(&key(n, "f"), 2.0);
        }
    }
    /// Puts a wagon on the road since so many seconds, with everything that is wanted on it, for testing. Gives where it is.
    pub fn sent_off(&mut self, n: usize, to: usize, secs: f32, load: &[(&str, f64)]) -> Option<Haul> {
        let now = self.today();
        let q = 1.0 + (0..PLACES).filter(|o| *o != n && haul(*o, &self.s, now).is_some_and(|h| h.to == to)).count() as f64;
        for (k, v) in [("g", to as f64 + 1.0), ("p", to as f64 + 1.0), ("t", now - secs as f64 / needs::DAY as f64), ("q", q), ("u", 0.0), ("f", 0.0), ("a", 0.0)] {
            self.s.set(&key(n, k), v);
        }
        for (id, k) in load {
            self.s.set(&key(n, &format!("load.{id}")), *k);
        }
        haul(n, &self.s, now)
    }
    /// Something has been the end of whoever drove it, for testing.
    pub fn left_behind(&mut self, n: usize) {
        let now = self.today();
        self.s.set(&key(n, "a"), now);
        self.s.set(&key(n, "f"), 2.0);
    }
    /// What whoever drives has to say about it.
    pub fn about_the_wagon(&self, f: &Folk) -> Option<String> {
        let n = wagon_of(f.i)?;
        if wagons::coach(n).is_some() { return Some(self.about_the_coach(n)); }
        let what = |l: &[(String, f64)]| {
            let mut l: Vec<_> = l.to_vec();
            l.sort_by(|a, b| b.1.total_cmp(&a.1));
            let l: Vec<String> = l.iter().take(3).map(|g| lore::goods::heap(&g.0).to_string()).collect();
            match l.len() { 0 => "nothing but air".into(), 1 => l[0].clone(), k => format!("{} and {}", l[..k - 1].join(", "), l[k - 1]) }
        };
        let l = wagons::load(&self.s, n);
        Some(match self.haul_of(f.i) {
            Some(h) if h.stage == Stage::Returning => format!("I am going home to {} with {}.", name(n), what(&l)),
            Some(h) if h.stage == Stage::Unloading => format!("This is for the shops here in {}. Mind your toes.", name(h.to)),
            Some(h) if h.stage != Stage::Lost => format!("I have {} for {}. They are waiting for it.", what(&l), name(h.to)),
            _ if n >= VILLAGES => {
                let b = self.s.all(&barn(n)).filter(|g| g.0 != "purse" && g.1 >= 1.0).map(|g| (g.0.to_string(), g.1)).collect::<Vec<_>>();
                format!("In the barn we have {}. As soon as somebody in town wants it, I am off.", what(&b))
            }
            _ => "I buy where there is plenty and sell where there is none. The road does the rest.".into(),
        })
    }
    /// What a shop in this town is waiting for, and which wagon is on its way with some of it.
    pub fn supplies(&self, kind: &str, sell: bool) -> Option<String> {
        use lore::goods::{city, room, wares};
        if kind == "store" {
            return self.needed_here();
        }
        let town = self.town();
        let words = |l: &[String]| match l.len() { 0 => String::new(), 1 => l[0].clone(), k => format!("{} and {}", l[..k - 1].join(", "), l[k - 1]) };
        let called = |id: &str| lore::goods::heap(id).to_string();
        // whatever there is hardly any of, the emptiest first
        let mut few: Vec<(f64, &str)> = wares(kind).iter().filter(|w| w.1 > 2).map(|(id, _)| (lore::trade::stock(&self.s, &format!("{town}.{kind}"), id) as f64 / room(&self.s, town, kind, id).max(1.0), *id)).filter(|w| w.0 < 0.3).collect();
        few.sort_by(|a, b| a.0.total_cmp(&b.0));
        let few: Vec<&str> = few.into_iter().take(4).map(|w| w.1).collect();
        let on_the_way = (0..PLACES).filter_map(|n| {
            let h = haul(n, &self.s, self.today()).filter(|h| matches!(h.stage, Stage::Hitching | Stage::Going) && city(h.to) == town)?;
            let l: Vec<String> = wagons::load(&self.s, n).into_iter().filter(|g| lore::goods::uses(kind, &g.0)).map(|g| g.0).collect();
            // the one that brings what is missing, and otherwise the one that is nearest
            (!l.is_empty()).then(|| (l.iter().filter(|id| few.contains(&id.as_str())).count(), h.s, n, l))
        }).max_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        if sell {
            return (!few.is_empty() && !matches!(kind, "stewpot" | "flowers" | "pots")).then(|| format!("They could use {}.", words(&few.iter().map(|id| called(id)).collect::<Vec<_>>())));
        }
        if let Some((_, _, n, l)) = on_the_way {
            return Some(format!("The wagon of {} is on its way here with {}.", name(n), words(&l.iter().take(3).map(|id| called(id)).collect::<Vec<_>>())));
        }
        (few.len() > 2).then(|| format!("They are short of {}, and no wagon is on its way.", words(&few.iter().map(|id| called(id)).collect::<Vec<_>>())))
    }
    fn draw_heap<'a, 'b>(&'a self, s: &mut Scene<'a>, at: Vec3, yaw: f32, l: impl Iterator<Item = &'b Freight>) {
        for (i, f) in l.enumerate() {
            // five on the ground, and the rest on top of them
            let (x, y, z) = [(0.0f32, 0.0f32, 0.0f32), (0.42, 0.0, -0.34), (-0.42, 0.0, -0.30), (0.40, 0.0, 0.36), (-0.40, 0.0, 0.38), (0.16, 0.42, -0.10), (-0.22, 0.42, 0.14), (0.1, 0.42, 0.4)][i.min(7)];
            let m = Mat4::trs(at, Quat::axis(Vec3::Y, yaw), Vec3::ONE) * Mat4::trs(v3(x, y, z), Quat::axis(Vec3::Y, (i * 29 % 11) as f32 * 0.09 - 0.4), Vec3::ONE * 0.9);
            self.a.model(s, &self.a.wagon.freight[*f as usize], m, m.pos(), 0.7);
        }
    }
    /// The wagons, drawn.
    pub(super) fn draw_wagons<'a>(&'a self, s: &mut Scene<'a>, eye: Vec3) {
        for h in &self.left {
            self.draw_heap(s, h.0, h.1, h.2.iter());
        }
        for r in &self.rigs {
            if (r.at - eye).flat() > 165.0 || !s.sees(r.at + Vec3::Y, 4.5) {
                continue;
            }
            let m = r.body();
            let k = &self.a.wagon;
            self.a.model(s, if r.n >= PLACES { &k.coach } else if r.n < VILLAGES { &k.covered } else { &k.open }, m, r.at + Vec3::Y, 2.6);
            for (z, big) in WHEELS {
                for x in [-1.0f32, 1.0] {
                    let q = v3(x * 0.86, big, z);
                    let turn = Quat::axis(v3(1., 0., 0.), r.roll / big);
                    self.a.model(s, &k.wheel, m * Mat4::trs(q, turn, Vec3::ONE * (big / 0.5)), m.point(q), 0.8);
                }
            }
            let lugs = self.lugs(r);
            for (i, f) in r.freight.iter().enumerate().take(lugs.as_ref().map_or(8, |l| l.aboard)) {
                let q = v3([-0.36, 0.36][i % 2], 0.92, 0.32 - (i / 2) as f32 * 0.46);
                let turn = Quat::axis(Vec3::Y, ((i * 37 + r.n * 11) % 13) as f32 * 0.05 - 0.3);
                self.a.model(s, &k.freight[*f as usize], m * Mat4::trs(q, turn, Vec3::ONE), m.point(q), 0.7);
            }
            if let Some((l, h)) = lugs.as_ref().zip(r.heap) {
                self.draw_heap(s, h, r.yaw, r.brought.iter().rev().take(l.heaped));
                let by = self.folk.iter().find(|f| wagon_of(f.i) == Some(r.n) && f.c.active && !f.hidden() && !f.c.dead);
                if let (Some(what), Some(super::fighter::Form::Person(p))) = (l.holds, by.map(|f| &f.form)) {
                    if p.anim.burden > 0.4 {
                        let m = p.armful() * Mat4::trs(v3(0., -0.17, 0.02), Quat::ID, Vec3::ONE * 0.86);
                        self.a.model(s, &k.freight[what as usize], m, m.pos(), 0.7);
                    }
                }
            }
            // the shafts from the wagon to the sides of the horse, and the reins to whoever holds them
            let along = Vec3::heading(r.horse_yaw);
            let across = v3(along.z, 0., -along.x);
            let lost = r.h.stage == Stage::Lost;
            for x in [-0.42f32, 0.42] {
                let from = m.point(v3(x, 0.66, 1.3));
                let to = if lost { m.point(v3(x, 0.08, 3.4)) } else { r.horse + across * x + along * 0.35 + v3(0., 1.02, 0.) };
                self.a.model(s, &k.shaft, stick(from, to, 1.0), from, 3.0);
            }
            if let Some(b) = r.beast.as_ref().filter(|_| !lost) {
                b.draw(s, r.horse + Vec3::Y, [0.0; 4]);
                self.a.model(s, &k.harness, Mat4::trs(r.horse, Quat::axis(Vec3::Y, r.horse_yaw), Vec3::ONE), r.horse + Vec3::Y, 1.6);
                // nobody holds the reins of a wagon that stands
                if r.h.moves() && (r.at - eye).flat() < 45.0 {
                    for x in [-0.17f32, 0.17] {
                        let (from, to) = (m.point(BENCH + v3(x, 0.32, 0.42)), r.horse + across * x * 0.62 + along * 1.52 + v3(0., 1.93, 0.));
                        self.a.model(s, &k.rein, stick(from, to, 1.0), from, 3.0);
                    }
                }
            }
        }
    }
}
/// Something of one metre along z, stretched from one point to another.
pub(super) fn stick(a: Vec3, b: Vec3, thick: f32) -> Mat4 {
    let d = b - a;
    let q = Quat::axis(Vec3::Y, d.yaw()) * Quat::axis(v3(1., 0., 0.), -(d.y / d.len().max(1e-4)).clamp(-1.0, 1.0).asin());
    Mat4::trs(a, q, v3(thick, thick, d.len()))
}
/// How far forward each axle is, and how large its wheels are.
const WHEELS: [(f32, f32); 2] = [(0.92, 0.46), (-0.92, 0.56)];

// ---------- how it is built ----------
pub struct Wagon {
    pub open: ink::gl::Mesh,
    pub covered: ink::gl::Mesh,
    pub coach: ink::gl::Mesh,
    pub wheel: ink::gl::Mesh,
    pub shaft: ink::gl::Mesh,
    pub rein: ink::gl::Mesh,
    pub harness: ink::gl::Mesh,
    pub freight: [ink::gl::Mesh; 6],
}
impl Wagon {
    pub fn new() -> Wagon {
        let mut shaft = Builder::new();
        shaft.bar(Vec3::ZERO, v3(0., 0., 1.), 0.04, 0.03, 8, OAK, mat::WOOD);
        let mut rein = Builder::new();
        rein.bar(Vec3::ZERO, v3(0., 0., 1.), 0.009, 0.009, 5, STRAP, mat::CLOTH);
        Wagon { open: bed(false).upload(), covered: bed(true).upload(), coach: coach().upload(), wheel: wheel().upload(), shaft: shaft.upload(), rein: rein.upload(), harness: harness().upload(), freight: Freight::ALL.map(|f| freight(f).upload()) }
    }
}
const OAK: Rgb = Rgb(0x8a, 0x61, 0x41);
const DARK: Rgb = Rgb(0x5f, 0x42, 0x30);
const IRON: Rgb = Rgb(0x58, 0x55, 0x5e);
const STRAP: Rgb = Rgb(0x4a, 0x32, 0x28);
/// A coach: a wagon with a cloth in two colours, a bench along each side and a step to climb up by.
fn coach() -> Builder {
    let mut b = bed(true);
    let red = Rgb(0xa8, 0x3c, 0x3c);
    let bow = |a: f32| v3(a.cos() * 0.955, 1.28 + a.sin() * 1.12, 0.0);
    // three broad bands over the cloth
    for z in [0.52f32, -0.38, -1.28] {
        b.next();
        for j in 0..18 {
            let p = |j: usize, z: f32| bow(PI * j as f32 / 18.0) + v3(0., 0., z);
            b.quad([p(j, z + 0.17), p(j + 1, z + 0.17), p(j + 1, z - 0.17), p(j, z - 0.17)], red.lit(0.95 + 0.05 * (j % 2) as f32), mat::CLOTH);
        }
    }
    for x in [-1.0f32, 1.0] {
        b.next().cube(v3(x * 0.55, 1.235, -0.40), v3(0.34, 0.05, 1.95), OAK.lit(1.12), mat::WOOD);
        for z in [-1.2f32, -0.4, 0.4] { b.next().cube(v3(x * 0.52, 1.03, z), v3(0.05, 0.38, 0.24), DARK, mat::WOOD); }
        // a cushion, for those who have paid
        b.next().block(v3(x * 0.55, 1.275, -0.62), v3(0.32, 0.05, 0.52), v3(0., 0.05, 0.), red.lit(0.9), mat::CLOTH);
    }
    b.next().cube(v3(0., 0.45, -1.66), v3(0.8, 0.05, 0.26), OAK.lit(0.95), mat::WOOD);
    for x in [-0.36f32, 0.36] { b.next().bar(v3(x, 0.45, -1.62), v3(x, 0.82, -1.44), 0.018, 0.018, 6, IRON, mat::METAL); }
    b
}
fn bed(covered: bool) -> Builder {
    let mut b = Builder::new();
    let wood = |k: f32| OAK.lit(k);
    // axles and the beam between them
    for (z, r) in WHEELS {
        b.next().bar(v3(-0.84, r, z), v3(0.84, r, z), 0.055, 0.055, 8, DARK, mat::WOOD);
        b.next().cube(v3(0., 0.67, z), v3(1.15, 0.2, 0.14), DARK, mat::WOOD);
    }
    b.next().cube(v3(0., 0.6, 0.), v3(0.13, 0.13, 2.2), DARK, mat::WOOD);
    // the floor, board by board
    for i in 0..6 {
        b.next().cube(v3(-0.625 + i as f32 * 0.25, 0.81, -0.1), v3(0.235, 0.06, 2.72), wood([1.0, 0.93, 1.06, 0.97, 1.03, 0.9][i]), mat::WOOD);
    }
    // the sides lean out a little
    for x in [-1.0f32, 1.0] {
        for (j, y) in [0.96f32, 1.16].into_iter().enumerate() {
            b.next().block(v3(x * (0.79 + j as f32 * 0.035), y, -0.32), v3(0.05, 0.18, 2.26), v3(0., 0., -x * 0.17), wood(if j == 0 { 0.98 } else { 1.05 }), mat::WOOD);
        }
        for z in [0.72f32, -0.32, -1.36] {
            b.next().bar(v3(x * 0.79, 0.74, z), v3(x * 0.88, 1.32, z), 0.034, 0.03, 7, DARK, mat::WOOD);
        }
    }
    for (z, h) in [(-1.44f32, 0.34f32), (0.82, 0.36)] {
        b.next().cube(v3(0., 0.84 + h * 0.5, z), v3(1.52, h, 0.05), wood(0.95), mat::WOOD);
    }
    // the bench and the board for the feet
    b.next().cube(v3(0., 1.17, 0.95), v3(1.3, 0.055, 0.38), wood(1.08), mat::WOOD);
    for x in [-0.55f32, 0.55] {
        b.next().cube(v3(x, 1.0, 0.95), v3(0.06, 0.3, 0.3), DARK, mat::WOOD);
    }
    b.next().block(v3(0., 0.86, 1.42), v3(1.3, 0.04, 0.42), v3(-0.35, 0., 0.), wood(0.9), mat::WOOD);
    // a lantern for the way home
    b.next().bar(v3(0.83, 1.2, 0.8), v3(0.83, 1.78, 0.8), 0.02, 0.02, 6, IRON, mat::METAL);
    b.next().bar(v3(0.83, 1.78, 0.8), v3(0.83, 1.78, 0.98), 0.016, 0.016, 6, IRON, mat::METAL);
    b.next().cube(v3(0.83, 1.62, 0.98), v3(0.12, 0.18, 0.12), Rgb(0xf0, 0xd0, 0x8a), mat::PLAIN);
    b.next().cube(v3(0.83, 1.73, 0.98), v3(0.16, 0.04, 0.16), IRON, mat::METAL);
    if covered {
        let cloth = Rgb(0xe3, 0xd6, 0xba);
        let bow = |a: f32| v3(a.cos() * 0.92, 1.28 + a.sin() * 1.08, 0.0);
        for z in [0.66f32, -0.38, -1.4] {
            let l: Vec<(Vec3, f32, Rgb)> = (0..=14).map(|i| (bow(PI * i as f32 / 14.0) + v3(0., 0., z), 0.022, DARK)).collect();
            b.next().tube(&l, 6, mat::WOOD);
        }
        b.next();
        let n = (22, 18);
        for i in 0..n.0 {
            for j in 0..n.1 {
                let q = |i: usize, j: usize| {
                    let (u, v) = (i as f32 / n.0 as f32, j as f32 / n.1 as f32);
                    // it hangs in between the hoops
                    let sag = 0.05 * (u * TAU).sin().abs() * (v * PI).sin();
                    let p = bow(PI * v);
                    v3(p.x * (1.03 - sag), 1.28 + (p.y - 1.28) * (1.03 - sag), 0.78 - u * 2.3)
                };
                let c = cloth.lit(0.93 + 0.07 * ((i * 7 + j * 3) as f32 * 0.7).sin().abs());
                b.quad([q(i, j), q(i, j + 1), q(i + 1, j + 1), q(i + 1, j)], c, mat::CLOTH);
            }
        }
    }
    b
}
fn wheel() -> Builder {
    let mut b = Builder::new();
    let n = 24;
    let at = |a: f32, r: f32, x: f32| v3(x, a.cos() * r, a.sin() * r);
    let rim: Vec<(Vec3, f32, Rgb)> = (0..=n).map(|i| (at(TAU * i as f32 / n as f32, 0.45, 0.0), 0.045, OAK.lit(0.95))).collect();
    b.next().tube(&rim, 8, mat::WOOD);
    let tyre: Vec<(Vec3, f32, Rgb)> = (0..=n).map(|i| (at(TAU * i as f32 / n as f32, 0.487, 0.0), 0.02, IRON)).collect();
    b.next().tube(&tyre, 6, mat::METAL);
    for i in 0..10 {
        let a = TAU * i as f32 / 10.0;
        b.next().bar(at(a, 0.06, 0.), at(a, 0.44, 0.), 0.026, 0.02, 6, OAK, mat::WOOD);
    }
    b.next().bar(v3(-0.09, 0., 0.), v3(0.09, 0., 0.), 0.085, 0.085, 12, DARK, mat::WOOD);
    b.next().bar(v3(-0.11, 0., 0.), v3(0.11, 0., 0.), 0.035, 0.035, 8, IRON, mat::METAL);
    b
}
/// What the horse pulls with. The saddle and its girth it has on already.
fn harness() -> Builder {
    let mut b = Builder::new();
    let ring = |b: &mut Builder, z: f32, y: f32, w: f32, h: f32, lean: f32, r: f32| {
        let l: Vec<(Vec3, f32, Rgb)> = (0..=20).map(|i| {
            let a = TAU * i as f32 / 20.0;
            (v3(a.sin() * w, y + a.cos() * h, z + a.cos() * lean), r, STRAP)
        }).collect();
        b.next().tube(&l, 7, mat::CLOTH);
    };
    ring(&mut b, 0.74, 1.42, 0.265, 0.36, -0.1, 0.055);
    b
}
fn freight(f: Freight) -> Builder {
    let mut b = Builder::new();
    match f {
        Freight::Sacks => {
            for (p, s, c) in [(v3(-0.13, 0.13, 0.05), v3(0.21, 0.15, 0.3), 0xd8c9a4u32), (v3(0.14, 0.13, -0.04), v3(0.2, 0.15, 0.29), 0xcdbb92), (v3(0.0, 0.34, 0.02), v3(0.2, 0.13, 0.27), 0xe0d3b2)] {
                b.next().ball(p, s, hex(c), mat::CLOTH, 10);
                b.next().ball(p + v3(0., 0.03, s.z * 0.98), v3(0.05, 0.05, 0.05), hex(c).lit(0.8), mat::CLOTH, 6);
            }
        }
        Freight::Crate => {
            for i in 0..3 {
                let y = 0.05 + i as f32 * 0.12;
                for (c, s) in [(v3(0., y, 0.2), v3(0.6, 0.1, 0.03)), (v3(0., y, -0.2), v3(0.6, 0.1, 0.03)), (v3(0.3, y, 0.), v3(0.03, 0.1, 0.4)), (v3(-0.3, y, 0.), v3(0.03, 0.1, 0.4))] {
                    b.next().cube(c, s, hex(0xb08a5a).lit(0.92 + i as f32 * 0.05), mat::WOOD);
                }
            }
            for i in 0..18 {
                let (x, z) = (-0.23 + (i % 6) as f32 * 0.092, -0.12 + (i / 6) as f32 * 0.12);
                b.next().ball(v3(x, 0.31 + ((i * 5) % 7) as f32 * 0.006, z), Vec3::ONE * 0.058, hex([0xc04a3f, 0xd98a3a, 0xb8b848, 0xc9584a][(i * 3) % 4]), mat::PLAIN, 7);
            }
        }
        Freight::Barrel => {
            b.next().lathe(v3(0., 0., 0.), &[(0.17, 0.0), (0.21, 0.12), (0.225, 0.26), (0.21, 0.4), (0.17, 0.52), (0.0, 0.52)], 18, hex(0x94683f), mat::WOOD);
            for y in [0.09f32, 0.26, 0.43] {
                let r = if y == 0.26 { 0.229 } else { 0.206 };
                b.next().lathe(v3(0., y - 0.018, 0.), &[(r, 0.0), (r + 0.004, 0.018), (r, 0.036)], 18, IRON, mat::METAL);
            }
        }
        Freight::Logs => {
            for (i, (x, y)) in [(-0.2f32, 0.09f32), (0.0, 0.09), (0.2, 0.09), (-0.1, 0.25), (0.1, 0.25), (0.0, 0.41)].into_iter().enumerate() {
                b.next().bar(v3(x, y, -0.24 - 0.02 * (i % 3) as f32), v3(x, y, 0.24 + 0.02 * (i % 2) as f32), 0.088, 0.084, 9, hex(0x7a5140).lit(0.9 + 0.04 * (i % 4) as f32), mat::WOOD);
            }
        }
        Freight::Ore => {
            b.next().cube(v3(0., 0.1, 0.), v3(0.6, 0.2, 0.42), hex(0x7b5a40), mat::WOOD);
            for i in 0..16 {
                let a = i as f32 * 2.4;
                let r = 0.05 + 0.011 * i as f32;
                b.next().block(v3(a.sin() * r * 1.25, 0.3 - r * 0.45, a.cos() * r * 0.85), Vec3::ONE * (0.1 + 0.012 * (i % 4) as f32), v3(a, a * 0.7, a * 1.3), hex([0x3f3a45, 0x8f6a50, 0x6f747c, 0x4a4650][i % 4]), mat::STONE);
            }
        }
        Freight::Bundle => {
            for (i, (x, c)) in [(-0.15f32, 0x8c6a4cu32), (0.14, 0x9a7a55)].into_iter().enumerate() {
                b.next().bar(v3(x, 0.15, -0.24), v3(x, 0.15, 0.24), 0.14, 0.14, 12, hex(c), mat::CLOTH);
                for z in [-0.1f32, 0.12] {
                    b.next().bar(v3(x, 0.15, z), v3(x, 0.15, z + 0.03), 0.147, 0.147, 12, hex(0xd9c9a0), mat::CLOTH);
                }
                let _ = i;
            }
            b.next().ball(v3(0., 0.34, 0.), v3(0.19, 0.09, 0.22), hex(0x6f9a5c), mat::LEAVES, 9);
        }
    }
    b
}

#[cfg(test)]
mod told {
    use super::*;
    use lore::books::Hero;
    /// The whole trade for some days with nobody there, by the same steps as on the server.
    #[test]
    fn wagons_come_and_go_and_some_meet_something() {
        let mut b = Hero::default();
        let mut r = Rng::new(11);
        for p in 0..VILLAGES {
            for k in lore::goods::shops(lore::goods::city(p)) {
                lore::trade::open_books(&mut b, k, lore::goods::city(p));
            }
        }
        lore::goods::fill_barns(&mut b);
        b.n.insert("day".into(), 1.0);
        let mut told = Vec::new();
        for t in 0..(needs::DAY as usize * 8) {
            let now = 1.0 + t as f64 / needs::DAY as f64;
            b.n.insert("day".into(), now.floor());
            if t % 45 == 0 {
                hour(&mut b, &mut || r.f());
                lore::trade::trade_hour(&mut b, 10, &mut || r.f());
            }
            told.extend(rounds(&mut b, &mut Round { now, dt: 1.0, roll: &mut || r.f() as f64, seen: &|_| false, alive: &|_| true }));
        }
        let of = |t: &str| told.iter().filter(|q| q.contains(t)).count();
        println!("{} set out, {} sold, {} attacked, {} lost, {} told", of("sets out"), of("has sold"), of("was attacked"), of("nobody drives"), of("has been told"));
        assert!(of("sets out") > 150 && of("has sold") + of("nobody drives") + 44 > of("sets out"), "{:#?}", &told[..20]);
        assert!((6..=60).contains(&of("was attacked")) && of("nobody drives") > 0 && of("has been told") > 1);
        // whoever drove one that was lost is dead, and nobody takes their place at once
        let n = (0..PLACES).find(|n| b.on(&format!("{}.n", Play::ident(&PEOPLE[driver(*n)])))).unwrap();
        assert!(told.iter().any(|t| t.contains(&format!("the wagon of {} was attacked", name(n)))));
        // what hangs on the board can be read
        for i in 100..b.u("serial") {
            let w = b.u(&format!("bounty.{i}.w"));
            if w > 0 && errands::worker(w as usize - 1).is_none() {
                let t = errands::tale(w as usize - 1, b.u(&format!("bounty.{i}.l")) as usize - 1, "Marta", i).unwrap();
                println!("{}: {} {}", t.title, t.who, t.text);
                assert!(t.text.contains("wagon"));
            }
        }
    }
    #[test]
    fn everybody_who_drives_is_somebody() {
        for n in 0..PLACES {
            let d = &PEOPLE[driver(n)];
            assert!(d.title.ends_with(name(n)) && matches!(d.name, "Carter" | "Merchant"), "{} drives for {}", d.title, name(n));
            assert_eq!(place_of(driver(n)).unwrap_or(0), n, "{} lives somewhere else", d.title);
            assert!(waits(n).is_some(), "nobody misses the wagon of {}", name(n));
            assert!(errands::worker(driver(n)).is_none() && !town::twins()[driver(n)]);
        }
    }
}
