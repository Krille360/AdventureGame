//! What monsters, classes, skills, goods and quests are made of. The numbers are in `data`.

pub use crate::data::*;

#[derive(Debug)]
pub struct Attack {
    pub clip: &'static str,
    pub id: &'static str,
    pub speed: f32,
    pub range: f32,
    pub min: f32,
    pub reach: f32,
    pub half: f32,
    pub dmg: f32,
    pub dur: f32,
    pub hit: f32,
    pub cd: f32,
    pub kb: f32,
    pub lunge: f32,
    /// How wide the ground shakes. Below nought means as far as the blow reaches.
    pub shock: f32,
    pub ranged: &'static str,
    pub chain: &'static str,
    pub fan: u32,
    pub brood: (&'static str, u32),
    pub leap: bool,
    pub whirl: bool,
    pub warn: bool,
    pub jumpable: bool,
}
#[derive(Debug)]
pub struct Kind {
    pub id: &'static str,
    pub name: &'static str,
    pub rank: &'static str,
    pub stance: &'static str,
    pub max: f32,
    pub r: f32,
    pub speed: f32,
    pub sight: f32,
    pub xp: u32,
    pub gold: u32,
    pub voice: &'static str,
    pub size: f32,
    pub blood: u32,
    pub yields: &'static [(&'static str, u32, u32)],
    pub weight: f32,
    pub armor: f32,
    pub circle: f32,
    pub keep: f32,
    pub stride: f32,
    pub blade: [f32; 2],
    pub boss: bool,
    pub leader: bool,
    pub wit: i32,
    pub attacks: &'static [Attack],
}
pub struct Lair {
    pub kind: &'static str,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub camp: &'static str,
    pub tier: i32,
    pub post: &'static str,
    pub facing: f32,
    pub boss: bool,
    pub name: &'static str,
}
#[derive(Clone, Copy)]
pub struct Skill {
    pub name: &'static str,
    pub icon: &'static str,
    pub cost: f32,
    pub cd: f32,
    pub desc: &'static str,
    pub support: bool,
    pub ult: bool,
    pub instant: bool,
    pub passive: bool,
}
pub struct ClassDef {
    pub id: &'static str,
    pub name: &'static str,
    pub tagline: &'static str,
    pub role: &'static str,
    pub difficulty: u32,
    pub about: &'static str,
    pub hp: f32,
    pub speed: f32,
    pub stance: &'static str,
    pub blade: [f32; 2],
    pub trail: u32,
    pub armor: f32,
    pub sturdy: bool,
    pub guard_walk: f32,
    pub res: &'static str,
    pub res_colour: u32,
    pub res_max: f32,
    pub res_start: f32,
    pub regen: f32,
    pub rest: f32,
    pub basic: Skill,
    pub dodge: Skill,
    pub craft: &'static str,
    pub weapons: &'static [&'static str],
    pub armours: &'static [&'static str],
}
pub struct Tome {
    pub id: &'static str,
    pub k: &'static str,
    pub cls: &'static str,
    pub skill: Skill,
    pub slots: &'static [&'static str],
    pub brew: &'static str,
    pub master: &'static str,
    pub gold: u32,
    pub lv: u32,
    pub prac: u32,
}
pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub colour: u32,
    pub desc: &'static str,
    pub price: u32,
    pub sell: u32,
    pub heal: f32,
    pub food: f32,
    pub drink: f32,
    pub buff: (&'static str, f32),
    pub also: (&'static str, f32),
    pub raw: bool,
    pub cook: &'static str,
    pub fish: bool,
    /// Drunk with an effect of its own.
    pub uses: bool,
    pub heals: bool,
    pub big: bool,
    pub lv: u32,
}
#[derive(Clone, Copy)]
pub struct Job {
    pub id: u32,
    pub title: &'static str,
    pub npc: &'static str,
    pub text: &'static str,
    pub action: &'static str,
    pub key: &'static str,
    pub n: u32,
    pub gold: u32,
    pub rank: &'static str,
    pub lv: u32,
    pub k: f32,
}
pub struct Recipe {
    pub id: &'static str,
    pub need: &'static [(&'static str, u32)],
    pub lv: u32,
    pub n: u32,
    /// Can be made over an open fire.
    pub simple: bool,
}

