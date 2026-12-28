//! Beasts, dragons, dungeons, opponents, and what quests pay.

use crate::kinds::*;

pub struct Breed {
    pub name: &'static str,
    pub model: &'static str,
    pub max: f32,
    pub r: f32,
    pub voice: &'static str,
    pub speed: f32,
    pub shy: f32,
    pub yields: &'static [(&'static str, u32, u32)],
    pub xp: u32,
    pub weight: f32,
}
pub static BREEDS: [Breed; 4] = [
    Breed { name: "Deer", model: "deer", max: 85., r: 0.7, voice: "deer", speed: 8.2, shy: 12., yields: &[("game", 2, 3), ("hide", 1, 1)], xp: 14, weight: 1.0 },
    Breed { name: "Fox", model: "fox", max: 45., r: 0.45, voice: "fox", speed: 7.8, shy: 8., yields: &[("small", 1, 1), ("hide", 1, 1)], xp: 9, weight: 1.0 },
    Breed { name: "Hare", model: "hare", max: 22., r: 0.35, voice: "hare", speed: 8.4, shy: 6., yields: &[("small", 1, 1)], xp: 5, weight: 1.0 },
    Breed { name: "Boar", model: "boar", max: 190., r: 0.75, voice: "boar", speed: 6.6, shy: 0., yields: &[("game", 3, 4), ("hide", 1, 2)], xp: 26, weight: 1.6 },
];
pub struct Wyrm {
    pub kind: &'static str,
    pub name: &'static str,
    pub elem: Elem,
    pub mud: bool,
    pub rank: &'static str,
    pub max: f32,
    pub fury: f32,
    pub scale: f32,
    pub fx: [u32; 4],
}
pub static WYRMS: [Wyrm; 8] = [
    Wyrm { kind: "frost", name: "Isryn, the Frostwing", elem: Elem::Ice, mud: false, rank: "SS", max: 74000., fury: 1.3, scale: 0.96, fx: [0xeef7f7, 0xbfe3ec, 0x86b9cf, 0x5c7f9b] },
    Wyrm { kind: "fire", name: "Rauk, the Emberfang", elem: Elem::Fire, mud: false, rank: "SS", max: 82000., fury: 1.4, scale: 1., fx: [0xfff0b0, 0xf2a03d, 0xd2553a, 0x5b3a40] },
    Wyrm { kind: "moon", name: "Lumi, the Moonwarden", elem: Elem::None, mud: false, rank: "S", max: 52000., fury: 1.1, scale: 0.88, fx: [0xfffbe0, 0xf3dc8f, 0xc9b36a, 0x686a88] },
    Wyrm { kind: "ash", name: "Vesper, the Ash Dragon", elem: Elem::Fire, mud: false, rank: "SSS", max: 78000., fury: 1.35, scale: 1., fx: [0xf7dcfb, 0xd478e8, 0x79457f, 0x322a40] },
    Wyrm { kind: "gold", name: "Aurelion, the First Oath", elem: Elem::Fire, mud: false, rank: "SSS", max: 210000., fury: 2.1, scale: 1.32, fx: [0xfffbe0, 0xffe27a, 0xe0a03a, 0x7a5424] },
    Wyrm { kind: "sea", name: "Thalassa, the Saltscale", elem: Elem::Ice, mud: false, rank: "S", max: 34000., fury: 0.95, scale: 0.8, fx: [0xeafff8, 0x8ff0e0, 0x4fa8b0, 0x2f5f6a] },
    Wyrm { kind: "mire", name: "Brack, the Mudmaw", elem: Elem::None, mud: true, rank: "S", max: 28000., fury: 0.85, scale: 0.74, fx: [0xf0ffd0, 0xc6f05a, 0x8fa83a, 0x4f5a2a] },
    Wyrm { kind: "storm", name: "Zephyrine, the Stormhorn", elem: Elem::None, mud: false, rank: "SS", max: 68000., fury: 1.45, scale: 0.94, fx: [0xffffff, 0xb8d4ff, 0x8f9ce0, 0x454f86] },
];
#[derive(Clone, Copy)]
pub struct Floor {
    pub boss: &'static str,
    pub k: i32,
    pub gold: u32,
    pub ore: &'static [&'static str],
    pub mobs: &'static [&'static str],
}
pub struct Dungeon {
    pub rank: &'static str,
    pub id: &'static str,
    pub name: &'static str,
    pub lv: u32,
    pub line: &'static str,
    pub light: u32,
    pub fog: u32,
    pub floors: &'static [Floor],
}
/// Each decade introduces a new population, ore and guardian.
const fn descent(bands: [Floor; 5], final_boss: &'static str) -> [Floor; 50] {
    let mut floors = [bands[0]; 50];
    let mut i = 0;
    while i < 50 {
        let mut f = bands[i / 10];
        f.gold += f.gold * (i as u32 % 10) / 10;
        if i % 10 >= 5 && f.k < 4 { f.k += 1; }
        floors[i] = f;
        i += 1;
    }
    floors[49].boss = final_boss;
    floors
}
macro_rules! band {
    ($boss:literal, $tier:literal, $gold:literal, [$($ore:literal),+], $($mob:literal),+) => {
        Floor { boss: $boss, k: $tier, gold: $gold, ore: &[$($ore),+], mobs: &[$($mob),+] }
    };
}
pub static DUNGEONS: [Dungeon; 6] = [
    Dungeon { id: "hollow", name: "The Hollow Cellars", rank: "E", lv: 2, line: "Lanterns burn in the abandoned cisterns.", light: 0xffb25e, fog: 0x2a1f1a, floors: &descent([
        band!("slimeking", 0, 120, ["copper","coal"], "slime"),
        band!("slimeking", 0, 198, ["copper","coal"], "dewslime", "spider"),
        band!("broodqueen", 1, 326, ["iron","coal"], "goblin", "goblinthrower"),
        band!("chief", 1, 539, ["iron","coal"], "dewslime", "amberfang"),
        band!("broodqueen", 2, 889, ["iron","silver"], "amberfang", "spider", "golem"),
    ], "crystaltitan") },
    Dungeon { id: "crypt", name: "The Sleepless Crypt", rank: "C", lv: 12, line: "The dead here were buried properly. They have complaints anyway.", light: 0x9fc8ff, fog: 0x161b2a, floors: &descent([
        band!("bonelord", 1, 2200, ["iron","silver"], "skeleton"),
        band!("cantor", 1, 3630, ["iron","silver"], "gravehound", "skeletonarcher"),
        band!("bonelord", 2, 5989, ["silver","gem"], "paleguard", "skeleton"),
        band!("weeper", 2, 9882, ["silver","gem"], "wraith", "gravehound"),
        band!("cantor", 3, 16306, ["mythril","gem"], "paleguard", "wraith", "skeletonarcher"),
    ], "lich") },
    Dungeon { id: "abyss", name: "The Sunken Labyrinth", rank: "S", lv: 30, line: "It was built to keep something in.", light: 0xff8a4a, fog: 0x1a0f18, floors: &descent([
        band!("gorehorn", 2, 14000, ["adamant","mythril"], "riftbull", "crystal"),
        band!("asterion", 3, 23100, ["adamant","mythril"], "cinderwisp", "demon"),
        band!("obsidian", 3, 38114, ["orichalcum","adamant"], "minotaur", "riftbull"),
        band!("malgrath", 4, 62889, ["orichalcum","adamant"], "demon", "cinderwisp"),
        band!("asterion", 4, 103768, ["orichalcum","adamant"], "riftbull", "demon", "minotaur"),
    ], "heart") },
    Dungeon { id: "warren", name: "Briar Warren", rank: "D", lv: 7, line: "Follow the paw prints past the roots.", light: 0xa6ef82, fog: 0x162920, floors: &descent([
        band!("slimeking", 0, 380, ["iron","coal"], "thornhare"),
        band!("broodqueen", 1, 627, ["iron","coal"], "thornhare", "wolf"),
        band!("chief", 1, 1034, ["iron","silver"], "briarboar", "spider"),
        band!("broodqueen", 2, 1707, ["iron","silver"], "briarboar", "thornhare"),
        band!("chief", 2, 2816, ["silver","gem"], "wolf", "goblinthrower", "briarboar"),
    ], "banditking") },
    Dungeon { id: "forge", name: "The Brass Furnace", rank: "B", lv: 18, line: "The anvils ring without a smith.", light: 0xffbf59, fog: 0x30201e, floors: &descent([
        band!("chief", 1, 4800, ["silver","gem"], "slagling"),
        band!("general", 2, 7920, ["silver","gem"], "golem", "slagling"),
        band!("crystaltitan", 2, 13067, ["mythril","gem"], "brassguard", "orc"),
        band!("general", 3, 21562, ["mythril","gem"], "brassguard", "orcspear"),
        band!("crystaltitan", 3, 35577, ["adamant","mythril"], "crystal", "brassguard", "slagling"),
    ], "obsidian") },
    Dungeon { id: "rime", name: "Rimeglass Keep", rank: "A", lv: 24, line: "Frozen bells toll beneath the glacier.", light: 0x72edea, fog: 0x102438, floors: &descent([
        band!("weeper", 2, 8700, ["mythril","gem"], "frostfang"),
        band!("crystaltitan", 2, 14355, ["mythril","gem"], "hoarfrost", "frostfang"),
        band!("lich", 3, 23685, ["adamant","mythril"], "crystal", "wraith"),
        band!("gorehorn", 3, 39081, ["adamant","mythril"], "hoarfrost", "minotaur"),
        band!("weeper", 4, 64484, ["orichalcum","adamant"], "frostfang", "hoarfrost", "wraith"),
    ], "asterion") },
];
pub struct Champion {
    pub name: &'static str,
    pub cls: &'static str,
    pub lv: u32,
    pub prize: u32,
    pub line: &'static str,
    pub rank: &'static str,
    pub skill: f32,
}
pub struct Rival {
    pub name: &'static str,
    pub cls: &'static str,
    pub lv: u32,
    pub line: &'static str,
}
pub struct Partner {
    pub name: &'static str,
    pub cls: &'static str,
    pub gap: i32,
    pub skill: f32,
}
pub struct Horse {
    pub id: &'static str,
    pub name: &'static str,
    pub colour: usize,
    pub price: u32,
    pub desc: &'static str,
}
pub const CHAMPIONS: [Champion; 6] = [
    Champion { name: "Pip the Persistent", cls: "swordsman", lv: 2, prize: 80, line: "“This is my ninth try. I have a good feeling!”", rank: "F", skill: 0.5 },
    Champion { name: "Odette the Kettle", cls: "knight", lv: 6, prize: 220, line: "“I cook in this helmet.”", rank: "D", skill: 0.62 },
    Champion { name: "Silent Wren", cls: "hunter", lv: 10, prize: 520, line: "“…”", rank: "C", skill: 0.74 },
    Champion { name: "Doctor Verdigris", cls: "alchemist", lv: 15, prize: 1100, line: "“Please sign this waiver. And this one.”", rank: "B", skill: 0.82 },
    Champion { name: "Seraphine", cls: "mage", lv: 21, prize: 2300, line: "“I shall try to leave the hat intact.”", rank: "A", skill: 0.9 },
    Champion { name: "The Undefeated", cls: "swordsman", lv: 29, prize: 6000, line: "“Rank zero. At last, someone interesting.”", rank: "S", skill: 0.97 },
];
pub const RIVALS: [Rival; 8] = [
    Rival { name: "Kestrel", cls: "hunter", lv: 3, line: "I do not miss. I choose other things to hit." },
    Rival { name: "Aldous Vane", cls: "mage", lv: 5, line: "You may have heard of me. If not, stand by." },
    Rival { name: "Brunhild", cls: "knight", lv: 7, line: "HAH! You there! Do you lift?" },
    Rival { name: "Ren", cls: "swordsman", lv: 9, line: "I train at dawn. You are welcome to lose there." },
    Rival { name: "Pocket", cls: "alchemist", lv: 4, line: "Smell this. No? Your loss. Your gain, really." },
    Rival { name: "Ithrael", cls: "hunter", lv: 14, line: "Your bow arm drops. You are welcome." },
    Rival { name: "Orso", cls: "knight", lv: 12, line: "Friend! Sit! I have a whole pig and no plan." },
    Rival { name: "Nyx", cls: "swordsman", lv: 18, line: "I have watched you fight. Three habits. I will let you guess." },
];
pub const PARTNERS: [Partner; 5] = [
    Partner { name: "Tim, Recruit", cls: "swordsman", gap: -3, skill: 0.45 },
    Partner { name: "Sister Ash", cls: "knight", gap: 0, skill: 0.7 },
    Partner { name: "Fletcher Moss", cls: "hunter", gap: 0, skill: 0.75 },
    Partner { name: "Adept Nima", cls: "mage", gap: 1, skill: 0.8 },
    Partner { name: "Captain Hild", cls: "swordsman", gap: 4, skill: 0.95 },
];
pub const HORSES: [Horse; 4] = [
    Horse { id: "bay", name: "Biscuit", colour: 0, price: 450, desc: "Steady. Afraid of nothing except ducks." },
    Horse { id: "grey", name: "Thunder", colour: 1, price: 900, desc: "Fast, and knows it." },
    Horse { id: "black", name: "Midnight", colour: 2, price: 1600, desc: "Looks excellent on a hill." },
    Horse { id: "white", name: "Duchess", colour: 3, price: 2400, desc: "Will not walk through mud. Do not ask her." },
];
pub const TOOLS: [(&str, &str, u32, &str); 5] = [("knife", "Hunting Knife", 45, "Cuts leaves cleanly and strips bark."), ("axe", "Woodcutter’s Axe", 120, "Fells trees and splits bark."), ("saw", "Two-hand Saw", 260, "Fells trees twice as fast, with no wasted wood."), ("pickaxe", "Pickaxe", 180, "For ore, crystals and stubborn doors."), ("waterskin", "Waterskin", 60, "Three more sips on the road.")];
pub const RODS: [(&str, u32, &str); 5] = [("Crooked Stick Rod", 350, "It is a stick. It has opinions about fish."), ("Willow Rod", 9500, "Light, quick, honest. Reaches salmon and eel."), ("Masterwork Ash Rod", 240000, "Golden carp have been known to swim towards it."), ("Moonsilver Rod", 3500000, "The line is spun from a dragon’s sigh. Allegedly."), ("Leviathan’s Spine", 38000000, "It is not for fishing. It is for negotiating with the sea.")];
/// What rank a gift has, how rare it is, how strong, and its colour.
pub const RANKS: [(&str, f64, u32); 7] = [("S", 1e-7, 0xf0c25a), ("A", 1e-5, 0xe2493c), ("B", 1e-3, 0xe0683c), ("C", 1e-1, 0x8a62b0), ("D", 0.2, 0x5b9ec4), ("E", 0.3, 0x8fae62), ("F", 1.0, 0x9a94a0)];
pub const LADDER: [&str; 9] = ["F", "E", "D", "C", "B", "A", "S", "SS", "SSS"];
/// Standing and level asked for each rank after F.
pub const NEED: [(u32, u32); 5] = [(30, 3), (130, 7), (420, 12), (1300, 19), (3600, 27)];
pub const STANDING: [u32; 9] = [10, 25, 60, 140, 320, 700, 1400, 2200, 3000];
pub const PAY: [(u32, u32); 9] = [(60, 300), (500, 2000), (2500, 10000), (12000, 50000), (40000, 100000), (90000, 175000), (180000, 230000), (200000, 240000), (220000, 250000)];
pub const XP: [f32; 9] = [90.0, 170.0, 360.0, 800.0, 1700.0, 3400.0, 5200.0, 6800.0, 9000.0];
pub fn step(rank: &str) -> usize {
    LADDER.iter().position(|r| *r == rank).unwrap_or(0)
}
pub fn pay(rank: &str, k: f32) -> u32 {
    let (a, b) = PAY[step(rank)];
    let v = a as f32 + (b - a) as f32 * k.clamp(0.0, 1.0);
    let q = if v > 50000.0 { 5000.0 } else if v > 5000.0 { 500.0 } else if v > 500.0 { 50.0 } else { 5.0 };
    b.min(((v / q).round() * q) as u32)
}
