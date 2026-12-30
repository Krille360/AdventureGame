//! Settlements of orcs. Now and then some of them put up their tents somewhere out in the wilds, far from roads and houses,
//! and if nobody does anything about it there are more of them every day: huts, a palisade of stakes, a tower, and in the
//! end somebody who gives the orders. Whoever drives all of them out leaves the place empty. Nobody tidies up after them: the
//! hides come loose, the stakes lean and fall, and after a couple of weeks grass grows where they sat around their fire.
//!
//! In the world's books it is `tribe.1.no` (which of all there have been), `x`, `z`, `r` (which way the gate looks), `t` (the
//! day they came) and `f` (the day they were driven out, or nought), and `tribe.1.wait` says when there may be another one.
//! Only the server writes them. Everything else follows from those: what stands there, how far it has come or how much of it
//! is left, how many live there and where each of them belongs.

use crate::books::Books;
use crate::data::LAIRS;
use crate::lands::{CAMPS, PEAKS, SEATS, SHRINES, STOPS};
use crate::prey::{monster, Prey};
use std::f32::consts::{PI, TAU};
use std::sync::{OnceLock, RwLock};

/// So many there can be at the same time.
pub const SLOTS: usize = 3;
/// Each is a group of its own, and those who live there have numbers that say in which it is and how many there have been.
pub const GROUP: u32 = 451_000;
pub const FIRST: u32 = 498_432;
pub const EACH: u32 = 32;
const TURNS: u32 = 16;
/// How far out from the fire the stakes stand, and how far out anything reaches.
pub const RING: f32 = 17.0;
pub const REACH: f32 = 22.0;
/// The day on which whoever gives the orders moves in, and the days it takes until everything stands.
pub const CHIEF: f64 = 5.0;
pub const GROWN: f64 = 9.0;
/// The days until nothing is left of it.
pub const ROTTEN: f64 = 16.0;
/// How far it is from there to where somebody plays before anything comes or goes: nobody sees it.
const UNSEEN: f32 = 380.0;
/// The days between those that come to the same place in the list.
const REST: (f64, f64) = (5.0, 9.0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Fire,
    Tent,
    Rack,
    Totem,
    Hut,
    Stakes,
    Tower,
}
/// Something that stands there: where, which way it looks and how large it is, on which day they begin with it, how many
/// days it takes them, and when it begins to fall apart and when nothing is left of it, in days without them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Part {
    pub what: What,
    pub at: [f32; 2],
    pub yaw: f32,
    pub size: f32,
    pub from: f64,
    pub days: f64,
    pub holds: f64,
    pub gone: f64,
    pub seed: u32,
}
impl Part {
    /// How much of it stands, from nought to one, and how far gone it is.
    pub fn now(&self, t: &Tribe) -> (f32, f32) {
        let grown = ((t.days - self.from) / self.days).clamp(0.0, 1.0) as f32;
        (grown, t.empty.map_or(0.0, |e| ((e - self.holds) / (self.gone - self.holds)).clamp(0.0, 1.0) as f32))
    }
    /// Half of the room it takes, and how high it is, for whoever walks there.
    pub fn half(&self) -> ([f32; 2], f32, bool) {
        let k = self.size;
        match self.what {
            What::Fire => ([1.0, 1.0], 0.5, true),
            What::Tent => ([1.75 * k, 1.75 * k], 2.4, true),
            What::Rack => ([1.3 * k, 0.4], 1.6, false),
            What::Totem => ([0.42, 0.42], 4.0, true),
            What::Hut => ([3.1 * k, 2.4 * k], 3.2, false),
            What::Stakes => ([k, 0.34], 2.3, false),
            What::Tower => ([1.25, 1.25], 6.0, false),
        }
    }
}
/// A settlement, as it is now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tribe {
    pub slot: usize,
    pub no: u32,
    pub x: f32,
    pub z: f32,
    pub turn: f32,
    /// How many days they lived there, and since when they are gone.
    pub days: f64,
    pub empty: Option<f64>,
}
pub fn key(slot: usize, what: &str) -> String {
    format!("tribe.{slot}.{what}")
}
pub fn read(b: &impl Books, slot: usize, now: f64) -> Option<Tribe> {
    let no = b.u(&key(slot, "no"));
    if no == 0 {
        return None;
    }
    let (t, f) = (b.get(&key(slot, "t")), b.get(&key(slot, "f")));
    let fell = (f > 0.0).then_some(f);
    Some(Tribe { slot, no, x: b.get(&key(slot, "x")) as f32, z: b.get(&key(slot, "z")) as f32, turn: b.get(&key(slot, "r")) as f32, days: fell.unwrap_or(now) - t, empty: fell.map(|f| now - f) })
}
pub fn all(b: &impl Books, now: f64) -> impl Iterator<Item = Tribe> + '_ {
    (0..SLOTS).filter_map(move |s| read(b, s, now))
}
/// The same numbers, with nothing that comes of them but where they are, for those who draw the ground and plant the trees.
static HERE: RwLock<[Option<(f32, f32, f32)>; SLOTS]> = RwLock::new([None; SLOTS]);
/// Where it is, and how far around the fire the ground is worn bare.
pub fn put(slot: usize, at: Option<(f32, f32, f32)>) {
    HERE.write().unwrap()[slot] = at;
}
/// How far it is to the nearest of them, from its edge.
pub fn gap(x: f32, z: f32) -> f32 {
    HERE.read().unwrap().iter().flatten().map(|p| (p.0 - x).hypot(p.1 - z) - REACH).fold(f32::MAX, f32::min)
}

