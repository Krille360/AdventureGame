//! Who is here and what they say, and what one can ask of them: to come along, or to fight.

use super::*;
use super::quests::Quest;
use super::sheet::{button, row, Block as Part, Sheet};
use crate::ui::*;
use ink::ui::*;

const INKED: u32 = 0x241d2e;
const PAPER: u32 = 0xefe6d2;
const GOLD: u32 = 0xf3dfa8;

pub(super) struct Line {
    pub(super) who: String,
    pub(super) text: String,
    pub(super) age: f32,
}

impl Online {
    pub(super) fn note(&mut self, who: &str, text: String) {
        self.chat.push(Line { who: who.into(), text, age: 0.0 });
        if self.chat.len() > 60 {
            self.chat.remove(0);
        }
    }
    pub(super) fn called(&self, id: u32) -> String {
        if id == self.me { self.name.clone() } else { self.peers.get(&id).map_or("Somebody".into(), |p| p.card.name.clone()) }
    }
    /// Those one goes with.
    pub fn along(&self) -> impl Iterator<Item = u32> + '_ {
        self.party.iter().copied().filter(|i| *i != self.me)
    }
    /// How it goes for the others in the party: name, level, life and the most there can be. Where they are is not known.
    pub fn fellows(&self) -> impl Iterator<Item = (&str, u16, f32, f32)> + '_ {
        self.along().filter_map(|i| self.peers.get(&i)).filter_map(|p| p.at.as_ref().map(|a| (p.card.name.as_str(), p.card.level, if a.flags & doing::ALIVE == 0 { 0.0 } else { a.life.max(0.0) }, a.max.max(1.0))))
    }
    /// How many share what one learns: oneself, and those one goes with.
    pub fn sharers(&self) -> usize {
        self.party.len().max(1)
    }
}

