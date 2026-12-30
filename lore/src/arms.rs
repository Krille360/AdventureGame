//! Weapons and armour. What somebody fights with or wears is one number for each class: its tier, from 0 to 13, two for each
//! rank, and fourteen more for each manner in which it is made (`BLADES`, `PLATES`). `w.knight.0` to `w.knight.13` are the plain
//! ones, `w.knight.14` to `27` the keen ones, and so on: a new manner comes last, and nobody's sword turns into another.
//! Everything that asks how strong, how dear or how heavy something is asks here, the game and the server alike.

use crate::data::{COST, DR, FOCUS, HP, LEVEL, ORE, SCALES, STEEL};
use crate::growth::scholar;
use crate::kinds::{item_name, Elem};

pub const TIERS: usize = 14;
/// What is different about something that is not made in the plain manner.
pub struct Manner {
    /// What stands before its name.
    pub name: &'static str,
    /// What it does, for whoever holds it in their hands.
    pub what: &'static str,
    /// The lowest tier it comes in. What there is only one of comes in one tier only.
    pub from: usize,
    pub only: bool,
    /// How hard it strikes, or how much of a blow it takes, against a plain one, and how much quicker one is with it.
    pub might: f32,
    pub quick: f32,
    /// For a weapon: how much more often a blow finds the right place, how much of it comes back as life, and what it sets
    /// alight, freezes or eats.
    pub crit: f32,
    pub drain: f32,
    pub elem: Elem,
    /// For armour: how much more life one has, what it keeps off of fire and of ice, and how much of a blow goes back.
    pub life: f32,
    pub fire: f32,
    pub ice: f32,
    pub thorns: f32,
    /// How much of one's life comes back every second, whatever happens.
    pub mend: f32,
    /// What it costs against a plain one, and what a smith needs besides.
    pub worth: f32,
    pub needs: &'static [(&'static str, u32)],
    /// Its metal, its edge, and what glows in it, if anything does.
    pub look: [u32; 3],
}
const PLAIN: Manner = Manner { name: "", what: "", from: 0, only: false, might: 1.0, quick: 1.0, crit: 0.0, drain: 0.0, elem: Elem::None, life: 1.0, fire: 0.0, ice: 0.0, thorns: 0.0, mend: 0.0, worth: 1.0, needs: &[], look: [0; 3] };
/// The manners of weapons. Never change their order.
pub static BLADES: [Manner; 11] = [
    PLAIN,
    Manner { name: "Keen", what: "Ground thinner than is wise. One blow in ten more finds the right place.", from: 1, might: 0.97, crit: 0.10, worth: 1.3, needs: &[("coal", 2)], look: [0xe9f3f8, 0xffffff, 0], ..PLAIN },
    Manner { name: "Brutal", what: "Too heavy, on purpose. It strikes 14 % harder and 9 % slower.", from: 1, might: 1.14, quick: 0.91, worth: 1.3, needs: &[("iron", 3)], look: [0x6d7078, 0x3e4048, 0], ..PLAIN },
    Manner { name: "Swift", what: "Hollow where nobody looks. It strikes 8 % softer and 14 % quicker.", from: 1, might: 0.92, quick: 1.14, worth: 1.3, needs: &[("silver", 1)], look: [0xbfe6d8, 0x5fb59a, 0], ..PLAIN },
    Manner { name: "Flaming", what: "It was never quite put out. Sets fire to what it strikes.", from: 3, might: 1.03, elem: Elem::Fire, worth: 1.7, needs: &[("coal", 6), ("gem", 1)], look: [0xb8493a, 0xffb25a, 0xff7a24], ..PLAIN },
    Manner { name: "Frostbound", what: "It hurts to hold. What it strikes grows slow.", from: 3, might: 1.03, elem: Elem::Ice, worth: 1.7, needs: &[("silver", 2), ("gem", 1)], look: [0xa9dcf2, 0xeafaff, 0x7fd8ff], ..PLAIN },
    Manner { name: "Stormforged", what: "It hums before rain. What it strikes twitches, and drops what it was about to do.", from: 5, might: 1.05, elem: Elem::Shock, worth: 1.8, needs: &[("mythril", 1), ("gem", 1)], look: [0x7f8fd8, 0xe8e6ff, 0xa9b8ff], ..PLAIN },
    Manner { name: "Venomous", what: "Wash your hands. It goes on eating after the blow.", from: 3, might: 1.03, elem: Elem::Acid, worth: 1.7, needs: &[("herb", 6), ("gem", 1)], look: [0x6f9a4a, 0xd4f08a, 0x9be04a], ..PLAIN },
    Manner { name: "Thirsting", what: "It drinks. A little of every blow comes back to you as life.", from: 6, might: 0.98, drain: 0.035, worth: 2.0, needs: &[("gem", 2), ("scale", 1)], look: [0x5a1f2c, 0xe04a5c, 0xc8283c], ..PLAIN },
    Manner { name: "Demonic", what: "Whatever sat in the Labyrinth held this. It burns what it strikes, drinks what it spills, and whispers when nobody else is in the room.", from: 13, only: true, might: 1.15, crit: 0.05, drain: 0.03, elem: Elem::Fire, worth: 0.012, look: [0x2a1c26, 0x8a2030, 0xff3a28], ..PLAIN },
    Manner { name: "Angelic", what: "It rang when the Keep fell silent. It strikes true and quick, closes your wounds, and there is no shadow where it lies.", from: 13, only: true, might: 1.12, quick: 1.06, crit: 0.12, drain: 0.02, worth: 0.012, look: [0xf6f0e2, 0xf3cf6a, 0xffe9a8], ..PLAIN },
];
/// The manners of armour. Never change their order.
pub static PLATES: [Manner; 9] = [
    PLAIN,
    Manner { name: "Reinforced", what: "One more layer where it counts. Takes an eighth more of every blow, and one runs 4 % slower.", from: 1, might: 1.125, quick: 0.96, worth: 1.3, needs: &[("iron", 3)], look: [0x7a7f88, 0x4a4d56, 0], ..PLAIN },
    Manner { name: "Featherlight", what: "One forgets that one has it on. So do others. One runs 6 % faster and it takes a little less.", from: 1, might: 0.92, quick: 1.06, worth: 1.3, needs: &[("silver", 1)], look: [0xcfe9e0, 0x7fc4ae, 0], ..PLAIN },
    Manner { name: "Stout", what: "Made for somebody who means to grow old. A third more life than the plain one gives.", from: 2, life: 1.34, worth: 1.4, needs: &[("hide", 4)], look: [0xb08a52, 0x6f5230, 0], ..PLAIN },
    Manner { name: "Emberwoven", what: "Warm on the coldest night. Keeps off a third of all fire.", from: 3, fire: 0.33, worth: 1.6, needs: &[("coal", 6), ("gem", 1)], look: [0xa8483a, 0xf0a04a, 0xff7a24], ..PLAIN },
    Manner { name: "Winterborn", what: "There is snow in the seams, and it does not melt. Keeps off a third of all frost.", from: 3, ice: 0.33, worth: 1.6, needs: &[("silver", 2), ("gem", 1)], look: [0xb4def0, 0xf0fbff, 0x7fd8ff], ..PLAIN },
    Manner { name: "Thorned", what: "Do not hug anybody. A seventh of every blow goes back to where it came from.", from: 4, thorns: 0.14, worth: 1.7, needs: &[("iron", 6), ("gem", 1)], look: [0x55604a, 0x2f3528, 0], ..PLAIN },
    Manner { name: "Demonic", what: "It was not empty when it was found. Whoever strikes it burns their hands, and fire does not know it from its own.", from: 13, only: true, might: 1.10, life: 1.1, fire: 0.5, thorns: 0.18, worth: 0.012, look: [0x2a1c26, 0x8a2030, 0xff3a28], ..PLAIN },
    Manner { name: "Angelic", what: "Light as a held breath. It takes more than it should, and gives a little back every moment.", from: 13, only: true, might: 1.06, quick: 1.05, life: 1.25, ice: 0.4, fire: 0.15, mend: 0.004, worth: 0.012, look: [0xf6f0e2, 0xf3cf6a, 0xffe9a8], ..PLAIN },
];
/// The two there is only one of, in the same order for weapons and for armour.
pub const DEMONIC: usize = 0;
pub const ANGELIC: usize = 1;

