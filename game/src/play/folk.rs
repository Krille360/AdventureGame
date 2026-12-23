//! Those who live in Lightholm: keepers behind their counters, guards at the gates, people on their way.

use crate::actors::{anim::*, body::*, clips, hair::Style, outfit::*, person::*};
use crate::world::{data::*, map::*, town::Spots};
use ink::*;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Mira,
    Leon,
    Keeper(&'static str),
    Guard,
    Trainer,
    Walker,
}
pub struct Folk {
    pub name: String,
    pub title: &'static str,
    pub role: Role,
    pub who: Person,
    home: f32,
    goal: Vec3,
    wait: f32,
    speed: f32,
    pub met: bool,
    pub say: Option<(String, f32)>,
    talk_in: f32,
    stuck: f32,
}
const CHAT: [&str; 20] = [
    "Lovely day for not being eaten.",
    "They say the crystal cracked. In my day crystals had manners.",
    "Have you tried the soup? Do not try the soup.",
    "My cousin went to Moon Mountain. He came back a morning person. Horrible.",
    "You smell of slime. Professionally, I hope.",
    "The bakery is out of buns. This is how kingdoms fall.",
    "I would join the Guild, but I have a cat.",
    "Thirty orcs, east of the south road. Thirty! And one toothbrush.",
    "Hild made me hit a dummy for an hour. The dummy won.",
    "Careful with the wizards. They tip poorly.",
    "Is that your real hair?",
    "I once saw a dragon yawn. Lost my eyebrows.",
    "Frost on acid, dear. Everyone knows that.",
    "If you see a goblin in a colander, that is mine. The colander.",
    "The guards here do not joke. I tried.",
    "Ember Mountain is glowing again. Good for laundry.",
    "My knees say rain. My knees are liars.",
    "The King’s portrait has three crowns now. Had.",
    "Buy a better sword before you buy a better hat.",
    "Walking is free. That is the best I can say for it.",
];
const GUARD: [&str; 5] = ["Move along. Slowly, it is a nice evening.", "No running with swords. Walking with swords is fine.", "Beyond the gate you are the monsters’ problem.", "I guard this wall. It has never thanked me.", "Slimes to the south. Wolves after dark."];
const TRADES: [&str; 12] = ["Baker", "Weaver", "Clerk", "Mason", "Fishmonger", "Scholar", "Carter", "Tailor", "Musician", "Retired Hero", "Cartographer", "Beekeeper"];

