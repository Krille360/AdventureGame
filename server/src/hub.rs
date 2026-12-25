//! Everybody who is there, what they are told, and who moves whom.
//!
//! Monsters, animals and people belong to groups: a camp, a dungeon floor, or one of them alone. The first who comes
//! near a group moves it. When they leave, somebody else stands closer or talks to them, it is handed over, and
//! everyone else is shown what happens.

use crate::config::Config;
use crate::realm::Realm;
use crate::store::{called, Account, Store};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SyncSender, TrySendError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use wire::*;

/// How far one sees what others do, and how far away somebody is only a dot on the map.
const SIGHT: f32 = 320.0;
const WIDE: f32 = 600.0;
/// From here on groups go about, and are where they were last seen.
const ROAMING: u32 = 400_000;
/// No group is larger than this, and nobody is near more groups.
const MOST: usize = 256;
const AROUND: usize = 2000;
/// So many wrong passwords in ten minutes from one address, and it has to wait.
const TRIES: usize = 12;

pub type Out = SyncSender<Arc<Vec<u8>>>;
/// How far somebody has come.
enum Stage {
    Knocking,
    /// Has said who they are and is asked to prove it.
    Asked { account: String, nonce: Vec<u8>, salt: Vec<u8>, rounds: u32, known: bool },
    /// Sits among their heroes.
    Home,
    World(Box<Peer>),
}
struct Conn {
    out: Out,
    ip: IpAddr,
    /// Set once somebody is let in: from then on they may say long things.
    trusted: Arc<AtomicBool>,
    account: String,
    stage: Stage,
    /// Too slow to listen, or asked to leave. Gone at the next opportunity.
    lost: bool,
}
struct Peer {
    slot: u8,
    card: Card,
    at: Option<Move>,
    ms: u16,
    camp: (Vec<f32>, Vec<f32>),
    /// What has not been written down yet, and when something last was.
    text: Option<String>,
    wrote: Instant,
    buried: bool,
}
#[derive(Default)]
struct Group {
    owner: Option<u32>,
    near: Vec<u32>,
    at: [f32; 2],
    dead: HashMap<u32, Instant>,
}
struct Duel {
    two: [u32; 2],
    since: Instant,
}
pub struct Hub {
    pub conf: Config,
    pub store: Store,
    pub realm: Realm,
    conns: BTreeMap<u32, Conn>,
    groups: HashMap<u32, Group>,
    parties: Vec<Vec<u32>>,
    duels: Vec<Duel>,
    invites: HashSet<(u32, u32, bool)>,
    wrong: HashMap<IpAddr, Vec<Instant>>,
    steward: Option<u32>,
    beat: u64,
}
fn far(a: &Move, b: &Move) -> f32 {
    if a.place == b.place { (a.pos[0] - b.pos[0]).hypot(a.pos[2] - b.pos[2]) } else { f32::MAX }
}
fn send(c: &mut Conn, f: &Arc<Vec<u8>>) {
    if let Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) = c.out.try_send(f.clone()) {
        c.lost = true;
    }
}
impl Conn {
    fn peer(&self) -> Option<&Peer> {
        if let Stage::World(p) = &self.stage { Some(p) } else { None }
    }
    fn peer_mut(&mut self) -> Option<&mut Peer> {
        if let Stage::World(p) = &mut self.stage { Some(p) } else { None }
    }
}
fn tidy(c: &mut Card, name: &str) {
    c.name = name.into();
    c.class = clean(&c.class, 16);
    c.level = c.level.clamp(1, 60);
    c.might = c.might.clamp(0.0, 1000.0);
    // the longest figure there can be takes about nine hundred letters
    c.look = c.look.chars().take(4000).collect();
}
impl Hub {
    pub fn new(conf: Config, seed: u64) -> Hub {
        let store = Store::open(&conf.dir);
        let mut realm = Realm::new(seed);
        if let Some(t) = store.world() {
            realm.recall(&t);
        }
        // nobody stands in the ring when the gates open
        realm.words.remove("ring.by");
        Hub { conf, store, realm, conns: BTreeMap::new(), groups: HashMap::new(), parties: Vec::new(), duels: Vec::new(), invites: HashSet::new(), wrong: HashMap::new(), steward: None, beat: 0 }
    }

    // ---------- telling ----------
    pub fn tell(&mut self, id: u32, m: &Hear) {
        if let Some(c) = self.conns.get_mut(&id) {
            send(c, &Arc::new(frame(m)));
        }
    }
    fn peers(&self) -> impl Iterator<Item = (u32, &Peer)> {
        self.conns.iter().filter_map(|(i, c)| Some((*i, c.peer()?)))
    }
    fn peer(&self, id: u32) -> Option<&Peer> {
        self.conns.get(&id)?.peer()
    }
    /// Everybody in the world but one.
    fn tell_all(&mut self, but: u32, m: &Hear) {
        let f = Arc::new(frame(m));
        self.conns.iter_mut().filter(|(i, c)| **i != but && c.peer().is_some()).for_each(|(_, c)| send(c, &f));
    }
    /// Everyone who is close enough to somebody to see what they do.
    fn tell_near(&mut self, id: u32, m: &Hear) {
        let Some(at) = self.peer(id).and_then(|p| p.at.clone()) else { return };
        let f = Arc::new(frame(m));
        self.conns.iter_mut().filter(|(i, c)| **i != id && c.peer().and_then(|p| p.at.as_ref()).is_some_and(|q| far(&at, q) < SIGHT)).for_each(|(_, c)| send(c, &f));
    }
    pub fn tell_everybody(&mut self, m: &Hear) {
        self.tell_all(0, m);
    }
    pub fn announce(&mut self, t: &str) {
        self.tell_all(0, &Hear::Chat { id: 0, text: clean(t, LINE) });
    }
    fn sorry(&mut self, id: u32, why: impl Into<String>) {
        self.tell(id, &Hear::Sorry { why: why.into() });
    }

