//! How a hero grows: levels, traits, crafts, and how hard the strongest blow can be.

use crate::arms;
use crate::books::Books;
use crate::data::*;
use crate::kinds::*;

pub const STATS: [&str; 5] = ["str", "agi", "vit", "int", "sen"];

pub fn xp_for(l: u32) -> f64 {
    (70.0 * ((l - 1) as f64).powf(1.85)).floor()
}
pub fn level_at(x: f64) -> u32 {
    let mut l = 1;
    while l < 60 && x >= xp_for(l + 1) {
        l += 1;
    }
    l
}
pub fn climb(mut x: f32, top: u32, need: impl Fn(u32) -> f32) -> (u32, f32) {
    let mut l = 0;
    while l < top && x >= need(l) {
        x -= need(l);
        l += 1;
    }
    (l, if l < top { x / need(l) } else { 1.0 })
}
/// Skill in one art from 0 to 10, and how far it is to the next step.
pub fn mastery_at(x: f32) -> (u32, f32) {
    climb(x, 10, |l| 7.0 + l as f32 * 6.0)
}
/// Skill in a whole craft from 0 to 20.
pub fn craft_at(x: f32) -> (u32, f32) {
    climb(x, 20, |l| 26.0 + l as f32 * 15.0)
}
/// Born with a skill, it can be weaker or far stronger than what a teacher gives.
pub fn gift_at(rank: &str) -> f32 {
    match rank {
        "F" => 0.7,
        "E" => 0.85,
        "C" => 1.3,
        "B" => 1.7,
        "A" => 2.4,
        "S" => 4.0,
        _ => 1.0,
    }
}
pub fn scholar(cls: &str) -> bool {
    matches!(cls, "mage" | "alchemist")
}
/// The art somebody uses without a skill, and the one that gets them out of the way.
pub fn basic(cls: &str) -> &'static str {
    ["swordsman.lmb", "knight.lmb", "hunter.lmb", "mage.lmb", "alchemist.lmb", "smith.lmb"].into_iter().find(|b| b.starts_with(cls)).unwrap_or("swordsman.lmb")
}
pub fn dodge(cls: &str) -> &'static str {
    ["swordsman.dodge", "knight.dodge", "hunter.dodge", "mage.dodge", "alchemist.dodge", "smith.dodge"].into_iter().find(|b| b.starts_with(cls)).unwrap_or("swordsman.dodge")
}

pub fn level(b: &impl Books) -> u32 {
    level_at(b.get("exp"))
}
pub fn cls(b: &impl Books) -> &'static ClassDef {
    class(b.word("cls"))
}
pub fn stat(b: &impl Books, k: &str) -> f32 {
    (b.get(&format!("stats.{k}")) + b.get(&format!("trained.{k}"))) as f32
}
pub fn free_points(b: &impl Books) -> i32 {
    (level(b) as i32 - 1) * 3 - STATS.iter().map(|k| b.get(&format!("stats.{k}")) as i32).sum::<i32>()
}
pub fn gear(b: &impl Books, cls: &str, slot: char) -> usize {
    Some(b.u(&format!("gear.{cls}.{slot}")) as usize).filter(|n| arms::known(slot, *n)).unwrap_or(0)
}
/// Whether the weapon ('w') or the armour ('a') is on, and not in the bag.
pub fn dons(b: &impl Books, slot: char) -> bool {
    !b.on(&format!("off.{slot}"))
}
pub fn craft(b: &impl Books, id: &str) -> u32 {
    craft_at(b.get(&format!("craft.{id}")) as f32).0
}
pub fn mastery(b: &impl Books, id: &str) -> u32 {
    mastery_at(b.get(&format!("mastery.{id}")) as f32).0
}
pub fn luck(b: &impl Books) -> f32 {
    1.0 + stat(b, "sen") * 0.015
}
pub fn power(b: &impl Books, cls: &str) -> f32 {
    let (x, y) = if scholar(cls) { ("int", "str") } else { ("str", "int") };
    let force = 1.0 + stat(b, x) * 0.012 + stat(b, y) * 0.004;
    let t = gear(b, cls, 'w');
    (0.60 + (level(b) - 1) as f32 * 0.082) * arms::might(cls, t) * (1.0 + craft(b, cls) as f32 * 0.012) * force
}
/// How much life somebody has at most.
pub fn life(b: &impl Books) -> f32 {
    let c = cls(b);
    let extra = b.get("vigor") as f32 + stat(b, "vit") * 9.0 + if dons(b, 'a') { arms::life(gear(b, c.id, 'a')) } else { 0.0 };
    ((100.0 + (level(b) - 1) as f32 * 12.0 + extra) * c.hp).round()
}
/// How much energy somebody has at most. Light feet last longer.
pub fn stamina(b: &impl Books) -> f32 {
    100.0 + (stat(b, "agi") * 2.0).min(100.0)
}
/// How much less a blow does: thanks to one's trade, the armour one wears, vitality, and practice in taking blows.
pub fn defence(b: &impl Books) -> [f32; 4] {
    let c = cls(b);
    [c.armor, crate::equipment::protection(b)[0], (stat(b, "vit") * 0.002).min(0.2), craft(b, "defence") as f32 * 0.008]
}
/// What is left of a blow after all of that.
pub fn withstand(b: &impl Books) -> f32 {
    defence(b).iter().map(|k| 1.0 - k).product()
}
/// The most that can be done to one opponent: with a single blow, and in a second, with every blessing there is.
pub fn force(b: &impl Books) -> (f32, f32) {
    let c = cls(b).id;
    // the best art one has, by practice and by birth
    let m = LIBRARY.iter().filter(|t| t.cls == c && b.on(&format!("learned.{}", t.id))).map(|t| t.id).chain([basic(c)])
        .map(|id| (1.0 + mastery(b, id) as f32 * 0.07) * gift_at(b.word(&format!("gift.{id}")))).fold(1.0, f32::max);
    // potions, a wolf's bite, a dragon's heart, a burning edge and a marked prey
    let best = power(b, c) * m * 1.3 * 1.15 * 1.25 * 1.15 * 1.35 * arms::zeal(gear(b, c, 'w'));
    let crit = 1.8 + stat(b, "sen") * 0.008;
    (best * 150.0 * crit * 1.07, best * 62.0 * (1.0 + (crit - 1.0) * 0.7))
}
/// What each gets of the experience for a kill, when so many go together. Nobody goes without.
pub fn share(xp: f64, party: usize) -> f64 {
    (xp / party.max(1) as f64).ceil()
}
