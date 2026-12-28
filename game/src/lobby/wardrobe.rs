//! The fitting room. Browsing by class never changes the hero's profession.
use super::*;

const ALL: u8 = 0;
const SET: u8 = 1;
const TOP: u8 = 2;
const BOTTOM: u8 = 3;
const LEG: u8 = 4;
const SHOE: u8 = 5;
const DYE: u8 = 6;
const UNDER: u8 = 7;
const BRA: u8 = 8;
const BRIEF: u8 = 9;
const JACKET: u8 = 10;
const CAPE: u8 = 11;
const SCARF: u8 = 12;
const BASE_STYLES: [&[&str]; 3] = [
    &["Plum cotton", "Rose lace", "Midnight satin", "Ivory ribbon", "Athletic", "Garnet lingerie", "Jade petal", "Midnight wrap", "Onyx sheer", "Rose sheer", "Lagoon sheer"],
    &["Bralette", "Lace plunge", "Balconette", "Triangle bra", "Sports bra", "Longline lace", "Jade petal bra", "Midnight wrap bra", "Onyx sheer bra", "Rose sheer bra", "Lagoon sheer bra"],
    &["Classic briefs", "Lace thong", "Satin bikini", "G-string", "Boyshorts", "High-waist lace", "Jade lace", "Midnight lace", "Onyx sheer briefs", "Rose sheer briefs", "Lagoon sheer briefs"],
];
const PAGE: usize = 6;
const TYPES: List = &[(ALL, "All"), (SET, "Sets"), (TOP, "Tops"), (JACKET, "Jackets"), (BOTTOM, "Bottoms"), (LEG, "Legwear"), (SHOE, "Shoes"), (UNDER, "Underwear"), (CAPE, "Capes"), (SCARF, "Scarves"), (DYE, "Fit & wind")];
const EMPTY: [u8; 4] = [BASE, BASE, 0, 5];

/// Only for the mannequin after its outfit has been selected. Never saved.
pub(crate) fn studio_lining(w: &mut Wear) {
    w.chosen = true;
    w.bra = true;
    w.briefs = true;
    w.lingerie = [u8::MAX; 2];
}

pub(super) fn base_layer(underwear: bool) -> Wear {
    Wear { chosen: true, own: 2, top: BASE, bottom: BASE, legs: 0, shoes: 5, bra: underwear, briefs: underwear, ..Default::default() }
}

#[derive(Default)]
pub(super) struct Browser {
    kind: u8,
    class: u8,
    fit: u8,
    filters: bool,
    page: usize,
    motion: u8,
    breeze: u8,
    layer: u8,
    variants: Option<Item>,
}
impl Browser {
    pub(super) fn wind(&self, time: f32) -> Vec3 {
        let amplitude = [1., 0., 8., 24.][self.breeze as usize];
        v3(0.4 + 0.22 * (time * 0.6).sin(), 0., 0.2) * amplitude
    }
    pub(super) fn speed(&self) -> f32 {
        [0., 2.8, 6.4][self.motion as usize]
    }
}

