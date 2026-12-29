//! Life in the wild: pick, chop, dig, light a fire, pitch a tent, fish, and get through the night.

pub use lore::tables::{RODS, TOOLS};
use super::fighter::*;
use super::foes::*;
use super::fx::*;
use super::kinds::*;
use super::*;
use crate::actors::clips::*;
use crate::world::flora::{Grown, Kind as Plant, BOULDER};

const TREES: [Plant; 4] = [Plant::Broad, Plant::Pine, Plant::Silver, Plant::Acacia];

/// What the hands are doing.
#[derive(Clone)]
pub enum Work {
    Forge(&'static str, usize, char),
    Butcher(u32),
    Meal,
    Eat(String),
    Drink(String),
    Pick(Grown),
    Chop(Grown),
    /// Breaking a boulder.
    Quarry(Grown),
    Dig(usize),
    Coffer(usize),
    Fire(Vec3),
    Tent(Vec3),
    Water(Vec3, bool),
    Sip,
    Cast,
}
pub struct Camp {
    pub fire: Option<(Vec3, f32)>,
    pub tent: Option<(Vec3, f32)>,
}
pub struct Fallen {
    pub t: f32,
    pub at: ink::mesh::Inst,
    pub kind: Plant,
    pub yaw: f32,
    grown: Grown,
    day: f64,
    down: bool,
}
impl Fallen {
    pub fn grown(&self) -> &Grown {
        &self.grown
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bite {
    Fly,
    Wait,
    Bite,
    Fight,
}
pub struct Angle {
    pub at: Vec3,
    pub state: Bite,
    t: f32,
    wait: f32,
    yaw: f32,
    pub reel: f32,
    pub tension: f32,
    surge: f32,
    dir: f32,
    power: f32,
    fish: &'static str,
    pub bob: Vec3,
}
/// A thing one can do right here: how close, words, what, and which key.
#[derive(Clone)]
pub struct Offer {
    pub d: f32,
    pub text: String,
    pub what: Deed,
    pub other: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Talk(u32),
    TalkMan(u32),
    Dragon(usize),
    Carve(u32),
    Chest(usize),
    Stone(usize),
    Board,
    Branch,
    Lodge,
    Mess,
    Forage,
    Chop,
    Quarry,
    Drink,
    Cast,
    SleepTent,
    SleepBed(u32),
    Strike,
    Hearth,
    Sealed,
    Dig(usize),
    Coffer(usize),
    Lot(usize),
    Visit(usize),
    /// Somebody else's hero.
    Player(u32),
    Furnish(usize),
    Shelves(usize),
    Bench(&'static str),
    Study(u32),
    Stair,
    StairDown,
    Bail,
    Pat,
}

impl Play {
    fn lucky(&mut self, n: f32) -> i32 {
        (n * self.s.luck() + self.rng.f()).floor() as i32
    }
    pub fn hands_free(&self) -> bool {
        let p = &self.men[0];
        !p.busy() && p.mount.is_none() && p.alive && p.air < 0.2 && self.angling.is_none()
    }
    fn job(&mut self, w: Work, skill: &'static str, c: &'static Clip, to: Vec3, at: Vec<(f32, u8)>, speed: f32) {
        let y = (to - self.men[0].pos).yaw();
        self.work = Some(w);
        self.act(0, skill, c, Do { face: Some(y), walk: 0.0, still: true, at, speed, ..Default::default() });
    }
    /// Repeats a movement with a tool a number of times.
    fn toil(&mut self, w: Work, skill: &'static str, tool: &'static str, c: &'static Clip, to: Vec3, n: usize) {
        self.job(w, skill, c, to, vec![], 1.0);
        self.men[0].tool = tool;
        if let Some(a) = &mut self.men[0].action {
            a.lock = n as f32 * c.dur;
            a.dur = a.lock;
            a.events = (0..n).map(|i| (i as f32 * c.dur + c.hit.max(0.2), 0)).chain([(a.lock - 0.03, 1)]).collect();
        }
    }
    /// Whether somebody has picked it already, as the server remembers it: once a day is all it gives there.
    pub fn plucked(&self, g: &Grown) -> bool {
        self.net.is_some() && self.s.get(&online::plant(g, "picked")) > 0.0
    }
    pub fn grown_here(&self) -> Option<(Grown, bool)> {
        let p = self.men[0].pos;
        if let Some(t) = self.w.flora.growing(p, 1.9, &TREES) {
            return Some((t, true));
        }
        let day = self.s.get("day");
        if let Some(b) = self.w.flora.growing(p, 1.7, &[Plant::Bush, Plant::Glowcap]).filter(|b| b.day != day && !self.plucked(b)) {
            return Some((b, false));
        }
        // small stones first: a boulder is only of interest when none lies at one's feet
        self.w.flora.growing(p, 1.5, &[Plant::Pebble]).or_else(|| self.w.flora.growing(p, 1.5, &[Plant::Rock])).map(|r| (r, false))
    }
    /// Boulders take a pickaxe. Nobody carries one of those off in their arms.
    pub fn break_rock(&mut self) {
        let Some((g, _)) = self.grown_here().filter(|g| g.0.kind == Plant::Rock && g.0.size > BOULDER) else { return };
        if !self.s.on("tools.pickaxe") {
            return self.tell("That boulder needs a pickaxe. Hakon at Ironheart Arms sells them. Small stones lie loose along the roads.");
        }
        let n = 3 + (g.size * 0.9) as usize;
        self.toil(Work::Quarry(g), "do.quarry", "tool.pickaxe", &MINE, g.pos, n.min(7));
    }
    pub fn forage(&mut self) {
        let Some((g, tree)) = self.grown_here() else { return };
        self.job(Work::Pick(g), "do.pick", if tree { &PICK } else { &GATHER }, g.pos, vec![(if tree { 0.7 } else { 0.6 }, 0)], 1.0);
    }
    pub fn chop(&mut self) {
        let Some((g, true)) = self.grown_here() else { return };
        if !self.s.on("tools.saw") && !self.s.on("tools.axe") {
            return self.tell("You need an axe or a saw. Hakon at Ironheart Arms sells both.");
        }
        let saw = self.s.on("tools.saw");
        self.toil(Work::Chop(g), "do.chop", if saw { "tool.saw" } else { "tool.axe" }, if saw { &SAWING } else { &CHOPWOOD }, g.pos, if saw { 4 } else { 5 });
    }
    pub fn dig(&mut self, i: usize) {
        if !self.s.on("tools.pickaxe") {
            return self.tell("You need a pickaxe. Hakon at Ironheart Arms sells them.");
        }
        let Some(n) = self.deep.as_ref().and_then(|d| d.nodes.get(i)) else { return };
        let (p, hp) = (n.pos, n.hp);
        self.toil(Work::Dig(i), "do.dig", "tool.pickaxe", &MINE, p, hp as usize);
    }
    pub fn open_coffer(&mut self, i: usize) {
        let Some(c) = self.deep.as_ref().and_then(|d| d.chests.get(i)) else { return };
        let p = c.0;
        self.job(Work::Coffer(i), "do.coffer", &GATHER, p, vec![(0.5, 0)], 1.0);
    }
    pub fn kindling(&self) -> u32 {
        self.s.have("leaf") + self.s.have("bark")
    }
    pub fn can_fire(&self) -> bool {
        self.s.have("stick") >= 3 && self.s.have("stone") >= 4 && (self.kindling() >= 2 || self.men[0].is("mage"))
    }
    pub fn make_kit(&mut self, kit: &str) {
        let Some(recipe) = lore::deeds::recipe(kit, self.men[0].cls.id, self.s.have("leaf")) else { return };
        if !self.stocked(&recipe) || kit == "waterskin" && self.s.u("skins") >= 4 { return; }
        self.s.why(format!("craft {kit}"));
        for (id, count) in recipe { self.give(id, -(count as i32)); }
        if kit == "waterskin" {
            self.s.add("skins", 1.0);
            self.tell("Fill your waterskin at a well or lake.");
        } else {
            self.give(kit, 1);
            self.tell("Open your bag to place it.");
        }
        self.store();
    }
    pub fn build_fire(&mut self) {
        if self.men[0].calm < 3.0 || !self.hands_free() {
            return self.tell("Not now.");
        }
        if self.s.have("campfire") == 0 || self.camp.fire.is_some() {
            return self.tell("You need a campfire kit and no other fire burning.");
        }
        let p = self.men[0].front(1.5, 0.0);
        let g = self.ground(p);
        if g.y < WATER + 0.1 && !self.below(self.men[0].pos) {
            return self.tell("Fire and water. Pick one.");
        }
        if self.on_stairs(p) || self.on_stairs(self.men[0].pos) {
            return self.tell("Not on the stairs.");
        }
        if in_city(g.x, g.z, 0.0) || indoors(g.x, g.z).is_some() && g.x < DEPTH {
            return self.tell("The guards take a dim view of campfires in the street.");
        }
        self.job(Work::Fire(g), "do.fire", &GATHER, g, vec![(0.6, 0)], 0.7);
    }
    pub fn feed_fire(&mut self) {
        let id = if self.s.have("log") > 0 { "log" } else { "stick" };
        if self.camp.fire.is_none() || self.s.have(id) == 0 {
            return self.tell("You have nothing to burn.");
        }
        self.give(id, -1);
        if let Some(f) = &mut self.camp.fire {
            f.1 = (f.1 + if id == "log" { 260.0 } else { 80.0 }).min(900.0);
            let p = f.0;
            self.snd("fire", Some(p), 0.7);
            self.fx.spark(p + v3(0., 0.4, 0.), 0xf7b45c, 12, 4.0, 0.05, 0.8, None);
        }
    }
    pub fn build_tent(&mut self) {
        if self.men[0].calm < 3.0 || !self.hands_free() {
            return self.tell("Not now.");
        }
        if self.s.have("tent") == 0 || self.camp.tent.is_some() {
            return self.tell("You need a tent in your bag and no other tent pitched.");
        }
        let g = self.ground(self.men[0].front(2.6, 0.0));
        if haven(g.x, g.z) < -2.0 || self.below(g) || self.w.solids.blocked(g.x, g.z, 1.6) || g.y < WATER + 0.3 {
            return self.tell("There is no room for a tent here.");
        }
        self.job(Work::Tent(g), "do.tent", &GATHER, g, vec![(0.6, 0)], 0.6);
    }
    pub fn pitch(&mut self, p: Vec3, yaw: f32) {
        for q in [-1.0f32, 1.0] {
            self.w.solids.block(Block { x: p.x + yaw.cos() * q * 1.25, z: p.z - yaw.sin() * q * 1.25, a: 0.28 + yaw.sin().abs() * 1.1, b: 0.28 + yaw.cos().abs() * 1.1, h: 1.4, round: false });
        }
        self.camp.tent = Some((p, yaw));
    }
    fn clear_tent(&mut self) {
        let Some((p, yaw)) = self.camp.tent.take() else { return };
        for q in [-1.0f32, 1.0] {
            self.w.solids.unblock(p.x + yaw.cos() * q * 1.25, p.z - yaw.sin() * q * 1.25);
        }
    }
    /// Rebuild collision and visuals together when the server corrects a placement.
    pub fn sync_tent(&mut self) {
        self.clear_tent();
        if self.s.get("tent.until") > lore::deeds::wall_time() {
            let at = v3(self.s.f("tent.x"), 0., self.s.f("tent.z"));
            self.pitch(self.ground(at), self.s.f("tent.r"));
        }
    }
    pub fn strike_tent(&mut self, refund: bool) {
        let Some((p, _)) = self.camp.tent else { return };
        if refund && (p - self.men[0].pos).flat() > 4.0 { return; }
        self.clear_tent();
        self.s.why(if refund { "strike" } else { "decay" });
        self.s.forget("tent.");
        if refund {
            self.give("tent", 1);
        }
        self.store();
    }
    pub fn inn_hours(&self) -> f64 {
        room_hours(&self.s)
    }
    pub fn inn_key(&self) -> bool { self.inn_hours() > 0.0 }
    pub fn setup_inn(&mut self) {
        for (x,z,a,b,h) in ROOM_BLOCKS {
            self.w.solids.block(crate::world::map::Block { x,z,a,b,h,round:false });
        }
        self.inn_lock();
    }
    pub fn inn_lock(&mut self) {
        let p = self.men[0].pos;
        // Never close the door on a guest or lock them inside after expiry.
        let open = self.inn_key() && !self.s.on("inn.camp") || ((25.5..30.83).contains(&p.x) && (23.48..26.8).contains(&p.z) && self.inn_open);
        if open == self.inn_open { return; }
        self.inn_open = open;
        if open { self.w.solids.unblock(29.56,24.0); }
        else { self.w.solids.block(crate::world::map::Block { x:29.56,z:24.0,a:0.78,b:0.07,h:5.2,round:false }); }
    }
    pub fn rent_inn(&mut self) {
        if self.inn_key() || self.inn_walk != 0 { return; }
        if self.s.get("gold") < 40.0 { return self.tell("You need 40 gold to rent a room."); }
        if !self.hands_free() { return self.tell("Dismount and finish what you are doing first."); }
        self.close();
        self.inn_walk = 1;
        self.tell("Follow Old Tam around the counter. Pay 40 gold when he hands you the key.");
    }
    /// Where one can rent a bed for the night outside of the capital: 1 for the tent at Cinderhollow, and then the inns
    /// of the other towns in their order. That is what stands in `inn.camp` about the one that is rented.
    pub fn lodging(&self) -> Option<(f64, &'static str)> {
        let p = self.men[0].pos;
        if (p.x + 435.0).hypot(p.z - 123.0) < 3.0 { return Some((1.0, "Cinderhollow guest tent")); }
        let h = lore::places::house_at(p.x, p.z).filter(|h| h.inn)?;
        Some((2.0 + lore::places::HOUSES.iter().position(|q| std::ptr::eq(q, h))? as f64, h.name))
    }
    /// Beside a bed that one has rented in such a place.
    pub fn at_rented_bed(&self) -> bool {
        let p = self.men[0].pos;
        self.inn_key() && self.lodging().is_some_and(|l| l.0 == self.s.get("inn.camp") && (l.0 == 1.0 || lore::places::by_a_bed(p.x, p.z).is_some()))
    }
    pub fn at_inn_bed(&self) -> bool {
        let p = self.men[0].pos;
        self.inn_key() && !self.s.on("inn.camp") && (25.7..30.32).contains(&p.x) && (24.07..26.65).contains(&p.z)
            && (p - v3(27.27,0.,25.31)).flat() < 2.45
    }
    pub fn bed_logout(&mut self, guest: bool) {
        if !self.hands_free() || self.men[0].in_bout || self.foes.iter().any(|e| !e.c.dead && e.c.active && e.fighting()) {
            return self.tell("You cannot rest during a fight or another action.");
        }
        if guest && !(self.at_inn_bed() || self.at_rented_bed()) { return self.tell("You need a valid room key and must stand beside the guest bed."); }
        let bonus = guest && !self.s.on("inn.used");
        self.close();
        if bonus {
            self.s.set("inn.rest", 1.0);
            self.s.set("inn.used", 1.0);
        }
        self.store();
        if self.s.write() { self.quit = true; }
        else {
            if bonus { self.s.set("inn.rest", 0.0); self.s.set("inn.used", 0.0); }
            self.tell("Could not save. You are still signed in.");
        }
    }
    /// Water within reach, and whether it is clean.
    pub fn water_near(&self) -> Option<(Vec3, bool)> {
        let p = &self.men[0];
        if let Some(w) = self.w.built.row("wells").iter().find(|w| (w.pos - p.pos).flat() < w.r.max(1.0) + 1.9) {
            return Some((w.pos, true));
        }
        (0..4).map(|i| p.front(0.8 + i as f32 * 0.6, 0.0)).find(|q| q.x < DEPTH && self.w.solids.flooded(q.x, q.z, 0.15)).map(|q| (v3(q.x, WATER, q.z), false))
    }
    pub fn skin_max(&self) -> f64 {
        3.0 * self.s.get("skins").max(0.0)
    }
    pub fn drink_from(&mut self) {
        let Some((w, clean)) = self.water_near() else { return };
        self.men[0].eats = "mug";
        self.job(Work::Water(w, clean), "do.water", &DRINK, w, vec![(0.85, 0)], 1.0);
    }
    pub fn sip(&mut self) {
        if self.skin_max() == 0.0 { return; }
        if !self.hands_free() {
            return;
        }
        if self.s.get("skin") < 1.0 {
            return self.tell("Your waterskin is empty. Fill it at a well, a fountain or a lake.");
        }
        self.work = Some(Work::Sip);
        let y = self.men[0].yaw;
        self.men[0].eats = "waterskin";
        self.act(0, "do.sip", &DRINK, Do { face: Some(y), walk: 0.7, lock: 0.8, speed: 1.2, at: vec![(0.9, 0)], ..Default::default() });
    }
    pub fn wild_deed(&mut self, skill: &'static str, e: u8) {
        let Some(w) = self.work.clone() else { return };
        let (p, yaw, day) = (self.men[0].pos, self.men[0].yaw, self.s.get("day"));
        if !matches!(skill, "do.chop" | "do.dig" | "do.quarry") {
            self.work = None;
        }
        match (skill, w) {
            ("do.pick", Work::Pick(g)) => {
                self.w.flora.pick(&g, day);
                let sort = match g.kind { Plant::Bush => "bush", Plant::Glowcap => "glowcap", Plant::Pebble | Plant::Rock => "stone", _ => "tree" };
                self.s.why(format!("pick {sort} {},{}.{}", g.key.0, g.key.1, g.n));
                self.show_growth(&g, "picked", if g.kind == Plant::Glowcap {
                    lore::deeds::wall_time() + 1200.0
                } else { day + 1.0 });
                let r = [self.rng.f(), self.rng.f(), self.rng.f(), self.rng.f(), self.rng.f(), self.rng.f()];
                self.snd("pickup", Some(p), 1.0);
                match g.kind {
                    Plant::Bush => {
                        let n = self.lucky(1.0 + r[0]);
                        self.give("herb", n);
                        if r[1] < 0.5 {
                            self.give("berries", 1 + (r[2] * 3.0) as i32);
                        }
                        if r[3] < 0.5 {
                            self.give("leaf", 2);
                        }
                        if r[4] < 0.4 {
                            self.give("button", 1 + (r[2] * 2.0) as i32);
                        }
                        if biome(g.pos.x as f64, g.pos.z as f64) == Biome::Deep && r[5] < 0.3 {
                            self.give("shroom", 1);
                        }
                    }
                    Plant::Glowcap => {
                        let (a, b) = (self.lucky(1.0), self.lucky(2.0));
                        self.give("shroom", a);
                        if r[0] < 0.6 {
                            self.give("button", b);
                        }
                    }
                    Plant::Pebble | Plant::Rock => {
                        let n = self.lucky(if g.kind == Plant::Rock { 1.3 } else { 2.0 }).max(1);
                        self.give("stone", n);
                        self.snd("stone", Some(p), 0.5);
                    }
                    _ => {
                        // leaves by hand or with a knife; bark takes a knife or an axe
                        let (knife, axe) = (self.s.on("tools.knife"), self.s.on("tools.axe"));
                        let n = self.lucky(if knife { 3.0 } else { 2.0 });
                        self.give("leaf", n);
                        if r[0] < 0.55 {
                            self.give("stick", 1);
                        }
                        if knife || axe {
                            let n = self.lucky(if knife { 2.0 } else { 1.0 });
                            self.give("bark", n);
                        } else {
                            self.hint("bark", "Bark needs a knife or an axe. The smith sells both.");
                        }
                        self.fx.puff(v3(g.pos.x, p.y + 1.8, g.pos.z), &[0x7fa356, 0x93b052], Cloud { n: 8, size: 0.14, speed: 1.4, ..Default::default() });
                    }
                }
                self.store();
            }
            ("do.chop", Work::Chop(g)) => {
                if e == 0 {
                    self.snd("chop", Some(p), 1.0);
                    let q = p + Vec3::heading(yaw) * 0.7 + v3(0., 1.0, 0.);
                    return self.fx.chunk(q, hex(0xc9a06a), 5, 3.0, 0.07, 0.7);
                }
                self.lay_down();
                let Some(at) = self.w.flora.fell(&g, true, &mut self.w.solids) else { return };
                self.w.ways.forget();
                self.grow_t = 0.0;
                self.fallen_trees.push(Fallen { t: 0.0, at, kind: g.kind, yaw, grown: g, day: day + 3.0, down: false });
                self.s.why(format!("fell {},{}.{}", g.key.0, g.key.1, g.n));
                self.show_growth(&g, "felled", day + 3.0);
                self.snd("timber", Some(p), 1.0);
                let n = self.lucky(if self.s.on("tools.saw") { 3.0 } else { 2.0 });
                self.give("log", n);
                let (a, b) = (self.lucky(4.0), self.lucky(2.0));
                self.give("stick", a);
                self.give("bark", b);
                self.give("leaf", 3);
                self.store();
            }
            ("do.quarry", Work::Quarry(g)) => {
                let c = hex(0x8d8a96);
                let q = p + Vec3::heading(yaw) * 0.8 + v3(0., 0.6, 0.);
                self.snd("stone", Some(p), 0.9);
                self.fx.chunk(q, c, 6, 3.5, 0.08, 0.7);
                self.fx.spark(q, 0xffe6a8, 5, 4.0, 0.03, 0.25, None);
                if e == 0 {
                    return;
                }
                self.lay_down();
                if self.w.flora.fell(&g, true, &mut self.w.solids).is_none() {
                    return;
                }
                self.w.ways.forget();
                self.grow_t = 0.0;
                self.broken.push((g, day + 3.0));
                self.s.why(format!("quarry {},{}.{}", g.key.0, g.key.1, g.n));
                self.show_growth(&g, "felled", day + 3.0);
                self.snd("boom", Some(g.pos), 0.4);
                self.fx.chunk(g.pos + v3(0., g.size * 0.4, 0.), c, 26, 5.0, 0.16, 1.1);
                self.fx.puff(g.pos + v3(0., 0.3, 0.), &[0xb8b2ac, 0x9a949c], Cloud { n: 16, size: 0.5, speed: 2.4, ..Default::default() });
                let n = self.lucky(2.0 + g.size * 1.7);
                self.give("stone", n);
                // the high mountains have more in them
                let (r, high) = (self.rng.f(), g.pos.y > 20.0);
                if r < if high { 0.35 } else { 0.14 } * self.s.luck() {
                    let kind = if high && r < 0.10 { "iron" } else if r < 0.06 { "copper" } else { "coal" };
                    self.give(kind, 1);
                    self.tell("Something glints among the pieces.");
                }
                self.earn(4 + (g.size * 3.0) as u32);
                self.store();
            }
            ("do.dig", Work::Dig(i)) => {
                if e == 1 {
                    return self.lay_down();
                }
                if let Some(kind) = self.mine_at(i) {
                    self.lay_down();
                    self.men[0].action = None;
                    self.men[0].stop();
                    let n = self.lucky(if self.men[0].is("smith") { 3.0 } else { 2.0 });
                    self.give(kind, n);
                    if kind != "gem" && self.rng.f() < 0.06 * self.s.luck() {
                        self.give("gem", 1);
                        self.tell("Something red falls out of the rock.");
                    }
                    self.earn(match kind { "coal" => 6, "copper" => 10, "iron" => 22, "silver" => 60, "mythril" => 180, "adamant" => 460, "orichalcum" => 1100, "gem" => 90, _ => 20 });
                    self.store();
                }
            }
            ("do.coffer", Work::Coffer(i)) => self.loot_coffer(i),
            ("do.fire", Work::Fire(g)) => {
                if self.s.have("campfire") == 0 { return; }
                self.give("campfire", -1);
                self.douse();
                self.camp.fire = Some((g, 420.0));
                self.snd("fire", Some(p), 1.0);
                self.fx.explode(g + v3(0., 0.3, 0.), 0.6, &[0xfff0b0, 0xf2a03d, 0xd2553a, 0x5b4350]);
                self.tell("The fire catches. Keep it fed with sticks or logs.");
                self.store();
            }
            ("do.tent", Work::Tent(g)) => {
                if self.s.have("tent") == 0 || self.camp.tent.is_some() { return; }
                self.pitch(g, yaw + PI);
                self.s.why("tent");
                self.give("tent", -1);
                self.s.set("tent.until", lore::deeds::wall_time() + 7200.0);
                for (k, v) in [("tent.x", g.x), ("tent.z", g.z), ("tent.r", yaw + PI)] {
                    self.s.set(k, v as f64);
                }
                self.snd("land", Some(p), 1.0);
                self.fx.puff(g + v3(0., 0.5, 0.), &[0xcbb99c], Cloud { n: 14, size: 0.5, speed: 2.0, ..Default::default() });
                self.tell("Your tent is up. Pack it up before it decays in two hours.");
                self.store();
            }
            ("do.water", Work::Water(w, clean)) => {
                self.nourish(0.0, 60.0);
                self.snd("splash", Some(p), 0.6);
                self.fx.spark(w + v3(0., 0.2, 0.), 0xcfe8ea, 8, 2.6, 0.05, 0.4, None);
                let m = self.skin_max();
                if self.s.get("skin") < m {
                    self.s.set("skin", m);
                    self.tell("You drink, and fill your waterskins.");
                }
                if !clean && self.rng.f() < 0.12 {
                    self.men[0].sick = 5.0;
                    self.tell("That tasted of frog.");
                }
                self.store();
            }
            ("do.sip", Work::Sip) if self.skin_max() > 0.0 && self.s.get("skin") >= 1.0 => {
                self.s.add("skin", -1.0);
                self.nourish(0.0, 34.0);
                self.store();
                self.snd("bubble", Some(p), 0.5);
            }
            ("do.cast", _) => self.snd("swing", Some(p), 0.6),
            _ => {}
        }
    }
    /// Tells everybody who shares this world that something is cut or picked here, and until when.
    fn show_growth(&mut self, g: &Grown, what: &str, day: f64) {
        if self.net.is_some() {
            self.s.set(&online::plant(g, what), day);
        }
    }
    /// Somebody else has cut down a tree near by.
    pub fn topple(&mut self, g: Grown, day: f64) {
        let Some(at) = self.w.flora.look(&g) else { return };
        let yaw = (g.pos.x * 1.7 + g.pos.z).sin() * PI;
        self.fallen_trees.push(Fallen { t: 0.0, at, kind: g.kind, yaw, grown: g, day, down: false });
    }
    fn lay_down(&mut self) {
        self.men[0].tool = "";
        self.work = None;
        self.men[0].stop();
    }
    pub fn douse(&mut self) {
        if let Some((p, _)) = self.camp.fire.take() {
            self.fx.puff(p, &[0x9a94a0], Cloud { n: 10, size: 0.4, rise: 1.5, ..Default::default() });
        }
    }
    /// Fires one can warm oneself or cook by.
    pub fn fires(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.w.built.fires.iter().map(|f| (f.pos, f.size)).chain(self.camp.fire.iter().map(|f| (f.0, 0.62))).chain(self.others_fires().map(|p| (p, 0.62))).chain(self.bivouacs.iter().filter(|b| b.lit).map(|b| (b.fire, 0.62))).chain(self.shop_fires.iter().copied())
    }
    pub fn near_fire(&self, r: f32) -> Option<Vec3> {
        let p = self.men[0].pos;
        self.fires().find(|f| (f.0 - p).flat() < r + f.1 && !self.foes.iter().any(|e| !e.camp.is_empty() && !e.c.dead && e.state == State::Fight && (e.c.pos - f.0).flat() < 30.0)).map(|f| f.0)
    }

    // ---------- fishing ----------
    pub fn cast_line(&mut self) {
        let Some((w, false)) = self.water_near() else { return };
        if !self.s.on("rod") {
            return self.tell("You need a fishing rod. Fishmongers sell them, at prices that make grown men weep.");
        }
        let rod = self.s.f("rod") - 1.0;
        let p = self.men[0].pos;
        let y = (w - p).yaw();
        let mut d = 3.0;
        while d < 9.0 && self.w.solids.flooded(p.x + y.sin() * d, p.z + y.cos() * d, 0.3) {
            d += 0.5;
        }
        let at = v3(p.x + y.sin() * d, WATER, p.z + y.cos() * d);
        self.job(Work::Cast, "do.cast", &CAST, at, vec![(0.5, 0)], 1.0);
        self.men[0].tool = "tool.rod";
        let wait = self.rng.range(3.5, 11.0) / (1.0 + rod * 0.22) / self.s.luck().powf(0.4);
        self.angling = Some(Angle { at, state: Bite::Fly, t: 0.0, wait, yaw: y, reel: 0.0, tension: 0.0, surge: 0.0, dir: 1.0, power: 0.5, fish: "roach", bob: at });
    }
    fn end_fishing(&mut self, t: &str) {
        self.angling = None;
        self.men[0].tool = "";
        self.men[0].stop();
        if !t.is_empty() {
            self.tell(t);
        }
    }
    /// The tug, and then the struggle. Says whether the button was used for it.
    pub fn tug(&mut self) -> bool {
        let rod = self.s.f("rod") - 1.0;
        let Some(a) = &mut self.angling else { return false };
        match a.state {
            Bite::Bite => {
                let l: Vec<&(&'static str, f32, f32, u32)> = FISH.iter().filter(|f| f.3 as f32 <= rod).collect();
                let luck = self.s.luck();
                let w: Vec<f32> = l.iter().map(|f| f.1.powf(1.0 / (1.0 + rod * 0.12)) * if f.1 < 10.0 { luck } else { 1.0 }).collect();
                let mut r = self.rng.f() * w.iter().sum::<f32>();
                let mut f = l[0];
                for (q, v) in l.iter().zip(&w) {
                    r -= v;
                    if r <= 0.0 {
                        f = q;
                        break;
                    }
                }
                (a.state, a.fish, a.power, a.tension, a.reel, a.dir) = (Bite::Fight, f.0, (f.2 - rod * 0.07 + 0.1).clamp(0.12, 0.95), 0.3, 0.12, 1.0);
                let at = a.at;
                self.men[0].play(&REEL, 1.0);
                self.snd("splash", Some(at), 1.0);
                true
            }
            Bite::Wait => {
                self.end_fishing("You reel in an empty hook.");
                true
            }
            s => s != Bite::Fly,
        }
    }
    pub fn fish(&mut self, dt: f32, hold: bool) {
        let rod = self.s.f("rod") - 1.0;
        let time = self.time;
        let Some(a) = &mut self.angling else { return };
        a.t += dt;
        let p = &mut self.men[0];
        let moved = p.wish.is_some() && a.state != Bite::Fight || !p.alive || p.stun > 0.0 || (p.pos - a.at).flat() > 13.0;
        if moved || a.state != Bite::Fly && p.busy() {
            let f = a.state == Bite::Fight;
            return self.end_fishing(if f { "You let go. The fish does not." } else { "" });
        }
        p.yaw = a.yaw;
        p.calm = p.calm.max(1.0);
        let at = a.at;
        let r = [self.rng.f(), self.rng.range(0.5, 1.6), self.rng.range(4.0, 10.0), self.rng.f()];
        match a.state {
            Bite::Fly => {
                if a.t > 0.95 {
                    (a.state, a.t) = (Bite::Wait, 0.0);
                    p.play(&ANGLE, 1.0);
                    self.snd("splash", Some(at), 0.5);
                }
            }
            Bite::Wait => {
                if a.t > a.wait {
                    (a.state, a.t) = (Bite::Bite, 0.0);
                    self.snd("splash", Some(at), 0.9);
                    self.snd("quest", None, 0.4);
                    self.fx.pop(at + v3(0., 0.5, 0.), "!", "alarm");
                    self.fx.spark(at, 0xcfe8ea, 14, 3.0, 0.05, 0.5, None);
                }
            }
            Bite::Bite => {
                if a.t > 0.95 + rod * 0.18 {
                    (a.state, a.t, a.wait) = (Bite::Wait, 0.0, r[2]);
                    self.tell("It got away with your bait. Press E, or attack, the moment it bites.");
                }
            }
            Bite::Fight => {
                a.surge -= dt;
                if a.surge < 0.0 {
                    a.surge = r[1];
                    a.dir = if r[0] < a.power { 1.5 } else { 0.4 };
                }
                a.tension = (a.tension + if hold { dt * (0.34 + a.power * a.dir * 0.62) } else { -dt * (0.75 - a.power * 0.25) }).clamp(0.0, 1.02);
                a.reel = (a.reel + if hold { dt * (0.26 - a.power * 0.12 + rod * 0.02) } else { -dt * a.power * 0.12 }).clamp(0.0, 1.0);
                let (t, l, id) = (a.tension, a.reel, a.fish);
                if r[3] < dt * 5.0 {
                    self.fx.spark(at, 0xcfe8ea, 4, 2.4, 0.05, 0.4, None);
                }
                if t >= 1.0 {
                    return self.end_fishing("SNAP. The line breaks. Let go of the button when it strains.");
                }
                if l <= 0.0 {
                    return self.end_fishing("The hook comes loose.");
                }
                if l >= 1.0 {
                    self.end_fishing("");
                    self.s.why(format!("fish {id}"));
                    self.give(id, 1);
                    self.snd("quest", None, 1.0);
                    let q = self.men[0].pos + v3(0., 1.4, 0.);
                    self.fx.spark(q, 0xcfe8ea, 16, 4.0, 0.05, 0.5, None);
                    self.s.add(&format!("catch.{id}"), 1.0);
                    let it = item(id).unwrap();
                    self.earn(6 + ((it.sell as f32).sqrt() * 4.0) as u32);
                    if it.sell > 1000 {
                        self.notice("A rare catch", &[format!("{}, worth {} gold.", it.name, it.sell)]);
                    } else {
                        self.tell(format!("You land a {}.", it.name));
                    }
                    return self.store();
                }
            }
        }
        let tip = self.rod_tip();
        let Some(a) = &mut self.angling else { return };
        let k = if a.state == Bite::Fly { ((a.t - 0.5) / 0.45).clamp(0.0, 1.0) } else { 1.0 };
        let f = if a.state == Bite::Fight { 1.2 } else { 0.0 };
        let to = a.at + v3((time * 3.0).sin() * f, if a.state == Bite::Bite { -0.12 } else { 0.03 + (time * 2.0).sin() * 0.02 }, (time * 2.3).cos() * f);
        let mut to = to;
        if a.at.y == WATER {
            to.y += self.sky.surface.height(to.x, to.z, self.w.solids.height(to.x, to.z)) - WATER;
        }
        a.bob = tip.lerp(to, k) + v3(0., if k < 1.0 { (k * PI).sin() * 1.6 } else { 0.0 }, 0.);
    }
    pub fn rod_tip(&self) -> Vec3 {
        let p = &self.men[0];
        match &p.form {
            Form::Person(q) => q.at(WEAPON, v3(0., 2.2, 0.)),
            _ => p.front(1.0, 1.8),
        }
    }

    // ---------- the night ----------
    /// Things that only move when the sun is down. Fire keeps them away.
    pub fn prowl(&mut self, n: usize) {
        let p = self.men[0].pos;
        let a = self.rng.f() * TAU;
        for i in 0..n {
            let r = self.rng.range(22.0, 28.0);
            let q = p + Vec3::heading(a + i as f32 * 0.35) * r;
            if self.w.solids.blocked(q.x, q.z, 1.0) || self.height(q.x, q.z) < WATER || haven(q.x, q.z) < 6.0 {
                continue;
            }
            let d = q.x.hypot(q.z);
            let j = self.spawn("wolf", q.x, q.z, if d < 620.0 { 0 } else if d < 1150.0 { 1 } else { 2 });
            self.foes[j].c.name = "Night Stalker".into();
            self.foes[j].prowler = true;
            self.foes[j].respawn = 1e9;
            self.foes[j].c.active = true;
            self.rouse(j, Who::Man(0), i > 0);
        }
    }
    pub fn wilds_update(&mut self, dt: f32) {
        if self.camp.tent.is_some() && self.s.on("tent.until") && self.s.get("tent.until") <= lore::deeds::wall_time() {
            self.strike_tent(false);
            self.tell("Your tent has decayed.");
        }
        // a blow in the middle of work: pick up the weapon again
        if self.men[0].action.is_none() && self.angling.is_none() && !self.men[0].tool.is_empty() {
            self.men[0].tool = "";
            self.work = None;
        }
        if self.men[0].action.as_ref().is_some_and(|a| a.skill=="do.meal") && self.men[0].playing(&SITCHAIR) {
            let t=self.men[0].person().map_or(0.,|p|p.anim.t);
            self.men[0].eats=if (1.1..4.1).contains(&t) {"bread"} else if (4.6..7.8).contains(&t) {"mug"} else {""};
        } else if !self.men[0].playing(&EAT) && !self.men[0].playing(&DRINK) {
            self.men[0].eats = "";
        }
        // on a server the double does this
        if !self.kept() {
            self.night_hunt(dt);
            self.strays_update(dt);
            self.errands_update(dt);
        }
        if let Some(f) = &mut self.camp.fire {
            f.1 -= dt;
            if f.1 < 0.0 {
                self.douse();
                self.tell("Your fire has burned out.");
            }
        }
        self.felled_update(dt);
    }
    /// Whatever hunts by night comes for whoever is out there without a fire.
    pub(super) fn night_hunt(&mut self, dt: f32) {
        let p = self.men[0].pos;
        let dark = self.night > 0.6 && !self.below(p);
        let fires: Vec<(Vec3, f32)> = self.fires().filter(|f| (f.0 - p).flat() < 60.0).collect();
        let mut packs = 0;
        for f in &mut self.foes {
            if !f.prowler {
                continue;
            }
            let d = (f.c.pos - p).flat();
            if !f.c.dead {
                packs += 1;
                if fires.iter().any(|q| (q.0 - f.c.pos).flat() < 8.5 + q.1) {
                    f.state = State::Flee;
                    f.t = 1.2;
                }
            }
            if d > 90.0 || !dark && !f.c.dead && d > 12.0 || f.c.dead && f.c.corpse <= 0.0 {
                f.gone = true;
            }
        }
        if dark && self.men[0].alive && !self.god {
            if haven(p.x, p.z) < 14.0 || fires.iter().any(|f| (f.0 - p).flat() < 13.0) || packs > 4 {
                self.prowl_t = self.prowl_t.max(12.0);
            } else {
                self.prowl_t -= dt;
                if self.prowl_t < 0.0 {
                    self.prowl_t = self.rng.range(38.0, 80.0);
                    let n = 2 + (self.rng.f() < 0.4) as usize;
                    self.prowl(n);
                    self.voice("wolf", "alert", p, 0.7);
                    self.hint("night", "Something is hunting you. Fire keeps the night away.");
                }
            }
        }
    }
    /// Trees that come down, and all that grows back.
    fn felled_update(&mut self, dt: f32) {
        let p = self.men[0].pos;
        let day = self.s.get("day");
        let mut l = std::mem::take(&mut self.fallen_trees);
        l.retain_mut(|f| {
            f.t += dt;
            if f.t > 1.3 && !f.down {
                f.down = true;
                let q = f.at.pos;
                self.snd("boom", Some(q), 0.5);
                self.shake(0.15);
                self.fx.puff(q + Vec3::heading(f.yaw) * 3.0 + v3(0., 0.4, 0.), &[0x7fa356, 0xcbb99c], Cloud { n: 22, size: 0.5, speed: 4.0, ..Default::default() });
            }
            if day >= f.day && (f.at.pos - p).flat() > 40.0 {
                self.w.flora.fell(&f.grown, false, &mut self.w.solids);
                return false;
            }
            true
        });
        self.fallen_trees = l;
        self.w.flora.today = day;
        let mut l = std::mem::take(&mut self.broken);
        l.retain(|(g, back)| {
            let over = day >= *back && (g.pos - p).flat() > 40.0;
            if over {
                self.w.flora.fell(g, false, &mut self.w.solids);
            }
            !over
        });
        self.broken = l;
    }
}

const ROOM_BLOCKS: [(f32,f32,f32,f32,f32); 3] = [
    (27.27,24.0,1.52,0.07,5.2), (30.39,25.32,0.07,1.39,5.2),
    (27.27,25.31,1.19,0.78,0.8),
];

fn room_hours(save: &Save) -> f64 {
    (save.get("inn.until") - save.get("day") - save.get("clock")).max(0.0) * 24.0
}

#[cfg(test)]
mod lodging_tests {
    use super::*;
    #[test]
    fn rent_crosses_dawn_without_advancing_time() {
        let mut s = Save::default();
        s.set("clock", 0.875);
        s.set("inn.until", 1.875);
        assert_eq!(room_hours(&s), 24.0);
        let mut t = Save::parse(&s.text());
        assert_eq!(t.get("clock"), 0.875);
        t.set("day", 1.);
        t.set("clock", 0.125);
        assert_eq!(room_hours(&t), 18.0);
        t.set("clock", 0.875);
        assert_eq!(room_hours(&t), 0.);
    }
    #[test]
    fn key_opens_the_door_but_leaves_the_wall_and_bed_solid() {
        let mut world = Solids::default();
        for (x,z,a,b,h) in ROOM_BLOCKS {
            world.block(crate::world::map::Block {x,z,a,b,h,round:false});
        }
        world.block(crate::world::map::Block {x:29.56,z:24.,a:0.78,b:0.07,h:5.2,round:false});
        assert!(world.blocked(29.56,24.,0.35));
        world.unblock(29.56,24.);
        for i in 0..24 { assert!(!world.blocked(29.56,23.1+i as f32*0.1,0.35)); }
        assert!(world.blocked(27.27,24.,0.35));
        assert!(world.blocked(27.27,25.31,0.35));
    }
}

impl Play {
    pub fn field_forge(&self)->Option<Vec3>{
        let (x,z)=lore::equipment::bench(&self.s,&self.s,&self.s.name,lore::deeds::wall_time())?;
        let y=match self.s.u("bench.lease"){
            0=>self.height(x,z),
            n=>furniture::LOTS.get(n as usize-1)?.ground(),
        };
        Some(v3(x,y,z))
    }
    pub fn near_forge(&self)->bool{
        let p=self.men[0].pos;
        if self.field_forge().is_some_and(|q|(q-p).flat()<4.){return true}
        self.lot_at(p,0.4).filter(|i|self.rents(*i)).is_some_and(|i|self.room(i).is_some_and(|r|r.items.iter().any(|it|{
            let (x,z)=furniture::LOTS[i].at(it.x,it.z);
            it.def().id=="forge" && (p.x-x).hypot(p.z-z)<4.
        })))
    }
    pub fn install_forge(&mut self){
        if self.s.have("workshop")==0 || !self.men[0].is("smith") || !self.hands_free(){return}
        if self.field_forge().is_some(){return self.tell("Pack up your current forge first.")}
        let q=self.ground(self.men[0].front(2.4,0.));
        let yaw=self.men[0].yaw+PI;
        let lease=if let Some(i)=self.lot_at(q,0.){
            let lot=&furniture::LOTS[i];
            if !self.rents(i)||!lot.has(q.x,q.z,-0.8){return self.tell("Place inside your rented shop.")}
            let (x,z)=lot.local(q.x,q.z);
            if let Some(msg)=self.blocked_by(i,furniture::furniture("forge").unwrap(),x,z,yaw-lot.ry,0.,None){return self.tell(msg)}
            i+1
        }else{
            if self.below(q)||q.y<WATER+0.3||self.w.solids.blocked(q.x,q.z,1.6)||in_city(q.x,q.z,30.)||
                lore::lands::SEATS.iter().any(|c|(q.x-c.x as f32).hypot(q.z-c.z as f32)<c.r as f32+33.){
                return self.tell("Find open land away from town, or rent a shop.")
            }
            0
        };
        self.s.why("install");
        self.give("workshop",-1);
        for (k,v) in [("bench.x",q.x as f64),("bench.z",q.z as f64),("bench.r",yaw as f64),("bench.lease",lease as f64),("bench.until",if lease==0{lore::deeds::wall_time()+7200.}else{0.})]{self.s.set(k,v);}
        self.store();
        self.tell("Forge ready. Use Crafting to pack it up.");
    }
    pub fn pack_forge(&mut self){
        if self.field_forge().is_some_and(|q|(q-self.men[0].pos).flat()<4.){
            self.s.why("packforge");
            self.s.forget("bench.");
            self.give("workshop",1);
            self.store();
        }
    }
}
