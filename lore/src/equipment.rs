//! Shared daily production, quality, mitigation and monster rewards.
use crate::{
    arms,
    data::DR,
    growth::{cls, dons, gear},
    kinds::{cloth_price, kind, GARMENTS},
    tables::{step, LADDER},
    Books,
};

/// Practice is earned at the anvil. Fighting with a hammer trains combat separately.
pub fn practice(t: usize, slot: char) -> f32 {
    (8. + t as f32 * 3.) * if slot == 'w' { 1. } else { 0.65 }
}
pub fn tier(t: usize) -> &'static str {
    LADDER[(arms::tier(t) / 2).min(6)]
}
pub fn skill(city: &str, weapon: bool) -> usize {
    let (smith, tailor) = match city {
        "dwarf" => (6, 2),
        "elf" => (3, 6),
        "empire" => (5, 5),
        "beast" => (4, 3),
        "wintermere" => (5, 2),
        "lunareth" => (2, 5),
        "goosegate" => (2, 3),
        "barley-cross" => (3, 2),
        "whitby-hollow" => (4, 4),
        _ => (3, 4),
    };
    if weapon {
        smith
    } else {
        tailor
    }
}
fn roll(city: &str, id: &str, day: u32) -> u32 {
    let mut h = city
        .bytes()
        .chain(id.bytes())
        .fold(day, |h, c| h.wrapping_mul(16777619) ^ c as u32);
    h = (h ^ (h >> 16)).wrapping_mul(0x7feb352d);
    h = (h ^ (h >> 15)).wrapping_mul(0x846ca68b);
    h ^ (h >> 16)
}
/// How much of what they could make the smiths of a town have on the rack today, out of a hundred: as much as they had iron
/// and coal for (`crate::goods::forge`). Everybody has the plainest things.
pub fn supply(b: &impl Books, city: &str) -> u32 {
    match b.u(&format!("store.{city}.smithy.rack")) { 0 => 100, n => n.min(100) }
}
pub fn stocks(b: &impl Books, city: &str, day: u32, slot: char, t: usize) -> bool {
    if t >= DR.len() {
        return false;
    }
    let cap = skill(city, slot == 'w');
    t <= 2
        || (t / 2 <= cap
            && roll(city, &format!("{slot}{t}"), day) % 100 * 100 < [100, 90, 78, 58, 33, 12, 4][t / 2] * supply(b, city))
}
/// What the smiths of a town have made in a manner of its own, for one class: up to three pieces a day, different ones every
/// day, and nothing that they are not skilled enough for. Each town has two manners it likes best.
pub fn fine(b: &impl Books, city: &str, day: u32, slot: char, class: &str) -> Vec<usize> {
    let cap = skill(city, slot == 'w') * 2 + 1;
    let mut l = Vec::new();
    for i in 0..3 {
        let n = roll(city, &format!("{slot}{class}~{i}"), day);
        if n % 100 * 100 >= [80, 55, 30][i] * supply(b, city) { continue; }
        let t = ((n / 100) as usize % cap + (n / 7000) as usize % 3).min(cap);
        let made: Vec<usize> = arms::made(slot, t.max(1)).collect();
        let liked = roll(city, if n / 100_000 % 2 == 0 { "liked" } else { "also" }, slot as u32);
        let q = made[(if n / 300_000 % 3 == 0 { n / 900_000 } else { liked }) as usize % made.len()];
        if !l.contains(&q) { l.push(q); }
    }
    l.sort_by_key(|n| arms::tier(*n));
    l
}
/// Colour is chosen after manufacture. A dye never rerolls the quality.
pub fn offer(city: &str, day: u32, key: &str) -> Option<(u32, u32)> {
    let (pattern, price) = if let Some(id) = key.strip_prefix("wardrobe.") {
        (key, GARMENTS.iter().find(|g| g.0 == id)?.2)
    } else {
        (key.rsplit_once('.')?.0, cloth_price(key)?)
    };
    let seed = roll(city, pattern, day);
    if seed % 100 >= 68 {
        return None;
    }
    let rank = (1 + (seed / 100) % skill(city, false) as u32).min(match seed / 1000 % 100 {
        0..=2 => 6,
        3..=11 => 5,
        12..=29 => 4,
        _ => 3,
    });
    Some((
        rank + 1,
        price * [1, 2, 6, 24, 125, 720, 4000][rank as usize],
    ))
}
/// Saved closet values are one plus rank. Legacy purchases and the designer start at F.
pub fn piece(value: u32, key: &str) -> [f32; 3] {
    let weight = match key.split('.').nth(1) {
        _ if key.starts_with("wardrobe.") => 5.,
        Some("suit") => 5.,
        Some("jacket") => 1.6,
        Some("top" | "bottom") => 1.2,
        _ => 0.6,
    };
    let base = weight * (0.005 + value.saturating_sub(1).min(6) as f32 * 0.007);
    let warm = matches!(key.split('.').nth(1), Some("cape" | "scarf" | "legs"));
    [
        base,
        base * if warm { 0.6 } else { 1.3 },
        base * if warm { 1.6 } else { 0.8 },
    ]
}
pub fn protection(b: &impl Books) -> [f32; 3] {
    let plated = dons(b, 'a');
    let mut total = if plated {
        arms::plate(gear(b, cls(b).id, 'a'))
    } else {
        [0.; 3]
    };
    let mut seen = 0_u16;
    for key in b.word("layers").split(',').take(10) {
        let slot = if key.starts_with("wardrobe.") && b.on(key) {
            0
        } else {
            let Some(name) = key
                .strip_prefix("closet.")
                .and_then(|k| k.split('.').next())
            else {
                continue;
            };
            let Some(i) = [
                "suit", "top", "jacket", "bottom", "shoes", "legs", "cape", "scarf", "head",
            ]
            .iter()
            .position(|v| *v == name) else {
                continue;
            };
            i
        };
        if seen & (1 << slot) != 0
            || slot < 6 && (plated || seen & 1 != 0 || slot == 0 && seen & 62 != 0)
        {
            continue;
        }
        seen |= 1 << slot;
        for (v, k) in total.iter_mut().zip(piece(b.u(key), key)) {
            *v += (1. - *v) * k;
        }
    }
    total
}
pub fn prize(monster: &str, count: u32, class: &str) -> Option<(String, u32)> {
    let max = step(kind(monster).rank).min(6) as u32;
    let n = roll(monster, class, count);
    if max < 2 || n % 100 >= 3 + max * 2 {
        return None;
    }
    let rank = max - (n / 100 % max).min(2);
    let t = rank * 2 + n / 1000 % 2;
    // more often than not it was made by somebody who had an idea
    let piece = |slot: char| {
        let l: Vec<usize> = arms::made(slot, t as usize).collect();
        let k = roll(monster, slot.encode_utf8(&mut [0; 4]), count) as usize;
        if k % 100 < 60 && !l.is_empty() { l[k / 100 % l.len()] } else { t as usize }
    };
    Some(match n / 2000 % 4 {
        0 => (format!("w.{class}.{}", piece('w')), 1),
        1 => (format!("a.{class}.{}", piece('a')), 1),
        _ => (
            format!(
                "closet.jacket.{}.{:06x}",
                1 + n / 8000 % 7,
                [0x412b50, 0x236465, 0x893841, 0x334571, 0x876640][(n / 56000 % 5) as usize]
            ),
            rank + 1,
        ),
    })
}
/// Where the two weapons and the two armours are that there is only one of, for each hero: with whoever sits at the bottom of
/// the two hardest dungeons. Every sixth time or so that one is brought down it is there, and never later than the tenth.
pub const LAIRS_OF: [(&str, usize); 2] = [("abyss", arms::DEMONIC), ("rime", arms::ANGELIC)];
pub fn trophy(b: &impl Books, dungeon: &str, times: u32, class: &str) -> Option<String> {
    let which = LAIRS_OF.iter().find(|l| l.0 == dungeon)?.1;
    // the weapon first, and then the armour. Whoever has both finds nothing more
    let slot = ['w', 'a'].into_iter().find(|s| !b.on(&format!("sole.{class}.{s}.{which}")))?;
    (times % 10 == 0 || roll(dungeon, class, times) % 6 == 0).then(|| format!("{slot}.{class}.{}", arms::sole(slot, which)))
}
pub const TOOLS: [(&str, &str); 4] = [
    ("anvil", "Iron anvil"),
    ("furnace", "Stone furnace"),
    ("tongs", "Hammer and tongs"),
    ("workshop", "Field forge"),
];
pub fn bench(h: &impl Books, w: &impl Books, name: &str, now: f64) -> Option<(f32, f32)> {
    let (x, z) = (h.get("bench.x") as f32, h.get("bench.z") as f32);
    let n = h.u("bench.lease") as usize;
    if n == 0 {
        return (h.get("bench.until") > now).then_some((x, z));
    }
    crate::rooms::LOTS.get(n - 1)?;
    let k = crate::trade::lot_key(n - 1);
    (w.on(&k) && w.word(&format!("{k}.owner")) == name).then_some((x, z))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        deeds::{judge, wall_time, Mind, Told},
        trade::forge_need,
        Hero,
    };
    #[test]
    fn stock_and_dyes() {
        let mut b = crate::books::Hero::default();
        // a smith without iron has little to show, but never nothing
        let on = |b: &crate::books::Hero| (0..60).map(|d| (0..14).filter(|t| stocks(b, "empire", d, 'w', *t)).count()).sum::<usize>();
        let full = on(&b);
        b.n.insert("store.empire.smithy.rack".into(), 40.0);
        assert!(on(&b) < full * 3 / 4 && on(&b) >= 60 * 3);
        assert_eq!(tier(0), "F");
        assert_eq!(tier(13), "S");
        assert!(skill("elf", false) > skill("dwarf", false));
        assert!(skill("elf", true) < skill("dwarf", true));
        let mut rare = 0;
        for day in 0..500 {
            assert_eq!(
                offer("elf", day, "closet.jacket.7.a0b123"),
                offer("elf", day, "closet.jacket.7.666666")
            );
            assert!(!stocks(&b, "elf", day, 'w', 13));
            rare += u32::from(stocks(&b, "dwarf", day, 'w', 13));
        }
        assert!((1..50).contains(&rare));
        assert!(crate::kinds::gear_of("closet.top.42.123456").is_none());
    }
    #[test]
    fn every_town_makes_something_of_its_own() {
        let b = crate::books::Hero::default();
        let mut seen = std::collections::BTreeSet::new();
        for city in ["empire", "dwarf", "elf", "beast", "human", "wintermere", "lunareth", "goosegate", "barley-cross", "whitby-hollow"] {
            for slot in ['w', 'a'] {
                let l: Vec<Vec<usize>> = (0..200).map(|d| fine(&b, city, d, slot, "knight")).collect();
                let n: usize = l.iter().map(|l| l.len()).sum();
                assert!((200..600).contains(&n), "{city}: {n} in two hundred days");
                for t in l.iter().flatten() {
                    assert!(arms::known(slot, *t) && !arms::manner(slot, *t).only && arms::tier(*t) <= skill(city, slot == 'w') * 2 + 1);
                    seen.insert((slot, t / arms::TIERS));
                }
                assert_eq!(l[7], fine(&b, city, 7, slot, "knight"));
            }
        }
        // somewhere they make each of them
        assert_eq!(seen.len(), arms::BLADES.len() + arms::PLATES.len() - 6);
    }
    #[test]
    fn what_there_is_one_of_is_found_once() {
        let mut h = Hero::fresh("A", "knight", "human");
        assert!((1..200).all(|n| trophy(&h, "hollow", n, "knight").is_none()));
        for (d, which) in LAIRS_OF {
            for slot in ['w', 'a'] {
                let l: Vec<u32> = (1..=60).filter(|n| trophy(&h, d, *n, "knight").is_some()).collect();
                assert!(l.len() >= 6 && l.len() < 30 && l[0] <= 10 && l.windows(2).all(|q| q[1] - q[0] <= 10), "{d}: {l:?}");
                let id = trophy(&h, d, l[0], "knight").unwrap();
                assert_eq!(crate::kinds::gear_of(&id).unwrap().2, arms::sole(slot, which));
                h.set(&crate::deeds::sole_key(&id), 1.0);
            }
            assert!((1..200).all(|n| trophy(&h, d, n, "knight").is_none()), "there is one of each");
            assert!((1..60).any(|n| trophy(&h, d, n, "mage").is_some()), "another class has its own");
        }
    }
    #[test]
    fn worn_once() {
        let mut h = Hero::fresh("A", "mage", "human");
        h.set("off.a", 1.);
        let id = "closet.top.10.112233";
        h.say("layers", id);
        let base = protection(&h);
        h.set(id, 7.);
        let best = protection(&h);
        assert!((0..3).all(|i| best[i] > base[i] && base[i] > 0.));
        h.say("layers", &format!("{id},{id}"));
        assert_eq!(best, protection(&h));
        h.say("layers", "");
        assert_eq!([0.; 3], protection(&h));
    }
    #[test]
    fn tools_are_consumed_and_forging_needs_a_nearby_site() {
        let (mut h, mut w, mut m) = (
            Hero::fresh("A", "smith", "dwarf"),
            Hero::default(),
            Mind::default(),
        );
        let act = |h: &mut Hero, m: &mut Mind, w: &mut Hero, why: &str, list: &[(String, f64)]| {
            judge(
                h,
                w,
                m,
                &Told {
                    why,
                    list,
                    words: &[],
                },
            )
        };
        for (id, _) in TOOLS {
            if id != "workshop" {
                for (k, n) in crate::deeds::recipe(id, "smith", 0).unwrap() {
                    h.add(&format!("bag.{k}"), n as f64);
                }
            }
            act(&mut h, &mut m, &mut w, &format!("craft {id}"), &[]).unwrap();
        }
        assert_eq!(h.u("bag.anvil"), 0);
        for (id, n) in forge_need(1, 'w') {
            h.set(&format!("bag.{id}"), n as f64);
        }
        let forge = "forge smith 1 w";
        assert!(act(&mut h, &mut m, &mut w, forge, &[]).is_err());
        let site = [("bench.x".into(), -902.), ("bench.z".into(), -902.)];
        assert!(act(&mut h, &mut m, &mut w, "install", &site).is_err());
        m.pos = [-901., -901.];
        act(&mut h, &mut m, &mut w, "install", &site).unwrap();
        assert_eq!(h.u("bag.workshop"), 0);
        assert!(bench(&h, &w, "A", wall_time() + 7201.).is_none());
        act(&mut h, &mut m, &mut w, forge, &[]).unwrap();
        assert!(h.on("craft.smith") && h.on("craft.forging") && h.on("bag.w.smith.1"));
        act(&mut h, &mut m, &mut w, "packforge", &[]).unwrap();
        assert!(act(&mut h, &mut m, &mut w, "packforge", &[]).is_err());
        assert_eq!(h.u("bag.workshop"), 1);
    }
}

