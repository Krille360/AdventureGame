//! Everybody who is there, what they are told, and who moves whom.
//!
//! Monsters, animals and people belong to groups: a camp, a dungeon floor, or one of them alone. They are moved here on
//! the server, by the players' doubles (`eldoria::play::online::double`): every player has one, that stands where they
//! stand and moves whoever is near. The first double that comes near a group moves it. When its player leaves, or
//! somebody else stands closer or talks to them, it is handed over, and everyone is shown what happens.
//!
//! Should a double fail, whoever has lost it moves what is near them until another has come.

use crate::config::Config;
use crate::desk::{log, note};
use crate::guild::Guest;
use crate::realm::Realm;
use crate::store::{called, Store};
use crate::watch::{possible, Seen, Watch};
use lore::deeds::{judge, Fallen, No, Told};
use lore::growth::{self, share};
use lore::prey::{fill_board, prey, Prey, Sort, BROOD};
use lore::estates;
use lore::trade::{lot_key, rent_day, vacate, Rent};
use lore::{Books, Hero};
use eldoria::play::online::{double::Cue, Arrival};
use eldoria::shelf::Shelf;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, SyncSender, TrySendError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use wire::glic::Trouble;
use wire::json::quote;
use wire::*;

/// How far one sees what others do, and how far away somebody is only a dot on the map.
const SIGHT: f32 = 320.0;
const WIDE: f32 = 600.0;
/// How far off somebody's voice is heard.
const EARSHOT: f32 = 32.0;
/// From here on groups go about, and are where they were last seen.
const ROAMING: u32 = 400_000;
/// No group is larger than this, and nobody is near more groups.
const MOST: usize = 256;
const AROUND: usize = 2000;
/// So many wrong passwords or tickets in ten minutes from one address, and it has to wait.
const TRIES: usize = 12;
/// So many presets are written down for one connection in a minute. A full shelf that comes to a new server is far less.
const PRESETS: u32 = 500;