pub fn manners(slot: char) -> &'static [Manner] {
    if slot == 'w' { &BLADES } else { &PLATES }
}
/// The number of something of such a tier, made in such a manner.
pub fn number(tier: usize, manner: usize) -> usize {
    manner * TIERS + tier
}
/// The rank it counts as, whoever made it.
pub fn tier(n: usize) -> usize {
    n % TIERS
}
pub fn manner(slot: char, n: usize) -> &'static Manner {
    manners(slot).get(n / TIERS).unwrap_or(&PLAIN)
}
/// Whether there is such a thing.
pub fn known(slot: char, n: usize) -> bool {
    manners(slot).get(n / TIERS).is_some_and(|m| tier(n) >= m.from && (!m.only || tier(n) == m.from))
}
pub fn sole(slot: char, which: usize) -> usize {
    let l = manners(slot);
    let m = l.len() - 2 + which;
    number(l[m].from, m)
}
/// All that a smith can make in a manner of its own, of one tier.
pub fn made(slot: char, tier: usize) -> impl Iterator<Item = usize> {
    (1..manners(slot).len()).filter(move |m| { let q = &manners(slot)[*m]; !q.only && q.from <= tier }).map(move |m| number(tier, m))
}
/// The level one has to have. What there is only one of asks for less than the best that a smith can make.
pub fn level(slot: char, n: usize) -> u32 {
    if manner(slot, n).only { 40 } else { LEVEL[tier(n)] }
}
pub fn scales(n: usize) -> u32 {
    SCALES[tier(n)]
}
pub fn cost(slot: char, n: usize) -> u32 {
    let k = manner(slot, n).worth;
    if k == 1.0 { COST[tier(n)] } else { ((COST[tier(n)] as f64 * k as f64 / 10.0).round() * 10.0) as u32 }
}
/// How hard a weapon strikes, for those who go by their arm and for those who go by their head.
pub fn might(cls: &str, n: usize) -> f32 {
    (if scholar(cls) { FOCUS[tier(n)] } else { STEEL[tier(n)] }) * manner('w', n).might
}
/// What armour takes of a blow, of fire and of ice.
pub fn plate(n: usize) -> [f32; 3] {
    let (t, m) = (tier(n), manner('a', n));
    [(DR[t] * m.might).min(0.55), 0.025 + 0.02 * t as f32 + m.fire, 0.02 + 0.015 * t as f32 + m.ice]
}
pub fn life(n: usize) -> f32 {
    (HP[tier(n)] * manner('a', n).life).round()
}
/// The most that the manner of a weapon can add to what somebody does in a second, above its might.
pub fn zeal(n: usize) -> f32 {
    let m = manner('w', n);
    m.quick.max(1.0) * (1.0 + m.crit) * if m.elem == Elem::None { 1.0 } else { 1.18 }
}
/// What it is, for each class: a weapon and an armour.
fn thing(cls: &str, slot: char) -> &'static str {
    let k = match cls { "knight" => ["Greatsword", "Plate"], "hunter" => ["Bow", "Leathers"], "mage" => ["Staff", "Robe"], "alchemist" => ["Flasks", "Coat"], "smith" => ["Hammer", "Harness"], _ => ["Sword", "Mail"] };
    k[(slot != 'w') as usize]
}
/// What it is called: `Flaming Mythril Sword`.
pub fn name(slot: char, cls: &crate::kinds::ClassDef, n: usize) -> String {
    let m = manner(slot, n);
    if m.name.is_empty() {
        return if slot == 'w' { cls.weapons[tier(n)] } else { cls.armours[tier(n)] }.into();
    }
    if m.only {
        return format!("{} {}", m.name, thing(cls.id, slot));
    }
    let ore = item_name(ORE[tier(n)]);
    format!("{} {} {}", m.name, ore.strip_suffix(" Ore").unwrap_or(&ore), thing(cls.id, slot))
}

