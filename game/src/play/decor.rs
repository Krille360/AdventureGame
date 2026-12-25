//! Furnishing a shop: the roof comes off, the camera hangs above the room and the furniture follows the pointer.
//! Everything can be undone, and everything is bought back at full price.

use super::furniture::*;
use super::shop::*;
use super::stage::Stage;
use super::*;
use crate::input::Input;
use crate::ui::*;
use ink::platform::key;
use ink::ui::*;

/// What the world needs to know to draw it.
pub struct Showing {
    pub over: Option<usize>,
    pub lifted: Option<usize>,
    pub held: Option<Ghost>,
    pub cut: [[f32; 4]; 2],
}
pub struct Ghost {
    pub k: usize,
    pub w: usize,
    pub c: usize,
    pub at: Vec3,
    pub yaw: f32,
    pub ok: bool,
}
struct Held {
    p: Piece,
    /// Which piece in the room it is, unless it is new.
    old: Option<usize>,
    turned: bool,
    why: Option<&'static str>,
    shown: Option<(Vec3, f32)>,
}
#[derive(PartialEq, Clone, Copy)]
enum Side {
    Piece,
    Plans,
    Floor,
    Wall,
}
struct Past {
    items: Vec<Piece>,
    gold: f64,
    floor: String,
    wall: String,
}
pub struct Decor {
    l: usize,
    tab: usize,
    side: i32,
    yaw: f32,
    y: f32,
    pitch: f32,
    p: f32,
    zoom: f32,
    z: f32,
    held: Option<Held>,
    over: Option<usize>,
    wood: usize,
    cloth: usize,
    grid: bool,
    undo: Vec<Past>,
    tip: (String, f32),
    sheet: Side,
    roll: [f32; 10],
    drag: Option<([f32; 2], bool)>,
    roof: f32,
    cam: Camera,
}
fn price(k: usize) -> f64 {
    FURNITURE[k].price as f64
}
fn cost(t: &[(&str, &str, u32, f32)], id: &str) -> f64 {
    t.iter().find(|f| f.0 == id).map_or(0.0, |f| f.2 as f64)
}

