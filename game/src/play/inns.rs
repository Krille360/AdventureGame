//! Rooms at the inns, and the way up to them. One rents a room at the desk, gets the key and is shown the way, and after
//! that it is one's own for a day and a night: its door opens for whoever has the key, and for those who come along.
//! `lore::places` says where everything is. The same feet that show a guest to a room show an adventurer to the guildmaster.

use super::folk::Calm;
use super::nav::Nav;
use super::sheet::{button, Block, Sheet};
use super::steps::Go;
use super::*;
use crate::world::built::houses;
use lore::places::{by_a_bed, number_of, room_key, House, DOORS, HOUSES, RENT, ROOMS, TENT, UP};
use wire::deal;

/// How near a door somebody has to be for it to open, and how long it stays open after that.
const NEAR: f32 = 2.1;
const LINGER: f32 = 1.2;
/// Whoever shows the way waits for those who fall so far behind.
const BEHIND: f32 = 5.5;
/// What the rooms are called, and what is in them.
pub const CALLED: [(&str, &str); 4] = [
    ("The large room", "Two beds, a fireplace, a table and a sofa, and windows on two sides"),
    ("The room at the back", "Two beds, away from the street"),
    ("The room in the middle", "Two beds, next to the stairs of the evening’s last songs"),
    ("The room to the street", "Two beds and a window over the door"),
];

/// Somebody shows the way: to which room, how far they have come, and what they say when they are there.
#[derive(Clone, Copy)]
pub struct Lead {
    pub room: usize,
    step: u8,
    t: f32,
}
/// How the doors upstairs are, in the house that is nearest.
#[derive(Default)]
pub struct Leaves {
    house: Option<usize>,
    /// How far each is open, whether one bumps into it, and for how long it stays open.
    open: [f32; 4],
    shut: [bool; 4],
    hold: [f32; 4],
    told: f32,
}

