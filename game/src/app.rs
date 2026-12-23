//! The program around the game: window, title, making a hero, pause and settings.

use crate::actors::{anim::*, body::*, hair, outfit::*, person::*};
use crate::input::Input;
use crate::play::{folk, foes, foes::Sort, hud, hud::*, Assets, Play, World};
use crate::save::*;
use crate::sound::Bank;
use crate::world::{map::*, sky};
use ink::audio::Audio;
use ink::font::*;
use ink::platform::*;
use ink::render::*;
use ink::ui::*;
use ink::*;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};

const HEAD: usize = 2;
const BODY: usize = 0;
const TECH: usize = 1;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Title,
    Create,
    Play,
    Pause,
    Settings(bool),
}
struct Settings {
    volume: f32,
    /// How finely the picture is drawn, from half the window to a half more.
    fine: f32,
    ink: f32,
    full: bool,
}
impl Settings {
    fn file() -> std::path::PathBuf {
        data_dir().join("settings.txt")
    }
    fn read() -> Settings {
        let mut s = Settings { volume: 0.7, fine: 0.5, ink: 0.5, full: false };
        for l in std::fs::read_to_string(Self::file()).unwrap_or_default().lines() {
            let Some((k, v)) = l.split_once(' ') else { continue };
            let n = v.parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0));
            match (k, n) {
                ("volume", Some(n)) => s.volume = n,
                ("fine", Some(n)) => s.fine = n,
                ("ink", Some(n)) => s.ink = n,
                ("full", Some(n)) => s.full = n > 0.5,
                _ => {}
            }
        }
        s
    }
    fn write(&self) {
        let _ = std::fs::create_dir_all(data_dir());
        let _ = std::fs::write(Self::file(), format!("volume {}\nfine {}\nink {}\nfull {}\n", self.volume, self.fine, self.ink, self.full as u8));
    }
}
enum Made {
    Folk(usize, Draft),
    Foe(usize, Sort, bool, Draft),
}
struct App {
    win: Window,
    size: (u32, u32),
    r: Renderer,
    ui: Ui,
    audio: Audio,
    bank: Bank,
    assets: Assets,
    world: World,
    chart: Chart,
    set: Settings,
    mode: Mode,
    play: Option<Play>,
    // the crowd is sculpted in the background
    made: Receiver<Made>,
    waiting: (usize, usize),
    folk: Vec<Option<Rc<Cast>>>,
    foes: Vec<Option<(Sort, bool, Rc<Cast>)>>,
    // the hero on the title and in the mirror
    look: Look,
    class: Class,
    name: String,
    model: Option<Person>,
    cast: Option<Rc<Cast>>,
    sculpting: Option<(Look, Receiver<Draft>)>,
    spin: f32,
    near: f32,
    tab: usize,
    time: f32,
    typing: bool,
    /// Asked once more before an old hero is replaced.
    sure: bool,
    quit: bool,
    stage: Vec3,
    /// The world goes on without being drawn, for long tests.
    blind: bool,
}
fn scale(fine: f32) -> f32 {
    // the middle is exactly the size of the window
    if fine < 0.5 { lerp(0.5, 1.0, fine * 2.0) } else { lerp(1.0, 1.6, (fine - 0.5) * 2.0) }
}
impl App {
    fn new() -> Result<App, String> {
        let win = Window::open("Eldoria", 1600, 900)?;
        gl::load(&win)?;
        let size = win.size();
        let r = Renderer::new(size.0, size.1);
        let fonts: [Font; 3] = [Font::new(include_bytes!("../assets/body.ttf")), Font::new(include_bytes!("../assets/ui.ttf")), Font::new(include_bytes!("../assets/title.ttf"))];
        let letters: String = (32u8..127).map(|c| c as char).chain("åäöÅÄÖéÉ’‘“”–—…·×•".chars()).collect();
        let ui = Ui::new(Atlas::new(&[(&fonts[0], 42.0), (&fonts[1], 42.0), (&fonts[2], 76.0)], &letters));
        let assets = Assets::new();
        let world = World::new();
        let (give, made) = channel();
        let jobs: Vec<(usize, Option<(Sort, bool)>, Look)> = folk::looks().into_iter().enumerate().map(|(i, l)| (i, None, l)).chain(foes::looks().into_iter().enumerate().map(|(i, (s, b, l))| (i, Some((s, b)), l))).collect();
        let (nf, nm) = (jobs.iter().filter(|j| j.1.is_none()).count(), jobs.iter().filter(|j| j.1.is_some()).count());
        let total = jobs.len();
        let jobs = Arc::new(Mutex::new(jobs.into_iter()));
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(2, 10) - 1 {
            let (jobs, give) = (jobs.clone(), give.clone());
            std::thread::spawn(move || loop {
                let Some((i, s, l)) = jobs.lock().unwrap().next() else { return };
                let named = s.is_none() && i < 3;
                let d = Draft::new(l, if named { 1.3 } else { 1.75 });
                let m = match s {
                    None => Made::Folk(i, d),
                    Some((s, b)) => Made::Foe(i, s, b, d),
                };
                if give.send(m).is_err() {
                    return;
                }
            });
        }
        let old = Save::read();
        let look = old.as_ref().map_or_else(Look::default, |s| s.look);
        let stage = v3(3.2, CITY.h, 27.0);
        let mut a = App { win, size, r, ui, audio: Audio::start(), bank: Bank::new(), assets, world, chart: hud::chart(), set: Settings::read(), mode: Mode::Title, play: None, made, waiting: (0, total), folk: vec![None; nf], foes: vec![None; nm], class: old.as_ref().map_or(Class::Swordsman, |s| s.class), name: old.map_or("Hero".into(), |s| s.name), look, model: None, cast: None, sculpting: None, spin: 0.0, near: 0.0, tab: 0, time: 0.0, typing: false, sure: false, quit: false, stage, blind: false };
        a.audio.volume(a.set.volume);
        if a.set.full {
            a.win.fullscreen();
        }
        a.sculpt();
        Ok(a)
    }
    /// Starts on a new figure, unless one is already being made. The latest wish wins.
    fn sculpt(&mut self) {
        if self.sculpting.is_none() && self.cast.as_ref().is_none_or(|c| c.look != self.look) {
            let (give, take) = channel();
            let l = self.look;
            std::thread::spawn(move || {
                let _ = give.send(Draft::new(l, 1.2));
            });
            self.sculpting = Some((l, take));
        }
    }
    fn receive(&mut self) {
        // one a frame is enough, the pictures of the faces take a moment
        if let Ok(m) = self.made.try_recv() {
            self.waiting.0 += 1;
            match m {
                Made::Folk(i, d) => self.folk[i] = Some(Rc::new(d.finish(if i < 3 { 384 } else { 224 }))),
                Made::Foe(i, s, b, d) => self.foes[i] = Some((s, b, Rc::new(d.finish(224)))),
            }
            if self.ready() {
                self.assets.folk = self.folk.iter().flatten().cloned().collect();
                self.assets.monsters = self.foes.iter().flatten().cloned().collect();
            }
        }
        if let Some((_, take)) = &self.sculpting {
            if let Ok(d) = take.try_recv() {
                let cast = Rc::new(d.finish(640));
                let mut p = Person::new(cast.clone(), if self.class == Class::Mage { Stance::Staff } else { Stance::None }, 0.3);
                p.pos = self.stage;
                if let Some(old) = &self.model {
                    p.anim.look = old.anim.look;
                }
                self.model = Some(p);
                self.cast = Some(cast);
                self.sculpting = None;
                self.sculpt();
            }
        }
    }
    fn ready(&self) -> bool {
        self.waiting.0 == self.waiting.1
    }
    fn begin(&mut self, s: Save) {
        let Some(cast) = self.cast.clone().filter(|c| c.look == s.look) else { return };
        if let Some(p) = &self.play {
            p.hush(&self.audio);
        }
        self.play = Some(Play::new(s, cast, &self.assets, &self.world));
        self.mode = Mode::Play;
    }
    fn click(&self) {
        self.audio.play(&self.bank.click, 0.5, 0.0, 1.0);
    }
    fn frame(&mut self, dt: f32, input: &Input) {
        self.time += dt;
        if input.hit.contains(&key::F11) {
            self.set.full = !self.set.full;
            self.win.fullscreen();
            self.set.write();
        }
        self.size = self.win.size();
        let (w, h) = self.size;
        self.r.resize(w, h, scale(self.set.fine));
        self.receive();
        self.ui.begin(w, h, Mouse { pos: input.pointer, down: input.buttons[0], clicked: input.pressed[0], wheel: input.wheel });
        match self.mode {
            Mode::Title | Mode::Create => self.lobby(dt, input),
            Mode::Settings(false) => self.lobby(dt, input),
            _ => self.game(dt, input),
        }
        self.ui.end();
        if self.ui.sound {
            self.click();
        }
        let grab = self.mode == Mode::Play && self.play.as_ref().is_some_and(|p| p.talk.is_none() && p.open == Page::None);
        self.win.grab(grab);
    }
    fn game(&mut self, dt: f32, input: &Input) {
        let Some(mut p) = self.play.take() else {
            self.mode = Mode::Title;
            return;
        };
        let esc = input.hit.contains(&key::ESC);
        if self.mode == Mode::Play {
            if input.lost {
                self.mode = Mode::Pause;
            } else if p.talk.is_some() {
                if esc || input.hit.contains(&key::E) && p.talk.as_ref().is_some_and(|t| t.shown > 8.0) {
                    // the first press shows the whole text, the next one leaves
                    let t = p.talk.as_mut().unwrap();
                    if !esc && t.shown < t.text.chars().count() as f32 {
                        t.shown = 9999.0;
                    } else {
                        p.talk = None;
                    }
                }
            } else if p.open != Page::None {
                if esc || input.hit.contains(&key::E) || input.hit.contains(&key::M) {
                    p.open = Page::None;
                }
            } else if esc {
                self.mode = Mode::Pause;
            } else if input.hit.contains(&key::M) {
                p.open = Page::Map;
            }
        } else if esc {
            self.mode = if self.mode == Mode::Pause { Mode::Play } else { Mode::Pause };
        }
        let live = self.mode == Mode::Play;
        let noise = (&self.audio, &self.bank, 1.0);
        if live {
            let busy = p.talk.is_some() || p.open != Page::None;
            p.update(dt, input, busy, &mut self.world, &self.assets, noise);
        }
        if self.blind {
            self.play = Some(p);
            return;
        }
        let mut env = p.env(&self.world);
        env.ink = self.set.ink * 2.0;
        let cam = p.camera();
        self.r.frame(&cam, &env, &p.scene(&self.world, &self.assets, cam.eye));
        let view = self.r.view;
        if live {
            p.hud(&mut self.ui, &view, &self.world, &self.chart, noise);
        }
        self.play = Some(p);
        match self.mode {
            Mode::Pause => self.pause(),
            Mode::Settings(true) => self.settings(true),
            _ => {}
        }
    }
    fn pause(&mut self) {
        let ui = &mut self.ui;
        let r = rect(ui.w * 0.5 - 260.0, ui.h * 0.5 - 250.0, 520.0, 500.0);
        window(ui, r);
        ui.text(ui.w * 0.5, r.y + 90.0, HEAD, 56.0, Align::Mid, INK, "A short rest");
        let mut hit = 9;
        for (i, s) in ["Continue", "Settings", "Save and return to title", "Save and quit"].into_iter().enumerate() {
            if ui.button(rect(r.x + 60.0, r.y + 135.0 + i as f32 * 82.0, 400.0, 62.0), s, 28.0, false) {
                hit = i;
            }
        }
        match hit {
            0 => self.mode = Mode::Play,
            1 => self.mode = Mode::Settings(true),
            2 | 3 => {
                if let Some(p) = &mut self.play {
                    p.store();
                    p.hush(&self.audio);
                    self.look = p.save.look;
                }
                self.play = None;
                self.mode = Mode::Title;
                self.quit = hit == 3;
                self.sculpt();
            }
            _ => {}
        }
    }
    fn settings(&mut self, inside: bool) {
        let ui = &mut self.ui;
        let r = rect(ui.w * 0.5 - 380.0, ui.h * 0.5 - 300.0, 760.0, 600.0);
        window(ui, r);
        ui.text(ui.w * 0.5, r.y + 88.0, HEAD, 52.0, Align::Mid, INK, "Settings");
        let mut change = false;
        let px = scale(self.set.fine);
        let labels = [format!("Volume  {} %", (self.set.volume * 100.0).round()), format!("Sharpness  {} %", (px * 100.0).round()), format!("Ink lines  {} %", (self.set.ink * 200.0).round())];
        for (i, v) in [&mut self.set.volume, &mut self.set.fine, &mut self.set.ink].into_iter().enumerate() {
            let y = r.y + 150.0 + i as f32 * 92.0;
            ui.text(r.x + 70.0, y + 10.0, BODY, 28.0, Align::Left, INK, &labels[i]);
            change |= ui.slider(rect(r.x + 380.0, y - 12.0, 300.0, 28.0), v);
        }
        if (self.set.fine - 0.5).abs() < 0.03 {
            self.set.fine = 0.5;
        }
        ui.text(r.x + 70.0, r.y + 436.0, BODY, 28.0, Align::Left, INK, "Full screen (F11)");
        if ui.button(rect(r.x + 380.0, r.y + 400.0, 130.0, 52.0), if self.set.full { "On" } else { "Off" }, 26.0, self.set.full) {
            self.set.full = !self.set.full;
            self.win.fullscreen();
            change = true;
        }
        if ui.button(rect(ui.w * 0.5 - 110.0, r.y + r.h - 96.0, 220.0, 56.0), "Done", 27.0, false) {
            self.mode = if inside { Mode::Pause } else { Mode::Title };
            change = true;
        }
        if change {
            self.audio.volume(self.set.volume);
            self.set.write();
        }
    }
    /// The title and the mirror: the hero on the square, with the castle behind.
    fn lobby(&mut self, dt: f32, input: &Input) {
        let create = self.mode == Mode::Create;
        self.world.ground.update(self.stage, false);
        if (self.time * 3.0) as u32 != ((self.time - dt) * 3.0) as u32 || self.time < 0.1 {
            self.world.flora.update(self.stage, &mut self.world.solids, 2);
        }
        let hour = if create { 10.5 } else { 17.6 };
        let mut env = sky::env(hour, self.time);
        env.ink = self.set.ink * 2.0;
        env.push = [0.0; 4];
        self.near = damp(self.near, if create { if self.tab == 1 || self.tab == 2 { 1.0 } else { 0.0 } } else { 0.0 }, 4.0, dt);
        let wide = self.ui.w / self.ui.h;
        // the hero stands in the free half of the picture
        let aside = if create { 0.30 } else { -0.32 };
        let mut s = Scene { focus: self.stage, ..Default::default() };
        let head = self.model.as_ref().map_or(1.6, |m| m.cast.body.skull.y * m.scale);
        let sway = (self.time * 0.11).sin() * 0.10;
        let dist = if create { lerp(4.3, 1.35, self.near) } else { 4.6 };
        let at = self.stage + v3(0., if create { lerp(head * 0.55, head - 0.01, self.near) } else { head * 0.66 }, 0.);
        let dir = v3(sway, if create { 0.03 } else { -0.05 }, 1.0).norm();
        let right = v3(1., 0., 0.);
        let eye = at + dir * dist;
        let fov = 0.62;
        let off = right * (aside * wide * 0.56 * dist * (fov * 0.5f32).tan() * 2.0);
        let cam = Camera { eye: eye + off, to: at + off, fov };
        if let Some(m) = &mut self.model {
            m.yaw = if create { self.spin } else { 0.12 };
            m.pos = self.stage;
            m.anim.look = [damp(m.anim.look[0], if create && self.spin.abs() > 0.4 { 0.0 } else { (sway + 0.05) * 1.2 }, 4.0, dt), 0.0];
            m.anim.stance = if self.class == Class::Mage { Stance::Staff } else { Stance::None };
            m.anim.grip = self.class == Class::Mage;
            let wind = v3(0.7 + 0.5 * (self.time * 0.5).sin(), 0., 0.3);
            m.update(dt, self.time, Gait::default(), wind, true);
        }
        self.world.ground.draw(&mut s);
        self.world.flora.draw(&mut s);
        self.world.still.iter().for_each(|q| q.draw(&mut s, cam.eye, 700.0));
        if let Some(m) = &self.model {
            m.draw(&mut s, self.time, cam.eye);
            self.assets.carry(m, self.class, false, &mut s);
        }
        self.r.frame(&cam, &env, &s);
        drop(s);
        match self.mode {
            Mode::Create => self.mirror(dt, input),
            Mode::Settings(_) => self.settings(false),
            _ => self.title(),
        }
        LAST.with(|l| l.set(input.pointer[0]));
        if create && input.hit.contains(&key::ESC) && !self.typing {
            self.mode = Mode::Title;
        }
    }
    fn title(&mut self) {
        let ready = self.ready();
        let had = Save::exists();
        let ui = &mut self.ui;
        let x = 150.0;
        ui.shape(&[[0., 0.], [860., 0.], [560., ui.h], [0., ui.h]], [0.07, 0.04, 0.12, 0.42], [0.07, 0.04, 0.12, 0.62]);
        ui.label(x, 262.0, HEAD, 148.0, Align::Left, [1.0, 0.95, 0.84, 1.0], "Eldoria");
        ui.shape(&[[x, 296.0], [x + 250.0, 292.5], [x + 540.0, 296.0], [x + 250.0, 299.5]], GOLD, GOLD);
        ui.label(x + 4.0, 342.0, BODY, 29.0, Align::Left, [1.0, 0.92, 0.80, 1.0], "A zero at the Guild. 999 999 999 on the back.");
        let mut hit = 9;
        let mut y = 420.0;
        let words: &[(&str, usize)] = if self.sure { &[("Yes, begin anew", 5), ("No, keep my hero", 6)] } else if had { &[("Continue", 0), ("New hero", 1), ("Settings", 2), ("Quit", 3)] } else { &[("New hero", 1), ("Settings", 2), ("Quit", 3)] };
        if self.sure {
            ui.label(x, y + 6.0, BODY, 27.0, Align::Left, [1.0, 0.86, 0.80, 1.0], "Your old hero will be replaced when the new one sets out.");
            y += 34.0;
        }
        for (s, k) in words {
            let off = *k == 0 && (!ready || self.cast.as_ref().is_none_or(|c| c.look != self.look));
            if ui.button(rect(x, y, 380.0, 66.0), s, 30.0, *k == 0 && !off) && !off {
                hit = *k;
            }
            y += 84.0;
        }
        if !ready {
            let t = self.waiting.0 as f32 / self.waiting.1 as f32;
            ui.label(x, ui.h - 118.0, BODY, 25.0, Align::Left, [1.0, 0.95, 0.88, 1.0], "Waking the townsfolk…");
            ui.bar(rect(x, ui.h - 98.0, 380.0, 14.0), t.max(0.03), 0.0, [1.0, 0.86, 0.52, 1.0], [0.90, 0.62, 0.28, 1.0]);
        }
        ui.label(ui.w - 40.0, ui.h - 34.0, TECH, 22.0, Align::Right, [1.0, 1.0, 1.0, 0.75], concat!("Version ", env!("CARGO_PKG_VERSION")));
        match hit {
            0 => {
                if let Some(s) = Save::read() {
                    self.look = s.look;
                    self.begin(s);
                }
            }
            1 if had => self.sure = true,
            1 | 5 => {
                self.sure = false;
                self.mode = Mode::Create;
                self.spin = 0.25;
            }
            6 => self.sure = false,
            2 => self.mode = Mode::Settings(false),
            3 => self.quit = true,
            _ => {}
        }
    }
    fn mirror(&mut self, dt: f32, input: &Input) {
        let ready = self.ready();
        let busy = self.sculpting.is_some();
        let ui = &mut self.ui;
        let r = rect(ui.w - 760.0, 40.0, 720.0, ui.h - 80.0);
        // turn the figure by pulling at it
        if input.buttons[0] && ui.mouse.pos[0] < r.x - 10.0 && !input.pressed[0] {
            self.spin += (input.pointer[0] - LAST.with(|l| l.get())) * 0.008;
        }
        self.spin += (input.held.contains(&key::RIGHT) as i32 - input.held.contains(&key::LEFT) as i32) as f32 * dt * 2.0;
        ui.panel(rect(r.x + 4., r.y + 9., r.w, r.h), 24.0, [0.05, 0.02, 0.06, 0.40]);
        ui.shaded(r, 24.0, PAPER, PAPER2);
        ui.frame(r, 24.0, 4.0, [0.45, 0.29, 0.27, 1.0]);
        ui.frame(r.inset(9.0), 16.0, 2.0, [0.86, 0.66, 0.35, 0.8]);
        let (x, w) = (r.x + 44.0, r.w - 88.0);
        ui.text(x, r.y + 74.0, HEAD, 46.0, Align::Left, INK, "Who are you?");
        for (i, s) in ["Hero", "Face", "Hair", "Clothes"].into_iter().enumerate() {
            if ui.button(rect(x + i as f32 * (w / 4.0), r.y + 98.0, w / 4.0 - 10.0, 50.0), s, 25.0, self.tab == i) {
                self.tab = i;
                self.typing = false;
            }
        }
        let l = &mut self.look;
        let mut y = r.y + 196.0;
        let row = |ui: &mut Ui, y: &mut f32, s: &str, v: &mut f32| {
            ui.text(x, *y + 8.0, BODY, 25.0, Align::Left, INK, s);
            ui.slider(rect(x + 250.0, *y - 14.0, w - 262.0, 28.0), v);
            *y += 54.0;
        };
        let swatches = |ui: &mut Ui, y: &mut f32, s: &str, v: &mut Rgb, list: &[u32]| {
            ui.text(x, *y + 8.0, BODY, 25.0, Align::Left, INK, s);
            let per = 9;
            for (i, c) in list.iter().enumerate() {
                let (cx, cy) = (x + 266.0 + (i % per) as f32 * 41.0, *y + (i / per) as f32 * 41.0);
                let here = hex(*c) == *v;
                ui.disc(cx, cy, if here { 19.0 } else { 16.5 }, if here { GOLD } else { [0.45, 0.33, 0.33, 1.0] });
                ui.disc(cx, cy, 14.5, col(hex(*c), 1.0));
                if ui.over(rect(cx - 18.0, cy - 18.0, 36.0, 36.0)) && ui.mouse.clicked {
                    *v = hex(*c);
                    ui.sound = true;
                }
            }
            *y += 41.0 * list.len().div_ceil(per) as f32 + 17.0;
        };
        let cloth = [0x2f4f86, 0xa53038, 0x4d7a4a, 0x5b3f86, 0x7c4a34, 0x2c2440, 0xc08a3a, 0x3f7f82, 0xb0607a, 0xe8dcc4, 0x7a8494, 0x8a2450, 0x35523a, 0xc85a3a, 0x9a7ab8, 0x3a3038, 0x5a8ab0, 0xd8b050];
        match self.tab {
            0 => {
                ui.text(x, y + 8.0, BODY, 25.0, Align::Left, INK, "Name");
                let b = rect(x + 250.0, y - 28.0, w - 262.0, 50.0);
                if ui.mouse.clicked {
                    self.typing = ui.over(b);
                }
                ui.panel(b, 10.0, [1.0, 1.0, 1.0, 1.0]);
                ui.frame(b, 10.0, 2.0, if self.typing { GOLD } else { [0.6, 0.5, 0.5, 0.8] });
                if self.typing {
                    if input.hit.contains(&key::BACKSPACE) {
                        self.name.pop();
                    }
                    for c in input.text.chars().filter(|c| !c.is_control()) {
                        if self.name.chars().count() < 16 {
                            self.name.push(c);
                        }
                    }
                    if input.hit.contains(&key::ENTER) || input.hit.contains(&key::ESC) {
                        self.typing = false;
                    }
                }
                let blink = self.typing && (self.time * 2.0).fract() < 0.5;
                ui.text(b.x + 16.0, b.y + 34.0, BODY, 26.0, Align::Left, INK, &format!("{}{}", self.name, if blink { "|" } else { "" }));
                y += 62.0;
                ui.text(x, y + 8.0, BODY, 25.0, Align::Left, INK, "Calling");
                for (i, (c, s)) in [(Class::Swordsman, "Swordsman"), (Class::Mage, "Mage")].into_iter().enumerate() {
                    if ui.button(rect(x + 250.0 + i as f32 * 188.0, y - 25.0, 178.0, 48.0), s, 23.0, self.class == c) {
                        self.class = c;
                    }
                }
                y += 34.0;
                ui.text(x + 252.0, y + 12.0, BODY, 20.0, Align::Left, [0.42, 0.34, 0.38, 1.0], if self.class == Class::Mage { "Bolts from afar. Frost, fire and storm." } else { "Three cuts, a guard and a leap." });
                y += 54.0;
                ui.text(x, y + 8.0, BODY, 25.0, Align::Left, INK, "Body");
                for (i, s) in ["Woman", "Man"].into_iter().enumerate() {
                    if ui.button(rect(x + 250.0 + i as f32 * 188.0, y - 25.0, 178.0, 48.0), s, 23.0, l.build.female == (i == 0)) {
                        let f = i == 0;
                        if l.build.female != f {
                            l.build.female = f;
                            l.style = if f { hair::Style::Long } else { hair::Style::Short };
                        }
                    }
                }
                y += 62.0;
                ui.text(x, y + 8.0, BODY, 25.0, Align::Left, INK, "People");
                for (i, (k, s)) in [(Race::Human, "Human"), (Race::Elf, "Elf")].into_iter().enumerate() {
                    if ui.button(rect(x + 250.0 + i as f32 * 188.0, y - 25.0, 178.0, 48.0), s, 23.0, l.build.race == k) {
                        l.build.race = k;
                    }
                }
                y += 64.0;
                row(ui, &mut y, "Height", &mut l.tall);
                row(ui, &mut y, "Muscle", &mut l.build.muscle);
                if l.build.female {
                    row(ui, &mut y, "Bust", &mut l.build.bust);
                    row(ui, &mut y, "Hips", &mut l.build.hips);
                }
                row(ui, &mut y, "Bottom", &mut l.build.seat);
                swatches(ui, &mut y, "Skin", &mut l.skin, &[0xfbe3d2, 0xf6d3b8, 0xf2cba8, 0xe8b890, 0xd8a47c, 0xc98a60, 0xa86c48, 0x8a5a40, 0x634030]);
            }
            1 => {
                swatches(ui, &mut y, "Eye colour", &mut l.iris, &[0x3f7fc0, 0x4a8a8a, 0x5a9a4a, 0x7a5a3a, 0xa9683a, 0xd8a020, 0x8a5ac0, 0xc04a5a, 0x6a7a8a]);
                y += 10.0;
                row(ui, &mut y, "Eye size", &mut l.eyes);
                row(ui, &mut y, "Eye tilt", &mut l.tilt);
                row(ui, &mut y, "Brows", &mut l.brows);
                row(ui, &mut y, "Nose", &mut l.build.nose);
                row(ui, &mut y, "Mouth", &mut l.mouth);
                row(ui, &mut y, "Lip colour", &mut l.lips);
                row(ui, &mut y, "Cheeks", &mut l.build.cheeks);
                row(ui, &mut y, "Jaw", &mut l.build.jaw);
                row(ui, &mut y, "Ears", &mut l.build.ears);
            }
            2 => {
                for (i, (k, s)) in hair::STYLES.into_iter().enumerate() {
                    if ui.button(rect(x + (i % 3) as f32 * (w / 3.0), y - 24.0 + (i / 3) as f32 * 66.0, w / 3.0 - 12.0, 54.0), s, 24.0, l.style == k) {
                        l.style = k;
                    }
                }
                y += 222.0;
                swatches(ui, &mut y, "Hair colour", &mut l.hair, &[0x7a4a2c, 0x4a3028, 0x2a2430, 0x35304a, 0xe0bd6a, 0xf0e0b8, 0xc9763a, 0xb0403d, 0x8a2430, 0xd8d4d8, 0x9a9088, 0xe88aa0, 0x7a5ab8, 0x4a7ac0, 0x4a9a8a, 0x6a9a4a, 0xf4a0b8, 0xb8d0f0]);
            }
            _ => {
                for (i, (k, s)) in CHOICES.into_iter().enumerate() {
                    if ui.button(rect(x + (i % 2) as f32 * (w / 2.0), y - 24.0 + (i / 2) as f32 * 66.0, w / 2.0 - 12.0, 54.0), s, 24.0, l.outfit == k) {
                        l.outfit = k;
                    }
                }
                y += 222.0;
                swatches(ui, &mut y, "Main colour", &mut l.main, &cloth);
                swatches(ui, &mut y, "Second colour", &mut l.second, &cloth);
            }
        }
        let b = r.y + r.h - 84.0;
        let back = ui.button(rect(x, b, 170.0, 56.0), "Back", 26.0, false);
        let dice = ui.button(rect(x + 186.0, b, 170.0, 56.0), "Surprise me", 24.0, false);
        let can = ready && !busy;
        let go = ui.button(rect(x + w - 262.0, b, 250.0, 56.0), if can { "Set out" } else { "One moment…" }, 27.0, can) && can;
        ui.label(r.x * 0.5, ui.h - 44.0, BODY, 23.0, Align::Mid, [1.0, 1.0, 1.0, 0.9], "Pull at the figure to turn it");
        if dice {
            let mut q = Rng::new((self.time * 1000.0) as u32 | 1);
            let list: Vec<Look> = folk::looks().into_iter().skip(10).collect();
            let mut n = list[q.below(list.len())];
            n.hair = hex(*q.pick(&[0x7a4a2c, 0x2a2430, 0xe0bd6a, 0xc9763a, 0xb0403d, 0xd8d4d8, 0x7a5ab8, 0x4a7ac0]));
            n.main = hex(*q.pick(&cloth));
            n.second = hex(*q.pick(&cloth));
            n.outfit = CHOICES[q.below(CHOICES.len())].0;
            n.eyes = q.range(0.3, 0.8);
            n.build.nose = q.range(0.2, 0.6);
            n.seed = q.u32() % 900;
            *l = n;
        }
        if back {
            self.mode = Mode::Title;
        }
        self.sculpt();
        if go {
            let name = self.name.trim().to_string();
            let s = Save { name: if name.is_empty() { "Hero".into() } else { name }, class: self.class, look: self.look, ..Default::default() };
            s.write();
            self.begin(s);
            if let Some(p) = &mut self.play {
                p.banner = Some(("Eldoria".into(), "Find Mira in the Adventure Guild".into(), 4.5));
                p.tell("W A S D to walk, Shift to run, Space to jump, F to roll");
                p.tell("Left button strikes, right button guards. M is the map.");
            }
        }
    }
}
thread_local!(static LAST: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) });

