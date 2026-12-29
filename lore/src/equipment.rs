//! Shared daily production, quality, mitigation and monster rewards.
use crate::{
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
    LADDER[(t / 2).min(6)]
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
pub fn plate(t: usize) -> [f32; 3] {
    [DR[t], 0.025 + 0.02 * t as f32, 0.02 + 0.015 * t as f32]
}
pub fn protection(b: &impl Books) -> [f32; 3] {
    let plated = dons(b, 'a');
    let mut total = if plated {
        plate(gear(b, cls(b).id, 'a'))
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
    Some(match n / 2000 % 4 {
        0 => (format!("w.{class}.{t}"), 1),
        1 => (format!("a.{class}.{t}"), 1),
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