// One coordinated, separable look for each profession. The first item
// in each slot is worn in the set. The others are alternatives in the shop.
struct Collection {
    id: &'static str,
    name: &'static str,
    pieces: [&'static [u8]; 4],
    mens: [u8; 4],
    accent: u32,
}
const SETS: [Collection; 6] = [
    Collection { id: "swordsman", name: "Rose duelist", pieces: [&[24, 41, 39, 0, 3, 5, 16, 23, 10, 25, 27, 29], &[0, 1, 2, 6, 13], &[1, 2, 6], &[0, 3, 9, 11]], mens: [10, 6, 0, 0], accent: 0x983957 },
    Collection { id: "knight", name: "Dawn guard", pieces: [&[7, 42, 36, 37, 2, 14, 19, 1, 26, 30], &[10, 3, 11], &[5, 1], &[2, 1, 8, 10]], mens: [1, 11, 0, 1], accent: 0x704055 },
    Collection { id: "hunter", name: "Briar scout", pieces: [&[8, 38, 4, 6, 12, 20, 26, 28, 29], &[13, 6, 7, 9], &[6, 5, 0], &[1, 0, 4, 12]], mens: [8, 6, 0, 1], accent: 0x63402d },
    Collection { id: "mage", name: "Starfall", pieces: [&[13, 40, 35, 36, 37, 3, 5, 9, 14, 18, 22, 25, 27, 30], &[4, 2, 5, 8, 12], &[7, 3, 4], &[3, 4, 8, 13]], mens: [9, 11, 0, 4], accent: 0x8770ad },
    Collection { id: "alchemist", name: "Amber vial", pieces: [&[17, 35, 38, 0, 1, 9, 11, 21, 28, 30], &[1, 4, 8, 11, 12], &[3, 2, 7], &[0, 3, 9, 11]], mens: [9, 11, 0, 0], accent: 0x316763 },
    Collection { id: "smith", name: "Ember forge", pieces: [&[19, 8, 10, 15, 21, 26, 29], &[3, 6, 7, 11], &[5, 4, 0], &[0, 1, 10, 11, 13]], mens: [1, 11, 0, 0], accent: 0x492f37 },
];
impl Collection {
    fn outfit(&self, female: bool) -> [u8; 4] {
        if female { self.pieces.map(|p| p[0]) } else { self.mens }
    }
    fn has(&self, slot: usize, id: u8) -> bool {
        self.pieces[slot].contains(&id) || self.mens[slot] == id
    }
}

#[derive(Clone, Copy)]
struct Item {
    kind: u8,
    id: u8,
    name: &'static str,
}
fn slots(w: Wear) -> [u8; 4] {
    [w.top, w.bottom, w.legs, w.shoes]
}
fn lists(female: bool) -> [List; 4] {
    let i = !female as usize;
    [TOPS[i], BOTTOMS[i], if female { LEGS } else { &[] }, SHOES[i]]
}
fn catalogue(female: bool, kind: u8, filter: u8, profession: &str) -> Vec<Item> {
    let mut items = Vec::new();
    let collection = filter.checked_sub(1).map(|i| &SETS[i as usize]);
    if matches!(kind, ALL | SET) {
        for (i, c) in SETS.iter().enumerate() {
            if filter == 0 || filter == i as u8 + 1 {
                items.push(Item { kind: SET, id: i as u8 + 2, name: c.name });
            }
        }
        if collection.is_none_or(|c| c.id == profession) {
            items.push(Item { kind: SET, id: 0, name: "My class uniform" });
        }
        items.push(Item { kind: SET, id: 1, name: "Festival regalia" });
    }
    for (i, list) in lists(female).into_iter().enumerate() {
        let slot = TOP + i as u8;
        if kind != ALL && kind != slot {
            continue;
        }
        for &(id, name) in list {
            if collection.is_none_or(|c| c.has(i, id)) {
                items.push(Item { kind: slot, id, name });
            }
        }
    }
    if matches!(kind, ALL | JACKET) {
        for (id,name) in [(1,"Cropped bolero"),(2,"Ranger jacket"),(3,"Open riding coat"), (4,"Sunwatch vest"), (5,"Mariner reefer"), (6,"Duelist doublet"), (7,"Frostvale greatcoat")] {
            items.push(Item {kind:JACKET, id, name});
        }
    }
    for (slot, names) in [(CAPE, ["Scout mantle", "Royal cloak"]), (SCARF, ["Silk neckerchief", "Winter scarf"])] {
        if kind == ALL || kind == slot {
            for (i, name) in names.into_iter().enumerate() {
                items.push(Item { kind: slot, id: i as u8 + 1, name });
            }
        }
    }
    if female && matches!(kind, ALL | UNDER | BRA | BRIEF) {
        let rack = kind.max(UNDER);
        for (id, name) in BASE_STYLES[(rack - UNDER) as usize].iter().enumerate() {
            items.push(Item { kind: rack, id: id as u8, name });
        }
    }
    items
}
impl Item {
    fn worn(self, look: &Look) -> bool {
        let w = look.wear;
        match self.kind {
            CAPE => return w.cape.is_some() && w.cape_cut == self.id,
            SCARF => return w.scarf.is_some() && w.scarf_cut == self.id,
            JACKET => return w.jacket == self.id,
            UNDER => return w.bra && w.briefs && w.lingerie == [self.id; 2],
            BRA | BRIEF => return (if self.kind == BRA {w.bra} else {w.briefs}) && w.lingerie[(self.kind - BRA) as usize] == self.id,
            _ => {}
        }
        if self.kind != SET {
            return w.own == 2 && slots(w)[(self.kind - TOP) as usize] == self.id;
        }
        if self.id < 2 {
            return w.own == self.id;
        }
        w.own == 2 && slots(w) == SETS[(self.id - 2) as usize].outfit(look.build.female)
    }
    fn fabrics(self) -> &'static [u32] {
        match self.kind {
            LEG if self.id == 0 => &[],
            SHOE if self.id == 5 => &[],
            LEG => &LEGC,
            SHOE => &SHOEC,
            TOP | JACKET | BOTTOM | CAPE | SCARF => &CLOTH,
            _ => &[],
        }
    }
    fn fabric(self, l: &mut Look) -> Option<&mut Rgb> {
        let w = &mut l.wear;
        Some(match self.kind {
            TOP => &mut l.main,
            JACKET => w.jacket_colour.get_or_insert(w.accent),
            BOTTOM => &mut w.accent,
            LEG => &mut w.leg,
            SHOE => &mut w.shoe,
            CAPE => w.cape.as_mut()?,
            SCARF => w.scarf.as_mut()?,
            _ => return None,
        })
    }
    /// A fixed model per cut keeps dye changes and slider drags out of the
    /// portrait queue. Only the large mirror uses the player's live measurements.
    fn picture(self, ui: &mut Ui, stage: &mut Stage, r: Rect, cls: usize, female: bool, fabric: Option<u32>) {
        let key = self.card(cls, female, fabric);
        if ui.has_picture(&key) {
            ui.picture(r, &key, [0., 1., 1., 0.], [1.; 4]);
            return;
        }
        // Colour is visible immediately while the portrait is being made.
        ui.fill(r, tint(0xe4d8bd, 1.));
        ui.icon(r.inset(10.), self.icon(), 2.8, tint(fabric.unwrap_or(INK), 1.));
        if let Some(c) = fabric {
            ui.fill(rect(r.x + 3., r.y + r.h - 7., r.w - 6., 4.), tint(c, 1.));
        }
        if !stage.busy() { self.wish(stage, &key, cls, female, fabric); }
    }
    fn card(self, cls: usize, female: bool, fabric: Option<u32>) -> String {
        format!("card.rack.{female}.{}.{fabric:?}.{}.{}", if self.kind == SET { cls } else { 0 }, self.kind, self.id)
    }
    fn wish(self, stage: &mut Stage, key: &str, cls: usize, female: bool, fabric: Option<u32>) {
        let mut sample = Look {
            build: Build { female, ..Default::default() },
            style: if female { hair::Style::Bob } else { hair::Style::Short },
            wear: base_layer(true),
            ..Default::default()
        };
        let crop = match (self.kind, self.id) {
            (SET | UNDER, _) => Shot2::Ensemble,
            (CAPE, _) => Shot2::Back,
            (BRA | SCARF, _) => Shot2::Upper,
            (BRIEF, _) => Shot2::Waist,
            (TOP, 35 | 36) | (JACKET, 3 | 7) => Shot2::Ensemble,
            (TOP | JACKET, _) => Shot2::Upper,
            (SHOE, _) => Shot2::Feet,
            (BOTTOM, 0..=4 | 6..=10 | 13) => Shot2::Waist,
            _ => Shot2::Lower,
        };
        if self.kind == LEG || self.kind == SHOE {
            sample.wear.bottom = 6;
        }
        if matches!(self.kind, JACKET | CAPE | SCARF) {
            sample.wear.top = 10;
            sample.wear.bottom = 11;
        }
        try_on(&mut sample, cls, self);
        if let Some(c) = fabric {
            if let Some(slot) = self.fabric(&mut sample) { *slot = hex(c); }
        }
        let mut worn = fighter::attire(&sample, CLASSES[cls].id, 0);
        worn.wear.slung = 0;
        if !matches!(self.kind, UNDER | BRA | BRIEF) {
            studio_lining(&mut worn.wear);
        }
        stage.want(key, &worn, "", 0, crop);
    }
    fn icon(self) -> &'static str {
        match (self.kind, self.id) {
            (CAPE, _) => "M11 5Q16 10 21 5L28 26Q16 30 4 26ZM11 5L8 24M21 5L24 24",
            (SCARF, _) => "M6 6Q16 10 26 6V12Q16 16 6 12ZM12 14L9 26L15 28L18 14",
            (UNDER | BRA | BRIEF, _) => "M4 13L9 5L16 10L23 5L28 13L24 16H8ZM5 20L16 23L27 20L18 29H14Z",
            (SET, _) => "M5 8L12 4L16 9L20 4L27 8L24 15L21 13L21 19L25 28H7L11 19V13L8 15ZM11 18H21M14 13H18",
            (TOP, 2 | 5 | 7 | 14 | 16 | 19 | 25 | 26) => "M7 6Q10 3 16 8Q22 3 25 6L22 18L24 25L16 29L8 25L10 18ZM13 11L19 15L13 19L19 23M19 11L13 15L19 19L13 23",
            (JACKET, _) => "M4 23L6 8L12 5L16 11L20 5L26 8L28 23H24L22 15V27H18L16 11L14 27H10V15L8 23Z",
            (TOP, _) => "M4 10L11 5Q16 12 21 5L28 10L25 16L22 14V27H10V14L7 16ZM10 23H22",
            (BOTTOM, 11) => "M8 4H24L25 28H18L16 13L14 28H7ZM8 9H24",
            (BOTTOM, 6 | 7 | 9) => "M7 8H25L28 24H18L16 18L14 24H4ZM7 12H25",
            (BOTTOM, _) => "M10 6H22L28 25Q16 29 4 25ZM9 10H23M14 10L11 26M18 10L21 26",
            (LEG, _) => "M9 4H23L21 21L13 28Q5 29 8 24L13 19ZM10 9H22",
            _ => "M7 4H20L18 17L27 22V27H6L8 18ZM8 9H19M7 23H27",
        }
    }
}

