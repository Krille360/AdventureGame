//! The individual layers a hero owns, equips and can buy today.
use super::sheet::Block;
use super::sheet::*;
use super::shop::thousands;
use super::stage::{Shot2, Stage};
use super::*;
use crate::lobby::wardrobe::{self, Cloth};
use lore::equipment as eq;
impl Pick {
    fn key(self) -> String {
        match self {
            Self::Piece(c) => c.key(),
            Self::Outfit(id) => format!("wardrobe.{id}"),
        }
    }
}
pub(super) fn stats(id: &str, v: u32) -> String {
    let (rank, [d, f, i]) = if let Some(('a', _, t)) = gear_of(id) {
        (eq::tier(t), lore::arms::plate(t))
    } else {
        (
            lore::tables::LADDER[v.saturating_sub(1).min(6) as usize],
            eq::piece(v, id),
        )
    };
    format!(
        "{rank} · {:.1}% defence · {:.1}% fire · {:.1}% ice",
        d * 100.,
        f * 100.,
        i * 100.
    )
}
use super::kinds::gear_of;

/// The rack one stands at in a shop.
#[derive(Default)]
pub struct Fitting {
    /// Which sort hangs there. Nought is for whole outfits, and 255 for umbrellas.
    sort: Option<u8>,
    page: usize,
    pick: Option<Pick>,
}
#[derive(Clone, Copy, PartialEq)]
enum Pick {
    Piece(Cloth),
    Outfit(&'static str),
}
const OUTFITS: u8 = 0;
const UMBRELLA: u8 = 255;
/// So many hang there at a time.
const RACK: usize = 8;

impl Play {
    fn first(&self) -> Vec<Cloth> {
        match self.s.word("closet.first") {
            "" => wardrobe::worn(&self.s.look),
            l => l.split(',').filter_map(Cloth::read).collect(),
        }
    }
    /// Every piece somebody has, worn or not.
    pub fn closet(&self) -> Vec<Cloth> {
        let mut l = self.first();
        l.extend(
            wardrobe::PLAIN
                .into_iter()
                .filter(|c| !l.contains(c))
                .collect::<Vec<_>>(),
        );
        for (k, _) in self.s.all("closet.").filter(|k| k.1 > 0.0) {
            if let Some(c) = Cloth::read(&format!("closet.{k}")).filter(|c| !l.contains(c)) {
                l.push(c);
            }
        }
        l
    }
    /// What lies in the bag.
    pub fn spare_clothes(&self) -> Vec<Cloth> {
        let on = wardrobe::worn(&self.s.look);
        self.closet()
            .into_iter()
            .filter(|c| !on.contains(c))
            .collect()
    }
    pub(super) fn remember(&mut self) {
        if self.s.word("closet.first").is_empty() {
            let l: Vec<String> = self.first().into_iter().map(Cloth::key).collect();
            let l = if l.is_empty() {
                "-".into()
            } else {
                l.join(",")
            };
            self.s.say("closet.first", &l);
        }
    }
    pub(super) fn layers(&mut self) {
        let mut keys: Vec<_> = wardrobe::worn(&self.s.look)
            .into_iter()
            .map(Cloth::key)
            .collect();
        let dress = self.s.word("dress.active");
        if !dress.is_empty() && dress != "armour" {
            keys.insert(0, format!("wardrobe.{dress}"));
        }
        self.s.say("layers", &keys.join(","));
    }
    pub(super) fn clear_suit(&mut self) {
        self.remember();
        for c in wardrobe::worn(&self.s.look) {
            if !matches!(c.place(), "Cape" | "Scarf" | "Head") {
                c.take_off(&mut self.s.look);
            }
        }
    }
    fn redress(&mut self, place: &str, f: impl FnOnce(&mut Look)) {
        let accessory = matches!(place, "Cape" | "Scarf" | "Head");
        if !accessory && !self.s.on("off.a") {
            self.strip('a');
            if !self.s.on("off.a") {
                return;
            }
        }
        self.remember();
        f(&mut self.s.look);
        if accessory {
            self.men[0].look = self.s.dressed();
            self.layers();
        } else {
            self.change_dress("");
        }
        self.snd("equip", None, 1.0);
        self.store();
    }
    pub fn put_on(&mut self, c: Cloth) {
        if self.closet().contains(&c) {
            self.redress(c.place(), |l| c.put_on(l));
        }
    }
    /// Takes off what sits in one place. A full suit shares the Outfit slot with plate.
    pub fn take_off(&mut self, place: &str) {
        match place {
            "Weapon" => self.strip('w'),
            "Outfit" if !self.s.on("off.a") => self.strip('a'),
            "Outfit" if !self.s.word("dress.active").is_empty() => self.redress(place, |_| {}),
            _ => {
                if let Some(c) = wardrobe::worn(&self.s.look)
                    .into_iter()
                    .find(|c| c.place() == place)
                {
                    self.redress(place, |l| c.take_off(l));
                }
            }
        }
    }