/// Looks for the crowd, and for those who have a name.
pub fn looks() -> Vec<Look> {
    let b = Build::default();
    let base = Look::default();
    let mut o = vec![
        // Mira, Sir Leon, Hild, then six keepers and the guard
        Look { build: Build { race: Race::Elf, bust: 0.62, hips: 0.65, seat: 0.6, ..b }, hair: hex(0xb0403d), iris: hex(0xa9683a), style: Style::Long, outfit: Outfit::Villager, main: hex(0x3d6b52), second: hex(0xc99a45), lips: 0.6, tilt: 0.7, seed: 11, ..base },
        Look { build: Build { female: false, muscle: 0.7, jaw: 0.6, ..b }, hair: hex(0xe0bd6a), iris: hex(0x3f7fc0), style: Style::Swept, outfit: Outfit::Knight, main: hex(0x35507f), second: hex(0xa53038), tall: 0.8, seed: 12, ..base },
        Look { build: Build { muscle: 0.8, bust: 0.35, ..b }, skin: hex(0xd8a47c), hair: hex(0x4a3028), iris: hex(0x6a8a4a), style: Style::Ponytail, outfit: Outfit::Guard, main: hex(0x7a3a34), second: hex(0x35507f), tall: 0.7, seed: 13, ..base },
        Look { build: Build { female: false, muscle: 0.3, ..b }, hair: hex(0xb8b0a8), iris: hex(0x5a6a7a), style: Style::Short, outfit: Outfit::Villager, main: hex(0x35507f), second: hex(0x4a3a40), seed: 14, ..base },
        Look { build: Build { bust: 0.4, ..b }, hair: hex(0x35304a), iris: hex(0x8a5ac0), style: Style::Bun, outfit: Outfit::Mage, main: hex(0x5b4a86), second: hex(0x2c2440), seed: 15, ..base },
        Look { build: Build { female: false, muscle: 0.2, ..b }, hair: hex(0x6a9a4a), iris: hex(0x6cc070), style: Style::Wild, outfit: Outfit::Mage, main: hex(0x4d7a5a), second: hex(0x35453a), seed: 16, ..base },
        Look { build: Build { female: false, muscle: 1.0, ..b }, skin: hex(0xc98a60), hair: hex(0x3a2a24), iris: hex(0x7a5a3a), style: Style::Bald, outfit: Outfit::Smith, main: hex(0xd8cbb0), second: hex(0x5a4a4a), tall: 0.7, seed: 17, ..base },
        Look { build: Build { muscle: 0.4, bust: 0.6, hips: 0.6, ..b }, skin: hex(0xeec09a), hair: hex(0xc9763a), iris: hex(0x4a8a8a), style: Style::Braid, outfit: Outfit::Villager, main: hex(0x5b6577), second: hex(0xb08a4a), seed: 18, ..base },
        Look { build: Build { bust: 0.7, hips: 0.8, seat: 0.7, ..b }, hair: hex(0x9a5a34), iris: hex(0x5a7a3a), style: Style::Bun, outfit: Outfit::Villager, main: hex(0xa8643c), second: hex(0xefe3cb), lips: 0.5, seed: 19, ..base },
        Look { build: Build { female: false, muscle: 0.5, ..b }, hair: hex(0x5a3b2a), iris: hex(0x4f6a8a), style: Style::Short, outfit: Outfit::Guard, main: hex(0x35507f), second: hex(0xa53038), seed: 20, ..base },
    ];
    let mut r = Rng::new(2024);
    for i in 0..10u32 {
        let female = i % 5 < 3;
        let styles: &[Style] = if female { &[Style::Long, Style::Bob, Style::Ponytail, Style::Bun, Style::Braid] } else { &[Style::Short, Style::Swept, Style::Wild] };
        let outfits: &[Outfit] = if female { &[Outfit::Villager, Outfit::Villager, Outfit::Traveller, Outfit::Gown, Outfit::Ranger] } else { &[Outfit::Villager, Outfit::Villager, Outfit::Traveller, Outfit::Gown] };
        o.push(Look {
            build: Build { female, race: if i == 6 { Race::Elf } else { Race::Human }, bust: r.range(0.2, 0.75), muscle: r.range(0.15, 0.6), hips: r.range(0.35, 0.75), seat: r.range(0.35, 0.7), jaw: r.f(), cheeks: r.f(), nose: r.range(0.2, 0.7), ears: 0.5 },
            skin: hex(*r.pick(&[0xf6d3b8, 0xeec09a, 0xf2cba8, 0xc98a60, 0x8a5a40, 0xd8a47c])),
            hair: hex(*r.pick(&[0x7a4a2c, 0x3a2a24, 0xe0bd6a, 0xb0403d, 0x35304a, 0xc9763a, 0x9a9088])),
            iris: hex(*r.pick(&[0x3f7fc0, 0x5a7a3a, 0x7a5a3a, 0x4a8a8a, 0x8a5ac0])),
            style: *r.pick(styles),
            outfit: *r.pick(outfits),
            main: hex(*r.pick(&[0x6a7f4a, 0x8a3f48, 0x3f6080, 0x7a5276, 0xb07a3a, 0x4a7a72])),
            second: hex(*r.pick(&[0x9a5a3a, 0xefe3cb, 0x4a3a40, 0xc99a45])),
            tall: r.f(),
            lips: r.range(0.2, 0.7),
            eyes: r.range(0.35, 0.65),
            tilt: r.range(0.3, 0.7),
            brows: r.f(),
            mouth: r.range(0.3, 0.7),
            seed: 100 + i,
        });
    }
    o
}
pub fn settle(casts: &[Rc<Cast>], s: &Spots, r: &mut Rng) -> Vec<Folk> {
    let mut o = Vec::new();
    let mut put = |c: usize, name: &str, title: &'static str, role: Role, p: Vec3, yaw: f32, st: Stance, r: &mut Rng| {
        let mut who = Person::new(casts[c].clone(), st, r.f());
        who.pos = v3(p.x, CITY.h, p.z);
        who.yaw = yaw;
        o.push(Folk { name: name.into(), title, role, goal: who.pos, who, home: yaw, wait: r.f() * 5.0, speed: 0.0, met: false, say: None, talk_in: r.range(3.0, 30.0), stuck: 0.0 });
    };
    put(0, "Mira", "Deputy Guildmaster", Role::Mira, s.mira, s.mira_yaw, Stance::None, r);
    put(1, "Sir Leon", "Knight of the gate", Role::Leon, v3(4.6, 0., -139.0), 0.0, Stance::None, r);
    put(2, "Captain Hild", "Training Yard", Role::Trainer, v3(YARD[0] - 9.0, 0., YARD[1] - 8.0), 0.4, Stance::None, r);
    for (id, keep, _, yaw) in &s.counters {
        let (c, name, title) = match *id {
            "guild" => (3, "Bertil", "Quartermaster"),
            "tomes" => (4, "Adept Nima", "The Inkwell Arcanum"),
            "potions" => (5, "Doctor Verdigris", "The Bubbling Cauldron"),
            "weapons" => (6, "Gorm", "Ironheart Arms"),
            "armour" => (7, "Tova", "Plate & Thread"),
            _ => (8, "Nell", "The Sleeping Griffin"),
        };
        put(c, name, title, Role::Keeper(id), *keep, *yaw, Stance::None, r);
    }
    for (x, z, yaw) in [(-4.2, 161.5, 0.0), (4.2, 161.5, 0.0), (-153.5, 6.4, -PI / 2.0), (-153.5, 13.6, -PI / 2.0), (153.5, 6.4, PI / 2.0), (153.5, 13.6, PI / 2.0), (-7.6, -146.5, 0.0)] {
        put(9, "City Guard", "", Role::Guard, v3(x, 0., z), yaw, Stance::Spear, r);
    }
    for i in 0..30usize {
        let p = corner(r);
        put(10 + i % 10, TRADES[(i * 5) % 12], "", Role::Walker, p, r.f() * TAU, Stance::None, r);
    }
    o
}
/// A place on one of the streets.
fn corner(r: &mut Rng) -> Vec3 {
    // the middle of town is livelier than its edges
    let s = &STREETS[*r.pick(&[0usize, 0, 0, 1, 1, 2, 3, 4, 5])];
    let t = r.range(0.14, 0.86);
    let off = r.range(-0.7, 0.7) * s[4];
    let tall = s[0] == s[2];
    let (x, z) = (lerp(s[0], s[2], t) + if tall { off } else { 0.0 }, lerp(s[1], s[3], t) + if tall { 0.0 } else { off });
    if (x - PLAZA[0]).hypot(z - PLAZA[1]) < 7.0 {
        return v3(x + 8.5, CITY.h, z + 4.0);
    }
    v3(x, CITY.h, z)
}
impl Folk {
    pub fn update(&mut self, dt: f32, time: f32, hero: Vec3, world: &Solids, wind: Vec3, r: &mut Rng, busy: bool) {
        let d = hero - self.who.pos;
        let far = d.flat();
        if far > 95.0 {
            return;
        }
        if let Some(s) = &mut self.say {
            s.1 -= dt;
            if s.1 < 0.0 {
                self.say = None;
            }
        }
        let mut want = 0.0;
        let mut face = self.home;
        if self.role == Role::Walker {
            let g = self.goal - self.who.pos;
            if g.flat() < 1.0 || self.stuck > 1.6 {
                self.wait -= dt;
                if self.wait < 0.0 || self.stuck > 1.6 {
                    self.wait = r.range(1.0, 9.0);
                    self.stuck = 0.0;
                    // along the street it stands on, or into one that crosses it
                    let near = STREETS.iter().filter(|s| { let (u, v) = (s[2] - s[0], s[3] - s[1]); let t = (((self.who.pos.x - s[0]) * u + (self.who.pos.z - s[1]) * v) / (u * u + v * v)).clamp(0.0, 1.0); (self.who.pos.x - s[0] - u * t).hypot(self.who.pos.z - s[1] - v * t) < s[4] + 1.0 }).collect::<Vec<_>>();
                    if near.is_empty() {
                        self.goal = corner(r);
                    } else {
                        let s = near[r.below(near.len())];
                        let l = r.range(-38.0, 38.0);
                        let tall = s[0] == s[2];
                        let off = r.range(-0.75, 0.75) * s[4];
                        let p = self.who.pos;
                        self.goal = if tall { v3(s[0] + off, 0., (p.z + l).clamp(s[1].min(s[3]) + 12.0, s[1].max(s[3]) - 14.0)) } else { v3((p.x + l).clamp(s[0] + 14.0, s[2] - 14.0), 0., s[1] + off) };
                    }
                }
                face = self.who.yaw;
            } else {
                face = g.yaw();
                want = 1.25 + 0.5 * (self.talk_in * 0.03).fract();
            }
            if far < 1.5 {
                want = 0.0;
            }
        }
        let friendly = far < 5.0 && !busy;
        if friendly && (want == 0.0 || far < 1.8) {
            face = d.yaw();
            want = 0.0;
            if !self.met {
                self.met = true;
                self.who.anim.play(if r.f() < 0.5 { &clips::WAVE } else { &clips::NOD }, 1.0);
                self.who.anim.mood = crate::actors::face::GLAD;
                self.who.anim.mood_for = 1.6;
            }
        } else if far > 16.0 {
            self.met = false;
        }
        if far < 6.0 && self.say.is_none() && !busy {
            self.talk_in -= dt;
            if self.talk_in < 0.0 {
                self.talk_in = r.range(18.0, 46.0);
                let line = match self.role {
                    Role::Guard => Some(*r.pick(&GUARD)),
                    Role::Walker => Some(*r.pick(&CHAT)),
                    _ => None,
                };
                if let Some(l) = line {
                    self.speak(l);
                }
            }
        }
        // the eyes, and then the head, follow whoever comes near
        let look = if far < 7.0 { [turn(self.who.yaw, d.yaw()).clamp(-0.9, 0.9), 0.0] } else { [0.0; 2] };
        for (a, b) in self.who.anim.look.iter_mut().zip(look) {
            *a = damp(*a, b, 5.0, dt);
        }
        self.speed = damp(self.speed, want, 6.0, dt);
        self.who.yaw += turn(self.who.yaw, face) * (1.0 - (-4.5 * dt).exp());
        if self.speed > 0.05 {
            let v = Vec3::heading(self.who.yaw) * self.speed * dt;
            let before = self.who.pos;
            world.walk(&mut self.who.pos, v.x, v.z, 0.36);
            if (self.who.pos - before).flat() < v.flat() * 0.4 {
                self.stuck += dt;
            }
            self.who.pos.y = world.height(self.who.pos.x, self.who.pos.z);
        }
        let speed = if want == 0.0 && self.speed < 0.15 { 0.0 } else { self.speed };
        self.who.update(dt, time, Gait { speed, ..Default::default() }, wind, far < 13.0);
    }
    pub fn speak(&mut self, l: &str) {
        self.say = Some((l.into(), 2.2 + l.len() as f32 * 0.055));
        self.who.anim.talking = 1.0 + l.len() as f32 * 0.045;
        if self.who.anim.clip.is_none() {
            self.who.anim.play(&clips::TALK1, 1.0);
        }
    }
    /// Something to say when somebody stops to talk.
    pub fn small_talk(&self, r: &mut Rng) -> &'static str {
        if self.role == Role::Guard {
            r.pick(&GUARD)
        } else {
            r.pick(&CHAT)
        }
    }
}