pub fn kind(id: &str) -> &'static Kind {
    TYPES.iter().find(|t| t.id == id).unwrap_or(&TYPES[0])
}
pub fn class(id: &str) -> &'static ClassDef {
    CLASSES.iter().find(|c| c.id == id).unwrap_or(&CLASSES[0])
}
pub const EXTRA_SLOTS: [&str; 7] = ["f1", "f2", "f3", "f4", "f5", "f6", "f7"];
pub const BINDINGS: [&str; 16] = ["rmb", "z", "x", "c", "r", "g", "v", "t", "q", "f1", "f2", "f3", "f4", "f5", "f6", "f7"];
/// Equipment actions are independent of learned spells and birth gifts.
/// The historical hunter.rmb id still denotes the learnable Triple Shot.
pub fn secondary(cls: &str) -> &'static str {
    match cls {
        "hunter" => "hunter.knife",
        "knight" => "knight.rmb",
        "smith" => "smith.rmb",
        "mage" => "mage.rmb",
        "alchemist" => "alchemist.swap",
        _ => "swordsman.rmb",
    }
}
impl Tome {
    /// The keys it may lie on: any of them, but for the two of the mouse. Those that suit it best come first, and that is
    /// where it goes when it is learned and they are free.
    pub fn bindings(&self) -> impl Iterator<Item = &'static str> + '_ {
        let active = !self.slots.is_empty() && !self.skill.passive && self.id != secondary(self.cls);
        let rest = EXTRA_SLOTS.into_iter().chain(BINDINGS).enumerate().filter(|(i, k)| *i < EXTRA_SLOTS.len() || !EXTRA_SLOTS.contains(k)).map(|k| k.1);
        self.slots.iter().copied().chain(rest.filter(|k| !self.slots.contains(k))).filter(move |k| active && *k != "rmb" && *k != "lmb")
    }
}
pub fn tome(id: &str) -> Option<&'static Tome> {
    LIBRARY.iter().find(|t| t.id == id)
}
/// Goods by name. Potions may carry a grade: `potion~2` is a fine one.
pub fn item(id: &str) -> Option<&'static Item> {
    let base = id.split('~').next().unwrap_or(id);
    static ENERGY: Item = Item { id:"energy", name:"Energy Potion", kind:"potion", colour:0xe79131, desc:"Restores 55 energy immediately.", price:26, sell:13, heal:0., food:0., drink:5., buff:("",0.), also:("",0.), raw:false, cook:"", fish:false, uses:true, heals:false, big:false, lv:0 };
    if base == "energy" { return Some(&ENERGY); }
    ITEMS.iter().find(|i| i.id == base)
}
pub const GRADES: [(&str, f32, f32); 4] = [("Watery ", 0.65, 0.55), ("", 1.0, 1.0), ("Fine ", 1.35, 1.8), ("Masterwork ", 1.8, 3.4)];
pub fn grade_of(id: &str) -> usize {
    id.split_once('~').and_then(|g| g.1.parse().ok()).unwrap_or(1)
}
/// Stable wardrobe IDs, names, prices and the two fabric dyes.
pub const GARMENTS: [(&str, &str, u32, u32, u32); 4] = [
    ("iris", "Iris evening gown", 95, 0x503869, 0xe7bd82),
    ("fern", "Fern ranger leathers", 75, 0x295449, 0xae7849),
    ("tide", "Tidewater coat", 55, 0x234567, 0x82c4bd),
    ("wine", "Wine-red travel suit", 40, 0x813647, 0xd6a457),
];

