//! Blows, shots and places on the ground that hurt or heal.

use super::fighter::*;
use super::fx::*;
use super::kinds::*;
use super::*;

/// What ails someone just now, in seconds.
#[derive(Clone, Copy, Default, Debug)]
pub struct States {
    pub stun: f32,
    pub slow: f32,
    pub root: f32,
    pub frozen: f32,
    pub burn: f32,
    pub acid: f32,
    pub shock: f32,
    pub rage: f32,
    pub hare: f32,
}
impl States {
    pub fn all(&mut self) -> [&mut f32; 9] {
        [&mut self.stun, &mut self.slow, &mut self.root, &mut self.frozen, &mut self.burn, &mut self.acid, &mut self.shock, &mut self.rage, &mut self.hare]
    }
}
/// What everything has that can be hurt, die and be carved up.
pub struct Creature {
    pub id: u32,
    pub name: String,
    pub pos: Vec3,
    pub yaw: f32,
    pub home: Vec3,
    pub hp: f32,
    pub max: f32,
    pub r: f32,
    pub height: f32,
    pub weight: f32,
    pub armor: f32,
    pub air: f32,
    pub vy: f32,
    pub push: Vec3,
    pub st: States,
    pub weak: f32,
    pub marked: f32,
    pub taunt: (Who, f32),
    pub voice: &'static str,
    pub size: f32,
    pub blood: Rgb,
    pub boss: bool,
    pub active: bool,
    pub dead: bool,
    pub dead_t: f32,
    pub corpse: f32,
    pub carved: bool,
    pub yields: Vec<(&'static str, u32, u32)>,
    pub xp: u32,
    pub gold: u32,
    pub flash: f32,
    pub dot: f32,
    pub by_me: f32,
    pub last_hit: f32,
}
impl Creature {
    pub fn new(id: u32, name: &str, pos: Vec3, max: f32) -> Creature {
        Creature { id, name: name.into(), pos, yaw: 0.0, home: pos, hp: max, max, r: 0.5, height: 2.0, weight: 1.0, armor: 0.0, air: 0.0, vy: 0.0, push: Vec3::ZERO, st: States::default(), weak: 0.0, marked: 0.0, taunt: (Who::None, 0.0), voice: "human", size: 1.0, blood: hex(0x8c3a3a), boss: false, active: false, dead: false, dead_t: 0.0, corpse: 0.0, carved: false, yields: Vec::new(), xp: 0, gold: 0, flash: 0.0, dot: 0.0, by_me: 0.0, last_hit: -99.0 }
    }
    /// Counts states down. Gives how fast it can move: nought when it can do nothing.
    pub fn status(&mut self, dt: f32) -> f32 {
        for s in self.st.all() {
            *s = (*s - dt).max(0.0);
        }
        self.weak -= dt;
        self.marked -= dt;
        self.taunt.1 -= dt;
        if self.taunt.1 <= 0.0 {
            self.taunt.0 = Who::None;
        }
        self.flash = (self.flash - dt * 8.0).max(0.0);
        let s = &self.st;
        if s.frozen > 0.0 || s.stun > 0.0 || s.hare > 0.0 {
            return 0.0;
        }
        (if s.root > 0.0 { 0.001 } else { 1.0 }) * if s.slow > 0.0 { 0.5 } else { 1.0 } * if s.rage > 0.0 { 1.3 } else { 1.0 }
    }
    pub fn physics(&mut self, dt: f32, v: Vec3, w: &Solids) {
        self.pos.y -= self.air;
        let r = (self.r * 0.7).min(1.2);
        w.walk(&mut self.pos, (v.x + self.push.x) * dt, (v.z + self.push.z) * dt, r);
        self.push *= (-6.0 * dt).exp();
        if self.vy != 0.0 || self.air > 0.0 {
            self.vy -= 24.0 * dt;
            self.air = (self.air + self.vy * dt).max(0.0);
            if self.air == 0.0 {
                self.vy = 0.0;
            }
        }
        self.pos.y = w.footing(self.pos) + self.air;
    }
    /// How the figure is tinted by what it goes through.
    pub fn tint(&self) -> [f32; 4] {
        if self.flash > 0.05 {
            return [1.0, 1.0, 0.95, self.flash * 0.8];
        }
        let s = &self.st;
        match () {
            _ if s.frozen > 0.0 => [0.62, 0.90, 1.0, 0.55],
            _ if s.acid > 0.0 => [0.62, 0.85, 0.30, 0.25],
            _ if s.burn > 0.0 => [1.0, 0.55, 0.25, 0.25],
            _ if s.slow > 0.0 => [0.62, 0.85, 1.0, 0.25],
            _ if s.rage > 0.0 => [1.0, 0.30, 0.22, 0.22],
            _ => [0.0; 4],
        }
    }
    pub fn lootable(&self) -> bool {
        self.dead && self.corpse > 1.5 && !self.carved && !self.yields.is_empty() && self.dead_t > 0.6
    }
}
/// A short look at anyone who can be aimed at.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub who: Who,
    pub pos: Vec3,
    pub vel: Vec3,
    pub r: f32,
    pub height: f32,
    pub boss: bool,
    pub weight: f32,
}
impl Mark {
    pub fn mid(&self) -> Vec3 {
        self.pos + v3(0., self.height * 0.5, 0.)
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ShotKind {
    /// Flies and hits; what it does then depends on its skill.
    Skill(&'static str),
    Foe(&'static str),
    /// Healing thrown to a friend.
    Mend(u32),
}
pub struct Shot {
    pub kind: ShotKind,
    pub src: Who,
    /// Whether it seeks monsters or fighters.
    pub mine: bool,
    pub pos: Vec3,
    pub vel: Vec3,
    pub g: f32,
    pub r: f32,
    pub t: f32,
    pub life: f32,
    pub pierce: bool,
    pub ghost: bool,
    pub homing: Who,
    pub steer: f32,
    pub hit: Vec<Who>,
    pub dmg: f32,
    pub prop: Prop,
    pub size: f32,
    pub colour: u32,
    pub trail: &'static [u32],
    pub stick: bool,
    pub spin: f32,
    pub n: u32,
    pub back: bool,
}
impl Default for Shot {
    fn default() -> Shot {
        Shot { kind: ShotKind::Skill(""), src: Who::None, mine: true, pos: Vec3::ZERO, vel: Vec3::ZERO, g: 0.0, r: 0.3, t: 0.0, life: 3.0, pierce: false, ghost: false, homing: Who::None, steer: 5.0, hit: Vec::new(), dmg: 0.0, prop: Prop::Orb, size: 1.0, colour: 0xffffff, trail: &[], stick: false, spin: 0.0, n: 0, back: false }
    }
}
/// Something that goes on at a place for a while.
pub struct Zone {
    pub kind: &'static str,
    pub owner: u32,
    pub pos: Vec3,
    pub yaw: f32,
    pub r: f32,
    pub t: f32,
    pub life: f32,
    pub every: f32,
    pub tick: f32,
    pub i: u32,
    pub hit: Vec<Who>,
    pub target: Who,
    pub mark: u32,
    pub gone: bool,
    /// Follows its owner.
    pub tied: bool,
    pub spot: Vec3,
}
impl Default for Zone {
    fn default() -> Zone {
        Zone { kind: "", owner: 0, pos: Vec3::ZERO, yaw: 0.0, r: 1.0, t: 0.0, life: 1.0, every: 0.5, tick: 0.0, i: 0, hit: Vec::new(), target: Who::None, mark: 0, gone: false, tied: false, spot: Vec3::ZERO }
    }
}
/// A throw that lands on a place after a while.
pub fn lob(from: Vec3, to: Vec3, t: f32, g: f32) -> Vec3 {
    v3((to.x - from.x) / t, (to.y - from.y) / t + g * t / 2.0, (to.z - from.z) / t)
}

impl Play {
    // ---------- small things used everywhere ----------
    pub fn snd(&mut self, name: &'static str, at: Option<Vec3>, k: f32) {
        self.out.push((name, at, k, 1.0));
    }
    /// A cry from someone: who, what kind of cry, and how large they are.
    pub fn voice(&mut self, who: &'static str, what: &'static str, at: Vec3, size: f32) {
        self.cries.push((who, what, at, size));
    }
    pub fn popup(&mut self, p: Vec3, t: impl Into<String>, kind: &'static str) {
        self.fx.pop(p + v3(0., 2.2, 0.), t, kind);
    }
    pub fn shake(&mut self, k: f32) {
        self.shake = self.shake.max(k);
    }
    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.w.solids.height(x, z)
    }
    pub fn ground(&self, p: Vec3) -> Vec3 {
        v3(p.x, self.w.solids.footing(p), p.z)
    }
    pub fn shock(&mut self, p: Vec3, r: f32, c: u32, life: f32) {
        let s = &self.w.solids;
        self.fx.shock(&|x, z| s.height(x, z), p, r, c, life);
    }
    pub fn warn(&mut self, p: Vec3, r: f32, life: f32) {
        self.hazards.push((p, r, self.time + life));
        let s = &self.w.solids;
        self.fx.warn(&|x, z| s.height(x, z), p, r, life, 0xe2493c, 0.8);
    }
    pub fn rune(&mut self, p: Vec3, r: f32, c: u32, life: f32, kind: Paint, spin: f32) {
        let s = &self.w.solids;
        self.fx.rune(&|x, z| s.height(x, z), p, r, c, life, kind, spin);
    }
    pub fn pool(&mut self, p: Vec3, r: f32, c: u32, life: f32) -> u32 {
        let s = &self.w.solids;
        self.fx.pool(&|x, z| s.height(x, z), p, r, c, life)
    }
    pub fn frost(&mut self, p: Vec3, r: f32, n: usize, c: u32) {
        let s = &self.w.solids;
        self.fx.ice(&|x, z| s.height(x, z), p, r, n, c);
    }
    pub fn power_of(&self, id: u32) -> f32 {
        let f = self.m(id);
        if f.might > 0.0 { f.might } else if f.ai { 0.75 + f.level as f32 * 0.13 } else { self.s.power(f.cls.id) }
    }

    // ---------- who is where ----------
    pub fn foe(&self, id: u32) -> Option<&foes::Foe> {
        self.foes.iter().find(|f| f.c.id == id)
    }
    pub fn mark(&self, w: Who) -> Option<Mark> {
        match w {
            Who::None => None,
            Who::Man(i) => self.men.iter().find(|f| f.id == i && f.alive).map(|f| Mark { who: w, pos: f.pos, vel: f.vel, r: f.r, height: f.height, boss: false, weight: 1.0 }),
            Who::Foe(i) => self.foes.iter().find(|f| f.c.id == i && !f.c.dead && f.c.active).map(|f| Mark { who: w, pos: f.c.pos, vel: f.vel, r: f.c.r, height: f.c.height, boss: f.c.boss, weight: f.c.weight }),
            Who::Folk(i) => self.folk.iter().find(|f| f.c.id == i && !f.c.dead).map(|f| Mark { who: w, pos: f.c.pos, vel: f.vel, r: f.c.r, height: f.c.height, boss: false, weight: 1.0 }),
        }
    }
    pub fn creature(&mut self, w: Who) -> Option<&mut Creature> {
        match w {
            Who::Foe(i) => self.foes.iter_mut().find(|f| f.c.id == i).map(|f| &mut f.c),
            Who::Folk(i) => self.folk.iter_mut().find(|f| f.c.id == i).map(|f| &mut f.c),
            _ => None,
        }
    }
    pub fn pos_of(&self, w: Who) -> Option<Vec3> {
        match w {
            Who::Man(i) => self.men.iter().find(|f| f.id == i).map(|f| f.pos),
            Who::Foe(i) => self.foes.iter().find(|f| f.c.id == i).map(|f| f.c.pos),
            Who::Folk(i) => self.folk.iter().find(|f| f.c.id == i).map(|f| f.c.pos),
            Who::None => None,
        }
    }
    /// Is a monster fighting nearby?
    pub fn in_fight(&self, p: Vec3, r: f32) -> bool {
        self.foes.iter().any(|a| !a.c.dead && a.c.active && a.fighting() && (a.c.pos - p).flat() < r + a.c.r)
    }
    /// Is a fighter on the side of another?
    fn friends(&self, f: &Fighter, a: &Fighter) -> bool {
        if f.owner == a.id && f.helper.is_some() || a.owner == f.id && a.helper.is_some() {
            return true;
        }
        if f.id == 0 && self.quarrel(a.who()) || a.id == 0 && self.quarrel(f.who()) {
            return false;
        }
        a.rogue == Who::None && f.rogue == Who::None
    }
    /// Walk each collection once. Aim and projectiles need positions as well
    /// as IDs, so avoid searching the whole population again for each ID.
    pub fn candidates(&self, id: u32) -> impl Iterator<Item=(Mark,bool)> + '_ {
        let f = self.m(id);
        let normal = f.rogue == Who::None;
        let fair = normal && id == 0 && self.s.on("pvp");
        let quiet = fair && !self.in_fight(f.pos,17.);
        let monsters = self.foes.iter().filter(move |a| normal && !a.c.dead && a.c.active)
            .map(|a| (Mark { who:a.who(), pos:a.c.pos, vel:a.vel, r:a.c.r,
                height:a.c.height, boss:a.c.boss, weight:a.c.weight }, !a.harmless()));
        let folk = self.folk.iter().filter_map(move |a| {
            if !normal || a.c.dead || !a.c.active { return None; }
            let angry = a.angry_at(f.who());
            if !angry && !(fair && (f.target == a.who() || quiet)) { return None; }
            Some((Mark { who:a.who(), pos:a.c.pos, vel:a.vel, r:a.c.r,
                height:a.c.height, boss:false, weight:1. }, angry))
        });
        let men = self.men.iter().filter_map(move |a| {
            if !a.alive || a.id == id { return None; }
            let hostile = !normal || !self.friends(f,a);
            let valid = match f.rogue {
                Who::None => hostile || fair && a.helper.is_none() &&
                    a.peer.is_none() && (f.target == a.who() || a.rival.is_some() && quiet),
                Who::Man(t) => a.id == t || a.helper.is_some() && a.owner == t ||
                    a.rogue == Who::None && a.rival.is_none() && t == 0 && self.bout.is_none(),
                _ => false,
            };
            valid.then_some((Mark { who:a.who(), pos:a.pos, vel:a.vel, r:a.r,
                height:a.height, boss:false, weight:1. },hostile))
        });
        monsters.chain(folk).chain(men)
    }
    pub fn prey(&self, id: u32) -> Vec<Who> {
        self.candidates(id).map(|(m,_)| m.who).collect()
    }
    /// Those who are hostile: monsters, and folk who are already after this one.
    pub fn foes_of(&self, id: u32) -> Vec<Who> {
        let f = self.m(id);
        if f.rogue != Who::None {
            return self.prey(id);
        }
        let mut l: Vec<Who> = self.foes.iter().filter(|a| !a.c.dead && a.c.active && !a.harmless()).map(|a| a.who()).collect();
        l.extend(self.folk.iter().filter(|a| !a.c.dead && a.c.active && a.angry_at(f.who())).map(|a| a.who()));
        l.extend(self.men.iter().filter(|a| a.id != id && a.alive && !self.friends(f, a)).map(|a| a.who()));
        l
    }
    /// Hostile ones as marks, the nearest first.
    pub fn round(&self, id: u32, p: Vec3, r: f32) -> Vec<Mark> {
        let mut l: Vec<Mark> = self.candidates(id).filter_map(|(m,hostile)| (hostile && (m.pos-p).flat() < r).then_some(m)).collect();
        l.sort_by(|a, b| (a.pos - p).flat().total_cmp(&(b.pos - p).flat()));
        l
    }

    // ---------- blows ----------
    fn amount(&mut self, id: u32, base: f32) -> (f32, bool) {
        let power = self.power_of(id);
        let me = id == 0;
        let (crit, more) = if me { (self.s.crit(), self.s.crit_power()) } else { (0.0, 0.0) };
        let f = self.m(id);
        let k = |b: &str, v: f32| if f.buff(b) { v } else { 1.0 };
        let n = base * f.m * power * k("might", 1.3) * k("wolf", 1.15) * k("dragon", 1.25);
        let chance = 0.08 + f.crit_next as u8 as f32 + if f.buff("crit") { 0.25 } else { 0.0 } + crit;
        let crit = self.rng.f() < chance;
        ((n * self.rng.range(0.93, 1.07) * if crit { 1.8 + more } else { 1.0 }).round(), crit)
    }
    /// A fighter's blow against someone. Gives how much it did, if it did anything.
    pub fn strike(&mut self, id: u32, w: Who, base: f32, o: Hit) -> Option<f32> {
        let mut o = o;
        let mut base = base;
        let edge = if o.dot { None } else { ["kindled", "rimed", "charged"].into_iter().find(|k| self.m(id).buff(k)) };
        if let Some(e) = edge {
            base *= 1.15;
            if o.elem == Elem::None {
                o.elem = match e {
                    "kindled" => Elem::Fire,
                    "rimed" => Elem::Ice,
                    _ => Elem::Shock,
                };
            }
        }
        // what the weapon itself is made of comes last
        let made = if id == 0 && !o.dot { self.s.manner('w') } else { lore::arms::manner('w', 0) };
        if o.elem == Elem::None { o.elem = made.elem; }
        let t = self.mark(w)?;
        if o.arrow && matches!(w, Who::Foe(i) if self.foe(i).is_some_and(|f| f.c.marked > 0.0)) {
            base *= 1.35;
        }
        let (n, crit) = self.amount(id, base);
        o.src = Who::Man(id);
        o.crit = crit;
        if o.dir.is_none() {
            let d = t.pos - self.m(id).pos;
            o.dir = Some(v3(d.x, 0., d.z).norm());
        }
        let dealt = self.take(w, n, o)?;
        let can_heal = self.can_heal(id);
        let f = self.mm(id);
        if made.drain > 0.0 && can_heal {
            f.life = (f.life + (dealt * made.drain).min(f.max * 0.025)).min(f.max);
        }
        f.crit_next = false;
        match f.cls.id {
            "swordsman" => {
                if !o.skill {
                    f.gain(9.0);
                }
                if can_heal && f.buff("haste") {
                    f.life = (f.life + f.max * 0.018).min(f.max);
                }
            }
            "knight" if !o.skill => f.gain(6.0),
            "hunter" => {
                if o.arrow {
                    f.gain(4.0);
                }
            }
            "alchemist" if o.flask => f.gain(3.0),
            "smith" if !o.skill => f.gain(12.0),
            _ => {}
        }
        if edge == Some("charged") && self.rng.f() < 0.4 {
            if let Some(b) = self.round(id, t.pos, 8.0).into_iter().find(|m| m.who != w) {
                self.fx.zap(t.mid(), b.mid(), 0xa8c8ff);
                self.snd("zap", Some(b.pos), 0.5);
                self.strike(id, b.who, base * 0.4, Hit { elem: Elem::Shock, dot: true, ..Default::default() });
            }
        }
        // practice makes skill: every hit counts, but dummies only teach the basics
        let f = self.m(id);
        if id == 0 && !f.using.is_empty() && !o.dot && f.practised != f.casts {
            let casts = f.casts;
            let class = f.cls.id;
            self.mm(0).practised = casts;
            self.s.why("practice");
            if class != "mage" {
                self.s.add(&format!("handling.{class}"), 1.);
                self.men[0].handling = self.s.handling(class);
            }
            let place = match w {
                Who::Man(_) => "spar",
                Who::Foe(i) => self.foe(i).map_or("wild", |f| f.school()),
                _ => "wild",
            };
            self.lesson(place, 1.0);
        }
        Some(dealt)
    }
    /// A hit is a lesson. What was hit decides how much it teaches.
    pub fn lesson(&mut self, place: &'static str, k: f32) {
        let (n, cap, c, top) = crate::save::school(place);
        let (using, cls) = (self.m(0).using, self.m(0).cls);
        let name = self.skill_name(using);
        let k = k / 30.0;
        self.s.why("practice");
        let l = self.s.practise(using, n * k, cap);
        let h = self.s.hone(cls.id, c * k, top);
        if h.is_some() {
            self.s.add("trained.str", 2.0);
            self.s.add("trained.agi", 2.0);
        }
        self.s.why("");
        if let Some(l) = l {
            self.snd("level", None, 0.6);
            self.tell(format!("{name}: practice level {l}"));
            let m = (1.0 + self.s.mastery(using).0 as f32 * 0.07) * self.s.gift(using);
            self.mm(0).m = m;
        }
        if let Some(h) = h {
            self.snd("level", None, 0.8);
            self.tell(format!("{} is now {h}. All your damage goes up.", cls.craft));
        }
        if l.is_none() && (place == "dummy" || place == "target") && self.s.mastery(using).0 >= cap && self.s.craft(cls.id).0 >= top {
            self.hint(place, if place == "dummy" { "The dummies have taught you all they know. Try the targets, or spar with someone." } else { "You have outgrown the targets. Spar with someone who hits back." });
        }
    }
    pub fn skill_name(&self, id: &str) -> &'static str {
        if let Some(t) = tome(id) {
            return t.skill.name;
        }
        let (c, k) = id.split_once('.').unwrap_or((id, ""));
        let c = class(c);
        if id=="hunter.knife" {return "Hunter knife";}
        if k == "lmb" { c.basic.name } else { c.dodge.name }
    }
    /// An arc in front of a fighter. `half` is half of how wide it opens.
    pub fn arc(&mut self, id: u32, reach: f32, half: f32, base: f32, o: Hit) -> usize {
        let (p, yaw) = (self.m(id).pos, self.m(id).yaw);
        let mut n = 0;
        for m in self.prey(id).into_iter().filter_map(|w| self.mark(w)).collect::<Vec<_>>() {
            let d = (m.pos - p).flat();
            if d > reach + m.r || m.pos.y - p.y > 2.6 || m.pos.y + m.height < p.y - 1.0 || d > m.r + 0.5 && turn(yaw, (m.pos - p).yaw()).abs() > half {
                continue;
            }
            n += self.strike(id, m.who, base, o).is_some() as usize;
        }
        if n > 0 {
            self.shake(if o.heavy { 0.3 } else { 0.1 });
            self.slowmo = self.slowmo.max(if o.heavy { 0.09 } else { 0.045 });
        }
        n
    }
    pub fn area(&mut self, id: u32, p: Vec3, r: f32, base: f32, o: Hit) -> usize {
        let mut n = 0;
        for m in self.prey(id).into_iter().filter_map(|w| self.mark(w)).collect::<Vec<_>>() {
            let q = m.pos - p;
            let d = q.flat();
            if d < r + m.r && q.y.abs() < 5.0 + m.height {
                let k = if o.falloff { 1.0 - 0.4 * d / (r + m.r) } else { 1.0 };
                self.strike(id, m.who, base * k, Hit { dir: Some(v3(q.x, 0., q.z).norm()), ..o });
                n += 1;
            }
        }
        n
    }
    pub fn taunt(&mut self, w: Who, by: Who, t: f32) {
        if let Some(c) = self.creature(w) {
            c.taunt = (by, t);
        }
    }
    pub fn stagger(&mut self, w: Who, t: f32) {
        match w {
            Who::Foe(i) => {
                let mut far = None;
                if let Some(f) = self.foes.iter_mut().find(|f| f.c.id == i) {
                    f.c.st.stun = f.c.st.stun.max(t * if f.c.boss { 0.4 } else { 1.0 });
                    f.interrupt();
                    far = f.ghost.is_some().then_some((f.key, f.group));
                }
                if let Some((key, group)) = far {
                    self.outbox.push(wire::Say::Stagger { key, group, secs: t });
                }
            }
            Who::Folk(i) => {
                if let Some(c) = self.creature(w) {
                    c.st.stun = c.st.stun.max(t);
                }
                if let Some(key) = self.folk.iter().find(|f| f.c.id == i && f.ghost.is_some()).map(|f| f.key()) {
                    self.outbox.push(wire::Say::Stagger { key, group: key, secs: t });
                }
            }
            Who::Man(i) => {
                let f = self.mm(i);
                if f.id == i {
                    f.stun = f.stun.max(t * 0.5);
                    f.action = None;
                }
            }
            Who::None => {}
        }
    }
    /// Damage reaches anyone. Gives how much it did.
    pub fn take(&mut self, w: Who, n: f32, o: Hit) -> Option<f32> {
        // what others do here is only for show: if it does any damage, that comes over the wire. But the fire of a
        // dragon burns everybody where they are
        if !self.wired && self.elsewhere(o.src) && match w {
            Who::Man(i) => !matches!(o.src, Who::Man(_)) && self.is_peer(w) || matches!(o.src, Who::Man(_)) && !(i == 0 && self.quarrel(o.src)),
            _ => !matches!((o.src, w), (Who::Foe(_), Who::Folk(_))),
        } {
            return None;
        }
        if let Who::Man(i) = w {
            return self.take_man(i, n, o);
        }
        if self.elsewhere(w) {
            return self.hit_ghost(w, n, o);
        }
        let mut n = n;
        // the ones who can fence meet some blows from the front
        let guard = self.guarded(w, &o);
        n *= guard;
        let committed = matches!(w, Who::Foe(id) if self.foes.iter().any(|f| f.c.id == id && f.atk.is_some()));
        let resist = guard < 1.0 || (committed && !o.heavy && o.stun < 0.4);
        // online, what companions do counts as the hero's part
        let mine = self.net.is_some() && matches!(o.src, Who::Man(i) if self.m(i).mate.is_some());
        let power = self.power_of(0);
        let time = self.time;
        let c = self.creature(w)?;
        if c.dead {
            return None;
        }
        if c.st.hare > 0.0 {
            n *= 2.5;
        }
        let mut shatter = false;
        if c.st.frozen > 0.0 && o.elem == Elem::Fire {
            n *= 2.0;
            c.st.frozen = 0.0;
            shatter = true;
        }
        if c.weak > 0.0 {
            n *= 1.25;
        }
        let n = (n * (1.0 - c.armor)).round().max(1.0);
        c.hp -= n;
        c.last_hit = time;
        if o.src == Who::Man(0) || mine {
            c.by_me += n;
        }
        let _ = power;
        let mut at = o.at.unwrap_or(c.pos + v3(0., (c.height * 0.55).min(3.4), 0.));
        if let (None, Some(d)) = (o.at, o.dir) {
            at -= d * (c.r.min(2.4) * 0.7);
        }
        match o.elem {
            Elem::Fire => c.st.burn = c.st.burn.max(3.0),
            Elem::Acid => c.st.acid = c.st.acid.max(3.0),
            Elem::Ice => c.st.slow = c.st.slow.max(3.0),
            Elem::Shock => c.st.shock = c.st.shock.max(0.5),
            Elem::None => {}
        }
        let mut stop = false;
        let (p, blood, voice, size, boss, weight) = (c.pos, c.blood, c.voice, c.size, c.boss, c.weight);
        if !o.dot {
            c.flash = 1.0;
            if let Some(d) = o.dir {
                c.push += d * (o.kb / weight * if resist { 0.16 } else { 2.2 });
            }
            if o.lift > 0.0 && !boss {
                c.vy = c.vy.max(o.lift);
            }
            let poise = if boss || resist { 0.0 } else { o.stun / weight.powf(0.7) };
            if poise > 0.05 {
                c.st.stun = c.st.stun.max(poise);
                stop = poise > 0.22;
            }
            if o.freeze > 0.0 {
                if boss {
                    c.st.slow = c.st.slow.max(o.freeze * 1.5);
                } else {
                    c.st.frozen = c.st.frozen.max(o.freeze / weight.powf(0.4));
                    stop = true;
                }
            }
            if o.root > 0.0 {
                c.st.root = c.st.root.max(if boss { o.root * 0.3 } else { o.root });
            }
        }
        if o.taunt {
            c.taunt = (o.src, 3.0);
        }
        let dead = c.hp <= 0.0;
        if shatter {
            self.popup(p, "SHATTER!", "gold");
            self.snd("glass", Some(p), 1.0);
            self.fx.chunk(p + v3(0., 1., 0.), hex(0xcfeaf0), 14, 5.0, 0.14, 1.0);
        }
        self.fx.pop(at + v3(0., 0.4, 0.), format!("{n}"), if o.crit { "crit" } else if o.dot { "dot" } else if o.heavy { "big" } else { "" });
        if !o.dot {
            let c = match o.elem {
                Elem::Ice => 0xcfeaf0,
                Elem::Fire => 0xffb066,
                Elem::Shock => 0xa8c8ff,
                _ if o.crit => 0xffd76a,
                _ => 0xfff2d0,
            };
            self.fx.hit(at, c, o.heavy || o.crit, o.dir, Some(blood));
            self.snd(if voice == "golem" { "stone" } else if voice == "slime" { "squish" } else if o.heavy { "hitHeavy" } else { "hit" }, Some(p), 1.0);
            if self.rng.f() < 0.55 || o.heavy {
                self.voice(voice, "hurt", p, size);
            }
        }
        if stop {
            if let Who::Foe(i) = w {
                if let Some(f) = self.foes.iter_mut().find(|f| f.c.id == i) {
                    f.interrupt();
                }
            }
        }
        self.wounded(w, n, &o);
        if dead {
            self.die(w, o);
        }
        Some(n)
    }
    /// The slow damage of fire and acid, and stars around a dazed head.
    pub fn smoulder(&mut self, w: Who, dt: f32) {
        let r = self.rng.f();
        let Some(c) = self.creature(w) else { return };
        let (p, h, wide, s, boss, max) = (c.pos, c.height, c.r, c.st, c.boss, c.max);
        if s.burn <= 0.0 && s.acid <= 0.0 && s.stun <= 0.0 {
            return;
        }
        let (ghost, power) = (self.elsewhere(w), self.power_of(0));
        for (on, colours, k) in [(s.burn > 0.0, &[0xfff0b0, 0xf2a03d, 0xd2553a], 0.05), (s.acid > 0.0, &[0xcfe48a, 0x9fc84f, 0x9fc84f], 0.05)] {
            if !on {
                continue;
            }
            let c = self.creature(w).unwrap();
            c.dot += dt;
            let due = c.dot > 0.6;
            if due {
                c.dot = 0.0;
            }
            if r < dt * 9.0 {
                self.fx.puff(p + v3(0., h * 0.5, 0.), colours, Cloud { n: 1, size: 0.22 + wide * 0.1, spread: wide * 0.6, rise: 2.0, ..Default::default() });
            }
            if due && !ghost {
                // what somebody else has set on fire is not the hero's doing
                let src = if self.net.is_some() && self.creature(w).is_none_or(|c| c.by_me <= 0.0) { Who::None } else { Who::Man(0) };
                self.take(w, (max * k * 0.3).min(7.0 * power), Hit { dot: true, src, ..Default::default() });
                if self.creature(w).is_none_or(|c| c.dead) {
                    return;
                }
            }
        }
        if s.stun > 0.0 && !boss && r < dt * 4.0 {
            self.fx.icon(p + v3(0., h + 0.2, 0.), Shape::Star, 0xf6dd8a, Icon { size: 0.35, spread: 0.35, life: 0.5, rise: 0.4, turn: 4.0, ..Default::default() });
        }
    }
    pub fn transmute(&mut self, id: u32, w: Who) {
        if let Who::Man(_) = w {
            let n = 70.0 * self.power_of(id);
            self.take(w, n, Hit { src: Who::Man(id), heavy: true, stun: 0.4, ..Default::default() });
            return;
        }
        let power = self.power_of(id);
        let Some(c) = self.creature(w) else { return };
        if c.dead {
            return;
        }
        let p = c.pos;
        if c.boss {
            c.weak = 10.0;
            self.take(w, 120.0 * power, Hit { src: Who::Man(id), heavy: true, ..Default::default() });
            return self.popup(p, "WEAKENED", "gold");
        }
        if c.hp > c.max * 0.6 {
            self.take(w, 55.0 * power, Hit { src: Who::Man(id), stun: 2.0, heavy: true, ..Default::default() });
            return;
        }
        c.st.hare = 6.0;
        self.fx.puff(p + v3(0., 0.8, 0.), &[0xe6c3ea, 0xffffff], Cloud { n: 18, size: 0.5, speed: 3.0, ..Default::default() });
        self.voice("hare", "alert", p, 1.0);
    }

    // ---------- shots ----------
    /// Is something flying towards a place, to arrive within a while?
    pub fn threat(&self, p: Vec3, r: f32, t: f32) -> bool {
        self.shots.iter().any(|s| {
            let d = p - s.pos;
            let v = s.vel.flat().max(1.0);
            let k = (d.x * s.vel.x + d.z * s.vel.z) / v;
            s.mine && k > 0.0 && k < v * t && (d.x * s.vel.z - d.z * s.vel.x).abs() / v < r + 0.6
        })
    }
    pub fn fly(&mut self, dt: f32) {
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|p| {
            p.t += dt;
            let mut gone = p.t > p.life;
            if let Some(m) = self.mark(p.homing) {
                let l = p.vel.len();
                let v = (m.mid() - p.pos).norm() * l;
                p.vel = p.vel.lerp(v, (dt * p.steer).min(1.0)).norm() * l;
            }
            p.vel.y -= p.g * dt;
            self.shot_flies(p);
            let n = ((p.vel.len() * dt / 0.18).ceil().max(1.0) as usize).min(32);
            let targets: Vec<Mark> = if let ShotKind::Mend(_) = p.kind {
                Vec::new()
            } else if p.mine {
                let Who::Man(i) = p.src else { return false };
                // A projectile cannot hit targets outside this frame's swept bounds.
                let reach = p.r + p.vel.len()*dt;
                self.candidates(i).map(|(m,_)| m).filter(|m| {
                    let delta = m.pos - p.pos;
                    delta.x.abs() <= reach+m.r && delta.z.abs() <= reach+m.r
                }).collect()
            } else {
                self.men.iter().filter(|f| f.alive).filter_map(|f| self.mark(f.who())).collect()
            };
            'fly: for _ in 0..n {
                if gone {
                    break;
                }
                p.pos += p.vel * (dt / n as f32);
                let g = self.w.solids.footing(p.pos);
                if p.pos.y < g + 0.05 || p.t > 0.06 && !p.ghost && self.w.solids.hits_solid(p.pos, p.r.clamp(0.1, 0.32)) {
                    p.pos.y = p.pos.y.max(g + 0.05);
                    self.shot_lands(p);
                    gone = true;
                    break;
                }
                for m in &targets {
                    if p.hit.contains(&m.who) || m.who == p.src || (m.pos - p.pos).flat() > m.r + p.r || p.pos.y < m.pos.y - p.r || p.pos.y > m.pos.y + m.height + p.r {
                        continue;
                    }
                    if !self.shot_hits(p, m) {
                        continue;
                    }
                    p.hit.push(m.who);
                    if !p.pierce {
                        gone = true;
                        break 'fly;
                    }
                }
            }
            if !p.trail.is_empty() {
                let s = p.size;
                self.fx.streak(p.pos, p.trail, if p.prop == Prop::Orb { s.max(0.1) } else { 0.1 });
            }
            if gone {
                self.shot_ends(p);
                if p.stick && p.t <= p.life {
                    self.fx.things.push(Thing { prop: p.prop, p: p.pos, q: Quat::between(v3(0., 0., 1.), p.vel.norm()), s: Vec3::ONE * p.size, c: hex(p.colour), glow: 0.0, t: 0.0, life: 5.0, motion: Motion::Still });
                }
            }
            !gone
        });
        shots.append(&mut self.shots);
        self.shots = shots;
        let mut zones = std::mem::take(&mut self.zones);
        zones.retain_mut(|z| {
            z.t += dt;
            z.tick -= dt;
            if z.tied {
                z.pos = self.pos_of(Who::Man(z.owner)).unwrap_or(z.pos);
            }
            if z.tick <= 0.0 {
                z.tick += z.every;
                self.zone_ticks(z);
            }
            self.zone_goes(z, dt);
            if z.t > z.life || z.gone {
                self.zone_ends(z);
                self.fx.kill(z.mark);
                return false;
            }
            true
        });
        zones.append(&mut self.zones);
        self.zones = zones;
        let t = self.time;
        self.hazards.retain(|h| h.2 > t);
    }
    pub fn zone(&mut self, mut z: Zone) {
        // the first tick comes at once for zones that beat, never for those that only wait to end
        z.tick = z.every;
        self.zones.push(z);
    }
}