    // ---------- the door ----------
    pub fn open(&mut self, id: u32, ip: IpAddr, out: Out, trusted: Arc<AtomicBool>) {
        self.conns.insert(id, Conn { out, ip, trusted, account: String::new(), stage: Stage::Knocking, lost: false });
    }
    fn refuse(&mut self, id: u32, why: impl Into<String>) -> Option<String> {
        self.tell(id, &Hear::Refused { why: why.into() });
        self.kick(id);
        None
    }
    fn hello(&mut self, id: u32, protocol: u32, account: &str) -> Option<String> {
        if protocol != PROTOCOL {
            return self.refuse(id, if protocol < PROTOCOL { "Your game is older than this server. Update the game." } else { "This server is older than your game. Ask for it to be updated." });
        }
        let account = link::plain(account);
        if account.chars().count() < 2 {
            return self.refuse(id, "An account needs a name of at least two letters.");
        }
        let c = self.conns.get(&id)?;
        let now = Instant::now();
        let w = self.wrong.entry(c.ip).or_default();
        w.retain(|t| now - *t < Duration::from_secs(600));
        if w.len() >= TRIES {
            return self.refuse(id, "Too many wrong passwords. Wait a few minutes.");
        }
        let (nonce, fresh) = (secret::chance().to_vec(), secret::chance()[..16].to_vec());
        let a = self.store.account(&account).filter(|a| !a.lock.is_empty());
        let known = a.is_some();
        let a = a.unwrap_or(Account { salt: fresh, rounds: secret::ROUNDS, lock: Vec::new() });
        let m = Hear::Door { nonce: nonce.clone(), salt: a.salt.clone(), rounds: a.rounds, known, locked: !self.conf.password.is_empty(), server: self.conf.name.clone() };
        self.conns.get_mut(&id)?.stage = Stage::Asked { account, nonce, salt: a.salt, rounds: a.rounds, known };
        self.tell(id, &m);
        None
    }
    fn login(&mut self, id: u32, proof: &[u8], door: &[u8], key: Vec<u8>) -> Option<String> {
        let c = self.conns.get_mut(&id)?;
        let ip = c.ip;
        let Stage::Asked { account, nonce, salt, rounds, known } = std::mem::replace(&mut c.stage, Stage::Knocking) else { return self.refuse(id, "One knocks first.") };
        if !self.conf.password.is_empty() && !secret::same(door, &link::door(&self.conf.password, &nonce)) {
            self.wrong.entry(ip).or_default().push(Instant::now());
            return self.refuse(id, "That is not the server's password.");
        }
        let lock = if known { self.store.account(&account).map(|a| a.lock).unwrap_or_default() } else { key.clone() };
        if !known {
            if key.is_empty() {
                return self.refuse(id, "There is no such account here.");
            }
            if !self.conf.newcomers {
                return self.refuse(id, "This server takes no new accounts.");
            }
        }
        if !secret::fits(&lock, proof, &nonce, &account) {
            self.wrong.entry(ip).or_default().push(Instant::now());
            return self.refuse(id, "That is not the password for this account.");
        }
        if !known {
            // somebody may have been quicker while this one was thinking of a password
            if self.store.account(&account).is_some_and(|a| !a.lock.is_empty()) {
                return self.refuse(id, "That name is taken.");
            }
            if self.store.write_account(&account, &Account { salt, rounds, lock: key }).is_err() {
                return self.refuse(id, "The server could not write the account down.");
            }
        }
        // whoever is here already under this name has to make room: most often it is a line that broke
        for old in self.conns.iter().filter(|c| *c.0 != id && c.1.account == account).map(|c| *c.0).collect::<Vec<_>>() {
            self.tell(old, &Hear::Refused { why: "You have come in from somewhere else.".into() });
            self.leave(old);
            self.conns.get_mut(&old)?.account.clear();
            self.kick(old);
        }
        let c = self.conns.get_mut(&id)?;
        c.account = account.clone();
        c.stage = Stage::Home;
        c.trusted.store(true, Ordering::Relaxed);
        let m = Hear::Welcome { account: account.clone(), server: self.conf.name.clone(), motd: self.conf.motd.clone(), pvp: self.conf.pvp };
        self.tell(id, &m);
        for (slot, text) in self.store.heroes(&account) {
            self.tell(id, &Hear::Hero { slot, text });
        }
        self.tell(id, &Hear::Ready {});
        Some(format!("{account} {}", if known { "has come in" } else { "has made an account" }))
    }

