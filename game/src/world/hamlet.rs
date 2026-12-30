//! What a village gets besides houses when it grows (`lore::sites`): a store of its own with a roof over it, a square laid with
//! stones around the well, and a palisade with a gate wherever a road goes through. They are put together piece by piece in
//! the same way as the houses (`cottages.rs`).
use super::cottages::{along_it, seed, spot, yaw, Plan};
use super::*;
use lore::sites::{along, ring, work, Kind, Phase, SQUARE};

pub(super) fn realm(n: usize) -> Realm {
    match lore::sites::place(n) {
        0 => Realm::Empire,
        p if p < lore::routes::VILLAGES => lore::lands::SEATS[p - 1].realm,
        p => lore::lands::STOPS[p - lore::routes::VILLAGES].realm,
    }
}
/// The wood somebody builds with, what they decorate it with, and their stone.
pub(super) fn matter(r: Realm) -> (Rgb, Rgb, Rgb) {
    match r {
        Realm::Elf => (hex(0xd8d0c4), hex(0xc9a24e), hex(0xb4b9c4)),
        Realm::Beast => (hex(0x6e4636), hex(0xb9641f), hex(0xa08670)),
        Realm::Human => (hex(0x7a5a48), hex(0x3a62a8), hex(0x9a97a0)),
        _ => (hex(0x75503c), hex(0xa93a3f), hex(0x9c958e)),
    }
}

// ---------- the store ----------
/// Where its lantern hangs, and where whoever keeps it stands, seen from the middle of the floor.
pub const STORE_LAMP: Vec3 = v3(1.55, 2.02, 1.62);
pub const KEEPER: [f32; 2] = [-0.45, -0.15];
/// The posts, and the beams on top of them: in front and behind.
const POST: [f32; 2] = [2.55, 1.75];
const EAVES: [f32; 2] = [2.42, 2.42];
const RIDGE: f32 = 3.62;
/// The middle of the counter, half of it each way, and how high it is. Beside it there is room to go in and out: whoever stands
/// in there and saws when it is put up would never get home otherwise.
const COUNTER: [f32; 4] = [0.95, 1.40, 0.56, 0.98];
const ASIDE: f32 = -0.45;

