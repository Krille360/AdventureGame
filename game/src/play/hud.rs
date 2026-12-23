//! What is drawn on top: life, the round map, names over heads, conversations, the board and the big map.

use super::*;
use ink::ui::*;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    None,
    Board,
    Map,
}
const BODY: usize = 0;
const TECH: usize = 1;
const HEAD: usize = 2;
pub const INK: Col = [0.16, 0.10, 0.16, 1.0];
pub const PAPER: Col = [0.975, 0.945, 0.885, 0.985];
pub const PAPER2: Col = [0.945, 0.895, 0.800, 0.985];
pub const GOLD: Col = [0.93, 0.70, 0.33, 1.0];
const WHITE: Col = [1.0, 1.0, 1.0, 1.0];
const SOFT: Col = [0.42, 0.34, 0.38, 1.0];

/// The round map in the corner: a picture of the ground nearby, painted a few rows at a time.
#[derive(Default)]
pub struct Mini {
    px: Vec<u8>,
    row: usize,
    at: Vec3,
    pub shown: Vec3,
    pub ready: bool,
    pub fresh: bool,
}
const MN: usize = 150;
const SPAN: f32 = 230.0;
/// The whole continent, painted once in the background.
pub type Chart = Arc<Mutex<Option<Vec<u8>>>>;
pub const CN: usize = 720;
pub fn chart() -> Chart {
    let c: Chart = Arc::default();
    let give = c.clone();
    std::thread::spawn(move || {
        let mut px = vec![0u8; CN * CN * 4];
        for j in 0..CN {
            for i in 0..CN {
                let f = |v: usize| (v as f64 + 0.5) / CN as f64 * SIZE - SIZE / 2.0;
                let (x, z) = (f(i), f(j));
                let e = shore(x, z);
                let c = if e < -6.0 {
                    let wave = ((e * 0.16).sin() > 0.72 && e > -110.0) as u8 as f32;
                    hex(0x9cc4cc).mix(hex(0x6fa3b4), ((-e - 6.0) / 260.0).min(1.0) as f32).mix(hex(0xd8ecec), wave * 0.45)
                } else {
                    let h = soil64(x, z);
                    let hx = (soil64(x + 14.0, z) - soil64(x - 14.0, z)) * 0.5;
                    let mut c = if h < WATER as f64 { hex(0x86b6c0) } else { crate::world::ground::colour(x, z, h) }.mix(hex(0xf0e0bc), 0.30).lit(1.0 - (hx * 0.035).clamp(-0.22, 0.22) as f32);
                    if road(x, z) < 4.2 {
                        c = hex(0xfaf0d4);
                    }
                    if in_city(x as f32, z as f32, 0.0) {
                        c = if street(x as f32, z as f32) < 0.0 { hex(0xe8dcc4) } else { hex(0xc08a70) };
                    }
                    if e < 3.0 { hex(0x7a5a4a) } else { c }
                };
                px[(j * CN + i) * 4..][..4].copy_from_slice(&[c.0, c.1, c.2, 255]);
            }
        }
        *give.lock().unwrap() = Some(px);
    });
    c
}
impl Mini {
    fn paint(&mut self, p: Vec3, s: &Solids, rows: usize) {
        if self.px.is_empty() {
            self.px = vec![0; MN * MN * 4];
            self.at = p;
        }
        if self.row == 0 {
            if self.ready && (p - self.shown).flat() < 14.0 {
                return;
            }
            self.at = p;
        }
        for _ in 0..rows {
            let j = self.row;
            for i in 0..MN {
                let f = |v: usize, o: f32| ((v as f32 + 0.5) / MN as f32 - 0.5) * SPAN + o;
                let (x, z) = (f(i, self.at.x), f(j, self.at.z));
                let (dx, dz) = (x as f64, z as f64);
                let h = soil(x, z);
                let c = if s.near(x, z).iter().any(|b| !b.round && b.h > 2.0 && (x - b.x).abs() < b.a && (z - b.z).abs() < b.b) {
                    hex(0xb0674f)
                } else if h < WATER {
                    hex(0x6fa8bc)
                } else if if in_city(x, z, 2.0) { street(x, z) < 0.0 } else { road(dx, dz) < 2.8 } {
                    hex(0xe8dcc0)
                } else {
                    crate::world::ground::colour(dx, dz, h as f64)
                };
                self.px[(j * MN + i) * 4..][..4].copy_from_slice(&[c.0, c.1, c.2, 255]);
            }
            self.row += 1;
            if self.row == MN {
                self.row = 0;
                self.shown = self.at;
                self.ready = true;
                self.fresh = true;
                return;
            }
        }
    }
}
pub fn window(ui: &mut Ui, r: Rect) {
    ui.panel(rect(0., 0., ui.w, ui.h), 0.0, [0.05, 0.03, 0.09, 0.42]);
    ui.panel(rect(r.x + 4., r.y + 10., r.w, r.h), 22.0, [0.05, 0.02, 0.06, 0.45]);
    ui.shaded(r, 22.0, PAPER, PAPER2);
    ui.frame(r, 22.0, 4.0, [0.45, 0.29, 0.27, 1.0]);
    ui.frame(r.inset(9.0), 15.0, 2.0, [0.86, 0.66, 0.35, 0.9]);
    // little diamonds in the corners
    for (x, y) in [(r.x + 9., r.y + 9.), (r.x + r.w - 9., r.y + 9.), (r.x + 9., r.y + r.h - 9.), (r.x + r.w - 9., r.y + r.h - 9.)] {
        ui.shape(&[[x, y - 9.], [x + 9., y], [x, y + 9.], [x - 9., y]], GOLD, [0.78, 0.48, 0.22, 1.0]);
    }
}
fn key(ui: &mut Ui, x: f32, y: f32, s: &str) -> f32 {
    let w = (ui.width(TECH, 22.0, s) + 18.0).max(32.0);
    ui.panel(rect(x, y + 2.0, w, 32.0), 7.0, [0.10, 0.07, 0.14, 0.8]);
    ui.shaded(rect(x, y, w, 30.0), 7.0, [0.99, 0.97, 0.92, 1.0], [0.86, 0.81, 0.74, 1.0]);
    ui.text(x + w * 0.5, y + 22.5, TECH, 22.0, Align::Mid, INK, s);
    w
}
impl Play {
    /// Where a place in the world is on the screen, if it is in front of the camera.
    fn on_screen(ui: &Ui, view: &Mat4, p: Vec3) -> Option<(f32, f32, f32)> {
        let (x, y, w) = view.project(p);
        (w > 0.2 && x.abs() < 1.15 && y.abs() < 1.2).then_some(((x * 0.5 + 0.5) * ui.w, (0.5 - y * 0.5) * ui.h, w))
    }
    pub fn hud(&mut self, ui: &mut Ui, view: &Mat4, w: &World, chart: &Chart, n: Noise) {
        let p = self.hero.who.pos;
        let eye = self.camera().eye;
        // names of houses, then people, monsters and numbers
        let inside = hall_at(p.x, p.z).is_some();
        for (q, name, sub) in w.labels.iter().filter(|_| !inside) {
            let d = (*q - eye).len();
            if d < 34.0 {
                if let Some((x, y, _)) = Self::on_screen(ui, view, *q) {
                    let a = ease(34.0, 24.0, d);
                    let s = (560.0 / d).clamp(19.0, 40.0);
                    ui.label(x, y + s * 0.2, HEAD, s, Align::Mid, [1.0, 0.95, 0.84, a], name);
                    if !sub.is_empty() {
                        ui.label(x, y + s * 1.05, BODY, s * 0.58, Align::Mid, [1.0, 0.90, 0.72, a], sub);
                    }
                }
            }
        }
        if self.talk.is_none() {
            for f in &self.folk {
                let d = (f.who.pos - p).len();
                if d > 17.0 {
                    continue;
                }
                let top = f.who.pos + v3(0., f.who.cast.body.skull.y * f.who.scale + 0.42, 0.);
                let Some((x, y, _)) = Self::on_screen(ui, view, top) else { continue };
                let a = ease(17.0, 11.0, d);
                let named = !matches!(f.role, Role::Walker | Role::Guard);
                if let Some((s, t)) = &f.say {
                    let a = a * (t * 3.0).min(1.0);
                    let lines = ui.wrap(BODY, 23.0, 330.0, s);
                    let bw = lines.iter().map(|l| ui.width(BODY, 23.0, l)).fold(0.0, f32::max) + 40.0;
                    let bh = lines.len() as f32 * 31.0 + 24.0;
                    let r = rect(x - bw * 0.5, y - bh - 26.0, bw, bh);
                    ui.panel(rect(r.x + 2., r.y + 4., r.w, r.h), 18.0, [0.1, 0.05, 0.1, 0.3 * a]);
                    ui.shape(&[[x - 10., r.y + bh - 2.], [x + 10., r.y + bh - 2.], [x + 2., r.y + bh + 15.]], [1.0, 0.99, 0.96, a], [1.0, 0.99, 0.96, a]);
                    ui.panel(r, 18.0, [1.0, 0.99, 0.96, a]);
                    for (i, l) in lines.iter().enumerate() {
                        ui.text(x, r.y + 33.0 + i as f32 * 31.0, BODY, 23.0, Align::Mid, [INK[0], INK[1], INK[2], a], l);
                    }
                } else if named || d < 7.0 {
                    ui.label(x, y, TECH, 23.0, Align::Mid, if named { [1.0, 0.88, 0.58, a] } else { [1.0, 1.0, 1.0, a * 0.9] }, &f.name);
                }
                let asks = matches!((f.role, self.save.quest, self.save.count), (Role::Mira, 0, _) | (Role::Mira, 1, 3) | (Role::Leon, 2, 1));
                if asks && f.say.is_none() {
                    let y = y - 46.0 + (self.time * 3.0).sin() * 5.0;
                    ui.label(x, y + 16.0, HEAD, 54.0, Align::Mid, [1.0, 0.80, 0.25, 1.0], "!");
                }
            }
        }
        let mut boss = None;
        for f in self.foes.iter().filter(|f| !f.dead()) {
            let d = (f.pos - p).len();
            if f.boss && d < 34.0 && f.mind != Mind::Idle {
                boss = Some(f);
                continue;
            }
            if d > 30.0 || f.seen < 0.0 && !matches!(f.mind, Mind::Strike(..)) && d > 12.0 {
                continue;
            }
            if let Some((x, y, _)) = Self::on_screen(ui, view, f.head()) {
                ui.label(x, y - 12.0, TECH, 20.0, Align::Mid, WHITE, &f.name);
                ui.bar(rect(x - 52.0, y - 3.0, 104.0, 8.0), f.life / f.max, f.late, [1.0, 0.52, 0.42, 1.0], [0.86, 0.22, 0.28, 1.0]);
            }
        }
        for q in &self.fx.pops {
            if let Some((x, y, _)) = Self::on_screen(ui, view, q.p) {
                let k = 1.0 + 0.7 * ease(0.12, 0.0, q.t);
                ui.label(x, y - q.t * 70.0 - 20.0, HEAD, q.size * k, Align::Mid, [q.c[0], q.c[1], q.c[2], ease(0.95, 0.55, q.t)], &q.text);
            }
        }
        if let Some(f) = boss {
            let r = rect(ui.w * 0.5 - 380.0, 74.0, 760.0, 20.0);
            ui.label(ui.w * 0.5, 58.0, HEAD, 38.0, Align::Mid, [1.0, 0.86, 0.62, 1.0], &f.name);
            ui.bar(r, f.life / f.max, f.late, [1.0, 0.45, 0.36, 1.0], [0.74, 0.12, 0.22, 1.0]);
        }

        // bottom left: life, spirit, breath
        let h = &self.hero;
        let (x, y) = (44.0, ui.h - 132.0);
        ui.label(x, y - 14.0, HEAD, 32.0, Align::Left, WHITE, &self.save.name);
        let tw = ui.width(HEAD, 32.0, &self.save.name);
        ui.label(x + tw + 16.0, y - 14.0, TECH, 24.0, Align::Left, [1.0, 0.85, 0.50, 1.0], &format!("Lv {}", self.save.level));
        let life = h.life / h.max;
        let low = life < 0.3 && (self.time * 5.0).sin() > 0.0;
        ui.bar(rect(x, y, 400.0, 24.0), life, h.late, if low { [1.0, 0.72, 0.62, 1.0] } else { [1.0, 0.50, 0.46, 1.0] }, [0.83, 0.18, 0.28, 1.0]);
        ui.text(x + 200.0, y + 19.0, TECH, 19.0, Align::Mid, WHITE, &format!("{} / {}", h.life.ceil(), h.max));
        ui.bar(rect(x, y + 36.0, 330.0, 14.0), h.mana / 100.0, 0.0, [0.55, 0.82, 1.0, 1.0], [0.24, 0.45, 0.92, 1.0]);
        ui.bar(rect(x, y + 60.0, 260.0, 9.0), h.wind / 100.0, 0.0, [0.86, 0.95, 0.52, 1.0], [0.52, 0.78, 0.32, 1.0]);
        // experience along the lower edge
        let xp = self.save.xp as f32 / need(self.save.level) as f32;
        ui.panel(rect(0.0, ui.h - 7.0, ui.w, 7.0), 0.0, [0.05, 0.03, 0.08, 0.75]);
        ui.panel(rect(0.0, ui.h - 6.0, ui.w * xp, 5.0), 0.0, [0.98, 0.78, 0.38, 1.0]);

        // skills in the middle
        let names = if h.class == Class::Swordsman { ["Lunge", "Whirl", "Skyfall"] } else { ["Frost", "Fireball", "Storm"] };
        let cols: [Col; 3] = if h.class == Class::Swordsman { [[0.96, 0.60, 0.34, 1.0], [0.40, 0.72, 0.92, 1.0], [0.95, 0.76, 0.34, 1.0]] } else { [[0.46, 0.80, 0.95, 1.0], [0.96, 0.50, 0.28, 1.0], [0.68, 0.60, 0.98, 1.0]] };
        let cost = [[20.0, 32.0, 50.0], [26.0, 34.0, 45.0]][(h.class == Class::Mage) as usize];
        let long = [[3.5, 6.0, 12.0], [5.0, 4.5, 9.0]][(h.class == Class::Mage) as usize];
        for i in 0..if self.talk.is_none() { 4 } else { 0 } {
            let (cx, cy) = (ui.w * 0.5 - 165.0 + i as f32 * 110.0, ui.h - 76.0);
            let (c, name, k, left, can) = if i < 3 { (cols[i], names[i], ["Z", "X", "C"][i], h.cool[i] / long[i], h.mana >= cost[i]) } else { ([0.92, 0.40, 0.46, 1.0], "Potion", "H", 0.0, self.save.potions > 0) };
            ui.disc(cx, cy + 3.0, 42.0, [0.05, 0.03, 0.08, 0.6]);
            ui.disc(cx, cy, 40.0, [0.13, 0.10, 0.20, 0.95]);
            let dim = if can && left <= 0.0 { 1.0 } else { 0.42 };
            ui.disc(cx, cy, 35.0, [c[0] * dim, c[1] * dim, c[2] * dim, 1.0]);
            sign(ui, cx, cy, h.class, i, [1.0, 1.0, 1.0, 0.35 + 0.65 * dim]);
            if left > 0.0 {
                // the shade drains away as the skill returns
                let mut fan = vec![[cx, cy]];
                for q in 0..=(26.0 * left).ceil() as i32 {
                    let a = -PI / 2.0 - (q as f32 / 26.0).min(left) * TAU;
                    fan.push([cx + a.cos() * 35.0, cy + a.sin() * 35.0]);
                }
                for t in fan[1..].windows(2) {
                    ui.shape(&[[cx, cy], t[0], t[1]], [0.05, 0.03, 0.10, 0.62], [0.05, 0.03, 0.10, 0.62]);
                }
                ui.label(cx, cy + 10.0, TECH, 28.0, Align::Mid, WHITE, &format!("{}", (left * long[i.min(2)]).ceil()));
            }
            if i == 3 {
                ui.label(cx + 26.0, cy + 34.0, TECH, 25.0, Align::Mid, WHITE, &format!("{}", self.save.potions));
            }
            let kw = ui.width(TECH, 22.0, k).max(14.0) + 18.0;
            key(ui, cx - kw * 0.5, cy - 62.0, k);
            ui.label(cx, cy + 62.0, BODY, 17.0, Align::Mid, [1.0, 1.0, 1.0, 0.85], name);
        }

        // top right: the round map, gold and what to do
        let r = 118.0;
        let (mx, my) = (ui.w - r - 34.0, r + 34.0);
        if self.open != Page::Map {
            self.mini.paint(p, &w.solids, 3);
            if std::mem::take(&mut self.mini.fresh) {
                ui.set_image(MN as u32, MN as u32, &self.mini.px);
            }
            ui.disc(mx, my + 4.0, r + 9.0, [0.05, 0.03, 0.08, 0.5]);
            ui.disc(mx, my, r + 7.0, [0.36, 0.23, 0.24, 1.0]);
            ui.disc(mx, my, r + 4.0, GOLD);
            ui.disc(mx, my, r + 1.0, [0.30, 0.20, 0.22, 1.0]);
            let k = 0.27;
            let reach = SPAN * k;
            if self.mini.ready {
                let o = p - self.mini.shown;
                let (u, v) = (0.5 + o.x / SPAN, 0.5 + o.z / SPAN);
                ui.round_picture(mx, my, r - 1.0, [u - k, v - k, u + k, v + k], PI - self.view.yaw);
            }
            let (f, q) = (Vec3::heading(self.view.yaw), v3(-self.view.yaw.cos(), 0., self.view.yaw.sin()));
            let place = |t: Vec3, edge: bool| {
                let d = t - p;
                let (mut a, mut b) = (d.dot(q) / reach * r, -d.dot(f) / reach * r);
                let l = a.hypot(b);
                if l > r - 13.0 {
                    if !edge {
                        return None;
                    }
                    (a, b) = (a / l * (r - 13.0), b / l * (r - 13.0));
                }
                Some((mx + a, my + b))
            };
            for f in self.foes.iter().filter(|f| !f.dead() && f.mind != Mind::Idle) {
                if let Some((x, y)) = place(f.pos, false) {
                    ui.disc(x, y, if f.boss { 7.0 } else { 5.0 }, [0.25, 0.04, 0.06, 1.0]);
                    ui.disc(x, y, if f.boss { 5.5 } else { 3.6 }, [0.96, 0.28, 0.26, 1.0]);
                }
            }
            for f in self.folk.iter().filter(|f| !matches!(f.role, Role::Walker | Role::Guard)) {
                if let Some((x, y)) = place(f.who.pos, false) {
                    ui.disc(x, y, 5.0, INK);
                    ui.disc(x, y, 3.6, [0.62, 0.90, 0.60, 1.0]);
                }
            }
            if let Some((x, y)) = self.quest().2.and_then(|t| place(t, true)) {
                let s = 8.0 + (self.time * 4.0).sin();
                ui.shape(&[[x, y - s - 2.5], [x + s + 2.5, y], [x, y + s + 2.5], [x - s - 2.5, y]], INK, INK);
                ui.shape(&[[x, y - s], [x + s, y], [x, y + s], [x - s, y]], [1.0, 0.88, 0.42, 1.0], [0.95, 0.62, 0.20, 1.0]);
            }
            // north, and the hero
            if let Some((x, y)) = place(p + v3(0., 0., -9000.0), true) {
                ui.label(x, y + 8.0, TECH, 23.0, Align::Mid, WHITE, "N");
            }
            let a = turn(self.view.yaw, h.who.yaw);
            let t = |d: f32, l: f32| [mx - (a + d).sin() * l, my - (a + d).cos() * l];
            ui.shape(&[t(0.0, 14.0), t(2.45, 13.0), t(PI, 5.0), t(-2.45, 13.0)], INK, INK);
            ui.shape(&[t(0.0, 10.5), t(2.45, 9.0), t(PI, 3.2), t(-2.45, 9.0)], WHITE, WHITE);
        }
        let hour = self.hour;
        ui.label(mx, my + r + 40.0, TECH, 24.0, Align::Mid, WHITE, &format!("{:02}:{:02}", hour as u32, ((hour.fract() * 60.0) as u32) / 5 * 5));
        let gx = ui.w - 34.0;
        let gy = my + r + 80.0;
        let gold = thousands(self.save.gold);
        ui.label(gx, gy, TECH, 28.0, Align::Right, [1.0, 0.86, 0.46, 1.0], &gold);
        let gw = ui.width(TECH, 28.0, &gold);
        ui.disc(gx - gw - 20.0, gy - 9.0, 12.0, [0.42, 0.24, 0.10, 1.0]);
        ui.disc(gx - gw - 20.0, gy - 9.0, 10.0, [0.98, 0.76, 0.32, 1.0]);
        ui.disc(gx - gw - 20.0, gy - 9.0, 6.0, [1.0, 0.88, 0.52, 1.0]);
        let (title, what, _) = self.quest();
        let mut y = gy + 50.0;
        ui.label(gx, y, HEAD, 25.0, Align::Right, [1.0, 0.90, 0.66, 1.0], title);
        for l in ui.wrap(BODY, 21.0, 380.0, &what) {
            y += 28.0;
            ui.label(gx, y, BODY, 21.0, Align::Right, WHITE, &l);
        }
        if let Some((j, c)) = self.save.job {
            let k = &JOBS[j];
            ui.label(gx, y + 44.0, HEAD, 23.0, Align::Right, [0.76, 0.90, 1.0, 1.0], k.title);
            ui.label(gx, y + 71.0, BODY, 21.0, Align::Right, WHITE, &if c >= k.n { "Collect the reward at the board".into() } else { format!("{}  {c} / {}", k.goal, k.n) });
        }

        // the middle: a small mark to aim with, and what E does here
        if self.talk.is_none() && self.open == Page::None && h.dead == 0.0 {
            ui.disc(ui.w * 0.5, ui.h * 0.5, 4.2, [0.05, 0.03, 0.08, 0.5]);
            ui.disc(ui.w * 0.5, ui.h * 0.5, 2.6, [1.0, 1.0, 1.0, 0.9]);
            let what = match &self.near {
                Some(Near::Folk(i)) => Some(format!("Talk to {}", self.folk[*i].name)),
                Some(Near::Board) => Some("Read the quest board".into()),
                Some(Near::Chest(_)) => Some("Open the chest".into()),
                None => None,
            };
            if let Some(s) = what {
                let wd = ui.width(BODY, 26.0, &s) + 52.0;
                let (x, y) = (ui.w * 0.5 - wd * 0.5, ui.h * 0.66);
                ui.panel(rect(x - 16.0, y - 8.0, wd + 34.0, 48.0), 24.0, [0.07, 0.05, 0.12, 0.72]);
                let k = key(ui, x, y, "E");
                ui.text(x + k + 14.0, y + 24.0, BODY, 26.0, Align::Left, WHITE, &s);
            }
        }
        for (i, (s, t)) in self.tells.iter().rev().enumerate() {
            let a = (t * 2.0).min(1.0) * (1.0 - i as f32 * 0.22);
            let wd = ui.width(BODY, 25.0, s) + 48.0;
            let y = ui.h * 0.77 - i as f32 * 48.0;
            ui.panel(rect(ui.w * 0.5 - wd * 0.5, y - 28.0, wd, 42.0), 21.0, [0.07, 0.05, 0.12, 0.66 * a]);
            ui.text(ui.w * 0.5, y + 2.0, BODY, 25.0, Align::Mid, [1.0, 0.97, 0.90, a], s);
        }
        if let Some((a, b, t)) = &self.banner {
            let k = (t * 1.6).min(1.0);
            let y = ui.h * 0.24;
            ui.label(ui.w * 0.5, y, HEAD, 66.0, Align::Mid, [1.0, 0.94, 0.80, k], a);
            let l = ui.width(HEAD, 66.0, a) * 0.5 + 40.0;
            ui.shape(&[[ui.w * 0.5 - l, y + 22.0], [ui.w * 0.5, y + 19.5], [ui.w * 0.5 + l, y + 22.0], [ui.w * 0.5, y + 24.5]], [0.95, 0.74, 0.38, k], [0.95, 0.74, 0.38, k]);
            ui.label(ui.w * 0.5, y + 58.0, BODY, 27.0, Align::Mid, [1.0, 0.95, 0.88, k], b);
        }
        if h.dead > 0.9 {
            let k = ease(0.9, 2.0, h.dead);
            ui.panel(rect(0., 0., ui.w, ui.h), 0.0, [0.06, 0.01, 0.05, 0.55 * k]);
            ui.label(ui.w * 0.5, ui.h * 0.46, HEAD, 92.0, Align::Mid, [1.0, 0.55, 0.52, k], "You have fallen");
            ui.label(ui.w * 0.5, ui.h * 0.46 + 62.0, BODY, 29.0, Align::Mid, [1.0, 0.90, 0.88, k], "Somebody heard you. Somebody always does.");
        }
        self.pages(ui, chart, n);
    }
    fn pages(&mut self, ui: &mut Ui, chart: &Chart, n: Noise) {
        if let Some(t) = &mut self.talk {
            t.shown += 1.4;
            let wd = 1080.0f32.min(ui.w - 80.0);
            let lines = ui.wrap(BODY, 28.0, wd - 110.0, &t.text);
            let ht = 118.0 + lines.len() as f32 * 40.0 + 74.0;
            let r = rect(ui.w * 0.5 - wd * 0.5, ui.h - ht - 46.0, wd, ht);
            ui.panel(rect(r.x + 3., r.y + 9., r.w, r.h), 24.0, [0.05, 0.02, 0.06, 0.42]);
            ui.shaded(r, 24.0, PAPER, PAPER2);
            ui.frame(r, 24.0, 4.0, [0.45, 0.29, 0.27, 1.0]);
            ui.frame(r.inset(9.0), 16.0, 2.0, [0.86, 0.66, 0.35, 0.8]);
            // the name on a ribbon over the edge
            let nw = ui.width(HEAD, 34.0, &t.name) + 64.0;
            ui.shape(&[[r.x + 40., r.y - 26.], [r.x + 40. + nw, r.y - 26.], [r.x + 58. + nw, r.y + 3.], [r.x + 40. + nw, r.y + 32.], [r.x + 40., r.y + 32.]], [0.70, 0.24, 0.29, 1.0], [0.53, 0.15, 0.24, 1.0]);
            ui.text(r.x + 40.0 + nw * 0.5, r.y + 15.0, HEAD, 34.0, Align::Mid, [1.0, 0.94, 0.82, 1.0], &t.name);
            ui.text(r.x + r.w - 44.0, r.y + 44.0, TECH, 23.0, Align::Right, SOFT, &t.title);
            let mut left = t.shown as usize;
            for (i, l) in lines.iter().enumerate() {
                let s: String = l.chars().take(left).collect();
                left = left.saturating_sub(l.chars().count());
                ui.text(r.x + 55.0, r.y + 92.0 + i as f32 * 40.0, BODY, 28.0, Align::Left, INK, &s);
            }
            let mut x = r.x + r.w - 44.0;
            let mut act = None;
            for (s, a) in t.choices.clone().iter().rev() {
                let bw = ui.width(TECH, 25.0, s) + 54.0;
                x -= bw;
                if ui.button(rect(x, r.y + r.h - 76.0, bw, 50.0), s, 25.0, false) {
                    act = Some(*a);
                }
                x -= 14.0;
            }
            if let Some(a) = act {
                n.0.play(&n.1.click, 0.5 * n.2, 0.0, 1.0);
                self.act(a, n);
            }
            return;
        }
        match self.open {
            Page::None => {}
            Page::Board => {
                let r = rect(ui.w * 0.5 - 620.0, 90.0, 1240.0, 900.0);
                window(ui, r);
                ui.text(ui.w * 0.5, r.y + 76.0, HEAD, 52.0, Align::Mid, INK, "Quest Board");
                ui.text(ui.w * 0.5, r.y + 112.0, BODY, 23.0, Align::Mid, SOFT, "One job at a time. Wash your hands before returning the paper.");
                for (i, j) in JOBS.iter().enumerate() {
                    let y = r.y + 138.0 + i as f32 * 99.0;
                    let c = rect(r.x + 44.0, y, r.w - 88.0, 90.0);
                    let mine = self.save.job.filter(|q| q.0 == i);
                    ui.panel(c, 12.0, if mine.is_some() { [1.0, 0.92, 0.70, 1.0] } else { [1.0, 0.985, 0.95, 1.0] });
                    ui.frame(c, 12.0, 1.5, [0.75, 0.62, 0.50, 0.8]);
                    let ok = self.save.level >= j.level;
                    ui.text(c.x + 24.0, y + 36.0, HEAD, 27.0, Align::Left, if ok { INK } else { SOFT }, j.title);
                    ui.text(c.x + 24.0, y + 68.0, BODY, 21.0, Align::Left, SOFT, j.text);
                    ui.text(c.x + c.w - 214.0, y + 36.0, TECH, 21.0, Align::Right, [0.70, 0.43, 0.12, 1.0], &format!("{} gold  ·  {} xp", j.gold, j.xp));
                    let b = rect(c.x + c.w - 194.0, y + 21.0, 172.0, 48.0);
                    match mine {
                        Some((_, k)) if k >= j.n => {
                            if ui.button(b, "Collect", 24.0, true) {
                                self.save.job = None;
                                self.save.jobs_done += 1;
                                self.save.gold += j.gold;
                                self.learn(j.xp, n);
                                self.tell(format!("{} gold for {}", j.gold, j.title));
                                n.0.play(&n.1.coin, 0.8 * n.2, 0.0, 1.0);
                                self.store();
                            }
                        }
                        Some((_, k)) => {
                            ui.text(b.x + b.w * 0.5, b.y + 33.0, TECH, 25.0, Align::Mid, INK, &format!("{k} / {}", j.n));
                        }
                        None if !ok => {
                            ui.text(b.x + b.w * 0.5, b.y + 33.0, TECH, 23.0, Align::Mid, SOFT, &format!("Level {}", j.level));
                        }
                        None => {
                            if ui.button(b, "Take", 24.0, false) {
                                self.save.job = Some((i, 0));
                                self.tell(format!("Accepted: {}", j.title));
                                n.0.play(&n.1.quest, 0.5 * n.2, 0.0, 1.0);
                                self.store();
                            }
                        }
                    }
                }
                if ui.button(rect(ui.w * 0.5 - 100.0, r.y + r.h - 64.0, 200.0, 46.0), "Close", 24.0, false) {
                    self.open = Page::None;
                }
            }
            Page::Map => {
                let s = 960.0;
                let r = rect(ui.w * 0.5 - s * 0.5, 60.0, s, s);
                window(ui, rect(r.x - 26.0, r.y - 26.0, s + 52.0, s + 52.0));
                if !self.mini.fresh {
                    if let Some(px) = chart.lock().unwrap().as_ref() {
                        ui.set_image(CN as u32, CN as u32, px);
                        self.mini.fresh = true; // the round map has to be handed over again afterwards
                    } else {
                        ui.text(ui.w * 0.5, ui.h * 0.5, BODY, 28.0, Align::Mid, INK, "The cartographer is still drawing…");
                    }
                }
                if self.mini.fresh {
                    ui.picture(r, [0., 0., 1., 1.], WHITE);
                }
                let at = |x: f32, z: f32| (r.x + (x / SIZE as f32 + 0.5) * s, r.y + (z / SIZE as f32 + 0.5) * s);
                for q in &STOPS {
                    let (x, y) = at(q.x as f32, q.z as f32);
                    ui.disc(x, y, 5.0, INK);
                    ui.disc(x, y, 3.2, [1.0, 0.96, 0.86, 1.0]);
                }
                for c in &CAMPS {
                    let (x, y) = at(c.x as f32, c.z as f32);
                    for d in [-1.0, 1.0] {
                        ui.line(&[[x - 5.0, y - 5.0 * d], [x + 5.0, y + 5.0 * d]], 2.8, [0.72, 0.14, 0.18, 1.0], false);
                    }
                }
                for q in &SEATS {
                    let (x, y) = at(q.x as f32, q.z as f32);
                    ui.disc(x, y, 9.0, INK);
                    ui.disc(x, y, 6.5, GOLD);
                    ui.label(x, y - 14.0, HEAD, 20.0, Align::Mid, WHITE, q.name);
                }
                let (x, y) = at(0.0, -20.0);
                ui.label(x, y - 46.0, HEAD, 25.0, Align::Mid, [1.0, 0.90, 0.62, 1.0], "Lightholm");
                if let Some(q) = self.quest().2 {
                    let (x, y) = at(q.x, q.z);
                    let k = 9.0 + (self.time * 4.0).sin() * 1.5;
                    ui.shape(&[[x, y - k - 3.0], [x + k + 3.0, y], [x, y + k + 3.0], [x - k - 3.0, y]], INK, INK);
                    ui.shape(&[[x, y - k], [x + k, y], [x, y + k], [x - k, y]], [1.0, 0.88, 0.42, 1.0], [0.95, 0.62, 0.20, 1.0]);
                }
                let p = self.hero.who.pos;
                let (x, y) = at(p.x, p.z);
                let a = self.hero.who.yaw;
                let t = |d: f32, l: f32| [x + (a + d).sin() * l, y + (a + d).cos() * l];
                ui.shape(&[t(0.0, 19.0), t(2.45, 17.0), t(PI, 7.0), t(-2.45, 17.0)], INK, INK);
                ui.shape(&[t(0.0, 14.5), t(2.45, 12.5), t(PI, 4.6), t(-2.45, 12.5)], [0.95, 0.32, 0.34, 1.0], [0.95, 0.32, 0.34, 1.0]);
            }
        }
    }
}
/// Simple pictures for the skills.
fn sign(ui: &mut Ui, x: f32, y: f32, c: Class, i: usize, k: Col) {
    let l = |ui: &mut Ui, p: &[[f32; 2]], w: f32| ui.line(&p.iter().map(|q| [x + q[0], y + q[1]]).collect::<Vec<_>>(), w, k, false);
    match (c, i) {
        (_, 3) => {
            ui.shape(&[[x - 5., y - 19.], [x + 5., y - 19.], [x + 5., y - 6.], [x + 15., y + 12.], [x + 9., y + 19.], [x - 9., y + 19.], [x - 15., y + 12.], [x - 5., y - 6.]].map(|p| p), k, k);
        }
        (Class::Swordsman, 0) => {
            l(ui, &[[-16., 14.], [15., -15.]], 6.0);
            l(ui, &[[-15., 3.], [-3., 15.]], 4.0);
            ui.shape(&[[x + 20., y - 20.], [x + 6., y - 14.], [x + 14., y - 6.]], k, k);
        }
        (Class::Swordsman, 1) => {
            let p: Vec<[f32; 2]> = (0..20).map(|i| { let a = i as f32 * 0.29; [a.cos() * (7.0 + i as f32 * 0.62), a.sin() * (7.0 + i as f32 * 0.62)] }).collect();
            l(ui, &p, 5.0);
        }
        (Class::Swordsman, _) => {
            l(ui, &[[0., -20.], [0., 8.]], 6.0);
            ui.shape(&[[x - 9., y + 3.], [x + 9., y + 3.], [x, y + 17.]], k, k);
            l(ui, &[[-17., 20.], [17., 20.]], 4.0);
        }
        (Class::Mage, 0) => {
            for i in 0..3 {
                let a = i as f32 * PI / 3.0;
                l(ui, &[[a.cos() * 19., a.sin() * 19.], [-a.cos() * 19., -a.sin() * 19.]], 4.0);
            }
        }
        (Class::Mage, 1) => {
            ui.shape(&[[x, y - 21.], [x + 9., y - 7.], [x + 14., y + 5.], [x + 8., y + 17.], [x - 8., y + 17.], [x - 14., y + 5.], [x - 8., y - 5.]], k, k);
        }
        (Class::Mage, _) => {
            ui.shape(&[[x + 6., y - 21.], [x - 12., y + 3.], [x + 1., y + 2.]], k, k);
            ui.shape(&[[x - 6., y + 21.], [x + 12., y - 3.], [x - 1., y - 2.]], k, k);
        }
    }
}
pub fn thousands(n: u32) -> String {
    let s = n.to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            o.push(' ');
        }
        o.push(c);
    }
    o
}