impl Decor {
    pub fn new(p: &Play, l: usize) -> Decor {
        let lot = &LOTS[l];
        Decor { l, tab: 0, side: 0, yaw: lot.ry, y: lot.ry, pitch: 1.02, p: 1.4, zoom: 1.0, z: 1.0, held: None, over: None, wood: p.s.u("taste.wood") as usize % WOODS.len(), cloth: p.s.u("taste.cloth") as usize % CLOTHS.len(), grid: true, undo: Vec::new(), tip: Default::default(), sheet: Side::Piece, roll: [0.0; 10], drag: None, roof: 6.0, cam: Camera { eye: Vec3::ZERO, to: Vec3::Y, fov: 0.7 } }
    }
    fn key(&self) -> String {
        Play::lot_key(self.l)
    }
    fn say(&mut self, t: impl Into<String>) {
        self.tip = (t.into(), 3.4);
    }
    fn mark(&mut self, p: &Play) {
        let k = self.key();
        self.undo.push(Past { items: p.room(self.l).map_or(Vec::new(), |r| r.items.clone()), gold: p.s.get("gold"), floor: p.s.word(&format!("{k}.floor")).into(), wall: p.s.word(&format!("{k}.wall")).into() });
        if self.undo.len() > 60 {
            self.undo.remove(0);
        }
    }
    fn restore(&mut self, p: &mut Play, t: Past) {
        let k = self.key();
        p.refurnish(self.l, |l| *l = t.items);
        p.s.fits(LOTS[self.l].id);
        p.s.set("gold", t.gold);
        p.s.say(&format!("{k}.floor"), &t.floor);
        p.s.say(&format!("{k}.wall"), &t.wall);
        p.repaint(self.l);
    }
    fn items<'a>(&self, p: &'a Play) -> &'a [Piece] {
        p.room(self.l).map_or(&[], |r| &r.items)
    }
    fn cancel(&mut self) {
        if self.held.take().is_some_and(|h| h.old.is_some()) {
            self.undo.pop();
        }
        self.tip.1 = 0.0;
    }
    fn take(&mut self, p: &mut Play, k: usize) {
        self.cancel();
        if p.s.get("gold") < price(k) {
            p.snd("deny", None, 1.0);
            return self.say("You cannot afford that yet.");
        }
        self.held = Some(Held { p: Piece { k, x: 0.0, z: 0.0, r: 0.0, y: 0.0, w: self.wood, c: self.cloth }, old: None, turned: false, why: None, shown: None });
    }
    fn spin(&mut self, p: &mut Play, a: f32) {
        let Some(h) = &mut self.held else { return };
        if h.p.def().on_wall >= 0.0 {
            return;
        }
        h.p.r = turn(0.0, h.p.r + a);
        h.turned = true;
        p.snd("ui", None, 0.5);
    }
    fn tint(&mut self, p: &mut Play, cloth: bool, v: usize) {
        *(if cloth { &mut self.cloth } else { &mut self.wood }) = v;
        let set = |i: &mut Piece| *(if cloth { &mut i.c } else { &mut i.w }) = v;
        if let Some(h) = &mut self.held {
            set(&mut h.p);
        } else if let Some(i) = self.over {
            self.mark(p);
            p.refurnish(self.l, |l| if let Some(i) = l.get_mut(i) { set(i) });
        }
    }
    fn sell(&mut self, p: &mut Play) {
        let fresh = self.held.as_ref().is_some_and(|h| h.old.is_none());
        if fresh {
            return self.cancel();
        }
        let Some(i) = self.held.as_ref().and_then(|h| h.old).or(self.over) else { return };
        let Some(k) = self.items(p).get(i).map(|i| i.k) else { return };
        let f = &FURNITURE[k];
        if f.room > 0 && p.shelved(self.l) > p.room_in(self.l) - f.room {
            p.snd("deny", None, 1.0);
            return self.say("Empty the shelves first.");
        }
        if self.held.take().is_none() {
            self.mark(p);
        }
        p.refurnish(self.l, |l| {
            l.remove(i);
        });
        p.s.fits(LOTS[self.l].id);
        p.s.add("gold", price(k));
        self.over = None;
        p.snd("coin", None, 1.0);
    }
    /// Puts down what is held, or lifts what the pointer is on.
    fn click(&mut self, p: &mut Play) {
        let Some(h) = &self.held else {
            let Some(i) = self.over else { return };
            let Some(it) = self.items(p).get(i).cloned() else { return };
            self.mark(p);
            self.held = Some(Held { p: it, old: Some(i), turned: true, why: None, shown: None });
            self.over = None;
            return p.snd("pick", None, 0.6);
        };
        if let Some(w) = h.why {
            p.snd("deny", None, 1.0);
            return self.say(w);
        }
        let new = h.p.clone();
        if let Some(i) = h.old {
            let was = self.items(p)[i].clone();
            self.held = None;
            p.refurnish(self.l, |l| {
                bring(l, &was, &new);
                l[i] = new;
            });
        } else {
            let c = price(new.k);
            if p.s.get("gold") < c {
                self.cancel();
                return self.say("You cannot afford another.");
            }
            self.mark(p);
            p.s.fits(LOTS[self.l].id);
            p.s.add("gold", -c);
            p.refurnish(self.l, |l| l.push(new));
            if p.s.get("gold") < c {
                self.cancel();
            }
        }
        p.snd("land", None, 0.5);
    }
    fn list(&self, n: usize) -> &'static [(&'static str, f32, f32, f32, f32)] {
        let lot = &LOTS[self.l];
        PLANS[n].list.iter().min_by(|a, b| ((a.0 - lot.a).abs() + (a.1 - lot.b).abs()).total_cmp(&((b.0 - lot.a).abs() + (b.1 - lot.b).abs()))).map_or(&[], |l| l.2)
    }
    fn plan_cost(&self, n: usize) -> f64 {
        cost(&FLOORS, PLANS[n].floor) + cost(&WALLS, PLANS[n].wall) + self.list(n).iter().filter_map(|i| furniture(i.0)).map(price).sum::<f64>()
    }
    /// A whole room at once.
    fn plan(&mut self, p: &mut Play, n: usize) {
        let (plan, lot, k) = (&PLANS[n], &LOTS[self.l], self.key());
        if p.shelved(self.l) > 0 {
            p.snd("deny", None, 1.0);
            return self.say("Take your goods off the shelves first.");
        }
        let back = self.items(p).iter().map(|i| price(i.k)).sum::<f64>() + cost(&FLOORS, p.s.word(&format!("{k}.floor"))) + cost(&WALLS, p.s.word(&format!("{k}.wall")));
        let c = self.plan_cost(n);
        if p.s.get("gold") + back < c {
            p.snd("deny", None, 1.0);
            return self.say(format!("That costs {} gold.", thousands(c)));
        }
        self.cancel();
        self.mark(p);
        p.refurnish(self.l, |l| l.clear());
        p.s.fits(LOTS[self.l].id);
        p.s.add("gold", back - cost(&FLOORS, plan.floor) - cost(&WALLS, plan.wall));
        p.s.say(&format!("{k}.floor"), plan.floor);
        p.s.say(&format!("{k}.wall"), plan.wall);
        p.repaint(self.l);
        for &(id, x, z, r, y) in self.list(n) {
            let Some(q) = furniture(id).filter(|_| !(id == "chandelier" && lot.hall)) else { continue };
            let Some((x, z, y)) = self.fit(p, q, x, z, r, y) else { continue };
            p.refurnish(self.l, |l| l.push(Piece { k: q, x, z, r, y, w: plan.wood, c: plan.cloth }));
            p.s.fits(LOTS[self.l].id);
            p.s.add("gold", -price(q));
        }
        (self.wood, self.cloth, self.sheet) = (plan.wood, plan.cloth, Side::Piece);
        p.snd("quest", None, 1.0);
        self.say(format!("{}. Move anything you like, or press Z to undo.", plan.name));
    }
    /// The nearest place where a piece has room.
    fn fit(&self, p: &Play, k: usize, x: f32, z: f32, r: f32, y: f32) -> Option<(f32, f32, f32)> {
        let (f, lot) = (&FURNITURE[k], &LOTS[self.l]);
        let y = if f.on_wall >= 0.0 { if y >= 0.0 { y } else { f.on_wall } } else if f.hang { lot.ceiling() } else { y.max(0.0) };
        if f.on_wall >= 0.0 {
            return p.blocked_by(self.l, k, x, z, r, y, None).is_none().then_some((x, z, y));
        }
        let (s, c) = (r.sin().abs(), r.cos().abs());
        let (ex, ez) = (f.size[0] * c + f.size[1] * s, f.size[0] * s + f.size[1] * c);
        for n in 0..8 {
            let d = n as f32 * 0.2;
            for i in 0..if n > 0 { 12 } else { 1 } {
                let a = i as f32 / 12.0 * TAU;
                let q = ((x + a.sin() * d).clamp(ex - lot.a, lot.a - ex), (z + a.cos() * d).clamp(ez - lot.b, lot.b - ez));
                if p.blocked_by(self.l, k, q.0, q.1, r, y, None).is_none() {
                    return Some((q.0, q.1, y));
                }
            }
        }
        None
    }

    // ---------- camera and pointer ----------
    fn look(&mut self, w: f32, h: f32, dt: f32) -> [[f32; 4]; 2] {
        let lot = &LOTS[self.l];
        let f = self.held.as_ref().map(|h| h.p.def());
        self.y += turn(self.y, self.yaw) * (1.0 - (-dt * 9.0).exp());
        self.z = damp(self.z, self.zoom, 9.0, dt);
        let high = f.is_some_and(|f| f.hang || f.on_wall >= 0.0);
        self.p = damp(self.p, if high { self.pitch.min(0.78) } else { self.pitch }, 7.0, dt);
        let r = (lot.a / (w / h * 0.78).min(1.25)).max(lot.b) * 3.5 * self.z + 2.4;
        let mid = v3(lot.x, lot.y + 0.9, lot.z);
        let eye = mid + v3(self.y.sin() * self.p.cos(), self.p.sin(), self.y.cos() * self.p.cos()) * r;
        // the room lies a little above the middle, because the shelf takes the lower part
        let down = v3(self.y.sin() * self.p.sin(), -self.p.cos(), self.y.cos() * self.p.sin()) * (r * 0.364 * 0.2);
        self.cam = Camera { eye: eye + down, to: mid + down, fov: 0.698 };
        let a = self.y - lot.ry;
        let ext = lot.a * a.sin().abs() + lot.b * a.cos().abs() + 0.12;
        self.roof = damp(self.roof, lot.y + if f.is_some_and(|f| f.hang) { lot.ceiling() + 0.1 } else { 3.02 }, 6.0, dt);
        let n = v3(-self.y.sin(), 0.0, -self.y.cos());
        [[0.0, -1.0, 0.0, self.roof], [n.x, 0.0, n.z, ext + self.y.sin() * lot.x + self.y.cos() * lot.z]]
    }
    fn ray(&self, ui: &Ui) -> Vec3 {
        let c = &self.cam;
        let f = (c.to - c.eye).norm();
        let right = f.cross(Vec3::Y).norm();
        let up = right.cross(f);
        let k = (c.fov * 0.5).tan();
        let (x, y) = (ui.mouse.pos[0] / ui.w * 2.0 - 1.0, 1.0 - ui.mouse.pos[1] / ui.h * 2.0);
        (f + right * (x * k * ui.w / ui.h) + up * (y * k)).norm()
    }
    /// The piece under the pointer, seen from above.
    fn under(&self, p: &Play, ray: Vec3, skip: Option<usize>) -> Option<usize> {
        let lot = &LOTS[self.l];
        let mut best: Option<(f32, usize)> = None;
        for (n, i) in self.items(p).iter().enumerate().filter(|i| Some(i.0) != skip) {
            let f = i.def();
            if f.hang && self.roof < lot.y + 3.3 {
                continue;
            }
            let (lo, hi) = p.a.models.get(&format!("home.{}", f.id)).span();
            let (x, z) = lot.at(i.x, i.z);
            // into the measure of the piece itself, where its box is straight
            let back = Quat::axis(Vec3::Y, -(lot.ry + i.r));
            let o = back.rot(self.cam.eye - v3(x, lot.ground() + i.y, z));
            let d = back.rot(ray);
            let (mut a, mut b) = (0.0f32, 1e9f32);
            for (o, d, lo, hi) in [(o.x, d.x, lo.x, hi.x), (o.y, d.y, lo.y, hi.y.min(self.roof - lot.ground() - i.y)), (o.z, d.z, lo.z, hi.z)] {
                let d = if d.abs() < 1e-5 { 1e-5 } else { d };
                let (s, t) = ((lo - o) / d, (hi - o) / d);
                a = a.max(s.min(t));
                b = b.min(s.max(t));
            }
            // a carpet is only meant when nothing stands on it
            let a2 = if f.flat { a + 3.0 } else { a };
            if a < b && best.is_none_or(|q| a2 < q.0) {
                best = Some((a2, n));
            }
        }
        best.map(|b| b.1)
    }
    fn aim(&mut self, p: &Play, ui: &Ui, free: bool) {
        let ray = self.ray(ui);
        let lot = &LOTS[self.l];
        let eye = self.cam.eye;
        if self.held.is_none() {
            self.over = if free { self.under(p, ray, None) } else { None };
            return;
        }
        self.over = None;
        if !free {
            return;
        }
        let g = if self.grid { 0.25 } else { 0.05 };
        let old = self.held.as_ref().unwrap().old;
        let below = self.under(p, ray, old).and_then(|i| self.items(p).get(i)).map(|i| i.def());
        let h = self.held.as_mut().unwrap();
        let f = h.p.def();
        let snap = |v: f32, g: f32| (v / g).round() * g;
        let mut ok = true;
        if f.on_wall >= 0.0 {
            // hangs on the wall the pointer is on
            let mut best = 1e9;
            for (x, z, a, half) in [(0.0, -lot.b, 0.0, lot.a), (-lot.a, 0.0, PI / 2.0, lot.b), (lot.a, 0.0, -PI / 2.0, lot.b)] {
                let (wx, wz) = lot.at(x, z);
                let n = Vec3::heading(lot.ry + a);
                let away = ray.dot(n);
                if away >= -0.02 {
                    continue;
                }
                let d = (v3(wx, 0., wz) - eye).dot(n) / away;
                let q = eye + ray * d;
                let (u, w) = lot.local(q.x, q.z);
                let along = if a != 0.0 { w } else { u };
                if along.abs() > half + 0.6 || d > best || d < 0.0 {
                    continue;
                }
                best = d;
                let m = snap(along, g).clamp(f.size[0] - half, half - f.size[0]);
                (h.p.x, h.p.z, h.p.r) = if a != 0.0 { (x, m, a) } else { (m, z, a) };
                h.p.y = snap(q.y - lot.ground(), g).clamp(f.high + 0.1, 3.0 - f.high);
            }
            ok = best < 1e9;
        } else {
            let hit = |y: f32| {
                let d = (y - eye.y) / ray.y;
                (d > 0.0).then(|| eye + ray * d)
            };
            let mut y = if f.hang { lot.ceiling() } else { 0.0 };
            let mut q = hit(lot.ground() + if f.hang { lot.ceiling() - 0.7 } else { 0.0 });
            if let Some(t) = below.filter(|b| f.small && b.top > 0.0) {
                y = t.top;
                q = hit(lot.ground() + y).or(q);
            }
            let Some(q) = q else { return };
            let (u, w) = lot.local(q.x, q.z);
            let reach = |r: f32| (f.size[0] * r.cos().abs() + f.size[1] * r.sin().abs(), f.size[0] * r.sin().abs() + f.size[1] * r.cos().abs());
            let (mut ex, mut ez) = reach(h.p.r);
            let fine = if y > 0.0 && f.small { 0.02 } else { g };
            let (mut u, mut w) = (snap(u, fine), snap(w, fine));
            if f.back {
                // its back goes to the wall when one is near
                let near = [(w + lot.b, 0.0), (u + lot.a, PI / 2.0), (lot.a - u, -PI / 2.0)].into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
                if near.0 < f.size[1] + 0.75 && !h.turned {
                    h.p.r = near.1;
                    (ex, ez) = reach(near.1);
                }
                if near.0 < f.size[1] + 0.5 && turn(h.p.r, near.1).abs() < 0.1 {
                    if near.1 == 0.0 { w = f.size[1] - lot.b } else { u = -near.1.signum() * (lot.a - f.size[1]) }
                }
            }
            h.p.x = u.clamp(ex - lot.a, lot.a - ex);
            h.p.z = w.clamp(ez - lot.b, lot.b - ez);
            h.p.y = y;
        }
        h.why = if ok { p.blocked_by(self.l, h.p.k, h.p.x, h.p.z, h.p.r, h.p.y, old) } else { Some("Hang it on a wall.") };
        let (x, z) = lot.at(h.p.x, h.p.z);
        let to = (v3(x, lot.ground() + h.p.y + if h.why.is_none() { 0.015 } else { 0.05 }, z), lot.ry + h.p.r);
        h.shown = Some(match h.shown {
            Some((q, r)) => (q.lerp(to.0, 0.45), r + turn(r, to.1) * 0.35),
            None => to,
        });
    }

    // ---------- one picture ----------
    /// Gives false when one is done.
    pub fn update(&mut self, p: &mut Play, ui: &mut Ui, stage: &mut Stage, input: &Input, dt: f32) -> bool {
        if !p.rents(self.l) || !p.men[0].alive || p.hunted() {
            return false;
        }
        self.tip.1 -= dt;
        let mut more = true;
        let bottom = 196.0;
        let dock = rect(0.0, ui.h - bottom, ui.w, bottom);
        let m = ui.mouse.pos;
        let aside = rect(16.0, 74.0, 268.0, ui.h - 330.0);
        let free = m[1] > 60.0 && !dock.has(m) && !(m[0] > ui.w - 66.0 && m[1] < 260.0) && !(aside.has(m) && (self.sheet != Side::Piece || m[1] < 74.0 + 330.0));
        let cut = self.look(ui.w, ui.h, dt);
        self.aim(p, ui, free);
        // the pointer
        if free && input.pressed[0] {
            self.click(p);
        }
        if input.pressed[1] {
            self.drag = Some((m, false));
        }
        if let Some((from, far)) = &mut self.drag {
            let (dx, dy) = (m[0] - from[0], m[1] - from[1]);
            if *far || dx.hypot(dy) > 7.0 {
                *far = true;
                *from = m;
                self.yaw -= dx * 0.008;
                self.pitch = (self.pitch + dy * 0.005).clamp(0.5, 1.5);
            }
            if !input.buttons[1] {
                let moved = *far;
                self.drag = None;
                if !moved && self.held.is_some() {
                    self.cancel();
                }
            }
        }
        if input.wheel != 0.0 && !dock.has(m) {
            if self.held.is_some() {
                let a = if input.held.contains(&key::LSHIFT) { PI / 12.0 } else { PI / 4.0 };
                self.spin(p, -input.wheel.signum() * a);
            } else {
                self.zoom = (self.zoom * if input.wheel < 0.0 { 1.12 } else { 0.89 }).clamp(0.45, 1.5);
            }
        }
        // the keys
        let k = |c: u16| input.hit.contains(&c);
        let mut act = "";
        for (c, a) in [(key::R, "turn"), (key::Q, "left"), (key::E, "right"), (key::G, "grid"), (key::Z, "undo"), (key::X, "sell"), (key::BACKSPACE, "sell"), (key::C, "cloth"), (key::V, "wood"), (key::ENTER, "done")] {
            if k(c) {
                act = a;
            }
        }
        if k(key::ESC) {
            act = if self.held.is_some() { "cancel" } else { "done" };
        }
        let hit = self.panels(p, ui, stage, dock);
        if !hit.is_empty() {
            act = hit;
        }
        match act {
            "done" => more = false,
            "cancel" => self.cancel(),
            "left" | "right" => {
                self.side = ((self.yaw - LOTS[self.l].ry) / (PI / 2.0)).round() as i32 + if act == "left" { 1 } else { -1 };
                self.yaw = LOTS[self.l].ry + self.side as f32 * PI / 2.0;
            }
            "in" => self.zoom = (self.zoom * 0.85).max(0.45),
            "out" => self.zoom = (self.zoom * 1.18).min(1.5),
            "turn" => self.spin(p, PI / 2.0),
            "grid" => self.grid = !self.grid,
            "undo" => {
                self.cancel();
                match self.undo.pop() {
                    Some(t) => {
                        self.restore(p, t);
                        p.snd("page", None, 1.0);
                    }
                    None => p.snd("deny", None, 1.0),
                }
            }
            "sell" => self.sell(p),
            "cloth" | "wood" => {
                let c = act == "cloth";
                let i = self.held.as_ref().map(|h| h.p.clone()).or_else(|| self.over.and_then(|i| self.items(p).get(i).cloned()));
                let now = i.map_or(if c { self.cloth } else { self.wood }, |i| if c { i.c } else { i.w });
                self.tint(p, c, (now + 1) % if c { CLOTHS.len() } else { WOODS.len() });
            }
            _ => {}
        }
        p.showing = Some(Showing {
            over: self.over,
            lifted: self.held.as_ref().and_then(|h| h.old),
            held: self.held.as_ref().and_then(|h| h.shown.map(|(at, yaw)| Ghost { k: h.p.k, w: h.p.w, c: h.p.c, at, yaw, ok: h.why.is_none() })),
            cut,
        });
        p.view.cam = Camera { eye: self.cam.eye, to: self.cam.to, fov: self.cam.fov };
        if !more {
            self.finish(p);
        }
        more
    }
    pub fn finish(&mut self, p: &mut Play) {
        self.cancel();
        p.showing = None;
        p.s.set("taste.wood", self.wood as f64);
        p.s.set("taste.cloth", self.cloth as f64);
        // nobody ends up inside a cupboard
        let lot = &LOTS[self.l];
        let (u, w) = lot.local(p.men[0].pos.x, p.men[0].pos.z);
        let stuck = self.items(p).iter().any(|i| {
            let f = i.def();
            !f.flat && f.on_wall < 0.0 && !f.hang && !f.small && (i.x - u).abs() < f.size[0] + 0.5 && (i.z - w).abs() < f.size[1] + 0.5
        });
        if stuck {
            let (x, z) = lot.at(0.0, lot.b - 0.7);
            p.place(0, x, z);
        }
        p.store();
    }

    // ---------- what is written around the room ----------
    fn panels(&mut self, p: &mut Play, ui: &mut Ui, stage: &mut Stage, dock: Rect) -> &'static str {
        let (paper, paper2, ink) = (tint(0xefe6d2, 1.0), tint(0xe2d5ba, 1.0), tint(0x241d2e, 1.0));
        let soft = tint(0x241d2e, 0.75);
        let mut act = "";
        // 0 plain, 1 chosen, 2 the one that ends it
        let press = |ui: &mut Ui, r: Rect, t: &str, size: f32, how: u8| {
            let over = ui.over(r);
            ui.fill(r, ink);
            ui.fill(r.inset(2.0), match how {
                1 => ink,
                2 => tint(0xa93a3f, 1.0),
                _ if over => tint(0xfff6dc, 1.0),
                _ => paper2,
            });
            ui.text(r.x + r.w * 0.5, r.y + r.h * 0.5 + size * 0.36, BOLD, size, Align::Mid, if how == 0 { ink } else { paper }, t);
            ui.pressed(r)
        };
        let gold = p.s.get("gold");
        // above
        ui.fill(rect(0.0, 0.0, ui.w, 58.0), paper);
        ui.fill(rect(0.0, 58.0, ui.w, 3.0), ink);
        let k = self.key();
        let name = { let n = p.s.word(&format!("{k}.name")); if n.is_empty() { format!("{}’s shop", p.s.name) } else { n.to_string() } };
        let mut x = 16.0 + ui.text(16.0, 36.0, HEAD_F, 20.0, Align::Left, ink, &name) + 16.0;
        for t in [format!("{} gold", thousands(gold)), format!("Charm {} · {} shelf places", p.charm(self.l).round(), p.room_in(self.l))] {
            let w = ui.width(BOLD, 15.0, &t) + 20.0;
            ui.fill(rect(x, 14.0, w, 30.0), paper2);
            ui.text(x + 10.0, 34.5, BOLD, 15.0, Align::Left, ink, &t);
            x += w + 8.0;
        }
        let mut x = ui.w - 16.0;
        for (t, a, how) in [("Done", "done", 2), ("Grid", "grid", self.grid as u8), ("↶ Undo", "undo", 0), ("Walls", "wall", 0), ("Floor", "floor", 0), ("Furnish for me", "plans", 0)] {
            let w = ui.width(BOLD, 14.0, t) + 28.0;
            x -= w;
            if press(ui, rect(x, 10.0, w, 38.0), t, 14.0, how) {
                match a {
                    "wall" => self.sheet = Side::Wall,
                    "floor" => self.sheet = Side::Floor,
                    "plans" => self.sheet = Side::Plans,
                    a => act = a,
                }
            }
            x -= 8.0;
        }
        // around the room
        for (i, (t, a)) in [("⟲", "left"), ("⟳", "right"), ("+", "in"), ("−", "out")].into_iter().enumerate() {
            let r = rect(ui.w - 58.0, 74.0 + i as f32 * 48.0, 42.0, 42.0);
            if press(ui, r, if i > 1 { t } else { "" }, 20.0, 0) {
                act = a;
            }
            if i < 2 {
                ui.icon(r.inset(9.0), if i == 0 { "M8 9a11 11 0 1 1-3 9M8 3v7h7" } else { "M24 9a11 11 0 1 0 3 9M24 3v7h-7" }, 2.6, ink);
            }
        }
        if self.tip.1 > 0.0 {
            let w = ui.width(BOLD, 15.0, &self.tip.0) + 32.0;
            ui.fill(rect((ui.w - w) * 0.5, 78.0, w, 38.0), ink);
            ui.text(ui.w * 0.5, 102.5, BOLD, 15.0, Align::Mid, paper, &self.tip.0);
        }
        // the panel to the left
        let (x, w) = (35.0, 230.0);
        let frame = |ui: &mut Ui, h: f32| {
            ui.fill(rect(23.0, 81.0, 262.0, h), ink);
            ui.fill(rect(16.0, 74.0, 262.0, h), ink);
            ui.fill(rect(19.0, 77.0, 256.0, h - 6.0), paper);
        };
        if self.sheet == Side::Piece {
            let h = self.held.as_ref();
            let i = h.map(|h| h.p.clone()).or_else(|| self.over.and_then(|i| self.items(p).get(i).cloned()));
            let f = i.as_ref().map(|i| i.def());
            let mut l = Vec::new();
            if let Some(f) = f {
                l.extend(ui.wrap(BODY, 14.0, w, f.desc).into_iter().map(|t| (t, ink)));
                let new = h.is_some_and(|h| h.old.is_none());
                let t = format!("Charm +{}{}. {}", f.charm, if f.room > 0 { format!(", {} shelf places", f.room) } else { String::new() }, if new { format!("{} gold.", thousands(f.price as f64)) } else { format!("Sells back for {} gold.", thousands(f.price as f64)) });
                l.extend(ui.wrap(BODY, 14.0, w, &t).into_iter().map(|t| (t, soft)));
            } else {
                l.extend(ui.wrap(BODY, 14.0, w, "Applies to what you buy next. Point at a piece to see it, click to move it.").into_iter().map(|t| (t, soft)));
            }
            let foot = if h.is_some() { if h.is_some_and(|h| h.old.is_some()) { 84.0 } else { 46.0 } } else { 82.0 };
            frame(ui, 44.0 + l.len() as f32 * 19.6 + 178.0 + foot);
            ui.text(x, 108.0, HEAD_F, 19.0, Align::Left, ink, f.map_or("Colours", |f| f.name));
            let mut y = 130.0;
            for (t, c) in &l {
                ui.text(x, y, BODY, 14.0, Align::Left, *c, t);
                y += 19.6;
            }
            let (wood, cloth) = i.as_ref().map_or((self.wood, self.cloth), |i| (i.w, i.c));
            let mut dye = None;
            for (t, on, cloths) in [("Wood", wood, false), ("Cloth and paint", cloth, true)] {
                ui.text(x, y + 14.0, BOLD, 13.0, Align::Left, ink, t);
                y += 24.0;
                let n = if cloths { CLOTHS.len() } else { WOODS.len() };
                for i in 0..n {
                    let r = rect(x + (i % 6) as f32 * 38.0, y + (i / 6) as f32 * 38.0, 32.0, 32.0);
                    if i == on {
                        ui.frame(r.inset(-4.0), 0.0, 3.0, tint(0xd9a441, 1.0));
                    }
                    ui.fill(r, ink);
                    ui.fill(r.inset(2.0), tint(if cloths { CLOTHS[i].1 } else { WOODS[i].1 }, 1.0));
                    if ui.pressed(r) {
                        dye = Some((cloths, i));
                    }
                }
                y += n.div_ceil(6) as f32 * 38.0 + 4.0;
            }
            if let Some(h) = &self.held {
                let old = h.old.is_some();
                for (n, (t, a)) in [("Turn  R", "turn"), (if old { "Put back  Esc" } else { "Stop  Esc" }, "cancel"), ("Sell  X", "sell")].into_iter().take(2 + old as usize).enumerate() {
                    let r = rect(x + (n % 2) as f32 * 92.0, y + 6.0 + (n / 2) as f32 * 40.0, if n == 1 { 136.0 } else { 86.0 }, 34.0);
                    if press(ui, r, t, 13.0, 0) {
                        act = a;
                    }
                }
            } else {
                for (n, t) in ["Wheel: turn or zoom   R: quarter turn", "Q, E: turn the room   C: cloth", "V: wood   X: sell   Z: undo"].into_iter().enumerate() {
                    ui.text(x, y + 20.0 + n as f32 * 21.0, BODY, 12.0, Align::Left, ink, t);
                }
            }
            if let Some((c, v)) = dye {
                self.tint(p, c, v);
            }
        } else {
            let mut rows: Vec<(String, String, bool)> = Vec::new();
            let title = match self.sheet {
                Side::Plans => {
                    rows.extend(PLANS.iter().enumerate().map(|(n, q)| (q.name.to_string(), format!("{} gold", thousands(self.plan_cost(n))), false)));
                    "Furnish for me"
                }
                s => {
                    let floor = s == Side::Floor;
                    let on = p.s.word(&format!("{k}.{}", if floor { "floor" } else { "wall" })).to_string();
                    let t: &[(&str, &str, u32, f32)] = if floor { &FLOORS } else { &WALLS };
                    rows.extend(t.iter().map(|q| (q.1.to_string(), if q.2 > 0 { format!("{}, charm +{}", thousands(q.2 as f64), q.3) } else { "Free".into() }, q.0 == on || on.is_empty() && q.2 == 0)));
                    if floor { "Floor" } else { "Walls" }
                }
            };
            let note = if self.sheet == Side::Plans { ui.wrap(BODY, 14.0, w, "A whole room at once. What stands here now is bought back at full price, and you can undo it.") } else { vec![] };
            frame(ui, 44.0 + note.len() as f32 * 19.6 + rows.len() as f32 * 44.0 + 54.0);
            ui.text(x, 108.0, HEAD_F, 19.0, Align::Left, ink, title);
            let mut y = 130.0;
            for t in &note {
                ui.text(x, y, BODY, 14.0, Align::Left, soft, t);
                y += 19.6;
            }
            y -= 8.0;
            let mut hit = None;
            for (n, (a, b, on)) in rows.iter().enumerate() {
                let r = rect(x, y, w, 38.0);
                if press(ui, r, "", 14.0, *on as u8) {
                    hit = Some(n);
                }
                let c = if *on { paper } else { ink };
                ui.text(r.x + 12.0, r.y + 24.0, BOLD, 14.0, Align::Left, c, a);
                ui.text(r.x + w - 12.0, r.y + 24.0, BODY, 12.5, Align::Right, c, b);
                y += 44.0;
            }
            let back = rect(x, y + 2.0, 60.0, 30.0);
            ui.text(x, y + 22.0, BOLD, 14.0, Align::Left, ink, "Back");
            ui.fill(rect(x, y + 25.0, ui.width(BOLD, 14.0, "Back"), 1.0), ink);
            if ui.pressed(back) {
                self.sheet = Side::Piece;
            }
            if let Some(n) = hit {
                if self.sheet == Side::Plans {
                    self.plan(p, n);
                } else {
                    let floor = self.sheet == Side::Floor;
                    let t: &[(&str, &str, u32, f32)] = if floor { &FLOORS } else { &WALLS };
                    let key = format!("{k}.{}", if floor { "floor" } else { "wall" });
                    let c = t[n].2 as f64 - cost(t, p.s.word(&key));
                    if gold < c {
                        p.snd("deny", None, 1.0);
                        self.say("You cannot afford that.");
                    } else {
                        self.mark(p);
                        p.s.fits(LOTS[self.l].id);
                        p.s.add("gold", -c);
                        p.s.say(&key, t[n].0);
                        p.repaint(self.l);
                        p.snd("craft", None, 1.0);
                    }
                }
            }
        }
        // below: what there is to buy
        ui.fill(dock, paper);
        ui.fill(rect(0.0, dock.y, ui.w, 3.0), ink);
        ui.fill(rect(0.0, dock.y + 41.0, ui.w, 2.0), ink);
        let mut x = 0.0;
        for (i, (_, n)) in KINDS.iter().enumerate() {
            let w = ui.width(BOLD, 14.0, n) + 32.0;
            let r = rect(x, dock.y + 3.0, w, 38.0);
            let over = ui.over(r);
            ui.fill(r, if i == self.tab { ink } else if over { tint(0xfff6dc, 1.0) } else { paper2 });
            ui.fill(rect(x + w, r.y, 2.0, 38.0), ink);
            ui.text(x + w * 0.5, r.y + 24.0, BOLD, 14.0, Align::Mid, if i == self.tab { paper } else { ink }, n);
            if ui.pressed(r) {
                self.tab = i;
            }
            x += w + 2.0;
        }
        let l: Vec<usize> = (0..FURNITURE.len()).filter(|k| FURNITURE[*k].kind == KINDS[self.tab].0).collect();
        let most = (l.len() as f32 * 126.0 + 20.0 - ui.w).max(0.0);
        let roll = &mut self.roll[self.tab];
        if dock.has(ui.mouse.pos) {
            *roll = (*roll - ui.mouse.wheel * 90.0).clamp(0.0, most);
        }
        let mut x = 14.0 - *roll;
        let mut take = None;
        ui.clip(rect(0.0, dock.y + 43.0, ui.w, dock.h - 43.0));
        for k in l {
            let f = &FURNITURE[k];
            let r = rect(x, dock.y + 51.0, 118.0, 137.0);
            if x > -118.0 && x < ui.w {
                let on = self.held.as_ref().is_some_and(|h| h.old.is_none() && h.p.k == k);
                let over = ui.over(r);
                let old = ui.fade;
                if gold < f.price as f64 {
                    ui.fade = old * 0.45;
                }
                ui.fill(r, ink);
                ui.fill(r.inset(2.0), if on { ink } else if over { tint(0xfff6dc, 1.0) } else { paper2 });
                let pic = stage.want_thing(ui, k, self.wood, self.cloth);
                ui.picture(rect(r.x + 13.0, r.y + 4.0, 92.0, 88.0), &pic, [0.0, 0.98, 1.0, 0.02], [1.0; 4]);
                let c = if on { paper } else { ink };
                let lines = ui.wrap(BOLD, 12.5, 108.0, f.name);
                for (i, t) in lines.iter().take(2).enumerate() {
                    ui.text(r.x + 59.0, r.y + if lines.len() > 1 { 103.0 } else { 109.0 } + i as f32 * 13.5, BOLD, 12.5, Align::Mid, c, t);
                }
                ui.text(r.x + 59.0, r.y + 130.0, BODY, 12.0, Align::Mid, c, &thousands(f.price as f64));
                ui.fade = old;
                if ui.pressed(r) {
                    take = Some(k);
                }
            }
            x += 126.0;
        }
        ui.unclip();
        if let Some(k) = take {
            self.take(p, k);
        }
        act
    }
}
/// Small things that stood on a piece come along when it is moved.
fn bring(l: &mut [Piece], a: &Piece, b: &Piece) {
    let f = a.def();
    if f.top <= 0.0 {
        return;
    }
    let (s, c) = (-a.r).sin_cos();
    for i in l.iter_mut().filter(|i| i.def().small && (i.y - f.top).abs() < 0.1) {
        let (dx, dz) = (i.x - a.x, i.z - a.z);
        let (u, w) = (dx * c + dz * s, -dx * s + dz * c);
        if u.abs() > f.size[0] + 0.1 || w.abs() > f.size[1] + 0.1 {
            continue;
        }
        i.x = b.x + u * b.r.cos() + w * b.r.sin();
        i.z = b.z - u * b.r.sin() + w * b.r.cos();
        i.r += b.r - a.r;
    }
}
