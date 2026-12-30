//! Everything people have put up: towns, castles, camps and what stands in them. The pieces from
//! the first game lie in `assets/world.bin`, so every wall stands where it always stood. What came later is built here.

#[path = "frontier.rs"]
pub(crate) mod frontier;
#[path = "sylvanor.rs"]
mod sylvanor;
#[path = "stalls.rs"]
mod stalls;
#[path = "yards.rs"]
pub mod yards;
#[path = "stairwell.rs"]
pub mod stairwell;
#[path = "gaols.rs"]
mod gaols;
#[path = "houses.rs"]
pub mod houses;
#[path = "posts.rs"]
pub mod posts;
#[path = "steading.rs"]
pub mod steading;
#[path = "plots.rs"]
pub mod plots;
#[path = "orcish.rs"]
pub mod orcish;
#[path = "cottages.rs"]
pub mod cottages;
#[path = "hamlet.rs"]
pub mod hamlet;
use super::map::*;
use super::joinery;
use super::wares::{self, Trade};
use ink::bin::Bin;
use ink::font::Font;
use ink::mesh::*;
use ink::paint::*;
use ink::render::*;
use ink::veil::{Veil, Walls};
use plots::Plot;
use ink::*;
use std::collections::HashMap;
use std::sync::OnceLock;

// Keep the regular model visible while the CPU builds nearby detail.
// What is sent to the card stays on the drawing thread, one new detailed mesh per view.
type Sculpt = Box<dyn FnOnce() -> Builder + Send>;
type Request = (Sculpt, std::sync::mpsc::Sender<Builder>);
struct DetailMesh {
    plan: std::cell::RefCell<Option<Sculpt>>,
    result: std::cell::OnceCell<std::sync::mpsc::Receiver<Builder>>,
    mesh: std::cell::OnceCell<Pending>,
}
impl DetailMesh {
    fn new(f: impl FnOnce() -> Builder + Send + 'static) -> Self {
        Self { plan: std::cell::RefCell::new(Some(Box::new(f))), result: Default::default(), mesh: Default::default() }
    }

    fn poll(&self, upload: &mut bool) -> Option<&Pending> {
        if let Some(mesh) = self.mesh.get() { return Some(mesh); }
        if let Some(result) = self.result.get() {
            if !*upload { return None; }
            let model = result.try_recv().ok()?;
            *upload = false;
            return Some(self.mesh.get_or_init(|| Pending::new((model.verts, model.idx))));
        }
        static WORK: OnceLock<std::sync::mpsc::SyncSender<Request>> = OnceLock::new();
        let work = WORK.get_or_init(|| {
            let (send, jobs) = std::sync::mpsc::sync_channel::<Request>(8);
            ink::platform::aside(move || {
                for (make, reply) in jobs { let _ = reply.send(make()); }
            });
            send
        });
        let (send, result) = std::sync::mpsc::channel();
        let mut plan = self.plan.borrow_mut();
        match work.try_send((plan.take()?, send)) {
            Ok(()) => { let _ = self.result.set(result); }
            Err(std::sync::mpsc::TrySendError::Full((make, _))) => *plan = Some(make),
            Err(std::sync::mpsc::TrySendError::Disconnected(_)) => {}
        }
        None
    }
}

#[test]
fn detail_is_prepared_once_and_waits_for_upload_budget() {
    let model = DetailMesh::new(|| {
        let mut b = Builder::new();
        b.cube(Vec3::ZERO, Vec3::ONE, GOLD, mat::METAL);
        b
    });
    let mut budget = true;
    assert!(model.poll(&mut budget).is_none());
    assert!(model.poll(&mut false).is_none());
    let start = std::time::Instant::now();
    while model.poll(&mut budget).is_none() {
        assert!(start.elapsed().as_secs() < 5);
        std::thread::yield_now();
    }
    assert!(!budget);
    assert!(model.poll(&mut budget).unwrap().count > 0);
}

/// A piece of the world that does not move.
pub struct Still {
    pub mesh: Pending,
    coarse: Option<Pending>,
    /// Made with more care, for the highest settings and only when one stands right by it.
    fine: Option<DetailMesh>,
    pub centre: Vec3,
    pub radius: f32,
    /// How far away it is still worth drawing.
    pub reach: f32,
    pub two_sided: bool,
    /// Its large, flat sides, which hide what is behind them.
    pub walls: Walls,
}
impl Still {
    fn new(b: Builder, reach: f32, two_sided: bool) -> Still {
        let (lo, hi) = b.verts.iter().fold((Vec3::ONE * 1e9, Vec3::ONE * -1e9), |(l, h), v| (l.min(v.pos), h.max(v.pos)));
        let walls = Walls::of(&b.verts, &b.idx, two_sided);
        Still { walls, mesh: Pending::new((b.verts,b.idx)), coarse: None, fine: None, centre: (lo + hi) * 0.5, radius: (hi - lo).len() * 0.5, reach, two_sided }
    }
    /// Hangs up what others are hidden by. From afar a wall covers too little to be worth it, and curved things are drawn
    /// in another shape there.
    pub fn veil(&self, v: &mut Veil, f: &Frustum, eye: Vec3, but: &impl Fn(Vec3) -> bool) {
        if !self.walls.is_empty() && self.coarse.is_none() && (self.centre - eye).len() - self.radius < self.reach.min(130.0) && f.sees(self.centre, self.radius) {
            v.hang(&self.walls, but);
        }
    }
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>, eye: Vec3, far: f32, upload: &mut bool) {
        let distance = (self.centre - eye).len() - self.radius;
        if distance < far.min(self.reach) {
            let item = |mesh, shadow| Fixed { mesh, model: Mat4::ID, centre: self.centre, radius: self.radius, shadow, two_sided: self.two_sided, flash: [0.0; 4] };
            let visible = s.sees(self.centre, self.radius);
            let shadow = s.casts(self.centre, self.radius);
            if !visible && !shadow { return; }
            // Ultra looks closely at what is near, Extreme at the whole street
            let close = match s.graphics.surfaces { 0..=4 => f32::MIN, 5 => 5.0, _ => 16.0 };
            let best = match &self.fine {
                Some(fine) if visible && distance < close => fine.poll(upload).unwrap_or(&self.mesh),
                _ => &self.mesh,
            };
            if let Some(coarse) = &self.coarse {
                let reach = [14., 22., 31., 46.][s.graphics.lod.min(3) as usize];
                if visible {
                    s.fixed.push(item(if distance > reach { coarse.get() } else { best.get() }, false));
                }
                if shadow {
                    let close = s.graphics.shadows >= 2 && distance < reach;
                    s.casters.push(item(if close { self.mesh.get() } else { coarse.get() }, true));
                }
            } else if visible {
                s.fixed.push(item(best.get(), shadow));
            } else {
                s.casters.push(item(self.mesh.get(), true));
            }
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct Spot {
    pub pos: Vec3,
    pub yaw: f32,
    pub r: f32,
}
pub struct Room {
    pub key: String,
    pub name: String,
    pub court: String,
    pub x0: f32,
    pub x1: f32,
    pub z0: f32,
    pub z1: f32,
    pub y: f32,
    pub h: f32,
}
#[derive(Clone)]
pub struct Door {
    pub pos: Vec3,
    pub base: f32,
    pub side: f32,
    pub size: Vec3,
    pub mid: Vec3,
    pub open: f32,
    pub was: bool,
    pub mesh: usize,
}
#[derive(Clone)]
pub struct Fire {
    pub pos: Vec3,
    pub size: f32,
    pub hearth: bool,
    pub village: bool,
    pub camp: String,
}
#[derive(Clone)]
pub struct Basin {
    pub pos: Vec3,
    pub r: f32,
    pub level: f32,
    /// Where drops land: a point on the water.
    pub hits: Vec<Vec3>,
}
#[derive(Clone)]
pub struct Lamp {
    pub pos: Vec3,
    /// Out in the open, where it is lit when it grows dark. Those in houses always are.
    pub street: bool,
    /// The room it hangs in, as `ink::render::Lamp` has it.
    pub room: [f32; 5],
}
impl Lamp {
    pub fn out(pos: Vec3) -> Lamp {
        Lamp { pos, street: true, room: [0.0; 5] }
    }
    fn within(pos: Vec3) -> Lamp {
        // a hand's breadth into the walls, so that what hangs on them is lit as well
        let of = |x0: f32, z0: f32, w: f32, d: f32, top: f32| [x0 - 0.15, z0 - 0.15, w + 0.3, d + 0.3, (top - pos.y).max(0.3)];
        let hall = hall_at(pos.x, pos.z).map(|h| {
            let (a, b) = h.half();
            of(h.x - a, h.z - b, a * 2.0, b * 2.0, CITY.h + h.h)
        });
        let room = hall.or_else(|| room_at(pos.x, pos.z).map(|r| of(r.x0, r.z0, r.x1 - r.x0, r.z1 - r.z0, r.y + r.h)));
        Lamp { pos, street: false, room: room.unwrap_or_default() }
    }
}
/// A shape waiting to be placed many times.
struct Form {
    v: Vec<(Vec3, Vec3)>,
    i: Vec<u32>,
    /// How far around each corner is, for posts with grain in them.
    turn: Vec<f32>,
}
impl Form {
    fn of(f: impl FnOnce(&mut Builder)) -> Form {
        let mut b = Builder::new();
        f(&mut b);
        Form { v: b.verts.iter().map(|v| (v.pos, v3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32).norm())).collect(), i: b.idx, turn: Vec::new() }
    }
    /// A round thing standing up, with flat ends.
    fn prism(top: f32, low: f32, n: usize) -> Form {
        let (mut v, mut i, mut turn) = (Vec::new(), Vec::new(), Vec::new());
        let ny = low - top;
        for k in 0..=n {
            let (s, c) = (k as f32 / n as f32 * TAU).sin_cos();
            let q = v3(s, ny, c).norm();
            v.push((v3(s * low, -0.5, c * low), q));
            v.push((v3(s * top, 0.5, c * top), q));
            turn.extend([k as f32 / n as f32; 2]);
            if k < n {
                let a = k as u32 * 2;
                i.extend([a, a + 2, a + 3]);
                if top > 0.0 {
                    i.extend([a, a + 3, a + 1]);
                }
            }
        }
        for (r, y) in [(low, -0.5), (top, 0.5)] {
            if r == 0.0 {
                continue;
            }
            let base = v.len() as u32;
            for k in 0..n {
                let (s, c) = (k as f32 / n as f32 * TAU).sin_cos();
                v.push((v3(s * r, y, c * r), v3(0., y * 2.0, 0.)));
            }
            for k in 1..n as u32 - 1 {
                i.extend(if y > 0.0 { [base, base + k, base + k + 1] } else { [base, base + k + 1, base + k] });
            }
        }
        Form { v, i, turn }
    }
    fn put(&self, b: &mut Builder, p: Vec3, q: Quat, s: Vec3, c: Rgb, m: u8) {
        let base = b.verts.len() as u32;
        let part = b.part;
        let k = v3(1.0 / s.x, 1.0 / s.y, 1.0 / s.z);
        b.verts.extend(self.v.iter().map(|(v, n)| vert(p + q.rot(v.scale(s)), q.rot(n.scale(k)).norm(), c, m, part)));
        if m == mat::WOOD && s.y < 60.0 {
            let own = ((p.x * 12.9898 + p.z * 78.233).sin().abs() * 997.0).fract() * 40.0;
            let w = s.x.max(s.z);
            for (i, (v, (at, _))) in b.verts[base as usize..].iter_mut().zip(&self.v).enumerate() {
                v.at = match self.turn.get(i) {
                    Some(t) => on(own + (at.y + 0.5) * s.y, t * w * PI, 0.0),
                    None if self.turn.is_empty() => continue,
                    None if w < 0.84 => ring(own / 40.0, at.x * s.x, at.z * s.z),
                    None => on(20.0 + own + at.x * s.x, 1.9 + at.z * s.z, BOARDS),
                };
            }
        }
        b.idx.extend(self.i.iter().map(|i| i + base));
    }
}
/// What something is made of, judged by its colour.
pub fn stuff(kind: u8, lit: bool, c: Rgb, s: Vec3) -> u8 {
    if lit {
        return if kind == 0 { mat::WINDOW } else { mat::GLOW };
    }
    let (r, g, b) = (c.0 as f32, c.1 as f32, c.2 as f32);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let sat = (hi - lo) / hi.max(1.0);
    let warm = r >= g && g >= b;
    if warm && sat > 0.55 && g > 0.62 * r && r > 180.0 || hi < 75.0 && b >= r {
        return mat::METAL;
    }
    if warm && sat > 0.26 && hi < 185.0 && g < 0.86 * r {
        // nobody turns balls out of wood
        return if matches!(kind, 1..=4) { mat::CRUST } else { mat::WOOD };
    }
    let big = s.x.max(s.z) > 2.0 && s.y > 1.4 || kind == 6 && s.x > 2.0;
    if sat < 0.21 && hi > 95.0 && hi < 215.0 && big && (kind == 0 || kind == 6) {
        return mat::STONE;
    }
    if kind == 1 && g > r && g > b {
        return mat::LEAVES;
    }
    // steps, plinths, kerbs and posts are cut from one stone
    if sat < 0.21 && hi > 95.0 && hi < 215.0 && matches!(kind, 0 | 5 | 6 | 7) && s.x.max(s.y).max(s.z) > 0.5 {
        return mat::ROCK;
    }
    mat::PLAIN
}

static ROOMS: OnceLock<Vec<Room>> = OnceLock::new();
/// The room of a castle that a point lies in.
pub fn room_at(x: f32, z: f32) -> Option<&'static Room> {
    ROOMS.get()?.iter().find(|q| x > q.x0 && x < q.x1 && z > q.z0 && z < q.z1)
}
/// Under a roof: the height of its floor and how far up the ceiling is.
pub fn indoors(x: f32, z: f32) -> Option<(f32, f32)> {
    if frontier::shelter(x,z) { return Some((soil(x,z),3.7)); }
    if let Some(h) = houses::shelter(x, z) { return Some(h); }
    hall_at(x, z).map(|h| (CITY.h, h.h)).or_else(|| room_at(x, z).map(|r| (r.y, r.h)))
}

