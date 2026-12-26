//! Machine preferences and the pause overlay. Both the title and game use this panel.
use super::*;
use crate::input::{Bindings, ACTIONS};
use lobby::{INK, PAPER, PAPER2, RED};

const LEVELS: [&str; 5] = ["Low", "Medium", "High", "Ultra", "Extreme"];
const DETAIL: [&str; 4] = ["Low", "Medium", "High", "Ultra"];
pub(super) const FINE: [f32; 5] = [0.5, 0.75, 1., 1., 1.];
const GOLD: u32 = 0xe9be79;
const MUTED: u32 = 0x726474;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Settings {
    pub volume: f32,
    pub music: f32,
    pub effects: f32,
    pub interface: f32,
    pub fine: f32,
    pub adaptive: u8,
    pub fps: u8,
    pub vsync: bool,
    pub ink: f32,
    pub full: bool,
    pub graphics: Graphics,
    pub sensitivity: Option<f32>,
    pub invert: bool,
    pub bindings: Bindings,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 0.8, music: 0.6, effects: 1., interface: 1.,
            fine: 0.5, adaptive: 0, fps: 0, vsync: false, ink: 0.5, full: false, graphics: Graphics::default(),
            sensitivity: None, invert: false, bindings: Bindings::default(),
        }
    }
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
            let Some(v) = raw.parse::<f32>().ok().filter(|x| x.is_finite()) else { continue };
            let unit = v.clamp(0., 1.);
            let quality = v.clamp(0., 3.) as u8;
            if let Some(i) = key.strip_prefix("bind.").and_then(|n| n.parse::<usize>().ok()) {
                s.bindings.assign(i, v as u16);
                continue;
            }
            match key {
                "volume" => s.volume = unit,
                "music" => s.music = unit,
                "effects" => s.effects = unit,
                "interface" => s.interface = unit,
                "ink" => s.ink = unit,
                "fine" => s.fine = unit,
                "vsync" => s.vsync = unit > 0.5,
                "fps" => s.fps = v.clamp(0., 4.) as u8,
                "adaptive" => s.adaptive = quality,
                "full" => s.full = unit > 0.5,
                "invert" => s.invert = unit > 0.5,
                "sens" => s.sensitivity = Some(v.clamp(0.2, 2.5)),
                "aa" => s.graphics.aa = quality,
                "lod" => s.graphics.lod = quality,
                "lighting" => s.graphics.lighting = quality,
                "shadows" => s.graphics.shadows = quality,
                "particles" => s.graphics.particles = quality,
                "water" => s.graphics.water = quality,
                "surfaces" => s.graphics.surfaces = v.clamp(0., 6.) as u8,
                "contact" => s.graphics.contact = quality.min(2),
                "bloom" => s.graphics.bloom = quality.min(2),
                "occlusion" => s.graphics.occlusion = quality,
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
    fn text(&self) -> String {
        let g = self.graphics;
        let mut out = format!(concat!(
            "volume {}\nmusic {}\neffects {}\ninterface {}\nfine {}\nadaptive {}\nfps {}\nvsync {}\nink {}\nfull {}\ninvert {}\n",
            "aa {}\nlod {}\nlighting {}\nshadows {}\nparticles {}\nwater {}\nsurfaces {}\nocclusion {}\ncontact {}\nbloom {}\n"),
            self.volume, self.music, self.effects, self.interface, self.fine, self.adaptive, self.fps, self.vsync as u8, self.ink, self.full as u8, self.invert as u8,
            g.aa, g.lod, g.lighting, g.shadows, g.particles, g.water, g.surfaces, g.occlusion, g.contact, g.bloom);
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
        (0u8..5).find(|&q| self.graphics == Graphics::preset(q) && self.fine == FINE[q as usize])
    }
}