impl Play {
    /// What others are told of one's own hero, for a test to make somebody else out of.
    #[cfg(test)]
    pub fn card_of_mine(&self) -> wire::Card {
        super::men::card(&self.s)
    }
    #[cfg(test)]
    pub fn pose_of_mine(&self) -> wire::Move {
        self.move_of(0, 0)
    }
    // ---------- parties and duels ----------
    pub(super) fn party_is(&mut self, members: Vec<u32>) {
        let Some(n) = &mut self.net else { return };
        let was = std::mem::replace(&mut n.party, members);
        let (new, gone): (Vec<u32>, Vec<u32>) = (n.along().filter(|i| !was.contains(i)).collect(), was.iter().copied().filter(|i| *i != n.me && !n.party.contains(i)).collect());
        let names = |n: &Online, l: &[u32]| l.iter().map(|i| n.called(*i)).collect::<Vec<_>>().join(" and ");
        let t = if n.party.is_empty() {
            n.offers.clear();
            "You go your separate ways.".into()
        } else if !new.is_empty() {
            format!("{} {} along with you.", names(n, &new), if new.len() > 1 { "come" } else { "comes" })
        } else if !gone.is_empty() {
            format!("{} has left your party.", names(n, &gone))
        } else {
            return;
        };
        n.note("", t.clone());
        self.tell(t);
        self.snd("page", None, 1.0);
    }
    pub(super) fn invited(&mut self, from: u32, duel: bool) {
        let Some(n) = &mut self.net else { return };
        n.asks.retain(|a| (a.0, a.1) != (from, duel));
        n.asks.push((from, duel, 0.0));
        let t = format!("{} {}. Answer with P.", n.called(from), if duel { "challenges you to a duel" } else { "asks you to come along" });
        n.note("", t.clone());
        self.tell(t);
        self.snd("quest", None, 0.6);
    }
    pub(super) fn duel_is(&mut self, with: u32, on: bool, won: bool) {
        let Some(n) = &mut self.net else { return };
        n.duel = on.then_some(with);
        let name = n.called(with);
        let m = n.peers.get(&with).and_then(|p| p.man);
        if on {
            self.snd("horn", None, 0.8);
            self.shout("Duel", format!("You against {name}. Nobody dies of it. Whoever runs has lost."));
            let me = &mut self.men[0];
            me.life = me.max;
            me.immune = 2.0;
            self.men[0].target = m.map_or(Who::None, Who::Man);
        } else {
            self.men[0].target = Who::None;
            self.shots.retain(|s| m.is_none_or(|m| s.src != Who::Man(m)));
            // the server counts those one has won
            if !won {
                self.s.add("duels.l", 1.0);
            }
            self.snd(if won { "quest" } else { "deny" }, None, 1.0);
            if won {
                self.shout("Duel", format!("You have beaten {name}."));
            }
            let me = &mut self.men[0];
            me.life = me.life.max((me.max * 0.5).round());
            (me.burn, me.sick, me.slow) = (0.0, 0.0, 0.0);
            // what still flies through the air belongs to a quarrel that is over
            me.immune = me.immune.max(3.0);
            me.last_foe = Who::None;
            self.store();
        }
    }
    /// One is down, or gives up.
    pub fn yields(&mut self) {
        if self.net.as_ref().is_some_and(|n| n.duel.is_some()) {
            self.outbox.push(Say::Yield {});
        }
    }
    pub(super) fn offered(&mut self, from: u32, q: wire::Quest) {
        let Some(n) = &mut self.net else { return };
        n.offers.retain(|o| o.1.id != q.id);
        n.offers.push((from, q.clone()));
        if n.offers.len() > 5 {
            n.offers.remove(0);
        }
        let name = n.called(from);
        let Some(c) = self.shown_quest(&q).filter(|c| !self.s.on(&format!("job.{}", c.id))) else { return };
        let t = format!("{name} shows you a quest: {}. Look at it with P.", c.title);
        self.tell(t.clone());
        if let Some(n) = &mut self.net {
            n.note("", t);
        }
        self.snd("page", None, 1.0);
    }
    /// A quest somebody has shown, whether or not it still hangs on the board.
    fn shown_quest(&self, q: &wire::Quest) -> Option<Quest> {
        self.find_quest(q.id).or_else(|| self.written(q.id, q.hunt, q.n.clamp(1, 999), q.gold.min(1_000_000)))
    }
    /// Shows a quest to everybody in the party.
    pub fn share_quest(&mut self, c: &Quest) {
        let k = self.note_key(c.id);
        let of = |w: &str| self.s.u(&format!("{k}.{w}"));
        let quest = wire::Quest { id: c.id, hunt: of("h"), n: of("n"), gold: of("g") };
        self.outbox.push(Say::Offer { quest });
        self.tell("Shown to your party.");
    }
    pub fn in_company(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.party.len() > 1)
    }
    fn answer_to(&mut self, from: u32, duel: bool, yes: bool) {
        if let Some(n) = &mut self.net {
            n.asks.retain(|a| (a.0, a.1) != (from, duel));
        }
        self.outbox.push(Say::Answer { to: from, duel, yes });
    }
    fn invite(&mut self, to: u32, duel: bool) {
        let Some(n) = &self.net else { return };
        let name = n.called(to);
        self.outbox.push(Say::Invite { to, duel });
        self.tell(if duel { format!("You have challenged {name}.") } else { format!("You have asked {name} to come along.") });
    }
    /// What the page about one's party says about the other players.
    pub fn players(&self) -> Vec<Part> {
        let Some(n) = &self.net else { return vec![] };
        let mut o = Vec::new();
        let asks: Vec<_> = n.asks.iter().flat_map(|&(from, duel, _)| {
            let t = if duel { "Challenges you to a duel" } else { "Asks you to come along" };
            [row(n.called(from), t, "Yes", move |p| {
                p.answer_to(from, duel, true);
                if duel {
                    p.close();
                }
            }).now(true), row(n.called(from), t, "No", move |p| p.answer_to(from, duel, false))]
        }).collect();
        if !asks.is_empty() {
            o.push(Part::Head("Somebody asks".into()));
            o.push(Part::List(asks));
        }
        let shown: Vec<_> = n.offers.iter().filter_map(|(from, q)| {
            let c = self.shown_quest(q).filter(|c| !self.s.on(&format!("job.{}", c.id)))?;
            let (ok, q) = (self.s.on("adventurer") && self.allowed(c.rank) && self.accepted().len() < 5, q.clone());
            Some(row(c.title.clone(), format!("{} · rank {} · {} gold · shown by {}", c.action, c.rank, c.gold, n.called(*from)), if ok { "Accept" } else { "Not for you yet" }, move |p| {
                if q.id >= 100 && !p.s.on(&format!("bounty.{}.h", q.id)) {
                    p.copy_note(q.id, q.hunt, q.n, q.gold);
                }
                if p.accept(&c) {
                    p.snd("quest", None, 1.0);
                    p.tell("Accepted. You are all after the same thing now.");
                }
            }).off(!ok))
        }).collect();
        if !shown.is_empty() {
            o.push(Part::Head("Quests your party has shown you".into()));
            o.push(Part::List(shown));
        }
        o.push(Part::Head(format!("Players on {}", n.server)));
        let l: Vec<_> = n.peers.iter().map(|(&id, p)| {
            let with = n.party.contains(&id);
            row(p.card.name.clone(), format!("{}{}",  class(&p.card.class).name, if with { ", in your party" } else { "" }), "", move |p| p.go(Page::Player(id))).now(with)
        }).collect();
        if l.is_empty() {
            o.push(Part::Soft("Nobody else is here just now.".into()));
        } else {
            o.push(Part::List(l));
        }
        if n.party.len() > 1 {
            o.push(Part::List(vec![row("Leave the party", "What you have done together stays done", "", |p| p.outbox.push(Say::Part {}))]));
        }
        o
    }
    /// The page about another player.
    pub fn player_page(&mut self, id: u32) -> Option<Sheet> {
        let me = self.men[0].pos;
        let n = self.net.as_ref()?;
        let p = n.peers.get(&id)?;
        let near = p.man.is_some_and(|m| (self.m(m).pos - me).flat() < 30.0);
        let (with, duel) = (n.party.contains(&id), n.duel == Some(id));
        let mut body = vec![Part::P(format!("{}, {}.", p.card.name, class(&p.card.class).name.to_lowercase()))];
        body.push(Part::Soft(if with { "You go together. All experience is shared out equally, wherever you are. Kills and quests count for both when you are near each other, and you can always see how the other fares.".into() } else { "In a party you share all experience equally and see how the others fare, and what one of you beats counts for all who are near. No map shows where they are.".into() }));
        let mut l = Vec::new();
        if let Some(&(_, d, _)) = n.asks.iter().find(|a| a.0 == id) {
            l.push(button(if d { "Accept the duel" } else { "Go with them" }, move |p| {
                p.answer_to(id, d, true);
                p.close();
            }));
        }
        if !with {
            l.push(button("Ask them to come along", move |p| p.invite(id, false)));
        }
        if duel {
            l.push(button("Give up the duel", |p| {
                p.yields();
                p.close();
            }));
        } else {
            l.push(button("Challenge to a duel", move |p| {
                p.invite(id, true);
                p.close();
            }).off(!near));
        }
        let hushed = n.muted.contains(&id);
        l.push(button(if hushed { "Hear their voice again" } else { "Do not hear their voice" }, move |p| {
            if let Some(n) = &mut p.net {
                if !n.muted.remove(&id) {
                    n.muted.insert(id);
                }
            }
        }));
        l.push(button("Back", |p| p.back()));
        Some(Sheet::new(p.card.name.clone(), body, l))
    }
}