/// One piece of clothing in one colour, as it lies in the bag or hangs in a shop. A whole suit is one piece as well.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cloth {
    kind: u8,
    id: u8,
    pub colour: u32,
}
/// A hat or a helmet.
const HEAD: u8 = 13;
/// What each sort is called in the books, where it is worn, and what the shop calls all of them.
const SORTS: [(u8, &str, &str, &str); 9] = [
    (SET, "suit", "Outfit", ""), (HEAD, "head", "Head", ""), (TOP, "top", "Top", "Tops"), (JACKET, "jacket", "Jacket", "Jackets"), (BOTTOM, "bottom", "Bottom", "Bottoms"),
    (LEG, "legs", "Legwear", "Legwear"), (SHOE, "shoes", "Shoes", "Shoes"), (CAPE, "cape", "Cape", "Capes"), (SCARF, "scarf", "Scarf", "Scarves"),
];
fn number(c: Rgb) -> u32 {
    (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32
}
impl Cloth {
    /// The name it goes by in the books: `closet.top.24.983957`.
    pub fn key(self) -> String {
        format!("closet.{}.{}.{:06x}", SORTS.iter().find(|s| s.0 == self.kind).unwrap().1, self.id, self.colour)
    }
    pub fn read(key: &str) -> Option<Cloth> {
        let mut l = key.strip_prefix("closet.")?.split('.');
        let kind = l.next()?;
        let kind = SORTS.iter().find(|s| s.1 == kind)?.0;
        Some(Cloth { kind, id: l.next()?.parse().ok()?, colour: u32::from_str_radix(l.next()?, 16).ok()? })
    }
    pub fn dyed(self, colour: u32) -> Cloth {
        Cloth { colour, ..self }
    }
    /// Where on the body it goes.
    pub fn place(self) -> &'static str {
        SORTS.iter().find(|s| s.0 == self.kind).unwrap().2
    }
    fn item(self, female: bool) -> Item {
        let name = match (self.kind, self.id) {
            (HEAD, 0) => "Hat",
            (HEAD, _) => "Helmet",
            (SET, 0) => "The clothes of your class",
            (CAPE, 0) => "Plain cape",
            (SCARF, 0) => "Plain scarf",
            _ => catalogue(female, self.kind, 0, "").into_iter().find(|i| i.kind == self.kind && i.id == self.id).map_or("A piece of clothing", |i| i.name),
        };
        Item { kind: self.kind, id: self.id, name }
    }
    pub fn name(self, female: bool) -> &'static str {
        self.item(female).name
    }
    pub fn icon(self) -> &'static str {
        if self.kind == HEAD { "M4 23H28L22 20L18 6Q16 3 14 6L10 20ZM10 20H22" } else { self.item(true).icon() }
    }
    /// Takes it off. Whoever has nothing else on has their underwear.
    pub fn take_off(self, l: &mut Look) {
        let w = &mut l.wear;
        match self.kind {
            SET => {
                let (cape, scarf) = ((w.cape, w.cape_cut), (w.scarf, w.scarf_cut));
                *w = Wear { lingerie: w.lingerie, hat: w.hat, hold: w.hold, show: w.show, ..base_layer(true) };
                ((w.cape, w.cape_cut), (w.scarf, w.scarf_cut)) = (cape, scarf);
            }
            HEAD => (w.hat, l.extra.helm) = (false, false),
            TOP => w.top = BASE,
            BOTTOM => w.bottom = BASE,
            LEG => w.legs = 0,
            SHOE => w.shoes = 5,
            JACKET => w.jacket = 0,
            CAPE => (w.cape, w.cape_cut) = (None, 0),
            _ => (w.scarf, w.scarf_cut) = (None, 0),
        }
        decent(&mut l.wear);
    }
    /// Puts it on, in place of whatever cannot be worn together with it.
    pub fn put_on(self, l: &mut Look) {
        if matches!(self.kind, TOP | BOTTOM | LEG | SHOE | JACKET) && (l.wear.own != 2 || !l.wear.chosen) {
            // under a suit there is always something plain to go with whatever comes instead of it
            Cloth { kind: SET, ..self }.take_off(l);
            for p in PLAIN { p.put_on(l); }
        }
        let c = hex(self.colour);
        let w = &mut l.wear;
        w.chosen = true;
        match self.kind {
            SET => {
                Cloth { kind: SET, ..self }.take_off(l);
                l.wear.own = self.id.min(1);
                l.main = c;
            }
            HEAD if self.id == 0 => w.hat = true,
            HEAD => l.extra.helm = true,
            CAPE => (w.cape, w.cape_cut) = (Some(c), self.id),
            SCARF => (w.scarf, w.scarf_cut) = (Some(c), self.id),
            JACKET => {
                // long coats and robes leave no room for one
                if matches!(w.top, 8 | 9 | 35 | 36) { w.top = BASE; }
                (w.jacket, w.jacket_colour) = (self.id, Some(c));
            }
            TOP => {
                if matches!(self.id, 8 | 9 | 35 | 36) { w.jacket = 0; }
                (w.top, l.main) = (self.id, c);
            }
            BOTTOM => {
                // a jacket without a colour of its own has that of the trousers
                if w.jacket > 0 { w.jacket_colour.get_or_insert(w.accent); }
                (w.bottom, w.accent) = (self.id, c);
            }
            LEG => (w.legs, w.leg) = (self.id, c),
            _ => (w.shoes, w.shoe) = (self.id, c),
        }
        decent(&mut l.wear);
    }
}
/// A shirt, trousers and boots, which everybody has.
pub const PLAIN: [Cloth; 3] = [Cloth { kind: TOP, id: 10, colour: 0xd8dcd4 }, Cloth { kind: BOTTOM, id: 11, colour: 0x4a3f38 }, Cloth { kind: SHOE, id: 0, colour: 0x6d4634 }];
/// Nobody goes naked through a town.
fn decent(w: &mut Wear) {
    w.bra |= w.top == BASE;
    w.briefs |= w.bottom == BASE;
}
/// Everything somebody has on, piece by piece.
pub fn worn(l: &Look) -> Vec<Cloth> {
    let w = l.wear;
    let one = |kind, id, c: Rgb| Cloth { kind, id, colour: number(c) };
    let mut out = Vec::new();
    if w.own != 2 || !w.chosen {
        out.push(one(SET, w.own.min(1), l.main));
    } else {
        if w.top != BASE { out.push(one(TOP, w.top, l.main)); }
        if w.jacket > 0 { out.push(one(JACKET, w.jacket, w.jacket_colour.unwrap_or(w.accent))); }
        if w.bottom != BASE { out.push(one(BOTTOM, w.bottom, w.accent)); }
        if w.legs > 0 { out.push(one(LEG, w.legs, w.leg)); }
        if w.shoes != 5 { out.push(one(SHOE, w.shoes, w.shoe)); }
    }
    if let Some(c) = w.cape { out.push(one(CAPE, w.cape_cut, c)); }
    if let Some(c) = w.scarf { out.push(one(SCARF, w.scarf_cut, c)); }
    if w.hat { out.push(one(HEAD, 0, hex(0x6b5a8a))); }
    if l.extra.helm { out.push(one(HEAD, 1, hex(0xb4bfcc))); }
    out
}
/// The sorts a shop has for somebody: a number to ask for them by, and what they are called.
pub fn sorts(female: bool) -> Vec<(u8, &'static str)> {
    SORTS.iter().filter(|s| !s.3.is_empty() && (female || s.0 != LEG)).map(|s| (s.0, s.3)).collect()
}
/// Everything of one sort, each in the colour it hangs there in, or all in the same.
pub fn hangs(female: bool, sort: u8, colour: Option<u32>) -> Vec<Cloth> {
    catalogue(female, sort, 0, "").into_iter().filter(|i| i.kind == sort && !i.fabrics().is_empty()).map(|i| {
        let l = i.fabrics();
        Cloth { kind: i.kind, id: i.id, colour: colour.filter(|c| l.contains(c)).unwrap_or(l[i.id as usize % l.len()]) }
    }).collect()
}
pub fn colours(c: Cloth) -> &'static [u32] {
    c.item(true).fabrics()
}
/// The name of its picture, which is taken as soon as there is time for it.
pub fn picture(stage: &mut Stage, ui: &Ui, c: Cloth, female: bool) -> String {
    let item = c.item(female);
    let key = item.card(0, female, Some(c.colour));
    if !ui.has_picture(&key) && !stage.busy() {
        item.wish(stage, &key, 0, female, Some(c.colour));
    }
    key
}
pub fn picture_name(c: Cloth, female: bool) -> String {
    c.item(female).card(0, female, Some(c.colour))
}
fn try_on(look: &mut Look, cls: usize, item: Item) {
    let selected = item.worn(look);
    let female = look.build.female;
    let w = &mut look.wear;
    if item.kind == CAPE {
        w.cape_cut = if selected { 0 } else { item.id };
        w.cape = (!selected).then(|| hex(CLOTH[item.id as usize]));
    } else if item.kind == SCARF {
        w.scarf_cut = if selected { 0 } else { item.id };
        w.scarf = (!selected).then(|| hex(CLOTH[item.id as usize]));
    } else if item.kind == JACKET {
        w.jacket = if selected { 0 } else { item.id };
        if w.jacket > 0 && w.own != 2 { w.own = 2; w.top = 10; w.bottom = 11; }
        if w.jacket > 0 && matches!(w.top,8|9|35|36) { w.top = 10; }
    } else if item.kind == UNDER {
        w.bra = true; w.briefs = true;
        w.lingerie = [item.id; 2];
    } else if matches!(item.kind, BRA | BRIEF) {
        if item.kind == BRA { w.bra = true; } else { w.briefs = true; }
        w.lingerie[(item.kind - BRA) as usize] = item.id;
    } else if item.kind == SET {
        let collection = item.id.checked_sub(2).map(|n| &SETS[n as usize]);
        let id = collection.map_or(CLASSES[cls].id, |c| c.id);
        let (coat, cape, scarf) = dyes(id);
        *w = Wear { lingerie: w.lingerie, briefs: w.briefs, ..base_layer(w.bra) };
        w.own = item.id.min(2);
        w.cape = cape.map(hex);
        w.scarf = scarf.map(hex);
        w.hat = id == "mage" && id == CLASSES[cls].id;
        look.extra.helm = false;
        look.main = hex(coat);
        look.second = hex(cape.unwrap_or(0x3a3547));
        if let Some(c) = collection {
            [w.top, w.bottom, w.legs, w.shoes] = c.outfit(female);
            w.accent = hex(c.accent);
            w.shoe = hex(c.accent).lit(0.82);
        }
    } else {
        w.own = 2;
        if item.kind == TOP && matches!(item.id,8|9|35|36) { w.jacket = 0; }
        let i = (item.kind - TOP) as usize;
        let mut pieces = slots(*w);
        pieces[i] = if selected { EMPTY[i] } else { item.id };
        [w.top, w.bottom, w.legs, w.shoes] = pieces;
    }
}

