//! The map in the corner and the map of the whole world. Both are painted in the background from the same ground
//! that one walks on.

use super::depths::*;
use super::foes::Sort;
use super::folk;
use super::*;
use crate::ui::{BOLD, HEAD_F};
use crate::world::ground::colour;
use crate::world::map::Hill;
use ink::ui::*;
use std::collections::HashSet;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

const PEAK_NAMES: [&str; 8] = ["Isryn · SS", "Rauk · SS", "Lumi · S", "Vesper · SSS", "Aurelion · SSS", "Thalassa · S", "Brack · S", "Zephyrine · SS"];
const SEA: u32 = 0x218fa9;
/// The painted world, and pieces of it close up.
const WHOLE: usize = 1536;
const TILE_M: f64 = 130.0;
const TILE_PX: usize = 200;
/// From this close on the great map shows those pieces instead of the painted world.
const CLOSE: f32 = 5.0;
/// The map in the corner is cut out of a sheet: points to a side, and metres to each of them. The sheet reaches further
/// than one sees, so that a new one is only needed now and then. It is laid out in the background and sent to the card a
/// few rows at a time, into the one of two that is not shown: a picture that is made anew under the driver's hands makes
/// it wait for everything it has not drawn yet, and that was felt at every other step.
const SHEET: usize = 512;
const SHEET_M: f32 = 0.4;
const SHEETS: [&str; 2] = ["dial 0", "dial 1"];
const ROWS: usize = 48;
/// Signs from here on are for floors of dungeons.
const FLOORS: usize = 10000;
/// How far from the middle of a sheet one goes before the next is laid, and how far it is worth showing.
const ONWARD: f32 = 18.0;
const EDGE_OF_SHEET: f32 = SHEET as f32 * SHEET_M * 0.5 - DIAL_R / DIAL_K;
/// Radius of the map in the corner, and pixels for each metre on it.
pub const DIAL_R: f32 = 78.0;
const DIAL_K: f32 = 1.25;