/// Whether no grass grows there, where they walk back and forth.
pub fn worn(x: f32, z: f32) -> bool {
    HERE.read().unwrap().iter().flatten().any(|p| (p.0 - x).hypot(p.1 - z) < p.2 * 0.72)
}

/// Numbers that look thrown, always the same for the same settlement.
struct Dice(u32);
impl Dice {
    fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.0 >> 8) & 0xffff) as f32 / 65536.0
    }
}
impl Tribe {
    pub fn group(&self) -> u32 {
        GROUP + self.slot as u32
    }
    pub fn key(&self, i: u32) -> u32 {
        FIRST + ((self.no % TURNS) * SLOTS as u32 + self.slot as u32) * EACH + i
    }
    pub fn index(&self, key: u32) -> Option<u32> {
        key.checked_sub(self.key(0)).filter(|i| *i < EACH)
    }
    pub fn lives(&self) -> bool {
        self.empty.is_none()
    }
    /// What it is called by those who have to live near it.
    pub fn name(&self) -> &'static str {
        static ALL: OnceLock<Vec<String>> = OnceLock::new();
        let l = ALL.get_or_init(|| {
            let (a, b) = (["Broken Tusk", "Red Kettle", "Old Bone", "Loud Drum", "Left Boot", "Wet Dog", "Three Skulls", "Burnt Porridge", "Black Tooth", "Big Spoon", "Split Lip"], ["Camp", "Hold", "Pit", "Stakes"]);
            (0..44).map(|i| format!("{} {}", a[i % 11], b[i % 4])).collect()
        });
        &l[(self.no as usize * 7) % l.len()]
    }
    /// A place in it, seen from the fire with the gate straight ahead.
    pub fn at(&self, p: [f32; 2]) -> [f32; 2] {
        let (s, c) = self.turn.sin_cos();
        [self.x + p[0] * c + p[1] * s, self.z - p[0] * s + p[1] * c]
    }
    /// Everything that will ever stand there, in the order in which it is put up.
    pub fn parts(&self) -> Vec<Part> {
        let mut d = Dice(self.no.wrapping_mul(2_654_435_761) | 1);
        let mut l = Vec::new();
        let mut add = |what, at: [f32; 2], yaw: f32, size: f32, from: f64, days: f64, d: &mut Dice| {
            // what is made of hide goes first, and what is dug in stands longest
            let (holds, gone) = match what { What::Fire => (0.0, 11.0), What::Tent => (1.0, 9.0), What::Hut => (2.0, 14.0), What::Rack => (1.5, 8.0), What::Totem => (3.0, 15.0), What::Stakes => (2.0, 13.0), What::Tower => (2.5, 12.0) };
            let slack = d.f() as f64 * 2.0;
            l.push(Part { what, at, yaw, size, from, days, holds: holds + slack * 0.6, gone: (gone + slack).min(ROTTEN - 0.2), seed: (d.f() * 65535.0) as u32 });
        };
        add(What::Fire, [0.0; 2], 0.0, 1.0, 0.0, 0.05, &mut d);
        // tents around the fire, but none in the way to the gate nor where the hut comes
        for (k, from) in [(1usize, 0.0), (5, 0.15), (2, 1.0), (4, 1.8), (6, 2.8), (0, 3.6)] {
            let a = 0.75 + k as f32 / 6.0 * (TAU - 1.5) + (d.f() - 0.5) * 0.16;
            if k == 3 || (a - PI).abs() < 0.42 {
                continue;
            }
            let r = 9.2 + d.f() * 1.2;
            add(What::Tent, [a.sin() * r, a.cos() * r], a + PI + (d.f() - 0.5) * 0.5, 0.92 + d.f() * 0.22, from, 0.35, &mut d);
        }
        add(What::Rack, [3.6, -2.2 - d.f()], 0.9, 1.0, 0.8, 0.3, &mut d);
        add(What::Totem, [-3.4, 11.8], 0.0, 1.0, 2.2, 0.8, &mut d);
        add(What::Totem, [3.4, 11.8], 0.0, 0.92, 2.8, 0.8, &mut d);
        // stakes all around, from the back towards the gate on both sides
        let n = 22;
        let half = (PI / n as f32).tan() * RING + 0.10;
        for k in 0..n / 2 {
            for s in [-1.0f32, 1.0] {
                let a = PI + s * (k as f32 + 0.5) * TAU / n as f32;
                if k + 1 == n / 2 {
                    // the way in
                    continue;
                }
                add(What::Stakes, [a.sin() * RING, a.cos() * RING], a, half, 3.0 + k as f64 * 0.45, 0.45, &mut d);
            }
        }
        add(What::Hut, [0.0, -11.0], 0.0, 1.0, CHIEF - 1.2, 1.2, &mut d);
        add(What::Tower, [10.2, 9.0], -0.85, 1.0, 7.4, 1.4, &mut d);
        l
    }
    /// How many live there, whoever gives the orders not counted.
    pub fn crew(&self) -> u32 {
        (4 + (self.days.max(0.0) * 1.1) as u32).min(13)
    }
    /// Those who have a place there at the moment, by their number: the first is whoever gives the orders.
    pub fn folk(&self) -> impl Iterator<Item = u32> {
        (if self.days >= CHIEF { 0 } else { 1 })..=self.crew()
    }
    pub fn kind(i: u32) -> (&'static str, i32) {
        if i == 0 { ("general", 0) } else { (if i % 3 == 2 { "orcspear" } else { "orc" }, (i % 5 == 4) as i32) }
    }
    /// Whether somebody has their place by the fire, and sits there.
    pub fn sits(i: u32) -> bool {
        i > 0 && i % 2 == 0
    }
    /// Where each of them belongs: by the hut, by the gate, around the fire and between the tents.
    pub fn home(&self, i: u32) -> [f32; 2] {
        let mut a = i as f32 * 2.399 + self.no as f32;
        let r = if Tribe::sits(i) { 3.0 } else { 5.6 };
        // not in the meat that hangs to dry
        while (a.sin() * r - 3.6).hypot(a.cos() * r + 2.7) < 2.4 {
            a += 0.3;
        }
        self.at(match i {
            0 => [0.0, -7.2],
            3 => [-2.4, 14.4],
            7 => [2.4, 14.4],
            _ => [a.sin() * r, a.cos() * r],
        })
    }
}
/// Whoever has this number, for the server to know what they are worth and where they live.
pub fn prey_of(key: u32, b: &impl Books) -> Option<Prey> {
    if !one_of(key) {
        return None;
    }
    let t = all(b, b.get("day")).find(|t| t.index(key).is_some())?;
    let (kind, tier) = Tribe::kind(t.index(key)?);
    Some(Prey { home: Some([t.x, t.z]), ..monster(kind, tier) })
}
pub fn one_of(key: u32) -> bool {
    (FIRST..FIRST + TURNS * SLOTS as u32 * EACH).contains(&key)
}
pub fn group(g: u32) -> Option<usize> {
    (g.checked_sub(GROUP)? as usize).lt(&SLOTS).then(|| (g - GROUP) as usize)
}
/// How much more dangerous it is to go about there than elsewhere.
pub fn danger(b: &impl Books, x: f32, z: f32, now: f64) -> f64 {
    if all(b, now).any(|t| t.lives() && (t.x - x).hypot(t.z - z) < 300.0) { 3.0 } else { 1.0 }
}

