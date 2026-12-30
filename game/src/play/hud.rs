//! Everything that lies on top of the world while one plays: life, names over heads, keys and what just happened.

use super::craft::buff_name;
use super::folk::Role;
use super::foes::Sort;
use super::kinds::*;
use super::sheet::goods;
use super::shop::thousands;
use super::wilds::Bite;
use super::*;
use crate::ui::*;
use ink::ui::*;
use ink::*;

const INKED: u32 = 0x241d2e;
const PAPER: u32 = 0xefe6d2;
const RED: u32 = 0xa93a3f;
const GOLD: u32 = 0xd9a441;
const GREEN: u32 = 0x7fa356;

/// What was pressed with the pointer while it was free.
pub enum Push {
    Nothing,
    Go(Page),
    Quick(usize),
    Camp,
    Brolly,
    Lock,
}
/// Values that glide after the true ones.
#[derive(Default)]
pub struct Hud {
    /// What the map in the corner is cut out of.
    pub sheet: Option<super::atlas::Sheet>,
    lag: HashMap<&'static str, f32>,
    shown: HashMap<&'static str, f32>,
    boss: String,
    toast: String,
    said: (String, String),
    banner: (String, String, u32),
}
struct Lens {
    m: Mat4,
    w: f32,
    h: f32,
}
impl Lens {
    fn at(&self, p: Vec3) -> Option<[f32; 2]> {
        let (x, y, z) = self.m.project(p);
        (z > 0.1 && x.abs() < 1.05 && y.abs() < 1.05).then_some([(x + 1.0) * 0.5 * self.w, (1.0 - y) * 0.5 * self.h])
    }
}
/// A bar with the value it has just lost behind it.
/// How far down the box about the hero reaches.
const ME: f32 = 174.0;
fn bar(ui: &mut Ui, r: Rect, k: f32, c: u32, lag: Option<f32>, back: u32) {
    ui.fill(r, tint(back, 1.0));
    if let Some(l) = lag {
        ui.fill(rect(r.x, r.y, r.w * l.clamp(0.0, 1.0), r.h), tint(0xf3dfa8, 1.0));
    }
    ui.fill(rect(r.x, r.y, r.w * k.clamp(0.0, 1.0), r.h), tint(c, 1.0));
}
/// The key to press, on its little plate. Gives how wide it became.
fn cap(ui: &mut Ui, x: f32, y: f32, size: f32, t: &str, dark: bool) -> f32 {
    let w = ui.width(BOLD, size, t) + size * 1.1;
    let h = size * 1.55;
    let (a, b, c) = if dark { (0x000000, INKED, PAPER) } else { (0xa99b7e, PAPER, INKED) };
    ui.panel(rect(x, y + 2.0, w, h), 3.0, tint(a, 1.0));
    ui.panel(rect(x, y, w, h), 3.0, tint(b, 1.0));
    ui.text(x + w * 0.5, y + h * 0.5 + size * 0.36, BOLD, size, Align::Mid, tint(c, 1.0), t);
    w
}
/// A slanted box for a skill or a potion.
fn slot(ui: &mut Ui, r: Rect, back: Col, edge: u32) {
    ui.plate(r, 0.08, tint(edge, 1.0));
    ui.plate(r.inset(2.0), 0.08, back);
}

impl Hud {
    fn glide(&mut self, k: &'static str, to: f32, speed: f32, dt: f32) -> f32 {
        let v = self.lag.entry(k).or_insert(to);
        *v = if *v < to { to } else { damp(*v, to, speed, dt) };
        *v
    }
    /// How clearly something is seen, coming and going softly.
    fn see(&mut self, k: &'static str, on: bool, speed: f32, dt: f32) -> f32 {
        let v = self.shown.entry(k).or_insert(0.0);
        *v = (*v + if on { dt } else { -dt } * speed).clamp(0.0, 1.0);
        *v
    }
    pub fn draw(&mut self, ui: &mut Ui, p: &Play, dt: f32, free: bool) -> Push {
        let mut push = Push::Nothing;
        let open = p.eyelids();
        if open < 1.0 {
            // out cold: no names, no bars and no map, only the dark and what light comes in
            self.lids(ui, open);
            if let Some((t, at)) = p.lost {
                ui.fade = ((at - 1.1) / 0.6).clamp(0.0, 1.0).min(((3.1 - at) / 0.5).clamp(0.0, 1.0));
                ui.shine(ui.w * 0.5, ui.h * 0.5 + 18.0, HEAD_F, 46.0, Align::Mid, tint(0xf3dfa8, 1.0), tint(0x1a0f18, 1.0), t);
                ui.fade = 1.0;
            }
            return push;
        }
        let cam = &p.view.cam;
        let wide = if p.split { ui.w * 0.5 } else { ui.w };
        let lens = Lens { m: Mat4::perspective(cam.fov, wide / ui.h, 0.1, 1200.0) * Mat4::look(cam.eye, cam.to), w: wide, h: ui.h };
        let hero = &p.men[0];
        let goal = p.pointer();
        self.names(ui, p, &lens, goal);
        if p.split {
            ui.fill(rect(wide - 2.0, 0.0, 4.0, ui.h), tint(INKED, 1.0));
        }
        self.me(ui, p, dt);
        self.quest(ui, p, goal, dt);
        self.corner(ui, p, free, &mut push);
        self.below(ui, p, free, &mut push);
        self.foe(ui, p, dt);
        self.middle(ui, p, dt);
        if !free && hero.alive {
            self.reticle(ui, p);
        }
        if free && p.open == Page::None {
            let r = rect(ui.w * 0.5 - 85.0, ui.h * 0.7 - 49.0, 170.0, 49.0);
            ui.fill(rect(r.x + 4.0, r.y + 4.0, r.w, r.h), tint(INKED, 1.0));
            ui.fill(r, tint(RED, 1.0));
            ui.label(r.x + r.w * 0.5, r.y + 31.0, HEAD_F, 17.0, Align::Mid, tint(PAPER, 1.0), "Click to play");
            if ui.mouse.clicked && matches!(push, Push::Nothing) {
                push = Push::Lock;
            }
        }
        push
    }

