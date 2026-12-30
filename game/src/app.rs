//! The program around the game: window, title, pages, pictures and sound.

use wire::log::put;
use crate::input::Input;
use crate::lobby::{self, Lobby, Wish};
use crate::play::assets::Assets;
use crate::play::atlas::Atlas;
use crate::play::decor::Decor;
use crate::play::hud::{Hud, Push};
use crate::play::sheet::{Desk, Done};
use crate::play::stage::{Shot2, Stage};
use crate::play::kinds::Who;
use crate::play::*;
use crate::save::*;
use crate::shelf::Shelf;
use crate::sound::{Around, Bank};
use crate::ui::*;
use crate::world::{built::*, map::*};
use ink::audio::Audio;
use ink::platform::*;
use ink::render::*;
use ink::ui::*;
use ink::*;
use std::rc::Rc;

mod canvas;
mod cover;
mod online;
mod settings;
mod voices;
use settings::Settings;
use voices::Voices;

/// A window for the workbench.
pub fn window(w: u32, h: u32) -> Window {
    canvas::open(w, h).unwrap()
}
/// How finely the picture is drawn: the middle is exactly the size of the window.
pub fn scale(fine: f32) -> f32 {
    if fine < 0.5 { lerp(0.5, 1.0, fine * 2.0) } else { lerp(1.0, 1.6, (fine - 0.5) * 2.0) }
}
#[derive(Default)]
struct FrameMeter {
    since: Option<std::time::Instant>,
    count: u32,
    fps: u32,
}
impl FrameMeter {
    fn draw(&mut self, ui: &mut Ui, corner: u8) {
        if corner == 0 { *self = Self::default(); return; }
        // Wall clock includes buffer swaps and stalls beyond the simulation dt cap.
        let now = std::time::Instant::now();
        let elapsed = now.duration_since(*self.since.get_or_insert(now)).as_secs_f32();
        if elapsed >= 0.5 {
            self.fps = (self.count as f32 / elapsed).round() as u32;
            self.count = 0;
            self.since = Some(now);
        }
        self.count += 1;
        let x = if corner % 2 == 0 { ui.w - 94. } else { 6. };
        let y = if corner >= 3 { ui.h - 31. } else { 6. };
        ui.fill(rect(x, y, 88., 25.), tint(0x101524, 0.85));
        let label = if self.fps == 0 { "… FPS".into() } else { format!("{} FPS", self.fps) };
        ui.text(x+44., y+18., BOLD, 15., Align::Mid, tint(0xffffff,1.), &label);
    }
}

struct App {
    meter: FrameMeter,
    bar: cover::Bar,
    /// What happened while everything stood still.
    late: Vec<Event>,
    sync_available: bool,
    win: Window,
    size: (u32, u32),
    r: Renderer,
    ui: Ui,
    audio: Audio,
    bank: Bank,
    voices: Voices,
    assets: Rc<Assets>,
    set: Settings,
    resolution: settings::Resolution,
    /// Seconds since the window was last asked how it lies, and which way it covers the screen when it does.
    frame_t: f32,
    whole: u8,
    setting: bool,
    tab: u8,
    /// How far down on the page with the graphics.
    leaf: settings::Scroll,
    rebind: Option<usize>,
    key_group: u8,
    save_note: &'static str,
    pace: settings::Pace,
    /// Which line of the menu in the game the keys have chosen, and whether one is on the way out to the servers.
    rung: usize,
    leaving: bool,
    stage: Stage,
    lobby: Lobby,
    /// Which line on the first page the keys have chosen.
    pick: usize,
    /// The world, made ready while one chooses a hero.
    world: Option<World>,
    play: Option<Box<Play>>,
    atlas: Atlas,
    desk: Desk,
    hud: Hud,
    decor: Option<Decor>,
    /// The page where one logs in, the server one is on, and what the game needs to know of it.
    join: Option<online::Join>,
    purse: std::sync::Arc<wire::purse::Purse>,
    /// The presets of whoever is logged in, and the file on this computer they lie in.
    shelf: Shelf,
    shelf_file: Option<std::path::PathBuf>,
    host: Option<online::Host>,
    online: Option<crate::play::online::Online>,
    /// Someone has been chosen and waits for the world to be ready around them.
    entering: Option<(Save, u32)>,
    /// The pointer moves freely, as when one has switched away from the window.
    free: bool,
    /// Why one had to leave a server.
    farewell: String,
    was: Page,
    time: f32,
    frames: u32,
    ear: Around,
    ear_t: f32,
    bird_t: f32,
    fire_t: f32,
    quit: bool,
    /// The world goes on without being drawn, for long tests.
    blind: bool,
    /// A fixed place to look from and at, for pictures of things.
    peek: Option<Camera>,
    /// A place beside the hero to look from, while they walk: how far to the side, up and ahead, and how wide.
    beside: Option<[f32; 5]>,
}
impl App {
    /// `trial` is a script that tries the game out. It has a window of its own size, whatever one has chosen.
    fn new(trial: bool) -> Result<App, String> {
        let set = Settings::read();
        let (w, h) = if trial { (1600, 900) } else { set.frame.size };
        let mut win = canvas::open(w, h)?;
        if !trial {
            win.restore(&set.frame);
        }
        let mut ui = Ui::new(fonts());
        cover::hang(&mut ui);
        cover::first(&mut ui, &mut win);
        let size = win.size();
        put("screen", &format!("{} by {}, {}, {}", size.0, size.1, if trial { "tried out" } else { ["in a window", "borderless", "fullscreen"][set.show.min(2) as usize] }, gl::driver()));
        let r = Renderer::new(size.0, size.1);
        for (name, d) in [("mira", &include_bytes!("../assets/mira.jpg")[..]), ("leon", include_bytes!("../assets/leon.jpg")), ("vesper", include_bytes!("../assets/vesper.jpg"))] {
            if let Some((w, h, px)) = jpeg::read(d) {
                ui.set_picture(name, w, h, &px);
            }
        }
        let assets = Rc::new(Assets::new());
        for u in &data::UMBRELLAS {
            let (w, h, px) = parasol_picture(u.3, u.4, u.5);
            ui.set_picture(&format!("parasol.{}", u.0), w, h, &px);
        }
        let ear = Around { inside: false, city: true, high: 0.0, water: 99.0, crowd: 0.0, wind: 0.0, rain: 0.0, roof: false, deep: false };
        let mut a = App { sync_available: false, meter: Default::default(), bar: Default::default(), late: Vec::new(), win, size, r, ui, audio: Audio::start(), bank: Bank::new(), voices: Voices::default(), assets, set, frame_t: 0.0, whole: if set.show > 0 { set.show } else { 2 }, resolution: Default::default(), setting: false, tab: 0, leaf: Default::default(), rebind: None, key_group: 0, save_note: "", pace: Default::default(), rung: 0, leaving: false, stage: Stage::default(), lobby: Lobby::default(), pick: 0, world: None, play: None, atlas: Atlas::new(Default::default()), desk: Desk::new(), hud: Hud::default(), decor: None, join: None, purse: online::purse(), shelf: Shelf::default(), shelf_file: None, host: None, online: None, entering: None, free: false, farewell: String::new(), was: Page::None, time: 0.0, frames: 0, ear, ear_t: 0.0, bird_t: 4.0, fire_t: 0.0, quit: false, blind: false, peek: None, beside: None };
        a.audio.volume(a.set.volume);
        a.bank.rehearse(&["town"]);
        if !trial {
            a.win.show(settings::shown(a.set.show));
        }
        a.sync_available = a.win.set_vsync(a.set.vsync);
        put("setting", &a.set.text().replace('\n', "; "));
        Ok(a)
    }
    fn build(&mut self) {
        if self.world.is_none() && self.play.is_none() {
            let f = fonts();
            let mut last = std::time::Instant::now();
            let w = World::new(&f[HEAD_F], &f[BODY], &mut |k| {
                // now and then is enough: every picture takes time from the world
                let dt = last.elapsed().as_secs_f32();
                if dt > 0.04 && !self.blind {
                    last = std::time::Instant::now();
                    let m = self.making(k);
                    self.meanwhile(&m, dt);
                }
            });
            self.atlas = Atlas::new(crate::play::atlas::Paint::new(&w.solids, &w.flora.city));
            self.world = Some(w);
        }
    }
    fn begin(&mut self, mut s: Save) {
        let Some(w) = self.world.take() else { return };
        if let Some(sens) = self.set.sensitivity {
            s.set("sens", sens as f64);
        }
        self.save_note = "";
        self.stage.forget(&mut self.ui, "card.");
        let mut p = Box::new(Play::new(s, w, self.assets.clone()));
        if let Some(n) = self.online.take() {
            p.connect(n);
        }
        self.play = Some(p);
        self.hud = Hud::default();
        self.desk = Desk::new();
        self.was = Page::None;
        self.free = false;
    }
    fn end(&mut self) {
        let Some(mut p) = self.play.take() else { return };
        self.bank.leave(&self.audio);
        self.voices.stop(&self.audio);
        if !p.retired {
            Self::save_game(&mut p);
        }
        if let Some(n) = p.net.as_ref().filter(|n| n.link.over.is_none()) {
            let m = cover::Wait { to: n.server.clone(), head: p.s.name.clone(), note: "Handing your hero back to the server".into(), face: None, done: 0.9 };
            self.meanwhile(&m, 0.1);
        }
        self.see_off(&mut p);
        self.decor = None;
        // the world is built anew for the next one: this one has tents, shops and felled trees in it
        for k in ["face", "figure", "mug", "bag.", "outfit."] {
            self.stage.forget(&mut self.ui, k);
        }
        self.come_back();
    }
    fn frame(&mut self, dt: f32, input: &Input) {
        self.time += dt;
        self.frames += 1;
        if input.hit.contains(&key::F11) {
            let to = if self.set.show > 0 { 0 } else { self.whole };
            self.lie(to);
        }
        self.size = self.win.size();
        let (w, h) = self.size;
        self.r.configure(self.set.graphics);
        self.r.picture = self.set.picture;
        let mut goal = self.set.goal();
        if self.play.is_none() {
            goal.target = 0;
        }
        let playing = !self.blind && self.play.as_ref().is_some_and(|p| p.open == Page::None);
        let factor = self.resolution.sample(dt, goal, playing);
        self.r.resize(w, h, factor);
        self.assets.studio.quality(self.set.graphics.surfaces);
        self.assets.studio.update(dt);
        self.ui.begin(w, h, Mouse { pos: input.pointer, down: input.buttons[0], clicked: input.pressed[0], right: input.pressed[1], wheel: input.wheel, shift: input.held.contains(&key::LSHIFT) || input.held.contains(&54) });
        if self.play.is_some() { self.game(dt, input) } else { self.front(dt, input) }
        // portraits come one at a time, so that nothing stutters
        if !self.blind {
            self.stage.work(&mut self.r, &mut self.ui, &self.assets);
            self.r.canvas(w, h);
        }
        self.meter.draw(&mut self.ui, self.set.fps);
        self.ui.end();
        if self.ui.sound {
            self.bank.play(&self.audio, "ui", self.set.interface, 0.0, 1.0);
        }
        let grab = !self.free && self.decor.is_none() && self.play.as_ref().is_some_and(|p| p.open == Page::None);
        self.win.grab(grab);
    }
    /// A window, or the whole screen.
    fn lie(&mut self, show: u8) {
        self.set.show = show;
        self.win.show(settings::shown(show));
        self.sync_available = self.win.set_vsync(self.set.vsync);
        self.set.write();
    }
    /// Remembers how the window lies on the desktop, now and then and when the game is closed.
    fn keep_frame(&mut self) {
        let f = self.win.frame();
        if f != self.set.frame {
            self.set.frame = f;
            self.set.write();
        }
    }

