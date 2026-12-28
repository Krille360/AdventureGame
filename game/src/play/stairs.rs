//! Going down to a dungeon and up again, on foot all the way.
//!
//! The floors lie far to the east of the land, and only the one somebody is on exists. So the stairs stand at both ends,
//! alike to the last stone, and half way down, where neither door can be seen, everybody on them goes on in the other
//! ones: `lore::wells` says which. The floor below was read while one walked towards the door, and is sent to the
//! graphics card a piece at a time while one is on the stairs. Nothing stops, nothing goes dark, and the camera, the
//! clothes and the dust in the air go along as they were.

use super::depths::{read, Raw};
use super::*;
use crate::world::map::Shaft;
use lore::prey::floor;
use lore::wells::{self, Well};

/// How near a door the floor behind it is read.
const SOON: f32 = 34.0;
/// A floor that may be needed soon.
pub(super) enum Coming {
    Read(std::thread::JoinHandle<Raw>),
    Here(Box<Raw>),
}
fn vec(p: [f32; 3]) -> Vec3 {
    v3(p[0], p[1], p[2])
}
/// Which floor a place is, if it is one.
pub(super) fn floor_of(place: u16) -> Option<(usize, usize)> {
    (place as usize).checked_sub(1).and_then(floor)
}

impl Play {
    /// The stairs somebody is on.
    pub fn on_stairs(&self, p: Vec3) -> bool {
        self.w.solids.shaft(p).is_some()
    }
    /// Whether somebody is below ground: on a floor of a dungeon, in a room without a sky, or on the stairs.
    pub fn below(&self, p: Vec3) -> bool {
        p.x > DEPTH || self.on_stairs(p)
    }
    /// Where the stairs at one end of them lead. Out in the land there are two that end at the same gate: the ones one
    /// goes down, and those that came up from behind the last guardian. Whoever turns round on those goes back there.
    fn leads(&self, s: &Shaft) -> Option<&'static Well> {
        let mut l = wells::all().iter().filter(|w| *w.end(s.lower) == *s);
        let first = l.next();
        l.chain(first).find(|w| s.lower || self.came_up == Some(w.lower.place)).or(first)
    }
    /// The floor that will be needed next, read in the background and sent to the graphics card piece by piece.
    fn foresee(&mut self, next: Option<usize>) {
        let Some(n) = next else {
            self.coming = None;
            return;
        };
        if self.coming.as_ref().is_none_or(|(i, _)| *i != n) {
            self.coming = Some((n, Coming::Read(ink::platform::aside(move || read(n)))));
        }
        let Some((_, c)) = &mut self.coming else { return };
        if matches!(c, Coming::Read(h) if h.is_finished()) {
            if let Some((n, Coming::Read(h))) = self.coming.take() {
                self.coming = h.join().ok().map(|r| (n, Coming::Here(Box::new(r))));
            }
        } else if let Coming::Here(r) = c {
            r.warm();
        }
    }
    /// The floor, whether it is ready or not.
    pub(super) fn fetch(&mut self, n: usize) -> Raw {
        match self.coming.take().filter(|c| c.0 == n) {
            Some((_, Coming::Here(r))) => *r,
            Some((_, Coming::Read(h))) => h.join().unwrap_or_else(|_| read(n)),
            None => read(n),
        }
    }
    /// The stairs: what is needed at the other end of them, and the step from the one to the other.
    pub(super) fn stairs_update(&mut self) {
        let here = self.whereabouts();
        let p = self.men[0].pos;
        let on = self.w.solids.shaft(p).map(|(s, q)| (*s, q));
        match &on {
            None => self.came_up = None,
            // nobody rides down a flight of stairs
            Some(_) if self.men[0].mount.is_some() => self.dismount(0),
            _ => {}
        }
        let near = self.w.solids.shafts().iter().filter(|s| s.place == here && !(self.barred() && s.guarded())).map(|s| (*s, (vec(s.door().0) - p).flat())).min_by(|a, b| a.1.total_cmp(&b.1));
        let next = on.map(|o| o.0).or(near.filter(|n| n.1 < SOON).map(|n| n.0)).and_then(|s| Some((s, self.leads(&s)?)));
        let to = next.map(|(s, w)| w.end(!s.lower).place);
        self.foresee(to.filter(|t| *t != 0).map(|t| t as usize - 1));
        if let (Some((s, w)), Some(0)) = (next, to) {
            // the land outside is grown again before one comes up to it
            let gate = vec(w.end(!s.lower).door().0);
            self.w.ground.update(gate, false);
            self.w.flora.update(gate, &mut self.w.solids, 1);
        }
        if let Some((s, _)) = on.filter(|(s, q)| s.past([q.x, q.y, q.z])) {
            if let Some(w) = self.leads(&s) {
                self.cross(w, s.lower);
            }
        }
    }
    /// From one end of the stairs to the other, with everybody and everything that is on them.
    fn cross(&mut self, w: &'static Well, lower: bool) {
        let (from, to) = (*w.end(lower), *w.end(!lower));
        let p = self.men[0].pos;
        let (q, turn) = w.over(lower, [p.x, p.y, p.z]);
        let c = Carry { from: p, to: vec(q), turn };
        // who comes along: those who follow the hero, and others who are on the stairs just now
        let with: Vec<(u32, Option<Vec3>)> = self.men.iter().filter(|m| {
            m.id != 0 && (m.helper.is_some() || m.mate.is_some() && m.rogue == Who::None || m.follow > self.time || self.buddy == Some(m.id) || m.peer.is_some())
        }).filter_map(|m| {
            let l = from.frame.local([m.pos.x, m.pos.y, m.pos.z]);
            let on = from.on([m.pos.x, m.pos.y, m.pos.z]).is_some();
            // whoever is not on the stairs yet has fallen behind, and comes round the corner a moment later
            let x = (m.id % 3) as f32 - 1.0;
            let far = if lower { v3(wells::OUT[0] + x, 0., to.end() - 0.5) } else { v3(x, 0., 2.6) };
            let put = if on && to.has(l[0], l[2]) { None } else if on { Some(v3(l[0], 0., to.end() - 0.4)) } else { Some(far) };
            // other players are wherever they say they are
            (put.is_none() || m.peer.is_none()).then_some((m.id, put))
        }).collect();
        match floor_of(to.place) {
            // whoever comes from behind a guardian finds the way past it open
            Some((d, f)) => self.lay(d, f, to.guarded()),
            None => {
                self.came_up = Some(from.place);
                self.raze();
            }
        }
        for (id, put) in std::iter::once((0, None)).chain(with) {
            match put {
                None => self.mm(id).carried(&c),
                Some(l) => {
                    let q = vec(to.frame.world([l.x, 0.0, l.z]));
                    self.place(id, q.x, q.z);
                }
            }
        }
        for v in [&mut self.view, &mut self.view2] {
            v.carried(&c);
        }
        self.trailing += c.yaw();
        self.fx.carried(&c);
        for s in &mut self.shots {
            (s.pos, s.vel) = (c.point(s.pos), c.dir(s.vel));
        }
        for z in &mut self.zones {
            (z.pos, z.spot, z.yaw) = (c.point(z.pos), c.point(z.spot), z.yaw + c.yaw());
        }
        self.crowd_up();
        if let Some(n) = &mut self.net {
            // the others are told at once, so that nobody loses sight of anybody
            n.hurry();
        }
        self.store();
    }
    /// Puts the hero somewhere on some stairs, for whoever tries them out: at which end, how far to the side and in, and
    /// which way they look, as it is told in `lore::wells`.
    pub fn stand_on(&mut self, n: usize, lower: bool, at: [f32; 2], yaw: f32) {
        let e = *wells::all()[n].end(lower);
        match floor_of(e.place) {
            Some((d, f)) => self.lay(d, f, true),
            None => self.raze(),
        }
        let q = vec(e.frame.world([at[0], 0.0, at[1]]));
        self.place(0, q.x, q.z);
        let yaw = yaw + e.frame.turn as f32 * PI * 0.5;
        (self.men[0].yaw, self.men[0].aim_yaw, self.view.yaw) = (yaw, yaw, yaw);
        self.arrive();
    }
    /// Over to the other end, wherever on the stairs one is. Nothing of it may be seen.
    pub fn over(&mut self) {
        let p = self.men[0].pos;
        let Some(s) = self.w.solids.shaft(p).map(|s| *s.0) else { return };
        if let Some(w) = self.leads(&s) {
            self.cross(w, s.lower);
        }
    }
    /// How somebody in a place is seen from here: as they are, or, when they are on the same stairs but at the other end
    /// of them, as if they were at this one. Nobody else is seen.
    pub(super) fn seen_as(&self, place: u16, p: [f32; 3]) -> Option<Carry> {
        let here = self.whereabouts();
        if here == place {
            return Some(Carry { from: Vec3::ZERO, to: Vec3::ZERO, turn: 0 });
        }
        wells::seen_from(here, place, p).map(|(q, turn)| Carry { from: vec(p), to: vec(q), turn })
    }
    /// Whether the way down behind the guardian is shut.
    pub fn barred(&self) -> bool {
        self.deep.as_ref().is_some_and(|d| d.barred)
    }
}
impl View {
    fn carried(&mut self, c: &Carry) {
        self.yaw += c.yaw();
        self.course += c.yaw();
        self.turned += c.yaw();
        (self.pivot, self.goal) = (c.point(self.pivot), c.point(self.goal));
        (self.cam.eye, self.cam.to) = (c.point(self.cam.eye), c.point(self.cam.to));
    }
}
impl Fighter {
    fn carried(&mut self, c: &Carry) {
        self.pos = c.point(self.pos);
        self.aim_at = c.point(self.aim_at);
        for v in [&mut self.vel, &mut self.push].into_iter().chain(&mut self.wish).chain(self.dash.as_mut().map(|d| &mut d.0)) {
            *v = c.dir(*v);
        }
        self.yaw += c.yaw();
        self.aim_yaw += c.yaw();
        self.nav = Default::default();
        self.tag.turned(c.yaw());
        if let Some(n) = &mut self.net {
            (n.0, n.1, n.2) = (c.point(n.0), c.dir(n.1), n.2 + c.yaw());
        }
        match &mut self.form {
            Form::Person(p) => p.carried(c),
            Form::Puppet(p) => p.carried(c),
            Form::None => {}
        }
        if let Some(m) = &mut self.mount {
            m.carried(c);
        }
    }
}