pub fn run() {
    let mut a = match App::new() {
        Ok(a) => a,
        Err(e) => panic!("Eldoria could not start: {e}"),
    };
    let mut input = Input::default();
    let mut ev = Vec::new();
    let mut last = std::time::Instant::now();
    while !a.quit && !input.close {
        ev.clear();
        a.win.poll(&mut ev);
        input.take(&ev);
        let now = std::time::Instant::now();
        let dt = (now - last).as_secs_f32().clamp(0.0005, 0.05);
        last = now;
        a.frame(dt, &input);
        a.win.swap();
    }
    if let Some(p) = &mut a.play {
        p.store();
    }
}
/// Plays by itself from a list of instructions and takes pictures along the way, for testing.
pub fn demo(script: &str) {
    let mut a = App::new().unwrap();
    let mut input = Input::default();
    let mut ev = Vec::new();
    let mut held: Vec<Event> = Vec::new();
    let code = |s: &str| match s {
        "W" => key::W, "A" => key::A, "S" => key::S, "D" => key::D, "E" => key::E, "F" => key::F, "Z" => key::Z, "X" => key::X, "C" => key::C, "H" => key::H, "M" => key::M,
        "SPACE" => key::SPACE, "SHIFT" => key::LSHIFT, "ESC" => key::ESC, "RIGHT" => key::RIGHT, "LEFT" => key::LEFT, "ENTER" => key::ENTER, "BACK" => key::BACKSPACE,
        _ => panic!("no key {s}"),
    };
    let text = std::fs::read_to_string(script).unwrap();
    let mut worst = (0.0f32, 0u32, 0.0f32);
    for l in text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let w: Vec<&str> = l.split(' ').collect();
        let n = |i: usize| w[i].parse::<f32>().unwrap();
        let mut frames = 1;
        let mut fire: Vec<Event> = std::mem::take(&mut held);
        match w[0] {
            "wait" => frames = (n(1) * 30.0) as usize,
            "hold" => fire.push(Event::Key(code(w[1]), true)),
            "free" => fire.push(Event::Key(code(w[1]), false)),
            "press" => {
                fire.push(Event::Key(code(w[1]), true));
                held.push(Event::Key(code(w[1]), false));
            }
            "look" => fire.push(Event::Look(n(1), n(2))),
            "button" => fire.push(Event::Button(n(1) as u8, n(2) == 1.0)),
            "click" => {
                fire.push(Event::Button(0, true));
                held.push(Event::Button(0, false));
            }
            "at" => {
                // in the units of the interface
                let k = a.size.1 as f32 / 1080.0;
                fire.push(Event::Pointer(n(1) * k, n(2) * k));
                fire.push(Event::Button(0, true));
                held.push(Event::Button(0, false));
            }
            "type" => w[1].chars().for_each(|c| fire.push(Event::Char(c))),
            "ready" => {
                while !a.ready() || a.sculpting.is_some() || a.world.ground.update(a.stage, true) < 1.0 {
                    a.receive();
                    std::thread::sleep(std::time::Duration::from_millis(4));
                }
            }
            "go" => {
                // x z yaw hour
                let p = a.play.as_mut().unwrap();
                p.hero.who.pos = v3(n(1), a.world.solids.height(n(1), n(2)), n(2));
                p.view.yaw = n(3);
                p.hero.who.yaw = n(3);
                p.hour = n(4);
                p.view.pitch = w.get(5).map_or(-0.12, |v| v.parse().unwrap());
                let q = p.hero.who.pos;
                while a.world.ground.update(q, true) < 1.0 {
                    std::thread::sleep(std::time::Duration::from_millis(4));
                }
                a.world.flora.update(q, &mut a.world.solids, 999);
            }
            "set" => {
                let s = &mut a.play.as_mut().unwrap().save;
                match w[1] {
                    "level" => s.level = n(2) as u32,
                    "gold" => s.gold = n(2) as u32,
                    "quest" => (s.quest, s.count) = (n(2) as u32, n(3) as u32),
                    _ => panic!(),
                }
            }
            "say" => {
                let p = a.play.as_ref().unwrap();
                let q = p.hero.who.pos;
                println!("{}: at {:.1} {:.1} life {:.0} level {} xp {} gold {} quest {}/{} foes {} near {} triangles {}", w[1], q.x, q.z, p.hero.life, p.save.level, p.save.xp, p.save.gold, p.save.quest, p.save.count, p.foes.len(), p.foes.iter().filter(|f| !f.dead()).map(|f| (f.pos - q).flat()).fold(999.0, f32::min), a.r.count.get());
                continue;
            }
            "hunt" => {
                // walks up to the nearest foe and strikes until it falls, or time runs out
                let t0 = a.time;
                a.blind = true;
                let mut k = 0u32;
                loop {
                    let p = a.play.as_mut().unwrap();
                    let q = p.hero.who.pos;
                    let f = p.foes.iter().filter(|f| !f.dead()).min_by(|x, y| (x.pos - q).flat().total_cmp(&(y.pos - q).flat())).map(|f| f.pos - q);
                    if a.time - t0 > n(1) || p.hero.dead > 0.0 {
                        break;
                    }
                    let mut e = vec![Event::Key(key::W, true)];
                    if let Some(d) = f {
                        p.view.yaw += turn(p.view.yaw, d.yaw()) * 0.3;
                        if d.flat() < 2.6 {
                            e[0] = Event::Key(key::W, false);
                            e.push(Event::Button(0, k % 9 == 0));
                        }
                    }
                    k += 1;
                    if p.hero.life < p.hero.max * 0.3 {
                        e.push(Event::Key(key::H, k % 20 == 0));
                    }
                    input.take(&e);
                    a.frame(1.0 / 30.0, &input);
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
            let t = std::time::Instant::now();
            a.frame(1.0 / 30.0, &input);
            let t = t.elapsed().as_secs_f32();
            worst = (worst.0.max(t), worst.1 + 1, worst.2 + t);
            a.win.swap();
        }
    }
    println!("{} pictures, {:.1} ms each, the slowest {:.1} ms", worst.1, worst.2 / worst.1 as f32 * 1000.0, worst.0 * 1000.0);
}