impl Maker {
    pub(super) fn rack(&mut self, ui:&mut Ui, x:f32, y:&mut f32,w:f32) {
        let female=self.look.build.female;
        let b=&mut self.closet;
        if !female && b.kind==LEG { b.kind=ALL; b.page=0; }
        let labels=TYPES.iter().filter(|(k,_)| female || *k!=LEG);
        let pitch=(w+4.)/4.;
        for (i,&(kind,label)) in labels.enumerate() {
            let q=rect(x+(i%4) as f32*pitch,*y+10.+(i/4) as f32*34.,pitch-4.,30.);
            let active=b.kind==kind;
            let over=ui.over(q);
            ui.panel(q,3.,tint(if active {0x302f53} else if over {0xfff4d8} else {PAPER2},1.));
            ui.text(q.x+q.w*0.5,q.y+20.,BOLD,13.,Align::Mid,tint(if active {GOLD}else{INK},1.),label);
            if ui.pressed(q) {
                b.kind=kind; b.page=0; b.variants=None; b.fit=0;
                self.roll=0.; self.mix=None;
            }
        }
        *y+=116.;
        ui.fill(rect(x,*y,w,1.),tint(INK,0.18));
    }
    pub(super) fn clothes(&mut self, ui:&mut Ui,stage:&mut Stage,x:f32,y:&mut f32,w:f32) {
        let female=self.look.build.female;
        let b=&mut self.closet;
        if b.kind==DYE {
            title(ui,x,y,"Movement");
            if let Some(v)=seg(ui,x,y,w,&[(0,"Stand"),(1,"Walk"),(2,"Run")],b.motion) {b.motion=v;}
            title(ui,x,y,"Wind");
            if let Some(v)=seg(ui,x,y,w,&[(1,"Still"),(0,"Breeze"),(2,"Wind"),(3,"Storm")],b.breeze) {b.breeze=v;}
        }
        if b.kind!=UNDER && text_button(ui,rect(x+w-129.,*y,129.,32.),"Remove outfit",false,1.) {
            let old=self.look.wear;
            self.look.wear=Wear {lingerie:old.lingerie,briefs:old.briefs,..base_layer(old.bra)};
            self.look.extra.helm=false;
            b.variants=None;
        }
        if b.kind!=UNDER {
            if matches!(b.kind,ALL|SET|TOP|BOTTOM|LEG|SHOE) && text_button(ui,rect(x,*y,149.,32.),
                if b.filters {"Hide class styles"} else if b.class>0 {"Class filter on"} else {"Filter by class"},false,1.) {
                b.filters=!b.filters;
            }
            *y+=36.;
        }
        if b.kind == DYE {
            self.tailoring(ui, x, y, w);
            return;
        }
        if female && b.kind == TOP {
            *y += 8.;
            if let Some(v) = seg(ui, x, y, w, SHOW[0], self.look.wear.show) {
                self.look.wear.show = v;
            }
        }
        let mut items = if b.kind == UNDER {
            title(ui,x,y,"Underwear");
            let wear=&mut self.look.wear;
            if female && text_button(ui,rect(x,*y,w*0.5-4.,34.),if wear.bra {"Remove bra"} else {"Wear bra"},wear.bra,1.) {wear.bra ^= true;}
            if text_button(ui,rect(x+if female {w*0.5+4.}else{0.},*y,w*0.5-4.,34.),if wear.briefs {"Remove briefs"} else {"Wear briefs"},wear.briefs,1.) {wear.briefs ^= true;}
            *y+=42.;
            if !female {return;}
            if let Some(v) = seg(ui, x, y, w, &[(0, "Matching sets"), (1, "Bras"), (2, "Briefs")], b.layer) {
                b.layer = v; b.page = 0;
            }
            catalogue(female, UNDER + b.layer, 0, CLASSES[self.cls].id)
        } else {
            if b.filters && !matches!(b.kind, CAPE | SCARF | JACKET) {
                title(ui, x, y, "Class style");
                let mut filters = vec![(0, "Any")];
                filters.extend(SETS.iter().enumerate().map(|(i, s)| (i as u8 + 1, class(s.id).name)));
                if let Some(v) = seg(ui, x, y, w, &filters, b.class) {
                    b.class = v;
                    b.page = 0;
                }
            }
            catalogue(female, b.kind, b.class, CLASSES[self.cls].id)
        };
        if matches!(b.kind, TOP | BOTTOM | SHOE) {
            let other = lists(!female)[(b.kind - TOP) as usize];
            if let Some(v) = seg(ui, x, y, w, &[(0, "All cuts"), (1, if female { "Women" } else { "Men" }), (2, "Unisex")], b.fit) {
                b.fit = v;
                b.page = 0;
                b.variants = None;
            }
            if b.fit != 0 {
                items.retain(|i| other.iter().any(|o| o.0 == i.id) == (b.fit == 2));
            }
        }
        if matches!(b.kind, CAPE | SCARF) {
            let cape = b.kind == CAPE;
            let w = &mut self.look.wear;
            if text_button(ui, rect(x, *y + 3., 164., 32.), if cape { "Remove cape" } else { "Remove scarf" }, false, 1.) {
                if cape { w.cape = None; w.cape_cut = 0; }
                else { w.scarf = None; w.scarf_cut = 0; }
                self.dyed = true;
            }
            *y += 38.;
        }
        if let Some(item) = b.variants.filter(|i| i.worn(&self.look) && items.iter().any(|j| i.kind == j.kind && i.id == j.id)) {
            title(ui, x, y, item.name);
            let fabrics = item.fabrics();
            let size = ((w - 16.) / 5.).min(66.);
            for (i, &c) in fabrics.iter().enumerate() {
                let r = rect(x + (i % 5) as f32 * (size + 4.), *y + (i / 5) as f32 * (size + 4.), size, size);
                let current = item.fabric(&mut self.look).is_some_and(|v| *v == hex(c));
                ui.panel(r, 4., tint(if current { INK } else { PAPER2 }, 1.));
                item.picture(ui, stage, r.inset(3.), self.cls, female, Some(c));
                if ui.pressed(r) {
                    if let Some(slot) = item.fabric(&mut self.look) { *slot = hex(c); }
                    self.dyed = true;
                }
            }
            *y += fabrics.len().div_ceil(5) as f32 * (size + 4.) + 6.;
        } else {
            b.variants = None;
        }
        if items.is_empty() {
            note(ui,x,y,w,"No matches. Choose All cuts or clear the class filter.");
            if text_button(ui,rect(x,*y,w,36.),"Clear filters",true,1.) { b.fit=0; b.class=0; b.page=0; }
            *y+=44.;
            return;
        }
        let pages = items.len().div_ceil(PAGE).max(1);
        b.page = b.page.min(pages - 1);
        *y += 9.;
        if pages > 1 {
            if text_button(ui, rect(x, *y, 72., 32.), "Previous", false, 1.) {
                b.page = (b.page + pages - 1) % pages;
            }
            if text_button(ui, rect(x + w - 72., *y, 72., 32.), "Next", false, 1.) {
                b.page = (b.page + 1) % pages;
            }
        }
        let count = format!("{} items   /   {} of {}", items.len(), b.page + 1, pages);
        ui.text(x + w * 0.5, *y + 21., BOLD, 13., Align::Mid, tint(FINE, 1.), &count);
        *y += 40.;
        let width = (w - 8.) * 0.5;
        let mut pick = None;
        let visible = items.iter().skip(b.page * PAGE).take(PAGE);
        let rows = visible.len().div_ceil(2);
        for (i, &item) in visible.enumerate() {
            let r = rect(x + (i % 2) as f32 * (width + 8.), *y + (i / 2) as f32 * 73., width, 66.);
            let active = item.worn(&self.look);
            let over = ui.over(r);
            let ink = if active { PAPER } else { INK };
            ui.panel(r, 5., tint(if active { INK } else if over { 0xf9eccd } else { PAPER2 }, 1.));
            let fabrics = item.fabrics();
            let default = if fabrics.is_empty() { None } else {
                let current = item.fabric(&mut { self.look }).copied();
                let chosen = fabrics.iter().copied().find(|&c| current == Some(hex(c)));
                Some(if active { chosen.unwrap_or(fabrics[0]) } else { fabrics[item.id as usize % fabrics.len()] })
            };
            item.picture(ui, stage, rect(r.x + 5., r.y + 5., 56., 56.), self.cls, female, default);
            let label = match (item.kind, item.id) {
                (SET, n) if n >= 2 => class(SETS[(n - 2) as usize].id).name,
                (SET, _) => "Full outfit",
                (TOP, _) => "Top",
                (CAPE, _) => "Cape",
                (SCARF, _) => "Scarf",
                (JACKET, _) => "Jacket",
                (BOTTOM, _) => "Bottom",
                (LEG, _) => "Legwear",
                (UNDER, _) => "Lingerie",
                (BRA, _) => "Bra",
                (BRIEF, _) => "Briefs",
                _ => "Shoes",
            };
            ui.text(r.x + 68., r.y + 21., BODY, 12., Align::Left, tint(ink, 0.86), label);
            if active {
                ui.icon(rect(r.x + width - 27., r.y + 9., 18., 18.), "M6 17L13 24L26 8", 3., tint(0xf2c989, 1.));
            }
            let area = width - 74.;
            let split = item.name.match_indices(' ').min_by_key(|(i, _)| i.abs_diff(item.name.len() / 2));
            if let Some((at, _)) = split.filter(|_| ui.width(BOLD, 13., item.name) > area) {
                for (line, dy) in [(&item.name[..at], 39.), (&item.name[at + 1..], 55.)] {
                    let size = 13. * (area / ui.width(BOLD, 13., line)).min(1.);
                    ui.text(r.x + 68., r.y + dy, BOLD, size, Align::Left, tint(ink, 1.), line);
                }
            } else {
                ui.text(r.x + 68., r.y + 46., BOLD, 13., Align::Left, tint(ink, 1.), item.name);
            }
            if ui.pressed(r) {
                pick = Some(item);
            }
        }
        *y += rows as f32 * 73.;
        if let Some(item) = pick {
            try_on(&mut self.look, self.cls, item);
            b.variants = None;
            if !item.fabrics().is_empty() && item.worn(&self.look) {
                b.variants = Some(item);
                let fabrics = item.fabrics();
                if let Some(slot) = item.fabric(&mut self.look) {
                    *slot = hex(fabrics[item.id as usize % fabrics.len()]);
                }
                self.dyed = true;
            }
            if item.kind == SET {
                self.dyed = item.id != 0;
            }
        }
        note(ui, x, y, w, if b.kind == UNDER {
            "Select a cut to wear it. Your choices stay on when you change outfits."
        } else {
            "Pick a set or mix pieces. Click a worn piece again to remove it. Class style only filters the rack."
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::outfit::dress_only;

    #[test]
    fn boots_and_hair_are_offered_for_their_intended_builds() {
        for female in [false, true] {
            let shoes = catalogue(female, SHOE, 0, "hunter");
            for id in 8..=13 {
                let fits = id >= 12 || (id < 10) == female;
                assert_eq!(shoes.iter().any(|i| i.id == id), fits);
            }
            for (style, fits) in [(hair::Style::Lob, female), (hair::Style::Quiff, !female), (hair::Style::Tousled, true)] {
                assert_eq!(styles(female).iter().any(|s| s.0 == style), fits);
            }
        }
    }

    #[test]
    fn accessories_and_their_fabrics_are_independent() {
        for female in [false, true] {
            let mut l = Look::default();
            l.build.female = female;
            l.wear = base_layer(true);
            let cape = catalogue(female, CAPE, 0, "hunter")[0];
            let scarf = catalogue(female, SCARF, 0, "hunter")[1];
            try_on(&mut l, 0, cape);
            *cape.fabric(&mut l).unwrap() = hex(CLOTH[5]);
            try_on(&mut l, 0, scarf);
            assert!(cape.worn(&l) && scarf.worn(&l));
            assert_eq!(l.wear.cape, Some(hex(CLOTH[5])));
            assert_eq!(slots(l.wear), EMPTY);
            try_on(&mut l, 0, cape);
            assert!(l.wear.cape.is_none() && scarf.worn(&l));
        }
    }

    #[test]
    fn jackets_keep_the_top_and_bottom_when_toggled() {
        for female in [true,false] {
            let mut look = Look::default();
            look.build.female = female;
            look.wear = base_layer(false);
            look.wear.own = 2;
            look.wear.top = if female {4} else {10};
            look.wear.bottom = 11;
            let original = slots(look.wear);
            let jackets = catalogue(female, JACKET, 0, "mage");
            assert_eq!(jackets.len(),7);
            for item in jackets {
                try_on(&mut look,0,item);
                assert!(item.worn(&look));
                assert_eq!(slots(look.wear),original);
                try_on(&mut look,0,item);
                assert_eq!(look.wear.jacket,0);
                assert_eq!(slots(look.wear),original);
            }
        }
    }
    #[test]
    fn sets_are_separable_and_filters_include_their_pieces() {
        for female in [true, false] {
            for (i, c) in SETS.iter().enumerate() {
                let mut look = Look::default();
                look.build.female = female;
                look.wear = base_layer(true);
                let items = catalogue(female, ALL, i as u8 + 1, "swordsman");
                let set = items[0];
                assert_eq!(set.name, c.name);
                try_on(&mut look, 0, set);
                assert!(set.worn(&look));
                let before = slots(look.wear);
                for (j, &id) in before.iter().enumerate() {
                    if !female && j == 2 { continue; }
                    let piece = *items.iter().find(|t| t.kind == TOP + j as u8 && t.id == id).unwrap();
                    try_on(&mut look, 0, piece);
                    let mut expected = before;
                    expected[j] = EMPTY[j];
                    assert_eq!(slots(look.wear), expected);
                    try_on(&mut look, 0, piece);
                    assert_eq!(slots(look.wear), before);
                    assert!(look.wear.bra);
                }
            }
        }
    }

    #[test]
    fn underwear_can_be_mixed_and_survives_changing_sets() {
        let mut l = Look { wear: base_layer(false), ..Default::default() };
        for (kind, id) in [(UNDER, 1), (BRIEF, 3), (SET, 0)] {
            let item = catalogue(true, kind, 0, "mage")[id];
            try_on(&mut l, 0, item);
            assert!(item.worn(&l));
        }
        assert_eq!(l.wear.lingerie, [1, 3]);
        assert!(l.wear.bra && l.wear.briefs);
        assert_eq!(l.wear.base_layers(), (true, true));
    }

    #[test]
    fn independent_layers_survive_skirts_and_sets() {
        for bra in [true,false] { for briefs in [true,false] {
            let mut l=Look { wear:Wear {bra, briefs, ..base_layer(true)}, ..Default::default() };
            for kind in [BOTTOM,SET,TOP,JACKET] {
                for piece in catalogue(true,kind,0,"mage") {
                    try_on(&mut l,0,piece);
                    assert_eq!(l.wear.base_layers(),(bra,briefs));
                }
            }
        }}
    }

    #[test]
    fn open_regalia_respects_briefs() {
        let b = Body::new(Build::default());
        let hip = b.spot(v3(0., b.at.hip.y - 0.045, 0.08));
        for keep in [true, false] {
            let l = Look { wear: Wear { own: 1, show: 3, ..base_layer(keep) }, ..Default::default() };
            assert_eq!(dress_only(&b, &l).iter().any(|g| !g.trim && (g.edge)(&hip) < 0.), keep);
        }
    }
    #[test]
    fn whatever_is_taken_off_can_be_put_on_again() {
        for female in [true, false] {
            for (sort, name) in sorts(female) {
                let l = hangs(female, sort, None);
                assert!(!l.is_empty(), "{name}");
                for c in l {
                    assert_eq!(Cloth::read(&c.key()), Some(c));
                    assert!(lore::kinds::cloth_price(&c.key()).is_some(), "nobody knows what {} costs", c.key());
                    let mut look = Look { build: Build { female, ..Default::default() }, ..Default::default() };
                    c.put_on(&mut look);
                    assert!(worn(&look).contains(&c), "{} is not on", c.name(female));
                    c.take_off(&mut look);
                    assert!(!worn(&look).contains(&c), "{} is still on", c.name(female));
                    let w = look.wear;
                    assert!((w.top != BASE || w.bra) && (w.bottom != BASE || w.briefs));
                }
            }
        }
        // a whole suit comes off in one piece, and what was worn over it stays
        let mut look = Look::default();
        (look.wear.chosen, look.wear.cape) = (true, Some(hex(0x123456)));
        let suit = worn(&look)[0];
        assert_eq!(suit.place(), "Outfit");
        suit.take_off(&mut look);
        assert_eq!(worn(&look).iter().map(|c| c.place()).collect::<Vec<_>>(), ["Cape"]);
        suit.put_on(&mut look);
        assert!(worn(&look).contains(&suit) && look.wear.cape.is_some());
    }
}
