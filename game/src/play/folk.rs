//! People in towns and villages. They go about their business, remember wrongs and can be hurt. Guards keep the peace.

use super::combat::*;
use super::fighter::*;
use super::kinds::*;
use super::minds::*;
use super::life::{Kind, Life};
use super::nav::Nav;
use super::people::*;
use super::steps::{Go, Steps};
use super::*;
use crate::actors::{clips::*, gestures::*};
use crate::actors::{anim::Rest, face};

/// How good the weapons are that townsfolk have.
pub const TIER: usize = 4;
/// Someone as they are written down in `people`.
pub struct F {
    pub name: &'static str,
    pub title: &'static str,
    pub shop: &'static str,
    pub sign: &'static str,
    pub role: &'static str,
    pub realm: &'static str,
    pub net: &'static str,
    pub walk: &'static str,
    pub job: &'static str,
    pub stance: &'static str,
    pub ruler: &'static str,
    pub court: &'static str,
    pub elder: &'static str,
    pub x: f32,
    pub z: f32,
    pub y: f32,
    pub yaw: f32,
    pub pace: f32,
    pub keeper: bool,
    pub named: bool,
    pub always: bool,
    pub sit: bool,
    pub royal: bool,
    pub hollow: bool,
    pub look: usize,
}
pub struct L {
    pub race: Race,
    pub kin: u8,
    pub female: bool,
    pub skin: u32,
    pub hair: u32,
    pub iris: u32,
    pub style: Style,
    pub outfit: Outfit,
    pub main: u32,
    pub second: u32,
    pub bust: f32,
    pub hips: f32,
    pub seat: f32,
    pub muscle: f32,
    pub tall: f32,
    pub crown: bool,
    pub helm: bool,
    pub fine: bool,
    pub beard: bool,
}
/// The table knows only whether somebody is fair, sunburnt, brown or dark, and half a city had the very same skin. Everybody
/// has a tone of their own out of those there are, and always the same one.
fn complexion(skin: u32, seed: u32) -> u32 {
    let l: &[u32] = match skin {
        0xf2c7a0 => &[0xefcab2, 0xf3d6b3, 0xe2b496, 0xf6dccb, 0xe6be95, 0xefcab2],
        0xe3b088 => &[0xe2b496, 0xe6be95, 0xcf9c7c, 0xd0a077],
        0xc98f64 => &[0xd0a077, 0xae7d57, 0xcf9c7c, 0x936347],
        0x9a6844 => &[0x936347, 0x774d38, 0x5d3d2f, 0x774d38],
        // elves, who used to be as blue as moonlight
        0xd9d2e0 => &[0xf8e1d3, 0xf3d2be, 0xf8e1d3, 0xe9c2a8],
        _ => return skin,
    };
    *Rng::new(seed ^ 0x5c1f_a3b7).pick(l)
}
impl L {
    pub fn look(&self, seed: u32) -> Look {
        // Keep the same proportions for a resident across visits and portraits.
        let mut r = Rng::new(seed);
        let mut l = Look {
            build: Build { bust_width: r.range(0.22, 0.78), projection: r.range(0.24, 0.76), spacing: r.range(0.28, 0.72), drape: r.range(0.18, 0.82), female: self.female, race: self.race, bust: self.bust, hips: self.hips, seat: self.seat, muscle: self.muscle, jaw: if self.female { 0.45 } else { 0.55 }, ..Default::default() },
            skin: hex(complexion(self.skin, seed)),
            hair: hex(self.hair),
            iris: hex(self.iris),
            style: self.style,
            outfit: self.outfit,
            main: hex(self.main),
            second: hex(self.second),
            tall: self.tall,
            lips: if self.female { 0.45 } else { 0.2 },
            seed,
            extra: Extra { kin: self.kin, horns: if self.race == Race::Demon { 1.0 } else { 0.0 }, crown: self.crown, helm: self.helm, ..Default::default() },
            ..Default::default()
        };
        // no two men in a street have shaved the same way, and the old ones have let it be
        let grey = { let h = l.hair; h.0.abs_diff(h.1) < 14 && h.1.abs_diff(h.2) < 18 && h.0 > 0x70 };
        l.extra.beard = match self.race {
            _ if self.female => 0,
            _ if self.beard => *r.pick(&[1, 7, 8, 1, 5]),
            Race::Human | Race::Beast if r.f() < if grey { 0.62 } else { 0.34 } => *r.pick(if grey { &[1, 8, 3, 6, 1, 7] } else { &[2, 7, 2, 3, 5, 4] }),
            Race::Demon if r.f() < 0.3 => 5,
            _ => 0,
        };
        l
    }
    /// The same person, had they been born under the mountain.
    pub fn dwarf(&self, seed: u32) -> Look {
        let mut l = self.look(seed);
        let mut r = Rng::new(seed ^ 0xd3a2f);
        l.build.race = Race::Dwarf;
        (l.build.muscle, l.build.wide) = (r.range(0.35, 0.95), r.range(0.45, 0.85));
        (l.build.nose, l.build.jaw, l.build.cheeks) = (r.range(0.35, 0.95), r.range(0.40, 0.85), r.range(0.35, 0.80));
        l.extra.beard = if self.female { 0 } else { *r.pick(&[9, 8, 10, 1, 9, 8, 1, 7]) };
        l
    }
}
/// The streets people walk along.
pub struct Net {
    pub id: &'static str,
    pub at: &'static [(&'static str, f32, f32, &'static [usize])],
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Plain,
    Guard,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Calm {
    Calm,
    Flee,
    Cower,
}
pub struct Folk {
    pub c: Creature,
    pub vel: Vec3,
    pub i: usize,
    pub d: &'static F,
    pub mind: Mind,
    pub look: Look,
    pub form: Form,
    pub role: Role,
    pub realm: &'static str,
    pub hollow: bool,
    pub state: Calm,
    pub t: f32,
    pub foe: Who,
    pub(super) threat: Who,
    pub(super) net: usize,
    pub(super) at: usize,
    pub(super) next: usize,
    pub(super) side: f32,
    pub(super) pause: f32,
    talk_t: f32,
    eye_t: f32,
    fright: f32,
    pub line: Option<(&'static str, f32)>,
    /// What to answer in a moment, and whether angrily.
    pub reply: Option<(f32, &'static str, bool)>,
    pub(super) met: bool,
    pub(super) told: bool,
    pub(super) owl: bool,
    pub(super) indoors: bool,
    /// Whoever moves them has stopped speaking of them: they have gone somewhere else, and nobody stands here.
    pub(super) lost: bool,
    pub(super) porch: Option<Vec3>,
    pub(super) shelter: super::town::Shelter,
    /// How they walk, and what they do all day.
    pub(super) steps: Steps,
    pub(super) life: Life,
    /// Until the next look around.
    pub(super) sense: f32,
    saw: u32,
    wait: f32,
    scan: f32,
    shouted: bool,
    atk: Option<(f32, &'static Clip, bool)>,
    sore: f32,
    pub(super) nav: Nav,
    pub gone: bool,
    pub umbrella: Option<&'static str>,
    /// Turned towards the hero in a conversation.
    pub heed: bool,
    /// Has left the place where they usually stand.
    pub(super) away: bool,
    /// Out of the village at work, with what in the hand, and by what: where they stand and what they turn to.
    pub toils: bool,
    pub(super) carries: &'static str,
    /// What lies on their shoulder, and where they are on the platform by a house that is being built.
    pub(super) loaded: &'static str,
    pub(super) perch: Option<masons::Perch>,
    pub spot: Option<(Vec3, Vec3)>,
    /// How far somebody has climbed up on their wagon: 1 is on the bench.
    pub seat: f32,
    /// Another player's program moves them. This is what was heard last.
    pub ghost: Option<Box<online::Ghost>>,
    /// And this is what others were told last.
    pub sent: online::Told,
}
impl Folk {
    /// What was on their mind is somebody else's business now.
    pub fn forget_plans(&mut self) {
        (self.reply, self.atk, self.foe) = (None, None, Who::None);
        self.drop_all();
    }
    /// Behind a door, or out in the street again.
    pub fn within(&mut self, on: bool) {
        self.indoors = on;
    }
    /// A guard lifts the halberd.
    pub fn strikes(&mut self, sweep: bool) {
        let c: &'static Clip = if sweep { &SWEEP } else { &STAB };
        self.atk = Some((0.0, c, false));
        self.play(c, 0.85);
        self.express(face::ANGRY, 1.0);
    }
    pub fn who(&self) -> Who {
        Who::Folk(self.c.id)
    }
    /// Only guards fight, and only those they are after.
    pub fn angry_at(&self, w: Who) -> bool {
        self.role == Role::Guard && self.foe == w && w != Who::None
    }
    /// Behind a door, where nobody sees them.
    pub fn hidden(&self) -> bool {
        self.indoors || self.lost
    }
    pub fn person(&mut self) -> Option<&mut Person> {
        if let Form::Person(p) = &mut self.form { Some(p) } else { None }
    }
    pub fn play(&mut self, c: &'static Clip, rate: f32) {
        if let Some(p) = self.person() {
            p.anim.play(c, rate);
        }
    }
    pub(super) fn playing(&self, c: &'static Clip) -> bool {
        matches!(&self.form, Form::Person(p) if p.anim.playing(c))
    }
    pub(super) fn still(&self) -> bool {
        matches!(&self.form, Form::Person(p) if p.anim.clip.is_none())
    }
    pub(super) fn stop(&mut self) {
        if let Some(p) = self.person() {
            p.anim.clip = None;
        }
    }
    pub fn express(&mut self, m: usize, t: f32) {
        if let Some(p) = self.person() {
            p.anim.mood = m;
            p.anim.mood_for = t;
        }
    }
    pub fn say(&mut self, t: &'static str, life: f32) {
        self.line = Some((t, life));
        if let Some(p) = self.person() {
            p.anim.talking = life.min(2.4);
        }
    }
}
pub(super) fn job(n: &str) -> Option<&'static Clip> {
    Some(match n {
        "wipe" => &SCRUB,
        "write" => &PEN,
        "clapping" => &CLAPPING,
        "sitchair" => &SITCHAIR,
        "talk1" => &TALK1,
        "toast" => &TOAST,
        "lute" => &STRUM,
        "cheer" => &CHEER,
        "stir" => &STIR,
        "smith" => &FORGE,
        _ => return None,
    })
}
const CHAT: [&str; 20] = ["Lovely day for not being eaten.", "They say the crystal cracked. In my day crystals had manners.", "Have you tried the soup? Do not try the soup.", "My cousin went to Moon Mountain. He came back a morning person. Horrible.", "You smell of slime. Professionally, I hope.", "The bakery is out of buns. This is how kingdoms fall.", "I would join the Guild, but I have a cat.", "Thirty orcs, east of the south road. Thirty! And one toothbrush.", "Hild made me hit a dummy for an hour. The dummy won.", "Careful with the wizards. They tip poorly.", "Is that your real hair?", "I once saw a dragon yawn. Lost my eyebrows.", "Frost on acid, dear. Everyone knows that.", "If you see a goblin in a colander, that is mine. The colander.", "The guards here do not joke. I tried.", "A horse from Fenna will cost you. Walking costs you more.", "Ember Mountain is glowing again. Good for laundry.", "My knees say rain. My knees are liars.", "The King’s portrait has three crowns now. Had.", "Buy a better sword before you buy a better hat."];
const ELF: [&str; 10] = ["The trees say you walk loudly.", "I am three hundred and twelve. I still cannot parallel park a swan.", "Humans. So brief. So sweaty.", "Do not lean on the World Tree. She remembers.", "Mind the mushrooms. They glow when they judge you.", "The Queen has been thinking about a reply since spring.", "We do not have a word for hurry. We have eleven for sigh.", "Your ears are adorable. Do they grow?", "I planted that forest. Yes, that one.", "Our bread keeps for a year. Nobody has wanted to check."];
const BEAST: [&str; 10] = ["You smell of roads. Good roads.", "My cousin is a bear. An actual bear. We do not talk about it.", "Fight, eat, sleep, drum. That is a full day.", "Do not touch the tail.", "Orcs took my brother. We took him back. And their tent.", "Smooth-skin! Where is the rest of your fur?", "I am not growling. That is my thinking noise.", "The Chieftain laughs with all her teeth. Count them.", "Who threw the ball? WHO THREW THE BALL?", "Meat first. Then names."];
const LAST: [&str; 8] = ["That is the end of the world, over there. Mind the step.", "We have one lighthouse, one king and four umbrellas.", "The wind took my hat. It lives in the sea now.", "The Empire forgets we exist. It is very peaceful.", "If you see a light out at sea, wave. It is only polite.", "Soup is fish. Bread is also fish.", "The King fixes his own roof. Badly.", "You came all this way? On purpose?"];
const DWARF: [&str; 8] = ["Mind your head. We never have to.", "The mountain hums at night. That is how you know it is well.", "Good stone, this. My grandmother argued with it for forty years.", "You are very tall. Is that safe?", "We dug too deep once. We found a cellar. It was full of ale.", "A beard is a promise you can see.", "Everything up there is far too windy.", "If it cannot be fixed with a hammer, it was not worth making."];
const WARD: [&[&str]; 5] = [&["Move along, citizen.", "Weapons sheathed inside the walls.", "Nothing to report. Suspicious.", "I took a fireball to the knee.", "Stay off the lawn."], &["The moon watches. So do I.", "Walk softly, traveller.", "No fires under the canopy."], &["Claws in, friend.", "You look strong. Try nothing.", "I can hear your heart. Relax."], &["Keep to the left when it storms.", "Quiet post. I like it.", "Lantern lit. All is well."], &["Boots off the masonry.", "Loud, are you? Stone remembers.", "Nothing gets past us. We are very wide."]];
const ALARM: [&str; 5] = ["Help! Guards!", "Murder! Well, nearly!", "Not the face!", "GUARDS!", "What is wrong with you?!"];
const GUARDS: [(&str, &str); 5] = [("City Guard", "“Violence inside the walls! Seize them!”"), ("Moon Warden", "“Blood under the World Tree! Take them!”"), ("Clan Warrior", "“You bite our own? Then we bite back!”"), ("Lantern Guard", "“Trouble! We have never had trouble! GET THEM!”"), ("Stone Warden", "“Steel drawn in the halls! Knock them flat!”")];
/// The lands that have laws of their own.
pub const REALMS: [&str; 5] = ["empire", "elf", "beast", "human", "dwarf"];
pub fn realm_no(r: &str) -> usize {
    REALMS.iter().position(|q| *q == r).unwrap_or(0)
}
pub fn realm_name(r: &str) -> &'static str {
    ["the Empire", "Elowyn", "Rukhara", "Lastlight", "Kharad"][realm_no(r)]
}

impl Play {
    pub fn ident(d: &F) -> String {
        format!("grave.{}|{}|{}|{}", d.realm, d.name.replace(' ', "_"), d.x.round(), d.z.round())
    }
    /// How whoever has a place looks: the first who had it, or somebody who has come after them. And what decided it.
    pub(super) fn look_of(d: &F, soul: u32) -> (&'static L, Rng) {
        let l = &LOOKS[d.look];
        let mut r = Rng::new(hash(&Play::ident(d)) ^ (soul * 7919));
        if soul == 0 {
            return (l, r);
        }
        let q: Vec<&L> = LOOKS.iter().filter(|q| q.race == l.race && q.outfit == l.outfit).collect();
        (q[r.below(q.len())], r)
    }
    pub(super) fn appear(&mut self, i: usize) {
        let d = &PEOPLE[i];
        let k = Play::ident(d);
        // someone may be dead: the place stands empty for some days, and then another takes over
        let soul = self.s.u(&format!("{k}.n"));
        if soul > 0 && self.s.get("day") < self.s.get(&k) {
            return;
        }
        let id = self.fresh();
        let (l, mut r) = Play::look_of(d, soul);
        let mut look = l.look(d.look as u32 + 200);
        let mut name = d.name.to_string();
        if soul > 0 {
            look.extra.crown = LOOKS[d.look].crown;
            if d.keeper || d.named {
                let n: Vec<&&str> = NAMES[(look.build.race as usize).min(4)].iter().enumerate().filter(|n| n.0 % 2 == look.build.female as usize).map(|n| n.1).collect();
                name = n[r.below(n.len())].to_string();
            }
        }
        if d.realm == "dwarf" {
            let crown = look.extra.crown;
            look = l.dwarf(d.look as u32 + 200);
            look.extra.crown = crown;
            look.wear.chosen = true;
            look.wear.own = 2;
            look.wear.top = 34;
            look.wear.bottom = 11;
            look.wear.shoes = 1;
        }
        let guard = d.role == "guard";
        let p = v3(d.x, self.height(d.x, d.z) + d.y, d.z);
        // out at work they are somewhere else
        let out = self.afield(i).map(|t| self.free_place(v3(t[0], self.height(t[0], t[1]), t[1]), 0.38));
        // whoever has no counter or chair to stand at gets a place that is free: not in a wall, and not in somebody
        let bound = d.keeper || d.sit || d.named || d.always || d.y != 0.0 || !d.job.is_empty() || !d.ruler.is_empty() || !d.court.is_empty();
        let crowd = self.folk.iter().any(|f| !f.c.dead && !f.hidden() && (f.c.pos - p).flat() < 0.85);
        let p = if !bound && crowd || self.w.solids.blocked(p.x, p.z, if bound { 0.0 } else { 0.36 }) && p.x < DEPTH { self.free_place(p, if bound { 0.2 } else { 0.38 }) } else { p };
        let mut c = Creature::new(id, &name, p, if guard { 900.0 } else { 160.0 });
        c.pos = out.unwrap_or(c.pos);
        c.r = 0.42;
        let mut front = d.yaw;
        if d.sit && indoors(d.x, d.z).is_some() {
            // on the stool, not beside it
            let seat = self.w.built.row("inn.seats").into_iter().filter(|s| (s.pos - p).flat() < 3.0 && !self.folk.iter().any(|f| (f.c.pos - s.pos).flat() < 0.6)).min_by(|a, b| (a.pos - p).flat().total_cmp(&(b.pos - p).flat()));
            if let Some(s) = seat {
                (c.pos.x, c.pos.z, front) = (s.pos.x, s.pos.z, s.yaw);
                c.home = c.pos;
            }
        }
        c.yaw = front;
        let bench = self.w.solids.bench(c.pos, front);
        c.height = 1.9 * look.scale();
        c.weight = if guard { 2.2 } else { 1.0 };
        let kin = match l.race {
            Race::Elf => 1,
            Race::Beast => 2,
            Race::Orc => 3,
            Race::Demon => 4,
            _ => 0,
        };
        let m = mind(d.realm, d.name, d.x, d.z, soul, kin, look.build.female, !d.named && !d.keeper, d.title, guard, &self.s);
        let mut m = m;
        if soul > 0 && !m.plain {
            m.first = name.clone();
        }
        let ghost = self.stranger(i, &c);
        let life = Life::new(d, bench, &m, &mut self.rng, front);
        let net = NETS.iter().position(|n| n.id == d.net).unwrap_or(0);
        let at = NETS[net].at.iter().position(|q| q.0 == d.walk).unwrap_or(0);
        let r = &mut self.rng;
        let links = NETS[net].at[at].3;
        self.folk.push(Folk {
            c, vel: Vec3::ZERO, i, d, mind: m, look, form: Form::None, role: if guard { Role::Guard } else { Role::Plain }, realm: d.realm, hollow: d.hollow, state: Calm::Calm, t: r.range(0.0, 5.0), foe: Who::None, threat: Who::None, net, at, next: links[r.below(links.len())], side: r.range(-2.2, 2.2), pause: 0.0, talk_t: r.range(5.0, 40.0), eye_t: r.f(), fright: 0.0,
            line: None, reply: None, met: false, told: false, owl: r.f() < 0.35, indoors: false, lost: false, porch: None, shelter: Default::default(), steps: Steps::default(), life, sense: 1.0, saw: 0, wait: 0.0, scan: r.f() * 0.3, shouted: false, atk: None, sore: -9.0, nav: Nav::slim(), gone: false, umbrella: None, heed: false, away: false, loaded: "", perch: None, toils: false, carries: "", spot: None, seat: 0.0, ghost, sent: Default::default(),
        });
        let _ = net;
        // in the middle of a downpour or a night they are at home already
        let i = self.folk.len() - 1;
        if self.wants_in(i) && self.time > 1.0 || self.wants_in(i) && self.night > 0.55 {
            if let Some(q) = self.refuge(i, None, 70.0) {
                let f = &mut self.folk[i];
                (f.indoors, f.porch) = (true, Some(q));
                (f.c.pos.x, f.c.pos.z) = (q.x, q.z);
                f.c.active = false;
            }
        }
    }
    pub fn folk_update(&mut self, dt: f32) {
        self.homes_update(dt);
        // a fright passes, wherever those are moved who have had it
        if let Some(s) = &mut self.scene {
            s.1 -= dt;
        }
        self.scene.take_if(|s| s.1 <= 0.0);
        self.folk_t -= dt;
        let p = self.men[0].pos;
        if self.folk_t < 0.0 {
            self.folk_t = 0.1;
            if self.out_there.len() != PEOPLE.len() {
                self.out_there = vec![false; PEOPLE.len()];
            }
            let online = self.net.is_some();
            for f in &mut self.folk {
                // on a server the place is free again once somebody has been carried away
                let over = online && f.c.dead && f.c.dead_t > 160.0;
                if (f.c.pos - p).flat() > 125.0 && (f.foe == Who::None || f.c.dead || online) || over {
                    f.gone = true;
                    self.out_there[f.i] = false;
                }
            }
            self.folk.retain(|f| !f.gone);
            let twins = super::town::twins();
            let mut l: Vec<(f32, usize)> = PEOPLE.iter().enumerate().filter(|(i, _)| !self.out_there[*i] && !twins[*i]).map(|(i, d)| {
                let [x, z] = self.afield(i).unwrap_or([d.x, d.z]);
                ((x - p.x).hypot(z - p.z), i)
            }).filter(|q| q.0 < 92.0 && masons::here(&self.s, q.1)).collect();
            l.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, i) in l.into_iter().take(if self.time < 1.0 { 200 } else { 2 }) {
                self.out_there[i] = true;
                self.appear(i);
            }
        }
        self.hauls_update(dt);
        self.talks_update(dt);
        for i in 0..self.folk.len() {
            self.person(i, dt);
        }
    }
    pub(super) fn walks(&mut self, i: usize, to: Vec3, dt: f32) -> f32 {
        let mut n = std::mem::take(&mut self.folk[i].nav);
        let y = self.w.ways.steer(&self.w.solids, &mut n, self.folk[i].c.pos, to, dt);
        let f = &mut self.folk[i];
        f.steps.held = n.hold;
        f.nav = n;
        y
    }
    fn person(&mut self, i: usize, dt: f32) {
        let hero = self.men[0].pos;
        // as long as somebody talks with them they stay
        let host = self.open != Page::None && self.host == Some(self.folk[i].c.id);
        self.dress_for_work(i);
        let f = &mut self.folk[i];
        f.heed |= host;
        f.steps.held = false;
        let d = (f.c.pos - hero).flat();
        if f.c.dead {
            f.c.dead_t += dt;
            f.c.flash = (f.c.flash - dt * 8.0).max(0.0);
            f.c.active = d < 80.0 && f.c.dead_t < 150.0;
            f.steps = Steps::default();
            return self.stand_up(i, dt);
        }
        if self.rides(i, dt) || self.mounts(i, dt) {
            return;
        }
        let f = &mut self.folk[i];
        if f.ghost.is_some() {
            return self.shade(i, dt);
        }
        if f.indoors {
            if self.stays_in(i, dt) {
                self.folk[i].c.active = false;
                return;
            }
            self.folk[i].indoors = false;
            self.folk[i].porch = None;
        }
        let f = &mut self.folk[i];
        f.c.active = d < 88.0 || f.foe != Who::None;
        if !f.c.active {
            return;
        }
        let w = f.who();
        self.smoulder(w, dt);
        let time = self.time;
        let f = &mut self.folk[i];
        if f.c.dead {
            return;
        }
        let go = f.c.status(dt);
        if let Some((_, t)) = &mut f.line {
            *t -= dt;
            if *t < 0.0 {
                f.line = None;
            }
        }
        if let Some((t, line, angry)) = &mut f.reply {
            *t -= dt;
            if *t < 0.0 {
                let (l, a) = (*line, *angry);
                f.reply = None;
                if f.state == Calm::Calm {
                    f.say(l, 3.6);
                    if !f.d.sit {
                        f.play(if a { &TALK2 } else { &NOD }, 1.0);
                    }
                    f.express(if a { face::ANGRY } else { face::GLAD }, 2.0);
                }
            }
        }
        if f.c.hp < f.c.max && time - f.c.last_hit > 12.0 {
            f.c.hp = (f.c.hp + f.c.max * 0.1 * dt).min(f.c.max);
        }
        f.eye_t -= dt;
        if self.outcast() && self.folk[i].state == Calm::Calm && self.folk[i].eye_t < 0.0 {
            self.folk[i].eye_t = 0.35;
            self.dread(i, d);
        }
        let f = &self.folk[i];
        let mut way = Go::stand(f.c.yaw);
        if f.d.shop == "inn" && self.inn_walk != 0 && f.state == Calm::Calm {
            // Around the west end of the bar, then back by the same route.
            let route = [(30.96,25.0),(30.96,23.04),(29.62,23.04),(30.96,23.04),(30.96,25.0),(34.5,25.0)];
            let step = self.inn_walk;
            let (x,z) = route[step - 1];
            let delta = v3(x, f.c.pos.y, z) - f.c.pos;
            let waiting = step <= 3 && d > 6.0;
            let reached = delta.flat() <= 0.09;
            if d > 18.0 && step <= 3 {
                self.inn_walk = 7 - step;
            } else if reached && step == 3 {
                if d < 2.3 && hero.z < 24.0 && self.men[0].alive {
                    if self.pay(40) {
                        let until = self.s.get("day") + self.s.get("clock") + 1.0;
                        self.s.set("inn.camp",0.);
                        self.s.set("inn.until", until);
                        self.s.set("inn.used", 0.0);
                        self.inn_lock();
                        self.folk[i].say("Your key. Through here, on the left. Rest well!", 4.0);
                        self.tell("Brass key received · use E at the bed to log out.");
                        self.store();
                    }
                    self.inn_walk = 4;
                }
            } else if reached { self.inn_walk = (step + 1) % 7; }
            let f = &mut self.folk[i];
            if f.playing(&SCRUB) { f.stop(); }
            let moving = !waiting && !reached && go > 0.0;
            let speed = if moving { 1.45f32.min(delta.flat() / dt.max(0.001)) } else { 0.0 };
            let facing = if moving { delta.yaw() } else { (hero - f.c.pos).yaw() };
            f.c.yaw += turn(f.c.yaw, facing) * (1.0 - (-10.0 * dt).exp());
            f.vel = delta.norm() * speed;
            f.c.physics(dt, f.vel, &self.w.solids);
            f.heed = false;
            f.steps.v = speed;
            f.steps.pace(speed, dt);
            return self.stand_up(i, dt);
        }
        if go > 0.0 && !f.heed {
            self.wary(i, dt);
        }
        // on the way to a door already, or with a reason to set out for one
        let going = if go > 0.0 && self.folk[i].state == Calm::Calm && !self.folk[i].heed {
            if self.wants_in(i) { self.homeward(i, dt) } else {
                if self.folk[i].shelter.wait > 0.0 {
                    self.folk[i].shelter.wait = 0.0;
                    self.folk[i].porch = None;
                }
                None
            }
        } else {
            None
        };
        if self.folk[i].indoors {
            self.folk[i].c.active = false;
            return;
        }
        let f = &self.folk[i];
        let panic = f.role != Role::Guard && f.state == Calm::Calm && !f.d.keeper && !f.d.named && !f.d.sit && self.scene.is_some_and(|s| (s.0 - f.c.pos).flat() < 15.0);
        if go == 0.0 {
        } else if f.role == Role::Guard {
            way = self.duty(i, dt);
        } else if f.state == Calm::Flee {
            let (v, y) = self.runs(i, dt, hero);
            way = Go::walk(v, y);
        } else if panic {
            let f = &mut self.folk[i];
            f.drop_all();
            f.state = Calm::Cower;
            f.t = 3.0;
            f.play(&COWER, 1.0);
        } else if f.state == Calm::Cower {
            let f = &mut self.folk[i];
            f.t -= dt;
            if f.t < 0.0 {
                f.state = Calm::Calm;
                f.stop();
            }
        } else if f.heed {
            if !f.d.sit && f.craft().is_none_or(|c| !f.playing(c)) || f.d.keeper {
                way.y = (hero - f.c.pos).yaw();
                let f = &mut self.folk[i];
                if f.craft().is_some_and(|c| f.playing(c)) {
                    f.stop();
                }
            }
        } else if let Some((v, y)) = going {
            way = Go::walk(v, y);
        } else if let Some(go) = self.loads(i, dt) {
            way = go;
        } else if let Some(go) = self.at_work(i, dt) {
            way = go;
        } else if let Some(go) = self.builds(i, dt) {
            way = go;
        } else {
            way = self.live(i, dt, d, hero);
        }
        self.folk[i].heed = host;
        self.tread(i, way, go, dt);
        self.stand_up(i, dt);
        let casts = self.men[0].casts;
        let f = &mut self.folk[i];
        if f.line.is_none() && f.state == Calm::Calm && d < 5.5 && f.life.talk.is_none() {
            f.talk_t -= dt;
            if f.talk_t < 0.0 {
                let r = [self.rng.f(), self.rng.f(), self.rng.range(16.0, 45.0)];
                let f = &mut self.folk[i];
                f.talk_t = r[2];
                if r[0] < 0.55 && !f.d.sit && !f.d.keeper {
                    let (guard, realm) = (f.role == Role::Guard, realm_no(f.realm));
                    let t = if r[1] < 0.3 {
                        let l: &[&'static str] = if guard { WARD[realm] } else { [&CHAT[..], &ELF, &BEAST, &LAST, &DWARF][realm] };
                        self.pick(l)
                    } else {
                        self.remark(i)
                    };
                    self.folk[i].say(t, 3.4);
                }
            }
        }
        let f = &mut self.folk[i];
        if d < 11.0 && f.state == Calm::Calm && f.saw != casts {
            let first = f.saw == 0;
            f.saw = casts;
            if !first && !f.d.sit && self.rng.f() < 0.16 {
                self.gawk(i);
            }
        }
    }
    /// The figure follows.
    pub(super) fn stand_up(&mut self, i: usize, dt: f32) {
        let speed = self.folk[i].steps.legs;
        let actor = &self.folk[i];
        if !self.needs_pose(actor.c.pos, 2.5) && actor.foe == Who::None { return; }
        self.looks_about(i, dt);
        let (time, wind, eye) = (self.time, self.wind, self.fx.eye);
        let a = self.a.clone();
        let at = self.folk[i].c.pos;
        let walls = if (at - eye).flat() < 20.0 { self.w.solids.beside(at, 1.7) } else { Default::default() };
        let f = &mut self.folk[i];
        if !f.c.active {
            return;
        }
        if let Form::None = f.form { // Defer model creation until visible.
            let care = (f.d.named || f.d.keeper) as u8;
            let mut look = f.look;
            look.wear.slung = slung(match f.d.stance { "bow" => "hunter", "hammer" if f.d.job != "smith" => "smith", _ => "" });
            let Some(c) = a.cast_at(&look, care, (at - eye).flat()) else { return };
            // whoever has their blade at the belt stands like anybody else
            let mut p = Person::new(c, stance_of(if matches!(f.d.stance, "spear" | "staff") { f.d.stance } else if f.d.job == "smith" { "hammer" } else { "" }), f.mind.warm);
            p.pos = f.c.pos;
            f.form = Form::Person(Box::new(p));
        }
        let (pos, yaw, tint, guard) = (f.c.pos, f.c.yaw, f.c.tint(), f.role == Role::Guard);
        let angry = f.foe != Who::None;
        let armful = f.loaded == "freight";
        let brolly = f.umbrella.is_some() && !armful || !f.loaded.is_empty() && !armful;
        let prop = f.prop();
        let id = f.c.id;
        let mut blade = None;
        if let Form::Person(p) = &mut f.form {
            let near = (pos - eye).flat() < 20.0;
            p.seen_from((pos - eye).flat());
            p.pos = pos;
            p.yaw = yaw;
            p.flash = tint;
            // spears and staves are carried, blades and bows are put away, and tools are in the hand all day
            props::grip(p, prop);
            if prop.starts_with("tool.") {
                let m = a.models.get(prop);
                let (low, high) = m.span();
                (p.anim.handle, p.anim.shaft) = (m.handle.max(0.012), [low.y, high.y]);
            }
            if let Some(k) = match f.d.stance { "spear" => Some([-0.6, 1.8]), "staff" => Some([-0.1, 1.1]), _ => None } {
                (p.anim.grip, p.anim.shaft) = (true, k);
            }
            p.anim.sheath = f.d.stance == "sword" && prop.is_empty();
            if f.d.stance == "staff" {
                p.anim.cane = -a.models.get(&super::scene::weapon_of("mage", TIER)).span().0.y;
            }
            (p.anim.load, p.anim.rest) = match f.d.stance {
                "bow" => (1, Rest::Bow),
                "hammer" if prop.is_empty() => (3, rest_of("smith", TIER)),
                _ => (0, Rest::Hip),
            };
            p.walls = walls;
            p.anim.carry = damp(p.anim.carry, brolly as u32 as f32, 6.0, dt);
            p.anim.burden = damp(p.anim.burden, armful as u32 as f32, 9.0, dt);
            p.update(dt, time, Gait { speed, ready: angry, ..Default::default() }, wind, near);
            if guard && p.anim.trailing() && near {
                blade = Some((p.at(WEAPON, v3(0., 1.2, 0.)), p.at(WEAPON, v3(0., 1.8, 0.))));
            }
        }
        if let Some((a, b)) = blade {
            self.fx.blade(id, hex(0xdfe6ea), a, b);
        }
    }

    // ---------- the work of the guards ----------
    fn hunts(&self, realm: &str, w: Who) -> bool {
        self.wanted.contains_key(&w) && self.law_where == realm
    }
    /// A blow of a guard on its way, here or in another program: it strikes those who are here. Gives how far it has
    /// come, when it lands, and whom it is meant for.
    pub(super) fn guard_swings(&mut self, i: usize, dt: f32) -> Option<(f32, f32, Mark)> {
        let (mut t, c, mut done) = self.folk[i].atk?;
        t += dt;
        let p = self.folk[i].c.pos;
        let Some(m) = self.mark(self.folk[i].foe) else {
            self.folk[i].atk = None;
            return None;
        };
        let hit = c.hit.max(0.2) / 0.85;
        if !done && t > hit {
            done = true;
            self.snd("swingHeavy", Some(p), 0.7);
            let yaw = self.folk[i].c.yaw;
            let half = if std::ptr::eq(c, &SWEEP) { 1.3 } else { 0.6 };
            let dmg = 20.0 + self.s.level() as f32 * 3.4;
            let mut on = vec![m.who];
            on.extend(self.wanted.keys().copied().filter(|w| *w != m.who));
            let src = self.folk[i].who();
            let on: Vec<combat::Mark> = on.into_iter().filter_map(|w| self.mark(w)).collect();
            for q in on {
                if (q.pos - p).flat() < 3.5 + q.r && turn(yaw, (q.pos - p).yaw()).abs() < half {
                    if let Who::Man(id) = q.who {
                        self.hurt(id, dmg, Hit { src, kb: 6.0, stun: 0.15, ..Default::default() });
                    } else {
                        self.take(q.who, dmg * 2.2, Hit { src, kb: 5.0, stun: 0.3, dir: Some(Vec3::heading(yaw)), ..Default::default() });
                    }
                }
            }
        }
        self.folk[i].atk = (t <= c.dur / 0.85).then_some((t, c, done));
        Some((t, hit, m))
    }
    fn duty(&mut self, i: usize, dt: f32) -> Go {
        let level = self.s.level() as f32;
        let r = [self.rng.f(), self.rng.f(), self.rng.range(0.5, 1.2)];
        let f = &mut self.folk[i];
        let max = 520.0 + level * 95.0;
        if f.c.max != max {
            f.c.hp = f.c.hp / f.c.max * max;
            f.c.max = max;
        }
        f.wait -= dt;
        f.scan -= dt;
        let (p, realm, home) = (f.c.pos, f.realm, f.c.home);
        if f.atk.is_some() {
            let Some((t, hit, m)) = self.guard_swings(i, dt) else { return Go::stand(self.folk[i].c.yaw) };
            let y = if t < hit - 0.1 { (m.pos - p).yaw() } else { self.folk[i].c.yaw };
            let far = (m.pos - p).flat() > 2.4;
            if self.folk[i].atk.is_none() {
                self.folk[i].wait = r[2];
            }
            return Go { snug: true, ..Go::walk(if t < hit && far { 3.0 } else { 0.0 }, y) };
        }
        if self.folk[i].scan < 0.0 {
            self.folk[i].scan = 0.3;
            let mut l: Vec<Mark> = Vec::new();
            for w in self.wanted.keys() {
                let Who::Man(id) = w else { continue };
                let q = self.m(*id);
                if q.alive && q.hidden <= 0.0 && (q.pos - p).flat() < 62.0 && self.hunts(realm, *w) && (city_at(q.pos.x, q.pos.z, 26.0) == Some(realm) || (q.pos - home).flat() < 45.0) {
                    l.extend(self.mark(*w));
                }
            }
            // and those somebody else has made an enemy of
            l.extend(self.men.iter().filter(|q| q.outlaw == Some(realm) && q.alive && q.hidden <= 0.0 && (q.pos - p).flat() < 62.0 && (city_at(q.pos.x, q.pos.z, 26.0) == Some(realm) || (q.pos - home).flat() < 45.0)).filter_map(|q| self.mark(q.who())));
            let crook = !l.is_empty();
            l.extend(self.foes.iter().filter(|e| !e.c.dead && e.c.active && e.kind().is_some() && {
                let (d, near) = ((e.c.pos - p).flat(), (e.c.pos - home).flat() < 60.0);
                // whoever is set upon outside the gate gets help, and nobody has to run in first
                d < if e.state != foes::State::Fight { 18.0 } else if near { 48.0 } else { 30.0 }
            }).filter_map(|e| self.mark(e.who())));
            // somebody runs from something: that is what they are for
            for f in self.folk.iter().filter(|f| f.state == Calm::Flee && matches!(f.threat, Who::Foe(_)) && !f.c.dead && !f.hidden() && (f.c.pos - p).flat() < 42.0) {
                l.extend(self.mark(f.threat).filter(|m| (m.pos - p).flat() < 48.0 && (m.pos - home).flat() < 70.0));
            }
            let foe = l.into_iter().min_by(|a, b| (a.pos - p).flat().total_cmp(&(b.pos - p).flat())).map_or(Who::None, |m| m.who);
            self.folk[i].foe = foe;
            if foe == Who::None {
                self.folk[i].shouted = false;
            } else if crook && !self.folk[i].shouted {
                self.folk[i].shouted = true;
                if r[0] < 0.5 {
                    let t = self.pick(&["Halt, in the name of the King!", "Drop the weapon!", "You are under arrest!", "Stop right there!"]);
                    self.folk[i].say(t, 3.0);
                }
            }
        }
        if let Some(m) = self.mark(self.folk[i].foe) {
            let d = (m.pos - p).flat() - m.r;
            // each has a side of their own to come from, so that they close in instead of running in a line
            let mut l: Vec<u32> = self.folk.iter().filter(|o| o.role == Role::Guard && o.foe == m.who && !o.c.dead && (o.c.pos - m.pos).flat() < 16.0).map(|o| o.c.id).collect();
            l.sort_unstable();
            let (n, k) = (l.len().max(1), l.iter().position(|w| *w == self.folk[i].c.id).unwrap_or(0));
            let from = (home - m.pos).yaw() + if n > 1 { (k as f32 / (n - 1) as f32 - 0.5) * (n as f32 * 0.8).min(4.2) } else { 0.0 };
            let slot = m.pos + Vec3::heading(from) * (m.r + 1.9);
            let slot = if d > 3.0 && !self.w.solids.blocked(slot.x, slot.z, 0.4) { slot } else { m.pos };
            // where they will be, not where they were
            let slot = slot + m.vel * (d / 9.0).clamp(0.0, 0.9);
            let y = self.walks(i, slot, dt);
            let open = !self.folk[i].nav.detour();
            if d < 2.9 && open && self.folk[i].wait < 0.0 {
                let sweep = r[0] >= 0.66;
                self.folk[i].strikes(sweep);
                self.show_guard(i, sweep);
                self.voice("human", "attack", p, 1.0);
                return Go::stand((m.pos - p).yaw());
            }
            if d < 2.3 {
                return Go::stand((m.pos - p).yaw());
            }
            return Go { snug: true, ..Go::walk(8.1f32.min(2.0 + d * 2.0), y) };
        }
        let near = (self.men[0].pos - p).flat();
        let f = &mut self.folk[i];
        if near < 4.0 && !f.met && f.still() {
            f.met = true;
            f.play(&SALUTE, 1.0);
        } else if near > 14.0 {
            f.met = false;
        }
        if f.kind() == Kind::Walker {
            f.pause -= dt;
            if f.pause > 0.0 {
                if f.still() && r[0] < dt * 0.3 {
                    f.play(if r[1] < 0.75 { &LOOK } else { &STRETCH }, 1.0);
                }
                return Go::stand(f.life.facing);
            }
            return self.stride(i, 1.8, dt);
        }
        let d = (p - home).flat();
        if d > if f.away { 0.15 } else { 0.9 } {
            f.away = true;
            let v = if d > 12.0 { 5.2f32 } else { 2.6 }.min(0.4 + d * 1.6);
            return Go { snug: d < 2.0, near: d < 0.7, ..Go::walk(v, self.walks(i, home, dt)) };
        }
        f.away = false;
        // stands the way they were told to and lets the eyes do the walking. Now and then a stiff leg wants something else
        f.pause -= dt;
        if f.pause < 0.0 {
            f.pause = 9.0 + r[1] * 26.0;
            f.life.facing = f.life.front + (r[2] - 0.85) * 0.7;
            if f.still() && r[0] < 0.4 {
                f.play(if r[1] < 0.6 { &LOOK } else { &STRETCH }, 1.0);
            }
        }
        Go::stand(f.life.facing)
    }

    // ---------- crime ----------
    pub fn folk_hurt(&mut self, w: Who, n: f32, o: &Hit) {
        self.assault_by(o.src, w, n);
        if o.dot && o.src == Who::None {
            return;
        }
        let (r, t) = (self.rng.f(), self.pick(&ALARM));
        let Who::Folk(id) = w else { return };
        let Some(f) = self.folk.iter_mut().find(|f| f.c.id == id) else { return };
        f.threat = o.src;
        if f.role == Role::Guard {
            return;
        }
        f.state = Calm::Flee;
        f.t = 9.0;
        f.told = false;
        if r < 0.6 {
            f.say(t, 3.4);
        }
        f.play(&HURT, 1.0);
        if let Some(i) = self.folk.iter().position(|f| f.c.id == id) {
            self.chased(i, o.src);
        }
    }
    pub fn folk_dies(&mut self, w: Who, o: Hit) {
        let Who::Folk(id) = w else { return };
        let Some(i) = self.folk.iter().position(|f| f.c.id == id) else { return };
        let f = &mut self.folk[i];
        f.play(&DIE, 1.0);
        f.express(face::SHUT, 99.0);
        f.line = None;
        let (d, guard, name) = (f.d, f.role == Role::Guard, f.c.name.clone());
        self.lost(i);
        let f = &self.folk[i];
        // whoever moved them digs the grave
        if f.ghost.is_none() {
            self.grave(d, guard);
        }
        if self.net.is_none() || o.src == Who::Man(0) {
            self.s.add("deed.buried", 1.0);
        }
        self.buried(i, o.src);
        if d.keeper || d.named {
            self.tell(format!("{name} is dead. {}", if d.keeper { "The counter will stand empty for a couple of days." } else { "Eldoria is quieter now." }));
        }
        self.crime(o.src, w, true);
    }
    fn grave(&mut self, d: &F, guard: bool) {
        let k = Play::ident(d);
        let wait = if guard { 1.0 } else if !d.ruler.is_empty() { 3.0 } else if d.keeper || d.named { 2.0 } else { 4.0 };
        let day = self.s.get("day");
        self.s.set(&k, day + wait);
        self.s.add(&format!("{k}.n"), 1.0);
    }
    /// A village that burned while one was elsewhere: some who lived there are no more.
    pub fn mourn(&mut self, x: f32, z: f32, n: usize) -> usize {
        let day = self.s.get("day");
        let l: Vec<&F> = PEOPLE.iter().enumerate().filter(|(i, _)| masons::here(&self.s, *i)).map(|q| q.1).filter(|d| (d.x - x).hypot(d.z - z) < 30.0 && !d.named && self.s.get(&Play::ident(d)) <= day).take(n).collect();
        for d in &l {
            self.grave(d, false);
        }
        l.len()
    }
    /// Someone struck another person: friend, townsperson or guard.
    pub fn assault(&mut self, src: Who, victim: Who) {
        self.assault_by(src, victim, 0.0);
    }
    fn assault_by(&mut self, src: Who, victim: Who, n: f32) {
        let Who::Man(by) = src else { return };
        // what other players do is judged where they sit, but people run from it wherever they are
        if self.is_peer(src) || self.is_peer(victim) {
            if let Who::Folk(_) = victim {
                self.scene = self.pos_of(victim).map(|p| (p, 6.0));
            }
            return;
        }
        let time = self.time;
        match victim {
            Who::Folk(id) => {
                let Some(i) = self.folk.iter().position(|f| f.c.id == id) else { return };
                if by == 0 && time - self.folk[i].sore > 2.0 {
                    self.folk[i].sore = time;
                    self.feel(i, -30.0);
                    let r = self.folk[i].realm;
                    self.fame(r, -2.0);
                }
                self.crime(src, victim, false);
            }
            Who::Man(id) if self.m(id).ai && self.m(id).rogue == Who::None && by == 0 && self.bout.is_none() => {
                // companions put up with some, but not with anything
                let f = self.mm(id);
                let was = f.anger;
                f.anger += (n / f.max).max(0.06);
                let (now, name) = (f.anger, f.name.clone());
                if was <= 0.22 && now > 0.22 {
                    self.shout(name.clone(), match name.as_str() {
                        "Yuna" => "“That was my good arm!”",
                        "Iris" => "“I can stop healing you, you know.”",
                        "Bryn" => "“Do that again. I dare you.”",
                        _ => "“Hey!”",
                    });
                }
                if now > 0.6 {
                    self.mm(id).rogue = src;
                    self.shout(name, "“That is it. We are DONE.”");
                }
            }
            _ => {}
        }
    }
    pub fn owed(&self, realm: &str) -> f64 {
        self.s.get(&format!("debts.{realm}"))
    }
    pub fn crime(&mut self, src: Who, victim: Who, kill: bool) {
        let Who::Man(by) = src else { return };
        if self.is_peer(src) {
            return;
        }
        let q = self.m(by);
        if q.ai && q.rogue == Who::None {
            return;
        }
        let Who::Folk(id) = victim else { return };
        let Some(f) = self.folk.iter().find(|f| f.c.id == id) else { return };
        let (p, guard, realm) = (f.c.pos, f.role == Role::Guard, f.realm);
        let Some(at) = (if guard { Some(realm) } else { city_at(p.x, p.z, 6.0) }) else { return };
        if (p.x - ARENA[0]).hypot(p.z - ARENA[1]) < ARENA[2] + 1.0 {
            return;
        }
        if guard && !kill && self.wanted.contains_key(&src) && self.law_where == at {
            self.wanted.insert(src, 40.0);
            return;
        }
        let fine = match (kill, guard) {
            (true, true) => 120.0,
            (true, false) => 200.0,
            (false, true) => 45.0,
            _ => 25.0,
        };
        let first = self.wanted.is_empty() || self.law_where != at;
        self.law_where = at;
        self.s.add(&format!("debts.{at}"), fine);
        self.wanted.insert(src, 40.0);
        self.scene = Some((p, 6.0));
        if first {
            self.snd("whistle", Some(p), 1.0);
            let (n, t) = GUARDS[realm_no(at)];
            self.shout(n, t);
        } else if kill {
            let n = self.owed(at);
            self.tell(format!("Bounty: {n} gold in {}", realm_name(at)));
        }
    }
    pub fn law(&mut self, dt: f32) {
        self.trespass(dt);
        self.patrol(dt);
        let here = self.law_where;
        for w in self.wanted.keys().copied().collect::<Vec<_>>() {
            let Who::Man(id) = w else { continue };
            let f = self.m(id);
            let (alive, p, hidden, down) = (f.alive && f.id == id, f.pos, f.hidden > 0.0, f.down_t);
            let seen = alive && !hidden && self.folk.iter().any(|g| g.role == Role::Guard && g.realm == here && !g.c.dead && (g.c.pos - p).flat() < 34.0) && city_at(p.x, p.z, 18.0) == Some(here);
            let t = self.wanted[&w];
            let t = if seen { t.max(22.0) } else { t - dt };
            if t <= 0.0 || !alive && down < 0.3 {
                self.wanted.remove(&w);
                if self.wanted.is_empty() {
                    let n = self.owed(here);
                    self.tell(if n > 0.0 { format!("The guards have lost you. You still owe {} {n} gold.", realm_name(here)) } else { "The guards stand down.".into() });
                }
            } else {
                self.wanted.insert(w, t);
            }
        }
        // a large debt: the guards know your face
        self.calm_t -= dt;
        if self.wanted.is_empty() && self.calm_t < 0.0 {
            self.calm_t = 2.0;
            let p = &self.men[0];
            let at = p.pos;
            let id = realm_id(realm_at(at.x as f64, at.z as f64));
            if self.owed(id) >= 250.0 && p.alive && p.hidden <= 0.0 && self.folk.iter().any(|g| g.role == Role::Guard && g.realm == id && !g.c.dead && (g.c.pos - at).flat() < 11.0) {
                self.law_where = id;
                self.wanted.insert(Who::Man(0), 30.0);
                self.shout(GUARDS[realm_no(id)].0, "“That is the one on the poster!”");
            }
        }
    }
    /// First a warning, then a few seconds to turn around, then the guards.
    fn trespass(&mut self, dt: f32) {
        let p = &self.men[0];
        let at = p.pos;
        let court = self.court_at(at);
        let Some(id) = court.filter(|_| p.alive && p.hidden <= 0.0 && !self.wanted.contains_key(&Who::Man(0)) && self.bout.is_none()) else {
            self.warned = 0.0;
            return;
        };
        let realm = court_realm(&id);
        if self.s.on(&format!("pass.{id}")) && self.owed(realm) <= 0.0 {
            self.warned = 0.0;
            return;
        }
        if self.warned == 0.0 {
            if let Some(g) = self.folk.iter_mut().filter(|q| q.role == Role::Guard && !q.c.dead && q.c.active && (q.c.pos - at).flat() < 30.0).min_by(|a, b| (a.c.pos - at).flat().total_cmp(&(b.c.pos - at).flat())) {
                g.say("Halt! No one enters without leave!", 4.0);
            }
            self.shout("Guard", "“Halt! No one enters without leave. Turn around.”");
            self.tell("You need permission. Speak to the steward outside.");
        }
        self.warned += dt;
        if self.warned > 4.5 {
            self.warned = 0.0;
            self.law_where = realm;
            self.s.add(&format!("debts.{realm}"), 40.0);
            self.wanted.insert(Who::Man(0), 40.0);
            self.snd("whistle", Some(at), 1.0);
            self.shout(if id == "empire" { "Royal Guard" } else { GUARDS[realm_no(realm)].0 }, "“Intruder in the hall! Throw them out!”");
        }
    }
    /// Whose castle is this? In the capital the whole courtyard counts.
    pub fn court_at(&self, p: Vec3) -> Option<String> {
        if p.x > -64.0 && p.x < 64.0 && p.z > CITY.back && p.z < CITY.z0 {
            return Some("empire".into());
        }
        room_at(p.x, p.z).map(|r| r.court.clone()).filter(|c| !c.is_empty())
    }
    pub fn pay_debt(&mut self, realm: &str) -> bool {
        let n = self.owed(realm);
        if self.s.get("gold") < n {
            return false;
        }
        self.s.why(format!("fine {realm}"));
        self.s.add("gold", -n);
        self.s.set(&format!("debts.{realm}"), 0.0);
        self.s.why("");
        self.wanted.clear();
        true
    }
    /// Someone sees an outcast. Most run. Some have a kind word.
    fn dread(&mut self, i: usize, near: f32) {
        let f = &self.folk[i];
        if near > 8.0 || f.fright > self.time || f.hollow || f.role == Role::Guard || f.d.sit || f.d.role == "master" || self.men[0].hidden > 0.0 {
            return;
        }
        let (a, b) = (f.c.pos, self.men[0].pos);
        if !self.w.ways.clear(&self.w.solids, a, b, true) {
            return;
        }
        let r = self.regard(&self.folk[i]);
        let (g, wait) = (self.rng.f(), self.rng.range(16.0, 34.0));
        let demon = self.s.word("people") == "demon";
        self.folk[i].fright = self.time + wait;
        if r > -8.0 {
            if g < 0.3 && near < 5.0 {
                let t = self.pick(&["Nice horns. No, I mean it.", "My mother says you eat people. You look more like a soup person.", "Shh. I never saw you. Take an apple."]);
                self.folk[i].say(t, 3.0);
            }
            return;
        }
        if r > -28.0 {
            return self.folk[i].express(face::ANGRY, 2.0);
        }
        let f = &self.folk[i];
        if f.d.keeper || f.d.named || f.mind.bold > 0.7 {
            let t = self.pick(&["Go back to whatever hole you climbed out of.", "You have some nerve, showing that face here.", "I spit on your shadow.", "My brother fought your kind. Keep walking.", "There is a rope with your name on it, monster."]);
            self.folk[i].express(face::ANGRY, 3.0);
            return self.folk[i].say(t, 3.0);
        }
        let t = if demon {
            self.pick(&["Demon! DEMON!", "Horns! It has horns!", "The Abyss is walking down my street!", "Do not look it in the eyes!", "Run! Leave the bread!", "I knew it. I KNEW the cat was trying to warn us."])
        } else {
            self.pick(&["Orc! Inside the walls!", "They are here! They brought the drums!", "Hide the mill!", "Tusks! Run!", "It is Friday? They said FRIDAY!", "Not my roof again!"])
        };
        let s = self.rng.range(4.0, 8.0);
        let f = &mut self.folk[i];
        f.say(t, 3.0);
        f.state = Calm::Flee;
        f.t = s;
        f.threat = Who::Man(0);
        f.told = false;
        f.express(face::PAIN, 4.0);
    }
    /// The guards keep a lookout for outcasts. A charm from the camp means they have to stand close to notice.
    fn patrol(&mut self, dt: f32) {
        let p = &self.men[0];
        if !self.outcast() || !p.alive || p.hidden > 0.0 || self.wanted.contains_key(&Who::Man(0)) || self.bout.is_some() {
            return;
        }
        self.look_t -= dt;
        if self.look_t > 0.0 {
            return;
        }
        self.look_t = 0.4;
        let at = p.pos;
        let Some(id) = city_at(at.x, at.z, 3.0) else { return };
        if self.pardoned(id) {
            return;
        }
        let far = if self.s.on("tools.glamour") { 4.5 } else { 17.0 };
        let l: Vec<Vec3> = self.folk.iter().filter(|q| q.role == Role::Guard && q.realm == id && q.c.active && !q.c.dead).map(|q| q.c.pos).filter(|q| (*q - at).flat() < 34.0).collect();
        if let Some(q) = l.iter().find(|q| (**q - at).flat() < far && self.w.ways.clear(&self.w.solids, **q, at, true)) {
            self.law_where = id;
            self.wanted.insert(Who::Man(0), 26.0);
            self.snd("whistle", Some(*q), 1.0);
            self.shout(GUARDS[realm_no(id)].0, ["“Enemy inside the walls! To arms!”", "“Defiled ground! Drive it out!”", "“Wrong smell! WRONG SMELL! Bite it!”", "“It is REAL! Ring every bell we have!”", "“Not one step into the mountain, you!”"][realm_no(id)]);
        } else if !l.is_empty() {
            self.hint("stealth", "Stay out of sight. The guards attack your kind on sight here.");
        }
    }
    /// One wakes up in the gaol of the land whose guards it was. Outcasts are not even locked up, but thrown out through
    /// the gate.
    pub fn jail(&mut self) {
        let at = self.law_where;
        let (x, z) = if self.outcast() {
            SEATS.iter().find(|c| at != "empire" && realm_id(c.realm) == at).map_or((0.0, CITY.z1 + 14.0), |c| (c.x as f32, c.z as f32 + c.r as f32 + 12.0))
        } else {
            let g = self.w.built.spot(&if at == "empire" { "gaol".into() } else { format!("gaol.{at}") }).pos;
            (g.x, g.z)
        };
        self.place(0, x, z);
        self.wanted.remove(&Who::Man(0));
    }
}
/// The land a court belongs to.
pub fn court_realm(id: &str) -> &'static str {
    match id {
        "elf" | "lunareth" => "elf",
        "beast" => "beast",
        "human" => "human",
        _ => "empire",
    }
}