impl Play {
    /// What day and hour it is, counted from the first one.
    fn now(&self) -> f64 {
        self.s.get("day") + self.s.get("clock")
    }
    pub fn inn_hours(&self) -> f64 {
        (self.s.get("inn.until") - self.now()).max(0.0) * 24.0
    }
    pub fn inn_key(&self) -> bool {
        self.inn_hours() > 0.0
    }
    /// The room the hero has the key to: which house, and which room there.
    pub fn my_room(&self) -> Option<(usize, usize)> {
        let i = (self.s.u("inn.camp") as usize).checked_sub(2).filter(|i| HOUSES.get(*i).is_some_and(House::inn))?;
        self.inn_key().then_some((i, self.s.u("inn.room").min(3) as usize))
    }
    /// Whether somebody has that room.
    pub fn let_out(&self, i: usize, r: usize) -> bool {
        self.s.get(&format!("{}.t", room_key(i, r))) > self.now()
    }
    fn in_the_tent(&self) -> bool {
        (self.men[0].pos - v3(TENT.0[0], 0., TENT.0[1])).flat() < 4.0
    }
    /// The inn the hero is in.
    pub fn at_inn(&self) -> Option<usize> {
        let p = self.men[0].pos;
        lore::places::house_at(p.x, p.z).filter(|h| h.inn()).map(number_of)
    }
    /// Beside a bed that one has rented.
    pub fn at_rented_bed(&self) -> bool {
        let p = self.men[0].pos;
        if self.s.u("inn.camp") == 1 {
            return self.inn_key() && self.in_the_tent();
        }
        let up = self.w.solids.loft(p).is_some();
        up && self.my_room().is_some_and(|(i, r)| by_a_bed(p.x, p.z).is_some_and(|b| number_of(b.0) == i && b.1 == r))
    }
    /// Rents a room in the inn one stands in, and is shown the way.
    pub fn rent_room(&mut self, r: usize) {
        let Some(i) = self.at_inn() else { return };
        if self.let_out(i, r) {
            return self.tell("Somebody has that room already.");
        }
        self.s.why(format!("lodge {i} {r}"));
        if !self.pay(RENT[r]) {
            return self.s.why("");
        }
        if let Some((a, b)) = self.my_room() {
            self.s.put(&format!("{}.t", room_key(a, b)), 0.0);
        }
        let until = self.now() + 1.0;
        self.s.put(&format!("{}.t", room_key(i, r)), until);
        for (k, v) in [("inn.camp", 2.0 + i as f64), ("inn.room", r as f64), ("inn.until", until)] {
            self.s.set(k, v);
        }
        self.s.why("");
        self.s.set("inn.used", 0.0);
        let host = self.host_folk().map(|f| f.i);
        self.close();
        self.store();
        self.tell("You have the key. The innkeeper shows you to your room.");
        if let Some(n) = host {
            self.ask_the_way(n, r);
        }
    }
    pub fn rent_tent(&mut self) {
        if !self.in_the_tent() || self.inn_key() {
            return;
        }
        self.s.why("lodge tent");
        if self.pay(TENT.1) {
            let until = self.now() + 1.0;
            for (k, v) in [("inn.camp", 1.0), ("inn.room", 0.0), ("inn.until", until)] {
                self.s.set(k, v);
            }
            self.s.why("");
            self.s.set("inn.used", 0.0);
            self.store();
        }
        self.s.why("");
    }
    /// Asks somebody to show the way to a room upstairs. It is they who walk, wherever they are moved.
    pub fn ask_the_way(&mut self, n: usize, room: usize) {
        let Some(i) = self.folk.iter().position(|f| f.i == n) else { return };
        if self.kept() {
            let key = self.folk[i].key();
            self.deal(key, deal::LEAD, room as f32);
        } else {
            self.lead_on(i, room);
        }
    }
    pub fn lead_on(&mut self, i: usize, room: usize) {
        let f = &mut self.folk[i];
        if room < ROOMS.len() && f.d.keeper && f.lead.is_none() {
            f.lead = Some(Lead { room, step: 0, t: 0.0 });
            f.say(if lore::places::house_at(f.c.pos.x, f.c.pos.z).is_some_and(|h| h.inn()) { "Here is your key. This way, please. Mind the third step." } else { "The guildmaster will see you. This way." }, 4.0);
        }
    }
    /// One moment for somebody who shows the way. Whether they do.
    pub(super) fn leading(&mut self, i: usize, dt: f32, go: f32) -> bool {
        let Some(mut l) = self.folk[i].lead else { return false };
        let hero = self.men[0].pos;
        let at = self.folk[i].c.pos;
        let Some(h) = lore::places::house_at(at.x, at.z).or_else(|| lore::places::house_at(self.folk[i].d.x, self.folk[i].d.z)) else { return false };
        let y = houses::floor(h);
        let up = |u: f32, v: f32| { let q = h.at(u, v); v3(q[0], y + UP, q[1]) };
        let [u, v] = DOORS[l.room];
        // before the door, and then beside it, out of the way of whoever goes in
        let (door, aside) = if l.room == 0 { (up(u, v - 0.75), up(u + 1.3, v - 1.1)) } else { (up(u - 0.75, v), up(u - 0.75, v + if l.room == 3 { 1.2 } else { 1.3 })) };
        l.t += dt;
        let home = self.folk[i].c.home;
        let goal = match l.step { 0 => door, 1 => aside, _ => home };
        let there = (goal - at).flat() < 0.35 && (goal.y - at.y).abs() < 1.0;
        // somebody who has gone away is not waited for
        if l.step < 2 && ((hero - at).flat() > 26.0 || l.t > 90.0 || self.folk[i].state != Calm::Calm) {
            (l.step, l.t) = (2, 0.0);
        }
        let mut stand = false;
        match l.step {
            0 => {
                stand = (hero - at).flat() > BEHIND && (hero - goal).flat() > (at - goal).flat() - 1.0;
                if there {
                    (l.step, l.t) = (1, 0.0);
                    let inn = h.inn();
                    self.folk[i].say(if inn { "Here it is. Sleep well, and bring whom you like." } else { "Go in. They do not bite. Not before noon." }, 4.0);
                }
            }
            1 => {
                stand = there;
                if l.t > 5.0 { (l.step, l.t) = (2, 0.0); }
            }
            _ => {
                if there || l.t > 60.0 {
                    let f = &mut self.folk[i];
                    if l.t > 60.0 { f.c.pos = home; }
                    f.lead = None;
                    f.nav = Nav::slim();
                    return true;
                }
            }
        }
        self.folk[i].lead = Some(l);
        let way = if stand || go == 0.0 || self.folk[i].heed && l.step == 2 {
            Go::stand((hero - at).yaw())
        } else {
            let mut n = std::mem::take(&mut self.folk[i].nav);
            n.slim = true;
            let y = self.w.ways.steer(&self.w.solids, &mut n, at, goal, dt);
            self.folk[i].nav = n;
            Go::walk(1.75, y)
        };
        self.follow_on(i, way, dt);
        true
    }
    /// Somebody walks on by themselves, as they were told: turns, gathers speed and goes.
    fn follow_on(&mut self, i: usize, way: Go, dt: f32) {
        let f = &mut self.folk[i];
        if f.craft().is_some_and(|c| f.playing(c)) { f.stop(); }
        let yaw = f.steps.turn(f.c.yaw, way.y, way.v, dt);
        f.c.yaw = yaw;
        let v = f.steps.v;
        f.vel = Vec3::heading(yaw) * v;
        let was = f.c.pos;
        f.c.physics(dt, f.vel, &self.w.solids);
        let went = (f.c.pos - was).flat() / dt.max(1e-3);
        f.steps.pace(went.min(v * 1.3), dt);
    }

