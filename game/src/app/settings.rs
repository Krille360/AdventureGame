//! Machine preferences and the menu in the game. Both the title and the game use the page with the settings.
use super::*;
use crate::input::{Bindings, ACTIONS};
use lobby::{gem, press, GOLD, LEFT, PAPER};
use std::time::{Duration, Instant};

const PRESETS: [&str; 6] = ["Fastest", "Low", "Medium", "High", "Ultra", "Extreme"];
/// How finely each of them draws. See `scale`.
pub(super) const FINE: [f32; 6] = [0.35, 0.5, 0.75, 1., 1., 1.];
const DETAIL: [&str; 4] = ["Low", "Medium", "High", "Ultra"];
const TABS: [&str; 4] = ["Display", "Graphics", "Audio", "Controls"];
/// The most pictures in a second, with nought for as many as there can be.
const LIMITS: [u16; 7] = [0, 30, 60, 90, 120, 144, 240];
/// How far down dynamic resolution may go.
const FLOORS: [f32; 4] = [0.5, 0.6, 0.7, 0.8];
/// How wide one sees in third person on a wide screen, in degrees from side to side: the least, the usual and the most.
const LENS: [f32; 3] = [70., 87., 110.];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Settings {
    pub volume: f32,
    pub music: f32,
    pub effects: f32,
    pub interface: f32,
    /// How loud the other players' voices are, and when they hear one's own: never, while a key is held, or whenever one
    /// says something. For the last, how loud that has to be.
    pub speech: f32,
    pub voice: u8,
    pub sensing: f32,
    pub fine: f32,
    pub adaptive: u8,
    /// Which of `FLOORS`.
    pub floor: u8,
    pub limit: u16,
    pub fps: u8,
    /// Whether the log says more, and more often, about what is slow.
    pub closely: bool,
    pub vsync: bool,
    pub ink: f32,
    /// A window, the whole screen without a frame, or the screen to itself: see `Show`.
    pub show: u8,
    /// How the window lies on the desktop when it does not cover the screen.
    pub frame: Frame,
    pub graphics: Graphics,
    pub picture: Picture,
    pub lens: f32,
    pub shake: f32,
    pub rush: bool,
    pub sensitivity: Option<f32>,
    pub invert: bool,
    pub bindings: Bindings,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 0.8, music: 0.6, effects: 1., interface: 1., speech: 1., voice: 1, sensing: 0.5,
            fine: 0.5, adaptive: 0, floor: 2, limit: 0, fps: 0, closely: false, vsync: false, ink: 0.5, show: 2, frame: Frame { size: (1600, 900), at: None, max: false },
            graphics: Graphics::default(), picture: Picture::default(), lens: LENS[1], shake: 1., rush: true,
            sensitivity: None, invert: false, bindings: Bindings::default(),
        }
    }
}
pub(super) fn shown(v: u8) -> Show {
    [Show::Framed, Show::Whole, Show::Full][v.min(2) as usize]
}
impl Settings {
    fn file() -> std::path::PathBuf { data_dir().join("settings.txt") }
    pub(super) fn read() -> Self {
        Self::parse(&std::fs::read_to_string(Self::file()).unwrap_or_default())
    }
    fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let Some((key, raw)) = line.split_once(' ') else { continue };
            if key == "window" {
                let l: Vec<i32> = raw.split(' ').filter_map(|v| v.parse().ok()).collect();
                if let [w, h, max, ref at @ ..] = l[..] {
                    s.frame = Frame { size: (w.clamp(320, 16_000) as u32, h.clamp(200, 16_000) as u32), at: if let [x, y] = *at { Some((x, y)) } else { None }, max: max == 1 };
                }
                continue;
            }
            let Some(v) = raw.parse::<f32>().ok().filter(|x| x.is_finite()) else { continue };
            let unit = v.clamp(0., 1.);
            let quality = v.clamp(0., 3.) as u8;
            let up_to = |most: f32| v.clamp(0., most) as u8;
            if let Some(i) = key.strip_prefix("bind.").and_then(|n| n.parse::<usize>().ok()) {
                s.bindings.assign(i, v as u16);
                continue;
            }
            let g = &mut s.graphics;
            match key {
                "volume" => s.volume = unit,
                "music" => s.music = unit,
                "effects" => s.effects = unit,
                "interface" => s.interface = unit,
                "speech" => s.speech = unit,
                "voice" => s.voice = up_to(2.),
                "sensing" => s.sensing = unit,
                "ink" => s.ink = unit,
                "fine" => s.fine = unit,
                "vsync" => s.vsync = unit > 0.5,
                "fps" => s.fps = up_to(4.),
                "closely" => s.closely = unit > 0.5,
                "adaptive" => s.adaptive = up_to(4.),
                "floor" => s.floor = quality,
                "limit" => s.limit = LIMITS.into_iter().find(|l| *l as f32 == v).unwrap_or(0),
                "show" => s.show = up_to(2.),
                // when there were only two ways
                "full" => s.show = if unit > 0.5 { 2 } else { 0 },
                "invert" => s.invert = unit > 0.5,
                "sens" => s.sensitivity = Some(v.clamp(0.2, 2.5)),
                "lens" => s.lens = v.clamp(LENS[0], LENS[2]),
                "shake" => s.shake = unit,
                "rush" => s.rush = unit > 0.5,
                "brightness" => s.picture.brightness = unit,
                "contrast" => s.picture.contrast = unit,
                "colour" => s.picture.colour = unit,
                "sharpness" => s.picture.sharpness = unit,
                "vignette" => s.picture.vignette = unit,
                "aa" => g.aa = quality,
                // One choice used to stand for several. A file from then says nothing of the others, and what it says
                // counts for them too, so that everything looks as it did. They come after it in a newer file.
                "lod" => (g.lod, g.people, g.hair, g.trees, g.grass) = (quality, quality, quality, quality, quality),
                "lighting" => (g.lighting, g.shafts) = (quality, (quality == 3) as u8),
                "shadows" => (g.shadows, g.shadow_map) = (quality, [3, 1, 3, 4][quality as usize]),
                "particles" => (g.particles, g.weather) = (quality, quality),
                "surfaces" => {
                    g.surfaces = up_to(6.);
                    (g.mirrors, g.density) = (g.surfaces.saturating_sub(3), if g.surfaces == 6 { 3 } else { 2 });
                }
                "water" => g.water = quality,
                "contact" => g.contact = up_to(2.),
                "bloom" => g.bloom = up_to(2.),
                "occlusion" => g.occlusion = quality,
                "people" => g.people = quality,
                "hair" => g.hair = quality,
                "trees" => g.trees = quality,
                "grass" => g.grass = up_to(4.),
                "density" => g.density = up_to(4.),
                "view" => g.view = quality,
                "shadow_map" => g.shadow_map = up_to(5.),
                "shadow_far" => g.shadow_far = up_to(4.),
                "weather" => g.weather = quality,
                "shafts" => g.shafts = up_to(2.),
                "mirrors" => g.mirrors = quality,
                _ => {}
            }
        }
        // Older settings wrote every key, including the former C/H defaults.
        if !text.lines().any(|l| l == "craft_keys 1")
            && s.bindings.label("H") == "C" && s.bindings.label("C") == "H" {
            let craft = ACTIONS.iter().position(|a| a.1 == "C").unwrap();
            s.bindings.assign(craft, key::C);
        }
        s
    }
    pub(super) fn text(&self) -> String {
        let (g, p) = (self.graphics, self.picture);
        let mut out = format!(concat!(
            "volume {}\nmusic {}\neffects {}\ninterface {}\nfine {}\nadaptive {}\nfps {}\nvsync {}\nink {}\nshow {}\ninvert {}\n",
            "aa {}\nlod {}\nlighting {}\nshadows {}\nparticles {}\nwater {}\nsurfaces {}\nocclusion {}\ncontact {}\nbloom {}\n"),
            self.volume, self.music, self.effects, self.interface, self.fine, self.adaptive, self.fps, self.vsync as u8, self.ink, self.show, self.invert as u8,
            g.aa, g.lod, g.lighting, g.shadows, g.particles, g.water, g.surfaces, g.occlusion, g.contact, g.bloom);
        // these have to come after those they were once a part of. See `parse`
        out += &format!("people {}\ntrees {}\ngrass {}\ndensity {}\nview {}\nshadow_map {}\nshadow_far {}\nweather {}\nshafts {}\nmirrors {}\n",
            g.people, g.trees, g.grass, g.density, g.view, g.shadow_map, g.shadow_far, g.weather, g.shafts, g.mirrors);
        out += &format!("hair {}\n", g.hair);
        out += &format!("closely {}\nlimit {}\nfloor {}\nlens {}\nshake {}\nrush {}\nbrightness {}\ncontrast {}\ncolour {}\nsharpness {}\nvignette {}\n",
            self.closely as u8, self.limit, self.floor, self.lens, self.shake, self.rush as u8, p.brightness, p.contrast, p.colour, p.sharpness, p.vignette);
        out += &format!("speech {}\nvoice {}\nsensing {}\n", self.speech, self.voice, self.sensing);
        let f = self.frame;
        out += &format!("window {} {} {}{}\n", f.size.0, f.size.1, f.max as u8, f.at.map_or(String::new(), |a| format!(" {} {}", a.0, a.1)));
        out.push_str("craft_keys 1\n");
        for (i,k) in self.bindings.0.iter().enumerate() { out.push_str(&format!("bind.{i} {k}\n")); }
        if let Some(v) = self.sensitivity { out.push_str(&format!("sens {v}\n")); }
        out
    }
    pub(super) fn write(&self) {
        let _ = std::fs::create_dir_all(data_dir());
        let _ = std::fs::write(Self::file(), self.text());
    }
    fn preset(&self) -> Option<u8> {
        (0u8..6).find(|&q| self.graphics == Graphics::preset(q) && self.fine == FINE[q as usize])
    }
    pub(super) fn choose(&mut self, preset: u8) {
        (self.graphics, self.fine) = (Graphics::preset(preset), FINE[preset.min(5) as usize]);
    }
    /// The same with one line of the file changed, for scripts that try things out.
    pub(super) fn with(&self, line: &str) -> Self {
        Self::parse(&format!("{}{line}\n", self.text()))
    }
    pub(super) fn comfort(&self) -> Comfort {
        let half = |deg: f32| (deg * 0.5).to_radians().tan();
        Comfort { lens: half(self.lens) / half(LENS[1]), shake: self.shake, rush: self.rush }
    }
    pub(super) fn goal(&self) -> Goal {
        // between two pictures there may be no more time than this, however quick the computer is
        let least = if self.limit > 0 { 1. / self.limit as f32 } else { 0. };
        Goal { target: self.adaptive, ceiling: scale(self.fine), floor: FLOORS[self.floor.min(3) as usize], least, vsync: self.vsync }
    }
}

