//! What one eats, drinks, brews, cooks and forges.

use super::combat::*;
pub use lore::trade::{forge_level, forge_need, is_potion};
use super::fighter::*;
use super::fx::*;
use super::kinds::*;
use super::wilds::*;
use super::*;
use crate::actors::clips::*;

pub fn buff_name(k: &str) -> &'static str {
    match k {
        "fed" => "Well Fed",
        "swift" => "Light Feet",
        "wolf" => "Wolf’s Bite",
        "hide" => "Thick Skin",
        "dragon" => "Dragon’s Heart",
        "bounce" => "Springy",
        "haste" => "Blade Dance",
        "oath" => "Iron Oath",
        "might" => "Strong",
        "haste2" => "Quick",
        "giant" => "Enormous",
        "flow" => "Flowing",
        "crit" => "Sharp Senses",
        "renew" => "Mending",
        "ward" => "Warded",
        "rested" => "Well Rested",
        "kindled" => "Burning Edge",
        "rimed" => "Frozen Edge",
        "charged" => "Storm Edge",
        "feather" => "Featherlight",
        "stone" => "Stoneskin",
        "overload" => "Overloaded",
        "warm" => "Warm",
        "tiny" => "Tiny",
        "float" => "Pondskipper",
        "midas" => "Golden Touch",
        "luck" => "Lucky",
        _ => "",
    }
}