    // ---------- the hero ----------
    fn me(&mut self, ui: &mut Ui, p: &Play, dt: f32) {
        let h = &p.men[0];
        let s = &p.s;
        let r = rect(90.0, 20.0, 286.0, ME - 20.0);
        ui.shape(&[[r.x, r.y], [r.x + r.w, r.y], [r.x + r.w * 0.96, r.y + r.h], [r.x, r.y + r.h]], tint(INKED, 1.0), tint(INKED, 1.0));
        // the face, a little askew
        let (c, a) = ([22.0 + 39.0, r.y + 54.0], -3.0f32.to_radians());
        let quad = |d: f32| [[-d, -d], [d, -d], [d, d], [-d, d]].map(|q: [f32; 2]| [c[0] + q[0] * a.cos() - q[1] * a.sin(), c[1] + q[0] * a.sin() + q[1] * a.cos()]);
        ui.shape(&quad(42.0), tint(PAPER, 1.0), tint(PAPER, 1.0));
        ui.shape(&quad(39.0), tint(INKED, 1.0), tint(INKED, 1.0));
        ui.shape(&quad(36.0), tint(0x6d8fb0, 1.0), tint(0x6d8fb0, 1.0));
        ui.slanted_picture(quad(36.0), "face", [0.0, 1.0, 1.0, 0.0], [1.0; 4]);
        let (x, w) = (r.x + 24.0, r.w - 42.0);
        let paper = tint(PAPER, 1.0);
        let rank = if s.on("adventurer") { format!("Rank {}", p.rank()) } else if s.on("merchant") { "Merchant".into() } else { "No guild".into() };
        let rw = ui.width(HEAD_F, 14.0, &rank);
        let mut name = format!("{} · {}", s.name, h.cls.name);
        let mut size = 16.0;
        while size > 12.5 && ui.width(HEAD_F, size, &name) > w - rw - 8.0 {
            size -= 0.5;
        }
        while ui.width(HEAD_F, size, &name) > w - rw - 8.0 && name.chars().count() > 4 {
            name.pop();
        }
        ui.label(x, 46.0, HEAD_F, size, Align::Left, paper, &name);
        ui.label(x + w, 46.0, HEAD_F, 14.0, Align::Right, tint(GOLD, 1.0), &rank);
        // four bars, each with its own mark, its name, and how much there is of it
        let l = s.level();
        let (from, to) = (Save::xp_for(l), Save::xp_for(l + 1));
        let xp = s.get("exp") - from;
        let tired = h.energy < 24.0;
        let k = h.life / h.max;
        let lag = self.glide("life", k, 3.0, dt);
        let mut y = 57.0;
        for (icon, c, name, k, told, high) in [
            ("hp", 0xe5484f, "HP", k, format!("{} / {}", h.life.ceil(), h.max.round()), 15.0),
            ("spirit", h.cls.res_colour, h.cls.res, h.res / h.pool, format!("{} / {}", h.res.floor(), h.pool.round()), 12.0),
            ("energy", if tired { 0xf06744 } else { 0xffb543 }, "Energy", h.energy / h.stamina, format!("{} / {}", h.energy.floor(), h.stamina.round()), 12.0),
            ("xp", 0xb48cf2, "XP", (xp / (to - from)) as f32, format!("{} / {}", thousands(xp), thousands(to - from)), 12.0),
        ] {
            let r = rect(x + 74.0, y, w - 74.0, high);
            ui.art(rect(x - 2.0, y + high * 0.5 - 9.0, 18.0, 18.0), 38.0, &icons::art(icon, false).replace("{c}", &format!("#{c:06x}")), 1.0);
            let size = 12.0 * (50.0 / ui.width(BOLD, 12.0, name)).min(1.0);
            ui.label(x + 20.0, y + high * 0.5 + 4.3, BOLD, size, Align::Left, paper, name);
            bar(ui, r, k, c, (icon == "hp").then_some(lag), 0x4a3f55);
            if icon == "hp" && h.shield > 0.0 {
                ui.fill(rect(r.x, r.y, r.w * (h.shield / h.max).min(1.0), r.h), tint(0x9cc4df, 0.8));
            }
            ui.label(r.x + r.w - 5.0, y + high * 0.5 + 4.0, BOLD, 11.0, Align::Right, paper, &told);
            y += high + 5.0;
        }
        let dim = tint(0xd9cdb8, 1.0);
        ui.label(x, y + 11.0, BOLD, 13.0, Align::Left, paper, &format!("Level {l}"));
        let gold = thousands(s.get("gold"));
        let gw = ui.label(x + w, y + 11.0, BOLD, 13.0, Align::Right, tint(GOLD, 1.0), &gold);
        ui.art(rect(x + w - gw - 21.0, y - 2.0, 17.0, 17.0), 38.0, icons::art("coin", false), 1.0);
        let y = y + 18.0;
        // what the body asks for: something to eat, something to drink, and not to freeze
        let each = (w - 16.0) / 3.0;
        for (i, (k, c, icon, name, want)) in [
            ("food", 0xe0a050, "meat", "Food", "Hungry!"),
            ("water", 0x6fb8e8, "drop", "Water", "Thirsty!"),
            ("warmth", 0xf07a48, "fire", "Warmth", "Cold!"),
        ].into_iter().enumerate() {
            let x = x + i as f32 * (each + 8.0);
            let v = s.f(k);
            let low = v < 25.0;
            let beat = if low { 0.55 + 0.45 * (p.time * 4.5).sin() } else { 1.0 };
            let hue = tint(if low { 0xff6a5a } else { c }, beat);
            ui.icon(rect(x - 1.0, y, 22.0, 22.0), icons::line(icon), 2.8, hue);
            ui.label(x + 23.0, y + 10.5, BODY, 11.5, Align::Left, if low { hue } else { dim }, if low { want } else { name });
            bar(ui, rect(x + 23.0, y + 15.0, each - 23.0, 6.0), v / 100.0, if low { 0xe2493c } else { c }, None, 0x4a3f55);
        }
        // what works in the body just now, above the quick keys
        let mut l: Vec<(String, bool)> = h.buffs.iter().filter(|b| !buff_name(b.0).is_empty()).map(|(k, t)| (format!("{} {}", buff_name(k), t.ceil()), false)).collect();
        l.sort();
        for (on, t) in [(h.sick > 0.0, "Queasy"), (h.burn > 0.0, "Burning"), (h.slow > 0.0, "Chilled")] {
            if on {
                l.push((t.into(), true));
            }
        }
        let (mut x, mut y) = (26.0, ui.h - 112.0 - 21.0);
        for (t, bad) in l {
            let w = ui.width(BODY, 12.0, &t) + 19.0;
            if x + w > 26.0 + 330.0 {
                (x, y) = (26.0, y - 27.0);
            }
            ui.fill(rect(x, y, w, 21.0), tint(INKED, 1.0));
            ui.fill(rect(x, y, 3.0, 21.0), tint(if bad { RED } else { GOLD }, 1.0));
            ui.label(x + 11.0, y + 14.8, BODY, 12.0, Align::Left, tint(PAPER, 1.0), &t);
            x += w + 6.0;
        }
    }
    fn quest(&mut self, ui: &mut Ui, p: &Play, goal: Option<Vec3>, _dt: f32) {
        let mut y = ME + 14.0;
        if let Some((a, mut b)) = p.tracker() {
        if let Some(g) = goal {
            b += &format!(" · {} m", (g - p.men[0].pos).flat().round());
        }
        let lines = ui.wrap(BODY, 13.5, 258.0, &b);
        let h = 16.0 + 23.2 + lines.len() as f32 * 19.6;
        ui.sideways(rect(26.0, ME + 14.0, 286.0, h), tint(INKED, 0.85), tint(INKED, 0.0));
        ui.fill(rect(22.0, ME + 14.0, 4.0, h), tint(RED, 1.0));
        ui.label(40.0, ME + 39.5, HEAD_F, 16.0, Align::Left, tint(PAPER, 1.0), &a);
        for (i, l) in lines.iter().enumerate() {
            ui.label(40.0, ME + 59.5 + i as f32 * 19.6, BODY, 13.5, Align::Left, tint(PAPER, 1.0), l);
        }
            y += h + 6.0;
        }
        // the other notes one has taken
        for (title, n, done) in p.pocket() {
            ui.sideways(rect(26.0, y, 286.0, 22.0), tint(INKED, 0.72), tint(INKED, 0.0));
            ui.fill(rect(22.0, y, 4.0, 22.0), tint(if done { GREEN } else { 0x8a7f96 }, 1.0));
            let w = ui.width(BODY, 12.5, &n);
            let mut t = title;
            while ui.width(BODY, 12.5, &t) > 226.0 - w && t.chars().count() > 4 {
                t.pop();
            }
            ui.label(40.0, y + 15.5, BODY, 12.5, Align::Left, tint(PAPER, 0.92), &t);
            ui.label(40.0 + 236.0, y + 15.5, BODY, 12.5, Align::Right, tint(if done { 0xa8d86a } else { GOLD }, 1.0), &n);
            y += 25.0;
        }
        // those who came along
        y += 10.0;
        for f in p.men.iter().filter(|f| f.id > 0 && f.rogue == Who::None && f.helper.is_none() && f.peer.is_none() && !f.in_bout && (f.rival.is_none() || f.follow > p.time)) {
            ui.label(22.0, y + 11.0, BODY, 13.0, Align::Left, tint(PAPER, 1.0), &f.name);
            bar(ui, rect(22.0, y + 17.0, 170.0, 5.0), f.life / f.max, GREEN, None, 0x4a3f55);
            y += 30.0;
        }
        for (name, level, life, max) in p.net.iter().flat_map(|n| n.fellows()) {
            // red when somebody ought to come and help
            let low = life < max * 0.3;
            ui.fill(rect(22.0, y - 6.0, 190.0, 38.0), tint(INKED, 0.82));
            ui.fill(rect(22.0, y - 6.0, 3.0, 38.0), tint(if low { RED } else { GOLD }, 1.0));
            ui.label(31.0, y + 10.0, BODY, 13.0, Align::Left, tint(GOLD, 1.0), &format!("{name} · {level}"));
            ui.label(204.0, y + 10.0, BODY, 12.0, Align::Right, tint(if low { 0xff9b7d } else { PAPER }, 1.0), &if life <= 0.0 { "Fallen".into() } else { format!("{} / {}", life.ceil(), max.round()) });
            bar(ui, rect(31.0, y + 17.0, 173.0, 8.0), life / max, if low { RED } else { GREEN }, None, 0x4a3f55);
            y += 42.0;
        }
    }

