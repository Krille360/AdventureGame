//! What one sees of a large attack on a town. The numbers and the rules are in `lore/src/sieges.rs`. A bell rings, the guards
//! gather by the gate, and everybody else goes indoors. Whoever moves the monsters lets them come down the road, wave by
//! wave, and into the town to the shops, unless somebody stands in their way. Those who have filled a sack run back the way
//! they came, and what they carry stays in the town if they fall before they are out of sight.
use super::foes::{Foe, State};
use super::folk::{Folk, Role};
use super::shop::thousands as money;
use super::*;
use crate::actors::clips::*;
use lore::routes;
use lore::sieges::{self, fate, Siege, Stage, ESCAPED, GROUP, HOSTS, ROUTED, WAVES};

/// How far from the middle of the town one hears the bell, and takes part.
const EARSHOT: f32 = 420.0;
/// They are there for everybody this near the gate, or the shops.
const NEAR: f32 = 300.0;
/// Seconds it takes to empty a shelf into a sack, and how near the counter one has to be.
const GRAB: f32 = 4.5;
const ARM: f32 = 3.4;
/// Whoever has been in the town for so long without finding a shop takes what stands nearest.
const LOST: f32 = 80.0;
/// So far out on the road they are gone, or twice as far if somebody is after them.
const AWAY: f32 = 72.0;

/// One of them.
#[derive(Clone, Debug, Default)]
pub struct Raid {
    pub i: u32,
    /// How far it is from the gate along the road, or nothing if that has to be found out.
    s: Option<f32>,
    /// The shop it goes for, and how long it has looked for it and stood there.
    to: Option<Vec3>,
    looks: f32,
    grabs: f32,
    /// Where it was a while ago and when, for those who have got stuck behind a counter.
    was: Vec3,
    stands: f32,
    /// How long a fight has led nowhere, and how long it does not let itself be led into another.
    idle: f32,
    pub deaf: f32,
    pub sack: bool,
    /// Their leader has fallen, or it is over: it only wants to get away.
    pub routed: bool,
}
impl Raid {
    pub fn new(i: u32) -> Raid {
        Raid { i, ..Default::default() }
    }
    /// What the others are told of it.
    pub fn act(&self) -> Vec<f32> {
        vec![self.sack as u8 as f32, (self.grabs > 0.0) as u8 as f32]
    }
}
/// What has been told of the siege already.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Heard {
    no: u32,
    wave: u32,
    over: bool,
    led: bool,
}
/// Where somebody has their place on the road, so far from the gate: four beside each other.
fn spot(s: &Siege, i: u32, m: f32) -> Option<Vec3> {
    let w = s.road()?;
    let m = m.clamp(0.0, w.len());
    let (p, d) = (w.at(m), w.dir(m));
    let o = ((i % 4) as f32 - 1.5) * 1.7;
    Some(v3(p[0] - d[1] * o, 0., p[1] + d[0] * o))
}
/// How far along the road from the gate somebody is, or nought if they are not on it: then they are in the town.
fn along(s: &Siege, p: Vec3) -> f32 {
    let Some(w) = s.road() else { return 0.0 };
    let l = (0..=(w.len().min(400.0) / 3.0) as usize).map(|k| k as f32 * 3.0).map(|m| (m, w.at(m))).map(|(m, q)| (m, (q[0] - p.x).hypot(q[1] - p.z))).min_by(|a, b| a.1.total_cmp(&b.1));
    l.filter(|l| l.1 < 24.0).map_or(0.0, |l| l.0)
}

/// Whether a town has two guards or more who are alive, so that it is worth anybody's while to stand by them.
pub fn guarded(b: &impl lore::Books, town: usize) -> bool {
    let (m, day) = (routes::middle(town), b.get("day"));
    super::people::PEOPLE.iter().filter(|d| d.role == "guard" && (d.x - m.0).hypot(d.z - m.1) < 190.0 && b.get(&Play::ident(d)) <= day).take(2).count() == 2
}