/// How far down one has come on a page that is longer than there is room for, and where its parts begin.
#[derive(Default)]
pub(super) struct Scroll {
    at: f32,
    want: f32,
    long: f32,
    parts: Vec<(&'static str, f32)>,
    asked: Option<usize>,
    /// When the last picture of it was.
    seen: f32,
}
impl Scroll {
    /// The furthest down there is anything to see.
    fn most(&self, high: f32) -> f32 {
        (self.long - high).max(0.)
    }
    /// The part one is looking at: the one that was asked for, and otherwise what lies by a line that goes from the top of
    /// what one sees to the bottom of it while one goes from one end of the page to the other.
    fn part(&self, high: f32) -> usize {
        self.asked.unwrap_or_else(|| {
            let line = self.want + high * self.want / self.most(high).max(1.) + 1.;
            self.parts.iter().rposition(|p| p.1 <= line).unwrap_or(0)
        })
    }
    fn go_to(&mut self, i: usize, high: f32) {
        self.want = self.parts[i].1.clamp(0., self.most(high));
        self.asked = Some(i);
    }
    fn go(&mut self, by: f32, high: f32, time: f32) {
        let dt = (time - self.seen).clamp(0., 0.1);
        self.seen = time;
        if by != 0. { self.asked = None; }
        self.want = (self.want + by).clamp(0., self.most(high));
        self.at = damp(self.at, self.want, 22., dt);
        if (self.at - self.want).abs() < 0.5 { self.at = self.want; }
    }
}

pub(super) fn label(ui: &mut Ui, x: f32, y: f32, t: &str, col: u32) {
    ui.text(x, y, BOLD, 15., Align::Left, tint(col, 1.), t);
}
/// One of several things to choose from.
fn cell(ui: &mut Ui, r: Rect, name: &str, on: bool) -> bool {
    let over = ui.over(r);
    let cut = 5. / r.w;
    ui.plate(r, cut, tint(if on { 0x4a4794 } else if over { 0x43427a } else { 0x232247 }, 0.97));
    ui.plate_frame(r, cut, 1.5, tint(GOLD, if on { 0.95 } else if over { 0.5 } else { 0.16 }));
    // a narrow window has less room for the words
    let size = (14. * (r.w - 14.) / ui.width(BOLD, 14., name).max(1.)).clamp(10., 14.);
    ui.text(r.x + r.w * 0.5, r.y + r.h * 0.5 + size * 0.36, BOLD, size, Align::Mid, tint(if on { 0xffffff } else { PAPER }, if on || over { 1. } else { 0.8 }), name);
    ui.pressed(r)
}
pub(super) fn choices(ui: &mut Ui, r: Rect, options: &[&str], current: usize) -> Option<usize> {
    let step = (r.w + 5.) / options.len() as f32;
    let mut pick = None;
    for (i, name) in options.iter().enumerate() {
        if cell(ui, rect(r.x + i as f32 * step, r.y, step - 5., r.h), name, current == i) { pick = Some(i); }
    }
    pick
}
fn pct(v: f32) -> String { format!("{:.0} %", v * 100.) }

/// One line after another: what it is about to the left, and what one can choose to the right.
struct Form<'a> {
    ui: &'a mut Ui,
    r: Rect,
    y: f32,
    step: f32,
    /// What there is to know about the line the pointer is on.
    hint: &'static str,
    /// Where one can see them, and which parts there have been.
    view: Rect,
    parts: Vec<(&'static str, f32)>,
}
impl Form<'_> {
    /// A name for the lines that follow.
    fn head(&mut self, t: &'static str) {
        self.parts.push((t, self.y));
        let (x, y) = (self.r.x, self.y + 17.);
        let w = self.ui.text(x, y, HEAD_F, 14., Align::Left, tint(GOLD, 0.95), t);
        self.ui.sideways(rect(x + w + 12., y - 5., self.r.w - w - 12., 1.), tint(GOLD, 0.45), tint(GOLD, 0.05));
        self.y += 24.;
    }
    /// A little air before the next part.
    fn gap(&mut self) {
        self.y += 12.;
    }
    fn row(&mut self, name: &str, hint: &'static str) -> Rect {
        let q = rect(self.r.x - 12., self.y, self.r.w + 24., self.step);
        if q.has(self.ui.mouse.pos) && self.view.has(self.ui.mouse.pos) {
            self.ui.sideways(q, tint(0x43427a, 0.55), tint(0x43427a, 0.1));
            self.hint = hint;
        }
        let side = if self.r.w < 640. { 172. } else { 214. };
        label(self.ui, self.r.x, self.y + self.step * 0.5 + 5.4, name, PAPER);
        self.y += self.step;
        rect(self.r.x + side, q.y + (self.step - 30.) * 0.5, self.r.w - side, 30.)
    }
    fn pick(&mut self, name: &str, hint: &'static str, options: &[&str], v: &mut u8) -> bool {
        let at = self.row(name, hint);
        let new = choices(self.ui, at, options, *v as usize);
        if let Some(i) = new { *v = i as u8; }
        new.is_some()
    }
    fn flag(&mut self, name: &str, hint: &'static str, options: [&str; 2], v: &mut bool) {
        let mut i = *v as u8;
        self.pick(name, hint, &options, &mut i);
        *v = i != 0;
    }
    /// A slider from 0 to 1, with what it comes to beside it.
    fn slide(&mut self, id: u64, name: &str, hint: &'static str, v: &mut f32, say: impl Fn(f32) -> String) -> bool {
        let at = self.row(name, hint);
        self.ui.text(at.x + at.w, at.y + 20.4, BOLD, 14., Align::Right, tint(GOLD, 1.), &say(*v));
        self.ui.slider(id, rect(at.x + 8., at.y + 5., at.w - 86., 20.), v, tint(GOLD, 1.), tint(0x4a4560, 0.9))
    }
    /// One with a middle that is easy to find again.
    fn mid(&mut self, id: u64, name: &str, hint: &'static str, v: &mut f32, say: impl Fn(f32) -> String) {
        if self.slide(id, name, hint, v, say) {
            *v = (*v * 50.).round() / 50.;
            if (*v - 0.5).abs() < 0.03 { *v = 0.5; }
        }
    }
}

