//! Large attacks on towns. Very seldom, and only where several players are near, a host of monsters comes down one of the
//! roads to a town with a wall and guards. A bell rings first, and the Adventure Guild calls everybody who can fight to the
//! gate. They come in three waves with whoever leads them in the last one, and if nobody stops them they carry off what they
//! find in the shops.
//!
//! All of it is a few numbers in the world's books, and only the server and its own world write them: `siege.p` the town,
//! `siege.q` the place the road comes from, `siege.h` which host, `siege.n` how many, `siege.t` when the bell rang,
//! `siege.i.7` what became of the seventh of them, and `siege.w` how it went, 1 for won and 2 for lost, with `siege.e` for
//! when. `siege.no` is which of them it is, and stays when it is over.

use crate::books::Books;
use crate::prey::{monster, Prey};
use crate::routes::{self, Way, VILLAGES};
use crate::tables::step;

/// All of them are one group, and each has a number of its own that says which siege and which host it belongs to.
pub const GROUP: u32 = 450_000;
pub const FIRST: u32 = 460_000;
const EACH: u32 = 64;
/// So many sieges have numbers of their own before the first ones are used again.
const TURNS: u32 = 120;
/// Seconds in a day of the world.
const DAY: f64 = 1500.0;

/// Those who come: who they are, who goes in front, and how good those have to be who stand in their way.
pub struct Host {
    pub name: &'static str,
    /// What they are called when one counts them.
    pub many: &'static str,
    pub kinds: &'static [&'static str],
    pub leader: &'static str,
    pub rank: &'static str,
    pub level: u32,
    /// What the guard on the wall shouts.
    pub cry: &'static str,
}
pub static HOSTS: [Host; 5] = [
    Host { name: "A goblin horde", many: "goblins", kinds: &["goblin", "goblin", "goblinthrower"], leader: "chief", rank: "D", level: 3, cry: "Goblins on the road! More than I can count, and I can count to forty!" },
    Host { name: "The Redscarf band", many: "bandits", kinds: &["bandit", "banditarcher", "bandit"], leader: "banditking", rank: "C", level: 9, cry: "Red scarves on the road! The whole band of them!" },
    Host { name: "The restless dead", many: "dead", kinds: &["skeleton", "paleguard", "skeletonarcher"], leader: "wraith", rank: "C", level: 14, cry: "The dead are walking! On the road, in broad daylight!" },
    Host { name: "The Bloodtusk warband", many: "orcs", kinds: &["orc", "orc", "orcspear"], leader: "general", rank: "B", level: 20, cry: "War drums! Orcs on the road, in ranks!" },
    Host { name: "The host of the Abyss", many: "abyssal knights", kinds: &["demon", "gravehound", "wraith"], leader: "minotaur", rank: "A", level: 30, cry: "Shut the gate! SHUT THE GATE! Demons on the road!" },
];

/// Seconds from the bell until the first of them set out, and between the waves.
pub const WARNING: f64 = 70.0;
pub const WAVES: u32 = 3;
const APART: f64 = 55.0;
/// How far out on the road they are first seen, and how fast they march.
const OUT: f32 = 165.0;
pub const MARCH: f32 = 2.7;
/// Longer than this nobody besieges a town.
const LONGEST: f64 = 14.0 * 60.0;
/// How long it is remembered how it went, before the books are empty again.
const AFTER: f64 = 150.0;
/// How near the town somebody has to be to count, and how many of those there have to be.
pub const REACH: f32 = 240.0;
pub const CROWD: usize = 2;
/// Seconds until it happens on average, when everything else is as it has to be, and days that pass after one before there can
/// be another.
const SELDOM: f64 = 3.0 * 3600.0;
const REST: f64 = 14.0;
/// Between these hours, as parts of the day from seven in the morning.
const HOURS: std::ops::Range<f64> = 0.02..0.40;