// ---------- how they come and go ----------
/// Whether there is room for one, as far as the map goes. What the ground is like is for others to say.
pub fn room(b: &impl Books, x: f32, z: f32, now: f64) -> bool {
    let far = |p: f64, q: f64| (x - p as f32).hypot(z - q as f32);
    x.abs().max(z.abs()) < 3500.0
        && !crate::places::in_city(x, z, 320.0)
        && SEATS.iter().all(|q| far(q.x, q.z) > q.r as f32 + 260.0)
        && STOPS.iter().all(|q| far(q.x, q.z) > 260.0)
        && CAMPS.iter().all(|q| far(q.x, q.z) > q.r as f32 + 170.0)
        && LAIRS.iter().all(|q| (x - q.x).hypot(z - q.z) > 62.0)
        && PEAKS.iter().all(|q| far(q.x, q.z) > 260.0)
        && SHRINES.iter().all(|q| far(q.1 as f64, q.2 as f64) > 70.0)
        && crate::wells::GATES.iter().all(|g| far(g.at[0] as f64, g.at[2] as f64) > 90.0)
        && crate::estates::all(b).all(|(_, _, s)| (s.x - x).hypot(s.z - z) > 150.0)
        && all(b, now).all(|t| (t.x - x).hypot(t.z - z) > 700.0)
}
/// What the server knows at this moment.
pub struct Look<'a> {
    pub now: f64,
    pub roll: &'a mut dyn FnMut() -> f64,
    pub players: &'a [[f32; 2]],
    /// Whether whoever has this number lies dead just now.
    pub dead: &'a dyn Fn(u32) -> bool,
    /// Whether the ground is level and dry, with no road near it.
    pub ground: &'a dyn Fn(f32, f32) -> bool,
}
/// They come and put up the first tents.
pub fn found(b: &mut impl Books, slot: usize, x: f32, z: f32, turn: f32, now: f64) -> Option<Tribe> {
    if slot >= SLOTS || b.on(&key(slot, "no")) {
        return None;
    }
    let no = b.add("tribe.no", 1.0);
    for (k, v) in [("no", no), ("x", x.round() as f64), ("z", z.round() as f64), ("r", turn as f64), ("t", now.max(0.001)), ("f", 0.0), ("wait", 0.0)] {
        b.set(&key(slot, k), v);
    }
    read(b, slot, now)
}
/// Once a second. Gives what there is to write in the log.
pub fn rounds(b: &mut impl Books, r: &mut Look) -> Vec<String> {
    let mut told = Vec::new();
    let seen = |l: &[[f32; 2]], x: f32, z: f32| l.iter().any(|p| (p[0] - x).hypot(p[1] - z) < UNSEEN);
    for slot in 0..SLOTS {
        let Some(t) = read(b, slot, r.now) else {
            let wait = b.get(&key(slot, "wait"));
            if wait == 0.0 {
                // a new world has a few quiet days first
                b.set(&key(slot, "wait"), r.now + 0.5 + slot as f64 * 3.0 + (r.roll)() * 2.0);
            } else if r.now >= wait {
                // somebody looks at one place a second, until there is one they like
                let (x, z, turn) = (((r.roll)() as f32 - 0.5) * 7000.0, ((r.roll)() as f32 - 0.5) * 7000.0, (r.roll)() as f32 * TAU);
                if !seen(r.players, x, z) && room(b, x, z, r.now) && (r.ground)(x, z) {
                    if let Some(t) = found(b, slot, x, z, turn, r.now) {
                        told.push(format!("Orcs have put up their tents at {:.0} {:.0}. They call it {}", t.x, t.z, t.name()));
                    }
                }
            }
            continue;
        };
        match t.empty {
            None => {
                if t.folk().all(|i| (r.dead)(t.key(i))) {
                    b.set(&key(slot, "f"), r.now);
                    told.push(format!("{} has been taken. Nobody lives there any more", t.name()));
                }
            }
            Some(e) => {
                if e > ROTTEN && !seen(r.players, t.x, t.z) {
                    b.forget(&format!("tribe.{slot}."));
                    b.set(&key(slot, "wait"), r.now + REST.0 + (r.roll)() * REST.1);
                    told.push(format!("Grass grows where {} was", t.name()));
                }
            }
        }
    }
    told
}