impl App {
    pub(super) fn save_game(p: &mut Play) -> bool {
        if p.retired || p.fallen > 0. || !p.men[0].alive { return false; }
        p.store();
        p.s.say("at", p.zone_name);
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        p.s.set("played", now as f64);
        p.s.write()
    }

    /// The menu in the game, and the pages behind it.
    pub(super) fn pause(&mut self, p: &mut Play, input: &Input, fresh: bool) {
        if p.open == Page::Settings {
            if self.preferences(input, Some(p)) { p.back(); }
            return;
        }
        let server = p.net.as_ref().map(|n| n.server.clone());
        if matches!(p.open, Page::Leave | Page::Exit) {
            let leaving = p.open == Page::Leave;
            let there = server.as_deref().unwrap_or("the server");
            let (title, what, yes) = if leaving {
                ("Leave server?", format!("{} is saved on {there}, and you go back to the list of servers.", p.s.name), "Leave server")
            } else {
                ("Exit to desktop?", format!("{} is saved on {there}, and Eldoria closes.", p.s.name), "Exit to desktop")
            };
            match cover::sure(&mut self.ui, input, title, &what, yes, self.save_note, self.time) {
                Some(true) if !Self::save_game(p) => self.save_note = "That is not safe right now. Try again.",
                // the server is told, and has the hero, before anything else is done
                Some(true) if leaving => (self.leaving, p.quit) = (true, true),
                Some(true) => self.quit = true,
                Some(false) => {
                    self.save_note = "";
                    p.back();
                }
                None => {}
            }
            return;
        }
        let who = format!("{}  ·  Level {}{}", p.s.name, p.s.level(), server.map_or(String::new(), |s| format!("  ·  {s}")));
        let cancel = !fresh && (input.hit.contains(&key::ESC) || input.hit.contains(&key::BACKSPACE));
        if fresh { self.rung = 0; }
        let quiet = Input::default();
        // whatever opened the page is not an answer to it
        let wish = cover::rest_page(&mut self.ui, if fresh { &quiet } else { input }, &mut self.rung, &who, self.save_note, self.time);
        if cancel { return p.close(); }
        let Some(wish) = wish else { return };
        self.save_note = "";
        match wish {
            cover::Rest::Return => p.close(),
            cover::Rest::Settings => p.go(Page::Settings),
            cover::Rest::Heroes => {
                if Self::save_game(p) { p.quit = true; } else { self.save_note = "You cannot change heroes right now."; }
            }
            cover::Rest::Leave => p.go(Page::Leave),
            cover::Rest::Exit => p.go(Page::Exit),
            cover::Rest::Retire => p.go(Page::Retire),
        }
    }
    /// The page with the settings. It stands to the left, so that one sees what becomes of the world while one chooses.
    /// Gives whether one is done with it.
    pub(super) fn preferences(&mut self, input: &Input, mut play: Option<&mut Play>) -> bool {
        let ui = &mut self.ui;
        let capturing = self.rebind.is_some();
        if let Some(i) = self.rebind {
            if input.hit.contains(&key::ESC) { self.rebind = None; }
            else if let Some(code) = input.hit.iter().copied().find(|k| Bindings::valid(*k))
                .or_else(|| input.pressed.iter().position(|v| *v).map(|j|201+j as u16)) {
                self.set.bindings.assign(i,code);
                self.set.write();
                self.rebind = None;
            }
        }
        if play.is_some() { cover::dusk(ui); }
        let left = (ui.w * LEFT).min(40.0_f32.max(ui.w * 0.03));
        let r = lobby::page(ui, rect(left, 38., (ui.w - 2. * left).min(858.), 824.), "Settings", "");
        cover::crest(ui, rect(r.x + r.w - 54., r.y - 78., 58., 58.));
        if !capturing {
            let next = input.hit.contains(&key::TAB).then_some((self.tab as usize + 1) % TABS.len());
            if let Some(tab) = choices(ui, rect(r.x, r.y, r.w, 38.), &TABS, self.tab as usize).or(next) {
                (self.tab, self.leaf) = (tab as u8, Scroll::default());
                return false;
            }
        }
        let at = self.tab as f32 + 0.5;
        gem(ui, r.x + (r.w + 5.) * at / TABS.len() as f32 - 2.5, r.y + 38., 6., 1.);
        let old = self.set;
        let s = &mut self.set;
        let foot = r.y + r.h - 48.;
        let mut f = Form { ui, r, y: r.y + 54., step: 44., hint: "", view: r, parts: Vec::new() };
        match self.tab {
            0 => {
                f.pick("Window", ["F11 changes to the whole screen and back at any time.", "Covers the screen, and other windows can lie on top of it. F11 changes at any time.", "Has the screen to itself, which is the quickest. F11 changes at any time."][s.show.min(2) as usize], &["Windowed", "Borderless", "Fullscreen"], &mut s.show);
                if self.sync_available {
                    f.flag("VSync", "Waits for the screen, so that pictures never tear. The hands feel a little slower.", ["Off", "On"], &mut s.vsync);
                } else {
                    let q = f.row("VSync", "The graphics driver decides about this one.");
                    f.ui.text(q.x + 8., q.y + 20.4, BODY, 15., Align::Left, tint(PAPER, 0.7), "Controlled by the graphics driver");
                }
                let mut i = LIMITS.iter().position(|l| *l == s.limit).unwrap_or(0) as u8;
                if f.pick("Frame limit", "The most pictures in a second. A limit keeps the computer cooler and quieter.", &["None", "30", "60", "90", "120", "144", "240"], &mut i) { s.limit = LIMITS[i as usize]; }
                if f.slide(702, "Render scale", "How finely the world is drawn. Lower is much faster, above 100 % is smoother. Words stay sharp.", &mut s.fine, |v| pct(scale(v))) {
                    s.fine = (s.fine * 40.).round() / 40.;
                    if (s.fine - 0.5).abs() < 0.03 { s.fine = 0.5; }
                }
                f.pick("Dynamic resolution", "Draws the world less finely while that is needed to reach this many pictures in a second.", &["Off", "30 FPS", "60 FPS", "90 FPS", "120 FPS"], &mut s.adaptive);
                f.pick("Lowest resolution", "How far down dynamic resolution may go.", &["50 %", "60 %", "70 %", "80 %"], &mut s.floor);
                let mut v = (s.lens - LENS[0]) / (LENS[2] - LENS[0]);
                if f.slide(704, "Field of view", "How wide one sees in third person. First person follows along. Wider draws more of the world.", &mut v, |v| format!("{:.0}°", LENS[0] + v * (LENS[2] - LENS[0]))) {
                    s.lens = (LENS[0] + v * (LENS[2] - LENS[0])).round();
                    if (s.lens - LENS[1]).abs() < 1.5 { s.lens = LENS[1]; }
                }
                f.pick("FPS counter", "Shows how many pictures there are in a second.", &["Off", "Top L", "Top R", "Bottom L", "Bottom R"], &mut s.fps);
                f.flag("Detailed log", "Writes down every slow picture and what there was to do in it, in logs/latest.log. For finding out what is slow.", ["Off", "On"], &mut s.closely);
            }
            1 => {
                // what sets the most of it at once, and the way to each part, stay where they are
                let now = s.preset();
                let mut i = now.unwrap_or(u8::MAX);
                if f.pick(if now.is_some() { "Preset" } else { "Preset  ·  Custom" }, "Sets all of this and the render scale at once, except Picture and Motion.", &PRESETS, &mut i) { s.choose(i); }
                let bar = rect(r.x, f.y + 6., r.w, 26.);
                let view = rect(r.x - 12., bar.y + bar.h + 12., r.w + 24., foot - 14. - bar.y - bar.h - 12.);
                let leaf = &mut self.leaf;
                let k = |c: u16| input.hit.contains(&c) as i32 as f32;
                let by = (k(key::DOWN) - k(key::UP)) * 80. - if view.has(f.ui.mouse.pos) { f.ui.mouse.wheel * 80. } else { 0. };
                leaf.go(by, view.h, self.time);
                f.ui.clip(view);
                (f.view, f.step, f.r.w, f.y) = (view, 40., r.w - 16., view.y - leaf.at);
                let top = f.y;
                let g = &mut s.graphics;
                f.head("Materials");
                f.pick("Anti-aliasing", "Smooths jagged edges.", &["Off", "FXAA", "Crisp FXAA", "Ultra AA"], &mut g.aa);
                f.pick("Surface detail", "Grain in wood, stone and cloth, and finer shapes close by from Ultra and up.", &["Basic", "Low", "Medium", "High", "Ultra", "Ultra+", "Max"], &mut g.surfaces);
                f.pick("Lighting", "From flat colours to light that bounces, glows through leaves and hangs in the air.", &["Basic", "Cel", "Soft", "Rich"], &mut g.lighting);
                f.pick("Water", "Waves, light on the bottom and foam.", &DETAIL, &mut g.water);
                f.gap();
                f.head("World");
                f.pick("View distance", "How far away hills, houses and forests can be seen. Haze hides the rest.", &["Near", "Medium", "Far", "Very far"], &mut g.view);
                f.pick("Buildings", "How near a house has to be to show every beam and roof tile.", &DETAIL, &mut g.lod);
                f.pick("Hair & beard wind", "From guide motion to separate gusts and fine flutter along strands.", &DETAIL, &mut g.hair);
                f.pick("People & creatures", "How near they have to be to show every fold and strand of hair.", &DETAIL, &mut g.people);
                f.pick("Trees", "How near a tree has to be to show all its leaves.", &DETAIL, &mut g.trees);
                f.pick("Grass distance", "How far away grass and flowers grow.", &["24 m", "32 m", "40 m", "56 m", "80 m"], &mut g.grass);
                f.pick("Grass density", "How close grass and flowers stand.", &["Off", "Sparse", "Normal", "Lush", "Dense"], &mut g.density);
                f.gap();
                f.head("Shadows");
                f.pick("Shadow edges", "How soft the edges are. Without shadows the game runs much faster.", &["No shadows", "Hard", "Soft", "Ultra soft"], &mut g.shadows);
                f.pick("Shadow resolution", "How finely shadows are drawn. The highest needs a graphics card with room to spare.", &["1024", "1536", "2048", "3072", "4096", "6144"], &mut g.shadow_map);
                f.pick("Shadow distance", "How far from the hero shadows fall. The same resolution has to last for all of it.", &["30 m", "45 m", "58 m", "80 m", "110 m"], &mut g.shadow_far);
                f.gap();
                f.head("Effects");
                f.pick("Ambient occlusion", "Soft shade in corners and where things meet.", &["Off", "Low", "High", "Ultra"], &mut g.occlusion);
                f.pick("Contact shadows", "Small shadows right where something stands, too small for the others.", &["Off", "8 steps", "16 steps"], &mut g.contact);
                f.pick("Bloom", "A glow around lamps, magic and other bright things.", &["Off", "Soft", "Wide"], &mut g.bloom);
                f.pick("Sun rays", "Light that falls in between houses and branches when one looks towards the sun.", &["Off", "Soft", "Strong"], &mut g.shafts);
                f.pick("Reflections", "What wet streets show of what is around them. Ultra has them in metal too.", &["Off", "Low", "High", "Ultra"], &mut g.mirrors);
                f.pick("Particles", "Sparks, smoke, leaves and magic. Warnings on the ground are always shown.", &DETAIL, &mut g.particles);
                f.pick("Rain and snow", "How many drops and flakes there are around the camera.", &DETAIL, &mut g.weather);
                f.gap();
                f.head("Picture");
                let p = &mut s.picture;
                f.mid(730, "Brightness", "Lifts what is dark without burning out what is bright.", &mut p.brightness, |v| pct(0.5 + v));
                f.mid(731, "Contrast", "How far apart dark and bright are.", &mut p.contrast, |v| pct(0.75 + v * 0.5));
                f.mid(732, "Colour", "From black and white to very colourful.", &mut p.colour, |v| pct(v * 2.));
                f.slide(733, "Sharpness", "Brings out edges. Good together with a lower render scale.", &mut p.sharpness, pct);
                f.slide(734, "Dark corners", "How much darker the picture is towards its corners.", &mut p.vignette, pct);
                f.mid(703, "Ink outlines", "How thick the drawn lines around everything are. At 0 % there are none.", &mut s.ink, |v| pct(v * 2.));
                f.gap();
                f.head("Motion");
                f.slide(735, "Camera shake", "How much blows, landings and dragons shake the camera.", &mut s.shake, pct);
                f.flag("Speed effects", "Lines along the edges and a wider view at great speed.", ["Off", "On"], &mut s.rush);
                f.gap();
                let q = f.row("Picture and motion", "Brightness and everything else under Picture and Motion as it was from the beginning. The rest stays.");
                if cell(f.ui, rect(q.x + q.w - 150., q.y, 150., q.h), "Reset these", false) {
                    let d = Settings::default();
                    (s.picture, s.ink, s.shake, s.rush) = (d.picture, d.ink, d.shake, d.rush);
                }
                f.ui.unclip();
                leaf.long = f.y + 6. - top;
                leaf.parts = f.parts.iter().map(|p| (p.0, p.1 - top)).collect();
                // the parts, as words to press
                let on = leaf.part(view.h);
                let each = bar.w / leaf.parts.len() as f32;
                for (i, (name, _)) in leaf.parts.clone().into_iter().enumerate() {
                    let q = rect(bar.x + i as f32 * each, bar.y, each, bar.h);
                    let (over, on) = (f.ui.over(q), i == on);
                    f.ui.text(q.x + q.w * 0.5, q.y + 18., BOLD, 14., Align::Mid, tint(if on { GOLD } else if over { 0xffffff } else { PAPER }, if on || over { 1. } else { 0.65 }), name);
                    f.ui.fill(rect(q.x + 3., q.y + q.h, q.w - 6., if on { 2.5 } else { 1. }), tint(GOLD, if on { 0.95 } else { 0.25 }));
                    if f.ui.pressed(q) { leaf.go_to(i, view.h); }
                }
                let most = leaf.most(view.h);
                if most > 0. {
                    let (x, long) = (r.x + r.w - 4., view.h);
                    let k = view.h / leaf.long;
                    if f.ui.drag(736, rect(x - 7., view.y, 18., long)) {
                        leaf.want = (((f.ui.mouse.pos[1] - view.y) / long - k * 0.5) / (1. - k)).clamp(0., 1.) * most;
                        (leaf.at, leaf.asked) = (leaf.want, None);
                    }
                    f.ui.panel(rect(x, view.y, 4., long), 2., tint(GOLD, 0.15));
                    f.ui.panel(rect(x, view.y + leaf.at / most * long * (1. - k), 4., long * k), 2., tint(GOLD, 0.8));
                }
            }
            2 => {
                for (i, (name, hint, v)) in [
                    ("Master volume", "Everything at once.", &mut s.volume),
                    ("Music", "", &mut s.music),
                    ("Effects & voices", "Blows, steps, weather, and what people say.", &mut s.effects),
                    ("Interface", "Buttons and pages.", &mut s.interface),
                ].into_iter().enumerate() {
                    f.slide(710 + i as u64, name, hint, v, pct);
                }
                f.gap();
                f.head("Voices");
                f.slide(715, "Other players", "How loud you hear those who speak near you, and those in your party.", &mut s.speech, pct);
                let hold = format!("Hold {}", s.bindings.label("Ctrl"));
                f.pick("Your microphone", "Those near you and your party hear you, and the people of the world answer. Nothing is kept. The key can be changed under Controls.", &["Off", &hold, "Always open"], &mut s.voice);
                if s.voice == 2 {
                    f.slide(716, "Sensitivity", "How quietly you can speak and still be heard. Lower it if others hear your keyboard.", &mut s.sensing, pct);
                }
            }
            _ => {
                f.step = 38.;
                let speed = s.sensitivity.unwrap_or_else(|| play.as_ref().map_or(1., |p| p.s.f("sens")));
                let mut value = ((speed - 0.2) / 2.3).clamp(0., 1.);
                if f.slide(720, "Mouse sensitivity", "", &mut value, |v| pct(0.2 + v * 2.3)) {
                    let speed = 0.2 + value * 2.3;
                    s.sensitivity = Some(speed);
                    if let Some(p) = play.as_mut() { p.s.set("sens", speed as f64); }
                }
                f.flag("Invert vertical look", "", ["Off", "On"], &mut s.invert);
                if let Some(p) = play.as_mut() {
                    f.flag("Camera", "U changes between them at any time.", ["Third person", "First person"], &mut p.first);
                }
                f.y += 8.;
                let at = rect(r.x, f.y, r.w, 32.);
                if !capturing {
                    if let Some(v) = choices(f.ui, at, &["Actions", "Items & menus", "Movement"], self.key_group as usize) { self.key_group = v as u8; }
                } else {
                    label(f.ui, r.x, f.y + 22., "Press a key or mouse button  ·  Esc cancels", GOLD);
                }
                let start = self.key_group as usize * 18;
                for (j, &(_, key, action)) in ACTIONS.iter().skip(start).take(18).enumerate() {
                    let i = start + j;
                    let cw = r.w * 0.5;
                    let (x, y) = (r.x + (j % 2) as f32 * (cw + 10.), f.y + 46. + (j / 2) as f32 * 36.);
                    label(f.ui, x, y + 20., action, PAPER);
                    let active = self.rebind == Some(i);
                    let caption = if active { "...".into() } else { s.bindings.label(key) };
                    if cell(f.ui, rect(x + cw - 120., y, 110., 29.), &caption, active) && !capturing { self.rebind = Some(i); }
                }
                if !capturing && press(f.ui, rect(r.x + r.w - 312., foot, 158., 48.), "Reset keys", false) { s.bindings = Bindings::default(); }
            }
        }
        if capturing { return false; }
        let hint = f.hint;
        let back = press(ui, rect(r.x + r.w - 142., foot, 142., 48.), "Back", true)
            || input.hit.contains(&key::ESC) || input.hit.contains(&key::BACKSPACE);
        let room = r.w - if self.tab == 3 { 336. } else { 166. };
        let (w, h) = self.size;
        let k = self.r.scale;
        let says = match (hint, self.tab) {
            ("", 0 | 1) => format!("The world is drawn at {} × {} and the words at {w} × {h}.", (w as f32 * k) as u32, (h as f32 * k) as u32),
            ("", _) => "Changes count at once.".into(),
            (t, _) => t.into(),
        };
        let lines = ui.wrap(BODY, 14.5, room, &says);
        for (i, l) in lines.iter().take(2).enumerate() {
            ui.text(r.x, foot + 20. + (i as f32 - (lines.len().min(2) as f32 - 1.) * 0.5) * 19. + 9., BODY, 14.5, Align::Left, tint(PAPER, 0.85), l);
        }
        if old.show != s.show { self.win.show(shown(s.show)); }
        if old.vsync != s.vsync || old.show != s.show {
            self.sync_available = self.win.set_vsync(s.vsync);
        }
        if old.volume != s.volume { self.audio.volume(s.volume); }
        if *s != old || back { s.write(); }
        back
    }
}

