//! Everything people have put up: towns, castles, camps and what stands in them. The pieces come from
//! tools/world.mjs, which reads them out of the first game, so every wall stands where it always stood.

use super::map::*;
use ink::bin::Bin;
use ink::font::Font;
use ink::mesh::*;
use ink::paint::*;
use ink::render::*;
use ink::*;
use std::collections::HashMap;
use std::sync::OnceLock;

/// A piece of the world that does not move.
pub struct Still {
    pub mesh: Pending,
    coarse: Option<Pending>,
    pub centre: Vec3,
    pub radius: f32,
    /// How far away it is still worth drawing.
    pub reach: f32,
    pub two_sided: bool,
}
impl Still {
    fn new(b: Builder, reach: f32, two_sided: bool) -> Still {
        let (lo, hi) = b.verts.iter().fold((Vec3::ONE * 1e9, Vec3::ONE * -1e9), |(l, h), v| (l.min(v.pos), h.max(v.pos)));
        Still { mesh: Pending::new((b.verts,b.idx)), coarse: None, centre: (lo + hi) * 0.5, radius: (hi - lo).len() * 0.5, reach, two_sided }
    }
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>, eye: Vec3, far: f32) {
        let distance = (self.centre - eye).len() - self.radius;
        if distance < far.min(self.reach) {
            let item = |mesh, shadow| Fixed { mesh, model: Mat4::ID, centre: self.centre, radius: self.radius, shadow, two_sided: self.two_sided, flash: [0.0; 4] };
            let visible = s.sees(self.centre, self.radius);
            let shadow = s.casts(self.centre, self.radius);
            if !visible && !shadow { return; }
            if let Some(coarse) = &self.coarse {
                let reach = [14., 22., 31., 46.][s.graphics.lod.min(3) as usize];
                if visible {
                    s.fixed.push(item(if distance > reach { coarse.get() } else { self.mesh.get() }, false));
                }
                if shadow {
                    let close = s.graphics.shadows >= 2 && distance < reach;
                    s.casters.push(item(if close { self.mesh.get() } else { coarse.get() }, true));
                }
            } else if visible {
                s.fixed.push(item(self.mesh.get(), shadow));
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
pub struct Fire {
    pub pos: Vec3,
    pub size: f32,
    pub hearth: bool,
    pub village: bool,
    pub camp: String,
}
pub struct Basin {
    pub pos: Vec3,
    pub r: f32,
    pub level: f32,
    /// Where drops land: a point on the water.
    pub hits: Vec<Vec3>,
}
pub struct Lamp {
    pub pos: Vec3,
    pub street: bool,
}
/// A shape waiting to be placed many times.
struct Form {
    v: Vec<(Vec3, Vec3)>,
    i: Vec<u32>,
}
impl Form {
    fn of(f: impl FnOnce(&mut Builder)) -> Form {
        let mut b = Builder::new();
        f(&mut b);
        Form { v: b.verts.iter().map(|v| (v.pos, v3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32).norm())).collect(), i: b.idx }
    }
    /// A round thing standing up, with flat ends.
    fn prism(top: f32, low: f32, n: usize) -> Form {
        let (mut v, mut i) = (Vec::new(), Vec::new());
        let ny = low - top;
        for k in 0..=n {
            let (s, c) = (k as f32 / n as f32 * TAU).sin_cos();
            let q = v3(s, ny, c).norm();
            v.push((v3(s * low, -0.5, c * low), q));
            v.push((v3(s * top, 0.5, c * top), q));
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
        Form { v, i }
    }
    fn put(&self, b: &mut Builder, p: Vec3, q: Quat, s: Vec3, c: Rgb, m: u8) {
        let base = b.verts.len() as u32;
        let part = b.part;
        let k = v3(1.0 / s.x, 1.0 / s.y, 1.0 / s.z);
        b.verts.extend(self.v.iter().map(|(v, n)| vert(p + q.rot(v.scale(s)), q.rot(n.scale(k)).norm(), c, m, part)));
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
        return mat::WOOD;
    }
    let big = s.x.max(s.z) > 2.0 && s.y > 1.4 || kind == 6 && s.x > 2.0;
    if sat < 0.21 && hi > 95.0 && hi < 215.0 && big && (kind == 0 || kind == 6) {
        return mat::STONE;
    }
    if kind == 1 && g > r && g > b {
        return mat::LEAVES;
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
    hall_at(x, z).map(|h| (CITY.h, h.h)).or_else(|| room_at(x, z).map(|r| (r.y, r.h)))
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
/// Reads a heap of simple shapes and builds them into the squares they stand in.
fn pieces(f: &mut Bin, cells: &mut Cells, keep: bool) -> Vec<Still> {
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
    // box, ball, round, orb, bead, cone, cyl, bell, gem, ring
    if !keep {
        return Vec::new();
    }
    // Only curved pieces have duplicate geometry. Keep boxes and boards shared.
    let mut curves = Cells::new();
    let mut simple = Cells::new();
    let round = |d: usize| Form::of(|b| { b.ball(Vec3::ZERO, Vec3::ONE * 0.5, GOLD, 0, d); });
    let cube = Form::of(|b| { b.cube(Vec3::ZERO, Vec3::ONE, GOLD, 0); });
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
        let (k, lit) = (kind[i] >> 1, kind[i] & 1 == 1);
        let (p, s, c) = (place[i], size[i], tint[i]);
        let q = turn[i];
        let q = Quat { x: q[0], y: q[1], z: q[2], w: q[3] }.norm();
        let top = s.x.max(s.y).max(s.z);
        let m = stuff(k, lit, c, s);
        if k == 5 && s.x > 75. && s.y > 60. && (2040.0..2350.0).contains(&p.flat()) {
            offshore(cell(cells, p, false), p, s, c);
            continue;
        }
        let curved = (1..=7).contains(&k) && top < 10.;
        let b = if curved { cell(&mut curves, p, top < 0.75) } else { cell(cells, p, top < 0.75) };
        // rows of shingles and planks are one surface, not hundreds of outlined tiles
        let thin = k == 0 && s.y < 0.17 && s.x < 4.0 && s.z < 4.0 && top > 0.6 && q.x.abs() + q.z.abs() > 0.02;
        let plank = k == 0 && s.y < 0.12 && q.x.abs() + q.y.abs() + q.z.abs() < 0.02 && top > 3.0;
        let m = if thin { mat::ROOF } else if plank { mat::WOOD } else { m };
        if thin || plank {
            b.part = 90 + (thin as u8) * 7;
        } else {
            b.part = ((i as u32).wrapping_mul(37) & 63) as u8;
        }
        let w = s.x.max(s.z);
        let form = match k {
            0 => &cube,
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
    curves.into_iter().map(|(key, b)| {
        let mut group = Still::new(b, if key.2 { 95. } else { 1e9 }, false);
        let proxy = simple.remove(&key).unwrap();
        group.coarse = Some(Pending::new((proxy.verts,proxy.idx)));
        group
    }).collect()
}
/// Shapes for a floor below ground. `keep` tells whether they are wanted or only have to be passed over.
pub fn read_parts(f: &mut Bin, keep: bool) -> Vec<Still> {
    let mut cells = Cells::new();
    let mut parts = pieces(f, &mut cells, keep);
    parts.extend(stills(cells));
    parts
}
impl Built {
    pub fn spot(&self, k: &str) -> Spot {
        self.spots.get(k).copied().unwrap_or_else(|| { eprintln!("no place called {k}"); Spot { pos: Vec3::ZERO, yaw: 0.0, r: 0.0 } })
    }
    /// Places in a numbered row, such as `inn.seats`.
    pub fn row(&self, k: &str) -> Vec<Spot> {
        (0..).map_while(|i| self.spots.get(&format!("{k}.{i}")).copied()).collect()
    }
    pub fn new(title: &Font, plain: &Font) -> Built {
        let mut f = Bin::new(include_bytes!("../../assets/world.bin"));
        let mut cells = Cells::new();
        let mut still = pieces(&mut f, &mut cells, true);
        // the slender roofs of the elves
        let np = f.i32() as usize;
        let mut spire = Form { v: (0..np).map(|_| (v3(f.f32(), f.f32(), f.f32()), Vec3::ZERO)).collect(), i: Vec::new() };
        spire.v.iter_mut().for_each(|v| v.1 = v3(f.f32(), f.f32(), f.f32()));
        spire.i = f.list(|f| f.i16() as u16 as u32);
        for (v, c) in f.list(|f| (f.floats::<5>(), f.rgb())) {
            let b = cell(&mut cells, v3(v[0], v[1], v[2]), false);
            b.next();
            spire.put(b, v3(v[0], v[1], v[2]), Quat::ID, v3(v[3], v[4], v[3]), c, mat::ROOF);
        }
        // flags on their poles
        let mut cloth = Cells::new();
        for (v, c) in f.list(|f| (f.floats::<5>(), f.rgb())) {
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
        let signs = f.list(|f| (f.text(), f.text(), f.floats::<6>()));
        let hangs = f.list(|f| (f.text(), f.floats::<4>(), f.rgb()));
        let mut solids = Solids::default();
        for b in f.list(|f| f.floats::<7>()) {
            if b[6] == 0.0 {
                solids.block(Block { x: b[0], z: b[1], a: b[2], b: b[3], h: b[4], round: b[5] > 0.0 });
            }
        }
        for d in f.list(|f| f.floats::<6>()) {
            // a ramp runs from its foot in the south up to the floor in the north
            solids.deck(Deck { x0: d[0], x1: d[1], z0: d[2], z1: d[3], h0: d[4], h1: d[5] });
        }
        let rooms = f.list(|f| {
            let (key, name, court) = (f.text(), f.text(), f.text());
            let v = f.floats::<6>();
            Room { key, name, court, x0: v[0], x1: v[1], z0: v[2], z1: v[3], y: v[4], h: v[5] }
        });
        let _ = ROOMS.set(rooms);
        let lamps = f.list(|f| f.floats::<5>()).into_iter().map(|l| Lamp { pos: v3(l[0], l[1], l[2]), street: l[3] > 0.0 }).collect();
        let fires = f.list(|f| (f.floats::<6>(), f.text())).into_iter().map(|(v, camp)| Fire { pos: v3(v[0], v[1], v[2]), size: v[3], hearth: v[4] > 0.0, village: v[5] > 0.0, camp }).collect();
        let points = |f: &mut Bin| f.list(|f| v3(f.f32(), f.f32(), f.f32()));
        let (chimneys, porches) = (points(&mut f), points(&mut f));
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
                b.next().ball(v3(-s * (w - 0.16), 1.15, d * 0.5 + 0.05), Vec3::ONE * 0.07, GOLD, mat::METAL, 5);
                b.next().ball(v3(-s * (w - 0.16), 1.15, -d * 0.5 - 0.05), Vec3::ONE * 0.07, GOLD, mat::METAL, 5);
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
            basins.push(fountain(cell(&mut wet, v3(v[0], v[1], v[2]), false), v, &bowls, &jets));
        }
        let mut spots = HashMap::new();
        for (k, v) in f.list(|f| (f.text(), f.floats::<5>())) {
            // places written without a height stand on the ground
            let y = if v[1] == 0.0 { solids.height(v[0], v[2]) } else { v[1] };
            spots.insert(k, Spot { pos: v3(v[0], y, v[2]), yaw: v[3], r: v[4] });
        }
        for (k, x, y, z) in [("guild.board", -19.2, 0.0, 51.38), ("throne.leon", 5.4, 0.0, -143.0)] {
            spots.insert(k.to_string(), Spot { pos: v3(x, y, z), yaw: 0.0, r: 0.0 });
        }
        assert!(f.done(), "the world does not add up");
        // the crown of the world tree in Sylvanor
        let e = &super::data::SEATS.iter().find(|s| s.name == "Sylvanor").expect("Sylvanor");
        let mut b = Builder::new();
        super::flora::great_crown(&mut b);
        let up = v3(e.x as f32, soil(e.x as f32, e.z as f32), e.z as f32);
        b.verts.iter_mut().for_each(|v| v.pos += up);
        still.extend(stills(cells));
        still.extend(cloth.into_values().map(|b| Still::new(b, 330.0, true)));
        still.push(Still::new(b, 1100.0, true));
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
        let (paint, signs, hangs) = painted(title, plain, signs, hangs);
        Built { still, solids, spots, lamps, fires, chimneys, porches, trees, doors, door_mesh, mills, sails, beam, ray, basins, pools, signs, paint, hangs }
    }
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
            let (s, c) = (i as f32 / 40.0 * TAU).sin_cos();
            let t = j as f32 / 7.0;
            let q = r0 + (r1 - r0) * t.sqrt();
            at + v3(s * q, h0 + 0.02 + (h1 - h0) * t * t, c * q)
        };
        for i in 0..40 {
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
            let p = |i: usize, j: usize| {
                let (a, t) = (i as f32 / 5.0 * TAU, j as f32 / 16.0);
                let q = (t - peak) / if t < peak { peak } else { 1.0 - peak };
                let (rr, h) = (r0 + (r1 - r0) * t, top - if t < peak { top - h0 } else { top - h1 } * q * q);
                let w = 0.045 + t * 0.07;
                at + v3(s * rr + c * a.cos() * w, h + a.sin() * w, c * rr - s * a.cos() * w)
            };
            for i in 0..5 {
                for j in 0..16 {
                    b.quad([p(i, j + 1), p(i + 1, j + 1), p(i + 1, j), p(i, j)], hex(0xe8f8ff), mat::FLOW);
                }
            }
            hits.push(at + v3(s * r1, h1, c * r1));
        }
    }
    Basin { pos: at, r, level, hits }
}
type Hang = (String, [f32; 4], Rgb);
/// Paints every sign in the world on one sheet and hangs them up.
#[allow(clippy::type_complexity)]
fn painted(title: &Font, plain: &Font, signs: Vec<(String, String, [f32; 6])>, hangs: Vec<Hang>) -> (gl::Texture, Vec<(gl::Mesh, Vec3, f32)>, Vec<(Vec3, f32, gl::Mesh)>) {
    const W: usize = 2048;
    let width = 512usize;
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
        done.push((t.clone(), key, [(col * width) as f32, y as f32, width as f32, h as f32]));
        y += h;
    }
    let mut c = Canvas::new(W, 2048);
    for (t, key, r) in &done {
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
    let mesh = |pts: &[([f32; 2], [f32; 2])], both: bool| {
        let n = pts.len() as u32;
        let mut v = Vec::new();
        for (side, _) in [(1.0, 0), (-1.0, 0)].iter().take(1 + both as usize) {
            v.extend(pts.iter().map(|(p, t)| SkinVert { v: vert(v3(p[0], p[1], 0.012 * side), v3(0., 0., *side), Rgb(255, 255, 255), mat::PICTURE, 3), bones: [0; 4], weights: [255, 0, 0, 0], uv: *t }));
        }
        let mut idx: Vec<u32> = (1..n - 1).flat_map(|i| [0, i, i + 1]).collect();
        if both {
            idx.extend((1..n - 1).flat_map(|i| [n, n + i + 1, n + i]));
        }
        gl::Mesh::new(&v, &idx, &SKINNED)
    };
    let signs = signs.iter().map(|(t, _, s)| {
        let key = (s[5] / s[4] * 1000.0) as u32;
        let u = uv(done.iter().find(|d| d.0 == *t && d.1 == key).unwrap().2);
        let (w, h) = (s[4] * 0.5, s[5] * 0.5);
        (mesh(&[([-w, -h], [u[0], u[3]]), ([w, -h], [u[2], u[3]]), ([w, h], [u[2], u[1]]), ([-w, h], [u[0], u[1]])], false), v3(s[0], s[1], s[2]), s[3])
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
        (v3(s[0], s[1], s[2]), s[3], mesh(&pts, true))
    });
    let hangs = hangs.collect();
    (gl::Texture::new(W as u32, 2048, gl::Kind::Rgba8, Some(&c.px), true, true), signs, hangs)
}