pub(super) fn label(ui: &mut Ui, x: f32, y: f32, t: &str, col: u32) {
    ui.text(x, y, BOLD, 15., Align::Left, tint(col, 1.), t);
}
pub(super) fn button(ui: &mut Ui, r: Rect, name: &str, selected: bool, primary: bool) -> bool {
    let over = ui.over(r);
    let bg = if primary { if over { 0x852838 } else { RED } } else if selected { INK } else if over { 0xf9dca4 } else { PAPER2 };
    let fg = if selected || primary { PAPER } else { INK };
    ui.plate(r, 5. / r.w, tint(bg, 1.));
    let size = if r.h > 48. { 19. } else { 15. };
    ui.text(r.x + r.w * 0.5, r.y + r.h * 0.5 + size * 0.36, BOLD, size, Align::Mid, tint(fg, 1.), name);
    ui.pressed(r)
}
fn choices(ui: &mut Ui, r: Rect, options: &[&str], current: u8) -> Option<u8> {
    let step = (r.w + 5.) / options.len() as f32;
    let mut pick = None;
    for (i, name) in options.iter().enumerate() {
        let at = rect(r.x + i as f32 * step, r.y, step - 5., r.h);
        if button(ui, at, name, current == i as u8, false) { pick = Some(i as u8); }
    }
    pick
}
fn adjust(ui: &mut Ui, r: Rect, id: u64, title: &str, v: &mut f32, value: &str) -> bool {
    label(ui, r.x, r.y + 23., title, INK);
    ui.text(r.x + r.w, r.y + 23., BOLD, 14., Align::Right, tint(MUTED, 1.), value);
    ui.slider(id, rect(r.x + 201., r.y + 8., r.w - 278., 20.), v, tint(RED, 1.), tint(0xcbbd9f, 1.))
}
pub(super) fn panel(ui: &mut Ui, w: f32, h: f32, title: &str) -> Rect {
    ui.fill(rect(0., 0., ui.w, ui.h), tint(0x161426, 0.56));
    let r = rect((ui.w - w) * 0.5, (ui.h - h) * 0.5, w, h);
    sheet(ui, r, title);
    cover::crest(ui, rect(r.x + w - 86., r.y + 7., 62., 62.));
    r.inset(30.)
}
fn sheet(ui: &mut Ui, r: Rect, title: &str) {
    card(ui, r);
    ui.fill(rect(r.x + 2., r.y + 2., r.w - 4., 73.), tint(INK, 1.));
    ui.fill(rect(r.x + 3., r.y + 75., r.w - 6., 3.), tint(GOLD, 1.));
    ui.text(r.x + 30., r.y + 50., HEAD_F, 30., Align::Left, tint(PAPER, 1.), title);
}
fn pct(v: f32) -> String { format!("{:.0} %", v * 100.) }

impl App {
    pub(super) fn save_game(p: &mut Play) -> bool {
        if p.retired || p.fallen > 0. || !p.men[0].alive { return false; }
        p.store();
        p.s.say("at", p.zone_name);
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        p.s.set("played", now as f64);
        p.s.write()
    }