/// Holds pictures back so that there are no more of them in a second than one wants.
#[derive(Default)]
pub(super) struct Pace {
    last: Option<Instant>,
}
impl Pace {
    /// When the next one is due. After a longer stop there is nothing to catch up with.
    fn due(last: Instant, now: Instant, gap: Duration) -> Instant {
        if now > last + gap * 2 { now } else { last + gap }
    }
    pub(super) fn hold(&mut self, limit: u16) {
        let now = Instant::now();
        let Some(last) = self.last.filter(|_| limit > 0) else {
            self.last = Some(now);
            return;
        };
        let due = Self::due(last, now, Duration::from_secs_f64(1. / limit as f64));
        // systems wake one a little late: the last bit is waited out awake
        if let Some(rest) = due.saturating_duration_since(now).checked_sub(Duration::from_micros(1500)) {
            std::thread::sleep(rest);
        }
        while Instant::now() < due {
            std::thread::yield_now();
        }
        self.last = Some(due);
    }
}

/// How far the world goes on from one picture to the next. The graphics card shows them more evenly than the program gets to
/// make them: while it has plenty to do, a short time and a long one come by turns, and whatever moves would jerk along with
/// them. What is held back here is given later, so that time neither gains nor loses.
#[derive(Default)]
pub(super) struct Even {
    mean: f32,
    owed: f32,
}
impl Even {
    pub(super) fn step(&mut self, dt: f32) -> f32 {
        if self.mean == 0.0 || dt > 0.05 || dt > self.mean * 4.0 {
            // the first picture, or a halt: there is nothing to make even
            *self = Even { mean: dt.clamp(0.0005, 0.05), owed: 0.0 };
            return self.mean;
        }
        self.mean += (dt - self.mean) * 0.12;
        self.owed += dt - self.mean;
        let give = (self.owed * 0.15).clamp(-self.mean * 0.3, self.mean * 0.3);
        self.owed -= give;
        self.mean + give
    }
}

