//! What players set up out in the country besides their houses (`lore::estates`): stakes, gates, wells and lanterns, put
//! together piece by piece in the same way as what the villagers build. And the pegs with a string between them that say
//! where somebody means to build.
use super::cottages::{along_it, floor, realm, seed, spot, yaw, Plan};
use super::hamlet::matter;
use super::*;
use lore::estates::half;
use lore::sites::{work, Kind};

/// Half of the way through a gate.
const WAY: f32 = 1.45;
/// Where the lanterns hang: on the posts of a gate, and on a post of its own.
const HUNG: Vec3 = v3(WAY + 0.22, 2.62, 0.44);
const POST: Vec3 = v3(0.52, 2.55, 0.);

pub(super) fn plan(n: usize, k: Kind) -> Plan {
    let r = realm(n);
    let (wood, dye, stone) = matter(r);
    let elf = r == Realm::Elf;
    let mut b = Builder::new();
    let mut ends: Vec<u32> = Vec::new();
    let mut dice = Rng::new(seed(n) | 1);
    let mid = spot(n, Vec3::ZERO);
    let ground = |x: f32, z: f32| { let q = spot(n, v3(x, 0., z)); soil(q.x, q.z) - mid.y };
    b.push(Mat4::trs(mid, Quat::axis(Vec3::Y, yaw(n)), Vec3::ONE));
    macro_rules! piece {
        ($($t:tt)*) => {{ $($t)*; ends.push(b.idx.len() as u32); }};
    }
    let mut parts = Vec::new();
    let lantern = |b: &mut Builder, l: Vec3| {
        b.next().cube(l, v3(0.18, 0.25, 0.18), hex(0xffe0a0), mat::LAMP);
        for y in [-0.15f32, 0.15] {
            b.next().cube(l + v3(0., y, 0.), v3(0.26, 0.05, 0.26), hex(0x3f3a45), mat::METAL);
        }
        b.next().lathe(l + v3(0., 0.17, 0.), &[(0.15, 0.0), (0.05, 0.10), (0.0, 0.14)], 6, hex(0x3f3a45), mat::METAL);
    };
    // stakes from one place to another along x, a few at a time
    let stake = |b: &mut Builder, dice: &mut Rng, x: f32, i: usize| {
        let (z, h) = (0.03 * dice.f(), 2.55 + 0.22 * dice.f());
        let y = ground(x, z);
        b.next().lathe(v3(x, y - 0.4, z), &[(0.205, 0.0), (0.195, h + 0.1), (0.0, h + 0.62)], 6, wood.lit(dice.range(0.88, 1.10)), mat::WOOD);
        if elf && i % 3 == 1 {
            b.next().ball(v3(x, y + h + 0.24, z), Vec3::ONE * 0.07, dye, mat::METAL, 5);
        }
    };
    match k {
        Kind::Fence => {
            let long = half(k)[0];
            for i in 0..12 {
                piece!({
                    let x = -long + long * 2.0 * (i as f32 + 0.5) / 12.0;
                    stake(&mut b, &mut dice, x, i);
                    if i % 3 == 2 {
                        // a rail on the inside for those that stand, and earth against their feet
                        let (x0, x1) = (x - 1.02, x + 0.22);
                        for y in [0.75f32, 1.95] {
                            b.next().bar(v3(x0, ground(x0, -0.22) + y, -0.22), v3(x1, ground(x1, -0.22) + y, -0.22), 0.06, 0.06, 5, wood.lit(0.84), mat::WOOD);
                        }
                        for s in [-1.0f32, 1.0] {
                            let at = |x: f32, z: f32, up: f32| v3(x, ground(x, z * s) + up, z * s);
                            let q = [at(x0, 0.14, 0.20), at(x0, 0.62, -0.03), at(x1, 0.62, -0.03), at(x1, 0.14, 0.20)];
                            b.next().quad(if s > 0.0 { q } else { [q[3], q[2], q[1], q[0]] }, hex(0x7d5a44).lit(dice.range(0.92, 1.05)), mat::PLAIN);
                        }
                    }
                });
            }
            parts.push(0..ends.len());
        }
        Kind::Gate => {
            let long = half(k)[0];
            for s in [-1.0f32, 1.0] {
                piece!(b.next().lathe(v3(s * (WAY + 0.22), ground(s * (WAY + 0.22), 0.0) - 0.2, 0.), &[(0.50, 0.0), (0.46, 0.42), (0.34, 0.52), (0.0, 0.52)], 10, stone, mat::ROCK));
            }
            parts.push(0..ends.len());
            for s in [-1.0f32, 1.0] {
                piece!(b.next().lathe(v3(s * (WAY + 0.22), ground(s * (WAY + 0.22), 0.0) - 0.4, 0.), &[(0.27, 0.0), (0.24, 4.0), (0.30, 4.1), (0.30, 4.3), (0.0, 4.65)], 9, wood.lit(1.02), mat::WOOD));
            }
            piece!(b.next().bar(v3(-WAY - 0.75, 3.42, 0.), v3(WAY + 0.75, 3.42, 0.), 0.16, 0.16, 8, wood.lit(0.95), mat::WOOD));
            piece!({
                // a board over it, in the colours of the land
                b.next().cube(v3(0., 3.02, 0.), v3(1.5, 0.52, 0.09), dye, mat::WOOD);
                for x in [-0.6f32, 0.6] { b.next().bar(v3(x, 3.26, 0.), v3(x, 3.42, 0.), 0.02, 0.02, 4, hex(0x3f3a45), mat::METAL); }
                b.next().ball(v3(0., 3.02, 0.06), v3(0.16, 0.16, 0.04), GOLD, mat::METAL, 8);
                b.next().ball(v3(0., 3.02, -0.06), v3(0.16, 0.16, 0.04), GOLD, mat::METAL, 8);
            });
            for (i, x) in [-long + 0.18, -long + 0.55, long - 0.55, long - 0.18].into_iter().enumerate() {
                piece!(stake(&mut b, &mut dice, x, i));
            }
            for s in [-1.0f32, 1.0] {
                piece!({
                    let l = v3(HUNG.x * s, HUNG.y, HUNG.z);
                    b.next().bar(v3(l.x, l.y + 0.30, 0.), l + v3(0., 0.30, 0.), 0.022, 0.022, 5, hex(0x3f3a45), mat::METAL);
                    lantern(&mut b, l);
                });
            }
            parts.push(parts.last().map_or(0, |r: &std::ops::Range<usize>| r.end)..ends.len());
        }
        Kind::Well => {
            // the earth that was dug up
            for i in 0..5 {
                piece!({
                    let a = i as f32 * 1.26 + 0.3;
                    b.next().ball(v3(a.sin() * 1.25, ground(a.sin() * 1.25, a.cos() * 1.25) - 0.05, a.cos() * 1.25), v3(0.42, 0.13 + 0.05 * dice.f(), 0.36), hex(0x7d5a44).lit(dice.range(0.92, 1.05)), mat::PLAIN, 6);
                });
            }
            parts.push(0..ends.len());
            // three courses of stones round it
            for c in 0..3 {
                for j in 0..5 {
                    piece!({
                        for i in 0..2 {
                            let a = ((j * 2 + i) as f32 + 0.5 * (c % 2) as f32) * TAU / 10.0;
                            let p = v3(a.sin() * 0.92, 0.10 + c as f32 * 0.29 - if c == 0 { 0.10 } else { 0.0 }, a.cos() * 0.92);
                            b.next().hewn(p, Quat::axis(Vec3::Y, a), v3(0.58, if c == 0 { 0.52 } else { 0.285 }, 0.32), stone.lit(dice.range(0.90, 1.08)), mat::STONE, dice.f());
                        }
                    });
                }
            }
            piece!(b.next().lathe(v3(0., 0.30, 0.), &[(0.80, 0.0), (0.0, 0.0)], 16, hex(0x3f7f9c), mat::MOON));
            let foot = ends.len();
            parts.push(parts[0].end..foot);
            for s in [-1.0f32, 1.0] {
                piece!(b.next().hewn(v3(s * 0.98, 1.22, 0.), Quat::ID, v3(0.15, 2.44, 0.17), wood, mat::WOOD, dice.f()));
            }
            piece!({
                b.next().bar(v3(-1.0, 1.72, 0.), v3(1.0, 1.72, 0.), 0.10, 0.10, 8, wood.lit(1.1), mat::WOOD);
                b.next().bar(v3(1.0, 1.72, 0.), v3(1.30, 1.72, 0.), 0.03, 0.03, 6, hex(0x3f3a45), mat::METAL);
                b.next().bar(v3(1.30, 1.72, 0.), v3(1.30, 1.42, 0.), 0.03, 0.03, 6, hex(0x3f3a45), mat::METAL);
            });
            piece!({
                b.next().bar(v3(0.1, 1.65, 0.08), v3(0.1, 0.98, 0.08), 0.018, 0.018, 5, hex(0xc9b48a), mat::CLOTH);
                b.next().lathe(v3(0.1, 0.70, 0.08), &[(0.0, 0.0), (0.13, 0.0), (0.17, 0.26), (0.15, 0.26), (0.0, 0.20)], 10, wood.lit(1.15), mat::WOOD);
            });
            parts.push(foot..ends.len());
            let frame = ends.len();
            for s in [-1.0f32, 1.0] {
                for i in 0..3 {
                    piece!({
                        let x = -0.9 + 0.9 * i as f32;
                        b.next().hewn(v3(x, 2.62, s * 0.44), Quat::axis(v3(1., 0., 0.), s * 0.72), v3(0.92, 0.07, 1.22), if elf { hex(0x2f7f8e) } else { hex(0x9c6a44) }.lit(dice.range(0.93, 1.06)), mat::ROOF, dice.f());
                    });
                }
            }
            piece!(b.next().bar(v3(-1.42, 3.02, 0.), v3(1.42, 3.02, 0.), 0.07, 0.07, 6, if elf { GOLD } else { wood.lit(0.8) }, if elf { mat::METAL } else { mat::WOOD }));
            parts.push(frame..ends.len());
        }
        _ => {
            for i in 0..2 {
                piece!(b.next().lathe(v3(0., -0.22 + i as f32 * 0.30, 0.), if i == 0 { &[(0.36, 0.0), (0.33, 0.30), (0.0, 0.30)] } else { &[(0.25, 0.0), (0.20, 0.16), (0.0, 0.16)] }, 9, stone.lit(1.0 - i as f32 * 0.06), mat::ROCK));
            }
            parts.push(0..2);
            piece!(b.next().lathe(Vec3::ZERO, &[(0.11, 0.0), (0.085, 2.75), (0.12, 2.80), (0.0, 3.05)], 8, wood, mat::WOOD));
            piece!({
                b.next().bar(v3(0., 2.86, 0.), v3(POST.x + 0.08, 2.86, 0.), 0.045, 0.035, 6, wood.lit(0.92), mat::WOOD);
                b.next().bar(v3(0., 2.45, 0.), v3(0.34, 2.84, 0.), 0.032, 0.032, 5, wood.lit(0.92), mat::WOOD);
            });
            piece!({
                b.next().bar(v3(POST.x, 2.84, 0.), v3(POST.x, 2.70, 0.), 0.012, 0.012, 4, hex(0x3f3a45), mat::METAL);
                lantern(&mut b, POST);
            });
            parts.push(2..ends.len());
        }
    }
    b.pop();
    Plan { b, ends, parts }
}
pub(super) fn lamps(n: usize, k: Kind) -> Vec<Vec3> {
    match k {
        Kind::Gate => [-1.0f32, 1.0].map(|s| spot(n, v3(HUNG.x * s, HUNG.y, HUNG.z))).to_vec(),
        Kind::Lantern => vec![spot(n, POST)],
        _ => Vec::new(),
    }
}
/// What one walks into, as much as there is of it.
pub(super) fn blocks(n: usize, k: Kind, w: u32) -> Vec<Block> {
    let done = w as f32 / work(n) as f32;
    let [a, _] = half(k);
    let round = |p: Vec3, r: f32, h: f32| Block { round: true, a: r, b: r, ..along_it(n, p, r, r, h) };
    match k {
        Kind::Fence => {
            let long = (done * 4.0).floor() * a * 0.5;
            if long > 0.0 { vec![along_it(n, v3(-a + long * 0.5, 0., 0.), long * 0.5, 0.21, 2.9)] } else { Vec::new() }
        }
        Kind::Gate if done > 0.45 => [-1.0f32, 1.0].map(|s| along_it(n, v3(s * (a + WAY) * 0.5, 0., 0.), (a - WAY) * 0.5, 0.26, 3.2)).to_vec(),
        Kind::Well if done > 0.3 => vec![round(Vec3::ZERO, 1.08, 1.0)],
        Kind::Lantern if done > 0.5 => vec![round(Vec3::ZERO, 0.24, 2.8)],
        _ => Vec::new(),
    }
}
/// Four pegs with a string between them around a piece of ground, in the measure of whatever is to stand there. `front` says
/// which way it looks. Lies along the ground.
pub fn pegs(x: f32, z: f32, turn: u8, half: [f32; 2], good: bool) -> Builder {
    let mut b = Builder::new();
    let q = Quat::axis(Vec3::Y, turn as f32 * PI * 0.5);
    let at = |u: f32, v: f32, up: f32| {
        let d = q.rot(v3(u, 0., v));
        v3(x + d.x, soil(x + d.x, z + d.z) + up, z + d.z)
    };
    let (a, c) = (half[0], half[1]);
    let string = if good { hex(0xf4ecd2) } else { hex(0xd8483f) };
    let l = [(-a, -c), (a, -c), (a, c), (-a, c)];
    for (i, (u, v)) in l.iter().enumerate() {
        b.next().bar(at(*u, *v, -0.2), at(*u, *v, 0.62), 0.045, 0.035, 6, hex(0x9a6b48), mat::WOOD);
        let (u1, v1) = l[(i + 1) % 4];
        let n = ((u1 - u).hypot(v1 - v) / 1.2).ceil() as usize;
        for k in 0..n {
            let p = |k: usize| { let t = k as f32 / n as f32; at(u + (u1 - u) * t, v + (v1 - v) * t, 0.50 - 0.10 * (t * PI).sin()) };
            b.next().bar(p(k), p(k + 1), 0.014, 0.014, 4, string, mat::GLOW);
        }
        // a rag on each corner that one sees from afar
        b.next().cube(at(*u, *v, 0.56), v3(0.12, 0.10, 0.12), string, mat::CLOTH);
    }
    // an arrow on the ground on the side of the door
    let tip = at(0., c + 0.9, 0.06);
    for s in [-1.0f32, 1.0] {
        b.next().bar(at(s * 0.45, c + 0.35, 0.06), tip, 0.035, 0.035, 5, string, mat::GLOW);
    }
    b
}
/// How high the middle of it lies, for whoever wants to see it.
pub fn top(n: usize) -> f32 {
    floor(n)
}