#[cfg(test)]
mod told {
    use super::*;
    use crate::kinds::{gear_of, item, CLASSES};
    #[test]
    fn everything_has_a_name_of_its_own_and_a_price() {
        for c in CLASSES.iter() {
            for slot in ['w', 'a'] {
                let mut seen = std::collections::BTreeSet::new();
                for n in 0..=manners(slot).len() * TIERS {
                    let id = format!("{slot}.{}.{n}", c.id);
                    assert_eq!(gear_of(&id).is_some(), known(slot, n), "{id}");
                    if !known(slot, n) { continue; }
                    let q = name(slot, c, n);
                    assert!(q.len() > 6 && q == item_name(&id), "{id}: {q}");
                    // two tiers may share a metal, and nothing else shares a name
                    seen.insert((q, if n >= TIERS { tier(n) } else { 0 }));
                    assert!(level(slot, n) >= 1 && (n % TIERS == 0 || cost(slot, n) > 0));
                }
                assert_eq!(seen.len(), (0..manners(slot).len() * TIERS).filter(|n| known(slot, *n)).count());
            }
        }
        // a number has to fit in the message about what somebody looks like, and the highest means nothing at all
        assert!(BLADES.len().max(PLATES.len()) * TIERS < 255);
        for m in BLADES.iter().chain(&PLATES) {
            for (id, _) in m.needs { assert!(item(id).is_some(), "{id}"); }
        }
    }
    #[test]
    fn no_manner_is_simply_better_than_the_rest() {
        // counted together, what each is worth in a fight lies close to the others of its tier
        for (i, m) in BLADES.iter().enumerate().filter(|m| m.0 > 0 && !m.1.only) {
            let k = m.might * m.quick * (1.0 + m.crit * 0.9) * if m.elem == Elem::None { 1.0 } else { 1.07 } * (1.0 + m.drain * 2.0);
            assert!((1.0..1.14).contains(&k), "{} is worth {k}: {i}", m.name);
        }
        // and what there is only one of is the best of its kind
        for slot in ['w', 'a'] {
            for which in [DEMONIC, ANGELIC] {
                assert!(known(slot, sole(slot, which)) && manner(slot, sole(slot, which)).only);
            }
        }
        assert_eq!((manner('w', sole('w', DEMONIC)).name, manner('a', sole('a', ANGELIC)).name), ("Demonic", "Angelic"));
        assert!(might("knight", sole('w', DEMONIC)) > might("knight", 13));
    }
}