    pub(super) fn pause(&mut self, p: &mut Play, input: &Input, fresh: bool) {
        if p.open == Page::Settings {
            if self.preferences(input, Some(p)) { p.back(); }
            return;
        }
        let cancel = !fresh && (input.hit.contains(&key::ESC) || input.hit.contains(&key::BACKSPACE));
        let ui = &mut self.ui;
        if p.open == Page::Exit {
            let r = panel(ui, 490., 310., "Exit game?");
            label(ui, r.x, r.y + 86., "Leave the server and close Eldoria?", INK);
            label(ui, r.x, r.y + 116., self.save_note, RED);
            if button(ui, rect(r.x, r.y + 140., r.w, 48.), "Exit", false, true) {
                if Self::save_game(p) { self.quit = true; } else { self.save_note = "Unable to exit safely. Try again."; }
            }
            if cancel || button(ui, rect(r.x, r.y + 200., r.w, 44.), "Cancel", true, false) { p.back(); }
            return;
        }
        let r = panel(ui, 438., 486., "Menu");
        ui.text(r.x, r.y + 87., HEAD_F, 20., Align::Left, tint(INK, 1.), &p.s.name);
        ui.text(r.x + r.w, r.y + 85., BOLD, 14., Align::Right, tint(MUTED, 1.), &format!("Level {}", p.s.level()));
        let row = |i: f32| rect(r.x, r.y + 111. + i * 64., r.w, 54.);
        if cancel || button(ui, row(0.), "Return", false, true) { p.close(); }
        if button(ui, row(1.), "Settings", false, false) { p.go(Page::Settings); }
        if button(ui, row(2.), "Exit", true, false) {
            self.save_note = "";
            p.go(Page::Exit);
        }
        let half = (r.w - 8.) * 0.5;
        if button(ui, rect(r.x, r.y + 318., half, 40.), "Change hero", false, false) {
            if Self::save_game(p) { p.quit = true; } else { self.save_note = "Unable to switch heroes right now"; }
        }
        if button(ui, rect(r.x + half + 8., r.y + 318., half, 40.), "Retire hero", false, false) { p.go(Page::Retire); }
        let note = if self.save_note.is_empty() { "The world goes on while you are here" } else { self.save_note };
        ui.text(r.x + r.w * 0.5, r.y + 402., BOLD, 15., Align::Mid, tint(MUTED, 1.), note);
    }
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
        let width = (ui.w - 36.).clamp(636., 818.);
        let r = panel(ui, width, [814., 470., 680.][self.tab as usize], "Settings");
        let spacing = if self.tab == 0 { 33.5 } else { 44. };
        let row = |i: f32| rect(r.x, r.y + 130. + i * spacing, r.w, 31.);
        let pick = |i: f32| rect(r.x + 201., row(i).y, r.w - 201., 31.);
        let tabs = rect(r.x, r.y + 66., r.w, 42.);
        if !capturing { if let Some(tab) = choices(ui, tabs, &["Graphics", "Audio", "Controls"], self.tab) {
            self.tab = tab;
            return false;
        }
        }
        let old = self.set;
        let s = &mut self.set;
        match self.tab {
            0 => {
                let active = s.preset();
                label(ui, r.x, row(0.).y + 23., if active.is_some() { "Graphics preset" } else { "Preset · Custom" }, RED);
                if let Some(level) = choices(ui, pick(0.), &LEVELS, active.unwrap_or(u8::MAX)) {
                    s.graphics = Graphics::preset(level);
                    s.fine = FINE[level as usize];
                }
                let g = &mut s.graphics;
                let rows: [(&str, &mut u8, &[&str]); 10] = [
                    ("Anti-aliasing", &mut g.aa, &["Off", "FXAA", "Crisp FXAA", "Ultra AA"]),
                    ("Level of detail (LOD)", &mut g.lod, &DETAIL),
                    ("Lighting", &mut g.lighting, &["Basic", "Cel", "Soft", "Rich"]),
                    ("Shadows", &mut g.shadows, &["Off", "Hard", "Soft", "Ultra"]),
                    ("Ambient occlusion", &mut g.occlusion, &["Off", "Low", "High", "Ultra"]),
                    ("Particles", &mut g.particles, &DETAIL),
                    ("Water", &mut g.water, &DETAIL),
                    ("Surface detail", &mut g.surfaces, &["Basic", "Low", "Med", "High", "Ultra", "Ultra+", "Max"]),
                    ("Contact rays (screen)", &mut g.contact, &["Off", "8 steps", "16 steps"]),
                    ("Bloom", &mut g.bloom, &["Off", "Soft", "Wide"]),
                ];
                for (i, (name, value, names)) in rows.into_iter().enumerate() {
                    let i = i as f32 + 1.;
                    label(ui, r.x, row(i).y + 23., name, INK);
                    if let Some(v) = choices(ui, pick(i), names, *value) { *value = v; }
                }
                let value = pct(scale(s.fine));
                if adjust(ui, row(11.), 702, "Render scale", &mut s.fine, &value) {
                    s.fine = (s.fine * 40.).round() / 40.;
                    if (s.fine - 0.5).abs() < 0.03 { s.fine = 0.5; }
                }
                let value = pct(s.ink * 2.);
                adjust(ui, row(12.), 703, "Ink outlines", &mut s.ink, &value);
                label(ui, r.x, row(13.).y + 23., "Display", INK);
                if let Some(mode) = choices(ui, pick(13.), &["Windowed", "Fullscreen"], s.full as u8) {
                    s.full = mode != 0;
                }
                label(ui, r.x, row(14.).y + 23., "Dynamic resolution", INK);
                if let Some(target) = choices(ui, pick(14.), &["Off", "30 FPS", "60 FPS", "90 FPS"], s.adaptive) {
                    s.adaptive = target;
                }
                label(ui, r.x, row(15.).y + 23., "FPS counter", INK);
                if let Some(corner) = choices(ui, pick(15.), &["Off", "Top L", "Top R", "Bottom L", "Bottom R"], s.fps) {
                    s.fps = corner;
                }
                label(ui, r.x, row(16.).y + 23., "VSync", INK);
                if self.sync_available {
                    if let Some(mode) = choices(ui, pick(16.), &["Off (uncapped)", "On"], s.vsync as u8) {
                        s.vsync = mode == 1;
                    }
                } else {
                    label(ui, pick(16.).x, row(16.).y + 23., "Controlled by graphics driver", MUTED);
                }
            }
            1 => {
                for (i, (name, v)) in [("Master volume", &mut s.volume), ("Music", &mut s.music), ("Effects & voices", &mut s.effects), ("Interface", &mut s.interface)].into_iter().enumerate() {
                    let value = pct(*v);
                    adjust(ui, row(i as f32 * 1.15), 710 + i as u64, name, v, &value);
                }
            }
            _ => {
                let speed = s.sensitivity.unwrap_or_else(|| play.as_ref().map_or(1., |p| p.s.f("sens")));
                let mut value = ((speed - 0.2) / 2.3).clamp(0., 1.);
                if adjust(ui, row(0.), 720, "Mouse sensitivity", &mut value, &pct(speed)) {
                    let speed = 0.2 + value * 2.3;
                    s.sensitivity = Some(speed);
                    if let Some(p) = play.as_mut() { p.s.set("sens", speed as f64); }
                }
                label(ui, r.x, row(1.).y + 23., "Invert vertical look", INK);
                if let Some(v) = choices(ui, pick(1.), &["Off", "On"], s.invert as u8) { s.invert = v != 0; }
                if let Some(p) = play.as_mut() {
                    label(ui, r.x, row(2.).y + 23., "Camera", INK);
                    if let Some(v) = choices(ui, pick(2.), &["Third person", "First person"], p.first as u8) { p.first = v != 0; }
                }
                if !capturing {
                    if let Some(v)=choices(ui,row(3.),&["Actions","Items & menus","Movement & knife"],self.key_group) { self.key_group=v; }
                } else { label(ui,r.x,row(3.).y+23.,"Press a key or mouse button · Esc cancels",RED); }
                let start=self.key_group as usize*18;
                for (j,&(_,key,action)) in ACTIONS.iter().skip(start).take(18).enumerate() {
                    let i=start+j;
                    let cw=r.w*0.5;
                    let x=r.x+(j%2) as f32*cw;
                    let y=row(4.).y - 4. + (j/2) as f32*29.5;
                    label(ui,x,y+20.,action,INK);
                    let active=self.rebind==Some(i);
                    let caption=if active { "...".into() } else { s.bindings.label(key) };
                    if button(ui,rect(x+cw-103.,y,94.,27.),&caption,active,false) && !capturing { self.rebind=Some(i); }
                }
                if !capturing && button(ui,rect(r.x+r.w-305.,r.y+r.h-44.,150.,44.),"Reset keys",false,false) {s.bindings=Bindings::default();}
            }
        }
        if capturing { return false; }
        let back = button(ui, rect(r.x + r.w - 142., r.y + r.h - 44., 142., 44.), "Back", false, true)
            || input.hit.contains(&key::ESC) || input.hit.contains(&key::BACKSPACE);
        if self.tab == 0 {
            let (w, h) = self.size;
            let k = self.r.scale;
            label(ui, r.x, r.y + r.h - 16., &format!("3D   {} × {}   /   UI   {w} × {h}", (w as f32 * k) as u32, (h as f32 * k) as u32), MUTED);
        } else {
            label(ui, r.x, r.y + r.h - 16., "Changes apply immediately", MUTED);
        }
        if old.full != s.full { self.win.fullscreen(); }
        if old.vsync != s.vsync || old.full != s.full {
            self.sync_available = self.win.set_vsync(s.vsync);
        }
        if old.volume != s.volume { self.audio.volume(s.volume); }
        if *s != old || back { s.write(); }
        back
    }
}

