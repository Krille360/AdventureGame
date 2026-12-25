//! Dragons, rank S to SSS. They sleep on their peaks and never leave the mountain. They fight with their heads:
//! they foresee where you run, change their minds when an attack does not bite, and punish whoever drinks.

use super::combat::*;
use super::fighter::*;
use super::foes::*;
use super::fx::*;
use super::kinds::*;
use super::words::*;
use super::*;
use crate::actors::clips::*;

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
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    Sleep,
    Wake,
    Parley,
    Retreat,
    Fight,
}
/// Everything a dragon can begin, by number for those who hear of it from afar.
pub const MOVES: [&str; 13] = ["bite", "claws", "tail", "gust", "stomp", "breath", "slam", "grab", "taunt", "pounce", "barrage", "storm", "ascend"];
#[derive(Clone)]
struct Move {
    name: &'static str,
    on: Who,
    t: f32,
    n: u32,
    hits: u32,
    feint: f32,
    seen: Vec<u32>,
    side: f32,
    from: Vec3,
    to: Vec3,
    aim: Option<f32>,
    tick: f32,
    held: Option<u32>,
    passes: u32,
    p: u32,
    s: f32,
    ang: f32,
    line: Option<(Vec3, f32, f32)>,
    done: Vec<u32>,
    d: f32,
    dive: bool,
    h0: f32,
}
/// Aurelion has come down to burn a village.
#[derive(Clone)]
struct Raid {
    t: f32,
    next: f32,
    hp: f32,
}
pub struct Drakon {
    pub i: usize,
    pub way: Way,
    peak: Vec3,
    roam: f32,
    alt: f32,
    pub phase: u32,
    pub poise: f32,
    down: f32,
    mem: HashMap<&'static str, f32>,
    threat: HashMap<Who, f32>,
    pub wait: f32,
    cool: f32,
    last: [&'static str; 2],
    act: Option<Move>,
    t: f32,
    flown: f32,
    sore: f32,
    lone: f32,
    snore: f32,
    nap: Option<(f32, bool, bool)>,
    roared: bool,
    growled: bool,
    bored: f32,
    talk: f32,
    pub sparring: bool,
    spar_hp: f32,
    remark: f32,
    mutter: f32,
    shake: f32,
    twist: (f32, f32),
    cry: f32,
    dodged: f32,
    defiant: bool,
    moving: f32,
    step: f32,
    flap: f32,
    raid: Option<Raid>,
    leaving: Option<f32>,
    fell: bool,
    /// How it holds itself just now, and when the hero last struck one that somebody else moves.
    pub shown: Drake,
    pub offended: f32,
}
impl Drakon {
    pub fn down(&self) -> f32 {
        self.down.max(0.0)
    }
    pub fn raiding(&self) -> bool {
        self.raid.is_some()
    }
    pub fn peak_at(&self) -> [f32; 3] {
        [self.peak.x, self.peak.y, self.peak.z]
    }
    pub fn aloft(&mut self, alt: f32) {
        self.alt = alt;
    }
    /// How another program says that it is doing.
    pub fn heard(&mut self, way: Way, phase: u32, down: f32, spar: bool, raid: bool, peak: [f32; 3]) {
        if way != self.way {
            (self.t, self.roared) = (0.0, false);
        }
        if way != Way::Fight || down > 0.0 {
            self.act = None;
        }
        (self.way, self.phase, self.down, self.sparring) = (way, phase, down, spar);
        let h = &PEAKS[self.i];
        self.roam = if raid { 34.0 } else { h.flat as f32 + 12.0 };
        if peak.iter().all(|v| v.is_finite()) {
            self.peak = v3(peak[0], peak[1], peak[2]);
        }
        match (&self.raid, raid) {
            (None, true) => self.raid = Some(Raid { t: 60.0, next: 3.0, hp: 0.0 }),
            (Some(_), false) => self.raid = None,
            _ => {}
        }
    }
    pub fn angry(&self) -> bool {
        matches!(self.way, Way::Fight | Way::Wake) && self.leaving.is_none()
    }
    pub fn guarded(&self, _: &Creature) -> f32 {
        if self.sparring { 0.5 } else if self.way == Way::Sleep { 1.0 } else if self.defiant { 0.12 } else if self.down > 0.0 { 2.4 } else { 1.0 }
    }
    fn quick(&self) -> f32 {
        1.0 + (self.phase - 1) as f32 * 0.14
    }
    pub fn at_peace(&self) -> bool {
        self.way == Way::Parley
    }
    pub fn says(&mut self, t: f32) {
        self.talk = t;
        self.bored = 0.0;
    }
}
fn at(m: &mut Move, k: u32, t: f32) -> bool {
    if m.t >= t && !m.seen.contains(&k) {
        m.seen.push(k);
        return true;
    }
    false
}
fn fold() -> Drake {
    Drake { fold: 1.0, rate: 7.0, ..Default::default() }
}

impl Play {
    /// What a dragon thinks of this very hero, -100 to 100.
    pub fn standing(&self, i: usize) -> f32 {
        let k = &SOULS[i];
        let people = self.s.word("people");
        let who = format!("{}{}{:?}", self.s.name, people, self.s.look.iris);
        let h = who.chars().fold(17 + i as u64 * 1013, |a, c| (a * 31 + c as u64) % 99991) as u32;
        let mut r = Rng::new(h.max(1));
        r.f();
        let roll = (r.f() - 0.5) * 2.0 * k.spread;
        let slain = |j: usize| self.s.f(&format!("slain.{j}"));
        let dead = (0..8).filter(|j| *j != i && *j != 3 && slain(*j) > 0.0).count() as f32;
        let like = |n: &str| k.likes.iter().find(|l| l.0 == n).map_or(0.0, |l| l.1);
        let v = k.base + roll + like(if people.is_empty() { "human" } else { people }) + like(self.men[0].cls.id) - dead * 22.0 - if slain(i) > 0.0 && i != 3 { 60.0 } else { 0.0 } + if i == 3 && self.s.f("quest") >= 4.0 { 75.0 } else { 0.0 } + self.s.f(&format!("wyrm.{i}.r"));
        v.clamp(-100.0, 100.0)
    }
    /// 0 hostile, 1 wary, 2 a friend.
    pub fn attitude(&self, i: usize) -> usize {
        let r = self.standing(i);
        if r < -24.0 { 0 } else if r < 28.0 { 1 } else { 2 }
    }
    pub fn please(&mut self, i: usize, d: f32) {
        let k = format!("wyrm.{i}.r");
        let v = (self.s.f(&k) + d).clamp(-100.0, 100.0);
        self.s.set(&k, v as f64);
    }
    pub fn awaken(&mut self) {
        for (i, k) in WYRMS.iter().enumerate() {
            let h = &PEAKS[i];
            let p = v3(h.x as f32, self.height(h.x as f32, h.z as f32), h.z as f32);
            let id = self.fresh();
            let mut c = Creature::new(id, k.name, p, k.max);
            (c.r, c.armor, c.weight, c.boss, c.voice) = (3.7 * k.scale.max(0.85), 0.4, 30.0, true, "dragon");
            (c.xp, c.gold, c.blood, c.height) = ((k.max / 9.0).round() as u32, (k.max / 3.0).round() as u32, hex(k.fx[2]), 7.0);
            c.yields = vec![("dragon", 2, 3), ("scale", 3, 5)];
            c.yaw = i as f32 * 1.7;
            let dead = self.s.on(&format!("dead.{i}")) && (i != 3 || self.s.get("age") - self.s.get("dead.3") < 1200.0);
            c.dead = dead;
            let d = Drakon { i, way: Way::Sleep, peak: p, roam: h.flat as f32 + 12.0, alt: 0.0, phase: 1, poise: 100.0, down: 0.0, mem: HashMap::new(), threat: HashMap::new(), wait: 0.0, cool: 0.0, last: ["", ""], act: None, t: 0.0, flown: -99.0, sore: -9.0, lone: 0.0, snore: 0.0, nap: None, roared: false, growled: false, bored: 0.0, talk: 0.0, sparring: false, spar_hp: 0.0, remark: 20.0, mutter: 3.0, shake: 0.0, twist: (0.0, 1.0), cry: -9.0, dodged: 0.0, defiant: false, moving: 0.0, step: 0.0, flap: 0.0, raid: None, leaving: None, fell: false, shown: fold(), offended: -99.0 };
            let mut f = Foe::bare(c, Sort::Dragon(Box::new(d)));
            f.form = Form::Puppet(Box::new(Puppet::new(self.a.models.get("dragon"), i, k.scale, 0.1 * i as f32)));
            f.scale = k.scale;
            self.foes.push(f);
        }
    }
    fn d(&mut self, i: usize) -> &mut Drakon {
        match &mut self.foes[i].sort {
            Sort::Dragon(d) => d,
            _ => unreachable!(),
        }
    }
    pub fn drake_of(&mut self, k: usize) -> Option<(usize, &mut Foe)> {
        self.foes.iter_mut().enumerate().find(|f| matches!(&f.1.sort, Sort::Dragon(d) if d.i == k))
    }
    fn roar(&mut self, i: usize, what: &'static str) {
        let p = self.foes[i].c.pos;
        self.voice("dragon", what, p, 1.0);
    }
    pub fn break_pact(&mut self) {
        if self.s.on("pact") {
            self.s.set("pact", 0.0);
            self.s.set("oathbroken", 1.0);
            self.raid_t = 200.0;
            self.snd("horn", None, 1.4);
            self.notice("The pact is broken", &["Four hundred years ago the first king and Aurelion swore to leave each other in peace.".into(), "She will not wait on her mountain any more. No village is safe until she is dead, or until the crown pays for what you did.".into()]);
        }
    }
    pub fn mend_pact(&mut self) {
        self.s.set("pact", 1.0);
        self.s.set("oathbroken", 0.0);
        self.call_off();
        self.please(4, 70.0);
        self.notice("The pact is renewed", &["A white flag flies from the castle. Far above, something golden turns back towards the mountain.".into()]);
    }
    /// Whatever Aurelion is doing among the houses, she stops doing it.
    pub fn call_off(&mut self) {
        if let Some((i, _)) = self.drake_of(4).filter(|f| f.1.ghost.is_none() && !f.1.c.dead) {
            self.go_home(i);
        }
    }
    /// Another one has taken the peak, or the old one is well again.
    pub fn dragon_again(&mut self, i: usize) {
        let c = &mut self.foes[i].c;
        (c.dead, c.carved, c.dead_t, c.corpse, c.by_me) = (false, false, 0.0, 0.0, 0.0);
        let d = self.d(i);
        (d.fell, d.leaving) = (false, None);
        self.go_home(i);
    }
    fn go_home(&mut self, i: usize) {
        let k = self.d(i).i;
        let h = &PEAKS[k];
        let p = v3(h.x as f32, self.height(h.x as f32, h.z as f32), h.z as f32);
        let d = self.d(i);
        (d.peak, d.roam, d.raid) = (p, h.flat as f32 + 12.0, None);
        self.dragon_reset(i);
    }
    fn dragon_reset(&mut self, i: usize) {
        let d = self.d(i);
        (d.sparring, d.way, d.act, d.phase, d.poise, d.alt, d.lone, d.down) = (false, Way::Sleep, None, 1, 100.0, 0.0, 0.0, 0.0);
        d.threat.clear();
        d.mem.clear();
        let p = d.peak;
        let f = &mut self.foes[i];
        f.c.hp = f.c.max;
        f.c.st = States::default();
        f.c.pos = p;
    }
    pub fn dragon_hurt(&mut self, i: usize, n: f32, o: &Hit) {
        let time = self.time;
        let now = self.time;
        let (max, p) = (self.foes[i].c.max, self.foes[i].c.pos);
        let r = self.rng.f();
        {
            let c = &mut self.foes[i].c;
            (c.st.stun, c.st.frozen, c.st.root, c.st.hare) = (0.0, 0.0, 0.0, 0.0);
            c.st.slow *= 0.5;
            c.vy = 0.0;
            c.push = Vec3::ZERO;
        }
        let d = self.d(i);
        if o.src != Who::None {
            *d.threat.entry(o.src).or_insert(0.0) += n;
        }
        d.sore = now;
        if d.way == Way::Sleep {
            let mine = self.net.is_none() || matches!(o.src, Who::Man(m) if m == 0 || self.m(m).mate.is_some());
            self.wake(i, true, mine);
        }
        if self.d(i).way == Way::Parley {
            self.betrayed(i, o.src == Who::Man(0));
        }
        let d = self.d(i);
        if d.down > 0.0 || o.dot {
            return;
        }
        d.poise -= if o.heavy { 3.4 } else { 0.8 } * if o.stun > 1.0 { 1.5 } else { 1.0 };
        if n > max * 0.012 && time - d.cry > 2.2 {
            d.cry = time;
            d.shake = 0.7;
            if o.dir.is_some() {
                d.twist = (0.4, if r < 0.5 { 1.0 } else { -1.0 });
            }
            self.roar(i, "shriek");
        }
        let d = self.d(i);
        if d.poise <= 0.0 && d.alt < 2.0 {
            d.poise = 100.0 + d.phase as f32 * 25.0;
            d.act = None;
            d.down = 5.5;
            self.roar(i, "hurt");
            self.tell("The dragon is down. Hit it with everything!");
            self.shake(0.6);
            self.shock(p, 10.0, 0xfff0cf, 0.5);
        }
    }
    /// Whoever attacks in the middle of a talk has made an enemy.
    pub fn betrayed(&mut self, i: usize, mine: bool) {
        let k = self.d(i).i;
        if mine {
            self.please(k, -45.0);
            if k == 4 {
                self.break_pact();
            }
        }
        let d = self.d(i);
        (d.sparring, d.way, d.wait) = (false, Way::Fight, 0.5);
        self.roar(i, "alert");
        self.shake(0.6);
        self.proclaim(WYRMS[k].name, SOULS[k].angry);
    }
    /// A friendly trial: a fifth of its strength, and nobody dies.
    pub fn spar(&mut self, i: usize) {
        let hp = self.foes[i].c.hp;
        let d = self.d(i);
        (d.sparring, d.spar_hp, d.way, d.wait) = (true, hp, Way::Fight, 1.4);
        let k = d.i;
        self.roar(i, "alert");
        self.shout(WYRMS[k].name, "“Show me. I will hold back. Mostly.”");
    }
    fn end_spar(&mut self, i: usize, won: bool) {
        let d = self.d(i);
        (d.sparring, d.act, d.alt, d.phase, d.way, d.t, d.bored) = (false, None, 0.0, 1, Way::Parley, 0.0, 0.0);
        let (k, hp) = (d.i, d.spar_hp);
        self.foes[i].c.hp = hp;
        self.foes[i].c.st = States::default();
        let p = &mut self.men[0];
        p.life = p.life.max((p.max * 0.4).round());
        (p.burn, p.sick, p.slow) = (0.0, 0.0, 0.0);
        if won {
            self.please(k, 10.0);
            self.earn(1800);
            self.tell("You held your own against a dragon. +1800 XP");
            self.snd("quest", None, 1.0);
        }
        self.shout(WYRMS[k].name, if won { "“ENOUGH! Hah. You are not as small as you look.”" } else { "“Down you go. Again tomorrow, if your bones agree.”" });
    }
    /// Somebody said it to its face.
    pub fn provoke(&mut self, w: usize) {
        let Some(i) = self.foes.iter().position(|f| matches!(&f.sort, Sort::Dragon(d) if d.i == w) && !f.c.dead) else { return };
        let d = self.d(i);
        (d.way, d.t, d.wait) = (Way::Fight, 0.0, 1.6);
        self.roar(i, "alert");
        self.shake = 0.6;
    }
    fn wake(&mut self, i: usize, hit: bool, mine: bool) {
        let k = self.d(i).i;
        if self.d(i).way != Way::Sleep || self.foes[i].c.dead {
            return;
        }
        if !hit && self.attitude(k) != 0 {
            // wakes in peace: it sits up and waits for what you have to say
            let d = self.d(i);
            (d.way, d.t, d.bored) = (Way::Parley, 0.0, 0.0);
            self.s.add(&format!("wyrm.{k}.met"), 1.0);
            self.roar(i, "yawn");
            let t = if self.attitude(k) == 2 { SOULS[k].warm[0] } else { self.pick(SOULS[k].calm) };
            return self.proclaim(WYRMS[k].name, t);
        }
        if hit && mine {
            self.please(k, -35.0);
        }
        let d = self.d(i);
        (d.way, d.t) = (Way::Wake, 0.0);
        self.proclaim(WYRMS[k].name, SOULS[k].woken);
        if k == 4 && hit && mine {
            self.break_pact();
        }
    }
    fn mouth(&self, i: usize) -> Vec3 {
        match &self.foes[i].form {
            Form::Puppet(p) => p.point("jaw", v3(0., 0.1, 1.1)),
            _ => self.foes[i].c.pos,
        }
    }
    fn wyrm_target(&mut self, i: usize) -> Option<Mark> {
        let f = &self.foes[i];
        if let (Some(m), true) = (self.mark(f.c.taunt.0), self.rng.f() < 0.85) {
            return Some(m);
        }
        let Sort::Dragon(d) = &f.sort else { return None };
        let mut best = (-1e9, Who::None);
        for m in self.men.iter().filter(|m| m.alive && m.hidden <= 0.0) {
            let w = m.who();
            let v = d.threat.get(&w).copied().unwrap_or(0.0) / f.c.max * 60.0 - (m.pos - f.c.pos).flat() * 0.5 + if m.life < m.max * 0.35 { 6.0 } else { 0.0 } + if m.playing(&EAT) { 14.0 } else { 0.0 } + if f.focus == w { 3.0 } else { 0.0 };
            if v > best.0 {
                best = (v, w);
            }
        }
        self.foes[i].focus = best.1;
        self.mark(best.1)
    }
    /// Where the prey is in a while, within its ground.
    fn predict(&mut self, i: usize, m: Mark, t: f32) -> Vec3 {
        let d = self.d(i);
        let (c, r) = (d.peak, d.roam + 6.0);
        let mut p = m.pos + v3(m.vel.x, 0., m.vel.z) * t;
        let q = p - c;
        if q.flat() > r {
            p = c + v3(q.x, 0., q.z) * (r / q.flat());
        }
        self.ground(p)
    }
    fn in_reach(&mut self, i: usize, p: Vec3) -> bool {
        let safe = self.safe(p);
        let d = self.d(i);
        (p - d.peak).flat() < d.roam + 9.0 && (d.raid.is_some() || !safe)
    }
    pub fn dragon(&mut self, i: usize, dt: f32) {
        let hero = self.men[0].pos;
        let far = (self.foes[i].c.pos - hero).flat();
        if self.foes[i].c.dead {
            return self.dragon_corpse(i, dt, far);
        }
        if self.foes[i].ghost.is_some() {
            return self.haunt_dragon(i, dt);
        }
        let raid = self.d(i).raid.is_some();
        if self.eyes(self.foes[i].c.pos) > if raid { 420.0 } else { 190.0 } {
            if self.foes[i].c.active {
                self.foes[i].c.active = false;
                self.dragon_reset(i);
            }
            return;
        }
        self.foes[i].c.active = true;
        let w = self.foes[i].who();
        self.smoulder(w, dt);
        if self.foes[i].c.dead {
            return;
        }
        self.foes[i].c.status(dt);
        let time = self.time;
        let k = self.d(i).i;
        let kind = &WYRMS[k];
        let d = self.d(i);
        d.threat.values_mut().for_each(|v| *v *= (-dt * 0.05).exp());
        d.wait -= dt;
        d.cool -= dt;
        d.down -= dt;
        d.t += dt;
        let mut a = fold();
        let mut speed = 0.0;
        let m = self.wyrm_target(i);
        let near = m.is_some_and(|m| self.in_reach(i, m.pos));
        let any = self.men.iter().filter(|m| m.alive).map(|m| m.pos).collect::<Vec<_>>().into_iter().any(|p| self.in_reach(i, p));
        let r = [self.rng.f(), self.rng.f(), self.rng.f()];
        let p = self.foes[i].c.pos;
        let d = self.d(i);
        d.defiant = !matches!(d.way, Way::Sleep | Way::Parley) && !any;
        match d.way {
            Way::Sleep => {
                a.sleep = 1.0;
                d.snore -= dt;
                let snore = d.snore < 0.0;
                if snore {
                    d.snore = 3.6;
                }
                if far > 34.0 && d.nap.is_none() && r[0] < dt * 0.03 {
                    d.nap = Some((0.0, r[1] < 0.5, false));
                }
                let mut yawn = false;
                if let Some((t, y, said)) = &mut d.nap {
                    *t += dt;
                    a.sleep = if *t < 4.0 { 0.25 } else { 1.0 };
                    if *t > 0.8 && *t < 3.6 {
                        *(if *y { &mut a.yawn } else { &mut a.scratch }) = 1.0;
                    }
                    if *y && *t > 1.0 && !*said {
                        *said = true;
                        yawn = true;
                    }
                    if *t > 5.0 {
                        d.nap = None;
                    }
                }
                if snore {
                    self.roar(i, "snore");
                }
                if yawn {
                    self.roar(i, "yawn");
                }
                if r[2] < dt * 0.5 {
                    let q = self.mouth(i);
                    self.fx.puff(q, &[kind.fx[1]], Cloud { n: 2, size: 0.3, rise: 1.2, speed: 0.4, life: 1.2, ..Default::default() });
                }
                if far < 24.0 && self.men[0].alive && self.men[0].hidden <= 0.0 {
                    self.wake(i, false, true);
                }
            }
            Way::Wake => {
                let t = d.t;
                a.rear = if t > 0.8 { 0.75 } else { 0.0 };
                a.jaw = if t > 0.9 { 1.0 } else { 0.0 };
                a.fold = if t > 0.7 { 0.0 } else { 1.0 };
                a.rate = 4.0;
                a.throat = if t > 0.5 { 1.0 } else { 0.0 };
                a.stretch = if t > 1.4 { 0.6 } else { 0.0 };
                if !d.growled {
                    d.growled = true;
                    self.roar(i, "growl");
                }
                if t > 0.9 && !self.d(i).roared {
                    self.d(i).roared = true;
                    self.awakens(i, p);
                }
                if t > 2.9 {
                    let d = self.d(i);
                    (d.way, d.wait, d.roared, d.growled) = (Way::Fight, 0.3, false, false);
                }
            }
            Way::Parley => {
                // sits up, follows you with its eyes and waits
                d.alt = 0.0;
                d.bored += dt;
                a.rear = 0.16 + (time * 0.7).sin() * 0.03;
                a.rate = 3.0;
                d.talk -= dt;
                a.jaw = if d.talk > 0.0 { 0.25 + 0.25 * (time * 11.0).sin() } else { 0.0 };
                let bored = d.bored > 150.0;
                a.look = self.gaze(i, hero);
                let f = &mut self.foes[i];
                f.c.yaw += turn(f.c.yaw, (hero - p).yaw()) * (1.0 - (-0.7 * dt).exp());
                if self.attitude(k) == 0 {
                    self.betrayed(i, false);
                } else if far > 48.0 || bored {
                    let d = self.d(i);
                    (d.way, d.act) = (Way::Sleep, None);
                    if far < 60.0 {
                        self.proclaim(kind.name, "“If that was all, I shall go back to not moving.”");
                    }
                }
                if r[0] < dt * 0.35 {
                    let q = self.mouth(i);
                    self.fx.puff(q, &[kind.fx[1]], Cloud { n: 1, size: 0.22, rise: 0.9, speed: 0.3, life: 1.0, ..Default::default() });
                }
            }
            Way::Retreat => {
                // nobody left on the mountain: home, lick the wounds, sleep again
                let c = d.peak;
                d.alt = (d.alt - dt * 7.0).max(0.0);
                let t = d.t;
                let f = &mut self.foes[i];
                f.c.hp = (f.c.hp + f.c.max * 0.035 * dt).min(f.c.max);
                if (c - p).flat() > 2.0 {
                    f.c.yaw += turn(f.c.yaw, (c - p).yaw()) * (1.0 - (-2.0 * dt).exp());
                    let v = Vec3::heading(f.c.yaw) * 5.0;
                    speed = 5.0;
                    self.w.solids.walk(&mut self.foes[i].c.pos, v.x * dt, v.z * dt, 1.2);
                } else if t > 9.0 && f.c.hp > f.c.max * 0.97 {
                    self.dragon_reset(i);
                }
                if near && self.attitude(k) == 0 {
                    let d = self.d(i);
                    (d.way, d.wait) = (Way::Fight, 0.4);
                }
            }
            Way::Fight if d.down > 0.0 => {
                a.dead = 0.85;
                a.fold = 0.55;
                a.rate = 5.0;
                a.shake = if d.down < 1.0 { 1.0 } else { 0.0 };
                d.alt = (d.alt - dt * 16.0).max(0.0);
            }
            Way::Fight if d.act.is_some() => speed = self.strike_out(i, dt, &mut a),
            Way::Fight if !near => {
                let hot = d.cool <= 0.0;
                let sore = time - d.sore < 2.0;
                if sore && m.is_some_and(|m| hot && (m.pos - p).flat() < 70.0) {
                    let who = m.unwrap().who;
                    self.start(i, "barrage", who);
                    self.d(i).cool = 5.0;
                } else {
                    d.lone += dt;
                    if d.lone > 3.5 {
                        (d.way, d.t, d.lone) = (Way::Retreat, 0.0, 0.0);
                    }
                    if let Some(m) = m {
                        a.look = self.gaze(i, m.pos);
                    }
                }
            }
            Way::Fight => {
                d.lone = 0.0;
                speed = self.ponder(i, dt, m.unwrap(), &mut a);
            }
        }
        if self.d(i).sparring {
            let (hp, max) = (self.foes[i].c.hp, self.foes[i].c.max);
            let won = hp < self.d(i).spar_hp - max * 0.05;
            let f = &mut self.men[0];
            let lost = !f.alive || f.life < f.max * 0.22;
            if !f.alive {
                // nobody dies of a trial
                f.alive = true;
                f.stop();
                f.life = f.max * 0.2;
                self.fallen = 0.0;
            }
            if won {
                self.end_spar(i, true);
            } else if lost || far > 60.0 {
                self.end_spar(i, false);
            }
        }
        let f = &self.foes[i];
        let low = f.c.hp < f.c.max * if self.d_ref(i).phase == 1 { 0.68 } else { 0.34 };
        let d = self.d(i);
        if d.way == Way::Fight && !d.sparring {
            d.remark -= dt;
            if d.remark < 0.0 {
                d.remark = 26.0 + r[0] * 18.0;
                let t = self.observe();
                self.shout(kind.name, t);
            }
            let d = self.d(i);
            if d.phase < 3 && low && d.down <= 0.0 {
                d.phase += 1;
                let two = d.phase == 2;
                self.start(i, "ascend", m.map_or(Who::Man(0), |m| m.who));
                self.proclaim(kind.name, if two { "“Enough playing.”" } else { "“THEN BURN WITH MY MOUNTAIN!”" });
            }
        }
        let g = self.height(self.foes[i].c.pos.x, self.foes[i].c.pos.z);
        let d = self.d(i);
        let alt = d.alt;
        d.moving = damp(d.moving, speed, 5.0, dt);
        if alt > 1.5 {
            a.fly = 1.0;
            a.fold = if a.dive > 0.0 { 0.3 } else { 0.0 };
            if a.flap == 0.0 && a.dive == 0.0 {
                a.flap = 1.0;
            }
        }
        d.twist.0 -= dt;
        if d.twist.0 > 0.0 {
            a.twist = 0.16 * d.twist.1;
        }
        a.speed = d.moving;
        d.shown = a;
        let f = &mut self.foes[i];
        f.c.air = alt;
        f.c.pos.y = g + alt;
        f.vel = Vec3::heading(f.c.yaw) * speed;
        let (pos, yaw) = (f.c.pos, f.c.yaw);
        if let Form::Puppet(p) = &mut f.form {
            p.dragon(dt, time, Mat4::trs(pos, Quat::axis(Vec3::Y, yaw), Vec3::ONE), a);
        }
        self.dragon_steps(i, dt, speed, alt, far);
    }
    /// Its feet on the ground, and its wings in the air.
    pub fn dragon_steps(&mut self, i: usize, dt: f32, speed: f32, alt: f32, far: f32) {
        let pos = self.foes[i].c.pos;
        let d = self.d(i);
        let (mut stomp, mut beat) = (false, false);
        if speed > 2.0 && alt < 1.0 {
            d.step += dt * speed;
            if d.step > 4.0 {
                d.step = 0.0;
                stomp = true;
            }
        }
        if alt > 1.5 {
            d.flap -= dt;
            if d.flap < 0.0 {
                d.flap = 0.85;
                beat = true;
            }
        }
        if stomp {
            self.snd("stomp", Some(pos), 1.6);
            if far < 26.0 {
                self.shake(0.14);
            }
        }
        if beat {
            self.snd("flap", Some(pos), 1.4);
        }
    }
    /// What there is of a dragon here while another program thinks for it: its fire burns whoever stands in it.
    pub fn dragon_shadow(&mut self, i: usize, dt: f32) {
        let p = self.foes[i].c.pos;
        let r = self.rng.f();
        let d = self.d(i);
        d.down -= dt;
        d.t += dt;
        let k = d.i;
        match d.way {
            Way::Sleep => {
                d.snore -= dt;
                if d.snore < 0.0 {
                    d.snore = 3.6;
                    self.roar(i, "snore");
                }
                if r < dt * 0.5 {
                    let q = self.mouth(i);
                    self.fx.puff(q, &[WYRMS[k].fx[1]], Cloud { n: 2, size: 0.3, rise: 1.2, speed: 0.4, life: 1.2, ..Default::default() });
                }
            }
            Way::Wake if d.t > 0.9 && !d.roared => {
                d.roared = true;
                self.awakens(i, p);
            }
            Way::Fight if d.act.is_some() && d.down <= 0.0 => {
                self.strike_out(i, dt, &mut fold());
            }
            _ => {}
        }
        // nobody dies of a trial, not even somebody who came to look
        let spar = self.d(i).sparring;
        let who = self.foes[i].who();
        let f = &mut self.men[0];
        if spar && !f.alive && f.last_foe == who {
            f.alive = true;
            f.stop();
            f.life = f.max * 0.2;
            self.fallen = 0.0;
        }
    }
    /// The roar that everybody on the mountain feels.
    fn awakens(&mut self, i: usize, p: Vec3) {
        let c = WYRMS[self.d(i).i].fx[1];
        self.roar(i, "alert");
        self.shake(0.9);
        self.fx.speed = 1.0;
        self.shock(p, 26.0, c, 0.9);
        for f in self.men.iter_mut().filter(|f| (f.pos - p).flat() < 24.0) {
            let q = f.pos - p;
            f.push += v3(q.x, 0., q.z).norm() * 12.0;
            f.slow = 1.2;
        }
    }
    fn d_ref(&self, i: usize) -> &Drakon {
        match &self.foes[i].sort {
            Sort::Dragon(d) => d,
            _ => unreachable!(),
        }
    }
    fn gaze(&self, i: usize, q: Vec3) -> [f32; 2] {
        let c = &self.foes[i].c;
        let d = (q - c.pos).flat();
        [turn(c.yaw, (q - c.pos).yaw()), ((self.d_ref(i).alt + 5.0) / d.max(4.0) * 0.6).clamp(0.0, 0.9)]
    }
    /// What it has noticed about you, in the middle of it all.
    fn observe(&mut self) -> String {
        let h = |k: &str| self.s.f(&format!("habit.{k}"));
        let mut l: Vec<String> = vec!["“Better. The last one cried.”".into()];
        if h("dodge") > 0.3 && h("side").abs() > 0.35 {
            l.push(format!("“You always roll {}, {}. Always.”", if h("side") > 0.0 { "left" } else { "right" }, self.s.name));
        }
        if h("guard") > 0.35 {
            l.push("“Come out from behind your door!”".into());
        }
        if h("far") > 0.7 {
            l.push("“Pebbles. From over there. How brave.”".into());
        }
        if h("dodge") < 0.1 {
            l.push("“You do not move. Do you know that I can breathe FIRE?”".into());
        }
        l.swap_remove(self.rng.below(l.len()))
    }
    fn stalk(&mut self, i: usize, dt: f32, v: Vec3) {
        let (c, r) = (self.d_ref(i).peak, self.d_ref(i).roam);
        let p = &mut self.foes[i].c.pos;
        let mut v = v;
        let q = *p + v * dt - c;
        if q.flat() > r {
            v *= 0.1;
            *p -= v3(q.x, 0., q.z) * (dt * 0.3);
        }
        self.w.solids.walk(&mut self.foes[i].c.pos, v.x * dt, v.z * dt, 1.2);
    }
    /// Weighs every attack against how things stand.
    fn ponder(&mut self, i: usize, dt: f32, m: Mark, a: &mut Drake) -> f32 {
        let (p, yaw, full) = (self.foes[i].c.pos, self.foes[i].c.yaw, self.foes[i].c.hp >= self.foes[i].c.max * 0.97);
        let d = (m.pos - p).flat() - 1.0;
        let y = (m.pos - p).yaw();
        let side = turn(yaw, y).abs();
        a.look = self.gaze(i, m.pos);
        let time = self.time;
        if self.d(i).wait <= 0.0 {
            let crowd = self.men.iter().filter(|q| q.alive && (q.pos - p).flat() < 9.0 && q.helper.is_none()).count();
            let (heal, guard) = match m.who {
                Who::Man(id) => (self.m(id).playing(&EAT), self.m(id).guard > 0.5),
                _ => (false, false),
            };
            let (hg, hf) = (self.s.f("habit.guard"), self.s.f("habit.far"));
            let ice = WYRMS[self.d(i).i].elem == Elem::Ice;
            let w = self.d(i);
            let on = |b: bool, v: f32| if b { v } else { 0.0 };
            let hi = w.phase > 1;
            let l: [(&'static str, f32); 13] = [
                ("bite", on(d < 8.5 && side < 0.7, 3.0)),
                ("claws", on(d < 8.0 && side < 1.1, 3.0)),
                ("tail", if d < 13.0 && side > 1.7 { 6.0 } else if crowd > 2 { 2.0 } else { on(d < 8.0, 0.7) }),
                ("gust", on(d < 9.0, if crowd > 1 { 2.6 } else { 0.8 } + on(guard, 1.0))),
                ("stomp", on(d < 9.0, 1.7)),
                ("breath", on(d > 5.0 && d < 26.0 && side < 0.9, 3.0 + on(guard, 1.5) + hg * 2.0)),
                ("slam", on(d < 11.0 && side < 1.2, 2.4)),
                ("grab", on(d < 7.5 && side < 0.5 && !guard, 1.6)),
                ("taunt", on(d > 12.0 && !full, 0.55)),
                ("pounce", on(d > 10.0 && d < 32.0 && side < 1.0, 2.8 + on(heal, 9.0))),
                ("barrage", on(d > 13.0, 2.2 + on(heal, 7.0) + hf * 1.5)),
                ("storm", on(hi, if ice { 1.95 } else { 1.3 })),
                ("ascend", on(hi && time - w.flown > 42.0 && d > 14.0, 1.6)),
            ];
            let l: Vec<(&'static str, f32)> = l.into_iter().map(|(n, v)| (n, v * w.mem.get(n).copied().unwrap_or(1.0) * if w.last[0] == n { if w.last[1] == n { 0.0 } else { 0.35 } } else { 1.0 })).collect();
            let mut r = self.rng.f() * l.iter().map(|q| q.1).sum::<f32>();
            for (n, v) in l {
                r -= v;
                if r < 0.0 && v > 0.0 {
                    self.start(i, n, m.who);
                    return 0.0;
                }
            }
        }
        // circles towards the flank instead of walking straight at it
        a.stalk = if d > 7.0 && d < 24.0 { 1.0 } else { 0.0 };
        let r = [self.rng.f(), self.rng.f(), self.rng.range(3.0, 6.0)];
        let w = self.d(i);
        w.mutter -= dt;
        w.shake -= dt;
        if w.shake > 0.0 {
            a.shake = 1.0;
        }
        let growl = w.mutter < 0.0;
        if growl {
            w.mutter = r[2];
            w.shake = if r[0] < 0.4 { 0.9 } else { 0.0 };
        }
        let (q, odd) = (w.quick(), if w.i % 2 == 1 { 1.0 } else { -1.0 });
        if growl {
            self.roar(i, if r[1] < 0.5 { "growl" } else { "chuff" });
        }
        let f = &mut self.foes[i];
        f.c.yaw += turn(f.c.yaw, y) * (1.0 - (-1.7 * q * dt).exp());
        let yaw = f.c.yaw;
        let v = if d > 9.0 { 5.6 * q } else if d < 4.0 { -2.6 } else { 0.0 };
        let st = if d < 16.0 { odd * 1.6 } else { 0.0 };
        self.stalk(i, dt, Vec3::heading(yaw) * v + v3(yaw.cos(), 0., -yaw.sin()) * st);
        v.abs() + st.abs() * 0.5
    }
    fn start(&mut self, i: usize, name: &'static str, on: Who) {
        let (r, hd, time) = (self.rng.f(), self.s.f("habit.dodge"), self.time);
        // for a ghost it is another program that decides
        if self.foes[i].ghost.is_some() {
            return;
        }
        let d = self.d(i);
        let feint = if r < d.dodged * 0.3 + hd * 0.3 { 0.45 } else { 0.0 };
        self.set_about(i, name, on, feint);
        self.show_move(i, name, on, feint);
        if name == "ascend" {
            self.d(i).flown = time;
        }
    }
    pub fn set_about(&mut self, i: usize, name: &'static str, on: Who, feint: f32) {
        let p = self.foes[i].c.pos;
        let d = self.d(i);
        d.act = Some(Move { name, on, t: 0.0, n: 0, hits: 0, feint, seen: vec![], side: 0.0, from: p, to: p, aim: None, tick: 0.0, held: None, passes: if d.phase > 2 { 3 } else { 2 }, p: 0, s: 0.0, ang: 0.0, line: None, done: vec![], d: 0.0, dive: false, h0: 0.0 });
        d.last = [name, d.last[0]];
    }
    /// Ends an attack and learns from how it went.
    fn finish(&mut self, i: usize, m: &Move, pause: f32) {
        let r = [self.rng.range(0.7, 1.2), self.rng.f()];
        let p = self.foes[i].c.pos;
        if self.foes[i].ghost.is_some() {
            self.d(i).act = None;
            return;
        }
        let d = self.d(i);
        let k = d.mem.entry(m.name).or_insert(1.0);
        *k = (*k * if m.hits > 0 { 1.25 } else { 0.82 }).clamp(0.35, 2.4);
        d.dodged = if m.hits == 0 { (d.dodged + 0.34).min(2.0) } else { (d.dodged - 0.5).max(0.0) };
        d.act = None;
        d.wait = pause / d.quick() * r[0];
        let phase = d.phase as f32;
        let next = match m.name {
            "bite" => "claws",
            "gust" => "breath",
            "pounce" => "tail",
            "claws" => "bite",
            _ => return,
        };
        if m.hits > 0 && r[1] < 0.3 + phase * 0.12 && self.mark(m.on).is_some_and(|q| (q.pos - p).flat() < 24.0) {
            self.start(i, next, m.on);
        }
    }
    /// Hurts everyone a test picks out. Counts how many were hit.
    fn hit_all(&mut self, i: usize, test: impl Fn(Vec3, f32, f32) -> bool, dmg: f32, o: Hit) -> u32 {
        let (raid, spar, k) = (self.d(i).raid.is_some(), self.d(i).sparring, self.d(i).i);
        let src = self.foes[i].who();
        if raid {
            for w in self.folk.iter().filter(|f| !f.c.dead && f.c.active && test(f.c.pos, f.c.r, 0.0)).map(|f| f.who()).collect::<Vec<_>>() {
                self.take(w, dmg * 1.6, Hit { src, kb: 6.0, ..Default::default() });
            }
        }
        let mut n = 0;
        for (id, p, r, air) in self.men.iter().filter(|m| m.alive).map(|m| (m.id, m.pos, m.r, m.air)).collect::<Vec<_>>() {
            if test(p, r, air) {
                let d = dmg * if spar { 0.45 } else { WYRMS[k].fury } * self.rng.range(0.92, 1.08);
                n += (self.hurt(id, d, Hit { src, ..o }) == Got::Hit) as u32;
            }
        }
        n
    }
    fn strike_out(&mut self, i: usize, dt: f32, a: &mut Drake) -> f32 {
        let mut m = self.d(i).act.take().unwrap();
        let k = &WYRMS[self.d(i).i];
        let q = self.d(i).quick();
        let phase = self.d(i).phase;
        let on = self.mark(m.on).or_else(|| self.wyrm_target(i)).or_else(|| self.mark(Who::Man(0)));
        let Some(f) = on else {
            self.finish(i, &m, 0.5);
            return 0.0;
        };
        let p = self.foes[i].c.pos;
        let yaw = self.foes[i].c.yaw;
        let y = (f.pos - p).yaw();
        m.t += dt * q;
        let t = m.t;
        a.look = self.gaze(i, f.pos);
        let ahead = Vec3::heading(yaw);
        let mut speed = 0.0;
        let mut over: Option<f32> = None;
        let mut face = 0.0f32;
        let plain = Hit { kb: 10.0, stun: 0.4, ..Default::default() };
        let own = Hit { elem: k.elem, poison: k.mud, ..plain };
        let front = |r: f32, w: f32| move |o: Vec3, or: f32, _: f32| (o - p).flat() < r + or && turn(yaw, (o - p).yaw()).abs() < w;
        match m.name {
            "bite" => {
                let h = 0.72 + m.feint;
                if t < h - 0.16 {
                    face = 2.4;
                    (a.rear, a.jaw, a.crouch) = (0.22, 0.5, 0.3);
                } else if t < h + 0.3 {
                    (a.lunge, a.jaw, a.rate) = (1.0, if t < h { 1.0 } else { 0.0 }, 17.0);
                }
                if at(&mut m, 0, 0.0) {
                    self.cone(p, 10.5, yaw, 0.5, h / q);
                    self.roar(i, "hiss");
                }
                if at(&mut m, 1, h) {
                    self.roar(i, "attack");
                    self.snd("hitHeavy", Some(p), 0.8);
                    m.hits += self.hit_all(i, front(10.5, 0.55), 88.0, plain);
                    self.shake(0.25);
                }
                if t < h {
                    self.stalk(i, dt, ahead * 3.0);
                }
                speed = 1.0;
                if t > h + 0.55 {
                    over = Some(0.35);
                }
            }
            "claws" => {
                let n = if phase > 1 { 3 } else { 2 };
                let j = (t / 0.82) as u32;
                let u = t / 0.82 - j as f32;
                let s = if j % 2 == 1 { -1.0 } else { 1.0 };
                if j >= n {
                    over = Some(0.4);
                } else {
                    if u < 0.55 {
                        face = 2.6;
                        (a.claw, a.rear) = (s * (0.5 + u), 0.3);
                    } else {
                        (a.lunge, a.rate) = (0.3, 18.0);
                    }
                    if at(&mut m, j, j as f32 * 0.82 + 0.508) {
                        let c = self.ground(p + Vec3::heading(yaw + s * 0.35) * 5.5);
                        self.snd("swingHeavy", Some(p), 1.6);
                        self.shock(c, 4.5, 0xfff0cf, 0.42);
                        self.shake(0.25);
                        self.fx.crescent(c, yaw, 4.6, 0.0, k.fx[1], 0.25, -s, 1.8, 2.3, 0.7);
                        m.hits += self.hit_all(i, |o, r, _| (o - c).flat() < 4.4 + r && o.y - c.y < 3.0, 62.0, plain);
                    }
                    self.stalk(i, dt, ahead * 2.6);
                    speed = 2.0;
                }
            }
            "slam" => {
                // both wing claws into the ground, twice
                let j = (t / 1.05) as u32;
                let u = t / 1.05 - j as f32;
                (a.fold, a.rate) = (0.15, 13.0);
                let c = self.ground(p + ahead * 5.5);
                if j >= 2 {
                    over = Some(0.5);
                } else if u < 0.55 {
                    face = 2.0;
                    (a.wingslam, a.rear) = (u * 1.8, 0.4);
                    if at(&mut m, j, j as f32 * 1.05) {
                        self.warn(c, 8.0, 0.651 / q);
                        self.roar(i, "hiss");
                    }
                } else {
                    (a.wingslam, a.crouch, a.rate) = (-1.0, 0.5, 22.0);
                }
                if j < 2 && at(&mut m, 10 + j, j as f32 * 1.05 + 0.651) {
                    self.snd("boom", Some(c), 1.2);
                    self.shake(0.5);
                    self.shock(c, 8.5, 0xe5d8bd, 0.42);
                    self.fx.chunk(c, hex(0x6f6570), 14, 8.0, 0.3, 1.0);
                    m.hits += self.hit_all(i, |o, _, air| (o - c).flat() < 8.0 && air < 1.1, 68.0, Hit { kb: 9.0, ..plain });
                }
            }
            "grab" => {
                // takes hold of the prey, shakes it and throws it away
                let h = 0.8;
                if t < h {
                    face = 2.8;
                    (a.jaw, a.crouch, a.shake) = (0.8, 0.5, if t < 0.4 { 0.6 } else { 0.0 });
                    if at(&mut m, 0, 0.0) {
                        self.roar(i, "growl");
                        self.cone(p, 9.5, yaw, 0.32, h / q);
                    }
                    self.stalk(i, dt, ahead * 4.0);
                    speed = 1.0;
                } else {
                    if at(&mut m, 1, h) {
                        self.roar(i, "attack");
                        let v = self.men.iter().find(|o| o.alive && o.helper.is_none() && (o.pos - p).flat() < 10.0 && turn(yaw, (o.pos - p).yaw()).abs() < 0.36 && o.air < 2.5).map(|o| o.id);
                        if let Some(v) = v {
                            let src = self.foes[i].who();
                            if self.hurt(v, 60.0 * k.fury, Hit { src, stun: 1.5, unblockable: true, ..Default::default() }) == Got::Hit {
                                m.held = Some(v);
                                m.hits += 1;
                            }
                        }
                    }
                    (a.lunge, a.jaw, a.rate) = (if t < h + 0.3 { 1.0 } else { 0.0 }, 0.25, 14.0);
                    let held = m.held.filter(|v| self.m(*v).alive);
                    if let Some(v) = held {
                        a.rear = if t > h + 0.3 { 0.55 } else { 0.0 };
                        a.shake = if t < h + 1.35 { 1.4 } else { 0.0 };
                        if t < h + 1.4 {
                            let q = self.mouth(i);
                            let g = self.height(q.x, q.z);
                            let o = self.mm(v);
                            o.air = (q.y - g - 1.0).max(0.0);
                            o.pos = v3(q.x, g + o.air, q.z);
                            (o.vy, o.stun, o.immune) = (0.0, 0.3, 0.0);
                            if at(&mut m, 100 + (t * 4.0) as u32, t) {
                                self.snd("munch", Some(q), 1.4);
                                self.shake(0.2);
                            }
                        } else {
                            m.held = None;
                            self.roar(i, "shriek");
                            let y = yaw + self.rng.range(-0.5, 0.5);
                            let src = self.foes[i].who();
                            let o = self.mm(v);
                            (o.vy, o.push, o.immune) = (9.0, Vec3::heading(y) * 24.0, 0.0);
                            self.hurt(v, 46.0, Hit { src, stun: 0.6, unblockable: true, ..Default::default() });
                        }
                    } else if t > h + 0.6 {
                        over = Some(0.5);
                    }
                    if t > h + 2.0 {
                        over = Some(0.7);
                    }
                }
            }
            "taunt" => {
                // a roar with its wings to the sky: gives strength, but leaves an opening
                a.rear = if t > 0.5 && t < 2.0 { 0.7 } else { 0.0 };
                a.stretch = if t > 0.4 && t < 2.1 { 1.0 } else { 0.0 };
                a.fold = 1.0 - a.stretch;
                a.jaw = if t > 0.7 && t < 1.9 { 1.0 } else { 0.0 };
                a.throat = if t > 0.3 { 1.0 } else { 0.0 };
                if at(&mut m, 0, 0.7) {
                    self.roar(i, "alert");
                    self.shake(0.5);
                    self.shock(p, 18.0, k.fx[1], 0.7);
                    let d = self.d(i);
                    d.poise = (d.poise + 18.0).min(100.0 + d.phase as f32 * 25.0);
                }
                if t > 2.4 {
                    over = Some(0.2);
                }
            }
            "tail" => {
                let h = 0.85 + m.feint;
                if m.side == 0.0 {
                    m.side = if turn(yaw, y) > 0.0 { 1.0 } else { -1.0 };
                }
                a.tail = if t < h { -m.side * 1.1 } else if t < h + 0.55 { m.side * 1.9 } else { 0.0 };
                a.crouch = 0.35;
                if at(&mut m, 0, 0.0) {
                    self.warn(p, 13.5, h / q);
                }
                if t > h - 0.1 && t < h + 0.3 {
                    self.foes[i].c.yaw += m.side * dt * 7.0 * q;
                }
                if at(&mut m, 1, h) {
                    self.snd("swingHeavy", Some(p), 2.0);
                    self.shake(0.4);
                    self.shock(p, 13.5, 0xe5d8bd, 0.35);
                    m.hits += self.hit_all(i, |o, _, air| (o - p).flat() < 13.5 && air < 1.0, 72.0, Hit { kb: 17.0, stun: 0.6, ..plain });
                }
                if t > h + 0.8 {
                    over = Some(0.5);
                }
            }
            "gust" => {
                (a.fold, a.rear, a.flap, a.rate) = (0.0, 0.55, 2.2, 10.0);
                face = 1.0;
                if t > 0.5 && t < 2.0 {
                    if self.rng.f() < dt * 40.0 {
                        let (turned, far) = (self.rng.range(-0.7, 0.7), self.rng.range(3.0, 14.0));
                        let g = self.ground(p + Vec3::heading(yaw + turned) * far);
                        let (h, s) = (self.rng.range(0.3, 2.0), self.rng.range(0.2, 0.5));
                        self.fx.drift(g + v3(0., h, 0.), ahead * 22.0 + v3(0., 1., 0.), s, 0.5, 0.0, 0.4, hex(0xe5dcc6), 0.8, Shape::Puff);
                    }
                    for o in &mut self.men {
                        let d = o.pos - p;
                        if d.flat() < 17.0 && turn(yaw, d.yaw()).abs() < 1.1 && o.guard < 0.5 && !o.buff("oath") {
                            o.push += v3(d.x, 0., d.z).norm() * (dt * 95.0);
                        }
                    }
                }
                for (n, w) in [0.5, 1.1, 1.7].into_iter().enumerate() {
                    if at(&mut m, n as u32, w) {
                        self.snd("flap", Some(p), 2.2);
                        m.hits += self.hit_all(i, front(11.0, 1.0), 16.0, Hit { kb: 5.0, stun: 0.0, ..plain });
                    }
                }
                if t > 2.2 {
                    over = Some(0.1);
                }
            }
            "stomp" => {
                let h = 1.0 + m.feint * 1.4;
                let up = t < h - 0.12;
                (a.rear, a.rate, a.jaw) = (if up { 0.95 } else { 0.0 }, if up { 5.0 } else { 20.0 }, 0.4);
                if t < h - 0.3 {
                    face = 1.0;
                }
                if at(&mut m, 0, 0.0) {
                    self.warn(p, 12.5, h / q);
                }
                if at(&mut m, 1, h) {
                    self.snd("boom", Some(p), 1.6);
                    self.shake(0.8);
                    self.shock(p, 13.0, k.fx[1], 0.5);
                    let c = self.ground(p + ahead * 3.0);
                    self.fx.chunk(c, hex(0x6f6570), 18, 9.0, 0.35, 1.0);
                    m.hits += self.hit_all(i, |o, _, air| (o - p).flat() < 12.5 && air < 0.9, 92.0, Hit { kb: 13.0, stun: 0.7, ..own });
                    if phase > 1 {
                        self.wave(i, p);
                    }
                }
                if t > h + 0.7 {
                    over = Some(0.6);
                }
            }
            "breath" => {
                (a.rate, a.throat) = (9.0, 1.0);
                if t < 1.0 {
                    face = 2.4;
                    let g = self.predict(i, f, 0.5);
                    let aim = (g - p).yaw();
                    m.aim = Some(aim);
                    (a.rear, a.jaw, a.throat) = (0.3, 0.25, (t * 1.4).min(1.0));
                    if at(&mut m, 0, 0.1) {
                        self.roar(i, "inhale");
                        self.snd("cast", Some(p), 1.6);
                        self.cone(p, 24.0, aim, 0.32, 1.0);
                    }
                    if self.rng.f() < dt * 30.0 {
                        let q = self.mouth(i);
                        let d = v3(self.rng.range(-1., 1.), self.rng.range(-1., 1.), self.rng.range(-1., 1.)).norm();
                        self.fx.mote(q + d * 2.4, d * -5.0, 0.14, 0.42, k.fx[1]);
                    }
                } else {
                    // follows the prey, but no quicker than one can run aside
                    let g = self.predict(i, f, 0.25);
                    let mut aim = m.aim.unwrap_or(yaw);
                    aim += turn(aim, (g - p).yaw()) * (1.0 - (-(0.55 + phase as f32 * 0.13) * dt).exp());
                    m.aim = Some(aim);
                    self.foes[i].c.yaw += turn(yaw, aim) * (1.0 - (-2.5 * dt).exp());
                    a.look = [turn(yaw, aim), 0.5];
                    (a.jaw, a.lunge) = (1.0, 0.35);
                    let o = self.mouth(i);
                    let to = self.ground(p + Vec3::heading(aim) * 21.0) + v3(0., 0.8, 0.);
                    let d = (to - o).norm();
                    for _ in 0..4 {
                        let v = d * self.rng.range(24.0, 32.0) + v3(self.rng.range(-3., 3.), self.rng.range(-2., 2.), self.rng.range(-3., 3.));
                        let (s, l, c) = (self.rng.range(0.7, 1.3), self.rng.range(0.5, 0.85), k.fx[self.rng.below(3)]);
                        self.fx.drift(o, v, s, 1.1, 0.0, l, hex(c), 0.95, Shape::Puff);
                    }
                    m.tick -= dt;
                    if m.tick < 0.0 {
                        m.tick = 0.2;
                        self.snd(if k.elem == Elem::Ice { "ice" } else { "fire" }, Some(p), 1.5);
                        self.snd("breath", Some(p), 1.3);
                        m.hits += self.hit_all(i, |o, _, _| { let d = (o - p).flat(); d < 25.0 && turn(aim, (o - p).yaw()).abs() < 0.3 + 1.0 / (d + 1.0) }, 25.0, Hit { kb: 3.0, stun: 0.0, unblockable: true, ..own });
                    }
                    self.shake(0.1);
                }
                if t > 3.5 {
                    over = Some(0.7);
                }
            }
            "pounce" => {
                let h = 0.75;
                if t < h {
                    face = 3.0;
                    a.crouch = 1.0;
                    if at(&mut m, 0, 0.05) {
                        self.roar(i, "attack");
                    }
                    let g = self.predict(i, f, 1.15);
                    let d = g - p;
                    let l = d.flat();
                    m.from = p;
                    m.to = self.ground(if l > 3.0 { g - v3(d.x, 0., d.z) * (2.0 / l) } else { g });
                } else {
                    if at(&mut m, 1, h) {
                        self.warn(m.to, 9.0, 0.85 / q);
                        self.snd("flap", Some(p), 2.0);
                    }
                    let u = ((t - h) / 0.85).min(1.0);
                    let c = m.from.lerp(m.to, u);
                    self.foes[i].c.pos.x = c.x;
                    self.foes[i].c.pos.z = c.z;
                    self.d(i).alt = (u * PI).sin().max(0.0) * 9.0;
                    (a.fold, a.dive) = (0.2, if u > 0.5 { 0.6 } else { 0.0 });
                    if u >= 1.0 {
                        a.crouch = 0.6;
                        self.d(i).alt = 0.0;
                        if at(&mut m, 2, h + 0.85) {
                            let c = m.to;
                            self.snd("boom", Some(c), 1.7);
                            self.shake(0.9);
                            self.shock(c, 10.0, 0xfff0cf, 0.42);
                            self.fx.chunk(c, hex(0x6f6570), 20, 9.0, 0.35, 1.0);
                            m.hits += self.hit_all(i, |o, _, air| (o - c).flat() < 9.0 && air < 1.6, 112.0, Hit { kb: 15.0, stun: 0.8, ..plain });
                        }
                    }
                }
                if t > h + 1.5 {
                    over = Some(0.5);
                }
            }
            "barrage" => {
                face = 2.4;
                let n = 3 + phase;
                (a.rear, a.jaw, a.throat, a.rate) = (0.25, if t % 0.42 > 0.2 { 1.0 } else { 0.2 }, 0.8, 12.0);
                if at(&mut m, 99, 0.0) {
                    self.roar(i, "shriek");
                }
                if t > 0.5 {
                    let j = ((t - 0.5) / 0.42) as u32;
                    if j < n && at(&mut m, j, 0.5 + j as f32 * 0.42) {
                        self.fireball(i, f, j);
                    }
                }
                if t > 0.6 + n as f32 * 0.42 {
                    over = Some(0.6);
                }
            }
            "storm" => {
                // the sky falls. A third of it aims at where you are going
                face = 1.0;
                (a.rear, a.fold, a.jaw, a.throat, a.rate) = (0.8, 0.0, 1.0, 1.0, 5.0);
                if at(&mut m, 0, 0.5) {
                    self.roar(i, "alert");
                    self.shake(0.5);
                    self.dim = self.dim.max(3.5);
                    m.tick = 0.4;
                }
                m.tick -= dt;
                if t > 0.9 && t < 3.6 && m.tick < 0.0 {
                    m.tick = 0.19 / q;
                    m.n += 1;
                    let g = if m.n.is_multiple_of(3) {
                        self.predict(i, f, 1.0)
                    } else {
                        let (c, r) = (self.d(i).peak, self.d(i).roam);
                        let (u, l) = (self.rng.f() * TAU, self.rng.f().sqrt() * r);
                        self.ground(c + Vec3::heading(u) * l)
                    };
                    self.warn(g, 3.0, 1.0);
                    self.fx.things.push(Thing { prop: Prop::Star, p: g + v3(0., 0.4, 0.), q: Quat::ID, s: v3(0.7, 2.2, 0.7), c: hex(k.fx[0]), glow: 1.0, t: 0.0, life: 1.0, motion: Motion::From(g + v3(0., 32., 0.)) });
                    let id = self.foes[i].c.id;
                    self.zone(Zone { kind: "sky", owner: id, pos: g, life: 1.0, every: 9.0, i: self.d_ref(i).i as u32, ..Default::default() });
                }
                if t > 4.4 {
                    over = Some(0.8);
                }
            }
            _ => over = self.flight(i, dt, a, &mut m, f),
        }
        if face > 0.0 {
            let c = &mut self.foes[i].c;
            c.yaw += turn(c.yaw, y) * (1.0 - (-face * q * dt).exp());
        }
        if self.foes[i].c.dead || self.d(i).way != Way::Fight || self.d(i).down > 0.0 {
            return speed;
        }
        match over {
            Some(p) => self.finish(i, &m, p),
            None => self.d(i).act = Some(m),
        }
        speed
    }
    fn cone(&mut self, p: Vec3, r: f32, yaw: f32, spread: f32, life: f32) {
        let s = &self.w.solids;
        self.fx.cone(&|x, z| s.height(x, z), p, r, yaw, spread, life, 0xe2493c);
        self.hazards.push((p + Vec3::heading(yaw) * (r * 0.5), r * 0.5, self.time + life));
    }
    /// A wave that runs outwards. Jump over it.
    fn wave(&mut self, i: usize, p: Vec3) {
        let id = self.foes[i].c.id;
        let k = self.d(i).i as u32;
        self.zone(Zone { kind: "wave", owner: id, pos: p, life: 1.3, every: 0.1, i: k, ..Default::default() });
    }
    fn burning(&mut self, i: usize, p: Vec3) {
        let id = self.foes[i].c.id;
        let k = self.d(i).i;
        let g = self.ground(p);
        let mark = self.pool(g, 2.8, WYRMS[k].fx[2], 3.0);
        self.zone(Zone { kind: "scorch", owner: id, pos: g, life: 3.0, every: 0.4, i: k as u32, mark, ..Default::default() });
    }
    fn fireball(&mut self, i: usize, f: Mark, j: u32) {
        let k = &WYRMS[self.d(i).i];
        let o = self.mouth(i);
        let t = ((f.pos - o).len() / 26.0).clamp(0.4, 1.5);
        let g = if j % 2 == 1 { self.predict(i, f, t) } else { f.pos };
        let p = self.foes[i].c.pos;
        self.snd("fire", Some(p), 1.8);
        self.warn(g, 3.6, t);
        let src = self.foes[i].who();
        self.shots.push(Shot { kind: ShotKind::Foe("ball"), src, mine: false, pos: o, vel: lob(o, g, t, 10.0), g: 10.0, r: 0.6, life: 3.0, dmg: 54.0 * k.fury, prop: Prop::Orb, size: 0.6, colour: k.fx[0], trail: match k.elem { Elem::Ice => &[0xbfe3ec, 0x86b9cf], _ => &[0xf2a03d, 0xd2553a] }, n: self.d_ref(i).i as u32, ..Default::default() });
    }
    pub fn fireball_lands(&mut self, p: &mut Shot) {
        let k = &WYRMS[p.n as usize % 8];
        let q = p.pos;
        self.snd("boom", Some(q), 1.0);
        self.fx.explode(q, 3.0, &k.fx);
        self.shake(0.2);
        for id in self.near_men(q, 3.8, 3.0) {
            if self.hurt(id, p.dmg, Hit { src: p.src, at: Some(q), elem: k.elem, poison: k.mud, kb: 8.0, ..Default::default() }) == Got::Hit {
                if let Who::Foe(w) = p.src {
                    if let Some(Sort::Dragon(d)) = self.foes.iter_mut().find(|f| f.c.id == w).map(|f| &mut f.sort) {
                        if let Some(a) = &mut d.act {
                            a.hits += 1;
                        }
                    }
                }
            }
        }
    }
    /// A short attack from the air above its own peak: passes with fire, then a dive.
    fn flight(&mut self, i: usize, dt: f32, a: &mut Drake, m: &mut Move, f: Mark) -> Option<f32> {
        let t = m.t;
        let k = &WYRMS[self.d(i).i];
        let (c, q) = (self.d(i).peak, self.d(i).quick());
        a.flap = 1.1;
        let p = self.foes[i].c.pos;
        if t < 1.4 {
            (a.rear, a.crouch) = (if t < 0.7 { 0.6 } else { 0.0 }, if t < 0.5 { 0.8 } else { 0.0 });
            if at(m, 0, 0.5) {
                self.snd("flap", Some(p), 2.5);
                self.shock(p, 12.0, 0xe5dcc6, 0.42);
                self.hit_all(i, |o, _, _| (o - p).flat() < 9.0, 20.0, Hit { kb: 14.0, ..Default::default() });
            }
            if t > 0.5 {
                let d = self.d(i);
                d.alt = damp(d.alt, 13.0, 3.0, dt);
            }
            m.ang = (p - c).yaw();
            return None;
        }
        if m.p < m.passes {
            // hover out to the edge, then sweep straight across the prey
            m.s += dt * q;
            if m.s < 1.7 {
                m.ang += dt * 0.8;
                let g = c + Vec3::heading(m.ang) * 25.0;
                let o = &mut self.foes[i].c;
                o.pos.x = damp(o.pos.x, g.x, 2.0, dt);
                o.pos.z = damp(o.pos.z, g.z, 2.0, dt);
                o.yaw += turn(o.yaw, (f.pos - o.pos).yaw()) * (1.0 - (-3.0 * dt).exp());
                let d = self.d(i);
                d.alt = damp(d.alt, 11.0, 3.0, dt);
                m.line = None;
                return None;
            }
            if m.line.is_none() {
                let g = self.predict(i, f, 0.9);
                let y = (g - p).yaw();
                let l = (g - p).flat() + 17.0;
                m.line = Some((p, y, l));
                m.done.clear();
                let s = &self.w.solids;
                let o = v3(p.x, s.height(p.x, p.z), p.z);
                self.fx.line(&|x, z| s.height(x, z), o, y, l, 7.0, 0.75, 0xe2493c);
                self.roar(i, "attack");
            }
            let (from, y, l) = m.line.unwrap();
            let u = ((m.s - 2.45) / 1.15).clamp(0.0, 1.0);
            let e = u * u * (3.0 - 2.0 * u);
            let o = &mut self.foes[i].c;
            o.yaw += turn(o.yaw, y) * (1.0 - (-6.0 * dt).exp());
            let g = from + Vec3::heading(y) * (l * e);
            (o.pos.x, o.pos.z) = (g.x, g.z);
            let yaw = o.yaw;
            self.d(i).alt = 11.0 - (u * PI).sin() * 5.5;
            (a.jaw, a.flap, a.look) = (if u > 0.0 { 1.0 } else { 0.2 }, if u > 0.0 { 0.3 } else { 1.0 }, [0.0, 0.8]);
            if u > 0.05 && u < 1.0 {
                let o = self.mouth(i);
                let g = self.ground(self.foes[i].c.pos + Vec3::heading(yaw) * 5.0);
                let d = (g - o).norm();
                for _ in 0..4 {
                    let v = d * self.rng.range(16., 24.) + v3(self.rng.range(-3., 3.), 0., self.rng.range(-3., 3.));
                    let (s, c) = (self.rng.range(0.8, 1.5), k.fx[self.rng.below(3)]);
                    self.fx.drift(o, v, s, 1.0, 0.0, 0.6, hex(c), 0.95, Shape::Puff);
                }
                m.tick -= dt;
                if m.tick < 0.0 {
                    m.tick = 0.12;
                    self.snd("fire", Some(o), 1.4);
                    for id in self.near_men(g, 4.4, 9.0) {
                        if !m.done.contains(&id) {
                            m.done.push(id);
                            let src = self.foes[i].who();
                            let n = 74.0 * k.fury;
                            m.hits += (self.hurt(id, n, Hit { src, elem: k.elem, poison: k.mud, unblockable: true, kb: 10.0, stun: 0.4, ..Default::default() }) == Got::Hit) as u32;
                        }
                    }
                    self.burning(i, g);
                }
            }
            if u >= 1.0 {
                m.p += 1;
                m.s = 0.0;
                m.ang = (self.foes[i].c.pos - c).yaw();
            }
            return None;
        }
        m.d += dt * q;
        if m.d < 1.0 {
            let d = self.d(i);
            d.alt = damp(d.alt, 17.0, 3.0, dt);
            let o = &mut self.foes[i].c;
            o.yaw += turn(o.yaw, (f.pos - o.pos).yaw()) * (1.0 - (-4.0 * dt).exp());
            m.from = p;
            m.to = self.predict(i, f, 0.7);
            return None;
        }
        if !m.dive {
            m.dive = true;
            m.h0 = self.d(i).alt;
            self.warn(m.to, 11.0, 0.8);
            self.roar(i, "attack");
        }
        let u = ((m.d - 1.0) / 0.8).min(1.0);
        let g = m.from.lerp(m.to, u);
        let o = &mut self.foes[i].c;
        (o.pos.x, o.pos.z) = (g.x, g.z);
        self.d(i).alt = m.h0 * (1.0 - u * u);
        (a.dive, a.flap) = (1.0, 0.0);
        if u < 1.0 {
            return None;
        }
        let c = m.to;
        self.snd("boom", Some(c), 2.0);
        self.shake(1.0);
        self.shock(c, 13.0, k.fx[1], 0.6);
        self.fx.explode(c + v3(0., 1., 0.), 6.0, &k.fx);
        m.hits += self.hit_all(i, |o, _, air| (o - c).flat() < 11.0 && air < 2.0, 130.0, Hit { kb: 17.0, stun: 1.0, elem: k.elem, poison: k.mud, ..Default::default() });
        if self.d(i).phase > 1 {
            self.wave(i, c);
        }
        Some(1.3)
    }
    /// Beats of what a dragon leaves behind.
    pub fn wyrm_zone(&mut self, z: &mut Zone, end: bool) {
        let k = &WYRMS[z.i as usize % 8];
        let src = Who::Foe(z.owner);
        let h = Hit { src, at: Some(z.pos), elem: k.elem, poison: k.mud, ..Default::default() };
        match (z.kind, end) {
            ("sky", true) => {
                let p = z.pos;
                self.snd(if k.elem == Elem::Ice { "ice" } else { "boom" }, Some(p), 0.9);
                self.fx.explode(p + v3(0., 0.4, 0.), 2.3, &k.fx);
                if k.elem == Elem::Ice {
                    self.frost(p, 2.2, 9, 0xbfe3ec);
                }
                for id in self.near_men(p, 3.2, 3.0) {
                    self.hurt(id, 56.0 * k.fury, Hit { kb: 7.0, ..h });
                }
            }
            ("wave", false) => {
                let r = 11.0 + z.t * 13.0;
                for _ in 0..20 {
                    let a = self.rng.f() * TAU;
                    let q = self.ground(z.pos + Vec3::heading(a) * r);
                    self.fx.puff(q + v3(0., 0.4, 0.), &k.fx, Cloud { n: 1, size: 0.6, rise: 2.4, speed: 0.5, life: 0.4, ..Default::default() });
                }
                for (id, p, air) in self.men.iter().filter(|m| m.alive).map(|m| (m.id, m.pos, m.air)).collect::<Vec<_>>() {
                    if !z.hit.contains(&Who::Man(id)) && ((p - z.pos).flat() - r).abs() < 1.5 && air < 0.7 {
                        z.hit.push(Who::Man(id));
                        self.hurt(id, 48.0 * k.fury, Hit { kb: 8.0, ..h });
                    }
                }
            }
            ("scorch", false) => {
                let q = z.pos + v3(self.rng.range(-2., 2.), 0.3, self.rng.range(-2., 2.));
                self.fx.puff(q, &k.fx, Cloud { n: 3, size: 0.45, rise: 2.5, speed: 0.3, spread: 1.5, ..Default::default() });
                for id in self.near_men(z.pos, 2.7, 1.0) {
                    self.hurt(id, 13.0, Hit { unblockable: true, ..h });
                }
            }
            _ => {}
        }
    }
    pub fn dragon_dies(&mut self, i: usize, earned: bool) {
        let k = self.d(i).i;
        self.d(i).act = None;
        self.d(i).down = 0.0;
        let p = self.foes[i].c.pos;
        self.foes[i].c.corpse = 240.0;
        self.foes[i].respawn = 1e9;
        if self.net.is_none() {
            let age = self.s.get("age").max(1.0);
            self.s.set(&format!("dead.{k}"), age);
        }
        if earned {
            self.s.add(&format!("slain.{k}"), 1.0);
        }
        self.shake(1.0);
        self.slowmo = 0.5;
        self.roar(i, "die");
        if k == 3 {
            self.foes[i].c.yields.clear();
            self.d(i).leaving = Some(0.0);
            if earned {
                self.s.set("win", 1.0);
            }
            self.popup(p, "VESPER YIELDS", "gold");
        }
        self.store();
    }
    fn dragon_corpse(&mut self, i: usize, dt: f32, far: f32) {
        let time = self.time;
        let age = self.s.get("age");
        let k = self.d(i).i;
        let mut a = fold();
        a.rate = 5.0;
        if let Some(l) = self.d(i).leaving {
            // Vesper yields: she bows and flies away
            let l = l + dt;
            self.d(i).leaving = if l > 14.0 { None } else { Some(l) };
            self.foes[i].c.active = far < 190.0 && l <= 14.0;
            if l > 3.5 {
                self.d(i).alt += dt * (4.0 + (l - 3.5) * 5.0);
                let c = &mut self.foes[i].c;
                c.yaw += turn(c.yaw, 0.0) * (1.0 - (-dt).exp());
                let y = c.yaw;
                c.pos += Vec3::heading(y) * (dt * 9.0);
                (a.fly, a.fold, a.flap) = (1.0, 0.0, 1.1);
            } else {
                self.d(i).alt = (self.d(i).alt - dt * 12.0).max(0.0);
                (a.crouch, a.lunge) = (1.0, 0.4);
            }
            self.foes[i].c.corpse = 0.0;
        } else if self.foes[i].c.corpse > 0.0 {
            let c = &mut self.foes[i].c;
            c.corpse -= dt;
            c.dead_t += dt;
            c.flash = (c.flash - dt * 8.0).max(0.0);
            c.active = far < 190.0 && c.corpse > 0.0;
            let (t, left, p) = (c.dead_t, c.corpse, c.pos);
            let d = self.d(i);
            d.alt = (d.alt - dt * 14.0).max(0.0);
            if t < 1.3 {
                (a.rear, a.fold, a.jaw, a.shake, a.flap) = (0.9, 0.0, 1.0, 1.0, 0.8);
            } else if t < 2.4 {
                (a.crouch, a.fold, a.jaw, a.twist, a.speed, a.rate) = (0.7, 0.3, 0.5, 0.3, 1.0, 4.0);
            } else {
                (a.dead, a.fold) = (1.0, 0.7);
                if !d.fell {
                    d.fell = true;
                    self.snd("boom", Some(p), 1.6);
                    self.shake(0.8);
                    self.shock(p, 14.0, 0xe5dcc6, 0.7);
                    self.fx.puff(p, &[0xd8cfbf], Cloud { n: 30, size: 1.0, speed: 8.0, ..Default::default() });
                }
            }
            if left < 3.0 {
                self.d(i).alt -= (3.0 - left) * 1.4;
            }
        } else {
            self.foes[i].c.active = false;
            if self.net.is_none() && k == 3 && far > 120.0 && age - self.s.get("dead.3") > 1200.0 {
                let c = &mut self.foes[i].c;
                (c.dead, c.carved, c.dead_t) = (false, false, 0.0);
                self.d(i).fell = false;
                self.dragon_reset(i);
            }
            return;
        }
        let g = self.height(self.foes[i].c.pos.x, self.foes[i].c.pos.z);
        let alt = self.d(i).alt;
        let f = &mut self.foes[i];
        f.c.pos.y = g + alt;
        let (pos, yaw) = (f.c.pos, f.c.yaw);
        if let Form::Puppet(p) = &mut f.form {
            p.dragon(dt, time, Mat4::trs(pos, Quat::axis(Vec3::Y, yaw), Vec3::ONE), a);
        }
    }
    /// The raids: she chooses a village, stays for less than a minute and leaves when she has had enough.
    pub fn wrath(&mut self, dt: f32) {
        if self.s.on("pact") {
            return;
        }
        let Some((i, f)) = self.drake_of(4) else { return };
        if f.c.dead {
            return;
        }
        let (hp, max, ghost) = (f.c.hp, f.c.max, f.ghost.is_some());
        if let Some(mut r) = self.d(i).raid.clone() {
            r.t -= dt;
            r.next -= dt;
            if r.next < 0.0 {
                // fire rains over the village, not only over whoever fights
                r.next = self.rng.range(4.0, 8.0);
                let c = self.d(i).peak;
                let near: Vec<(Who, Vec3)> = self.folk.iter().filter(|f| !f.c.dead && f.c.active && (f.c.pos - c).flat() < 46.0).map(|f| (f.who(), f.c.pos)).collect();
                let q = if !near.is_empty() && self.rng.f() < 0.75 { near[self.rng.below(near.len())].1 } else { c + v3(self.rng.range(-26., 26.), 0., self.rng.range(-26., 26.)) };
                let q = self.ground(q);
                self.warn(q, 4.2, 1.1);
                self.fx.explode(q + v3(0., 0.6, 0.), 3.4, &WYRMS[4].fx);
                self.snd("boom", Some(q), 0.9);
                self.burning(i, q);
                let src = self.foes[i].who();
                for (w, p) in near {
                    if (p - q).flat() < 4.2 {
                        self.take(w, 170.0, Hit { src, kb: 7.0, ..Default::default() });
                    }
                }
            }
            let hurt = hp < r.hp - max * 0.07;
            if ghost {
                self.d(i).raid = Some(r);
            } else if r.t < 0.0 || hurt {
                self.proclaim(WYRMS[4].name, if hurt { "“You have teeth. Good. I will remember where you live.”" } else { "“Tell your king what you saw.”" });
                self.roar(i, "alert");
                self.go_home(i);
                self.foes[i].c.hp = hp.max(max * 0.35);
            } else {
                self.d(i).raid = Some(r);
            }
            return;
        }
        if ghost {
            return;
        }
        self.raid_t -= dt;
        let p = self.men[0].pos;
        if self.raid_t > 0.0 || self.d(i).way != Way::Sleep || !self.men[0].alive || p.x > DEPTH {
            return;
        }
        let r = [self.rng.range(330.0, 560.0), self.rng.f(), self.rng.f()];
        self.raid_t = r[0];
        let mut l: Vec<(f32, &Stop)> = STOPS.iter().map(|s| ((s.x as f32 - p.x).hypot(s.z as f32 - p.z), s)).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (d, v) = l[(r[1] * r[1] * 9.0) as usize % l.len()];
        let (x, z) = (v.x as f32, v.z as f32);
        if d < 330.0 {
            let c = v3(x, self.height(x, z), z);
            let w = self.d(i);
            (w.peak, w.roam, w.way, w.alt, w.phase) = (c, 34.0, Way::Fight, 26.0, 2);
            w.raid = Some(Raid { t: 55.0, next: 3.0, hp });
            self.foes[i].c.pos = c + v3(24., 26., 0.);
            self.foes[i].c.active = true;
            self.start(i, "ascend", Who::Man(0));
            self.proclaim(WYRMS[4].name, format!("“{} will do.”", v.name));
            self.tell(format!("Aurelion is attacking {}!", v.name));
            self.snd("horn", None, 1.3);
            self.shake(0.5);
            self.way = Some((x, z, v.name.into()));
        } else {
            let dead = self.mourn(x, z, 2 + (r[2] * 3.0) as usize);
            self.shout("A rider, out of breath", format!("“{} is burning! {}The golden one came down at noon!”", v.name, if dead > 0 { format!("{dead} are dead. ") } else { String::new() }));
            self.snd("horn", None, 0.7);
        }
    }
}