pub(super) fn store(n: usize) -> Plan {
    let (wood, dye, stone) = matter(realm(n));
    let elf = realm(n) == Realm::Elf;
    let mut b = Builder::new();
    let mut ends: Vec<u32> = Vec::new();
    let mut parts = vec![0..0; 4];
    let mid = spot(n, Vec3::ZERO);
    let ground = |x: f32, z: f32| { let q = spot(n, v3(x, 0., z)); soil(q.x, q.z) - mid.y };
    b.push(Mat4::trs(mid, Quat::axis(Vec3::Y, yaw(n)), Vec3::ONE));
    macro_rules! piece {
        ($($t:tt)*) => {{ $($t)*; ends.push(b.idx.len() as u32); }};
    }
    let posts = [(-1.0f32, 1.0f32), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (0.0, -1.0)].map(|(x, z)| v3(x * POST[0], 0., z * POST[1]));
    // a stone in the ground for each post
    for p in posts {
        piece!(b.next().lathe(v3(p.x, ground(p.x, p.z) - 0.2, p.z), &[(0.0, 0.0), (0.30, 0.0), (0.28, 0.30), (0.20, 0.34), (0.0, 0.34)], 9, stone.lit(0.95), mat::ROCK));
    }
    parts[0] = 0..ends.len();
    // ---------- posts and beams ----------
    let m = mat::WOOD;
    for p in posts {
        piece!({
            let top = if p.x == 0.0 { RIDGE - 0.1 } else if p.z > 0.0 { EAVES[0] } else { EAVES[1] };
            b.next().cube(v3(p.x, (top + ground(p.x, p.z)) * 0.5, p.z), v3(0.20, top - ground(p.x, p.z), 0.20), wood.lit(0.96), m);
            if elf {
                b.next().lathe(v3(p.x, top - 0.42, p.z), &[(0.15, 0.0), (0.19, 0.05), (0.15, 0.10)], 10, dye, mat::METAL);
            }
        });
    }
    for z in [1.0f32, -1.0] {
        piece!({
            let y = EAVES[(z < 0.0) as usize];
            b.next().cube(v3(0., y + 0.08, z * POST[1]), v3(POST[0] * 2.0 + 0.5, 0.18, 0.20), wood, m);
            for e in [-1.0f32, 1.0] {
                b.next().bar(v3(e * (POST[0] - 0.72), y, z * POST[1]), v3(e * (POST[0] - 0.06), y - 0.70, z * POST[1]), 0.05, 0.05, 4, wood.lit(0.9), m);
            }
        });
    }
    // the ends: two rafters each, and what holds them together
    for x in [-POST[0], POST[0], 0.0] {
        piece!({
            for z in [-1.0f32, 1.0] {
                b.next().bar(v3(x, EAVES[(z < 0.0) as usize] - 0.02, z * (POST[1] + 0.34)), v3(x, RIDGE, 0.), 0.075, 0.07, 5, wood.lit(0.93), m);
            }
            b.next().bar(v3(x, 2.88, -1.05), v3(x, 2.88, 1.05), 0.055, 0.055, 5, wood.lit(0.93), m);
        });
    }
    piece!(b.next().bar(v3(-POST[0] - 0.35, RIDGE + 0.02, 0.), v3(POST[0] + 0.35, RIDGE + 0.02, 0.), 0.085, 0.085, 7, wood, m));
    parts[1] = parts[0].end..ends.len();
    // ---------- the roof: boards from the eaves up, and cloth over the front ----------
    let shed = if elf { hex(0x2f7f8e) } else { match realm(n) { Realm::Beast => hex(0xd9bd74), Realm::Human => hex(0x2f4c86), _ => hex(0x9a5f3c) } };
    let rows = 5;
    for z in [1.0f32, -1.0] {
        for row in 0..rows {
            piece!({
                let at = |k: f32| v3(0., EAVES[(z < 0.0) as usize] - 0.03 + (RIDGE + 0.09 - EAVES[0] + 0.03) * k, z * (POST[1] + 0.42) * (1.0 - k));
                let (p, q) = (at(row as f32 / rows as f32), at((row + 1) as f32 / rows as f32));
                let tilt = Quat::axis(v3(1., 0., 0.), z * (q.y - p.y).atan2((q.z - p.z).abs()));
                let up = tilt.rot(Vec3::Y);
                b.next().hewn((p + q) * 0.5 + up * (0.10 - 0.008 * row as f32), tilt, v3(POST[0] * 2.0 + 0.8, 0.06, (q - p).len() + 0.12), shed.lit(0.92 + 0.045 * ((row * 2 + (z > 0.0) as usize) % 4) as f32), if realm(n) == Realm::Beast { mat::PLAIN } else { mat::ROOF }, row as f32 * 0.17);
            });
        }
    }
    piece!(b.next().bar(v3(-POST[0] - 0.45, RIDGE + 0.17, 0.), v3(POST[0] + 0.45, RIDGE + 0.17, 0.), 0.085, 0.085, 7, if elf { dye } else { wood.lit(0.85) }, if elf { mat::METAL } else { m }));
    for part in 0..3 {
        piece!({
            // a striped hem along the eaves
            for i in 0..6 {
                let k = part * 6 + i;
                let u = (k as f32 - 8.5) * 0.335;
                let long = 0.30 + 0.05 * (k % 2) as f32;
                b.next().cube(v3(u, EAVES[0] - 0.02 - long * 0.5, POST[1] + 0.46), v3(0.325, long, 0.03), if k % 2 == 0 { dye } else { hex(0xefe2c4) }, mat::CLOTH);
            }
        });
    }
    parts[2] = parts[1].end..ends.len();
    // ---------- walls, counter and shelves ----------
    for row in 0..4 {
        piece!({
            let (y, h) = (0.26 + row as f32 * 0.46, 0.44);
            b.next().cube(v3(0., y, -POST[1]), v3(POST[0] * 2.0 - 0.2, h, 0.07), wood.lit([1.12, 1.05, 1.16, 1.09][row]), m);
            for x in [-1.0f32, 1.0] {
                b.next().cube(v3(x * POST[0], y, -POST[1] * 0.42), v3(0.07, h, POST[1] * 1.1), wood.lit([1.06, 1.14, 1.04, 1.1][row]), m);
            }
        });
    }
    let [z, w, d, top] = COUNTER;
    piece!({
        for i in 0..9 {
            let u = ASIDE + (i as f32 - 4.0) * w * 2.0 / 9.0;
            let low = ground(u, z + d);
            b.next().cube(v3(u, (top + low) * 0.5 - 0.05, z + d - 0.08), v3(w * 2.0 / 9.0 - 0.015, top - low, 0.05), wood.lit(1.0 + 0.05 * (i % 3) as f32), m);
        }
        for x in [-1.0f32, 1.0] {
            b.next().cube(v3(ASIDE + x * (w - 0.04), top * 0.5 - 0.1, z), v3(0.06, top, d * 2.0 - 0.14), wood.lit(0.95), m);
        }
    });
    piece!(b.next().cube(v3(ASIDE, top - 0.03, z), v3(w * 2.0 + 0.10, 0.07, d * 2.0 + 0.06), wood.lit(1.2), m));
    for (i, y) in [0.62f32, 1.22, 1.78].into_iter().enumerate() {
        piece!({
            b.next().cube(v3(0., y, -POST[1] + 0.22), v3(POST[0] * 2.0 - 0.34, 0.045, 0.36), wood.lit(1.1), m);
            // jars, sacks and loaves on it
            for k in 0..9 {
                let x = (k as f32 - 4.0) * 0.52 + 0.06 * ((k * 5 + i) % 3) as f32;
                let p = v3(x, y + 0.02, -POST[1] + 0.22);
                match (k * 3 + i * 5 + n) % 5 {
                    0 | 1 => { b.next().lathe(p, &[(0.0, 0.0), (0.10, 0.0), (0.13, 0.10), (0.10, 0.22), (0.07, 0.26), (0.085, 0.30), (0.0, 0.30)], 10, hex([0xa8623c, 0x7d6a8a, 0x5f7f7a, 0xc0a070][(k + i) % 4]), mat::GLAZE); }
                    2 => { b.next().cube(p + v3(0., 0.13, 0.), v3(0.34, 0.26, 0.28), hex(0xa07850), m); }
                    3 => { b.next().ball(p + v3(0., 0.13, 0.), v3(0.17, 0.14, 0.13), hex(0xd8c9a4), mat::CLOTH, 7); }
                    _ => { b.next().lathe(p, &[(0.0, 0.0), (0.11, 0.0), (0.125, 0.12), (0.11, 0.25), (0.0, 0.25)], 10, hex(0x94683f), m); }
                }
            }
        });
    }
    piece!({
        // a board with a loaf and a scale on it, and a lantern
        let p = v3(0., EAVES[0] + 0.46, POST[1] + 0.40);
        b.next().cube(p, v3(1.5, 0.50, 0.06), wood.lit(1.25), m);
        for (c, q) in [(v3(0., 0.27, 0.), v3(1.62, 0.07, 0.10)), (v3(0., -0.27, 0.), v3(1.62, 0.07, 0.10)), (v3(-0.78, 0., 0.), v3(0.07, 0.6, 0.10)), (v3(0.78, 0., 0.), v3(0.07, 0.6, 0.10))] {
            b.next().cube(p + c, q, wood.lit(0.8), m);
        }
        b.next().ball(p + v3(-0.38, 0., 0.05), v3(0.21, 0.12, 0.05), hex(0xd99a4e), mat::PLAIN, 8);
        b.next().bar(p + v3(0.14, 0.12, 0.06), p + v3(0.62, 0.12, 0.06), 0.014, 0.014, 5, hex(0xc9a24e), mat::METAL);
        for x in [0.16f32, 0.60] {
            b.next().lathe(p + v3(x, -0.13, 0.07), &[(0.0, 0.0), (0.09, 0.03), (0.10, 0.05)], 9, hex(0xc9a24e), mat::METAL);
            b.next().bar(p + v3(x, -0.08, 0.07), p + v3(x, 0.12, 0.06), 0.008, 0.008, 4, hex(0xc9a24e), mat::METAL);
        }
        let l = STORE_LAMP;
        b.next().bar(v3(l.x, EAVES[0], l.z), l + v3(0., 0.13, 0.), 0.012, 0.012, 5, hex(0x3f3a45), mat::METAL);
        b.next().cube(l, v3(0.14, 0.19, 0.14), hex(0xffe0a0), mat::LAMP);
        for y in [-0.115f32, 0.115] {
            b.next().cube(l + v3(0., y, 0.), v3(0.20, 0.04, 0.20), hex(0x3f3a45), mat::METAL);
        }
    });
    parts[3] = parts[2].end..ends.len();
    // ---------- and what is for sale ----------
    b.push(Mat4::trs(v3(ASIDE, top + 0.01, z), Quat::axis(Vec3::Y, 0.0), Vec3::ONE * 0.88));
    let goods = wares::stall(Trade::Larder, seed(n), 1);
    b.append(&goods.verts, &goods.idx);
    b.pop();
    for (i, (x, z)) in [(-2.25f32, 1.15f32), (-2.62, 0.62), (2.20, -1.10)].into_iter().enumerate() {
        let k = [1.0, 0.8, 0.95][i];
        b.next().lathe(v3(x, ground(x, z), z), &[(0.0, 0.0), (0.24 * k, 0.0), (0.29 * k, 0.16 * k), (0.27 * k, 0.42 * k), (0.14 * k, 0.60 * k), (0.18 * k, 0.70 * k), (0.0, 0.66 * k)], 12, hex(0xd8c9a4).lit(0.92 + 0.05 * i as f32), mat::CLOTH);
    }
    ends.push(b.idx.len() as u32);
    b.pop();
    Plan { b, ends, parts }
}
pub(super) fn store_blocks(n: usize, w: u32) -> Vec<Block> {
    let mut l = Vec::new();
    let part = lore::sites::phase(n, w);
    let done = w >= work(n);
    if part == Phase::Digging && !done {
        return l;
    }
    for (x, z) in [(-1.0f32, 1.0f32), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        l.push(along_it(n, v3(x * POST[0], 0., z * POST[1]), 0.13, 0.13, 2.4));
    }
    if done {
        let [z, a, b, top] = COUNTER;
        l.push(along_it(n, v3(ASIDE, 0., z), a, b, top));
        l.push(along_it(n, v3(-2.32, 0., 1.0), 0.28, 0.34, 0.7));
        l.push(along_it(n, v3(0., 0., -POST[1] + 0.16), POST[0], 0.24, 2.2));
        for x in [-1.0f32, 1.0] {
            l.push(along_it(n, v3(x * POST[0], 0., -POST[1] * 0.42), 0.08, POST[1] * 0.55, 1.9));
        }
    }
    l
}