    // ---------- corners ----------
    fn corner(&mut self, ui: &mut Ui, p: &Play, free: bool, push: &mut Push) {
        let cx = ui.w - 22.0 - 78.0;
        p.dial(ui, cx, 98.0, self.sheet);
        if free && ui.pressed(rect(cx - 78.0, 20.0, 156.0, 156.0)) {
            *push = Push::Go(Page::Map);
        }
        for (i, (t, page)) in [("☰", Page::Menu), ("B", Page::Bag), ("I", Page::Stats)].into_iter().enumerate() {
            let r = rect(ui.w - 190.0 - 40.0, 20.0 + i as f32 * 42.0, 40.0, 36.0);
            let over = free && ui.over(r);
            ui.fill(r, tint(if over { RED } else { INKED }, 1.0));
            if i == 0 {
                for k in 0..3 {
                    ui.fill(rect(r.x + 13.0, r.y + 12.0 + k as f32 * 5.0, 14.0, 2.0), tint(PAPER, 1.0));
                }
            } else {
                ui.label(r.x + 20.0, r.y + 23.5, HEAD_F, 15.0, Align::Mid, tint(PAPER, 1.0), t);
            }
            if free && ui.pressed(r) {
                *push = Push::Go(page);
            }
        }
        let hh = (p.s.f("clock") * 24.0 + 7.0) % 24.0;
        let t = format!("{:02}:{:02} · {} · {}", hh.floor(), (hh.fract() * 6.0).floor() * 10.0, p.sky.name(), p.deep.as_ref().map_or(p.zone_name, |d| d.def().name));
        for (i, l) in ui.wrap(BODY, 12.5, 156.0, &t).iter().enumerate() {
            ui.label(cx, 197.0 + i as f32 * 18.0, BODY, 12.5, Align::Mid, tint(PAPER, 1.0), l);
        }
        // what was just picked up
        let mut y = ui.h - 196.0;
        for (t, left) in p.gains.iter().rev() {
            let k = 3.0 - left;
            let see = if k < 0.24 { k / 0.24 } else { (left / 0.6).min(1.0) };
            let slide = (1.0 - (k / 0.24).min(1.0)) * 20.0;
            let w = ui.width(BODY, 14.0, t) + 27.0;
            y -= 26.0;
            let r = rect(ui.w - 24.0 - w + slide, y, w, 26.0);
            ui.fade = see;
            ui.fill(r, tint(INKED, 0.85));
            ui.fill(rect(r.x + w - 3.0, y, 3.0, 26.0), tint(GOLD, 1.0));
            ui.label(r.x + 12.0, y + 18.0, BODY, 14.0, Align::Left, tint(PAPER, 1.0), t);
            ui.fade = 1.0;
            y -= 4.0;
        }
        // a friend at the same keyboard
        if let Some(b) = p.buddy.and_then(|id| p.men.iter().find(|m| m.id == id)) {
            let r = rect(ui.w - 202.0, ui.h - 196.0 - 58.0, 180.0, 58.0);
            ui.fill(r, tint(INKED, 1.0));
            ui.label(r.x + 12.0, r.y + 20.0, HEAD_F, 14.0, Align::Left, tint(PAPER, 1.0), &b.name);
            bar(ui, rect(r.x + 12.0, r.y + 29.0, 156.0, 9.0), b.life / b.max, GREEN, None, 0x4a3f55);
            bar(ui, rect(r.x + 12.0, r.y + 43.0, 156.0, 5.0), b.res / b.pool, GOLD, None, 0x4a3f55);
        }
    }