    // ---------- before the game ----------
    fn front(&mut self, dt: f32, input: &Input) {
        let making = self.lobby.maker.is_some();
        if !making {
            self.r.clear();
            self.r.canvas(self.size.0, self.size.1);
        }
        self.attend();
        if let Some((s, step)) = &mut self.entering {
            *step += 1;
            let step = *step;
            let (look, slot) = (lobby::attired(s), s.slot);
            let face = self.portrait(slot, &look);
            // the hero's own figure is made first, so that nobody starts as thin air
            let dressed = step > 3 && self.assets.cast(&look, 2).is_some();
            let mut m = self.making(0.);
            let drawn = self.ui.has_picture(&face) || self.seen_for(3.);
            m.face = Some(face);
            if self.world.is_some() {
                (m.note, m.done) = if dressed { ("Opening the gates".into(), 1.) } else { ("Lacing up your boots".into(), 0.8) };
            }
            self.wait(&m, dt);
            if step == 3 {
                self.build();
            }
            if dressed && drawn && self.waited() {
                let (s, _) = self.entering.take().unwrap();
                self.begin(s);
            }
            return;
        }
        if making {
            return self.mirror(dt, input);
        }
        self.bank.update(&self.audio, dt, "town", self.set.music, None);
        if self.world.is_none() {
            let m = self.making(0.);
            self.wait(&m, dt);
            // one picture is shown before the slow part begins
            if self.frames > 2 {
                self.build();
            }
            return;
        }
        if self.crossing(dt) {
            return;
        }
        // the first page has the crest and the name in a larger size, and Settings would cover half of them
        let at_home = self.join.is_none() && self.host.is_none();
        cover::front(&mut self.ui, !self.setting && !at_home, &format!("Version {}", wire::build()));
        if self.setting {
            if self.preferences(input, None) {
                self.setting = false;
            }
            return;
        }
        if let Some(j) = self.join.take() {
            self.join = self.join(j, input, dt);
            return;
        }
        if self.host.is_some() {
            match self.lobby.roster(&mut self.ui, &mut self.stage, input, &self.shelf) {
                Wish::Play(slot) => self.enter_there(slot),
                Wish::Leave => {
                    // to the list of servers, since one may want to go to another
                    self.go_home(String::new());
                    self.join = Some(online::Join::new(&self.purse));
                }
                Wish::Delete(slot) => self.drop_there(slot),
                Wish::Keep(slot) => self.keep_look(slot),
                Wish::Nothing => {}
            }
            return;
        }
        let tag = self.purse.tag();
        match cover::first_page(&mut self.ui, input, &mut self.pick, tag.as_deref(), &self.lobby.note, self.time) {
            Some(cover::First::Play) => {
                self.lobby.note.clear();
                self.join = Some(online::Join::new(&self.purse));
            }
            Some(cover::First::Settings) => self.setting = true,
            Some(cover::First::Quit) => self.quit = true,
            Some(cover::First::LogOut) => self.log_out(),
            None => {}
        }
    }
    fn mirror(&mut self, dt: f32, input: &Input) {
        self.bank.update(&self.audio, dt, "town", self.set.music, None);
        let Some(mut m) = self.lobby.maker.take() else { return };
        m.stand(&self.assets, input, lobby::Maker::covers(self.ui.mouse.pos,self.ui.w), dt);
        let cam = m.camera(self.ui.w / self.ui.h);
        let mut e = m.env();
        e.ink = self.set.ink * 2.0;
        self.r.frame(&cam, &e, &m.scene(&self.assets, cam.eye));
        let step = m.panel(&mut self.ui, &mut self.stage, input, &mut self.shelf);
        self.shelve(std::mem::take(&mut m.kept));
        match step {
            None => self.lobby.maker = Some(m),
            Some(false) => {}
            // whoever has made a hero wants to be one, and not to look at a list
            Some(true) => self.make_there(m),
        }
    }