// ---------- what is written and who is there ----------
impl Online {
    /// Somebody's name, and which of the figures one sees is theirs, if any is.
    pub fn who(&self, id: u32) -> Option<(&str, Option<u32>)> {
        self.peers.get(&id).map(|p| (p.card.name.as_str(), p.man))
    }
    /// Reads the keyboard while one writes. Gives whether the keys were meant for that.
    pub fn write(&mut self, input: &crate::input::Input, may: bool) -> bool {
        use ink::platform::key;
        let Some(t) = &mut self.typing else {
            if may && input.hit.contains(&key::ENTER) {
                self.typing = Some(String::new());
                return true;
            }
            return false;
        };
        input.rub(t);
        for c in input.text.chars().filter(|c| !c.is_control()) {
            if t.chars().count() < wire::LINE {
                t.push(c);
            }
        }
        if input.hit.contains(&key::ENTER) || !may {
            let t = wire::clean(t, wire::LINE);
            self.typing = None;
            if !t.is_empty() && may {
                self.link.say(Say::Chat { text: t });
            }
        } else if input.hit.contains(&key::ESC) {
            self.typing = None;
        }
        true
    }
    pub fn draw(&self, ui: &mut Ui, list: bool, time: f32) {
        let paper = tint(PAPER, 1.0);
        let (x, wide) = (24.0, (ui.w * 0.34).clamp(300.0, 460.0));
        let mut y = ui.h - 172.0;
        if let Some(t) = &self.typing {
            let r = rect(x, y - 30.0, wide, 30.0);
            ui.fill(r, tint(INKED, 0.95));
            ui.fill(rect(r.x, r.y, 3.0, r.h), tint(GOLD, 1.0));
            // the end of a long line is what one is writing
            let mut from = 0;
            while ui.width(BODY, 14.0, &t[from..]) > wide - 30.0 {
                from += t[from..].chars().next().map_or(1, char::len_utf8);
            }
            let w = ui.text(r.x + 12.0, r.y + 20.0, BODY, 14.0, Align::Left, paper, &t[from..]);
            if (time * 2.0).fract() < 0.5 {
                ui.fill(rect(r.x + 13.0 + w, r.y + 7.0, 1.5, 16.0), paper);
            }
            y -= 38.0;
        }
        let mut n = 0;
        for l in self.chat.iter().rev() {
            let see = if self.typing.is_some() { 1.0 } else { ((12.0 - l.age) / 1.5).clamp(0.0, 1.0) };
            if see <= 0.0 || n >= 9 {
                break;
            }
            let t = if l.who.is_empty() { l.text.clone() } else { format!("{}: {}", l.who, l.text) };
            let rows = ui.wrap(BODY, 14.0, wide - 20.0, &t);
            n += rows.len();
            let h = rows.len() as f32 * 19.0 + 4.0;
            y -= h + 2.0;
            ui.fade = see;
            ui.sideways(rect(x, y, wide, h), tint(INKED, 0.78), tint(INKED, 0.0));
            for (i, t) in rows.iter().enumerate() {
                ui.label(x + 8.0, y + 16.0 + i as f32 * 19.0, BODY, 14.0, Align::Left, if l.who.is_empty() { tint(GOLD, 1.0) } else { paper }, t);
            }
            ui.fade = 1.0;
        }
        if !list {
            return;
        }
        let mut l: Vec<(bool, String, &str, u32)> = self.peers.iter().map(|(i, p)| (!self.party.contains(i), p.card.name.clone(), class(&p.card.class).name, p.ms as u32)).collect();
        l.sort();
        if let Some(c) = &self.card {
            l.insert(0, (self.party.is_empty(), format!("{} (you)", self.name), class(&c.class).name, self.ms));
        }
        let (w, h) = (560.0f32.min(ui.w - 40.0), 66.0 + l.len() as f32 * 27.0);
        let r = rect((ui.w - w) * 0.5, (ui.h * 0.16).min((ui.h - h).max(0.0) * 0.5), w, h);
        ui.fill(r, tint(INKED, 0.94));
        ui.fill(rect(r.x, r.y, w, 3.0), tint(GOLD, 1.0));
        ui.text(r.x + 22.0, r.y + 36.0, HEAD_F, 20.0, Align::Left, paper, &self.server);
        ui.text(r.x + w - 22.0, r.y + 35.0, BODY, 13.0, Align::Right, tint(GOLD, 1.0), &format!("{} here", l.len()));
        for (i, (other, name, cls, ms)) in l.iter().enumerate() {
            let y = r.y + 70.0 + i as f32 * 27.0;
            ui.text(r.x + 22.0, y, BOLD, 14.5, Align::Left, if *other { paper } else { tint(GOLD, 1.0) }, name);
            ui.text(r.x + w * 0.56, y, BODY, 13.5, Align::Left, tint(0xd9cdb8, 1.0), cls);
            if *ms > 0 {
                ui.text(r.x + w - 22.0, y, BODY, 13.5, Align::Right, tint(if *ms > 180 { 0xff9b7d } else { 0xb5e29a }, 1.0), &format!("{ms} ms"));
            }
        }
    }
}