    // ---------- potions, keys and skills ----------
    fn below(&mut self, ui: &mut Ui, p: &Play, free: bool, push: &mut Push) {
        let paper = tint(PAPER, 1.0);
        let mut x = 24.0;
        let y = ui.h - 50.0 - 50.0;
        for i in 0..9 {
            let id = p.s.belt(i);
            let n = p.s.amount(id);
            let r = rect(x, y, 50.0, 50.0);
            slot(ui, r, tint(INKED, 1.0), PAPER);
            if !id.is_empty() {
                goods(ui, r.inset(8.0), id, if n > 0 { 1.0 } else { 0.3 });
                ui.label(r.x + 43.0, r.y + 46.0, BOLD, 14.0, Align::Right, paper, &n.to_string());
            }
            cap(ui, r.x + 5.0, r.y + 2.0, 10.0, &p.bindings.label(&(i + 1).to_string()), false);
            if free && ui.pressed(r) {
                *push = Push::Quick(i);
            }
            x += 52.0;
        }
        let mut more = vec![("tent", "C", true, None::<u32>, Push::Camp)];
        if !p.s.word("umbrella").is_empty() {
            more.push(("umbrella", "0", p.s.on("brolly"), None, Push::Brolly));
        }
        for (icon, key, on, n, what) in more {
            let r = rect(x, y, 50.0, 50.0);
            slot(ui, r, tint(INKED, 1.0), 0x8d8490);
            ui.icon(r.inset(11.0), icons::line(icon), 2.0, tint(PAPER, if on { 1.0 } else { 0.3 }));
            if let Some(n) = n {
                ui.label(r.x + 43.0, r.y + 46.0, BOLD, 14.0, Align::Right, paper, &n.to_string());
            }
            cap(ui, r.x + 5.0, r.y + 2.0, 10.0, &p.bindings.label(key), false);
            if free && ui.pressed(r) {
                *push = what;
            }
            x += 52.0;
        }
        let mut x = 24.0;
        for (k, t) in [("I", "Stats"), ("K", "Skills"), ("N", p.book()), ("B", "Bag"), ("C", "Crafting"), ("L", "Building"), ("J", "Quests"), ("M", "Map"), ("Y", "Horse"), ("Shift", "Jog · twice to sprint"), ("Ctrl", "Talk")] {
            // there has to be somebody who hears it
            if k == "Ctrl" && p.net.as_ref().is_none_or(|n| n.can == (false, false)) {
                continue;
            }
            x += cap(ui, x, ui.h - 36.0, 11.0, &p.bindings.label(k), false) + 4.0;
            x += ui.label(x, ui.h - 23.5, BODY, 12.5, Align::Left, paper, t) + 12.0;
        }
        // skills, from the right
        let h = &p.men[0];
        if h.is("hunter") || h.is("mage") {
            let msg = if h.is("hunter") {format!("Arrows {}/50   ·   Range {:.0}%   ·   [{}] Knife",p.s.arrows(),100.*p.s.range_skill(),p.bindings.label("RMB"))}
                else {format!("Mana {:.0} / {:.0}{}",h.res.floor(),h.pool,if h.buff("mana_delay") {"  ·  Recovering soon"} else {""})};
            ui.label(ui.w-24.,ui.h-if ui.w<980.{263.}else{167.},BOLD,14.,Align::Right,paper,&msg);
        }
        let rows: [&[(&'static str,&str)];2] = [
            &[("f1","F1"),("f2","F2"),("f3","F3"),("f4","F4"),("f5","F5"),("f6","F6"),("f7","F7"),("v","V"),("t","T")],
            &[("r","R"),("g","G"),("dodge","F"),("z","Z"),("x","X"),("c","H"),("q","Q"),("rmb","RMB"),("lmb","LMB")]
        ];
        let size = ((ui.w - 638.) / 9. - 4.).clamp(34.,50.);
        let lift = if ui.w < 980. { 96. } else { 0. };
        for (n,row) in rows.into_iter().enumerate() {
            let foot=ui.h-14.-lift-(1-n) as f32*(size+23.);
            let mut x=ui.w-22.;
            for &(k,key) in row.iter().rev() {
                x -= size;
                let r = rect(x, foot - 23.0 - size, size, size);
                let sk = p.skill_at(0, k);
                let cd = h.cd.get(k).copied().unwrap_or(0.0);
                let short = sk.as_ref().is_some_and(|s| h.energy < h.exertion(k,s.1.ult) || h.res < h.spell_cost(s.1.cost) || super::fighter::Fighter::ammo(s.0) > p.s.arrows());
                let held = h.held.contains_key(k);
                let full = sk.as_ref().is_some_and(|s| s.1.ult) && !short && cd <= 0.0;
                let back = if sk.is_none() { tint(INKED, 0.66) } else if held { tint(RED, 1.0) } else if full { tint(GOLD, 1.0) } else { tint(if size > 60.0 { 0x362c42 } else { INKED }, 1.0) };
                if sk.is_none() {
                    ui.plate_frame(r, 0.08, 2.0, tint(0x8d8490, 1.0));
                    ui.plate(r.inset(2.0), 0.08, back);
                } else {
                    slot(ui, r, back, PAPER);
                }
                let mut c = if full && !held { tint(INKED, 1.0) } else { paper };
                if k == "lmb" && h.is("alchemist") {
                    let l = h.brews(Some(&p.s));
                    c = tint(match l[h.brew % l.len()] {
                        "fire" => 0xe07a45,
                        "frost" => 0x86c5df,
                        _ => 0x9fc84f,
                    }, 1.0);
                }
                c[3] = if short { 0.35 } else { 1.0 };
                if let Some(s) = &sk {
                    ui.icon(r.inset(10.0), icons::line(s.1.icon), 2.2, c);
                }
                if cd > 0.15 && k != "lmb" {
                    ui.plate(r.inset(2.0), 0.08, tint(0x120d18, 0.8));
                    let t = if cd > 1.0 { format!("{}", cd.ceil()) } else { format!("{cd:.1}") };
                    ui.label(r.x + size * 0.5, r.y + size * 0.5 + 7.0, HEAD_F, 19.0, Align::Mid, paper, &t);
                }
                let caption = p.bindings.label(key);
                let key = caption.as_str();
                let w = ui.width(BOLD, 11.0, key) + 12.1;
                cap(ui, r.x + (size - w) * 0.5, foot - 19.0, 11.0, key, false);
                x -= 4.0;
            }
        }
    }

    // ---------- the strongest one around ----------
    fn foe(&mut self, ui: &mut Ui, p: &Play, dt: f32) {
        let it = match p.boss {
            Who::Foe(id) => p.foes.iter().find(|f| f.c.id == id).map(|f| {
                let (rank, poise) = match &f.sort {
                    Sort::Dragon(d) => (dragon::WYRMS[d.i].rank, Some(d.poise / (100.0 + d.phase as f32 * 25.0))),
                    _ => (f.kind().map_or("", |k| k.rank), None),
                };
                (f.c.name.clone(), rank, f.c.hp / f.c.max, poise)
            }),
            Who::Man(id) => p.men.iter().find(|m| m.id == id).map(|m| (m.name.clone(), "", m.life / m.max, None)),
            _ => None,
        };
        let see = self.see("boss", it.is_some(), 2.5, dt);
        if let Some((name, rank, k, poise)) = it {
            if name != self.boss {
                self.boss = name.clone();
                self.lag.remove("boss");
            }
            let w = (ui.w * 0.44).min(560.0);
            let x = (ui.w - w) * 0.5;
            ui.fade = see;
            let (a, b) = (ui.width(HEAD_F, 18.0, &name), if rank.is_empty() { 0.0 } else { ui.width(HEAD_F, 18.0, rank) + 10.0 });
            let q = ui.w * 0.5 - (a + b) * 0.5;
            ui.label(q, 41.0, HEAD_F, 18.0, Align::Left, tint(PAPER, 1.0), &name);
            if b > 0.0 {
                ui.label(q + a + 10.0, 41.0, HEAD_F, 18.0, Align::Left, tint(0xf08a6a, 1.0), rank);
            }
            let lag = self.glide("boss", k, 3.0, dt);
            ui.fill(rect(x, 52.0, w, 13.0), tint(INKED, 1.0));
            bar(ui, rect(x + 2.0, 54.0, w - 4.0, 9.0), k, 0xc0453f, Some(lag), 0x3c2f3c);
            if let Some(v) = poise {
                bar(ui, rect(x, 67.0, w, 4.0), v, 0xe8d9a8, None, 0x3c2f3c);
            }
            ui.fade = 1.0;
        }
        // wanted by the law
        let hunted = p.wanted.contains_key(&Who::Man(0));
        let owed = p.owed(p.land);
        if hunted || owed > 0.0 {
            let t = if hunted { format!("Wanted · {} gold", thousands(p.owed(p.law_where))) } else { format!("Bounty {} gold", thousands(owed)) };
            let w = ui.width(HEAD_F, 15.0, &t) + 32.0;
            let r = rect((ui.w - w) * 0.5, 78.0, w, 32.0);
            let beat = 0.5 - 0.5 * (p.time * PI).cos();
            ui.fill(r, tint(RED, 1.0));
            ui.fill(r.inset(2.0), if hunted { mix(tint(RED, 1.0), tint(0x7c2326, 1.0), beat) } else { tint(INKED, 1.0) });
            ui.label(ui.w * 0.5, 99.5, HEAD_F, 15.0, Align::Mid, tint(if hunted { PAPER } else { 0xf0b48f }, 1.0), &t);
        }
        if let Some(d) = &p.drill {
            let (a, b) = (format!("{} s", d.t.ceil()), format!("{} points", d.score));
            let (wa, wb) = (ui.width(BOLD, 20.0, &a), ui.width(BOLD, 20.0, &b));
            let r = rect((ui.w - wa - wb - 62.0) * 0.5, 92.0, wa + wb + 62.0, 45.0);
            ui.fill(r, tint(INKED, 1.0));
            ui.text(r.x + 20.0, r.y + 30.0, BOLD, 20.0, Align::Left, tint(PAPER, 1.0), &a);
            ui.text(r.x + 42.0 + wa, r.y + 30.0, BOLD, 20.0, Align::Left, tint(PAPER, 1.0), &b);
        }
    }

    // ---------- the middle ----------
    fn middle(&mut self, ui: &mut Ui, p: &Play, dt: f32) {
        let paper = tint(PAPER, 1.0);
        let mid = ui.w * 0.5;
        if let Some(b) = &p.banner {
            self.banner = (b.0.clone(), b.1.clone(), b.3);
        }
        let see = self.see("banner", p.banner.is_some(), 1.25, dt);
        if see > 0.0 {
            let y = ui.h * 0.17;
            let (a, b, c) = &self.banner;
            ui.fade = see;
            ui.label(mid, y + 41.0, HEAD_F, 38.0, Align::Mid, tint(if *c == 0 { PAPER } else { *c }, 1.0), a);
            ui.label(mid, y + 69.0, BODY, 14.0, Align::Mid, paper, b);
        }
        if let Some(t) = &p.toast {
            self.toast = t.0.clone();
        }
        let see = self.see("toast", p.toast.is_some(), 4.0, dt);
        if see > 0.0 {
            let l = ui.wrap(BODY, 15.0, 480.0, &self.toast);
            let w = l.iter().map(|t| ui.width(BODY, 15.0, t)).fold(0.0, f32::max) + 40.0;
            let r = rect(mid - w * 0.5, ui.h * 0.30, w, 18.0 + l.len() as f32 * 21.75);
            ui.fade = see;
            ui.fill(r, tint(INKED, 1.0));
            for (i, t) in l.iter().enumerate() {
                ui.text(mid, r.y + 25.0 + i as f32 * 21.75, BODY, 15.0, Align::Mid, paper, t);
            }
        }
        if let Some(t) = &p.said {
            self.said = (t.0.clone(), t.1.clone());
        }
        let see = self.see("said", p.said.is_some(), 3.3, dt);
        if see > 0.0 {
            let l = ui.wrap(HEAD_F, 22.0, ui.w * 0.6, &self.said.1);
            let y = ui.h * 0.75 - l.len() as f32 * 29.7;
            ui.fade = see;
            ui.label(mid, y - 5.0, BOLD, 13.0, Align::Mid, tint(0xf0b48f, 1.0), &self.said.0);
            for (i, t) in l.iter().enumerate() {
                ui.label(mid, y + 22.0 + i as f32 * 29.7, HEAD_F, 22.0, Align::Mid, paper, t);
            }
        }
        ui.fade = 1.0;
        // what one can do here
        let quiet = p.open == Page::None && p.angling.is_none();
        for (i, o) in p.offers.iter().enumerate() {
            let Some(o) = o.as_ref().filter(|_| quiet) else { continue };
            let (key, size) = if i == 0 { ("E", 15.0) } else { (if p.buddy.is_some() { "8" } else { "O" }, 14.0) };
            let kw = ui.width(BOLD, 11.0, key) + 12.1;
            let w = ui.width(BOLD, size, &o.text) + kw + 8.0 + if i == 0 { 36.0 } else { 32.0 };
            let h = if i == 0 { 40.0 } else { 34.5 };
            let foot = ui.h * 0.77 + if i == 0 { 0.0 } else { 46.0 };
            let r = rect(mid - w * 0.5, foot - h, w, h);
            let (off, back, c) = if i == 0 { (4.0, PAPER, INKED) } else { (3.0, 0x362c42, PAPER) };
            ui.fill(rect(r.x + off, r.y + off, w, h), tint(INKED, 1.0));
            ui.fill(r, tint(back, 1.0));
            let x = r.x + if i == 0 { 18.0 } else { 16.0 };
            cap(ui, x, r.y + h * 0.5 - 9.5, 11.0, key, i == 0);
            ui.text(x + kw + 8.0, r.y + h * 0.5 + size * 0.36, BOLD, size, Align::Left, tint(c, 1.0), &o.text);
        }
        // the line in the water
        if let Some(a) = p.angling.as_ref().filter(|a| !matches!(a.state, Bite::Fly)) {
            let fight = matches!(a.state, Bite::Fight);
            let bite = matches!(a.state, Bite::Bite);
            let h = if fight { 83.0 } else { 45.0 };
            let r = rect(mid - 135.0, ui.h * 0.73 - h, 270.0, h);
            ui.fill(r, tint(if bite { RED } else { INKED }, 1.0));
            ui.label(mid, r.y + 28.0, HEAD_F, 16.0, Align::Mid, paper, if fight { "Hold to reel, let go when it strains" } else if bite { "NOW!" } else { "Waiting for a bite" });
            if fight {
                bar(ui, rect(r.x + 16.0, r.y + 40.0, 238.0, 12.0), a.tension, if a.tension > 0.8 { 0xe2493c } else { 0xd99a4a }, None, 0x3c2f3c);
                bar(ui, rect(r.x + 16.0, r.y + 59.0, 238.0, 12.0), a.reel, 0x7fc4a0, None, 0x3c2f3c);
            }
        }
        // great moments, in the hero's own window
        if let Some(n) = p.notices.first() {
            let k = (n.t / 0.18).min(1.0).min(((4.8 - n.t) / 0.18).clamp(0.0, 1.0));
            if k > 0.0 {
                let w = n.lines.iter().map(|l| ui.width(SYS, 15.0, &plain(l))).chain([ui.width(SYSB, 24.0, &n.title), 268.0]).fold(0.0, f32::max).min(ui.w * 0.6) + 62.0;
                let l: Vec<String> = n.lines.iter().flat_map(|l| ui.wrap(SYS, 15.0, w - 58.0, &plain(l))).collect();
                let h = 14.0 + 35.0 + 8.0 + l.len() as f32 * 25.75 + 16.0;
                let full = rect(mid - w * 0.5, ui.h * 0.31 - h * 0.5, w, h);
                let r = rect(full.x, full.y + h * 0.5 * (1.0 - k), w, h * k.max(0.02));
                ui.fade = k;
                ui.glow(r.inset(-4.0), 0.0, 36.0, tint(0x1f9dff, 0.42));
                ui.frame(r.inset(-4.0), 0.0, 4.0, tint(0x071a33, 0.67));
                ui.shaded(r, 0.0, tint(0x0a2547, 0.94), tint(0x05122a, 0.96));
                ui.frame(r, 0.0, 1.0, tint(0x4fc3ff, 1.0));
                if k >= 1.0 {
                    ui.shine(mid, r.y + 39.0, SYSB, 24.0, Align::Mid, tint(0xffffff, 1.0), tint(0x5fc8ff, 1.0), &n.title);
                    ui.fill(rect(r.x + 30.0, r.y + 55.0, w - 60.0, 1.0), tint(0x4fc3ff, 0.4));
                    for (i, t) in l.iter().enumerate() {
                        ui.text(mid, r.y + 79.0 + i as f32 * 25.75, SYS, 15.0, Align::Mid, tint(0xd8f1ff, 1.0), t);
                    }
                }
                ui.fade = 1.0;
            }
        }
        // the end, and what only feels like it
        if p.fallen > 0.0 {
            let k = p.fallen.min(1.0);
            ui.fill(rect(0.0, 0.0, ui.w, ui.h), tint(0x1a0f18, 0.66 * k));
            ui.fade = k;
            ui.label(mid, ui.h * 0.5 + 19.0, HEAD_F, 54.0, Align::Mid, paper, "You have fallen");
        } else if let Some((t, at)) = p.lost.filter(|_| p.knocked.is_none()) {
            ui.fade = (at / 0.5).min(1.0).min(((3.1 - at) / 0.5).clamp(0.0, 1.0));
            ui.shine(mid, ui.h * 0.36 + 56.0, HEAD_F, 54.0, Align::Mid, tint(0xf3dfa8, 1.0), tint(0x1a0f18, 1.0), t);
        }
        ui.fade = 1.0;
        if p.black > 0.0 {
            ui.fill(rect(0.0, 0.0, ui.w, ui.h), tint(0x120d18, (p.black * 2.0).min(1.0)));
        }
    }
    /// Eyelids that meet in the middle, open so far. The light comes in as a slit, and the edges are soft.
    fn lids(&mut self, ui: &mut Ui, open: f32) {
        let n = 96;
        // columns of whole pixels, or one sees where they meet
        let edge = |i: usize| (i as f32 * ui.w * ui.k / n as f32).round() / ui.k;
        let edges: Vec<f32> = (0..=n).map(edge).collect();
        let dark = |a: f32| tint(0x07050a, a);
        // wide open the slit has gone past the edges of the window
        let high = ui.h * (0.5 * open + 0.62 * open * open * open);
        let soft = ui.h * (0.02 + 0.16 * open);
        for i in 0..n {
            let x = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let h = high * (1.0 - 0.62 * x * x * (1.0 - open * open)).max(0.0).sqrt();
            let (px, w) = (edges[i], edges[i + 1] - edges[i]);
            for (side, mid) in [(-1.0f32, ui.h * 0.5 - h), (1.0, ui.h * 0.5 + h)] {
                // the lid itself, then its shadow in steps
                let (top, long) = if side < 0.0 { (0.0, mid.max(0.0)) } else { (mid, (ui.h - mid).max(0.0)) };
                if long > 0.0 {
                    ui.fill(rect(px, top, w, long), dark(1.0));
                }
                let steps = 10;
                for k in 0..steps {
                    let d = soft / steps as f32;
                    let y = mid - side * (k as f32 + if side > 0.0 { 1.0 } else { 0.0 }) * d;
                    ui.fill(rect(px, y, w, d), dark((1.0 - (k as f32 + 0.5) / steps as f32).powi(2)));
                }
            }
        }
        // still a little dizzy
        ui.fill(rect(0.0, 0.0, ui.w, ui.h), dark(0.45 * (1.0 - open).powi(2)));
    }
    fn reticle(&mut self, ui: &mut Ui, p: &Play) {
        let h = &p.men[0];
        let foe = h.target != Who::None && p.foes_of(0).contains(&h.target);
        let pal = h.target != Who::None && !foe;
        let c = tint(if foe { 0xff9b6a } else if pal { 0xa6d3e8 } else { PAPER }, 1.0);
        let dark = tint(INKED, 0.85);
        let (x, y) = (ui.w * if p.split { 0.25 } else { 0.5 }, ui.h * 0.5);
        let (turn, k) = if foe { (PI * 0.25, 1.2) } else { (0.0, 1.0) };
        for (w, c) in [(4.2, dark), (2.2, c)] {
            for i in 0..4 {
                let a = turn + i as f32 * PI * 0.5;
                let d = [a.cos(), a.sin()];
                ui.line(&[[x + d[0] * 7.0 * k, y + d[1] * 7.0 * k], [x + d[0] * 12.0 * k, y + d[1] * 12.0 * k]], w, c, false);
            }
            let r = h.draw.map_or(1.0, |d| 11.0 - ease(0.32, 0.64, d) * 9.0);
            ui.circle(x, y, r * k, w, c);
        }
    }

    // ---------- over heads ----------
    fn names(&mut self, ui: &mut Ui, p: &Play, lens: &Lens, goal: Option<Vec3>) {
        let hero = &p.men[0];
        let me = hero.pos;
        let paper = tint(PAPER, 1.0);
        let life = |ui: &mut Ui, x: f32, y: f32, k: f32| {
            ui.fill(rect(x - 37.0, y - 6.0, 74.0, 6.0), tint(INKED, 1.0));
            bar(ui, rect(x - 36.0, y - 5.0, 72.0, 4.0), k, 0xc0453f, None, 0x3c2f3c);
        };
        // everything hangs from a point and grows upwards
        let mut l: Vec<(f32, usize)> = p.foes.iter().enumerate().filter(|(_, f)| f.c.active && !f.c.dead && !matches!(f.sort, Sort::Dragon(_))).map(|(i, f)| ((f.c.pos - me).flat(), i)).filter(|(d, i)| {
            let f = &p.foes[*i];
            let aimed = f.who() == hero.target;
            match f.sort {
                Sort::Animal(_) => aimed || f.c.hp < f.c.max && *d < 34.0,
                _ => *d < 13.0 || f.fighting() && *d < 32.0 || aimed,
            }
        }).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Hidden enemies must not use up the fourteen label slots.
        let visible: Vec<_> = l.into_iter().filter(|&(_, i)| {
            let c = &p.foes[i].c;
            let head = c.pos + Vec3::Y * (c.height*0.84);
            lens.at(head).is_some() && p.w.solids.sight(p.view.cam.eye, head)
        }).take(14).collect();
        for (d, i) in visible.into_iter().rev() {
            let f = &p.foes[i];
            let beast = matches!(f.sort, Sort::Animal(_));
            let Some([x, y]) = lens.at(f.c.pos + v3(0., f.c.height * f.c.size.max(0.2) + if beast { 0.1 } else { 0.25 }, 0.)) else { continue };
            life(ui, x, y - 2.0, f.c.hp / f.c.max);
            if beast || d < 16.0 || f.who() == hero.target {
                let name = if f.c.st.hare > 0.0 { "Startled Hare" } else { &f.c.name };
                let rank = if beast { "" } else { f.kind().map_or("", |k| k.rank) };
                let (a, b) = (if rank.is_empty() { 0.0 } else { ui.width(BOLD, 13.0, rank) + 5.0 }, ui.width(BOLD, 13.0, name));
                let q = x - (a + b) * 0.5;
                if a > 0.0 {
                    ui.label(q, y - 13.0, BOLD, 13.0, Align::Left, tint(0xf0c06a, 1.0), rank);
                }
                ui.label(q + a, y - 13.0, BOLD, 13.0, Align::Left, paper, name);
            }
        }
        let room = hall_at(me.x, me.z);
        let mut says: Vec<(f32, f32, &str)> = Vec::new();
        for f in p.folk.iter().filter(|f| f.c.active && !f.c.dead) {
            let d = (f.c.pos - me).flat();
            if d > 30.0 || f.role != Role::Guard && hall_at(f.c.pos.x, f.c.pos.z).map(|h| h.x) != room.map(|h| h.x) {
                continue;
            }
            let hot = f.role == Role::Guard && f.foe != Who::None && !p.wanted.is_empty();
            let hurt = f.c.hp < f.c.max && d < 24.0;
            if let Some((t, _)) = f.line.filter(|_| d < 18.0) {
                if let Some([x, y]) = lens.at(f.c.pos + v3(0., 2.45, 0.)) {
                    says.push((x, y, t));
                }
                continue;
            }
            let aimed = f.who() == hero.target && d < 16.0;
            if !((f.d.named || f.d.keeper) && !f.d.sit && d < 13.0 || aimed || hot || hurt) {
                continue;
            }
            let Some([x, mut y]) = lens.at(f.c.pos + v3(0., 2.4, 0.)) else { continue };
            if hurt {
                life(ui, x, y - 2.0, f.c.hp / f.c.max);
                y -= 10.0;
            }
            if !f.d.title.is_empty() && d < 13.0 {
                ui.label(x, y - 3.0, BODY, 12.0, Align::Mid, tint(0xf0d9a0, 1.0), f.d.title);
                y -= 13.2;
            }
            ui.label(x, y - 5.0, BOLD, 13.0, Align::Mid, tint(if hot { 0xff9b7d } else { 0xdfeaf0 }, 1.0), &p.name_of(f));
        }
        for m in p.men.iter().filter(|m| m.id > 0 && m.alive && !m.gone && m.helper != Some(Helper::Mirage)) {
            let d = (m.pos - me).flat();
            let player = m.peer.is_some() && m.key == 0;
            if d > if player { 110.0 } else { 34.0 } {
                continue;
            }
            let Some([x, y]) = lens.at(m.pos + v3(0., m.height + if m.mount.is_some() { 1.4 } else { 0.3 }, 0.)) else { continue };
            if let Some((t, _)) = m.line.filter(|_| d < 18.0) {
                says.push((x, y, t));
                continue;
            }
            let foe = m.rogue != Who::None || p.quarrel(m.who());
            if foe {
                life(ui, x, y - 2.0, m.life / m.max);
            }
            // how far an adventurer has come shows beside the name
            if (m.rival.is_some() || player) && d < 16.0 {
                ui.label(x, y - if foe { 26.0 } else { 18.0 }, BODY, 12.0, Align::Mid, tint(0xf0d9a0, 1.0), m.cls.name);
            }
            ui.label(x, y - if foe { 13.0 } else { 5.0 }, BOLD, 13.0, Align::Mid, tint(if foe { 0xff9b7d } else if player { 0xf3dfa8 } else { 0xdfeaf0 }, 1.0), &m.name);
        }
        if let Some(g) = goal {
            let d = (g - me).flat();
            if d > 9.0 && d < 90.0 {
                let y = if g.y == 0.0 { me.y } else { g.y };
                if let Some([x, y]) = lens.at(v3(g.x, y + 4.0, g.z)) {
                    ui.shape(&[[x - 9.0, y - 34.0], [x + 9.0, y - 34.0], [x, y - 20.0]], tint(INKED, 1.0), tint(INKED, 1.0));
                    ui.shape(&[[x - 7.0, y - 33.0], [x + 7.0, y - 33.0], [x, y - 22.0]], tint(GOLD, 1.0), tint(GOLD, 1.0));
                    ui.label(x, y - 4.0, BOLD, 13.0, Align::Mid, paper, &format!("{} m", d.round()));
                }
            }
        }
        for (x, y, t) in says {
            let l = ui.wrap(BOLD, 13.0, 202.0, t);
            let w = l.iter().map(|t| ui.width(BOLD, 13.0, t)).fold(0.0, f32::max) + 28.0;
            let h = l.len() as f32 * 16.9 + 14.0;
            let r = rect(x - w * 0.5, y - h, w, h);
            ui.fill(r, tint(INKED, 1.0));
            ui.fill(r.inset(2.0), paper);
            for (i, t) in l.iter().enumerate() {
                ui.text(x, r.y + 20.0 + i as f32 * 16.9, BOLD, 13.0, Align::Mid, tint(INKED, 1.0), t);
            }
        }
        for o in &p.fx.pops {
            let Some([x, y]) = lens.at(o.p + v3(0., o.t * 1.5, 0.)) else { continue };
            let (face, size, c) = match o.kind {
                "big" => (HEAD_F, 27.0, 0xffe1a0),
                "crit" => (HEAD_F, 34.0, 0xffcf4a),
                "dot" => (HEAD_F, 14.0, 0xc9dc8a),
                "pain" => (HEAD_F, 26.0, 0xff8b78),
                "heal" => (HEAD_F, 20.0, 0xb5e29a),
                "gold" => (HEAD_F, 26.0, 0xffcf4a),
                "dim" => (BODY, 14.0, 0xe2d5ba),
                "alarm" => (HEAD_F, 36.0, 0xff8b5a),
                _ => (HEAD_F, 20.0, PAPER),
            };
            ui.label(x, y - size * 0.3, face, size, Align::Mid, tint(c, 1.0), &o.text);
        }
    }
}
/// Without the marks for bold and colour.
fn plain(t: &str) -> String {
    t.chars().filter(|c| !('\x02'..='\x07').contains(c)).collect()
}