impl Play {
    /// The siege there is just now, if there is one, or how the last one went if that is not long ago.
    pub fn siege(&self) -> Option<&Siege> {
        self.siege.as_ref()
    }
    /// Whether a place is in or near a town that is under attack.
    pub fn besieged(&self, p: Vec3) -> bool {
        self.siege.as_ref().filter(|s| s.on()).is_some_and(|s| { let m = routes::middle(s.town); (p.x - m.0).hypot(p.z - m.1) < 210.0 })
    }
    fn alarmed(&self) -> Option<&Siege> {
        let p = self.men[0].pos;
        self.siege.as_ref().filter(|s| s.on() && p.x < DEPTH && self.deep.is_none()).filter(|s| { let m = routes::middle(s.town); (p.x - m.0).hypot(p.z - m.1) < EARSHOT })
    }
    /// What stands in the corner of the screen as long as it goes on.
    pub fn alarm(&self) -> Option<(String, String)> {
        let s = self.alarmed()?;
        let town = routes::name(s.town);
        Some((format!("Emergency Quest: {town}"), match s.stage {
            Stage::Bell => format!("{} by the road from {}. Stand by the gate", s.host().name, routes::name(s.from)),
            _ => {
                let loot = s.loot();
                format!("Wave {} of {WAVES}, {} of {} beaten{}", s.wave(), s.dead(), s.n, if loot > 0 { format!(", {loot} away with something") } else { String::new() })
            }
        }))
    }
    /// Where one is needed: by the nearest of them, and at the gate before they are there.
    pub fn besiegers(&self) -> Option<Vec3> {
        let s = self.alarmed()?;
        let p = self.men[0].pos;
        let g = s.gate();
        let foe = self.foes.iter().filter(|f| f.raid.is_some() && !f.c.dead && f.c.active).map(|f| f.c.pos).min_by(|a, b| (*a - p).flat().total_cmp(&(*b - p).flat()));
        Some(foe.unwrap_or(v3(g[0], 0., g[1])))
    }
    /// Whether those who besiege a town have to be here, and where they are.
    pub(super) fn raiders_near(&self, p: Vec3, was: bool) -> Option<[f32; 2]> {
        let s = self.siege.as_ref()?;
        let (m, g) = (routes::middle(s.town), s.gate());
        let d = (m.0 - p.x).hypot(m.1 - p.z).min((g[0] - p.x).hypot(g[1] - p.z));
        (d < if was { NEAR + 60.0 } else { NEAR }).then_some(g)
    }
    fn moves_raiders(&self) -> bool {
        self.net.is_none() || self.moves_group(GROUP)
    }
    pub(super) fn siege_update(&mut self, dt: f32) {
        self.siege_t -= dt;
        if self.siege_t > 0.0 {
            return;
        }
        self.siege_t = 0.2;
        let now = self.today();
        if self.net.is_none() {
            self.siege_rounds(now);
        }
        self.siege = Siege::read(&self.s, now);
        let ours = self.moves_raiders();
        let Some(s) = self.siege else {
            // whatever is left of them is nobody's business any more
            self.foes.iter_mut().filter(|f| f.raid.is_some() && f.ghost.is_none()).for_each(|f| f.gone = true);
            return;
        };
        if ours {
            // whoever has lost their leader has lost heart
            let led = s.stands(s.n - 1) && s.on();
            for f in self.foes.iter_mut().filter(|f| f.ghost.is_none() && !f.c.dead) {
                if let Some(r) = f.raid.as_mut().filter(|r| !led && !r.routed) {
                    r.routed = true;
                    f.interrupt();
                    f.state = State::Idle;
                    f.express(crate::actors::face::PAIN, 6.0);
                }
            }
            self.raiders_come(&s);
        }
        if !self.is_double() {
            self.siege_told(&s);
        }
    }
    /// Without a server the numbers are kept here.
    fn siege_rounds(&mut self, now: f64) {
        self.siege_n += 1;
        if self.siege_n % 5 != 0 {
            return;
        }
        let p = self.men[0].pos;
        let near = [sieges::Near { at: [p.x, p.z], level: self.s.level() }];
        let dead: Vec<u32> = self.foes.iter().filter(|f| f.raid.is_some() && f.c.dead).map(|f| f.key).collect();
        let rng = &mut self.rng;
        sieges::rounds(&mut self.s, &mut sieges::Look { now, dt: 1.0, roll: &mut || rng.f() as f64, players: &near, dead: &|k| dead.contains(&k), guarded: &|_| true, note: &mut |_| () });
    }
    /// Lets those come whose turn it is.
    fn raiders_come(&mut self, s: &Siege) {
        if s.stage != Stage::On {
            return;
        }
        let mut came = 0;
        for i in (0..s.n).filter(|i| s.stands(*i)) {
            let Some(p) = s.place(i) else { continue };
            let key = s.key(i);
            if came >= 3 || self.foes.iter().any(|f| f.key == key) || self.has_fallen(key) || self.eyes(v3(p[0], 0., p[1])) > NEAR + 60.0 {
                continue;
            }
            let r = s.raider(i);
            // nobody turns up right in front of somebody: they come from farther out
            let mut at = v3(p[0], 0., p[1]);
            let mut m = along(s, at);
            while m > 0.0 && m < s.road().map_or(0.0, |w| w.len() - 4.0) && self.eyes(at) < 70.0 {
                m += 8.0;
                at = spot(s, i, m).unwrap_or(at);
            }
            let k = self.raider(key, r.kind, at, r.tier);
            let f = &mut self.foes[k];
            f.c.yaw = s.road().map_or(0.0, |w| { let d = w.dir(m); v3(-d[0], 0., -d[1]).yaw() });
            f.c.active = true;
            came += 1;
        }
    }