    // ---------- coming and going ----------
    fn enter(&mut self, id: u32, slot: u8, mut card: Card) -> Option<String> {
        let c = self.conns.get(&id)?;
        if !matches!(c.stage, Stage::Home) {
            return None;
        }
        let account = c.account.clone();
        let Some(name) = self.store.heroes(&account).get(&slot).and_then(|t| called(t)) else {
            self.sorry(id, "That hero is not here any more.");
            return None;
        };
        if self.count() >= self.conf.players {
            self.sorry(id, "The world is full just now.");
            return None;
        }
        tidy(&mut card, &name);
        // first the world, and then who is in it
        let l: Vec<(String, f64)> = self.realm.numbers.iter().map(|(k, v)| (k.clone(), *v)).collect();
        for l in l.chunks(2000) {
            self.tell(id, &Hear::Numbers { list: l.to_vec() });
        }
        for (k, v) in self.realm.words.clone() {
            self.tell(id, &Hear::Words { list: vec![(k, v)] });
        }
        let (clock, day, sky) = (self.realm.clock, self.realm.day, self.realm.sky);
        self.tell(id, &Hear::Entered { you: id, name: name.clone(), clock, day, sky });
        for (i, card, camp) in self.peers().map(|(i, p)| (i, p.card.clone(), p.camp.clone())).collect::<Vec<_>>() {
            self.tell(id, &Hear::Join { id: i, card });
            if !camp.0.is_empty() || !camp.1.is_empty() {
                self.tell(id, &Hear::Camp { id: i, fire: camp.0, tent: camp.1 });
            }
        }
        self.tell_all(id, &Hear::Join { id, card: card.clone() });
        self.conns.get_mut(&id)?.stage = Stage::World(Box::new(Peer { slot, card, at: None, ms: 0, camp: Default::default(), text: None, wrote: Instant::now(), buried: false }));
        self.appoint();
        Some(format!("{name} has arrived ({} of {})", self.count(), self.conf.players))
    }
    /// Somebody leaves the world, for their heroes or for good.
    fn leave(&mut self, id: u32) -> Option<String> {
        self.write_down(id, true);
        let name = self.peer(id)?.card.name.clone();
        self.part(id);
        self.end_duel(id);
        for g in self.groups.iter().filter(|g| g.1.near.contains(&id)).map(|g| *g.0).collect::<Vec<_>>() {
            self.away(id, g);
        }
        if let Some(c) = self.conns.get_mut(&id) {
            c.stage = Stage::Home;
        }
        self.invites.retain(|i| i.0 != id && i.1 != id);
        if self.realm.words.get("ring.by") == Some(&name) {
            self.realm.words.remove("ring.by");
            self.tell_all(0, &Hear::Words { list: vec![("ring.by".into(), String::new())] });
        }
        self.tell_all(id, &Hear::Leave { id });
        self.appoint();
        Some(format!("{name} has left"))
    }
    /// The line is cut.
    pub fn close(&mut self, id: u32) -> Option<String> {
        let t = self.leave(id);
        self.conns.remove(&id);
        t
    }
    /// Writes down what a hero has sent. Not more than once a second, unless it is the last time.
    fn write_down(&mut self, id: u32, now: bool) -> bool {
        let Some(c) = self.conns.get_mut(&id) else { return false };
        let who = c.account.clone();
        let Some(p) = c.peer_mut().filter(|p| now || p.wrote.elapsed().as_millis() > 900) else { return true };
        let Some(t) = p.text.take() else { return true };
        p.wrote = Instant::now();
        let slot = p.slot;
        if let Err(e) = self.store.save(&who, slot, &t) {
            eprintln!("A hero of {who} could not be written down: {e}");
            // it is tried again
            if let Some(p) = self.conns.get_mut(&id).and_then(Conn::peer_mut) {
                p.text.get_or_insert(t);
            }
            return false;
        }
        true
    }
    pub fn write_all(&mut self) {
        for id in self.conns.keys().copied().collect::<Vec<_>>() {
            self.write_down(id, true);
        }
    }
    fn vacate(&mut self, who: &str) {
        let (n, w) = self.realm.vacate(who);
        if !n.is_empty() {
            self.tell_all(0, &Hear::Numbers { list: n.into_iter().map(|k| (k, 0.0)).collect() });
        }
        if !w.is_empty() {
            self.tell_all(0, &Hear::Words { list: w.into_iter().map(|k| (k, String::new())).collect() });
        }
    }
    /// One of those who are there keeps the shops going.
    fn appoint(&mut self) {
        let now = self.peers().map(|p| p.0).next();
        if now != self.steward {
            if let Some(old) = self.steward {
                self.tell(old, &Hear::Steward { on: false });
            }
            if let Some(id) = now {
                self.tell(id, &Hear::Steward { on: true });
            }
            self.steward = now;
        }
    }
    pub fn count(&self) -> usize {
        self.peers().count()
    }
    pub fn name(&self, id: u32) -> String {
        self.peer(id).map_or("somebody".into(), |p| p.card.name.clone())
    }
    pub fn list(&self) -> Vec<String> {
        self.conns.iter().filter(|c| !c.1.account.is_empty()).map(|(id, c)| match c.peer() {
            Some(p) => format!("{id:>4}  {:<20} level {:<3} {:<10} {:>4} ms   {}", p.card.name, p.card.level, p.card.class, p.ms, c.account),
            None => format!("{id:>4}  (among their heroes){:>32}{}", "", c.account),
        }).collect()
    }
    /// Finds somebody by number, by hero or by account.
    pub fn find(&self, t: &str) -> Option<u32> {
        let same = |a: &str| a.to_lowercase() == t.to_lowercase();
        self.conns.iter().find(|(_, c)| c.peer().is_some_and(|p| same(&p.card.name)) || !t.is_empty() && same(&c.account)).map(|c| *c.0).or_else(|| t.parse().ok().filter(|i| self.conns.contains_key(i)))
    }
    pub fn kick(&mut self, id: u32) {
        if let Some(c) = self.conns.get_mut(&id) {
            c.lost = true;
        }
    }
    /// Takes the password off an account. Whoever makes it anew has the heroes in it.
    pub fn unlock(&mut self, who: &str) -> bool {
        let who = link::plain(who);
        let Some(mut a) = self.store.account(&who) else { return false };
        a.lock.clear();
        self.store.write_account(&who, &a).is_ok()
    }
    /// Those whose connection has to be closed now.
    pub fn lost(&self) -> Vec<u32> {
        self.conns.iter().filter(|c| c.1.lost).map(|c| *c.0).collect()
    }

