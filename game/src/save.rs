//! What is remembered between evenings, as plain lines of text: numbers and words, each under a name.

use crate::actors::{body::*, hair, outfit::*, person::{Extra, Look, Wear}};
use crate::play::kinds::*;
use ink::*;
use std::collections::BTreeMap;

#[derive(Clone, Default)]
pub struct Save {
    /// Which file it belongs to.
    pub slot: u32,
    pub name: String,
    pub look: Look,
    pub n: BTreeMap<String, f64>,
    pub t: BTreeMap<String, String>,
    /// Set when the hero lives on a server, and nothing is kept here.
    pub away: Option<Box<Away>>,
}
/// What is shared with everybody on a server, and has changed since they were last told.
#[derive(Clone, Default)]
pub struct Away {
    pub news: Vec<wire::Say>,
    /// Somebody wants the hero written down.
    pub due: std::cell::Cell<bool>,
    /// What is being done just now, and whether it has just begun.
    why: String,
    fresh: bool,
}
impl Away {
    /// The deed that is being done. What it changes is told to the server, who works it out again.
    fn deed(&mut self) -> (&mut Vec<(String, f64)>, &mut Vec<(String, String)>) {
        let again = !self.fresh && matches!(self.news.last(), Some(wire::Say::Deed { why, .. }) if *why == self.why);
        if !again {
            self.fresh = false;
            self.news.push(wire::Say::Deed { why: self.why.clone(), list: Vec::new(), words: Vec::new() });
        }
        let Some(wire::Say::Deed { list, words, .. }) = self.news.last_mut() else { unreachable!() };
        (list, words)
    }
}
use lore::growth;
/// Practice, how far it can go, craft and how far that can go, by where one practises.
pub fn school(place: &str) -> (f32, u32, f32, u32) {
    match place {
        "boss" => (1.6, 10, 1.6, 20),
        "dummy" => (1.3, 5, 1.2, 6),
        "target" => (2.0, 7, 2.0, 11),
        "spar" => (2.6, 10, 2.8, 20),
        _ => (0.45, 10, 0.4, 20),
    }
}
impl Save {
    pub fn fresh(name: &str, cls: &str, people: &str) -> Save {
        let mut s = Save { name: name.into(), ..Default::default() };
        for (k, v) in [("gold", 60.), ("bag.potion", 3.), ("food", 100.), ("water", 100.), ("warmth", 100.), ("clock", 0.08), ("pact", 1.), ("pvp", 1.)] {
            s.n.insert(k.into(), v);
        }
        s.set(&format!("found.{}", lore::books::home_stone(people)), 1.);
        for (k, v) in [("cls", cls), ("people", people), ("rank", "F"), ("quick.0", "potion"), ("quick.1", "mana")] {
            s.t.insert(k.into(), v.into());
        }
        s
    }
    // Store missing arrows: older saves start full and zero remaining survives a save.
    // Each successful attack teaches economy. Existing mastery counts too.
    pub fn handling(&self, class: &str) -> f32 {
        let hits = self.f(&format!("handling.{class}"));
        let known = self.craft(class).0 as f32 / 20.;
        (hits/240.).clamp(0.,1.).sqrt().max(known)
    }
    pub fn range_skill(&self) -> f32 {
        (self.f("archery.range") / 120.).clamp(0.,1.)
    }
    pub fn bow_speed(&self) -> f32 {
        0.43 + 0.32*self.handling("hunter") + 0.15*self.range_skill()
    }
    pub fn spread(&self, power: f32) -> f32 {
        // Even a seasoned adventurer needs deliberate practice at the range.
        let base = 0.085 - 0.032*self.handling("hunter");
        lerp(base, 0.003, self.range_skill()) + 0.052*(1.-power.clamp(0.,1.))
    }
    pub fn arrows(&self) -> u32 { 50u32.saturating_sub(self.u("quiver.spent")) }
    pub fn shoot(&mut self, n: u32) -> bool {
        if n > self.arrows() { return false; }
        self.add("quiver.spent", n as f64);
        true
    }
    pub fn restock_arrows(&mut self, craft: bool) -> u32 {
        let n = (50-self.arrows()).min(10);
        if n == 0 { return 0; }
        if craft {
            if n < 10 || self.have("stick") < 2 || self.have("iron") < 1 { return 0; }
            self.add("bag.stick",-2.);
            self.add("bag.iron",-1.);
        } else {
            if self.get("gold") < n as f64 { return 0; }
            self.add("gold", -(n as f64));
        }
        self.set("quiver.spent",(50-self.arrows()-n) as f64);
        n
    }
    pub fn get(&self, k: &str) -> f64 {
        self.n.get(k).copied().unwrap_or(0.0)
    }
    pub fn f(&self, k: &str) -> f32 {
        self.get(k) as f32
    }
    pub fn u(&self, k: &str) -> u32 {
        self.get(k).max(0.0) as u32
    }
    pub fn on(&self, k: &str) -> bool {
        self.get(k) > 0.0
    }
    /// Whether a change has to be told to everybody else.
    fn shared(&mut self, k: &str, word: bool) -> Option<&mut Vec<wire::Say>> {
        self.away.as_mut().filter(|_| (wire::world::free(k) || wire::world::seen(k)) && if word { wire::world::word(k) } else { wire::world::number(k) }).map(|a| &mut a.news)
    }
    /// Says what is being done. On a server everything that is worth something has to have a reason, and it has to be one
    /// that `lore::deeds` knows. An empty one is over: from then on things can only be lost.
    pub fn why(&mut self, t: impl Into<String>) {
        if let Some(a) = &mut self.away {
            (a.why, a.fresh) = (t.into(), true);
        }
    }
    /// The same for something that changes nothing the hero has: the server is told of it all the same.
    pub fn does(&mut self, t: impl Into<String>) {
        self.why(t);
        if let Some(a) = &mut self.away {
            a.deed();
        }
    }
    /// Furnishing goes on for a while, and all of one moment belongs together.
    pub fn fits(&mut self, lot: &str) {
        let w = format!("furnish {lot}");
        if self.away.as_ref().is_some_and(|a| a.why != w) {
            self.why(w);
        }
    }
    fn weigh(&mut self, k: &str, v: f64) {
        if let Some(a) = self.away.as_mut().filter(|_| v != 0.0 && lore::deeds::kept(k)) {
            let l = a.deed().0;
            match l.iter_mut().find(|l| l.0 == k) {
                Some(l) => l.1 += v,
                None => l.push((k.into(), v)),
            }
        }
    }
    pub fn set(&mut self, k: &str, v: f64) {
        self.weigh(k, v - self.get(k));
        if self.away.is_some() && self.get(k) != v {
            if let Some(l) = self.shared(k, false) {
                l.push(wire::Say::Set { key: k.into(), v });
            }
        }
        self.put(k, v);
    }
    /// The same, for what others have done.
    pub fn put(&mut self, k: &str, v: f64) {
        if v == 0.0 {
            self.n.remove(k);
        } else {
            self.n.insert(k.into(), v);
        }
    }
    pub fn add(&mut self, k: &str, v: f64) -> f64 {
        self.weigh(k, v);
        if v != 0.0 {
            if let Some(l) = self.shared(k, false) {
                l.push(wire::Say::Add { key: k.into(), v });
            }
        }
        let n = self.get(k) + v;
        self.put(k, n);
        n
    }
    pub fn word(&self, k: &str) -> &str {
        self.t.get(k).map_or("", |v| v)
    }
    pub fn say(&mut self, k: &str, v: &str) {
        if self.away.is_some() && self.word(k) != v {
            if let Some(a) = self.away.as_mut().filter(|_| lore::deeds::fitting(k)) {
                let l = a.deed().1;
                l.retain(|l| l.0 != k);
                l.push((k.into(), v.into()));
            } else if let Some(l) = self.shared(k, true) {
                l.push(wire::Say::Word { key: k.into(), text: v.into() });
            }
        }
        self.say_quietly(k, v);
    }
    pub fn say_quietly(&mut self, k: &str, v: &str) {
        if v.is_empty() {
            self.t.remove(k);
        } else {
            self.t.insert(k.into(), v.into());
        }
    }
    /// Everything whose name starts with something, with the rest of the name.
    pub fn all<'a>(&'a self, start: &'a str) -> impl Iterator<Item = (&'a str, f64)> + 'a {
        self.n.range(start.to_string()..).take_while(move |(k, _)| k.starts_with(start)).map(move |(k, v)| (&k[start.len()..], *v))
    }
    pub fn words<'a>(&'a self, start: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
        self.t.range(start.to_string()..).take_while(move |(k, _)| k.starts_with(start)).map(move |(k, v)| (&k[start.len()..], v.as_str()))
    }
    pub fn forget(&mut self, start: &str) {
        if self.away.is_some() {
            let l: Vec<String> = self.all(start).map(|k| format!("{start}{}", k.0)).collect();
            l.iter().for_each(|k| self.set(k, 0.0));
            let l: Vec<String> = self.words(start).map(|k| format!("{start}{}", k.0)).collect();
            l.iter().for_each(|k| self.say(k, ""));
        }
        self.n.retain(|k, _| !k.starts_with(start));
        self.t.retain(|k, _| !k.starts_with(start));
    }
    pub fn cls(&self) -> &'static str {
        class(self.word("cls")).id
    }

    // ---------- growing ----------
    pub fn xp_for(l: u32) -> f64 {
        growth::xp_for(l)
    }
    pub fn level(&self) -> u32 {
        growth::level(self)
    }
    pub fn stat(&self, k: &str) -> f32 {
        growth::stat(self, k)
    }
    pub fn free_points(&self) -> i32 {
        growth::free_points(self)
    }
    /// Keep the editor look intact, including its individually chosen layers.
    pub fn dressed(&self) -> Look {
        let mut l = self.look;
        let id = self.word("dress.active");
        if id=="armour" {
            l.wear.own=0;
            l.wear.chosen=true;
        } else if let Some(&(_,_,_,a,b))=GARMENTS.iter().find(|g| g.0==id && self.on(&format!("wardrobe.{id}"))) {
            l.wear.own=0;
            l.wear.chosen=false;
            l.outfit=match id {"iris"=>Outfit::Gown,"fern"=>Outfit::Ranger,"tide"=>Outfit::Coat,_=>Outfit::Traveller};
            l.main=hex(a);
            l.second=hex(b);
            l.extra.helm=false;
            l.wear.hat=false;
        }
        l
    }
    /// How much of something there is to use. A waterskin is counted in sips.
    pub fn amount(&self, id: &str) -> u32 {
        if id == "waterskin" { self.u("skin") } else { self.have(id) }
    }
    /// What lies on one of the keys 1 to 9. It is a place in the bag like any other: what lies there lies nowhere else.
    /// A place whose goods have run out is empty, and gets them back when there are some again, unless it has been taken.
    pub fn belt(&self, slot: usize) -> &str {
        let id = self.word(&format!("quick.{slot}"));
        if self.have(id) > 0 || id == "waterskin" && self.u("skins") > 0 { id } else { "" }
    }
    pub fn belted(&self, id: &str) -> Option<usize> {
        (0..9).find(|i| self.belt(*i) == id)
    }
    /// The lowest key with nothing on it.
    pub fn free_key(&self) -> Option<usize> {
        self.belted("")
    }
    /// Puts something on a key, from the bag or from another key. What lay there goes where it came from.
    pub fn put_on_belt(&mut self, slot: usize, id: &str) {
        let was = self.belt(slot).to_owned();
        if was == id {
            return;
        }
        for i in 0..9 {
            if self.word(&format!("quick.{i}")) == id {
                self.say(&format!("quick.{i}"), &was);
            }
        }
        self.say(&format!("quick.{slot}"), id);
    }
    pub fn take_off_belt(&mut self, slot: usize) {
        self.say(&format!("quick.{slot}"), "");
    }
    pub fn gear(&self, cls: &str, slot: char) -> usize {
        growth::gear(self, cls, slot)
    }
    /// Skill in one art from 0 to 10, and how far it is to the next step.
    pub fn mastery(&self, id: &str) -> (u32, f32) {
        growth::mastery_at(self.f(&format!("mastery.{id}")))
    }
    /// Skill in a whole craft from 0 to 20: sword, hammer, bow, magic, flasks, the forge and defence.
    pub fn craft(&self, id: &str) -> (u32, f32) {
        growth::craft_at(self.f(&format!("craft.{id}")))
    }
    /// Gives the new level if practice led to one.
    pub fn practise(&mut self, id: &str, n: f32, cap: u32) -> Option<u32> {
        let a = self.mastery(id).0;
        if a >= cap {
            return None;
        }
        self.add(&format!("mastery.{id}"), n as f64);
        let b = self.mastery(id).0;
        (b > a).then_some(b)
    }
    pub fn hone(&mut self, id: &str, n: f32, cap: u32) -> Option<u32> {
        let a = self.craft(id).0;
        if a >= cap || n <= 0.0 {
            return None;
        }
        self.add(&format!("craft.{id}"), n as f64);
        let b = self.craft(id).0;
        (b > a).then_some(b)
    }
    pub fn scholar(cls: &str) -> bool {
        growth::scholar(cls)
    }
    pub fn power(&self, cls: &str) -> f32 {
        growth::power(self, cls)
    }
    pub fn run_speed(&self) -> f32 {
        1.0 + (self.stat("agi") * 0.004).min(0.25)
    }
    pub fn cooldown(&self) -> f32 {
        1.0 - (self.stat("agi") * 0.005).min(0.3)
    }
    /// How quick one's hands are, and how quick with the weapon one has.
    pub fn hands(&self) -> f32 {
        0.74 + (self.stat("agi") * 0.007).min(0.60)
    }
    pub fn haste(&self) -> f32 {
        self.hands() * self.manner('w').quick
    }
    /// How what one holds or wears is made. Nothing at all is plain.
    pub fn manner(&self, slot: char) -> &'static lore::arms::Manner {
        lore::arms::manner(slot, if growth::dons(self, slot) { self.gear(self.cls(), slot) } else { 0 })
    }
    pub fn mend(&self) -> f32 {
        1.0 + self.stat("vit") * 0.02
    }
    pub fn tough(&self) -> f32 {
        growth::defence(self)[2]
    }
    pub fn regen(&self) -> f32 {
        1.0 + self.stat("int") * 0.015
    }
    pub fn crit(&self) -> f32 {
        (self.stat("sen") * 0.006).min(0.4) + self.manner('w').crit
    }
    pub fn crit_power(&self) -> f32 {
        self.stat("sen") * 0.008
    }
    pub fn luck(&self) -> f32 {
        1.0 + self.stat("sen") * 0.015
    }
    /// What a trait gives just now, in words.
    pub fn effects(&self, k: &str) -> Vec<String> {
        let sch = Save::scholar(self.cls());
        match k {
            "str" => vec![format!("+{:.1} % damage", self.stat("str") * if sch { 0.4 } else { 1.2 })],
            "agi" => vec![format!("+{:.0} energy", growth::stamina(self) - 100.0), format!("+{:.1} % sprint speed", (self.run_speed() - 1.0) * 100.0), format!("+{:.1} % attack speed", (self.haste() / 0.74 - 1.0) * 100.0), format!("−{:.1} % cooldowns", (1.0 - self.cooldown()) * 100.0)],
            "vit" => vec![format!("+{} HP", self.stat("vit") * 9.0), format!("−{:.1} % damage taken", self.tough() * 100.0), format!("+{:.0} % healing over time", (self.mend() - 1.0) * 100.0)],
            "int" => vec![format!("+{:.1} % damage", self.stat("int") * if sch { 1.2 } else { 0.4 }), format!("+{} resource", self.stat("int") * 1.5), format!("+{:.0} % resource recovery", (self.regen() - 1.0) * 100.0)],
            _ => vec![format!("+{:.1} % critical chance", self.crit() * 100.0), format!("+{:.0} % critical damage", self.crit_power() * 100.0), format!("+{:.0} % luck when gathering and fishing", (self.luck() - 1.0) * 100.0)],
        }
    }
    pub fn knows(&self, id: &str) -> bool {
        id == secondary(self.cls()) || self.on(&format!("learned.{id}"))
    }
    /// Born with a skill, it can be weaker or far stronger than what a teacher gives.
    pub fn gift(&self, id: &str) -> f32 {
        growth::gift_at(self.word(&format!("gift.{id}")))
    }
    pub fn have(&self, id: &str) -> u32 {
        self.u(&format!("bag.{id}"))
    }

    // ---------- files ----------
    fn file(slot: u32) -> std::path::PathBuf {
        platform::data_dir().join(format!("hero{slot}.txt"))
    }
    pub fn write(&self) -> bool {
        if let Some(a) = &self.away {
            a.due.set(true);
            return true;
        }
        let _ = std::fs::create_dir_all(platform::data_dir());
        // to a new file first, so that a power cut cannot take the old one along
        let to = Save::file(self.slot);
        let tmp = to.with_extension("new");
        std::fs::write(&tmp, self.text()).and_then(|_| std::fs::rename(&tmp, to)).is_ok()
    }
    /// A dead hero leaves a line in the book of the fallen and nothing else.
    pub fn bury(&mut self, by: &str) {
        if let Some(a) = &mut self.away {
            a.news.push(wire::Say::Bury { by: by.into() });
            return;
        }
        let line = format!("{}\t{}\t{}\t{}\n", self.name, self.level(), class(self.cls()).name, by);
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(platform::data_dir().join("fallen.txt")) {
            let _ = f.write_all(line.as_bytes());
        }
        let _ = std::fs::remove_file(Save::file(self.slot));
    }
    pub fn text(&self) -> String {
        let mut o = format!("eldoria 11\nname {}\n{}", self.name.replace('\n', " "), look_text(&self.look));
        // the world's own memory stays with the world
        let own = self.away.is_none();
        for (k, v) in self.n.iter().filter(|k| own || !wire::world::number(k.0)) {
            o += &format!("# {k} {v}\n");
        }
        for (k, v) in self.t.iter().filter(|k| own || !wire::world::word(k.0)) {
            o += &format!("= {k} {}\n", v.replace('\n', " "));
        }
        o
    }
    /// Goes to live on a server, where the world has a memory of its own.
    pub fn abroad(mut self) -> Save {
        self.n.retain(|k, _| !wire::world::number(k));
        self.t.retain(|k, _| !wire::world::word(k));
        self.away = Some(Box::default());
        self
    }
    pub fn parse(t: &str) -> Save {
        let mut s = Save { name: "Hero".into(), ..Default::default() };
        for line in t.lines() {
            let (k, v) = line.split_once(' ').unwrap_or((line, ""));
            match k {
                "name" => s.name = v.chars().take(20).collect(),
                "#" => {
                    if let Some((k, v)) = v.split_once(' ') {
                        if let Some(v) = v.parse::<f64>().ok().filter(|v| v.is_finite()) {
                            s.n.insert(k.into(), v);
                        }
                    }
                }
                "=" => {
                    if let Some((k, v)) = v.split_once(' ') {
                        s.t.insert(k.into(), v.into());
                    }
                }
                _ => look_line(&mut s.look, k, v),
            }
        }
        // how much of the food was ready to eat used to be counted by itself. Now all of it is
        s.n.retain(|k, _| !k.starts_with("ready."));
        s
    }
}
pub fn look_text(l: &Look) -> String {
    let b = &l.build;
    let c = |c: Rgb| format!("{:06x}", (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32);
    let style = hair::STYLES.iter().position(|s| *s == l.style).unwrap_or(0);
    let outfit = CHOICES.iter().position(|s| s.0 == l.outfit).unwrap_or(0);
    let race = RACES.iter().position(|r| *r == b.race).unwrap_or(0);
    let mut o = format!("body {} {race} {} {} {} {} {} {} {} {}\n", b.female as u8, b.bust, b.muscle, b.hips, b.seat, b.jaw, b.cheeks, b.nose, b.ears);
    o += &format!("bust {} {} {} {}\n", b.bust_width, b.projection, b.spacing, b.drape);
    o += &format!("shape {} {} {} {} {} {} {} {}\n", b.chin, b.point, b.width, b.head, b.gap, b.eye_y, b.mouth_y, b.wide);
    o += &format!("face {} {} {} {} {} {}\n", l.lips, l.eyes, l.tilt, l.brows, l.mouth, l.tall);
    o += &format!("features {} {} {}\n", b.nose_y, l.fringe, b.ear_length);
    let e = &l.extra;
    o += &format!("extra {} {} {} {} {}\n", e.kin, e.horns, e.crown as u8, e.helm as u8, e.beard);
    o += &format!("marks {} {} {} {} {} {} {} {} {}\n", e.glasses as u8, e.scar as u8, e.makeup as u8, e.full as u8, e.wings, c(e.fur), c(e.horn), c(e.mark), e.shaved as u8);
    let w = &l.wear;
    let some = |c_: Option<Rgb>| c_.map_or("none".into(), c);
    o += &format!("dress {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n", w.own, w.top, w.bottom, w.legs, w.shoes, w.show, w.hat as u8, w.chosen as u8, c(w.accent), c(w.leg), c(w.shoe), some(w.cape), some(w.scarf), w.hold, w.bra as u8, w.lingerie[0], w.lingerie[1], w.cape_cut, w.scarf_cut, some(w.jacket_colour));
    o += &format!("tailoring {} {} {} {} {} {} {} {}\n", b.waist, w.jacket, w.bra as u8, w.briefs as u8, b.ribcage, b.thigh_width, b.calf_width, b.genital_size);
    o += &format!("wear {style} {outfit}\ncolours {} {} {} {} {}\n", c(l.skin), c(l.hair), c(l.iris), c(l.main), c(l.second));
    o
}
fn look_line(l: &mut Look, k: &str, v: &str) {
    let n: Vec<f32> = v.split(' ').filter_map(|x| x.parse().ok()).collect();
    let at = |i: usize, d: f32| n.get(i).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let part = |i: usize| at(i, 0.5).clamp(0.0, 1.0);
    match k {
        "body" => {
            let race = RACES[(at(1, 0.0) as usize).min(RACES.len() - 1)];
            l.build = Build { female: at(0, 1.0) == 1.0, race, bust: part(2), muscle: part(3), hips: part(4), seat: part(5), jaw: part(6), cheeks: part(7), nose: part(8), ears: part(9), ..l.build };
        }
        "face" => (l.lips, l.eyes, l.tilt, l.brows, l.mouth, l.tall) = (part(0), part(1), part(2), part(3), part(4), part(5)),
        // younger than the others: whoever was made before them looks as they did
        "features" => (l.build.nose_y, l.fringe, l.build.ear_length) = (part(0), part(1), part(2)),
        "extra" => l.extra = Extra { kin: at(0, 0.0).clamp(0.0, 6.0) as u8, horns: at(1, 0.0).clamp(0.0, 2.0), crown: at(2, 0.0) > 0.0, helm: at(3, 0.0) > 0.0, beard: at(4, 0.0).clamp(0.0, (hair::BEARDS.len() - 1) as f32) as u8, ..l.extra },
        "bust" => {
            let b = &mut l.build;
            (b.bust_width, b.projection, b.spacing, b.drape) = (part(0), part(1), part(2), part(3));
        }
        "tailoring" => { l.build.waist = part(0); l.wear.jacket = at(1,0.).clamp(0.,7.) as u8;
            (l.build.ribcage, l.build.thigh_width, l.build.calf_width, l.build.genital_size) = (part(4), part(5), part(6), part(7));
            if n.len() >= 4 { l.wear.bra = n[2]>0.; l.wear.briefs = n[3]>0.; } }
        "shape" => {
            let b = &mut l.build;
            (b.chin, b.point, b.width, b.head, b.gap, b.eye_y, b.mouth_y, b.wide) = (part(0), part(1), part(2), part(3), part(4), part(5), part(6), part(7));
        }
        "marks" => {
            let w: Vec<&str> = v.split(' ').collect();
            let on = |i: usize| w.get(i).is_some_and(|t| *t == "1");
            let c = |i: usize, d: Rgb| w.get(i).and_then(|t| u32::from_str_radix(t, 16).ok()).map_or(d, hex);
            let e = &mut l.extra;
            (e.glasses, e.scar, e.makeup, e.full) = (on(0), on(1), on(2), on(3));
            e.wings = w.get(4).and_then(|t| t.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(0.0).clamp(0.0, 2.0);
            (e.fur, e.horn, e.mark) = (c(5, e.fur), c(6, e.horn), c(7, e.mark));
            e.shaved = on(8);
        }
        "dress" => {
            let w: Vec<&str> = v.split(' ').collect();
            let n = |i: usize| w.get(i).and_then(|t| t.parse::<u8>().ok()).unwrap_or(0);
            let c = |i: usize| w.get(i).and_then(|t| u32::from_str_radix(t, 16).ok()).map(hex);
            let d = Wear::default();
            l.wear = Wear { slung: 0, jacket: 0, own: n(0).min(2), top: n(1), bottom: n(2), legs: n(3), shoes: n(4), show: n(5).min(3), hat: n(6) > 0, chosen: n(7) > 0, accent: c(8).unwrap_or(d.accent), leg: c(9).unwrap_or(d.leg), shoe: c(10).unwrap_or(d.shoe), cape: c(11), scarf: c(12), tier: 0, hold: n(13).min(6), bra: n(14)>0 || (n(0)==2 && n(1)==u8::MAX && !matches!(n(2),0..=4|10|13)),
                briefs: n(14)>0 || (n(0)==2 && n(2)==u8::MAX), lingerie: [n(15).min(10), n(16).min(10)], cape_cut: n(17).min(2), scarf_cut: n(18).min(2), jacket_colour: c(19) };
        }
        "wear" => {
            l.style = hair::STYLES[(at(0, 0.0) as usize).min(hair::STYLES.len() - 1)];
            l.outfit = CHOICES[(at(1, 0.0) as usize).min(CHOICES.len() - 1)].0;
        }
        "colours" => {
            let c: Vec<Rgb> = v.split(' ').filter_map(|x| u32::from_str_radix(x, 16).ok()).map(hex).collect();
            if let [a, b, c, d, e] = c[..] {
                (l.skin, l.hair, l.iris, l.main, l.second) = (a, b, c, d, e);
            }
        }
        _ => {}
    }
}
impl lore::Books for Save {
    fn get(&self, k: &str) -> f64 {
        self.get(k)
    }
    fn set(&mut self, k: &str, v: f64) {
        self.set(k, v);
    }
    fn add(&mut self, k: &str, v: f64) -> f64 {
        self.add(k, v)
    }
    fn word(&self, k: &str) -> &str {
        self.word(k)
    }
    fn say(&mut self, k: &str, v: &str) {
        self.say(k, v);
    }
    fn list(&self, start: &str) -> Vec<(String, f64)> {
        self.all(start).map(|(k, v)| (k.to_string(), v)).collect()
    }
    fn forget(&mut self, start: &str) {
        self.forget(start);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archery_needs_range_practice() {
        let mut s = Save::fresh("Test", "hunter", "human");
        let speed = s.bow_speed();
        let initial = s.spread(1.);
        s.add("handling.hunter", 240.);
        assert!(s.bow_speed() > speed && s.spread(1.) < initial);
        assert!(s.spread(1.) > 0.05);
        s.add("archery.range", 120.);
        assert!(s.spread(1.) < 0.004 && s.spread(0.2) > 0.04);
        assert_eq!(s.handling("swordsman"), 0.);
    }
    #[test]
    fn training_does_not_spend_level_points() {
        let mut s = Save::default();
        let before = (s.free_points(), s.haste(), s.power("swordsman"));
        s.add("trained.str", 2.0);
        s.add("trained.agi", 2.0);
        assert_eq!(before.0, s.free_points());
        assert!(s.haste() > before.1 && s.power("swordsman") > before.2);
    }
    #[test]
    fn a_beard_is_kept_and_an_old_one_is_still_one() {
        let mut s = Save::fresh("Grim", "smith", "dwarf");
        s.look.build.female = false;
        for (id, _) in hair::BEARDS {
            s.look.extra.beard = id;
            assert_eq!(Save::parse(&s.text()).look.extra.beard, id);
        }
        // when there was only one kind it was there or it was not
        let old = |n: &str| Save::parse(&format!("eldoria 11\nextra 0 0 0 0 {n}")).look.extra.beard;
        assert_eq!((old("0"), old("1"), old("99"), old("-3")), (0, 1, 12, 0));
    }
    #[test]
    fn the_server_keeps_everything_there_is_to_a_look() {
        let mut s = Save::fresh("Mira", "mage", "elf");
        (s.look.build.nose_y, s.look.fringe, s.look.lips) = (0.2, 0.9, 0.7);
        let b = &mut s.look.build;
        (b.ribcage, b.waist, b.hips, b.thigh_width, b.calf_width, b.genital_size) = (0.1, 0.3, 0.6, 0.7, 0.9, 0.8);
        let old = Save::parse("eldoria 11\ntailoring 0.3 1 1 1").look.build;
        assert_eq!((old.waist, old.ribcage, old.thigh_width, old.calf_width, old.genital_size), (0.3, 0.5, 0.5, 0.5, 0.5));
        // the server reads it by itself, and drops every line it does not know the name of
        let back = Save::parse(&lore::Hero::read(&s.text()).unwrap().text());
        assert_eq!(look_text(&back.look), look_text(&s.look));
        assert_eq!((back.look.build.nose_y, back.look.fringe), (0.2, 0.9));
        // whoever was made before there was a choice looks as they did
        let old = Save::parse("eldoria 11\nface 0.4 0.5 0.5 0.5 0.5 0.5");
        assert_eq!((old.look.build.nose_y, old.look.fringe), (0.5, 0.5));
    }
    #[test]
    fn legacy_dress_has_neutral_shape_and_keeps_its_piece_ids() {
        let s = Save::parse("eldoria 10\ndress 2 17 13 3 2 1 0 1 222222 333333 444444 none none 4");
        let w = s.look.wear;
        assert_eq!((w.top, w.bottom, w.hold), (17, 13, 4));
        assert_eq!(s.look.build.drape, 0.5);
        assert!(!w.bra);
        assert_eq!(w.lingerie, [0; 2]);
    }

    #[test]
    fn wardrobe_and_swapped_slots_survive_reload() {
        let mut s=Save::fresh("Ash","hunter","human");
        s.look.wear.own=2;
        s.look.wear.chosen=true;
        s.say("quick.0","potion");
        s.say("quick.1","mana");
        s.set("bag.mana",1.);
        s.put_on_belt(1,"potion");
        s.say("dress.active","iris");
        assert!(s.dressed()==s.look);
        s.set("wardrobe.iris",1.);
        let mut s=Save::parse(&s.text());
        assert_eq!((s.word("quick.0"),s.word("quick.1")),("mana","potion"));
        assert_eq!(s.dressed().outfit,Outfit::Gown);
        assert_eq!((s.belt(0),s.belt(1),s.free_key()),("mana","potion",Some(2)));
        // a place whose goods have run out is free, and gets them back if nobody has taken it
        s.set("bag.mana",0.);
        assert_eq!((s.belt(0),s.free_key()),("",Some(0)));
        s.set("bag.mana",2.);
        assert_eq!(s.belt(0),"mana");
        s.take_off_belt(1);
        assert_eq!((s.belt(1),s.belted("potion"),s.have("potion")),("",None,3));
        s.say("dress.active","armour");
        assert_eq!(s.dressed().wear.own,0);
        s.say("dress.active","");
        assert_eq!(s.dressed().wear.own,2);
    }

    #[test]
    fn quiver_is_bounded_and_stays_empty_on_reload() {
        let mut s=Save::fresh("Ash","hunter","human");
        assert_eq!(s.arrows(),50);
        assert!(s.shoot(49));
        assert!(!s.shoot(3));
        assert!(s.shoot(1));
        let mut s=Save::parse(&s.text());
        assert_eq!(s.arrows(),0);
        assert_eq!(s.restock_arrows(true),0);
        s.set("bag.stick",2.); s.set("bag.iron",1.);
        assert_eq!(s.restock_arrows(true),10);
        assert_eq!(s.have("iron")+s.have("stick"),0);
        for _ in 0..6 {s.restock_arrows(false);}
        assert_eq!((s.arrows(),s.u("gold")),(50,20));
    }
    #[test]
    fn a_save_comes_back_as_it_was() {
        let mut s = Save::fresh("Åsa of Öland", "mage", "elf");
        s.add("bag.herb", 4.0);
        s.look.build.waist = 0.27;
        s.look.build.ribcage = 0.82;
        s.look.build.thigh_width = 0.67;
        s.look.build.calf_width = 0.21;
        s.look.build.genital_size = 0.4;
        s.look.build.race = Race::Dwarf;
        s.look.wear.jacket = 2;
        s.look.build.bust = 0.7;
        s.look.build.bust_width = 0.8;
        s.look.build.projection = 0.6;
        s.look.build.spacing = 0.3;
        s.look.build.drape = 0.22;
        s.look.wear.bra = true;
        s.look.wear.lingerie = [9, 10];
        s.look.wear.cape_cut = 2;
        s.look.wear.scarf_cut = 1;
        s.look.wear.jacket_colour = Some(hex(0x335544));
        s.look.wear.top = u8::MAX;
        s.look.style = hair::Style::Braid;
        s.say("slot.mage.z", "mage.lance");
        let t = Save::parse(&s.text());
        assert_eq!(t.text(), s.text());
        assert_eq!(t.all("bag.").count(), 2);
        // and rubbish does no harm
        assert_eq!(Save::parse("name\n# level x\n#\n= a\nbody NaN 99 7\nwear 900 -4").look.build.bust, 1.0);
    }
    #[test]
    fn provisions_and_extended_keys_survive_reload() {
        let mut s = Save::fresh("Liv", "mage", "elf");
        assert_eq!((s.have("bread"), s.u("skin"), s.u("skins")), (0, 0, 0));
        s.say("quick.8", "waterskin");
        s.say("slot.mage.f7", "mage.lance");
        s.add("bag.bread", 2.);
        s.add("ready.bread", 1.);
        let t = Save::parse(&s.text());
        assert_eq!(t.word("quick.8"), "waterskin");
        assert_eq!(t.word("slot.mage.f7"), "mage.lance");
        assert_eq!((t.have("bread"), t.u("ready.bread")), (2, 0));
    }
    #[test]
    fn levels_follow_experience() {
        let mut s = Save::default();
        assert_eq!(s.level(), 1);
        s.set("exp", Save::xp_for(12));
        assert_eq!((s.level(), s.free_points()), (12, 33));
    }
}

#[test]
fn both_ear_controls_survive_a_round_trip() {
    let mut look = Look::default();
    look.build.ears = 0.21;
    look.build.ear_length = 0.94;
    let mut restored = Look::default();
    for line in look_text(&look).lines() {
        let (key,value) = line.split_once(' ').unwrap();
        look_line(&mut restored,key,value);
    }
    assert_eq!((restored.build.ears,restored.build.ear_length),(0.21,0.94));
    look_line(&mut restored,"features","0.1 0.5");
    assert_eq!(restored.build.ear_length,0.5);
}