impl Play {
    pub fn give(&mut self, id: &str, n: i32) {
        let k = format!("bag.{id}");
        let v = (self.s.get(&k) + n as f64).max(0.0);
        self.s.set(&k, v);
        if n > 0 {
            self.loot(item_name(id), n as u32, id);
        }
    }
    /// Meat or fish of any sort, the cheapest first.
    fn group(&self, k: &str) -> Vec<String> {
        let mut l: Vec<(String, u32)> = self.s.all("bag.").filter_map(|(id, _)| item(id).map(|i| (id.to_string(), i))).filter(|(id, i)| i.raw && if k == "@fish" { i.fish && !i.cook.is_empty() } else { i.kind == "meat" && id != "dragon" }).map(|(id, i)| (id, i.sell)).collect();
        l.sort_by_key(|q| q.1);
        l.into_iter().map(|q| q.0).collect()
    }
    pub fn larder(&self, k: &str) -> u32 {
        if k.starts_with('@') { self.group(k).iter().map(|id| self.s.have(id)).sum() } else { self.s.have(k) }
    }
    pub fn stocked(&self, need: &[(&str, u32)]) -> bool {
        need.iter().all(|(k, n)| self.larder(k) >= *n)
    }
    fn spend(&mut self, need: &[(&str, u32)]) {
        for (k, n) in need {
            if !k.starts_with('@') {
                self.give(k, -(*n as i32));
                continue;
            }
            let mut left = *n;
            for id in self.group(k) {
                let u = left.min(self.s.have(&id));
                self.give(&id, -(u as i32));
                left -= u;
                if left == 0 {
                    break;
                }
            }
        }
    }
    pub fn prepare(&mut self, d: &Recipe) -> bool {
        if !self.stocked(d.need) {
            return false;
        }
        self.s.why(format!("cook {}", d.id));
        self.spend(d.need);
        self.give(d.id, d.n as i32);
        if self.men[0].is("hunter") {
            self.hone("hunter", 0.8);
        }
        self.snd("sizzle", None, 1.0);
        self.earn(6 + (item(d.id).map_or(0, |i| i.sell) as f32 * 0.25) as u32);
        self.s.add("deed.cooked", 1.0);
        self.store();
        true
    }
    pub fn hone(&mut self, id: &str, n: f32) {
        if let Some(l) = self.s.hone(id, n, 20) {
            self.snd("level", None, 0.8);
            let c = class(id).craft;
            self.tell(format!("{c} is now {l}."));
        }
    }
    pub fn cook(&mut self, id: &str) {
        let n = self.s.have(id);
        if let (Some(i), true) = (item(id), n > 0) {
            self.s.why(format!("roast {id}"));
            self.give(id, -(n as i32));
            self.give(i.cook, n as i32);
            self.snd("sizzle", None, 1.0);
            self.store();
        }
    }
    /// The skill a station asks for. Whoever has another calling only knows the basics.
    pub fn skill_for(&self, brew: bool) -> i32 {
        let c = if brew { "alchemist" } else { "smith" };
        if self.men[0].is(c) { self.s.craft(if brew {c}else{"forging"}).0 as i32 } else { -1 }
    }
    /// 0 is watery, 3 a masterwork.
    fn grade(&mut self, lv: u32, bench: f32) -> usize {
        let k = self.skill_for(true);
        if k < 0 {
            return 0;
        }
        let x = self.rng.f() * 0.55 + ((k - lv as i32) as f32 * 0.055).clamp(0.0, 0.55) + bench * 0.16 + self.s.stat("sen") * 0.004;
        if x > 0.98 { 3 } else if x > 0.62 { 2 } else if x > 0.2 { 1 } else { 0 }
    }
    pub fn brew(&mut self, b: &Recipe, bench: f32) -> Option<String> {
        if !self.stocked(b.need) || self.skill_for(true) < b.lv as i32 {
            return None;
        }
        let g = if b.id == "phoenix" { 1 } else { self.grade(b.lv, bench) };
        self.s.why(format!("brew {} {g}", b.id));
        self.spend(b.need);
        let id = if g == 1 { b.id.to_string() } else { format!("{}~{g}", b.id) };
        self.give(&id, b.n as i32);
        self.hone("alchemist", 1.2 + b.lv as f32 * 0.35);
        self.snd("bubble", None, 1.0);
        self.earn(8 + b.lv * 14);
        self.s.add("deed.brewed", b.n as f64);
        self.store();
        Some(id)
    }
    pub fn forge(&mut self, cls: &str, t: usize, slot: char) -> Option<String> {
        if !self.near_forge() || !self.men[0].is("smith") || !lore::arms::known(slot, t) || lore::arms::manner(slot, t).only {return None}
        let need = forge_need(t, slot);
        if !self.stocked(&need) || self.skill_for(false) < forge_level(t) as i32 {
            return None;
        }
        self.s.why(format!("forge {cls} {t} {slot}"));
        self.spend(&need);
        let id = format!("{slot}.{cls}.{t}");
        self.give(&id, 1);
        let t = lore::arms::tier(t);
        self.hone("smith", 2.0 + t as f32 * 1.1);
        if let Some(level)=self.s.hone("forging",lore::equipment::practice(t,slot),20){
            self.tell(format!("Forging reached level {level}."));
        }
        self.snd("anvil", None, 1.0);
        self.earn((20 + t * t * 26) as u32);
        self.s.add("deed.forged", 1.0);
        self.store();
        Some(id)
    }
    /// Three strokes of the hammer, and there it is.
    pub fn work_forge(&mut self, cls: &'static str, t: usize, slot: char) {
        self.work = Some(Work::Forge(cls, t, slot));
        let yaw = self.men[0].yaw;
        self.act(0, "do.smith", &clips::SMITH, Do { face: Some(yaw), walk: 0.0, lock: 1.6, at: vec![(0.4, 0), (0.95, 1), (1.5, 2)], ..Default::default() });
    }
    pub fn change_dress(&mut self, id: &str) {
        if !id.is_empty(){
            if id!="armour" && !self.s.on("off.a"){
                self.strip('a');
                if !self.s.on("off.a"){return}
            }
            self.clear_suit();
        }
        self.s.say("dress.active",id);
        self.layers();
        self.men[0].look=self.s.dressed();
    }
    /// Exchange gear in the bag with the equipped item.
    pub fn wear(&mut self, id: &str) -> bool {
        let Some((slot, c, t)) = gear_of(id) else { return false };
        let off = !lore::growth::dons(&self.s, slot);
        if c.id != self.men[0].cls.id || self.s.gear(c.id, slot) == t && !off || self.s.level() < lore::arms::level(slot, t) || self.s.have(id) == 0 {
            return false;
        }
        self.s.why(format!("wear {id}"));
        let previous=self.s.gear(c.id,slot);
        self.give(id, -1);
        if !off { self.give(&format!("{slot}.{}.{previous}",c.id),1); }
        self.s.set(&format!("off.{slot}"), 0.0);
        if slot=='a' { self.change_dress("armour"); }
        self.s.set(&format!("gear.{}.{slot}", c.id), t as f64);
        let k = self.men[0].life / self.men[0].max;
        self.refit();
        self.men[0].life = (self.men[0].max * k).round();
        self.snd("equip", None, 1.0);
        self.store();
        true
    }
    /// Puts the weapon or the armour in the bag, and goes without.
    pub fn strip(&mut self, slot: char) {
        if !lore::growth::dons(&self.s, slot) || self.men[0].busy() {
            return;
        }
        let c = self.men[0].cls.id;
        self.s.why(format!("strip {slot}"));
        self.give(&format!("{slot}.{c}.{}", self.s.gear(c, slot)), 1);
        self.s.set(&format!("off.{slot}"), 1.0);
        if slot == 'a' && self.s.word("dress.active") == "armour" {
            self.change_dress("");
        }
        let k = self.men[0].life / self.men[0].max;
        self.refit();
        self.men[0].life = (self.men[0].max * k).round();
        self.snd("equip", None, 1.0);
        self.store();
    }
    pub fn butcher(&mut self, i: usize) {
        if self.men[0].busy() {
            return;
        }
        let c = &self.foes[i].c;
        let y = (c.pos - self.men[0].pos).yaw();
        let big = c.boss;
        self.work = Some(Work::Butcher(c.id));
        self.act(0, "do.butcher", &BUTCHER, Do { face: Some(y), walk: 0.0, still: true, speed: if big { 0.55 } else { 1.0 }, lock: 1.45, at: vec![(0.4, 0), (0.76, 0), (1.12, 0), (1.3, 1)], ..Default::default() });
    }
    /// How much one has of something that can be eaten as it is, whether it was bought, cooked or found.
    pub fn portions(&self, id: &str) -> u32 {
        if item(id).is_some_and(|i| !i.raw && !i.uses && i.heal > 0.0) { self.s.have(id) } else { 0 }
    }
    /// Eats something out of the bag, on a quick key or not.
    pub fn eat(&mut self, id: &str) -> bool {
        let Some(it) = item(id) else { return false };
        let p = &self.men[0];
        if self.portions(id) == 0 || !p.alive || p.busy() {
            return false;
        }
        self.work = Some(Work::Eat(id.to_string()));
        let c = if matches!(it.kind, "drink" | "jar" | "bowl") { &DRINK } else { &EAT };
        let yaw = self.men[0].yaw;
        self.men[0].eats = if it.id == "stew" { "bowl" } else { hand(it.kind) };
        self.men[0].sips = it.colour;
        self.act(0, "do.eat", c, Do { face: Some(yaw), walk: 0.55, lock: 1.05, at: vec![(0.45, 0), (0.8, 1)], ..Default::default() });
        true
    }
    pub fn quaff(&mut self, id: &str) {
        let Some(it) = item(id) else { return };
        if self.s.have(id) == 0 {
            return self.tell(format!("You have no {}. Juniper sells it at The Bubbling Cauldron.", it.name));
        }
        let p = &self.men[0];
        if it.id == "energy" && p.energy >= p.stamina { return self.tell("Energy is full."); }
        if it.heals && p.life >= p.max {
            return self.tell("You are already at full health.");
        }
        if p.busy() || !p.alive {
            return;
        }
        self.work = Some(Work::Drink(id.to_string()));
        let yaw = p.yaw;
        self.men[0].eats = "bottle";
        self.men[0].sips = it.colour;
        self.act(0, "do.drink", &DRINK, Do { face: Some(yaw), walk: 0.7, lock: 0.7, speed: 1.35, at: vec![(0.85, 0)], ..Default::default() });
    }
    /// Flowers for everybody nearby.
    fn posy(&mut self) {
        if self.s.have("posy") == 0 || !self.men[0].alive {
            return;
        }
        let p = self.men[0].pos;
        let l: Vec<usize> = (0..self.folk.len()).filter(|i| self.folk[*i].c.active && !self.folk[*i].c.dead && (self.folk[*i].c.pos - p).flat() < 6.0).collect();
        if l.is_empty() {
            return self.tell("There is nobody here to give them to.");
        }
        self.give("posy", -1);
        for i in l {
            self.feel(i, 7.0);
            let q = self.folk[i].c.pos;
            self.fx.icon(q + v3(0., 2.3, 0.), Shape::Heart, 0xff9ab8, Icon { size: 0.5, life: 1.2, ..Default::default() });
            if self.rng.f() < 0.5 {
                let t = self.pick(&["For me? They match nothing I own. I love them.", "Oh! Nobody ever brings flowers to work.", "You shouldn’t have. No, you should. More often."]);
                self.folk[i].say(t, 3.2);
            }
        }
        self.snd("equip", Some(p), 0.8);
        self.store();
    }
    pub fn use_item(&mut self, id: &str) {
        if id == "posy" {
            return self.posy();
        }
        if is_potion(id) { self.quaff(id) } else { let _ = self.eat(id); }
    }
    /// The keys 1 to 9.
    pub fn quick(&mut self, i: usize) {
        let id = self.s.belt(i).to_string();
        match id.as_str() {
            "" => self.tell("Nothing on that key. Drag something there from your bag."),
            "waterskin" => self.sip(),
            "tent" => self.build_tent(),
            "campfire" => self.build_fire(),
            _ if gear_of(&id).is_some() => {
                if self.wear(&id) { self.tell(format!("{} equipped.", item_name(&id))); } else { self.tell("You cannot wear that yet."); }
            }
            _ => match item(&id) {
                Some(i) if i.uses || self.portions(&id) > 0 => self.use_item(&id),
                Some(i) if i.raw => self.tell(format!("{} has to be cooked first.", i.name)),
                _ => self.tell(format!("{} is of no use by itself.", item_name(&id))),
            },
        }
    }
    pub fn dine(&mut self) {
        let hero = &self.men[0];
        if hero.busy() || !hero.alive || hero.mount.is_some() { return; }
        let seat = self.w.built.row("inn.seats").into_iter()
            .filter(|s| (s.pos - hero.pos).flat() < 15.0 &&
                !self.folk.iter().any(|f| (f.c.pos - s.pos).flat() < 0.57))
            .min_by(|a,b| (a.pos - hero.pos).flat().total_cmp(&(b.pos - hero.pos).flat()));
        let Some(seat) = seat else { return self.tell("No free table nearby."); };
        if !self.pay(12) { return; }
        self.close();
        self.men[0].pos = seat.pos;
        self.men[0].vel = Vec3::ZERO;
        self.men[0].eats = "";
        self.work = Some(Work::Meal);
        self.act(0, "do.meal", &SITCHAIR, Do { face: Some(seat.yaw), walk: 0.0, still: true,
            speed: 2.0, lock: 8.8, at: vec![(2.0, 0), (6.0, 1)], ..Default::default() });
    }
    pub fn nourish(&mut self, food: f32, drink: f32) {
        for (k, v) in [("food", food), ("water", drink)] {
            let n = (self.s.f(k) + v).clamp(0.0, 100.0);
            self.s.set(k, n as f64);
        }
    }
    fn buff(&mut self, k: &'static str, t: f32) {
        if !k.is_empty() {
            let b = self.men[0].buffs.entry(k).or_insert(0.0);
            *b = b.max(t);
        }
    }
    /// What happens during a movement that is not a skill: eating, working, building.
    pub fn odd_deed(&mut self, id: u32, skill: &'static str, e: u8) {
        if id != 0 {
            return;
        }
        let Some(w) = self.work.clone() else { return };
        let (p, max) = (self.men[0].pos, self.men[0].max);
        match (skill, w, e) {
            ("do.butcher", Work::Butcher(q), 0) => {
                if let Some(f) = self.foes.iter().find(|f| f.c.id == q) {
                    let (at, b) = (f.c.pos, f.c.blood);
                    self.snd("butcher", Some(p), 1.0);
                    self.fx.chunk(at + v3(0., 0.5, 0.), b, 5, 3.0, 0.07, 0.6);
                }
            }
            ("do.butcher", Work::Butcher(q), _) => {
                self.work = None;
                let hunter = self.men[0].is("hunter");
                let Some(f) = self.foes.iter_mut().find(|f| f.c.id == q && f.c.dead && !f.c.carved) else { return };
                f.c.carved = true;
                f.c.corpse = 1.2;
                self.s.why(format!("carve {}", f.key));
                let (l, at) = (f.c.yields.clone(), f.c.pos);
                for (k, lo, hi) in l {
                    let n = lo + self.rng.below((hi - lo + 1) as usize) as u32;
                    let two = hunter && item(k).is_some_and(|i| matches!(i.kind, "meat" | "jelly"));
                    self.give(k, (n * if two { 2 } else { 1 }) as i32);
                }
                self.snd("pickup", None, 1.0);
                self.fx.puff(at, &[0xd8cfbf], Cloud { n: 8, size: 0.35, ..Default::default() });
                self.store();
            }
            ("do.smith", Work::Forge(cls, t, slot), e) => {
                let yaw = self.men[0].yaw;
                self.snd("anvil", Some(p), 1.0);
                self.fx.spark(p + Vec3::heading(yaw) * 0.9 + v3(0., 1.0, 0.), 0xffd27a, 12, 5.0, 0.04, 0.4, None);
                if e == 2 {
                    self.work = None;
                    if let Some(id) = self.forge(cls, t, slot) {
                        self.notice("Forged", &[sheet::b(item_name(&id)), item_desc(&id)]);
                    }
                }
            }
            ("do.meal", Work::Meal, 0) => {
                self.tell("Your stew and water are served.");
                self.snd("munch", Some(p), 1.0);
            }
            ("do.meal", Work::Meal, _) => {
                self.work = None;
                self.nourish(75.0, 60.0);
                self.buff("fed", 120.0);
                self.store();
            }
            ("do.eat", _, 0) => self.snd("munch", Some(p), 1.0),
            ("do.eat", Work::Eat(k), _) => {
                self.work = None;
                let Some(it) = item(&k).filter(|_| self.portions(&k) > 0) else { return };
                self.s.why(if k == "dragon_c" { "feast" } else { "" });
                self.give(&k, -1);
                self.snd("munch", Some(p), 1.0);
                let n = max * it.heal * if self.men[0].is("alchemist") { 1.25 } else { 1.0 };
                self.heal(0, n, false);
                self.s.add("eaten", 1.0);
                self.nourish(it.food, it.drink);
                self.fx.icon(p + v3(0., 2.2, 0.), Shape::Heart, 0xd9737c, Icon { size: 0.6, life: 0.8, ..Default::default() });
                let r = self.rng.f();
                if k == "goblin_c" {
                    if r < 0.55 {
                        self.buff("crit", 75.0);
                        self.tell("Genius! Critical hits come easily for 75 s.");
                    } else {
                        self.men[0].sick = 5.0;
                        self.tell("That was the other kind of surprise.");
                    }
                }
                if k == "dragon_c" {
                    self.s.add("vigor", 15.0);
                    self.refit();
                    self.tell("Your heart beats like a forge. Permanently +15 life!");
                    self.fx.pillar(p, 1.0, 6.0, 0xf2a03d, 0.8);
                }
                self.buff(it.buff.0, it.buff.1);
                self.buff(it.also.0, it.also.1);
                self.store();
            }
            ("do.drink", Work::Drink(k), _) => {
                self.work = None;
                let Some(it) = item(&k).filter(|_| self.s.have(&k) > 0) else { return };
                self.give(&k, -1);
                self.potion(it.id, GRADES[grade_of(&k)].1);
                self.nourish(it.food, it.drink);
                self.snd("bubble", Some(p), 1.0);
                self.fx.puff(p + v3(0., 1., 0.), &[it.colour], Cloud { n: 12, size: 0.22, rise: 2.0, ..Default::default() });
                self.store();
            }
            _ => self.wild_deed(skill, e),
        }
    }
    fn potion(&mut self, id: &str, k: f32) {
        let (max, pool, p) = (self.men[0].max, self.men[0].pool, self.men[0].pos);
        match id {
            "potion" => self.heal(0, max * 0.35 * k, false),
            "potion2" => self.heal(0, max * 0.7 * k, false),
            "energy" => self.men[0].energy = (self.men[0].energy + 55. * k).min(self.men[0].stamina),
            "mana" => self.men[0].gain(pool * 0.5 * k),
            "mana2" => {
                self.men[0].gain(pool);
                self.buff("flow", 12.0 * k);
            }
            "might" => self.buff("might", 30.0 * k),
            "iron_p" => self.buff("hide", 45.0 * k),
            "swift" => self.buff("haste2", 40.0 * k),
            "antidote" => {
                let f = &mut self.men[0];
                (f.sick, f.burn, f.slow) = (0.0, 0.0, 0.0);
                self.heal(0, max * 0.1 * k, false);
            }
            "ember" => self.s.set("warmth", 100.0),
            "shade" => self.men[0].hidden = 9.0 * k,
            "tiny_p" => self.resize("tiny"),
            "giant_p" => self.resize("giant"),
            "cloud" => self.buff("feather", 60.0 * k),
            "float" => self.buff("float", 90.0 * k),
            "thunder" => {
                self.men[0].buffs.remove("kindled");
                self.men[0].buffs.remove("rimed");
                self.buff("charged", 60.0 * k);
            }
            "goldfinger" => {
                self.buff("midas", 90.0 * k);
                self.fx.puff(p + v3(0., 1., 0.), &[0xfff2b8, 0xf0c25a, 0xc99a45], Cloud { n: 22, size: 0.35, speed: 3.0, ..Default::default() });
                self.snd("coin", Some(p), 1.0);
            }
            "hiccup" => {
                self.voice("dragon", "chuff", p, 0.7);
                self.zone(Zone { kind: "hiccup", owner: 0, pos: p, tied: true, life: 7.0, every: 0.8, ..Default::default() });
            }
            "honey_p" => {
                self.rune(p, 6.0, 0xf0b84a, 8.0, Paint::Alchemy, 0.2);
                self.dim = self.dim.max(1.0);
                self.zone(Zone { kind: "honey", owner: 0, pos: p, life: 9.0, every: 0.5, ..Default::default() });
            }
            "fizz" => self.dye(),
            "charm" => {
                let l: Vec<usize> = (0..self.folk.len()).filter(|i| self.folk[*i].c.active && !self.folk[*i].c.dead && self.folk[*i].role != folk::Role::Guard && (self.folk[*i].c.pos - p).flat() < 12.0).collect();
                for i in &l {
                    self.feel(*i, 22.0);
                    let q = self.folk[*i].c.pos;
                    self.fx.icon(q + v3(0., 2.3, 0.), Shape::Heart, 0xff9ab8, Icon { size: 0.7, life: 1.4, ..Default::default() });
                    if self.rng.f() < 0.5 {
                        let t = self.pick(&["Have you always had such nice elbows?", "I like your boots. I like ALL your boots.", "You should come for dinner. Bring yourself.", "Has anyone told you that you smell of roses?"]);
                        self.folk[*i].say(t, 3.4);
                    }
                }
                let n = l.len();
                self.tell(if n > 0 { format!("{n} {} the world of you.", if n == 1 { "person thinks" } else { "people think" }) } else { "You are very charming. Nobody is here to see it.".into() });
            }
            "giggle" => {
                for i in 0..self.folk.len() {
                    if self.folk[i].c.active && !self.folk[i].c.dead && (self.folk[i].c.pos - p).flat() < 14.0 {
                        self.feel(i, 5.0);
                        let t = self.pick(&["Ha! Hahaha! Why is that LAMP so funny?", "Stop it! Stop! Oh, my ribs!", "He he. Turnip."]);
                        self.folk[i].say(t, 3.4);
                    }
                }
                for m in self.round(0, p, 11.0) {
                    self.stagger(m.who, if m.boss { 2.0 } else { 3.4 });
                    self.fx.icon(m.pos + v3(0., m.height + 0.3, 0.), Shape::Star, 0xffe27a, Icon { size: 0.6, spread: 0.6, life: 1.4, ..Default::default() });
                }
                self.voice("goblin", "alert", p, 0.8);
            }
            "mischief" => match self.round(0, p, 16.0).first().copied() {
                Some(m) => {
                    self.transmute(0, m.who);
                    self.tell("Somebody is having a strange day.");
                }
                None => self.tell("The jar rattles. There is nobody here to be mischievous to."),
            },
            "mystery" => {
                let t = match self.rng.below(12) {
                    0 => { self.buff("giant", 20.0); "You are enormous." }
                    1 => { self.buff("tiny", 25.0); "Everything else got very big." }
                    2 => { self.buff("feather", 40.0); "The ground lets go of you." }
                    3 => { self.heal(0, max, false); "All better. All of it." }
                    4 => { self.men[0].sick = 8.0; "That was soap." }
                    5 => { self.dye(); "It was hair dye." }
                    6 => { self.potion("hiccup", 1.0); "It is coming back UP." }
                    7 => { self.buff("crit", 90.0); self.buff("might", 60.0); "You feel like a poem about swords." }
                    8 => { self.buff("midas", 90.0); "Your fingers are going gold." }
                    9 => {
                        let n = self.rng.range(20.0, 400.0).round();
                        self.s.add("gold", n as f64);
                        self.snd("coin", None, 1.0);
                        "There were coins at the bottom."
                    }
                    10 => { self.men[0].hidden = 12.0; "Where did you go?" }
                    _ => { self.men[0].vy = 15.0; "UP!" }
                };
                self.tell(t);
            }
            _ => {}
        }
    }
    fn resize(&mut self, k: &'static str) {
        self.men[0].buffs.remove("giant");
        self.men[0].buffs.remove("tiny");
        self.buff(k, if k == "giant" { 25.0 } else { 45.0 });
        if k == "giant" {
            self.buff("might", 25.0);
        }
    }
    /// A new colour of hair, for good.
    fn dye(&mut self) {
        let c = *self.rng.pick(&[0xd98a9b, 0x7a5ac0, 0x4f86b8, 0x4c8f7a, 0xb0403d, 0xefe6c8, 0xe0bb5c, 0x8fdc9a, 0xff9ad0, 0x6fd3e8, 0x2a2434, 0xf07a3a]);
        self.s.look.hair = hex(c);
        self.men[0].look = self.s.dressed();
        let p = self.men[0].pos;
        self.fx.puff(p + v3(0., 1.6, 0.), &[0xff9ad0, 0x8fdc9a, 0x6fd3e8, 0xffe27a], Cloud { n: 30, size: 0.35, speed: 3.0, ..Default::default() });
        self.snd("learn", Some(p), 0.7);
        self.tell("Your scalp tingles. Somebody nearby says “oh.”");
    }
    pub fn odd_ticks(&mut self, z: &mut Zone) {
        match z.kind {
            "hiccup" => {
                let (p, y) = (z.pos, self.men[0].aim_yaw);
                self.snd("fire", Some(p), 1.2);
                for _ in 0..26 {
                    let (a, v) = (y + self.rng.range(-0.4, 0.4), self.rng.range(7.0, 15.0));
                    let (s, up, c) = (self.rng.range(0.16, 0.42), self.rng.range(-1.0, 1.4), *self.rng.pick(&[0xfffbe0, 0xffd27a, 0xf2933d]));
                    self.fx.drift(p + Vec3::heading(y) * 0.5 + v3(0., 1.55, 0.), Vec3::heading(a) * v + v3(0., up, 0.), s, 0.8, 0.0, 0.5, hex(c), 0.95, Shape::Puff);
                }
                for d in [2.0, 4.4, 6.6] {
                    let q = self.ground(p + Vec3::heading(y) * d);
                    self.area(0, q, 1.3 + d * 0.28, 24.0, Hit { elem: Elem::Fire, kb: 2.0, stun: 0.15, dot: true, ..Default::default() });
                }
            }
            "honey" => {
                for m in self.round(0, z.pos, 14.0) {
                    if let Some(c) = self.creature(m.who) {
                        c.st.slow = c.st.slow.max(1.4);
                    }
                }
            }
            "wave" | "scorch" => self.wyrm_zone(z, false),
            _ => {}
        }
    }
    pub fn odd_ends(&mut self, z: &mut Zone) {
        if z.kind == "sky" {
            self.wyrm_zone(z, true);
        }
    }
}
/// How different sorts of food are held.
fn hand(kind: &'static str) -> &'static str {
    match kind {
        "meat" | "roast" | "feast" => "meat",
        "plate_f" | "pie" | "pancake" => "slice",
        "drink" => "mug",
        "jar" => "jug",
        "bowl" | "noodles" | "ice" | "jelly" => "bowl",
        "herb" | "leaf" => "leaf",
        "skewer" | "carrot" | "bread" | "cheese" | "fish" | "mushroom" | "egg" | "dumpling" | "riceball" | "pear" | "orange" | "plum" | "grapes" | "cabbage" | "onion" => kind,
        _ => "apple",
    }
}