    // ---------- the game ----------
    fn game(&mut self, dt: f32, input: &Input) {
        let mut p = self.play.take().unwrap();
        if input.lost && p.open == Page::None && self.decor.is_none() && p.fallen == 0.0 {
            p.open = Page::Menu;
        }
        p.bindings = self.set.bindings;
        p.graphics = self.set.graphics;
        p.comfort = self.set.comfort();
        p.aspect = self.size.0.max(1) as f32 / self.size.1.max(1) as f32 * if p.split && self.decor.is_none() { 0.5 } else { 1. };
        p.w.flora.lod = p.graphics.trees;
        (p.w.flora.spread, p.w.flora.density, p.w.flora.reach) = (p.graphics.grass, p.graphics.density, p.graphics.woods());
        p.w.ground.far = p.graphics.tiles();
        p.w.flora.quality = p.graphics.surfaces;
        p.w.ground.quality = p.graphics.surfaces;
        let mut adjusted;
        let input = if self.set.invert {
            adjusted = input.clone();
            adjusted.look[1] *= -1.;
            &adjusted
        } else {
            input
        };
        // while one writes to the others, the keys are only letters
        let may = p.open == Page::None && self.decor.is_none() && p.fallen == 0.0;
        let quiet;
        let input = if p.net.as_mut().is_some_and(|n| n.write(input, may)) {
            quiet = Input { pointer: input.pointer, ..Default::default() };
            &quiet
        } else {
            input
        };
        if self.decor.is_none() {
            p.control(&p.bindings.map(input), dt);
        }
        // one can speak while a page is open, but not while one writes on it
        let may = self.decor.is_none() && p.fallen == 0.0 && self.desk.typing.is_none() && p.net.as_ref().is_some_and(|n| n.typing.is_none());
        let held = p.bindings.map(input).held.contains(&voices::TALK);
        self.voices.update(&mut p, held, may, &self.set, &self.audio, dt);
        let halt = matches!(p.open, Page::Menu | Page::Settings | Page::Leave | Page::Exit | Page::Retire | Page::Crystal(_) | Page::Legend(_));
        // nobody can stop the time for everybody else
        if !halt || p.net.is_some() {
            p.update(dt);
        }
        if let Some(why) = p.net.as_ref().and_then(|n| n.link.over.clone()) {
            if p.fallen > 0.0 || p.retired {
                p.net = None;
            } else {
                self.farewell = why;
                p.quit = true;
            }
        }
        p.look(dt);
        p.aim();
        p.reach_out();
        self.noise(&mut p, dt);
        if let Page::Decor(l) = p.open {
            p.open = Page::None;
            p.trail.clear();
            self.decor = Some(Decor::new(&p, l));
        }
        if let Some(mut d) = self.decor.take() {
            if d.update(&mut p, &mut self.ui, &mut self.stage, input, dt) {
                self.decor = Some(d);
            }
        }
        if !self.blind {
            self.draw(&mut p, input, dt);
        }
        // The exit dialogue has already saved or explicitly discarded the changes.
        if self.quit {
            // a server has to be told that one leaves
            if p.net.is_some() {
                self.play = Some(p);
                self.end();
            }
            return;
        }
        if p.quit {
            self.play = Some(p);
            return self.end();
        }
        self.play = Some(p);
    }
    fn draw(&mut self, p: &mut Play, input: &Input, dt: f32) {
        let mut env = p.env();
        env.ink = self.set.ink * 2.0;
        let cam = Camera { eye: p.view.cam.eye, to: p.view.cam.to, fov: p.view.cam.fov };
        if let Some([x, y, z, fov, up]) = self.beside {
            let h = &p.men[0];
            let q = Quat::axis(Vec3::Y, h.yaw);
            let to = h.pos + Vec3::Y * up;
            self.peek = Some(Camera { eye: h.pos + q.rot(v3(x, y, z)), to, fov });
        }
        if let Some(c) = &self.peek {
            let cam = Camera { eye: c.eye, to: c.to, fov: c.fov };
            self.r.frame(&cam, &env, &p.scene_for(&cam, env.sun, None));
            return;
        }
        if p.split && self.decor.is_none() {
            self.r.frame_half(false, &cam, &env, &p.scene_for(&cam, env.sun, None));
            let v = &p.view2.cam;
            let cam = Camera { eye: v.eye, to: v.to, fov: v.fov };
            let focus = p.buddy.and_then(|id| p.men.iter().find(|m| m.id == id)).map(|b| b.pos);
            let s = p.scene_for(&cam, env.sun, focus);
            self.r.frame_half(true, &cam, &p.env2(&env), &s);
        } else {
            self.r.frame(&cam, &env, &p.scene_for(&cam, env.sun, None));
        }
        if self.decor.is_some() {
            return;
        }
        // A modal gets the pointer before the HUD so clicks cannot activate a quick slot.
        if matches!(p.open, Page::Menu | Page::Settings | Page::Leave | Page::Exit) {
            self.free = false;
            let fresh = self.was == Page::None;
            if fresh {
                self.save_note = "";
                self.desk.closed();
            }
            self.was = p.open.clone();
            self.pause(p, input, fresh);
            if p.open == Page::None { self.was = Page::None; }
            return;
        }
        let me = fighter::attire(&p.men[0].look, p.men[0].cls.id, if p.men[0].bare[1] {0} else {p.men[0].tiers[1]});
        let mut bare = me;
        bare.extra.helm = false;
        self.stage.want("face", &bare, "", 0, Shot2::Bust);
        self.atlas.homes(p.homes.mark, || p.homes.standing());
        self.atlas.update(&mut self.ui, p.men[0].pos, p.deep.as_ref());
        self.hud.sheet = self.atlas.sheet;
        match self.hud.draw(&mut self.ui, p, dt, self.free) {
            Push::Go(q) => {
                p.go(q);
                if p.open == Page::Menu { self.save_note = ""; }
            }
            Push::Quick(i) => p.quick(i),
            Push::Camp => p.open = Page::Camp,
            Push::Brolly => {
                let on = !p.s.on("brolly");
                p.s.set("brolly", on as u32 as f64);
            }
            Push::Lock => self.free = false,
            Push::Nothing => {}
        }
        if let Some(n) = p.net.as_ref().filter(|_| p.open == Page::None && p.eyelids() >= 1.0 && p.fallen == 0.0 && p.black <= 0.0) {
            n.draw(&mut self.ui, input.held.contains(&key::TAB), self.time);
        }
        self.voices.draw(&mut self.ui, p, self.time);
        if p.open == Page::None {
            if self.was != Page::None {
                self.desk.closed();
                self.was = Page::None;
            }
            return;
        }
        self.free = false;
        if matches!(p.open, Page::Stats | Page::Bag | Page::Legend(_)) {
            self.stage.want("figure", &me, if p.men[0].bare[0] { "" } else { p.men[0].cls.id }, p.men[0].tiers[0], Shot2::Figure);
        }
        if p.open==Page::Bag {
            for c in p.closet().into_iter().filter(|c|c.place()=="Outfit"){
                let id=c.key();
                let key=format!("bag.{id}");
                if !self.ui.has_picture(&key){
                    let pixels=crate::actors::fitting::swatch(&id,fighter::uniform(p.men[0].cls.id),hex(c.colour));
                    self.ui.set_picture(&key,96,96,&pixels);
                }
            }
        }
        if p.open == Page::Draper {
            p.fitting(&mut self.stage, &self.ui);
        }
        if let Some(f) = p.host_folk() {
            self.stage.want("mug", &f.look.clone(), "", 0, Shot2::Bust);
        }
        // the letter one came in with does not close the page again at once
        let fresh = std::mem::discriminant(&self.was) == std::mem::discriminant(&Page::None);
        if self.was != p.open {
            self.was = p.open.clone();
        }
        let mapped = p.bindings.map(input);
        let hit = |k: u16| mapped.hit.contains(&k);
        if let Some((name, text)) = self.desk.write(input, if self.desk.typing.as_deref() == Some(panels::SAY) { 120 } else { 24 }) {
            self.wrote(p, &name, text);
        } else if self.desk.typing.is_none() && !fresh {
            let must = matches!(p.open, Page::Crystal(_) | Page::Legend(_));
            if hit(key::ESC) && !must {
                if p.open == Page::Retire { p.back(); } else { p.close(); }
                self.free = false;
            } else if hit(key::BACKSPACE) && !p.trail.is_empty() {
                p.back();
            }
            for (k, page) in [(key::I, Page::Stats), (key::K, Page::Skills), (key::N, Page::Spells), (key::B, Page::Bag), (key::J, Page::Journal), (key::P, Page::Party), (key::M, Page::Map), (key::C, Page::Camp), (key::L, Page::Build)] {
                if hit(k) && !must && p.open != Page::None {
                    if p.open == page { p.close() } else { p.turn_to(page) }
                    p.snd("page", None, 0.7);
                }
            }
        }
        let (Some(s), Some(twin)) = (p.sheet(), p.sheet()) else { return };
        p.voiced(&s);
        let more = !p.trail.is_empty();
        let done = self.desk.show(&mut self.ui, s, p, &mut self.atlas, more, dt, twin);
        match done {
            Done::Nothing => {}
            Done::Back => p.back(),
            Done::Close => p.close(),
            Done::Tab(i) => {
                p.snd("page", None, 0.7);
                p.turn_to(Play::tab_page(i));
            }
            Done::Do(f) => f(p),
            Done::Slide(f, v) => f(p, v),
            Done::Travel(i) => p.travel_by_map(i),
            Done::Wrote(name, text) => self.wrote(p, &name, text),
        }
    }
    /// Something was written on a page: so far only the name of a shop.
    fn wrote(&mut self, p: &mut Play, name: &str, text: String) {
        if let (Page::Lot(l), "Name") = (&p.open, name) {
            let k = format!("{}.name", Play::lot_key(*l));
            p.s.say(&k, &text);
            p.store();
        }
        if name == panels::SAY {
            if let (Some(id), false) = (p.host_folk().map(|f| f.c.id), text.is_empty()) {
                p.spoken(id, &text);
            }
            return;
        }
        if (&p.open, name) == (&Page::Build, "Family") {
            p.s.say("family", &lore::names::family(&text).unwrap_or(text));
            p.store();
        }
    }