/// What became of one of them: fallen, away with something, or run away with nothing.
pub const FALLEN: f64 = 1.0;
pub const ESCAPED: f64 = 2.0;
pub const ROUTED: f64 = 3.0;
pub fn fate(i: u32) -> String {
    format!("siege.i.{i}")
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// The bell has rung, and nobody is to be seen yet.
    Bell,
    On,
    Won,
    Lost,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Siege {
    pub no: u32,
    pub town: usize,
    pub from: usize,
    pub host: usize,
    pub n: u32,
    /// One bit for each of them: those who have fallen or run away, and those who have got away with something.
    pub beaten: u64,
    pub took: u64,
    /// Seconds since the bell.
    pub secs: f64,
    pub stage: Stage,
}
/// Somebody in such a host.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Raider {
    pub kind: &'static str,
    pub tier: i32,
    pub wave: u32,
    pub leads: bool,
}
impl Siege {
    pub fn read(b: &impl Books, now: f64) -> Option<Siege> {
        let town = (b.u("siege.p") as usize).checked_sub(1).filter(|p| *p < VILLAGES)?;
        let (from, host) = (b.u("siege.q") as usize, (b.u("siege.h") as usize).checked_sub(1).filter(|h| *h < HOSTS.len())?);
        let secs = (now - b.get("siege.t")) * DAY;
        let stage = match b.u("siege.w") { 1 => Stage::Won, 2 => Stage::Lost, _ if secs < WARNING => Stage::Bell, _ => Stage::On };
        let (mut beaten, mut took) = (0, 0);
        for (k, v) in b.list("siege.i.") {
            if let Some(i) = k.parse::<u32>().ok().filter(|i| *i < EACH) {
                *(if v == ESCAPED { &mut took } else { &mut beaten }) |= 1 << i;
            }
        }
        Some(Siege { no: b.u("siege.no"), town, from, host, n: b.u("siege.n").min(EACH), beaten, took, secs, stage })
    }
    /// Whether one of them is still about.
    pub fn stands(&self, i: u32) -> bool {
        i < self.n && (self.beaten | self.took) & 1 << i == 0
    }
    pub fn dead(&self) -> u32 {
        self.beaten.count_ones()
    }
    pub fn loot(&self) -> u32 {
        self.took.count_ones()
    }
    pub fn host(&self) -> &'static Host {
        &HOSTS[self.host]
    }
    pub fn on(&self) -> bool {
        matches!(self.stage, Stage::Bell | Stage::On)
    }
    pub fn key(&self, i: u32) -> u32 {
        FIRST + ((self.no % (TURNS)) * HOSTS.len() as u32 + self.host as u32) * EACH + i
    }
    /// Which of them has this number, if it is one of these.
    pub fn index(&self, key: u32) -> Option<u32> {
        key.checked_sub(self.key(0)).filter(|i| *i < self.n)
    }
    pub fn raider(&self, i: u32) -> Raider {
        raider(self.host, i, self.n)
    }
    /// The road they come by, from the town outwards.
    pub fn road(&self) -> Option<&'static Way> {
        routes::way(self.town, self.from)
    }
    /// The gate they come to.
    pub fn gate(&self) -> [f32; 2] {
        self.road().map_or_else(|| { let m = routes::middle(self.town); [m.0, m.1] }, |w| w.at(0.0))
    }
    /// How long ago one of them has set out, in seconds.
    fn out(&self, i: u32) -> f64 {
        let r = self.raider(i);
        self.secs - WARNING - r.wave as f64 * APART - (i % 8) as f64 * 0.7
    }
    /// Where one of them is on the road if nobody has got in their way, or nothing when they have not set out yet.
    pub fn place(&self, i: u32) -> Option<[f32; 2]> {
        let t = self.out(i);
        let w = self.road().filter(|_| t >= 0.0)?;
        let s = (OUT.min(w.len() - 2.0) - t as f32 * MARCH).max(0.0);
        let (p, d) = (w.at(s), w.dir(s));
        // four beside each other
        let o = ((i % 4) as f32 - 1.5) * 1.7;
        Some([p[0] - d[1] * o, p[1] + d[0] * o])
    }
    /// How many of them are on their way or here by now.
    pub fn come(&self) -> u32 {
        (0..self.n).filter(|i| self.out(*i) >= 0.0).count() as u32
    }
    /// Which wave is the latest, counted from one.
    pub fn wave(&self) -> u32 {
        (0..WAVES).filter(|w| self.secs - WARNING >= *w as f64 * APART).count() as u32
    }
    pub fn gold(&self) -> u32 {
        // a purse from the town on top of what the Guild pays
        crate::tables::pay(self.host().rank, 0.35)
    }
    pub fn xp(&self) -> f32 {
        crate::prey::quest_xp(self.host().rank, 1.0)
    }
    pub fn standing(&self) -> u32 {
        crate::tables::STANDING[step(self.host().rank)]
    }
}
/// Whether a number is that of one of them, in this siege or an earlier one.
pub fn one_of(key: u32) -> bool {
    (FIRST..FIRST + TURNS * HOSTS.len() as u32 * EACH).contains(&key)
}
fn raider(host: usize, i: u32, n: u32) -> Raider {
    let h = &HOSTS[host];
    let leads = i + 1 == n;
    let wave = (i * WAVES / n.max(1)).min(WAVES - 1);
    Raider { kind: if leads { h.leader } else { h.kinds[i as usize % h.kinds.len()] }, tier: if leads { 0 } else { (wave as i32 - 1).max(0) + (i % 7 == 6) as i32 }, wave: if leads { WAVES - 1 } else { wave }, leads }
}
/// Whoever has this number, for the server to know what they are worth. How many came with them does not matter: whoever
/// leads is the only one who is another kind.
pub fn prey_of(key: u32, b: &impl Books) -> Option<Prey> {
    let s = Siege::read(b, 0.0)?;
    let r = s.raider(s.index(key)?);
    Some(Prey { back: 7200.0, ..monster(r.kind, r.tier) })
}

