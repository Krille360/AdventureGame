//! Everybody who is there, what they are told, and who moves which monsters.
//!
//! Monsters belong to groups: a camp, a dungeon floor, or a lone one. The first who comes near a group moves it. When
//! they leave, or somebody else stands much closer, it is handed over, and everyone else is shown what happens.

use crate::config::Config;
use std::collections::{BTreeMap, HashMap};
use std::sync::mpsc::{SyncSender, TrySendError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use wire::*;

/// How far one sees what others do, and how far away somebody is only a dot on the map.
const SIGHT: f32 = 320.0;
const WIDE: f32 = 600.0;
/// Groups from here on are dungeon floors: empty floors forget their dead.
const FLOORS: u32 = 200_000;
/// No group is larger than this, and nobody can be near more groups.
const MOST: usize = 256;

pub type Out = SyncSender<Arc<Vec<u8>>>;
struct Peer {
    out: Out,
    card: Card,
    at: Option<Move>,
    ms: u16,
    /// Too slow to listen, or asked to leave. Gone at the next opportunity.
    lost: bool,
}
#[derive(Default)]
struct Group {
    owner: Option<u16>,
    near: Vec<u16>,
    at: [f32; 2],
    dead: HashMap<u32, Instant>,
}
struct Sky {
    t: [f64; 2],
    next: &'static [(u8, f64)],
}
/// Clear, windy, overcast, rain and storm, as the game knows them.
const SKIES: [Sky; 5] = [
    Sky { t: [200., 420.], next: &[(1, 5.), (2, 4.)] },
    Sky { t: [120., 260.], next: &[(0, 4.), (2, 4.)] },
    Sky { t: [70., 170.], next: &[(3, 6.), (0, 3.), (1, 2.)] },
    Sky { t: [130., 280.], next: &[(2, 5.), (4, 3.), (0, 2.)] },
    Sky { t: [70., 150.], next: &[(3, 6.), (1, 2.)] },
];
pub const NAMES: [&str; 5] = ["clear", "windy", "overcast", "rain", "storm"];

pub struct Hub {
    pub conf: Config,
    peers: BTreeMap<u16, Peer>,
    groups: HashMap<u32, Group>,
    pub clock: f64,
    pub sky: u8,
    left: f64,
    seed: u64,
    beat: u64,
}
fn far(a: &Move, b: &Move) -> f32 {
    if a.place == b.place { (a.pos[0] - b.pos[0]).hypot(a.pos[2] - b.pos[2]) } else { f32::MAX }
}
impl Hub {
    pub fn new(conf: Config, seed: u64) -> Hub {
        Hub { conf, peers: BTreeMap::new(), groups: HashMap::new(), clock: 0.08, sky: 0, left: 240.0, seed: seed | 1, beat: 0 }
    }
    fn random(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }
    /// The state of the world between two evenings.
    pub fn text(&self) -> String {
        format!("clock {}\nsky {}\n", self.clock, self.sky)
    }
    pub fn recall(&mut self, t: &str) {
        for l in t.lines() {
            match l.split_once(' ') {
                Some(("clock", v)) => self.clock = v.parse().ok().filter(|v| (0.0..1.0).contains(v)).unwrap_or(self.clock),
                Some(("sky", v)) => self.sky = v.parse().ok().filter(|v| *v < 5).unwrap_or(self.sky),
                _ => {}
            }
        }
    }

    // ---------- telling ----------
    fn send(p: &mut Peer, f: &Arc<Vec<u8>>) {
        if let Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) = p.out.try_send(f.clone()) {
            p.lost = true;
        }
    }
    fn tell(&mut self, id: u16, m: &Hear) {
        if let Some(p) = self.peers.get_mut(&id) {
            Hub::send(p, &Arc::new(frame(m)));
        }
    }
    fn tell_all(&mut self, but: u16, m: &Hear) {
        let f = Arc::new(frame(m));
        self.peers.iter_mut().filter(|p| *p.0 != but).for_each(|p| Hub::send(p.1, &f));
    }
    /// Everyone who is close enough to somebody to see what they do.
    fn tell_near(&mut self, id: u16, m: &Hear) {
        let Some(at) = self.peers.get(&id).and_then(|p| p.at.clone()) else { return };
        let f = Arc::new(frame(m));
        self.peers.iter_mut().filter(|p| *p.0 != id && p.1.at.as_ref().is_some_and(|q| far(&at, q) < SIGHT)).for_each(|p| Hub::send(p.1, &f));
    }
    pub fn announce(&mut self, t: &str) {
        self.tell_all(0, &Hear::Chat { id: 0, text: clean(t, LINE) });
    }

    // ---------- coming and going ----------
    /// Somebody knocks. Gives their number, or why they cannot come in.
    pub fn arrive(&mut self, protocol: u32, password: &str, mut card: Card, out: Out) -> Result<u16, String> {
        if protocol != PROTOCOL {
            return Err(if protocol < PROTOCOL { "Your game is older than this server. Update the game." } else { "This server is older than your game. Ask for it to be updated." }.into());
        }
        if password != self.conf.password {
            return Err(if password.is_empty() { "This server asks for a password." } else { "That is not the password." }.into());
        }
        if self.peers.len() >= self.conf.players {
            return Err("The server is full.".into());
        }
        let Some(id) = (1..u16::MAX).find(|i| !self.peers.contains_key(i)) else { return Err("The server is full.".into()) };
        Hub::tidy(&mut card);
        let plain = card.name.clone();
        let mut n = 2;
        while self.peers.values().any(|p| p.card.name.eq_ignore_ascii_case(&card.name)) {
            card.name = format!("{plain} {n}");
            n += 1;
        }
        let c = &self.conf;
        let hello = Hear::Welcome { you: id, name: card.name.clone(), server: c.name.clone(), motd: c.motd.clone(), pvp: c.pvp, clock: self.clock, sky: self.sky };
        self.peers.insert(id, Peer { out, card: card.clone(), at: None, ms: 0, lost: false });
        self.tell(id, &hello);
        for (i, c) in self.peers.iter().filter(|p| *p.0 != id).map(|p| (*p.0, p.1.card.clone())).collect::<Vec<_>>() {
            self.tell(id, &Hear::Join { id: i, card: c });
        }
        self.tell_all(id, &Hear::Join { id, card });
        Ok(id)
    }
    fn tidy(c: &mut Card) {
        c.name = clean(&c.name, NAME);
        if c.name.is_empty() {
            c.name = "Hero".into();
        }
        c.class = clean(&c.class, 16);
        c.level = c.level.clamp(1, 60);
        c.might = c.might.clamp(0.0, 1000.0);
        // the longest figure there can be takes about nine hundred letters
        c.look = c.look.chars().take(4000).collect();
    }
    pub fn leave(&mut self, id: u16) {
        if self.peers.remove(&id).is_none() {
            return;
        }
        for g in self.groups.iter().filter(|g| g.1.near.contains(&id)).map(|g| *g.0).collect::<Vec<_>>() {
            self.part(id, g);
        }
        self.tell_all(id, &Hear::Leave { id });
    }
    pub fn name(&self, id: u16) -> &str {
        self.peers.get(&id).map_or("somebody", |p| &p.card.name)
    }
    pub fn count(&self) -> usize {
        self.peers.len()
    }
    pub fn list(&self) -> Vec<String> {
        self.peers.iter().map(|(id, p)| format!("{id:>3}  {:<22} level {:<3} {:<10} {} ms", p.card.name, p.card.level, p.card.class, p.ms)).collect()
    }
    /// Finds somebody by number or by name.
    pub fn find(&self, t: &str) -> Option<u16> {
        self.peers.iter().find(|p| p.1.card.name.eq_ignore_ascii_case(t)).map(|p| *p.0).or_else(|| t.parse().ok().filter(|i| self.peers.contains_key(i)))
    }
    pub fn kick(&mut self, id: u16) {
        if let Some(p) = self.peers.get_mut(&id) {
            p.lost = true;
        }
    }
    /// Those whose connection has to be closed now.
    pub fn lost(&self) -> Vec<u16> {
        self.peers.iter().filter(|p| p.1.lost).map(|p| *p.0).collect()
    }

    // ---------- listening ----------
    fn owns(&self, id: u16, group: u32) -> bool {
        self.groups.get(&group).is_some_and(|g| g.owner == Some(id))
    }
    /// Somebody says something. Gives a line for the log if it is worth one.
    pub fn hear(&mut self, id: u16, m: Say) -> Option<String> {
        if !self.peers.contains_key(&id) {
            return None;
        }
        match m {
            Say::Hello { .. } => self.kick(id),
            Say::Card { mut card } => {
                Hub::tidy(&mut card);
                let p = self.peers.get_mut(&id)?;
                card.name = p.card.name.clone();
                p.card = card.clone();
                self.tell_all(id, &Hear::Join { id, card });
            }
            Say::Move { mut at } => {
                at.tool = clean(&at.tool, 24);
                at.eats = clean(&at.eats, 24);
                self.peers.get_mut(&id)?.at = Some(at);
            }
            Say::Cast { cast } => self.tell_near(id, &Hear::Cast { id, cast }),
            Say::Gesture { clip, rate } => self.tell_near(id, &Hear::Gesture { id, clip, rate }),
            Say::Near { group, at } => self.approach(id, group, at),
            Say::Far { group } => self.part(id, group),
            Say::Beasts { mut beasts, .. } => {
                beasts.truncate(MOST);
                beasts.retain(|b| self.owns(id, b.group));
                if !beasts.is_empty() {
                    self.tell_near(id, &Hear::Beasts { beasts });
                }
            }
            Say::Assault { what } if self.owns(id, what.group) => self.tell_near(id, &Hear::Assault { what }),
            Say::Slain { key, group, by, secs } if self.owns(id, group) => {
                let g = self.groups.get_mut(&group)?;
                if g.dead.len() < MOST {
                    g.dead.insert(key, Instant::now() + Duration::from_secs_f32(secs.clamp(0.0, 3600.0)));
                }
                self.tell_near(id, &Hear::Slain { key, by });
            }
            Say::Blow { blow } => {
                let to = self.groups.get(&blow.group).and_then(|g| g.owner).filter(|o| *o != id)?;
                self.tell(to, &Hear::Blow { id, blow });
            }
            Say::Stagger { key, group, secs } => {
                let to = self.groups.get(&group).and_then(|g| g.owner).filter(|o| *o != id)?;
                self.tell(to, &Hear::Stagger { key, secs: secs.clamp(0.0, 10.0) });
            }
            Say::Chat { text } => {
                let text = clean(&text, LINE);
                if !text.is_empty() {
                    let line = format!("<{}> {text}", self.name(id));
                    self.tell_all(0, &Hear::Chat { id, text });
                    return Some(line);
                }
            }
            Say::Ping { t } => {
                // the number is how long the last answer took
                if t > 0 {
                    self.peers.get_mut(&id)?.ms = t.min(9999) as u16;
                }
                self.tell(id, &Hear::Pong { t });
            }
            Say::Assault { .. } | Say::Slain { .. } => {}
        }
        None
    }

    // ---------- monsters ----------
    fn approach(&mut self, id: u16, group: u32, at: [f32; 2]) {
        // nobody walks near this many lairs at once
        if self.groups.values().filter(|g| g.near.contains(&id)).count() >= MOST {
            return;
        }
        let g = self.groups.entry(group).or_default();
        if g.near.contains(&id) {
            return;
        }
        if g.near.is_empty() {
            g.at = at;
        }
        g.near.push(id);
        if g.owner.is_none() {
            self.give(group, id);
        } else {
            let dead = self.dead(group);
            self.tell(id, &Hear::NotYours { group, dead });
        }
    }
    /// Who has died in a group, and how long until others take their places.
    fn dead(&mut self, group: u32) -> Vec<(u32, f32)> {
        let Some(g) = self.groups.get_mut(&group) else { return Vec::new() };
        let now = Instant::now();
        g.dead.retain(|_, t| *t > now);
        g.dead.iter().map(|(k, t)| (*k, (*t - now).as_secs_f32())).collect()
    }
    fn give(&mut self, group: u32, id: u16) {
        let dead = self.dead(group);
        if let Some(g) = self.groups.get_mut(&group) {
            g.owner = Some(id);
            self.tell(id, &Hear::Yours { group, dead });
        }
    }
    fn part(&mut self, id: u16, group: u32) {
        let Some(g) = self.groups.get_mut(&group) else { return };
        g.near.retain(|i| *i != id);
        if g.owner == Some(id) {
            g.owner = None;
            if let Some(n) = self.nearest(group).map(|n| n.0) {
                self.give(group, n);
            }
        }
        let now = Instant::now();
        let g = &self.groups[&group];
        if g.near.is_empty() && (group >= FLOORS || g.dead.values().all(|t| *t <= now)) {
            self.groups.remove(&group);
        }
    }
    /// How far somebody is from where a group lives.
    fn gap(&self, group: u32, id: u16) -> f32 {
        let g = &self.groups[&group];
        // on a dungeon floor everybody is near enough
        self.peers.get(&id).and_then(|p| p.at.as_ref()).map_or(1e6, |a| (a.pos[0] - g.at[0]).hypot(a.pos[2] - g.at[1]))
    }
    fn nearest(&self, group: u32) -> Option<(u16, f32)> {
        self.groups[&group].near.iter().map(|i| (*i, self.gap(group, *i))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// Whoever stands much closer takes over.
    fn balance(&mut self) {
        let now = Instant::now();
        self.groups.retain(|_, g| !g.near.is_empty() || g.dead.values().any(|t| *t > now));
        for k in self.groups.iter().filter(|g| *g.0 < FLOORS && g.1.near.len() > 1).map(|g| *g.0).collect::<Vec<_>>() {
            let (Some(o), Some((n, d))) = (self.groups[&k].owner, self.nearest(k)) else { continue };
            let was = self.gap(k, o);
            if n != o && was > 55.0 && d < was * 0.6 {
                let dead = self.dead(k);
                self.tell(o, &Hear::NotYours { group: k, dead });
                self.give(k, n);
            }
        }
    }

    // ---------- time ----------
    /// Twenty times a second.
    pub fn tick(&mut self, dt: f64) {
        self.beat += 1;
        self.clock = (self.clock + dt / DAY).fract();
        self.left -= dt;
        if self.left <= 0.0 {
            let next = SKIES[self.sky as usize].next;
            let mut r = self.random() * next.iter().map(|n| n.1).sum::<f64>();
            let to = next.iter().find(|n| { r -= n.1; r < 0.0 }).unwrap_or(&next[0]).0;
            self.weather(to);
        }
        if self.beat.is_multiple_of(100) {
            self.tell_world();
        }
        if self.beat.is_multiple_of(20) {
            self.balance();
        }
        if self.beat.is_multiple_of(60) {
            let ms = self.peers.iter().map(|p| (*p.0, p.1.ms)).collect();
            self.tell_all(0, &Hear::Pings { ms });
        }
        // those far away are told of once a second
        let slow = self.beat.is_multiple_of(20);
        let at: Vec<(u16, Move)> = self.peers.iter().filter_map(|p| p.1.at.clone().map(|a| (*p.0, a))).collect();
        for (id, p) in self.peers.iter_mut() {
            let l: Vec<(u16, Move)> = at.iter().filter(|(i, a)| i != id && (slow || p.at.as_ref().is_some_and(|q| far(a, q) < WIDE))).cloned().collect();
            if !l.is_empty() {
                Hub::send(p, &Arc::new(frame(&Hear::Moves { at: l })));
            }
        }
    }
    pub fn weather(&mut self, to: u8) {
        self.sky = to.min(4);
        let [a, b] = SKIES[self.sky as usize].t;
        self.left = a + (b - a) * self.random();
        self.tell_world();
    }
    pub fn tell_world(&mut self) {
        self.tell_all(0, &Hear::World { clock: self.clock, sky: self.sky });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{sync_channel, Receiver};
    fn card(name: &str) -> Card {
        Card { name: name.into(), class: "knight".into(), level: 3, weapon: 0, armour: 0, might: 1.0, look: String::new() }
    }
    fn at(x: f32) -> Say {
        Say::Move { at: Move { place: 0, pos: [x, 0., 0.], vel: [0.; 2], air: 0., yaw: 0., aim_yaw: 0., aim_at: [0.; 3], life: 10., max: 10., flags: 1, horse: 255, umbrella: 255, tool: String::new(), eats: String::new(), sips: 0 } }
    }
    type Ear = Receiver<Arc<Vec<u8>>>;
    fn join(h: &mut Hub, name: &str, x: f32) -> (u16, Ear) {
        let (a, b) = sync_channel(1000);
        let id = h.arrive(PROTOCOL, "", card(name), a).unwrap();
        h.hear(id, at(x));
        (id, b)
    }
    fn heard(e: &Ear) -> Vec<Hear> {
        e.try_iter().map(|f| read::<Hear>(&mut &f[..], LONGEST).unwrap()).collect()
    }
    fn beast(key: u32) -> Beast {
        Beast { key, group: key, kind: 0, tier: 0, pos: [0.; 3], vel: [0.; 2], air: 0., yaw: 0., hp: 1., max: 1., flags: 0 }
    }
    #[test]
    fn the_door_is_kept() {
        let mut h = Hub::new(Config { password: "x".into(), players: 1, ..Default::default() }, 5);
        let (a, _b) = sync_channel(100);
        assert!(h.arrive(PROTOCOL + 1, "x", card("A"), a.clone()).is_err());
        assert!(h.arrive(PROTOCOL, "y", card("A"), a.clone()).is_err());
        assert!(h.arrive(PROTOCOL, "x", card("A"), a.clone()).is_ok());
        assert!(h.arrive(PROTOCOL, "x", card("B"), a).is_err(), "full");
    }
    #[test]
    fn two_with_one_name_can_be_told_apart() {
        let mut h = Hub::new(Config::default(), 5);
        let (a, ea) = join(&mut h, "Mira", 0.);
        let (b, eb) = join(&mut h, "mira", 0.);
        assert_eq!((h.name(a), h.name(b)), ("Mira", "mira 2"));
        assert!(heard(&ea).iter().any(|m| matches!(m, Hear::Join { card, .. } if card.name == "mira 2")));
        assert!(heard(&eb).iter().any(|m| matches!(m, Hear::Join { id, .. } if *id == a)));
        h.leave(b);
        assert!(heard(&ea).contains(&Hear::Leave { id: b }));
    }
    #[test]
    fn one_moves_the_monsters_and_the_rest_watch() {
        let mut h = Hub::new(Config::default(), 5);
        let (a, ea) = join(&mut h, "A", 10.);
        let (b, eb) = join(&mut h, "B", 20.);
        h.hear(a, Say::Near { group: 4, at: [0., 0.] });
        h.hear(b, Say::Near { group: 4, at: [0., 0.] });
        assert!(heard(&ea).contains(&Hear::Yours { group: 4, dead: vec![] }));
        assert!(heard(&eb).contains(&Hear::NotYours { group: 4, dead: vec![] }));
        // only the one who moves them is believed
        h.hear(b, Say::Beasts { place: 0, beasts: vec![beast(4)] });
        assert!(heard(&ea).is_empty());
        h.hear(a, Say::Beasts { place: 0, beasts: vec![beast(4)] });
        assert!(matches!(&heard(&eb)[..], [Hear::Beasts { beasts }] if beasts.len() == 1));
        // a blow goes to the one who moves the monster
        let blow = Blow { key: 4, group: 4, n: 5., dir: [0.; 3], kb: 0., stun: 0., elem: 0, freeze: 0., root: 0., lift: 0., flags: 0 };
        h.hear(b, Say::Blow { blow: blow.clone() });
        assert_eq!(heard(&ea), [Hear::Blow { id: b, blow }]);
        // what is dead stays dead for whoever takes over
        h.hear(a, Say::Slain { key: 4, group: 4, by: b, secs: 90. });
        assert_eq!(heard(&eb), [Hear::Slain { key: 4, by: b }]);
        h.leave(a);
        assert!(heard(&eb).iter().any(|m| matches!(m, Hear::Yours { group: 4, dead } if dead.len() == 1 && dead[0].1 > 80.)));
    }
    #[test]
    fn whoever_is_closer_takes_over() {
        let mut h = Hub::new(Config::default(), 5);
        let (a, ea) = join(&mut h, "A", 10.);
        let (b, eb) = join(&mut h, "B", 20.);
        h.hear(a, Say::Near { group: 4, at: [0., 0.] });
        h.hear(b, Say::Near { group: 4, at: [0., 0.] });
        h.balance();
        assert!(!heard(&ea).iter().any(|m| matches!(m, Hear::NotYours { .. })));
        h.hear(a, at(100.));
        h.balance();
        assert!(heard(&ea).contains(&Hear::NotYours { group: 4, dead: vec![] }));
        assert!(heard(&eb).contains(&Hear::Yours { group: 4, dead: vec![] }));
    }
    #[test]
    fn those_far_away_or_below_ground_are_not_seen() {
        let mut h = Hub::new(Config::default(), 5);
        let (a, _ea) = join(&mut h, "A", 0.);
        let (_b, eb) = join(&mut h, "B", 5000.);
        heard(&eb);
        h.hear(a, Say::Gesture { clip: 1, rate: 1. });
        assert!(heard(&eb).is_empty());
        h.hear(a, Say::Chat { text: " hej\n ".into() });
        assert_eq!(heard(&eb), [Hear::Chat { id: a, text: "hej".into() }]);
    }
    #[test]
    fn time_goes_round_and_is_remembered() {
        let mut h = Hub::new(Config::default(), 5);
        for _ in 0..40_000 {
            h.tick(0.05);
            assert!((0.0..1.0).contains(&h.clock) && h.sky < 5);
        }
        let mut k = Hub::new(Config::default(), 9);
        k.recall(&h.text());
        assert_eq!((h.clock, h.sky), (k.clock, k.sky));
        k.recall("clock 7\nsky 88\nrubbish");
        assert_eq!((h.clock, h.sky), (k.clock, k.sky));
    }
    #[test]
    fn whoever_does_not_listen_is_let_go() {
        let mut h = Hub::new(Config::default(), 5);
        let (o, _keep) = sync_channel(4);
        let id = h.arrive(PROTOCOL, "", card("Slow"), o).unwrap();
        for _ in 0..10 {
            h.announce("hello");
        }
        assert_eq!(h.lost(), [id]);
    }
}
