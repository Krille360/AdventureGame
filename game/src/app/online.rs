//! The page where one says which server to go to.
use super::*;
use crate::play::online::{card as calling, Online};
use lobby::{INK, PAPER2, RED};
use settings::{button, label, panel};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use wire::link::{Link, Welcome};

pub(super) struct Join {
    hero: Save,
    to: String,
    password: String,
    /// Which line one writes in: the address or the password.
    field: usize,
    note: String,
    wait: Option<Receiver<Result<(Link, Welcome), String>>>,
}
fn file() -> std::path::PathBuf {
    data_dir().join("server.txt")
}
impl Join {
    pub(super) fn new(hero: Save) -> Join {
        // the address is remembered, the password is not
        let to = std::fs::read_to_string(file()).map_or(String::new(), |t| wire::clean(&t, 100));
        Join { hero, to, password: String::new(), field: 0, note: String::new(), wait: None }
    }
}
impl App {
    /// Draws the page and answers. Gives nothing when one goes back or is let in.
    pub(super) fn join(&mut self, mut j: Join, input: &Input) -> Option<Join> {
        if let Some(w) = &j.wait {
            match w.try_recv() {
                Ok(Ok((link, w))) => {
                    let _ = std::fs::create_dir_all(data_dir());
                    let _ = std::fs::write(file(), &j.to);
                    self.online = Some(Online::new(link, w));
                    self.entering = Some((j.hero, 0));
                    return None;
                }
                Ok(Err(e)) => (j.note, j.wait) = (e, None),
                Err(TryRecvError::Disconnected) => (j.note, j.wait) = ("Something went wrong on the way.".into(), None),
                Err(TryRecvError::Empty) => {}
            }
        }
        let busy = j.wait.is_some();
        let ui = &mut self.ui;
        let r = panel(ui, 520., 430., "Play Online");
        label(ui, r.x, r.y + 84., &format!("{} · level {}", j.hero.name, j.hero.level()), INK);
        let blink = (self.time * 2.0).fract() < 0.5;
        for (i, (name, hint)) in [("Server", "address, or address:port"), ("Password", "only if the server asks for one")].into_iter().enumerate() {
            let y = r.y + 104. + i as f32 * 74.;
            label(ui, r.x, y + 16., name, RED);
            let q = rect(r.x, y + 24., r.w, 38.);
            let on = j.field == i && !busy;
            ui.fill(q, tint(if on { 0x4f86b8 } else { INK }, 1.0));
            ui.fill(q.inset(2.), tint(PAPER2, 1.0));
            let t = if i == 0 { j.to.clone() } else { "•".repeat(j.password.chars().count()) };
            if t.is_empty() && !on {
                ui.text(q.x + 12., q.y + 25., BODY, 15., Align::Left, tint(INK, 0.45), hint);
            }
            let mut from = 0;
            while ui.width(BODY, 16., &t[from..]) > q.w - 30. {
                from += t[from..].chars().next().map_or(1, char::len_utf8);
            }
            let w = ui.text(q.x + 12., q.y + 25., BODY, 16., Align::Left, tint(INK, 1.0), &t[from..]);
            if on && blink {
                ui.fill(rect(q.x + 13. + w, q.y + 9., 1.5, 20.), tint(INK, 1.0));
            }
            if ui.pressed(q) && !busy {
                j.field = i;
            }
        }
        for (i, l) in ui.wrap(BOLD, 14., r.w, if busy { "Knocking…" } else { &j.note }).iter().take(2).enumerate() {
            ui.text(r.x, r.y + 272. + i as f32 * 19., BOLD, 14., Align::Left, tint(if busy { INK } else { RED }, 1.0), l);
        }
        let half = (r.w - 10.) * 0.5;
        let foot = r.y + r.h - 52.;
        let go = !busy && (button(ui, rect(r.x + half + 10., foot, half, 52.), "Connect", false, true) | input.hit.contains(&key::ENTER));
        if button(ui, rect(r.x, foot, half, 52.), if busy { "Cancel" } else { "Back" }, false, false) || input.hit.contains(&key::ESC) {
            if !busy {
                return None;
            }
            // whatever comes of it now, nobody waits for it
            j.wait = None;
            return Some(j);
        }
        if busy {
            return Some(j);
        }
        if input.hit.contains(&key::TAB) {
            j.field = 1 - j.field;
        }
        let line = if j.field == 0 { &mut j.to } else { &mut j.password };
        if input.hit.contains(&key::BACKSPACE) {
            line.pop();
        }
        for c in input.text.chars().filter(|c| !c.is_control() && (j.field == 1 || !c.is_whitespace())) {
            if line.chars().count() < 100 {
                line.push(c);
            }
        }
        if go {
            if j.to.is_empty() {
                j.note = "Write the address of a server first.".into();
                return Some(j);
            }
            let (to, password, who) = (j.to.clone(), j.password.clone(), calling(&j.hero));
            let (a, b) = channel();
            std::thread::spawn(move || {
                let _ = a.send(Link::open(&to, &password, who));
            });
            (j.wait, j.note) = (Some(b), String::new());
        }
        Some(j)
    }
}