    // ---------- what they do ----------
    /// Whoever wants to go somewhere and does not get anywhere climbs over what is in the way.
    fn climbs(&mut self, i: usize, r: &mut Raid, dt: f32) {
        let f = &self.foes[i];
        let (p, wide) = (f.c.pos, f.c.r);
        r.deaf -= dt;
        r.stands += dt;
        if r.stands < 5.0 {
            return;
        }
        let stuck = (p - r.was).flat() < 1.0;
        (r.was, r.stands) = (p, 0.0);
        if !stuck {
            return;
        }
        let to = (0..60).map(|k| (1.2 + (k / 12) as f32 * 0.8, k as f32 * 2.4)).map(|(d, a)| p + Vec3::heading(a) * d).find(|q| !self.w.solids.blocked(q.x, q.z, wide + 0.25));
        if let Some(q) = to {
            self.foes[i].c.pos = v3(q.x, self.height(q.x, q.z), q.z);
            self.snd("jump", Some(q), 0.7);
        }
    }
    /// A fight in which nobody gets hurt is not what they have come for. Says whether it goes on.
    pub(super) fn worth_it(&mut self, i: usize, dt: f32) -> bool {
        let time = self.time;
        let f = &mut self.foes[i];
        let Some(r) = &mut f.raid else { return true };
        r.idle = if f.atk.is_some() || time - f.c.last_hit < 3.0 { 0.0 } else { r.idle + dt };
        if r.idle > 11.0 {
            (r.idle, r.deaf) = (0.0, 9.0);
        }
        r.deaf <= 0.0
    }
    /// The road to the gate, and from there to a shop, as long as nobody is in the way.
    pub(super) fn marches(&mut self, i: usize, dt: f32) -> (Vec3, f32) {
        let Some(s) = self.siege else { return (Vec3::ZERO, self.foes[i].c.yaw) };
        let f = &self.foes[i];
        let (k, Some(mut r)) = (f.kind().unwrap(), f.raid.clone()) else { return (Vec3::ZERO, f.c.yaw) };
        if r.sack || r.routed {
            return self.leaves_town(i, &s, dt);
        }
        self.climbs(i, &mut r, dt);
        let p = self.foes[i].c.pos;
        let mut m = r.s.unwrap_or_else(|| along(&s, p));
        let (to, pace) = if m > 0.0 {
            let mut to = spot(&s, r.i, m - 4.0).unwrap_or(p);
            while m > 0.0 && (to - p).flat() < 4.5 {
                m = (m - 4.0).max(0.0);
                to = spot(&s, r.i, m - 4.0).unwrap_or(p);
            }
            (to, sieges::MARCH.min(k.speed))
        } else {
            let to = r.to.unwrap_or_else(|| self.shelf(&s, r.i));
            r.to = Some(to);
            r.looks += dt;
            if (to - p).flat() < ARM || r.looks > LOST {
                if r.grabs == 0.0 {
                    self.snd("timber", Some(p), 0.8);
                }
                (r.grabs, r.stands) = (r.grabs + dt, 0.0);
                r.sack = r.grabs > GRAB;
                let f = &mut self.foes[i];
                if r.sack {
                    r.grabs = 0.0;
                    f.stop();
                } else if !f.playing(&TAKE) {
                    f.play(&TAKE, 1.0);
                }
                f.raid = Some(Raid { s: Some(0.0), ..r });
                return (Vec3::ZERO, (to - p).yaw());
            }
            (to, k.speed * 0.8)
        };
        r.grabs = 0.0;
        self.foes[i].raid = Some(Raid { s: Some(m), ..r });
        let y = self.steer(i, to, dt);
        (Vec3::heading(y) * pace, y)
    }
    /// Back the way it came, and out of sight.
    fn leaves_town(&mut self, i: usize, s: &Siege, dt: f32) -> (Vec3, f32) {
        let f = &self.foes[i];
        let (k, Some(mut r)) = (f.kind().unwrap(), f.raid.clone()) else { return (Vec3::ZERO, f.c.yaw) };
        r.grabs = 0.0;
        self.climbs(i, &mut r, dt);
        let p = self.foes[i].c.pos;
        let len = s.road().map_or(0.0, |w| w.len());
        let mut m = r.s.unwrap_or_else(|| along(s, p));
        let mut to = spot(s, r.i, m).unwrap_or(p);
        while m < len && (to - p).flat() < 5.0 {
            m += 5.0;
            to = spot(s, r.i, m).unwrap_or(p);
        }
        let far = m >= AWAY.min(len) && self.eyes(p) > 38.0 || m >= (AWAY * 2.0).min(len);
        if far {
            self.s.set(&fate(r.i), if r.sack { ESCAPED } else { ROUTED });
            self.foes[i].gone = true;
        }
        self.foes[i].raid = Some(Raid { s: Some(m), ..r });
        let y = self.steer(i, to, dt);
        // a full sack is heavy
        (Vec3::heading(y) * (k.speed * if r.sack { 0.82 } else { 1.05 }), y)
    }
    /// One of the shops in the town: whoever stands behind a counter out of doors, or the middle of the square.
    fn shelf(&self, s: &Siege, i: u32) -> Vec3 {
        let m = routes::middle(s.town);
        let l: Vec<Vec3> = self.folk.iter().filter(|f| f.d.keeper && !f.d.shop.is_empty()).map(|f| f.c.home).filter(|q| (q.x - m.0).hypot(q.z - m.1) < 150.0 && crate::world::built::indoors(q.x, q.z).is_none()).collect();
        if l.is_empty() { v3(m.0, 0., m.1) } else { l[i as usize * 7 % l.len()] }
    }
    /// Those who run have no eyes for anybody.
    pub(super) fn runs_off(&self, f: &Foe) -> bool {
        f.raid.as_ref().is_some_and(|r| r.sack || r.routed)
    }
    /// What a guard's blow does to one of them. The guards hold them up and beat some, and the rest is for whoever comes to
    /// help: that is why the bell rings.
    pub(super) fn siege_blow(&self, w: Who) -> Option<f32> {
        let Who::Foe(id) = w else { return None };
        self.foe(id).filter(|f| f.raid.is_some()).map(|f| f.c.max * if f.c.boss { 0.008 } else { 0.045 })
    }
    /// And what one of theirs does to a guard, who holds out for a while against three of them.
    pub(super) fn wound(&self, w: Who, boss: bool) -> f32 {
        let Who::Folk(id) = w else { return 0.0 };
        self.folk.iter().find(|f| f.c.id == id).map_or(0.0, |f| f.c.max * if boss { 0.04 } else { 0.007 })
    }
    /// Where a guard stands while the bell rings: outside of the gate they come to, side by side. The nearest twelve go there.
    pub(super) fn muster(&self, f: &Folk) -> Option<Vec3> {
        let s = self.siege.as_ref().filter(|s| s.on())?;
        let g = s.gate();
        let far = |q: Vec3| (q.x - g[0]).hypot(q.z - g[1]);
        let fit = |f: &&Folk| f.role == Role::Guard && !f.c.dead && far(f.c.home) < 190.0 && crate::world::built::indoors(f.c.home.x, f.c.home.z).is_none() && f.d.court.is_empty();
        if !fit(&f) {
            return None;
        }
        let mut l: Vec<(f32, u32)> = self.folk.iter().filter(fit).map(|f| (far(f.c.home), f.c.id)).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        l.truncate(12);
        let k = l.iter().position(|q| q.1 == f.c.id)?;
        let d = s.road()?.dir(0.0);
        let (row, side) = ((k / 6) as f32, (k % 6) as f32 - (l.len().min(6) as f32 - 1.0) * 0.5);
        let (ahead, o) = (2.5 - row * 2.4, side * 2.1);
        let q = v3(g[0] + d[0] * ahead - d[1] * o, 0., g[1] + d[1] * ahead + d[0] * o);
        (!self.w.solids.blocked(q.x, q.z, 0.4)).then_some(q).or(Some(v3(g[0], 0., g[1])))
    }