    // ---------- the doors ----------
    /// The doors of the rooms in the inn that is nearest, for whoever is in it.
    pub(super) fn leaves_update(&mut self, dt: f32) {
        let p = self.men[0].pos;
        let near = HOUSES.iter().position(|h| h.inn() && h.has(p.x, p.z, 14.0));
        if near != self.leaves.house {
            if let Some(i) = self.leaves.house { (0..4).for_each(|n| self.latch(i, n, false)); }
            self.leaves = Leaves { house: near, ..Default::default() };
            if let Some(i) = near { (0..4).for_each(|n| self.latch(i, n, true)); }
        }
        let Some(i) = near else { return };
        let h = &HOUSES[i];
        let y = houses::floor(h) + UP;
        let (mine, now, kept) = (self.my_room(), self.now(), self.kept());
        self.leaves.told -= dt;
        for n in 0..4 {
            let q = h.at(DOORS[n][0], DOORS[n][1]);
            let by = |a: Vec3, r: f32| (a.y - y).abs() < 1.2 && (a.x - q[0]).hypot(a.z - q[1]) < r;
            // whoever has the key, whoever is inside and wants out, and the innkeeper
            let hero = by(p, NEAR) && (mine == Some((i, n)) || h.in_room(n, p.x, p.z, 0.0));
            let mut want = hero || self.men.iter().skip(1).any(|m| by(m.pos, NEAR) && h.in_room(n, m.pos.x, m.pos.z, 0.0)) || self.folk.iter().any(|f| f.lead.is_some_and(|l| l.room == n && l.step < 2) && by(f.c.pos, 1.6));
            let key = format!("{}.o", room_key(i, n));
            if want && !kept && self.leaves.told <= 0.0 {
                // everybody else who is there hears of it, and it is forgotten by itself
                self.s.set(&key, now + 2.4 / needs::DAY as f64);
                self.leaves.told = 1.0;
            }
            want |= self.s.get(&key) > now;
            let l = &mut self.leaves;
            l.hold[n] = if want { LINGER } else { l.hold[n] - dt };
            let was = l.open[n];
            // it opens into the room, and does not fall shut on anybody
            let c = ROOMS[n];
            let m = if n == 0 { h.at(DOORS[0][0], c[2] + 0.35) } else { h.at(c[0] + 0.35, DOORS[n][1]) };
            let within = |a: Vec3| (a.y - y).abs() < 1.2 && (a.x - m[0]).hypot(a.z - m[1]) < 0.95;
            let clear = !std::iter::once(p).chain(self.men.iter().skip(1).map(|m| m.pos)).chain(self.folk.iter().filter(|f| f.c.active).map(|f| f.c.pos)).any(within);
            let to = if l.hold[n] > 0.0 { 1.0 } else if clear { 0.0 } else { was };
            l.open[n] += (to - was).clamp(-1.6 * dt, 2.6 * dt);
            let (is, shut) = (l.open[n], l.shut[n]);
            if was < 0.02 && is >= 0.02 && !self.is_double() {
                self.snd("door", Some(v3(q[0], y + 1.0, q[1])), 0.5);
            }
            if (is < 0.3) != shut { self.latch(i, n, is < 0.3); }
        }
    }
    /// Puts something to bump into in a doorway, or takes it away.
    fn latch(&mut self, i: usize, n: usize, shut: bool) {
        let h = &HOUSES[i];
        let b = houses::bar(h, n);
        self.leaves.shut[n] = shut;
        if let Some(l) = self.w.solids.loft_mut(h.x, h.z) {
            l.walls.retain(|q| (q.x, q.z, q.a, q.b) != (b.x, b.z, b.a, b.b));
            if shut { l.walls.push(b); }
        }
    }
    /// The doors upstairs as they hang just now: where, how they are turned, and how far open they are.
    pub fn leaves(&self) -> impl Iterator<Item = Mat4> + '_ {
        // where nobody is near, and in the houses of the guilds, they look at themselves: shut in the one and open in the other
        let p = self.men[0].pos;
        HOUSES.iter().enumerate().filter(move |(_, h)| h.has(p.x, p.z, 24.0)).flat_map(move |(i, h)| {
            let y = houses::floor(h);
            (0..4).map(move |n| {
                let k = if self.leaves.house == Some(i) { self.leaves.open[n] } else if h.inn() { 0.0 } else { 1.0 };
                let (at, yaw) = houses::hinge(n);
                let q = h.at(at.x, at.z);
                let swing = ease(0.0, 1.0, k) * houses::AJAR * if n == 0 { -1.0 } else { 1.0 };
                Mat4::trs(v3(q[0], y + at.y, q[1]), Quat::axis(Vec3::Y, h.yaw() + yaw + swing), Vec3::ONE)
            })
        })
    }

    // ---------- the desk ----------
    pub fn lodge_page(&mut self) -> Sheet {
        let Some(i) = self.at_inn() else {
            let rented = self.inn_key() && self.s.u("inn.camp") == 1;
            return Sheet::new("Cinderhollow guest tent", vec![self.wallet(), Block::P(if rented {
                format!("The bed is yours for another {:.0} hours.", self.inn_hours().ceil())
            } else if self.inn_key() { "You have a room at an inn already.".into() } else { "One bed for a day and a night. Rest there to log out and wake refreshed.".into() })], vec![if rented {
                button("Rest and log out", |p| p.go(Page::Rest(true))).off(!self.at_rented_bed())
            } else {
                button(format!("Rent the bed · {} gold", TENT.1), Play::rent_tent).off(self.inn_key())
            }]);
        };
        let h = &HOUSES[i];
        let mine = self.my_room();
        let mut l = Vec::new();
        for (r, (name, what)) in CALLED.iter().enumerate() {
            let own = mine == Some((i, r));
            let taken = !own && self.let_out(i, r);
            let price = if own { "Yours".to_string() } else if taken { "Taken".into() } else { format!("{} gold", RENT[r]) };
            l.push(sheet::row(*name, *what, price, move |p| p.rent_room(r)).now(own).off(own || taken));
        }
        let hello = match mine {
            Some((k, r)) if k == i => format!("“{} is yours for another {:.0} hours. Up the stairs. Come and go as you like, and bring whom you like.”", CALLED[r].0, self.inn_hours().ceil()),
            Some((k, _)) => format!("“You still have a room at {}, I hear. If you take one here, they get that key back.”", HOUSES[k].name),
            None => "“A room is yours for a day and a night. You get the key, and I show you the way. Whoever is with you sleeps for nothing.”".into(),
        };
        let name = h.name;
        let mut opts = Vec::new();
        if let Some((_, r)) = mine.filter(|m| m.0 == i) {
            opts.push(button("Show me the way", move |p| {
                let host = p.host_folk().map(|f| f.i);
                p.close();
                if let Some(n) = host { p.ask_the_way(n, r); }
            }));
        }
        opts.push(button("Sit down · stew and water · 12 gold", Play::dine));
        opts.push(button("When does a coach leave?", |p| p.go(Page::Coaches)));
        opts.push(button("Food and drink", move |p| p.go(Page::Trade("kitchen", format!("The kitchen at {name}"), "“What the land gives, and what the hunters bring. Bring me meat and I will pay for it.”".into(), false))));
        opts.push(button("Use the kitchen · 5 gold", |p| {
            if p.pay(5) {
                p.go(Page::Kitchen);
            }
        }));
        if h.town == "Lightholm" {
            opts.push(button("Gossip", |p| {
                let n = p.rng.below(super::market::GOSSIP.len());
                p.go(Page::Gossip(n));
            }));
        }
        Sheet::new(name, vec![self.wallet(), Block::P(hello), Block::List(l)], opts)
    }
}