// ---------- whoever drives them out ----------
/// One of them has fallen, and this hero had a part in it.
pub fn beat(h: &mut impl Books, t: Option<&Tribe>) {
    if let Some(t) = t {
        if h.u("warband.by") != t.no {
            h.set("warband.by", t.no as f64);
            h.set("warband.n", 0.0);
        }
        h.add("warband.n", 1.0);
    }
}
/// Whether a hero has driven somebody out and it has not been written down yet.
pub fn owed(h: &impl Books, t: &Tribe) -> bool {
    !t.lives() && h.u("warband.by") == t.no && h.u("warband.n") >= 3
}
/// What they had hidden under the hides.
pub fn plunder(t: &Tribe) -> u32 {
    150 + 55 * t.crew() + if t.days >= CHIEF { 900 } else { 0 }
}
/// It counts, and whoever was there shares what is found.
pub fn thank(h: &mut impl Books, t: &Tribe) {
    h.set("warband.n", 0.0);
    h.add("deed.tribes", 1.0);
    h.add("gold", plunder(t) as f64);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::books::Hero;
    fn dice(from: f64) -> impl FnMut() -> f64 {
        let mut x = from;
        move || { x = (x + 0.618_033_988_7) % 1.0; x }
    }
    #[test]
    fn nobody_shares_a_number_and_everything_has_room() {
        assert!(FIRST >= 498_400 && FIRST + TURNS * SLOTS as u32 * EACH <= 500_000 && GROUP > crate::sieges::GROUP);
        assert!(!crate::sieges::one_of(FIRST));
        for no in 1..60 {
            let t = Tribe { slot: no as usize % SLOTS, no, x: 100.0, z: -40.0, turn: no as f32, days: 30.0, empty: None };
            let l = t.parts();
            assert!(l.iter().filter(|p| p.what == What::Tent).count() >= 4 && l.iter().filter(|p| p.what == What::Stakes).count() == 20);
            assert!(l.iter().all(|p| p.from + p.days <= GROWN && p.gone < ROTTEN && p.holds < p.gone && p.at[0].hypot(p.at[1]) < REACH), "{l:?}");
            // nothing stands in anything else, but for the stakes that stand side by side
            for (i, p) in l.iter().enumerate() {
                for q in l[i + 1..].iter().filter(|q| q.what != What::Stakes || p.what != What::Stakes) {
                    let size = |p: &Part| { let h = p.half().0; if p.what == What::Stakes { h[1] } else { h[0].max(h[1]) } };
                    let d = (p.at[0] - q.at[0]).hypot(p.at[1] - q.at[1]);
                    assert!(d > size(p) + size(q) - 0.2, "{no}: {:?} and {:?} are {d:.1} m from each other", p.what, q.what);
                }
            }
            for i in t.folk() {
                let q = t.home(i);
                let own = l.iter().filter(|p| p.what != What::Stakes).map(|p| { let c = t.at(p.at); (c[0] - q[0]).hypot(c[1] - q[1]) - p.half().0[0].max(p.half().0[1]) }).fold(f32::MAX, f32::min);
                assert!(own > 0.35, "{no}: {i} stands in something, {own:.2}");
                assert!(crate::data::TYPES.iter().any(|k| k.id == Tribe::kind(i).0));
            }
            assert_eq!((t.crew(), t.folk().count()), (13, 14));
        }
        let young = Tribe { slot: 0, no: 1, x: 0.0, z: 0.0, turn: 0.0, days: 0.2, empty: None };
        assert_eq!((young.folk().next(), young.crew()), (Some(1), 4));
    }
    #[test]
    fn they_come_grow_fall_and_rot() {
        let mut b = Hero::default();
        let mut roll = dice(0.31);
        let mut now = 1.0;
        let mut told = Vec::new();
        let mut run = |b: &mut Hero, now: &mut f64, days: f64, players: &[[f32; 2]], dead: &dyn Fn(u32) -> bool, told: &mut Vec<String>| {
            let end = *now + days;
            while *now < end {
                b.set("day", now.floor());
                told.extend(rounds(b, &mut Look { now: *now, roll: &mut roll, players, dead, ground: &|_, _| true }));
                *now += 1.0 / 300.0;
            }
        };
        run(&mut b, &mut now, 12.0, &[], &|_| false, &mut told);
        let l: Vec<Tribe> = all(&b, now).collect();
        assert_eq!(l.len(), SLOTS, "{told:?}");
        assert!(l.iter().all(|t| room(&Hero::default(), t.x, t.z, now)));
        assert!(danger(&b, l[0].x + 100.0, l[0].z, now) > 1.0 && danger(&b, 0.0, 0.0, now) == 1.0);
        let t = l[0];
        let q = prey_of(t.key(2), &b).unwrap();
        assert!(q.home == Some([t.x, t.z]) && prey_of(t.key(0), &b).unwrap().boss && prey_of(77, &b).is_none());
        // all but one of them have fallen, and then that one too
        let (k, n) = (t.key(0), t.crew());
        run(&mut b, &mut now, 0.1, &[], &|i| (k + 1..=k + n).contains(&i), &mut told);
        assert!(read(&b, t.slot, now).unwrap().lives());
        run(&mut b, &mut now, 0.1, &[], &|i| (k..=k + n).contains(&i), &mut told);
        let t = read(&b, t.slot, now).unwrap();
        assert!(!t.lives() && all(&b, now).filter(|t| t.lives()).count() == 2);
        let left = |t: &Tribe| t.parts().iter().filter(|p| { let (g, r) = p.now(t); g > 0.0 && r < 1.0 }).count();
        let had = left(&t);
        run(&mut b, &mut now, 10.0, &[], &|_| false, &mut told);
        let later = read(&b, t.slot, now).unwrap();
        assert!((1..had).contains(&left(&later)), "{} of {had}", left(&later));
        assert_eq!(later.days, t.days, "nothing more is built");
        // it stays as long as somebody stands there and looks
        run(&mut b, &mut now, 14.0, &[[t.x + 50.0, t.z]], &|_| false, &mut told);
        assert_eq!(read(&b, t.slot, now).map(|q| (q.no, left(&q))), Some((t.no, 0)));
        run(&mut b, &mut now, 0.1, &[], &|_| false, &mut told);
        assert!(read(&b, t.slot, now).is_none());
        run(&mut b, &mut now, 20.0, &[], &|_| false, &mut told);
        assert!(read(&b, t.slot, now).is_some_and(|q| q.no > t.no), "others come: {told:?}");
    }
    #[test]
    fn whoever_drove_them_out_is_paid_once() {
        let mut b = Hero::default();
        let t = found(&mut b, 1, 900.0, 900.0, 0.0, 2.0).unwrap();
        assert!(found(&mut b, 1, 0.0, 0.0, 0.0, 2.0).is_none());
        let mut h = Hero::default();
        (0..3).for_each(|_| beat(&mut h, Some(&t)));
        assert!(!owed(&h, &t));
        b.set("tribe.1.f", 9.0);
        let t = read(&b, 1, 10.0).unwrap();
        assert!(owed(&h, &t) && !owed(&Hero::default(), &t));
        thank(&mut h, &t);
        assert!(!owed(&h, &t) && h.u("deed.tribes") == 1 && h.u("gold") == plunder(&t));
    }
}
