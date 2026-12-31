//! Orcs who settle in the wilds. How they come and go is in `lore/src/tribes.rs`, what they put up is in
//! `game/src/world/orcish.rs`, and here it is put into the world: walls, pictures, the fire, those who live there, and what
//! one finds when all of them have been driven out.
use super::*;
use crate::world::built::orcish::{self, Step};
use crate::world::built::Fire;
use crate::world::map::{shore, soil, WATER};
use ink::gl::Mesh;
use lore::tribes::{self, Part, Tribe, REACH, SLOTS};

/// So far away one still sees it, and so far away those who live there begin to move.
const FAR: f32 = 260.0;
const NEAR: f32 = 170.0;
/// So many seconds go by, more or less, until one more of them hears that somebody fights there.
const ALARM: f32 = 3.0;

struct Piece {
    part: Part,
    step: Step,
    mesh: Option<Mesh>,
    centre: Vec3,
    radius: f32,
    blocks: Vec<Block>,
}
/// One of them, as it stands.
struct Stand {
    tribe: Tribe,
    pieces: Vec<Piece>,
    earth: Option<Mesh>,
    bare: f32,
}
#[derive(Default)]
pub struct Stands {
    all: [Option<Stand>; SLOTS],
    t: f32,
}
/// Whether the ground is good for it: level, dry, and a good way from any road. The server asks the same.
pub fn ground(x: f32, z: f32) -> bool {
    let y = soil(x, z);
    if y < WATER + 1.4 || y > 34.0 || shore(x as f64, z as f64) < 45.0 || road(x as f64, z as f64) < 68.0 {
        return false;
    }
    (0..24).all(|i| {
        let d = Vec3::heading(i as f32 * TAU / 24.0) * if i % 2 == 0 { REACH } else { REACH * 0.5 };
        let h = soil(x + d.x, z + d.z);
        h > WATER + 0.9 && (h - y).abs() < d.flat() * 0.13 + 0.5
    })
}
fn camp_of(slot: usize) -> String {
    format!("tribe.{slot}")
}