    // ---------- listening ----------
    fn owns(&self, id: u32, group: u32) -> bool {
        group == PERSONAL + id || self.groups.get(&group).is_some_and(|g| g.owner == Some(id))
    }
    fn owner(&self, group: u32) -> Option<u32> {
        if group >= PERSONAL { Some(group - PERSONAL) } else { self.groups.get(&group)?.owner }
    }
    fn seen(&mut self, group: u32, at: [f32; 3]) {
        if (ROAMING..PERSONAL).contains(&group) {
            if let Some(g) = self.groups.get_mut(&group) {
                g.at = [at[0], at[2]];
            }
        }
    }
    /// Somebody says something. Gives a line for the log if it is worth one.
    pub fn hear(&mut self, id: u32, m: Say) -> Option<String> {
        let account = {
            let c = self.conns.get(&id).filter(|c| !c.lost)?;
            match (&c.stage, &m) {
                (Stage::Knocking, Say::Hello { .. }) | (Stage::Asked { .. }, Say::Login { .. }) => {}
                (Stage::Home, Say::Make { .. } | Say::Drop { .. } | Say::Enter { .. } | Say::Ping { .. }) => {}
                // what was said on the way out of the world arrives when one is out already
                (Stage::Home, _) => return None,
                (Stage::World(_), Say::Hello { .. } | Say::Login { .. } | Say::Make { .. } | Say::Drop { .. } | Say::Enter { .. }) => return None,
                (Stage::World(_), _) => {}
                _ => return self.refuse(id, "One says who one is first."),
            }
            c.account.clone()
        };
        match m {
            Say::Hello { protocol, account } => return self.hello(id, protocol, &account),
            Say::Login { proof, door, key } => return self.login(id, &proof, &door, key),
            Say::Make { text } => {
                if text.len() > HERO {
                    self.sorry(id, "That hero is too much.");
                    return None;
                }
                match self.store.make(&account, &text) {
                    Ok(slot) => {
                        self.tell(id, &Hear::Hero { slot, text });
                    }
                    Err(e) => self.sorry(id, e),
                }
            }
            Say::Drop { slot } => {
                if let Some(n) = self.store.heroes(&account).get(&slot).and_then(|t| called(t)) {
                    self.vacate(&n);
                }
                self.store.drop_hero(&account, slot);
                self.tell(id, &Hear::Gone { slot });
            }
            Say::Enter { slot, card } => return self.enter(id, slot, card),
            Say::Save { text } | Say::Quit { text } if text.len() > HERO => {
                let _ = text;
                self.tell(id, &Hear::Saved { ok: false });
            }
            Say::Save { text } => {
                let p = self.conns.get_mut(&id)?.peer_mut()?;
                // a hero cannot turn into another one
                let ok = !p.buried && called(&text).as_ref() == Some(&p.card.name);
                if ok {
                    p.text = Some(text);
                }
                let ok = ok && self.write_down(id, false);
                self.tell(id, &Hear::Saved { ok });
            }
            Say::Quit { text } => {
                let p = self.conns.get_mut(&id)?.peer_mut()?;
                let (slot, buried) = (p.slot, p.buried);
                let fits = called(&text).as_ref() == Some(&p.card.name);
                if fits && !buried {
                    p.text = Some(text);
                }
                let ok = buried || fits && self.write_down(id, true);
                let l = self.leave(id);
                if buried {
                    self.tell(id, &Hear::Gone { slot });
                } else if let Some(text) = self.store.heroes(&account).remove(&slot) {
                    self.tell(id, &Hear::Hero { slot, text });
                }
                self.tell(id, &Hear::Saved { ok });
                return l;
            }
            Say::Bury { by } => {
                let p = self.conns.get_mut(&id)?.peer_mut()?;
                if p.buried {
                    return None;
                }
                (p.buried, p.text) = (true, None);
                let (slot, c, by) = (p.slot, p.card.clone(), clean(&by, 60));
                self.store.drop_hero(&account, slot);
                self.store.bury(&format!("{}\t{}\t{}\t{by}", c.name, c.level, c.class));
                self.vacate(&c.name);
                let t = if by == "a quiet retirement" { format!("{} has hung up the sword for good.", c.name) } else { format!("{} has fallen at level {}. It was {by}.", c.name, c.level) };
                self.announce(&t);
                return Some(t);
            }
            Say::Card { mut card } => {
                let p = self.conns.get_mut(&id)?.peer_mut()?;
                let name = p.card.name.clone();
                tidy(&mut card, &name);
                p.card = card.clone();
                self.tell_all(id, &Hear::Join { id, card });
            }
            Say::Move { mut at } => {
                at.tool = clean(&at.tool, 24);
                at.eats = clean(&at.eats, 24);
                self.conns.get_mut(&id)?.peer_mut()?.at = Some(at);
            }
            Say::Cast { cast } if cast.key == 0 || self.owns(id, cast.group) => self.tell_near(id, &Hear::Cast { id, cast }),
            Say::Gesture { key, group, clip, rate } if key == 0 || self.owns(id, group) => self.tell_near(id, &Hear::Gesture { id, key, clip, rate }),
            Say::Near { list } => self.approach(id, list),
            Say::Far { list } => list.into_iter().take(AROUND).for_each(|g| self.away(id, g)),
            Say::Claim { group } => {
                let g = self.groups.get(&group)?;
                if g.near.contains(&id) && g.owner != Some(id) {
                    self.hand_over(group, id);
                }
            }
            Say::Beasts { mut beasts } => {
                beasts.truncate(MOST);
                beasts.retain(|b| self.owns(id, b.group) && b.act.len() <= 48);
                for b in &beasts {
                    self.seen(b.group, b.pos);
                }
                if !beasts.is_empty() {
                    self.tell_near(id, &Hear::Beasts { beasts });
                }
            }
            Say::Souls { mut souls } => {
                souls.truncate(MOST * 2);
                // everybody who lives in a town is a group of their own
                souls.retain(|s| self.owns(id, s.key));
                for s in &souls {
                    self.seen(s.key, s.pos);
                }
                if !souls.is_empty() {
                    self.tell_near(id, &Hear::Souls { souls });
                }
            }
            Say::Figs { mut figs } => {
                figs.truncate(24);
                figs.retain(|f| self.owns(id, f.group));
                for f in &mut figs {
                    f.name = clean(&f.name, 40);
                    self.seen(f.group, f.at.pos);
                }
                if !figs.is_empty() {
                    self.tell_near(id, &Hear::Figs { id, figs });
                }
            }
            Say::Lives { mut lives } => {
                lives.truncate(32);
                lives.retain(|l| l.camp.len() <= 9);
                self.tell_all(id, &Hear::Lives { lives });
            }
            Say::Assault { what } if self.owns(id, what.group) => self.tell_near(id, &Hear::Assault { what }),
            Say::Slain { key, group, by, secs } if self.owns(id, group) => {
                if let Some(g) = self.groups.get_mut(&group).filter(|g| g.dead.len() < MOST) {
                    g.dead.insert(key, Instant::now() + Duration::from_secs_f32(secs.clamp(0.0, 7200.0)));
                }
                self.tell_near(id, &Hear::Slain { key, by });
            }
            Say::Blow { blow } => {
                let to = self.owner(blow.group).filter(|o| *o != id)?;
                self.tell(to, &Hear::Blow { id, blow });
            }
            Say::Stagger { key, group, secs } => {
                let to = self.owner(group).filter(|o| *o != id)?;
                self.tell(to, &Hear::Stagger { key, secs: secs.clamp(0.0, 10.0) });
            }
            Say::Line { key, group, text } if self.owns(id, group) => self.tell_near(id, &Hear::Line { key, text: clean(&text, LINE) }),
            Say::Shout { who, text } => self.tell_near(id, &Hear::Shout { who: clean(&who, 40), text: clean(&text, LINE) }),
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
                if let Some(p) = self.conns.get_mut(&id)?.peer_mut().filter(|_| t > 0) {
                    p.ms = t.min(9999) as u16;
                }
                self.tell(id, &Hear::Pong { t });
            }
            Say::Set { key, v } | Say::Add { key, v } if !v.is_finite() => {
                let _ = key;
            }
            Say::Set { key, v } => {
                let v = self.realm.set(&key, v, false)?;
                self.tell_all(0, &Hear::Numbers { list: vec![(key, v)] });
            }
            Say::Add { key, v } => {
                let v = self.realm.set(&key, v, true)?;
                self.tell_all(0, &Hear::Numbers { list: vec![(key, v)] });
            }
            Say::Word { key, text } => {
                let t = self.realm.say(&key, &text)?;
                self.tell_all(0, &Hear::Words { list: vec![(key, t)] });
            }
            Say::Open { what } => self.tell_near(id, &Hear::Open { id, what: clean(&what, 40) }),
            Say::Camp { mut fire, mut tent } => {
                fire.truncate(4);
                tent.truncate(4);
                self.conns.get_mut(&id)?.peer_mut()?.camp = (fire.clone(), tent.clone());
                self.tell_all(id, &Hear::Camp { id, fire, tent });
            }
            Say::Invite { to, duel } if to != id && self.peer(to).is_some() => {
                if duel && self.duels.iter().any(|d| d.two.contains(&id) || d.two.contains(&to)) {
                    self.sorry(id, "One duel at a time.");
                } else if !duel && self.party(id).is_some_and(|p| self.parties[p].contains(&to)) {
                    self.sorry(id, format!("{} is with you already.", self.name(to)));
                } else if self.invites.insert((id, to, duel)) {
                    self.tell(to, &Hear::Invite { from: id, duel });
                }
            }
            Say::Answer { to, duel, yes } => {
                // only what was asked can be answered
                if !self.invites.remove(&(to, id, duel)) || self.peer(to).is_none() {
                    return None;
                }
                if !yes {
                    self.sorry(to, format!("{} says no.", self.name(id)));
                } else if duel {
                    self.begin_duel(to, id);
                } else {
                    self.join(to, id);
                }
            }
            Say::Part {} => self.part(id),
            Say::Yield {} => self.end_duel(id),
            Say::Offer { quest } => {
                let n = self.party(id)?;
                for i in self.parties[n].clone().into_iter().filter(|i| *i != id) {
                    self.tell(i, &Hear::Offer { from: id, quest: quest.clone() });
                }
            }
            Say::Cast { .. } | Say::Gesture { .. } | Say::Assault { .. } | Say::Slain { .. } | Say::Line { .. } | Say::Invite { .. } => {}
        }
        None
    }

    // ---------- each other ----------
    fn party(&self, id: u32) -> Option<usize> {
        self.parties.iter().position(|p| p.contains(&id))
    }
    fn tell_party(&mut self, n: usize) {
        let members = self.parties[n].clone();
        for i in members.clone() {
            self.tell(i, &Hear::Party { members: members.clone() });
        }
    }
    /// Somebody says yes to going along with somebody else.
    fn join(&mut self, host: u32, id: u32) {
        let n = self.party(host).unwrap_or_else(|| {
            self.parties.push(vec![host]);
            self.parties.len() - 1
        });
        if self.parties[n].len() >= PARTY {
            return self.sorry(id, "Their party is full.");
        }
        let host = self.parties[n][0];
        self.part(id);
        if let Some(n) = self.party(host) {
            self.parties[n].push(id);
            self.tell_party(n);
        } else {
            self.parties.push(vec![host, id]);
            self.tell_party(self.parties.len() - 1);
        }
    }
    fn part(&mut self, id: u32) {
        let Some(n) = self.party(id) else { return };
        self.parties[n].retain(|i| *i != id);
        self.tell(id, &Hear::Party { members: vec![] });
        if self.parties[n].len() < 2 {
            for i in self.parties.remove(n) {
                self.tell(i, &Hear::Party { members: vec![] });
            }
        } else {
            self.tell_party(n);
        }
    }
    fn begin_duel(&mut self, a: u32, b: u32) {
        if self.duels.iter().any(|d| d.two.contains(&a) || d.two.contains(&b)) {
            return self.sorry(b, "One duel at a time.");
        }
        self.duels.push(Duel { two: [a, b], since: Instant::now() });
        self.tell(a, &Hear::Duel { with: b, on: true, won: false });
        self.tell(b, &Hear::Duel { with: a, on: true, won: false });
    }
    /// Somebody has lost their duel, or is not there any more to win it.
    fn end_duel(&mut self, loser: u32) {
        let Some(n) = self.duels.iter().position(|d| d.two.contains(&loser)) else { return };
        let [a, b] = self.duels.remove(n).two;
        let winner = if a == loser { b } else { a };
        self.tell(winner, &Hear::Duel { with: loser, on: false, won: true });
        self.tell(loser, &Hear::Duel { with: winner, on: false, won: false });
        let t = format!("{} has beaten {} in a duel.", self.name(winner), self.name(loser));
        self.announce(&t);
    }

    // ---------- monsters and people ----------
    fn approach(&mut self, id: u32, list: Vec<(u32, [f32; 2])>) {
        let have = self.groups.values().filter(|g| g.near.contains(&id)).count();
        let (mut mine, mut others) = (Vec::new(), Vec::new());
        for (group, at) in list.into_iter().filter(|g| g.0 < PERSONAL).take(AROUND.saturating_sub(have)) {
            let g = self.groups.entry(group).or_default();
            if g.near.contains(&id) {
                continue;
            }
            if g.near.is_empty() {
                g.at = at;
            }
            g.near.push(id);
            let free = g.owner.is_none();
            if free {
                g.owner = Some(id);
            }
            let dead = self.dead(group);
            if free { mine.push((group, dead)) } else { others.push((group, dead)) }
        }
        if !mine.is_empty() {
            self.tell(id, &Hear::Yours { groups: mine });
        }
        if !others.is_empty() {
            self.tell(id, &Hear::NotYours { groups: others });
        }
    }
    /// Who has died in a group, and how long until others take their places.
    fn dead(&mut self, group: u32) -> Vec<(u32, f32)> {
        let Some(g) = self.groups.get_mut(&group) else { return Vec::new() };
        let now = Instant::now();
        g.dead.retain(|_, t| *t > now);
        g.dead.iter().map(|(k, t)| (*k, (*t - now).as_secs_f32())).collect()
    }
    fn hand_over(&mut self, group: u32, to: u32) {
        let dead = self.dead(group);
        let Some(g) = self.groups.get_mut(&group) else { return };
        let was = g.owner.replace(to).filter(|o| *o != to);
        if let Some(o) = was {
            self.tell(o, &Hear::NotYours { groups: vec![(group, dead.clone())] });
        }
        self.tell(to, &Hear::Yours { groups: vec![(group, dead)] });
    }
    fn away(&mut self, id: u32, group: u32) {
        let Some(g) = self.groups.get_mut(&group) else { return };
        g.near.retain(|i| *i != id);
        if g.owner == Some(id) {
            g.owner = None;
            if let Some((n, _)) = self.nearest(group) {
                self.hand_over(group, n);
            }
        }
        let now = Instant::now();
        let g = &self.groups[&group];
        // an empty dungeon forgets its dead
        if g.near.is_empty() && ((FLOORS..ABOVE).contains(&group) || g.dead.values().all(|t| *t <= now)) {
            self.groups.remove(&group);
        }
    }
    /// How far somebody is from a group.
    fn gap(&self, group: u32, id: u32) -> f32 {
        let g = &self.groups[&group];
        self.peer(id).and_then(|p| p.at.as_ref()).map_or(1e6, |a| (a.pos[0] - g.at[0]).hypot(a.pos[2] - g.at[1]))
    }
    fn nearest(&self, group: u32) -> Option<(u32, f32)> {
        self.groups[&group].near.iter().map(|i| (*i, self.gap(group, *i))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// Whoever stands closer takes over.
    fn balance(&mut self) {
        let now = Instant::now();
        self.groups.retain(|_, g| !g.near.is_empty() || g.dead.values().any(|t| *t > now));
        for k in self.groups.iter().filter(|g| !(FLOORS..ABOVE).contains(g.0) && g.1.near.len() > 1).map(|g| *g.0).collect::<Vec<_>>() {
            let (Some(o), Some((n, d))) = (self.groups[&k].owner, self.nearest(k)) else { continue };
            let was = self.gap(k, o);
            if n != o && was > 45.0 && d < was * 0.8 {
                self.hand_over(k, n);
            }
        }
    }

    // ---------- time ----------
    /// Twenty times a second.
    pub fn tick(&mut self, dt: f64) {
        self.beat += 1;
        let day = self.realm.day;
        let (turned, gone) = self.realm.tick(dt);
        if turned || self.realm.day != day || self.beat.is_multiple_of(100) {
            self.tell_world();
        }
        for l in gone.chunks(2000) {
            self.tell_all(0, &Hear::Numbers { list: l.iter().map(|k| (k.clone(), 0.0)).collect() });
        }
        let slow = self.beat.is_multiple_of(20);
        if slow {
            self.balance();
            for id in self.conns.keys().copied().collect::<Vec<_>>() {
                self.write_down(id, false);
            }
            // a duel is over when somebody runs away from it, or when it has gone on for ever
            let far: Vec<u32> = self.duels.iter().filter_map(|d| {
                let at = d.two.map(|i| self.peer(i).and_then(|p| p.at.as_ref()));
                let [Some(a), Some(b)] = at else { return None };
                (far(a, b) > 90.0 || d.since.elapsed().as_secs() > 900).then_some(d.two[0])
            }).collect();
            far.into_iter().for_each(|i| self.end_duel(i));
        }
        if self.beat.is_multiple_of(60) {
            let ms = self.peers().map(|(i, p)| (i, p.ms)).collect();
            self.tell_all(0, &Hear::Pings { ms });
        }
        // those far away are told of once a second
        let at: Vec<(u32, Move)> = self.peers().filter_map(|(i, p)| p.at.clone().map(|a| (i, a))).collect();
        for (id, c) in self.conns.iter_mut() {
            let Some(p) = c.peer() else { continue };
            let l: Vec<(u32, Move)> = at.iter().filter(|(i, a)| i != id && (slow || p.at.as_ref().is_some_and(|q| far(a, q) < WIDE))).cloned().collect();
            if !l.is_empty() {
                send(c, &Arc::new(frame(&Hear::Moves { at: l })));
            }
        }
    }
    pub fn tell_world(&mut self) {
        let (clock, day, sky) = (self.realm.clock, self.realm.day, self.realm.sky);
        self.tell_all(0, &Hear::World { clock, day, sky });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::scratch;
    use std::sync::mpsc::{sync_channel, Receiver};
    fn card(name: &str) -> Card {
        Card { name: name.into(), class: "knight".into(), level: 3, weapon: 0, armour: 0, might: 1.0, look: String::new() }
    }
    fn hero(name: &str) -> String {
        format!("eldoria 11\nname {name}\n# gold 5\n")
    }
    fn at(x: f32) -> Say {
        Say::Move { at: Move { place: 0, pos: [x, 0., 0.], vel: [0.; 2], air: 0., yaw: 0., aim_yaw: 0., aim_at: [0.; 3], life: 10., max: 10., flags: 1, horse: 255, umbrella: 255, wanted: 255, tool: String::new(), eats: String::new(), sips: 0 } }
    }
    type Ear = Receiver<Arc<Vec<u8>>>;
    fn hub(n: &str, f: impl FnOnce(&mut Config)) -> Hub {
        let mut c = Config { dir: scratch(n), ..Default::default() };
        f(&mut c);
        Hub::new(c, 5)
    }
    fn knock(h: &mut Hub, id: u32) -> Ear {
        let (a, b) = sync_channel(4000);
        h.open(id, IpAddr::from([127, 0, 0, 1]), a, Default::default());
        b
    }
    fn heard(e: &Ear) -> Vec<Hear> {
        e.try_iter().map(|f| read::<Hear>(&mut &f[..], LONGEST).unwrap()).collect()
    }
    /// Goes through the door the way the game does. Gives everything that was said.
    fn login(h: &mut Hub, id: u32, who: &str, pass: &str, door: &str, new: bool) -> (Ear, Vec<Hear>) {
        let e = knock(h, id);
        h.hear(id, Say::Hello { protocol: PROTOCOL, account: who.into() });
        let l = heard(&e);
        let Some(Hear::Door { nonce, salt, .. }) = l.first() else { return (e, l) };
        let who = link::plain(who);
        // few rounds are enough for a test, and the proof has to be made with as many as the lock
        let rounds = if let Some(Hear::Door { rounds, .. }) = l.first() { *rounds } else { 1 };
        let key = if new { secret::lock(pass, salt, rounds).to_vec() } else { vec![] };
        h.hear(id, Say::Login { proof: secret::proof(pass, salt, rounds, nonce, &who).to_vec(), door: link::door(door, nonce).to_vec(), key });
        let l = heard(&e);
        (e, l)
    }
    /// Somebody in the world.
    fn join(h: &mut Hub, id: u32, name: &str, x: f32) -> Ear {
        let e = knock(h, id);
        let c = h.conns.get_mut(&id).unwrap();
        (c.account, c.stage) = (name.to_lowercase(), Stage::Home);
        let _ = h.store.make(&name.to_lowercase(), &hero(name));
        h.hear(id, Say::Enter { slot: 0, card: card("somebody else") });
        h.hear(id, at(x));
        e
    }
    fn beast(key: u32) -> Beast {
        Beast { key, group: key, kind: 0, tier: 0, pos: [0.; 3], vel: [0.; 2], air: 0., yaw: 0., hp: 1., max: 1., flags: 0, act: vec![] }
    }
    fn yours(l: &[Hear], g: u32) -> Option<usize> {
        l.iter().find_map(|m| if let Hear::Yours { groups } = m { groups.iter().find(|q| q.0 == g).map(|q| q.1.len()) } else { None })
    }
    fn others(l: &[Hear], g: u32) -> bool {
        l.iter().any(|m| matches!(m, Hear::NotYours { groups } if groups.iter().any(|q| q.0 == g)))
    }
    #[test]
    fn the_door_is_kept() {
        let mut h = hub("door", |c| c.password = "x".into());
        let e = knock(&mut h, 1);
        h.hear(1, Say::Hello { protocol: PROTOCOL + 1, account: "anna".into() });
        assert!(matches!(&heard(&e)[..], [Hear::Refused { .. }]));
        let e = knock(&mut h, 2);
        h.hear(2, Say::Chat { text: "hello?".into() });
        assert!(matches!(&heard(&e)[..], [Hear::Refused { .. }]) && h.lost().contains(&2));
        assert!(matches!(&login(&mut h, 3, "Anna", "hemligt", "y", true).1[..], [Hear::Refused { .. }]), "the server's own password");
        assert!(matches!(&login(&mut h, 4, "Anna", "hemligt", "x", false).1[..], [Hear::Refused { .. }]), "nobody there yet");
        assert!(matches!(&login(&mut h, 5, "Anna", "hemligt", "x", true).1[..], [Hear::Welcome { .. }, Hear::Ready {}]));
        assert!(matches!(&login(&mut h, 6, "anna", "gissning", "x", false).1[..], [Hear::Refused { .. }]));
        // a new account under an old name does not open the old one
        assert!(matches!(&login(&mut h, 7, "anna", "gissning", "x", true).1[..], [Hear::Refused { .. }]));
        h.conf.newcomers = false;
        assert!(matches!(&login(&mut h, 8, "bo", "b", "x", true).1[..], [Hear::Refused { .. }]));
        // nothing on the disk tells the password
        let t = std::fs::read_to_string(h.conf.dir.join("accounts/616e6e61/account.txt")).unwrap();
        assert!(!t.contains("hemligt"));
        // guessing is slow work
        for i in 10..30 {
            login(&mut h, i, "anna", "gissning", "y", false);
        }
        assert!(matches!(&login(&mut h, 40, "anna", "hemligt", "x", false).1[..], [Hear::Refused { why }] if why.contains("Wait")));
    }
    #[test]
    fn heroes_live_on_the_server() {
        let mut h = hub("heroes", |_| {});
        let (e, _) = login(&mut h, 1, "Anna", "p", "", true);
        h.hear(1, Say::Make { text: hero("Mira") });
        assert_eq!(heard(&e), [Hear::Hero { slot: 0, text: hero("Mira") }]);
        h.hear(1, Say::Make { text: hero("mira") });
        assert!(matches!(&heard(&e)[..], [Hear::Sorry { .. }]));
        h.hear(1, Say::Enter { slot: 0, card: card("The King") });
        assert!(heard(&e).iter().any(|m| matches!(m, Hear::Entered { name, .. } if name == "Mira")));
        let richer = hero("Mira") + "# bag.potion 3\n";
        h.hear(1, Say::Save { text: hero("Kai") });
        assert_eq!(heard(&e).last(), Some(&Hear::Saved { ok: false }), "nobody turns into somebody else");
        h.hear(1, Say::Save { text: richer.clone() });
        assert_eq!(heard(&e).last(), Some(&Hear::Saved { ok: true }));
        // the line breaks, and the last that was heard is what counts
        h.close(1);
        let (e, l) = login(&mut h, 2, "anna", "p", "", false);
        assert!(l.contains(&Hear::Hero { slot: 0, text: richer.clone() }));
        // back among one's heroes, and out again
        h.hear(2, Say::Enter { slot: 0, card: card("") });
        heard(&e);
        h.hear(2, Say::Quit { text: hero("Mira") });
        assert_eq!(heard(&e)[1..], [Hear::Hero { slot: 0, text: hero("Mira") }, Hear::Saved { ok: true }]);
        assert_eq!(h.count(), 0);
        // death is final
        h.hear(2, Say::Enter { slot: 0, card: card("") });
        h.hear(2, Say::Bury { by: "a goose".into() });
        h.hear(2, Say::Save { text: richer });
        h.hear(2, Say::Quit { text: hero("Mira") });
        assert!(heard(&e).ends_with(&[Hear::Gone { slot: 0 }, Hear::Saved { ok: true }]));
        assert!(h.store.heroes("anna").is_empty());
        assert!(std::fs::read_to_string(h.conf.dir.join("fallen.txt")).unwrap().contains("a goose"));
    }
    #[test]
    fn the_second_one_in_takes_the_place_of_the_first() {
        let mut h = hub("twice", |_| {});
        let (a, _) = login(&mut h, 1, "Anna", "p", "", true);
        h.hear(1, Say::Make { text: hero("Mira") });
        h.hear(1, Say::Enter { slot: 0, card: card("") });
        h.hear(1, Say::Save { text: hero("Mira") + "# x 1\n" });
        heard(&a);
        let (_, l) = login(&mut h, 2, "anna", "p", "", false);
        assert!(l.iter().any(|m| matches!(m, Hear::Hero { text, .. } if text.contains("# x 1"))));
        assert!(heard(&a).iter().any(|m| matches!(m, Hear::Refused { .. })) && h.lost() == [1]);
        // what the first one still says is not heard
        h.hear(1, Say::Save { text: hero("Mira") + "# x 2\n" });
        assert!(!h.store.heroes("anna")[&0].contains("# x 2"));
        // a forgotten password
        assert!(h.unlock("Anna") && !h.unlock("nobody"));
        let (_, l) = login(&mut h, 3, "anna", "ny", "", true);
        assert!(l.iter().any(|m| matches!(m, Hear::Hero { .. })));
    }
    #[test]
    fn one_moves_the_monsters_and_the_rest_watch() {
        let mut h = hub("move", |_| {});
        let ea = join(&mut h, 1, "Anna", 10.);
        let eb = join(&mut h, 2, "Bo", 20.);
        h.hear(1, Say::Near { list: vec![(4, [0., 0.]), (5, [0., 0.])] });
        h.hear(2, Say::Near { list: vec![(4, [0., 0.])] });
        let (a, b) = (heard(&ea), heard(&eb));
        assert!(yours(&a, 4) == Some(0) && yours(&a, 5) == Some(0) && yours(&b, 4).is_none() && others(&b, 4));
        // only the one who moves them is believed
        h.hear(2, Say::Beasts { beasts: vec![beast(4)] });
        assert!(heard(&ea).is_empty());
        h.hear(1, Say::Beasts { beasts: vec![beast(4), beast(9)] });
        assert!(matches!(&heard(&eb)[..], [Hear::Beasts { beasts }] if beasts.len() == 1));
        // a blow goes to the one who moves the monster
        let blow = Blow { key: 4, group: 4, n: 5., dir: [0.; 3], kb: 0., stun: 0., elem: 0, freeze: 0., root: 0., lift: 0., flags: 0 };
        h.hear(2, Say::Blow { blow: blow.clone() });
        assert_eq!(heard(&ea), [Hear::Blow { id: 2, blow }]);
        // what is dead stays dead for whoever takes over
        h.hear(1, Say::Slain { key: 4, group: 4, by: 2, secs: 90. });
        assert_eq!(heard(&eb), [Hear::Slain { key: 4, by: 2 }]);
        h.close(1);
        assert_eq!(yours(&heard(&eb), 4), Some(1));
        // one's own companions need no asking
        let g = PERSONAL + 2;
        let ea = join(&mut h, 3, "Cid", 10.);
        heard(&ea);
        h.hear(2, Say::Beasts { beasts: vec![Beast { group: g, ..beast(77) }] });
        h.hear(3, Say::Beasts { beasts: vec![Beast { group: g, ..beast(77) }] });
        assert_eq!((heard(&ea).len(), heard(&eb).iter().filter(|m| matches!(m, Hear::Beasts { .. })).count()), (1, 0));
    }
    #[test]
    fn whoever_is_closer_or_talks_to_them_takes_over() {
        let mut h = hub("closer", |_| {});
        let ea = join(&mut h, 1, "Anna", 10.);
        let eb = join(&mut h, 2, "Bo", 20.);
        for i in [1, 2] {
            h.hear(i, Say::Near { list: vec![(4, [0., 0.]), (420_003, [0., 0.])] });
        }
        heard(&ea);
        heard(&eb);
        h.balance();
        assert!(heard(&ea).is_empty());
        h.hear(2, Say::Claim { group: 420_003 });
        assert!(others(&heard(&ea), 420_003) && yours(&heard(&eb), 420_003).is_some());
        h.hear(1, at(100.));
        h.balance();
        assert!(others(&heard(&ea), 4) && yours(&heard(&eb), 4).is_some());
        // somebody who walks takes the measure along
        h.hear(2, Say::Souls { souls: vec![Soul { key: 420_003, pos: [100., 0., 0.], yaw: 0., speed: 0., state: 0, foe: (0, 0), hp: 1., max: 1. }] });
        h.balance();
        assert!(yours(&heard(&ea), 420_003).is_some());
    }
    #[test]
    fn the_shops_are_the_same_for_everybody() {
        let mut h = hub("shops", |_| {});
        let ea = join(&mut h, 1, "Anna", 0.);
        assert!(heard(&ea).contains(&Hear::Steward { on: true }));
        h.hear(1, Say::Set { key: "stock.empire.kitchen.bread".into(), v: 3. });
        h.hear(1, Say::Set { key: "gold".into(), v: 3. });
        let eb = join(&mut h, 2, "Bo", 9000.);
        assert!(heard(&eb).iter().any(|m| matches!(m, Hear::Numbers { list } if list.iter().any(|n| n.0 == "stock.empire.kitchen.bread" && n.1 == 3.) && !list.iter().any(|n| n.0 == "gold"))));
        heard(&ea);
        h.hear(1, Say::Add { key: "stock.empire.kitchen.bread".into(), v: -1. });
        h.hear(2, Say::Add { key: "stock.empire.kitchen.bread".into(), v: -1. });
        let last = Hear::Numbers { list: vec![("stock.empire.kitchen.bread".into(), 1.)] };
        assert_eq!((heard(&ea).last(), heard(&eb).last()), (Some(&last), Some(&last)));
        // somebody else keeps shop when the first one leaves, and a dead hero's shop is let again
        h.hear(1, Say::Word { key: "lot.mill.owner".into(), text: "Anna".into() });
        h.hear(1, Say::Word { key: "ring.by".into(), text: "Anna".into() });
        heard(&eb);
        h.hear(1, Say::Bury { by: "a goose".into() });
        h.close(1);
        let l = heard(&eb);
        assert!(l.contains(&Hear::Steward { on: true }));
        assert!(["lot.mill.owner", "ring.by"].iter().all(|k| l.contains(&Hear::Words { list: vec![(k.to_string(), String::new())] })));
    }
    #[test]
    fn friends_go_together_and_fight_each_other() {
        let mut h = hub("friends", |_| {});
        let e = [join(&mut h, 1, "Anna", 0.), join(&mut h, 2, "Bo", 1.), join(&mut h, 3, "Cid", 2.)];
        e.iter().for_each(|e| { heard(e); });
        h.hear(2, Say::Answer { to: 1, duel: false, yes: true });
        assert!(h.parties.is_empty(), "nobody asked");
        h.hear(1, Say::Invite { to: 2, duel: false });
        assert_eq!(heard(&e[1]), [Hear::Invite { from: 1, duel: false }]);
        h.hear(2, Say::Answer { to: 1, duel: false, yes: true });
        assert_eq!(heard(&e[0]), [Hear::Party { members: vec![1, 2] }]);
        h.hear(2, Say::Invite { to: 3, duel: false });
        h.hear(3, Say::Answer { to: 2, duel: false, yes: true });
        assert_eq!(h.parties, [vec![1, 2, 3]]);
        heard(&e[2]);
        let quest = Quest { id: 104, hunt: 2, n: 5, gold: 90 };
        h.hear(1, Say::Offer { quest: quest.clone() });
        assert_eq!(heard(&e[2]), [Hear::Offer { from: 1, quest }]);
        h.hear(1, Say::Part {});
        h.close(2);
        assert!(h.parties.is_empty());
        h.hear(1, Say::Invite { to: 3, duel: true });
        h.hear(3, Say::Answer { to: 1, duel: true, yes: true });
        e.iter().for_each(|e| { heard(e); });
        h.hear(3, Say::Yield {});
        assert!(heard(&e[0]).contains(&Hear::Duel { with: 3, on: false, won: true }) && heard(&e[2]).contains(&Hear::Duel { with: 1, on: false, won: false }));
        assert!(h.duels.is_empty());
    }
    #[test]
    fn those_far_away_or_below_ground_are_not_seen() {
        let mut h = hub("far", |_| {});
        let _ea = join(&mut h, 1, "Anna", 0.);
        let eb = join(&mut h, 2, "Bo", 5000.);
        heard(&eb);
        h.hear(1, Say::Gesture { key: 0, group: 0, clip: 1, rate: 1. });
        assert!(heard(&eb).is_empty());
        h.hear(1, Say::Chat { text: " hej\n ".into() });
        assert_eq!(heard(&eb), [Hear::Chat { id: 1, text: "hej".into() }]);
    }
    #[test]
    fn whoever_does_not_listen_is_let_go() {
        let mut h = hub("slow", |_| {});
        let e = join(&mut h, 1, "Slow", 0.);
        for _ in 0..5000 {
            h.announce("hello");
        }
        assert_eq!(h.lost(), [1]);
        drop(e);
    }
}