// ---------- whoever stands in their way ----------
/// One of them has fallen, and this hero had a part in it: `horde.n` says how many, of which siege stands in `horde.no`.
pub fn beat(h: &mut impl Books, s: Option<&Siege>, key: u32) {
    if let Some(s) = s.filter(|s| s.index(key).is_some()) {
        if h.u("horde.no") != s.no {
            h.set("horde.no", s.no as f64);
            h.set("horde.n", 0.0);
        }
        h.add("horde.n", 1.0);
    }
}
/// How many of them a hero has had a part in beating.
pub fn part(h: &impl Books, s: &Siege) -> u32 {
    if h.u("horde.no") == s.no { h.u("horde.n") } else { 0 }
}
/// Whether the town still has somebody to thank.
pub fn owed(h: &impl Books, s: &Siege) -> bool {
    s.stage == Stage::Won && part(h, s) > 0 && h.u("horde.paid") != s.no
}
/// Everything the town and the Guild give for it but what one learns from it.
pub fn thank(h: &mut impl Books, s: &Siege) {
    h.set("horde.paid", s.no as f64);
    h.add("horde.won", 1.0);
    h.add("gold", s.gold() as f64);
    if h.on("adventurer") {
        h.add("standing", s.standing() as f64);
        for (r, k) in [(5, "deed.high"), (6, "deed.s")] {
            if step(s.host().rank) >= r {
                h.add(k, 1.0);
            }
        }
    }
}

