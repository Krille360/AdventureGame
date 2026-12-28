//! From the title page to a server and back: the pages where one logs in and chooses a server, and the heroes one keeps
//! there.
use wire::log::put;
use super::*;
use crate::play::online::{card as calling, Arrival, Online};
use lobby::{press, BAD, GOLD, LEFT, PAPER, TOP};
use settings::{choices, label};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use wire::glic::{self, Official};
use wire::link::{Link, No, Way, Welcome};
use wire::purse::Purse;
use wire::{Hear, Preset, Say};

/// What one can write, with what is asked for and a hint.
const FIELDS: [(&str, &str); 5] = [("E-mail", "the one your GLic account has"), ("Gamertag", "what others see"), ("Password", ""), ("Address", "address, or address:port"), ("Server password", "only if the server asks for one")];
const MAIL: usize = 0;
const TAG: usize = 1;
const PASS: usize = 2;
const ADDRESS: usize = 3;
const DOOR: usize = 4;
/// Servers that are shown at once.
const ROWS: usize = 3;
/// How long one looks at the list before GLic is asked for it again: a server may just have come. They tell GLic that they
/// are there once a minute, and everybody in a house together may ask it twenty times in that time.
const AGAIN: Duration = Duration::from_secs(60);
const LATER: &str = "The same account as in the launcher. This computer remembers you until you log out.";

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Login,
    /// Somebody who has no account yet.
    New,
    Servers,
}
/// A server this computer remembers: one that somebody has added, or one of GLic's with a star.
#[derive(Clone, Debug, PartialEq)]
struct Kept {
    s: Official,
    star: bool,
}
impl Kept {
    /// One that GLic knows nothing of has no id. It is called by its address until it has been visited.
    fn own(address: &str) -> Kept {
        Kept { s: Official { id: String::new(), name: address.into(), host: address.into() }, star: false }
    }
    fn written(&self) -> String {
        format!("{}\t{}\t{}\t{}", if self.star { "star" } else { "-" }, self.s.id, self.s.host, self.s.name)
    }
    fn read(t: &str) -> Option<Kept> {
        let mut l = t.split('\t').map(|t| wire::clean(t, 100));
        let star = l.next()? == "star";
        let s = Official { id: l.next()?, host: l.next()?, name: l.next()? };
        (!s.host.is_empty()).then_some(Kept { s, star })
    }
}
/// The three pages with servers.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Tab {
    Official,
    Unofficial,
    Favorites,
}
const PAGES: [Tab; 3] = [Tab::Official, Tab::Unofficial, Tab::Favorites];
/// What tells one server from another: its id at GLic, or else its address.
fn key(s: &Official) -> &str {
    if s.id.is_empty() { &s.host } else { &s.id }
}
/// A star that can be pressed. It is filled for a favourite.
fn star(ui: &mut Ui, x: f32, y: f32, on: bool) -> bool {
    let q = rect(x - 17., y - 17., 34., 34.);
    let c = tint(if on { 0xffcf4a } else { PAPER }, if on { 1.0 } else if ui.over(q) { 0.8 } else { 0.35 });
    let at = |i: usize, k: f32| {
        let (s, c) = (i as f32 * std::f32::consts::PI / 5.0).sin_cos();
        let r = if i.is_multiple_of(2) { 10. } else { 4.4 } * k;
        [x + s * r, y - c * r]
    };
    for i in 0..10 {
        let (a, b) = (i, i + 1);
        if on {
            ui.shape(&[[x, y], at(a, 1.), at(b, 1.)], c, c);
        } else {
            // only the outline
            ui.shape(&[at(a, 0.80), at(a, 1.), at(b, 1.), at(b, 0.80)], c, c);
        }
    }
    ui.pressed(q)
}
/// The servers, or the number of GLic's answer when that was no list. It is nought when GLic did not answer.
type Found = Result<Vec<Official>, u16>;
/// What has come of something that took its time.
enum Did {
    In,
    /// The account is made, but the e-mail address has to be confirmed.
    Letter,
    There(Box<(Link, Welcome)>),
    No(String),
}
pub(super) struct Join {
    step: Step,
    /// What is written on each line. See `FIELDS`.
    lines: [String; 5],
    field: usize,
    /// The servers GLic knows of, when they have come.
    list: Vec<Official>,
    /// The ones this computer remembers, and which page one looks at.
    kept: Vec<Kept>,
    tab: Tab,
    find: Option<Receiver<Found>>,
    /// When GLic was asked for them, whether anything has come of it yet, and what it said if it was no list.
    asked: Instant,
    told: bool,
    silent: Option<u16>,
    /// Which of them is chosen, by its `key`.
    chosen: Option<String>,
    /// Whether one has chosen oneself, and wants no other choice to be made.
    decided: bool,
    /// Whether one is writing the address of a server to add.
    adding: bool,
    /// Whether the chosen server has asked for a password. An official one never does.
    locked: bool,
    scroll: usize,
    /// Where one was the last time.
    last: String,
    note: String,
    wait: Option<Receiver<Did>>,
    /// What came of it, while one is still being told about the way there.
    done: Option<Did>,
    /// How far one has come on the way to a server, and what that is called.
    way: Arc<Mutex<Way>>,
    to: String,
}
/// A server one is logged in on. While one plays, the line to it is with the game.
pub(super) struct Host {
    link: Option<Link>,
    w: Welcome,
    /// Who is on their way into the world, and what has been told about it so far.
    going: Option<(u32, Arrival)>,
    /// The mirror a new hero was made in, until the server has said yes to them.
    mirror: Option<Box<lobby::Maker>>,
}
fn file() -> std::path::PathBuf {
    data_dir().join("online.txt")
}
impl Host {
    pub(super) fn name(&self) -> &str {
        &self.w.server
    }
}
/// Who is logged in: whoever the launcher says, or else whoever this computer remembers.
pub(super) fn purse() -> Arc<Purse> {
    let p = Purse::open(data_dir().join("login.txt"), glic::home());
    if let Some((s, from)) = glic::from_launcher(p.home()) {
        p.hand(s, Some(from));
        put("login", &format!("the launcher says that {} plays", p.tag().unwrap_or("somebody without a name".into())));
    } else {
        put("login", &match p.tag() { Some(t) => format!("this computer remembers {t}"), None => "nobody is logged in".into() });
    }
    Arc::new(p)
}
/// A hero as they are kept on a server.
fn kept(slot: u8, text: &str) -> Save {
    Save { slot: slot as u32, ..Save::parse(text) }
}
/// Has something done that takes its time, and gives where the answer will come.
fn away<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<Receiver<T>> {
    let (a, b) = channel();
    std::thread::spawn(move || a.send(f()));
    Some(b)
}
/// A line to write on. Says whether it was clicked.
fn line(ui: &mut Ui, q: Rect, t: &str, hint: &str, on: bool, blink: bool) -> bool {
    let over = ui.over(q);
    ui.fill(q, tint(0x090a1a, 0.85));
    ui.frame(q, 0., if on { 2. } else { 1.5 }, tint(if on { 0x4fdcf5 } else { GOLD }, if on || over { 0.9 } else { 0.35 }));
    if t.is_empty() && !on {
        ui.text(q.x + 14., q.y + 26., BODY, 15., Align::Left, tint(PAPER, 0.45), hint);
    }
    let mut from = 0;
    while ui.width(BODY, 16., &t[from..]) > q.w - 30. {
        from += t[from..].chars().next().map_or(1, char::len_utf8);
    }
    let w = ui.text(q.x + 14., q.y + 26., BODY, 16., Align::Left, tint(PAPER, 1.0), &t[from..]);
    if on && blink {
        ui.fill(rect(q.x + 16. + w, q.y + 10., 1.5, 20.), tint(PAPER, 1.0));
    }
    ui.pressed(q)
}
impl Join {
    pub(super) fn new(purse: &Arc<Purse>) -> Join {
        // the e-mail address and the server are remembered, passwords are not
        let t = std::fs::read_to_string(file()).unwrap_or_default();
        let mut l = t.lines();
        let mut one = || wire::clean(l.next().unwrap_or_default(), 100);
        let (mail, last, address) = (one(), one(), one());
        let mut kept: Vec<Kept> = l.filter_map(Kept::read).collect();
        // before there were pages one only wrote an address
        if !address.is_empty() && !kept.iter().any(|q| q.s.host == address) {
            kept.push(Kept::own(&address));
        }
        let mut j = Join { step: Step::Login, field: if mail.is_empty() { MAIL } else { PASS }, lines: [mail, String::new(), String::new(), String::new(), String::new()], list: Vec::new(), kept, tab: Tab::Official, find: None, asked: Instant::now(), told: false, silent: None, chosen: None, decided: false, adding: false, locked: false, scroll: 0, last, note: String::new(), wait: None, done: None, way: Arc::new(Mutex::new(Way::Who)), to: String::new() };
        if purse.tag().is_some() {
            j.servers(purse);
            // what shows who one is gets old, and a new one is ready when one has chosen where to go
            let p = purse.clone();
            std::thread::spawn(move || p.access(false));
        } else if glic::silent() {
            j.note = "The launcher did not say who you are. Log in here once: this computer remembers you.".into();
        }
        j
    }
    fn remember(&self) {
        let _ = std::fs::create_dir_all(data_dir());
        let kept: String = self.kept.iter().map(|k| k.written() + "\n").collect();
        // the third line was the address one had written, before there were several
        let _ = std::fs::write(file(), format!("{}\n{}\n\n{kept}", self.lines[MAIL], self.last));
    }
    fn servers(&mut self, purse: &Arc<Purse>) {
        (self.step, self.field, self.chosen, self.decided, self.adding, self.locked) = (Step::Servers, DOOR, None, false, false, false);
        self.begin();
        self.ask(purse);
    }
    fn ask(&mut self, purse: &Arc<Purse>) {
        self.asked = Instant::now();
        let home = purse.home().to_string();
        self.find = away(move || glic::servers(&home, glic::PRODUCT).map_err(|e| e.http));
    }
    /// What this computer remembers need not wait for GLic.
    fn begin(&mut self) {
        let Some(k) = self.kept.iter().find(|k| key(&k.s) == self.last) else { return };
        self.tab = if k.star { Tab::Favorites } else { Tab::Unofficial };
        self.chosen = Some(self.last.clone());
        self.show_chosen();
    }
    /// The lines on this page, from the top.
    fn shown(&self) -> &'static [usize] {
        match self.step {
            Step::Login => &[MAIL, PASS],
            Step::New => &[MAIL, TAG, PASS],
            Step::Servers if self.adding => &[ADDRESS],
            Step::Servers if self.locked => &[DOOR],
            Step::Servers => &[],
        }
    }
    /// The servers on the page one looks at.
    fn rows(&self) -> Vec<Official> {
        let of = |f: fn(&Kept) -> bool| self.kept.iter().filter(|k| f(k)).map(|k| k.s.clone()).collect();
        match self.tab {
            Tab::Official => self.list.clone(),
            Tab::Unofficial => of(|k| k.s.id.is_empty()),
            Tab::Favorites => of(|k| k.star),
        }
    }
    fn one(&self) -> Option<&Official> {
        let k = self.chosen.as_deref()?;
        self.list.iter().chain(self.kept.iter().map(|k| &k.s)).find(|s| key(s) == k)
    }
    fn has_star(&self, k: &str) -> bool {
        self.kept.iter().any(|q| q.star && key(&q.s) == k)
    }
    /// Gives a server a star, or takes it back.
    fn turn_star(&mut self, s: Official) {
        match self.kept.iter_mut().find(|k| key(&k.s) == key(&s)) {
            Some(k) => k.star = !k.star,
            None => self.kept.push(Kept { s, star: true }),
        }
        // one of GLic's is only remembered for its star
        self.kept.retain(|k| k.star || k.s.id.is_empty());
        self.tidy();
    }
    fn forget(&mut self, k: &str) {
        self.kept.retain(|q| key(&q.s) != k);
        self.tidy();
    }
    fn add(&mut self) {
        let a = wire::clean(&self.lines[ADDRESS], 100);
        if !self.kept.iter().any(|k| k.s.host == a && k.s.id.is_empty()) {
            self.kept.push(Kept::own(&a));
        }
        self.lines[ADDRESS].clear();
        self.choose(Some(a));
        self.show_chosen();
        self.tidy();
    }
    /// After something has gone from the lists, or come to them.
    fn tidy(&mut self) {
        self.scroll = self.scroll.min(self.rows().len().saturating_sub(ROWS));
        if self.chosen.is_some() && self.one().is_none() {
            self.chosen = None;
        }
    }
    fn show_chosen(&mut self) {
        let at = self.rows().iter().position(|s| Some(key(s)) == self.chosen.as_deref());
        self.scroll = at.unwrap_or(0).saturating_sub(ROWS - 1);
    }
    /// Another page. Only a server that can be seen there is chosen.
    fn turn_to(&mut self, tab: Tab) {
        (self.tab, self.adding) = (tab, false);
        let l = self.rows();
        if !l.iter().any(|s| Some(key(s)) == self.chosen.as_deref()) {
            self.choose(l.first().map(|s| key(s).to_string()));
            self.decided = self.chosen.is_some();
        }
        self.show_chosen();
    }
    /// One of the servers, by its key.
    fn choose(&mut self, k: Option<String>) {
        if self.chosen != k {
            (self.chosen, self.locked) = (k, false);
            self.lines[DOOR].clear();
        }
        (self.adding, self.decided, self.field) = (false, true, DOOR);
        self.note.clear();
    }
    /// The servers have been told of: the one from the last time is chosen, or the first. When GLic did not answer, the
    /// ones that were known already stay. Whoever has chosen already keeps what they chose, as long as it is there.
    fn found(&mut self, l: Found) {
        (self.find, self.told, self.silent) = (None, true, l.as_ref().err().copied());
        self.list = l.unwrap_or(std::mem::take(&mut self.list));
        // one with a star may have a new name or a new address
        for s in &self.list {
            self.kept.iter_mut().filter(|k| k.s.id == s.id).for_each(|k| k.s.clone_from(s));
        }
        self.tidy();
        if self.chosen.is_some() || self.decided || self.tab != Tab::Official {
            return;
        }
        let is = |k: &str| self.list.iter().find(|s| s.id == k).map(|s| s.id.clone());
        self.chosen = is(&self.last).or_else(|| is(&glic::favourite().unwrap_or_default())).or(self.list.first().map(|s| s.id.clone()));
        self.show_chosen();
    }
    /// What is missing before one can go on, if anything is.
    fn missing(&self) -> &'static str {
        let l = |i: usize| self.lines[i].trim();
        match self.step {
            Step::Servers if self.adding && l(ADDRESS).is_empty() => "Write the server’s address.",
            Step::Servers if !self.adding && self.chosen.is_none() => "Choose a server.",
            Step::Servers => "",
            _ if !l(MAIL).contains('@') => "Write your e-mail address.",
            Step::New if l(TAG).chars().count() < 2 => "A gamertag has at least two letters.",
            Step::New if self.lines[PASS].chars().count() < 8 => "A password has at least 8 letters.",
            _ if self.lines[PASS].is_empty() => "Write your password.",
            _ => "",
        }
    }
    fn go(&mut self, purse: &Arc<Purse>) {
        self.note = self.missing().into();
        if !self.note.is_empty() {
            return;
        }
        if self.step == Step::Servers && self.adding {
            self.add();
            return self.remember();
        }
        let (p, l) = (purse.clone(), self.lines.clone().map(|l| l.trim().to_string()));
        // spaces belong to a password
        let word = self.lines[PASS].clone();
        self.wait = match self.step {
            Step::Login => away(move || p.login(&l[MAIL], &word).map_or_else(|e| Did::No(e.text), |_| Did::In)),
            Step::New => away(move || p.register(&l[MAIL], &l[TAG], &word).map_or_else(|e| Did::No(e.text), |now| if now { Did::In } else { Did::Letter })),
            Step::Servers => {
                let Some(one) = self.one().cloned() else { return };
                self.last = key(&one).to_string();
                let (to, door) = (one.host, if self.shown().contains(&DOOR) { self.lines[DOOR].clone() } else { String::new() });
                self.to = one.name;
                self.way = Arc::new(Mutex::new(Way::Who));
                let way = self.way.clone();
                away(move || match p.enter(&to, &door, &|w| *way.lock().unwrap() = w) {
                    Ok(t) => Did::There(Box::new(t)),
                    Err(No::Because(t)) => Did::No(t),
                    Err(No::Stranger) => Did::No("Log in again.".into()),
                })
            }
        };
    }
}
impl App {
    /// Draws the pages before a server, and answers. Gives nothing when one goes back or is let in.
    pub(super) fn join(&mut self, mut j: Join, input: &Input, dt: f32) -> Option<Join> {
        if let Some(l) = j.find.as_ref().and_then(|f| f.try_recv().ok()) {
            j.found(l);
        }
        if j.step == Step::Servers && j.find.is_none() && j.wait.is_none() && j.done.is_none() && j.asked.elapsed() > AGAIN {
            j.ask(&self.purse);
        }
        match j.wait.as_ref().map(|w| w.try_recv()) {
            None | Some(Err(TryRecvError::Empty)) => {}
            Some(r) => {
                j.wait = None;
                j.done = Some(r.unwrap_or_else(|_| Did::No("Something went wrong on the way.".into())));
            }
        }
        // the way to a server has a page of its own
        if j.step == Step::Servers && (j.wait.is_some() || j.done.is_some() && !self.waited()) {
            if self.travel(&j, input, dt) {
                // whatever comes of it now, nobody waits for it
                (j.wait, j.done) = (None, None);
            }
            return Some(j);
        }
        match j.done.take() {
            None => {}
            Some(d) => {
                match d {
                    Did::In => {
                        j.lines[PASS].clear();
                        j.remember();
                        j.servers(&self.purse);
                    }
                    Did::Letter => {
                        j.remember();
                        (j.step, j.field) = (Step::Login, PASS);
                        j.note = format!("GLic has sent a letter to {}. Confirm the address in it, and then log in.", j.lines[MAIL].trim());
                    }
                    Did::There(t) => {
                        // one that was added is called what it calls itself, now that it has been heard
                        j.kept.iter_mut().filter(|k| k.s.id.is_empty() && k.s.host == j.last).for_each(|k| k.s.name = wire::clean(&t.1.server, 40));
                        j.remember();
                        self.come_in(t.0, t.1);
                        return None;
                    }
                    Did::No(why) => {
                        // GLic may have had enough of what this computer remembered
                        if j.step == Step::Servers && self.purse.tag().is_none() {
                            (j.step, j.field) = (Step::Login, PASS);
                        }
                        // an official server never has a password of its own. Any other is asked for it here, when it wants one
                        if j.step == Step::Servers && j.one().is_some_and(|s| s.id.is_empty()) && why.contains("password") {
                            (j.locked, j.field) = (true, DOOR);
                        }
                        j.note = why;
                    }
                }
            }
        }
        let busy = j.wait.is_some();
        let there = j.step == Step::Servers;
        let blink = (self.time * 2.0).fract() < 0.5;
        let ui = &mut self.ui;
        let l = if there { j.rows() } else { Vec::new() };
        let (rows, foot) = (l.len().clamp(1, ROWS) as f32, if j.tab == Tab::Unofficial { 38. } else { 0. });
        let (title, h) = match j.step { Step::Login => ("Log in", 440.), Step::New => ("New account", 512.), Step::Servers => ("Choose a server", 340. + rows * 58. + foot + j.shown().len() as f32 * 76.) };
        let tag = self.purse.tag().unwrap_or_default();
        let r = lobby::page(ui, rect(ui.w * LEFT, TOP, 560., h), title, "");
        let mut y = r.y;
        let mut out = false;
        if there {
            // beside the name of the page
            let end = r.x + r.w;
            out = lobby::link(ui, end, y - 38., "Log out", GOLD) && !busy;
            let w = ui.width(BOLD, 14., "Log out");
            ui.text(end - w - 16., y - 38., BODY, 15., Align::Right, tint(PAPER, 0.9), &tag);
            y += 8.;
            if let Some(i) = choices(ui, rect(r.x, y, r.w, 36.), &["Official", "Unofficial", "Favorites"], j.tab as usize).filter(|_| !busy) {
                if j.tab != PAGES[i] {
                    j.turn_to(PAGES[i]);
                }
            }
            y += 46.;
            let q = rect(r.x, y, r.w, rows * 58. - 8.);
            if q.has(ui.mouse.pos) && ui.mouse.wheel != 0. {
                let most = l.len().saturating_sub(ROWS);
                j.scroll = if ui.mouse.wheel > 0. { j.scroll.saturating_sub(1) } else { (j.scroll + 1).min(most) };
            }
            if l.is_empty() {
                let t = match j.silent {
                    _ if j.tab == Tab::Favorites => "No favorites yet. Press the star beside a server.".into(),
                    _ if j.tab == Tab::Unofficial => "Servers that others run. Add one by its address.".into(),
                    _ if !j.told => "Asking GLic which servers there are…".into(),
                    None => "GLic sees no official servers just now.".into(),
                    Some(0) => "GLic did not answer.".into(),
                    Some(404) => "GLic does not know this game.".into(),
                    Some(c) => format!("GLic has a problem ({c})."),
                };
                ui.fill(q, tint(0x232247, 0.8));
                ui.text(q.x + q.w * 0.5, q.y + q.h * 0.5 + 5., BODY, 15., Align::Mid, tint(PAPER, 0.8), &t);
            }
            let (mut picked, mut starred) = (None, None);
            for (n, s) in l.into_iter().skip(j.scroll).take(ROWS).enumerate() {
                let q = rect(q.x, q.y + n as f32 * 58., q.w, 50.);
                let (on, over) = (j.chosen.as_deref() == Some(key(&s)), ui.over(q));
                ui.sideways(q, tint(if on { 0x3d3b78 } else if over { 0x302f5e } else { 0x232247 }, 0.95), tint(if on { 0x2a2856 } else { 0x1b1a38 }, 0.95));
                if on {
                    ui.frame(q, 0., 2., tint(GOLD, 0.95));
                    lobby::gem(ui, q.x + 22., q.y + 25., 9., 1.);
                }
                ui.text(q.x + 42., q.y + 32., HEAD_F, 19., Align::Left, tint(PAPER, 1.0), &s.name);
                // the address is what it is called when nothing else is known of it
                if s.host != s.name {
                    ui.text(q.x + q.w - 44., q.y + 31., BODY, 13., Align::Right, tint(PAPER, 0.65), &s.host);
                }
                let lit = star(ui, q.x + q.w - 24., q.y + 25., j.has_star(key(&s)));
                if busy {
                    continue;
                }
                if lit {
                    starred = Some(s);
                } else if ui.pressed(q) {
                    picked = Some(key(&s).to_string());
                }
            }
            if picked.is_some() {
                j.choose(picked);
            }
            if let Some(s) = starred {
                j.turn_star(s);
                j.remember();
            }
            y += rows * 58. + 4.;
            if j.tab == Tab::Unofficial {
                if lobby::link(ui, r.x + ui.width(BOLD, 14., "Add Server"), y + 14., "Add Server", GOLD) && !busy {
                    (j.adding, j.locked, j.field) = (!j.adding, false, ADDRESS);
                    j.note.clear();
                }
                let own = j.one().filter(|s| s.id.is_empty() && !j.adding).map(|s| key(s).to_string());
                if let Some(k) = own.filter(|_| lobby::link(ui, r.x + r.w, y + 14., "Remove", PAPER) && !busy) {
                    j.forget(&k);
                    j.remember();
                }
                y += 38.;
            }
        }
        for i in j.shown() {
            let (name, hint) = FIELDS[*i];
            label(ui, r.x, y + 16., name, GOLD);
            let t = if matches!(*i, PASS | DOOR) { "•".repeat(j.lines[*i].chars().count()) } else { j.lines[*i].clone() };
            let hint = if *i == PASS && j.step == Step::New { "at least 8 letters" } else { hint };
            if line(ui, rect(r.x, y + 24., r.w, 40.), &t, hint, j.field == *i && !busy, blink) && !busy {
                j.field = *i;
            }
            y += 76.;
        }
        let says = match (busy, there) { (true, _) => "Asking GLic…", _ if !j.note.is_empty() => &j.note, (_, true) if j.silent.is_some() && !j.list.is_empty() => "GLic did not answer just now. These are the servers it knew of.", (_, true) => "Your heroes are kept on the server.", _ => LATER };
        let bad = !busy && !j.note.is_empty();
        for (i, l) in ui.wrap(BOLD, 14., r.w, says).iter().take(5).enumerate() {
            ui.text(r.x, y + 20. + i as f32 * 19., BOLD, 14., Align::Left, tint(if bad { BAD } else { PAPER }, if bad { 1.0 } else { 0.8 }), l);
        }
        let foot = r.y + r.h - 50.;
        let button = |ui: &mut Ui, x: f32, w: f32, t: &str, main: bool| press(ui, rect(r.x + x, foot, w, 50.), t, main);
        if button(ui, 0., 130., if busy { "Cancel" } else { "Back" }, false) || input.hit.contains(&key::ESC) {
            if !busy {
                if there && j.adding {
                    j.choose(j.chosen.clone());
                    return Some(j);
                }
                return None;
            }
            // whatever comes of it now, nobody waits for it
            j.wait = None;
            return Some(j);
        }
        let other = match j.step { Step::Login => "New account", Step::New => "I have one", Step::Servers => "" };
        let swap = !busy && !other.is_empty() && button(ui, 142., 166., other, false);
        let go = !busy && (button(ui, r.w - 184., 184., match j.step { Step::Login => "Log in", Step::New => "Make account", Step::Servers if j.adding => "Add", Step::Servers => "Join" }, true) | input.hit.contains(&key::ENTER));
        if busy {
            return Some(j);
        }
        if out {
            self.log_out();
            return Some(Join { step: Step::Login, field: PASS, note: String::new(), ..j });
        }
        if swap {
            j.step = if j.step == Step::Login { Step::New } else { Step::Login };
            j.note.clear();
            j.field = if j.lines[MAIL].is_empty() { MAIL } else { j.shown()[1] };
            return Some(j);
        }
        if go {
            j.go(&self.purse);
            return Some(j);
        }
        let l = j.shown();
        if l.is_empty() {
            return Some(j);
        }
        let n = l.iter().position(|i| *i == j.field).unwrap_or(0);
        if input.hit.contains(&key::TAB) || input.hit.contains(&key::DOWN) {
            j.field = l[(n + 1) % l.len()];
        }
        if input.hit.contains(&key::UP) {
            j.field = l[(n + l.len() - 1) % l.len()];
        }
        if input.hit.contains(&key::BACKSPACE) {
            j.lines[j.field].pop();
        }
        let most = if j.field == TAG { wire::NAME } else { 100 };
        for c in input.text.chars().filter(|c| !c.is_control() && (!matches!(j.field, MAIL | ADDRESS) || !c.is_whitespace())) {
            if j.lines[j.field].chars().count() < most {
                j.lines[j.field].push(c);
            }
        }
        Some(j)
    }

