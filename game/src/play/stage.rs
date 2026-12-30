//! Pictures of people and things for the pages: faces, whole figures and furniture. Each is taken once and kept.

use super::fighter::stance_of;
use super::scene::{arms, pads, Arms};
use super::*;
use crate::actors::clips::*;
use ink::render::{Camera, Renderer};
use ink::ui::Ui;

#[derive(Clone, Copy, PartialEq)]
pub enum Shot2 {
    /// Head and shoulders against the sky.
    Bust,
    /// From head to toe with the weapon in hand.
    Figure,
    /// Somebody of a class in the middle of what they do.
    Class,
    /// Crops for the fitting room, always shown without weapons.
    Ensemble,
    Back,
    Upper,
    Waist,
    Lower,
    Feet,
}
impl Shot2 {
    fn sample(self) -> bool {
        matches!(self, Self::Ensemble | Self::Back | Self::Upper | Self::Waist | Self::Lower | Self::Feet)
    }
}
struct Wish {
    name: String,
    look: Look,
    cls: &'static str,
    tier: usize,
    kind: Shot2,
}
#[derive(Default)]
pub struct Stage {
    wishes: Vec<Wish>,
    have: HashMap<String, (Look, usize, &'static str)>,
    things: Vec<(String, usize, usize, usize)>,
    pub done: usize,
}
/// Even light and one colour behind.
fn room(back: u32, sun: Vec3) -> Env {
    let mut e = crate::world::sky::env(12.0, 0.0);
    let c = hex(back).vec();
    (e.top, e.low, e.fog, e.ink) = (c, c, 0.0, 1.0);
    (e.sun, e.sun_col, e.shade) = (sun.norm(), v3(1.0, 0.97, 0.92), v3(0.72, 0.68, 0.80));
    e.wind = [0.0; 2];
    // no clouds and no glare in the background
    e.cloud = -4.0;
    e.push = [0.0; 4];
    e
}
impl Stage {
    /// Asks for a picture. It appears under its name as soon as the figure is ready.
    pub fn want(&mut self, name: &str, look: &Look, cls: &'static str, tier: usize, kind: Shot2) {
        if self.have.get(name).is_some_and(|h| *h == (*look, tier, cls)) || self.wishes.iter().any(|w| w.name == name && w.look == *look && w.tier == tier && w.cls == cls) {
            return;
        }
        self.wishes.retain(|w| w.name != name);
        self.wishes.push(Wish { name: name.into(), look: *look, cls, tier, kind });
    }
    pub fn want_thing(&mut self, ui: &Ui, k: usize, w: usize, c: usize) -> String {
        let name = format!("home.{k}.{w}.{c}");
        if !ui.has_picture(&name) && !self.things.iter().any(|t| t.0 == name) {
            self.things.push((name.clone(), k, w, c));
        }
        name
    }
    pub fn forget(&mut self, ui: &mut Ui, start: &str) {
        self.have.retain(|k, _| !k.starts_with(start));
        self.wishes.retain(|w| !w.name.starts_with(start));
        ui.drop_pictures(start);
    }
    pub fn busy(&self) -> bool {
        !self.wishes.is_empty() || !self.things.is_empty()
    }
    /// Takes at most one picture. Those who are not made yet have to wait.
    pub fn work(&mut self, r: &mut Renderer, ui: &mut Ui, a: &assets::Assets) {
        if let Some((name, k, w, c)) = self.things.pop() {
            let t = thing(r, a, k, w, c);
            ui.put_picture(&name, t);
            return;
        }
        // The fitting room and the bag share the designer's dedicated worker.
        // Queuing the wearer behind the entire market can leave the frame empty.
        let focus = self.wishes.iter().rposition(|w| matches!(w.name.as_str(),"figure"|"try"));
        let ready = self.wishes.iter().enumerate().find_map(|(i,w)| {
            let cast = if Some(i)==focus {
                a.studio.latest(&w.look).filter(|c| c.asked == w.look && !c.hurried)
            } else {
                a.cast(&w.look, if w.kind==Shot2::Figure {2} else {1})
            };
            cast.map(|cast|(i,cast))
        });
        let Some((i,cast))=ready else{return};
        let w=self.wishes.remove(i);
        let t = portrait(r, a, cast, &w);
        self.done += 1;
        self.have.insert(w.name.clone(), (w.look, w.tier, w.cls));
        ui.put_picture(&w.name, t);
    }
}
fn portrait(r: &mut Renderer, a: &assets::Assets, cast: Rc<Cast>, w: &Wish) -> gl::Texture {
    // a hand only closes around something that is there: a sword at the hip or on the back leaves it free
    let armed = !w.cls.is_empty() && !w.kind.sample() && w.kind != Shot2::Bust;
    let held = armed && (w.kind == Shot2::Class || matches!(w.cls, "mage" | "alchemist"));
    let stance = if !held || matches!(w.cls, "hunter" | "alchemist") { Stance::None } else { stance_of(crate::play::kinds::class(w.cls).stance) };
    let (skull, k) = (cast.body.skull.y, cast.look.scale());
    let mut p = Person::new(cast, stance, 0.31);
    p.anim.bow = armed && w.cls == "hunter";
    p.anim.grip = held && !p.anim.bow;
    p.anim.left_grip = p.anim.bow || held && w.cls == "knight";
    p.anim.sheath = armed && matches!(w.cls, "swordsman" | "knight");
    p.anim.blink = 9.0;
    let ready = w.kind == Shot2::Class;
    let mut t = 1.0;
    let mut step = |p: &mut Person, n: usize, dt: f32| (0..n).for_each(|_| {
        t += dt;
        p.update(dt, t, Gait { ready, ..Default::default() }, Vec3::ZERO, true);
    });
    p.yaw = match w.kind {
        Shot2::Bust => 0.28,
        Shot2::Back => 2.82,
        _ if w.cls == "hunter" => 0.8,
        _ => 0.38,
    };
    if w.kind.sample() {
        step(&mut p, 8, 0.03);
    } else {
        step(&mut p, 40, 0.03);
    }
    if w.kind == Shot2::Class {
        let (c, at): (&'static Clip, f32) = match w.cls {
            "knight" => (&CHOP, 0.3),
            "hunter" => (&DRAW, 0.5),
            "mage" => (&RAISE, 0.36),
            "alchemist" => (&THROW, 0.1),
            "smith" => (&CHOP, 0.28),
            _ => (&TWIRL, 0.0),
        };
        if at > 0.0 {
            p.anim.play(c, 1.0);
            step(&mut p, (at / 0.02) as usize, 0.02);
        }
    }
    let mut s = Scene { portrait: true, ..Default::default() };
    p.draw(&mut s, 1.0, v3(0., 1.5, 3.));
    if armed {
        arms(a, &mut s, &p, w.cls, w.tier, Arms { out: if w.kind == Shot2::Figure { matches!(w.cls, "mage" | "alchemist") } else { w.cls != "hunter" }, ready: w.kind != Shot2::Figure || w.cls != "knight", held: true });
        pads(a, &mut s, &p, w.look.wear.tier as usize);
    }
    let head = skull * k;
    let sample = |height: f32, fov| {
        let y = height * k;
        ((200, 200), Camera { eye: v3(0., y + 0.14, 3.6), to: v3(0., y, 0.), fov }, 0xa2a39b)
    };
    let (size, cam, back) = match w.kind {
        Shot2::Back => sample(1.02, 0.46),
        Shot2::Ensemble => sample(0.94, 0.62),
        Shot2::Upper => sample(1.31, 0.26),
        Shot2::Waist => sample(0.94, 0.225),
        Shot2::Lower => sample(0.62, 0.36),
        Shot2::Feet => sample(0.32, 0.25),
        Shot2::Bust => ((220, 220), Camera { eye: v3(0.2, head + 0.04, 3.1), to: v3(0.0, head - 0.045, 0.0), fov: 0.165 }, 0x6d8fb0),
        Shot2::Figure => ((420, 600), Camera { eye: v3(0.0, 1.22, 5.6), to: v3(0.0, 0.94 * k, 0.0), fov: 0.415 }, 0x0d2747),
        Shot2::Class => ((330, 330), Camera { eye: v3(0.0, 1.45, 4.4), to: v3(0.0, 1.14 * k, 0.0), fov: 0.40 }, match w.cls {
            "swordsman" => 0x8ea37c,
            "knight" => 0xa08a78,
            "hunter" => 0x8c9a6a,
            "mage" => 0x7f86a6,
            "alchemist" => 0xa5936d,
            _ => 0x9a8478,
        }),
    };
    r.photo(size.0, size.1, &cam, &room(back, v3(0.5, 1.0, 1.0)), &s)
}
/// A piece of furniture as it stands in the catalogue.
fn thing(r: &mut Renderer, a: &assets::Assets, k: usize, w: usize, c: usize) -> gl::Texture {
    let f = &furniture::FURNITURE[k];
    let mut s = Scene { portrait: true, ..Default::default() };
    let yaw = if f.on_wall >= 0.0 { 0.35 } else { 0.6 };
    a.home(&mut s, k, w, c, Mat4::trs(Vec3::ZERO, Quat::axis(Vec3::Y, yaw), Vec3::ONE), Vec3::ZERO, [0.0; 4]);
    let (lo, hi) = a.models.get(&format!("home.{}", f.id)).span();
    let mid = Quat::axis(Vec3::Y, yaw).rot((lo + hi) * 0.5);
    let d = (hi - lo).len() * 0.5 / 0.226f32.sin() * 0.98;
    let up: f32 = if f.flat { 0.95 } else { 0.42 };
    r.photo(184, 184, &Camera { eye: mid + v3(0., up.sin() * d, up.cos() * d), to: mid, fov: 0.454 }, &room(0xe2d5ba, v3(0.36, 0.72, 0.6)), &s)
}