    // ---------- what is heard ----------
    fn noise(&mut self, p: &mut Play, dt: f32) {
        let me = p.men[0].pos;
        let yaw = p.view.yaw;
        // how loud and from which side
        let place = |at: Option<Vec3>, reach: f32| {
            let Some(q) = at else { return Some((1.0, 0.0)) };
            let d = q - me;
            let far = d.flat();
            let k = 1.0 / (1.0 + (far / reach).powi(2));
            (k > 0.03).then(|| (k, ((-d.x * yaw.cos() + d.z * yaw.sin()) / (far + 6.0)).clamp(-1.0, 1.0) * 0.8))
        };
        for (n, at, k, rate) in std::mem::take(&mut p.out) {
            if let Some((g, pan)) = place(at, 13.0) {
                self.bank.play(&self.audio, n, g * k * self.set.effects, pan, rate);
            }
        }
        for (who, what, at, size) in std::mem::take(&mut p.cries) {
            let big = who == "dragon";
            if let Some((g, pan)) = place(Some(at), if big { 34.0 } else { 13.0 }) {
                let k = if !big { 1.0 } else { match what { "snore" => 0.9, "growl" => 1.45, "chuff" => 1.27, "yawn" => 1.45, _ => 2.1 } };
                self.bank.cry(&self.audio, who, what, g * k * self.set.effects, pan, size);
            }
        }
        self.ear_t -= dt;
        if self.ear_t < 0.0 {
            self.ear_t = 0.7;
            let deep = p.below(me);
            let inside = indoors(me.x, me.z).is_some();
            let city = in_city(me.x, me.z, 0.0);
            let mut water = 99.0f32;
            if !deep {
                for i in 0..12 {
                    for r in [4.0, 10.0, 18.0] {
                        let q = me + Vec3::heading(i as f32 / 12.0 * TAU) * r;
                        if r < water && p.w.solids.flooded(q.x, q.z, 0.0) {
                            water = r;
                        }
                    }
                }
                if city {
                    water = water.min((me - v3(PLAZA[0], 0., PLAZA[1])).flat() - 2.0);
                }
            }
            let crowd = p.folk.iter().filter(|f| f.c.active && !f.c.dead && (f.c.pos - me).flat() < 24.0).count() as f32;
            self.ear = Around { inside, city, high: ((me.y - 10.0) / 45.0).clamp(0.0, 1.0), water: water.max(0.0), crowd, wind: p.wind.flat(), rain: p.sky.rain, roof: inside || p.men[0].umbrella.is_some(), deep };
        }
        self.bank.update(&self.audio, dt, "", self.set.music, Some(&self.ear));
        let l: Vec<crate::sound::Heard> = p.concert().into_iter().filter_map(|(who, tune, at, q, room)| {
            let (g, pan) = place(Some(q), 9.0)?;
            // walls take most of it
            let k = if room { 1.0 } else { 0.16 };
            (g > 0.055).then(|| (who, tune, at, (g - 0.05) * k * 1.5 * self.set.music, pan))
        }).collect();
        self.bank.listen(&self.audio, dt, &l);
        // single voices from the world itself
        let r = |a: f32, b: f32| lerp(a, b, ((self.time * 77.7).sin() * 43758.5).fract().abs());
        self.fire_t -= dt;
        if self.fire_t < 0.0 {
            self.fire_t = r(0.25, 0.7);
            if let Some((q, _)) = p.fires().find(|f| (f.0 - me).flat() < 12.0) {
                if let Some((g, pan)) = place(Some(q), 13.0) {
                    self.bank.play(&self.audio, "crackle", g * 0.7 * self.set.effects, pan, 1.0);
                }
            }
        }
        self.bird_t -= dt;
        if self.bird_t < 0.0 && !self.ear.inside && !self.ear.deep && self.ear.rain < 0.4 && self.ear.high < 0.7 {
            let night = p.night > 0.5;
            self.bird_t = if night { r(80.0, 170.0) } else { r(1.2, if self.ear.city { 7.0 } else { 5.0 }) };
            if night && self.ear.city { return; }
            let sea = self.ear.water < 20.0 && !self.ear.city && r(0.0, 1.0) < 0.6;
            let pan = r(-0.7, 0.7);
            self.bank.play(&self.audio, if sea { "gull" } else if night { "owl" } else { "bird" }, (if night { 0.12 } else { r(0.2, 0.7) }) * self.set.effects, pan, r(0.94, 1.06));
        }
    }
}
/// An umbrella seen from above, for the shop.
fn parasol_picture(a: u32, b: u32, motif: &str) -> (u32, u32, Vec<u8>) {
    let n = 104u32;
    let mut px = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let (u, v) = ((x as f32 + 0.5) / n as f32 * 2.0 - 1.0, (y as f32 + 0.5) / n as f32 * 2.0 - 1.0);
            let r = u.hypot(v);
            let t = (u.atan2(v) / TAU * 16.0).rem_euclid(1.0);
            let rib = (t - 0.5).abs() < 0.045 / r.max(0.15);
            let second = hex(if b == 0 { 0xd9a441 } else { b });
            let k = (u.atan2(v) / TAU * 8.0).rem_euclid(1.0) - 0.5;
            let on = match motif {
                "wave" => (r - 0.62 - 0.05 * (k * TAU * 2.0).sin()).abs() < 0.035 || (r - 0.46 - 0.05 * (k * TAU * 2.0).sin()).abs() < 0.022,
                "flower" => { let (x, y) = (k * r * 0.785 * 2.0, r - 0.62); let q = x.hypot(y); q < 0.10 + 0.035 * (y.atan2(x) * 5.0).cos() && q > 0.03 }
                "leaf" => { let (x, y) = (k * r * 1.57, r - 0.60); (x * 3.2).hypot(y) < 0.17 }
                "crane" => { let (x, y) = (k * r * 1.57, r - 0.62); (y + x.abs() * 0.7).abs() < 0.035 && x.abs() < 0.17 || x.abs() < 0.02 && y.abs() < 0.10 }
                _ => (0.62..0.76).contains(&r),
            };
            let col = if !(0.08..=0.95).contains(&r) { second } else if on { if motif == "flower" { hex(0xfff2f4) } else { second } } else if rib { hex(a).lit(0.72) } else { hex(a).lit(0.92 + 0.16 * t) };
            px.extend([col.0, col.1, col.2, 255]);
        }
    }
    (n, n, px)
}
/// Keeps it going: one picture after another, and what they cost.
struct Heart {
    last: std::time::Instant,
    even: settings::Even,
    pulse: crate::diary::Pulse,
    last_one: crate::diary::Beat,
}
impl Heart {
    fn new() -> Heart {
        Heart { last: std::time::Instant::now(), even: Default::default(), pulse: Default::default(), last_one: Default::default() }
    }
    fn beat(&mut self, a: &mut App, input: &Input, say: impl Fn(&str, &str)) {
        let now = std::time::Instant::now();
        let dt = (now - self.last).as_secs_f32();
        self.last = now;
        self.last_one.whole = dt;
        for (k, l) in self.pulse.beat(self.last_one, a.set.closely, gl::memory) {
            let made = [(a.assets.studio.waiting() > 0).then(|| format!("figures ({})", a.assets.studio.waiting())), a.stage.busy().then(|| "land".into())].into_iter().flatten().collect::<Vec<_>>();
            let made = if made.is_empty() { String::new() } else { format!(" Being made meanwhile: {}.", made.join(" and ")) };
            say(k, &format!("{l}.{made} {}", a.play.as_ref().map_or("On the front page".to_string(), |p| p.bearings())));
        }
        a.frame(self.even.step(dt), input);
        if a.set.show > 0 {
            a.whole = a.set.show;
        }
        a.frame_t += dt;
        if a.frame_t > 2.0 {
            a.frame_t = 0.0;
            canvas::well();
            a.keep_frame();
        }
        let worked = now.elapsed().as_secs_f32();
        a.win.swap();
        self.last_one = crate::diary::Beat { whole: 0.0, work: worked, show: now.elapsed().as_secs_f32() - worked, card: gl::took().map(|t| t / 1000.0), asked: gl::tally() };
        // nobody needs a thousand pictures a second of the front page, and the card gets as hot as in the world
        a.pace.hold(if a.set.limit == 0 && a.play.is_none() { 120 } else { a.set.limit });
    }
}
/// When the graphics driver has given up. Whether whoever plays is told.
pub fn lost(told: bool) {
    canvas::lost(told);
}
pub fn run() {
    let mut a = match App::new(false) {
        Ok(a) => a,
        Err(e) => {
            // there is no window yet, and perhaps nobody reads what is printed
            ink::platform::tell("Eldoria could not start", &format!("{e}.\n\nEldoria draws with Vulkan 1.3. A newer driver for the graphics card usually helps."));
            panic!("Eldoria could not start: {e}")
        }
    };
    introduce("Eldoria", "A hand-inked adventure", crate::ICON);
    let mut input = Input::default();
    let mut ev = Vec::new();
    let mut heart = Heart::new();
    while !a.quit && !input.close {
        ev.clear();
        ev.append(&mut a.late);
        a.win.poll(&mut ev);
        input.take(&ev);
        heart.beat(&mut a, &input, put);
    }
    a.keep_frame();
    a.end();
    canvas::close();
    put("game", "closed");
}
/// Plays by itself from a list of instructions and takes pictures along the way, for testing.
pub fn demo(script: &str) {
    let mut a = App::new(true).unwrap();
    let mut input = Input::default();
    let mut ev = Vec::new();
    let mut held: Vec<Event> = Vec::new();
    let code = |s: &str| match s {
        "W" => key::W, "A" => key::A, "S" => key::S, "D" => key::D, "E" => key::E, "F" => key::F, "Z" => key::Z, "X" => key::X, "C" => key::C, "M" => key::M,
        "R" => key::R, "G" => key::G, "V" => key::V, "T" => key::T, "Q" => key::Q, "Y" => key::Y, "U" => key::U, "O" => key::O, "I" => key::I, "K" => key::K, "B" => key::B, "J" => key::J, "P" => key::P,
        "0" => 11, "H" => 35, "1" => key::N1, "5" => key::N5, "6" => key::N6, "7" => key::N7, "9" => key::N9,
        "SPACE" => key::SPACE, "ALT" => key::ALT, "CTRL" => 29, "SHIFT" => key::LSHIFT, "ESC" => key::ESC, "UP" => key::UP, "DOWN" => key::DOWN, "L" => key::L, "RIGHT" => key::RIGHT, "LEFT" => key::LEFT, "ENTER" => key::ENTER, "BACK" => key::BACKSPACE, "TAB" => key::TAB,
        _ => panic!("no key {s}"),
    };
    let text = std::fs::read_to_string(script).unwrap();
    let mut sample = Vec::new();
    let mut worst = (0.0f32, 0u32, 0.0f32);
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let w: Vec<&str> = l.split(' ').collect();
        let n = |i: usize| w[i].parse::<f32>().unwrap_or_else(|_| panic!("a number in {l}"));
        let mut frames = 1;
        let mut fire: Vec<Event> = std::mem::take(&mut held);
        match w[0] {
            "preset" => {
                a.set.choose(n(1) as u8);
            }
            "setting" => {
                // a line as it would stand in settings.txt
                a.set = a.set.with(&w[1..].join(" "));
                println!("{} {}", w[1], w[2]);
            }
            "measure" => {
                if !sample.is_empty() {
                    sample.sort_by(f32::total_cmp);
                    let ms=|q:usize| sample[(sample.len()-1)*q/100]*1000.;
                    println!("{} frames, median {:.2}, p95 {:.2}, p99 {:.2}, max {:.2} ms including swap",sample.len(),ms(50),ms(95),ms(99),ms(100));
                    sample.clear();
                }
                continue;
            }
            "wait" => frames = (n(1) * 30.0) as usize,
            "hold" => fire.push(Event::Key(code(w[1]), true)),
            "free" => fire.push(Event::Key(code(w[1]), false)),
            "press" => {
                fire.push(Event::Key(code(w[1]), true));
                held.push(Event::Key(code(w[1]), false));
            }
            "look" => fire.push(Event::Look(n(1), n(2))),
            "wheel" => fire.push(Event::Wheel(n(1))),
            "button" => fire.push(Event::Button(n(1) as u8, n(2) == 1.0)),
            "click" => {
                fire.push(Event::Button(0, true));
                held.push(Event::Button(0, false));
            }
            "at" | "move" => {
                // in the units of the interface
                let k = a.size.1 as f32 / HIGH;
                fire.push(Event::Pointer(n(1) * k, n(2) * k));
                if w[0] == "at" {
                    fire.push(Event::Button(0, true));
                    held.push(Event::Button(0, false));
                }
            }
            "type" => w[1..].join(" ").chars().for_each(|c| fire.push(Event::Char(c))),
            "ready" => {
                // the world, and every figure somebody waits for
                a.frame(0.01, &input);
                a.win.swap();
                a.frame(0.01, &input);
                a.win.swap();
                a.build();
                let t = std::time::Instant::now();
                while (a.assets.studio.waiting() > 0 || a.stage.busy()) && t.elapsed().as_secs() < 90 {
                    input.take(&[]);
                    a.frame(0.02, &input);
                    a.win.swap();
                    std::thread::sleep(std::time::Duration::from_millis(3));
                }
            }
            "online" => {
                // address, account, class, people, name, and perhaps the server's password
                a.straight_in(w[1], w[2], w[3], w[4], w[5], w.get(6).unwrap_or(&""));
            }
            "leave" => {
                a.play.as_mut().unwrap().quit = true;
                a.frame(0.01, &input);
                println!("{}", a.roll_call());
                continue;
            }
            "heroes" => {
                println!("{}", a.roll_call());
                continue;
            }
            "with" => {
                // something one does with others, or where others see it
                println!("{}", a.play.as_mut().unwrap().try_out(&w[1..]));
                continue;
            }
            "chat" => {
                let n = a.play.as_ref().unwrap().net.as_ref().unwrap();
                n.link.say(wire::Say::Chat { text: w[1..].join(" ") });
            }
            "sync" => {
                // plays on in real time for so many seconds, without pictures
                a.blind = true;
                let t = std::time::Instant::now();
                while t.elapsed().as_secs_f32() < n(1) {
                    input.take(&std::mem::take(&mut fire));
                    a.frame(1.0 / 30.0, &input);
                    std::thread::sleep(std::time::Duration::from_millis(33));
                }
                a.blind = false;
                continue;
            }
            "live" => {
                // the way it goes for somebody who plays, with every picture shown, and tells what would stand in the log
                let (t, mut heart) = (std::time::Instant::now(), Heart::new());
                while t.elapsed().as_secs_f32() < n(1) {
                    input.take(&std::mem::take(&mut fire));
                    heart.beat(&mut a, &input, |k, l| println!("{k:<8}{l}"));
                }
                continue;
            }
            "until" => {
                // plays on until something is so, or for so many seconds at most
                a.blind = true;
                let t = std::time::Instant::now();
                while t.elapsed().as_secs_f32() < n(2) && !a.play.as_ref().unwrap().is_so(w[1]) {
                    input.take(&std::mem::take(&mut fire));
                    a.frame(1.0 / 30.0, &input);
                    std::thread::sleep(std::time::Duration::from_millis(33));
                }
                a.blind = false;
                continue;
            }
            "others" => {
                println!("{}", a.play.as_ref().unwrap().summary());
                continue;
            }
            "mirror" => {
                // people, f or m, which page, which part of it, and how the figure stands
                let mut m = lobby::Maker::open_at(w[1], w[2] == "f", n(3) as usize, n(4) as u8);
                m.pose = w.get(5).map_or(0, |v| v.parse().unwrap());
                a.lobby.maker = Some(Box::new(m));
            }
            "new" => {
                // class, people, name
                a.build();
                let mut s = Save::fresh(w[3], w[1], w[2]);
                s.slot = 11;
                s.look = lobby::model_of(kinds::class(w[1]).id);
                if let Some(person) = lobby::PEOPLES.iter().find(|p| p.0 == w[2]) {
                    s.look.build.race = person.1;
                }
                s.set("born", 1.0);
                a.begin(s);
            }
            "go" => {
                // x z yaw, and perhaps hour and pitch
                let p = a.play.as_mut().unwrap();
                p.place(0, n(1), n(2));
                p.view.yaw = n(3);
                p.men[0].yaw = n(3);
                if w.len() > 4 {
                    p.s.set("clock", ((n(4) as f64 - 7.0) / 24.0).rem_euclid(1.0));
                    p.night = needs::night(p.s.f("clock"));
                }
                p.view.pitch = w.get(5).map_or(-0.2, |v| v.parse().unwrap());
                p.arrive();
            }
            // in front of whoever is nearest and stands still, or has that name, so many metres off
            "meet" => {
                let p = a.play.as_mut().unwrap();
                let me = p.men[0].pos;
                let near = p.folk.iter().filter(|f| f.c.active && !f.c.dead && !f.hidden() && w.get(2).map_or(f.vel.flat() < 0.05 && f.d.shop.is_empty() && indoors_at(f.c.pos).is_none(), |n| f.c.name == *n)).min_by(|a, b| (a.c.pos - me).len().total_cmp(&(b.c.pos - me).len()));
                let (q, dir) = near.map(|f| (f.c.pos, Vec3::heading(f.c.yaw))).expect("nobody is here");
                let at = q + dir * n(1);
                p.place(0, at.x, at.z);
                let yaw = (q - at).yaw();
                (p.men[0].yaw, p.view.yaw, p.view.pitch) = (yaw, yaw, -0.05);
            }
            // into the face of a hero, by name, from so far away
            "face" => {
                let p = a.play.as_ref().unwrap();
                if let Some(f) = p.men.iter().find(|f| f.name == w[1]) {
                    let to = f.pos + v3(0., 1.56 * f.look.tall.mul_add(0.16, 0.92), 0.);
                    a.peek = Some(Camera { eye: to + Vec3::heading(f.yaw + 0.35) * w.get(2).map_or(1.0, |v| v.parse().unwrap()), to, fov: 0.5 });
                }
            }
            // a town is attacked by one of the hosts, and the bell rang so many seconds ago
            "siege" => {
                let p = a.play.as_mut().unwrap();
                let s = p.attacked(n(1) as usize, n(2) as usize, n(3) as f64).expect("nobody comes there");
                println!("{} of {} by the road from {}, to the gate at {:?}", s.n, s.host().many, lore::routes::name(s.from), s.gate());
            }
            // orcs settled here so many days ago, and were driven out some days after that: x z turn days empty
            "tribe" => {
                let p = a.play.as_mut().unwrap();
                if !tribe::ground(n(1), n(2)) { println!("nobody would settle there"); }
                let t = p.settled(0, n(1), n(2), n(3), n(4) as f64, n(5) as f64);
                println!("{} at {} {}, {} live there", t.name(), t.x, t.z, t.crew());
            }
            // from so far in front of one of those who attack it, with a sack or without
            "raider" => {
                a.play.as_mut().unwrap().studied = true;
                let p = a.play.as_ref().unwrap();
                match p.foes.iter().filter(|f| !f.c.dead && f.raid.as_ref().is_some_and(|r| r.sack == (n(1) > 0.0))).map(|f| (f.c.pos, f.c.yaw)).next() {
                    Some((q, y)) => {
                        let to = q + v3(0., 1.0, 0.);
                        a.peek = Some(Camera { eye: to + Vec3::heading(y + n(3)) * n(2) + v3(0., 0.8, 0.), to, fov: 0.7 });
                    }
                    None => println!("nobody like that is there"),
                }
            }
            // said to whoever one looks at
            "ask" => {
                let p = a.play.as_mut().unwrap();
                let id = p.looked_at().expect("nobody to say it to");
                p.spoken(id, &w[1..].join(" "));
            }
            // to the upper floor of the house one stands in
            "up" => {
                let p = a.play.as_mut().unwrap();
                let q = p.men[0].pos;
                if let Some(y) = p.w.solids.house(q.x, q.z).map(|l| l.floor(q.x, q.z)) { p.men[0].pos.y = y; }
            }
            "set" => a.play.as_mut().unwrap().s.set(w[1], n(2) as f64),
            "word" => a.play.as_mut().unwrap().s.say(w[1], w[2]),
            "open" => {
                let p = a.play.as_mut().unwrap();
                p.open = match w[1] {
                    "stats" => Page::Stats, "skills" => Page::Skills, "spells" => Page::Spells, "bag" => Page::Bag, "journal" => Page::Journal, "party" => Page::Party, "map" => Page::Map, "menu" => Page::Menu,
                    "board" => Page::Board, "reception" => Page::Reception, "maps" => Page::Maps, "master" => Page::Master, "tomes" => Page::Tomes, "trainer" => Page::Trainer,
                    "weapons" => Page::Smithy(true), "armour" => Page::Smithy(false), "inn" => Page::Lodge, "kitchen" => Page::Kitchen, "arena" => Page::Arena, "stable" => Page::Stable, "camp" => Page::Camp,
                    "draper" => Page::Draper, "angler" => Page::Angler, "brew" => Page::Brew, "forge" => Page::Forge(0, true), "lot" => Page::Lot(0), "decor" => Page::Decor(0), "steward" => Page::Steward,
                    "guild" => Page::Trade("guild", "The Guild counter".into(), "“Anything.”".into(), true), "food" => Page::Trade("kitchen", "The kitchen".into(), "“Fresh.”".into(), false),
                    "crystal" => { let g = p.birth(); Page::Crystal(g) }
                    "store" => p.shop_page("store"),
                    "legend" => Page::Legend("a goose".into()), "wyrm" => Page::Wyrm(4, "Well?".into()), "guard" => Page::Guard, "broker" => Page::Broker,
                    "build" => Page::Build, "plot" => Page::Plot(0),
                    q => panic!("no page {q}"),
                };
            }
            "chart" => {
                a.play.as_mut().unwrap().chart.reveal(0.0, 0.0, 9999.0);
            }
            "shut" => a.play.as_mut().unwrap().close(),
            "rent" => {
                a.play.as_mut().unwrap().rent(n(1) as usize);
            }
            "deep" => a.play.as_mut().unwrap().enter(n(1) as usize, n(2) as usize),
            "gate" => {
                // before the way down into a dungeon, so many metres from it, and perhaps to one side
                let p = a.play.as_mut().unwrap();
                let (door, out, _) = p.gate(n(1) as usize);
                let d = (door - out).norm();
                let at = door - d * n(2) + d.cross(Vec3::Y) * w.get(3).map_or(0.0, |v| v.parse().unwrap());
                println!("door {door:?} out {out:?}");
                p.place(0, at.x, at.z);
                let yaw = (door + d - at).yaw();
                (p.men[0].yaw, p.view.yaw, p.view.pitch) = (yaw, yaw, -0.12);
                p.arrive();
            }
            // on some stairs: which, at which end (0 or 1), where on them, and which way one looks, in degrees and up or down
            "stairs" => {
                let p = a.play.as_mut().unwrap();
                p.stand_on(n(1) as usize, n(2) > 0.5, [n(3), n(4)], n(5).to_radians());
                p.view.pitch = n(6);
            }
            "over" => {
                a.play.as_mut().unwrap().over();
                continue;
            }
            "god" => a.play.as_mut().unwrap().god = true,
            "learn" => {
                let p = a.play.as_mut().unwrap();
                let c = p.men[0].cls.id;
                for t in data::LIBRARY.iter().filter(|t| t.cls == c) {
                    p.s.set(&format!("learned.{}", t.id), 1.0);
                    if let Some(k) = t.slots.iter().find(|k| p.s.word(&format!("slot.{c}.{k}")).is_empty()) {
                        p.s.say(&format!("slot.{c}.{k}"), t.id);
                    }
                }
                p.refit();
            }
            "cast" => {
                // a skill, how long to wait and where to put the picture
                let p = a.play.as_mut().unwrap();
                let c = p.men[0].cls.id;
                let t = data::LIBRARY.iter().find(|t| t.id == w[1]).unwrap_or_else(|| panic!("no skill {}", w[1]));
                p.s.set(&format!("learned.{}", t.id), 1.0);
                let slot = if t.slots.contains(&"x") { "x" } else { t.slots[0] };
                p.s.say(&format!("slot.{c}.{slot}"), t.id);
                p.refit();
                let h = &mut p.men[0];
                h.cd.clear();
                h.action = None;
                (h.res, h.life, h.stun) = (h.pool, h.max, 0.0);
                p.god = true;
                let down = |on| match slot { "rmb" => Event::Button(1, on), "q" => Event::Key(key::Q, on), _ => Event::Key(key::X, on) };
                a.blind = true;
                for i in 0..(n(2) * 30.0) as usize {
                    input.take(&match i { 0 => vec![down(true)], 8 => vec![down(false)], _ => vec![] });
                    a.frame(1.0 / 30.0, &input);
                }
                a.blind = false;
                input.take(&[down(false)]);
                a.frame(0.01, &input);
                a.frame(0.001, &input);
                crate::lab::shot(w[3], a.size.0, a.size.1);
                continue;
            }
            "hall" => {
                // into the hall of the guardian
                let p = a.play.as_mut().unwrap();
                let h = p.deep.as_ref().unwrap().hall;
                p.place(0, (h[0] + h[1]) / 2.0, h[2] + 11.0 + n(1));
                (p.men[0].yaw, p.view.yaw, p.view.pitch) = (PI, PI, -0.15);
                p.arrive();
                continue;
            }
            "line" => {
                // all kinds side by side, standing still
                let p = a.play.as_mut().unwrap();
                p.foes.clear();
                let m = w.len() - 2;
                for (i, k) in w[2..].iter().enumerate() {
                    let q = p.men[0].front(n(1), (i as f32 - (m as f32 - 1.0) / 2.0) * n(1) * 0.42);
                    let j = p.spawn(Box::leak(k.to_string().into_boxed_str()), q.x, q.z, 0);
                    let f = &mut p.foes[j].c;
                    (f.active, f.yaw, f.st.stun) = (true, p.men[0].yaw + PI, 9.0);
                }
            }
            "wyrm" => {
                // before a dragon, and in a fight with it if asked
                let p = a.play.as_mut().unwrap();
                let (k, far) = (n(1) as usize, n(2));
                let at = p.drake_of(k).unwrap().1.c.pos;
                p.place(0, at.x, at.z + far);
                (p.men[0].yaw, p.view.yaw, p.view.pitch) = (PI, PI, -0.02);
                p.arrive();
                if w.len() > 3 {
                    p.provoke(k);
                }
                continue;
            }
            "life" => {
                a.play.as_mut().unwrap().men[0].life = n(1);
                continue;
            }
            "team" => {
                // companions, by number
                let p = a.play.as_mut().unwrap();
                w[1..].iter().for_each(|i| { p.s.set(&format!("team.{i}"), 1.0); });
                p.sync_team();
            }
            "rival" => {
                // an adventurer steps out in front, with something to do
                let p = a.play.as_mut().unwrap();
                let q = p.men[0].front(n(2), 0.0);
                p.summon(n(1) as usize, q, Box::leak(w[3].to_string().into_boxed_str()));
            }
            "errand" => {
                // somebody of those who live in the villages is out at work since so many seconds, and one stands so far from them
                let p = a.play.as_mut().unwrap();
                let Some(t) = p.sent_out(n(1) as usize, n(2)) else { println!("nobody with work"); continue };
                println!("{t:?}");
                let q = v3(t.at[0], 0., t.at[1]) - Vec3::heading(n(4)) * n(3);
                p.place(0, q.x, q.z);
                (p.men[0].yaw, p.view.yaw, p.view.pitch) = (n(4), n(4), -0.12);
                p.arrive();
            }
            "wagon" => {
                // the wagon of place N is on its way to place TO since so many seconds, and one stands so far beside it
                let p = a.play.as_mut().unwrap();
                let load = [("flour", 20.0), ("apple", 14.0), ("log", 9.0), ("milk", 9.0), ("coal", 8.0)];
                let Some(h) = p.sent_off(n(1) as usize, n(2) as usize, n(3), &load) else { println!("there is no road"); continue };
                let (q, d) = h.spot(h.s).unwrap();
                println!("{h:?} at {q:?}");
                p.place(0, q[0] - d[1] * n(4), q[1] + d[0] * n(4));
                p.arrive();
            }
            "bereave" => a.play.as_mut().unwrap().left_behind(n(1) as usize),
            "house" => {
                // people have done so many strokes on this job, and with enough of them it is finished. The houses come first,
                // and then the stores, the squares and the palisades of the villages
                let p = a.play.as_mut().unwrap();
                p.half_built(n(1) as usize, n(2) as u32);
                let c = crate::world::built::cottages::frame(n(1) as usize).0;
                println!("{} in {} at {:.0} {:.0}: {:?}, built by {:?}", masons::called(n(1) as usize), lore::routes::name(lore::sites::place(n(1) as usize)), c[0], c[2], lore::sites::state(&p.s, n(1) as usize), masons::crew(n(1) as usize));
            }
            "climb" => {
                // the hero sits on that coach already
                let p = a.play.as_mut().unwrap();
                p.s.set("gold", 500.0);
                p.climb_up(n(1) as usize);
            }
            "arms" => {
                // the hero has a weapon and an armour of these numbers (`lore::arms`)
                let p = a.play.as_mut().unwrap();
                for (i, slot) in [(1, 'w'), (2, 'a')] {
                    let k = format!("gear.{}.{slot}", p.men[0].cls.id);
                    p.s.set(&k, n(i) as f64);
                    p.s.set(&format!("off.{slot}"), 0.0);
                }
                p.change_dress("armour");
                p.refit();
            }
            "own" => {
                // something a player has built: what, where, which way it looks, how many strokes of it, whose family and whose hands
                let p = a.play.as_mut().unwrap();
                let k = lore::estates::ALL.iter().find(|q| q.id == w[1]).unwrap().kind;
                let q = lore::sites::Site { place: lore::estates::NOWHERE, x: n(2), z: n(3), turn: n(4) as u8 };
                let (family, by) = (w.get(6).copied().unwrap_or(""), w.get(7).map_or(p.s.name.clone(), |t| t.to_string()));
                match lore::estates::found(&mut p.s, &by, family, k, q, 1.0).and_then(|i| crate::play::estate::ground(k, &q).map(|_| i)) {
                    Ok(i) => { p.half_built(lore::sites::JOBS + i, n(5) as u32); p.estate_told(); }
                    Err(t) => println!("{}: {t}", l.trim()),
                }
            }
            "site" => a.play.as_mut().unwrap().site_out(lore::estates::ALL.iter().find(|q| q.id == w[1]).unwrap().kind),
            "yard" => {
                // looks at that plot: from so far, so high, how wide, and from which side of the street
                a.play.as_mut().unwrap().studied = true;
                let i = n(1) as usize;
                let to = crate::world::built::cottages::spot(i, v3(0.8, 1.6, 0.));
                let eye = to + Vec3::heading(crate::world::built::cottages::yaw(i) + n(5)) * n(2) + v3(0., n(3), 0.);
                a.peek = Some(Camera { eye, to, fov: n(4) });
            }
            "mason" => {
                // one of those who build on that plot: which of them, from how far, how high, how wide, and from which side of them
                // (or 8 for the next who climbs up, and 9 for the next who carries something)
                a.play.as_mut().unwrap().studied = true;
                let mut j = Some(n(2) as usize).filter(|j| *j < 8);
                for _ in 0..(30 * 90) {
                    if j.is_some() { break }
                    a.blind = true;
                    input.take(&std::mem::take(&mut fire));
                    a.frame(1.0 / 30.0, &input);
                    j = a.play.as_ref().unwrap().who_builds(n(1) as usize, n(2) == 8.0);
                }
                a.blind = false;
                let p = a.play.as_ref().unwrap();
                let who = masons::crew(n(1) as usize).get(j.unwrap_or(9)).and_then(|i| p.folk.iter().find(|f| f.i == *i));
                let Some(f) = who else { println!("nobody"); continue };
                println!("{} at {:?}: {:?}", f.d.name, f.c.pos, p.chore_of(f.i).map(|c| (c.tool, c.load, c.up)));
                let to = f.c.pos + v3(0., 1.0, 0.);
                a.peek = Some(Camera { eye: to + Vec3::heading(f.c.yaw + n(6)) * n(3) + v3(0., n(4), 0.), to, fov: n(5) });
            }
            "rigs" => {
                // all wagons near by, and what time it is, to compare what two players see
                let p = a.play.as_ref().unwrap();
                println!("at {:.3}:", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |t| t.as_secs_f64() % 1000.0));
                for r in &p.rigs {
                    let who = p.folk.iter().find(|f| haul::wagon_of(f.i) == Some(r.n));
                    println!("  {} {:?} {:.1} at {:.2} {:.2}, freight {}, driver {}", r.n, r.h.stage, r.h.s, r.at.x, r.at.z, r.freight.len(), who.map_or("nowhere".into(), |f| format!("{:.2} {:.2} seat {:.1}", f.c.pos.x, f.c.pos.z, f.seat)));
                }
            }
            "rig" => {
                // looks at that wagon: from so far, so high, how wide, and from which side of where it goes
                a.play.as_mut().unwrap().studied = true;
                let p = a.play.as_ref().unwrap();
                match p.rig(n(1) as usize) {
                    Some(r) => {
                        let to = (r.at + r.horse) * 0.5 + v3(0., 1.0, 0.);
                        let eye = to + Vec3::heading(r.yaw + n(5)) * n(2) + v3(0., n(3), 0.);
                        println!("{:?} at {:?}, the horse at {:?}, freight {:?}", r.h, r.at, r.horse, r.freight);
                        a.peek = Some(Camera { eye, to, fov: n(4) });
                    }
                    None => println!("no such wagon near by"),
                }
            }
            "toiler" => {
                // to the first of those the world says is at work, or the one with this number, so far from them and facing so
                let p = a.play.as_mut().unwrap();
                let all = errands::workers().iter().filter_map(|w| p.trip_of(w.i)).filter(|t| t.1.stage == errands::Stage::Working);
                let Some((w, t)) = all.into_iter().find(|t| w.len() < 4 || n(3) as usize == t.0.i) else { println!("nobody is out at work"); continue };
                let l = &lore::data::LAIRS[t.lair];
                println!("number {} {t:?}, {} at {:.0} {:.0}", w.i, l.kind, l.x, l.z);
                let q = v3(t.at[0], 0., t.at[1]) - Vec3::heading(n(2)) * n(1);
                p.place(0, q.x, q.z);
                (p.men[0].yaw, p.view.yaw, p.view.pitch) = (n(2), n(2), -0.12);
                p.arrive();
            }
            "settle" => {
                // an adventurer makes camp where they are
                let p = a.play.as_mut().unwrap();
                println!("settles: {}", p.bivouac(n(1) as usize, true));
                continue;
            }
            "visit" => {
                // to the first camp there is, from a distance and a side
                let p = a.play.as_mut().unwrap();
                let Some(b) = p.bivouacs.first().map(|b| b.fire) else { println!("no camp"); continue };
                let q = b - Vec3::heading(n(2)) * n(1);
                p.place(0, q.x, q.z);
                (p.men[0].yaw, p.view.yaw, p.view.pitch) = (n(2), n(2), -0.22);
                p.arrive();
                continue;
            }
            "hour" => {
                let p = a.play.as_mut().unwrap();
                p.s.set("clock", ((n(1) as f64 - 7.0) / 24.0).rem_euclid(1.0));
                p.night = needs::night(p.s.f("clock"));
                continue;
            }
            "tool" => {
                a.play.as_mut().unwrap().s.set(&format!("tools.{}", w[1]), 1.0);
                continue;
            }
            "grown" => {
                // to the nearest pebble or boulder there is
                let p = a.play.as_mut().unwrap();
                let at = p.men[0].pos;
                let k = match w[1] { "Pebble" => crate::world::flora::Kind::Pebble, "Rock" => crate::world::flora::Kind::Rock, "Pine" => crate::world::flora::Kind::Pine, _ => crate::world::flora::Kind::Broad };
                let Some(g) = p.w.flora.growing(at, 90.0, &[k]) else { println!("none"); continue };
                let d = (at - g.pos).scale(v3(1., 0., 1.)).norm();
                let q = g.pos + d * n(2);
                p.place(0, q.x, q.z);
                (p.men[0].yaw, p.view.yaw, p.view.pitch) = ((d * -1.0).yaw(), (d * -1.0).yaw(), -0.3);
                p.arrive();
                println!("{:?} size {:.2} at {:.1} {:.1}", g.kind, g.size, g.pos.x, g.pos.z);
                continue;
            }
            "offer" => {
                let p = a.play.as_ref().unwrap();
                println!("offers {:?} stones {}", p.offers.iter().flatten().map(|o| o.text.clone()).collect::<Vec<_>>(), p.s.have("stone"));
                continue;
            }
            "beside" => {
                // where the companions are, seen from the way the hero goes: ahead and to the right
                let p = a.play.as_ref().unwrap();
                let h = &p.men[0];
                let (f, r) = (Vec3::heading(p.view.yaw), v3(-p.view.yaw.cos(), 0., p.view.yaw.sin()));
                let l: Vec<String> = p.men.iter().skip(1).filter(|m| m.mate.is_some()).map(|m| { let d = m.pos - h.pos; format!("{} ahead {:+.1} right {:+.1} speed {:.1}", m.name, d.dot(f), d.dot(r), m.vel.flat()) }).collect();
                println!("hero {:.1} m/s energy {:.0} at {:.1} {:.1} | {}", h.vel.flat(), h.energy, h.pos.x, h.pos.z, l.join(" | "));
                continue;
            }
            "town" => {
                // how the townsfolk are doing: where they are, and whether anybody stands in anybody
                let p = a.play.as_ref().unwrap();
                let l: Vec<&folk::Folk> = p.folk.iter().filter(|f| !f.c.dead).collect();
                let out: Vec<&&folk::Folk> = l.iter().filter(|f| f.c.active && !f.hidden()).collect();
                let wet = out.iter().filter(|f| f.role != folk::Role::Guard && !f.d.keeper && f.umbrella.is_none() && crate::world::built::indoors(f.c.pos.x, f.c.pos.z).is_none()).count();
                let mut close = Vec::new();
                for (i, x) in out.iter().enumerate() {
                    for y in &out[..i] {
                        if (x.c.pos - y.c.pos).flat() < 0.55 {
                            close.push(format!("{}+{} at {:.0} {:.0}", x.d.name, y.d.name, x.c.pos.x, x.c.pos.z));
                        }
                    }
                }
                let walls: Vec<String> = out.iter().filter(|f| p.w.solids.blocked(f.c.pos.x, f.c.pos.z, 0.05)).map(|f| format!("{} at {:.1} {:.1}", f.d.name, f.c.pos.x, f.c.pos.z)).collect();
                let h = p.men[0].pos;
                for f in p.foes.iter().filter(|f| f.c.active && !f.c.dead && f.kind().is_some() && (f.c.pos - h).flat() < 45.0) {
                    let near = out.iter().map(|o| (o.c.pos - f.c.pos).flat()).fold(99.0, f32::min);
                    println!("  {} {:?} at {:.0} {:.0}, {:.0} m from the hero, {near:.0} m from the nearest person", f.c.name, f.state, f.c.pos.x, f.c.pos.z, (f.c.pos - h).flat());
                }
                println!("town: {} people, {} out, {} behind doors, {} without cover, fleeing {}, still {} | in each other {:?} | in walls {:?}", l.len(), out.len(), l.len() - out.len(), wet, out.iter().filter(|f| f.state == folk::Calm::Flee).count(), out.iter().filter(|f| f.vel.flat() < 0.1).count(), close, walls);
                continue;
            }
            "who" => {
                // what everybody near is up to
                let p = a.play.as_ref().unwrap();
                let h = p.men[0].pos;
                for m in p.men.iter().skip(1) {
                    println!("  {} at {:.1} {:.1} ({:.1} m away) speed {:.1} clip {} tool {:?} level {} life {:.0}/{:.0} foe {:?} {}", m.name, m.pos.x, m.pos.z, (m.pos - h).flat(), m.vel.flat(), m.person().is_some_and(|p| p.anim.clip.is_some()), m.tool, m.level, m.life, m.max, m.foe, m.rival.map_or(String::new(), |i| format!("{} carved {}", p.lives[i].task, p.lives[i].spoils)));
                }
                println!("  {} figures left to make", a.assets.studio.waiting());
                for f in p.folk.iter().filter(|f| f.toils) {
                    let made = match &f.form { fighter::Form::Person(q) => format!("clip {}, drawn at {:.1} {:.1} {:.1}", q.anim.clip.is_some(), q.pos.x, q.pos.y, q.pos.z), _ => "not made yet".into() };
                    println!("  {} (number {}) out at {:.1} {:.1} {:.1}, the ground at {:.1}, speed {:.1}, {:?}, spot {:?}, {made}", f.c.name, f.i, f.c.pos.x, f.c.pos.y, f.c.pos.z, p.height(f.c.pos.x, f.c.pos.z), f.vel.flat(), f.state, f.spot.map(|s| (s.0.x, s.0.z)));
                }
                for b in &p.bivouacs {
                    println!("  camp of {} at {:.1} {:.1}: {:?}, fire {}, tent {}", party::RIVALS[b.who].name, b.fire.x, b.fire.z, b.stage, b.lit, b.up);
                }
                continue;
            }
            "friend" => {
                let c = kinds::class(w[1]).id;
                a.play.as_mut().unwrap().toggle_buddy(c);
            }
            "clear" => {
                let p = a.play.as_mut().unwrap();
                p.foes.clear();
                continue;
            }
            "spawn" => {
                let p = a.play.as_mut().unwrap();
                let q = p.men[0].front(n(2), 0.0);
                let i = p.spawn(Box::leak(w[1].to_string().into_boxed_str()), q.x, q.z, 0);
                p.foes[i].c.active = true;
            }
            "spawnat" => {
                let p = a.play.as_mut().unwrap();
                let i = p.spawn(Box::leak(w[1].to_string().into_boxed_str()), n(2), n(3), 0);
                p.foes[i].c.active = true;
            }
            // one animal of each kind in a row in front of the hero, and with a word more, dead
            "herd" => {
                let p = a.play.as_mut().unwrap();
                for (i, b) in ["Deer", "Fox", "Hare", "Boar"].into_iter().enumerate() {
                    let d = Vec3::heading(p.men[0].yaw);
                    let q = p.men[0].pos + d * 3.4 + d.cross(Vec3::Y) * (i as f32 * 1.5 - 2.0);
                    p.stock(b, q.x, q.z, None);
                    let f = p.foes.last_mut().unwrap();
                    (f.c.active, f.c.yaw) = (true, p.men[0].yaw + 1.2);
                    let who = f.who();
                    if w[..].len() > 1 {
                        p.die(who, Default::default());
                    }
                }
            }
            "rouse" => {
                // every monster near has seen the hero
                let p = a.play.as_mut().unwrap();
                let h = p.men[0].pos;
                for i in 0..p.foes.len() {
                    if (p.foes[i].c.pos - h).flat() < 45.0 {
                        p.rouse(i, Who::Man(0), false);
                    }
                }
                continue;
            }
            "weather" => {
                let p = a.play.as_mut().unwrap();
                (p.sky.rain, p.sky.cloud) = (n(1), n(1));
                p.sky.hold(if n(1) > 0.8 { 4 } else if n(1) > 0.2 { 3 } else { 0 });
            }
            "check_arrows" => {
                let p = a.play.as_ref().unwrap();
                assert_eq!(p.s.arrows(), n(1) as u32, "unexpected ammunition in {l}");
                println!("Arrows: {} Energy: {:.1}", p.s.arrows(), p.men[0].energy);
                continue;
            }
            "say" => {
                let p = a.play.as_ref().unwrap();
                let h = &p.men[0];
                println!("{}: at {:.1} {:.1} {:.1} life {:.0}/{:.0} level {} gold {} foes {} near {:.0} folk {} men {} open {:?} triangles {}", w[1], h.pos.x, h.pos.y, h.pos.z, h.life, h.max, p.s.level(), p.s.get("gold"), p.foes.len(), p.foes.iter().filter(|f| !f.c.dead).map(|f| (f.c.pos - h.pos).flat()).fold(999.0, f32::min), p.folk.iter().filter(|f| f.c.active).count(), p.men.len(), p.open, a.r.count.get());
                continue;
            }
            "peek" => {
                // from and to, with heights above the ground there, and perhaps how wide
                a.play.as_mut().unwrap().studied = w.len() > 6;
                let p = a.play.as_ref().unwrap();
                let at = |x: f32, y: f32, z: f32| v3(x, p.w.solids.height(x, z) + y, z);
                a.peek = (w.len() > 6).then(|| Camera { eye: at(n(1), n(2), n(3)), to: at(n(4), n(5), n(6)), fov: w.get(7).map_or(0.8, |v| v.parse().unwrap()) });
            }
            "follow" => {
                // side, height, ahead, how wide, and how high to look
                a.beside = Some([n(1), n(2), n(3), n(4), w.get(5).map_or(1.0, |v| v.parse().unwrap())]);
            }
            "watch" => {
                // somebody who is up to something, from so far away, so high, how wide, and from which side
                a.play.as_mut().unwrap().studied = true;
                let p = a.play.as_ref().unwrap();
                let what = w[1].replace('_', " ");
                let or = |i: usize, d: f32| w.get(i).map_or(d, |v| v.parse().unwrap());
                let (far, up, fov, side) = (or(2, 4.0), or(3, 1.7), or(4, 0.7), or(5, 0.6));
                match p.somebody(&what, far, up, side) {
                    Some((eye, to)) => a.peek = Some(Camera { eye, to, fov }),
                    None => println!("nobody: {what}, only {}", p.pastimes()),
                }
            }
            "study" => {
                // so many seconds of the lives of others, and what did not look right in them
                a.blind = true;
                let mut s = study::Study::default();
                a.play.as_mut().unwrap().studied = true;
                for _ in 0..(n(1) * 30.0) as usize {
                    input.take(&std::mem::take(&mut fire));
                    a.frame(1.0 / 30.0, &input);
                    let p = a.play.as_mut().unwrap();
                    p.study_folk(&mut s, 1.0 / 30.0);
                    if p.net.is_some() {
                        std::thread::sleep(std::time::Duration::from_millis(12));
                    }
                }
                a.play.as_mut().unwrap().studied = false;
                a.blind = false;
                println!("{}: {}", w.get(2).unwrap_or(&"study"), s.report());
                continue;
            }
            "race" => {
                // runs straight ahead for so many seconds with pictures of uneven length, as they are on a real computer, and tells
                // how evenly the hero moves in them and what each took to work out
                a.blind = true;
                input.take(&std::mem::take(&mut fire));
                let mut r = ink::Rng::new(5);
                let (mut took, mut lag, mut slow) = (Vec::new(), Vec::new(), Vec::new());
                let (mut t, mut was) = (0.0, None::<(Vec3, f32)>);
                while t < n(1) {
                    let dt = if r.f() < 0.06 { r.range(0.020, 0.030) } else { r.range(0.007, 0.0125) };
                    let now = std::time::Instant::now();
                    input.take(&[]);
                    a.frame(dt, &input);
                    let ms = now.elapsed().as_secs_f32() * 1000.0;
                    t += dt;
                    took.push(ms);
                    let p = a.play.as_ref().unwrap();
                    let (q, eye) = (p.men[0].pos, p.view.cam.eye);
                    if ms > 6.0 {
                        slow.push(format!("{ms:.0} ms at {t:.2} s, {:.0} {:.0}", q.x, q.z));
                    }
                    // how far off the hero is from where they were in the picture before, seen from the camera
                    let away = (q - eye).flat();
                    if let Some((_, d)) = was {
                        lag.push((away - d).abs() * 1000.0);
                    }
                    was = Some((q, away));
                }
                a.blind = false;
                took.sort_by(f32::total_cmp);
                lag.sort_by(f32::total_cmp);
                let at = |l: &[f32], k: f32| l[((l.len() - 1) as f32 * k) as usize];
                println!("race: {} pictures. Worked out in {:.2} ms, 95 of 100 in {:.2}, 99 in {:.2}, the slowest {:.1}. The hero jumps {:.1} mm in the picture, 95 of 100 under {:.1}, the worst {:.1}. Speed {:.1}", took.len(), at(&took, 0.5), at(&took, 0.95), at(&took, 0.99), at(&took, 1.0), at(&lag, 0.5), at(&lag, 0.95), at(&lag, 0.99), a.play.as_ref().unwrap().men[0].vel.flat());
                slow.iter().take(14).for_each(|l| println!("  {l}"));
                continue;
            }
            "blind" => {
                // time passes without pictures
                a.blind = true;
                for _ in 0..(n(1) * 30.0) as usize {
                    // a key that was only pressed is let go first
                    input.take(&std::mem::take(&mut fire));
                    a.frame(1.0 / 30.0, &input);
                }
                a.blind = false;
                continue;
            }
            "hunt" => {
                // walks up to the nearest foe and strikes until it falls, or time runs out
                a.blind = true;
                let mut k = 0u32;
                let t0 = a.time;
                loop {
                    let p = a.play.as_mut().unwrap();
                    let q = p.men[0].pos;
                    let f = p.foes.iter().filter(|f| !f.c.dead && f.c.active && matches!(f.sort, foes::Sort::Monster(_))).min_by(|x, y| (x.c.pos - q).flat().total_cmp(&(y.c.pos - q).flat())).map(|f| f.c.pos - q);
                    if a.time - t0 > n(1) || p.fallen > 0.0 {
                        break;
                    }
                    let mut e = vec![Event::Key(key::W, true)];
                    if let Some(d) = f {
                        p.view.yaw += turn(p.view.yaw, d.yaw()) * 0.3;
                        if d.flat() < 2.6 {
                            e[0] = Event::Key(key::W, false);
                            e.push(Event::Button(0, k.is_multiple_of(9)));
                        }
                    }
                    k += 1;
                    input.take(&e);
                    let began = std::time::Instant::now();
                    a.frame(1.0 / 30.0, &input);
                    // a server sees to it that nobody is quicker than time
                    if a.play.as_ref().is_some_and(|p| p.net.is_some()) {
                        std::thread::sleep(std::time::Duration::from_secs_f32(1.0 / 30.0).saturating_sub(began.elapsed()));
                    }
                    if a.play.as_ref().is_some_and(|p| p.net.is_some()) {
                        // others live in real time
                        std::thread::sleep(std::time::Duration::from_millis(28));
                    }
                }
                a.blind = false;
                held.push(Event::Key(key::W, false));
                held.push(Event::Button(0, false));
                continue;
            }
            "shot" => {
                input.take(&[]);
                a.frame(0.001, &input);
                crate::lab::shot(w[1], a.size.0, a.size.1);
                continue;
            }
            _ => panic!("what is {l}?"),
        }
        for i in 0..frames {
            ev.clear();
            a.win.poll(&mut ev);
            ev.retain(|e| !matches!(e, Event::Pointer(..) | Event::Focus(_)));
            if i == 0 {
                ev.append(&mut fire);
            }
            input.take(&ev);
            let start = std::time::Instant::now();
            let t = start;
            a.frame(1.0 / 30.0, &input);
            let t = t.elapsed().as_secs_f32();
            worst = (worst.0.max(t), worst.1 + 1, worst.2 + t);
            a.win.swap();
            sample.push(start.elapsed().as_secs_f32());
        }
    }
    println!("{} pictures, {:.1} ms each, the slowest {:.1} ms", worst.1, worst.2 / worst.1.max(1) as f32 * 1000.0, worst.0 * 1000.0);
}