/// Only change the size of the 3D buffers after sustained pressure or headroom.
/// Pausing suspends measurement, while leaving gameplay restores the requested scale.
#[derive(Default)]
pub(super) struct Resolution {
    target: u8,
    ceiling: f32,
    current: f32,
    elapsed: f32,
    frames: u32,
    fast: u32,
}
impl Resolution {
    pub(super) fn sample(&mut self, dt: f32, target: u8, ceiling: f32, running: bool) -> f32 {
        if self.target != target || self.ceiling != ceiling {
            *self = Self { target, ceiling, current: ceiling, ..Self::default() };
        }
        if target == 0 || !running { return self.current; }
        let budget = 1. / (30. * target as f32);
        self.elapsed += dt.min(3. * budget);
        self.frames += 1;
        if self.elapsed >= 0.9 && self.frames >= 18 {
            let cost = self.elapsed / (self.frames as f32 * budget);
            self.elapsed = 0.;
            self.frames = 0;
            self.fast = if cost < 0.88 { self.fast + 1 } else { 0 };
            if cost > 1.10 {
                let step = if cost > 1.4 { 0.15 } else { 0.075 };
                self.current = (self.current - step).max(0.7_f32.min(ceiling));
            } else if self.fast >= 2 {
                self.current = (self.current + 0.075).min(ceiling);
                self.fast = 0;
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
        for _ in 0..60 { r.sample(1./60., 2, 1.3, true); }
        assert_eq!(r.sample(0.05, 2, 1.3, true), 1.3);
        for _ in 0..300 { r.sample(0.05, 2, 1.3, false); }
        assert_eq!(r.current, 1.3);
        for _ in 0..300 { r.sample(0.04, 2, 1.3, true); }
        assert_eq!(r.current, 0.7);
        for _ in 0..2400 { r.sample(0.01, 2, 1.3, true); }
        assert_eq!(r.current, 1.3);
        assert_eq!(r.sample(0.04, 0, 0.5, true), 0.5);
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
    fn quality_settings_round_trip_and_accept_old_files() {
        let old = Settings::parse("volume 0\nfine 0.5\nink 0.25\nfull 1\nsens NaN\n");
        assert_eq!((old.volume, old.ink, old.full, old.sensitivity), (0., 0.25, true, None));
        assert_eq!(old.preset(), Some(0));
        assert_eq!(old.adaptive, 0);
        for q in 0..5 {
            let mut s = Settings { fps: q, adaptive: q.min(3), graphics: Graphics::preset(q), fine: FINE[q as usize], sensitivity: Some(1.42), invert: true, ..old };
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
    }
}
