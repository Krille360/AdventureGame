//! The presets in the mirror: figures one has kept, to make new heroes after. Where they are kept, and how they get to
//! other computers and servers, is in `crate::shelf`.
use super::*;

/// A bookmark.
pub(super) const MARK: &str = "M9 5h14v22l-7-6-7 6z";
/// How high a card is, and from the top of one to the top of the next.
const CARD: f32 = 126.;
const ROW: f32 = 134.;

/// What the shelf has of somebody.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum State {
    /// Exactly as they look now.
    Kept,
    /// Somebody by that name who looks otherwise.
    Changed,
    New,
    /// Nothing, and there is no room.
    Full,
}
pub(super) fn state(shelf: &Shelf, s: &Save) -> State {
    match shelf.named(&s.name) {
        Some(p) if p.class == s.cls() && p.look == look_text(&s.look) => State::Kept,
        Some(_) => State::Changed,
        None if shelf.full() => State::Full,
        None => State::New,
    }
}
/// A hero to be, as a preset has them.
fn hero(p: &Preset) -> Save {
    Save::parse(&format!("eldoria 11\nname {}\n= cls {}\n{}", p.name, p.class, p.look))
}
impl Maker {
    /// The button that keeps the figure in the mirror. It stays where it is while one looks through the others.
    pub(super) fn keeping(&mut self, ui: &mut Ui, shelf: &mut Shelf, x: f32, y: &mut f32, w: f32) {
        let named = self.name.trim().chars().count() > 1;
        let now = if named { state(shelf, &self.done(0)) } else if shelf.full() { State::Full } else { State::New };
        let q = rect(x, *y + 10., w, 38.);
        let name = self.name.trim();
        let t = match now {
            State::Kept => format!("{name} is saved"),
            State::Changed => format!("Save over {name}"),
            State::New if named => format!("Save {name}"),
            State::New => "Save this character".into(),
            State::Full => format!("There is room for {ROOM}. Delete one first."),
        };
        if matches!(now, State::Kept | State::Full) {
            ui.panel(q, 4., tint(PAPER2, 1.));
            ui.text(q.x + q.w * 0.5, q.y + 25., BOLD, 14.5, Align::Mid, tint(FINE, 1.), &t);
        } else if press(ui, q, &t, true) {
            if !named {
                // whoever has no name yet gets one, so that they can be found again
                let l = NAMES[self.people][!self.look.build.female as usize];
                let free: Vec<_> = l.iter().filter(|n| shelf.named(n).is_none()).collect();
                self.name = if free.is_empty() { self.rng.pick(l).to_string() } else { self.rng.pick(&free).to_string() };
                self.err.clear();
            }
            let s = self.done(0);
            self.kept.extend(shelf.keep(&s.name, s.cls(), &look_text(&s.look)));
        }
        *y += 58.;
        ui.fill(rect(x, *y, w, 1.), tint(INK, 0.18));
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn presets(&mut self, ui: &mut Ui, stage: &mut Stage, shelf: &mut Shelf, view: Rect, x: f32, y: &mut f32, w: f32) {
        note(ui, x, y, w, "Presets are kept on this computer and on this server. They follow you to your other computers, and to every server you join.");
        *y += 10.;
        let pitch = (w + 8.) / 3.;
        let (mut worn, mut gone) = (None, None);
        let now = look_text(&self.done(0).look);
        let l = shelf.list();
        for (i, p) in l.iter().enumerate() {
            let r = rect(x + (i % 3) as f32 * pitch, *y + (i / 3) as f32 * ROW, pitch - 8., CARD);
            if r.y > view.y + view.h || r.y + r.h < view.y {
                continue;
            }
            let on = p.look == now && p.class == CLASSES[self.cls].id;
            let over = ui.over(r);
            ui.panel(r, 5., tint(if on { 0x302f53 } else if over { 0xfff4d8 } else { PAPER2 }, 1.));
            let key = format!("preset.{}.{}", p.id, p.changed);
            let face = rect(r.x + r.w * 0.5 - 39., r.y + 4., 78., 78.);
            if ui.has_picture(&key) {
                ui.picture(face, &key, [0., 1., 1., 0.], [1.; 4]);
            } else {
                stage.want(&key, &attired(&hero(p)), "", 0, Shot2::Bust);
                ui.picture(face.inset(14.), "crest", [0., 0., 1., 1.], [1., 1., 1., 0.35]);
            }
            let ink = tint(if on { PAPER } else { INK }, 1.);
            // a long name is written smaller, so that all of it can be read
            let size = 14.5 * ((r.w - 10.) / ui.width(BOLD, 14.5, &p.name)).min(1.);
            ui.text(r.x + r.w * 0.5, r.y + 99., BOLD, size, Align::Mid, ink, &p.name);
            let foot = rect(r.x, r.y + 104., r.w, 22.);
            if self.sure.as_ref() == Some(&p.id) {
                ui.panel(foot, 4., tint(RED, 1.));
                ui.text(r.x + r.w * 0.5, r.y + 120., BOLD, 12.5, Align::Mid, tint(PAPER, 1.), "Really delete?");
                if ui.pressed(foot) {
                    gone = Some(p.id.clone());
                } else if ui.mouse.clicked {
                    self.sure = None;
                }
                continue;
            }
            ui.text(r.x + r.w * 0.5, r.y + 118., BODY, 12., Align::Mid, tint(if on { PAPER } else { FINE }, 1.), class(&p.class).name);
            let cross = rect(r.x + r.w - 25., r.y + 3., 22., 22.);
            if over {
                let c = tint(if ui.over(cross) { RED } else { FINE }, 1.);
                let q = cross.inset(7.);
                ui.line(&[[q.x, q.y], [q.x + q.w, q.y + q.h]], 2., c, false);
                ui.line(&[[q.x + q.w, q.y], [q.x, q.y + q.h]], 2., c, false);
            }
            if ui.pressed(cross) {
                self.sure = Some(p.id.clone());
            } else if ui.pressed(r) && !on {
                worn = Some(i);
            }
        }
        if l.is_empty() {
            note(ui, x, y, w, "None yet. Save the character you are making, or press Save as preset beside a hero you have.");
        }
        *y += l.len().div_ceil(3) as f32 * ROW;
        if let Some(i) = worn {
            let p = l[i].clone();
            self.wear(&p, shelf);
        }
        if let Some(id) = gone {
            stage.forget(ui, &format!("preset.{id}."));
            self.kept.extend(shelf.toss(&id));
            self.sure = None;
        }
    }
    /// The figure in the mirror turns into one that was kept.
    fn wear(&mut self, p: &Preset, shelf: &Shelf) {
        let s = hero(p);
        self.look = s.look;
        self.cls = CLASSES.iter().position(|c| c.id == p.class).unwrap_or(0);
        self.people = PEOPLES.iter().position(|q| q.1 == s.look.build.race).unwrap_or(0);
        // a name one has thought of oneself is left alone
        if self.name.trim().is_empty() || shelf.named(&self.name).is_some() {
            self.name = p.name.chars().take(16).collect();
        }
        (self.dyed, self.furred) = (true, true);
        (self.closet, self.mix, self.sections, self.armed) = (Default::default(), None, [0, 2], false);
        self.err.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Everybody one can become by the die comes back from the shelf the way they were put there.
    #[test]
    fn a_preset_looks_as_it_did_when_it_was_kept() {
        let (mut shelf, mut r) = (Shelf::default(), Rng::new(41));
        for (i, c) in CLASSES.iter().cycle().take(40).enumerate() {
            let mut s = Save::fresh(&format!("N{i}"), c.id, "human");
            s.look = model_of(c.id);
            s.look.build.race = PEOPLES[i % 6].1;
            s.look.extra.kin = if i % 6 == 2 { 1 + r.below(6) as u8 } else { 0 };
            (s.look.skin, s.look.tall, s.look.build.ear_length) = (hex(r.u32() & 0xffffff), r.f(), r.f());
            randomize_face(&mut s.look, &mut r);
            assert!(state(&shelf, &s) == State::New);
            let p = shelf.keep(&s.name, s.cls(), &look_text(&s.look)).unwrap();
            assert!(state(&shelf, &s) == State::Kept);
            let t = hero(&p);
            assert_eq!((look_text(&t.look), t.cls(), &t.name), (look_text(&s.look), s.cls(), &s.name));
            s.look.build.nose = 1. - s.look.build.nose;
            assert!(state(&shelf, &s) == State::Changed);
        }
    }
}