    // ---------- what one is told ----------
    fn siege_told(&mut self, s: &Siege) {
        let town = routes::name(s.town);
        let (m, me) = (routes::middle(s.town), self.men[0].pos);
        let far = if self.deep.is_some() || me.x > DEPTH { f32::MAX } else { (me.x - m.0).hypot(me.z - m.1) };
        let near = far < EARSHOT;
        let was = self.siege_heard;
        let new = Heard { no: s.no, wave: if s.stage == Stage::Bell { 0 } else { s.wave() }, over: !s.on(), led: !s.stands(s.n - 1) };
        self.siege_heard = new;
        // the bell goes on until they are at the gate
        if s.on() && near && s.secs < sieges::WARNING + 45.0 {
            self.bell_t -= 0.2;
            if self.bell_t <= 0.0 {
                self.bell_t = 2.6;
                let at = v3(m.0, self.height(m.0, m.1) + 14.0, m.1);
                self.snd("bell", (far > 60.0).then_some(me + (at - me).norm() * (4.0 + far * 0.06)), 1.0);
            }
        }
        if was.no != s.no {
            if new.over {
                return;
            }
            let from = routes::name(s.from);
            if near {
                self.banner = Some(("EMERGENCY QUEST".into(), format!("Defend {town} · Rank {}", s.host().rank), 5.0, 0xe0645a));
                self.shout("A guard on the wall", format!("“{}”", s.host().cry));
                self.tell(format!("{} is coming down the road from {from}. Everybody who can fight: to the gate!", s.host().name));
            } else {
                self.shout("A bird with a note around its leg", format!("“Emergency Quest, rank {}. {} is marching on {town} by the road from {from}. Everybody who can fight is needed. The Adventure Guild.”", s.host().rank, s.host().name));
            }
            self.snd("horn", None, 0.9);
            return;
        }
        if near && s.stage == Stage::On && new.wave > was.wave {
            let t = match new.wave { 1 => "There they are!".to_string(), 2 => "More of them on the road!".into(), _ => format!("The last of them, and whoever leads them: {}!", lore::kinds::kind(s.host().leader).name) };
            self.tell(t);
            self.snd("horn", None, 0.7);
        }
        if near && s.on() && new.led && !was.led {
            self.tell("Whoever led them has fallen. The rest are running for their lives!");
        }
        if new.over && !was.over {
            let won = s.stage == Stage::Won;
            if near {
                self.banner = Some(if won { (format!("{} HOLDS", town.to_uppercase()), format!("{} of {} beaten", s.dead(), s.n), 5.0, 0x9fd18b) } else { (format!("{} HAS BEEN PLUNDERED", town.to_uppercase()), format!("{} got away with what they could carry", s.loot()), 5.0, 0xe0645a) });
                self.snd(if won { "level" } else { "horn" }, None, 0.8);
            } else if far < f32::MAX {
                self.shout("A bird with a note around its leg", if won { format!("“{town} holds. {}”", if s.loot() == 0 { "Not one of them got past the shops." } else { "The baker wants his bread back." }) } else { format!("“They were in {town}. The shelves are empty, and nobody wants to talk about it.”") });
            }
        }
        if sieges::owed(&self.s, s) {
            self.s.why(format!("defend {}", s.no));
            sieges::thank(&mut self.s, s);
            let xp = s.xp();
            self.earn(xp);
            self.s.why("");
            self.snd("coin", None, 1.0);
            let n = sieges::part(&self.s, s);
            self.tell(format!("{town} thanks you for {n} of them: +{} gold, +{} XP", money(s.gold() as f64), money((xp / self.sharers() as f32) as f64)));
            self.store();
        }
    }
    /// A town is attacked, and so many seconds have gone by since the bell, for testing and for pictures.
    pub fn attacked(&mut self, town: usize, host: usize, secs: f64) -> Option<Siege> {
        self.s.forget("siege.");
        let now = self.today();
        let mut n = 0.13;
        sieges::begin(&mut self.s, town, 1, 3, now - secs / needs::DAY as f64, &mut || { n = (n + 0.31) % 1.0; n })?;
        self.s.set("siege.h", (host % HOSTS.len()) as f64 + 1.0);
        self.siege_t = 0.0;
        Siege::read(&self.s, now)
    }
    /// Whether somebody carries off a sack, for the picture.
    pub(super) fn sack_of<'a>(&self, f: &'a Foe) -> Option<&'a Raid> {
        f.raid.as_ref().filter(|r| r.sack && !f.c.dead)
    }
    /// The quest as it stands on the pages of the Guild.
    pub fn emergency(&self) -> Option<(String, String)> {
        let s = self.siege.as_ref().filter(|s| s.on())?;
        Some((format!("{} marches on {}", s.host().name, routes::name(s.town)), format!("{} of them, by the road from {}. {} beaten so far. Whoever helps to beat them has {} gold and {} XP for it if the town holds, and does not have to ask first.", s.n, routes::name(s.from), s.dead(), money(s.gold() as f64), money(s.xp() as f64))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lore::Books;
    #[test]
    fn every_town_has_guards_until_they_have_fallen() {
        let mut b = lore::books::Hero::default();
        b.set("day", 4.0);
        assert!((0..routes::VILLAGES).all(|t| guarded(&b, t)), "{:?}", (0..routes::VILLAGES).filter(|t| !guarded(&b, *t)).map(routes::name).collect::<Vec<_>>());
        for d in super::super::people::PEOPLE.iter().filter(|d| d.role == "guard") {
            b.set(&Play::ident(d), 5.0);
        }
        assert!((0..routes::VILLAGES).all(|t| !guarded(&b, t)));
        b.set("day", 5.0);
        assert!(guarded(&b, 0), "others have taken their places the day after");
    }
}