/// What a piece of clothing costs at a draper's. Before the maker’s markup. They are written `closet.top.24.983957`:
/// what sort, which one and in which colour, and somebody who owns one has a number under that name.
pub fn cloth_price(id: &str) -> Option<u32> {
    let mut l = id.strip_prefix("closet.")?.split('.');
    let (kind, n, colour) = (l.next()?, l.next()?, l.next()?);
    let (base, most) = match kind {
        "top" => (35, 42),
        "jacket" => (60, 7),
        "bottom" => (30, 15),
        "legs" => (12, 7),
        "shoes" => (28, 17),
        "cape" => (70, 2),
        "scarf" => (18, 2),
        _ => return None,
    };
    let k = n.parse::<u32>().ok().filter(|k| *k <= most && k.to_string() == n)?;
    (l.next().is_none() && colour.len() == 6 && colour.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))).then_some(base + k * 7 % 5 * 6)
}

/// Smithed goods are written `w.knight.3` or `a.mage.5`: what, for whom and which tier.
pub fn gear_of(id: &str) -> Option<(char, &'static ClassDef, usize)> {
    let mut p = id.split('.');
    let slot = p.next()?.chars().next()?;
    let cls = p.next()?;
    let t = p.next()?.parse().ok()?;
    if !matches!(slot,'w'|'a') || t>=COST.len() || class(cls).id!=cls || id!=format!("{slot}.{cls}.{t}"){return None}
    Some((slot, class(cls), t))
}
pub fn item_name(id: &str) -> String {
    if let Some((_,name))=crate::equipment::TOOLS.iter().find(|t|t.0==id){return (*name).into()}
    if id == "tent" { return "Tent".into(); }
    if id == "campfire" { return "Campfire".into(); }
    if id == "waterskin" { return "Waterskin".into(); }
    if let Some(g) = id.strip_prefix("wardrobe.") { return GARMENTS.iter().find(|q| q.0 == g).map_or("Your own clothes", |q| q.1).into(); }
    if let Some((slot, c, t)) = gear_of(id) {
        return if slot == 'w' { c.weapons[t] } else { c.armours[t] }.into();
    }
    item(id).map_or(id.into(), |i| format!("{}{}", GRADES[grade_of(id)].0, i.name))
}
pub fn item_desc(id: &str) -> String {
    if id == "tent" { return "Pack up nearby within two hours or lose the tent.".into(); }
    if id == "campfire" { return "Place outdoors for warmth and cooking.".into(); }
    if id == "waterskin" { return "Drink from it on the way. Refill at a lake or well.".into(); }
    if id.starts_with("wardrobe.") { return "Full outfit.".into(); }
    if let Some((slot, c, t)) = gear_of(id) {
        return format!("Rank {} {} for a {}.", crate::equipment::tier(t), if slot == 'w' { "weapon" } else { "armour" }, c.name);
    }
    let Some(i) = item(id) else { return String::new() };
    match grade_of(id) {
        0 => format!("{} Thin stuff: a third weaker.", i.desc),
        1 => i.desc.into(),
        g => format!("{} {} % stronger.", i.desc, ((GRADES[g].1 - 1.0) * 100.0).round()),
    }
}
/// The base worth of something, before anyone haggles.
pub fn worth(id: &str) -> u32 {
    if let Some((_, _, t)) = gear_of(id) {
        return (COST[t] as f32 * 0.42).round() as u32;
    }
    item(id).map_or(0, |i| if id.contains('~') { ((i.sell as f32 * GRADES[grade_of(id)].2).round() as u32).max(2) } else { i.sell })
}
pub fn price(id: &str) -> u32 {
    item(id).map_or(0, |i| if id.contains('~') { (i.price as f32 * GRADES[grade_of(id)].2).round() as u32 } else { i.price })
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Who {
    #[default]
    None,
    /// Someone who fights with skills: the hero, companions, rivals, and helpers they call.
    Man(u32),
    Foe(u32),
    Folk(u32),
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Elem {
    #[default]
    None,
    Fire,
    Ice,
    Shock,
    Acid,
}
