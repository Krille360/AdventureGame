//! From the title page to a server and back: the page where one logs in, and the heroes one keeps there.
use super::*;
use crate::play::online::{card as calling, Arrival, Online};
use lobby::{INK, PAPER2, RED};
use settings::{button, label, panel};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::Duration;
use wire::link::{Link, Pass, Welcome};
use wire::{Hear, Say};

const FIELDS: [(&str, &str); 4] = [("Server", "address, or address:port"), ("Account", "a name of your own on that server"), ("Password", "for your account"), ("Server password", "only if the server asks for one")];

pub(super) struct Join {
    /// What is written on each line. See `FIELDS`.
    lines: [String; 4],
    field: usize,
    note: String,
    wait: Option<Receiver<Result<(Link, Welcome), String>>>,
}
/// A server one is logged in on. While one plays, the line to it is with the game.
pub(super) struct Host {
    link: Option<Link>,
    w: Welcome,
    /// Who is on their way into the world, and what has been told about it so far.
    going: Option<(u32, Arrival)>,
}
fn file() -> std::path::PathBuf {
    data_dir().join("server.txt")
}
/// A hero as they are kept on a server.
fn kept(slot: u8, text: &str) -> Save {
    Save { slot: slot as u32, ..Save::parse(text) }
}
impl Join {
    pub(super) fn new() -> Join {
        // the address and the name are remembered, passwords are not
        let t = std::fs::read_to_string(file()).unwrap_or_default();
        let mut l = t.lines().map(|t| wire::clean(t, 100));
        let lines = [l.next().unwrap_or_default(), l.next().unwrap_or_default(), String::new(), String::new()];
        let field = lines.iter().position(|l| l.is_empty()).unwrap_or(0);
        Join { lines, field, note: String::new(), wait: None }
    }
}
impl App {
    /// Draws the page where one logs in, and answers. Gives nothing when one goes back or is let in.
    pub(super) fn join(&mut self, mut j: Join, input: &Input) -> Option<Join> {
        if let Some(w) = &j.wait {
            match w.try_recv() {
                Ok(Ok((link, w))) => {
                    let _ = std::fs::create_dir_all(data_dir());
                    let _ = std::fs::write(file(), format!("{}\n{}\n", j.lines[0], j.lines[1]));
                    self.arrive_at(link, w);
                    return None;
                }
                Ok(Err(e)) => (j.note, j.wait) = (e, None),
                Err(TryRecvError::Disconnected) => (j.note, j.wait) = ("Something went wrong on the way.".into(), None),
                Err(TryRecvError::Empty) => {}
            }
        }
        let busy = j.wait.is_some();
        let ui = &mut self.ui;
        let r = panel(ui, 540., 560., "Play Online");
        let blink = (self.time * 2.0).fract() < 0.5;
        for (i, (name, hint)) in FIELDS.into_iter().enumerate() {
            let y = r.y + 66. + i as f32 * 70.;
            label(ui, r.x, y + 16., name, RED);
            let q = rect(r.x, y + 24., r.w, 36.);
            let on = j.field == i && !busy;
            ui.fill(q, tint(if on { 0x4f86b8 } else { INK }, 1.0));
            ui.fill(q.inset(2.), tint(PAPER2, 1.0));
            let t = if i < 2 { j.lines[i].clone() } else { "•".repeat(j.lines[i].chars().count()) };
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
            if ui.pressed(q) && !busy {
                j.field = i;
            }
        }
        let says = if busy { "Knocking…" } else if j.note.is_empty() { "Your heroes are kept on the server. The first time, choose New account." } else { &j.note };
        for (i, l) in ui.wrap(BOLD, 14., r.w, says).iter().take(5).enumerate() {
            ui.text(r.x, r.y + 370. + i as f32 * 19., BOLD, 14., Align::Left, tint(if busy || j.note.is_empty() { INK } else { RED }, 1.0), l);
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
        let fresh = !busy && button(ui, at(1.), "New account", false, false);
        let go = !busy && (button(ui, at(2.), "Log in", false, true) | input.hit.contains(&key::ENTER));
        if busy {
            return Some(j);
        }
        if input.hit.contains(&key::TAB) || input.hit.contains(&key::DOWN) {
            j.field = (j.field + 1) % FIELDS.len();
        }
        if input.hit.contains(&key::UP) {
            j.field = (j.field + FIELDS.len() - 1) % FIELDS.len();
        }
        let line = &mut j.lines[j.field];
        if input.hit.contains(&key::BACKSPACE) {
            line.pop();
        }
        let most = if j.field == 1 { wire::NAME } else { 100 };
        for c in input.text.chars().filter(|c| !c.is_control() && (j.field != 0 || !c.is_whitespace())) {
            if line.chars().count() < most {
                line.push(c);
            }
        }
        if go || fresh {
            let [to, account, password, door] = j.lines.clone();
            j.note = if to.is_empty() { "Write the address of a server first." } else if wire::link::plain(&account).chars().count() < 2 { "An account needs a name of at least two letters." } else if password.is_empty() { "Your account needs a password." } else { "" }.into();
            if j.note.is_empty() {
                let (a, b) = channel();
                std::thread::spawn(move || {
                    let _ = a.send(Link::open(&to, &Pass { account, password, door, fresh }));
                });
                j.wait = Some(b);
            }
        }
        Some(j)
    }

    // ---------- on a server ----------
    /// One is let in: from now on the heroes on the page are those that are kept there.
    pub(super) fn arrive_at(&mut self, link: Link, w: Welcome) {
        self.stage.forget(&mut self.ui, "card.");
        self.lobby = Lobby::of(w.heroes.iter().map(|(i, t)| kept(*i, t)).collect(), Some(w.server.clone()));
        self.host = Some(Host { link: Some(link), w, going: None });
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
    pub(super) fn make_there(&mut self, s: &Save) {
        self.lobby.note = "Your hero is on the way to the server…".into();
        self.tell_host(Say::Make { text: s.text() });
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
                    self.lobby.note.clear();
                    self.lobby.heroes.retain(|q| q.slot != s.slot);
                    self.lobby.heroes.insert(0, s);
                    self.stage.forget(&mut self.ui, "card.");
                }
                Hear::Gone { slot } => {
                    self.lobby.heroes.retain(|s| s.slot != slot as u32);
                    self.stage.forget(&mut self.ui, "card.");
                }
                Hear::Sorry { why } => {
                    self.lobby.note = why;
                    h.going = None;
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
        let pass = |fresh| Pass { account: account.into(), password: format!("{account}-test"), door: door.into(), fresh };
        let (mut link, mut w) = Link::open(to, &pass(false)).or_else(|_| Link::open(to, &pass(true))).unwrap();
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
