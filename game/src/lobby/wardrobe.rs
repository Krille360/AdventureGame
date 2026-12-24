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
const BASE_STYLES: [[&str; 6]; 3] = [
    ["Plum cotton", "Rose lace", "Midnight satin", "Ivory ribbon", "Athletic", "Garnet lingerie"],
    ["Bralette", "Lace plunge", "Balconette", "Triangle bra", "Sports bra", "Longline lace"],
    ["Classic briefs", "Lace thong", "Satin bikini", "G-string", "Boyshorts", "High-waist lace"],
];
const PAGE: usize = 6;
const TYPES: List = &[(ALL, "All"), (SET, "Sets"), (TOP, "Tops"), (JACKET, "Jackets"), (BOTTOM, "Bottoms"), (LEG, "Legwear"), (SHOE, "Shoes"), (UNDER, "Underwear"), (DYE, "Fit & dyes")];
const EMPTY: [u8; 4] = [BASE, BASE, 0, 5];

pub(super) fn base_layer(underwear: bool) -> Wear {
    Wear { chosen: true, own: 2, top: BASE, bottom: BASE, legs: 0, shoes: 5, underwear, ..Default::default() }
}

#[derive(Default)]
pub(super) struct Browser {
    kind: u8,
    class: u8,
    page: usize,
    motion: u8,
    layer: u8,
}
impl Browser {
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
    Collection { id: "swordsman", name: "Rose duelist", pieces: [&[24, 0, 3, 5, 16, 23, 10, 25, 27, 29], &[0, 1, 2, 6, 13], &[1, 2, 6], &[0, 3]], mens: [10, 6, 0, 0], accent: 0x983957 },
    Collection { id: "knight", name: "Dawn guard", pieces: [&[7, 2, 14, 19, 1, 26, 30], &[10, 3, 11], &[5, 1], &[2, 1]], mens: [1, 11, 0, 1], accent: 0x704055 },
    Collection { id: "hunter", name: "Briar scout", pieces: [&[8, 4, 6, 12, 20, 26, 28, 29], &[13, 6, 7, 9], &[6, 5, 0], &[1, 0, 4]], mens: [8, 6, 0, 1], accent: 0x63402d },
    Collection { id: "mage", name: "Starfall", pieces: [&[13, 3, 5, 9, 14, 18, 22, 25, 27, 30], &[4, 2, 5, 8, 12], &[7, 3, 4], &[3, 4]], mens: [9, 11, 0, 4], accent: 0x8770ad },
    Collection { id: "alchemist", name: "Amber vial", pieces: [&[17, 0, 1, 9, 11, 21, 28, 30], &[1, 4, 8, 11, 12], &[3, 2, 7], &[0, 3]], mens: [9, 11, 0, 0], accent: 0x316763 },
    Collection { id: "smith", name: "Ember forge", pieces: [&[19, 8, 10, 15, 21, 26, 29], &[3, 6, 7, 11], &[5, 4, 0], &[0, 1]], mens: [1, 11, 0, 0], accent: 0x492f37 },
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
        for (id,name) in [(1,"Cropped bolero"),(2,"Ranger jacket"),(3,"Open riding coat")] {
            items.push(Item {kind:JACKET, id, name});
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
            JACKET => return w.jacket == self.id,
            UNDER => return w.lingerie == [self.id; 2],
            BRA | BRIEF => return w.lingerie[(self.kind - BRA) as usize] == self.id,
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
    /// A fixed model per cut keeps dye changes and slider drags out of the
    /// portrait queue. Only the large mirror uses the player's live measurements.
    fn picture(self, ui: &mut Ui, stage: &mut Stage, r: Rect, cls: usize, female: bool) {
        let class_key = if self.kind == SET { cls } else { 0 };
        let key = format!("card.rack.{female}.{class_key}.{}.{}", self.kind, self.id);
        if ui.has_picture(&key) {
            ui.picture(r, &key, [0., 1., 1., 0.], [1.; 4]);
            return;
        }
        ui.fill(r, tint(0xcbbd9f, 1.));
        ui.icon(r.inset(10.), self.icon(), 1.8, tint(INK, 1.));
        if stage.busy() { return; }
        let mut sample = Look {
            build: Build { female, ..Default::default() },
            style: if female { hair::Style::Bob } else { hair::Style::Short },
            wear: base_layer(false),
            ..Default::default()
        };
        let crop = match (self.kind, self.id) {
            (SET | UNDER, _) => Shot2::Ensemble,
            (BRA, _) => Shot2::Upper,
            (BRIEF, _) => Shot2::Waist,
            (TOP | JACKET, _) => Shot2::Upper,
            (SHOE, _) => Shot2::Feet,
            (BOTTOM, 0..=4 | 6..=10 | 13) => Shot2::Waist,
            _ => Shot2::Lower,
        };
        if self.kind == LEG || self.kind == SHOE {
            sample.wear.bottom = 6;
        }
        if self.kind == JACKET { sample.wear.top=10; }
        try_on(&mut sample, cls, self);
        stage.want(&key, &fighter::attire(&sample, CLASSES[cls].id, 0), "", 0, crop);
    }
    fn icon(self) -> &'static str {
        match (self.kind, self.id) {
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

fn try_on(look: &mut Look, cls: usize, item: Item) {
    let selected = item.worn(look);
    let female = look.build.female;
    let w = &mut look.wear;
    if item.kind == JACKET {
        w.jacket = if selected { 0 } else { item.id };
        if w.jacket > 0 && w.own != 2 { w.own = 2; w.top = 10; w.bottom = 11; }
        if w.jacket > 0 && matches!(w.top,8|9) { w.top = 10; }
    } else if item.kind == UNDER {
        w.lingerie = [item.id; 2];
    } else if matches!(item.kind, BRA | BRIEF) {
        w.lingerie[(item.kind - BRA) as usize] = item.id;
    } else if item.kind == SET {
        let collection = item.id.checked_sub(2).map(|n| &SETS[n as usize]);
        let id = collection.map_or(CLASSES[cls].id, |c| c.id);
        let (coat, cape, scarf) = dyes(id);
        *w = Wear { lingerie: w.lingerie, ..base_layer(w.underwear) };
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
        if item.kind == TOP && matches!(item.id,8|9) { w.jacket = 0; }
        let i = (item.kind - TOP) as usize;
        let mut pieces = slots(*w);
        pieces[i] = if selected { EMPTY[i] } else { item.id };
        [w.top, w.bottom, w.legs, w.shoes] = pieces;
    }
}

impl Maker {
    pub(super) fn clothes(&mut self, ui: &mut Ui, stage: &mut Stage, x: f32, y: &mut f32, w: f32) {
        let female = self.look.build.female;
        let b = &mut self.closet;
        if !female && matches!(b.kind, LEG | UNDER) {
            b.kind = ALL;
            b.page = 0;
        }
        let types: Vec<_> = TYPES.iter().copied().filter(|(k, _)| female || !matches!(*k, LEG | UNDER)).collect();
        if let Some(v) = seg(ui, x, y, w, &types, b.kind) {
            b.kind = v;
            b.page = 0;
            self.roll = 0.;
            self.mix = None;
        }
        *y += 8.;
        let layer = rect(x, *y, w - 105., 32.);
        if ui.pressed(layer) {
            self.look.wear.underwear ^= true;
        }
        let check = rect(x, *y + 6., 20., 20.);
        ui.fill(check, tint(INK, 1.));
        if self.look.wear.underwear {
            ui.icon(check, "M6 17L13 24L26 8", 3.5, tint(PAPER, 1.));
        } else {
            ui.fill(check.inset(2.), tint(PAPER, 1.));
        }
        ui.text(x + 28., *y + 21., BOLD, 14., Align::Left, tint(INK, 1.), "Always keep underwear");
        if text_button(ui, rect(x + w - 104., *y, 104., 32.), "Base layers", false, 1.) {
            self.look.wear = Wear { lingerie: self.look.wear.lingerie, ..base_layer(self.look.wear.underwear) };
            self.look.extra.helm = false;
        }
        *y += 39.;
        if let Some(v) = seg(ui, x, y, w, &[(0, "Stand"), (1, "Walk"), (2, "Run")], b.motion) {
            b.motion = v;
        }
        let layers = match self.look.wear.base_layers() {
            (true, true) => "Both layers",
            (true, false) => "Top only",
            (false, true) => "Briefs only",
            (false, false) => "None",
        };
        ui.text(x + w, *y - 13., BODY, 12.5, Align::Right, tint(FINE, 1.), &format!("Underwear · {layers}"));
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
        let items = if b.kind == UNDER {
            title(ui, x, y, "Underwear");
            if let Some(v) = seg(ui, x, y, w, &[(0, "Matching sets"), (1, "Bras"), (2, "Briefs")], b.layer) {
                b.layer = v;
                b.page = 0;
            }
            catalogue(female, UNDER + b.layer, 0, CLASSES[self.cls].id)
        } else {
            title(ui, x, y, "Class style");
            let mut filters = vec![(0, "Any")];
            filters.extend(SETS.iter().enumerate().map(|(i, s)| (i as u8 + 1, class(s.id).name)));
            if let Some(v) = seg(ui, x, y, w, &filters, b.class) {
                b.class = v;
                b.page = 0;
            }
            catalogue(female, b.kind, b.class, CLASSES[self.cls].id)
        };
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
            item.picture(ui, stage, rect(r.x + 5., r.y + 5., 56., 56.), self.cls, female);
            let label = match (item.kind, item.id) {
                (SET, n) if n >= 2 => class(SETS[(n - 2) as usize].id).name,
                (SET, _) => "Full outfit",
                (TOP, _) => "Top",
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
            if item.kind == SET {
                self.dyed = item.id != 0;
            }
        }
        note(ui, x, y, w, if b.kind == UNDER {
            "Base layers removes outer clothes for a fitting. Check Always keep underwear to wear these under any outfit."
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
            assert_eq!(jackets.len(),3);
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
                    assert!(look.wear.underwear);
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
        assert!(!l.wear.underwear);
        l.wear.underwear = true;
        assert_eq!(l.wear.base_layers(), (true, true));
    }

    #[test]
    fn mini_replaces_both_layers_and_toggling_is_reversible() {
        let b = Body::new(Build::default());
        let covered = |look: &Look, p| {
            let spot = b.spot(p);
            dress_only(&b, look).iter().any(|g| !g.trim && (g.edge)(&spot) < 0.)
        };
        let hips = v3(0., b.at.hip.y - 0.045, 0.08);
        let bust = v3(0.06, b.at.hip.y + 0.39, 0.13);
        for skirt in catalogue(true, BOTTOM, 0, "mage").into_iter().filter(|i| i.name.contains("miniskirt") || i.name == "Battle skirt") {
            let mut look = Look { wear: base_layer(false), ..Default::default() };
            assert!(covered(&look, hips) && covered(&look, bust));
            try_on(&mut look, 0, skirt);
            for keep in [false, true, false] {
                look.wear.underwear = keep;
                assert_eq!(covered(&look, hips), keep, "briefs with {}", skirt.name);
                assert_eq!(covered(&look, bust), keep, "bra with {}", skirt.name);
                assert_eq!(look.held(), if keep { Hold::Held } else { Hold::Free });
            }
            let top = catalogue(true, TOP, 0, "mage")[0];
            try_on(&mut look, 0, top);
            assert!(covered(&look, bust) && !covered(&look, hips));
            try_on(&mut look, 0, top);
            assert!(!covered(&look, bust));
            try_on(&mut look, 0, skirt);
            assert_eq!(slots(look.wear), EMPTY);
            assert!(covered(&look, hips) && covered(&look, bust));
        }
    }

    #[test]
    fn open_regalia_respects_the_same_checkbox() {
        let b = Body::new(Build::default());
        let hip = b.spot(v3(0., b.at.hip.y - 0.045, 0.08));
        for keep in [true, false] {
            let l = Look { wear: Wear { own: 1, show: 3, ..base_layer(keep) }, ..Default::default() };
            assert_eq!(dress_only(&b, &l).iter().any(|g| !g.trim && (g.edge)(&hip) < 0.), keep);
        }
    }
}
