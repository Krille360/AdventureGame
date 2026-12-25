//! From the title page to a server and back: the pages where one logs in and chooses a server, and the heroes one keeps
//! there.
use super::*;
use crate::play::online::{card as calling, Arrival, Online};
use lobby::{INK, PAPER2, RED};
use settings::{button, label, panel};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::Duration;
use wire::glic::{self, Official};
use wire::link::{Link, No, Welcome};
use wire::purse::Purse;
use wire::{Hear, Say};

/// What one can write, with what is asked for and a hint.
const FIELDS: [(&str, &str); 5] = [("E-mail", "the one your GLic account has"), ("Gamertag", "what others see"), ("Password", ""), ("Address", "address, or address:port"), ("Server password", "only if the server asks for one")];
const MAIL: usize = 0;
const TAG: usize = 1;
const PASS: usize = 2;
const ADDRESS: usize = 3;
const DOOR: usize = 4;
/// Servers that are shown at once.
const ROWS: usize = 4;
const LATER: &str = "The same account as in the launcher. This computer remembers you until you log out.";

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Login,
    /// Somebody who has no account yet.
    New,
    Servers,
}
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
    /// The servers GLic knows of, when they have come, and which of them is chosen. None is for an address of one's own.
    list: Vec<Official>,
    find: Option<Receiver<Vec<Official>>>,
    chosen: Option<usize>,
    scroll: usize,
    /// Where one was the last time.
    last: String,
    note: String,
    wait: Option<Receiver<Did>>,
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
/// Who is logged in on this computer.
pub(super) fn purse() -> Arc<Purse> {
    Arc::new(Purse::open(data_dir().join("login.txt"), glic::home()))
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
    ui.fill(q, tint(if on { 0x4f86b8 } else { INK }, 1.0));
    ui.fill(q.inset(2.), tint(PAPER2, 1.0));
    if t.is_empty() && !on {
        ui.text(q.x + 12., q.y + 24., BODY, 15., Align::Left, tint(INK, 0.45), hint);
    }
    let mut from = 0;
    while ui.width(BODY, 16., &t[from..]) > q.w - 30. {
        from += t[from..].chars().next().map_or(1, char::len_utf8);
    }
    let w = ui.text(q.x + 12., q.y + 24., BODY, 16., Align::Left, tint(INK, 1.0), &t[from..]);
    if on && blink {
        ui.fill(rect(q.x + 13. + w, q.y + 8., 1.5, 20.), tint(INK, 1.0));
    }
    ui.pressed(q)
}
impl Join {
    pub(super) fn new(purse: &Arc<Purse>) -> Join {
        // the e-mail address and the server are remembered, passwords are not
        let t = std::fs::read_to_string(file()).unwrap_or_default();
        let mut l = t.lines().map(|t| wire::clean(t, 100));
        let (mail, last, address) = (l.next().unwrap_or_default(), l.next().unwrap_or_default(), l.next().unwrap_or_default());
        let mut j = Join { step: Step::Login, field: if mail.is_empty() { MAIL } else { PASS }, lines: [mail, String::new(), String::new(), address, String::new()], list: Vec::new(), find: None, chosen: None, scroll: 0, last, note: String::new(), wait: None };
        if purse.tag().is_some() {
            j.servers(purse);
            // what shows who one is gets old, and a new one is ready when one has chosen where to go
            let p = purse.clone();
            std::thread::spawn(move || p.access(false));
        }
        j
    }
    fn remember(&self) {
        let _ = std::fs::create_dir_all(data_dir());
        let _ = std::fs::write(file(), format!("{}\n{}\n{}\n", self.lines[MAIL], self.last, self.lines[ADDRESS]));
    }
    fn servers(&mut self, purse: &Arc<Purse>) {
        (self.step, self.field, self.chosen) = (Step::Servers, ADDRESS, None);
        let home = purse.home().to_string();
        self.find = away(move || glic::servers(&home, glic::PRODUCT).unwrap_or_default());
    }
    /// The lines on this page, from the top.
    fn shown(&self) -> &'static [usize] {
        match self.step {
            Step::Login => &[MAIL, PASS],
            Step::New => &[MAIL, TAG, PASS],
            Step::Servers => &[ADDRESS, DOOR],
        }
    }
    /// The servers have been told of: the one from the last time is chosen, or the first.
    fn found(&mut self, l: Vec<Official>) {
        self.find = None;
        self.list = l;
        let is = |id: &str| self.list.iter().position(|s| s.id == id);
        let own = !self.lines[ADDRESS].is_empty() && self.last == self.lines[ADDRESS];
        self.chosen = is(&self.last).or_else(|| if own { None } else { is(&glic::favourite().unwrap_or_default()).or((!self.list.is_empty()).then_some(0)) });
        self.scroll = self.chosen.unwrap_or(0).saturating_sub(ROWS - 1);
    }
    /// What is missing before one can go on, if anything is.
    fn missing(&self) -> &'static str {
        let l = |i: usize| self.lines[i].trim();
        match self.step {
            Step::Servers if self.chosen.is_none() && l(ADDRESS).is_empty() => "Choose a server, or write the address of one.",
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
        let (p, l) = (purse.clone(), self.lines.clone().map(|l| l.trim().to_string()));
        // spaces belong to a password
        let word = self.lines[PASS].clone();
        self.wait = match self.step {
            Step::Login => away(move || p.login(&l[MAIL], &word).map_or_else(|e| Did::No(e.text), |_| Did::In)),
            Step::New => away(move || p.register(&l[MAIL], &l[TAG], &word).map_or_else(|e| Did::No(e.text), |now| if now { Did::In } else { Did::Letter })),
            Step::Servers => {
                let one = self.chosen.and_then(|i| self.list.get(i));
                self.last = one.map_or(l[ADDRESS].clone(), |s| s.id.clone());
                let (to, door) = (one.map_or(l[ADDRESS].clone(), |s| s.host.clone()), self.lines[DOOR].clone());
                away(move || match p.enter(&to, &door) {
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
    pub(super) fn join(&mut self, mut j: Join, input: &Input) -> Option<Join> {
        if let Some(l) = j.find.as_ref().and_then(|f| f.try_recv().ok()) {
            j.found(l);
        }
        match j.wait.as_ref().map(|w| w.try_recv()) {
            None | Some(Err(TryRecvError::Empty)) => {}
            Some(r) => {
                j.wait = None;
                match r.unwrap_or_else(|_| Did::No("Something went wrong on the way.".into())) {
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
                        j.remember();
                        self.arrive_at(t.0, t.1);
                        return None;
                    }
                    Did::No(why) => {
                        // GLic may have had enough of what this computer remembered
                        if j.step == Step::Servers && self.purse.tag().is_none() {
                            (j.step, j.field) = (Step::Login, PASS);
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
        let r = panel(ui, 540., if there { 700. } else { 560. }, match j.step { Step::Login => "Log in", Step::New => "New account", Step::Servers => "Play Online" });
        let mut y = r.y + 66.;
        let mut out = false;
        if there {
            label(ui, r.x, y + 20., &format!("You are {}", self.purse.tag().unwrap_or_default()), INK);
            out = button(ui, rect(r.x + r.w - 110., y, 110., 32.), "Log out", false, false) && !busy;
            y += 46.;
            let q = rect(r.x, y, r.w, ROWS as f32 * 50. - 6.);
            if q.has(ui.mouse.pos) && ui.mouse.wheel != 0. {
                let most = j.list.len().saturating_sub(ROWS);
                j.scroll = if ui.mouse.wheel > 0. { j.scroll.saturating_sub(1) } else { (j.scroll + 1).min(most) };
            }
            if j.list.is_empty() {
                let t = if j.find.is_some() { "Asking GLic which servers there are…" } else { "GLic knows of no servers just now. Write the address of one." };
                ui.fill(q, tint(PAPER2, 1.0));
                ui.text(q.x + q.w * 0.5, q.y + q.h * 0.5 + 5., BODY, 15., Align::Mid, tint(INK, 0.7), t);
            }
            for (i, s) in j.list.iter().enumerate().skip(j.scroll).take(ROWS) {
                let q = rect(q.x, q.y + (i - j.scroll) as f32 * 50., q.w, 44.);
                let on = j.chosen == Some(i);
                let c = if on { lobby::PAPER } else { INK };
                let over = ui.over(q);
                ui.fill(q, tint(if on { INK } else if over { 0xf6e6bd } else { PAPER2 }, 1.0));
                ui.text(q.x + 14., q.y + 28., HEAD_F, 17., Align::Left, tint(c, 1.0), &s.name);
                ui.text(q.x + q.w - 14., q.y + 27., BODY, 13., Align::Right, tint(c, 0.75), &s.host);
                if ui.pressed(q) && !busy {
                    j.chosen = Some(i);
                }
            }
            y += ROWS as f32 * 50. + 4.;
        }
        for i in j.shown() {
            let (name, hint) = FIELDS[*i];
            label(ui, r.x, y + 16., if *i == ADDRESS && !j.list.is_empty() { "Another server" } else { name }, RED);
            let t = if matches!(*i, PASS | DOOR) { "•".repeat(j.lines[*i].chars().count()) } else { j.lines[*i].clone() };
            let hint = if *i == PASS && j.step == Step::New { "at least 8 letters" } else { hint };
            // the line with the address is only lit when it is the one that counts
            let on = j.field == *i && !busy && (*i != ADDRESS || j.chosen.is_none());
            if line(ui, rect(r.x, y + 24., r.w, 36.), &t, hint, on, blink) && !busy {
                j.field = *i;
                if *i == ADDRESS {
                    j.chosen = None;
                }
            }
            y += 70.;
        }
        let says = match (busy, there) { (true, true) => "Knocking…", (true, false) => "Asking GLic…", _ if !j.note.is_empty() => &j.note, (_, true) => "Your heroes are kept on the server.", _ => LATER };
        let bad = !busy && !j.note.is_empty();
        for (i, l) in ui.wrap(BOLD, 14., r.w, says).iter().take(5).enumerate() {
            ui.text(r.x, y + 24. + i as f32 * 19., BOLD, 14., Align::Left, tint(if bad { RED } else { INK }, 1.0), l);
        }
        let third = (r.w - 20.) / 3.;
        let foot = r.y + r.h - 52.;
        let at = |i: f32| rect(r.x + i * (third + 10.), foot, third, 52.);
        if button(ui, at(0.), if busy { "Cancel" } else { "Back" }, false, false) || input.hit.contains(&key::ESC) {
            if !busy {
                return None;
            }
            // whatever comes of it now, nobody waits for it
            j.wait = None;
            return Some(j);
        }
        let other = match j.step { Step::Login => "New account", Step::New => "I have one", Step::Servers => "" };
        let swap = !busy && !other.is_empty() && button(ui, at(1.), other, false, false);
        let go = !busy && (button(ui, at(2.), match j.step { Step::Login => "Log in", Step::New => "Make it", Step::Servers => "Connect" }, false, true) | input.hit.contains(&key::ENTER));
        if busy {
            return Some(j);
        }
        if out {
            let p = self.purse.clone();
            std::thread::spawn(move || p.logout());
            // gone from here at once, whenever GLic hears of it
            return Some(Join { step: Step::Login, field: PASS, note: String::new(), ..j });
        }
        if swap {
            j.step = if j.step == Step::Login { Step::New } else { Step::Login };
            j.note.clear();
            j.field = if j.lines[MAIL].is_empty() { MAIL } else { j.shown()[1] };
            return Some(j);
        }
        let l = j.shown();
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
            // whoever writes an address means it
            if j.field == ADDRESS {
                j.chosen = None;
            }
        }
        if go {
            j.go(&self.purse);
        }
        Some(j)
    }

    // ---------- on a server ----------
    /// One is let in: from now on the heroes on the page are those that are kept there.
    pub(super) fn arrive_at(&mut self, link: Link, w: Welcome) {
        self.stage.forget(&mut self.ui, "card.");
        self.lobby = Lobby::of(w.heroes.iter().map(|(i, t)| kept(*i, t)).collect(), Some(w.server.clone()));
        if !w.vouched {
            self.lobby.note = "This server has not shown that GLic knows it. Only play here if you trust whoever runs it.".into();
        }
        self.host = Some(Host { link: Some(link), w, going: None, mirror: None });
    }
    /// Back to the heroes on this computer.
    pub(super) fn go_home(&mut self, why: String) {
        self.host = None;
        self.entering = None;
        self.online = None;
        self.stage.forget(&mut self.ui, "card.");
        self.lobby = Lobby::new();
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
                    self.lobby.heroes.retain(|q| q.slot != s.slot);
                    self.lobby.heroes.insert(0, s);
                    self.stage.forget(&mut self.ui, "card.");
                    if new {
                        self.enter_there(slot as u32);
                    }
                }
                Hear::Gone { slot } => {
                    self.lobby.heroes.retain(|s| s.slot != slot as u32);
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
    /// Where one comes out of the game: among one's heroes on the server, or on this computer.
    pub(super) fn come_back(&mut self) {
        let why = std::mem::take(&mut self.farewell);
        match self.host.take() {
            Some(Host { link: Some(link), w, .. }) => {
                self.arrive_at(link, w);
                self.lobby.note = why;
            }
            _ => self.go_home(why),
        }
    }
    /// Logs in, makes a hero if there is none by that name, and enters, all at once. For testing.
    pub(super) fn straight_in(&mut self, to: &str, account: &str, cls: &str, people: &str, name: &str, door: &str) {
        let (mail, word) = (format!("{account}@example.org"), format!("{account}-test"));
        if self.purse.tag().as_deref() != Some(account) && self.purse.login(&mail, &word).is_err() {
            assert!(self.purse.register(&mail, account, &word).unwrap(), "the account has to be confirmed");
        }
        let (mut link, mut w) = self.purse.enter(to, door).unwrap_or_else(|e| panic!("not let in: {e:?}"));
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
        self.arrive_at(link, w);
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
        format!("{}: {l:?} {:?}", self.host.as_ref().map_or("at home", |h| &h.w.server), self.lobby.note)
    }
}