#[cfg(test)]
mod told {
    use super::*;
    fn play() -> Box<Play> {
        ink::gl::blind();
        let f = crate::ui::fonts();
        let w = World::new(&f[2], &f[0], &mut |_| {});
        let mut p = Box::new(Play::new(crate::save::Save::fresh("Nobody", "hunter", "elf"), w, std::rc::Rc::new(assets::Assets::new())));
        p.s.set("clock", 0.2);
        p.s.set("gold", 500.0);
        p
    }
    /// Walks as the hero does, with the way that everybody else would take.
    fn walk(p: &mut Play, to: Vec3, secs: f32) -> bool {
        let mut n = Nav::slim();
        for _ in 0..(secs * 30.0) as usize {
            let at = p.men[0].pos;
            if (at - to).flat() < 0.4 && (at.y - to.y).abs() < 0.6 { return true; }
            p.w.ways.refresh();
            let y = p.w.ways.steer(&p.w.solids, &mut n, at, to, 1.0 / 30.0);
            let d = Vec3::heading(y) * if n.hold { 0.0 } else { 0.1 };
            let mut q = at;
            p.w.solids.walk(&mut q, d.x, d.z, 0.31);
            q.y = p.w.solids.footing(q);
            p.men[0].pos = q;
            p.leaves_update(1.0 / 30.0);
        }
        false
    }
    fn at(h: &House, u: f32, v: f32, up: bool) -> Vec3 {
        let q = h.at(u, v);
        v3(q[0], houses::floor(h) + if up { UP } else { 0.0 }, q[1])
    }
    /// In from the street, up the stairs and down again, in every one of the houses, and into every room whose door is open.
    #[test]
    fn everybody_finds_the_way_up_and_down() {
        let mut p = play();
        for h in &HOUSES {
            let i = number_of(h);
            p.s.put("inn.camp", 2.0 + i as f64);
            let until = p.now() + 1.0;
            p.s.put("inn.until", until);
            p.men[0].pos = at(h, 0.2, lore::places::HOUSE[1] + 3.0, false);
            p.men[0].pos.y = p.w.solids.height(p.men[0].pos.x, p.men[0].pos.z);
            for r in 0..4 {
                p.s.put("inn.room", r as f64);
                let c = ROOMS[r];
                // a step inside of the door
                let to = if r == 0 { at(h, DOORS[0][0], c[2] + 0.75, true) } else { at(h, c[0] + 0.65, DOORS[r][1], true) };
                assert!(walk(&mut p, to, 40.0), "{} in {}: nobody gets to room {r}, only to {:?} at {}, in {:?}", h.name, h.town, h.seen(p.men[0].pos.x, p.men[0].pos.z), p.men[0].pos.y - to.y, p.w.solids.house(p.men[0].pos.x, p.men[0].pos.z).map(|l| l.part(p.men[0].pos)));
                assert_eq!(p.w.solids.loft(p.men[0].pos).map(|l| l.part(p.men[0].pos)), Some(Some(5 + r)));
                assert!((crate::world::built::indoors_at(p.men[0].pos).unwrap().0 - to.y).abs() < 0.01);
            }
            let desk = at(h, 0.0, -0.9, false);
            assert!(walk(&mut p, desk, 40.0), "{} in {}: nobody gets down again, only to {:?} at {}", h.name, h.town, h.seen(p.men[0].pos.x, p.men[0].pos.z), p.men[0].pos.y - desk.y);
        }
    }
    /// The door of somebody else's room stays shut, and opens for whoever is inside.
    #[test]
    fn a_door_opens_for_the_key_and_from_within() {
        let mut p = play();
        let h = HOUSES.iter().find(|h| h.inn()).unwrap();
        let (before, within) = (at(h, 3.3, DOORS[2][1], true), at(h, 5.0, DOORS[2][1], true));
        p.men[0].pos = before;
        for _ in 0..90 { p.leaves_update(1.0 / 30.0); }
        assert!(p.w.solids.shut(at(h, DOORS[2][0], DOORS[2][1], true), 0.1), "it stands open");
        assert!(!walk(&mut p, within, 4.0));
        // whoever was let in gets out
        p.men[0].pos = within;
        assert!(walk(&mut p, before, 6.0));
        // and with the key one gets in
        let until = p.now() + 1.0;
        for (k, v) in [("inn.camp", 2.0 + number_of(h) as f64), ("inn.room", 2.0), ("inn.until", until)] { p.s.put(k, v); }
        assert!(walk(&mut p, within, 6.0));
        assert!(!p.at_rented_bed());
        let bed = lore::places::BEDS.iter().find(|b| b.0 == 2).unwrap();
        p.men[0].pos = at(h, bed.1 - 1.7, bed.2, true);
        assert!(p.at_rented_bed());
        // the same place on the floor below is under the bed, not beside it
        p.men[0].pos.y -= UP;
        assert!(!p.at_rented_bed());
    }
    /// One rents a room at the desk, and the innkeeper walks up there with one and comes back.
    #[test]
    fn a_guest_is_shown_to_the_room() {
        let mut p = play();
        let h = HOUSES.iter().find(|h| h.inn()).unwrap();
        let i = number_of(h);
        p.men[0].pos = at(h, 0.3, -0.7, false);
        for _ in 0..60 { p.update(1.0 / 30.0); }
        let host = p.folk.iter().position(|f| f.d.shop == "lodge" && h.has(f.c.pos.x, f.c.pos.z, 0.0)).expect("nobody keeps the inn");
        p.host = Some(p.folk[host].c.id);
        p.rent_room(3);
        assert_eq!((p.s.get("gold"), p.my_room()), (460.0, Some((i, 3))));
        assert!(p.let_out(i, 3) && !p.let_out(i, 1));
        let n = p.folk[host].i;
        let (mut nav, mut there) = (Nav::slim(), false);
        for t in 0..(30 * 70) {
            let f = p.folk.iter().find(|f| f.i == n).unwrap();
            let (to, me) = (f.c.pos, p.men[0].pos);
            there |= (at(h, DOORS[3][0], DOORS[3][1], true) - to).len() < 1.6;
            if (to - me).flat() > 1.6 && !there {
                let y = p.w.ways.steer(&p.w.solids, &mut nav, me, to, 1.0 / 30.0);
                let d = Vec3::heading(y) * 0.075;
                let mut q = me;
                p.w.solids.walk(&mut q, d.x, d.z, 0.31);
                q.y = p.w.solids.footing(q);
                p.men[0].pos = q;
            }
            p.update(1.0 / 30.0);
            if there && p.folk.iter().find(|f| f.i == n).unwrap().lead.is_none() {
                println!("there and back in {:.0} seconds", t as f32 / 30.0);
                break;
            }
        }
        assert!(there, "nobody showed the way");
        let f = p.folk.iter().find(|f| f.i == n).unwrap();
        assert!(f.lead.is_none() && (f.c.pos - f.c.home).flat() < 0.6 && p.w.solids.loft(f.c.pos).is_none(), "the innkeeper is at {:?}", f.c.pos);
    }
}