    /// One is gone from here at once, whenever GLic hears of it.
    pub(super) fn log_out(&mut self) {
        let p = self.purse.clone();
        std::thread::spawn(move || p.logout());
        self.lobby.note.clear();
    }
    /// The page one sees on the way to a server. Gives whether one has thought better of it.
    fn travel(&mut self, j: &Join, input: &Input, dt: f32) -> bool {
        let way = *j.way.lock().unwrap();
        let (note, done) = match (way, &j.done) {
            (_, Some(Did::There(_))) => ("The gates are open", 1.),
            (Way::Who, _) => ("Showing GLic who you are", 0.1),
            (Way::Knock, _) => ("Knocking on the gates", 0.3),
            (Way::Ticket, _) => ("Fetching a ticket from GLic", 0.5),
            (Way::Door, _) => ("The guards look at your ticket", 0.7),
            (Way::Heroes, _) => ("Calling for your heroes", 0.9),
        };
        self.wait(&cover::Wait { to: "Joining server".into(), head: j.to.clone(), note: note.into(), face: None, done }, dt);
        let ui = &mut self.ui;
        press(ui, rect(ui.w * (1. - LEFT) - 140., ui.h - 190., 140., 46.), "Cancel", false) || input.hit.contains(&key::ESC)
    }

    // ---------- on a server ----------
    /// The page one sees from the moment one has chosen a hero until the server has let them into the world. Gives
    /// whether one is on the way there.
    pub(super) fn crossing(&mut self, dt: f32) -> bool {
        let Some(h) = &self.host else { return false };
        let (slot, look, head, note, done) = match (&h.mirror, &h.going) {
            (Some(m), _) => {
                let s = m.done(0);
                (u32::MAX, lobby::attired(&s), s.name, "Telling the server about your new hero", 0.2)
            }
            (_, Some((slot, a))) => {
                let Some(s) = self.lobby.heroes.iter().find(|s| s.slot == *slot) else { return false };
                let (note, done) = if a.numbers.is_empty() { ("Asking to be let in", 0.4) } else { ("Hearing what has happened in the world", 0.6) };
                (*slot, lobby::attired(s), s.name.clone(), note, done)
            }
            _ => return false,
        };
        let to = h.w.server.clone();
        let m = cover::Wait { to, head, note: note.into(), face: Some(self.portrait(slot, &look)), done };
        self.wait(&m, dt);
        true
    }
    /// One comes to a server from outside. The presets that are kept there and those on this computer are put together, so
    /// that both places have all of them.
    fn come_in(&mut self, link: Link, mut w: Welcome) {
        let theirs = std::mem::take(&mut w.presets);
        let file = Shelf::file(&data_dir(), &self.purse.account().unwrap_or_else(|| w.tag.clone()));
        let mut shelf = Shelf::open(&file);
        let (here, there) = (shelf.list().len(), theirs.iter().filter(|p| !p.look.is_empty()).count());
        let before = shelf.clone();
        let news = shelf.meet(theirs);
        put("presets", &format!("{here} on this computer and {there} on {}. Together they are {}", w.server, shelf.list().len()));
        self.arrive_at(link, w);
        news.into_iter().for_each(|preset| self.tell_host(Say::Preset { preset }));
        let changed = shelf != before;
        (self.shelf, self.shelf_file) = (shelf, Some(file));
        if changed {
            self.write_presets();
        }
    }
    fn write_presets(&mut self) {
        let Some(Err(e)) = self.shelf_file.as_ref().map(|f| self.shelf.write(f)) else { return };
        put("presets", &format!("could not be written on this computer: {e}"));
    }
    /// Presets have been kept or thrown away: both this computer and the server get to know.
    pub(super) fn shelve(&mut self, l: Vec<Preset>) {
        if l.is_empty() {
            return;
        }
        l.into_iter().for_each(|preset| self.tell_host(Say::Preset { preset }));
        self.write_presets();
    }
    /// Keeps a hero one has as a preset.
    pub(super) fn keep_look(&mut self, slot: u32) {
        let Some(s) = self.lobby.heroes.iter().find(|s| s.slot == slot) else { return };
        // there may be somebody else by that name, and they are not to be written over from here
        let name = self.shelf.spare(&s.name);
        let p = self.shelf.keep(&name, s.cls(), &look_text(&s.look));
        self.shelve(p.into_iter().collect());
    }
    /// One is let in: from now on the heroes on the page are those that are kept there.
    pub(super) fn arrive_at(&mut self, link: Link, w: Welcome) {
        self.stage.forget(&mut self.ui, "card.");
        self.lobby = Lobby::of(w.heroes.iter().map(|(i, t)| kept(*i, t)).collect(), w.server.clone());
        put("server", &format!("let in to {} as {} with {} heroes. Fighting in towns: {}, in the wild: {}. GLic's word for it: {}", w.server, w.tag, w.heroes.len(), w.pvp, w.wild, w.vouched));
        if !w.vouched {
            self.lobby.note = "This server has not shown that GLic knows it. Only play here if you trust whoever runs it.".into();
        }
        self.host = Some(Host { link: Some(link), w, going: None, mirror: None });
    }
    /// Back to the first page.
    pub(super) fn go_home(&mut self, why: String) {
        self.host = None;
        self.entering = None;
        self.online = None;
        self.stage.forget(&mut self.ui, "card.");
        self.lobby = Lobby::default();
        if !why.is_empty() {
            put("server", &format!("back on the front page: {why}"));
        }
        self.lobby.note = why;
    }
    fn tell_host(&mut self, m: Say) {
        if let Some(l) = self.host.as_ref().and_then(|h| h.link.as_ref()) {
            l.say(m);
        }
    }
    /// A new hero has stepped out of the mirror. As soon as the server knows them, they go into the world.
    pub(super) fn make_there(&mut self, m: Box<lobby::Maker>) {
        self.lobby.note = "Your hero is on the way to the server…".into();
        self.tell_host(Say::Make { text: m.done(0).text() });
        if let Some(h) = &mut self.host {
            h.mirror = Some(m);
        }
    }
    pub(super) fn drop_there(&mut self, slot: u32) {
        self.tell_host(Say::Drop { slot: slot as u8 });
    }
    /// Asks to be let into the world as somebody.
    pub(super) fn enter_there(&mut self, slot: u32) {
        let Some(card) = self.lobby.heroes.iter().find(|s| s.slot == slot).map(calling) else { return };
        self.lobby.note = "Entering…".into();
        self.tell_host(Say::Enter { slot: slot as u8, card });
        if let Some(h) = &mut self.host {
            h.going = Some((slot, Arrival::default()));
        }
    }
    /// Listens to the server while one stands among one's heroes.
    pub(super) fn attend(&mut self) {
        loop {
            let Some(h) = &mut self.host else { return };
            let Some(l) = &mut h.link else { return };
            let Some(m) = l.hear() else {
                if let Some(why) = l.over.clone() {
                    self.go_home(why);
                }
                return;
            };
            match m {
                Hear::Hero { slot, text } => {
                    let s = kept(slot, &text);
                    let new = h.mirror.take_if(|m| m.name.trim() == s.name).is_some();
                    self.lobby.note.clear();
                    self.lobby.put(s);
                    self.stage.forget(&mut self.ui, "card.");
                    if new {
                        self.enter_there(slot as u32);
                    }
                }
                Hear::Gone { slot } => {
                    self.lobby.gone(slot as u32);
                    self.stage.forget(&mut self.ui, "card.");
                }
                Hear::Sorry { why } => {
                    h.going = None;
                    // somebody may have the name already. Everything else about the hero can stay as it is
                    if let Some(mut m) = h.mirror.take() {
                        m.object(why);
                        self.lobby.maker = Some(m);
                        self.lobby.note.clear();
                    } else {
                        self.lobby.note = why;
                    }
                }
                m => {
                    let Some((slot, a)) = &mut h.going else { continue };
                    if !a.hears(m) {
                        continue;
                    }
                    let slot = *slot;
                    let Some((_, a)) = h.going.take() else { return };
                    let Some(s) = self.lobby.heroes.iter().find(|s| s.slot == slot) else { return };
                    let s = Save { slot, ..a.hero(&s.text()) };
                    let link = h.link.take().unwrap();
                    self.online = Some(Online::new(link, &h.w, &a));
                    self.lobby.note.clear();
                    self.entering = Some((s, 0));
                    // what is said from now on is for the game
                    return;
                }
            }
        }
    }
    /// The game is over for now: the hero is sent home, and one waits until the server says that it has them.
    pub(super) fn see_off(&mut self, p: &mut Play) {
        if p.net.as_ref().is_none_or(|n| n.link.over.is_some()) {
            return;
        }
        p.part_ways();
        let mut link = p.net.take().unwrap().link;
        let mut back = None;
        while back.is_none() {
            let Some(m) = link.wait(Duration::from_secs(4), |m| matches!(m, Hear::Hero { .. } | Hear::Gone { .. })) else { break };
            back = Some(m);
        }
        let ok = link.wait(Duration::from_secs(4), |m| matches!(m, Hear::Saved { .. })) == Some(Hear::Saved { ok: true });
        if !ok {
            self.farewell = link.over.clone().unwrap_or("The server has not said that your hero is safe.".into());
        }
        let Some(h) = self.host.as_mut().filter(|_| link.over.is_none()) else { return };
        match back {
            Some(Hear::Hero { slot, text }) => {
                h.w.heroes.retain(|q| q.0 != slot);
                h.w.heroes.insert(0, (slot, text));
            }
            Some(Hear::Gone { slot }) => h.w.heroes.retain(|q| q.0 != slot),
            _ => {}
        }
        h.link = Some(link);
    }
    /// Where one comes out of the game: among one's heroes on the server, at the list of servers if one wanted to leave
    /// this one, or on the first page if there is no server any more or something is wrong.
    pub(super) fn come_back(&mut self) {
        let why = std::mem::take(&mut self.farewell);
        let leaving = std::mem::take(&mut self.leaving);
        match self.host.take() {
            Some(Host { link: Some(link), w, .. }) if !leaving => {
                self.arrive_at(link, w);
                self.lobby.note = why;
            }
            _ => {
                self.go_home(why);
                if leaving && self.lobby.note.is_empty() {
                    self.join = Some(Join::new(&self.purse));
                }
            }
        }
    }
    /// Logs in, makes a hero if there is none by that name, and enters, all at once. For testing.
    pub(super) fn straight_in(&mut self, to: &str, account: &str, cls: &str, people: &str, name: &str, door: &str) {
        let (mail, word) = (format!("{account}@example.org"), format!("{account}-test"));
        if self.purse.tag().as_deref() != Some(account) && self.purse.login(&mail, &word).is_err() {
            assert!(self.purse.register(&mail, account, &word).unwrap(), "the account has to be confirmed");
        }
        let (mut link, mut w) = self.purse.enter(to, door, &|_| {}).unwrap_or_else(|e| panic!("not let in: {e:?}"));
        let named = |w: &Welcome| w.heroes.iter().find(|h| kept(h.0, &h.1).name == name).map(|h| h.0);
        if named(&w).is_none() {
            let mut s = Save::fresh(name, cls, people);
            s.look = lobby::model_of(kinds::class(cls).id);
            link.say(Say::Make { text: s.text() });
            match link.wait(Duration::from_secs(5), |m| matches!(m, Hear::Hero { .. } | Hear::Sorry { .. })) {
                Some(Hear::Hero { slot, text }) => w.heroes.push((slot, text)),
                m => panic!("no hero: {m:?}"),
            }
        }
        let slot = named(&w).unwrap() as u32;
        self.come_in(link, w);
        self.enter_there(slot);
        let t = std::time::Instant::now();
        while self.entering.is_none() {
            self.attend();
            assert!(self.host.is_some() && t.elapsed().as_secs() < 10, "nobody is let in: {}", self.lobby.note);
            std::thread::sleep(Duration::from_millis(5));
        }
        self.build();
        let (s, _) = self.entering.take().unwrap();
        self.begin(s);
        // no time to read what the crystal says
        self.play.as_mut().unwrap().open = Page::None;
    }
    pub(super) fn roll_call(&self) -> String {
        let l: Vec<String> = self.lobby.heroes.iter().map(|s| format!("{} {} level {} gold {}", s.slot, s.name, s.level(), s.u("gold"))).collect();
        let presets: Vec<&str> = self.shelf.list().iter().map(|p| p.name.as_str()).collect();
        format!("{}: {l:?} {:?}, presets {presets:?}", self.host.as_ref().map_or("at home", |h| &h.w.server), self.lobby.note)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn nobody(last: &str, kept: Vec<Kept>) -> Join {
        let p = Arc::new(Purse::open(std::env::temp_dir().join("eldoria-nobody/login.txt"), "http://127.0.0.1:9".into()));
        let mut j = Join { step: Step::Servers, field: DOOR, lines: Default::default(), last: last.into(), kept, tab: Tab::Official, chosen: None, ..Join::new(&p) };
        j.begin();
        j
    }
    fn one(i: &str) -> Official {
        Official { id: i.to_string(), name: i.to_uppercase(), host: format!("{i}.example.se:4747") }
    }
    fn k(t: &str) -> Option<String> {
        Some(t.to_string())
    }
    /// The list is asked for again while one looks at it, and that takes nothing from whoever looks.
    #[test]
    fn a_new_list_leaves_the_choice_alone() {
        let l = |l: &[&str]| Ok(l.iter().map(|i| one(i)).collect::<Vec<_>>());
        let mut j = nobody("b", vec![]);
        // a server that comes later is found, and the one from the last time is chosen
        j.found(l(&[]));
        assert!(j.told && j.silent.is_none() && j.chosen.is_none());
        j.found(l(&["a", "b"]));
        assert_eq!(j.chosen, k("b"));
        // no answer empties nothing
        j.found(Err(404));
        assert_eq!((j.silent, j.list.len(), j.chosen.clone()), (Some(404), 2, k("b")));
        j.choose(k("a"));
        j.found(l(&["c", "b", "a"]));
        assert_eq!(j.chosen, k("a"));
        // nothing is asked for but which one
        assert!(j.shown().is_empty() && j.missing().is_empty());
        // and nobody is sent to another server than they chose
        j.found(l(&["b"]));
        assert!(j.chosen.is_none() && !j.missing().is_empty());
    }
    #[test]
    fn a_server_is_added_by_its_address_and_asked_for_no_more_than_it_wants() {
        let mut j = nobody("", vec![]);
        (j.tab, j.adding) = (Tab::Unofficial, true);
        assert!(j.shown() == [ADDRESS] && !j.missing().is_empty());
        for _ in 0..2 {
            j.lines[ADDRESS] = " my.house ".into();
            j.add();
        }
        assert!(j.rows().len() == 1 && j.chosen == k("my.house") && !j.adding && j.shown().is_empty() && j.missing().is_empty());
        // what was the password of one server is not said to another
        j.locked = true;
        j.lines[DOOR] = "hers".into();
        assert_eq!(j.shown(), [DOOR]);
        j.list = vec![one("a")];
        j.choose(k("a"));
        assert!(j.shown().is_empty() && j.lines[DOOR].is_empty());
        // where one was the last time is where one is again, whatever GLic has to say
        let mut j = nobody("my.house", j.kept);
        assert!(j.tab == Tab::Unofficial && j.chosen == k("my.house"));
        j.found(Ok(vec![one("a")]));
        assert_eq!(j.chosen, k("my.house"));
        // nobody joins a server that is on another page
        j.turn_to(Tab::Favorites);
        assert!(j.chosen.is_none() && !j.missing().is_empty());
        j.found(Ok(vec![one("a")]));
        assert!(j.chosen.is_none());
        j.turn_to(Tab::Official);
        assert_eq!(j.chosen, k("a"));
        j.turn_to(Tab::Unofficial);
        assert_eq!(j.chosen, k("my.house"));
        j.forget("my.house");
        assert!(j.rows().is_empty() && j.chosen.is_none());
    }
    /// A favourite is there whatever GLic says, and is known by the same thing as before.
    #[test]
    fn a_star_stays_on_its_server() {
        let mut j = nobody("a", vec![Kept::own("my.house")]);
        j.found(Ok(vec![one("a"), one("b")]));
        j.turn_star(one("a"));
        j.turn_star(Kept::own("my.house").s);
        let kept: Vec<Kept> = j.kept.iter().map(|k| Kept::read(&k.written()).unwrap()).collect();
        assert_eq!(kept, j.kept);
        for bad in ["", "somebody@example.org", "star\ta\t\tb"] {
            assert!(Kept::read(bad).is_none());
        }
        let mut j = nobody("a", kept);
        assert_eq!((j.tab, j.rows().len(), j.chosen.clone()), (Tab::Favorites, 2, k("a")));
        // it is not in GLic's list just now, and then it is, somewhere else
        j.found(Ok(vec![]));
        assert_eq!(j.one().map(|s| s.host.as_str()), Some("a.example.se:4747"));
        j.found(Ok(vec![Official { host: "new.example.se:4747".into(), ..one("a") }]));
        assert_eq!(j.one().map(|s| s.host.as_str()), Some("new.example.se:4747"));
        // without its star an official one is only GLic's to remember, and one that was added stays where it was added
        j.turn_star(one("a"));
        j.turn_star(Kept::own("my.house").s);
        assert!(j.rows().is_empty() && j.kept == [Kept::own("my.house")]);
    }
}