    // ---------- the shop ----------
    fn sort(&self) -> u8 {
        self.fit.sort.unwrap_or_else(|| wardrobe::sorts(true)[0].0)
    }
    fn hanging(&self) -> Vec<Pick> {
        let mut items: Vec<Pick> = match self.sort() {
            OUTFITS => GARMENTS.iter().map(|g| Pick::Outfit(g.0)).collect(),
            UMBRELLA => vec![],
            sort => {
                // the piece one looks at hangs there in the colour one has chosen for it
                let mut l: Vec<Pick> = wardrobe::hangs(self.s.look.build.female, sort, None)
                    .into_iter()
                    .map(Pick::Piece)
                    .collect();
                if let Some(Pick::Piece(c)) = self.fit.pick {
                    let same = |q: &&mut Pick| matches!(q, Pick::Piece(o) if o.dyed(c.colour) == c);
                    if let Some(q) = l.iter_mut().find(same) {
                        *q = Pick::Piece(c);
                    }
                }
                l
            }
        };
        items.retain(|p| self.offer(*p).is_some());
        items
    }
    fn offer(&self, p: Pick) -> Option<(u32, u32)> {
        eq::offer(self.town(), self.s.u("day"), &p.key())
    }
    fn on_show(&self) -> Vec<Pick> {
        self.hanging()
            .into_iter()
            .skip(self.fit.page * RACK)
            .take(RACK)
            .collect()
    }
    /// The hero with what is picked on.
    fn tried(&self) -> Look {
        match self.fit.pick {
            Some(Pick::Piece(c)) => {
                let mut l = self.s.look;
                c.put_on(&mut l);
                l
            }
            Some(Pick::Outfit(id)) => self.in_outfit(id),
            None => self.men[0].look,
        }
    }
    fn in_outfit(&self, id: &str) -> Look {
        let mut s = self.s.clone();
        s.set(&format!("wardrobe.{id}"), 1.0);
        s.say("dress.active", id);
        s.dressed()
    }
    pub fn fitting(&self, stage: &mut Stage, ui: &ink::ui::Ui) {
        let cls = self.men[0].cls.id;
        stage.want(
            "try",
            &fighter::attire(&self.tried(), cls, 0),
            "",
            0,
            Shot2::Figure,
        );
        for p in self.on_show() {
            match p {
                Pick::Piece(c) => {
                    wardrobe::picture(stage, ui, c, self.s.look.build.female);
                }
                Pick::Outfit(id) => {
                    let mut l = fighter::attire(&self.in_outfit(id), cls, 0);
                    l.wear.slung = 0;
                    wardrobe::studio_lining(&mut l.wear);
                    stage.want(&format!("outfit.{id}"), &l, "", 0, Shot2::Ensemble);
                }
            }
        }
    }
    fn told(&self, p: Pick) -> (String, u32, bool) {
        let key = p.key();
        let (value, price) = self.offer(p).unwrap_or_default();
        let name = match p {
            Pick::Piece(c) => c.name(self.s.look.build.female),
            Pick::Outfit(id) => GARMENTS.iter().find(|q| q.0 == id).unwrap().1,
        };
        (
            format!(
                "{} · {}",
                name,
                lore::tables::LADDER[value.max(1) as usize - 1]
            ),
            price,
            self.s.u(&key) >= value,
        )
    }
    fn wears(&self, p: Pick) -> bool {
        let dress = self.s.word("dress.active");
        match p {
            Pick::Piece(c) => {
                (dress.is_empty() || matches!(c.place(), "Cape" | "Scarf" | "Head"))
                    && wardrobe::worn(&self.s.look).contains(&c)
            }
            Pick::Outfit(id) => dress == id,
        }
    }
    fn buy_clothes(&mut self, p: Pick) {
        let Some((v, _)) = self.offer(p) else { return };
        let (name, price, own) = self.told(p);
        let key = match p {
            Pick::Piece(c) => c.key(),
            Pick::Outfit(id) => format!("wardrobe.{id}"),
        };
        if !own {
            if !self.buys(&key, price) {
                return;
            }
            self.s.set(&key, v as f64);
            self.tell(format!(
                "{name} is yours. What you had on lies in your bag."
            ));
        }
        match p {
            Pick::Piece(c) => self.put_on(c),
            Pick::Outfit(id) => {
                self.change_dress(id);
                self.snd("equip", None, 1.0);
                self.store();
            }
        }
    }
    pub(super) fn draper(&mut self) -> Sheet {
        let female = self.s.look.build.female;
        let sort = self.sort();
        let turn = |t: &str, k: u8| {
            button(t, move |p: &mut Play| {
                p.fit = Fitting {
                    sort: Some(k),
                    ..Default::default()
                }
            })
            .on(sort == k)
        };
        let mut tabs: Vec<Button> = wardrobe::sorts(female)
            .into_iter()
            .map(|(k, t)| turn(t, k))
            .collect();
        tabs.extend([turn("Outfits", OUTFITS), turn("Umbrellas", UMBRELLA)]);
        let mut body = vec![
            self.wallet(),
            Block::Soft(format!(
                "Tailor {} · new cuts each morning",
                lore::tables::LADDER[eq::skill(self.town(), false)]
            )),
            Block::Tabs(tabs),
        ];
        if self.fit.pick.is_some_and(|p| self.offer(p).is_none()) {
            self.fit.pick = None;
        }
        if sort == UMBRELLA {
            body.extend(self.parasols());
            return Sheet::new("The Dry Side", body, vec![]).wide();
        }
        let all = self.hanging().len();
        let pages = all.div_ceil(RACK).max(1);
        self.fit.page = self.fit.page.min(pages - 1);
        let wares = self
            .on_show()
            .into_iter()
            .map(|p| {
                let (name, price, own) = self.told(p);
                let (pic, colour) = match p {
                    Pick::Piece(c) => (wardrobe::picture_name(c, female), c.colour),
                    Pick::Outfit(id) => (
                        format!("outfit.{id}"),
                        GARMENTS.iter().find(|g| g.0 == id).map_or(0, |g| g.3),
                    ),
                };
                let told = if self.wears(p) && own {
                    "Worn".into()
                } else if own {
                    "Yours".into()
                } else {
                    format!("{} gold", thousands(price as f64))
                };
                Ware {
                    pic,
                    garment:p.key(),
                    colour,
                    name,
                    told,
                    own,
                    on: self.fit.pick == Some(p),
                    act: act(move |q| {
                        q.fit.pick = if q.fit.pick == Some(p) { None } else { Some(p) }
                    }),
                }
            })
            .collect();
        let page = self.fit.page;
        let step =
            |t: &str, to: usize| button(t, move |p: &mut Play| p.fit.page = to).off(pages < 2);
        let mut rack = Rack {
            wares,
            title: "What will it be?".into(),
            text: "“Pick something and see how it sits. You pay when you are sure.”".into(),
            dyes: vec![],
            buy: vec![],
            back: step("Previous", (page + pages - 1) % pages),
            next: step("Next", (page + 1) % pages),
            count: format!("{all} pieces · {} of {pages}", page + 1),
        };
        if let Some(p) = self.fit.pick {
            let (name, price, own) = self.told(p);
            (rack.title, rack.text) = (
                name,
                if self.wears(p) && own {
                    "You have it on.".into()
                } else if own {
                    "It is yours, and lies in your bag.".into()
                } else {
                    format!(
                        "{} gold · {}",
                        thousands(price as f64),
                        stats(&p.key(), self.offer(p).unwrap().0)
                    )
                },
            );
            if let Pick::Piece(c) = p {
                rack.dyes = wardrobe::colours(c)
                    .iter()
                    .map(|&k| {
                        (
                            k,
                            k == c.colour,
                            act(move |p| p.fit.pick = Some(Pick::Piece(c.dyed(k)))),
                        )
                    })
                    .collect();
            }
            let short = !own && self.s.get("gold") < price as f64;
            rack.buy = vec![button(
                if self.wears(p) && own {
                    "Worn"
                } else if own {
                    "Wear it"
                } else if short {
                    "Too dear"
                } else {
                    "Buy and wear"
                },
                move |q| q.buy_clothes(p),
            )
            .off(self.wears(p) && own || short)];
        }
        body.push(Block::Rack(Box::new(rack)));
        Sheet::new("The Dry Side", body, vec![]).wide()
    }
}