impl Play {
    /// The settlements there are, whether anybody lives there or not.
    pub fn tribes(&self) -> impl Iterator<Item = &Tribe> + '_ {
        self.stands.all.iter().flatten().map(|s| &s.tribe)
    }
    /// The one somebody stands in, or right in front of.
    pub fn tribe_at(&self, p: Vec3) -> Option<&Tribe> {
        self.tribes().find(|t| (t.x - p.x).hypot(t.z - p.z) < REACH + 14.0)
    }
    pub fn tribe_no(&self, no: u32) -> Option<&Tribe> {
        self.tribes().find(|t| t.no == no)
    }
    /// Whether those who live there have to be here, by the number of their group.
    pub(super) fn tribes_near(&self, p: Vec3, was: impl Fn(u32) -> bool) -> Vec<(u32, [f32; 2])> {
        self.tribes().filter(|t| (t.x - p.x).hypot(t.z - p.z) < if was(t.group()) { NEAR + 55.0 } else { NEAR }).map(|t| (t.group(), [t.x, t.z])).collect()
    }
    /// The world as it is by now.
    pub(super) fn tribes_update(&mut self, dt: f32) {
        self.stands.t -= dt;
        if self.stands.t > 0.0 {
            return;
        }
        self.stands.t = 0.5;
        let now = self.today();
        let eye = self.men[0].pos;
        for slot in 0..SLOTS {
            let what = tribes::read(&self.s, slot, now);
            let was = self.stands.all[slot].as_ref().map(|s| s.tribe.no);
            if was.is_some() && was != what.map(|t| t.no) {
                self.cleared_away(slot);
            }
            let Some(t) = what else { continue };
            if was != Some(t.no) {
                // the trees give way first, and the grass where they sit
                tribes::put(slot, Some((t.x, t.z, orcish::bare(&t))));
                for i in -1..=1 {
                    for j in -1..=1 {
                        self.w.flora.clear_plot([t.x + i as f32 * 14.0, t.z + j as f32 * 14.0], &mut self.w.solids);
                    }
                }
                self.w.flora.mown(v3(t.x, 0., t.z), REACH);
                let pieces = t.parts().into_iter().map(|part| { let c = t.at(part.at); Piece { part, step: (0, 0), mesh: None, centre: v3(c[0], soil(c[0], c[1]) + 1.5, c[1]), radius: 4.0, blocks: vec![] } }).collect();
                self.stands.all[slot] = Some(Stand { tribe: t, pieces, earth: None, bare: -1.0 });
            }
            self.shaped(slot, t, (t.x - eye.x).hypot(t.z - eye.z));
            self.tribe_folk(&t);
            self.tribe_alarm(&t);
            self.tribe_told(&t);
        }
    }
    /// Every piece as far as it has come, or as it is left.
    fn shaped(&mut self, slot: usize, t: Tribe, far: f32) {
        let Some(mut s) = self.stands.all[slot].take() else { return };
        let blind = ink::gl::is_blind();
        let mut moved = false;
        let lived = s.tribe.lives();
        let more = s.tribe.crew() != t.crew();
        s.tribe = t;
        for p in &mut s.pieces {
            let step = orcish::step(&p.part, &t);
            if more && p.part.what == lore::tribes::What::Fire {
                // there is one more to sit there
                p.mesh = None;
            }
            if step != p.step {
                p.step = step;
                p.mesh = None;
                let l = orcish::blocks(&t, &p.part, step);
                if l.len() != p.blocks.len() {
                    p.blocks.iter().for_each(|b| self.w.solids.unblock_small(b.x, b.z));
                    l.iter().for_each(|b| self.w.solids.block(*b));
                    p.blocks = l;
                    moved = true;
                }
            }
            if !blind && far < FAR + 60.0 && p.mesh.is_none() && orcish::stands(p.step) {
                let b = orcish::build(&t, &p.part, p.step);
                let (lo, hi) = b.verts.iter().fold((Vec3::ONE * 1e9, Vec3::ONE * -1e9), |(l, h), v| (l.min(v.pos), h.max(v.pos)));
                if !b.verts.is_empty() {
                    (p.centre, p.radius) = ((lo + hi) * 0.5, (hi - lo).len() * 0.5);
                    p.mesh = Some(b.upload());
                }
            }
            if far > FAR + 120.0 || !orcish::stands(p.step) {
                p.mesh = None;
            }
        }
        if moved {
            self.w.ways.forget();
        }
        let bare = orcish::bare(&t);
        if (bare - s.bare).abs() > 0.6 || !blind && s.earth.is_none() && bare > 1.0 && far < FAR {
            if (bare - s.bare).abs() > 0.6 {
                tribes::put(slot, Some((t.x, t.z, bare)));
                self.w.flora.mown(v3(t.x, 0., t.z), REACH);
                s.bare = bare;
            }
            s.earth = (!blind && bare > 1.0).then(|| orcish::earth(&t).upload());
        }
        // the fire burns as long as there is somebody to feed it
        let camp = camp_of(slot);
        let burns = self.w.built.fires.iter().any(|f| f.camp == camp);
        if t.lives() && !burns {
            self.w.built.fires.push(Fire { pos: v3(t.x, soil(t.x, t.z) + 0.1, t.z), size: 0.85, hearth: false, village: false, camp });
        } else if !t.lives() && (burns || lived) {
            self.w.built.fires.retain(|f| f.camp != camp);
        }
        self.stands.all[slot] = Some(s);
    }
    /// Nothing is left of it, and nobody was there to see the last of it go.
    fn cleared_away(&mut self, slot: usize) {
        let Some(s) = self.stands.all[slot].take() else { return };
        s.pieces.iter().flat_map(|p| &p.blocks).for_each(|b| self.w.solids.unblock_small(b.x, b.z));
        self.w.ways.forget();
        tribes::put(slot, None);
        let camp = camp_of(slot);
        self.w.built.fires.retain(|f| f.camp != camp);
        self.w.flora.mown(v3(s.tribe.x, 0., s.tribe.z), REACH);
        let g = s.tribe.group();
        self.foes.iter_mut().filter(|f| f.group == g && f.ghost.is_none()).for_each(|f| f.gone = true);
    }
    /// Those who live there, for whoever moves them.
    fn tribe_folk(&mut self, t: &Tribe) {
        let group = t.group();
        if self.net.is_some() && !self.moves_group(group) {
            return;
        }
        let d = self.eyes(v3(t.x, 0., t.z));
        if self.net.is_none() && d > NEAR + 55.0 {
            self.foes.iter_mut().filter(|f| f.group == group && f.key != 0).for_each(|f| f.gone = true);
            return;
        }
        if !t.lives() || d > NEAR + 55.0 {
            return;
        }
        let mut came = 0;
        for i in t.folk() {
            let key = t.key(i);
            let h = t.home(i);
            let at = v3(h[0], 0., h[1]);
            if came >= 4 || self.has_fallen(key) || self.foes.iter().any(|f| f.key == key) || self.known_dead(key) && self.eyes(at) < 40.0 {
                continue;
            }
            let (kind, tier) = Tribe::kind(i);
            let k = self.settler(key, group, kind, at, tier);
            let f = &mut self.foes[k];
            f.c.home = v3(h[0], f.c.pos.y, h[1]);
            // some sit by the fire, and two look out through the gate
            let inwards = (v3(t.x, 0., t.z) - at).yaw();
            match i {
                3 | 7 => f.post_at("guard", t.turn),
                _ if Tribe::sits(i) => f.post_at("fire", inwards),
                _ => {}
            }
            came += 1;
        }
    }
    /// Whoever fights among their tents is heard: those who stand there and look the other way come as well, one after the
    /// other, so that nobody has to search for the last of them.
    fn tribe_alarm(&mut self, t: &Tribe) {
        let c = v3(t.x, 0., t.z);
        let theirs = |f: &foes::Foe| t.index(f.key).is_some();
        if !self.foes.iter().any(|f| theirs(f) && (f.c.dead || f.state == foes::State::Fight)) {
            return;
        }
        let Some((p, by)) = self.men.iter().filter(|m| m.alive && m.hidden <= 0.0).map(|m| ((m.pos - c).flat(), m.pos, m.who())).filter(|m| m.0 < tribes::RING).min_by(|a, b| a.0.total_cmp(&b.0)).map(|m| (m.1, m.2)) else { return };
        if self.rng.f() > 0.5 / ALARM {
            return;
        }
        let next = (0..self.foes.len()).filter(|i| { let f = &self.foes[*i]; theirs(f) && !f.c.dead && f.ghost.is_none() && f.state == foes::State::Idle }).min_by(|a, b| (self.foes[*a].c.pos - p).flat().total_cmp(&(self.foes[*b].c.pos - p).flat()));
        if let Some(i) = next {
            self.rouse(i, by, true);
        }
    }
    /// They are gone, and one was there: under the hides lies what they had taken from others.
    fn tribe_told(&mut self, t: &Tribe) {
        if self.is_double() || !tribes::owed(&self.s, t) {
            return;
        }
        self.s.why(format!("rout {}", t.no));
        tribes::thank(&mut self.s, t);
        self.s.why("");
        self.banner = Some((format!("{} IS EMPTY", t.name().to_uppercase()), "Whoever is left has run into the woods".into(), 5.0, 0x9fd18b));
        self.snd("level", None, 0.8);
        self.tell(format!("Under the hides you find what they have taken from others: +{} gold", super::shop::thousands(tribes::plunder(t) as f64)));
        self.store();
    }
    /// Orcs have settled somewhere since so many days, and were driven out some days ago, for testing and for pictures.
    pub fn settled(&mut self, slot: usize, x: f32, z: f32, turn: f32, days: f64, empty: f64) -> Tribe {
        self.s.forget(&format!("tribe.{slot}."));
        let now = self.today();
        tribes::found(&mut self.s, slot, x, z, turn, now - days - empty).expect("there is one already");
        // the day they came may lie before the world began
        self.s.set(&tribes::key(slot, "t"), now - days - empty);
        if empty > 0.0 {
            self.s.set(&tribes::key(slot, "f"), now - empty);
        }
        self.stands.t = 0.0;
        tribes::read(&self.s, slot, now).unwrap()
    }
    pub(super) fn draw_tribes<'a>(&'a self, s: &mut Scene<'a>, eye: Vec3) {
        let far = s.graphics.horizon().min(FAR);
        for q in self.stands.all.iter().flatten() {
            if (q.tribe.x - eye.x).hypot(q.tribe.z - eye.z) > far + REACH {
                continue;
            }
            if let Some(m) = &q.earth {
                let c = v3(q.tribe.x, soil(q.tribe.x, q.tribe.z), q.tribe.z);
                if s.sees(c, REACH) {
                    s.fixed.push(Fixed { mesh: m, model: Mat4::ID, centre: c, radius: REACH, shadow: false, two_sided: true, flash: [0.0; 4] });
                }
            }
            for p in &q.pieces {
                let Some(m) = &p.mesh else { continue };
                let (sees, casts) = (s.sees(p.centre, p.radius), s.casts(p.centre, p.radius));
                let item = Fixed { mesh: m, model: Mat4::ID, centre: p.centre, radius: p.radius, shadow: casts, two_sided: true, flash: [0.0; 4] };
                if sees {
                    s.fixed.push(item);
                } else if casts {
                    s.casters.push(item);
                }
            }
        }
    }
    /// Without a server they come and go here.
    pub(super) fn tribe_rounds(&mut self) {
        let me = self.men[0].pos;
        let now = self.today();
        let dead: Vec<u32> = self.foes.iter().filter(|f| f.c.dead && tribes::one_of(f.key)).map(|f| f.key).collect();
        let rng = &mut self.rng;
        tribes::rounds(&mut self.s, &mut tribes::Look { now, roll: &mut || rng.f() as f64, players: &[[me.x, me.z]], dead: &|k| dead.contains(&k), ground: &ground });
    }
}
