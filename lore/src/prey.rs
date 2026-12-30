//! Who a monster is, by its number, and what it is worth.

use crate::books::Books;
use crate::kinds::*;
use crate::lands::{CAMPS, PEAKS};
use crate::tables::*;

/// Numbers of groups: lone monsters have that of their lair, then come camps, then the floors of dungeons.
pub const CAMP: u32 = 100_000;
pub const FLOOR: u32 = 200_000;
/// These go about by themselves, and are their own group each: animals, dragons, people, adventurers.
pub const HERD: u32 = 400_000;
pub const WYRM: u32 = 410_000;
pub const SOUL: u32 = 420_000;
pub const RIVAL: u32 = 440_000;
/// Numbers of monsters: lairs again, those below ground, and whatever was called up while one played.
pub const BELOW: u32 = 300_000;
pub const EACH: u32 = 128;
pub const BROOD: u32 = 1 << 31;
/// An uncarved body holds its lair for fifteen minutes.
pub const CARVING: f32 = 15. * 60.;
/// Seconds before a dragon is back on its mountain, and before Vesper has stopped sulking.
pub const ABSENT: f32 = 2400.0;
pub const SULKING: f32 = 1200.0;

/// What there is on a floor below ground.
pub struct Below {
    /// Ore by kind, and how many of each.
    pub nodes: Vec<(&'static str, u32)>,
    pub coffers: u32,
    pub mobs: Vec<&'static str>,
}
pub static BELOWS: std::sync::LazyLock<Vec<Below>> = std::sync::LazyLock::new(|| {
    DUNGEONS.iter().flat_map(|d| d.floors.iter().enumerate().map(|(i,f)| {
        let nodes = f.ore.iter().enumerate().map(|(j,&kind)| (kind, 5 + ((i+j*3)%5) as u32)).collect();
        let mobs = (0..24+i%9).map(|j| f.mobs[(j+i)%f.mobs.len()]).collect();
        Below { nodes, coffers: 3, mobs }
    })).collect()
});
/// Which dungeon and which floor of it one of all floors is.
pub fn floor(n: usize) -> Option<(usize, usize)> {
    let mut n = n;
    for (d, q) in DUNGEONS.iter().enumerate() {
        if n < q.floors.len() {
            return Some((d, n));
        }
        n -= q.floors.len();
    }
    None
}
pub fn number(d: usize, f: usize) -> usize {
    DUNGEONS[..d].iter().map(|d| d.floors.len()).sum::<usize>() + f
}
/// Which group a lair belongs to: a camp stands together.
pub fn group_of(i: usize) -> u32 {
    let l = &LAIRS[i];
    if l.camp.is_empty() { i as u32 } else { CAMP + CAMPS.iter().position(|c| c.id == l.camp).unwrap_or(0) as u32 }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Sort {
    Monster(&'static str),
    Animal,
    Dragon(usize),
}
/// Somebody who can be beaten.
#[derive(Clone, Debug)]
pub struct Prey {
    pub sort: Sort,
    pub max: f32,
    pub xp: u32,
    pub gold: u32,
    pub yields: Vec<(&'static str, u32, u32)>,
    pub boss: bool,
    /// The camp that falls with this one.
    pub camp: &'static str,
    /// The dungeon and the floor whose stairs open when this one is dead.
    pub floor: Option<(usize, usize)>,
    /// Seconds before another takes its place.
    pub back: f32,
    /// Where it lives, if it cannot be anywhere else.
    pub home: Option<[f32; 2]>,
}
pub(crate) fn monster(id: &str, tier: i32) -> Prey {
    let (k, t) = (kind(id), tier.clamp(0, 3) as f32);
    Prey { sort: Sort::Monster(k.id), max: (k.max * (1.0 + t * 0.5)).round(), xp: (k.xp as f32 * (1.0 + t * 0.65)).round() as u32, gold: (k.gold as f32 * (1.0 + t * 0.6)).round() as u32, yields: k.yields.to_vec(), boss: k.boss, camp: "", floor: None, back: CARVING, home: None }
}
/// Who has this number. What was called up while somebody played says itself what it is, and is believed as long as it
/// is nobody important.
pub fn prey(key: u32, kind_: u8, tier: u8) -> Option<Prey> {
    if key & BROOD != 0 {
        let k = TYPES.get(kind_ as usize).filter(|k| !k.boss)?;
        // only whoever is hunted at night sees the whole worth of it
        return Some(Prey { back: 7200.0, ..monster(k.id, tier.min(2) as i32) });
    }
    Some(match key {
        1..CAMP => {
            let l = LAIRS.get(key as usize - 1)?;
            Prey { camp: if l.boss { l.camp } else { "" }, back: CARVING, home: Some([l.x, l.z]), ..monster(l.kind, l.tier) }
        }
        BELOW..HERD => {
            let (n, k) = (((key - BELOW) / EACH) as usize, ((key - BELOW) % EACH) as usize);
            let (d, f) = floor(n)?;
            let mobs = &BELOWS[n].mobs;
            let last = k == mobs.len();
            let fl = &DUNGEONS[d].floors[f];
            Prey { floor: last.then_some((d, f)), back: CARVING, ..monster(if last { fl.boss } else { mobs.get(k)? }, if last { 0 } else { fl.k }) }
        }
        HERD..WYRM => {
            let h = HERDS.get((key - HERD) as usize)?;
            let b = BREEDS.iter().find(|b| b.name.eq_ignore_ascii_case(h.0))?;
            Prey { sort: Sort::Animal, max: b.max, xp: b.xp, gold: 0, yields: b.yields.to_vec(), boss: false, camp: "", floor: None, back: CARVING, home: None }
        }
        WYRM..SOUL => {
            let i = (key - WYRM) as usize;
            let w = WYRMS.get(i)?;
            Prey { sort: Sort::Dragon(i), max: w.max, xp: (w.max / 9.0).round() as u32, gold: (w.max / 3.0).round() as u32, yields: if i == 3 { vec![] } else { vec![("dragon", 2, 3), ("scale", 3, 5)] }, boss: true, camp: "", floor: None, back: if i == 3 { SULKING } else { ABSENT }, home: Some([PEAKS[i].x as f32, PEAKS[i].z as f32]) }
        }
        _ => return None,
    })
}

// ---------- quests ----------
pub fn tally(s: &impl Books, key: &str) -> f64 {
    if let Some(o) = key.strip_prefix("ore:") {
        return s.get(&format!("bag.{o}"));
    }
    if key == "tribe" {
        return s.get("deed.tribes");
    }
    if key.starts_with("boss:") {
        return s.get(&format!("deed.{key}"));
    }
    let total = |k: &str| s.get(&format!("total.{k}"));
    match key {
        "d0" | "d1" | "d2" => s.get(&format!("slain.{}", &key[1..])),
        _ if CAMPS.iter().any(|c| c.id == key) => s.get(&format!("camps.{key}")),
        _ => total(key) + match key {
            "orc" => total("orcspear"),
            "goblin" => total("goblinthrower"),
            "bandit" => total("banditarcher"),
            _ => 0.0,
        },
    }
}
/// How far one has come with a quest.
pub fn count(s: &impl Books, id: u32, key: &str, n: u32) -> u32 {
    let base = if key.starts_with("ore:") { 0.0 } else { s.get(&format!("job.{id}")) - 1.0 };
    ((tally(s, key) - base.max(0.0)).max(0.0) as u32).min(n)
}
/// What stands on a note besides the hunt when somebody has seen it with their own eyes: who, by which lair, and which of
/// those who have had that place in the world. Where something is needed that one has to bring, and which settlement it is.
pub const BEHIND: [&str; 5] = ["w", "l", "s", "p", "t"];
/// Experience follows how hard it is, not how well it pays.
pub fn quest_xp(rank: &str, k: f32) -> f32 {
    (XP[step(rank)] * (0.8 + k * 0.5)).round()
}
/// Who is short of something that a note asks for: one of the towns whose shops need it, or a place that cannot go on building
/// without it.
fn short(b: &impl Books, id: &str, roll: &mut dyn FnMut() -> f32) -> Option<usize> {
    use crate::goods::{city, room, shops, uses, wares};
    let l: Vec<usize> = if matches!(id, "log" | "stone") {
        (0..crate::routes::PLACES).filter(|p| crate::sites::busy(b, *p).and_then(|n| crate::sites::works(b, n)).is_some_and(|w| w.lacks() == Some(id))).collect()
    } else {
        (0..crate::routes::VILLAGES).filter(|p| {
            let kinds = || shops(city(*p)).iter().filter(|k| uses(k, id));
            let full: f64 = kinds().map(|k| wares(k).iter().find(|w| w.0 == id).map_or(0.0, |w| w.1 as f64)).sum();
            full > 0.0 && kinds().map(|k| room(b, city(*p), k, id)).sum::<f64>() > full * 0.6
        }).collect()
    };
    l.get(((roll() * l.len() as f32) as usize).min(l.len().max(1) - 1)).copied()
}
/// What somebody has brought for a note goes where it was needed.
pub fn deliver(w: &mut impl Books, place: usize, id: &str, n: f64) {
    use crate::goods::{barn, city, room, shops, uses};
    let mut n = n;
    if place < crate::routes::VILLAGES && !matches!(id, "log" | "stone") {
        for k in shops(city(place)).iter().filter(|k| uses(k, id)) {
            let part = room(w, city(place), k, id).min(n);
            w.add(&format!("stock.{}.{k}.{id}", city(place)), part);
            n -= part;
        }
    } else if place < crate::routes::PLACES {
        w.add(&format!("{}{id}", barn(place)), n);
    }
}
/// How many notes there should be that suit somebody.
const CHOICE: usize = 7;
/// Hangs up new notes on the board until somebody of this level and rank finds something to do. What they are about depends on
/// how things are in the world: nobody asks for iron where there is plenty of it. `shared` is whether others read the board as
/// well, and old notes are taken down.
pub fn fill_board(b: &mut impl Books, level: u32, rank: usize, shared: bool, roll: &mut dyn FnMut() -> f32) {
    if b.u("serial") < 100 {
        b.set("serial", 100.0);
    }
    let suits = |i: usize| HUNTS[i].4 <= level + 2 && step(HUNTS[i].3) + 2 >= rank && (step(HUNTS[i].3) <= rank + 2 || rank >= 5);
    let mut empty = Vec::new();
    loop {
        let last = b.u("serial");
        let have: Vec<usize> = (last.saturating_sub(60).max(100)..last.max(100)).filter_map(|i| (b.u(&format!("bounty.{i}.h")) as usize).checked_sub(1)).filter(|h| *h < HUNTS.len()).collect();
        // everybody finds something to do on the board, but it is not endless
        if have.iter().filter(|h| !shared || suits(**h)).count() >= CHOICE || have.len() >= 40 {
            return;
        }
        let mut l: Vec<usize> = (0..HUNTS.len()).filter(|i| suits(*i) && !have.contains(i) && !empty.contains(i)).collect();
        // whoever may take the very worst ones finds one of them
        let worst = |i: &usize| step(HUNTS[*i].3) >= 6;
        if rank >= 5 && !have.iter().any(worst) && l.iter().any(worst) {
            l.retain(worst);
        }
        if l.is_empty() {
            return;
        }
        let i = l[((roll() * l.len() as f32) as usize).min(l.len() - 1)];
        let h = &HUNTS[i];
        let asked = h.0.strip_prefix("ore:");
        let place = asked.and_then(|id| short(b, id, roll));
        if asked.is_some() && place.is_none() {
            // there is plenty of that everywhere
            empty.push(i);
            continue;
        }
        // nobody asks for orcs to be driven out where there are none, nor before there is more than a tent
        let day = b.get("day");
        let tribe = (h.0 == "tribe").then(|| crate::tribes::all(b, day).filter(|t| t.lives() && t.days >= 1.0).max_by(|p, q| p.days.total_cmp(&q.days)).map(|t| t.no));
        if tribe == Some(None) {
            empty.push(i);
            continue;
        }
        let x = 0.1 + roll() * 0.35 + (level as f32 * 0.02).min(0.5);
        let rich = h.2 > 1 && roll() < 0.25;
        let id = b.add("serial", 1.0) as u32 - 1;
        // notes nobody has wanted for a long time are taken down
        if let Some(old) = id.checked_sub(60).filter(|_| shared) {
            b.forget(&format!("bounty.{old}."));
        }
        let n = if rich { (h.2 as f32 * 1.6).round() } else { h.2 as f32 };
        let gold = match asked {
            // whoever needs something pays well for it, but not so well that one could buy it round the corner instead
            Some(id) => (n * worth(id).max(1) as f32 * 1.6 + 20.0 * h.4 as f32).round() as u32,
            None => pay(h.3, x + if rich { 0.3 } else { 0.0 }),
        };
        b.set(&format!("bounty.{id}.h"), i as f64 + 1.0);
        b.set(&format!("bounty.{id}.n"), n as f64);
        b.set(&format!("bounty.{id}.g"), gold as f64);
        if let Some(p) = place {
            b.set(&format!("bounty.{id}.p"), p as f64 + 1.0);
        }
        if let Some(Some(no)) = tribe {
            b.set(&format!("bounty.{id}.t"), no as f64);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::books::Hero;
    #[test]
    fn everybody_has_a_number() {
        assert!((LAIRS.len() as u32) < CAMP && CAMP + (CAMPS.len() as u32) < FLOOR);
        assert!(FLOOR + (BELOWS.len() as u32) < BELOW && BELOW + BELOWS.len() as u32 * EACH < HERD);
        assert!(HERD + (HERDS.len() as u32) < WYRM);
        assert_eq!(BELOWS.len(), DUNGEONS.iter().map(|d| d.floors.len()).sum::<usize>());
        assert!((1..=LAIRS.len() as u32).all(|k| prey(k, 0, 0).is_some()));
        assert!(prey(0, 0, 0).is_none() && prey(LAIRS.len() as u32 + 1, 0, 0).is_none() && prey(SOUL, 0, 0).is_none());
        // what somebody says about a monster is only believed when nothing else is known, and never about the great ones
        assert_eq!(prey(WYRM + 4, 0, 0).unwrap().max, 210000.0);
        let boss = TYPES.iter().position(|k| k.boss).unwrap() as u8;
        assert!(prey(BROOD | 5, boss, 0).is_none() && prey(BROOD | 5, 0, 0).is_some());
        let last = BELOW + BELOWS[0].mobs.len() as u32;
        assert_eq!(prey(last, 0, 0).unwrap().floor, Some((0, 0)));
        assert!(prey(last + 1, 0, 0).is_none());
    }
    #[test]
    fn the_board_is_filled() {
        let mut h = Hero::default();
        let mut x = 0.0f32;
        let mut roll = || { x = (x + 0.37) % 1.0; x };
        fill_board(&mut h, 3, 0, true, &mut roll);
        let n = h.u("serial");
        assert!(n >= 104, "{n}");
        fill_board(&mut h, 3, 0, true, &mut roll);
        assert_eq!(h.u("serial"), n);
        for i in 100..n {
            let r = HUNTS[h.u(&format!("bounty.{i}.h")) as usize - 1].3;
            assert!(h.on(&format!("bounty.{i}.p")) || (PAY[step(r)].0..=PAY[step(r)].1).contains(&h.u(&format!("bounty.{i}.g"))));
        }
    }
    #[test]
    fn nobody_asks_for_orcs_to_be_driven_out_where_there_are_none() {
        let mut x = 0.0f32;
        let mut roll = || { x = (x + 0.37) % 1.0; x };
        let k = HUNTS.iter().position(|h| h.0 == "tribe").unwrap() as u32 + 1;
        let mut b = Hero::default();
        b.set("day", 9.0);
        let mut asked = |b: &mut Hero| {
            let mut l = Vec::new();
            for _ in 0..30 {
                fill_board(b, 15, 2, false, &mut roll);
                for i in 100..b.u("serial") {
                    if b.u(&format!("bounty.{i}.h")) == k {
                        l.push(b.u(&format!("bounty.{i}.t")));
                    }
                    b.forget(&format!("bounty.{i}."));
                }
            }
            l
        };
        assert!(asked(&mut b).is_empty());
        crate::tribes::found(&mut b, 1, 900.0, 900.0, 0.0, 8.9).unwrap();
        assert!(asked(&mut b).is_empty(), "there is only a tent yet");
        b.set("day", 12.0);
        let l = asked(&mut b);
        assert!(!l.is_empty() && l.iter().all(|t| *t == 1), "{l:?}");
        b.set("tribe.1.f", 11.5);
        assert!(asked(&mut b).is_empty(), "they are gone already");
    }
    #[test]
    fn what_hangs_on_the_board_is_so_in_the_world() {
        use crate::goods::{city, shops, uses, wares};
        let mut x = 0.0f32;
        let mut roll = || { x = (x + 0.37) % 1.0; x };
        // where the shops are full nobody asks for anything
        let mut full = Hero::default();
        for p in 0..crate::routes::VILLAGES {
            for k in shops(city(p)) {
                for (id, n) in wares(k) {
                    full.set(&format!("stock.{}.{k}.{id}", city(p)), *n as f64 * 3.0);
                }
            }
        }
        let mut empty = Hero::default();
        for b in [&mut full, &mut empty] {
            for _ in 0..12 {
                fill_board(b, 12, 1, false, &mut roll);
                // somebody has taken them all, and new ones are hung up
                let last = b.u("serial");
                for i in 100..last {
                    let h = b.u(&format!("bounty.{i}.h"));
                    b.add("seen", (h > 0 && HUNTS[h as usize - 1].0.starts_with("ore:")) as u32 as f64);
                    let p = b.u(&format!("bounty.{i}.p"));
                    if h > 0 && HUNTS[h as usize - 1].0.starts_with("ore:") {
                        let id = &HUNTS[h as usize - 1].0[4..];
                        assert!(p > 0 && shops(city(p as usize - 1)).iter().any(|k| uses(k, id)), "nobody there needs {id}");
                        let gold = b.get(&format!("bounty.{i}.g"));
                        assert!(gold < 1500.0, "{gold} for {id}");
                    }
                    b.forget(&format!("bounty.{i}."));
                }
            }
        }
        assert_eq!(full.u("seen"), 0);
        assert!(empty.u("seen") > 3);
        // and whoever may take the worst of all finds one, while nobody else is asked
        for rank in 0..7usize {
            let mut b = Hero::default();
            fill_board(&mut b, 45, rank, true, &mut roll);
            let worst = (100..b.u("serial")).filter(|i| step(HUNTS[b.u(&format!("bounty.{i}.h")) as usize - 1].3) >= 6).count();
            assert_eq!(worst > 0, rank >= 5, "{worst} for rank {rank}");
        }
        deliver(&mut empty, 0, "iron", 6.0);
        let there: f64 = shops("empire").iter().map(|k| empty.get(&format!("stock.empire.{k}.iron"))).sum();
        assert_eq!(there, 6.0);
        deliver(&mut empty, 12, "log", 9.0);
        assert_eq!(empty.get(&format!("{}log", crate::goods::barn(12))), 9.0);
    }
    #[test]
    fn every_hunt_can_be_counted() {
        for h in &HUNTS {
            let k = h.0;
            let floor = |s: &str| s.split_once('.').is_some_and(|(d, f)| DUNGEONS.iter().any(|q| q.id == d && f.parse::<usize>().is_ok_and(|f| f < q.floors.len())));
            assert!(TYPES.iter().any(|t| t.id == k) || CAMPS.iter().any(|c| c.id == k) || k.strip_prefix("boss:").is_some_and(floor) || k.strip_prefix("ore:").is_some_and(|o| worth(o) > 0) || matches!(k, "d0" | "d1" | "d2" | "tribe"), "{k}");
        }
    }
}
