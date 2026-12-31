//! Someone who fights with skills: the hero, companions, rivals, and the helpers they call.

use super::fx::*;
use super::kinds::*;
use crate::actors::gestures::RISE;
use super::*;
use crate::actors::clips;

fn reserve_mouse(save: &mut Save) {
    let cls = save.cls();
    let slot = |key: &str| format!("slot.{cls}.{key}");
    let fixed = secondary(cls);
    for key in BINDINGS {
        if save.word(&slot(key)) == fixed {
            save.say(&slot(key), "");
        }
    }
    if let Some(old) = tome(save.word(&slot("rmb"))).filter(|t| t.cls == cls) {
        if !old.bindings().any(|k| save.word(&slot(k)) == old.id) {
            if let Some(k) = old.bindings().find(|k| save.word(&slot(k)).is_empty()) {
                save.say(&slot(k), old.id);
            }
        }
    }
    save.say(&slot("rmb"), "");
}

pub fn secondary_skill(cls: &str) -> Option<(&'static str, Skill)> {
    let id = secondary(cls);
    let skill = match id {
        "hunter.knife" => Skill { name: "Hunter knife", icon: "sword", cost: 0., cd: 0.52, desc: "Close-range slash.", support: false, ult: false, instant: false, passive: false },
        "alchemist.swap" => Skill { name: "Switch Flask", icon: "swap", cost: 0., cd: 0.15, desc: "Cycle between known flasks.", support: false, ult: false, instant: true, passive: false },
        _ => tome(id)?.skill,
    };
    Some((id, skill))
}

pub const WALK: f32 = 2.75;
/// Shift held: an easy jog.
pub const JOG: f32 = 4.2;
/// Shift struck twice while walking: a run that goes on by itself.
pub const RUN: f32 = 7.0;
/// How fast somebody of a class walks, jogs and runs, in metres a second. Points and boots make the run faster, and only
/// that: a walk stays a walk and a jog a jog, whoever one becomes.
pub fn speeds(c: &ClassDef, run: f32) -> [f32; 3] {
    [WALK * c.speed, JOG * c.speed.sqrt(), RUN * c.speed * run]
}

/// What it costs to run and to jog, of a hundred, for each second, and what a roll costs.
const RUNNING: f32 = 7.5;
const JOGGING: f32 = 2.4;
const DODGE: f32 = 22.;
/// How long somebody is out cold before they come to.
pub const OUT_COLD: f32 = 2.3;

