//! Shops of one's own. Empty houses can be rented and furnished as one likes. Goods on the shelves are sold to
//! whoever drops in while one is away doing other things.

use super::furniture::*;
use super::kinds::*;
use super::*;
use ink::paint::*;

/// One piece in a room, in the room's own measure.
#[derive(Clone, PartialEq, Debug)]
pub struct Piece {
    pub k: usize,
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub y: f32,
    pub w: usize,
    pub c: usize,
}
impl Piece {
    pub fn def(&self) -> &'static Furniture {
        &FURNITURE[self.k]
    }
}
pub fn furniture(id: &str) -> Option<usize> {
    FURNITURE.iter().position(|f| f.id == id)
}
/// What one has done with a room.
pub struct Room {
    pub lot: usize,
    pub items: Vec<Piece>,
    pub near: bool,
    /// Goods to be seen on the shelves, worked out anew when the stock changes.
    pub goods: Vec<(Vec3, f32, u32, u8)>,
    paper: Option<gl::Mesh>,
}
pub fn write_items(l: &[Piece]) -> String {
    l.iter().map(|p| format!("{},{:.3},{:.3},{:.4},{:.3},{},{}", p.def().id, p.x, p.z, p.r, p.y, p.w, p.c)).collect::<Vec<_>>().join(";")
}
pub fn read_items(t: &str) -> Vec<Piece> {
    let one = |t: &str| {
        let p: Vec<&str> = t.split(',').collect();
        let n = |i: usize| p.get(i).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite());
        Some(Piece { k: furniture(p[0])?, x: n(1)?, z: n(2)?, r: n(3)?, y: n(4)?, w: (n(5)? as usize).min(WOODS.len() - 1), c: (n(6)? as usize).min(CLOTHS.len() - 1) })
    };
    t.split(';').filter_map(one).collect()
}
impl Lot {
    pub fn at(&self, x: f32, z: f32) -> (f32, f32) {
        let (s, c) = self.ry.sin_cos();
        (self.x + x * c + z * s, self.z - x * s + z * c)
    }
    pub fn local(&self, x: f32, z: f32) -> (f32, f32) {
        let (s, c) = self.ry.sin_cos();
        let (u, w) = (x - self.x, z - self.z);
        (u * c - w * s, u * s + w * c)
    }
    pub fn ground(&self) -> f32 {
        self.y + if self.hall { 0.1 } else { 0.17 }
    }
    pub fn ceiling(&self) -> f32 {
        if self.hall { 4.35 } else { 3.62 }
    }
    pub fn has(&self, p: Vec3, m: f32) -> bool {
        let (u, w) = self.local(p.x, p.z);
        u.abs() < self.a + m && w.abs() < self.b + m
    }
}
/// Where goods stand on a shelf.
fn slot(id: &str, i: usize) -> Option<Vec3> {
    let f = i as f32;
    let (c, r) = ((i % 4) as f32, (i / 4) as f32);
    Some(match id {
        "shelf" => v3(-0.72 + c * 0.48, 0.29 + r * 0.66 + if i > 7 { 0.66 } else { 0.0 }, 0.04),
        "display" => v3(-0.6 + c * 0.4, 0.93, -0.2 + r * 0.4),
        "wallshelf" => v3(-0.45 + f * 0.3, 0.03, 0.16),
        _ => return None,
    })
}
/// Do two turned rectangles overlap?
fn cross(a: (f32, f32, f32, [f32; 2]), b: (f32, f32, f32, [f32; 2])) -> bool {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    for (p, q) in [(a, b), (b, a)] {
        let (ps, pc) = p.2.sin_cos();
        let (qs, qc) = q.2.sin_cos();
        for (ux, uz, ext) in [(pc, -ps, p.3[0]), (ps, pc, p.3[1])] {
            let d = (dx * ux + dz * uz).abs();
            let o = q.3[0] * (qc * ux - qs * uz).abs() + q.3[1] * (qs * ux + qc * uz).abs();
            if d > ext + o - 0.05 {
                return false;
            }
        }
    }
    true
}