/// What dynamic resolution goes by.
#[derive(Clone, Copy, PartialEq, Default)]
pub(super) struct Goal {
    /// Thirty pictures in a second for each. None is for a scale that stays.
    pub target: u8,
    pub ceiling: f32,
    pub floor: f32,
    /// The least time there is between two pictures, and whether the screen has a say in that as well.
    pub least: f32,
    pub vsync: bool,
}
/// Only change the size of the 3D buffers after sustained pressure or headroom.
/// Pausing suspends measurement, while leaving gameplay restores the requested scale.
#[derive(Default)]
pub(super) struct Resolution {
    goal: Goal,
    current: f32,
    elapsed: f32,
    frames: u32,
    fast: u32,
    /// When pictures are held back, nobody can see how much quicker they could have been. A larger size is tried now and
    /// then instead, and less often each time it was too much.
    calm: u32,
    trying: bool,
    patience: u32,
}
impl Resolution {
    pub(super) fn sample(&mut self, dt: f32, goal: Goal, running: bool) -> f32 {
        if self.goal != goal {
            *self = Self { goal, current: goal.ceiling, patience: 4, ..Self::default() };
        }
        if goal.target == 0 || !running { return self.current; }
        let want = 1. / (30. * goal.target as f32);
        let budget = want.max(goal.least);
        let held = goal.vsync || goal.least >= want * 0.88;
        self.elapsed += dt.min(3. * budget);
        self.frames += 1;
        if self.elapsed >= 0.9 && self.frames >= 18 {
            let cost = self.elapsed / (self.frames as f32 * budget);
            self.elapsed = 0.;
            self.frames = 0;
            self.fast = if cost < 0.88 { self.fast + 1 } else { 0 };
            self.calm = if held && cost < 1.04 { self.calm + 1 } else { 0 };
            if cost > 1.10 {
                let step = if cost > 1.4 { 0.15 } else { 0.075 };
                self.current = (self.current - step).max(goal.floor.min(goal.ceiling));
                if std::mem::take(&mut self.trying) { self.patience = (self.patience * 2).min(64); }
            } else if self.fast >= 2 || self.calm >= self.patience && self.current < goal.ceiling {
                self.trying = self.fast < 2;
                self.current = (self.current + 0.075).min(goal.ceiling);
                (self.fast, self.calm) = (0, 0);
            } else if self.calm >= 3 {
                self.trying = false;
            }
        }
        self.current
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migrate_default_camp_keys_once_and_keep_manual_bindings() {
        let mut s = Settings::parse("bind.5 46\nbind.33 35\n");
        assert_eq!(s.bindings, Bindings::default());
        s.bindings.assign(5, key::C);
        assert_eq!(Settings::parse(&s.text()).bindings, s.bindings);
    }
    #[test]
    fn resolution_ignores_spikes_pause_and_recovers() {
        let mut r = Resolution::default();
        let goal = Goal { target: 2, ceiling: 1.3, floor: 0.7, ..Default::default() };
        for _ in 0..60 { r.sample(1./60., goal, true); }
        assert_eq!(r.sample(0.05, goal, true), 1.3);
        for _ in 0..300 { r.sample(0.05, goal, false); }
        assert_eq!(r.current, 1.3);
        for _ in 0..300 { r.sample(0.04, goal, true); }
        assert_eq!(r.current, 0.7);
        for _ in 0..2400 { r.sample(0.01, goal, true); }
        assert_eq!(r.current, 1.3);
        assert_eq!(r.sample(0.04, Goal { target: 0, ceiling: 0.5, ..goal }, true), 0.5);
    }
    #[test]
    fn resolution_recovers_when_pictures_are_held_back_and_learns_what_is_too_much() {
        // a limit of sixty, and a target that can never be reached because of it
        let goal = Goal { target: 3, ceiling: 1., floor: 0.5, least: 1./60., vsync: false };
        let mut r = Resolution::default();
        for _ in 0..600 { r.sample(1./60., goal, true); }
        assert_eq!(r.current, 1.);
        for _ in 0..400 { r.sample(0.03, goal, true); }
        assert_eq!(r.current, 0.5);
        for _ in 0..60 * 60 { r.sample(1./60., goal, true); }
        assert_eq!(r.current, 1.);
        // a computer that can do four fifths and no more settles there, and seldom tries for more
        let mut changes = 0;
        let mut was = r.current;
        for _ in 0..60 * 300 {
            let now = r.sample(if was > 0.81 { 0.021 } else { 1./60. }, goal, true);
            changes += (now != was) as u32;
            was = now;
        }
        assert!(changes < 24 && (0.7..0.9).contains(&was), "{changes} {was}");
    }
    #[test]
    fn a_limit_holds_pictures_back_and_never_hurries_after_a_stop() {
        let (t, gap) = (Instant::now(), Duration::from_millis(20));
        assert_eq!(Pace::due(t, t + gap / 2, gap), t + gap);
        assert_eq!(Pace::due(t, t + gap * 3 / 2, gap), t + gap);
        assert_eq!(Pace::due(t, t + gap * 9, gap), t + gap * 9);
        let mut p = Pace::default();
        let start = Instant::now();
        for _ in 0..11 { p.hold(100); }
        assert!((0.099..0.4).contains(&start.elapsed().as_secs_f32()));
    }
    #[test]
    fn vsync_defaults_off_and_is_independent_of_dynamic_resolution() {
        for target in 0..=3 {
            let mut s = Settings::parse(&format!("adaptive {target}\n"));
            assert!(!s.vsync);
            for mode in [true, false] {
                s.vsync = mode;
                let saved = Settings::parse(&s.text());
                assert_eq!((saved.vsync, saved.adaptive), (mode, target));
            }
        }
    }
    #[test]
    fn every_part_of_a_long_page_can_be_reached() {
        let mut l = Scroll { long: 1400., parts: vec![("A", 0.), ("B", 300.), ("C", 900.), ("D", 1100.), ("E", 1300.)], ..Default::default() };
        let mut time = 0.;
        let mut go = |l: &mut Scroll, by: f32, high: f32| {
            time += 0.016;
            l.go(by, high, time);
        };
        for i in 0..5 {
            l.go_to(i, 500.);
            for _ in 0..200 { go(&mut l, 0., 500.); }
            // it is in sight, and it is the one that is lit
            assert_eq!((l.part(500.), l.at), (i, l.want));
            assert!(l.parts[i].1 >= l.at && l.parts[i].1 < l.at + 500.);
        }
        // by the wheel one passes them all in turn, and stops at both ends
        go(&mut l, -1e6, 500.);
        let mut seen = vec![l.part(500.)];
        for _ in 0..200 { go(&mut l, 20., 500.); if seen.last() != Some(&l.part(500.)) { seen.push(l.part(500.)); } }
        assert_eq!((seen, l.want), (vec![0, 1, 2, 3, 4], 900.));
        // with room for all of it there is nowhere to go
        go(&mut l, 50., 2000.);
        assert_eq!(l.want, 0.);
    }
    #[test]
    fn the_window_is_remembered() {
        // the first time of all it has the screen to itself
        assert_eq!((Settings::parse("").show, Settings::parse("full 0\n").show), (2, 0));
        for (show, frame) in [(0, Frame { size: (1234, 777), at: Some((-1500, 20)), max: false }), (1, Frame { size: (900, 600), at: None, max: true }), (2, Frame { size: (1600, 900), at: Some((0, 0)), max: false })] {
            let s = Settings { show, frame, ..Default::default() };
            let k = Settings::parse(&s.text());
            assert_eq!((k.show, k.frame), (show, frame));
        }
        // nonsense in the file does no harm
        let k = Settings::parse("window 5 -9 1\nwindow x\nshow 9\n");
        assert_eq!((k.frame.size, k.frame.max, k.show), ((320, 200), true, 2));
    }
    #[test]
    fn time_goes_evenly_and_none_of_it_is_lost() {
        let mut e = Even::default();
        let (mut real, mut given, mut last, mut worst) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for i in 0..4000 {
            // a short one and a long one by turns, the way a card with too much to do hands them out
            let dt = if i % 2 == 0 { 0.003 } else { 0.017 };
            let d = e.step(dt);
            (real, given) = (real + dt, given + d);
            if i > 200 {
                worst = worst.max((d - last).abs());
            }
            last = d;
        }
        assert!((real - given).abs() < 0.03, "{real} and {given}");
        assert!(worst < 0.004, "{worst}");
        // a halt is over at once, and is never made up for in leaps
        assert_eq!(e.step(2.0), 0.05);
        assert!(e.step(0.01) <= 0.05);
    }
    #[test]
    fn quality_settings_round_trip_and_accept_old_files() {
        let old = Settings::parse("volume 0\nfine 0.5\nink 0.25\nfull 1\nsens NaN\n");
        assert_eq!((old.volume, old.ink, old.show, old.sensitivity), (0., 0.25, 2, None));
        assert_eq!(old.preset(), Some(1));
        assert_eq!(old.adaptive, 0);
        for q in 0..6 {
            let picture = Picture { brightness: 0.62, contrast: 0.4, colour: 0.7, sharpness: 0.25, vignette: 0. };
            let mut s = Settings { fps: q.min(4), adaptive: q.min(4), limit: LIMITS[q as usize], floor: q.min(3), lens: 95., shake: 0.3, rush: false, picture, sensitivity: Some(1.42), invert: true, ..old };
            s.choose(q);
            assert_eq!(s.preset(), Some(q));
            assert_eq!(Settings::parse(&s.text()).preset(), Some(q));
            s.bindings.assign(0, key::B);
            s.bindings.assign(27, key::W);
            s.graphics.lod = (s.graphics.lod + 1) % 4;
            assert_eq!(s.preset(), None);
            assert_eq!(Settings::parse(&s.text()), s);
        }
        let bad = Settings::parse("lod 700\naa 3\nfine NaN\nshadows -1\n");
        assert_eq!((bad.graphics.lod, bad.graphics.aa, bad.fine, bad.graphics.shadows), (3, 3, 0.5, 0));
        let bad = Settings::parse("limit 61\nlens 400\ndensity 9\nshadow_map 40\nbrightness -3\n");
        assert_eq!((bad.limit, bad.lens, bad.graphics.density, bad.graphics.shadow_map, bad.picture.brightness), (0, 110., 4, 5, 0.));
    }
    #[test]
    fn a_file_from_before_the_choices_were_split_looks_the_same() {
        // what 0.11.5 wrote for its five presets, which have the same names now
        for (q, [aa, rest, surfaces, two]) in [[2, 2, 2, 0], [2, 3, 3, 0], [3, 3, 4, 0], [3, 3, 5, 1], [3, 3, 6, 2]].into_iter().enumerate() {
            let text = format!("fine {}\naa {aa}\nlod {rest}\nlighting {rest}\nshadows {rest}\nparticles {rest}\nwater {rest}\nsurfaces {surfaces}\nocclusion {rest}\ncontact {two}\nbloom {two}\n", FINE[q + 1]);
            assert_eq!(Settings::parse(&text).preset(), Some(q as u8 + 1));
        }
        let low = Settings::parse("lod 0\nlighting 1\nshadows 1\nparticles 0\nsurfaces 1\n").graphics;
        assert_eq!([low.people, low.trees, low.grass, low.weather, low.shafts, low.mirrors, low.shadow_map], [0, 0, 0, 0, 0, 0, 1]);
    }
    #[test]
    fn the_usual_field_of_view_is_the_one_there_always_was() {
        let mut s = Settings::default();
        assert_eq!(s.comfort().lens, 1.);
        s.lens = LENS[2];
        assert!(s.comfort().lens > 1.4);
    }
}