pub type Out = SyncSender<Arc<Vec<u8>>>;
const OUT: &str = "You are not welcome here any more.";
/// How far somebody has come.
enum Stage {
    Knocking,
    /// Has been told what is needed to come in.
    Asked { nonce: Vec<u8> },
    /// Has handed over a ticket, and GLic is asked about it.
    Checking,
    /// Sits among their heroes.
    Home,
    World(Box<Peer>),
}
struct Conn {
    out: Out,
    ip: IpAddr,
    /// Set once somebody is let in: from then on they may say long things.
    trusted: Arc<AtomicBool>,
    /// Who it is at GLic, and what they are called there.
    account: String,
    tag: String,
    /// The presets they keep here, and how many have been written since when.
    shelf: Shelf,
    shelved: (Instant, u32),
    stage: Stage,
    /// Too slow to listen, or asked to leave. Gone at the next opportunity.
    lost: bool,
}
/// A program without pictures that moves everybody around a player.
struct Double {
    ear: Sender<Result<Hear, String>>,
    /// Whether it has said anything yet. Until then nothing can be left to it.
    ready: bool,
    /// Monsters that belong to nobody's home, and came for this very player.
    stray: HashMap<u32, Seen>,
    /// When it was last told of its player's books.
    told: Instant,
}
struct Peer {
    slot: u8,
    card: Card,
    at: Option<Move>,
    ms: u16,
    camp: (Vec<f32>, Vec<f32>),
    /// The hero as the server knows it, and what it has seen of them lately.
    watch: Watch,
    /// Whether something has not been written down yet, and when something last was.
    new: bool,
    wrote: Instant,
    buried: bool,
}
#[derive(Default)]
struct Group {
    owner: Option<u32>,
    near: Vec<u32>,
    at: [f32; 2],
    dead: HashMap<u32, Instant>,
    /// Monsters that are hurt or angry.
    seen: HashMap<u32, Seen>,
    /// An adventurer whom a player has taken along to the ring.
    lent: bool,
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
    doubles: BTreeMap<u32, Double>,
    /// Where doubles are made, if anywhere.
    pub stage: Option<Sender<Cue>>,
    /// Those who have lost their double, and when they get another. How many have been lost.
    lame: Vec<(u32, Instant)>,
    fell: u32,
    groups: HashMap<u32, Group>,
    parties: Vec<Vec<u32>>,
    duels: Vec<Duel>,
    invites: HashSet<(u32, u32, bool)>,
    wrong: HashMap<IpAddr, Vec<Instant>>,
    beat: u64,
    /// How much has been said to the server since that was written down last.
    heard: u64,
    /// Seconds since the shops were last filled.
    trade: f64,
    /// How much those who were here last had learned: the apothecaries brew for them.
    level: u32,
    began: Instant,
    /// Why nobody is let in just now, if nobody is.
    pub shut: Option<String>,
    /// What GLic calls this server and its game. Empty when GLic does not know it.
    pub known: (String, String),
    /// Tickets GLic has to be asked about: who has come with them, and what was made up for them.
    pub wants: Vec<(u32, String, String)>,
    /// What players are saying just now to somebody in the world, and what has been said and has to be listened to: by whom,
    /// how it sounded and which names could come up.
    speaking: HashMap<u32, (voice::Unpacker, Vec<f32>)>,
    pub spoken: Vec<(u32, Vec<f32>, String)>,
    /// What everybody has been told about both.
    told: (bool, bool),
}
/// Days, as the people outside count them.
fn today() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1.0, |t| (t.as_secs() / 86400) as f64)
}
/// How far it is between two. Those on the same stairs to a dungeon see each other, though they may be at two ends of them.
fn far(a: &Move, b: &Move) -> f32 {
    lore::wells::apart((a.place, a.pos), (b.place, b.pos))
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
    pub fn new(conf: Config, store: Store, seed: u64) -> Result<Hub, String> {
        let mut realm = Realm::new(seed);
        let t = store.world()?;
        if !t.is_empty() {
            realm.recall(&t);
        }
        // nobody stands in the ring when the gates open
        realm.words.remove("ring.by");
        eldoria::play::haul::prepare();
        realm.open_shops();
        realm.news = Default::default();
        Ok(Hub { conf, store, realm, conns: BTreeMap::new(), doubles: BTreeMap::new(), stage: None, lame: Vec::new(), fell: 0, groups: HashMap::new(), parties: Vec::new(), duels: Vec::new(), invites: HashSet::new(), wrong: HashMap::new(), beat: 0, heard: 0, trade: 0.0, level: 5, began: Instant::now(), shut: None, known: Default::default(), wants: Vec::new(), speaking: HashMap::new(), spoken: Vec::new(), told: (true, true) })
    }

    // ---------- telling ----------
    pub fn tell(&mut self, id: u32, m: &Hear) {
        if let Some(d) = self.double(id) {
            let _ = d.ear.send(Ok(m.clone()));
        } else if let Some(c) = self.conns.get_mut(&id) {
            send(c, &Arc::new(frame(m)));
        }
    }
    fn peers(&self) -> impl Iterator<Item = (u32, &Peer)> {
        self.conns.iter().filter_map(|(i, c)| Some((*i, c.peer()?)))
    }
    fn peer(&self, id: u32) -> Option<&Peer> {
        self.conns.get(&id)?.peer()
    }
    /// Everybody in the world but one. Their doubles have to know who is there and what the world remembers.
    fn tell_all(&mut self, but: u32, m: &Hear) {
        let f = Arc::new(frame(m));
        self.conns.iter_mut().filter(|(i, c)| **i != but && c.peer().is_some()).for_each(|(_, c)| send(c, &f));
        if !matches!(m, Hear::Chat { .. } | Hear::Pings { .. } | Hear::Closing {}) {
            self.doubles.iter().filter(|(i, _)| **i | DOUBLE != but).for_each(|(_, d)| drop(d.ear.send(Ok(m.clone()))));
        }
    }
    /// Everyone who is close enough to somebody to see what they do, and what those do whom their double moves.
    fn tell_near(&mut self, id: u32, m: &Hear) {
        let Some(at) = self.peer(id & !DOUBLE).and_then(|p| p.at.clone()) else { return };
        let f = Arc::new(frame(m));
        let near: Vec<u32> = self.peers().filter(|(_, p)| p.at.as_ref().is_some_and(|q| far(&at, q) < SIGHT)).map(|p| p.0).collect();
        for i in near {
            if let Some(c) = self.conns.get_mut(&i).filter(|_| i != id) {
                send(c, &f);
            }
            if let Some(d) = self.doubles.get(&i).filter(|_| i | DOUBLE != id) {
                let _ = d.ear.send(Ok(m.clone()));
            }
        }
    }

    // ---------- the players' doubles ----------
    fn double(&mut self, id: u32) -> Option<&mut Double> {
        self.doubles.get_mut(&(id & !DOUBLE)).filter(|_| id & DOUBLE != 0)
    }
    /// Whether somebody may move others: a double always, and a player only as long as they have none.
    fn mover(&self, id: u32) -> bool {
        id & DOUBLE != 0 || !self.doubles.get(&id).is_some_and(|d| d.ready)
    }
    /// Asks for somebody to move whoever is near a player.
    fn send_for_double(&mut self, id: u32) {
        let (Some(stage), Some(p)) = (&self.stage, self.peer(id)) else { return };
        let (ear, hears) = std::sync::mpsc::channel();
        let arrival = Arrival { you: id | DOUBLE, name: p.card.name.clone(), numbers: self.realm.numbers.iter().map(|(k, v)| (k.clone(), *v)).collect(), words: self.realm.words.iter().map(|(k, v)| (k.clone(), v.clone())).collect(), clock: self.realm.clock, day: self.realm.day, sky: self.realm.sky };
        let welcome = link::Welcome { tag: String::new(), server: self.conf.title().into(), motd: String::new(), pvp: self.conf.pvp, wild: self.conf.wild, vouched: true, heroes: Vec::new(), presets: Vec::new() };
        for (i, p) in self.peers() {
            let _ = ear.send(Ok(Hear::Join { id: i, card: p.card.clone() }));
            if !p.camp.0.is_empty() || !p.camp.1.is_empty() {
                let _ = ear.send(Ok(Hear::Camp { id: i, fire: p.camp.0.clone(), tent: p.camp.1.clone() }));
            }
        }
        if stage.send(Cue::Enter { id, hero: p.watch.hero.text(), welcome: Box::new(welcome), arrival: Box::new(arrival), ear: hears }).is_ok() {
            self.doubles.insert(id, Double { ear, ready: false, stray: HashMap::new(), told: Instant::now() });
        }
    }
    /// A double is there, and from now on nobody but doubles moves anybody.
    fn takes_the_stage(&mut self, id: u32) {
        if let Some(d) = self.doubles.get_mut(&id).filter(|d| !d.ready) {
            d.ready = true;
            self.tell(id, &Hear::Kept { on: true });
        }
    }
    fn dismiss(&mut self, id: u32) {
        self.lame.retain(|l| l.0 != id);
        if self.doubles.remove(&id).is_none() {
            return;
        }
        if let Some(s) = &self.stage {
            let _ = s.send(Cue::Leave { id });
        }
        for g in self.groups.iter().filter(|g| g.1.near.contains(&(id | DOUBLE))).map(|g| *g.0).collect::<Vec<_>>() {
            self.away(id | DOUBLE, g);
        }
    }
    /// Something broke in somebody's world. Until there is a new one, they and those near them do as well as they can.
    pub fn stumbled(&mut self, id: u32) -> Option<String> {
        let id = id & !DOUBLE;
        self.dismiss(id);
        self.fell += 1;
        self.peer(id)?;
        self.tell(id, &Hear::Kept { on: false });
        // a little longer every time, so that nothing is made only to break
        self.lame.push((id, Instant::now() + Duration::from_secs(3 * self.fell.min(100) as u64)));
        Some(format!("{}Something went wrong in the world around {}. It is made anew in a moment, and what broke is in the log", self.mark(id), self.name(id)))
    }
    pub fn announce(&mut self, t: &str) {
        self.tell_all(0, &Hear::Chat { id: 0, text: clean(t, LINE) });
    }
    fn sorry(&mut self, id: u32, why: impl Into<String>) {
        self.tell(id, &Hear::Sorry { why: why.into() });
    }

    // ---------- the door ----------
    pub fn open(&mut self, id: u32, ip: IpAddr, out: Out, trusted: Arc<AtomicBool>) {
        self.conns.insert(id, Conn { out, ip, trusted, account: String::new(), tag: String::new(), shelf: Shelf::default(), shelved: (Instant::now(), 0), stage: Stage::Knocking, lost: false });
    }
    fn refuse(&mut self, id: u32, why: impl Into<String>) -> Option<String> {
        self.tell(id, &Hear::Refused { why: why.into() });
        self.kick(id);
        None
    }
    fn hello(&mut self, id: u32, protocol: u32) -> Option<String> {
        if protocol != PROTOCOL {
            let why = if protocol < PROTOCOL { "Your game is older than this server. Update the game." } else { "This server is older than your game. Ask for it to be updated." };
            return self.refuse(id, format!("{why}{}", self.conf.where_to()));
        }
        if let Some(why) = self.shut.clone() {
            return self.refuse(id, why);
        }
        let c = self.conns.get(&id)?;
        if self.store.banned(&c.ip.to_string()) {
            return self.refuse(id, OUT);
        }
        let now = Instant::now();
        let w = self.wrong.entry(c.ip).or_default();
        w.retain(|t| now - *t < Duration::from_secs(600));
        if w.len() >= TRIES {
            return self.refuse(id, "Too many wrong passwords. Wait a few minutes.");
        }
        let nonce = secret::chance().to_vec();
        self.conns.get_mut(&id)?.stage = Stage::Asked { nonce: nonce.clone() };
        let (name, product) = self.known.clone();
        self.tell(id, &Hear::Door { nonce, locked: !self.conf.password.is_empty(), server: self.conf.title().into(), id: name, product, build: build().into() });
        None
    }
    fn login(&mut self, id: u32, ticket: String, made: String, door: &[u8], theirs: &str) -> Option<String> {
        // everybody plays the very same game, or the sums do not come out the same
        if theirs != build() {
            return self.refuse(id, link::another(theirs, build(), &self.conf.where_to()));
        }
        let c = self.conns.get_mut(&id)?;
        let ip = c.ip;
        let Stage::Asked { nonce } = std::mem::replace(&mut c.stage, Stage::Checking) else { return self.refuse(id, "One knocks first.") };
        if !self.conf.password.is_empty() && !secret::same(door, &link::door(&self.conf.password, &nonce)) {
            self.wrong.entry(ip).or_default().push(Instant::now());
            return self.refuse(id, "That is not the server's password.");
        }
        if self.known.0.is_empty() {
            return self.refuse(id, "GLic does not know this server yet. Whoever runs it has to give it an identity.");
        }
        let plain = |t: &str| t.bytes().all(|b| b.is_ascii_graphic() && b != b'|');
        if ticket.is_empty() || !(16..=64).contains(&made.len()) || !plain(&ticket) || !plain(&made) {
            return self.refuse(id, "One needs a ticket from GLic.");
        }
        self.wants.push((id, ticket, made));
        None
    }
    /// GLic has answered about somebody's ticket.
    pub fn guest(&mut self, id: u32, r: Result<Guest, Trouble>) -> Option<String> {
        let c = self.conns.get(&id).filter(|c| !c.lost && matches!(c.stage, Stage::Checking))?;
        let ip = c.ip;
        let g = match r {
            Ok(g) => g,
            Err(e) => {
                if matches!(e.code.as_str(), "invalid_ticket" | "ticket_used" | "ticket_mismatch") {
                    self.wrong.entry(ip).or_default().push(Instant::now());
                }
                self.refuse(id, e.text.clone());
                return Some(format!("Somebody from {ip} was not let in: {}{}", e.text, if e.code.is_empty() { String::new() } else { format!(" ({})", e.code) }));
            }
        };
        let account = g.account;
        let before = self.store.player(&account).map(|p| p.tag.clone());
        let tag = g.tag.or(before.clone()).unwrap_or_else(|| format!("player {}", account.chars().rev().take(6).collect::<String>()));
        // nobody can be called something that makes the log lie
        let tag = clean(&tag.replace(['[', ']'], ""), 40);
        let mark = format!("[{tag}] ");
        if let Some(why) = self.shut.clone() {
            return self.refuse(id, why);
        }
        if self.store.banned(&account) {
            self.refuse(id, OUT);
            return Some(mark + "was not let in, being banned");
        }
        if before.is_none() && !self.conf.newcomers {
            self.refuse(id, "This server takes nobody new.");
            return Some(mark + "was not let in, being new here");
        }
        // whoever is here already under this name has to make room: most often it is a line that broke
        for old in self.conns.iter().filter(|c| *c.0 != id && c.1.account == account).map(|c| *c.0).collect::<Vec<_>>() {
            self.tell(old, &Hear::Refused { why: "You have come in from somewhere else.".into() });
            self.leave(old);
            self.conns.get_mut(&old)?.account.clear();
            self.kick(old);
        }
        let (heroes, shelf) = match self.store.heroes(&account).and_then(|h| Ok((h, Shelf::of(self.store.presets(&account)?)))) {
            Ok(l) => l,
            Err(e) => {
                self.refuse(id, "The server cannot find its books just now. Try again in a while.");
                return Some(format!("{mark}could not be let in: {e}"));
            }
        };
        self.store.greet(&account, &tag, &ip.to_string());
        let c = self.conns.get_mut(&id)?;
        (c.account, c.tag, c.shelf, c.stage) = (account, tag.clone(), shelf.clone(), Stage::Home);
        c.trusted.store(true, Ordering::Relaxed);
        let m = Hear::Welcome { tag, server: self.conf.title().into(), motd: self.conf.motd.clone(), pvp: self.conf.pvp, wild: self.conf.wild, receipt: g.receipt };
        self.tell(id, &m);
        for (slot, text) in heroes {
            self.tell(id, &Hear::Hero { slot, text });
        }
        for p in shelf.all() {
            self.tell(id, &Hear::Preset { preset: p.clone() });
        }
        self.tell(id, &Hear::Ready {});
        let odd = g.odd.map_or(String::new(), |o| format!(". {o}"));
        Some(format!("{mark}{} from {ip}{odd}", if before.is_some() { "has come in" } else { "has come here for the first time," }))
    }
    /// Everybody who has been let in, by their accounts.
    pub fn accounts(&self) -> Vec<String> {
        self.conns.values().filter(|c| !c.lost && !c.account.is_empty()).map(|c| c.account.clone()).collect()
    }
    /// GLic has said who may stay, of those it was asked about.
    pub fn sift(&mut self, asked: &[String], good: &[String]) -> Vec<String> {
        let out: Vec<u32> = self.conns.iter().filter(|(_, c)| !c.lost && asked.contains(&c.account) && !good.contains(&c.account)).map(|c| *c.0).collect();
        out.into_iter().map(|id| {
            self.tell(id, &Hear::Refused { why: "GLic says that you may not play this any more.".into() });
            self.kick(id);
            format!("{}was sent away: GLic says that they may not play this any more", self.mark(id))
        }).collect()
    }

    // ---------- coming and going ----------
    fn enter(&mut self, id: u32, slot: u8, mut card: Card) -> Option<String> {
        let c = self.conns.get(&id)?;
        if !matches!(c.stage, Stage::Home) {
            return None;
        }
        let account = c.account.clone();
        let hero = match self.store.heroes(&account) {
            Ok(l) => l.get(&slot).and_then(|t| Hero::read(t)),
            Err(e) => {
                self.sorry(id, "The server cannot find its books just now. Try again in a while.");
                return Some(format!("could not be shown their heroes: {e}"));
            }
        };
        let Some(mut hero) = hero else {
            self.sorry(id, "That hero is not here any more.");
            return None;
        };
        lore::deeds::tidy(&mut hero);
        let name = hero.name.clone();
        let watch = Watch::new(hero);
        if self.count() >= self.conf.players {
            self.sorry(id, "The world is full just now.");
            return None;
        }
        tidy(&mut card, &name);
        watch.card(&mut card);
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
        let (on, ears) = (self.conf.voices, self.conf.ears);
        self.tell(id, &Hear::Voices { on, ears });
        for (i, card, camp) in self.peers().map(|(i, p)| (i, p.card.clone(), p.camp.clone())).collect::<Vec<_>>() {
            self.tell(id, &Hear::Join { id: i, card });
            if !camp.0.is_empty() || !camp.1.is_empty() {
                self.tell(id, &Hear::Camp { id: i, fire: camp.0, tent: camp.1 });
            }
        }
        self.tell_all(id, &Hear::Join { id, card: card.clone() });
        self.conns.get_mut(&id)?.stage = Stage::World(Box::new(Peer { slot, card, at: None, ms: 0, camp: Default::default(), watch, new: false, wrote: Instant::now(), buried: false }));
        self.send_for_double(id);
        self.landlords(id);
        self.board(id);
        self.spread();
        Some(format!("{name} has arrived ({} of {})", self.count(), self.conf.players))
    }
    /// Somebody leaves the world, for their heroes or for good.
    fn leave(&mut self, id: u32) -> Option<String> {
        self.speaking.remove(&id);
        self.landlords(id);
        if let Some(p) = self.conns.get_mut(&id).and_then(Conn::peer_mut).filter(|p| !p.buried) {
            p.watch.settle();
            p.new = true;
        }
        self.write_down(id, true);
        let name = self.peer(id)?.card.name.clone();
        self.dismiss(id);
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
        Some(format!("{name} has left"))
    }
    /// The line is cut.
    pub fn close(&mut self, id: u32) -> Option<String> {
        let (t, mark) = (self.leave(id), self.mark(id));
        let c = self.conns.remove(&id)?;
        // whoever had to make room for themselves has not gone
        t.or((!c.account.is_empty()).then(|| "has gone".into())).map(|t| mark + &t)
    }
    /// Takes what the game wants written down, as far as it is the game's to say.
    fn keep(&mut self, id: u32, text: &str) -> bool {
        let Some(p) = self.conns.get_mut(&id).and_then(Conn::peer_mut) else { return false };
        // a hero cannot turn into another one
        let Some(h) = Hero::read(text).filter(|h| !p.buried && h.name == p.card.name) else { return false };
        let (numbers, words) = p.watch.save(h);
        p.new = true;
        // what people and dragons think of somebody is in there as well, and their double has to know
        if let Some(d) = self.doubles.get_mut(&id).filter(|d| d.told.elapsed().as_secs() >= 3) {
            d.told = Instant::now();
            let _ = d.ear.send(Ok(Hear::Hero { slot: p.slot, text: p.watch.hero.text() }));
        }
        if !numbers.is_empty() || !words.is_empty() {
            let t = format!("{}{}: other books than ours: {}", self.mark(id), self.name(id), numbers.iter().take(12).map(|n| n.0.as_str()).collect::<Vec<_>>().join(", "));
            if self.conf.loud { log(&t) } else { note("books", &t) }
            self.tell(id, &Hear::Truth { numbers, words });
        }
        true
    }
    /// Writes down what a hero has sent. Not more than once a second, unless it is the last time.
    fn write_down(&mut self, id: u32, now: bool) -> bool {
        let Some(c) = self.conns.get_mut(&id) else { return false };
        let who = c.account.clone();
        let Some(p) = c.peer_mut().filter(|p| now || p.wrote.elapsed().as_millis() > 900) else { return true };
        if p.buried || !std::mem::take(&mut p.new) {
            return true;
        }
        let t = p.watch.hero.text();
        p.wrote = Instant::now();
        let slot = p.slot;
        // should it fail, the store goes on trying
        self.store.save(&who, slot, &t, now).is_ok()
    }
    pub fn write_all(&mut self) {
        for id in self.conns.keys().copied().collect::<Vec<_>>() {
            self.write_down(id, true);
        }
    }
    /// The shops somebody rented stand empty again.
    fn vacate(&mut self, who: &str) {
        for l in self.leases(who) {
            vacate(&mut self.realm, l);
        }
        self.spread();
    }
    fn leases(&self, who: &str) -> Vec<usize> {
        (0..lore::rooms::LOTS.len()).filter(|l| self.realm.on(&lot_key(*l)) && self.realm.word(&format!("{}.owner", lot_key(*l))) == who).collect()
    }
    /// Tells everybody what has changed in the world's books.
    fn spread(&mut self) {
        let (n, w) = std::mem::take(&mut self.realm.news);
        let n: Vec<(String, f64)> = n.into_iter().map(|k| { let v = self.realm.get(&k); (k, v) }).collect();
        for l in n.chunks(2000) {
            self.tell_all(0, &Hear::Numbers { list: l.to_vec() });
        }
        for k in w {
            let v = self.realm.word(&k).to_string();
            self.tell_all(0, &Hear::Words { list: vec![(k, v)] });
        }
    }

    // ---------- what everybody has ----------
    fn watch(&mut self, id: u32) -> Option<&mut Watch> {
        self.conns.get_mut(&id)?.peer_mut().map(|p| &mut p.watch)
    }
    /// Something cannot have been so. Whoever says such things all the time has to leave.
    fn doubt(&mut self, id: u32, n: f32, what: &str) -> Option<String> {
        let enough = self.watch(id)?.suspect(n);
        let t = format!("? {}: {what}", self.name(id));
        if enough && self.conf.strict {
            self.tell(id, &Hear::Refused { why: "The server does not believe what your game says. Is it the same version, and unchanged?".into() });
            self.kick(id);
            return Some(format!("{t}. That was enough: sent away"));
        }
        Some(t)
    }
    /// Somebody has done something that is worth something.
    fn deed(&mut self, id: u32, why: &str, list: &[(String, f64)], words: &[(String, String)]) -> Option<String> {
        if why.len() > 200 || list.len() > 200 || words.len() > 8 {
            return self.doubt(id, 20.0, "a deed that is too long to tell");
        }
        // what the ground is like is for the game's own code to say, which is in here as well
        if let Some(t) = why.strip_prefix("found ").and_then(|t| unfit(t).err()) {
            self.tell(id, &Hear::Sorry { why: t.into() });
            return self.conf.loud.then(|| format!("{}: {why}: {t}", self.name(id)));
        }
        let now = self.began.elapsed().as_secs_f64();
        // whatever anybody in a party learns is shared out among them all. What a kill is worth was shared when it was made
        let party = if why.starts_with("kill ") { 1 } else { self.fellows(id).len() + 1 };
        let p = self.conns.get_mut(&id)?.peer_mut()?;
        if p.buried {
            return None;
        }
        let (h, m) = (&mut p.watch.hero, &mut p.watch.mind);
        m.now = now;
        let want: Vec<(String, f64)> = list.iter().map(|(k, v)| (k.clone(), h.get(k) + v)).collect();
        let had = h.get("exp");
        // the game tells of its own share, and what is judged is the whole
        let whole: Vec<(String, f64)> = list.iter().map(|(k, v)| (k.clone(), if k == "exp" { (v * party as f64 * 1000.0).round() / 1000.0 } else { *v })).collect();
        let done = judge(h, &mut self.realm, m, &Told { why, list: &whole, words });
        let each = (h.get("exp") - had) / party as f64;
        if party > 1 && each > 0.0 {
            h.set("exp", had + each);
        }
        p.new = true;
        // what did not come out as the game thought is put right
        let numbers: Vec<(String, f64)> = want.into_iter().filter(|(k, v)| (h.get(k) - if k.starts_with("tent.") || k.starts_with("bench.") { *v } else { v.max(0.0) }).abs() > 0.02).map(|(k, _)| { let v = h.get(&k); (k, v) }).collect();
        let wrong = !numbers.is_empty();
        if wrong || done.is_err() {
            self.tell(id, &Hear::Truth { numbers, words: vec![] });
        }
        if done.is_err() {
            // the world stands as it stood
            for (k, _) in words {
                let v = self.realm.word(k).to_string();
                self.tell(id, &Hear::Words { list: vec![(k.clone(), v)] });
            }
            let shop = why.split(' ').nth(1).unwrap_or("");
            let l: Vec<(String, f64)> = self.realm.numbers.iter().filter(|k| !shop.is_empty() && matches!(why.split(' ').next(), Some("buy" | "sell")) && k.0.contains(&format!(".{shop}")) || !shop.is_empty() && k.0.contains(shop) && k.0.starts_with("goods.")).map(|(k, v)| (k.clone(), *v)).take(400).collect();
            if !l.is_empty() {
                self.tell(id, &Hear::Numbers { list: l });
            }
        }
        if party > 1 && each > 0.0 {
            self.fellows(id).into_iter().for_each(|i| self.share(i, each));
        }
        if done.is_ok() {
            self.built(id, why);
        }
        self.spread();
        if matches!(why.split(' ').next(), Some("accept" | "claim" | "promote")) {
            self.board(id);
            self.spread();
        }
        match done {
            Ok(()) => None,
            Err(No::Late(t)) => {
                note("deed", &format!("{}{}: {why}: too late: {t}", self.mark(id), self.name(id)));
                self.conf.loud.then(|| format!("{}: {why}: {t}", self.name(id)))
            }
            Err(No::Lie(t)) => self.doubt(id, 8.0, &if why.is_empty() { t } else { format!("{why}: {t}") }),
        }
    }
    /// Somebody has built something of their own, and perhaps it makes a town.
    fn built(&mut self, id: u32, why: &str) {
        let mut l = why.split(' ');
        let (what, n) = (l.next(), l.next().unwrap_or(""));
        let i: usize = n.parse().unwrap_or(0);
        match what {
            Some("found") => note("build", &format!("{}{} has marked out a {n}", self.mark(id), self.name(id))),
            Some("stroke") if self.realm.on(&estates::key(i, "d")) => {
                let k = estates::read(&self.realm, i).map_or("", |q| estates::wares(q.0).id);
                log(&format!("{}{} has finished a {k}", self.mark(id), self.name(id)));
            }
            Some("raze") => note("build", &format!("{}{} has taken down number {i}", self.mark(id), self.name(id))),
            _ => return,
        }
        if what != Some("found") {
            for t in estates::settle(&mut self.realm, &eldoria::play::estate::lie) {
                log(&t);
                self.announce(&t);
            }
        }
    }
    /// What a hero who is no more has built stands where it stood, and is nobody's. What was only begun is taken away.
    fn leave_behind(&mut self, who: &str) {
        for i in 0..estates::count(&self.realm) {
            if estates::owner(&self.realm, i) != who { continue; }
            if self.realm.on(&estates::key(i, "t")) { estates::raze(&mut self.realm, i); } else { self.realm.say(&estates::key(i, "by"), ""); }
        }
    }
    /// There is something for everybody on the board.
    fn board(&mut self, id: u32) {
        let Some(h) = self.peer(id).map(|p| &p.watch.hero) else { return };
        let (level, rank) = (growth::level(h), h.u("rank") as usize);
        let mut l: Vec<f32> = (0..200).map(|_| (self.realm.roll() as f32).min(0.999_999)).collect();
        fill_board(&mut self.realm, level, rank, true, &mut || l.pop().unwrap_or(0.5));
    }
    /// The landlords come to everybody who has rented a shop, once for every day on which they are in the world.
    fn landlords(&mut self, id: u32) {
        let Some(who) = self.peer(id).filter(|p| !p.buried).map(|p| p.card.name.clone()) else { return };
        for l in self.leases(&who) {
            self.realm.set(&format!("{}.seen", lot_key(l)), today());
            let Some(purse) = self.watch(id).map(|w| w.hero.get("gold")) else { return };
            let Some(r) = rent_day(&mut self.realm, l, purse) else { continue };
            let (own, left) = match r {
                Rent::Paid(own) => (own, 255),
                Rent::Owing(own, left) => (own, left as u8),
                Rent::Out(own) => (own, 0),
            };
            let back = if left == 0 { vacate(&mut self.realm, l) } else { Default::default() };
            let Some(p) = self.conns.get_mut(&id).and_then(Conn::peer_mut) else { return };
            p.new = true;
            let h = &mut p.watch.hero;
            h.add("gold", back.1 - own);
            let mut numbers = Vec::new();
            for (g, n) in back.0 {
                let k = format!("bag.{g}");
                h.add(&k, n as f64);
                numbers.push((k.clone(), h.get(&k)));
            }
            numbers.push(("gold".into(), h.get("gold")));
            self.tell(id, &Hear::Truth { numbers, words: vec![] });
            self.tell(id, &Hear::Rent { lot: l as u8, own, left });
        }
    }
    /// Shops whose tenants have not been here for a long time are let again. What was in them waits for the tenant.
    fn empty_shops(&mut self) {
        for l in 0..lore::rooms::LOTS.len() {
            let k = lot_key(l);
            let seen = self.realm.get(&format!("{k}.seen"));
            if !self.realm.on(&k) || seen == 0.0 {
                // from before anybody wrote that down
                if self.realm.on(&k) {
                    self.realm.set(&format!("{k}.seen"), today());
                }
                continue;
            }
            if self.conf.lease == 0 || today() - seen <= self.conf.lease as f64 {
                continue;
            }
            let who = self.realm.word(&format!("{k}.owner")).to_string();
            if self.peers().any(|p| p.1.card.name == who) {
                continue;
            }
            let (goods, till) = vacate(&mut self.realm, l);
            if let Some((account, slot, mut h)) = self.store.find(&who) {
                h.add("gold", till);
                for (g, n) in goods {
                    h.add(&format!("bag.{g}"), n as f64);
                }
                let _ = self.store.save(&account, slot, &h.text(), false);
            }
        }
        self.spread();
    }
    /// What a player may change in the world without a deed.
    fn may(&mut self, id: u32, k: &str, v: f64, more: bool) -> bool {
        let day = self.realm.day;
        let was = self.realm.get(k);
        let to = if more { was + v } else { v };
        let mine = |h: &Hub, k: &str| h.realm.word(&format!("{}.owner", &k[..k.rfind('.').unwrap_or(0)])) == h.name(id);
        if !world::number(k) || !world::free(k) {
            return false;
        }
        if k.ends_with(".markup") {
            return mine(self, k) && (0.6..=2.0).contains(&to);
        }
        let now = self.began.elapsed().as_secs_f64();
        let Some(m) = self.watch(id).map(|w| &mut w.mind) else { return false };
        m.now = now;
        if k.starts_with("grave.") {
            return (if k.ends_with(".n") { to == was + 1.0 } else { to <= day + 4.0 }) && m.pail("graves", 1.0, 40.0, 0.5);
        }
        if let Some(r) = k.strip_prefix("rival.") {
            let ok = match r.rsplit('.').next().unwrap_or("") {
                "elo" => (100.0..=4000.0).contains(&to) && ((to - was).abs() <= 40.0 || was == 0.0),
                "xp" => (0.0..=30_000.0).contains(&to),
                "up" => to == was + 1.0 && to <= 45.0,
                "w" | "l" => to == was + 1.0,
                _ => false,
            };
            return ok && m.pail("rivals", 1.0, 80.0, 1.0);
        }
        // anybody can break an old promise, but it takes gold to mend it
        match k {
            "pact" => to == 0.0,
            "oathbroken" => to == 1.0 && self.realm.get("pact") == 0.0,
            _ => false,
        }
    }
    fn may_say(&mut self, id: u32, k: &str, t: &str) -> bool {
        let name = self.name(id);
        if k == "ring.by" {
            let by = self.realm.word(k).to_string();
            let now = self.began.elapsed().as_secs_f64();
            let near = self.peer(id).and_then(|p| p.at.as_ref()).is_some_and(|a| a.place == 0 && (a.pos[0] - lore::places::ARENA[0]).hypot(a.pos[2] - lore::places::ARENA[1]) < 60.0);
            if t.is_empty() {
                return by == name;
            }
            if t != name || !by.is_empty() && by != name || !near {
                return false;
            }
            if let Some(w) = self.watch(id) {
                w.mind.ring = Some(now);
            }
            return true;
        }
        k.ends_with(".name") && k.starts_with("lot.") && t.chars().count() <= 40 && self.realm.word(&format!("{}.owner", &k[..k.len() - 5])) == name
    }
    /// Somebody has died among those a player moves. Everybody near sees it, and those who did their part get what it
    /// is worth, if it can have been done at all.
    fn fallen(&mut self, id: u32, key: u32, group: u32, by: u32, secs: f32) -> Option<String> {
        let now = self.began.elapsed().as_secs_f64();
        let g = self.groups.get_mut(&group);
        if g.as_ref().is_some_and(|g| g.dead.get(&key).is_some_and(|t| *t > Instant::now())) {
            return None;
        }
        let seen = match g {
            Some(g) => g.seen.remove(&key),
            None => self.strays(id).and_then(|s| s.remove(&key)),
        }.unwrap_or_default();
        let double = id & DOUBLE != 0;
        let who = lore::sieges::prey_of(key, &self.realm).or_else(|| lore::tribes::prey_of(key, &self.realm)).or_else(|| prey(key, seen.kind, seen.tier));
        let secs = who.as_ref().map_or(secs, |q| secs.max(q.back * 0.97));
        let bury = |h: &mut Hub| {
            if let Some(g) = h.groups.get_mut(&group).filter(|g| g.dead.len() < MOST) {
                g.dead.insert(key, Instant::now() + Duration::from_secs_f32(secs.clamp(0.0, 7200.0)));
            }
            h.tell_near(id, &Hear::Slain { key, by });
        };
        let Some(q) = who else {
            bury(self);
            return None;
        };
        let at = self.peer(id & !DOUBLE)?.at.clone()?;
        let party = self.party(by).map(|n| self.parties[n].clone()).unwrap_or_default();
        let others: f32 = seen.hits.values().sum();
        // everybody who stands near, and whether they had a part in it
        let near: Vec<(u32, bool)> = self.peers().filter_map(|(i, p)| {
            let d = match (p.at.as_ref()?, seen.since) {
                // from where it fell, if that is known, and otherwise from whoever moved it
                (a, Some(_)) if a.place == at.place => (a.pos[0] - seen.at[0]).hypot(a.pos[2] - seen.at[1]),
                (a, _) => far(&at, a),
            };
            let did = if i == id { by == id || others < q.max * 0.93 } else { seen.hits.get(&i).is_some_and(|n| *n > q.max * 0.04) };
            (d < SIGHT).then_some((i, did || by != 0 && party.contains(&i) && d < 100.0))
        }).collect();
        let far_off = q.home.is_some_and(|h| at.place != 0 || (h[0] - at.pos[0]).hypot(h[1] - at.pos[2]) > if matches!(q.sort, Sort::Dragon(_)) { 5000.0 } else { 260.0 });
        let hunted = double || key & BROOD == 0 || self.watch(id).is_some_and(|w| { w.mind.now = now; w.mind.pail("brood", 1.0, 14.0, 0.2) });
        let ok = !far_off && hunted && possible(&q, near.iter().filter(|n| n.1).filter_map(|n| self.peer(n.0)).map(|p| &p.watch.hero), seen.since.map_or(0.0, |t| now - t));
        // guards and adventurers can have done what the heroes could not
        if !ok && by != 0 {
            // it lives on for everybody else, and somebody else looks after it
            if let Some(n) = self.groups.get(&group).and_then(|g| g.near.iter().copied().find(|i| *i != id)) {
                self.hand_over(group, n);
            }
            return self.doubt(id, 20.0, &format!("{:?} was beaten too fast or from too far away", q.sort));
        }
        bury(self);
        let due: Vec<u32> = near.iter().filter(|n| n.1 && ok).map(|n| n.0).collect();
        for (i, part) in near {
            // whoever goes with others gets their share of it, and no more for being one of several who struck
            let xp = share(q.xp as f64, self.fellows(i).len() + 1) as _;
            if let Some(w) = self.watch(i) {
                w.mind.now = now;
                w.mind.witness(Fallen { key, prey: Prey { xp, ..q.clone() }, at: now, due: part && ok, carved: false });
            }
        }
        // those who are somewhere else have theirs at once
        for p in self.parties.clone().into_iter().filter(|p| p.iter().any(|i| due.contains(i))) {
            let xp = share(q.xp as f64, p.len());
            p.into_iter().filter(|i| !due.contains(i)).for_each(|i| self.share(i, xp));
        }
        None
    }
    /// Somebody's voice goes to those around them and to their party. It is kept nowhere and written down nowhere.
    fn voice(&mut self, id: u32, ask: bool, last: bool, sound: Vec<u8>) {
        let now = self.began.elapsed().as_secs_f64();
        let Some(w) = self.watch(id) else { return };
        w.mind.now = now;
        if sound.len() > voice::LONGEST || !w.mind.pail("voice", 1.0, 75.0, 30.0) {
            return;
        }
        if self.conf.ears && ask {
            let s = self.speaking.entry(id).or_default();
            if s.1.len() < crate::ears::LONGEST * crate::ears::RATE {
                s.0.unpack(&sound, &mut s.1);
            }
        }
        if last {
            if let Some((_, s)) = self.speaking.remove(&id).filter(|_| self.conf.ears && ask) {
                let names = self.around(id);
                let names: Vec<&str> = names.iter().map(String::as_str).collect();
                self.spoken.push((id, s, lore::talk::hint(&names)));
            }
        }
        let Some(at) = self.peer(id).and_then(|p| p.at.clone()).filter(|_| self.conf.voices) else { return };
        let mates = self.fellows(id);
        let to: Vec<(u32, bool)> = self.peers().filter(|(i, _)| *i != id).filter_map(|(i, p)| {
            let near = p.at.as_ref().is_some_and(|q| far(&at, q) < EARSHOT);
            (near || mates.contains(&i)).then_some((i, near))
        }).collect();
        for near in [true, false] {
            let f = Arc::new(frame(&Hear::Voice { id, near, sound: sound.clone() }));
            for (i, _) in to.iter().filter(|t| t.1 == near) {
                // a word that is late is of no use to anybody: whoever is slow to listen misses it
                if let Some(c) = self.conns.get_mut(i) {
                    let _ = c.out.try_send(f.clone());
                }
            }
        }
    }
    /// The names somebody could want to say: the large towns, what is near and what players have built, the nearest first.
    fn around(&self, id: u32) -> Vec<String> {
        let at = self.peer(id).and_then(|p| p.at.as_ref()).map_or([0.0; 3], |a| a.pos);
        let gap = |x: f32, z: f32| (x - at[0]).hypot(z - at[2]);
        let mut l: Vec<(f32, String)> = (0..).map(|i| (i, lore::routes::name(i))).take_while(|n| !n.1.is_empty()).map(|(i, n)| { let (x, z) = lore::routes::middle(i); (gap(x, z), n.to_string()) }).collect();
        // one asks for a large town from anywhere, and for a village mostly when one is close to it
        let mut small = l.split_off(lore::routes::VILLAGES);
        small.extend(lore::estates::towns(&self.realm).map(|t| (gap(t.x, t.z), t.name)));
        for l in [&mut l, &mut small] {
            l.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        l.into_iter().chain(small.into_iter().take(6)).map(|n| n.1).collect()
    }
    /// The others in somebody's party.
    fn fellows(&self, id: u32) -> Vec<u32> {
        self.party(id).map_or(vec![], |n| self.parties[n].iter().copied().filter(|i| *i != id).collect())
    }
    /// Somebody has learnt something from what others in their party did.
    fn share(&mut self, id: u32, xp: f64) {
        let Some(p) = self.conns.get_mut(&id).and_then(Conn::peer_mut).filter(|p| !p.buried) else { return };
        p.watch.hero.add("exp", xp);
        p.new = true;
        self.tell(id, &Hear::Share { xp });
    }
    /// Monsters without a home that came for a player: their double keeps count of them, or they do so themselves.
    fn strays(&mut self, id: u32) -> Option<&mut HashMap<u32, Seen>> {
        if id & DOUBLE != 0 { self.double(id).map(|d| &mut d.stray) } else { self.watch(id).map(|w| &mut w.stray) }
    }
    /// What somebody who moves a monster says about it.
    fn note_beast(&mut self, id: u32, b: &Beast) {
        let now = self.began.elapsed().as_secs_f64();
        let list = match self.groups.get_mut(&b.group) {
            Some(g) => &mut g.seen,
            None => match self.strays(id) { Some(s) => s, None => return },
        };
        let hurt = b.hp < b.max - 0.5 || b.flags & mood::FIGHT != 0;
        if !hurt {
            list.remove(&b.key);
        } else if list.len() < MOST || list.contains_key(&b.key) {
            let s = list.entry(b.key).or_default();
            (s.kind, s.tier, s.at) = (b.kind, b.tier, [b.pos[0], b.pos[2]]);
            s.since.get_or_insert(now);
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
            Some(p) => format!("{id:>4}  {:<24} {:<20} level {:<3} {:<10} {:>4} ms", format!("[{}]", c.tag), p.card.name, p.card.level, p.card.class, p.ms),
            None => format!("{id:>4}  {:<24} (among their heroes)", format!("[{}]", c.tag)),
        }).collect()
    }
    pub fn account(&self, id: u32) -> Option<String> {
        self.conns.get(&id).map(|c| c.account.clone())
    }
    /// What stands first in every line about somebody: their gamertag.
    pub fn mark(&self, id: u32) -> String {
        self.conns.get(&id).filter(|c| !c.tag.is_empty()).map_or(String::new(), |c| format!("[{}] ", c.tag))
    }
    /// Everybody who is there, for the manager.
    pub fn players(&self) -> Vec<String> {
        self.conns.iter().filter(|c| !c.1.account.is_empty()).map(|(id, c)| match c.peer() {
            Some(p) => {
                let h = &p.watch.hero;
                let at = p.at.as_ref().map_or("arriving".into(), |a| if a.place == 0 { format!("{:.0}, {:.0}", a.pos[0].round() + 0.0, a.pos[2].round() + 0.0) } else { lore::prey::floor(a.place as usize - 1).map_or("below".into(), |(d, f)| format!("{}, floor {}", lore::tables::DUNGEONS[d].name, f + 1)) });
                format!("{{\"id\":{id},\"name\":{},\"tag\":{},\"account\":{},\"class\":{},\"level\":{},\"gold\":{},\"ms\":{},\"at\":{},\"doubt\":{:.0},\"ip\":{}}}", quote(&p.card.name), quote(&c.tag), quote(&c.account), quote(&p.card.class), p.card.level, h.get("gold"), p.ms, quote(&at), p.watch.trouble(), quote(&c.ip.to_string()))
            }
            None => format!("{{\"id\":{id},\"name\":null,\"tag\":{},\"account\":{},\"ip\":{}}}", quote(&c.tag), quote(&c.account), quote(&c.ip.to_string())),
        }).collect()
    }
    /// The shops that are let.
    pub fn shops(&self) -> Vec<String> {
        (0..lore::rooms::LOTS.len()).filter(|l| self.realm.on(&lot_key(*l))).map(|l| {
            let (k, q) = (lot_key(l), &lore::rooms::LOTS[l]);
            let goods: u32 = lore::trade::shelves(&self.realm, l).iter().map(|g| g.1).sum();
            format!("{{\"place\":{},\"id\":{},\"owner\":{},\"name\":{},\"rent\":{},\"till\":{},\"debt\":{},\"goods\":{goods}}}", quote(q.place), quote(q.id), quote(self.realm.word(&format!("{k}.owner"))), quote(self.realm.word(&format!("{k}.name"))), q.rent, self.realm.get(&format!("{k}.till")), self.realm.get(&format!("{k}.debt")))
        }).collect()
    }
    /// Finds somebody by number, by hero, by gamertag or by account.
    pub fn find(&self, t: &str) -> Option<u32> {
        let same = |a: &str| a.to_lowercase() == t.to_lowercase();
        self.conns.iter().find(|(_, c)| c.peer().is_some_and(|p| same(&p.card.name)) || !t.is_empty() && (same(&c.tag) || same(&c.account))).map(|c| *c.0).or_else(|| t.parse().ok().filter(|i| self.conns.contains_key(i)))
    }
    pub fn kick(&mut self, id: u32) {
        if let Some(c) = self.conns.get_mut(&id) {
            c.lost = true;
        }
    }
    /// The doors are shut and everybody inside is asked to save. `empty_house` sends them away a moment later.
    pub fn close_doors(&mut self, why: &str) {
        self.shut = Some(why.into());
        self.announce(why);
        self.tell_all(0, &Hear::Closing {});
    }
    pub fn empty_house(&mut self) {
        let why = self.shut.clone().unwrap_or_else(|| "The server has closed.".into());
        self.write_all();
        for id in self.conns.keys().copied().collect::<Vec<_>>() {
            self.tell(id, &Hear::Refused { why: why.clone() });
            self.kick(id);
        }
    }
    /// Puts somebody somewhere else.
    pub fn send(&mut self, id: u32, x: f32, z: f32) {
        if let Some(w) = self.watch(id) {
            w.sent([x, 0.0, z]);
            self.tell(id, &Hear::Back { pos: [x, 0.0, z] });
        }
    }
    /// Gives somebody something, or takes it away: gold, experience or anything one can carry.
    pub fn gift(&mut self, id: u32, what: &str, n: f64) -> Result<String, String> {
        let k = match what {
            "gold" | "exp" => what.to_string(),
            w if lore::kinds::item(w).is_some() || lore::kinds::gear_of(w).is_some_and(|g| g.2 < 14) => format!("bag.{w}"),
            w => return Err(format!("There is nothing called {w:?}.")),
        };
        let name = self.name(id);
        let Some(p) = self.conns.get_mut(&id).and_then(Conn::peer_mut) else { return Err("They have to be in the world.".into()) };
        let v = (p.watch.hero.get(&k) + n).max(0.0);
        p.watch.hero.set(&k, v);
        p.new = true;
        self.tell(id, &Hear::Truth { numbers: vec![(k, v)], words: vec![] });
        self.tell(id, &Hear::Chat { id: 0, text: if n >= 0.0 { format!("You have been given {n} {what}.") } else { format!("{} {what} has been taken from you.", -n) } });
        Ok(format!("{name} now has {v} {what}."))
    }
    /// Gives a hero to another account.
    pub fn hand(&mut self, name: &str, to: &str) -> Result<(), String> {
        if self.peers().any(|p| p.1.card.name.to_lowercase() == name.to_lowercase()) {
            return Err(format!("{name} is in the world just now. It has to be done while they are not."));
        }
        let from = self.store.owner(name).cloned();
        self.store.hand(name, to)?;
        // those who are choosing a hero just now see it at once
        let (new, found) = (self.store.owner(name).cloned(), self.store.find(name));
        for (id, account) in self.conns.iter().filter(|c| matches!(c.1.stage, Stage::Home)).map(|(i, c)| (*i, c.account.clone())).collect::<Vec<_>>() {
            if let Some((_, slot)) = from.as_ref().filter(|f| f.0 == account) {
                self.tell(id, &Hear::Gone { slot: *slot });
            }
            if let (Some((_, slot)), Some((_, _, h))) = (new.as_ref().filter(|f| f.0 == account), &found) {
                self.tell(id, &Hear::Hero { slot: *slot, text: h.text() });
            }
        }
        Ok(())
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
        if id & DOUBLE != 0 {
            self.heard += 1;
            if let Say::Slain { key, group, by, .. } = &m {
                note("slain", &format!("{key} of group {group}, by player {by}, around {}", self.name(id & !DOUBLE)));
            }
            return self.follow(id, m);
        }
        let mark = self.mark(id);
        self.heard += 1;
        match &m {
            Say::Deed { why, list, .. } => note("deed", &format!("{mark}{why}: {}", list.iter().take(8).map(|(k, v)| format!("{k} {v:+}")).collect::<Vec<_>>().join(", "))),
            Say::Bury { by } => note("death", &format!("{mark}{} fell to {by}", self.name(id))),
            Say::Slain { key, group, by, .. } => note("slain", &format!("{key} of group {group}, by player {by}, as {mark}says")),
            Say::Open { what } => note("open", &format!("{mark}{what}")),
            Say::Invite { to, duel } => note("ask", &format!("{mark}asks {to}{}", if *duel { " for a duel" } else { " along" })),
            Say::Answer { to, duel, yes } => note("ask", &format!("{mark}answers {to}: {yes}{}", if *duel { ", about a duel" } else { "" })),
            Say::Yield {} => note("duel", &format!("{mark}gives in")),
            Say::Quit { .. } => note("in", &format!("{mark}leaves the world")),
            _ => {}
        }
        self.listen(id, m).map(|l| mark + &l)
    }
    /// What a double says. It is part of the server, and believed.
    fn follow(&mut self, id: u32, m: Say) -> Option<String> {
        let player = id & !DOUBLE;
        self.double(id)?;
        self.takes_the_stage(player);
        match m {
            Say::Set { key, v } if v.is_finite() && world::number(&key) => {
                if world::seen(&key) && key.ends_with(".f") {
                    let mut i: usize = key.split('.').nth(1).and_then(|i| i.parse().ok()).unwrap_or(0);
                    if key.starts_with("cart.") {
                        i = eldoria::play::haul::driver(i.min(lore::wagons::ALL - 1));
                    }
                    note("errand", &format!("{} {} near {}", eldoria::play::errands::told(i), if v > 1.0 { "is dead" } else { "was attacked and runs home" }, self.name(player)));
                }
                self.realm.set(&key, v);
                self.spread();
            }
            Say::Add { key, v } if v.is_finite() && world::number(&key) => {
                self.realm.add(&key, v);
                self.spread();
            }
            // an adventurer or a guard strikes what another double moves
            Say::Blow { blow } => {
                let to = self.owner(blow.group).filter(|o| *o != id)?;
                self.tell(to, &Hear::Blow { id: player, blow });
            }
            Say::Stagger { key, group, secs } => {
                let to = self.owner(group).filter(|o| *o != id)?;
                self.tell(to, &Hear::Stagger { key, secs: secs.clamp(0.0, 10.0) });
            }
            Say::Deal { key, what, v, .. } => self.tell(player, &Hear::Deal { id: 0, key, what, v }),
            m @ (Say::Near { .. } | Say::Far { .. } | Say::Beasts { .. } | Say::Souls { .. } | Say::Figs { .. } | Say::Lives { .. } | Say::Cast { .. } | Say::Gesture { .. } | Say::Assault { .. } | Say::Slain { .. } | Say::Line { .. } | Say::Shout { .. }) => return self.moves(id, m),
            _ => {}
        }
        None
    }
    fn listen(&mut self, id: u32, m: Say) -> Option<String> {
        let account = {
            let c = self.conns.get(&id).filter(|c| !c.lost)?;
            match (&c.stage, &m) {
                (Stage::Knocking, Say::Hello { .. }) | (Stage::Asked { .. }, Say::Login { .. }) => {}
                (Stage::Home, Say::Make { .. } | Say::Drop { .. } | Say::Preset { .. } | Say::Enter { .. } | Say::Ping { .. }) => {}
                // what was said on the way out of the world arrives when one is out already
                (Stage::Home, _) => return None,
                (Stage::World(_), Say::Hello { .. } | Say::Login { .. } | Say::Make { .. } | Say::Drop { .. } | Say::Enter { .. }) => return None,
                (Stage::World(_), _) => {}
                _ => return self.refuse(id, "One says who one is first."),
            }
            c.account.clone()
        };
        match m {
            Say::Hello { protocol, .. } => return self.hello(id, protocol),
            Say::Login { ticket, nonce, door, build } => return self.login(id, ticket, nonce, &door, &build),
            Say::Make { text } => {
                if text.len() > HERO {
                    self.sorry(id, "That hero is too much.");
                    return None;
                }
                // only how somebody looks is taken from the game. What they have and what they can is given here
                let Some(h) = Hero::read(&text) else {
                    self.sorry(id, "That hero makes no sense.");
                    return None;
                };
                let cls = growth::cls(&h).id;
                let people = clean(h.word("people"), 20);
                let mut new = Hero::fresh(&h.name, cls, &people);
                new.look = h.look;
                // the hour and the old promise belong to the world
                new.n.retain(|k, _| !world::number(k));
                let fate = lore::deeds::fate(cls, &mut || self.realm.roll());
                new.say("fate", &fate.iter().map(|f| format!("{}:{}", f.0, f.1)).collect::<Vec<_>>().join(","));
                let text = new.text();
                match self.store.make(&account, &text) {
                    Ok(slot) => {
                        self.tell(id, &Hear::Hero { slot, text });
                        return Some(format!("has a new hero: {}, {cls}", new.name));
                    }
                    Err(e) => self.sorry(id, e),
                }
            }
            Say::Drop { slot } => {
                let name = self.store.heroes(&account).ok().and_then(|l| called(l.get(&slot)?));
                if let Some(n) = &name {
                    self.leave_behind(n);
                    self.vacate(n);
                }
                self.store.drop_hero(&account, slot);
                self.tell(id, &Hear::Gone { slot });
                return name.map(|n| format!("has let go of {n}"));
            }
            Say::Preset { preset } => {
                let c = self.conns.get_mut(&id)?;
                if c.shelved.0.elapsed().as_secs() >= 60 {
                    c.shelved = (Instant::now(), 0);
                }
                // everybody's heroes wait in the same line for the database
                if c.shelved.1 >= PRESETS {
                    return None;
                }
                let old = c.shelf.sweep();
                let new = c.shelf.take(preset);
                c.shelved.1 += new.is_some() as u32;
                if let Some(old) = old {
                    self.store.forget_preset(&account, &old);
                }
                if let Some(p) = new {
                    self.store.keep_preset(&account, &p);
                    note("preset", &format!("{}{}", self.mark(id), if p.look.is_empty() { "has thrown one away".into() } else { format!("keeps {}", p.name) }));
                }
            }
            Say::Enter { slot, card } => return self.enter(id, slot, card),
            Say::Save { text } | Say::Quit { text } if text.len() > HERO => {
                let _ = text;
                self.tell(id, &Hear::Saved { ok: false });
            }
            Say::Save { text } => {
                let ok = self.keep(id, &text) && self.write_down(id, false);
                self.tell(id, &Hear::Saved { ok });
            }
            Say::Quit { text } => {
                let p = self.conns.get_mut(&id)?.peer_mut()?;
                let (slot, buried) = (p.slot, p.buried);
                let ok = buried || self.keep(id, &text);
                let l = self.leave(id);
                if buried {
                    self.tell(id, &Hear::Gone { slot });
                } else if let Some(text) = self.store.heroes(&account).ok().and_then(|mut l| l.remove(&slot)) {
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
                (p.buried, p.new) = (true, false);
                let (slot, c, by) = (p.slot, p.card.clone(), clean(&by, 60));
                self.store.drop_hero(&account, slot);
                self.store.bury(&account, &c.name, c.level, &c.class, &by);
                self.leave_behind(&c.name);
                self.vacate(&c.name);
                self.part(id);
                let t = if by == "a quiet retirement" { format!("{} has hung up the sword for good.", c.name) } else { format!("{} has fallen at level {}. It was {by}.", c.name, c.level) };
                self.announce(&t);
                return Some(t);
            }
            Say::Card { mut card } => {
                let p = self.conns.get_mut(&id)?.peer_mut()?;
                let name = p.card.name.clone();
                tidy(&mut card, &name);
                p.watch.card(&mut card);
                p.card = card.clone();
                self.tell_all(id, &Hear::Join { id, card });
            }
            Say::Move { mut at } => {
                at.tool = clean(&at.tool, 24);
                at.eats = clean(&at.eats, 24);
                let p = self.conns.get_mut(&id)?.peer_mut()?;
                if let Err(pos) = p.watch.moves(&mut at) {
                    self.tell(id, &Hear::Back { pos });
                    return self.doubt(id, 6.0, &format!("{:.0} {:.0} is too far from {:.0} {:.0}", at.pos[0], at.pos[2], pos[0], pos[2]));
                }
                p.at = Some(at);
            }
            m @ (Say::Cast { .. } | Say::Gesture { .. } | Say::Near { .. } | Say::Far { .. } | Say::Beasts { .. } | Say::Souls { .. } | Say::Figs { .. } | Say::Lives { .. } | Say::Assault { .. } | Say::Slain { .. } | Say::Line { .. } | Say::Shout { .. }) => return self.moves(id, m),
            Say::Claim { group } => {
                let mover = self.mover(id);
                let g = self.groups.get_mut(&group)?;
                // the only ones a player still takes along are adventurers, to the ring
                if g.near.contains(&id) && g.owner != Some(id) && (mover || (lore::prey::RIVAL..lore::sieges::GROUP).contains(&group)) {
                    g.lent = !mover;
                    self.hand_over(group, id);
                }
            }
            Say::Deal { key, group, what, v } => {
                let to = id | DOUBLE;
                if !v.is_finite() || !self.doubles.get(&id).is_some_and(|d| d.ready) {
                    return None;
                }
                let g = self.groups.get_mut(&group).filter(|g| g.near.contains(&id))?;
                if what == deal::BACK {
                    if g.owner == Some(id) {
                        g.lent = false;
                        match self.nearest(group) {
                            Some((n, _)) => self.hand_over(group, n),
                            None => drop(self.groups.get_mut(&group).and_then(|g| g.owner.take())),
                        }
                    }
                    return None;
                }
                // whoever has to do with somebody has them moved by their own double, which knows them best
                if g.near.contains(&to) && g.owner != Some(to) && !g.lent {
                    self.hand_over(group, to);
                }
                self.tell(to, &Hear::Deal { id, key, what, v });
            }
            Say::Blow { mut blow } => {
                let to = self.owner(blow.group).filter(|o| *o != id)?;
                let now = self.began.elapsed().as_secs_f64();
                let w = self.watch(id)?;
                let (most, second) = growth::force(&w.hero);
                w.mind.now = now;
                // no harder than one can, and not more than one can in the long run, even against a whole crowd
                blow.n = blow.n.clamp(0.0, most * 1.5);
                if !w.mind.pail("blows", blow.n as f64, (most * 8.0 + second * 10.0) as f64, second as f64 * 6.0) {
                    return self.doubt(id, 3.0, "too many blows, and too hard");
                }
                let at = w.mind.pos;
                let list = if blow.group >= PERSONAL { self.strays(to) } else { self.groups.get_mut(&blow.group).map(|g| &mut g.seen) };
                if let Some(l) = list.filter(|l| l.len() < MOST || l.contains_key(&blow.key)) {
                    let s = l.entry(blow.key).or_insert_with(|| Seen { at, ..Default::default() });
                    s.since.get_or_insert(now);
                    *s.hits.entry(id).or_default() += blow.n;
                }
                self.tell(to, &Hear::Blow { id, blow });
            }
            Say::Stagger { key, group, secs } => {
                let to = self.owner(group).filter(|o| *o != id)?;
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
            Say::Voice { ask, last, sound } => self.voice(id, ask, last, sound),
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
            Say::Set { .. } | Say::Add { .. } => {
                let (key, v, more) = match m { Say::Set { key, v } => (key, v, false), Say::Add { key, v } => (key, v, true), _ => return None };
                if self.may(id, &key, v, more) {
                    if more { self.realm.add(&key, v); } else { self.realm.set(&key, v); }
                    self.spread();
                } else if world::number(&key) {
                    let v = self.realm.get(&key);
                    self.tell(id, &Hear::Numbers { list: vec![(key, v)] });
                }
            }
            Say::Word { key, text } => {
                if self.may_say(id, &key, &text) {
                    self.realm.say(&key, &text);
                    self.spread();
                } else if world::word(&key) {
                    let v = self.realm.word(&key).to_string();
                    self.tell(id, &Hear::Words { list: vec![(key, v)] });
                }
            }
            Say::Deed { why, list, words } => return self.deed(id, &why, &list, &words),
            Say::Open { what } => {
                let what = clean(&what, 40);
                let now = self.began.elapsed().as_secs_f64();
                let at = self.peer(id)?.at.clone()?;
                for c in self.conns.values_mut() {
                    if let Some(p) = c.peer_mut().filter(|p| p.at.as_ref().is_some_and(|q| far(&at, q) < lore::deeds::SHARE + 10.0)) {
                        if p.watch.mind.opened.len() < 40 {
                            p.watch.mind.opened.push((what.clone(), now));
                        }
                    }
                }
                self.tell_near(id, &Hear::Open { id, what });
            }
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
                // only a note that somebody has, or that hangs on the board
                let h = &self.peer(id)?.watch.hero;
                let has = |b: &dyn Fn(&str) -> f64, k: &str| [("h", quest.hunt), ("n", quest.n), ("g", quest.gold)].iter().all(|(w, v)| b(&format!("{k}.{}.{w}", quest.id)) == *v as f64);
                if !(has(&|k| h.get(k), "taken") || has(&|k| self.realm.get(k), "bounty")) {
                    return None;
                }
                for i in self.parties[n].clone().into_iter().filter(|i| *i != id) {
                    if let Some(w) = self.watch(i).filter(|w| w.mind.notes.len() < 40) {
                        w.mind.notes.push([quest.id, quest.hunt, quest.n, quest.gold]);
                    }
                    self.tell(i, &Hear::Offer { from: id, quest: quest.clone() });
                }
            }
            Say::Invite { .. } => {}
        }
        None
    }
    /// What is said by whoever moves others: a double, or a player who has none and speaks for their own companions.
    fn moves(&mut self, id: u32, m: Say) -> Option<String> {
        match m {
            Say::Cast { cast } if cast.key == 0 || self.owns(id, cast.group) => self.tell_near(id, &Hear::Cast { id, cast }),
            Say::Gesture { key, group, clip, rate } if key == 0 || self.owns(id, group) => self.tell_near(id, &Hear::Gesture { id, key, clip, rate }),
            Say::Near { list } => self.approach(id, list),
            Say::Far { list } => list.into_iter().take(AROUND).for_each(|g| self.away(id, g)),
            Say::Beasts { mut beasts } => {
                beasts.truncate(MOST);
                beasts.retain(|b| self.owns(id, b.group) && b.act.len() <= 48);
                // nobody rises from the dead before it is time
                let now = Instant::now();
                beasts.retain(|b| !self.groups.get(&b.group).is_some_and(|g| g.dead.get(&b.key).is_some_and(|t| *t > now)));
                for b in &beasts {
                    self.seen(b.group, b.pos);
                    self.note_beast(id, b);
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
            Say::Slain { key, group, by, secs } if self.owns(id, group) => return self.fallen(id, key, group, by, secs),
            Say::Line { key, group, text } if self.owns(id, group) => self.tell_near(id, &Hear::Line { key, text: clean(&text, LINE) }),
            Say::Shout { who, text } => self.tell_near(id, &Hear::Shout { who: clean(&who, 40), text: clean(&text, LINE) }),
            _ => {}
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
        note("duel", &format!("{} and {} begin", self.name(a), self.name(b)));
        self.duels.push(Duel { two: [a, b], since: Instant::now() });
        self.tell(a, &Hear::Duel { with: b, on: true, won: false });
        self.tell(b, &Hear::Duel { with: a, on: true, won: false });
    }
    /// Somebody has lost their duel, or is not there any more to win it.
    fn end_duel(&mut self, loser: u32) {
        let Some(n) = self.duels.iter().position(|d| d.two.contains(&loser)) else { return };
        let [a, b] = self.duels.remove(n).two;
        let winner = if a == loser { b } else { a };
        if let Some(p) = self.conns.get_mut(&winner).and_then(Conn::peer_mut) {
            p.watch.hero.add("duels.w", 1.0);
            p.new = true;
            let v = p.watch.hero.get("duels.w");
            self.tell(winner, &Hear::Truth { numbers: vec![("duels.w".into(), v)], words: vec![] });
        }
        self.tell(winner, &Hear::Duel { with: loser, on: false, won: true });
        self.tell(loser, &Hear::Duel { with: winner, on: false, won: false });
        let t = format!("{} has beaten {} in a duel.", self.name(winner), self.name(loser));
        self.announce(&t);
    }

    // ---------- monsters and people ----------
    fn approach(&mut self, id: u32, list: Vec<(u32, [f32; 2])>) {
        let have = self.groups.values().filter(|g| g.near.contains(&id)).count();
        let mover = self.mover(id);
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
            // a double takes over from any player who had to do without one
            let free = mover && g.owner.is_none_or(|o| id & DOUBLE != 0 && o & DOUBLE == 0 && !g.lent);
            let was = if free { g.owner.replace(id) } else { None };
            let dead = self.dead(group);
            if let Some(o) = was {
                self.tell(o, &Hear::NotYours { groups: vec![(group, dead.clone())] });
            }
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
            (g.owner, g.lent) = (None, false);
            if let Some((n, _)) = self.nearest(group) {
                self.hand_over(group, n);
            }
        }
        let now = Instant::now();
        let g = &self.groups[&group];
        if g.near.is_empty() && g.dead.values().all(|t| *t <= now) {
            self.groups.remove(&group);
        }
    }
    /// How far somebody is from a group.
    fn gap(&self, group: u32, id: u32) -> f32 {
        let g = &self.groups[&group];
        self.peer(id & !DOUBLE).and_then(|p| p.at.as_ref()).map_or(1e6, |a| (a.pos[0] - g.at[0]).hypot(a.pos[2] - g.at[1]))
    }
    /// Whoever stands closest of those who can move them.
    fn nearest(&self, group: u32) -> Option<(u32, f32)> {
        self.groups[&group].near.iter().filter(|i| self.mover(**i)).map(|i| (*i, self.gap(group, *i))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// Whoever stands closer takes over.
    fn balance(&mut self) {
        let now = Instant::now();
        self.groups.retain(|_, g| !g.near.is_empty() || g.dead.values().any(|t| *t > now));
        for k in self.groups.iter().filter(|g| !(FLOORS..ABOVE).contains(g.0) && g.1.near.len() > 1 && !g.1.lent).map(|g| *g.0).collect::<Vec<_>>() {
            let (Some(o), Some((n, d))) = (self.groups[&k].owner, self.nearest(k)) else { continue };
            let was = self.gap(k, o);
            if n != o && was > 45.0 && d < was * 0.8 {
                self.hand_over(k, n);
            }
        }
    }

    // ---------- those who work out of doors ----------
    /// Once a second: people set out from the villages, and what nobody sees of it is decided here.
    fn errands(&mut self) {
        use eldoria::play::{errands::{rounds, Round, SEEN}, haul, masons};
        let at: Vec<[f32; 2]> = self.peers().filter_map(|p| p.1.at.as_ref()).filter(|a| a.place == 0).map(|a| [a.pos[0], a.pos[2]]).collect();
        let now = Instant::now();
        let empty: HashSet<usize> = self.groups.iter().filter(|(_, g)| !g.dead.is_empty()).flat_map(|(_, g)| g.dead.iter().filter(|d| *d.1 > now).map(|d| (*d.0 as usize).wrapping_sub(1))).collect();
        let mut l: Vec<f64> = (0..700).map(|_| self.realm.roll()).collect();
        let mut r = Round { now: self.realm.day + self.realm.clock, dt: 1.0, roll: &mut || l.pop().unwrap_or(0.5), seen: &|p| at.iter().any(|a| (a[0] - p[0]).hypot(a[1] - p[1]) < SEEN), alive: &|l| !empty.contains(&l) };
        for t in rounds(&mut self.realm, &mut r) {
            note("errand", &t);
        }
        for t in haul::rounds(&mut self.realm, &mut r) {
            note("wagon", &t);
        }
        for t in masons::rounds(&mut self.realm, &mut r) {
            note("house", &t);
        }
        // orcs who settle where nobody goes
        let gone: HashSet<u32> = (0..lore::tribes::SLOTS as u32).filter_map(|i| self.groups.get(&(lore::tribes::GROUP + i))).flat_map(|g| g.dead.iter().filter(|d| *d.1 > now).map(|d| *d.0)).collect();
        for t in lore::tribes::rounds(&mut self.realm, &mut lore::tribes::Look { now: r.now, roll: r.roll, players: &at, dead: &|k| gone.contains(&k), ground: &eldoria::play::tribe::ground }) {
            log(&t);
        }
        // those who come for a whole town
        let players: Vec<_> = self.peers().filter_map(|(_, p)| p.at.as_ref().filter(|a| a.place == 0).map(|a| lore::sieges::Near { at: [a.pos[0], a.pos[2]], level: p.card.level as u32 })).collect();
        let fallen: HashSet<u32> = self.groups.get(&lore::sieges::GROUP).map(|g| g.dead.keys().copied().collect()).unwrap_or_default();
        let guarded: Vec<bool> = if players.len() < lore::sieges::CROWD { vec![false; lore::routes::VILLAGES] } else { (0..lore::routes::VILLAGES).map(|t| eldoria::play::siege::guarded(&self.realm, t)).collect() };
        for t in lore::sieges::rounds(&mut self.realm, &mut lore::sieges::Look { now: r.now, dt: r.dt, roll: r.roll, players: &players, dead: &|k| fallen.contains(&k), guarded: &|t| guarded[t], note: &mut |t| note("siege", &t) }) {
            log(&t);
        }
    }

    /// A host sets out for a town now, as strong as those who play are.
    pub fn besiege(&mut self, town: usize) -> Option<String> {
        let l: Vec<u32> = self.peers().map(|p| p.1.card.level as u32).collect();
        let level = l.iter().sum::<u32>() / l.len().max(1) as u32;
        let mut roll: Vec<f64> = (0..8).map(|_| self.realm.roll()).collect();
        let now = self.realm.day + self.realm.clock;
        let s = lore::sieges::begin(&mut self.realm, town, level, l.len(), now, &mut || roll.pop().unwrap_or(0.5))?;
        self.spread();
        Some(format!("{} is on the way to {}, {} of them.", s.host().name, lore::routes::name(town), s.n))
    }

    // ---------- time ----------
    /// Twenty times a second.
    pub fn tick(&mut self, dt: f64) {
        // whoever runs the server has changed their mind
        let (on, ears) = (self.conf.voices, self.conf.ears);
        if std::mem::replace(&mut self.told, (on, ears)) != (on, ears) {
            self.tell_all(0, &Hear::Voices { on, ears });
        }
        self.beat += 1;
        if self.beat.is_multiple_of(20) {
            self.realm.regrow(lore::deeds::wall_time());
            self.errands();
            self.spread();
        }
        let day = self.realm.day;
        let (turned, gone) = self.realm.tick(dt);
        if turned || self.realm.day != day || self.beat.is_multiple_of(100) {
            self.tell_world();
        }
        for l in gone.chunks(2000) {
            self.tell_all(0, &Hear::Numbers { list: l.iter().map(|k| (k.clone(), 0.0)).collect() });
        }
        if self.realm.day != day {
            for id in self.peers().map(|p| p.0).collect::<Vec<_>>() {
                self.landlords(id);
            }
            self.empty_shops();
        }
        // trade goes on whether anybody is there to see it or not
        {
            self.trade += dt;
            if self.trade > lore::trade::HOUR {
                self.trade = 0.0;
                self.level = self.peers().map(|p| p.1.card.level as u32).max().unwrap_or(self.level);
                let level = self.level;
                let open: Vec<usize> = self.peers().map(|p| p.1.card.name.clone()).collect::<Vec<_>>().iter().flat_map(|n| self.leases(n)).collect();
                self.realm.trade(level, &open);
                for id in self.peers().map(|p| p.0).collect::<Vec<_>>() {
                    self.board(id);
                }
                self.spread();
            }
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
        if self.beat.is_multiple_of(1200) {
            let l: Vec<String> = self.peers().map(|(i, p)| {
                let at = p.at.as_ref().map_or("nowhere".into(), |m| format!("{:.0} {:.0}{}", m.pos[0], m.pos[2], if m.place > 0 { format!(" below, {}", m.place) } else { String::new() }));
                format!("{} {} ms at {at}, near {}", self.name(i), p.ms, self.groups.values().filter(|g| g.near.contains(&i)).count())
            }).collect();
            note("state", &format!("{} here, {} groups, {} messages heard, day {} {:.2}, sky {}: {}", l.len(), self.groups.len(), std::mem::take(&mut self.heard), self.realm.day, self.realm.clock, self.realm.sky, l.join("; ")));
        }
        if self.beat.is_multiple_of(60) {
            let ms = self.peers().map(|(i, p)| (i, p.ms)).collect();
            self.tell_all(0, &Hear::Pings { ms });
        }
        if slow {
            let now = Instant::now();
            let back: Vec<u32> = self.lame.iter().filter(|l| l.1 <= now).map(|l| l.0).collect();
            self.lame.retain(|l| l.1 > now);
            back.into_iter().for_each(|id| self.send_for_double(id));
        }
        // those far away are told of once a second
        let at: Vec<(u32, Move)> = self.peers().filter_map(|(i, p)| p.at.clone().map(|a| (i, a))).collect();
        for (id, d) in &self.doubles {
            // a double knows where its own player is, and everybody around
            let own = at.iter().find(|a| a.0 == *id).map(|a| &a.1);
            let l: Vec<(u32, Move)> = at.iter().filter(|(_, a)| slow || own.is_some_and(|q| far(a, q) < WIDE)).cloned().collect();
            if !l.is_empty() {
                let _ = d.ear.send(Ok(Hear::Moves { at: l }));
            }
        }
        for (id, c) in self.conns.iter_mut() {
            let Some(p) = c.peer() else { continue };
            // nobody is told where those are who cannot be seen from where one stands, not even about their own party
            let l: Vec<(u32, Move)> = at.iter().filter(|(i, _)| i != id).filter_map(|(i, a)| match p.at.as_ref() {
                Some(q) if far(a, q) < WIDE => Some((*i, a.clone())),
                _ => slow.then(|| (*i, a.unseen())),
            }).collect();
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

/// A server to try things on.
#[cfg(test)]
pub fn trial(c: Config) -> Hub {
    let s = Store::open(&c.database, &c.dir).unwrap();
    let mut h = Hub::new(c, s, 5).unwrap();
    h.known = ("srv".into(), "adventuregame".into());
    h
}
/// Whether the ground is no good for what somebody wants to build there: `house 120.40 -811.20 2 Berg`.
fn unfit(t: &str) -> Result<(), &'static str> {
    let l: Vec<&str> = t.split(' ').collect();
    let n = |i: usize| l.get(i).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite() && v.abs() < 4000.0);
    // what makes no sense is for the rules to say
    let (Some(k), Some(x), Some(z), Some(turn)) = (estates::ALL.iter().find(|k| k.id == l[0]), n(1), n(2), n(3)) else { return Ok(()) };
    eldoria::play::estate::ground(k.kind, &lore::sites::Site { place: estates::NOWHERE, x, z, turn: turn as u8 % 4 })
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
        trial(c)
    }
    fn knock(h: &mut Hub, id: u32) -> Ear {
        let (a, b) = sync_channel(4000);
        h.open(id, IpAddr::from([127, 0, 0, 1]), a, Default::default());
        b
    }
    fn heard(e: &Ear) -> Vec<Hear> {
        e.try_iter().map(|f| read::<Hear>(&mut &f[..], LONGEST).unwrap()).collect()
    }
    fn vouched(who: &str) -> Guest {
        Guest { account: format!("acc-{}", who.to_lowercase()), tag: Some(who.into()), receipt: String::new(), odd: None }
    }
    /// Goes through the door the way the game does, and GLic says who it is. Gives everything that was said.
    fn login(h: &mut Hub, id: u32, who: &str, door: &str) -> (Ear, Vec<Hear>) {
        let e = knock(h, id);
        h.hear(id, Say::Hello { protocol: PROTOCOL, account: String::new() });
        let l = heard(&e);
        let Some(Hear::Door { nonce, .. }) = l.first() else { return (e, l) };
        h.hear(id, Say::Login { ticket: "a.b".into(), nonce: "0123456789abcdef".into(), door: link::door(door, nonce).to_vec(), build: build().into() });
        for (id, ..) in std::mem::take(&mut h.wants) {
            h.guest(id, Ok(vouched(who)));
        }
        let l = heard(&e);
        (e, l)
    }
    /// Somebody in the world.
    fn join(h: &mut Hub, id: u32, name: &str, x: f32) -> Ear {
        let e = knock(h, id);
        let c = h.conns.get_mut(&id).unwrap();
        (c.account, c.tag, c.stage) = (vouched(name).account, name.into(), Stage::Home);
        let _ = h.store.make(&vouched(name).account, &hero(name));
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
        assert!(matches!(&login(&mut h, 3, "Anna", "y").1[..], [Hear::Refused { .. }]) && h.wants.is_empty(), "the server's own password");
        assert!(matches!(&login(&mut h, 4, "Anna", "x").1[..], [Hear::Welcome { tag, .. }, Hear::Ready {}] if tag == "Anna"));
        // without a ticket, with one that is no good, and with one for somebody who has gone
        let e = knock(&mut h, 5);
        h.hear(5, Say::Hello { protocol: PROTOCOL, account: String::new() });
        let Some(Hear::Door { nonce, .. }) = heard(&e).pop() else { panic!() };
        h.hear(5, Say::Login { ticket: String::new(), nonce: String::new(), door: link::door("x", &nonce).to_vec(), build: build().into() });
        assert!(matches!(&heard(&e)[..], [Hear::Refused { why }] if why.contains("ticket")));
        assert_eq!(h.guest(5, Ok(vouched("Anna"))), None);
        let bad = |c: &str| Err(Trouble { code: c.into(), http: 0, text: "No.".into() });
        assert!(h.guest(99, bad("invalid_ticket")).is_none());
        h.conf.newcomers = false;
        assert!(matches!(&login(&mut h, 8, "Bo", "x").1[..], [Hear::Refused { .. }]));
        assert!(matches!(&login(&mut h, 9, "Anna", "x").1[..], [Hear::Welcome { .. }, Hear::Ready {}]));
        // a name that would make the log lie is written so that it cannot
        h.conf.newcomers = true;
        assert!(matches!(&login(&mut h, 10, "a] <b\n", "x").1[..], [Hear::Welcome { tag, .. }, ..] if tag == "a <b"));
        // GLic has had second thoughts about one of them
        let all = h.accounts();
        assert!(all.len() == 2 && h.sift(&all, &["acc-anna".into()]).len() == 1 && h.lost().contains(&10) && !h.lost().contains(&9));
        // guessing is slow work
        for i in 11..30 {
            login(&mut h, i, "Anna", "y");
        }
        assert!(matches!(&login(&mut h, 40, "Anna", "x").1[..], [Hear::Refused { why }] if why.contains("Wait")));
    }
    #[test]
    fn heroes_live_on_the_server() {
        let mut h = hub("heroes", |_| {});
        let (e, _) = login(&mut h, 1, "Anna", "");
        h.hear(1, Say::Make { text: hero("Mira") });
        // what somebody new has is for the server to say
        let l = heard(&e);
        let [Hear::Hero { slot: 0, text }] = &l[..] else { panic!("{l:?}") };
        let made = Hero::read(text).unwrap();
        assert!(made.name == "Mira" && made.get("gold") == 60.0 && !text.contains("# gold 5"));
        let hero = |n: &str| if n == "Mira" { made.text() } else { hero(n) };
        h.hear(1, Say::Make { text: hero("mira") });
        assert!(matches!(&heard(&e)[..], [Hear::Sorry { .. }]));
        h.hear(1, Say::Enter { slot: 0, card: card("The King") });
        assert!(heard(&e).iter().any(|m| matches!(m, Hear::Entered { name, .. } if name == "Mira")));
        let richer = hero("Mira") + "# age 3\n";
        h.hear(1, Say::Save { text: hero("Kai") });
        assert_eq!(heard(&e).last(), Some(&Hear::Saved { ok: false }), "nobody turns into somebody else");
        h.hear(1, Say::Save { text: richer.clone() });
        assert_eq!(heard(&e).last(), Some(&Hear::Saved { ok: true }));
        let richer = Hero::read(&richer).unwrap().text();
        // the line breaks, and the last that was heard is what counts
        h.close(1);
        let (e, l) = login(&mut h, 2, "Anna", "");
        assert!(l.contains(&Hear::Hero { slot: 0, text: richer.clone() }));
        // back among one's heroes, and out again
        h.hear(2, Say::Enter { slot: 0, card: card("") });
        heard(&e);
        h.hear(2, Say::Quit { text: hero("Mira") });
        assert!(heard(&e).ends_with(&[Hear::Hero { slot: 0, text: hero("Mira") }, Hear::Saved { ok: true }]));
        assert_eq!(h.count(), 0);
        // death is final
        h.hear(2, Say::Enter { slot: 0, card: card("") });
        h.hear(2, Say::Bury { by: "a goose".into() });
        h.hear(2, Say::Save { text: richer });
        h.hear(2, Say::Quit { text: hero("Mira") });
        assert!(heard(&e).ends_with(&[Hear::Gone { slot: 0 }, Hear::Saved { ok: true }]));
        assert!(h.store.heroes("acc-anna").unwrap().is_empty());
    }
    #[test]
    fn presets_are_kept_by_the_account_and_told_when_one_comes_in() {
        let mut h = hub("presets", |_| {});
        let told = |l: &[Hear]| l.iter().filter_map(|m| if let Hear::Preset { preset } = m { Some(preset.clone()) } else { None }).collect::<Vec<_>>();
        let one = Preset { id: "0123456789abcdef".into(), name: "Mira".into(), class: "mage".into(), changed: 5, look: "body 1 0.5\n".into() };
        let (e, l) = login(&mut h, 1, "Anna", "");
        assert!(told(&l).is_empty() && l.last() == Some(&Hear::Ready {}));
        h.hear(1, Say::Preset { preset: Preset { look: one.look.clone() + "# gold 99\n", ..one.clone() } });
        // an older one, and one that is none at all
        h.hear(1, Say::Preset { preset: Preset { changed: 4, name: "old".into(), ..one.clone() } });
        h.hear(1, Say::Preset { preset: Preset { id: "x".into(), ..one.clone() } });
        assert!(heard(&e).is_empty());
        h.close(1);
        // another computer, and somebody else
        let (_, l) = login(&mut h, 2, "Anna", "");
        assert_eq!(told(&l), [one.clone()]);
        assert!(told(&login(&mut h, 3, "Bo", "").1).is_empty());
        let gone = Preset { changed: 6, name: String::new(), look: String::new(), ..one };
        h.hear(2, Say::Preset { preset: gone.clone() });
        h.close(2);
        assert_eq!(told(&login(&mut h, 4, "Anna", "").1), [gone.clone()]);
        // nobody can keep the database busy with them
        for i in 0..2 * PRESETS as u64 {
            h.hear(4, Say::Preset { preset: Preset { changed: 7 + i, ..gone.clone() } });
        }
        h.close(4);
        assert_eq!(told(&login(&mut h, 5, "Anna", "").1)[0].changed, 6 + PRESETS as u64);
    }
    #[test]
    fn the_second_one_in_takes_the_place_of_the_first() {
        let mut h = hub("twice", |_| {});
        let (a, _) = login(&mut h, 1, "Anna", "");
        h.hear(1, Say::Make { text: hero("Mira") });
        h.hear(1, Say::Enter { slot: 0, card: card("") });
        h.hear(1, Say::Save { text: hero("Mira") + "# x 1\n" });
        heard(&a);
        let (e, l) = login(&mut h, 2, "Anna", "");
        assert!(l.iter().any(|m| matches!(m, Hear::Hero { text, .. } if text.contains("# x 1"))));
        assert!(heard(&a).iter().any(|m| matches!(m, Hear::Refused { .. })) && h.lost() == [1]);
        // what the first one still says is not heard
        h.hear(1, Say::Save { text: hero("Mira") + "# x 2\n" });
        assert!(!h.store.heroes("acc-anna").unwrap()[&0].contains("# x 2"));
        // what comes in just then about somebody who is choosing reaches them
        h.store.make("old:anna", &hero("Gamla Mira")).unwrap();
        h.hand("gamla mira", "acc-anna").unwrap();
        assert!(matches!(&heard(&e)[..], [Hear::Hero { slot: 1, text }] if text.contains("Gamla Mira")));
        assert!(h.hand("Nobody", "acc-anna").is_err());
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
        // and nobody makes it live again before it is time
        h.hear(1, Say::Beasts { beasts: vec![beast(4)] });
        assert!(heard(&eb).is_empty());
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
    /// Everybody who lives there is moved here, by a double for every player.
    #[test]
    fn the_server_moves_everybody() {
        let mut h = hub("doubles", |_| {});
        let (stage, cues) = std::sync::mpsc::channel();
        h.stage = Some(stage);
        let near = |g: u32| Say::Near { list: vec![(g, [0.0, 0.0])] };
        let come = |h: &mut Hub, id: u32, name: &str, x: f32| {
            let e = join(h, id, name, x);
            let Ok(Cue::Enter { id: who, hero, arrival, ear, .. }) = cues.try_recv() else { panic!("nobody came for {name}") };
            assert!(who == id && hero.contains(name) && arrival.you == id | DOUBLE);
            (e, ear)
        };
        let told = |e: &std::sync::mpsc::Receiver<Result<Hear, String>>| e.try_iter().flatten().collect::<Vec<_>>();
        let (e, ear) = come(&mut h, 1, "Bo", 0.0);
        let (twin, rival) = (1 | DOUBLE, lore::prey::RIVAL);
        assert!(told(&ear).iter().any(|m| matches!(m, Hear::Join { id: 1, .. })), "a double knows its player");
        // until it has said something, one does as well as one can
        h.hear(1, near(7));
        assert_eq!(yours(&heard(&e), 7), Some(0));
        h.hear(twin, near(7));
        h.hear(twin, near(rival));
        let l = heard(&e);
        assert!(l.contains(&Hear::Kept { on: true }) && others(&l, 7));
        assert_eq!(yours(&told(&ear), 7), Some(0));
        // from now on nothing is one's own, whatever one says, and what is said about it is not believed
        h.hear(1, near(rival));
        h.hear(1, Say::Claim { group: 7 });
        let l = heard(&e);
        assert!(others(&l, rival) && yours(&l, 7).is_none());
        h.hear(1, Say::Beasts { beasts: vec![beast(7)] });
        assert!(told(&ear).iter().all(|m| !matches!(m, Hear::Beasts { .. })));
        h.hear(twin, Say::Beasts { beasts: vec![beast(7)] });
        assert!(heard(&e).iter().any(|m| matches!(m, Hear::Beasts { .. })), "one sees what one's own double moves");
        // blows and wishes go to whoever moves them
        h.hear(1, Say::Blow { blow: Blow { key: 7, group: 7, n: 1.0, dir: [0.; 3], kb: 0., stun: 0., elem: 0, freeze: 0., root: 0., lift: 0., flags: 0 } });
        h.hear(1, Say::Deal { key: 7, group: 7, what: deal::HEED, v: 0.0 });
        let l = told(&ear);
        assert!(l.iter().any(|m| matches!(m, Hear::Blow { id: 1, .. })) && l.contains(&Hear::Deal { id: 1, key: 7, what: deal::HEED, v: 0.0 }));
        // an adventurer goes along to the ring, and back
        h.hear(1, Say::Claim { group: rival });
        assert!(yours(&heard(&e), rival).is_some() && others(&told(&ear), rival));
        h.balance();
        assert_eq!(h.groups[&rival].owner, Some(1));
        h.hear(1, Say::Deal { key: rival, group: rival, what: deal::BACK, v: 0.0 });
        assert!(others(&heard(&e), rival) && yours(&told(&ear), rival).is_some());
        // what a double says about the world is written down, but it has no purse
        h.hear(twin, Say::Add { key: "rival.3.w".into(), v: 1.0 });
        h.hear(twin, Say::Set { key: "errand.83.f".into(), v: 1.0 });
        assert_eq!(h.realm.get("errand.83.f"), 1.0, "how it went for somebody at work");
        h.hear(twin, Say::Deed { why: String::new(), list: vec![("gold".into(), 50.0)], words: vec![] });
        assert!(h.realm.get("rival.3.w") == 1.0 && h.watch(1).unwrap().hero.get("gold") == 5.0);
        // somebody else comes: their double takes over what they speak with
        let (f, ear2) = come(&mut h, 2, "My", 3.0);
        h.hear(2 | DOUBLE, near(7));
        h.hear(2, near(7));
        assert!(others(&told(&ear2), 7) && others(&heard(&f), 7));
        h.hear(2, Say::Deal { key: 7, group: 7, what: deal::HEED, v: 0.0 });
        assert!(yours(&told(&ear2), 7).is_some() && others(&told(&ear), 7));
        assert_eq!(h.count(), 2, "nobody counts doubles");
        // a world that breaks is made anew, and until then the others look after what was in it
        assert!(h.stumbled(2 | DOUBLE).unwrap().contains("My"));
        assert!(heard(&f).contains(&Hear::Kept { on: false }) && h.groups[&7].owner == Some(twin));
        assert!(matches!(cues.try_recv(), Ok(Cue::Leave { id: 2 })));
        h.lame[0].1 = Instant::now();
        (0..20).for_each(|_| h.tick(0.05));
        assert!(matches!(cues.try_recv(), Ok(Cue::Enter { id: 2, .. })));
        // and it leaves with its player
        h.close(1);
        assert!(matches!(cues.try_recv(), Ok(Cue::Leave { id: 1 })) && !h.doubles.contains_key(&1));
        assert_eq!(h.groups.get(&7).and_then(|g| g.owner), Some(2), "whoever has no double yet does as well as they can");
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
        for x in [40., 70., 100.] {
            std::thread::sleep(Duration::from_millis(1500));
            h.hear(1, at(x));
        }
        h.balance();
        assert!(others(&heard(&ea), 4) && yours(&heard(&eb), 4).is_some());
        // somebody who walks takes the measure along
        h.hear(2, Say::Souls { souls: vec![Soul { key: 420_003, pos: [100., 0., 0.], yaw: 0., speed: 0., state: 0, foe: (0, 0), hp: 1., max: 1. }] });
        h.balance();
        assert!(yours(&heard(&ea), 420_003).is_some());
    }
    fn purse(h: &mut Hub, id: u32, k: &str) -> f64 {
        h.watch(id).unwrap().hero.get(k)
    }
    fn did(h: &mut Hub, id: u32, why: &str, list: &[(&str, f64)]) -> Option<String> {
        h.hear(id, Say::Deed { why: why.into(), list: list.iter().map(|(k, v)| (k.to_string(), *v)).collect(), words: vec![] })
    }
    #[test]
    fn people_go_to_work_and_the_guild_hears_what_they_met() {
        let mut h = hub("errands", |_| {});
        // nobody is there, and the world goes on all the same
        h.realm.clock = 0.0;
        for _ in 0..(1500 * 8) {
            h.realm.tick(1.0);
            h.errands();
        }
        assert!(h.realm.numbers.keys().any(|k| k.starts_with("grave.")), "nobody was unlucky in eight days");
        let notes: Vec<u32> = (100..h.realm.u("serial")).filter(|i| h.realm.on(&format!("bounty.{i}.w"))).collect();
        assert!((2..=6).contains(&notes.len()), "{notes:?}");
        // somebody takes one of them down, and has all that stands on it
        let id = *notes.iter().find(|i| matches!(h.realm.u(&format!("bounty.{i}.h")), 1..=3)).expect("nothing for a beginner");
        let ea = join(&mut h, 1, "Anna", 0.);
        h.watch(1).unwrap().hero.set("adventurer", 1.0);
        h.watch(1).unwrap().hero.set("rank", 2.0);
        heard(&ea);
        let on = ["h", "n", "g", "w", "l", "s"].map(|k| (format!("taken.{id}.{k}"), h.realm.get(&format!("bounty.{id}.{k}"))));
        let mut list: Vec<(&str, f64)> = on.iter().filter(|k| k.1 != 0.0).map(|k| (k.0.as_str(), k.1)).collect();
        let job = format!("job.{id}");
        list.push((job.as_str(), 1.0));
        assert_eq!(did(&mut h, 1, &format!("accept {id}"), &list), None);
        let l = heard(&ea);
        assert!(l.iter().all(|m| !matches!(m, Hear::Truth { .. })), "the server has it otherwise: {l:?} and not {list:?}");
        assert!(on.iter().all(|k| purse(&mut h, 1, &k.0) == k.1));
        // where people are is the server's business
        h.hear(1, Say::Set { key: "errand.83.f".into(), v: 2.0 });
        assert_eq!(h.realm.get("errand.83.f"), 0.0);
        // nobody is told by the server what happens where somebody stands and looks
        h.realm.clock = 0.1;
        let w = &eldoria::play::errands::workers()[0];
        h.hear(1, at(w.home[0]));
        for k in h.realm.numbers.keys().filter(|k| k.starts_with("errand.")).cloned().collect::<Vec<_>>() { h.realm.set(&k, 0.0); }
        h.tick(0.05);
        assert!(h.realm.numbers.keys().all(|k| !k.starts_with("errand.") || !k.ends_with(".f")));
    }
    #[test]
    fn a_town_is_attacked_and_whoever_held_it_is_paid_for_it() {
        use lore::sieges::{Siege, Stage, GROUP, WARNING};
        let mut h = hub("siege", |_| {});
        let (ea, eb) = (join(&mut h, 1, "Anna", 0.), join(&mut h, 2, "Bo", 9.));
        heard(&ea);
        h.realm.clock = 0.1;
        assert!(h.besiege(0).is_some_and(|t| t.contains("Lightholm")) && h.besiege(1).is_none(), "one at a time");
        assert!([&ea, &eb].iter().all(|e| heard(e).iter().any(|m| matches!(m, Hear::Numbers { list } if list.contains(&("siege.p".into(), 1.0))))));
        // nobody says for themselves how it goes
        h.hear(1, Say::Set { key: "siege.i.3".into(), v: 1.0 });
        h.hear(1, Say::Set { key: "siege.w".into(), v: 1.0 });
        let read = |h: &Hub| Siege::read(&h.realm, h.realm.day + h.realm.clock).unwrap();
        assert_eq!((read(&h).dead(), read(&h).stage), (0, Stage::Bell));
        let t = h.realm.get("siege.t") - (WARNING + 90.0) / 1500.0;
        h.realm.set("siege.t", t);
        let s = read(&h);
        let g = s.gate();
        h.hear(1, Say::Near { list: vec![(GROUP, g)] });
        assert!(yours(&heard(&ea), GROUP).is_some());
        // Anna beats all of them but two, one after the other, and Bo looks on
        let slay = |h: &mut Hub, i: u32| {
            let (key, r) = (s.key(i), s.raider(i));
            let kind = lore::data::TYPES.iter().position(|k| k.id == r.kind).unwrap() as u8;
            let at = h.peer(1).unwrap().at.as_ref().unwrap().pos;
            h.hear(1, Say::Beasts { beasts: vec![wire::Beast { key, group: GROUP, kind, tier: r.tier as u8, pos: at, vel: [0.; 2], air: 0., yaw: 0., hp: 5., max: 5., flags: wire::mood::FIGHT, act: vec![] }] });
            if let Some(g) = h.groups.get_mut(&GROUP).and_then(|g| g.seen.get_mut(&key)) {
                g.since = Some(-1e4);
            }
            h.hear(1, Say::Slain { key, group: GROUP, by: 1, secs: 900. });
            let q = lore::sieges::prey_of(key, &h.realm).unwrap();
            for id in [1, 2] {
                did(h, id, &format!("kill {key}"), &[("gold", q.gold as f64), ("exp", q.xp as f64)]);
            }
        };
        (0..s.n - 2).for_each(|i| slay(&mut h, i));
        h.errands();
        let now = read(&h);
        assert_eq!((now.dead(), now.stage, purse(&mut h, 1, "horde.n"), purse(&mut h, 2, "horde.n")), (s.n - 2, Stage::On, (s.n - 2) as f64, 0.0));
        did(&mut h, 1, "defend 1", &[("gold", 1e6)]);
        assert_eq!(purse(&mut h, 1, "horde.won"), 0.0, "it is not over");
        // one gets away with something, and that is seen by the server's own world
        h.realm.set(&lore::sieges::fate(s.n - 2), lore::sieges::ESCAPED);
        slay(&mut h, s.n - 1);
        h.errands();
        assert_eq!(read(&h).stage, Stage::Won);
        let gold = purse(&mut h, 1, "gold");
        for id in [1, 2, 1] {
            did(&mut h, id, "defend 1", &[("gold", 1e6)]);
        }
        assert_eq!((purse(&mut h, 1, "gold") - gold, purse(&mut h, 1, "horde.won"), purse(&mut h, 2, "horde.won")), (s.gold() as f64, 1.0, 0.0));
        assert!(heard(&eb).iter().any(|m| matches!(m, Hear::Numbers { list } if list.iter().any(|n| n.0 == "siege.w" && n.1 == 1.0))));
    }
    #[test]
    fn orcs_settle_and_are_driven_out() {
        use lore::tribes::{self, Tribe};
        let mut h = hub("tribe", |_| {});
        // in time some of them settle somewhere, with nobody there
        for _ in 0..(1500 * 8) {
            h.realm.tick(1.0);
            h.errands();
        }
        let now = |h: &Hub| h.realm.day + h.realm.clock;
        let l: Vec<Tribe> = tribes::all(&h.realm, now(&h)).collect();
        assert!(l.len() >= 2, "{l:?}");
        let t = l[0];
        assert!(eldoria::play::tribe::ground(t.x, t.z));
        let place = |h: &mut Hub, id: u32, x: f32, z: f32| {
            let w = h.watch(id).unwrap();
            *w = Watch::new(w.hero.clone());
            let Say::Move { mut at } = at(x) else { unreachable!() };
            at.pos[2] = z;
            h.hear(id, Say::Move { at });
        };
        let ea = join(&mut h, 1, "Anna", 0.);
        join(&mut h, 2, "Bo", 9.);
        place(&mut h, 1, t.x + 4.0, t.z);
        h.hear(1, Say::Set { key: tribes::key(t.slot, "f"), v: 3.0 });
        assert!(tribes::read(&h.realm, t.slot, now(&h)).unwrap().lives(), "nobody says so for themselves");
        h.hear(1, Say::Near { list: vec![(t.group(), [t.x, t.z])] });
        heard(&ea);
        let t = tribes::read(&h.realm, t.slot, now(&h)).unwrap();
        for i in t.folk() {
            let key = t.key(i);
            let (kind, tier) = Tribe::kind(i);
            let k = lore::data::TYPES.iter().position(|k| k.id == kind).unwrap() as u8;
            h.hear(1, Say::Beasts { beasts: vec![wire::Beast { key, group: t.group(), kind: k, tier: tier as u8, pos: [t.x, 0., t.z], vel: [0.; 2], air: 0., yaw: 0., hp: 5., max: 5., flags: wire::mood::FIGHT, act: vec![] }] });
            if let Some(g) = h.groups.get_mut(&t.group()).and_then(|g| g.seen.get_mut(&key)) {
                g.since = Some(-1e4);
            }
            h.hear(1, Say::Slain { key, group: t.group(), by: 1, secs: 900. });
            did(&mut h, 1, &format!("kill {key}"), &[]);
        }
        let n = purse(&mut h, 1, "warband.n");
        assert_eq!(n as usize, t.folk().count());
        did(&mut h, 1, &format!("rout {}", t.no), &[("gold", 1e6)]);
        assert_eq!(purse(&mut h, 1, "deed.tribes"), 0.0, "the server has not seen it yet");
        h.errands();
        let after = tribes::read(&h.realm, t.slot, now(&h)).unwrap();
        assert!(!after.lives());
        let gold = purse(&mut h, 1, "gold");
        for id in [2, 1, 1] {
            did(&mut h, id, &format!("rout {}", t.no), &[("gold", 1e6)]);
        }
        assert_eq!((purse(&mut h, 1, "gold") - gold, purse(&mut h, 1, "deed.tribes"), purse(&mut h, 2, "deed.tribes")), (tribes::plunder(&after) as f64, 1.0, 0.0));
    }
    #[test]
    fn the_shops_are_the_same_for_everybody() {
        let mut h = hub("shops", |_| {});
        let ea = join(&mut h, 1, "Anna", 0.);
        let bread = h.realm.get("stock.empire.kitchen.bread");
        assert!(bread > 3.0 && heard(&ea).iter().any(|m| matches!(m, Hear::Numbers { list } if list.iter().any(|n| n.0 == "stock.empire.kitchen.bread" && n.1 == bread))));
        // nobody fills the shelves by saying so
        h.hear(1, Say::Set { key: "stock.empire.kitchen.bread".into(), v: 300. });
        assert_eq!(heard(&ea), [Hear::Numbers { list: vec![("stock.empire.kitchen.bread".into(), bread)] }]);
        h.watch(1).unwrap().hero.set("gold", 100.0);
        let c = lore::trade::buy_price(&h.realm, "empire.kitchen", "bread") as f64;
        let eb = join(&mut h, 2, "Bo", 90.);
        heard(&eb);
        did(&mut h, 1, "buy kitchen empire bread", &[("gold", -c), ("bag.bread", 1.0)]);
        assert_eq!((purse(&mut h, 1, "gold"), purse(&mut h, 1, "bag.bread"), h.realm.get("stock.empire.kitchen.bread")), (100.0 - c, 1.0, bread - 1.0));
        assert!(heard(&ea).iter().all(|m| !matches!(m, Hear::Truth { .. })) && heard(&eb).iter().any(|m| matches!(m, Hear::Numbers { .. })));
        // for less than it costs, or from the other end of the world, or without the money
        did(&mut h, 1, "buy kitchen empire bread", &[("gold", -1.0), ("bag.bread", 1.0)]);
        assert!(heard(&ea).iter().any(|m| matches!(m, Hear::Truth { numbers, .. } if numbers.iter().any(|n| n.0 == "gold" && n.1 < 100.0 - c))));
        did(&mut h, 1, "buy kitchen elf bread", &[("gold", -c), ("bag.bread", 1.0)]);
        h.watch(1).unwrap().hero.set("gold", 0.0);
        did(&mut h, 1, "buy kitchen empire bread", &[("gold", -c), ("bag.bread", 1.0)]);
        assert_eq!((purse(&mut h, 1, "gold"), purse(&mut h, 1, "bag.bread")), (0.0, 2.0));
        // bread that an older server left with the apothecary stays on the shelf
        h.realm.set("stock.empire.apothecary.bread", 5.0);
        h.watch(1).unwrap().hero.set("gold", 100.0);
        let c = lore::trade::buy_price(&h.realm, "empire.apothecary", "bread") as f64;
        did(&mut h, 1, "buy apothecary empire bread", &[("gold", -c), ("bag.bread", 1.0)]);
        assert_eq!((purse(&mut h, 1, "gold"), purse(&mut h, 1, "bag.bread")), (100.0, 2.0));
        // a dead hero's shop is let again, and the ring is free
        for (k, v) in [("lot.lot1", 1.0), ("goods.lot1.bread", 3.0)] {
            h.realm.set(k, v);
        }
        h.realm.say("lot.lot1.owner", "Anna");
        h.realm.say("ring.by", "Anna");
        h.spread();
        heard(&eb);
        h.hear(1, Say::Bury { by: "a goose".into() });
        h.close(1);
        let l = heard(&eb);
        assert!(["lot.lot1.owner", "ring.by"].iter().all(|k| l.contains(&Hear::Words { list: vec![(k.to_string(), String::new())] })));
        assert_eq!(h.realm.get("goods.lot1.bread"), 0.0);
    }
    #[test]
    fn nobody_gets_rich_by_saying_so() {
        let mut h = hub("rich", |_| {});
        let e = join(&mut h, 1, "Anna", 0.);
        heard(&e);
        for why in ["", "kill 5", "chest 9999", "claim 1", "till lot1", "bet won", "nonsense", "own gear.knight.w", "coffer 0 0 0", "crown", "birth"] {
            did(&mut h, 1, why, &[("gold", 1e6), ("exp", 1e6), ("gear.knight.w", 13.0)]);
            assert_eq!((purse(&mut h, 1, "gold"), purse(&mut h, 1, "exp"), purse(&mut h, 1, "gear.knight.w")), (5.0, 0.0, 0.0), "{why}");
        }
        assert!(heard(&e).iter().filter(|m| matches!(m, Hear::Truth { numbers, .. } if numbers.contains(&("gold".into(), 5.0)))).count() > 8);
        // and whoever goes on like that has to leave
        assert!(h.lost().is_empty());
        for _ in 0..12 {
            did(&mut h, 1, "", &[("gold", 1e6)]);
        }
        assert_eq!(h.lost(), [1]);
        assert!(matches!(heard(&e).last(), Some(Hear::Refused { .. })));
    }
    #[test]
    fn a_kill_is_paid_once_and_only_if_it_can_have_been_done() {
        let mut h = hub("kill", |_| {});
        // somewhere lives a slime of its own
        let i = lore::data::LAIRS.iter().position(|l| l.kind == "slime" && l.camp.is_empty()).unwrap();
        let l = &lore::data::LAIRS[i];
        let (key, group) = (i as u32 + 1, i as u32);
        let place = |h: &mut Hub, id: u32, x: f32, z: f32| {
            let w = h.watch(id).unwrap();
            *w = Watch::new(w.hero.clone());
            let Say::Move { mut at } = at(x) else { unreachable!() };
            at.pos[2] = z;
            h.hear(id, Say::Move { at });
        };
        let e = join(&mut h, 1, "Anna", 0.);
        let eb = join(&mut h, 2, "Bo", 0.);
        place(&mut h, 1, l.x + 3.0, l.z);
        place(&mut h, 2, l.x + 9.0, l.z);
        h.hear(1, Say::Near { list: vec![(group, [l.x, l.z])] });
        heard(&e);
        let q = prey(key, 0, 0).unwrap();
        let pay = [("gold", q.gold as f64), ("exp", q.xp as f64), ("total.slime", 1.0)];
        did(&mut h, 1, &format!("kill {key}"), &pay);
        assert_eq!(purse(&mut h, 1, "exp"), 0.0, "it lives");
        h.hear(1, Say::Slain { key, group, by: 1, secs: 95. });
        for _ in 0..3 {
            did(&mut h, 1, &format!("kill {key}"), &pay);
            did(&mut h, 2, &format!("kill {key}"), &pay);
        }
        assert_eq!((purse(&mut h, 1, "exp"), purse(&mut h, 1, "gold"), purse(&mut h, 1, "total.slime")), (q.xp as f64, 5.0 + q.gold as f64, 1.0));
        assert_eq!(purse(&mut h, 2, "exp"), 0.0, "Bo only watched");
        did(&mut h, 1, &format!("carve {key}"), &[("bag.jelly", 50.0)]);
        assert_eq!(purse(&mut h, 1, "bag.jelly"), 2.0);
        // it cannot die again before it has come back
        h.hear(1, Say::Slain { key, group, by: 1, secs: 0. });
        did(&mut h, 1, &format!("kill {key}"), &pay);
        assert_eq!(purse(&mut h, 1, "total.slime"), 1.0);
        // two who go together share what it is worth, and neither gets it twice. Whoever is far away gets their part at once
        h.hear(1, Say::Invite { to: 2, duel: false });
        h.hear(2, Say::Answer { to: 1, duel: false, yes: true });
        assert_eq!(h.fellows(1), [2]);
        let half = share(q.xp as f64, 2);
        let has = |h: &mut Hub| (purse(h, 1, "exp"), purse(h, 2, "exp"));
        let was = has(&mut h);
        let dies = |h: &mut Hub| {
            h.groups.get_mut(&group).unwrap().dead.clear();
            h.hear(1, Say::Slain { key, group, by: 1, secs: 95. });
        };
        dies(&mut h);
        for id in [1, 2, 1, 2] {
            did(&mut h, id, &format!("kill {key}"), &pay);
        }
        assert_eq!(has(&mut h), (was.0 + half, was.1 + half));
        place(&mut h, 2, l.x + 1500.0, l.z);
        dies(&mut h);
        assert_eq!(has(&mut h), (was.0 + half, was.1 + half * 2.0));
        did(&mut h, 2, &format!("kill {key}"), &pay);
        did(&mut h, 1, &format!("kill {key}"), &pay);
        assert_eq!(has(&mut h), (was.0 + half * 2.0, was.1 + half * 2.0));
        // and so with everything else that teaches one something, however far apart they are
        let (was, gold) = (has(&mut h), purse(&mut h, 2, "gold"));
        let c = lore::lands::CHESTS[2];
        place(&mut h, 1, c[0], c[1]);
        heard(&e);
        heard(&eb);
        did(&mut h, 1, "chest 2", &[("chest.2", 1.0), ("gold", 45.0), ("exp", 20.0)]);
        assert_eq!((has(&mut h), purse(&mut h, 2, "gold")), ((was.0 + 20.0, was.1 + 20.0), gold), "gold belongs to whoever found it");
        assert!(!heard(&e).iter().any(|m| matches!(m, Hear::Truth { .. })), "the game had it right");
        assert!(heard(&eb).contains(&Hear::Share { xp: 20.0 }));
        // nobody is told where the others are, but how they fare
        place(&mut h, 2, l.x + 1500.0, l.z);
        for _ in 0..40 {
            h.tick(0.05);
        }
        let seen: Vec<Move> = heard(&e).into_iter().filter_map(|m| if let Hear::Moves { at } = m { Some(at) } else { None }).flatten().map(|m| m.1).collect();
        assert!(!seen.is_empty() && seen.iter().all(|m| m.place == wire::ELSEWHERE && m.pos == [0.0; 3] && m.life > 0.0), "{seen:?}");
        // a dead hero goes with nobody
        h.hear(2, Say::Bury { by: "a slime".into() });
        assert!(h.fellows(1).is_empty());
        // a dragon does not fall to a beginner in a moment
        let wyrm = lore::prey::WYRM;
        let p = &lore::lands::PEAKS[0];
        place(&mut h, 1, p.x as f32, p.z as f32);
        h.hear(1, Say::Near { list: vec![(wyrm, [p.x as f32, p.z as f32])] });
        assert!(h.hear(1, Say::Slain { key: wyrm, group: wyrm, by: 1, secs: 1. }).unwrap().contains("too fast"));
        did(&mut h, 1, &format!("kill {wyrm}"), &[("gold", 24667.0)]);
        assert!(purse(&mut h, 1, "gold") < 100.0);
        drop(eb);
    }
    #[test]
    fn the_landlord_comes_every_day() {
        let mut h = hub("rent", |_| {});
        let e = join(&mut h, 1, "Anna", 60.);
        let lot = &lore::rooms::LOTS[0];
        assert!(lot.x < 90.0 && lot.id == "lot1");
        h.watch(1).unwrap().hero.set("gold", 3000.0);
        let Say::Move { mut at } = at(62.) else { unreachable!() };
        at.pos[2] = -30.;
        h.hear(1, Say::Move { at });
        did(&mut h, 1, "rent lot1", &[("gold", -(lot.deposit as f64))]);
        let left = 3000.0 - lot.deposit as f64;
        assert_eq!((purse(&mut h, 1, "gold"), h.realm.word("lot.lot1.owner")), (left, "Anna"));
        h.watch(1).unwrap().hero.set("bag.bread", 9.0);
        did(&mut h, 1, "furnish lot1", &[("gold", -160.0)]);
        h.hear(1, Say::Deed { why: "furnish lot1".into(), list: vec![("gold".into(), -160.0)], words: vec![("lot.lot1.items".into(), "shelf,0,0,0,0,0,0".into())] });
        assert_eq!(purse(&mut h, 1, "gold"), left - 160.0, "a shelf costs what a shelf costs");
        did(&mut h, 1, "shelve lot1 bread 9", &[("bag.bread", -9.0)]);
        assert_eq!((purse(&mut h, 1, "bag.bread"), h.realm.get("goods.lot1.bread")), (0.0, 9.0));
        heard(&e);
        // the first day is paid. After that it is so much every day, first from the till and then from the purse
        h.realm.set("lot.lot1.till", 100.0);
        let morning = |h: &mut Hub| { h.realm.clock = 0.99999; h.tick(1.0); };
        morning(&mut h);
        assert_eq!((purse(&mut h, 1, "gold"), h.realm.get("lot.lot1.till")), (left - 160.0 - (lot.rent as f64 - 100.0), 0.0));
        assert!(heard(&e).contains(&Hear::Rent { lot: 0, own: lot.rent as f64 - 100.0, left: 255 }));
        h.landlords(1);
        assert!(!heard(&e).iter().any(|m| matches!(m, Hear::Rent { .. })), "nobody pays twice");
        // three days without money, and the locks are changed. The goods are the tenant's
        h.watch(1).unwrap().hero.set("gold", 10.0);
        for n in [2, 1, 0] {
            morning(&mut h);
            assert!(heard(&e).iter().any(|m| matches!(m, Hear::Rent { left, .. } if *left == n)), "{n}");
        }
        assert_eq!((purse(&mut h, 1, "gold"), purse(&mut h, 1, "bag.bread"), h.realm.word("lot.lot1.owner")), (0.0, 9.0, ""));
    }
    #[test]
    fn what_players_build_stands_for_everybody() {
        let mut h = hub("build", |_| {});
        let e = [join(&mut h, 1, "Anna", 0.), join(&mut h, 2, "Bo", 1.)];
        // somewhere with level ground for three houses in a row
        let fine = |r: &Realm, x: f32, z: f32| estates::room_for(r, lore::sites::Kind::House, &lore::sites::Site { place: estates::NOWHERE, x, z, turn: 0 }).is_ok() && unfit(&format!("house {x} {z} 0 Berg")).is_ok();
        let spots: Vec<(f32, f32)> = (0..3600).map(|i| (-1500.0 + (i % 60) as f32 * 50.0, -1500.0 + (i / 60) as f32 * 50.0)).collect();
        let &(x, z) = spots.iter().find(|(x, z)| (0..3).all(|k| fine(&h.realm, x + k as f32 * 20.0, *z))).unwrap();
        let bad = spots.iter().find(|(x, z)| unfit(&format!("house {x} {z} 0 Berg")).is_err()).unwrap();
        let put = |h: &mut Hub, id: u32, x: f32, z: f32| h.watch(id).unwrap().mind.pos = [x, z];
        put(&mut h, 1, bad.0, bad.1 + 6.0);
        heard(&e[0]);
        did(&mut h, 1, &format!("found house {} {} 0 Berg", bad.0, bad.1), &[]);
        assert!(matches!(&heard(&e[0])[..], [Hear::Sorry { .. }]) && h.realm.u("own.n") == 0);
        // not from the other end of the world, and not without a name
        for t in [format!("found house {x} {z} 0 Berg"), "found castle 0 0 0".into(), "found house nan inf 0 Berg".into()] { did(&mut h, 1, &t, &[]); }
        put(&mut h, 1, x, z + 8.0);
        did(&mut h, 1, &format!("found house {x} {z} 0"), &[]);
        assert_eq!(h.realm.u("own.n"), 0);
        did(&mut h, 1, &format!("found house {x} {z} 0 Berg"), &[]);
        assert_eq!((h.realm.word("own.0.by"), h.realm.word("own.0.name"), h.realm.on("own.0.t")), ("Anna", "Berg", true));
        assert!(heard(&e[1]).iter().any(|m| matches!(m, Hear::Numbers { list } if list.iter().any(|k| k.0 == "own.0.r"))), "everybody is told");
        // digging takes nothing but time, and after that nothing is built out of nothing
        let dug = lore::sites::parts_of(lore::sites::Kind::House)[0].1 as f64;
        h.realm.set("own.0.w", dug);
        did(&mut h, 1, "stroke 0", &[("exp", 2.0)]);
        assert_eq!((h.realm.get("own.0.w"), purse(&mut h, 1, "exp")), (dug, 0.0));
        h.realm.set("own.0.w", 0.0);
        did(&mut h, 1, "bring 0", &[("bag.log", -20.0)]);
        assert_eq!(h.realm.u("own.0.log"), 0);
        // anybody may help, with what they have
        put(&mut h, 2, x, z + 8.0);
        for (k, v) in [("bag.log", 500.0), ("bag.stone", 500.0)] { h.watch(2).unwrap().hero.set(k, v); }
        did(&mut h, 2, "bring 0", &[("bag.log", -1.0)]);
        let n = lore::sites::JOBS;
        let all = lore::sites::used(n, lore::sites::work(n));
        assert_eq!([h.realm.u("own.0.log"), h.realm.u("own.0.stone")], all);
        assert_eq!([purse(&mut h, 2, "bag.log"), purse(&mut h, 2, "bag.stone")], all.map(|v| 500.0 - v as f64));
        for _ in 0..50 { did(&mut h, 2, "stroke 0", &[("exp", 2.0)]); }
        let w = h.realm.u("own.0.w");
        assert!((3..=15).contains(&w), "{w} strokes at once");
        h.realm.set("own.0.w", lore::sites::work(n) as f64 - 1.0);
        // and it is finished
        h.watch(1).unwrap().mind.now = 0.0;
        did(&mut h, 1, "stroke 0", &[("exp", 2.0)]);
        assert!(h.realm.on("own.0.d") && !h.realm.on("own.0.t") && purse(&mut h, 1, "exp") == 2.0);
        assert_eq!(estates::towns(&h.realm).count(), 0, "one family is no town");
        did(&mut h, 2, "raze 0", &[]);
        assert!(h.realm.on("own.0.d"), "it is not Bo's to take down");
        // a second family makes it one
        put(&mut h, 2, x + 20.0, z + 8.0);
        did(&mut h, 2, &format!("found house {} {z} 0 Lind", x + 20.0), &[]);
        did(&mut h, 2, "bring 1", &[("bag.log", -1.0)]);
        h.realm.set("own.1.w", lore::sites::work(n + 1) as f64 - 1.0);
        heard(&e[0]);
        h.watch(2).unwrap().mind = Default::default();
        put(&mut h, 2, x + 20.0, z + 8.0);
        did(&mut h, 2, "stroke 1", &[]);
        let t = estates::towns(&h.realm).next().map(|t| t.name).expect("a town");
        assert!(heard(&e[0]).iter().any(|m| matches!(m, Hear::Chat { id: 0, text } if text.contains(&t))), "{t}");
        // whoever is gone leaves their house, and it is nobody's
        h.leave_behind("Anna");
        assert_eq!((h.realm.word("own.0.by"), h.realm.on("own.0.d")), ("", true));
        for i in 0..2 { estates::put(n + i, None); }
    }
    #[test]
    fn a_shop_does_not_wait_for_ever() {
        let mut h = hub("lease", |c| c.lease = 5);
        h.store.make("anna", &hero("Anna")).unwrap();
        for (k, v) in [("lot.lot1", 1.0), ("lot.lot1.till", 40.0), ("goods.lot1.bread", 3.0), ("lot.lot1.seen", today() - 3.0)] {
            h.realm.set(k, v);
        }
        h.realm.say("lot.lot1.owner", "Anna");
        h.empty_shops();
        assert_eq!(h.realm.word("lot.lot1.owner"), "Anna");
        h.realm.set("lot.lot1.seen", today() - 6.0);
        h.empty_shops();
        let a = h.store.find("anna").unwrap().2;
        assert_eq!((h.realm.word("lot.lot1.owner"), a.get("gold"), a.get("bag.bread")), ("", 45.0, 3.0));
    }
    #[test]
    fn only_the_same_version_and_an_open_door() {
        let mut h = hub("version", |c| c.download = "https://example.org/eldoria".into());
        let e = knock(&mut h, 1);
        h.hear(1, Say::Hello { protocol: PROTOCOL, account: "anna".into() });
        heard(&e);
        h.hear(1, Say::Login { ticket: String::new(), nonce: String::new(), door: vec![], build: "8.0.0-old".into() });
        assert!(matches!(&heard(&e)[..], [Hear::Refused { why }] if why.contains("8.0.0-old") && why.contains(build()) && why.contains("example.org")));
        let a = join(&mut h, 2, "Anna", 0.);
        h.close_doors("Closed for an update.");
        assert!(heard(&a).contains(&Hear::Closing {}));
        h.empty_house();
        assert!(matches!(heard(&a).last(), Some(Hear::Refused { why }) if why == "Closed for an update.") && h.lost().contains(&2));
        let e = knock(&mut h, 3);
        h.hear(3, Say::Hello { protocol: PROTOCOL, account: "bo".into() });
        assert!(matches!(&heard(&e)[..], [Hear::Refused { why }] if why == "Closed for an update."));
        h.shut = None;
        assert!(matches!(&login(&mut h, 4, "Bo", "").1[..], [Hear::Welcome { .. }, Hear::Ready {}]));
        // and some are never let in
        assert!(h.store.ban("acc-bo", true) && !h.store.ban("acc-bo", true));
        assert!(matches!(&login(&mut h, 5, "Bo", "").1[..], [Hear::Refused { .. }]));
        assert!(h.store.ban("acc-bo", false));
        assert!(matches!(&login(&mut h, 6, "Bo", "").1[..], [Hear::Welcome { .. }, Hear::Ready {}]));
    }
    #[test]
    fn friends_go_together_and_fight_each_other() {
        let mut h = hub("friends", |_| {});
        let e = [join(&mut h, 1, "Anna", 0.), join(&mut h, 2, "Bo", 1.), join(&mut h, 3, "Cid", 2.)];
        e.iter().for_each(|e| { heard(e); });
        h.hear(2, Say::Answer { to: 1, duel: false, yes: true });
        assert!(h.parties.is_empty(), "nobody asked");
        for (k, v) in [("h", 2.), ("n", 5.), ("g", 90.)] {
            h.watch(1).unwrap().hero.set(&format!("taken.104.{k}"), v);
        }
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
    /// Those near and those in the party hear a voice, nobody else does, and nobody learns more from it than that.
    #[test]
    fn a_voice_reaches_those_near_and_those_in_the_party() {
        let mut h = hub("voices", |_| {});
        let e = [join(&mut h, 1, "Anna", 0.), join(&mut h, 2, "Bo", 9.), join(&mut h, 3, "Cid", 900.), join(&mut h, 4, "Dag", 900.)];
        h.hear(1, Say::Invite { to: 3, duel: false });
        h.hear(3, Say::Answer { to: 1, duel: false, yes: true });
        assert!(e.iter().all(|e| heard(e).iter().all(|m| *m != Hear::Voices { on: false, ears: false })));
        let sound = voice::Packer::default().pack(&[0.1; voice::PIECE]);
        let say = |ask, last| Say::Voice { ask, last, sound: sound.clone() };
        h.hear(1, say(false, false));
        assert_eq!(heard(&e[0]), []);
        assert_eq!(heard(&e[1]), [Hear::Voice { id: 1, near: true, sound: sound.clone() }]);
        assert_eq!(heard(&e[2]), [Hear::Voice { id: 1, near: false, sound: sound.clone() }]);
        assert_eq!(heard(&e[3]), []);
        // what was said to nobody is not listened to, and what was said to somebody is, with the names around here
        h.hear(1, say(true, false));
        h.hear(1, say(false, true));
        assert!(h.spoken.is_empty() && h.speaking.is_empty());
        (0..10).for_each(|_| drop(h.hear(1, say(true, false))));
        h.hear(1, say(true, true));
        let (id, s, names) = h.spoken.pop().unwrap();
        assert!(id == 1 && s.len() == voice::PIECE * 11 && names.contains("Where do I find Lightholm?") && names.contains("Khazrun"), "{names}");
        // too much at once, and what is too large to be a voice, goes nowhere
        e.iter().for_each(|e| drop(heard(e)));
        (0..500).for_each(|_| drop(h.hear(1, say(true, false))));
        assert!(heard(&e[1]).len() < 90);
        h.hear(2, Say::Voice { ask: true, last: true, sound: vec![0; voice::LONGEST + 1] });
        assert!(heard(&e[0]).is_empty() && h.spoken.is_empty());
        assert!(h.speaking[&1].1.len() <= (crate::ears::LONGEST * crate::ears::RATE) + voice::PIECE);
        h.close(1);
        assert!(h.speaking.is_empty());
        // and a server can do without either
        let mut h = hub("silent", |c| (c.voices, c.ears) = (false, false));
        let e = [join(&mut h, 1, "Anna", 0.), join(&mut h, 2, "Bo", 9.)];
        e.iter().for_each(|e| drop(heard(e)));
        h.hear(1, say(true, true));
        assert!(heard(&e[1]).is_empty() && h.spoken.is_empty());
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