#[cfg(test)]
mod rewards {
    use super::*;
    use crate::{
        deeds::{judge, Fallen, Mind, Told},
        prey::{Prey, Sort},
        Hero,
    };
    #[test]
    fn only_a_witnessed_kill_can_pay_once() {
        let mut h = Hero::fresh("A", "mage", "elf");
        let (mut w, mut m) = (Hero::default(), Mind::default());
        let kill = Told {
            why: "kill 42",
            list: &[],
            words: &[],
        };
        assert!(judge(&mut h, &mut w, &mut m, &kill).is_err());
        let id = crate::data::TYPES
            .iter()
            .find(|k| step(k.rank) >= 6)
            .unwrap()
            .id;
        for category in ["closet.", "w.", "a."] {
            let (n, (item, v)) = (1..10000)
                .find_map(|n| {
                    prize(id, n, "mage")
                        .filter(|p| p.0.starts_with(category))
                        .map(|p| (n, p))
                })
                .unwrap();
            h.set(&format!("total.{id}"), (n - 1) as f64);
            let prey = Prey {
                sort: Sort::Monster(id),
                max: 500.,
                xp: 200,
                gold: 100,
                yields: vec![],
                boss: true,
                camp: "",
                floor: None,
                back: 100.,
                home: None,
            };
            m.witness(Fallen {
                key: 42,
                prey,
                at: 0.,
                due: true,
                carved: false,
            });
            judge(&mut h, &mut w, &mut m, &kill).unwrap();
            let key = if category == "closet." {
                item
            } else {
                format!("bag.{item}")
            };
            assert_eq!(h.u(&key), v);
            assert!(judge(&mut h, &mut w, &mut m, &kill).is_err());
            assert_eq!(h.u(&key), v);
        }
        assert!((1..1000).all(|n| prize("slime", n, "mage").is_none()));
    }
    #[test]
    fn a_lease_keeps_the_forge_only_for_its_tenant() {
        let mut h = Hero::fresh("Ada", "smith", "dwarf");
        let mut w = Hero::default();
        let k = crate::trade::lot_key(0);
        h.set("bench.lease", 1.);
        assert!(bench(&h, &w, "Ada", 1000.).is_none());
        w.set(&k, 1.);
        w.say(&format!("{k}.owner"), "Ada");
        assert!(bench(&h, &w, "Ada", 1e12).is_some());
        w.say(&format!("{k}.owner"), "Bo");
        assert!(bench(&h, &w, "Ada", 1000.).is_none());
    }
}