impl Play {
    pub fn lot_key(l: usize) -> String {
        format!("lot.{}", LOTS[l].id)
    }
    /// Whether a shop is let, to oneself or to somebody else.
    pub fn taken(&self, l: usize) -> bool {
        self.s.on(&Play::lot_key(l))
    }
    pub fn tenant(&self, l: usize) -> &str {
        self.s.word(&format!("{}.owner", Play::lot_key(l)))
    }
    pub fn rents(&self, l: usize) -> bool {
        self.taken(l) && (self.net.is_none() || self.tenant(l) == self.s.name)
    }
    pub fn shop_title(&self, l: usize) -> String {
        let n = self.s.word(&format!("{}.name", Play::lot_key(l)));
        if !n.is_empty() { n.into() } else if self.rents(l) { "your shop".into() } else { format!("{}’s shop", self.tenant(l)) }
    }
    pub fn lot_at(&self, p: Vec3, m: f32) -> Option<usize> {
        LOTS.iter().position(|l| l.has(p, m))
    }
    pub fn load_rooms(&mut self) {
        self.rooms = (0..LOTS.len()).filter(|l| self.taken(*l)).map(|l| Room { lot: l, items: read_items(self.s.word(&format!("{}.items", Play::lot_key(l)))), near: false, goods: Vec::new(), paper: None }).collect();
    }
    pub fn room(&self, l: usize) -> Option<&Room> {
        self.rooms.iter().find(|r| r.lot == l)
    }
    pub fn shelf_stock(&self, l: usize) -> Vec<(String, u32)> {
        self.s.all(&format!("goods.{}.", LOTS[l].id)).filter(|g| g.1 > 0.0).map(|g| (g.0.to_string(), g.1 as u32)).collect()
    }
    pub fn shelved(&self, l: usize) -> u32 {
        self.shelf_stock(l).iter().map(|s| s.1).sum()
    }
    pub fn room_in(&self, l: usize) -> u32 {
        self.room(l).map_or(0, |r| r.items.iter().map(|i| i.def().room).sum())
    }
    /// How inviting it is: every further piece of the same kind counts a little less.
    pub fn charm(&self, l: usize) -> f32 {
        let Some(r) = self.room(l) else { return 0.0 };
        let k = Play::lot_key(l);
        let of = |t: &[(&str, &str, u32, f32)], w: &str| t.iter().find(|f| f.0 == w).map_or(0.0, |f| f.3);
        let mut seen = [0u32; FURNITURE.len()];
        let mut sum = of(&FLOORS, self.s.word(&format!("{k}.floor"))) + of(&WALLS, self.s.word(&format!("{k}.wall")));
        for i in &r.items {
            seen[i.k] += 1;
            sum += i.def().charm / (1.0 + seen[i.k] as f32 * 0.35);
        }
        sum
    }
    pub fn rent(&mut self, l: usize) -> bool {
        let c = LOTS[l].deposit as f64;
        if self.s.get("gold") < c || self.taken(l) {
            return false;
        }
        self.s.add("gold", -c);
        let k = Play::lot_key(l);
        if self.net.is_some() {
            let name = self.s.name.clone();
            self.s.say(&format!("{k}.owner"), &name);
        }
        self.s.set(&k, 1.0);
        self.s.set(&format!("{k}.markup"), 1.2);
        self.rooms.push(Room { lot: l, items: Vec::new(), near: false, goods: Vec::new(), paper: None });
        self.snd("coin", None, 1.0);
        self.snd("quest", None, 1.0);
        self.store();
        true
    }
    pub fn leave_shop(&mut self, l: usize) {
        self.lift_blocks(l);
        for (id, n) in self.shelf_stock(l) {
            self.give(&id, n as i32);
        }
        let k = Play::lot_key(l);
        let till = self.s.get(&format!("{k}.till"));
        self.s.add("gold", till);
        self.s.set(&k, 0.0);
        self.s.forget(&format!("{k}."));
        self.s.forget(&format!("goods.{}.", LOTS[l].id));
        self.rooms.retain(|r| r.lot != l);
        self.store();
    }
    /// Somebody else has rented a shop, or left it.
    pub fn let_go(&mut self, l: usize, on: bool) {
        if on && self.room(l).is_none() {
            let items = read_items(self.s.word(&format!("{}.items", Play::lot_key(l))));
            self.rooms.push(Room { lot: l, items, near: false, goods: Vec::new(), paper: None });
        } else if !on {
            self.lift_blocks(l);
            self.rooms.retain(|r| r.lot != l);
        }
    }
    /// Somebody else has moved the furniture about.
    pub fn rearranged(&mut self, l: usize) {
        let items = read_items(self.s.word(&format!("{}.items", Play::lot_key(l))));
        self.lift_blocks(l);
        if let Some(r) = self.rooms.iter_mut().find(|r| r.lot == l) {
            r.items = items;
        }
    }
    /// Buys something in somebody else's shop.
    pub fn buy_in(&mut self, l: usize, id: &str) {
        let k = format!("goods.{}.{id}", LOTS[l].id);
        let c = self.shelf_price(l, id);
        if !self.s.on(&k) || !self.pay(c) {
            return;
        }
        self.s.add(&k, -1.0);
        self.supply(id, 1);
        self.sold(l, id, c);
        self.restock(l);
        self.store();
    }
    /// Money in the till, and a line in the book.
    fn sold(&mut self, l: usize, id: &str, c: u32) {
        let k = Play::lot_key(l);
        self.s.add(&format!("{k}.till"), c as f64);
        let log = format!("{k}.log");
        let new = std::iter::once(format!("{}|{c}", item_name(id))).chain(self.s.word(&log).split(';').filter(|t| !t.is_empty()).map(String::from)).take(8).collect::<Vec<_>>().join(";");
        self.s.say(&log, &new);
    }
    fn solid(i: &Piece) -> bool {
        let f = i.def();
        !(f.flat || f.on_wall >= 0.0 || f.hang || f.small || f.step)
    }
    fn lift_blocks(&mut self, l: usize) {
        let Some(r) = self.rooms.iter_mut().find(|r| r.lot == l && r.near) else { return };
        r.near = false;
        for i in r.items.iter().filter(|i| Play::solid(i)) {
            let (x, z) = LOTS[l].at(i.x, i.z);
            self.w.solids.unblock(x, z);
        }
        self.w.ways.forget();
    }
    /// Changes the pieces in a room. All collision boxes are put up anew.
    pub fn refurnish(&mut self, l: usize, change: impl FnOnce(&mut Vec<Piece>)) {
        self.lift_blocks(l);
        let Some(r) = self.rooms.iter_mut().find(|r| r.lot == l) else { return };
        change(&mut r.items);
        let t = write_items(&r.items);
        self.s.say(&format!("{}.items", Play::lot_key(l)), &t);
    }
    pub fn repaint(&mut self, l: usize) {
        if let Some(r) = self.rooms.iter_mut().find(|r| r.lot == l) {
            r.paper = None;
            r.near = false;
        }
    }
    /// Why a piece cannot stand here, or nothing if it can.
    pub fn blocked_by(&self, l: usize, k: usize, x: f32, z: f32, r: f32, y: f32, skip: Option<usize>) -> Option<&'static str> {
        let (f, lot) = (&FURNITURE[k], &LOTS[l]);
        let (s, c) = (r.sin().abs(), r.cos().abs());
        let (ex, ez) = (f.size[0] * c + f.size[1] * s, f.size[0] * s + f.size[1] * c);
        let wall = f.on_wall >= 0.0;
        if !wall && (x.abs() + ex > lot.a + 0.06 || z.abs() + ez > lot.b + 0.06) {
            return Some("It does not fit inside.");
        }
        if !f.flat && !f.hang && !wall && !f.small && x.abs() - ex < 0.85 && z + ez > lot.b - 1.1 {
            return Some("Keep the doorway clear.");
        }
        for (n, i) in self.room(l)?.items.iter().enumerate() {
            let q = i.def();
            if Some(n) == skip || f.flat || q.flat || f.hang != q.hang || f.small != q.small || wall != (q.on_wall >= 0.0) {
                continue;
            }
            if wall {
                let along = ((i.x - x) * r.cos() - (i.z - z) * r.sin()).abs();
                if turn(r, i.r).abs() < 0.1 && along < f.size[0] + q.size[0] - 0.03 && (i.y - y).abs() < f.high + q.high - 0.05 {
                    return Some("Something hangs there already.");
                }
                continue;
            }
            if f.small && (i.y - y).abs() > 0.2 {
                continue;
            }
            if cross((x, z, r, f.size), (i.x, i.z, i.r, q.size)) {
                return Some("Something stands there already.");
            }
        }
        None
    }
    pub fn shelf_price(&self, l: usize, id: &str) -> u32 {
        let base = if price(id) > 0 { price(id) as f32 * 0.85 } else { worth(id) as f32 * 1.3 };
        ((base * self.s.f(&format!("{}.markup", Play::lot_key(l)))).round() as u32).max(1)
    }
    pub fn shelve(&mut self, l: usize, id: &str, n: u32) -> u32 {
        let q = n.min(self.s.have(id)).min(self.room_in(l).saturating_sub(self.shelved(l)));
        if q > 0 {
            self.give(id, -(q as i32));
            self.s.add(&format!("goods.{}.{id}", LOTS[l].id), q as f64);
            self.restock(l);
            self.store();
        }
        q
    }
    pub fn unshelve(&mut self, l: usize, id: &str) {
        let k = format!("goods.{}.{id}", LOTS[l].id);
        let n = self.s.u(&k);
        self.s.set(&k, 0.0);
        self.give(id, n as i32);
        self.restock(l);
        self.store();
    }
    /// Puts what is in stock where it can be seen.
    pub fn restock(&mut self, l: usize) {
        let mut all: Vec<String> = Vec::new();
        for (id, n) in self.shelf_stock(l) {
            all.extend(std::iter::repeat_n(id, n.min(6) as usize));
        }
        let full = (0.3 + self.shelved(l) as f32 / self.room_in(l).max(1) as f32).min(1.0);
        let Some(r) = self.rooms.iter_mut().find(|r| r.lot == l) else { return };
        r.goods.clear();
        if all.is_empty() {
            return;
        }
        let lot = &LOTS[l];
        let racks: Vec<&Piece> = r.items.iter().filter(|i| slot(i.def().id, 0).is_some()).collect();
        for (n, i) in racks.iter().enumerate() {
            let room = i.def().room as usize;
            for g in 0..(room as f32 * full).ceil() as usize {
                let Some(p) = slot(i.def().id, (g * 5 + n) % room) else { continue };
                let id = &all[(g * racks.len() + n * 5) % all.len()];
                let q = Quat::axis(Vec3::Y, i.r).rot(p) + v3(i.x, i.y, i.z);
                let (x, z) = lot.at(q.x, q.z);
                let (c, kind) = match item(id) {
                    Some(it) if it.uses || it.kind == "potion" => (it.colour, 1),
                    Some(it) if matches!(it.kind, "ore" | "gem" | "stone" | "horn") => (it.colour, 2),
                    Some(it) => (it.colour, 0),
                    None => (0xc9a45a, 2),
                };
                r.goods.push((v3(x, lot.ground() + q.y, z), lot.ry + g as f32 * 1.7, c, kind));
            }
        }
    }
    /// Customers look in. How inviting it is decides how many, and the prices how many buy.
    pub fn shops_hour(&mut self) {
        for l in 0..LOTS.len() {
            let k = Play::lot_key(l);
            if !self.taken(l) || !self.room(l).is_some_and(|r| r.items.iter().any(|i| matches!(i.def().id, "counter" | "corner"))) {
                continue;
            }
            let kinds = self.shelf_stock(l).len();
            if kinds == 0 {
                continue;
            }
            let guests = if LOTS[l].city == "empire" { 1.6 } else { 0.9 } + self.charm(l) * 0.07 + (kinds as f32 * 0.22).min(2.0) - if self.night > 0.6 { 1.2 } else { 0.0 };
            let markup = self.s.f(&format!("{k}.markup"));
            let (mut sum, mut n, mut i) = (0, 0, 0.0);
            while i < guests {
                if self.rng.f() > guests - i {
                    break;
                }
                i += 1.0;
                let have = self.shelf_stock(l);
                if have.is_empty() {
                    break;
                }
                let id = have[self.rng.below(have.len())].0.clone();
                let c = self.shelf_price(l, &id);
                let rich = if c > 20000 { 0.12 } else if c > 2000 { 0.35 } else { 1.0 };
                if self.rng.f() > (1.55 - markup * 0.62).clamp(0.06, 0.95) * rich {
                    continue;
                }
                self.s.add(&format!("goods.{}.{id}", LOTS[l].id), -1.0);
                self.sold(l, &id, c);
                sum += c;
                n += 1;
            }
            if n > 0 {
                self.restock(l);
                if self.lot_at(self.men[0].pos, 0.4) == Some(l) {
                    self.snd("coin", None, 1.0);
                    self.tell(format!("{}: +{} gold in the till.", if n == 1 { "A customer buys something".into() } else { format!("{n} customers buy something") }, thousands(sum as f64)));
                }
            }
        }
    }
    /// Rent is due every day, from the till first. Three days in debt and the locks are changed.
    pub fn shops_day(&mut self) {
        for l in 0..LOTS.len() {
            if !self.rents(l) {
                continue;
            }
            let k = Play::lot_key(l);
            let mut r = LOTS[l].rent as f64;
            for from in [format!("{k}.till"), "gold".into()] {
                let a = self.s.get(&from).min(r).max(0.0);
                self.s.add(&from, -a);
                r -= a;
            }
            if r <= 0.0 {
                self.s.set(&format!("{k}.debt"), 0.0);
                continue;
            }
            let d = self.s.add(&format!("{k}.debt"), 1.0);
            let name = self.shop_title(l);
            if d >= 3.0 {
                self.s.set(&format!("{k}.till"), 0.0);
                self.leave_shop(l);
                self.notice("Evicted", &[format!("The landlord has changed the locks on {name}."), "Your goods were left on the steps.".into()]);
            } else {
                self.tell(format!("You could not pay the rent for {name}. {} days left.", 3 - d as i32));
            }
        }
    }
    pub fn shops_update(&mut self) {
        let p = self.men[0].pos;
        for n in 0..self.rooms.len() {
            let l = self.rooms[n].lot;
            let lot = &LOTS[l];
            let near = (v3(lot.x, 0., lot.z) - p).flat() < 90.0;
            if near == self.rooms[n].near {
                continue;
            }
            if !near {
                self.lift_blocks(l);
                self.rooms[n].paper = None;
                continue;
            }
            for i in self.rooms[n].items.iter().filter(|i| Play::solid(i)) {
                let (x, z) = lot.at(i.x, i.z);
                let (s, c) = ((lot.ry + i.r).sin().abs(), (lot.ry + i.r).cos().abs());
                let f = i.def();
                self.w.solids.block(Block { x, z, a: f.size[0] * c + f.size[1] * s, b: f.size[0] * s + f.size[1] * c, h: 2.0, round: false });
            }
            self.w.ways.forget();
            let k = Play::lot_key(l);
            let (floor, wall) = (self.s.word(&format!("{k}.floor")).to_string(), self.s.word(&format!("{k}.wall")).to_string());
            self.rooms[n].paper = lining(lot, &floor, &wall);
            self.rooms[n].near = true;
            self.restock(l);
        }
    }
    /// Lamps and hearths among the furniture.
    pub fn room_lights(&self) -> impl Iterator<Item = (Vec3, bool)> + '_ {
        self.rooms.iter().filter(|r| r.near).flat_map(|r| r.items.iter().map(move |i| (r.lot, i))).filter_map(|(l, i)| {
            let (f, lot) = (i.def(), &LOTS[l]);
            let (x, z) = lot.at(i.x, i.z);
            let y = lot.ground() + i.y;
            if f.fire >= 0.0 || f.id == "forge" {
                Some((v3(x, y + f.fire.max(0.9), z), true))
            } else {
                (f.lamp >= 0.0).then(|| {
                    let o = Vec3::heading(lot.ry + i.r) * if f.on_wall >= 0.0 { 0.3 } else { 0.0 };
                    (v3(x + o.x, y + f.lamp, z + o.z), false)
                })
            }
        })
    }
    pub fn draw_rooms<'a>(&'a self, s: &mut Scene<'a>, eye: Vec3) {
        for r in self.rooms.iter().filter(|r| r.near) {
            let lot = &LOTS[r.lot];
            if (v3(lot.x, 0., lot.z) - eye).flat() > 70.0 {
                continue;
            }
            let show = self.showing.as_ref();
            for (n, i) in r.items.iter().enumerate() {
                if show.is_some_and(|q| q.lifted == Some(n)) {
                    continue;
                }
                let (x, z) = lot.at(i.x, i.z);
                let p = v3(x, lot.ground() + i.y, z);
                let light = if show.is_some_and(|q| q.over == Some(n)) { [1.0, 0.94, 0.72, 0.28] } else { [0.0; 4] };
                self.a.home(s, i.k, i.w, i.c, Mat4::trs(p, Quat::axis(Vec3::Y, lot.ry + i.r), Vec3::ONE), p, light);
            }
            if let Some(h) = show.and_then(|q| q.held.as_ref()) {
                self.a.home(s, h.k, h.w, h.c, Mat4::trs(h.at, Quat::axis(Vec3::Y, h.yaw), Vec3::ONE), h.at, if h.ok { [0.72, 1.0, 0.68, 0.25] } else { [1.0, 0.45, 0.38, 0.45] });
            }
            for (p, yaw, c, kind) in &r.goods {
                self.a.ware(s, *kind, hex(*c), Mat4::trs(*p, Quat::axis(Vec3::Y, *yaw), Vec3::ONE), *p);
            }
            if let Some(m) = &r.paper {
                s.figures.push(Figure { contact: [[0.;4];4], shadow_mesh: None, mesh: m, bones: vec![Mat4::ID], face: Some(self.a.skins()), mood: [1.0, 1.0, 0.0, 0.0], flash: [0.0; 4], centre: v3(lot.x, lot.y + 1.5, lot.z), radius: 9.0 });
            }
        }
    }
}
pub fn thousands(n: f64) -> String {
    let t = format!("{}", n.round().abs() as u64);
    let mut o = String::new();
    for (i, c) in t.chars().enumerate() {
        if i > 0 && (t.len() - i) % 3 == 0 {
            o.push(',');
        }
        o.push(c);
    }
    if n < -0.5 { format!("-{o}") } else { o }
}
const PATTERNS: [&str; 13] = ["oak", "dark", "parquet", "tile", "stone", "tatami", "cream", "panel", "damask", "forest", "stripe", "paper", "brick"];
/// New floor and new wallpaper: squares of two metres, cut at the edges.
fn lining(lot: &Lot, floor: &str, wall: &str) -> Option<gl::Mesh> {
    let mut v: Vec<SkinVert> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let mut sheet = |id: &str, o: Vec3, a: Vec3, b: Vec3, w: f32, h: f32, th: f32| {
        let Some(n) = PATTERNS.iter().position(|p| *p == id) else { return };
        let (cu, cv) = ((n % 4) as f32 * 0.25, (n / 4) as f32 * 0.25);
        let normal = a.cross(b).norm();
        let mut y = 0.0;
        while y < h - 0.01 {
            let y1 = (y + th).min(h);
            let mut x = 0.0;
            while x < w - 0.01 {
                let x1 = (x + 2.0).min(w);
                let n0 = v.len() as u32;
                for (px, py) in [(x, y), (x1, y), (x1, y1), (x, y1)] {
                    let q = o + a * px + b * py;
                    let (wx, wz) = lot.at(q.x, q.z);
                    let nn = Quat::axis(Vec3::Y, lot.ry).rot(normal);
                    let (fx, fy) = ((px - x) / 2.0, (py - y) / th);
                    let uv = [cu + 0.002 + fx * 0.246, cv + 0.002 + (1.0 - fy) * 0.246];
                    v.push(SkinVert { v: vert(v3(wx, q.y, wz), nn, Rgb(255, 255, 255), mat::PICTURE, 5), bones: [0; 4], weights: [255, 0, 0, 0], uv });
                }
                idx.extend([n0, n0 + 1, n0 + 2, n0, n0 + 2, n0 + 3]);
                x = x1;
            }
            y = y1;
        }
    };
    let (a, b, g) = (lot.a + 0.12, lot.b + 0.12, lot.ground() - 0.1);
    sheet(floor, v3(-a, g + 0.112, b), v3(1., 0., 0.), v3(0., 0., -1.), a * 2.0, b * 2.0, 2.0);
    let h = if lot.hall { 3.3 } else { 3.2 };
    let (a, b, g) = (lot.a + 0.03, lot.b + 0.03, g + 0.1);
    sheet(wall, v3(-a, g, -b), v3(1., 0., 0.), Vec3::Y, a * 2.0, h, h);
    sheet(wall, v3(-a, g, b), v3(0., 0., -1.), Vec3::Y, b * 2.0, h, h);
    sheet(wall, v3(a, g, -b), v3(0., 0., 1.), Vec3::Y, b * 2.0, h, h);
    (!idx.is_empty()).then(|| gl::Mesh::new(&v, &idx, &SKINNED))
}
/// All floors and wallpapers on one sheet, four by four.
pub fn paint_skins() -> gl::Texture {
    const N: f32 = 256.0;
    let mut c = Canvas::new(1024, 1024);
    let bar = |x: f32, y: f32, w: f32, h: f32| [Seg::To(x, y), Seg::Line(x + w, y), Seg::Line(x + w, y + h), Seg::Line(x, y + h)];
    let rnd = |i: f32| ((i * 127.1).sin() * 43758.547).fract().abs();
    for (n, id) in PATTERNS.iter().enumerate() {
        c.origin = [(n % 4) as f32 * N, (n / 4) as f32 * N];
        c.clip(&bar(0., 0., N, N));
        let mut fill = |x: f32, y: f32, w: f32, h: f32, t: Rgb, a: f32| c.fill(&bar(x, y, w, h), Fill::Flat(t, a));
        let ink = hex(0x2a1c1c);
        macro_rules! grain {
            ($x:expr, $y:expr, $w:expr, $h:expr, $c:expr, $s:expr) => {{
                let (x, y, w, h, s): (f32, f32, f32, f32, f32) = ($x, $y, $w, $h, $s);
                fill(x, y, w, h, $c, 1.0);
                for i in 0..5 {
                    let o = rnd(s * 3.0 + i as f32) * w.min(h);
                    if w > h { fill(x, y + o, w, 1.0, ink, 0.14) } else { fill(x + o, y, 1.0, h, ink, 0.14) }
                }
                fill(x, y, w, 1.2, ink, 0.5);
                fill(x, y, 1.2, h, ink, 0.5);
            }};
        }
        macro_rules! low {
            ($a:expr, $b:expr) => {{
                fill(0., 175., N, 81., hex($a), 1.0);
                for i in 0..4 {
                    let x = i as f32 * 64.0 + 8.0;
                    fill(x, 188., 48., 54., hex($b), 1.0);
                    fill(x + 3., 191., 42., 48., hex($a), 1.0);
                }
                fill(0., 170., N, 7., hex($b), 1.0);
                fill(0., 249., N, 7., hex($b), 1.0);
            }};
        }
        match *id {
            "oak" | "dark" => {
                let b = hex(if *id == "oak" { 0xb3804f } else { 0x5f4034 });
                for r in 0..8 {
                    let o = ((r * 197) % 512) as f32 / 2.0;
                    for s in [-1.0, 0.0] {
                        grain!(r as f32 * 32.0, o + s * N, 32.0, N, b.lit(0.9 + rnd(r as f32 + s) * 0.22), r as f32 * 9.0 + s);
                    }
                }
            }
            "parquet" => {
                for i in 0..4 {
                    for j in 0..4 {
                        for k in 0..4 {
                            let (x, y, q) = (i as f32 * 64.0, j as f32 * 64.0, k as f32 * 16.0);
                            let t = 0.86 + rnd((i * 9 + j * 5 + k) as f32) * 0.28;
                            if (i + j) % 2 == 1 { grain!(x + q, y, 16.0, 64.0, hex(0xa8713f).lit(t), (i + j * 4 + k * 16) as f32) } else { grain!(x, y + q, 64.0, 16.0, hex(0xb98550).lit(t), (i + j * 4 + k * 16 + 99) as f32) }
                        }
                    }
                }
            }
            "tile" => {
                for i in 0..4 {
                    for j in 0..4 {
                        let (x, y) = (i as f32 * 64.0, j as f32 * 64.0);
                        fill(x, y, 64., 64., hex(0x5a4a50), 1.0);
                        fill(x + 1., y + 1., 62., 62., if (i + j) % 2 == 1 { hex(0xe9e2d4).lit(0.95 + rnd((i + j * 4) as f32) * 0.07) } else { hex(0x4a4d62).lit(0.92 + rnd((i * 3 + j) as f32) * 0.16) }, 1.0);
                    }
                }
            }
            "stone" => {
                fill(0., 0., N, N, hex(0x6e6872), 1.0);
                for i in 0..3 {
                    for j in -1..4 {
                        fill(i as f32 * 85.3 + 2.5, j as f32 * 85.3 + (i % 2) as f32 * 42.0 + 2.5, 80., 80., hex(0xa39a94).lit(0.86 + rnd((i * 5 + (j + 3) % 3 * 2) as f32) * 0.24), 1.0);
                    }
                }
            }
            "tatami" => {
                for s in 0..2 {
                    let x = s as f32 * 128.0;
                    fill(x, 0., 128., N, hex(if s == 1 { 0xc9bd83 } else { 0xd2c78f }), 1.0);
                    for i in 0..42 {
                        fill(x + i as f32 * 3.0, 0., 0.8, N, hex(0x6e6432), 0.35);
                    }
                    fill(x, 0., 6.5, N, hex(0x3a4a3a), 1.0);
                    fill(x + 121.5, 0., 6.5, N, hex(0x3a4a3a), 1.0);
                }
            }
            "cream" => {
                fill(0., 0., N, N, hex(0xefe2c6), 1.0);
                low!(0x8a6349, 0x6b4538);
            }
            "panel" => {
                for i in 0..4 {
                    let x = i as f32 * 64.0;
                    grain!(x, 0., 64., N, hex(0x8a6040).lit(0.92 + rnd(i as f32) * 0.14), i as f32 * 7.0);
                    for (y, h) in [(15., 135.), (170., 70.)] {
                        fill(x + 9., y, 46., h, ink, 0.5);
                        fill(x + 11.5, y + 2.5, 41., h - 5., hex(0x8a6040).lit(1.02), 1.0);
                    }
                }
            }
            "damask" | "forest" => {
                let a = hex(if *id == "damask" { 0x7c2c38 } else { 0x35584a });
                fill(0., 0., N, N, a, 1.0);
                let o = c.origin;
                for i in 0..4 {
                    for j in 0..5 {
                        c.origin = [o[0] + i as f32 * 64.0 + 32.0, o[1] + j as f32 * 64.0 + (i % 2) as f32 * 32.0 - 5.0];
                        for s in [-1.0f32, 1.0] {
                            c.fill(&[Seg::To(0., -23.), Seg::Cubic(s * 17., -13., s * 17., 6., 0., 22.), Seg::Cubic(s * 7., 5., s * 6., -7., 0., -23.)], Fill::Flat(a.lit(1.34), 1.0));
                            c.fill(&ellipse(s * 17., 12., 3.5, 8.), Fill::Flat(a.lit(1.34), 1.0));
                        }
                    }
                }
                c.origin = o;
                let mut fill = |x: f32, y: f32, w: f32, h: f32, t: Rgb, a: f32| c.fill(&bar(x, y, w, h), Fill::Flat(t, a));
                let (p, q) = if *id == "damask" { (0x4a2a28, 0x33201f) } else { (0x5a3f30, 0x33201f) };
                fill(0., 175., N, 81., hex(p), 1.0);
                for i in 0..4 {
                    let x = i as f32 * 64.0 + 8.0;
                    fill(x, 188., 48., 54., hex(q), 1.0);
                    fill(x + 3., 191., 42., 48., hex(p), 1.0);
                }
                fill(0., 170., N, 7., hex(q), 1.0);
                fill(0., 249., N, 7., hex(q), 1.0);
            }
            "stripe" => {
                for i in 0..8 {
                    fill(i as f32 * 32.0, 0., 32., N, hex(if i % 2 == 1 { 0xc9d4e2 } else { 0x5b7396 }), 1.0);
                }
                for i in 0..8 {
                    fill(i as f32 * 32.0 - 1.0, 0., 2., N, hex(0xd9a94a), 1.0);
                }
                low!(0xefe6d6, 0xcfc4b4);
            }
            "paper" => {
                fill(0., 0., N, N, hex(0xf4ecd8), 1.0);
                for i in 0..5 {
                    let x = i as f32 * 64.0;
                    fill(x - 1.75, 0., 3.5, N, hex(0x4a3028), 1.0);
                    fill(0., x - 11.75, N, 3.5, hex(0x4a3028), 1.0);
                }
                for x in [0., 128., 256.] {
                    fill(x - 4.5, 0., 9., N, hex(0x4a3028), 1.0);
                }
                fill(0., 210., N, 46., hex(0x5b3a2f), 1.0);
            }
            _ => {
                fill(0., 0., N, N, hex(0xb8a898), 1.0);
                for r in 0..12 {
                    for i in -1..5 {
                        fill(i as f32 * 64.0 + (r % 2) as f32 * 32.0 + 1.5, r as f32 * 21.33 + 1.5, 60.5, 18.5, hex(0xa85a45).lit(0.8 + rnd((r * 7 + (i + 5) % 5) as f32) * 0.36), 1.0);
                    }
                }
            }
        }
        c.unclip();
    }
    gl::Texture::new(1024, 1024, gl::Kind::Rgba8, Some(&c.px), true, true)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rooms_are_remembered() {
        let l = vec![Piece { k: 3, x: 1.25, z: -2.0, r: PI, y: -1.0, w: 2, c: 4 }, Piece { k: 0, x: 0.0, z: 0.5, r: 0.0, y: 0.0, w: 0, c: 0 }];
        let m = read_items(&write_items(&l));
        assert_eq!((m.len(), m[0].k, m[0].w, m[1].z), (2, 3, 2, 0.5));
        assert!(read_items("nonsense,1;;counter,NaN,2,3,4,5,6;counter").is_empty());
    }
}