enum Made {
    Whole(Vec<u8>),
    Tile((i32, i32), Vec<[u8; 3]>),
}
/// What the map is painted from: the ground itself, everything that was built on it and the trees that stand there.
#[derive(Default)]
pub struct Paint {
    solids: Solids,
    city: Vec<[f32; 2]>,
    /// The houses that people have built since.
    homes: std::sync::Mutex<Vec<Block>>,
}
/// A painted piece of the world, shared with whoever cuts the map in the corner out of it.
type Piece = Arc<Vec<[u8; 3]>>;
/// What a sheet is laid out from.
enum Under {
    World(HashMap<(i32, i32), Piece>),
    /// Which kind of dungeon, and what has been seen of it.
    Floor(usize, Vec<Vec<bool>>),
    Stairs,
}
/// A sheet for the map in the corner: its middle and its points.
struct Laid {
    at: [f32; 2],
    px: Vec<u8>,
}
/// Which sheet to show, and where its middle is.
pub type Sheet = (&'static str, [f32; 2]);
pub struct Atlas {
    paint: Arc<Paint>,
    /// Which of the houses people have built are on it.
    homes: u64,
    ask: Sender<(i32, i32)>,
    made: Receiver<Made>,
    lay: Sender<([f32; 2], Under)>,
    laid: Receiver<Laid>,
    /// What was ordered last, what is on its way to the card with how many rows are there, and what is shown.
    ordered: Option<([f32; 2], usize)>,
    coming: Option<(Laid, usize)>,
    pub sheet: Option<Sheet>,
    asked: HashSet<(i32, i32)>,
    tiles: HashMap<(i32, i32), Piece>,
    /// Which of them have been made into pictures for the great map, and which of them it shows just now.
    shown: HashSet<(i32, i32)>,
    view: Option<[i32; 4]>,
    /// What the great map shows: middle and how much closer than all of it.
    pub at: [f32; 2],
    pub zoom: f32,
    grip: Option<([f32; 2], f32)>,
    /// Which state of the chart the paper over it was painted from.
    paper: u32,
}
fn frontier(x: f64, z: f64) -> f64 {
    // the nearest place where the land is another, looked for in a few steps
    let me = realm_at(x, z);
    for r in [6.0, 14.0, 26.0, 42.0, 62.0, 84.0] {
        for i in 0..8 {
            let (s, c) = (i as f64 * 0.785398).sin_cos();
            if realm_at(x + s * r, z + c * r) != me {
                return r;
            }
        }
    }
    999.0
}
fn land_colour(r: Realm) -> Rgb {
    hex(match r {
        Realm::Empire => 0xa93a3f,
        Realm::Elf => 0x1f7f74,
        Realm::Beast => 0xb9641f,
        Realm::Dwarf => 0xa96036,
        Realm::Human => 0x3a62a8,
    })
}
/// What the streets of a town are laid with.
fn paving(s: &lore::places::Seat) -> Rgb {
    hex(match s.realm {
        Realm::Elf => 0xd6dbe0,
        Realm::Beast => 0xcf9a68,
        Realm::Human => 0xb9b6ae,
        Realm::Dwarf => 0xa89c93,
        _ => 0xc2b49e,
    })
}
/// The way under one's feet, if there is one: its colour, and how far it is to its edge. Below nought is on it.
fn way(x: f64, z: f64) -> (f32, Rgb) {
    if in_city(x as f32, z as f32, 0.0) {
        return (street(x as f32, z as f32), hex(0xc2b49e));
    }
    if let Some((s, d)) = seat_at(x, z) {
        return (d as f32, paving(s));
    }
    (road(x, z) as f32 - 3.4, hex(0xdcb585))
}
const EDGE: u32 = 0x6b4a36;
impl Paint {
    pub fn new(solids: &Solids, city: &[[f32; 2]]) -> Paint {
        Paint { solids: solids.plan(), city: city.to_vec(), homes: Default::default() }
    }
    /// The whole continent as painted paper.
    fn whole(&self) -> Vec<u8> {
        let n = WHOLE;
        let at = |i: usize| (i as f64 + 0.5) / n as f64 * SIZE - SIZE / 2.0;
        let mut h = vec![0f32; n * n];
        for j in 0..n {
            for i in 0..n {
                h[j * n + i] = soil(at(i) as f32, at(j) as f32);
            }
        }
        let mut px = vec![255u8; n * n * 4];
        let sea = hex(SEA);
        let mut dice = Rng::new(7);
        for j in 0..n {
            for i in 0..n {
                let (x, z) = (at(i), at(j));
                let y = h[j * n + i];
                let mut c = if y < WATER {
                    if y > WATER - 1.1 { sea.lit(1.2) } else { sea }
                } else {
                    let q = h[(j + 3).min(n - 1) * n + (i + 3).min(n - 1)];
                    colour(x, z, y as f64).lit((1.0 - (q - y) * 0.04).clamp(0.6, 1.28))
                };
                if shore(x, z) >= 0.0 {
                    let (d, stone) = way(x, z);
                    if y >= WATER && d > 4.0 && y < 44.0 && dice.f() < crate::world::flora::thicket(x, z) * 0.8 && flats(x, z).iter().all(|f| (x - f.x).hypot(z - f.z) > f.r) {
                        c = c.mix(hex(0x2f4a3a), 0.34);
                    }
                    let r = realm_at(x, z);
                    let near = if x > 560.0 { frontier(x, z) } else { 999.0 };
                    let k = (1.0 - near as f32 / 95.0).clamp(0.0, 1.0).powf(1.6);
                    if y >= WATER { c = c.mix(land_colour(r), if r == Realm::Empire { 0.07 } else { 0.2 } + 0.42 * k); }
                    // from so far away a road is drawn wider than it is, and a street as it is
                    let town = in_city(x as f32, z as f32, 0.0) || seat_at(x, z).is_some();
                    let wide = if town { 0.6 } else { 1.9 };
                    if d < wide + 3.6 && y >= WATER {
                        c = c.mix(hex(EDGE), ease(wide + 3.8, wide + 1.6, d) * if town { 0.5 } else { 1.0 }).mix(if town { stone.lit(1.08) } else { hex(0xeccb98) }, ease(wide + 1.2, wide, d));
                    }
                }
                px[(j * n + i) * 4..][..3].copy_from_slice(&[c.0, c.1, c.2]);
            }
        }
        // the lines between the lands
        let mut edge = Vec::new();
        for j in 0..n - 1 {
            for i in (n * 6 / 10)..n - 1 {
                let (x, z) = (at(i), at(j));
                if shore(x, z) > 0.0 && (realm_at(x, z) != realm_at(at(i + 1), z) || realm_at(x, z) != realm_at(x, at(j + 1))) {
                    edge.push((i as i32, j as i32));
                }
            }
        }
        for (r, c) in [(4i32, hex(0x241d2e)), (1, hex(0xffe9a8))] {
            for (i, j) in &edge {
                for (a, b) in (-r..=r).flat_map(|a| (-r..=r).map(move |b| (a, b))).filter(|(a, b)| a * a + b * b <= r * r + 1) {
                    let (u, v) = (i + a, j + b);
                    if u >= 0 && v >= 0 && (u as usize) < n && (v as usize) < n {
                        px[(v as usize * n + u as usize) * 4..][..3].copy_from_slice(&[c.0, c.1, c.2]);
                    }
                }
            }
        }
        let k = n as f32 / SIZE as f32;
        for w in self.solids.all().filter(|w| w.x < DEPTH && w.a.min(w.b) > 1.15) {
            let f = |v: f32| ((v + SIZE as f32 / 2.0) * k).max(0.0) as usize;
            for j in f(w.z - w.b)..(f(w.z + w.b) + 1).min(n) {
                for i in f(w.x - w.a)..(f(w.x + w.a) + 1).min(n) {
                    px[(j * n + i) * 4..][..3].copy_from_slice(&[0x5b, 0x3a, 0x35]);
                }
            }
        }
        px
    }
    /// A square piece of the world close up, with houses, streets and trees: where it begins, how many metres there
    /// are to its side and how many points.
    pub fn piece(&self, x0: f64, z0: f64, side: f64, n: usize) -> Vec<[u8; 3]> {
        let k = side / n as f64;
        let mut px = vec![Rgb(0, 0, 0); n * n];
        let mut h = vec![0f64; (n + 1) * (n + 1)];
        for j in 0..=n {
            for i in 0..=n {
                h[j * (n + 1) + i] = soil64(x0 + i as f64 * k, z0 + j as f64 * k);
            }
        }
        let soft = (k as f32 * 0.7).max(0.3);
        for j in 0..n {
            for i in 0..n {
                let (x, z) = (x0 + (i as f64 + 0.5) * k, z0 + (j as f64 + 0.5) * k);
                let y = h[j * (n + 1) + i];
                let (fx, fz) = (x as f32, z as f32);
                let mut c = if y < WATER as f64 {
                    hex(SEA).lit(if y > WATER as f64 - 1.1 { 1.16 } else { 1.0 })
                } else {
                    // the light comes from the north-west, and slopes show
                    let fall = (h[(j + 1) * (n + 1) + i + 1] - y) / (k * 1.414);
                    colour(x, z, y).lit((1.0 - fall as f32 * 0.55).clamp(0.62, 1.3))
                };
                if y >= WATER as f64 - 0.3 {
                    let (d, stone) = way(x, z);
                    c = c.mix(hex(EDGE), 0.62 * ease(1.3 + soft, 0.5 + soft * 0.5, d)).mix(stone, ease(soft, -soft, d));
                    if self.solids.paved(fx, fz, 0.0) {
                        c = c.mix(hex(0xc2b49e), 0.8);
                    }
                }
                if room_at(fx, fz).is_some() {
                    c = hex(0xc4a988);
                }
                if (x > 400.0 || x < -300.0) && shore(x, z) > 0.0 {
                    // where one land ends and the next begins
                    let (me, r) = (realm_at(x, z), (k * 1.5).max(1.1));
                    if realm_at(x + r, z) != me || realm_at(x, z + r) != me {
                        c = c.mix(hex(0xffe9a8), 0.75);
                    }
                }
                px[j * n + i] = c;
            }
        }
        let (x1, z1) = (x0 + side, z0 + side);
        let disc = |px: &mut Vec<Rgb>, x: f32, z: f32, r: f32, paint: &dyn Fn(f32, f32, Rgb) -> Rgb| {
            let f = |v: f64| (v / k).floor().clamp(0.0, n as f64) as usize;
            for j in f(z as f64 - r as f64 - z0)..f(z as f64 + r as f64 - z0 + k).min(n) {
                for i in f(x as f64 - r as f64 - x0)..f(x as f64 + r as f64 - x0 + k).min(n) {
                    let (u, v) = ((x0 + (i as f64 + 0.5) * k) as f32 - x, (z0 + (j as f64 + 0.5) * k) as f32 - z);
                    if u.hypot(v) < r {
                        px[j * n + i] = paint(u / r, v / r, px[j * n + i]);
                    }
                }
            }
        };
        // streets and squares that people have laid
        let near = |b: &&Block| { let r = 6.0 + b.a.max(b.b) as f64; (b.x as f64) > x0 - r && (b.x as f64) < x1 + r && (b.z as f64) > z0 - r && (b.z as f64) < z1 + r };
        let homes: Vec<Block> = self.homes.lock().unwrap().iter().filter(near).copied().collect();
        for w in homes.iter().filter(|b| b.h <= 0.0) {
            let laid = |c: Rgb| c.mix(hex(if w.h < 0.0 { 0xdcb585 } else { 0xc2b49e }), 0.8);
            disc(&mut px, w.x, w.z, w.a.max(w.b), &|u, v, c| if w.round || u.abs() * w.a.max(w.b) < w.a && v.abs() * w.a.max(w.b) < w.b { laid(c) } else { c });
        }
        // what stands there: first the shadows, then the thing itself
        let mut wood = crate::world::flora::crowns(&self.city, &self.solids, x0 as f32, z0 as f32, x1 as f32, z1 as f32);
        wood.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (x, z, r, _) in &wood {
            disc(&mut px, x + r * 0.32, z + r * 0.36, r * 1.04, &|_, _, c| c.mix(hex(0x241d2e), 0.30));
        }
        for (x, z, r, c) in &wood {
            disc(&mut px, *x, *z, *r, &|u, v, _| c.lit(0.80 - 0.22 * (u + v)));
        }
        let mut blocks: Vec<Block> = Vec::new();
        for i in (x0 / 12.0).floor() as i32 - 2..=(x1 / 12.0).floor() as i32 + 2 {
            for j in (z0 / 12.0).floor() as i32 - 2..=(z1 / 12.0).floor() as i32 + 2 {
                blocks.extend(self.solids.near(i as f32 * 12.0 + 6.0, j as f32 * 12.0 + 6.0));
            }
        }
        blocks.extend(homes.iter().filter(|b| b.h > 0.0));
        for w in blocks.iter().filter(|b| b.x < DEPTH && (b.a > 0.55 || b.b > 0.55)) {
            let c = if w.h > 2.0 { hex(0x5b3a35) } else { hex(0x7d6450) };
            if w.round {
                disc(&mut px, w.x, w.z, w.a.max(k as f32 * 0.7), &|_, _, _| c);
                continue;
            }
            let f = |v: f32, o: f64| (((v as f64 - o) / k).round().clamp(0.0, n as f64)) as usize;
            for j in f(w.z - w.b, z0)..f(w.z + w.b, z0) {
                for i in f(w.x - w.a, x0)..f(w.x + w.a, x0) {
                    px[j * n + i] = c;
                }
            }
        }
        px.into_iter().map(|c| [c.0, c.1, c.2]).collect()
    }
}
impl Atlas {
    pub fn new(paint: Paint) -> Atlas {
        let paint = Arc::new(paint);
        let (ask, todo) = channel::<(i32, i32)>();
        let (give, made) = channel();
        let (w, g, own) = (paint.clone(), give.clone(), paint.clone());
        ink::platform::aside(move || {
            let _ = g.send(Made::Whole(w.whole()));
        });
        ink::platform::aside(move || {
            for k in todo {
                if give.send(Made::Tile(k, paint.piece(k.0 as f64 * TILE_M, k.1 as f64 * TILE_M, TILE_M, TILE_PX))).is_err() {
                    return;
                }
            }
        });
        let (lay, orders) = channel();
        let (hand, laid) = channel();
        ink::platform::aside(move || {
            for (at, under) in orders {
                if hand.send(Laid { at, px: sheet(at, &under) }).is_err() {
                    return;
                }
            }
        });
        Atlas { paint: own, homes: 0, ask, made, lay, laid, ordered: None, coming: None, sheet: None, asked: HashSet::new(), tiles: HashMap::new(), shown: HashSet::new(), view: None, at: [0.0; 2], zoom: 1.0, grip: None, paper: 0 }
    }
    /// People have built houses, and what has been painted already is painted again where they stand. `mark` says which ones.
    pub fn homes(&mut self, mark: u64, l: impl FnOnce() -> Vec<Block>) {
        if self.homes == mark {
            return;
        }
        self.homes = mark;
        let l = l();
        let old = std::mem::replace(&mut *self.paint.homes.lock().unwrap(), l.clone());
        let there = |l: &[Block], b: &Block| l.iter().any(|q| q.x == b.x && q.z == b.z);
        let new = l.iter().filter(|b| !there(&old, b)).chain(old.iter().filter(|b| !there(&l, b)));
        let key = |v: f32| (v as f64 / TILE_M).floor() as i32;
        let again: HashSet<(i32, i32)> = new.flat_map(|b| [(-5.0, -5.0), (5.0, -5.0), (-5.0, 5.0), (5.0, 5.0)].map(|d| (key(b.x + d.0 * 0.2 * b.a.max(5.0)), key(b.z + d.1 * 0.2 * b.b.max(5.0))))).collect();
        for k in again.into_iter().filter(|k| self.asked.contains(k)) {
            let _ = self.ask.send(k);
        }
    }
    /// Takes in what has been painted, and paints the map in the corner anew when one has moved.
    pub fn update(&mut self, ui: &mut Ui, p: Vec3, deep: Option<&Deep>) {
        while let Ok(m) = self.made.try_recv() {
            match m {
                Made::Whole(px) => ui.set_picture("world", WHOLE as u32, WHOLE as u32, &px),
                Made::Tile(k, px) => {
                    if self.tiles.insert(k, Arc::new(px)).is_some() {
                        // somebody has built a house there since the last time
                        self.shown.remove(&k);
                        self.ordered = None;
                    }
                }
            }
        }
        let half = SHEET as f32 * SHEET_M * 0.5;
        let r = half + ONWARD;
        let key = |v: f32| (v as f64 / TILE_M).floor() as i32;
        if deep.is_none() && p.x < DEPTH {
            for i in key(p.x - r)..=key(p.x + r) {
                for j in key(p.z - r)..=key(p.z + r) {
                    if self.asked.insert((i, j)) {
                        let _ = self.ask.send((i, j));
                    }
                }
            }
            if self.tiles.len() > 60 && self.view.is_none() {
                let (a, b) = (key(p.x), key(p.z));
                self.tiles.retain(|k, _| (k.0 - a).abs() < 3 && (k.1 - b).abs() < 3);
                self.asked = self.tiles.keys().copied().collect();
                self.shown.clear();
                ui.drop_pictures("piece ");
            }
            self.view = None;
        }
        // rows go to the sheet that is not shown, and when all of them are there the two change places
        while let Ok(l) = self.laid.try_recv() {
            self.coming = Some((l, 0));
        }
        if let Some((l, rows)) = &mut self.coming {
            let name = SHEETS[self.sheet.is_some_and(|s| s.0 == SHEETS[0]) as usize];
            let first = self.sheet.is_none_or(|s| v3(s.1[0] - p.x, 0.0, s.1[1] - p.z).len() > EDGE_OF_SHEET);
            let n = if first { SHEET - *rows } else { ROWS.min(SHEET - *rows) };
            ui.patch_picture(name, SHEET as u32, *rows as u32, n as u32, &l.px[*rows * SHEET * 4..][..n * SHEET * 4]);
            *rows += n;
            if *rows == SHEET {
                self.sheet = Some((name, l.at));
                self.coming = None;
            }
        }
        // still good as long as one is near its middle and nothing more has been painted or seen of what is on it
        let old = self.ordered.filter(|(q, _)| (q[0] - p.x).hypot(q[1] - p.z) < ONWARD);
        let sign = match deep {
            Some(d) => FLOORS + (d.d * 100 + d.f) * 10000 + d.seen.iter().flatten().filter(|s| **s).count(),
            None if p.x > DEPTH => FLOORS - 1,
            None => {
                let q = old.map_or([p.x, p.z], |o| o.0);
                let across = |v: f32| key(v - half)..=key(v + half);
                across(q[0]).flat_map(|i| across(q[1]).map(move |j| (i, j))).filter(|k| self.tiles.contains_key(k)).count()
            }
        };
        if self.coming.is_some() || old.is_some_and(|(_, s)| s == sign || s.max(sign) < FLOORS - 1 && s > sign) {
            return;
        }
        // whole steps, so that a new sheet lies exactly where the old one did
        let at = [p.x, p.z].map(|v| (v / SHEET_M).round() * SHEET_M);
        self.ordered = Some((at, sign));
        let under = match deep {
            Some(d) => Under::Floor(d.d, d.seen.clone()),
            None if p.x > DEPTH => Under::Stairs,
            None => Under::World(self.tiles.iter().filter(|(k, _)| {
                let near = |k: i32, v: f32| (k as f64 * TILE_M + TILE_M * 0.5 - v as f64).abs() < half as f64 + TILE_M * 0.5 + 1.0;
                near(k.0, at[0]) && near(k.1, at[1])
            }).map(|(k, t)| (*k, t.clone())).collect()),
        };
        let _ = self.lay.send((at, under));
    }
}
/// The points of a sheet, from the pieces that have been painted or from what has been seen of a floor.
fn sheet(at: [f32; 2], under: &Under) -> Vec<u8> {
    let n = SHEET;
    let mut px = vec![255u8; n * n * 4];
    let mut last: Option<((i32, i32), &Piece)> = None;
    let key = |v: f32| (v as f64 / TILE_M).floor() as i32;
    for j in 0..n {
        for i in 0..n {
            let (x, z) = (at[0] + (i as f32 + 0.5 - n as f32 / 2.0) * SHEET_M, at[1] + (j as f32 + 0.5 - n as f32 / 2.0) * SHEET_M);
            let c = match under {
                Under::Floor(d, seen) => {
                    let f = hex([0x8a6a50, 0x6a7290, 0x80506a][(*d).min(2)]);
                    let near = |m: f32| {
                        let (a, b) = (((x - PIT) / TILE), ((z - Z0) / TILE));
                        [(-m, 0.0), (m, 0.0), (0.0, -m), (0.0, m), (0.0, 0.0)].iter().any(|(da, db)| {
                            let (i, j) = ((a + da).floor(), (b + db).floor());
                            i >= 0.0 && j >= 0.0 && (i as usize) < SIDE && (j as usize) < SIDE && seen[i as usize][j as usize]
                        })
                    };
                    if near(0.0) { [f.0, f.1, f.2] } else if near(0.3) { [0x8d, 0x7f, 0x96] } else { [0x1d, 0x18, 0x26] }
                }
                Under::Stairs => [0xb0, 0x8e, 0x6d],
                Under::World(tiles) => {
                    let k = (key(x), key(z));
                    if last.is_none_or(|l| l.0 != k) {
                        last = tiles.get(&k).map(|t| (k, t));
                    }
                    match last {
                        Some((_, t)) => {
                            let a = ((x as f64 / TILE_M - k.0 as f64) * TILE_PX as f64) as usize;
                            let b = ((z as f64 / TILE_M - k.1 as f64) * TILE_PX as f64) as usize;
                            t[b.min(TILE_PX - 1) * TILE_PX + a.min(TILE_PX - 1)]
                        }
                        None => UNPAINTED,
                    }
                }
            };
            px[(j * n + i) * 4..][..3].copy_from_slice(&c);
        }
    }
    px
}
/// What is shown where nothing has been painted yet.
const UNPAINTED: [u8; 3] = [0x7d, 0x9a, 0x62];
const INK: Col = [0.141, 0.114, 0.180, 1.0];
const PAPER: Col = [0.937, 0.902, 0.824, 1.0];
fn dot(ui: &mut Ui, x: f32, y: f32, r: f32, c: Col, ring: Col) {
    ui.disc(x, y, r + 0.8, ring);
    ui.disc(x, y, r - 0.8, c);
}
fn arrow(ui: &mut Ui, x: f32, y: f32, yaw: f32, k: f32) {
    let (s, c) = (-yaw + PI).sin_cos();
    let q = |a: f32, b: f32| [x + (a * c - b * s) * k, y + (a * s + b * c) * k];
    for (g, col) in [(1.28, INK), (1.0, PAPER)] {
        let p = |a: f32, b: f32| q(a * g, b * g);
        ui.shape(&[p(0., -14.), p(10., 11.), p(0., 5.)], col, col);
        ui.shape(&[p(0., -14.), p(0., 5.), p(-10., 11.)], col, col);
    }
}
fn diamond(ui: &mut Ui, x: f32, y: f32, r: f32) {
    let q = |r: f32| [[x, y - r], [x + r, y], [x, y + r], [x - r, y]];
    ui.shape(&q(r + 1.8), INK, INK);
    ui.shape(&q(r), tint(0xffcf4a, 1.0), tint(0xffcf4a, 1.0));
}
fn summit(ui: &mut Ui, x: f32, y: f32, k: f32, dead: bool) {
    let c = tint(if dead { 0x8d8490 } else { 0xa93a3f }, 1.0);
    for (g, c) in [(1.22, INK), (1.0, c)] {
        let p = |a: f32, b: f32| [x + a * k * g, y + (b * g - 0.5) * k];
        ui.shape(&[p(0., -11.), p(11., 8.), p(0., 3.)], c, c);
        ui.shape(&[p(0., -11.), p(0., 3.), p(-11., 8.)], c, c);
    }
}
fn arch(ui: &mut Ui, x: f32, y: f32, k: f32) {
    let gate = |ui: &mut Ui, w: f32, low: f32, top: f32, c: Col| {
        let mut p = vec![[x + w * k, y + low * k], [x - w * k, y + low * k]];
        for i in 0..=10 {
            let (s, q) = (i as f32 / 10.0 * PI).sin_cos();
            p.push([x - q * w * k, y + (top - s * w) * k]);
        }
        ui.shape(&p, c, c);
    };
    gate(ui, 11.0, 10.5, -2.0, INK);
    gate(ui, 9.0, 9.0, -2.0, tint(0x4b3f63, 1.0));
    gate(ui, 4.0, 9.0, 0.0, tint(0xc9a8ff, 1.0));
}
fn dashes(ui: &mut Ui, x: f32, y: f32, r: f32, keep: impl Fn(f32, f32) -> bool) {
    let n = ((r * TAU / 7.0) as usize).max(8);
    for i in 0..n {
        let q = |t: f32| {
            let (s, c) = ((i as f32 + t) / n as f32 * TAU).sin_cos();
            [x + c * r, y + s * r]
        };
        let (a, b) = (q(0.0), q(0.58));
        if keep(a[0], a[1]) && keep(b[0], b[1]) {
            ui.line(&[a, b], 1.8, tint(0xa93a3f, 1.0), false);
        }
    }
}

impl Play {
    /// The map in the corner, around a point on the screen.
    pub fn dial(&self, ui: &mut Ui, cx: f32, cy: f32, sheet: Option<Sheet>) {
        let p = self.men[0].pos;
        ui.disc(cx, cy, DIAL_R + 6.0, tint(0xefe6d2, 1.0));
        ui.disc(cx, cy, DIAL_R + 3.0, INK);
        let Rgb(r, g, b) = Rgb(UNPAINTED[0], UNPAINTED[1], UNPAINTED[2]);
        ui.disc(cx, cy, DIAL_R, [r, g, b, 255].map(|v| v as f32 / 255.0));
        if let Some((name, q)) = sheet.filter(|s| (s.1[0] - p.x).abs().max((s.1[1] - p.z).abs()) < EDGE_OF_SHEET) {
            let (side, r) = (SHEET as f32 * SHEET_M, DIAL_R / DIAL_K);
            let uv = |v: f32, m: f32| (v - m) / side + 0.5;
            ui.round_picture(cx, cy, DIAL_R, name, [uv(p.x - r, q[0]), uv(p.z - r, q[1]), uv(p.x + r, q[0]), uv(p.z + r, q[1])], 0.0);
        }
        let at = |x: f32, z: f32| (cx + (x - p.x) * DIAL_K, cy + (z - p.z) * DIAL_K);
        let inside = move |x: f32, y: f32| (x - cx).hypot(y - cy) < DIAL_R - 2.0;
        let near = |x: f32, z: f32, m: f32| ((x - p.x).hypot(z - p.z)) * DIAL_K < DIAL_R + m;
        if let Some(d) = &self.deep {
            let seen = |q: Vec3| {
                let (i, j) = ((q.x - PIT) / TILE, (q.z - Z0) / TILE);
                i >= 0.0 && j >= 0.0 && (i as usize) < SIDE && (j as usize) < SIDE && d.seen[i as usize][j as usize] && near(q.x, q.z, -5.0)
            };
            for n in d.nodes.iter().filter(|n| seen(n.pos)) {
                let (x, y) = at(n.pos.x, n.pos.z);
                dot(ui, x, y, 2.4, tint(0x8fe6e0, 1.0), INK);
            }
            for c in d.chests.iter().filter(|c| !c.2 && seen(c.0)) {
                let (x, y) = at(c.0.x, c.0.z);
                dot(ui, x, y, 2.6, tint(0xffcf4a, 1.0), INK);
            }
            for (q, s, c) in [(d.up, "▲", 0x5f9a5a), (d.down, "▼", if d.clear { 0xa93a3f } else { 0x57505f })] {
                if seen(q) {
                    let (x, y) = at(q.x, q.z);
                    dot(ui, x, y, 5.0, tint(c, 1.0), PAPER);
                    ui.text(x, y + 2.4, 0, 6.0, Align::Mid, PAPER, s);
                }
            }
        } else if p.x < DEPTH {
            if near(0.0, 0.0, 130.0) {
                for h in &HALLS {
                    // roofs, cut to the round frame by drawing them in small squares
                    let (a, b) = h.half();
                    let (n, m) = ((a / 2.0).ceil(), (b / 2.0).ceil());
                    for i in 0..(n * 2.0) as i32 {
                        for j in 0..(m * 2.0) as i32 {
                            let (x, z) = (h.x - a + (i as f32) * a / n, h.z - b + (j as f32) * b / m);
                            let (u, v) = at(x, z);
                            let (w, d) = (a / n * DIAL_K, b / m * DIAL_K);
                            if inside(u, v) && inside(u + w, v + d) {
                                ui.fill(rect(u, v, w + 0.2, d + 0.2), col(hex(h.roof), 1.0));
                            }
                        }
                    }
                }
            }
            for (id, x, z) in self.letters() {
                if !near(x, z, -8.0) {
                    continue;
                }
                let (u, v) = at(x, z);
                let (c, s) = match id {
                    "guild" => (0xa93a3f, "G"),
                    "tomes" => (0x5b4a86, "T"),
                    "potions" => (0x4d7a5a, "P"),
                    "weapons" => (0x7a3f3a, "W"),
                    "armour" => (0x5b6577, "A"),
                    "lodge" | "cook" | "stewpot" | "bakery" | "fishery" | "fruit" | "greens" | "dairy" | "store" => (0xb75c22, "F"),
                    "reception" | "broker" => (0xa93a3f, "G"),
                    "merchants" => (0x2f6f66, "$"),
                    "yard" => (0x8a6a3c, "Y"),
                    "arena" => (0x8a6a3c, "×"),
                    "stable" => (0x8a6a3c, "H"),
                    "master" => (0x8a6a3c, "M"),
                    _ => (0x8a6a3c, ""),
                };
                dot(ui, u, v, 5.4, tint(c, 1.0), PAPER);
                ui.text(u, v + 2.6, HEAD_F, 7.0, Align::Mid, PAPER, s);
            }
            for c in CAMPS.iter().filter(|c| near(c.x as f32, c.z as f32, c.r as f32 * DIAL_K)) {
                let (x, y) = at(c.x as f32, c.z as f32);
                dashes(ui, x, y, c.r as f32 * DIAL_K, inside);
            }
            for (i, k) in PEAKS.iter().enumerate() {
                if near(k.x as f32, k.z as f32, -8.0) {
                    let (x, y) = at(k.x as f32, k.z as f32);
                    summit(ui, x, y, 0.6, self.wyrm_dead(i));
                }
            }
            for (i, w) in SHRINES.iter().enumerate() {
                if near(w.1 + 3.0, w.2, -5.0) {
                    let (x, y) = at(w.1 + 3.0, w.2);
                    dot(ui, x, y, 3.2, tint(if self.s.on(&format!("found.{i}")) { 0x8fd0ea } else { 0x8d8490 }, 1.0), PAPER);
                }
            }
            for i in 0..DUNGEONS.len() {
                let q = self.gate(i).0;
                if near(q.x, q.z, -8.0) {
                    let (x, y) = at(q.x, q.z);
                    arch(ui, x, y, 0.55);
                }
            }
        }
        let hunter = self.men[0].is("hunter");
        for f in self.foes.iter().filter(|f| !f.c.dead && f.c.active && near(f.c.pos.x, f.c.pos.z, -4.0)) {
            let (x, y) = at(f.c.pos.x, f.c.pos.z);
            match f.sort {
                Sort::Monster(_) if self.deep.is_none() || (f.c.pos - p).flat() < 26.0 => dot(ui, x, y, if f.c.boss { 3.8 } else { 2.2 }, tint(if f.fighting() { 0xe2493c } else { 0x8c2f35 }, 1.0), INK),
                Sort::Animal(_) if hunter => dot(ui, x, y, 2.0, tint(0xe8d6a0, 1.0), INK),
                _ => {}
            }
        }
        // other players have to be found with one's own eyes
        for f in self.men.iter().filter(|f| f.id > 0 && f.alive && !f.elses() && near(f.pos.x, f.pos.z, -4.0)) {
            let (x, y) = at(f.pos.x, f.pos.z);
            dot(ui, x, y, 2.7, tint(if f.rogue != Who::None { 0xe2493c } else { 0x7fa356 }, 1.0), INK);
        }
        if let Some(t) = self.pointer() {
            let d = (t - p).flat().max(1.0);
            let l = (62.0 / d).min(1.0);
            let (x, y) = at(p.x + (t.x - p.x) * l, p.z + (t.z - p.z) * l);
            diamond(ui, x, y, 4.0);
        }
        arrow(ui, cx, cy, self.view.yaw, 0.5);
    }
    /// Where the marker points just now: a place someone described, or the goal of the task.
    pub fn pointer(&self) -> Option<Vec3> {
        self.way.as_ref().map(|w| v3(w.0, 0., w.1)).or_else(|| self.goal())
    }
    fn wyrm_dead(&self, i: usize) -> bool {
        self.foes.iter().any(|f| matches!(&f.sort, Sort::Dragon(d) if d.i == i) && f.c.dead)
    }
    /// Shops and other places with a letter on the map.
    // Townsfolk are unloaded outside the local area. A discovered address stays on the map.
    fn known_shops(&self) -> impl Iterator<Item = &'static folk::F> + '_ {
        self.s.all("visited.").filter_map(|(id, v)| {
            let f = super::people::PEOPLE.get(id.parse::<usize>().ok()?)?;
            (v > 0. && !f.shop.is_empty()).then_some(f)
        })
    }
    fn letters(&self) -> Vec<(&'static str, f32, f32)> {
        let mut l: Vec<(&'static str, f32, f32)> = HALLS.iter().map(|h| (h.id, h.x, h.z)).collect();
        l.extend([("arena", ARENA[0], ARENA[1]), ("stable", STABLE[0], STABLE[1])]);
        l.extend(lore::places::BRANCHES.iter().map(|b|("guild",b.2,b.3)));
        l.extend(lore::places::YARDS.iter().map(|y| ("yard", y[0], y[1])));
        l.push(("lodge",-435.,123.));
        l.extend(lore::places::HOUSES.iter().filter_map(|h| match h.what { lore::places::Use::Inn => Some(("lodge", h.x, h.z)), lore::places::Use::Merchants => Some(("merchants", h.x, h.z)), _ => None }));
        l.retain(|q| self.chart.knows(q.1, q.2));
        l.extend(self.known_shops().map(|f| (f.shop, f.x, f.z)));
        l
    }
    /// The great map in a square on the screen. Gives the waystone that was chosen.
    pub fn world_map(&self, ui: &mut Ui, a: &mut Atlas, r: Rect) -> Option<usize> {
        let p = self.men[0].pos;
        ui.clip(r);
        ui.fill(r, tint(if p.x > DEPTH { 0x1d1826 } else { SEA }, 1.0));
        if let Some(d) = &self.deep {
            let k = r.w.min(r.h) / (SIDE as f32 * TILE + 10.0);
            let at = |x: f32, z: f32| (r.x + r.w * 0.5 + (x - PIT - SIDE as f32 * TILE * 0.5) * k, r.y + r.h * 0.5 + (z - Z0 - SIDE as f32 * TILE * 0.5) * k);
            let c = [0x8a6a50, 0x6a7290, 0x80506a][d.d.min(2)];
            for (w, c) in [(3.0, 0x8d7f96), (0.0, c)] {
                for i in 0..SIDE {
                    for j in 0..SIDE {
                        if d.seen[i][j] {
                            let (x, y) = at(PIT + i as f32 * TILE, Z0 + j as f32 * TILE);
                            ui.fill(rect(x - w, y - w, TILE * k + w * 2.0 + 0.3, TILE * k + w * 2.0 + 0.3), tint(c, 1.0));
                        }
                    }
                }
            }
            let seen = |q: Vec3| {
                let (i, j) = (((q.x - PIT) / TILE).max(0.0) as usize, ((q.z - Z0) / TILE).max(0.0) as usize);
                i < SIDE && j < SIDE && d.seen[i][j]
            };
            for n in d.nodes.iter().filter(|n| seen(n.pos)) {
                let (x, y) = at(n.pos.x, n.pos.z);
                dot(ui, x, y, 5.0, tint(ore_colour(n.kind), 1.0), PAPER);
            }
            for c in d.chests.iter().filter(|c| !c.2 && seen(c.0)) {
                let (x, y) = at(c.0.x, c.0.z);
                dot(ui, x, y, 6.0, tint(0xffcf4a, 1.0), INK);
            }
            for (q, s, c) in [(d.up, "▲", 0x5f9a5a), (d.down, "▼", if d.clear { 0xa93a3f } else { 0x57505f })] {
                if seen(q) {
                    let (x, y) = at(q.x, q.z);
                    dot(ui, x, y, 12.0, tint(c, 1.0), PAPER);
                    ui.text(x, y + 5.0, 0, 13.0, Align::Mid, PAPER, s);
                }
            }
            let (x, y) = at(p.x, p.z);
            arrow(ui, x, y, self.view.yaw, 1.0);
            ui.unclip();
            return None;
        }
        // dragging and zooming, always around the pointer
        let over = ui.over(r);
        let m = ui.mouse;
        let s = SIZE as f32;
        // all of the land is as high as the frame when nothing is closer, however wide the frame is
        let to_world = |a: &Atlas, q: [f32; 2]| [a.at[0] + (q[0] - r.x - r.w * 0.5) / r.h * s / a.zoom, a.at[1] + ((q[1] - r.y) / r.h - 0.5) * s / a.zoom];
        if over && m.wheel != 0.0 {
            let q = to_world(a, m.pos);
            let old = a.zoom;
            a.zoom = (a.zoom * if m.wheel > 0.0 { 1.25 } else { 0.8 }).clamp(1.0, 48.0);
            for i in 0..2 {
                a.at[i] = q[i] + (a.at[i] - q[i]) * old / a.zoom;
            }
        }
        let mut chosen = None;
        if over && m.clicked {
            a.grip = Some((m.pos, 0.0));
        } else if let Some((from, moved)) = a.grip {
            let d = [m.pos[0] - from[0], m.pos[1] - from[1]];
            let far = moved + d[0].abs() + d[1].abs();
            a.at[0] -= d[0] * s / a.zoom / r.h;
            a.at[1] -= d[1] * s / a.zoom / r.h;
            a.grip = Some((m.pos, far));
            if !m.down {
                a.grip = None;
                if far < 6.0 {
                    let q = to_world(a, m.pos);
                    let reach = (34.0 / a.zoom).max(9.0);
                    chosen = SHRINES.iter().enumerate().filter(|(i, _)| self.s.on(&format!("found.{i}"))).map(|(i, w)| ((w.1 + 3.0 - q[0]).hypot(w.2 - q[1]), i)).filter(|w| w.0 < reach).min_by(|a, b| a.0.total_cmp(&b.0)).map(|w| w.1);
                }
            }
        }
        for (v, seen) in a.at.iter_mut().zip([r.w / r.h, 1.0]) {
            let out = (s / 2.0 * (1.0 - seen / a.zoom)).max(0.0);
            *v = v.clamp(-out, out);
        }
        let (k, z) = (r.h / s * a.zoom, a.zoom);
        let at = |x: f32, y: f32| (r.x + r.w * 0.5 + (x - a.at[0]) * k, r.y + r.h * 0.5 + (y - a.at[1]) * k);
        let (x, y) = at(-s / 2.0, -s / 2.0);
        ui.picture(rect(x, y, s * k, s * k), "world", [0.0, 0.0, 1.0, 1.0], [1.0; 4]);
        if z >= CLOSE {
            // close up it is painted anew, piece by piece, from the middle outwards
            let half = s / z * 0.5;
            let wide = half * r.w / r.h;
            let key = |v: f32| (v as f64 / TILE_M).floor() as i32;
            let v = [key(a.at[0] - wide), key(a.at[0] + wide), key(a.at[1] - half), key(a.at[1] + half)];
            a.view = Some(v);
            if a.tiles.len() > 420 {
                a.tiles.retain(|k, _| (v[0]..=v[1]).contains(&k.0) && (v[2]..=v[3]).contains(&k.1));
                a.asked = a.tiles.keys().copied().collect();
                a.shown.clear();
                ui.drop_pictures("piece ");
            }
            let mid = [a.at[0] / TILE_M as f32 - 0.5, a.at[1] / TILE_M as f32 - 0.5];
            let mut l: Vec<(i32, i32)> = (v[0]..=v[1]).flat_map(|i| (v[2]..=v[3]).map(move |j| (i, j))).filter(|k| {
                // nobody paints what lies under blank paper
                let m = |k: i32, t: f64| ((k as f64 + t) * TILE_M) as f32;
                [0.1, 0.5, 0.9].iter().any(|t| [0.1, 0.5, 0.9].iter().any(|u| self.chart.knows(m(k.0, *t), m(k.1, *u))))
            }).collect();
            l.sort_by(|p, q| (p.0 as f32 - mid[0]).hypot(p.1 as f32 - mid[1]).total_cmp(&(q.0 as f32 - mid[0]).hypot(q.1 as f32 - mid[1])));
            let mut new = 0;
            for t in l {
                let name = format!("piece {} {}", t.0, t.1);
                match a.tiles.get(&t) {
                    None if a.asked.len() < a.tiles.len() + 4 => {
                        if a.asked.insert(t) {
                            let _ = a.ask.send(t);
                        }
                        continue;
                    }
                    None => continue,
                    Some(px) if !a.shown.contains(&t) => {
                        if new > 3 {
                            continue;
                        }
                        new += 1;
                        ui.set_picture(&name, TILE_PX as u32, TILE_PX as u32, &px.iter().flat_map(|c| [c[0], c[1], c[2], 255]).collect::<Vec<u8>>());
                        a.shown.insert(t);
                    }
                    _ => {}
                }
                let (x, y) = at(t.0 as f32 * TILE_M as f32, t.1 as f32 * TILE_M as f32);
                let w = TILE_M as f32 * k;
                ui.picture(rect(x, y, w + 0.3, w + 0.3), &name, [0.0, 0.0, 1.0, 1.0], [1.0; 4]);
            }
        }
        if a.paper != self.chart.age || !ui.has_picture("paper") {
            a.paper = self.chart.age;
            ui.set_picture("paper", chart::SHEET as u32, chart::SHEET as u32, &self.chart.paper());
        }
        // the paper goes on to the edge of the frame, also where there is no land any more
        let side = s * k;
        ui.picture(rect(x, y, side, side), "paper", [0.0, 0.0, 1.0, 1.0], [1.0; 4]);
        let (left, right) = (((x - r.x) / side).clamp(0.0, 1.0), ((r.x + r.w - x - side) / side).clamp(0.0, 1.0));
        ui.picture(rect(x - left * side, y, left * side, side), "paper", [left, 0.0, 0.0, 1.0], [1.0; 4]);
        ui.picture(rect(x + side, y, right * side, side), "paper", [1.0, 0.0, 1.0 - right, 1.0], [1.0; 4]);
        let known = |x: f64, z: f64| self.chart.knows(x as f32, z as f32);
        let mark = |ui: &mut Ui, t: &str, x: f32, y: f32, size: f32, c: u32| {
            for i in 0..8 {
                let (u, v) = (i as f32 * PI / 4.0).sin_cos();
                ui.text(x + u * 1.7, y + v * 1.7, HEAD_F, size, Align::Mid, INK, t);
            }
            ui.text(x, y, HEAD_F, size, Align::Mid, tint(c, 1.0), t);
        };
        let hill = |ui: &mut Ui, p: &Hill| {
            let (x, y) = at(p.x as f32, p.z as f32);
            let g = 0.36 * z.min(1.5) * (p.h as f32 / 60.0);
            for (dx, q) in [(-17.0f32, 0.7f32), (16.0, 0.8), (0.0, 1.15)] {
                let f = |a: f32, b: f32| [x + (dx + a) * g, y + b * g];
                ui.shape(&[f(-18.0 * q - 4.0, 16.5), f(0.0, -20.0 * q - 5.0), f(18.0 * q + 4.0, 16.5)], INK, INK);
                ui.shape(&[f(-18.0 * q, 14.0), f(0.0, -20.0 * q), f(18.0 * q, 14.0)], tint(0x85838f, 1.0), tint(0x85838f, 1.0));
                ui.shape(&[f(-6.0 * q, -8.0 * q), f(0.0, -20.0 * q), f(6.0 * q, -8.0 * q), f(0.0, -4.0 * q)], tint(0xefeae2, 1.0), tint(0xefeae2, 1.0));
            }
        };
        RANGES.iter().filter(|p| known(p.x, p.z)).for_each(|p| hill(ui, p));
        for c in CAMPS.iter().filter(|c| known(c.x, c.z)) {
            let (x, y) = at(c.x as f32, c.z as f32);
            dashes(ui, x, y, (c.r as f32 * k).max(4.0), |_, _| true);
            if z > 2.4 {
                mark(ui, c.name, x, y + c.r as f32 * k + 13.0, 11.0, 0xf0a08a);
            }
        }
        for (i, q) in PEAKS.iter().enumerate().filter(|(_, q)| known(q.x, q.z)) {
            let (x, y) = at(q.x as f32, q.z as f32);
            summit(ui, x, y, if z > 1.6 { 0.75 } else { 0.6 }, self.wyrm_dead(i));
            if z > 1.6 {
                mark(ui, PEAK_NAMES[i], x, y + 18.0, 12.0, 0xffb98a);
            }
        }
        for (i, d) in DUNGEONS.iter().enumerate() {
            let q = self.gate(i).0;
            if !self.chart.knows(q.x, q.z) {
                continue;
            }
            let (x, y) = at(q.x, q.z);
            arch(ui, x, y, if z > 1.6 { 0.75 } else { 0.55 });
            if z > 1.6 {
                mark(ui, &format!("[{}] {}", d.rank, d.name), x, y + 18.0, 12.0, 0xd4baff);
            }
        }
        for q in STOPS.iter().filter(|q| known(q.x, q.z)) {
            let (x, y) = at(q.x as f32, q.z as f32);
            ui.fill(rect(x - 3.0, y - 3.0, 6.0, 6.0), INK);
            ui.fill(rect(x - 1.9, y - 1.9, 3.8, 3.8), PAPER);
        }
        // what players have built: every house a small roof, one's own in gold, and the towns by their names
        for (i, _, q) in lore::estates::all(&self.s).filter(|q| q.1 == lore::sites::Kind::House && self.s.on(&lore::estates::key(q.0, "d"))) {
            let mine = lore::estates::owner(&self.s, i) == self.s.name;
            if !mine && (z < 1.55 || !self.chart.knows(q.x, q.z)) { continue; }
            let (x, y) = at(q.x, q.z);
            let r = if mine { 5.0 } else { 3.4 };
            for (r, c) in [(r + 1.4, INK), (r, if mine { tint(0xffcf4a, 1.0) } else { PAPER })] {
                ui.shape(&[[x, y - r], [x + r, y], [x - r, y]], c, c);
                ui.fill(rect(x - r * 0.66, y - 0.5, r * 1.32, r * 0.8), c);
            }
        }
        let founded: Vec<_> = lore::estates::towns(&self.s).filter(|t| self.chart.knows(t.x, t.z)).collect();
        for t in founded.iter().filter(|_| z > 1.2) {
            let (x, y) = at(t.x, t.z);
            mark(ui, &t.name, x, y - 12.0, 13.0, 0xffe9a8);
        }
        let mut lands: Vec<(usize, String, f32, f32, f32)> = Vec::new();
        for t in &founded {
            let Some((k, name)) = lore::estates::land_of(&self.s, t.id) else { continue };
            match lands.iter_mut().find(|l| l.0 == k) {
                Some(l) => (l.2, l.3, l.4) = (l.2 + t.x, l.3 + t.z, l.4 + 1.0),
                None => lands.push((k, name, t.x, t.z, 1.0)),
            }
        }
        for (_, name, x, zz, n) in lands.iter().filter(|_| z < 3.2) {
            let (x, y) = at(x / n, zz / n);
            mark(ui, name, x, y + 14.0, 17.0, 0xffd76a);
        }
        for (i, w) in SHRINES.iter().enumerate().filter(|(_, w)| self.chart.knows(w.1 + 3.0, w.2)) {
            let (x, y) = at(w.1 + 3.0, w.2);
            let on = self.s.on(&format!("found.{i}"));
            dot(ui, x, y, if z > 1.6 { 3.8 } else { 2.8 }, tint(if on { 0x8fd0ea } else { 0x8d8490 }, 1.0), PAPER);
            let town = STOPS.iter().any(|s| s.name == w.0);
            if i > 0 && i != 5 && !SEATS.iter().any(|s| s.name == w.0) && z > if town { 1.55 } else { 2.4 } {
                mark(ui, w.0, x, y - 8.0, if town { 12.0 } else { 10.5 }, if on { 0xefe6d2 } else { 0xc9bfc4 });
            }
        }
        if z < 3.2 {
            ui.fade = (3.4 - z).clamp(0.0, 1.0);
            for (id, p, big) in [("dwarf", (-1570., 1730.), 23.), ("empire", (-560.0, 640.0), 26.0), ("elf", (1010.0, -760.0), 21.0), ("beast", (1000.0, 960.0), 21.0), ("human", (1590.0, -330.0), 14.0)] {
                // a land has a name on the map when one has been to any part of it
                let seat = SEATS.iter().find(|s| match id { "dwarf" => s.name == "Khazrun", "elf" => s.name == "Sylvanor", "beast" => s.name == "Thornfang", _ => s.name == "Lastlight Keep" });
                if !self.chart.knows(p.0, p.1) && !(if id == "empire" { self.chart.knows(0.0, 0.0) } else { seat.is_some_and(|s| known(s.x, s.z)) }) {
                    continue;
                }
                let (name, sub, c) = land_of(id);
                let (x, y) = at(p.0, p.1);
                mark(ui, name, x, y, big, c);
                if id != "empire" {
                    for (i, t) in if id == "human" { vec!["Kingdom at the", "Edge of the World"] } else { vec![sub] }.into_iter().enumerate() {
                        let (y, s) = (y + big * (0.62 + i as f32 * 0.48), big * 0.42);
                        for q in 0..8 {
                            let (u, v) = (q as f32 * PI / 4.0).sin_cos();
                            ui.text(x + u * 1.3, y + v * 1.3, BOLD, s, Align::Mid, INK, t);
                        }
                        ui.text(x, y, BOLD, s, Align::Mid, PAPER, t);
                    }
                }
            }
            ui.fade = 1.0;
        }
        for (name, x, zz) in std::iter::once(("Lightholm", 0.0, 0.0)).chain(SEATS.iter().map(|c| (c.name, c.x as f32, c.z as f32))).filter(|t| self.chart.knows(t.1, t.2)) {
            let (x, y) = at(x, zz);
            for (r, c) in [(9.6, INK), (7.4, tint(0xffcf4a, 1.0))] {
                let q = |i: usize| {
                    let (s, k) = (i as f32 * PI / 5.0).sin_cos();
                    let r = if i.is_multiple_of(2) { r } else { r * 0.45 };
                    [x + s * r, y - k * r]
                };
                for i in 0..5 {
                    ui.shape(&[[x, y], q(i * 2 + 9), q(i * 2), q(i * 2 + 1)], c, c);
                }
            }
            mark(ui, name, x, y - 11.0, 13.0, 0xffe9a8);
        }
        if z >= 4.0 {
            for f in self.known_shops() {
                let (x, y) = at(f.x, f.z);
                let food = matches!(f.shop, "cook" | "stewpot" | "lodge" | "bakery" | "fishery" | "fruit" | "greens" | "dairy" | "store");
                dot(ui, x, y, 4., tint(if food { 0xffaa44 } else { 0x74cde7 }, 1.), INK);
                if (m.pos[0]-x).hypot(m.pos[1]-y) < 9. || z > 32. {
                    mark(ui, if f.title.is_empty() { f.shop } else { f.title }, x, y - 9., 11.5, 0xffe6be);
                }
            }
        }
        if let Some(t) = self.pointer() {
            let (x, y) = at(t.x, t.z);
            diamond(ui, x, y, 6.0);
        }
        for f in self.men.iter().filter(|f| f.id > 0 && f.alive && f.helper.is_none() && !f.elses()) {
            let (x, y) = at(f.pos.x, f.pos.z);
            dot(ui, x, y, 2.8, tint(0x7fa356, 1.0), INK);
        }
        if p.x < DEPTH {
            let (x, y) = at(p.x, p.z);
            ui.circle(x, y, 12.0, 2.0, PAPER);
            arrow(ui, x, y, self.view.yaw, 0.6);
        }
        ui.unclip();
        chosen
    }
}
