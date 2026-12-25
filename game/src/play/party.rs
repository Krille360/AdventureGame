//! Companions, the other adventurers of the Guild, and every match in the ring.

use super::combat::*;
use super::fighter::*;
use super::foes::*;
use super::fx::*;
use super::kinds::*;
use super::*;
use crate::actors::clips::*;

pub struct Mate {
    pub name: &'static str,
    pub cls: &'static str,
    pub role: &'static str,
    pub desc: &'static str,
}
pub const ROSTER: [Mate; 3] = [
    Mate { name: "Yuna", cls: "hunter", role: "Hunter", desc: "Keeps her distance and never misses twice." },
    Mate { name: "Iris", cls: "mage", role: "Healer", desc: "Mends the party and throws a little lightning when bored." },
    Mate { name: "Bryn", cls: "knight", role: "Guardian", desc: "Draws the enemy’s anger. You take a quarter less damage." },
];
pub struct Champion {
    pub name: &'static str,
    pub cls: &'static str,
    pub lv: u32,
    pub prize: u32,
    pub line: &'static str,
    pub rank: &'static str,
    skill: f32,
}
pub const CHAMPIONS: [Champion; 6] = [
    Champion { name: "Pip the Persistent", cls: "swordsman", lv: 2, prize: 80, line: "“This is my ninth try. I have a good feeling!”", rank: "F", skill: 0.5 },
    Champion { name: "Odette the Kettle", cls: "knight", lv: 6, prize: 220, line: "“I cook in this helmet.”", rank: "D", skill: 0.62 },
    Champion { name: "Silent Wren", cls: "hunter", lv: 10, prize: 520, line: "“…”", rank: "C", skill: 0.74 },
    Champion { name: "Doctor Verdigris", cls: "alchemist", lv: 15, prize: 1100, line: "“Please sign this waiver. And this one.”", rank: "B", skill: 0.82 },
    Champion { name: "Seraphine", cls: "mage", lv: 21, prize: 2300, line: "“I shall try to leave the hat intact.”", rank: "A", skill: 0.9 },
    Champion { name: "The Undefeated", cls: "swordsman", lv: 29, prize: 6000, line: "“Rank zero. At last, someone interesting.”", rank: "S", skill: 0.97 },
];
pub struct Rival {
    pub name: &'static str,
    pub cls: &'static str,
    pub lv: u32,
    pub line: &'static str,
}
pub const RIVALS: [Rival; 8] = [
    Rival { name: "Kestrel", cls: "hunter", lv: 3, line: "I do not miss. I choose other things to hit." },
    Rival { name: "Aldous Vane", cls: "mage", lv: 5, line: "You may have heard of me. If not, stand by." },
    Rival { name: "Brunhild", cls: "knight", lv: 7, line: "HAH! You there! Do you lift?" },
    Rival { name: "Ren", cls: "swordsman", lv: 9, line: "I train at dawn. You are welcome to lose there." },
    Rival { name: "Pocket", cls: "alchemist", lv: 4, line: "Smell this. No? Your loss. Your gain, really." },
    Rival { name: "Ithrael", cls: "hunter", lv: 14, line: "Your bow arm drops. You are welcome." },
    Rival { name: "Orso", cls: "knight", lv: 12, line: "Friend! Sit! I have a whole pig and no plan." },
    Rival { name: "Nyx", cls: "swordsman", lv: 18, line: "I have watched you fight. Three habits. I will let you guess." },
];
pub struct Partner {
    pub name: &'static str,
    pub cls: &'static str,
    pub gap: i32,
    skill: f32,
}
pub const PARTNERS: [Partner; 5] = [
    Partner { name: "Tim, Recruit", cls: "swordsman", gap: -3, skill: 0.45 },
    Partner { name: "Sister Ash", cls: "knight", gap: 0, skill: 0.7 },
    Partner { name: "Fletcher Moss", cls: "hunter", gap: 0, skill: 0.75 },
    Partner { name: "Adept Nima", cls: "mage", gap: 1, skill: 0.8 },
    Partner { name: "Captain Hild", cls: "swordsman", gap: 4, skill: 0.95 },
];
pub struct Horse {
    pub id: &'static str,
    pub name: &'static str,
    pub colour: usize,
    pub price: u32,
    pub desc: &'static str,
}
pub const HORSES: [Horse; 4] = [
    Horse { id: "bay", name: "Biscuit", colour: 0, price: 450, desc: "Steady. Afraid of nothing except ducks." },
    Horse { id: "grey", name: "Thunder", colour: 1, price: 900, desc: "Fast, and knows it." },
    Horse { id: "black", name: "Midnight", colour: 2, price: 1600, desc: "Looks excellent on a hill." },
    Horse { id: "white", name: "Duchess", colour: 3, price: 2400, desc: "Will not walk through mud. Do not ask her." },
];
/// How those with a name look when they fight.
pub fn look_of(name: &str) -> Look {
    let d = Look::default();
    let b = |female: bool, bust: f32, muscle: f32| Build { female, bust, muscle, hips: 0.6, seat: 0.6, ..Default::default() };
    let l = |build: Build, skin: u32, hair: u32, iris: u32, style: Style, outfit: Outfit, main: u32, second: u32, seed: u32| Look { build, skin: hex(skin), hair: hex(hair), iris: hex(iris), style, outfit, main: hex(main), second: hex(second), seed, lips: if build.female { 0.5 } else { 0.2 }, ..d };
    use Outfit::*;
    use Style::*;
    match name {
        "Yuna" => l(b(true, 0.5, 0.4), 0xf6d8c0, 0xecd2a4, 0x4c8a7a, Ponytail, Ranger, 0x3f6270, 0x34525e, 301),
        "Iris" => l(b(true, 0.6, 0.2), 0xf8ddd0, 0xb9b3d9, 0x8a62b0, Long, Mage, 0xcfc3dd, 0x8b6fae, 302),
        "Bryn" => l(b(true, 0.55, 0.75), 0xeab890, 0xb5553c, 0x557a9c, Bob, Knight, 0x3d5a52, 0x3d5a52, 303),
        "Pip the Persistent" => l(b(false, 0., 0.3), 0xf2c7a0, 0xc98a5a, 0x7a5a3a, Wild, Traveller, 0xb0563a, 0x7a4a30, 304),
        "Odette the Kettle" => l(b(true, 0.6, 0.7), 0xe8b890, 0x8a8790, 0x5a7a9a, Bob, Knight, 0x5b6577, 0x7c2f38, 305),
        "Silent Wren" => l(b(true, 0.5, 0.4), 0xf0d0b8, 0x4d3b52, 0x8a62b0, Ponytail, Ranger, 0x4a3d52, 0x2f2a3d, 306),
        "Doctor Verdigris" => l(b(false, 0., 0.3), 0xe0c0a0, 0x7fae58, 0x5a8a5a, Long, Coat, 0x3f6a5a, 0xc9b06a, 307),
        "Seraphine" => l(b(true, 0.75, 0.2), 0xf8e0d4, 0xe6dfd0, 0xc0453f, Long, Mage, 0x7c2f38, 0xd9a441, 308),
        "The Undefeated" => l(b(true, 0.7, 0.7), 0xf0d0b8, 0x2a2434, 0xd9a441, Long, Traveller, 0x2f2a3d, 0x2f2a3d, 309),
        "Kestrel" => l(b(true, 0.5, 0.4), 0xf0c8a4, 0x8a4a30, 0x5a8a5a, Braid, Ranger, 0x4d6b52, 0x3a5040, 310),
        "Aldous Vane" => l(b(false, 0., 0.3), 0xf2d0b4, 0xe6dfd0, 0x8a62b0, Long, Mage, 0x35507f, 0x7c2f38, 311),
        "Brunhild" => l(b(true, 0.8, 0.9), 0xf6d0b0, 0xe0bb5c, 0x4f86b8, Braid, Knight, 0x7c2f38, 0x35507f, 312),
        "Ren" => l(b(false, 0., 0.6), 0xeac09a, 0x2a2434, 0xc0453f, Wild, Traveller, 0x3a3547, 0xa93a3f, 313),
        "Pocket" => {
            let mut k = l(Build { race: Race::Beast, ..b(true, 0.5, 0.2) }, 0xe8b890, 0xc8662f, 0xc0703a, Bob, Coat, 0x8a5a7a, 0xd9a441, 314);
            k.extra.kin = 3;
            k
        }
        "Ithrael" => l(Build { race: Race::Elf, ..b(false, 0., 0.4) }, 0xf3d0b4, 0xdfe6ea, 0x2f8f84, Long, Ranger, 0x2f6f78, 0x1f5560, 315),
        "Orso" => {
            let mut k = l(Build { race: Race::Beast, ..b(false, 0., 1.0) }, 0xc98f64, 0x6b4a34, 0x7a5a3a, Wild, Knight, 0xa8553a, 0x7a3a2a, 316);
            (k.extra.kin, k.tall, k.extra.beard) = (5, 1.0, true);
            k
        }
        "Nyx" => l(b(true, 0.6, 0.5), 0xf0d0c0, 0x4d3b52, 0x8a62b0, Ponytail, Traveller, 0x2f2a3d, 0x5b4a86, 317),
        "Tim, Recruit" => l(b(false, 0., 0.3), 0xf2c7a0, 0xc98a5a, 0x5a7a9a, Short, Villager, 0x7a5a3d, 0x5a4a3a, 318),
        "Sister Ash" => l(b(true, 0.6, 0.7), 0xe8b890, 0x8a8790, 0x557a9c, Bob, Knight, 0x5b6577, 0x3a3547, 319),
        "Fletcher Moss" => l(b(false, 0., 0.5), 0xe3b088, 0x6b4538, 0x5a8a5a, Ponytail, Ranger, 0x4d6b52, 0x3a5040, 320),
        "Adept Nima" => l(b(true, 0.6, 0.2), 0xc98f64, 0xb0403d, 0x7a5a3a, Bun, Mage, 0x4a4377, 0x2c2440, 321),
        "Captain Hild" => l(b(true, 0.45, 0.8), 0xd8a47c, 0xa8a4aa, 0x4f6a86, Bob, Traveller, 0x7c2f38, 0x3a3547, 322),
        "Sora" => l(b(false, 0., 0.5), 0xf0c8a4, 0x8fb9c8, 0xa9683a, Wild, Traveller, 0x8a3f38, 0x6d3430, 323),
        _ => d,
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Match {
    Duel(usize),
    Challenge(usize),
    /// Two others, and what was staked on whom.
    Watch(usize, usize, Option<(usize, u32)>),
    Spar(usize),
    /// How far one has come in the cup.
    Cup(usize),
    /// Two players at one keyboard, best of three.
    Friends,
}
pub struct Bout {
    pub two: [u32; 2],
    pub floor: f32,
    pub ring: (Vec3, f32),
    pub kind: Match,
}
/// Where an adventurer is and what they are up to, near or far away.
pub struct Life {
    pub task: &'static str,
    pub x: f32,
    pub z: f32,
    pub(super) goal: Option<(f32, f32)>,
    t: f32,
    k: f32,
    pub(super) dull: f32,
    pub(super) busy: bool,
    pub f: Option<u32>,
    /// What is under the knife, and since when.
    pub(super) carve: Option<(u32, f32)>,
    /// How much has been carved, and how long one has been out since the last rest.
    pub spoils: u32,
    out: f32,
}
impl Life {
    /// How long they keep at it.
    pub fn left(&self) -> f32 {
        self.t.max(0.0)
    }
    pub fn wait(&mut self, t: f32) {
        self.t = t;
    }
}
pub const ARENA: (f32, f32, f32) = (-33.0, 81.0, 15.0);
/// The level from which an adventurer goes looking for a kind of monster.
fn fit(kind: &str) -> f32 {
    match kind { "slime" => 0.0, "wolf" => 2.0, "goblin" => 4.0, "goblinthrower" => 5.0, "bandit" => 6.0, "banditarcher" => 7.0, "golem" | "orc" => 9.0, "orcspear" => 10.0, _ => 99.0 }
}
fn odds(a: f32, b: f32) -> f32 {
    1.0 / (1.0 + 10f32.powf((b - a) / 400.0))
}

impl Play {
    // ---------- companions ----------
    fn recruit(&mut self, name: &'static str, cls: &'static str, level: u32, max: f32, might: f32) -> u32 {
        let id = self.fresh();
        let mut f = Fighter::new(id, name, cls, look_of(name), true, level);
        if max > 0.0 {
            f.max = max.round();
        }
        f.might = might;
        let t = (level as usize / 5).min(9);
        f.tiers = [t, t];
        f.life = f.max;
        self.men.push(f);
        id
    }
    pub fn team(&self) -> Vec<usize> {
        (0..3).filter(|i| self.s.on(&format!("team.{i}"))).collect()
    }
    /// Those in the party walk with you; those who are not go home.
    pub fn sync_team(&mut self) {
        let team = self.team();
        self.men.retain(|f| f.mate.is_none_or(|m| team.contains(&m)));
        let level = self.s.level();
        for i in team {
            if self.men.iter().any(|f| f.mate == Some(i)) {
                if let Some(f) = self.men.iter_mut().find(|f| f.mate == Some(i)) {
                    if f.level != level {
                        f.level = level;
                        f.base = 130.0;
                        f.measure(None);
                    }
                }
                continue;
            }
            let r = &ROSTER[i];
            let id = self.recruit(r.name, r.cls, level, 0.0, 0.0);
            // they come up from behind, not out of thin air in front
            let h = &self.men[0];
            let p = h.pos + Vec3::heading(h.yaw + PI + (i as f32 - 1.0) * 0.7) * 2.2;
            let p = self.free_place(p, 0.4);
            self.place(id, p.x, p.z);
            let f = self.mm(id);
            f.mate = Some(i);
            f.base = 130.0;
            f.measure(None);
            f.life = f.max;
        }
    }
    pub fn send_home(&mut self, i: usize, grudge: bool) {
        self.s.set(&format!("team.{i}"), 0.0);
        if grudge {
            self.s.set(&format!("sulk.{i}"), 1.0);
        }
        self.men.retain(|f| f.mate != Some(i));
        self.store();
    }
    /// A second player joins as Sora, or goes home again.
    pub fn toggle_buddy(&mut self, cls: &'static str) {
        if let Some(id) = self.buddy.take() {
            if self.bout.as_ref().is_some_and(|b| b.two.contains(&id)) {
                self.bout = None;
                self.men[0].in_bout = false;
            }
            self.again.0 = 0.0;
            self.split = false;
            self.men.retain(|f| f.id != id);
            return;
        }
        if self.net.is_some() {
            return self.tell("Sora stays at home while you play online.");
        }
        let level = self.s.level();
        let id = self.recruit("Sora", cls, level, 0.0, 0.0);
        let p = self.men[0].pos;
        self.place(id, p.x + 1.5, p.z);
        let (base, tiers) = (self.men[0].base, self.men[0].tiers);
        let f = self.mm(id);
        (f.ai, f.base, f.tiers) = (false, base, tiers);
        f.look.outfit = uniform(cls);
        f.measure(None);
        f.life = f.max;
        self.buddy = Some(id);
        self.tell("Sora: arrow keys to walk, K to strike, L and O for skills, U for the great one, I to dodge.");
    }
    /// The two players against each other, with as much life left as either began with.
    pub fn versus(&mut self) {
        self.again.1 = [0, 0];
        self.versus_round();
    }
    fn versus_round(&mut self) {
        let Some(id) = self.buddy else { return };
        let [a, b] = self.again.1;
        self.shout(format!("Round {}", a + b + 1), format!("{} {a} : {b} Sora", self.s.name));
        let at = self.arena();
        self.begin_bout(id, 0, at, 0.02, Match::Friends);
    }
    fn tap(&mut self, id: u32, k: &'static str) {
        self.press(id, k);
        self.release(id, k);
    }
    fn best_foe(&self, id: u32, l: Vec<Mark>) -> Option<Mark> {
        let f = self.m(id);
        l.into_iter().map(|m| {
            let mut v = (m.pos - f.pos).flat();
            if let Who::Foe(q) = m.who {
                if let Some(e) = self.foe(q) {
                    v -= if e.focus == Who::Man(0) && e.c.taunt.0 == Who::None { 4.0 } else { 0.0 } + (1.0 - e.c.hp / e.c.max) * 6.0 + if e.c.marked > 0.0 { 5.0 } else { 0.0 };
                    if f.is("mage") && e.kind().is_some_and(|k| k.keep > 0.0) {
                        v -= 3.0;
                    }
                }
            }
            (v, m)
        }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|b| b.1)
    }
    /// What a companion or an adventurer does. Gives where to walk.
    fn think_for(&mut self, id: u32, dt: f32) -> Option<Vec3> {
        let f = self.m(id);
        let (time, pos) = (self.time, f.pos);
        if f.in_bout {
            let m = self.mark(f.rogue)?;
            let skill = f.skill;
            return self.duelist(id, m, dt, skill, true);
        }
        let own = f.rival.is_some() && f.rogue == Who::None;
        let enemy = f.rogue != Who::None;
        let slot = f.mate.unwrap_or(0) % 2;
        let (lead, lead_yaw, riding) = if own { (f.hop_goal, 0.0, false) } else { (self.men[0].pos, self.men[0].yaw, self.men[0].mount.is_some()) };
        let old = self.mark(f.foe);
        let foe = if enemy {
            let m = self.mark(f.rogue).filter(|m| (m.pos - pos).flat() < 60.0);
            if m.is_none() {
                self.mm(id).done = true;
            }
            m
        } else if own {
            if f.life < f.max * 0.3 {
                self.mm(id).shy = time + 14.0;
            }
            let f = self.m(id);
            let far = if f.follow > time { 22.0 } else { 14.0 };
            if f.shy > time {
                None
            } else if let Some(m) = old.filter(|m| (m.pos - pos).flat() < 26.0) {
                Some(m)
            } else {
                let l: Vec<Mark> = self.foes.iter().filter(|a| a.kind().is_some_and(|k| !k.boss) && !a.c.dead && a.c.active && (a.c.pos - pos).flat() < if a.state == State::Fight { far + 4.0 } else { far }).filter_map(|a| self.mark(a.who())).collect();
                self.best_foe(id, l)
            }
        } else if let Some(m) = old.filter(|m| (m.pos - lead).flat() < 28.0) {
            Some(m)
        } else {
            let (aim, calm) = (self.men[0].target, self.men[0].calm);
            let l: Vec<Mark> = self.foes.iter().filter(|a| !a.c.dead && a.c.active && !matches!(a.sort, Sort::Dummy(_)) && (a.fighting() && (a.c.pos - lead).flat() < 24.0 || a.who() == aim && calm < 3.0)).filter_map(|a| self.mark(a.who())).collect();
            self.best_foe(id, l)
        };
        self.mm(id).foe = foe.map_or(Who::None, |m| m.who);
        let d = (lead - pos).flat();
        let a = lead_yaw + if slot == 1 { 0.7 } else { -0.7 };
        let mut to = lead - Vec3::heading(a) * if own { 0.0 } else { 2.8 };
        let mut stop = 0.9;
        // no teleporting: they run to catch up, ride when you ride, and go home if they lose you
        self.mm(id).hurry = foe.is_none() && d > if own { 60.0 } else { 7.0 };
        if self.m(id).mate.is_some() && !enemy {
            let f = self.m(id);
            if riding && d > 5.0 && f.mount.is_none() && foe.is_none() && f.alive {
                self.mount(id, 0);
            } else if f.mount.is_some() && (!riding && d < 7.0 || foe.is_some()) {
                self.dismount(id);
            }
            let f = self.mm(id);
            f.lost_t = if d > 150.0 { f.lost_t + dt } else { 0.0 };
            if f.lost_t > 30.0 {
                let (n, i) = (f.name.clone(), f.mate.unwrap());
                self.tell(format!("{n} lost track of you and went back to the Guild."));
                f_home(self, i);
                return None;
            }
        }
        let r = [self.rng.f(), self.rng.f(), self.rng.f()];
        let cls = self.m(id).cls.id;
        if let Some(m) = foe {
            let y = (m.pos - pos).yaw();
            let l = (m.pos - pos).flat() - m.r;
            let melee = matches!(cls, "knight" | "swordsman" | "smith");
            let big = matches!(m.who, Who::Foe(q) if self.foe(q).is_some_and(|e| matches!(e.sort, Sort::Dragon(_))));
            let f = self.mm(id);
            (f.aim_yaw, f.target, f.aim_at) = (y, m.who, m.pos + m.vel * (l / 45.0).clamp(0.0, 0.5) + v3(0., m.height * 0.5, 0.));
            let side = if slot == 1 { 1.0 } else { -1.0 };
            let across = v3(y.cos(), 0., -y.sin()) * side;
            if melee {
                to = m.pos;
                stop = m.r + 1.5;
            } else {
                let keep = if big { 17.0 } else { 9.0 };
                if l < keep * 0.55 {
                    to = pos - Vec3::heading(y) * 4.0;
                } else if l < keep * 1.5 {
                    to = pos + across * 2.0;
                    stop = if r[0] < 0.5 { 3.0 } else { 0.5 };
                } else {
                    to = m.pos;
                }
                if big && turn(self.yaw_of(m.who), (pos - m.pos).yaw()).abs() < 0.5 {
                    to = pos + across * 6.0;
                    stop = 0.1;
                }
            }
            self.mm(id).brain -= dt * if own { 1.3 } else { 1.0 };
            if self.m(id).brain <= 0.0 {
                self.mm(id).brain = 0.4;
                let ready = |s: &Play, k: &str| {
                    let f = s.m(id);
                    s.skill_at(id, k).is_some_and(|q| f.cd.get(k).is_none_or(|c| *c <= 0.0) && f.res >= f.spell_cost(q.1.cost))
                };
                let wind = match m.who {
                    Who::Foe(q) => self.foe(q).and_then(|e| e.atk.as_ref()).is_some_and(|a| a.t > a.hit - 0.3),
                    Who::Man(q) => self.m(q).action.as_ref().is_some_and(|a| a.t < 0.25),
                    _ => false,
                };
                let busy = self.m(id).busy();
                let group = self.round(id, pos, 14.0).len();
                if wind && l < 4.0 && r[0] < 0.4 && !busy && cls != "knight" {
                    self.mm(id).wish = Some(v3(y.cos(), 0., -y.sin()) * if r[1] < 0.5 { 1.0 } else { -1.0 });
                    self.tap(id, if cls == "swordsman" && r[2] < 0.5 { "rmb" } else { "dodge" });
                } else {
                    match cls {
                        "hunter" if l < 28.0 => {
                            if self.m(id).draw.is_some() {
                                self.release(id, "lmb");
                            } else if ready(self, "c") && m.boss {
                                self.tap(id, "c");
                            } else if ready(self, "rmb") && r[1] < 0.3 {
                                self.tap(id, "rmb");
                            } else if ready(self, "q") && r[2] < 0.1 {
                                self.tap(id, "q");
                            } else {
                                self.press(id, "lmb");
                                self.mm(id).brain = 0.8;
                            }
                        }
                        "mage" if l < 22.0 => {
                            self.mm(id).brain = 0.7;
                            let hurt = self.men.iter().filter(|q| q.alive && q.helper.is_none() && q.rogue == Who::None && q.life < q.max * 0.72 && (q.pos - pos).flat() < 24.0).min_by(|a, b| (a.life / a.max).total_cmp(&(b.life / b.max))).map(|q| q.id);
                            if let (Some(q), true, false) = (hurt, self.m(id).mend_t < time, enemy) {
                                self.mm(id).mend_t = time + 5.5;
                                self.act(id, "", &RAISE, Do { lock: 0.6, speed: 1.4, ..Default::default() });
                                let n = self.m(q).max * 0.2;
                                self.heal(q, n, false);
                                let p = self.m(q).pos;
                                self.snd("heal", Some(p), 1.0);
                                self.rune(p, 1.6, 0xa6d98f, 1.0, Paint::Magic, 0.8);
                                for _ in 0..6 {
                                    self.fx.icon(p + v3(0., 1., 0.), Shape::Cross, 0xa6d98f, Icon { size: 0.4, spread: 0.7, life: 0.9, ..Default::default() });
                                }
                            } else if ready(self, "z") && l < 5.0 {
                                self.tap(id, "z");
                            } else if ready(self, "x") && r[0] < if enemy { 0.3 } else { 0.08 } {
                                self.tap(id, "x");
                            } else if ready(self, "rmb") && r[1] < 0.4 {
                                self.tap(id, "rmb");
                            } else {
                                self.tap(id, "lmb");
                            }
                        }
                        "alchemist" if l < 22.0 => {
                            self.mm(id).brain = 0.75;
                            let low = self.m(id).life < self.m(id).max * 0.5;
                            let k = if r[0] < 0.3 { "rmb" } else if low && ready(self, "z") { "z" } else if ready(self, "q") && r[1] < 0.2 { "q" } else { "lmb" };
                            self.tap(id, k);
                        }
                        "swordsman" | "smith" => {
                            if l < 3.0 {
                                let k = if r[0] < 0.2 && ready(self, "x") { "x" } else if r[0] < 0.3 && ready(self, "q") { "q" } else { "lmb" };
                                self.tap(id, k);
                            } else if ready(self, "z") && l < 10.0 {
                                self.tap(id, "z");
                            }
                        }
                        "knight" => {
                            if ready(self, "c") && (group > 2 || m.boss) {
                                self.tap(id, "c");
                            } else if l < 3.0 {
                                self.tap(id, if ready(self, "x") && (group > 2 || enemy && r[0] < 0.3) { "x" } else { "lmb" });
                            } else if ready(self, "z") && l < 9.0 && l > 4.0 {
                                self.tap(id, "z");
                            }
                            if wind && r[1] < 0.6 {
                                self.mm(id).held.insert("rmb", 0.0);
                            } else {
                                self.mm(id).held.remove("rmb");
                            }
                        }
                        _ => {}
                    }
                }
            }
        } else {
            let f = self.mm(id);
            f.target = Who::None;
            f.held.remove("rmb");
            if f.draw.take().is_some() {
                f.held.remove("lmb");
                f.stop();
            }
            f.anger = (f.anger - dt * 0.01).max(0.0);
        }
        // a flask when it gets tight
        let f = self.m(id);
        if !enemy && f.life < f.max * 0.35 && !f.busy() && f.sip < time {
            let n = f.max * 0.35;
            self.mm(id).sip = time + 26.0;
            self.act(id, "", &EAT, Do { walk: 0.6, lock: 0.5, speed: 1.6, ..Default::default() });
            self.heal(id, n, false);
            self.snd("bubble", Some(pos), 1.0);
        }
        // out of the rings on the ground before they go off
        if !enemy && cls != "knight" {
            if let Some(h) = self.hazards.iter().find(|h| h.2 > time && (h.0 - pos).flat() < h.1 + 0.9).copied() {
                let y = if (h.0 - pos).flat() < 0.3 { self.m(id).yaw + PI } else { (pos - h.0).yaw() };
                let v = Vec3::heading(y);
                self.mm(id).wish = Some(v);
                if h.2 - time < 0.45 && !self.m(id).busy() && self.m(id).cd.get("dodge").is_none_or(|c| *c <= 0.0) {
                    self.tap(id, "dodge");
                }
                return Some(v);
            }
        }
        // with nobody to fight one keeps the leader company, or goes about one's own errands
        if foe.is_none() && !enemy {
            if self.m(id).busy() && self.m(id).action.as_ref().is_some_and(|a| a.still) {
                return None;
            }
            if self.m(id).mate.is_some() || own && self.m(id).follow > time {
                return self.tag_along(id, dt);
            }
            if own {
                return self.amble(id, dt);
            }
        }
        let mut go = to;
        if let Some(m) = foe {
            if !matches!(cls, "knight" | "swordsman" | "smith") && self.m(id).draw.is_none() && !self.w.ways.clear(&self.w.solids, pos, m.pos, true) {
                go = m.pos;
            }
        }
        let v = v3(go.x - pos.x, 0., go.z - pos.z);
        let l = v.len();
        if l > 2.5 {
            let mut n = std::mem::take(&mut self.mm(id).nav);
            let y = self.w.ways.steer(&self.w.solids, &mut n, pos, go, dt);
            self.mm(id).nav = n;
            return Some(Vec3::heading(y));
        }
        (l > stop).then(|| v * ((l / 2.5).min(1.0) / l))
    }
    pub fn party_update(&mut self, dt: f32) {
        self.rivals_update(dt);
        self.judge(dt);
        if self.men.iter().any(|f| f.mate == Some(2) && f.alive && f.rogue == Who::None) {
            self.men[0].buffs.insert("bryn", 0.3);
        }
        for id in self.men.iter().skip(1).map(|f| f.id).collect::<Vec<_>>() {
            if !self.men.iter().any(|f| f.id == id) {
                continue;
            }
            if self.m(id).peer.is_some() {
                self.remote(id, dt);
                continue;
            }
            let f = self.mm(id);
            if f.leave > 0.0 {
                f.leave -= dt;
                if f.leave <= 0.0 {
                    f.gone = true;
                    let p = f.pos;
                    self.fx.puff(p + v3(0., 1., 0.), &[0xd8cfbf], Cloud { n: 10, size: 0.4, speed: 1.5, ..Default::default() });
                    continue;
                }
            }
            if self.m(id).helper.is_some() {
                self.fighter(id, dt);
                continue;
            }
            if self.buddy == Some(id) {
                // the land is only awake around the first player
                let (p, q) = (self.men[0].pos, self.m(id).pos);
                if (p - q).flat() > 95.0 && self.bout.is_none() {
                    self.place(id, p.x + 1.5, p.z);
                    self.tell("Sora had to run to catch up.");
                }
                self.fighter(id, dt);
                continue;
            }
            let wish = if self.m(id).alive && self.m(id).leave <= 0.0 { self.think_for(id, dt) } else { None };
            if !self.men.iter().any(|f| f.id == id) {
                continue;
            }
            self.mm(id).wish = wish;
            self.fighter(id, dt);
            let f = self.mm(id);
            f.rogue_t -= dt;
            let over = f.rogue != Who::None && !f.in_bout && (f.done || f.gone);
            if over {
                if let Some(i) = f.mate {
                    let n = f.name.clone();
                    self.tell(format!("{n} storms off to the Guild. An apology might help."));
                    self.send_home(i, true);
                } else if f.rival.is_some() {
                    (f.rogue, f.anger, f.done, f.gone) = (Who::None, 0.0, false, false);
                }
            }
        }
        let mine: Vec<u32> = self.men.iter().filter(|f| f.gone && f.id != 0).map(|f| f.id).collect();
        for r in &mut self.lives {
            if r.f.is_some_and(|f| mine.contains(&f)) {
                r.f = None;
            }
        }
        self.men.retain(|f| f.id == 0 || !f.gone);
    }

    // ---------- horses ----------
    pub fn mount(&mut self, id: u32, colour: usize) {
        let m = self.a.models.get("horse");
        let f = self.mm(id);
        if f.mount.is_some() || !f.alive || f.busy() || f.air > 0.0 {
            return;
        }
        f.mount = Some(Box::new(Puppet::new(m, colour, 1.0, 0.3)));
        f.guard = 0.0;
        f.held.clear();
        f.draw = None;
        let p = f.pos;
        self.snd("neigh", Some(p), 1.0);
        self.fx.puff(p, &[0xcbb99c], Cloud { n: 12, size: 0.45, speed: 2.0, ..Default::default() });
    }
    /// Call the horse, or get off it.
    pub fn ride(&mut self) {
        if self.men[0].mount.is_some() {
            return self.dismount(0);
        }
        let Some(h) = HORSES.iter().find(|h| h.id == self.s.word("horse")) else {
            return self.tell("You have no horse. Fenna sells them at Hoof & Halter, by the east gate.");
        };
        let p = &self.men[0];
        if hall_at(p.pos.x, p.pos.z).is_some() || indoors(p.pos.x, p.pos.z).is_some() || p.pos.x > DEPTH {
            return self.tell(format!("{} does not do indoors.", h.name));
        }
        if p.calm < 2.0 || p.busy() || !p.alive {
            return self.tell(format!("{} waits until the shouting stops.", h.name));
        }
        self.mount(0, h.colour);
    }

    // ---------- the ring ----------
    fn begin_bout(&mut self, a: u32, b: u32, at: (Vec3, f32), floor: f32, kind: Match) {
        for (id, z, o) in [(a, 7.0, b), (b, -7.0, a)] {
            self.dismount(id);
            let p = at.0 + v3(0., 0., z * at.1 / 15.0);
            self.place(id, p.x, p.z);
            let f = self.mm(id);
            f.immune = 1.6;
            f.yaw = if z > 0.0 { PI } else { 0.0 };
            f.alive = true;
            f.life = f.max;
            f.res = if f.cls.res_start >= 0.0 { f.cls.res_start } else { f.pool };
            f.cd.clear();
            (f.burn, f.sick, f.slow, f.stun) = (0.0, 0.0, 0.0, 0.0);
            f.in_bout = true;
            f.mind = Default::default();
            if id != 0 {
                f.rogue = Who::Man(o);
            }
        }
        if a == 0 || b == 0 {
            self.view.yaw = self.men[0].yaw;
            self.view.pitch = -0.16;
        }
        self.bout = Some(Bout { two: [a, b], floor, ring: at, kind });
        self.snd("horn", Some(at.0), 0.8);
        if at.1 > 14.0 {
            self.snd("crowd", Some(at.0), 1.0);
        }
    }
    fn arena(&self) -> (Vec3, f32) {
        (v3(ARENA.0, self.height(ARENA.0, ARENA.1), ARENA.1), ARENA.2)
    }
    /// A duel against one of the champions on the wall.
    pub fn duel(&mut self, i: usize) {
        if self.ring_taken() {
            return;
        }
        let c = &CHAMPIONS[i];
        let k = class(c.cls).hp;
        let id = self.recruit(c.name, c.cls, c.lv, (170.0 + c.lv as f32 * 62.0) * k, 0.7 + c.lv as f32 * 0.11);
        self.mm(id).skill = c.skill;
        self.shout(c.name, c.line);
        let at = self.arena();
        self.begin_bout(id, 0, at, 0.0, Match::Duel(i));
        self.mm(id).immune = 2.5;
    }
    /// A friendly fight in the training yard. Nobody dies, and it teaches more than any dummy.
    pub fn spar_with(&mut self, i: usize) {
        let c = &PARTNERS[i];
        let lv = (self.s.level() as i32 + c.gap).max(1) as u32;
        let k = class(c.cls).hp;
        let id = self.recruit(c.name, c.cls, lv, (260.0 + lv as f32 * 62.0) * k, 0.5 + lv as f32 * 0.08);
        self.mm(id).skill = c.skill;
        let t = self.pick(&["“Whenever you are ready. That was a trick. Now.”", "“Guard up. Eyes open. Again until it is easy.”", "“Hit me like you mean it.”"]);
        self.shout(c.name, t);
        let p = v3(yard::YARD[0], self.height(yard::YARD[0], yard::YARD[1]), yard::YARD[1] - 2.0);
        self.begin_bout(id, 0, (p, 11.0), 0.14, Match::Spar(i));
    }
    fn hold(&mut self, i: usize) -> u32 {
        self.borrow(i);
        self.lives[i].busy = true;
        if let Some(f) = self.lives[i].f {
            return f;
        }
        let a = self.arena().0;
        self.embody(i, a.x, a.z)
    }
    /// How well an opponent plays their class, 0 to 1.
    fn wile(&self, i: usize) -> f32 {
        (0.5 + self.elo(Some(i)) / 3600.0 + self.rival_level(i) as f32 * 0.006).clamp(0.5, 0.97)
    }
    /// Challenge another adventurer. It counts in the ranking.
    pub fn challenge(&mut self, i: usize, cup: Option<usize>) {
        if self.ring_taken() || self.engaged(i) {
            return;
        }
        let f = self.hold(i);
        self.mm(f).skill = self.wile(i);
        self.shout(RIVALS[i].name, format!("“{}”", RIVALS[i].line));
        let at = self.arena();
        self.begin_bout(f, 0, at, 0.0, cup.map_or(Match::Challenge(i), Match::Cup));
        if cup.is_some() {
            self.cup_foe = Some(i);
        }
    }
    /// Two adventurers meet while you look on. Betting is allowed.
    pub fn watch(&mut self, a: usize, b: usize, bet: Option<(usize, u32)>) {
        if self.ring_taken() || self.engaged(a) || self.engaged(b) {
            // the stake goes back into the pocket it came from
            self.s.add("gold", bet.map_or(0.0, |b| b.1 as f64));
            return;
        }
        let (x, y) = (self.hold(a), self.hold(b));
        self.mm(x).skill = self.wile(a);
        self.mm(y).skill = self.wile(b);
        let at = self.arena();
        self.begin_bout(x, y, at, 0.0, Match::Watch(a, b, bet));
    }
    /// Eight fighters, three rounds. The matches you are not in are settled by rating.
    pub fn tournament(&mut self) {
        if self.ring_taken() {
            return;
        }
        let mine = self.elo(None);
        let mut l: Vec<usize> = (0..RIVALS.len()).collect();
        l.sort_by(|a, b| (self.elo(Some(*a)) - mine).abs().total_cmp(&(self.elo(Some(*b)) - mine).abs()));
        l.truncate(7);
        for i in (1..l.len()).rev() {
            let j = self.rng.below(i + 1);
            l.swap(i, j);
        }
        self.cup = l;
        self.cup_round(0);
    }
    fn cup_round(&mut self, n: usize) {
        let l = std::mem::take(&mut self.cup);
        let Some(opp) = l.first().copied() else { return };
        let mut rest = Vec::new();
        for q in l[1..].chunks(2) {
            rest.push(if q.len() == 2 { self.simulate(q[0], q[1]) } else { q[0] });
        }
        self.tell(if rest.is_empty() { "Everybody is watching.".into() } else { format!("Elsewhere: {} {} through.", rest.iter().map(|r| RIVALS[*r].name).collect::<Vec<_>>().join(", "), if rest.len() > 1 { "go" } else { "goes" }) });
        self.cup = rest;
        let name = ["Quarter-final", "Semi-final", "Final"][n];
        let me = self.s.name.clone();
        self.shout(name, format!("{me} against {}", RIVALS[opp].name));
        self.challenge(opp, Some(n));
    }
    fn simulate(&mut self, a: usize, b: usize) -> usize {
        let k = self.rng.range(-60.0, 60.0);
        let r = self.rng.f();
        let (w, l) = if r < odds(self.elo(Some(a)) + k, self.elo(Some(b))) { (a, b) } else { (b, a) };
        self.settle_match(Some(w), Some(l));
        w
    }
    fn judge(&mut self, dt: f32) {
        self.hold_ring();
        if self.next_cup.0 > 0.0 {
            self.next_cup.0 -= dt;
            if self.next_cup.0 <= 0.0 {
                let n = self.next_cup.1;
                self.cup_round(n);
            }
        }
        if self.again.0 > 0.0 {
            self.again.0 -= dt;
            if self.again.0 <= 0.0 {
                self.versus_round();
            }
        }
        let Some(b) = &self.bout else { return };
        let (two, floor, ring, kind) = (b.two, b.floor, b.ring, b.kind);
        let low = |s: &Play, id: u32| {
            let f = s.m(id);
            !f.alive || f.life < f.max * floor
        };
        let out = two.contains(&0) && (self.men[0].pos - ring.0).flat() > ring.1 + 7.0;
        let lost = if low(self, two[0]) { two[0] } else if low(self, two[1]) { two[1] } else if out { 0 } else { return };
        let won = if lost == two[0] { two[1] } else { two[0] };
        let away = out && !low(self, 0);
        for (id, o) in [(two[0], two[1]), (two[1], two[0])] {
            if id != 0 && self.buddy != Some(id) {
                self.verdict(id, Who::Man(o), id == won);
            }
        }
        self.bout = None;
        for id in two {
            let f = self.mm(id);
            (f.in_bout, f.rogue, f.guard, f.draw) = (false, Who::None, 0.0, None);
            f.held.clear();
            f.mind = Default::default();
            if id != 0 || f.alive || floor > 0.0 {
                f.alive = true;
                f.stop();
                f.life = f.life.max((f.max * 0.5).round());
            }
            f.immune = 2.0;
            (f.burn, f.sick) = (0.0, 0.0);
        }
        self.shots.clear();
        self.zones.clear();
        self.snd("crowd", Some(ring.0), 2.0);
        if lost == 0 && self.lost.is_none() {
            self.lost = Some(("You have lost", 0.0));
        }
        self.settle_bout(kind, won, lost, away, two);
    }
    fn settle_bout(&mut self, kind: Match, won: u32, lost: u32, away: bool, two: [u32; 2]) {
        let mine = won == 0;
        let other = if two[0] == 0 { two[1] } else { two[0] };
        match kind {
            Match::Friends => {
                self.again.1[if mine { 0 } else { 1 }] += 1;
                let [a, b] = self.again.1;
                if a.max(b) < 2 {
                    self.again.0 = 1.8;
                } else {
                    self.snd("quest", None, 1.0);
                    let n = if a > b { self.s.name.clone() } else { "Sora".into() };
                    self.notice("The Arena", &[format!("{n} wins {} to {}.", a.max(b), a.min(b))]);
                }
            }
            Match::Duel(i) => {
                let c = &CHAMPIONS[i];
                self.mm(other).leave = 3.5;
                if !mine {
                    return self.tell(if away { "You left the ring. The duel is over.".into() } else { format!("{} wins. No shame, and no fee.", c.name) });
                }
                let first = self.s.u("arena") <= i as u32;
                if first {
                    self.s.set("arena", (i + 1) as f64);
                }
                let gold = if first { c.prize } else { (c.prize as f32 * 0.3).round() as u32 };
                self.s.add("gold", gold as f64);
                self.earn((c.prize as f32 * if first { 0.8 } else { 0.3 }).round() as u32);
                self.snd("quest", None, 1.0);
                let t = self.pick(&["“What a fight!”", "“The crowd goes wild!”", "“Somebody fetch a broom!”"]);
                self.shout("Magnus", t);
                self.tell(format!("{} is beaten. {gold} gold{}.", c.name, if first { " and a place on the wall of champions" } else { "" }));
            }
            Match::Spar(i) => {
                self.mm(other).leave = 1.6;
                let c = &PARTNERS[i];
                let lv = (self.s.level() as i32 + c.gap).max(1) as u32;
                self.earn(if mine { 40 + lv * 9 } else { 20 + lv * 4 });
                let what = self.pick(&["footwork", "humility", "timing", "the ground"]);
                self.tell(if mine { format!("{} yields. You learned a lot.", c.name) } else { format!("{} stops at the last moment. You learned a lot, mostly about {what}.", c.name) });
                if mine {
                    self.s.add(&format!("spars.{i}"), 1.0);
                } else {
                    self.lost = None;
                }
            }
            Match::Challenge(i) | Match::Cup(i) => {
                let cup = matches!(kind, Match::Cup(_));
                let r = if cup { self.cup_foe.unwrap_or(i) } else { i };
                let d = if mine { self.settle_match(None, Some(r)) } else { self.settle_match(Some(r), None) };
                self.s.add(if mine { "duels.w" } else { "duels.l" }, 1.0);
                let lv = self.rival_level(r);
                let gold = if mine { 40 + lv * 14 } else { 0 };
                self.s.add("gold", gold as f64);
                self.earn(if mine { 60 + lv * 22 } else { 25 });
                self.snd(if mine { "quest" } else { "page" }, None, 1.0);
                let t = if mine { self.pick(&["“Good. Again some day. Soon.”", "“How did you … never mind. Well fought.”"]) } else { self.pick(&["“You will get there. Not today.”", "“I saw that coming. I see most things coming.”"]) };
                self.shout(RIVALS[r].name, t);
                self.tell(format!("{}{}.", if away { "Out of the ring. " } else { "" }, if mine { format!("You win: +{d} rating, {gold} gold") } else { format!("You lose {d} rating") }));
                self.lives[r].busy = false;
                self.lives[r].t = 0.0;
                if !cup {
                    return self.store();
                }
                let name = ["quarter-final", "semi-final", "final"][i];
                if !mine {
                    let g = [0, 60, 200][i];
                    self.s.add("gold", g as f64);
                    self.cup.clear();
                    self.tell(format!("Out in the {name}.{}", if g > 0 { format!(" {g} gold for the trouble.") } else { String::new() }));
                } else if i == 2 {
                    let lv = self.s.level();
                    let g = 500 + lv * 45;
                    self.s.add("gold", g as f64);
                    let n = self.s.add("cups", 1.0);
                    self.earn(700 + lv * 60);
                    self.notice("Champion of the cup", &[format!("Three wins. {g} gold and a cup that leaks."), format!("Cups won: {n}.")]);
                } else {
                    let m = self.men[0].max;
                    self.men[0].life = m;
                    self.next_cup = (4.2, i + 1);
                }
            }
            Match::Watch(a, b, bet) => {
                let (r, l) = if won == two[0] { (a, b) } else { (b, a) };
                self.settle_match(Some(r), Some(l));
                for i in [a, b] {
                    self.lives[i].busy = false;
                    self.lives[i].t = 0.0;
                }
                let n = RIVALS[r].name;
                if let Some((on, g)) = bet {
                    let hit = on == r;
                    if hit {
                        self.s.add("gold", g as f64 * 2.0);
                    }
                    self.snd(if hit { "coin" } else { "deny" }, None, 1.0);
                    self.tell(if hit { format!("{n} wins, and so do you: {} gold.", g * 2) } else { format!("{n} wins. Your {g} gold belongs to Magnus now.") });
                } else {
                    self.tell(format!("{n} beats {}.", RIVALS[l].name));
                }
                self.shout("Magnus", format!("“{}!”", n.to_uppercase()));
            }
        }
        let _ = lost;
        self.store();
    }

    // ---------- the other adventurers ----------
    pub fn elo(&self, i: Option<usize>) -> f32 {
        match i {
            Some(i) => {
                let v = self.s.f(&format!("rival.{i}.elo"));
                if v == 0.0 { 880.0 + RIVALS[i].lv as f32 * 22.0 } else { v }
            }
            None => {
                let v = self.s.f("elo");
                if v == 0.0 { 900.0 } else { v }
            }
        }
    }
    fn set_elo(&mut self, i: Option<usize>, v: f32) {
        self.s.set(&i.map_or("elo".into(), |i| format!("rival.{i}.elo")), v.max(100.0).round() as f64);
    }
    pub fn rival_level(&self, i: usize) -> u32 {
        RIVALS[i].lv + self.s.u(&format!("rival.{i}.up"))
    }
    /// The winner takes points from the loser. `None` is you.
    fn settle_match(&mut self, w: Option<usize>, l: Option<usize>) -> i32 {
        let (a, b) = (self.elo(w), self.elo(l));
        let d = (36.0 * (1.0 - odds(a, b))).round();
        self.set_elo(w, a + d);
        self.set_elo(l, b - d);
        if let Some(i) = w {
            self.s.add(&format!("rival.{i}.w"), 1.0);
            self.grow(i, 30.0);
        }
        if let Some(i) = l {
            self.s.add(&format!("rival.{i}.l"), 1.0);
            self.grow(i, 18.0);
        }
        d as i32
    }
    pub(super) fn grow(&mut self, i: usize, xp: f32) {
        let k = format!("rival.{i}.xp");
        let mut v = self.s.f(&k) + xp;
        loop {
            let lv = self.rival_level(i);
            let need = 90.0 + lv as f32 * 55.0;
            if v < need || lv >= 45 {
                break;
            }
            v -= need;
            self.s.add(&format!("rival.{i}.up"), 1.0);
            if let Some(id) = self.lives[i].f.filter(|id| self.men.iter().any(|m| m.id == *id)) {
                // stronger at once, and not only the next time one meets
                let (life, might, t) = Play::strength(i, lv + 1);
                let f = self.mm(id);
                f.life = (f.life / f.max * life).max(life * 0.8).min(life);
                (f.max, f.might, f.level, f.tiers) = (life, might, lv + 1, [t, t]);
                let p = self.m(id).pos;
                self.fx.pillar(p, 1.0, 6.0, 0xf0d27a, 0.8);
                self.snd("level", Some(p), 0.6);
                self.popup(p, format!("Level {}", lv + 1), "gold");
            }
        }
        self.s.set(&k, v as f64);
    }
    pub fn activity(&self, i: usize) -> &'static str {
        match self.lives[i].task {
            "train" => "training in the Yard",
            "arena" => "at the arena",
            "hunt" => "out hunting",
            "camp" => "scouting a warcamp",
            "bivouac" => "camping in the wild",
            "stroll" => "walking about town",
            _ => "resting at the Guild",
        }
    }
    /// Life, force and gear of an adventurer at a level.
    fn strength(i: usize, lv: u32) -> (f32, f32, usize) {
        (((140.0 + lv as f32 * 34.0) * class(RIVALS[i].cls).hp).round(), 0.7 + lv as f32 * 0.11, (lv as usize / 5).min(9))
    }
    fn embody(&mut self, i: usize, x: f32, z: f32) -> u32 {
        let (r, lv) = (&RIVALS[i], self.rival_level(i));
        let (life, might, _) = Play::strength(i, lv);
        let id = self.recruit(r.name, r.cls, lv, life, might);
        self.place(id, x, z);
        let f = self.mm(id);
        f.rival = Some(i);
        f.immune = 0.0;
        f.hop_goal = f.pos;
        self.lives[i].f = Some(id);
        id
    }
    /// Puts an adventurer somewhere with a task, for testing.
    pub fn summon(&mut self, i: usize, at: Vec3, task: &'static str) {
        if let Some(id) = self.lives[i].f.take() {
            self.men.retain(|m| m.id != id);
        }
        self.embody(i, at.x, at.z);
        let l = &mut self.lives[i];
        (l.task, l.goal, l.t, l.x, l.z) = (task, Some((at.x, at.z)), 600.0, at.x, at.z);
    }
    pub fn enroll(&mut self) {
        self.lives = (0..RIVALS.len()).map(|i| {
            let a = i as f32 / RIVALS.len() as f32 * TAU;
            Life { task: "rest", x: 6.0 + a.sin() * 6.0, z: 50.0 + a.cos() * 5.0, goal: None, t: self.rng.range(10.0, 60.0), k: 0.0, dull: 0.0, busy: false, f: None, carve: None, spoils: 0, out: 0.0 }
        }).collect();
    }
    /// Where to now? A strong adventurer goes farther away.
    fn plan(&mut self, i: usize) {
        let lv = self.rival_level(i) as f32;
        let w: [(&'static str, f32); 6] = if self.night > 0.6 { [("rest", 6.0), ("stroll", 1.0), ("train", 0.5), ("arena", 0.5), ("hunt", 0.5), ("camp", 0.0)] } else { [("rest", 1.0), ("train", 2.0), ("arena", 1.6), ("hunt", 4.0), ("stroll", 1.4), ("camp", if lv > 10.0 { 1.2 } else { 0.0 })] };
        let mut q = self.rng.f() * w.iter().map(|w| w.1).sum::<f32>();
        let mut task = "rest";
        for (n, v) in w {
            q -= v;
            if q < 0.0 {
                task = n;
                break;
            }
        }
        let r = [self.rng.f(), self.rng.f(), self.rng.range(70.0, 190.0)];
        let goal = match task {
            "train" => (yard::YARD[0] - 9.0 + r[0] * 18.0, yard::YARD[1] - 2.0 + r[1] * 5.0),
            "arena" => {
                let a = 2.4 + r[0] * 1.5;
                (ARENA.0 + a.sin() * 20.0, ARENA.1 + a.cos() * 20.0)
            }
            "stroll" => (-14.0 + r[0] * 28.0, -6.0 + r[1] * 36.0),
            "camp" => {
                let l: Vec<&Camp> = CAMPS.iter().filter(|c| c.x.hypot(c.z) < 520.0).collect();
                let c = l[self.rng.below(l.len())];
                let a = (-c.x as f32).atan2(-c.z as f32);
                (c.x as f32 + a.sin() * (c.r as f32 + 32.0), c.z as f32 + a.cos() * (c.r as f32 + 32.0))
            }
            "hunt" => {
                let l: Vec<&Lair> = LAIRS.iter().filter(|q| q.camp.is_empty() && fit(q.kind) <= lv && fit(q.kind) >= lv.min(9.0) - 7.0 && q.x.hypot(q.z) < 300.0 + lv * 14.0).collect();
                if l.is_empty() { (-14.0, 43.0) } else { let q = l[self.rng.below(l.len())]; (q.x, q.z) }
            }
            // by the tables in the Guild
            _ => (-18.0 + r[0] * 7.5, 38.5 + r[1] * 8.0),
        };
        let l = &mut self.lives[i];
        (l.task, l.goal, l.t) = (task, Some(goal), r[2]);
    }
    fn rivals_update(&mut self, dt: f32) {
        let hero = self.men[0].pos;
        for i in 0..self.lives.len() {
            if self.lives[i].busy || self.looked_after(i) {
                continue;
            }
            let camping = self.bivouacs.iter().find(|b| b.who == i).map(|b| (b.fire.x, b.fire.z));
            if camping.is_none() {
                self.lives[i].t -= dt;
                if self.lives[i].goal.is_none() || self.lives[i].t < 0.0 || self.lives[i].task == "bivouac" {
                    self.plan(i);
                }
            }
            let (gx, gz) = camping.or(self.lives[i].goal).unwrap();
            if let Some(id) = self.lives[i].f {
                if !self.men.iter().any(|f| f.id == id) {
                    self.lives[i].f = None;
                    continue;
                }
                let f = self.m(id);
                let (p, follow, rogue) = (f.pos, f.follow > self.time, f.rogue != Who::None);
                (self.lives[i].x, self.lives[i].z) = (p.x, p.z);
                if self.eyes(p) > 125.0 && !rogue {
                    self.men.retain(|f| f.id != id);
                    self.lives[i].f = None;
                    continue;
                }
                let g = if follow { hero + v3(2., 0., 2.) } else { v3(gx, p.y, gz) };
                if camping.is_none() {
                    self.mm(id).hop_goal = g;
                }
                if self.carves(i, id, dt) || camping.is_some() {
                    continue;
                }
                if !follow && (g - p).flat() < 3.0 {
                    self.pastime(i, id, dt);
                }
                // out in the wild one stays the night there, and after a long hunt one catches one's breath
                let wild = matches!(self.lives[i].task, "hunt" | "camp") && haven(p.x, p.z) > 18.0 && !follow && !rogue;
                self.lives[i].out = if wild { self.lives[i].out + dt } else { (self.lives[i].out - dt * 2.0).max(0.0) };
                let f = self.m(id);
                let quiet = f.foe == Who::None && f.calm > 4.0 && !f.busy() && f.alive;
                let late = self.night > 0.42;
                if wild && quiet && (late || self.lives[i].out > 150.0) && self.rng.f() < dt * 0.5 && self.bivouac(i, late) {
                    self.lives[i].out = 0.0;
                }
            } else {
                let l = &mut self.lives[i];
                let d = v3(gx - l.x, 0., gz - l.z);
                let (len, task) = (d.len(), l.task);
                if len > 3.0 {
                    let k = (5.4 * dt).min(len) / len;
                    l.x += d.x * k;
                    l.z += d.z * k;
                } else if task == "hunt" || task == "camp" {
                    let lv = self.rival_level(i) as f32;
                    self.grow(i, dt * (1.6 + lv * 0.12));
                    // the same nights are spent out there when nobody looks
                    if camping.is_none() && self.night > 0.42 && haven(self.lives[i].x, self.lives[i].z) > 18.0 && self.rng.f() < dt * 0.2 {
                        self.bivouac(i, true);
                    }
                } else if task == "train" {
                    self.grow(i, dt * 0.8);
                }
                let (x, z) = (self.lives[i].x, self.lives[i].z);
                if (hero - v3(x, 0., z)).flat() < 100.0 && hero.x < DEPTH {
                    for q in 0..24 {
                        let a = q as f32 * 2.4;
                        let (u, v) = (x + a.sin() * q as f32 * 0.7, z + a.cos() * q as f32 * 0.7);
                        if !self.w.solids.blocked(u, v, 0.6) && self.height(u, v) > -1.5 {
                            self.embody(i, u, v);
                            break;
                        }
                    }
                }
            }
        }
    }
    /// Small things they do when they have arrived.
    fn pastime(&mut self, i: usize, id: u32, dt: f32) {
        let f = self.m(id);
        if f.busy() || f.foe != Who::None {
            return;
        }
        let (p, cls) = (f.pos, f.cls.id);
        self.lives[i].dull += dt;
        if self.lives[i].task == "hunt" && self.lives[i].dull > 9.0 {
            self.lives[i].dull = 0.0;
            // nothing left here: on to the next lair, and only sometimes home
            let next = LAIRS.iter().filter(|q| q.camp.is_empty() && (q.x - p.x).hypot(q.z - p.z) > 20.0 && (q.x - p.x).hypot(q.z - p.z) < 170.0 && fit(q.kind) <= self.rival_level(i) as f32).min_by(|a, b| (a.x - p.x).hypot(a.z - p.z).total_cmp(&(b.x - p.x).hypot(b.z - p.z)));
            match next {
                Some(q) if self.rng.f() < 0.75 => self.lives[i].goal = Some((q.x, q.z)),
                _ => self.plan(i),
            }
        }
        self.lives[i].k -= dt;
        if self.lives[i].k > 0.0 {
            if self.lives[i].k < 0.9 && self.m(id).draw.is_some() {
                self.release(id, "lmb");
            }
            return;
        }
        if self.lives[i].task == "train" {
            let far = !matches!(cls, "knight" | "swordsman" | "smith");
            let t = self.foes.iter().filter(|a| matches!(&a.sort, Sort::Dummy(d) if if far { d.id != "spinner" } else { d.id == "dummy" }) && a.c.active).min_by(|a, b| (a.c.pos - p).flat().total_cmp(&(b.c.pos - p).flat())).map(|a| (a.who(), a.c.pos));
            if let Some((w, q)) = t {
                if !far && (q - p).flat() > 2.0 {
                    self.lives[i].goal = Some((q.x, q.z - 1.5));
                    return;
                }
                let f = self.mm(id);
                (f.aim_yaw, f.target, f.aim_at) = ((q - p).yaw(), w, q + v3(0., 1.4, 0.));
                self.press(id, "lmb");
                if cls == "hunter" {
                    self.lives[i].k = 1.6;
                } else {
                    self.release(id, "lmb");
                    self.lives[i].k = 0.55;
                }
                return self.grow(i, 0.5);
            }
        }
        self.lives[i].k = self.rng.range(3.0, 8.0);
        let c: [&'static Clip; 5] = [&LOOK, &STRETCH, &TALK1, &NOD, &INSPECT];
        let c = c[self.rng.below(5)];
        self.mm(id).play(c, 1.0);
    }
    /// The ranking: name, rating, wins, losses, level, class, and which rival it is.
    pub fn ladder(&self) -> Vec<(String, f32, u32, u32, u32, &'static str, Option<usize>)> {
        let mut l: Vec<_> = (0..RIVALS.len()).map(|i| (RIVALS[i].name.to_string(), self.elo(Some(i)), self.s.u(&format!("rival.{i}.w")), self.s.u(&format!("rival.{i}.l")), self.rival_level(i), RIVALS[i].cls, Some(i))).collect();
        l.push((self.s.name.clone(), self.elo(None), self.s.u("duels.w"), self.s.u("duels.l"), self.s.level(), self.men[0].cls.id, None));
        l.sort_by(|a, b| b.1.total_cmp(&a.1));
        l
    }
}
fn f_home(p: &mut Play, i: usize) {
    p.send_home(i, false);
}