/// Somebody who plays: where, and how much they have learned.
#[derive(Clone, Copy)]
pub struct Near {
    pub at: [f32; 2],
    pub level: u32,
}
/// What the server knows at this moment.
pub struct Look<'a> {
    pub now: f64,
    pub dt: f64,
    pub roll: &'a mut dyn FnMut() -> f64,
    pub players: &'a [Near],
    /// Whether one of them, by their number, has fallen.
    pub dead: &'a dyn Fn(u32) -> bool,
    /// Whether a town has guards enough to stand up to anybody.
    pub guarded: &'a dyn Fn(usize) -> bool,
    /// Hears of the smaller things.
    pub note: &'a mut dyn FnMut(String),
}
fn around(town: usize, players: &[Near]) -> Vec<Near> {
    let (x, z) = routes::middle(town);
    players.iter().filter(|p| (p.at[0] - x).hypot(p.at[1] - z) < REACH).copied().collect()
}
/// A host sets out for a town. Whoever runs a server can ask for it, and it is not asked whether anybody is there.
pub fn begin(b: &mut impl Books, town: usize, level: u32, heads: usize, now: f64, roll: &mut dyn FnMut() -> f64) -> Option<Siege> {
    if town >= VILLAGES || b.on("siege.p") {
        return None;
    }
    // from a neighbour whose road is long enough to be seen coming
    let mut l: Vec<(f32, usize)> = (0..routes::PLACES).filter_map(|q| routes::way(town, q).map(|w| (w.len(), q))).filter(|w| w.0 > 60.0).collect();
    l.sort_by(|a, b| a.0.total_cmp(&b.0));
    l.truncate(6);
    let from = l.get((roll() * l.len() as f64) as usize)?.1;
    let could: Vec<usize> = (0..HOSTS.len()).filter(|h| HOSTS[*h].level <= level.max(HOSTS[0].level)).collect();
    // mostly the worst there can be, and now and then the one before
    let host = could[could.len() - 1 - ((roll() < 0.3) as usize).min(could.len() - 1)];
    let n = (12 + heads.max(1) * 5).min(42);
    b.add("siege.no", 1.0);
    for (k, v) in [("p", town as f64 + 1.0), ("q", from as f64), ("h", host as f64 + 1.0), ("n", n as f64), ("t", now), ("l", 0.0), ("w", 0.0), ("e", 0.0), ("a", now)] {
        b.set(&format!("siege.{k}"), v);
    }
    Siege::read(b, now)
}
/// Once a second. Gives what there is to write in the log.
pub fn rounds(b: &mut impl Books, r: &mut Look) -> Vec<String> {
    let Some(s) = Siege::read(b, r.now) else {
        if !HOURS.contains(&r.now.fract()) || r.now < b.get("siege.last") + REST {
            return Vec::new();
        }
        for town in 0..VILLAGES {
            let near = around(town, r.players);
            if near.len() < CROWD || !(r.guarded)(town) || (r.roll)() > r.dt / SELDOM {
                continue;
            }
            let level = near.iter().map(|p| p.level).sum::<u32>() / near.len() as u32;
            // beginners have enough to do as it is
            if level < HOSTS[0].level {
                continue;
            }
            if let Some(s) = begin(b, town, level, near.len(), r.now, r.roll) {
                return vec![format!("{} sets out for {}, {} of them, by the road from {}", s.host().name, routes::name(town), s.n, routes::name(s.from))];
            }
        }
        return Vec::new();
    };
    if !s.on() {
        if (r.now - b.get("siege.e")) * DAY > AFTER {
            let (no, last) = (b.get("siege.no"), b.get("siege.e"));
            b.forget("siege.");
            b.set("siege.no", no);
            b.set("siege.last", last);
        }
        return Vec::new();
    }
    let mut told = Vec::new();
    for i in (0..s.n).filter(|i| s.stands(*i)) {
        if (r.dead)(s.key(i)) {
            b.set(&fate(i), FALLEN);
        }
    }
    let near = around(s.town, r.players);
    if !near.is_empty() {
        b.set("siege.a", r.now);
    } else if s.stage == Stage::On && (r.now - b.get("siege.a")) * DAY > 30.0 {
        // nobody is there to see it: the guards do what they can, and some get past them
        for i in (0..s.n).filter(|i| s.stands(*i) && s.place(*i).is_some()) {
            let roll = (r.roll)();
            if roll < r.dt / 25.0 {
                b.set(&fate(i), FALLEN);
            } else if roll > 1.0 - r.dt / 60.0 {
                b.set(&fate(i), ESCAPED);
            }
        }
    }
    let Some(s) = Siege::read(b, r.now) else { return Vec::new() };
    // whatever has been carried off is missing in the shops
    let (dead, loot) = (s.dead(), s.loot());
    for _ in b.u("siege.l")..loot {
        if let Some(t) = plunder(b, s.town, r.roll) {
            (r.note)(t);
        }
    }
    if loot != b.u("siege.l") {
        b.set("siege.l", loot as f64);
    }
    let over = if dead + loot >= s.n { Some(loot * 3 < s.n) } else if s.secs > LONGEST { Some(false) } else { None };
    if let Some(won) = over {
        b.set("siege.w", if won { 1.0 } else { 2.0 });
        b.set("siege.e", r.now);
        told.push(format!("{} {}: {dead} of {} have fallen, and {loot} got away with something", routes::name(s.town), if won { "holds" } else { "has been plundered" }, s.n));
    }
    told
}
/// Somebody carries off a sack of whatever a shop has most of.
fn plunder(b: &mut impl Books, town: usize, roll: &mut dyn FnMut() -> f64) -> Option<String> {
    let city = crate::goods::city(town);
    let shops = crate::goods::shops(city);
    let k = shops.get((roll() * shops.len() as f64) as usize)?;
    let (id, n) = crate::goods::wares(k).iter().map(|w| (w.0, b.get(&format!("stock.{city}.{k}.{}", w.0)))).max_by(|a, b| a.1.total_cmp(&b.1)).filter(|w| w.1 >= 1.0)?;
    let took = (n * 0.4).ceil();
    b.add(&format!("stock.{city}.{k}.{id}"), -took);
    Some(format!("{took} {id} gone from the {k} in {}", routes::name(town)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::books::Hero;

    #[test]
    fn everybody_in_a_host_is_somebody() {
        for (h, host) in HOSTS.iter().enumerate() {
            for n in [17, 22, 42] {
                let l: Vec<Raider> = (0..n).map(|i| raider(h, i, n)).collect();
                assert!(l.iter().all(|r| crate::data::TYPES.iter().any(|k| k.id == r.kind)), "{}", host.name);
                assert_eq!(l.iter().filter(|r| r.leads).count(), 1);
                assert!((0..WAVES).all(|w| l.iter().filter(|r| r.wave == w).count() >= 4) && l[n as usize - 1].wave == WAVES - 1);
            }
        }
        // no number is anybody else's
        assert!(FIRST > GROUP && FIRST + TURNS * HOSTS.len() as u32 * EACH <= 500_000);
        assert!(HOSTS.windows(2).all(|w| w[0].level < w[1].level));
    }
    #[test]
    fn every_town_can_be_reached_by_a_road() {
        let mut x = 0.13f64;
        let mut roll = || { x = (x + 0.37) % 1.0; x };
        for town in 0..VILLAGES {
            let mut b = Hero::default();
            let s = begin(&mut b, town, 20, 3, 5.0, &mut roll).unwrap_or_else(|| panic!("nobody comes to {}", routes::name(town)));
            assert!(begin(&mut b, town, 20, 3, 5.0, &mut roll).is_none(), "one at a time");
            assert_eq!((s.stage, s.no, s.n), (Stage::Bell, 1, 27));
            assert!((0..s.n).all(|i| s.place(i).is_none()));
            let at = |secs: f64| Siege::read(&b, 5.0 + secs / DAY).unwrap();
            let (g, far) = (s.gate(), |p: [f32; 2], q: [f32; 2]| (p[0] - q[0]).hypot(p[1] - q[1]));
            let first = at(WARNING + 6.0);
            assert_eq!(first.wave(), 1);
            assert!(first.place(0).is_some() && first.place(s.n - 1).is_none());
            assert!(far(first.place(0).unwrap(), g) > 45.0, "{}: they come from afar", routes::name(town));
            let last = at(WARNING + 2.0 * APART + 80.0);
            assert_eq!((last.wave(), last.come()), (3, s.n));
            assert!((0..s.n).all(|i| far(last.place(i).unwrap(), g) < 25.0), "{}: all of them are at the gate", routes::name(town));
        }
    }
    #[test]
    fn it_happens_only_where_there_is_somebody_to_help_and_very_seldom() {
        let mut x = 0.13f64;
        let mut roll = || { x = (x + 0.618_033_988_7) % 1.0; x };
        let mut b = Hero::default();
        let here = |n: usize| vec![Near { at: [0.0, 20.0], level: 9 }; n];
        let mut run = |b: &mut Hero, players: &[Near], guards: bool, from: f64, days: f64| {
            let mut n = 0;
            let mut now = from;
            while now < from + days {
                n += rounds(b, &mut Look { now, dt: 1.0, roll: &mut roll, players, dead: &|_| true, guarded: &|_| guards, note: &mut |_| () }).iter().filter(|t| t.contains("sets out")).count();
                now += 1.0 / DAY;
            }
            n
        };
        assert_eq!(run(&mut b, &here(1), true, 0.0, 60.0), 0, "somebody alone is left in peace");
        assert_eq!(run(&mut b, &[Near { at: [0.0, 20.0], level: 2 }; 6], true, 0.0, 200.0), 0, "and so are beginners");
        assert_eq!(run(&mut b, &[Near { at: [600.0, 0.0], level: 9 }; 5], true, 60.0, 60.0), 0, "and so is a town with nobody near");
        assert_eq!(run(&mut b, &here(3), false, 0.0, 200.0), 0, "and one where the last guard has fallen");
        let n = run(&mut b, &here(3), true, 200.0, 400.0);
        assert!((2..26).contains(&n), "{n} in 400 days");
    }
    #[test]
    fn a_town_holds_or_is_plundered() {
        let mut x = 0.13f64;
        let mut roll = || { x = (x + 0.37) % 1.0; x };
        let start = |b: &mut Hero, roll: &mut dyn FnMut() -> f64| {
            for k in crate::goods::shops(crate::goods::city(0)) {
                crate::goods::wares(k).iter().for_each(|w| b.set(&format!("stock.empire.{k}.{}", w.0), 10.0));
            }
            begin(b, 0, 9, 2, 1.0, roll).unwrap()
        };
        let players = [Near { at: [0.0, 100.0], level: 9 }; 2];
        let all = |b: &Hero| crate::goods::shops("empire").iter().map(|k| crate::goods::wares(k).iter().map(|w| b.get(&format!("stock.empire.{k}.{}", w.0))).sum::<f64>()).sum::<f64>();
        // everybody falls
        let mut b = Hero::default();
        let s = start(&mut b, &mut roll);
        let had = all(&b);
        let look = |b: &mut Hero, secs: f64, dead: u32, roll: &mut dyn FnMut() -> f64| rounds(b, &mut Look { now: 1.0 + secs / DAY, dt: 1.0, roll, players: &players, dead: &|k| k < s.key(dead), guarded: &|_| true, note: &mut |_| () });
        look(&mut b, 200.0, 7, &mut roll);
        assert_eq!(Siege::read(&b, 1.0 + 200.0 / DAY).map(|s| (s.stage, s.dead())), Some((Stage::On, 7)));
        assert!(prey_of(s.key(3), &b).is_some() && prey_of(s.key(s.n), &b).is_none() && prey_of(s.key(s.n - 1), &b).unwrap().boss);
        look(&mut b, 260.0, s.n, &mut roll);
        assert_eq!((Siege::read(&b, 1.2).unwrap().stage, all(&b)), (Stage::Won, had));
        // and after a while nothing is left of it but that it has been
        look(&mut b, 260.0 + AFTER + 2.0, s.n, &mut roll);
        assert!(Siege::read(&b, 1.4).is_none() && b.u("siege.no") == 1 && b.on("siege.last"));
        // half of them get away with something
        let mut b = Hero::default();
        let s = start(&mut b, &mut roll);
        (0..9).for_each(|i| b.set(&fate(s.n - 1 - i), ESCAPED));
        look(&mut b, 300.0, s.n - 9, &mut roll);
        assert_eq!(Siege::read(&b, 1.3).unwrap().stage, Stage::Lost);
        assert!(all(&b) < had - 9.0);
        // with nobody there it comes to an end all the same
        let mut b = Hero::default();
        start(&mut b, &mut roll);
        for t in 0..(LONGEST as usize + 5) {
            rounds(&mut b, &mut Look { now: 1.0 + t as f64 / DAY, dt: 1.0, roll: &mut roll, players: &[], dead: &|_| false, guarded: &|_| true, note: &mut |_| () });
        }
        assert!(Siege::read(&b, 1.0 + LONGEST / DAY).is_none_or(|s| !s.on()));
    }
}