/// A movement under way, with things that happen at certain moments of it.
#[derive(Clone)]
pub struct Action {
    pub t: f32,
    pub events: Vec<(f32, u8)>,
    pub skill: &'static str,
    pub lock: f32,
    pub dur: f32,
    pub walk: f32,
    pub armor: bool,
    pub still: bool,
}
/// How to carry out a movement.
#[derive(Clone)]
pub struct Do {
    pub at: Vec<(f32, u8)>,
    pub lock: f32,
    pub walk: f32,
    pub speed: f32,
    pub face: Option<f32>,
    pub immune: f32,
    pub armor: bool,
    pub still: bool,
}
impl Default for Do {
    fn default() -> Do {
        Do { at: vec![], lock: -1.0, walk: 0.25, speed: 1.0, face: None, immune: 0.0, armor: false, still: false }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Helper {
    Homunculus,
    Wolf,
    Mirage,
}
/// The figure of someone, which takes a while to sculpt.
pub enum Form {
    None,
    Person(Box<Person>),
    Puppet(Box<Puppet>),
}
pub struct Fighter {
    pub id: u32,
    pub name: String,
    pub look: Look,
    /// What the figure was made from, to tell when it has to be made anew.
    pub made: Option<Look>,
    pub form: Form,
    pub cls: &'static ClassDef,
    pub ai: bool,
    pub level: u32,
    pub tiers: [usize; 2],
    /// No weapon, and no armour: they lie in the bag.
    pub bare: [bool; 2],
    pub base: f32,
    pub life: f32,
    pub max: f32,
    pub res: f32,
    pub pool: f32,
    pub energy: f32,
    /// The most of it there can be.
    pub stamina: f32,
    pub handling: f32,
    recovery_delay: f32,
    pub pos: Vec3,
    pub yaw: f32,
    pub air: f32,
    pub vy: f32,
    pub jumps: u32,
    pub vel: Vec3,
    pub push: Vec3,
    pub dash: Option<(Vec3, f32)>,
    pub alive: bool,
    pub down_t: f32,
    pub immune: f32,
    pub stun: f32,
    pub slow: f32,
    pub burn: f32,
    pub sick: f32,
    pub dot: f32,
    pub parry: f32,
    pub guard: f32,
    pub shield: f32,
    pub hidden: f32,
    pub calm: f32,
    pub combo: usize,
    pub combo_t: f32,
    pub crit_next: bool,
    pub cd: HashMap<&'static str, f32>,
    pub buffs: HashMap<&'static str, f32>,
    pub held: HashMap<&'static str, f32>,
    /// How far the bow is drawn, in seconds.
    pub draw: Option<f32>,
    pub buffer: Option<(&'static str, f32)>,
    pub slots: Vec<(&'static str, &'static str)>,
    pub action: Option<Action>,
    pub aim_yaw: f32,
    pub aim_at: Vec3,
    pub target: Who,
    pub near: Who,
    pub wish: Option<Vec3>,
    pub sprint: bool,
    /// Running, which is a step above going fast.
    pub rush: bool,
    /// How fast the feet go while somebody turns on the spot.
    pub shuffle: f32,
    pub hurry: bool,
    pub r: f32,
    pub height: f32,
    pub using: &'static str,
    pub m: f32,
    pub casts: u32,
    pub practised: u32,
    pub brew: usize,
    pub edge: usize,
    pub step_t: f32,
    pub drop: f32,
    pub last_foe: Who,
    pub flash: f32,
    pub mount: Option<Box<Puppet>>,
    pub helper: Option<Helper>,
    pub owner: u32,
    pub helper_t: f32,
    pub wait: f32,
    pub squash: f32,
    /// Fights against everyone: whom it is after.
    pub rogue: Who,
    pub rival: Option<usize>,
    /// Which companion this is.
    pub mate: Option<usize>,
    pub follow: f32,
    pub gone: bool,
    pub tool: &'static str,
    pub eats: &'static str,
    /// The colour of what is in the bottle or the bowl.
    pub sips: u32,
    pub umbrella: Option<&'static str>,
    /// What wore the hero down when nobody did.
    pub bane: &'static str,
    pub hop: Vec3,
    pub mind: super::brain::Mind,
    pub nav: super::nav::Nav,
    pub arrested: bool,
    pub ring: bool,
    /// How strong its blows are, when that is not worked out from the level.
    pub might: f32,
    /// How well it plays, 0 to 1.
    pub skill: f32,
    pub in_bout: bool,
    pub leave: f32,
    pub anger: f32,
    pub foe: Who,
    pub shy: f32,
    pub brain: f32,
    pub mend_t: f32,
    pub sip: f32,
    pub done: bool,
    pub lost_t: f32,
    pub rogue_t: f32,
    /// Where an adventurer on their own is going.
    pub hop_goal: Vec3,
    pub tag: super::company::Tag,
    /// Something said out loud, and how long it hangs in the air.
    pub line: Option<(&'static str, f32)>,
    /// The number of the player whose program moves this one, when it is not this program.
    pub peer: Option<u32>,
    /// Where they were heard to be: place, speed, which way, how high up, and how long ago.
    pub net: Option<Box<(Vec3, Vec3, f32, f32, f32)>>,
    /// Number and group on a server of those who go about like players and are none.
    pub key: u32,
    pub group: u32,
    /// Whose guards are after somebody else's hero.
    pub outlaw: Option<&'static str>,
    /// The movement that was seen last, how far it had come, and whether others were told.
    pub shown: (usize, f32, bool),
}
/// What somebody of a class wears, with better armour from the smith showing in it.
pub fn attire(l: &Look, cls: &str, tier: usize) -> Look {
    let mut l = *l;
    if l.wear.chosen {
        l.outfit = uniform(cls);
        l.wear.hat &= cls == "mage";
    }
    l.wear.tier = tier as u8;
    l.extra.helm &= cls == "knight";
    l.wear.slung = slung(cls);
    l
}
/// The straps in which a class carries what it carries on the back.
pub fn slung(cls: &str) -> u8 {
    match cls {
        "knight" => 3,
        "smith" => 1,
        "hunter" => 2,
        _ => 0,
    }
}
/// Where a class has its weapon while nobody needs it.
pub fn rest_of(cls: &str, tier: usize) -> Rest {
    match cls {
        "knight" => Rest::Knight,
        "smith" => Rest::Hammer { size: super::forge::size(tier), shield: false },
        "hunter" => Rest::Bow,
        _ => Rest::Hip,
    }
}
/// What a class wears unless one has a taste of one's own.
pub fn uniform(cls: &str) -> Outfit {
    match cls {
        "knight" => Outfit::Knight,
        "hunter" => Outfit::Ranger,
        "mage" => Outfit::Mage,
        "alchemist" => Outfit::Coat,
        "smith" => Outfit::Smith,
        _ => Outfit::Traveller,
    }
}
pub fn stance_of(s: &str) -> Stance {
    match s {
        "sword" => Stance::Sword,
        "hammer" | "axe" => Stance::Axe,
        "staff" => Stance::Staff,
        "spear" => Stance::Spear,
        _ => Stance::None,
    }
}
impl Fighter {
    pub fn new(id: u32, name: &str, cls: &str, look: Look, ai: bool, level: u32) -> Fighter {
        let c = class(cls);
        let mut f = Fighter {
            id, name: name.into(), look, made: None, form: Form::None, cls: c, ai, level, tiers: [1, 1], bare: [false; 2], base: 100.0, life: 100.0, max: 100.0, res: 0.0, pool: c.res_max, stamina: 100., energy: 100., handling: 0., recovery_delay: 0., pos: Vec3::ZERO, yaw: 0.0, air: 0.0, vy: 0.0, jumps: 0, vel: Vec3::ZERO, push: Vec3::ZERO, dash: None,
            alive: true, down_t: 0.0, immune: 0.0, stun: 0.0, slow: 0.0, burn: 0.0, sick: 0.0, dot: 0.0, parry: 0.0, guard: 0.0, shield: 0.0, hidden: 0.0, calm: 99.0, combo: 0, combo_t: 0.0, crit_next: false, cd: HashMap::new(), buffs: HashMap::new(), held: HashMap::new(), draw: None, buffer: None,
            slots: Vec::new(), action: None, aim_yaw: 0.0, aim_at: Vec3::ZERO, target: Who::None, near: Who::None, wish: None, sprint: false, rush: false, shuffle: 0.0, hurry: false, r: 0.4, height: 2.2, using: "", m: 1.0, casts: 0, practised: 0, brew: 0, edge: 2, step_t: 0.0, drop: 0.0, last_foe: Who::None, flash: 0.0, mount: None,
            helper: None, owner: 0, helper_t: 0.0, wait: 0.0, squash: 1.0, rogue: Who::None, rival: None, mate: None, follow: -1.0, gone: false, tool: "", eats: "", sips: 0xc8504a, umbrella: None, bane: "", hop: Vec3::ZERO, mind: Default::default(), nav: Default::default(), arrested: false, ring: false, might: 0.0, skill: 0.8, in_bout: false, leave: 0.0, anger: 0.0, foe: Who::None, shy: 0.0, brain: 0.0, mend_t: 0.0, sip: 0.0, done: false, lost_t: 0.0, rogue_t: 0.0, hop_goal: Vec3::ZERO, tag: Default::default(), line: None, peer: None, net: None, key: 0, group: 0, outlaw: None, shown: (0, 0.0, false),
        };
        if ai {
            f.slots = ["z", "x", "c", "q"].iter().filter_map(|k| LIBRARY.iter().find(|t| t.cls == c.id && t.k == *k).map(|t| (*k, t.id))).collect();
            if cls == "hunter" { f.slots.push(("r", "hunter.rmb")); }
        }
        f.measure(None);
        f.life = f.max;
        f.res = if c.res_start >= 0.0 { c.res_start } else { f.pool };
        f
    }
    pub fn who(&self) -> Who {
        Who::Man(self.id)
    }
    /// Another player's hero, or a companion of theirs. No map shows them.
    pub fn elses(&self) -> bool {
        self.peer.is_some() && self.rival.is_none()
    }
    pub fn buff(&self, k: &str) -> bool {
        self.buffs.contains_key(k)
    }
    pub fn spell_cost(&self, base: f32) -> f32 {
        let cost = base * if self.buff("overload") { 0.5 } else { 1. };
        if self.is("mage") { cost.max(12.).max((self.pool/12.).ceil()) } else { cost }
    }
    fn recover_mana(&mut self, dt:f32, regen:f32, recovery:f32, calm:f32) {
        if self.buff("mana_delay") || self.busy() || self.sprint || self.dash.is_some() {return;}
        let flow = if self.buff("flow") {self.pool*0.08} else {0.};
        self.gain(((self.cls.regen * regen.min(1.75) + recovery) * calm + flow) * dt);
    }
    pub fn ammo(skill: &str) -> u32 {
        match skill {
            "hunter.lmb" | "hunter.q" | "hunter.bomb" => 1,
            "hunter.rmb" => 3, "hunter.x" => 4, "hunter.volley" => 7,
            _ => 0,
        }
    }
    pub fn exertion(&self, key: &str, ult: bool) -> f32 {
        if self.is("mage") { return 0.; }
        if key == "dodge" { return DODGE; }
        let base = match key {
            "lmb" if self.is("swordsman") => 13.,
            "lmb" if self.is("smith") || self.is("knight") => 15.,
            "lmb" => 9.,
            "rmb" => 8.,
            _ if ult => 22.,
            _ if self.is("swordsman") => 17.,
            _ => 9.,
        };
        base * 0.93 * (1. - 0.38*self.handling)
    }
    fn recover_energy(&mut self, dt: f32) {
        self.recovery_delay = (self.recovery_delay - dt).max(0.);
        if self.sprint && self.mount.is_none() && self.wish.is_some() {
            self.energy = (self.energy - dt * if self.rush { RUNNING } else { JOGGING }).max(0.);
            self.recovery_delay = 0.6;
            if self.energy < 1. { (self.sprint, self.rush) = (false, false); }
        } else if self.recovery_delay <= 0. && !self.busy() && self.dash.is_none() && self.draw.is_none() && self.guard <= 0.01 {
            let rate = if self.calm > 5. { 21. } else if self.wish.is_none() { 13. } else { 6. };
            self.energy = (self.energy + dt * rate).min(self.stamina);
        }
    }
    pub fn retreat(&mut self) {
        if self.action.as_ref().is_some_and(|a| a.skill.starts_with("swordsman.") && a.skill != "swordsman.dodge") {
            self.action = None;
            self.buffer = None;
            self.dash = None;
            self.combo_t = 0.;
            self.parry = 0.;
            self.stop();
        }
    }
    pub fn busy(&self) -> bool {
        self.action.as_ref().is_some_and(|a| a.t < a.lock)
    }
    pub fn is(&self, cls: &str) -> bool {
        self.cls.id == cls
    }
    pub fn far(&self) -> bool {
        matches!(self.cls.id, "hunter" | "mage" | "alchemist")
    }
    pub fn person(&self) -> Option<&Person> {
        if let Form::Person(p) = &self.form { Some(p) } else { None }
    }
    pub fn person_mut(&mut self) -> Option<&mut Person> {
        if let Form::Person(p) = &mut self.form { Some(p) } else { None }
    }
    /// Life and strength as they should be for the level and what is worn.
    pub fn measure(&mut self, s: Option<&Save>) {
        let c = self.cls;
        let extra = match s {
            Some(s) => {
                self.handling = s.handling(c.id);
                self.level = s.level();
                self.tiers = [s.gear(c.id, 'w'), s.gear(c.id, 'a')];
                self.bare = ['w', 'a'].map(|k| !lore::growth::dons(s, k));
                self.pool = c.res_max + s.stat("int") * 1.5
                    + if c.id == "mage" { self.level.saturating_sub(1) as f32 * 5.0 } else { 0.0 };
                self.res = self.res.min(self.pool);
                self.stamina = lore::growth::stamina(s);
                self.energy = self.energy.min(self.stamina);
                s.f("vigor") + s.stat("vit") * 9.0 + if self.bare[1] { 0.0 } else { lore::arms::life(self.tiers[1]) }
            }
            None => self.level as f32 * 4.0,
        };
        self.max = ((self.base + (self.level - 1) as f32 * 12.0 + extra) * c.hp).round();
        self.life = self.life.min(self.max);
    }
    /// The way this one's weapon is held out from the hand, when there is one.
    pub fn play(&mut self, c: &'static Clip, rate: f32) {
        if let Some(p) = self.person_mut() {
            p.anim.play(c, rate);
        }
    }
    pub fn playing(&self, c: &'static Clip) -> bool {
        self.person().is_some_and(|p| p.anim.playing(c))
    }
    pub fn stop(&mut self) {
        if let Some(p) = self.person_mut() {
            p.anim.clip = None;
        }
    }
    pub fn express(&mut self, m: usize, t: f32) {
        if let Some(p) = self.person_mut() {
            p.anim.mood = m;
            p.anim.mood_for = t;
        }
    }
    pub fn gain(&mut self, n: f32) {
        self.res = (self.res + n).clamp(0.0, self.pool);
    }
    pub fn dash_to(&mut self, yaw: f32, d: f32, t: f32) {
        self.dash = Some((Vec3::heading(yaw) * (d / t), t));
    }
    pub fn mid(&self) -> Vec3 {
        self.pos + v3(0., self.height * 0.5, 0.)
    }
    pub fn front(&self, d: f32, y: f32) -> Vec3 {
        self.pos + v3(self.yaw.sin() * d, y, self.yaw.cos() * d)
    }
    pub fn muzzle(&self) -> Vec3 {
        if self.is("hunter") {
            if let Some(p)=self.person().filter(|p|p.anim.bow && p.anim.archery().0>0.8) {
                return p.at(HAND_L,p.socket(true)+v3(-0.021,-0.05,0.028)*p.bow_ratio());
            }
        }
        self.front(0.7, 1.45*self.look.stature_ratio())
    }
    /// The brews an alchemist can throw.
    pub fn brews(&self, s: Option<&Save>) -> Vec<&'static str> {
        let mut l = vec!["acid"];
        if s.is_none_or(|s| s.knows("alchemist.firebrew")) {
            l.push("fire");
        }
        if s.is_none_or(|s| s.knows("alchemist.frostbrew")) {
            l.push("frost");
        }
        l
    }
}

/// What a blow brings besides damage.
#[derive(Clone, Copy, Default)]
pub struct Hit {
    pub src: Who,
    pub dir: Option<Vec3>,
    pub at: Option<Vec3>,
    pub kb: f32,
    pub stun: f32,
    pub elem: Elem,
    pub freeze: f32,
    pub root: f32,
    pub lift: f32,
    pub dot: bool,
    pub crit: bool,
    pub heavy: bool,
    pub taunt: bool,
    pub skill: bool,
    pub arrow: bool,
    pub flask: bool,
    pub falloff: bool,
    pub unblockable: bool,
    pub poison: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Got {
    Miss,
    Parry,
    Block,
    Hit,
}

impl Play {
    pub fn m(&self, id: u32) -> &Fighter {
        self.men.iter().find(|f| f.id == id).unwrap_or(&self.men[0])
    }
    pub fn mm(&mut self, id: u32) -> &mut Fighter {
        let i = self.men.iter().position(|f| f.id == id).unwrap_or(0);
        &mut self.men[i]
    }
    pub fn place(&mut self, id: u32, x: f32, z: f32) {
        let y = self.w.solids.height(x, z);
        let f = self.mm(id);
        f.pos = v3(x, y, z);
        f.air = 0.0;
        f.vy = 0.0;
        f.vel = Vec3::ZERO;
        f.push = Vec3::ZERO;
        f.immune = 1.5;
        f.action = None;
        f.dash = None;
    }
    /// Someone's keys, from what they have learned.
    pub fn refit(&mut self) {
        reserve_mouse(&mut self.s);
        // Older saves could contain a birth gift without a key binding.
        // Repair once, preserving any bindings the player already chose.
        if !self.s.on("gifts.bound") {
            let cls = self.s.cls();
            for t in data::LIBRARY.iter().filter(|t| t.cls == cls) {
                if self.s.word(&format!("gift.{}", t.id)).is_empty() || !self.s.knows(t.id) {
                    continue;
                }
                let keys = BINDINGS;
                if keys.iter().any(|k| self.s.word(&format!("slot.{cls}.{k}")) == t.id) {
                    continue;
                }
                if let Some(k) = t.bindings().find(|k| self.s.word(&format!("slot.{cls}.{k}")).is_empty()) {
                    self.s.say(&format!("slot.{cls}.{k}"), t.id);
                }
            }
            self.s.set("gifts.bound", 1.0);
        }
        let s = &self.s;
        let cls = s.cls();
        let mut l: Vec<(&'static str, &'static str)> = Vec::new();
        for k in BINDINGS {
            if let Some(t) = tome(s.word(&format!("slot.{cls}.{k}"))).filter(|t| s.knows(t.id) && t.bindings().any(|key| key == k)) {
                l.push((k, t.id));
            }
        }
        let c = class(cls);
        let f = &mut self.men[0];
        if f.cls.id != c.id {
            f.res = if c.res_start >= 0.0 { c.res_start } else { c.res_max };
            f.cd.clear();
            f.action = None;
        }
        f.cls = c;
        f.slots = l;
        f.measure(Some(&self.s));
    }
    /// The skill behind a key, and its numbers.
    pub fn skill_at(&self, id: u32, key: &str) -> Option<(&'static str, Skill)> {
        let f = self.m(id);
        match key {
            "rmb" => secondary_skill(f.cls.id),
            "lmb" => Some((basic(f.cls.id), f.cls.basic)),
            "dodge" => Some((dodge(f.cls.id), f.cls.dodge)),
            _ => {
                let id = f.slots.iter().find(|s| s.0 == key)?.1;
                tome(id).map(|t| (t.id, t.skill))
            }
        }
    }
    pub fn act(&mut self, id: u32, skill: &'static str, clip: &'static Clip, o: Do) {
        let haste = if id > 0 { 1.0 } else if skill.starts_with("do.") { self.s.hands() } else { self.s.haste() };
        let f = self.mm(id);
        if skill!="hunter.lmb" { f.draw=None; }
        let speed = o.speed * if f.buff("haste") { 1.35 } else { 1.0 } * haste;
        let speed = if std::ptr::eq(clip, &clips::DRAW) { speed.min(1.15) } else { speed };
        f.play(clip, speed);
        f.yaw = o.face.unwrap_or(f.aim_yaw);
        let mut events: Vec<(f32, u8)> = o.at.iter().map(|e| (e.0 / speed, e.1)).collect();
        events.sort_by(|a, b| a.0.total_cmp(&b.0));
        f.action = Some(Action { t: 0.0, events, skill, lock: if o.lock < 0.0 { clip.dur * 0.8 } else { o.lock } / speed, dur: clip.dur / speed, walk: o.walk, armor: o.armor, still: o.still });
        f.immune = f.immune.max(o.immune);
    }
    pub fn press(&mut self, id: u32, key: &'static str) {
        let me = id == 0;
        if !self.m(id).alive || self.m(id).stun > 0.0 {
            return;
        }
        // whoever sits on a coach climbs down first
        if me && self.aboard.is_some() {
            return;
        }
        if self.m(id).mount.is_some() {
            if key == "dodge" {
                return;
            }
            self.dismount(id);
        }
        if self.m(id).bare[0] && key != "dodge" {
            if me {
                self.snd("deny", None, 1.0);
                self.hint("bare", "Your hands are empty. Put on a weapon in your bag (B).");
            }
            return;
        }
        let Some((sid, k)) = self.skill_at(id, key) else {
            if me {
                self.snd("deny", None, 1.0);
                let sch = Save::scholar(self.s.cls());
                self.hint(&format!("empty{key}"), if sch { "Nothing learned for that key yet. The Inkwell Arcanum in Lightholm sells magic tomes." } else { "Nothing learned for that key yet. Captain Hild teaches techniques at the Training Yard." });
            }
            return;
        };
        let ammo = Fighter::ammo(sid);
        if me && ammo > self.s.arrows() {
            self.tell(format!("Need {ammo} arrows. Make some under Crafting (C), or buy them at the weaponsmith."));
            return;
        }
        let level = self.m(id).level;
        let f = self.mm(id);
        f.held.insert(key, 0.0);
        if key != "dodge" && f.busy() && !k.instant {
            f.buffer = Some((key, 0.28));
            return;
        }
        let pos = f.pos;
        if f.cd.get(key).is_some_and(|c| *c > 0.0) {
            if me && key != "lmb" {
                self.snd("deny", None, 1.0);
                self.popup(pos, "Not ready", "dim");
            }
            return;
        }
        let energy = f.exertion(key, k.ult);
        if f.energy < energy {
            f.held.remove(key);
            if me { self.popup(pos, "Need energy", "dim"); }
            return;
        }
        let overloaded = f.buff("overload");
        let cost = f.spell_cost(k.cost);
        if cost > f.res {
            let name = f.cls.res;
            if me {
                self.snd("deny", None, 1.0);
                self.popup(pos, format!("Need {name}"), "dim");
            }
            return;
        }
        let m = if f.ai { 1.0 + level as f32 * 0.012 } else { (1.0 + self.s.mastery(sid).0 as f32 * 0.07) * self.s.gift(sid) };
        let quick = if me { self.s.cooldown() } else { 1.0 };
        let f = self.mm(id);
        f.using = sid;
        f.casts += 1;
        f.m = m;
        let shown = self.on_stage(id).then(|| self.casting(id, sid, -1.0));
        if !self.use_skill(id, sid) {
            return;
        }
        if let Some(c) = shown {
            self.show_cast(c);
        }

        let f = self.mm(id);

        f.energy = (f.energy - energy).max(0.);
        if energy > 0. { f.recovery_delay = if key == "dodge" { 1.65 } else { 1.15 }; }
        f.res = (f.res - cost).max(0.0);
        if cost > 0.0 && f.is("mage") {
            f.buffs.insert("mana_delay", 3.0);
        }
        if k.cd > 0.0 {
            f.cd.insert(key, k.cd * if overloaded && !k.ult { 0.33 } else { 1.0 } * quick);
        }
        f.calm = 0.0;
    }
    pub fn release(&mut self, id: u32, key: &'static str) {
        let f = self.mm(id);
        if f.held.remove(key).is_none() {
            return;
        }
        if key == "lmb" && f.is("hunter") {
            if f.buffer.is_some_and(|b| b.0 == key) {
                f.buffer = None;
            }
            self.loose(id);
        }
    }
    pub fn heal(&mut self, id: u32, n: f32, quiet: bool) {
        if !self.can_heal(id) { return; }
        let f = self.mm(id);
        if f.id != id {
            return;
        }
        if !f.alive || f.helper.is_some() {
            return;
        }
        let m = n.min(f.max - f.life).round().max(0.0);
        f.life += m;
        let p = f.pos;
        if m > 0.0 && !quiet {
            self.popup(p, format!("+{m}"), "heal");
        }
    }
    pub fn jump(&mut self, id: u32) {
        let f = self.mm(id);
        if !f.alive || f.stun > 0.0 || f.guard > 0.0 {
            return;
        }
        let feather = f.buff("feather");
        if f.jumps < if feather { 3 } else { 2 } {
            // the second one carries over a fence
            f.vy = if f.jumps > 0 { 6.3 } else { 5.9 } * if f.buff("bounce") { 1.3 } else if feather { 1.15 } else { 1.0 };
            f.jumps += 1;
            let (p, again, flip) = (f.pos, f.jumps > 1, !f.busy() && f.mount.is_none());
            if again && flip {
                f.play(&clips::FLIP, 1.0);
            }
            self.snd("jump", Some(p), 1.0);
            if again {
                self.fx.puff(p, &[0xf1ead8], Cloud { n: 6, size: 0.22, speed: 2.0, ..Default::default() });
            }
        }
    }
    pub fn dismount(&mut self, id: u32) {
        let f = self.mm(id);
        if f.mount.take().is_some() {
            f.stop();
            let p = f.pos;
            self.fx.puff(p, &[0xcbb99c], Cloud { n: 8, size: 0.4, ..Default::default() });
        }
    }
    /// A blow lands on a fighter. Whoever gets away with it learns to defend themselves.
    pub fn hurt(&mut self, id: u32, n: f32, o: Hit) -> Got {
        let rolling = self.m(id).immune > 0.0 && (self.m(id).playing(&clips::ROLL) || self.m(id).playing(&clips::FLIP));
        let r = self.hurt_(id, n, o);
        if id == 0 && o.src != Who::None && (r == Got::Parry || r == Got::Block || r == Got::Miss && rolling && !self.god) && self.time - self.lesson_t > 0.5 {
            self.lesson_t = self.time;
            let k = if r == Got::Parry { 1.4 } else { 1.0 } * if matches!(o.src, Who::Man(_)) { 3.0 } else { 0.7 };
            self.s.why("practice");
            let h = self.s.hone("defence", k / 30.0, 20);
            self.s.why("");
            if let Some(h) = h {
                self.snd("level", None, 0.8);
                self.tell(format!("Defence is now {h}. You take {:.0} % less damage.", h as f32 * 0.8));
            }
        }
        r
    }
    fn hurt_(&mut self, id: u32, n: f32, o: Hit) -> Got {
        // what happens to other players is worked out where they sit
        if self.m(id).peer.is_some() || self.is_peer(o.src) && !(id == 0 && self.quarrel(o.src)) {
            return Got::Miss;
        }
        let lucky = self.rng.f() < 0.45;
        let god = self.god && id == 0;
        let from = o.at.or_else(|| self.pos_of(o.src));
        let f = self.mm(id);
        if f.helper.is_some() {
            return self.hurt_helper(id, n);
        }
        if !f.alive || f.immune > 0.0 || god {
            return Got::Miss;
        }
        let p = f.pos;
        if f.buff("tiny") && lucky {
            self.popup(p, "Too small", "dim");
            return Got::Miss;
        }
        self.dismount(id);
        let resistance=match o.elem {Elem::Fire=>lore::equipment::protection(&self.s)[1],Elem::Ice=>lore::equipment::protection(&self.s)[2],_=>0.};
        let hard = lore::growth::withstand(&self.s)*(1.-resistance);
        let f = self.mm(id);
        f.last_foe = o.src;
        let front = from.is_none_or(|q| turn(f.yaw, (q - f.pos).yaw()).abs() < 1.35);
        let dir = o.dir.unwrap_or_else(|| from.map_or(Vec3::ZERO, |q| v3(f.pos.x - q.x, 0., f.pos.z - q.z).norm()));
        let at = f.pos + v3(0., 1.3, 0.);
        f.calm = 0.0;
        if f.parry > 0.0 && front && !o.unblockable {
            f.crit_next = true;
            f.immune = 0.5;
            f.parry = 0.0;
            f.action = None;
            f.gain(35.0);
            self.snd("parry", Some(p), 1.4);
            self.fx.icon(at, Shape::Star, 0xfff6d8, Icon { size: 5.0, life: 0.25, rise: 0.0, ..Default::default() });
            self.fx.spark(at, 0xffe9a8, 26, 12.0, 0.06, 0.35, None);
            self.slowmo = 0.28;
            self.popup(p, "PARRY!", "gold");
            self.stagger(o.src, 1.8);
            return Got::Parry;
        }
        let (mut n, mut kb, mut stun) = (n, o.kb, o.stun);
        let f = self.mm(id);
        if f.guard > 0.5 && front {
            f.push += dir * kb * 0.4;
            f.gain(8.0 + n / f.max * 90.0);
            n *= if o.unblockable { 0.45 } else { 0.06 };
            (kb, stun) = (0.0, 0.0);
            self.snd("clang", Some(p), 1.0);
            self.fx.spark(at - dir * 0.6, 0xffe6a8, 14, 8.0, 0.06, 0.35, None);
            self.shake(0.12);
            if n < 2.0 {
                self.popup(p, "Blocked", "dim");
                return Got::Block;
            }
        }
        let f = self.mm(id);
        if id > 0 {
            n *= (1.0 - f.cls.armor) * (1.0 - if f.ai { (f.level as f32 * 0.01).min(0.25) } else { lore::arms::plate(f.tiers[1])[0] });
        } else {
            n *= hard;
        }
        for (b, k) in [("bastion", 0.2), ("ward", 0.7), ("oath", 0.5), ("stone", 0.55), ("hide", 0.8), ("bryn", 0.75)] {
            if f.buff(b) {
                n *= k;
            }
        }
        if f.shield > 0.0 {
            let a = f.shield.min(n);
            f.shield -= a;
            n -= a;
            self.fx.spark(at, 0xbfe3ff, 10, 7.0, 0.06, 0.35, None);
            self.snd("glass", Some(p), 0.6);
            if n < 1.0 {
                self.popup(p, "Absorbed", "dim");
                return Got::Block;
            }
        }
        let n = n.round().max(1.0);
        let f = self.mm(id);
        f.life -= n;
        // thorns, for whoever stands near enough to have struck with their own hands
        let back = if id == 0 { self.s.manner('a').thorns } else { 0.0 };
        if back > 0.0 && matches!(o.src, Who::Foe(_)) && self.pos_of(o.src).is_some_and(|q| (q - p).flat() < 5.0) {
            self.take(o.src, (n * back).max(1.0), Hit { src: Who::Man(0), dot: true, ..Default::default() });
        }
        let f = self.mm(id);
        f.immune = 0.32;
        match f.cls.id {
            "knight" => f.gain(10.0 + n / f.max * 60.0),
            "smith" => f.gain(4.0 + n / f.max * 40.0),
            _ => {}
        }
        match o.elem {
            Elem::Fire => f.burn = 3.0,
            Elem::Ice => f.slow = 2.5,
            Elem::Acid => f.sick = 4.0,
            _ => {}
        }
        if o.poison {
            f.sick = 4.0;
        }
        f.flash = 1.0;
        f.express(crate::actors::face::PAIN, 0.4);
        let part = n / f.max;
        let sturdy = f.action.as_ref().is_some_and(|a| a.armor || !o.heavy && stun < 0.35 && part < 0.20 && !a.still) || f.buff("oath") || f.buff("stone") || f.cls.sturdy && part < 0.22;
        if !sturdy {
            f.push += dir * kb;
            if part > 0.08 || stun > 0.0 {
                f.action = None;
                f.draw=None;
                f.play(&clips::HURT, 1.0);
                f.stun = f.stun.max(if stun > 0.0 { stun } else { 0.16 });
            }
        }
        let fallen = f.life <= 0.0;
        self.popup(p, format!("−{n}"), if id == 0 { "pain" } else { "dim" });
        self.fx.hit(at, 0xff9b7d, false, Some(dir), None);
        self.snd("hurt", Some(p), if id == 0 { 1.0 } else { 0.5 });
        if id == 0 {
            self.shake((part * 1.6).clamp(0.16, 0.7));
            self.pain = self.pain.max((part * 3.0).clamp(0.35, 1.0));
        }
        if fallen && id == 0 && self.s.have("phoenix") > 0 {
            self.s.add("bag.phoenix", -1.0);
            let f = self.mm(0);
            f.life = (f.max * 0.5).round();
            f.immune = 3.0;
            self.snd("fire", Some(p), 1.0);
            self.snd("learn", None, 1.0);
            self.fx.pillar(p, 1.4, 9.0, 0xf2a03d, 1.2);
            self.fx.fireball(at, 3.0);
            self.tell("The Phoenix Tear burns away, and you do not.");
        } else if fallen {
            if id == 0 {
                self.yields();
            }
            self.fall(id);
        }
        Got::Hit
    }
    /// From the ground to one's feet. Whoever comes to lies there for a moment first.
    pub fn get_up(&mut self, id: u32, dazed: bool) {
        let from = if dazed { 0.0 } else { 1.6 };
        let left = RISE.dur - from;
        self.act(id, "do.rise", &RISE, Do { walk: 0.0, still: true, immune: left + 0.6, armor: true, lock: left - 0.25, ..Default::default() });
        let f = self.mm(id);
        f.immune = f.immune.max(left + 0.6);
        if let Form::Person(p) = &mut f.form {
            p.anim.t = from;
        }
    }
    pub fn fall(&mut self, id: u32) {
        let guard = matches!(self.m(id).last_foe, Who::Folk(i) if self.folk.iter().any(|f| f.c.id == i && f.role == folk::Role::Guard));
        if id == 0 {
            self.slayer = self.undoing();
        }
        // nobody dies in the ring or in a duel. What one was in once does not count: it is over when it is over
        let ring = self.bout.as_ref().is_some_and(|b| b.two.contains(&id)) || id == 0 && self.in_duel();
        self.dismount(id);
        put("fall", &format!("{} falls to {} at {:.1} {:.1}{}{}", self.m(id).name, match self.m(id).last_foe { Who::None => self.m(id).bane.to_string(), w => self.name_at(w) }, self.m(id).pos.x, self.m(id).pos.z, if ring { ", in a fight nobody dies of" } else { "" }, if guard { ", and is arrested" } else { "" }));
        let f = self.mm(id);
        f.life = 0.0;
        f.alive = false;
        f.action = None;
        f.draw = None;
        f.guard = 0.0;
        f.burn = 0.0;
        f.sick = 0.0;
        f.arrested = guard;
        f.ring = ring;
        f.down_t = if id != 0 { 9.0 } else if ring || guard { OUT_COLD } else { 3.4 };
        f.play(&clips::DIE, 1.0);
        let (name, rogue) = (f.name.clone(), f.rogue != Who::None);
        if id == 0 && (ring || guard) {
            self.knocked = Some(0.0);
        }
        if id == 0 {
            // in the ring one loses, guards put one in gaol; only out in the world one dies
            if ring {
                self.lost = Some(("You have lost", 0.0));
                self.snd("deny", None, 1.0);
            } else if guard {
                self.lost = Some(("Arrested", 0.0));
                self.snd("deny", None, 1.0);
            } else {
                self.snd("death", None, 1.0);
                self.fallen = 0.01;
            }
        } else if !rogue && !ring {
            self.tell(format!("{name} is down! They will recover in a moment."));
        }
    }
    /// Struck by another fighter. Damage is softened so that duels have time to be duels.
    pub fn take_man(&mut self, id: u32, n: f32, mut o: Hit) -> Option<f32> {
        if self.m(id).peer.is_some() {
            let p = self.m(id).pos;
            self.fx.hit(p + v3(0., 1.2, 0.), 0xfff2d0, o.heavy, o.dir, None);
            return None;
        }
        if self.m(id).helper.is_some() {
            return (self.hurt_helper(id, n * 0.5) == Got::Hit).then_some(n);
        }
        let k = if self.m(id).ai && self.m(id).rogue == Who::None { 0.8 } else { 0.42 };
        o.stun = o.stun.min(0.4);
        let heavy = o.heavy;
        o.poison = o.elem == Elem::Acid;
        if o.kb == 0.0 {
            o.kb = 2.0;
        }
        let r = self.hurt(id, n * k, o);
        if r == Got::Miss || r == Got::Parry {
            return None;
        }
        let f = self.mm(id);
        if o.lift > 0.0 {
            f.vy = f.vy.max(o.lift * 0.8);
        }
        let p = f.pos;
        self.fx.hit(p + v3(0., 1.2, 0.), 0xfff2d0, heavy, o.dir, None);
        self.snd(if heavy { "hitHeavy" } else { "hit" }, Some(p), 1.0);
        self.assault(o.src, Who::Man(id));
        Some(n)
    }
    /// One moment for a fighter.
    pub fn fighter(&mut self, id: u32, dt: f32) {
        if self.m(id).helper.is_some() {
            return self.helper(id, dt);
        }
        let me = id == 0;
        let can_heal = self.can_heal(id);
        let hungry = me && (self.s.get("food") < 20.0 || self.s.get("water") < 20.0);
        let (mend, regen, run) = if me { (self.s.mend(), self.s.regen(), self.s.run_speed() * self.s.manner('a').quick * if self.s.on("boots") { 1.12 } else { 1.0 }) } else { (1.0, 1.0, 1.0) };
        let recovery = if me { self.s.f("relic.dew").min(3.0) * 0.5 } else { 0.0 };
        let first = me && self.first;
        let made = if me { self.s.manner('a').mend } else { 0.0 };
        let f = self.mm(id);
        for t in [&mut f.immune, &mut f.stun, &mut f.slow, &mut f.parry, &mut f.combo_t, &mut f.hidden] {
            *t -= dt;
        }
        f.calm += dt;
        f.cd.values_mut().for_each(|c| *c -= dt);
        f.buffs.values_mut().for_each(|b| *b -= dt);
        f.buffs.retain(|_, b| *b > 0.0);
        f.held.values_mut().for_each(|h| *h += dt);
        if let Some(d) = &mut f.draw {
            *d += dt * f.action.as_ref().map_or(1., |a| clips::DRAW.dur/a.dur);
        }
        f.flash = (f.flash - dt * 7.0).max(0.0);
        if let Some(l) = &mut f.line {
            l.1 -= dt;
        }
        f.line.take_if(|l| l.1 <= 0.0);
        if me && can_heal && f.alive && made > 0.0 {
            f.life = (f.life + f.max * made * dt).min(f.max);
        }
        if !f.alive {
            f.down_t -= dt;
            if f.down_t <= 0.0 {
                f.alive = true;
                f.stop();
                f.immune = 2.0;
                f.ring = false;
                f.last_foe = Who::None;
                if me {
                    self.respawn();
                    if self.men[0].alive {
                        self.get_up(0, true);
                    }
                } else {
                    f.life = f.max * 0.5;
                    f.gone = f.rogue != Who::None;
                    self.get_up(id, false);
                }
            }
            return self.stand(id, dt, false);
        }
        f.recover_energy(dt);
        let mut dots = Vec::new();
        for (t, c, k) in [(&mut f.burn, 0xf0924a, 0.022), (&mut f.sick, 0x9fb24a, 0.012)] {
            if *t > 0.0 {
                *t -= dt;
                f.dot += dt;
                if f.dot > 0.5 {
                    f.dot = 0.0;
                    let d = (f.max * k).round().max(1.0);
                    f.life = (f.life - d).max(1.0);
                    dots.push((d, c));
                }
            }
        }
        if f.buff("flow") && !f.is("mage") {
            f.gain(f.pool * 0.08 * dt);
        }
        let calm = if f.calm > 5.0 { f.cls.rest } else { 1.0 };
        if f.is("mage") {
            f.recover_mana(dt,regen,recovery,calm);
        } else {
            f.gain(f.cls.regen * regen * dt * calm);
        }
        if can_heal && f.calm > 7.0 && !hungry {
            f.life += f.max * 0.048 * dt * mend * if f.buff("rested") { 1.25 } else { 1.0 };
        }
        if can_heal && f.buff("renew") {
            f.life += f.max * 0.035 * dt;
        }
        if can_heal && f.buff("fed") {
            f.life += f.max * 0.02 * dt;
        }
        f.life = f.life.min(f.max);
        // the shield goes up as long as the button is held
        if f.is("knight") {
            let want = f.buff("bastion") || (f.held.contains_key("rmb") && !f.busy());
            f.guard = if want { (f.guard + dt * 8.0).min(1.0) } else { (f.guard - dt * 9.0).max(0.0) };
        }
        let mut again = None;
        if let Some((k, t)) = &mut f.buffer {
            *t -= dt;
            if *t <= 0.0 {
                f.buffer = None;
            } else if !f.action.as_ref().is_some_and(|a| a.t < a.lock) {
                again = Some(*k);
                f.buffer = None;
            }
        }
        let p = f.pos;
        for (d, c) in dots {
            self.popup(p, format!("−{d}"), "dim");
            self.fx.puff(p + v3(0., 1.2, 0.), &[c], Cloud { n: 3, size: 0.16, rise: 2.0, ..Default::default() });
        }
        if let Some(k) = again {
            self.press(id, k);
            if !me {
                self.mm(id).held.remove(k);
            }
        }
        // what happens during the movement
        if let Some(a) = &mut self.mm(id).action {
            a.t += dt;
        }
        loop {
            let f = self.mm(id);
            let Some(a) = &mut f.action else { break };
            if a.events.first().is_none_or(|e| a.t < e.0) {
                break;
            }
            let (e, skill) = (a.events.remove(0).1, a.skill);
            self.deed(id, skill, e);
        }
        self.travel(id, dt, run, first);
    }
    fn travel(&mut self, id: u32, dt: f32, run: f32, first: bool) {
        let me = id == 0;
        let time = self.time;
        if me && self.sits_aboard(dt) {
            return;
        }
        let mut noise: Vec<(&'static str, f32)> = Vec::new();
        let i = self.men.iter().position(|f| f.id == id).unwrap_or(0);
        let f = &mut self.men[i];
        let mut walk = 1.0;
        if let Some(a) = &f.action {
            if a.t < a.lock {
                walk = if a.still || a.skill.starts_with("do.") { a.walk } else { a.walk.max(0.62) };
            }
            if a.t >= a.dur {
                if a.skill=="do.meal" { f.stop(); }
                f.action = None;
            }
        }
        let want = f.wish.unwrap_or(Vec3::ZERO);
        let m = want.flat().min(1.0);
        if f.stun > 0.0 {
            walk = 0.0;
        }
        if f.guard > 0.0 {
            walk *= f.cls.guard_walk;
        }
        if f.draw.is_some() {
            walk *= 0.5;
        }
        let stairs = self.w.solids.shaft(f.pos).is_some() || self.w.solids.flight(f.pos).is_some();
        // under the floor of a room, or its roof
        let lid = crate::world::built::houses::lid(f.pos);
        let outside = f.pos.x < DEPTH && !stairs;
        let depth = if outside && f.air == 0. {
            self.sky.surface.height(f.pos.x, f.pos.z, f.pos.y) - f.pos.y
        } else { 0. };
        walk *= 1. - 0.51 * ease(0., 0.93, depth);
        let horse = f.mount.is_some();
        let c = f.cls;
        let base = if horse { if f.ai { 15.5 } else if f.sprint { 18.0 } else { 11.5 } } else if me { speeds(c, run)[if f.rush { 2 } else { f.sprint as usize }] } else { c.speed * if !f.ai { 7.0 } else if f.hurry { super::company::HASTE } else { super::company::PACE } };
        let k = |b: bool, v: f32| if b { v } else { 1.0 };
        let top = base * k(f.buff("haste2"), 1.25) * k(f.slow > 0.0, 0.5) * k(f.sick > 0.0, 0.75) * k(f.buff("swift"), 1.15) * walk;
        let to = if m > 0.0 { want * top } else { Vec3::ZERO };
        let exposed = outside && (self.sky.surface.wet > 0.01 || f.air > 0.) && indoors(f.pos.x, f.pos.z).is_none();
        let grip = if exposed && depth <= 0. && f.air == 0. { 13. - 3.2 * self.sky.surface.wet } else { 13. };
        f.vel = v3(damp(f.vel.x, to.x, grip, dt), 0., damp(f.vel.z, to.z, grip, dt));
        let mut v = f.vel + f.push;
        if exposed && f.air > 0. {
            v += self.wind * (0.055 * ease(0., 1., f.air));
        }
        f.push *= (-7.0 * dt).exp();
        if let Some((d, t)) = &mut f.dash {
            // a leap is as long as it is, however long the last picture took
            v = *d * (t.max(0.0) / dt.max(1e-6)).min(1.0);
            *t -= dt;
            if *t <= 0.0 {
                f.dash = None;
                f.vel *= 0.4;
            }
        }
        let y0 = f.pos.y - f.air;
        let r = f.r * 0.9;
        // people are in the way like everything else, however fast one goes
        if f.air < 1.9 {
            let went = steps::shoulder(Who::Man(id), f.pos, v * dt, &self.crowd, me);
            if (went - v * dt).flat() > 1e-5 {
                let by = went - v * dt;
                (f.vel, f.push) = (steps::stopped(f.vel, by), steps::stopped(f.push, by));
                let k = 1.0 / dt.max(1e-6);
                v = v3(went.x * k, v.y, went.z * k);
            }
        }
        let start = f.pos;
        let feet = f.pos.y;
        if self.w.solids.pass(&mut f.pos, v.x * dt, v.z * dt, r, feet) {
            let by = f.pos - start - v * dt;
            (f.vel, f.push) = (steps::stopped(f.vel, by), steps::stopped(f.push, by));
        }
        let mut ground = self.w.solids.footing(v3(f.pos.x, y0, f.pos.z));
        if let Some(top) = self.w.solids.perch(f.pos.x, f.pos.z, feet) {
            ground = ground.max(top);
        }
        let surface = self.sky.surface.height(f.pos.x, f.pos.z, ground);
        if outside && f.buff("float") {
            ground = ground.max(surface + 0.14);
        }
        let submerged = outside && ground + 0.025 < surface;
        if f.air > 0.0 {
            // keep the height when the ground slopes
            let d = y0 - ground;
            f.air = (f.air + d * if d.abs() > 0.3 { 1.0 } else { 0.6 }).max(0.0);
        } else if y0 - ground > 0.75 {
            f.air = y0 - ground;
        }
        if f.buff("skywalk") && f.alive && !horse {
            f.vy = (f.vy - dt * 8.0).max(0.0);
            let ceiling = if stairs { ground + lore::wells::HIGH - 2.2 } else { self.deep.as_ref().map_or(ground + 24.0, |d| d.roof(f.pos) - 2.2) };
            f.air = (f.pos.y - ground).clamp(0.0, (ceiling - ground).max(0.0));
            if f.pos.y >= ceiling { f.vy = 0.0; }
        } else {
            f.vy -= 25.0 * dt * k(f.buff("feather") && f.vy < 0.0, 0.22);
        }
        let was = f.air;
        f.air = (f.air + f.vy * dt).max(0.0);
        let most = lid.map_or(if stairs { lore::wells::HIGH - 2.1 } else { f32::MAX }, |y| (y - 2.0 - ground).max(0.0));
        if f.air > most {
            // there is a ceiling
            (f.air, f.vy) = (most, f.vy.min(0.0));
        }
        let mut dust = None;
        if f.air == 0.0 {
            if was > 0.0 && f.drop > 0.5 {
                noise.push((if submerged { "splash" } else { "land" }, 1.0));
                if !f.busy() && !horse && f.drop > 3.0 {
                    f.play(&clips::LAND, 1.0);
                }
                dust = Some(5);
            }
            f.drop = 0.0;
            f.vy = 0.0;
            f.jumps = 0;
        }
        f.drop = f.drop.max(f.air);
        // small steps up and down are smoothed so that stairs do not jolt
        // (those down to a dungeon are a slope already, and there the feet follow the steps)
        let y = if f.air > 0.0 || (y0 - ground).abs() > 0.8 { ground } else { damp(y0, ground, if stairs { 90.0 } else { 24.0 }, dt) };
        // A narrow kerb can be crossed before stair smoothing catches up.
        // Plant the feet on its lip immediately, still easing the descent.
        f.pos.y = y + f.air;
        if f.pos.y < ground {
            if let Some(top) = self.w.solids.kerb_top(f.pos.x, f.pos.z) {
                f.pos.y = f.pos.y.max(top);
            }
        }
        let speed = f.vel.flat();
        let locked = f.busy();
        let from = f.yaw;
        let (ahead, eyes) = (self.view.course, self.view.sight[0]);
        if first && !locked && m > 0.05 {
            f.yaw += turn(f.yaw, ahead) * (1.0 - (-14.0 * dt).exp());
        } else if f.guard > 0.0 || f.draw.is_some() {
            f.yaw += turn(f.yaw, f.aim_yaw) * (1.0 - (-14.0 * dt).exp());
        } else if m > 0.05 && !locked {
            f.yaw += turn(f.yaw, want.yaw()) * (1.0 - (-13.0 * dt).exp());
        } else if me && !locked && f.alive && f.mount.is_none() && f.action.is_none() {
            // whoever stands still turns only when the neck does not reach
            let d = turn(f.yaw, eyes);
            f.yaw += d.signum() * (d.abs() - NECK).max(0.0) * (1.0 - (-11.0 * dt).exp());
        }
        // small steps on the spot when the body turns under somebody who stands
        let steps = if m > 0.05 || locked || !me { 0.0 } else { (turn(from, f.yaw).abs() / dt.max(0.001) * 0.30).min(1.5) };
        f.shuffle = damp(f.shuffle, steps, if steps > f.shuffle { 20.0 } else { 7.0 }, dt);
        let spin = turn(from, f.yaw) / dt.max(0.001);
        f.hop.x = damp(f.hop.x, (-spin * 0.02 * speed / 7.0).clamp(-0.22, 0.22), 9.0, dt);
        let big = k(f.buff("giant"), 1.55) * k(f.buff("tiny") && !f.buff("giant"), 0.42);
        f.hop.y = damp(if f.hop.y == 0.0 { 1.0 } else { f.hop.y }, big, 7.0, dt);
        f.r = 0.4 * big;
        f.height = 2.2 * big * f.look.stature_ratio();
        let p = f.pos;
        let wade = submerged && f.air == 0.;
        let mut splash = if wade && dust.take().is_some() { 1.0_f32 } else { 0. };
        if speed > 1.5 && f.air == 0.0 {
            f.step_t += dt * if horse { speed / 9.0 } else { cadence(speed) * (1.0 + Gait::of(speed, f.look.stature_ratio()).haste) * 0.3 / PI };
            if f.step_t > 0.3 {
                f.step_t -= 0.3;
                let stone = in_city(p.x, p.z, 0.0) && street(p.x, p.z) < 0.3;
                let floor = if wade { "splash" } else if horse { "hoof" } else if indoors(p.x, p.z).is_some() { "stepWood" } else if stone || stairs || p.x > crate::world::map::DEPTH { "stepStone" } else { "stepGrass" };
                noise.push((floor, if me { 0.8 } else { 0.35 }));
                if !wade && speed > 5.0 {
                    self.fx.puff(p + v3(0., 0.05, 0.), &[0xcdbb98], Cloud { n: if horse { 2 } else { 1 }, size: if horse { 0.3 } else { 0.15 }, speed: 0.6, ..Default::default() });
                }
                if wade {
                    splash = splash.max((speed * 0.09).clamp(0.28, 1.));
                }
            }
        }
        if splash > 0. {
            let heading = Vec3::heading(self.men[i].yaw);
            let contact = p - heading * (0.12 * splash);
            self.sky.surface.disturb(contact, splash);
            self.fx.puff(v3(contact.x, surface + 0.025, contact.z), &[0xc8ffff, 0x86e5e9, 0xffffff],
                Cloud { n: (3. + splash*6.) as usize, size: 0.085, speed: splash, rise: 0.32, spread: 0.18, life: 0.32 });
            self.fx.spark(v3(p.x, surface + 0.05, p.z), 0xcfe8ea, (4. + splash * 10.) as usize, 1.6 + 2.4 * splash, 0.05, 0.35, None);
        }
        if let Some(n) = dust {
            self.fx.puff(p, &[0xcbb99c], Cloud { n, size: 0.2, ..Default::default() });
        }
        for (n, k) in noise {
            self.snd(n, Some(p), k);
        }
        // the element shows on the weapon
        let glow = [("kindled", [0xfff0b0, 0xf2a03d, 0xd2553a]), ("rimed", [0xffffff, 0xcfeaf0, 0x8fc4dc]), ("charged", [0xffffff, 0xa8c8ff, 0x7a8ff0])];
        for (b, c) in glow {
            if self.men[i].buff(b) && self.rng.f() < dt * 16.0 {
                if let Some(q) = self.men[i].person().map(|p| p.at(WEAPON, v3(0., 0.6, 0.))) {
                    self.fx.puff(q, &c, Cloud { n: 1, size: 0.12, speed: 0.2, rise: 0.9, spread: 0.3, life: 0.4 });
                }
            }
        }
        let f = &self.men[i];
        if f.is("smith") && f.res > f.pool * 0.6 && self.rng.f() < dt * 14.0 {
            if let Some(q) = f.person().map(|p| p.at(WEAPON, v3(0., 1.1, 0.))) {
                self.fx.puff(q, &[0xfff0b0, 0xf2a03d, 0xd2553a], Cloud { n: 1, size: 0.1, speed: 0.4, rise: 0.6, spread: 0.1, life: 0.5 });
            }
        }
        let _ = time;
        self.stand(id, dt, true);
    }
    /// How good the weapon is that somebody is seen with.
    pub(super) fn tier_of(&self, f: &Fighter) -> usize {
        if f.id == 0 { self.s.gear(f.cls.id, 'w') } else if f.peer.is_some() { f.tiers[0] } else {
            // whoever has fought for long enough has something that not everybody has
            let t = (f.level as usize / 5).min(13);
            let k = f.name.bytes().fold(7u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32)) as usize;
            let l: Vec<usize> = lore::arms::made('w', t).collect();
            if t < 3 || k % 5 < 2 || l.is_empty() { t } else { l[k / 5 % l.len()] }
        }
    }
    /// Moves the figure to where its owner is, and lets the clothes follow.
    pub(super) fn stand(&mut self, id: u32, dt: f32, up: bool) {
        let quiver_empty = id==0 && self.s.arrows()==0;
        let tier = self.tier_of(self.m(id));
        let time = self.time;
        let wind = self.wind;
        let eye = self.fx.eye;
        let (eyes, first) = (self.view.sight, self.first);
        let a = self.a.clone();
        let at = self.m(id).pos;
        let walls = if up && (at - eye).flat() < 24.0 { self.w.solids.beside(at, 1.7) } else { Default::default() };
        let f = self.mm(id);
        // a figure is made when it is first needed, and anew when the clothes change
        let want = attire(&f.look, f.cls.id, if f.bare[1] { 0 } else { f.tiers[1] });
        let bare = f.bare[0] && f.tool.is_empty() && f.eats.is_empty();
        let resize = id == 0 && matches!(&f.form, Form::Person(p) if !a.studio.current(&p.cast));
        if (f.made != Some(want) || resize) && (id == 0 || (f.pos - eye).flat() < 120.0) {
            if let Some(c) = a.cast(&want, if id == 0 { 2 } else { 1 }) {
                let mut p = Person::new(c, stance_of(f.cls.stance), id as f32 * 0.37);
                if let Form::Person(old) = &mut f.form {
                    let k = p.anim.spread;
                    std::mem::swap(&mut p.anim, &mut old.anim);
                    p.anim.spread = k;
                }
                p.pos = f.pos;
                p.yaw = f.yaw;
                f.form = Form::Person(Box::new(p));
                f.made = Some(want);
            }
        }
        let fighting = f.calm < 5.0;
        let speed = if f.mount.is_some() || !up { 0.0 } else { f.vel.flat().max(f.shuffle) };
        let (pos, yaw, vel, big, lean) = (f.pos, f.yaw, f.vel, if f.hop.y == 0.0 { 1.0 } else { f.hop.y }, f.hop.x);
        let gait = Gait { air: f.air > 0.25 && f.mount.is_none() && !f.buff("skywalk"), guard: f.guard, ready: fighting && f.tool.is_empty() && f.mount.is_none(), ..Gait::of(speed, f.look.stature_ratio()) };
        let stance = stance_of(f.cls.stance);
        let mut lift = 0.0;
        if let Some(h) = &mut f.mount {
            h.beast(dt, time, pos, yaw, Act { speed: vel.flat(), up: (f.air > 0.2) as u8 as f32, ..Default::default() });
            lift = 1.18 + if vel.flat() > 3.0 { (time * vel.flat() * 0.62).sin().abs() * 0.13 } else { 0.0 };
        }
        let riding = f.mount.is_some();
        let brolly = f.umbrella.is_some();
        let class = f.cls;
        let near = (pos - eye).flat() < 30.0;
        let mut blade = None;
        if let Form::Person(p) = &mut f.form {
            if riding && !p.anim.playing(&clips::RIDE) {
                p.anim.play(&clips::RIDE, 1.0);
            }
            p.pos = pos + v3(0., lift, 0.);
            p.seen_from((pos - eye).flat());
            p.yaw = yaw;
            p.scale = p.cast.look.scale() * big;
            // whoever has not fought for a while puts the weapon away, and strikes with it from there without a delay
            let busy = !f.eats.is_empty() || !f.tool.is_empty() || !up;
            let hits = !busy && (f.draw.is_some() || f.guard > 0.02 || f.action.is_some() || p.anim.clip.is_some_and(|c| c.hit > 0.0));
            let kept = matches!(class.id, "swordsman" | "knight" | "smith" | "hunter");
            p.anim.rest = rest_of(class.id, tier);
            // an umbrella takes the hand that a bow or a shield is held in
            let taken = busy || riding || brolly && matches!(class.id, "hunter" | "knight");
            p.anim.put_away(kept && !hits && (taken || !fighting), taken || hits, dt);
            let sheathed = p.anim.stowed() || !f.tool.is_empty();
            let knife = f.action.as_ref().is_some_and(|a| a.skill=="hunter.knife");
            p.anim.dining=f.action.as_ref().is_some_and(|a|a.skill=="do.meal");
            p.anim.knife=knife;
            p.anim.quiver_empty=quiver_empty;
            p.anim.bow=class.id=="hunter" && !riding && !brolly && !p.anim.stowed() && up;
            let target=f.aim_at-pos-v3(0.,1.55*p.scale,0.);
            p.anim.pitch=damp(p.anim.pitch,target.y.atan2(target.flat()).clamp(-0.85,0.85),18.,dt);
            p.anim.stance = if knife {Stance::Sword} else if !f.eats.is_empty() || sheathed || matches!(class.id, "alchemist" | "hunter") || riding && class.id == "mage" { Stance::None } else { stance };
            // the hand closes around what is in it, and is a hand like any other when nothing is
            let weapon = match class.id {
                "alchemist" => f.calm < 3.0 || f.draw.is_some() || f.guard > 0.02,
                "mage" => !riding,
                _ => !p.anim.stowed(),
            };
            p.anim.grip = !f.eats.is_empty() || !f.tool.is_empty() || weapon || p.anim.clip.is_some_and(|c| c.hit > 0.0);
            let handle = if !f.tool.is_empty() { format!("tool.{}", f.tool.trim_start_matches("tool.")) }
                else if !f.eats.is_empty() { format!("held.{}", f.eats) }
                else { super::scene::weapon_of(class.id, tier) };
            p.anim.handle = if a.models.has(&handle) { a.models.get(&handle).handle.max(0.012) } else { 0.016 };
            p.anim.shaft = if a.models.has(&handle) && class.id != "alchemist" { let (lo, hi) = a.models.get(&handle).span(); [lo.y, hi.y] } else { [0.0; 2] };
            if matches!(class.id, "swordsman" | "knight") && f.tool.is_empty() && f.eats.is_empty() {
                let heavy = class.id == "knight";
                let k = p.sword_length(heavy) / a.sword_length(tier);
                p.anim.shaft = p.anim.shaft.map(|y| y*k);
                if !heavy { p.anim.handle *= 0.79; }
            }
            if let Some(m) = (!f.eats.is_empty()).then(|| a.meal(f.eats, false)).flatten() {
                (p.anim.handle, p.anim.bite_offset, p.anim.rim) = (m.handle, m.top, m.rim);
            }
            p.walls = walls;
            p.anim.cane = if class.id == "mage" { -p.anim.shaft[0] } else { 0.0 };
            p.anim.sheath = matches!(class.id, "swordsman" | "knight") && !riding;
            p.anim.load = match class.id { "hunter" => 1, "knight" if p.anim.stowed() => 2, "smith" if p.anim.stowed() => 3, _ => 0 };
            if class.id=="hunter" && f.eats.is_empty() && f.tool.is_empty() {
                p.anim.grip=knife;
                p.anim.handle=if knife {0.015}else{0.007};
            }
            p.anim.left_grip = p.anim.bow || class.id == "knight" && !p.anim.stowed();
            if bare {
                p.anim.stance = Stance::None;
                (p.anim.grip, p.anim.left_grip, p.anim.bow, p.anim.sheath, p.anim.load) = (false, false, false, false, 0);
                (p.anim.shaft, p.anim.cane) = ([0.0; 2], 0.0);
            }
            // The hero looks where the player does, and so do the others' heroes. The camera hangs a little above and looks down
            // at them, which is no reason to look at the ground.
            let to = if !up || p.anim.clip.is_some_and(|c| c.fall != 0.0 || c.flip != 0.0 || c.spin[2] != 0.0) { None }
                else if id == 0 { Some((eyes[0], -(eyes[1] + if first { 0.0 } else { 0.22 }) * if first { 1.0 } else { 0.7 })) }
                else if f.peer.is_some() { let d = f.aim_at - pos - v3(0., 1.55 * p.scale, 0.); Some((f.aim_yaw, (-d.y).atan2(d.flat().max(0.5)) * 0.7)) }
                else { None };
            // nobody looks over their shoulder at what is right behind them
            let look = to.map(|(to, down)| (turn(yaw, to), down)).filter(|l| l.0.abs() < 2.0).map_or([0.0; 2], |(d, down)| [d.clamp(-NECK, NECK), down.clamp(-0.55, 0.60)]);
            for k in 0..2 {
                p.anim.look[k] = damp(p.anim.look[k], look[k], if to.is_some() { 24.0 } else { 6.0 }, dt);
            }
            p.anim.humour = if fighting { crate::actors::face::ANGRY } else { 0 };
            p.anim.lean = lean;
            p.anim.carry = damp(p.anim.carry, brolly as u32 as f32, 9.0, dt);
            p.update(dt, time, gait, wind - vel * 0.40, near);
            if p.anim.trailing() && class.blade[1] > 0.0 && near {
                let end = if matches!(class.id, "swordsman" | "knight") { p.sword_length(class.id == "knight") } else { class.blade[1] };
                let begin = class.blade[0]*end/class.blade[1];
                blade = Some((p.at(WEAPON, v3(0., begin, 0.)), p.at(WEAPON, v3(0., end, 0.))));
            }
        }
        if let Some((a, b)) = blade {
            self.fx.blade(id, hex(class.trail), a, b);
        }
    }
    fn hurt_helper(&mut self, id: u32, n: f32) -> Got {
        let f = self.mm(id);
        if !f.alive {
            return Got::Miss;
        }
        f.life -= n;
        f.flash = 1.0;
        f.squash = 0.5;
        let (p, gone, h) = (f.pos, f.life <= 0.0, f.helper);
        match h {
            Some(Helper::Mirage) => self.snd("glass", Some(p), 0.5),
            Some(Helper::Wolf) => self.voice("wolf", "hurt", p, 0.7),
            _ => self.voice("slime", "hurt", p, 0.7),
        }
        if gone {
            self.end_helper(id);
        }
        Got::Hit
    }
    pub fn end_helper(&mut self, id: u32) {
        let f = self.mm(id);
        if !f.alive || f.id != id {
            return;
        }
        f.alive = false;
        f.gone = true;
        let (p, owner) = (f.pos, f.owner);
        let up = p + v3(0., 0.8, 0.);
        match f.helper {
            Some(Helper::Mirage) => {
                self.snd("glass", Some(p), 1.1);
                self.fx.explode(up, 1.8, &[0xffffff, 0xcfd6ff, 0x9a8fe0]);
                self.shock(p, 4.0, 0xcfd6ff, 0.35);
                self.area(owner, p, 3.6, 46.0, Hit { elem: Elem::Shock, stun: 0.7, kb: 4.0, ..Default::default() });
            }
            Some(Helper::Wolf) => {
                self.voice("wolf", "alert", p, 0.9);
                self.fx.puff(p, &[0xcbb99c], Cloud { n: 14, size: 0.5, speed: 2.0, ..Default::default() });
            }
            _ => {
                self.voice("slime", "die", p, 0.7);
                self.fx.explode(up, 1.3, &[0xdff0b0, 0xa9cf5c, 0x739a3c]);
            }
        }
    }
    /// A helper runs at whatever its owner fights and bites.
    fn helper(&mut self, id: u32, dt: f32) {
        let f = self.m(id);
        let (owner, h, pos) = (f.owner, f.helper.unwrap(), f.pos);
        if !self.men.iter().any(|m| m.id == owner) {
            self.mm(id).gone = true;
            return;
        }
        let foe = self.foes_of(owner).into_iter().filter_map(|w| self.mark(w)).filter(|m| (m.pos - pos).flat() < 26.0).min_by(|a, b| (a.pos - pos).flat().total_cmp(&(b.pos - pos).flat()));
        let to = foe.as_ref().map_or(self.m(owner).pos, |m| m.pos);
        let d = (to - pos).flat();
        let yaw = (to - pos).yaw();
        let stop = foe.as_ref().map_or(2.6, |m| m.r + 0.7);
        let time = self.time;
        let power = self.power_of(owner);
        let wolf = h == Helper::Wolf;
        let f = self.mm(id);
        f.helper_t -= dt;
        f.wait -= dt;
        f.flash = (f.flash - dt * 7.0).max(0.0);
        if f.helper_t <= 0.0 || d > 45.0 {
            return self.end_helper(id);
        }
        let mut bite = false;
        let speed = if d > stop { if wolf { 9.5 } else { 6.4 } } else { 0.0 };
        if speed > 0.0 {
            let v = Vec3::heading(yaw) * speed * dt;
            let i = self.men.iter().position(|f| f.id == id).unwrap();
            self.w.solids.walk(&mut self.men[i].pos, v.x, v.z, 0.3);
            let q = self.men[i].pos;
            self.men[i].pos.y = self.w.solids.footing(q);
        } else if foe.is_some() && f.wait <= 0.0 {
            f.wait = 0.8;
            f.squash = 1.6;
            bite = true;
        }
        let f = self.mm(id);
        f.yaw = yaw;
        f.vel = Vec3::heading(yaw) * speed;
        f.squash = damp(f.squash, 1.0, 9.0, dt);
        let (pos, sq) = (f.pos, f.squash);
        match &mut f.form {
            Form::Puppet(p) if wolf => p.beast(dt, time, pos, yaw, Act { speed, bite: (sq > 1.1) as u8 as f32, ..Default::default() }),
            Form::Puppet(p) => p.slime(dt, pos, yaw, Act { speed: speed * 0.6, squash: if (sq - 1.0).abs() > 0.05 { sq } else { 0.0 }, ..Default::default() }),
            Form::Person(p) => {
                p.pos = pos;
                p.yaw = yaw;
                if bite {
                    p.anim.play(&clips::BOLT1, 1.4);
                }
                p.update(dt, time, Gait { speed, ready: true, ..Default::default() }, Vec3::ZERO, true);
            }
            Form::None => {}
        }
        if bite {
            if let Some(m) = foe {
                let n = (if wolf { 24.0 } else { 13.0 } * power * self.rng.range(0.9, 1.1)).round();
                self.take(m.who, n, Hit { src: Who::Man(owner), taunt: !wolf, stun: if wolf { 0.15 } else { 0.0 }, dir: Some(Vec3::heading(yaw)), at: None, ..Default::default() });
                if !wolf {
                    self.taunt(m.who, Who::Man(id), 3.0);
                }
                self.snd("munch", Some(pos), 1.0);
            }
        }
    }
}
pub use lore::growth::{basic, dodge};

#[cfg(test)]
mod mana_tests {
    use super::*;
    #[test]
    fn hunter_keeps_triple_shot_without_displacing_a_chosen_skill() {
        let mut s = Save::fresh("Ada", "hunter", "human");
        s.say("slot.hunter.rmb", "hunter.rmb");
        s.say("slot.hunter.z", "hunter.z");
        reserve_mouse(&mut s);
        reserve_mouse(&mut s);
        assert_eq!(s.word("slot.hunter.z"), "hunter.z");
        assert_eq!(s.word("slot.hunter.x"), "hunter.rmb");
        assert_eq!(secondary_skill("hunter").unwrap().0, "hunter.knife");
        assert!(s.word("slot.hunter.rmb").is_empty());
    }
    #[test]
    fn backing_out_discards_a_pending_hit_without_refunding_energy() {
        let mut f = Fighter::new(0, "Test", "swordsman", Look::default(), false, 1);
        f.energy = 87.;
        f.action = Some(Action { t:0.03, events:vec![(0.13,0)], skill:"swordsman.lmb", lock:0.27, dur:0.5, walk:0.2, armor:false, still:false });
        f.retreat();
        assert!(f.action.is_none() && !f.busy());
        assert_eq!(f.energy,87.);
    }
    #[test]
    fn trained_attacks_cost_less_but_dodge_cost_is_fixed() {
        for class in ["swordsman", "hunter", "knight", "smith"] {
            let mut f = Fighter::new(0, "Test", class, Look::default(), false, 1);
            let fresh = f.exertion("lmb",false);
            f.handling = 1.;
            assert!(f.exertion("lmb",false) < fresh);
            assert_eq!(f.exertion("dodge",false),DODGE);
        }
    }
    #[test]
    fn one_runs_out_of_breath_sooner_than_one_jogs() {
        let far = |rush: bool| {
            let mut f = Fighter::new(0, "Test", "swordsman", Look::default(), false, 1);
            (f.sprint, f.rush, f.wish) = (true, rush, Some(v3(0., 0., 1.)));
            let mut t = 0.0;
            while f.sprint && t < 120.0 {
                f.recover_energy(0.05);
                t += 0.05;
            }
            t
        };
        let (jog, run) = (far(false), far(true));
        assert!((38.0..46.0).contains(&jog) && (12.0..15.0).contains(&run), "{jog} {run}");
    }
    #[test]
    fn sustained_swings_exhaust_and_rest_restores() {
        let mut f = Fighter::new(0, "Test", "swordsman", Look::default(), false, 1);
        while f.energy >= f.exertion("lmb", false) { f.energy -= f.exertion("lmb", false); }
        assert!(f.energy < f.exertion("lmb", false));
        f.recovery_delay = 1.15;
        f.recover_energy(0.5);
        let left = f.energy;
        f.recover_energy(1.);
        assert!(f.energy > left);
        f.recover_energy(30.);
        assert_eq!(f.energy, 100.);
    }
    #[test]
    fn recovery_waits_for_rest_even_with_flow_and_relics() {
        let mut f=Fighter::new(0,"Test","mage",Look::default(),false,1);
        f.res=0.;
        f.buffs.insert("mana_delay",3.);
        f.buffs.insert("flow",10.);
        f.recover_mana(1.,1.5,1.5,1.);
        assert_eq!(f.res,0.);
        f.buffs.remove("mana_delay");
        f.sprint=true;
        f.recover_mana(1.,1.5,1.5,1.);
        assert_eq!(f.res,0.);
        f.sprint=false;
        f.recover_mana(1.,1.5,1.5,1.);
        assert!(f.res>0. && f.res<f.pool);
    }
    #[test]
    fn mage_pool_scales_and_attacks_cost_mana() {
        let mut save = Save::fresh("Test", "mage", "human");
        let mut f = Fighter::new(0, "Test", "mage", Look::default(), false, 1);
        f.measure(Some(&save));
        assert_eq!(f.pool, 120.0);
        for key in ["lmb","rmb","q","dodge"] { assert_eq!(f.exertion(key, true), 0.); }
        assert_eq!(f.spell_cost(f.cls.basic.cost),12.);
        let cost = f.spell_cost(f.cls.basic.cost);
        for _ in 0..10 { assert!(f.res >= cost); f.res -= cost; }
        assert!(f.res < cost);
        assert_eq!(Fighter::ammo("hunter.volley"),7);
        assert_eq!(Fighter::ammo("hunter.knife"),0);
        assert!(tome("mage.rmb").unwrap().skill.cost > 0.0);
        assert!(f.cls.dodge.cost > 0.0);
        save.set("exp", Save::xp_for(5));
        f.measure(Some(&save));
        assert_eq!(f.pool, 140.0);
        f.gain(500.);
        assert_eq!(f.res, f.pool);
        f.pool=600.;
        assert_eq!(f.spell_cost(f.cls.basic.cost),50.);
    }
}