/// The same for somebody whose height counts too: whoever is upstairs has another floor and another ceiling.
pub fn indoors_at(p: Vec3) -> Option<(f32, f32)> {
    houses::shelter_of(p).or_else(|| indoors(p.x, p.z))
}

pub struct Built {
    pub still: Vec<Still>,
    pub solids: Solids,
    pub spots: HashMap<String, Spot>,
    pub lamps: Vec<Lamp>,
    pub fires: Vec<Fire>,
    pub chimneys: Vec<Vec3>,
    /// In front of the doors of ordinary houses.
    pub porches: Vec<Vec3>,
    pub trees: Vec<[f32; 2]>,
    pub doors: Vec<Door>,
    pub door_mesh: Vec<gl::Mesh>,
    pub mills: Vec<Vec3>,
    pub sails: gl::Mesh,
    pub beam: Vec3,
    pub ray: gl::Mesh,
    pub basins: Vec<Basin>,
    pub pools: Vec<Still>,
    pub signs: Vec<(gl::Mesh, Vec3, f32)>,
    pub paint: gl::Texture,
    pub hangs: Vec<(Vec3, f32, gl::Mesh)>,
    /// The ground under everything in the towns.
    pub plots: Vec<Plot>,
    /// The stairs of each dungeon, from the middle of their upper door.
    pub stairs: [Pending; lore::wells::GATES.len()],
    /// Where the coaches stop.
    pub stops: Vec<posts::Stop>,
}
/// The stairs are laid when somebody comes near them.
fn stairs() -> [Pending; lore::wells::GATES.len()] {
    std::array::from_fn(|d| Pending::later(move || stairwell::whole(d)))
}
const CELL: f32 = 24.0;
type Cells = HashMap<(i32, i32, bool), Builder>;
fn cell(c: &mut Cells, p: Vec3, small: bool) -> &mut Builder {
    c.entry(((p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32, small)).or_default()
}
pub const WOODEN: Rgb = hex(0x6b4538);
pub const GOLD: Rgb = hex(0xd9a441);

fn stills(cells: Cells) -> Vec<Still> {
    cells.into_iter().map(|((.., small), b)| Still::new(b, if small { 95.0 } else { 1e9 }, false)).collect()
}
/// Offshore peaks in the original layout are single cones. Break their
/// silhouettes into asymmetric ridges, with snow on the higher shoulders.
fn offshore(b: &mut Builder, p: Vec3, size: Vec3, colour: Rgb) {
    let seed = p.x * 0.172 + p.z * 0.231;
    let base = p - Vec3::Y * (size.y * 0.5);
    let height = size.y * (0.50 + 0.14 * seed.sin());
    let lean = Vec3::heading(seed) * (size.x * 0.23);
    let point = |ring: usize, j: usize| {
        let t = ring as f32 / 9.;
        let a = (j % 29) as f32 * TAU / 29.;
        let ridge = (a * 5. + seed + t).sin() * 0.13 + (a * 11. - seed).sin() * 0.095;
        let rough = (a * 7. + t * 19. + seed).sin() * 0.054;
        let radius = size.x * (1. - t).powf(0.82) * (0.91 + ridge + rough);
        let rise = height * (t + (t * PI).sin() * (ridge * 0.41 + rough));
        base + lean * t + Vec3::heading(a) * radius + Vec3::Y * rise
    };
    for ring in 0..9 {
        for j in 0..29 {
            let (a, c) = (point(ring, j), point(ring, j + 1));
            let (d, e) = (point(ring + 1, j), point(ring + 1, j + 1));
            let cap = ease(0.61, 0.91, (d.y - base.y) / height + 0.08 * (seed + j as f32 * 2.).sin());
            let tone = colour.lit(0.66 + ring as f32 * 0.04).mix(hex(0xe4eeff), cap);
            b.tri([a, c, d], tone, mat::PLAIN);
            if ring < 8 { b.tri([d, c, e], tone, mat::PLAIN); }
        }
    }
}
/// A heap of simple shapes as they were written down: box, ball, round, orb, bead, cone, cyl, bell, gem, ring.
struct Heap {
    kind: Vec<u8>,
    tint: Vec<Rgb>,
    place: Vec<Vec3>,
    turn: Vec<[f32; 4]>,
    size: Vec<Vec3>,
}
fn heap(f: &mut Bin) -> Heap {
    let n = f.i32() as usize;
    let kind: Vec<u8> = (0..n).map(|_| f.u8()).collect();
    let tint: Vec<Rgb> = (0..n).map(|_| f.rgb()).collect();
    let mut place = vec![Vec3::ZERO; n];
    let mut turn = vec![[0f32; 4]; n];
    let mut size = vec![Vec3::ZERO; n];
    place.iter_mut().for_each(|p| p.x = f.i32() as f32 / 500.0);
    place.iter_mut().for_each(|p| p.y = f.i32() as f32 / 500.0);
    place.iter_mut().for_each(|p| p.z = f.i32() as f32 / 500.0);
    for k in 0..4 {
        turn.iter_mut().for_each(|q| q[k] = f.i16() as f32 / 32767.0);
    }
    size.iter_mut().for_each(|p| p.x = f.i32() as f32 / 1000.0);
    size.iter_mut().for_each(|p| p.y = f.i32() as f32 / 1000.0);
    size.iter_mut().for_each(|p| p.z = f.i32() as f32 / 1000.0);
    Heap { kind, tint, place, turn, size }
}
/// Imported ruins use one flat datum for a twelve-metre ring. Move the
/// shaft and capital with their own plinth, retaining the original joints.
fn ground_ruins(h: &mut Heap) {
    let key = |p: Vec3| (p.x.to_bits(), p.z.to_bits());
    let mut offsets = HashMap::new();
    for (i, &p) in h.place.iter().enumerate() {
        if h.tint[i] == hex(0x8f867d) && h.size[i] == v3(1.6, 0.4, 1.6) {
            offsets.insert(key(p), soil(p.x, p.z) + 0.2 - p.y);
        }
    }
    for (i, p) in h.place.iter_mut().enumerate() {
        let c = h.tint[i];
        if c == hex(0x8f867d) || c == hex(0xa59c92) {
            if let Some(dy) = offsets.get(&key(*p)) {
                p.y += dy;
                if c == hex(0x8f867d) {
                    // Extend the buried portion on the downhill side.
                    h.size[i].y += 0.65;
                    p.y -= 0.325;
                }
            }
        } else if c == hex(0x988f86) && h.size[i] == v3(1.4, 0.5, 0.8) {
            p.y = soil(p.x, p.z) + 0.14;
        } else if c == hex(0x6f8a4c) && h.size[i] == v3(5., 0.3, 4.) {
            p.y = soil(p.x, p.z) - 0.08;
        }
    }
}

/// What was built beside the roads goes up and down with the ground when they are dug and banked: each thing in one piece.
fn follow_the_ground(h: &mut Heap) {
    let mut left: Vec<usize> = (0..h.place.len()).filter(|&i| {
        let (p, c) = (h.place[i], h.tint[i]);
        let ruin = c == hex(0x8f867d) || c == hex(0xa59c92) || c == hex(0x988f86) && h.size[i] == v3(1.4, 0.5, 0.8) || c == hex(0x6f8a4c) && h.size[i] == v3(5., 0.3, 4.);
        !ruin && moved(p.x, p.z).abs() > 0.02 && gate_near(p.x, p.z).is_none()
    }).collect();
    while let Some(i) = left.pop() {
        let mut group = vec![i];
        let mut k = 0;
        while k < group.len() {
            let p = h.place[group[k]];
            left.retain(|&j| {
                let near = (h.place[j] - p).flat() < 1.7;
                if near { group.push(j); }
                !near
            });
            k += 1;
        }
        let mid = group.iter().fold(Vec3::ZERO, |s, &j| s + h.place[j]) * (1.0 / group.len() as f32);
        let up = moved(mid.x, mid.z);
        if std::env::var("MOVED").is_ok() {
            println!("group {:.1} {:.1}: {} pieces, up {up:.2}, wide {:.1}, off {:.2}", mid.x, mid.z, group.len(), group.iter().map(|&j| (h.place[j] - mid).flat()).fold(0.0, f32::max), group.iter().map(|&j| (moved(h.place[j].x, h.place[j].z) - up).abs()).fold(0.0, f32::max));
        }
        group.iter().for_each(|&j| h.place[j].y += up);
    }
}

#[test]
fn ruin_shafts_rest_on_local_ground() {
    let mut h = heap(&mut Bin::new(include_bytes!("../../assets/world.bin")));
    ground_ruins(&mut h);
    let mut count = 0;
    for (i, p) in h.place.iter().enumerate() {
        if h.tint[i] == hex(0xa59c92) && h.kind[i] >> 1 == 6 {
            assert!((p.y - h.size[i].y * 0.5 - soil(p.x, p.z)).abs() < 0.005);
            count += 1;
        }
    }
    assert!(count > 400);
}

/// A curved piece, remembered so that it can be made again with more care.
struct Piece {
    kind: u8,
    m: u8,
    part: u8,
    tint: Rgb,
    at: Vec3,
    turn: Quat,
    size: Vec3,
}
/// Round things truly round, and with edges that are worn instead of cut: posts, barrels, baskets, bells, bushes.
fn carefully(l: &[Piece]) -> Builder {
    let mut b = Builder::new();
    for p in l {
        b.part = p.part;
        let (s, w) = (p.size, p.size.x.max(p.size.z));
        b.push(Mat4::trs(p.at, p.turn, Vec3::ONE));
        let sides = ((w * 46.0).sqrt() * 9.0).clamp(12.0, 72.0) as usize;
        match p.kind {
            1..=4 if p.m == mat::LEAVES => super::flora::shrub(&mut b, s * 0.5, p.tint, p.at.x * 3.1 + p.at.z * 1.7),
            1..=4 => {
                b.ball(Vec3::ZERO, s * 0.5, p.tint, p.m, (sides / 2).clamp(8, 28));
            }
            5..=7 => {
                let (low, top) = (0.5, match p.kind { 5 => 0.0, 6 => 0.5, _ => 0.33 });
                // how far in the edge is worn: a finger's breadth, less on small things
                let e = (w.min(s.y) * 0.09).min(0.022) / w;
                let h = e * w / s.y;
                let mut prof = vec![(0.0, -0.5), (low - e, -0.5), (low - e * 0.3, -0.5 + h * 0.3), (low, -0.5 + h)];
                // long posts are never quite straight
                let n = if p.kind == 5 { 1 } else { 4 };
                prof.extend((1..n).map(|i| i as f32 / n as f32).map(|t| (low + (top - low) * t, t - 0.5)));
                if top > 0.0 {
                    prof.extend([(top, 0.5 - h), (top - e * 0.3, 0.5 - h * 0.3), (top - e, 0.5), (0.0, 0.5)]);
                } else {
                    prof.push((0.0, 0.5));
                }
                let real: Vec<(f32, f32)> = prof.iter().map(|(r, y)| (r * w, y * s.y)).collect();
                b.push(Mat4::trs(Vec3::ZERO, Quat::ID, v3(s.x / w, 1.0, s.z / w)));
                rounded(&mut b, &real, sides, p.tint, p.m);
                b.pop();
            }
            _ => {
                b.cube(Vec3::ZERO, s, p.tint, p.m);
            }
        }
        b.pop();
    }
    b
}
/// A lathe that keeps the flat ends flat and only rounds the edge between.
fn rounded(b: &mut Builder, prof: &[(f32, f32)], sides: usize, c: Rgb, m: u8) {
    let n = prof.len();
    // ends of their own, so that the light on them does not bend towards the side
    if prof[1].1 == prof[0].1 {
        b.lathe(Vec3::ZERO, &prof[..2], sides, c, m);
        b.lathe(Vec3::ZERO, &prof[1..if prof[n - 1].1 == prof[n - 2].1 { n - 1 } else { n }], sides, c, m);
    } else {
        b.lathe(Vec3::ZERO, prof, sides, c, m);
    }
    if prof[n - 1].1 == prof[n - 2].1 {
        b.lathe(Vec3::ZERO, &prof[n - 2..], sides, c, m);
    }
}
/// Builds shapes into the squares they stand in.
fn pieces(h: Heap, lamps: &[Lamp], cells: &mut Cells, tell: &mut dyn FnMut(f32)) -> Vec<Still> {
    let Heap { kind, tint, place, turn, size } = h;
    let n = kind.len();
    // Only curved pieces have duplicate geometry. Keep boxes and boards shared.
    let mut extras: HashMap<(i32,i32),joinery::Kit> = HashMap::new();
    let mut curves = Cells::new();
    let mut simple = Cells::new();
    let mut closely: HashMap<(i32, i32, bool), Vec<Piece>> = HashMap::new();
    let round = |d: usize| Form::of(|b| { b.ball(Vec3::ZERO, Vec3::ONE * 0.5, GOLD, 0, d); });
    let gem = Form::of(|b| {
        for i in 0..4 {
            let (a, c) = (i as f32 * PI / 2.0, (i + 1) as f32 * PI / 2.0);
            let (p, q) = (v3(a.sin() * 0.5, 0., a.cos() * 0.5), v3(c.sin() * 0.5, 0., c.cos() * 0.5));
            b.tri([p, q, v3(0., 0.5, 0.)], GOLD, 0);
            b.tri([q, p, v3(0., -0.5, 0.)], GOLD, 0);
        }
    });
    let ring = Form::of(|b| {
        let w = |i: usize, k: usize| {
            let (a, c) = (i as f32 / 40.0 * TAU, k as f32 / 6.0 * TAU);
            let r = 0.5 + 0.025 * c.cos();
            (v3(r * a.cos(), r * a.sin(), 0.025 * c.sin()), v3(c.cos() * a.cos(), c.cos() * a.sin(), c.sin()))
        };
        for i in 0..=40 {
            for k in 0..=6 {
                let (p, q) = w(i, k);
                b.verts.push(vert(p, q, GOLD, 0, 0));
                if i < 40 && k < 6 {
                    let a = (i * 7 + k) as u32;
                    b.idx.extend([a, a + 7, a + 8, a, a + 8, a + 1]);
                }
            }
        }
    });
    let bead = round(3);
    let balls = [round(4), round(6), round(9), round(14)];
    let sides = [6, 9, 14, 22, 32];
    let tubes = sides.map(|n| Form::prism(0.5, 0.5, n));
    let cones = sides.map(|n| Form::prism(0.0, 0.5, n));
    let bells = sides.map(|n| Form::prism(0.33, 0.5, n));
    let fine = |r: f32| -> usize { if r < 0.16 { 0 } else if r < 0.5 { 1 } else if r < 1.6 { 2 } else if r < 4.0 { 3 } else { 4 } };
    for i in 0..n {
        if i % 256 == 0 {
            tell(i as f32 / n as f32);
        }
        let (k, lit) = (kind[i] >> 1, kind[i] & 1 == 1);
        let (p, s, c) = (place[i], size[i], tint[i]);
        let q = turn[i];
        let q = Quat { x: q[0], y: q[1], z: q[2], w: q[3] }.norm();
        let top = s.x.max(s.y).max(s.z);
        // Use the playable sword on the smith's wall and on Silverleaf's racks.
        // Scroll placeholders at the elven armour counters become small suits on stands.
        if k==6 && (s-v3(0.14,0.36,0.14)).len()<0.003 {
            if let Some((_,yaw)) = [(v3(1031.12,0.,-521.12),8.639),(v3(1063.195,0.,-1278.195),-0.785)]
                .into_iter().find(|(centre,_)| (p-*centre).flat()<3.8) {
                let b=cell(cells,p,true);
                b.push(Mat4::trs(p-Vec3::Y*0.1,Quat::axis(Vec3::Y,yaw),Vec3::ONE));
                let metal=hex(if c.0>210 {0xb6cbd7} else {0x628f92});
                b.next().lathe(Vec3::ZERO,&[(0.,0.),(0.142,0.),(0.142,0.035),(0.035,0.05),(0.035,0.22)],10,GOLD,mat::METAL);
                b.next().lathe(Vec3::ZERO,&[(0.119,0.12),(0.097,0.2),(0.141,0.34),(0.067,0.4),(0.,0.4)],12,metal,mat::METAL);
                for sign in [-1.,1.] {
                    b.next().ball(v3(0.13*sign,0.33,0.),v3(0.059,0.06,0.095),metal,mat::METAL,4);
                }
                b.next().ball(v3(0.,0.47,0.),v3(0.087,0.102,0.086),metal,mat::METAL,5);
                b.next().cube(v3(0.,0.481,0.078),v3(0.119,0.019,0.02),hex(0x282234),mat::METAL);
                b.next().ball(v3(0.,0.31,0.134),v3(0.03,0.047,0.019),GOLD,mat::METAL,4);
                b.pop();
                continue;
            }
        }
        let rack = k==0 && (s.x-0.14).abs()<0.001 && (s.z-0.05).abs()<0.001 && (1.19..1.81).contains(&s.y) && c==hex(0xcfd6da);
        let leaf = k==8 && (s-v3(0.1,0.8,0.05)).len()<0.003 && c==hex(0xdfeef0);
        if rack || leaf {
            let b=cell(cells,p,true);
            let scale=if leaf {0.64} else {s.y/0.89};
            let at=p-Vec3::Y*(if leaf {0.14} else {s.y*0.5+0.125*scale});
            b.push(Mat4::trs(at,Quat::axis(Vec3::Y,if leaf {p.x*0.3} else {0.}),Vec3::ONE*scale));
            let sword=crate::actors::gear::Weapon::Sword.model();
            b.append(&sword.verts,&sword.idx);
            b.pop();
            continue;
        }
        if k==7 && (s-v3(0.85,1.,0.6)).len()<0.003 {
            let b=cell(cells,p,false);
            b.push(Mat4::trs(p,q,v3(1.,1.,0.76)));
            b.next().lathe(Vec3::ZERO,&[(0.,-0.5),(0.37,-0.5),(0.3,-0.27),(0.43,0.18),(0.42,0.34),(0.21,0.49),(0.,0.49)],16,c,mat::METAL);
            for (y,r) in [(-0.49,0.38),(-0.31,0.33),(0.42,0.34)] {
                b.next().lathe(Vec3::ZERO,&[(r,y),(r,y+0.045),(0.88*r,y+0.06)],16,GOLD,mat::METAL);
            }
            b.next().ball(v3(0.,0.25,0.42),v3(0.09,0.14,0.045),GOLD,mat::METAL,5);
            b.pop();
            continue;
        }
        // what glows right where a street lamp hangs is its glass
        let lantern = lit && top < 1.2 && lamps.iter().any(|l| l.street && (l.pos - p).len() < 0.9);
        let m = if lantern { mat::LAMP } else { stuff(k, lit, c, s) };
        if k == 0 && !lantern && q.x.abs()+q.z.abs() < 0.001 {
            if let Some(item) = joinery::module(s, lit, c) {
                extras.entry(((p.x/CELL).floor() as i32,(p.z/CELL).floor() as i32)).or_default().push((item,p,q));
            }
        }
        if k == 5 && s.x > 75. && s.y > 60. && (2040.0..2350.0).contains(&p.flat()) {
            // The old ring of distant peaks now crosses the new, playable coast.
            if shore(p.x as f64, p.z as f64) < -(s.x as f64 * 1.24) {
                offshore(cell(cells, p, false), p, s, c);
            }
            continue;
        }
        let curved = (1..=7).contains(&k) && top < 10.;
        let b = if curved { cell(&mut curves, p, top < 0.75) } else { cell(cells, p, top < 0.75) };
        // rows of shingles and planks are one surface, not hundreds of outlined tiles
        let thin = k == 0 && s.y < 0.17 && s.x < 4.0 && s.z < 4.0 && top > 0.6 && q.x.abs() + q.z.abs() > 0.02;
        let plank = k == 0 && s.y < 0.12 && q.x.abs() + q.y.abs() + q.z.abs() < 0.02 && top > 3.0;
        // carpets lie flat as well, but nobody ever planed one
        let rug = k == 0 && s.y < 0.05 && s.x.min(s.z) > 1.0 && q.x.abs() + q.z.abs() < 0.02 || plank && m == mat::PLAIN;
        let m = if thin { mat::ROOF } else if rug { mat::CLOTH } else if plank { mat::WOOD } else { m };
        if thin || plank {
            b.part = 90 + (thin as u8) * 7;
        } else {
            b.part = ((i as u32).wrapping_mul(37) & 63) as u8;
        }
        let w = s.x.max(s.z);
        if k == 0 {
            let own = (p.x * 12.9898 + p.y * 37.719 + p.z * 78.233).sin().abs() * 997.0;
            let from = b.verts.len();
            b.hewn(p, q, s.max(Vec3::ONE * 1e-3), c, m, own.fract());
            if plank && m == mat::WOOD {
                // a wide plank of old is four boards now, and they end where the carpenter ran out
                for v in b.verts[from..].iter_mut().filter(|v| v.normal[1] > 100) {
                    let across = if s.z > s.x { (v.pos.x - p.x) / s.x } else { (v.pos.z - p.z) / s.z } + 0.5;
                    let along = if s.z > s.x { v.pos.z - p.z + s.z * 0.5 } else { v.pos.x - p.x + s.x * 0.5 };
                    v.at = on(own.fract() * 40.0 + along, across * (s.x.min(s.z) / BOARD).round().max(1.0) * BOARD, PLANKED);
                }
            }
            continue;
        }
        let form = match k {
            1 => &balls[if top < 0.45 { 0 } else if top < 1.6 { 1 } else { 2 }],
            2..=4 => &balls[if top < 0.25 { 0 } else if top < 0.7 { 1 } else if top < 2.5 { 2 } else { 3 }],
            5 => &cones[fine(w)],
            6 => &tubes[fine(w)],
            7 => &bells[fine(w)],
            8 => &gem,
            _ => &ring,
        };
        let size = s.max(Vec3::ONE * 1e-3);
        form.put(b, p, q, size, c, m);
        if curved {
            closely.entry(((p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32, top < 0.75)).or_default().push(Piece { kind: k, m, part: b.part, tint: c, at: p, turn: q, size });
            let proxy = cell(&mut simple, p, top < 0.75);
            proxy.part = b.part;
            let sides = fine(w).saturating_sub(2);
            let shape = match k {
                5 => &cones[sides],
                6 => &tubes[sides],
                7 => &bells[sides],
                _ if top < 0.8 => &bead,
                _ if top < 2.5 => &balls[0],
                _ => &balls[1],
            };
            shape.put(proxy, p, q, size, c, m);
        }
    }
    // Build the small pieces only when their street first comes into view.
    let trim = extras.into_values().map(|kit| {
        let (lo, hi) = kit.iter().fold((kit[0].1, kit[0].1), |(lo,hi), &(item,p,_)| {
            let r = match item {
                joinery::Detail::Timber {width,height,..} => width.hypot(height)*0.5+0.5,
                joinery::Detail::Eaves(size) => size.len()*0.5+1.,
                _ => 3.8,
            };
            (lo.min(p-Vec3::ONE*r),hi.max(p+Vec3::ONE*r))
        });
        let near = kit.clone();
        Still {
            mesh: Pending::later(move || joinery::make(&kit,false)),
            fine: Some(DetailMesh::new(move || joinery::make(&near,true))),
            coarse: None, centre: (lo+hi)*0.5, radius: (hi-lo).len()*0.5,
            reach: 122., two_sided: true, walls: Walls::default(),
        }
    });
    trim.chain(curves.into_iter().map(|(key, b)| {
        let mut group = Still::new(b, if key.2 { 95. } else { 1e9 }, false);
        let proxy = simple.remove(&key).unwrap();
        group.coarse = Some(Pending::new((proxy.verts,proxy.idx)));
        group.fine = closely.remove(&key).map(|l| DetailMesh::new(move || carefully(&l)));
        group
    })).collect()
}
impl Built {
    /// The same places once more, without anything to look at.
    pub fn again(&self) -> Built {
        let nothing = || Builder::new().upload();
        Built {
            still: Vec::new(), solids: Solids::default(), spots: self.spots.clone(), lamps: self.lamps.clone(), fires: self.fires.clone(), chimneys: self.chimneys.clone(), porches: self.porches.clone(), trees: Vec::new(),
            doors: self.doors.clone(), door_mesh: Vec::new(), mills: self.mills.clone(), sails: nothing(), beam: self.beam, ray: nothing(), basins: self.basins.clone(), pools: Vec::new(), signs: Vec::new(),
            paint: gl::Texture::new(1, 1, gl::Kind::Rgba8, None, false, false), hangs: Vec::new(), plots: self.plots.clone(), stairs: stairs(), stops: self.stops.clone(),
        }
    }
    pub fn spot(&self, k: &str) -> Spot {
        self.spots.get(k).copied().unwrap_or_else(|| { eprintln!("no place called {k}"); Spot { pos: Vec3::ZERO, yaw: 0.0, r: 0.0 } })
    }
    /// Places in a numbered row, such as `inn.seats`.
    pub fn row(&self, k: &str) -> Vec<Spot> {
        (0..).map_while(|i| self.spots.get(&format!("{k}.{i}")).copied()).collect()
    }
    /// `tell` hears how much of it is done, from 0 to 1.
    pub fn new(title: &Font, plain: &Font, tell: &mut dyn FnMut(f32)) -> Built {
        let mut f = Bin::new(include_bytes!("../../assets/world.bin"));
        let mut cells = Cells::new();
        let mut heap = heap(&mut f);
        // the slender roofs of the elves
        let np = f.i32() as usize;
        let mut spire = Form { v: (0..np).map(|_| (v3(f.f32(), f.f32(), f.f32()), Vec3::ZERO)).collect(), i: Vec::new(), turn: Vec::new() };
        spire.v.iter_mut().for_each(|v| v.1 = v3(f.f32(), f.f32(), f.f32()));
        spire.i = f.list(|f| f.i16() as u16 as u32);
        let mut spires = f.list(|f| (f.floats::<5>(), f.rgb()));
        // flags on their poles
        let mut flags = f.list(|f| (f.floats::<5>(), f.rgb()));
        let mut signs = f.list(|f| (f.text(), f.text(), f.floats::<6>()));
        let mut hangs = f.list(|f| (f.text(), f.floats::<4>(), f.rgb()));
        let mut solids = Solids::default();
        for b in f.list(|f| f.floats::<7>()) {
            if b[6] == 0.0 && !sylvanor::old_block(&b) && !frontier::replaced(b[0],b[1]) {
                solids.block(Block { x: b[0], z: b[1], a: b[2], b: b[3], h: b[4], round: b[5] > 0.0 });
            }
        }
        for d in f.list(|f| f.floats::<6>()) {
            // a ramp runs from its foot in the south up to the floor in the north
            solids.deck(Deck { x0: d[0], x1: d[1], z0: d[2], z1: d[3], h0: d[4], h1: d[5], across: false });
        }
        let rooms = f.list(|f| {
            let (key, name, court) = (f.text(), f.text(), f.text());
            let v = f.floats::<6>();
            Room { key, name, court, x0: v[0], x1: v[1], z0: v[2], z1: v[3], y: v[4], h: v[5] }
        });
        let _ = ROOMS.set(rooms);
        let mut lamps: Vec<Lamp> = f.list(|f| f.floats::<5>()).into_iter().map(|l| if l[3] > 0.0 { Lamp::out(v3(l[0], l[1], l[2])) } else { Lamp::within(v3(l[0], l[1], l[2])) }).collect();
        let mut fires: Vec<Fire> = f.list(|f| (f.floats::<6>(), f.text())).into_iter().map(|(v, camp)| Fire { pos: v3(v[0], v[1], v[2]), size: v[3], hearth: v[4] > 0.0, village: v[5] > 0.0, camp }).collect();
        let points = |f: &mut Bin| f.list(|f| v3(f.f32(), f.f32(), f.f32()));
        let (mut chimneys, mut porches) = (points(&mut f), points(&mut f));
        let trees = f.list(|f| f.floats::<2>());
        let (mut doors, mut door_mesh, mut made) = (Vec::new(), Vec::new(), Vec::new());
        for (v, c, m) in f.list(|f| (f.floats::<8>(), f.rgb(), f.floats::<3>())) {
            let key = (v[5].to_bits(), v[6].to_bits(), v[4] > 0.0);
            let mesh = made.iter().position(|k| *k == key).unwrap_or_else(|| {
                let (w, h, d, s) = (v[5], v[6], v[7], v[4]);
                let mut b = Builder::new();
                let x = -s * w * 0.5;
                b.cube(v3(x, h * 0.5, 0.), v3(w, h, d), c, mat::WOOD);
                for i in 1..4 {
                    b.next().cube(v3(x - w * 0.5 + w * i as f32 / 4.0, h * 0.5, 0.), v3(0.03, h * 0.98, d + 0.02), c.lit(0.6), mat::WOOD);
                }
                let iron = if h > 4.0 { GOLD } else { hex(0x3a2d33) };
                for y in [0.25, 0.75] {
                    b.next().cube(v3(x, h * y, 0.), v3(w * 0.9, 0.14, d + 0.05), iron, mat::METAL);
                }
                b.next().ball(v3(-s * (w - 0.16), 1.15, d * 0.5 + 0.05), Vec3::ONE * 0.07, GOLD, mat::METAL, 14);
                b.next().ball(v3(-s * (w - 0.16), 1.15, -d * 0.5 - 0.05), Vec3::ONE * 0.07, GOLD, mat::METAL, 14);
                door_mesh.push(b.upload());
                made.push(key);
                made.len() - 1
            });
            doors.push(Door { pos: v3(v[0], v[1], v[2]), base: v[3], side: v[4], size: v3(v[5], v[6], v[7]), mid: v3(m[0], m[1], m[2]), open: 0.0, was: false, mesh });
        }
        let mills = points(&mut f);
        let beam = v3(f.f32(), f.f32(), f.f32());
        let mut wet = Cells::new();
        let mut basins = Vec::new();
        for (v, bowls, jets) in f.list(|f| (f.floats::<8>(), f.list(|f| f.floats::<4>()), f.list(|f| f.floats::<6>()))) {
            if (v[6]-4.24).abs()<0.01 && bowls.len()==2 {
                let centre = v3(v[0],v[1],v[2]);
                joinery::basin(cell(&mut cells,centre,false), centre);
            }
            basins.push(fountain(cell(&mut wet, v3(v[0], v[1], v[2]), false), v, &bowls, &jets));
        }
        let mut spots = HashMap::new();
        for (k, v) in f.list(|f| (f.text(), f.floats::<5>())) {
            // places written without a height stand on the ground
            let y = if v[1] == 0.0 { solids.height(v[0], v[2]) } else { v[1] };
            spots.insert(k, Spot { pos: v3(v[0], y, v[2]), yaw: v[3], r: v[4] });
        }
        clear_doorways(&mut heap, &mut solids, &mut lamps, &porches, &doors, &mut spots);
        let removed: Vec<_> = heap.place.iter().zip(&heap.size)
            .map(|(&p, &size)| frontier::replaced(p.x,p.z) || sylvanor::old_part(p,size)).collect();
        discard(&mut heap,&removed);
        // the old inn of the capital and the old hall of the Guild have made way for larger houses
        {
            let h = lore::places::HOUSES.iter().find(|h| h.town == "Lightholm" && h.inn()).unwrap();
            // and so have the step before its door and the lamps that stood on either side of that
            let gone = |x: f32, z: f32| (x - h.x).abs() < 9.0 && (z - 20.8).abs() < 6.9 || (x - h.x).abs() < 3.0 && (12.4..14.0).contains(&z)
                // the hall, with the step before its door, and the room of the guildmaster that lay far away from everything
                || (x + 20.5).abs() < 13.8 && (z - 43.0).abs() < 10.8 || (-6.8..-5.4).contains(&x) && (z - 43.0).abs() < 3.0 || (x - 2660.0).abs() < 40.0 && z.abs() < 40.0;
            let l: Vec<bool> = heap.place.iter().map(|p| gone(p.x, p.z)).collect();
            discard(&mut heap, &l);
            solids.clear_out(gone);
            lamps.retain(|q| !gone(q.pos.x, q.pos.z));
            fires.retain(|q| !gone(q.pos.x, q.pos.z));
            chimneys.retain(|q| !gone(q.x, q.z));
            signs.retain(|q| !gone(q.2[0], q.2[2]));
            hangs.retain(|q| ((q.1[0] - h.x).abs() > 10.0 || (q.1[2] - 19.0).abs() > 8.0) && ((q.1[0] + 20.5).abs() > 15.5 || (q.1[2] - 43.0).abs() > 11.0));
            spots.retain(|k, _| !["inn.", "guild.", "office."].iter().any(|p| k.starts_with(p)));
        }
        let mut plots = plots::sort_out(&mut heap, &mut solids, plots::Rest { spires: &mut spires, flags: &mut flags, lamps: &mut lamps, chimneys: &mut chimneys, porches: &mut porches });
        let roof = frontier::model(include_bytes!("../../assets/leaf_vault.mesh"), None);
        for (v, c) in spires {
            if v[3] == 0.0 || sylvanor::old_spire(&v) { continue; }
            let b = cell(&mut cells, v3(v[0], v[1], v[2]), false);
            b.next();
            // The imported 14-sided spire has an open underside.
            let p = v3(v[0],v[1],v[2]);
            let r = v[3]*0.5;
            b.next().lathe(p, &[(0.,-0.09),(r,-0.09),(r+0.035,-0.04),(r,0.015),(0.,0.015)], 14, GOLD, mat::METAL);
            b.next();
            if v[3] > 3. && v[0] > 700. && v[2] < 190. {
                b.push(Mat4::trs(p, Quat::ID, v3(r*1.04,v[4],r*1.04)));
                b.append(&roof.verts,&roof.idx);
                b.pop();
                continue;
            }
            spire.put(b, v3(v[0], v[1], v[2]), Quat::ID, v3(v[3], v[4], v[3]), c, mat::ROOF);
        }
        tell(0.02);
        let mut cloth = Cells::new();
        for (v, c) in flags {
            if v[4] == 0.0 { continue; }
            let p = v3(v[0], v[1], v[2]);
            let b = cell(&mut cloth, p, false);
            b.next().push(Mat4::trs(p, Quat::axis(Vec3::Y, v[3]), Vec3::ONE * v[4]));
            // hangs in soft folds and ends in two tails
            let at = |i: usize, j: usize| {
                let (x, y) = (i as f32 / 8.0, j as f32 / 6.0);
                let tail = 1.40 - 0.35 * (1.0 - (2.0 * x - 1.0).abs());
                v3(x * 1.2, -0.05 * x - y * tail, (x * 7.0 + y * 1.5).sin() * 0.07 * x)
            };
            for i in 0..8 {
                for j in 0..6 {
                    b.quad([at(i, j + 1), at(i + 1, j + 1), at(i + 1, j), at(i, j)], if j == 0 || i == 0 { c.lit(0.82) } else { c }, mat::CLOTH);
                }
            }
            b.pop();
        }
        let gates = open_gates(&mut heap, &mut solids, &mut lamps, &mut signs, &mut spots);
        ground_ruins(&mut heap);
        follow_the_ground(&mut heap);
        pave(&heap, &mut solids);
        sylvanor::walls(&mut cells, &mut solids);
        let tree = sylvanor::tree(&mut solids);
        masonry(&mut cells, &mut solids, &mut lamps, &mut plots);
        tell(0.04);
        let mut laid = lay_out(&mut heap);
        laid.extend(houses::build(&mut solids, houses::Things { signs: &mut signs, lamps: &mut lamps, fires: &mut fires, chimneys: &mut chimneys, spots: &mut spots }));
        laid.extend(frontier::build(&mut solids,&mut signs,&mut lamps,&mut spots));
        laid.extend(gates);
        laid.extend(gaols::build(&mut solids, &mut signs, &mut lamps, &mut spots));
        laid.extend(yards::build(&mut solids, &mut signs, &mut lamps));
        laid.extend(stalls::build(&mut solids, &mut signs, &mut lamps));
        let (stops, signposts) = posts::build(&mut solids, &mut signs);
        laid.extend(signposts);
        tell(0.14);
        for (k, x, y, z) in [("throne.leon", 5.4, 0.0, -143.0)] {
            spots.insert(k.to_string(), Spot { pos: v3(x, y, z), yaw: 0.0, r: 0.0 });
        }
        if gl::is_blind() {
            // where everything stands is all that matters when nobody looks
            let nothing = || Builder::new().upload();
            return Built { still: Vec::new(), solids, spots, lamps, fires, chimneys, porches, trees, doors, door_mesh, mills, sails: nothing(), beam, ray: nothing(), basins, pools: Vec::new(), signs: Vec::new(), paint: gl::Texture::new(1, 1, gl::Kind::Rgba8, None, false, false), hangs: Vec::new(), plots, stairs: stairs(), stops };
        }
        let mut still = pieces(heap, &lamps, &mut cells, &mut |k| tell(0.14 + 0.2 * k));
        still.extend(laid);
        assert!(f.done(), "the world does not add up");
        still.extend(stills(cells));
        still.extend(cloth.into_values().map(|b| Still::new(b, 330.0, true)));
        still.push(Still::new(tree, 1100.0, true));
        let pools = wet.into_values().map(|b| Still::new(b, 260.0, true)).collect();
        // the sails of the mills, turned as one
        let mut b = Builder::new();
        let cream = hex(0xefdfc0);
        for i in 0..4 {
            b.push(Mat4::trs(Vec3::ZERO, Quat::axis(v3(0., 0., 1.), i as f32 * PI / 2.0), Vec3::ONE));
            b.next().cube(v3(0., 3., 0.), v3(0.2, 6., 0.22), WOODEN, mat::WOOD);
            b.next().cube(v3(0.68, 3.7, 0.), v3(1.1, 4.4, 0.08), cream, mat::CLOTH);
            for k in 0..4 {
                b.next().cube(v3(0.6, 2.0 + k as f32 * 1.1, 0.04), v3(1.3, 0.08, 0.1), WOODEN, mat::WOOD);
            }
            b.pop();
        }
        let sails = b.upload();
        let mut b = Builder::new();
        b.push(Mat4::trs(Vec3::ZERO, Quat::axis(v3(1., 0., 0.), PI / 2.0), Vec3::ONE));
        b.part = 24;
        b.lathe(Vec3::ZERO, &[(0.6, 0.0), (9.0, 90.0)], 16, hex(0xffe9a8), mat::GLOW);
        b.pop();
        let ray = b.upload();
        let (paint, signs, hangs) = painted(title, plain, signs, hangs, &mut |k| tell(0.36 + 0.64 * k));
        Built { still, solids, spots, lamps, fires, chimneys, porches, trees, doors, door_mesh, mills, sails, beam, ray, basins, pools, signs, paint, hangs, plots, stairs: stairs(), stops }
    }
}
/// The gates to the dungeons came with a black board where the way down should be, and steps that led nowhere. The hill
/// grew over their feet, besides. They are lifted onto the level ground in front of them, and opened: behind the arch the
/// stairs begin.
fn open_gates(h: &mut Heap, solids: &mut Solids, lamps: &mut [Lamp], signs: &mut [(String, String, [f32; 6])], spots: &mut HashMap<String, Spot>) -> Vec<Still> {
    use lore::wells::{End, GATES};
    let mut out = Vec::new();
    for (d, g) in GATES.iter().enumerate() {
        let near = |p: Vec3| gate_near(p.x, p.z) == Some(g);
        if let Some(board) = (0..h.kind.len()).find(|&i| h.tint[i] == hex(0x0c0910) && near(h.place[i])) {
            let up = g.at[1] - 0.07 - (h.place[board].y - 2.3);
            let gone: Vec<bool> = (0..h.kind.len()).map(|i| i == board || near(h.place[i]) && h.kind[i] >> 1 == 0 && (h.size[i].min(v3(9., 9., 9.)) - v3(3.6, 0.22, 0.6)).len() < 0.01).collect();
            discard(h, &gone);
            h.place.iter_mut().filter(|p| near(**p)).for_each(|p| p.y += up);
            // the hill bulged out through the arch
            let back = Quat::axis(Vec3::Y, g.turn as f32 * PI * 0.5).rot(v3(0., 0., 1.55));
            for i in (0..h.kind.len()).filter(|&i| h.kind[i] == 2 && near(h.place[i])).collect::<Vec<_>>() {
                h.place[i] += back;
            }
            lamps.iter_mut().filter(|l| near(l.pos)).for_each(|l| l.pos.y += up);
            signs.iter_mut().filter(|s| near(v3(s.2[0], 0., s.2[2]))).for_each(|s| s.2[1] += up);
        } else {
            for (key,z) in [("door",0.),("out",-3.)] {
                let [x,y,z]=g.world([0.,0.,z]);
                spots.insert(format!("gates2.{}.{key}", lore::tables::DUNGEONS[d].id),Spot { pos:v3(x,y,z), yaw:0., r:0. });
            }
        }
        for k in ["door", "out"] {
            if let Some(s) = spots.get_mut(&format!("gates2.{}.{k}", lore::tables::DUNGEONS[d].id)) {
                s.pos.y = soil(s.pos.x, s.pos.z);
            }
        }
        solids.sink(End { place: 0, frame: *g, lower: false });
        let turn = Quat::axis(Vec3::Y, g.turn as f32 * PI * 0.5);
        let at = v3(g.at[0], g.at[1], g.at[2]);
        // no grass on the steps, and none in the doorway
        let mid = at + turn.rot(v3(3.2, 0., 3.2));
        solids.pave(Slab { x: mid.x, z: mid.z, a: 5.4, b: 5.1, side: turn.rot(v3(1., 0., 0.)), round: false });
        // the hill is a little too small for what is under it
        let rock = if d>=3 { hex([0x4e6148,0x714939,0x728798][d-3]) } else { h.tint[(0..h.kind.len()).find(|&i| h.kind[i] == 2 && near(h.place[i]) && h.size[i] == v3(15., 9., 9.)).unwrap_or(0)] };
        for (k, (p, s)) in [(v3(6.7, 0.7, 6.4), v3(6.2, 6.4, 7.2)), (v3(3.0, 1.0, 7.4), v3(6.4, 6.8, 4.8)), (v3(-1.7, 0.8, 7.2), v3(5.0, 5.4, 4.2))].into_iter().enumerate() {
            let p = at + turn.rot(p);
            let q = Quat::axis(v3(0.4, 1., 0.2).norm(), k as f32 * 1.7 + 0.4);
            h.kind.push(2);
            h.tint.push(rock.lit([1.12, 0.95, 1.05][k]));
            h.place.push(p);
            h.turn.push([q.x, q.y, q.z, q.w]);
            h.size.push(s);
        }
        for side in [-1.,1.] {
            let q = at + turn.rot(v3(side*2.57,0.,-0.1));
            solids.block(Block { x:q.x,z:q.z,a:if g.turn%2==0 {0.91} else {0.48},b:if g.turn%2==0 {0.48} else {0.91},h:4.5,round:false });
        }
        if !gl::is_blind() {
            out.push(stairwell::door(d, stairwell::Sort::Gate, &End { place: 0, frame: *g, lower: false }));
        }
    }
    out
}
/// The way in and out of a house: the middle of the step, which way is out, and how far to each side has to be free.
struct Way {
    at: Vec3,
    out: Vec3,
    half: f32,
}
impl Way {
    fn has(&self, x: f32, z: f32, r: f32) -> bool {
        let d = v3(x - self.at.x, 0., z - self.at.z);
        let along = d.dot(self.out);
        let aside = v3(d.x - self.out.x * along, 0., d.z - self.out.z * along).len();
        aside < self.half + r && along > -0.6 - r && along < 3.4 + r
    }
}
/// The old maps set up street lamps at even steps, right in front of a door if that was where the step fell.
/// Those are moved to the side of it, and so is the table one walks into at the inn.
fn clear_doorways(h: &mut Heap, solids: &mut Solids, lamps: &mut [Lamp], porches: &[Vec3], doors: &[Door], spots: &mut HashMap<String, Spot>) {
    const STEP: Rgb = hex(0xb9ac9a);
    let steps: Vec<Vec3> = (0..h.kind.len()).filter(|&i| h.kind[i] >> 1 == 0 && h.tint[i] == STEP).map(|i| h.place[i]).collect();
    let mut ways: Vec<Way> = Vec::new();
    for p in porches {
        // the step lies between the door and the place in front of it
        let Some(s) = steps.iter().filter(|s| (**s - *p).flat() < 1.6).min_by(|a, b| (**a - *p).flat().total_cmp(&(**b - *p).flat())) else { continue };
        let out = v3(p.x - s.x, 0., p.z - s.z).norm();
        ways.push(Way { at: *s - out * 0.5, out, half: 1.15 });
    }
    for d in doors {
        let out = Vec3::heading(d.base);
        for s in [1.0, -1.0] {
            ways.push(Way { at: d.mid, out: out * s, half: d.size.x + 0.25 });
        }
    }
    let shut = |q: Vec3, r: f32| ways.iter().any(|w| w.has(q.x, q.z, r));
    let post = |b: &Block| !b.round && (b.a - 0.18).abs() < 0.005 && (b.b - 0.18).abs() < 0.005;
    let posts: Vec<Block> = solids.all().filter(|b| post(b) && shut(v3(b.x, 0., b.z), 0.18)).collect();
    for b in posts {
        let from = v3(b.x, 0., b.z);
        let Some(w) = ways.iter().find(|w| w.has(b.x, b.z, 0.18)) else { continue };
        let side = v3(w.out.z, 0., -w.out.x);
        solids.unblock(b.x, b.z);
        // the nearest free place along the wall, on the side it already leans to
        let lean = if (from - w.at).dot(side) < 0.0 { -1.0 } else { 1.0 };
        let to = (1..40).flat_map(|k| [lean, -lean].map(|s| from + side * (s * k as f32 * 0.2))).find(|q| !shut(*q, 0.35) && !solids.blocked(q.x, q.z, 0.45));
        let Some(to) = to else {
            solids.block(b);
            continue;
        };
        solids.block(Block { x: to.x, z: to.z, ..b });
        shift(h, |p| (p.x - b.x).abs() < 0.02 && (p.z - b.z).abs() < 0.02, to - from);
        for l in lamps.iter_mut().filter(|l| (l.pos.x - b.x).abs() < 0.02 && (l.pos.z - b.z).abs() < 0.02) {
            (l.pos.x, l.pos.z) = (to.x, to.z);
        }
    }
    // the round table just inside the door of the Sleeping Griffin goes over to the hearth
    let (from, by) = (v3(33.0, 0., 17.4), TABLE);
    solids.unblock(from.x, from.z);
    solids.block(Block { x: from.x + by.x, z: from.z + by.z, a: 0.72, b: 0.72, h: 1.0, round: false });
    shift(h, |p| (p.x - from.x).hypot(p.z - from.z) < 1.7 && p.y > 1.25 && p.y < 3.3, by);
    if let Some(s) = spots.get_mut("inn.seats.1") {
        s.pos += by;
    }
    // there are four stools round each table, and one sits on them and not beside them
    let tables: Vec<Vec3> = (0..3).filter_map(|i| spots.get(&format!("inn.seats.{i}"))).map(|s| s.pos + v3(1.5, 0., 0.4)).collect();
    for k in 0..4 {
        for (i, t) in tables.iter().enumerate() {
            let a = [1, 0, 2, 3][k] as f32 * PI * 0.5 + 0.4;
            let d = v3(a.sin(), 0., a.cos());
            spots.insert(format!("inn.seats.{}", k * 3 + i), Spot { pos: *t - d * (1.55 * if i == 1 { 0.9 } else { 1.0 }), yaw: d.yaw(), r: 0.0 });
        }
    }
}
/// The markets: where the middle of each table stands, and what is sold there.
pub const STALLS: [(f32, f32, Trade); 14] = [
    (-12.5, 3.0, Trade::Fruit), (-11.5, 17.0, Trade::Pots), (12.5, 3.0, Trade::Fish), (12.5, 15.0, Trade::Cloth), (8.0, 25.5, Trade::Greens),
    (-82.0, -11.4, Trade::Bread), (-74.8, -16.7, Trade::Cloth), (-77.5, -25.1, Trade::Cheese), (-86.5, -25.1, Trade::Pots), (-89.2, -16.7, Trade::Flowers),
    (-439.0, 106.6, Trade::Arms), (-436.0, 117.5, Trade::Leather), (-430.7, 100.4, Trade::Flasks), (-425.8, 118.6, Trade::Stew),
];
/// Small things that used to be plain balls: flowers under the windows and in vases, food on plates, jars, and
/// everything on the market tables. They are taken out of the heap and made as what they are.
#[derive(Clone, Copy)]
enum Small {
    Blossoms,
    Posy,
    Plate(usize),
    Flask,
    Jar,
    Goblet,
    Mug,
    Dish,
    Bird,
}
fn lay_out(h: &mut Heap) -> Vec<Still> {
    const FLOWERS: [Rgb; 5] = [hex(0xd9737c), hex(0xe8b44c), hex(0xb7a0d0), hex(0xefe6d2), hex(0xe7a3ad)];
    let is = |s: Vec3, x: f32, y: f32, z: f32| (s - v3(x, y, z)).len() < 0.004;
    let mut out = Vec::new();
    let mut gone = vec![false; h.kind.len()];
    for &(x, z, trade) in &STALLS {
        let Some(t) = (0..h.kind.len()).find(|&i| h.kind[i] >> 1 == 0 && is(h.size[i], 3.2, 1.0, 1.2) && (h.place[i].x - x).hypot(h.place[i].z - z) < 0.2) else { continue };
        if trade == Trade::Arms {
            continue;
        }
        let (top, q) = (h.place[t] + Vec3::Y * 0.5, Quat { x: h.turn[t][0], y: h.turn[t][1], z: h.turn[t][2], w: h.turn[t][3] }.norm());
        for i in 0..h.kind.len() {
            let (p, s) = (h.place[i], h.size[i]);
            if (p - top).flat() < 1.75 && (p.y - top.y - 0.14).abs() < 0.13 && s.x.max(s.y).max(s.z) < 0.46 {
                gone[i] = true;
            }
        }
        let made = move |care: usize| {
            let one = wares::stall(trade, (x * 17.0 + z * 31.0).abs() as u32, care);
            let mut b = Builder::new();
            b.push(Mat4::trs(top, q, Vec3::ONE));
            b.append(&one.verts, &one.idx);
            b
        };
        let mut s = Still::new(made(1), 130.0, true);
        let far = made(0);
        s.coarse = Some(Pending::new((far.verts, far.idx)));
        s.fine = Some(DetailMesh::new(move || made(2)));
        out.push(s);
    }
    let mut small: HashMap<(i32, i32), Vec<(Small, Vec3, Rgb, f32)>> = HashMap::new();
    for i in 0..h.kind.len() {
        if gone[i] {
            continue;
        }
        let (k, p, s, c) = (h.kind[i], h.place[i], h.size[i], h.tint[i]);
        let what = if k&1==1 && (is(s,0.22,0.26,0.22) || is(s,0.2,0.26,0.2)) {
            // Imported potion. Retire the separate neck and cork with the orb.
            for j in i+1..(i+3).min(h.kind.len()) {
                let v=h.size[j];
                if (h.place[j]-p).flat()<0.01 && (is(v,0.08,0.16,0.08)||is(v,0.09,0.06,0.09)||is(v,0.08,0.12,0.08)) {
                    gone[j]=true;
                }
            }
            (Small::Flask,p-Vec3::Y*0.14)
        } else if k == 2 && is(s, 0.3, 0.28, 0.3) && FLOWERS.contains(&c) {
            (Small::Blossoms, p - Vec3::Y * 0.02)
        } else if k == 2 && is(s, 0.26, 0.26, 0.26) && FLOWERS.contains(&c) {
            (Small::Posy, p - Vec3::Y * 0.02)
        } else if k == 2 && is(s, 0.28, 0.2, 0.28) {
            (Small::Plate(if c == hex(0x7fa356) { 0 } else if c == hex(0x9a5a34) { 1 } else { 2 }), p - Vec3::Y * 0.07)
        } else if k == 6 && is(s, 0.3, 0.34, 0.3) {
            (Small::Jar, p - Vec3::Y * 0.17)
        } else if k == 12 && is(s, 0.14, 0.24, 0.14) {
            (Small::Goblet, p - Vec3::Y * 0.12)
        } else if k == 12 && (is(s, 0.22, 0.3, 0.22) || is(s, 0.2, 0.26, 0.2)) {
            (Small::Mug, p - Vec3::Y * (s.y * 0.5 - 0.118))
        } else if k == 12 && is(s, 0.5, 0.05, 0.5) {
            (Small::Dish, p - Vec3::Y * 0.025)
        } else if k == 6 && is(s, 1.1, 0.7, 0.8) {
            (Small::Bird, p - Vec3::Y * 0.35)
        } else if k == 2 && is(s, 0.26, 0.2, 0.26) && c == hex(0x9a5a34) {
            (Small::Plate(1), p - Vec3::Y * 0.08)
        } else {
            continue;
        };
        gone[i] = true;
        if matches!(what.0, Small::Jar) {
            // its cork goes with it
            if let Some(j) = (0..h.kind.len()).find(|&j| h.kind[j] >> 1 == 6 && is(h.size[j], 0.07, 0.16, 0.07) && (h.place[j] - p).len() < 0.3) {
                gone[j] = true;
            }
        }
        small.entry(((p.x / 12.0).floor() as i32, (p.z / 12.0).floor() as i32)).or_default().push((what.0, what.1, c, (p.x * 12.9898 + p.z * 78.233 + p.y * 3.1).sin() * 43.7));
    }
    let all = |l: &[(Small, Vec3, Rgb, f32)], care: usize| {
        let mut b = Builder::new();
        for &(what, p, c, seed) in l {
            b.push(Mat4::trs(p, Quat::axis(Vec3::Y, seed), Vec3::ONE));
            match what {
                Small::Blossoms => wares::blossoms(&mut b, c, seed, care),
                Small::Posy => {
                    b.push(Mat4::trs(Vec3::ZERO, Quat::ID, Vec3::ONE * 0.85));
                    wares::blossoms(&mut b, c, seed, care);
                    b.pop();
                }
                Small::Plate(0) => for k in 0..3 {
                    let a = k as f32 * TAU / 3.0;
                    b.push(Mat4::trs(v3(a.sin() * 0.075, 0., a.cos() * 0.075), Quat::axis(Vec3::Y, a * 1.7), Vec3::ONE));
                    wares::fruit(&mut b, if k == 0 { 0 } else { 1 }, 0.060, seed + k as f32, care);
                    b.pop();
                },
                Small::Plate(1) => wares::roast(&mut b, seed, care),
                Small::Plate(_) => for k in 0..3 {
                    let a = k as f32 * TAU / 3.0;
                    b.push(Mat4::trs(v3(a.sin() * 0.072, 0., a.cos() * 0.072), Quat::axis(Vec3::Y, a), Vec3::ONE));
                    wares::bread(&mut b, 2, 0.075, seed + k as f32, care);
                    b.pop();
                },
                Small::Flask => wares::flask(&mut b,0.182,c,care),
                Small::Jar => wares::pot(&mut b, 4, 0.19, c, care),
                Small::Goblet => wares::goblet(&mut b, c, care),
                Small::Mug => if let Some(m) = wares::held("mug", care) {
                    b.push(Mat4::trs(Vec3::ZERO, Quat::ID, Vec3::ONE * 2.36));
                    b.append(&m.mesh.verts, &m.mesh.idx);
                    b.pop();
                },
                Small::Dish => wares::dish(&mut b, 0.25, c, care),
                Small::Bird => wares::bird(&mut b, 1.0, seed, care),
            }
            b.pop();
        }
        b
    };
    for l in small.into_values() {
        let mut s = Still::new(all(&l, 1), 95.0, true);
        let far = all(&l, 0);
        s.coarse = Some(Pending::new((far.verts, far.idx)));
        s.fine = Some(DetailMesh::new(move || all(&l, 2)));
        out.push(s);
    }
    discard(h,&gone);
    out
}
fn discard(h:&mut Heap,gone:&[bool]) {
    fn sift<T>(l: &mut Vec<T>, gone: &[bool]) {
        let mut i = 0;
        l.retain(|_| { i += 1; !gone[i - 1] });
    }
    sift(&mut h.kind, &gone);
    sift(&mut h.tint, &gone);
    sift(&mut h.place, &gone);
    sift(&mut h.turn, &gone);
    sift(&mut h.size, gone);
}
/// How far the table at the inn was moved, for whoever sits at it.
pub const TABLE: Vec3 = v3(-2.4, 0., 3.4);
fn shift(h: &mut Heap, which: impl Fn(Vec3) -> bool, by: Vec3) {
    h.place.iter_mut().filter(|p| which(**p)).for_each(|p| *p += by);
}
/// Slabs that lie on the ground: steps, plinths and floors. No grass grows through those.
fn pave(h: &Heap, solids: &mut Solids) {
    for i in 0..h.kind.len() {
        let (k, p, s) = (h.kind[i] >> 1, h.place[i], h.size[i]);
        if !matches!(k, 0 | 6) || s.x.min(s.z) < 0.22 || p.x > DEPTH {
            continue;
        }
        let q = Quat { x: h.turn[i][0], y: h.turn[i][1], z: h.turn[i][2], w: h.turn[i][3] }.norm();
        // only what lies flat
        if q.rot(Vec3::Y).y.abs() < 0.97 {
            continue;
        }
        let g = soil(p.x, p.z);
        if p.y - s.y * 0.5 > g + 0.30 || p.y + s.y * 0.5 < g - 0.02 {
            continue;
        }
        solids.pave(Slab { x: p.x, z: p.z, a: s.x * 0.5, b: s.z * 0.5, side: q.rot(v3(1., 0., 0.)), round: k == 6 });
    }
}
fn edging(cells: &mut Cells, solids: &mut Solids, seat: Option<&Seat>, p: Vec3, yaw: f32, length: f32, radius: f32) {
    let Some(k) = solids.fit_kerb(seat, p, yaw, length, radius) else { return };
    let b = cell(cells, p, false).next();
    let stone = if seat.is_some_and(|s| s.realm == Realm::Elf) { hex(0xc3d2c9) } else { hex(0xa59c92) };
    let c = stone.lit(0.94 + 0.065 * (p.x * 17. + p.z * 31.).sin());
    let base = k.corners.map(|q| v3(q.x, k.top - 0.22, q.z));
    let rim = base.map(|q| q + Vec3::Y * 0.195);
    let top = std::array::from_fn(|i| {
        let q = rim[i];
        let along = (rim[3-i] - q).norm();
        let across = (rim[i^1] - q).norm();
        q + along * 0.012 + across * 0.024 + Vec3::Y * 0.025
    });
    b.quad(top, c, mat::STONE);
    for i in 0..4 {
        let j = (i + 1) % 4;
        b.quad([base[i],base[j],rim[j],rim[i]], c.lit(0.79), mat::STONE);
        b.quad([rim[i],rim[j],top[j],top[i]], c.lit(1.09), mat::STONE);
    }
}

fn canopy(cells: &mut Cells, solids: &mut Solids, p: Vec3, i: usize) {
    let b = cell(cells,p,false);
    let bark = hex(0x654332);
    let h = 6.4 + (i%4) as f32*0.86;
    let crown = p+Vec3::Y*h;
    let base = super::flora::leafy(frontier::model(include_bytes!("../../assets/balcony_tree.mesh"),None),1,2400,0.34);
    b.next().push(Mat4::trs(p,Quat::axis(Vec3::Y,i as f32*2.4),v3(1.,h/7.,1.)));
    b.append(&base.verts,&base.idx);
    if i%3==0 {
        let top = super::flora::leafy(frontier::model(include_bytes!("../../assets/balcony_crown.mesh"),None),1,2000,0.36);
        b.append(&top.verts,&top.idx);
    }
    b.pop();
    solids.block(Block{x:p.x,z:p.z,a:1.04,b:1.04,h,round:true});
    if i%3==0 { return; }
    b.next().lathe(crown,&[(0.,-0.43),(2.65,-0.43),(3.48,-0.15),(3.48,0.),(0.,0.)],16,bark,mat::WOOD);
    b.next().lathe(crown,&[(2.24,0.),(2.09,2.74)],16,hex(0xe2d6af),mat::WOOD);
    b.next().lathe(crown,&[(0.,2.71),(3.1,2.71),(3.1,2.83),(1.73,3.54),(0.72,4.7),(0.,6.38)],16,hex(0x307e79),mat::ROOF);
    for k in 0..12 {
        let d=Vec3::heading(k as f32*TAU/12.);
        let at=crown+d*3.36;
        b.next().bar(at,at+Vec3::Y,0.063,0.046,6,GOLD,mat::METAL);
        if k%2==0 {
            b.next().ball(crown+d*2.15+Vec3::Y*1.52,v3(0.35,0.78,0.35),hex(0x94ecdc),mat::LAMP,5);
        }
    }
    b.next().lathe(crown,&[(3.36,0.94),(3.42,1.),(3.36,1.06),(3.3,1.),(3.36,0.94)],12,GOLD,mat::METAL);
}

/// Use the same stone profile on straight streets, end caps and ring roads.
fn masonry(cells: &mut Cells, solids: &mut Solids, lamps: &mut Vec<Lamp>, plots: &mut Vec<Plot>) {
    for [x, z, end_x, end_z, width] in super::data::STREETS {
        let delta = v3(end_x - x, 0., end_z - z);
        let dir = delta.norm();
        let side = v3(dir.z, 0., -dir.x);
        let count = delta.len().round() as usize;
        let steps=(PI*width).ceil() as usize;
        for (end,angle) in [(v3(x,0.,z),dir.yaw()+PI),(v3(end_x,0.,end_z),dir.yaw())] {
            for j in 0..steps {
                let yaw=angle+PI*((j as f32+0.5)/steps as f32-0.5);
                edging(cells,solids,None,end+Vec3::heading(yaw)*(width+0.08),yaw,PI*(width+0.08)/steps as f32,width+0.08);
            }
        }
        for i in 0..count {
            let mid = v3(x, 0., z) + dir * (i as f32 + 0.5);
            for sign in [-1., 1.] {
                let p = mid + side * (sign * (width + 0.08));
                edging(cells, solids, None, p, side.yaw(), 1., 0.);
            }
        }
    }

    for seat in std::iter::once(None).chain(super::data::SEATS.iter().filter(|s| s.realm!=Realm::Beast).map(Some)) {
        let (x,z,r,core) = seat.map_or((PLAZA[0],PLAZA[1],0.,PLAZA[2]),|s| (s.x as f32,s.z as f32,s.r as f32,s.core as f32));
        let origin=v3(x,0.,z);
        for radius in [core+0.08,r*0.62-2.08,r*0.62+2.08] {
            if radius<3. {continue;}
            let count=(TAU*radius).ceil();
            for i in 0..count as usize {
                let yaw=i as f32*TAU/count;
                edging(cells,solids,seat,origin+Vec3::heading(yaw)*radius,yaw,TAU*radius/count,radius);
            }
        }
        let Some(s)=seat else {continue};
        let width=if s.realm==Realm::Elf {2.68} else {3.08};
        for i in -(r as i32+4)..r as i32+4 {
            for side in [-width,width] {
                edging(cells,solids,seat,origin+v3(i as f32+0.5,0.,side),0.,1.,0.);
                edging(cells,solids,seat,origin+v3(side,0.,i as f32+0.5),PI*0.5,1.,0.);
            }
        }
        if s.realm==Realm::Elf {
            let mut trees: Vec<Vec3> = Vec::new();
            // the palace and its towers
            let tall: Vec<Block> = solids.all().filter(|b| b.h > 5.7 && !b.round && b.a.max(b.b) > 1.2 && (b.x-x).hypot(b.z-z) < r-1.0).collect();
            for i in 0..40 {
                let (ring, count, slot) = if i<16 {(0.43,16,i)} else {(0.81,24,i-16)};
                // a crown reaches far out, and it does not grow through a roof or into the next one
                let free = |p: Vec3| {
                    let me = Plot { what: "", at: p, yaw: 0., half: [0.; 2], round: 7.1 };
                    (p-origin).flat() < r-7.5 && seat_street(s,p.x as f64,p.z as f64) > 3.6 && !solids.blocked(p.x,p.z,3.5) && !solids.paved(p.x,p.z,2.8)
                        && trees.iter().all(|t| (*t-p).flat() > 12.8) && plots.iter().all(|q| q.gap(&me) > if q.what == "a yard" { -1.5 } else { 0. })
                        && tall.iter().all(|b| ((b.x-p.x).abs()-b.a).max(0.).hypot(((b.z-p.z).abs()-b.b).max(0.)) > 7.6)
                };
                let slot = (slot as f32+0.5)*TAU/count as f32;
                let Some(p) = [0.,1.,-1.,2.,-2.,3.,-3.].iter().flat_map(|a| [0.,3.,-3.,6.,-6.].map(|o| origin+Vec3::heading(slot+a*0.05)*(r*ring+o))).find(|p| free(*p)) else {continue};
                trees.push(p);
                canopy(cells,solids,v3(p.x,soil(p.x,p.z),p.z),i);
                if i%3 != 0 { lamps.push(Lamp::out(v3(p.x,soil(p.x,p.z)+7.9+(i%4) as f32*0.86,p.z))); }
            }
            plots.extend(trees.into_iter().map(|p| Plot { what: "a tree house", at: p, yaw: 0., half: [0.; 2], round: 3.5 }));
        }
    }

    // Cast-iron lanterns flank the approaches to the fountain.
    for sign in [-1., 1.] {
        for (x, z) in [(5.8, 16.8), (5.8, -5.), (12., 5.)] {
            let p = v3(sign * x, CITY.h, z);
            if solids.blocked(p.x, p.z, 0.26) { continue; }
            let iron = hex(0x46323a);
            let b = cell(cells, p, false);
            b.next().lathe(p, &[(0.31,0.),(0.31,0.2),(0.17,0.4),(0.1,0.9),(0.07,2.42),(0.34,2.54)], 8, iron, mat::METAL);
            b.next().lathe(p, &[(0.22,2.54),(0.29,3.21)], 6, hex(0xffba57), mat::LAMP);
            b.next().lathe(p, &[(0.4,3.21),(0.4,3.28),(0.09,3.56),(0.,3.8)], 6, iron, mat::METAL);
            for j in 0..6 {
                let q = p + Vec3::heading(j as f32 * TAU / 6.) * 0.26;
                b.next().cube(q + Vec3::Y * 2.88, v3(0.044,0.68,0.044), iron, mat::METAL);
            }
            lamps.push(Lamp::out(p + Vec3::Y * 2.86));
            solids.block(Block { x: p.x, z: p.z, a: 0.22, b: 0.22, h: 3.5, round: true });
        }
    }

    // Khazrun. Concentric terraces of basalt halls around a copper beacon.
    let x = -1570.;
    let z = 1570.;
    let centre = v3(x, soil(x, z), z);
    let stone = hex(0x514f59);
    let copper = hex(0xb46739);
    let ember = hex(0xffbe55);
    let hall = frontier::model(include_bytes!("../../assets/copper_hall.mesh"), None);
    let city = super::data::SEATS.iter().find(|s| s.realm==Realm::Dwarf).unwrap();
    // Offset the two rows from the four main avenues. Leave a full
    // building radius between each new facade and the existing services.
    for (count, radius) in [(12, 38.), (20, 73.)] {
        for i in 0..count {
            let angle = (i as f32 + 0.5) * TAU / count as f32;
            let p = centre + Vec3::heading(angle) * radius;
            if seat_street(city,p.x as f64,p.z as f64)<6.1 || solids.blocked(p.x,p.z,6.1) {continue;}
            let plot = Plot { what: "a copper hall", at: v3(p.x, 0., p.z), yaw: angle + PI, half: [4.8, 4.45], round: 0. };
            if plots.iter().any(|q| q.gap(&plot) < 0.8) { continue; }
            plots.push(plot);
            let scale = 0.87 + (i % 3) as f32 * 0.095;
            let b = cell(cells, p, false);
            b.push(Mat4::trs(p, Quat::axis(Vec3::Y, angle + PI), v3(1.,scale,1.)));
            b.append(&hall.verts,&hall.idx);
            b.pop();
            solids.block(Block { x:p.x, z:p.z, a:5.4, b:5.4, h:8.4*scale, round:true });
            lamps.push(Lamp::out(p - Vec3::heading(angle) * 5. + Vec3::Y * 3.));
        }
    }
    for sign in [-1., 1.] {
        for (dx, dz) in [(15., 17.), (19., 7.), (19., -8.), (15., -17.)] {
            let p = centre + v3(dx * sign, 0., dz);
            if solids.blocked(p.x,p.z,2.85) { continue; }
            let b = cell(cells, p, false);
            for side in [-1., 1.] {
                b.next().cube(p + v3(0., 1.24, side * 1.9), v3(0.19, 2.48, 0.19), stone, mat::STONE);
            }
            b.next().cube(p + Vec3::Y * 2.52, v3(3.2, 0.23, 4.6), copper, mat::METAL);
            b.next().cube(p + Vec3::Y * 2.71, v3(2.6, 0.17, 4.), stone, mat::STONE);
            let q = p + v3(-sign, 0., 0.);
            b.next().cube(q + Vec3::Y * 0.39, v3(0.62, 0.78, 3.6), hex(0x74422b), mat::WOOD);
            b.next().cube(q + Vec3::Y * 0.81, v3(0.78, 0.09, 3.8), copper, mat::METAL);
            solids.block(Block { x: q.x, z: q.z, a: 0.34, b: 1.8, h: 0.85, round: false });
            // dwarves see over it from a step
            b.next().cube(p + v3(sign * 0.12, 0.15, 0.), v3(1.1, 0.30, 3.2), hex(0x5c3524), mat::WOOD);
            // what whoever stands there sells lies on the counter
            let shop = crate::play::people::PEOPLE.iter().find(|k| k.keeper && (k.x - p.x).hypot(k.z - p.z) < 1.0).map_or("", |k| k.shop);
            for j in -2i32..=2 {
                let n = (j + 2) as usize;
                b.push(Mat4::trs(q + v3(0., 0.86, j as f32 * 0.68), Quat::axis(Vec3::Y, j as f32 * 0.9), Vec3::ONE));
                match shop {
                    "potions" => wares::flask(b, 0.17, hex([0xb64752, 0x68ad77, 0x7798dc][n % 3]), 2),
                    "bakery" => wares::bread(b, n % 3, 0.20, n as f32, 2),
                    "stewpot" => {
                        wares::dish(b, 0.21, hex(0x8a5a3a), 2);
                        b.next().ball(Vec3::Y * 0.07, v3(0.15, 0.05, 0.15), hex(0xb4572f), mat::PLAIN, 5);
                    }
                    "cook" if n % 2 == 0 => wares::roast(b, n as f32, 2),
                    "cook" => wares::fish(b, n % 3, 0.42, n as f32, 2),
                    "armour" => wares::cloth(b, 0, hex([0x53608c, 0x7a4a34, 0x514f59][n % 3]), 2),
                    "weapons" => {
                        let sword = crate::actors::gear::Weapon::Dagger.model();
                        b.push(Mat4::at(Vec3::Y * 0.03));
                        b.append(&sword.verts, &sword.idx);
                        b.pop();
                    }
                    // books, some of them lying on others
                    "tomes" => for k in 0..1 + n % 3 {
                        let c = hex([0x7a2f3a, 0x35507f, 0x2f6a58, 0x8a6a2a][(n + k) % 4]);
                        b.next().block(v3(0., 0.035 + k as f32 * 0.07, 0.), v3(0.24, 0.066, 0.32), v3(0., k as f32 * 0.4, 0.), c, mat::CLOTH);
                        b.next().block(v3(0.012, 0.035 + k as f32 * 0.07, 0.), v3(0.235, 0.046, 0.305), v3(0., k as f32 * 0.4, 0.), hex(0xefe3c4), mat::PLAIN);
                    },
                    // a forge master has ingots
                    "lessons" => {
                        b.next().block(v3(0., 0.045, 0.), v3(0.15, 0.09, 0.34), Vec3::ZERO, hex([0xb46739, 0x9aa0aa, 0xd2a64a][n % 3]), mat::METAL);
                    }
                    _ => {}
                }
                b.pop();
            }
            let light = q + v3(0., 2.13, 1.4);
            b.next().cube(light, v3(0.26, 0.6, 0.26), ember, mat::LAMP);
            lamps.push(Lamp::out(light));
        }
    }
    let b = cell(cells, centre, false);
    b.next().lathe(centre, &[(5.,0.),(5.,0.6),(4.,0.8),(3.,1.5),(2.,2.),(1.,9.),(2.,10.),(0.,10.)], 8, stone, mat::STONE);
    b.next().lathe(centre, &[(0.,10.),(1.25,12.),(0.,15.)], 6, ember, mat::GLOW);
    for y in [2.,5.,8.,10.] {
        let r = 2.45 - y * 0.10;
        b.next().lathe(centre, &[(r,y),(r,y+0.35),(0.,y+0.35)], 8, copper, mat::METAL);
    }
    solids.block(Block { x, z, a:5., b:5., h:10., round:true });
}

/// Water in a basin, over the lips of bowls, and in arcs.
fn fountain(b: &mut Builder, v: [f32; 8], bowls: &[[f32; 4]], jets: &[[f32; 6]]) -> Basin {
    let [x, y, z, ox, oz, foam, r, level] = v;
    let at = v3(x, y, z);
    let water = hex(0x7fcadd);
    let mut hits = Vec::new();
    let disc = |b: &mut Builder, r: f32, h: f32, foam: f32| {
        b.part = 60 + (foam * 60.0) as u8;
        let c = at + v3(0., h, 0.);
        let base = b.verts.len() as u32;
        for j in 0..=5 {
            for i in 0..=32 {
                let (s, q) = (i as f32 / 32.0 * TAU).sin_cos();
                let t = j as f32 / 5.0;
                // how far out towards the rim is kept in the colour
                b.verts.push(vert(c + v3(s * r * t * ox, 0., q * r * t * oz), Vec3::Y, water.mix(hex(0xe4f7fa), if j == 5 { 1.0 } else { 0.0 }), mat::POOL, b.part));
                if j < 5 && i < 32 {
                    let a = base + j * 33 + i;
                    b.idx.extend([a, a + 33, a + 34, a, a + 34, a + 1]);
                }
            }
        }
    };
    disc(b, r, level, foam);
    for w in bowls {
        disc(b, w[0], w[1], 0.3);
    }
    b.part = 100;
    for &[r0, h0, r1, h1] in bowls {
        let p = |i: usize, j: usize| {
            let (s, c) = (i as f32 / 80.0 * TAU).sin_cos();
            let t = j as f32 / 7.0;
            let q = r0 + (r1 - r0) * t.sqrt();
            at + v3(s * q, h0 + 0.02 + (h1 - h0) * t * t, c * q)
        };
        for i in 0..80 {
            for j in 0..7 {
                b.quad([p(i, j + 1), p(i + 1, j + 1), p(i + 1, j), p(i, j)], water.mix(hex(0xffffff), 0.35), mat::FLOW);
            }
        }
        hits.extend((0..10).map(|i| at + v3((i as f32 * 0.628).sin() * r1, h1, (i as f32 * 0.628).cos() * r1)));
    }
    b.part = 120;
    for &[n, r0, h0, r1, top, h1] in jets {
        for k in 0..n as usize {
            let (s, c) = ((k as f32 + 0.5) / n * TAU).sin_cos();
            let up = (top - h0).sqrt();
            let peak = up / (up + (top - h1).sqrt());
            // Sweep a circular section perpendicular to the trajectory. The
            // old horizontal rings collapsed to a ribbon at the top of the arc.
            let line: Vec<_> = (0..=36).map(|j| {
                let t = j as f32 / 36.;
                let q = (t - peak) / if t < peak { peak } else { 1.0 - peak };
                let rr = r0 + (r1 - r0) * t;
                let height = top - if t < peak { top - h0 } else { top - h1 } * q * q;
                let radius = 0.041 + 0.015 * (1.-q.abs()) + 0.008*t;
                (at + v3(s * rr, height, c * rr), radius, hex(0xe8f8ff))
            }).collect();
            b.tube(&line, 10, mat::FLOW);
            hits.push(at + v3(s * r1, h1, c * r1));
        }
    }
    Basin { pos: at, r, level, hits }
}
type Hang = (String, [f32; 4], Rgb);
/// Paints every sign in the world on one sheet and hangs them up.
#[allow(clippy::type_complexity)]
fn painted(title: &Font, plain: &Font, signs: Vec<(String, String, [f32; 6])>, hangs: Vec<Hang>, tell: &mut dyn FnMut(f32)) -> (gl::Texture, Vec<(gl::Mesh, Vec3, f32)>, Vec<(Vec3, f32, gl::Mesh)>) {
    const W: usize = 2048;
    // five beside each other
    let width = 408usize;
    let mut done: Vec<(String, u32, [f32; 4])> = Vec::new();
    let (mut col, mut y) = (0, 0);
    // where each one goes on the sheet
    for (t, _, s) in &signs {
        let h = (width as f32 * s[5] / s[4]).round() as usize;
        let key = (s[5] / s[4] * 1000.0) as u32;
        if done.iter().any(|d| d.0 == *t && d.1 == key) {
            continue;
        }
        if y + h > 1792 {
            (col, y) = (col + 1, 0);
        }
        assert!((col + 1) * width <= W, "there is no room on the sheet for {t}");
        done.push((t.clone(), key, [(col * width) as f32, y as f32, width as f32, h as f32]));
        y += h;
    }
    let mut c = Canvas::new(W, 2048);
    for (i, (t, key, r)) in done.iter().enumerate() {
        tell(i as f32 / done.len() as f32);
        let sub = &signs.iter().find(|s| s.0 == *t && (s.2[5] / s.2[4] * 1000.0) as u32 == *key).unwrap().1;
        c.origin = [r[0], r[1]];
        let (w, h) = (r[2], r[3]);
        let bar = |x: f32, y: f32, w: f32, h: f32| [To(x, y), Line(x + w, y), Line(x + w, y + h), Line(x, y + h), Line(x, y)];
        c.fill(&bar(0., 0., w, h), Fill::Flat(hex(0x7a4f39), 1.0));
        let mut q = Rng::new((w + h) as u32 | 1);
        for _ in 0..60 {
            let tone = if q.f() > 0.5 { 0x6a4330 } else { 0x8a5b43 };
            let (x, l) = (q.f() * w, 30.0 + q.f() * 150.0);
            c.fill(&bar(x, q.f() * h, l.min(w - x), 1.0 + q.f() * 2.5), Fill::Flat(hex(tone), 0.5));
        }
        for (d, t, tone) in [(0.0, 0.05, 0x3a2520u32), (0.075, 0.025, 0xc99a45)] {
            let (d, t) = (d * h, t * h);
            for b in [bar(d, d, w - 2.0 * d, t), bar(d, h - d - t, w - 2.0 * d, t), bar(d, d, t, h - 2.0 * d), bar(w - d - t, d, t, h - 2.0 * d)] {
                c.fill(&b, Fill::Flat(hex(tone), 1.0));
            }
        }
        let mut s = h * if sub.is_empty() { 0.60 } else { 0.46 };
        while title.width(t, s) > w * 0.88 {
            s *= 0.95;
        }
        let mut line = |f: &Font, t: &str, s: f32, y: f32, edge: f32, tone: u32| {
            let l = f.line(t, (w - f.width(t, s)) * 0.5, y + s * 0.36, s);
            c.fill(&svg::pen(&l, edge), Fill::Flat(hex(0x2a1c1c), 1.0));
            c.fill(&l, Fill::Flat(hex(tone), 1.0));
        };
        line(title, t, s, h * if sub.is_empty() { 0.52 } else { 0.40 }, s * 0.16, 0xf3dfa8);
        if !sub.is_empty() {
            line(plain, sub, h * 0.2, h * 0.78, h * 0.045, 0xefe6d2);
        }
    }
    let uv = |r: [f32; 4]| [r[0] / W as f32, r[1] / 2048.0, (r[0] + r[2]) / W as f32, (r[1] + r[3]) / 2048.0];
    // from behind one reads it too, and not backwards
    let mesh = |pts: &[([f32; 2], [f32; 2])]| {
        let n = pts.len() as u32;
        let ends = pts.iter().fold([f32::MAX, f32::MIN], |e, p| [e[0].min(p.1[0]), e[1].max(p.1[0])]);
        let mut v = Vec::new();
        for side in [1.0f32, -1.0] {
            v.extend(pts.iter().map(|(p, t)| SkinVert { v: vert(v3(p[0], p[1], 0.012 * side), v3(0., 0., side), Rgb(255, 255, 255), mat::PICTURE, 3), bones: [0; 4], weights: [255, 0, 0, 0], uv: [if side > 0.0 { t[0] } else { ends[0] + ends[1] - t[0] }, t[1]] }));
        }
        let mut idx: Vec<u32> = (1..n - 1).flat_map(|i| [0, i, i + 1]).collect();
        idx.extend((1..n - 1).flat_map(|i| [n, n + i + 1, n + i]));
        gl::Mesh::new(&v, &idx, &SKINNED)
    };
    let signs = signs.iter().map(|(t, _, s)| {
        let key = (s[5] / s[4] * 1000.0) as u32;
        let u = uv(done.iter().find(|d| d.0 == *t && d.1 == key).unwrap().2);
        let (w, h) = (s[4] * 0.5, s[5] * 0.5);
        (mesh(&[([-w, -h], [u[0], u[3]]), ([w, -h], [u[2], u[3]]), ([w, h], [u[2], u[1]]), ([-w, h], [u[0], u[1]])]), v3(s[0], s[1], s[2]), s[3])
    });
    let signs = signs.collect();
    let hangs = hangs.into_iter().enumerate().map(|(i, (icon, s, tone))| {
        let (ox, oy) = ((i * 180) as f32, 1850.0);
        c.origin = [ox + 90.0, oy + 90.0];
        c.fill(&ellipse(0., 0., 88., 88.), Fill::Flat(hex(0x2a1c1c), 1.0));
        c.fill(&ellipse(0., 0., 80., 80.), Fill::Flat(tone, 1.0));
        c.fill(&svg::pen(&ellipse(0., 0., 74., 74.), 3.5), Fill::Flat(GOLD, 1.0));
        c.origin = [ox + 31.0, oy + 31.0];
        c.scale = [3.7, 3.7];
        c.fill(&svg::pen(&svg::path(super::super::play::icons::line(&icon)), 2.4), Fill::Flat(hex(0xf7ecd0), 1.0));
        c.scale = [1.0; 2];
        let pts: Vec<_> = (0..28).map(|k| (k as f32 / 28.0 * TAU).sin_cos()).map(|(s, q)| ([q * 0.68, s * 0.68], [(ox + 90.0 + q * 86.0) / W as f32, (oy + 90.0 - s * 86.0) / 2048.0])).collect();
        (v3(s[0], s[1], s[2]), s[3], mesh(&pts))
    });
    let hangs = hangs.collect();
    (gl::Texture::new(W as u32, 2048, gl::Kind::Rgba8, Some(&c.px), true, true), signs, hangs)
}
