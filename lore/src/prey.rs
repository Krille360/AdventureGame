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
pub const EACH: u32 = 1000;
pub const BROOD: u32 = 1 << 31;
/// An uncarved body holds its lair for fifteen minutes.
pub const CARVING: f32 = 15. * 60.;
/// Seconds before a dragon is back on its mountain, and before Vesper has stopped sulking.
pub const ABSENT: f32 = 2400.0;
pub const SULKING: f32 = 1200.0;

/// What there is on a floor below ground.
pub struct Below {
    /// Ore by kind, and how many of each.
    pub nodes: &'static [(&'static str, u32)],
    pub coffers: u32,
    pub mobs: &'static [&'static str],
}
/// The same as in `assets/depths.bin`: a test in the game sees to that.
pub static BELOWS: [Below; 12] = [
    Below { nodes: &[("coal", 6), ("copper", 6)], coffers: 2, mobs: &["slime", "slime", "slime", "slime", "slime", "slime", "slime", "slime", "slime", "slime", "slime", "slime", "slime", "slime", "slime"] },
    Below { nodes: &[("coal", 3), ("copper", 4), ("iron", 7)], coffers: 2, mobs: &["goblin", "goblin", "spider", "spider", "spider", "spider", "goblin", "spider", "spider", "spider", "spider", "goblinthrower", "goblinthrower", "goblin", "spider", "goblin", "spider", "spider"] },
    Below { nodes: &[("gem", 2), ("iron", 6), ("silver", 4)], coffers: 2, mobs: &["spider", "crystal", "crystal", "crystal", "spider", "spider", "spider", "crystal", "spider", "spider", "crystal", "spider", "crystal"] },
    Below { nodes: &[("iron", 7), ("silver", 4)], coffers: 2, mobs: &["skeleton", "skeleton", "skeleton", "skeleton", "skeleton", "skeleton", "skeleton", "skeletonarcher", "skeletonarcher", "skeletonarcher", "skeleton", "skeleton", "skeleton", "skeleton", "skeletonarcher", "skeletonarcher", "skeleton", "skeleton"] },
    Below { nodes: &[("gem", 2), ("silver", 9)], coffers: 2, mobs: &["skeletonarcher", "skeletonarcher", "wraith", "skeletonarcher", "skeleton", "skeleton", "wraith", "skeleton", "skeleton", "skeleton", "skeleton", "skeleton", "skeletonarcher", "skeletonarcher", "skeleton", "skeleton", "skeleton", "skeleton", "skeleton", "wraith", "skeletonarcher"] },
    Below { nodes: &[("gem", 3), ("mythril", 3), ("silver", 6)], coffers: 2, mobs: &["skeleton", "wraith", "skeleton", "wraith", "skeleton", "skeleton", "skeleton", "wraith", "skeleton", "skeleton", "wraith", "wraith", "wraith", "wraith", "wraith", "wraith", "wraith", "skeleton"] },
    Below { nodes: &[("gem", 4), ("mythril", 9)], coffers: 2, mobs: &["wraith", "wraith", "skeleton", "demon", "skeleton", "skeleton", "wraith", "demon", "demon", "wraith", "wraith", "wraith", "skeleton", "skeleton", "wraith", "wraith", "skeleton", "skeleton", "skeleton", "wraith"] },
    Below { nodes: &[("gem", 3), ("mythril", 5), ("silver", 4)], coffers: 2, mobs: &["spider", "crystal", "crystal", "spider", "spider", "spider", "spider", "crystal", "spider", "crystal", "spider", "spider", "spider", "crystal", "crystal", "spider", "crystal"] },
    Below { nodes: &[("gem", 3), ("mythril", 10)], coffers: 2, mobs: &["minotaur", "skeletonarcher", "skeletonarcher", "skeletonarcher", "minotaur", "minotaur", "skeletonarcher", "minotaur", "skeletonarcher", "skeletonarcher", "skeletonarcher", "minotaur", "minotaur", "minotaur"] },
    Below { nodes: &[("adamant", 5), ("gem", 4), ("mythril", 6)], coffers: 2, mobs: &["crystal", "demon", "crystal", "crystal", "crystal", "crystal", "demon", "demon", "demon", "demon", "crystal", "crystal"] },
    Below { nodes: &[("adamant", 9), ("orichalcum", 2)], coffers: 2, mobs: &["demon", "wraith", "demon", "demon", "demon", "wraith", "wraith", "demon", "demon", "wraith", "demon", "demon", "wraith", "demon", "demon", "demon"] },
    Below { nodes: &[("adamant", 5), ("gem", 5), ("orichalcum", 8)], coffers: 2, mobs: &["demon", "demon", "minotaur", "demon", "demon", "minotaur", "demon", "demon", "demon", "minotaur", "demon", "demon", "minotaur", "demon", "demon", "demon"] },
];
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
fn monster(id: &str, tier: i32) -> Prey {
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
            let mobs = BELOWS[n].mobs;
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
/// What is counted from the first day, and not from when one took the note.
const LASTING: [&str; 5] = ["gates", "chests", "animals", "arena", "rulers"];

pub fn tally(s: &impl Books, key: &str) -> f64 {
    if let Some(o) = key.strip_prefix("ore:") {
        return s.get(&format!("bag.{o}"));
    }
    if key.starts_with("boss:") {
        return s.get(&format!("deed.{key}"));
    }
    let total = |k: &str| s.get(&format!("total.{k}"));
    match key {
        "gates" => s.list("found.").len() as f64,
        "chests" => s.list("chest.").len() as f64,
        "animals" => s.list("sketch.").len() as f64,
        "eaten" | "arena" => s.get(key),
        "rulers" => ["elf", "beast", "human"].iter().filter(|r| s.on(&format!("met.{r}"))).count() as f64,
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
    let base = if LASTING.contains(&key) || key.starts_with("ore:") { 0.0 } else { s.get(&format!("job.{id}")) - 1.0 };
    ((tally(s, key) - base.max(0.0)).max(0.0) as u32).min(n)
}
/// Experience follows how hard it is, not how well it pays.
pub fn quest_xp(rank: &str, k: f32) -> f32 {
    (XP[step(rank)] * (0.8 + k * 0.5)).round()
}
/// Hangs up new notes on the board until somebody of this level and rank finds something to do. `most` is how many
/// notes there is room for, and `long` whether old ones are taken down.
pub fn fill_board(b: &mut impl Books, level: u32, rank: usize, shared: bool, roll: &mut dyn FnMut() -> f32) {
    if b.u("serial") < 100 {
        b.set("serial", 100.0);
    }
    loop {
        let last = b.u("serial");
        let have: Vec<usize> = (last.saturating_sub(60).max(100)..last.max(100)).filter_map(|i| (b.u(&format!("bounty.{i}.h")) as usize).checked_sub(1)).filter(|h| *h < HUNTS.len()).collect();
        // everybody finds something to do on the board, but it is not endless
        let fits = |h: &&usize| !shared || HUNTS[**h].4 <= level + 2 && step(HUNTS[**h].3) + 2 >= rank;
        if have.iter().filter(fits).count() >= 5 || have.len() >= 40 {
            return;
        }
        let l: Vec<usize> = (0..HUNTS.len()).filter(|i| HUNTS[*i].4 <= level + 2 && step(HUNTS[*i].3) + 2 >= rank && !have.contains(i)).collect();
        if l.is_empty() {
            return;
        }
        let i = l[((roll() * l.len() as f32) as usize).min(l.len() - 1)];
        let h = &HUNTS[i];
        let x = 0.1 + roll() * 0.35 + (level as f32 * 0.02).min(0.5);
        let rich = roll() < 0.25;
        let id = b.add("serial", 1.0) as u32 - 1;
        // notes nobody has wanted for a long time are taken down
        if let Some(old) = id.checked_sub(60).filter(|_| shared) {
            b.forget(&format!("bounty.{old}."));
        }
        b.set(&format!("bounty.{id}.h"), i as f64 + 1.0);
        b.set(&format!("bounty.{id}.n"), if rich { (h.2 as f32 * 1.6).round() } else { h.2 as f32 } as f64);
        b.set(&format!("bounty.{id}.g"), pay(h.3, x + if rich { 0.3 } else { 0.0 }) as f64);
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
            assert!((PAY[step(r)].0..=PAY[step(r)].1).contains(&h.u(&format!("bounty.{i}.g"))));
        }
    }
}