// ---------- the square ----------
/// The stones around the well, from the middle outwards: where each of them lies, and its corners seen from there. No two
/// have the same shape, and they fit all the same.
pub fn stones(v: usize) -> &'static [[Vec3; 4]] {
    static ALL: OnceLock<Vec<OnceLock<Vec<[Vec3; 4]>>>> = OnceLock::new();
    ALL.get_or_init(|| (0..lore::lands::STOPS.len()).map(|_| OnceLock::new()).collect())[v].get_or_init(|| {
        const EACH: f32 = 0.98;
        let c = &lore::lands::STOPS[v];
        let corner = |i: i32, j: i32| {
            let mut r = Rng::new(((i + 40) as u32).wrapping_mul(7919) ^ ((j + 40) as u32).wrapping_mul(104729) ^ (v as u32 * 31 + 5));
            v3((i as f32 + r.range(-0.2, 0.2)) * EACH, 0., (j as f32 + r.range(-0.2, 0.2)) * EACH)
        };
        let mut l: Vec<(f32, [Vec3; 4])> = (-11..11).flat_map(|i| (-11..11).map(move |j| (i, j))).filter_map(|(i, j)| {
            let q = [corner(i, j), corner(i, j + 1), corner(i + 1, j + 1), corner(i + 1, j)];
            let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
            (mid.len() < SQUARE).then(|| (mid.len().floor() * 10.0 + (mid.yaw() + PI), q))
        }).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        l.into_iter().map(|q| q.1.map(|p| { let (x, z) = (p.x + c.x as f32, p.z + c.z as f32); v3(x, soil(x, z), z) })).collect()
    })
}
/// How many stones make one piece of the square.
const SETT: usize = 6;
pub(super) fn square(n: usize, v: usize) -> Plan {
    let (_, _, stone) = matter(realm(n));
    let mut b = Builder::new();
    let mut ends: Vec<u32> = Vec::new();
    let mut r = Rng::new(seed(n) | 1);
    // the ground is made level first: a bank of earth around it that goes away under the stones
    let c = spot(n, Vec3::ZERO);
    let at = |a: f32, d: f32, up: f32| { let (x, z) = (c.x + a.sin() * d, c.z + a.cos() * d); v3(x, soil(x, z) + up, z) };
    for quarter in 0..8 {
        b.next();
        for i in 0..5 {
            let a = |i: usize| (quarter * 5 + i) as f32 / 40.0 * TAU;
            for (d0, d1, h0, h1) in [(SQUARE - 0.1, SQUARE + 0.12, 0.0, 0.05), (SQUARE + 0.12, SQUARE + 0.4, 0.05, -0.02)] {
                b.quad([at(a(i), d0, h0), at(a(i), d1, h1), at(a(i + 1), d1, h1), at(a(i + 1), d0, h0)], hex(0x7d5a44).lit(0.94 + 0.05 * ((i + quarter) % 3) as f32), mat::PLAIN);
            }
        }
        ends.push(b.idx.len() as u32);
    }
    let first = ends.len();
    for l in stones(v).chunks(SETT) {
        for q in l {
            let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
            let c = stone.lit(r.range(0.92, 1.16));
            let up = v3(0., 0.045 + 0.012 * r.f(), 0.);
            let top = q.map(|p| p + (mid - p).norm() * 0.05 + up);
            let low = q.map(|p| p + (mid - p).norm() * 0.015 - v3(0., 0.05, 0.));
            b.next().quad(top, c, mat::ROCK);
            for i in 0..4 {
                let j = (i + 1) % 4;
                b.quad([low[i], low[j], top[j], top[i]], c.lit(0.8), mat::ROCK);
            }
        }
        ends.push(b.idx.len() as u32);
    }
    let last = ends.len();
    // tubs with flowers where the square ends, between the ways
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU + 0.4;
        let p = at(a, SQUARE + 0.1, 0.0);
        if road(p.x as f64, p.z as f64) < 5.2 { continue; }
        for k in 0..3 {
            let q = at(a + 0.03 * (k as f32 - 1.0), SQUARE + 0.32, 0.03);
            b.next().ball(q, v3(0.16, 0.12, 0.16), hex(0x5f8f4e), mat::LEAVES, 6);
            b.next().ball(q + v3(0., 0.12, 0.), Vec3::ONE * 0.06, hex([0xd9574f, 0xf0c04e, 0xe88aa0, 0xf4eee2][(i + k) % 4]), mat::PLAIN, 6);
        }
    }
    b.next().lathe(at(0.0, 0.0, 0.03), &[(0.0, 0.0), (0.02, 0.0), (0.0, 0.01)], 5, stone, mat::ROCK);
    ends.push(b.idx.len() as u32);
    Plan { b, ends, parts: vec![0..first, first..last] }
}

// ---------- the palisade ----------
/// A piece of it: stakes at a step of the circle, or a gate from one step to another.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bit {
    Stakes(usize),
    Gate(usize, usize),
}
/// All of it in the order it is put up, beginning beside a gate and going round.
pub fn bits(v: usize) -> &'static [Bit] {
    static ALL: OnceLock<Vec<Vec<Bit>>> = OnceLock::new();
    &ALL.get_or_init(|| (0..lore::lands::STOPS.len()).map(|v| {
        let Some(r) = ring(v) else { return Vec::new() };
        let l = r.steps.as_bytes();
        let n = l.len();
        let from = (0..n).find(|i| l[*i] == b'#' && l[(i + n - 1) % n] == b'.').unwrap_or(0);
        let mut o = Vec::new();
        for i in (0..n).map(|k| (from + k) % n) {
            match l[i] {
                b'#' => o.push(Bit::Stakes(i)),
                b'.' if l[(i + n - 1) % n] != b'.' => {
                    let long = (0..n).take_while(|k| l[(i + k) % n] == b'.').count();
                    o.push(Bit::Gate(i, long));
                }
                _ => {}
            }
        }
        o
    }).collect())[v]
}
/// So many steps around the circle, and so far outside of it.
pub fn on_ring(v: usize, step: f32, out: f32) -> Vec3 {
    let (c, r) = (&lore::lands::STOPS[v], ring(v).unwrap());
    let a = step / r.steps.len() as f32 * TAU;
    let (x, z) = (c.x as f32 + a.sin() * (r.r + out), c.z as f32 + a.cos() * (r.r + out));
    v3(x, soil(x, z), z)
}
/// How far they have come with it after so many strokes.
pub fn bit_at(v: usize, w: u32) -> usize {
    let n = lore::sites::job(Kind::Wall, v);
    (along(n, Phase::Stakes, w) * bits(v).len() as f32) as usize
}
/// The posts of a gate: two at each end if there are stakes there, and a beam above if it is not too wide.
fn gate(v: usize, i: usize, long: usize) -> [Vec3; 2] {
    [on_ring(v, i as f32 - 0.5, 0.0), on_ring(v, (i + long) as f32 - 0.5, 0.0)]
}
pub(super) fn gate_lamps(v: usize) -> Vec<Vec3> {
    bits(v).iter().filter_map(|b| if let Bit::Gate(i, long) = b { Some(gate(v, *i, *long)) } else { None }).flat_map(|g| {
        let c = &lore::lands::STOPS[v];
        g.map(|p| hang(p, v3(c.x as f32, p.y, c.z as f32)))
    }).collect()
}
/// The lantern on a post, on the side that looks at whoever comes.
fn hang(p: Vec3, c: Vec3) -> Vec3 {
    p + (p - c).norm() * 0.42 + v3(0., 2.55, 0.)
}
pub(super) fn palisade(n: usize, v: usize) -> Plan {
    let (wood, dye, stone) = matter(realm(n));
    let elf = realm(n) == Realm::Elf;
    let mut b = Builder::new();
    let mut ends: Vec<u32> = Vec::new();
    let mut r = Rng::new(seed(n) | 1);
    let c = spot(n, Vec3::ZERO);
    for bit in bits(v) {
        match *bit {
            Bit::Stakes(i) => {
                for k in 0..3 {
                    let p = on_ring(v, i as f32 + (k as f32 - 1.0) / 3.0, 0.03 * r.f());
                    let h = 2.55 + 0.22 * r.f();
                    let c = wood.lit(r.range(0.88, 1.10));
                    b.next().lathe(p - v3(0., 0.4, 0.), &[(0.205, 0.0), (0.195, h + 0.1), (0.0, h + 0.62)], 6, c, mat::WOOD);
                    if elf && k == 1 {
                        b.next().ball(p + v3(0., h + 0.24, 0.), Vec3::ONE * 0.07, dye, mat::METAL, 5);
                    }
                }
                // a rail on the inside, and earth thrown up against the foot
                for y in [0.75f32, 1.95] {
                    b.next().bar(on_ring(v, i as f32 - 0.52, -0.22) + v3(0., y, 0.), on_ring(v, i as f32 + 0.52, -0.22) + v3(0., y, 0.), 0.06, 0.06, 5, wood.lit(0.84), mat::WOOD);
                }
                let at = |s: f32, out: f32, up: f32| on_ring(v, i as f32 + s, out) + v3(0., up, 0.);
                for (o0, o1, h0, h1) in [(0.16f32, 0.62f32, 0.20f32, -0.03f32), (-0.62, -0.16, -0.03, 0.20)] {
                    b.next().quad([at(-0.5, o0, h0), at(-0.5, o1, h1), at(0.5, o1, h1), at(0.5, o0, h0)], hex(0x7d5a44).lit(r.range(0.92, 1.05)), mat::PLAIN);
                }
            }
            Bit::Gate(i, long) => {
                let g = gate(v, i, long);
                for p in g {
                    b.next().lathe(p - v3(0., 0.5, 0.), &[(0.34, 0.0), (0.34, 0.95), (0.27, 1.05), (0.25, 4.6), (0.31, 4.7), (0.31, 4.9), (0.0, 5.25)], 9, wood.lit(1.02), mat::WOOD);
                    b.next().lathe(p - v3(0., 0.2, 0.), &[(0.52, 0.0), (0.48, 0.42), (0.36, 0.52), (0.0, 0.52)], 10, stone, mat::ROCK);
                    let l = hang(p, v3(c.x, p.y, c.z));
                    b.next().bar(p + v3(0., 2.80, 0.), v3(l.x, p.y + 2.80, l.z), 0.022, 0.022, 5, hex(0x3f3a45), mat::METAL);
                    b.next().cube(l, v3(0.18, 0.25, 0.18), hex(0xffe0a0), mat::LAMP);
                    for y in [-0.15f32, 0.15] {
                        b.next().cube(l + v3(0., y, 0.), v3(0.26, 0.05, 0.26), hex(0x3f3a45), mat::METAL);
                    }
                }
                let wide = (g[1] - g[0]).flat();
                if wide < 13.0 {
                    let top = g[0].y.max(g[1].y) + 4.05;
                    let up = |k: f32, y: f32| { let p = g[0].lerp(g[1], k); v3(p.x, top + y, p.z) };
                    b.next().bar(up(-0.05, 0.0), up(1.05, 0.0), 0.17, 0.17, 8, wood, mat::WOOD);
                    b.next().bar(up(-0.02, 0.42), up(1.02, 0.42), 0.10, 0.10, 6, wood.lit(0.9), mat::WOOD);
                    let count = (wide / 0.9).round() as usize;
                    let side = (g[1] - g[0]).norm();
                    for k in 1..count {
                        let k = k as f32 / count as f32;
                        b.next().bar(up(k, 0.0), up(k, 0.42), 0.05, 0.05, 5, wood.lit(0.86), mat::WOOD);
                    }
                    // two pennants in the colour of the land
                    for k in [0.28f32, 0.72] {
                        let p = up(k, -0.15);
                        let q = [p - side * 0.26, p + side * 0.26, p + side * 0.02 - v3(0., 0.85, 0.), p - side * 0.02 - v3(0., 0.85, 0.)];
                        b.next().quad([q[3], q[2], q[1], q[0]], dye, mat::CLOTH);
                    }
                }
            }
        }
        ends.push(b.idx.len() as u32);
    }
    // stones to sit on by the first gate
    let last = ends.len();
    if let Some(Bit::Gate(i, long)) = bits(v).iter().find(|b| matches!(b, Bit::Gate(..))) {
        for (k, s) in [*i as f32 - 2.2, (*i + *long) as f32 + 1.2].into_iter().enumerate() {
            b.next().ball(on_ring(v, s, -1.1) + v3(0., 0.16, 0.), v3(0.44, 0.30, 0.36), stone.lit(0.95 + 0.06 * k as f32), mat::ROCK, 7);
        }
    }
    ends.push(b.idx.len() as u32);
    Plan { b, ends, parts: vec![0..last] }
}
pub(super) fn wall_blocks(n: usize, v: usize, w: u32) -> Vec<Block> {
    let k = if w >= work(n) { bits(v).len() } else { bit_at(v, w) };
    bits(v)[..k].iter().flat_map(|b| match *b {
        Bit::Stakes(i) => vec![(on_ring(v, i as f32, 0.0), 0.60)],
        Bit::Gate(i, long) => gate(v, i, long).map(|p| (p, 0.42)).to_vec(),
    }).map(|(p, r)| Block { x: p.x, z: p.z, a: r, b: r, h: 2.7, round: true }).collect()
}
/// The gates of a palisade: the middle of each, and which way is out.
pub fn gates(v: usize) -> Vec<[f32; 4]> {
    let c = &lore::lands::STOPS[v];
    bits(v).iter().filter_map(|b| {
        let Bit::Gate(i, long) = b else { return None };
        let p = on_ring(v, *i as f32 + (*long as f32 - 1.0) * 0.5, 0.0);
        let d = v3(p.x - c.x as f32, 0., p.z - c.z as f32).norm();
        Some([p.x, p.z, d.x, d.z])
    }).collect()
}
