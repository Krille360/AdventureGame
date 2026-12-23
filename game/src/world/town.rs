//! Lightholm: walls, streets of houses, halls to walk into, the square and the castle.
//! Then the villages, the towns of the other realms and the camps of those who live by robbery.

use super::build::*;
use super::data::*;
use super::map::*;
use ink::mesh::*;
use ink::*;

const WOOD: Rgb = hex(0x5a4034);
const STONE: Rgb = hex(0xcfc3b0);
const DARK_STONE: Rgb = hex(0xaea28f);
const GOLD: Rgb = hex(0xdba544);
const RED: Rgb = hex(0xa53038);
const BLUE: Rgb = hex(0x35507f);
const CREAM: Rgb = hex(0xefe3cb);
const ROOFS: [u32; 7] = [0xa14a40, 0x8f4248, 0xb06844, 0x40737a, 0x5f7090, 0x7f567c, 0xae8040];
const WALLS: [u32; 6] = [0xefe3cb, 0xe8d3b4, 0xe6dccb, 0xe2cdbe, 0xdde0cf, 0xe6d3ac];

/// Where people have something to do.
#[derive(Default, Clone)]
pub struct Spots {
    /// By the name of the hall: behind the counter, in front of it, and which way the keeper looks.
    pub counters: Vec<(&'static str, Vec3, Vec3, f32)>,
    pub dummies: Vec<Vec3>,
    pub fire: Vec<Vec3>,
    pub mira: Vec3,
    pub mira_yaw: f32,
}

fn tower(k: &mut Kit, x: f32, z: f32, w: f32, h: f32, roof: Rgb) {
    let r = w * 0.5;
    let b = k.b().next();
    b.lathe(v3(x, 0., z), &[(r + 0.45, 0.0), (r + 0.35, 1.0), (r, 1.3), (r, h - 0.6), (r + 0.5, h), (r + 0.5, h + 0.3), (0.0, h + 0.3)], 14, STONE, mat::STONE);
    for i in 0..10 {
        let a = i as f32 / 10.0 * TAU;
        b.next().block(v3(x + a.sin() * (r + 0.28), h + 0.75, z + a.cos() * (r + 0.28)), v3(0.95, 0.9, 0.42), v3(0., a, 0.), STONE.lit(1.05), mat::STONE);
    }
    b.next().lathe(v3(x, h + 0.9, z), &[(0.0, 0.0), (r + 0.75, 0.0), (r + 0.55, 0.35), (r * 0.52, w * 0.52), (0.10, w * 0.98), (0.0, w * 1.0)], 14, roof, mat::ROOF);
    b.next().ball(v3(x, h + 1.0 + w, z), v3(0.16, 0.26, 0.16), GOLD, mat::METAL, 6);
    for i in 0..4 {
        let a = i as f32 / 4.0 * TAU + 0.4;
        b.next().block(v3(x + a.sin() * r, h * 0.62, z + a.cos() * r), v3(0.34, 1.3, 0.24), v3(0., a, 0.), hex(0xf6d489), mat::WINDOW);
    }
    k.post(x, z, r + 0.2, h);
}
fn wall(k: &mut Kit, x1: f32, z1: f32, x2: f32, z2: f32) {
    let l = (x2 - x1).hypot(z2 - z1);
    let n = (l / 40.0).ceil().max(1.0);
    for i in 0..n as usize {
        // in pieces, so that what is out of sight can be skipped
        let (t0, t1) = (i as f32 / n, (i + 1) as f32 / n);
        let (cx, cz) = (x1 + (x2 - x1) * (t0 + t1) * 0.5, z1 + (z2 - z1) * (t0 + t1) * 0.5);
        let yaw = if z1 == z2 { 0.0 } else { PI / 2.0 };
        let l = l / n;
        k.frame(cx, cz, yaw, CITY.h, |k| {
            k.cube(0., 3.4, 0., l, 7.4, 2.4, STONE, mat::STONE);
            k.cube(0., 0.3, 0., l, 1.2, 3.0, DARK_STONE, mat::STONE);
            k.cube(0., 6.6, 0., l, 0.35, 2.75, DARK_STONE, mat::STONE);
            let m = (l / 2.2) as usize;
            for j in 0..m {
                let x = -l * 0.5 + (j as f32 + 0.5) * l / m as f32;
                for s in [-1.0, 1.0] {
                    if j % 2 == 0 {
                        k.cube(x, 7.65, s * 1.0, 1.2, 1.15, 0.45, STONE.lit(1.05), mat::STONE);
                    }
                }
            }
            k.solid(0., 0., l * 0.5, 1.25, 8.4);
        });
    }
}
fn gate(k: &mut Kit, x: f32, z: f32, yaw: f32) {
    k.frame(x, z, yaw, CITY.h, |k| {
        for s in [-1.0, 1.0] {
            tower(k, s * 9.0, 0., 5.6, 12.5, BLUE);
            k.banner(s * 5.2, 7.4, 1.75, RED, 3.2);
            k.lamp(s * 5.4, 4.0);
            k.lamp(s * 5.4, -4.0);
        }
        k.cube(0., 9.2, 0., 13., 3.4, 3.2, STONE, mat::STONE);
        for i in -3..=3 {
            k.cube(i as f32 * 1.9, 11.4, 0., 1.0, 1.1, 3.3, STONE.lit(1.05), mat::STONE);
        }
        // the arch
        for i in 0..9 {
            let a = (i as f32 / 8.0 - 0.5) * PI;
            k.tilt(v3(a.sin() * 5.6, 4.0 + a.cos() * 3.6, 0.), v3(1.5, 0.9, 3.4), v3(0., 0., -a), DARK_STONE, mat::STONE);
        }
        for i in -5..=5 {
            k.cube(i as f32 * 0.95, 8.2, 0.9, 0.14, 1.9, 0.14, hex(0x4c4652), mat::METAL);
        }
    });
}
/// An ordinary house with timber frames. Nobody asks you in.
fn house(k: &mut Kit, w: f32, d: f32, h: f32, roof: Rgb, wall: Rgb, r: &mut Rng) {
    let two = h > 6.2;
    k.cube(0., 0.25, 0., w + 0.24, 0.8, d + 0.24, hex(0x9a9088), mat::STONE);
    k.cube(0., h * 0.5, 0., w, h, d, wall, mat::PLAIN);
    if two {
        // the upper floor juts out over the street
        k.cube(0., h * 0.75, 0.16, w + 0.36, h * 0.5, d + 0.40, wall.lit(1.02), mat::PLAIN);
        k.cube(0., h * 0.5, 0.16, w + 0.52, 0.26, d + 0.58, WOOD, mat::WOOD);
    }
    let (fx, fz) = if two { (w * 0.5 + 0.18, d * 0.5 + 0.36) } else { (w * 0.5, d * 0.5) };
    for a in [-1.0, 1.0] {
        for b in [-1.0, 1.0] {
            k.cube(a * w * 0.5, h * 0.25, b * d * 0.5, 0.30, h * 0.5, 0.30, WOOD, mat::WOOD);
            k.cube(a * fx, h * 0.75, if b > 0.0 { fz } else { -d * 0.5 - 0.04 }, 0.30, h * 0.5, 0.30, WOOD, mat::WOOD);
        }
    }
    k.cube(0., h - 0.1, 0.10, fx * 2.0 + 0.2, 0.24, d + 0.5, WOOD, mat::WOOD);
    // crossed beams on the front of the upper half
    let y = h * 0.75;
    for s in [-1.0, 1.0] {
        let l = (w * 0.16).hypot(h * 0.42);
        k.tilt(v3(s * w * 0.40, y, fz), v3(0.16, l, 0.12), v3(0., 0., s * (w * 0.16).atan2(h * 0.42)), WOOD, mat::WOOD);
    }
    // door with steps
    let dx = if r.f() < 0.5 { -w * 0.22 } else { w * 0.22 };
    let door = hex(*r.pick(&[0x7a4a34, 0x3f5f70, 0x5e6b3f, 0x7a3a3f]));
    k.cube(dx, 1.22, d * 0.5 + 0.03, 1.40, 2.55, 0.16, WOOD, mat::WOOD);
    k.cube(dx, 1.16, d * 0.5 + 0.08, 1.10, 2.32, 0.14, door, mat::WOOD);
    k.b().next().ball(v3(dx + 0.38, 1.12, d * 0.5 + 0.18), v3(0.06, 0.06, 0.06), GOLD, mat::METAL, 5);
    k.cube(dx, 0.05, d * 0.5 + 0.45, 1.7, 0.18, 0.8, DARK_STONE, mat::STONE);
    k.window(-dx, 1.75, d * 0.5, 0.0, 1.15, 1.25, WOOD);
    if r.f() < 0.75 {
        k.pot(-dx, 0.98, d * 0.5 + 0.26, 1.2, r);
    }
    if two {
        for x in [-w * 0.20, w * 0.20] {
            k.window(x, y, fz, 0.0, 0.95, 1.15, WOOD);
        }
    }
    for s in [-1.0, 1.0] {
        k.window(s * w * 0.5, 1.8, -d * 0.12, s, 0.95, 1.15, WOOD);
        if two {
            k.window(s * fx, y, d * 0.12, s, 0.95, 1.15, WOOD);
        }
    }
    let rise = d * r.range(0.42, 0.56);
    k.roof(fx * 2.0, d + if two { 0.4 } else { 0.0 }, h, rise, 0.75, roof, wall.lit(0.96));
    let (cx, cz) = (w * 0.28, -d * 0.18);
    k.cube(cx, h + rise * 0.8, cz, 0.85, rise + 1.0, 0.85, hex(0x9a7c70), mat::STONE);
    k.cube(cx, h + rise * 1.3 + 0.55, cz, 1.05, 0.22, 1.05, hex(0x6a5650), mat::STONE);
    let p = k.at(cx, h + rise * 1.3 + 0.9, cz);
    k.chimneys.push(p);
    k.solid(0., 0., w * 0.5 + 0.1, d * 0.5 + 0.1, h);
}
fn shelf(k: &mut Kit, x: f32, z: f32, w: f32, side: bool, r: &mut Rng, goods: &str) {
    let (a, b) = if side { (0.45, w) } else { (w, 0.45) };
    k.cube(x, 1.5, z, a, 3.0, b, hex(0x5e4438), mat::WOOD);
    let toward = if side { -x.signum() } else { 1.0 };
    for row in 0..4 {
        let y = 0.42 + row as f32 * 0.72;
        let (sx, sz) = if side { (toward * 0.10, 0.0) } else { (0.0, 0.10) };
        k.cube(x + sx, y - 0.06, z + sz, a + if side { 0.15 } else { 0.0 }, 0.07, b + if side { 0.0 } else { 0.15 }, hex(0x8a6349), mat::WOOD);
        let n = (w / 0.26) as usize;
        for i in 0..n {
            if r.f() < 0.22 {
                continue;
            }
            let t = -w * 0.5 + (i as f32 + 0.5) * w / n as f32;
            let (px, pz) = if side { (x + toward * 0.27, z + t) } else { (x + t, z + 0.27) };
            let c = hex(*r.pick(&[0xa53038, 0x35507f, 0x4d7a5a, 0xc9a05a, 0x7a5276, 0xe0d2b0]));
            match goods {
                "book" => {
                    let h = r.range(0.32, 0.46);
                    k.cube(px, y + h * 0.5, pz, if side { 0.24 } else { 0.11 }, h, if side { 0.11 } else { 0.24 }, c, mat::PLAIN);
                }
                "bottle" => {
                    let c = hex(*r.pick(&[0xd8454f, 0x4f8fd0, 0x6cc070, 0xb070d0, 0xe8b04a]));
                    k.b().next().lathe(v3(px, y, pz), &[(0.0, 0.0), (0.085, 0.0), (0.10, 0.12), (0.035, 0.22), (0.035, 0.31), (0.05, 0.33), (0.0, 0.33)], 7, c, mat::METAL);
                }
                _ => {
                    k.b().next().lathe(v3(px, y, pz), &[(0.0, 0.0), (0.09, 0.0), (0.10, 0.20), (0.08, 0.20), (0.0, 0.18)], 7, hex(0xb08a5a), mat::WOOD);
                }
            }
        }
    }
    k.solid(x, z, a * 0.5, b * 0.5, 3.0);
}
fn table(k: &mut Kit, x: f32, z: f32) {
    let b = k.b().next();
    b.lathe(v3(x, 0., z), &[(0.0, 0.0), (0.40, 0.0), (0.36, 0.08), (0.08, 0.16), (0.08, 0.78), (0.72, 0.80), (0.75, 0.84), (0.72, 0.88), (0.0, 0.88)], 14, hex(0x9a6c48), mat::WOOD);
    b.next().lathe(v3(x + 0.2, 0.88, z + 0.1), &[(0.0, 0.0), (0.07, 0.0), (0.08, 0.16), (0.06, 0.16), (0.0, 0.14)], 8, hex(0xc9a05a), mat::WOOD);
    b.next().ball(v3(x - 0.15, 0.93, z - 0.1), v3(0.16, 0.06, 0.16), hex(0xe7c186), mat::PLAIN, 5);
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU + 0.6;
        let (sx, sz) = (x + a.sin() * 1.15, z + a.cos() * 1.15);
        b.next().lathe(v3(sx, 0., sz), &[(0.0, 0.0), (0.20, 0.0), (0.16, 0.44), (0.24, 0.46), (0.24, 0.52), (0.0, 0.52)], 9, hex(0x7a5038), mat::WOOD);
    }
    k.post(x, z, 0.75, 0.9);
}
/// A building one can walk into: floor, walls with a doorway, a counter and somebody behind it.
fn hall(k: &mut Kit, h: &Hall, r: &mut Rng, spots: &mut Spots) {
    let (w, d, hh) = (h.w, h.d, h.h);
    let (wall, roof) = (hex(h.wall), hex(h.roof));
    let gap = 1.5;
    k.frame(h.x, h.z, h.yaw(), CITY.h, |k| {
        k.cube(0., -0.02, 0., w, 0.14, d, hex(0x5a3d30), mat::WOOD);
        let n = (w / 0.8) as usize;
        for i in 0..n {
            k.b().cube(v3(-w * 0.5 + (i as f32 + 0.5) * w / n as f32, 0.0, 0.), v3(w / n as f32 - 0.02, 0.14, d), hex(if i % 2 == 0 { 0x9a6f52 } else { 0xa5785a }), mat::WOOD);
        }
        let fw = (w * 0.5 - gap) * 0.5;
        for (x, z, a, b) in [(0., -d * 0.5, w, 0.4), (-w * 0.5, 0., 0.4, d), (w * 0.5, 0., 0.4, d), (-gap - fw, d * 0.5, fw * 2.0, 0.4), (gap + fw, d * 0.5, fw * 2.0, 0.4)] {
            k.cube(x, hh * 0.5, z, a, hh, b, wall, mat::PLAIN);
            k.cube(x, 0.3, z, a + 0.16, 0.8, b + 0.16, hex(0x9a9088), mat::STONE);
            k.cube(x, hh * 0.56, z, a + 0.1, 0.2, b + 0.1, WOOD, mat::WOOD);
            k.cube(x, hh - 0.1, z, a + 0.14, 0.26, b + 0.14, WOOD, mat::WOOD);
            k.solid(x, z, a * 0.5 + 0.05, b * 0.5 + 0.05, hh);
        }
        k.cube(0., hh - (hh - 3.3) * 0.5, d * 0.5, gap * 2.0, hh - 3.3, 0.4, wall, mat::PLAIN);
        k.cube(0., 3.35, d * 0.5, gap * 2.0 + 0.5, 0.3, 0.62, WOOD, mat::WOOD);
        for s in [-1.0, 1.0] {
            k.cube(s * (gap + 0.1), 1.7, d * 0.5, 0.3, 3.4, 0.62, WOOD, mat::WOOD);
            // the doors stand open
            k.tilt(v3(s * (gap - 0.02) + s * 0.05, 1.62, d * 0.5 + 0.90), v3(0.12, 3.1, 1.35), v3(0., s * 0.12, 0.), hex(0x8a5842), mat::WOOD);
            for b in [-1.0, 1.0] {
                k.cube(s * w * 0.5, hh * 0.5, b * d * 0.5, 0.5, hh, 0.5, WOOD, mat::WOOD);
            }
            k.window(s * (gap + fw), 2.1, d * 0.5 + 0.18, 0.0, 1.4, 1.6, WOOD);
            for z in [-d * 0.22, d * 0.2] {
                k.window(s * (w * 0.5 + 0.18), 2.1, z, s, 1.4, 1.6, WOOD);
            }
            k.lamp(s * 2.9, d * 0.5 + 1.6);
            k.pot(s * (gap + fw), 1.08, d * 0.5 + 0.48, 1.7, r);
        }
        k.cube(0., 0.02, d * 0.5 + 1.2, 4.2, 0.2, 2.0, DARK_STONE, mat::STONE);
        k.cube(0., hh, 0., w, 0.2, d, hex(0x6a4a3c), mat::WOOD);
        for i in 0..(d / 2.6) as usize {
            k.cube(0., hh - 0.24, -d * 0.5 + (i as f32 + 0.7) * 2.6, w, 0.32, 0.3, WOOD, mat::WOOD);
        }
        let mut top = hh;
        if h.up > 0.0 {
            k.cube(0., hh + h.up * 0.5, 0., w + 0.3, h.up, d + 0.3, wall.lit(1.02), mat::PLAIN);
            k.cube(0., hh + 0.1, 0., w + 0.5, 0.3, d + 0.5, WOOD, mat::WOOD);
            for i in -2..=2 {
                k.window(i as f32 * w / 5.6, hh + h.up * 0.52, d * 0.5 + 0.18, 0.0, 1.2, 1.5, WOOD);
            }
            for s in [-1.0, 1.0] {
                for i in -2..=2 {
                    k.window(s * (w * 0.5 + 0.18), hh + h.up * 0.52, i as f32 * d / 6.0, s, 1.2, 1.5, WOOD);
                }
            }
            top += h.up;
        }
        let rise = d * if h.up > 0.0 { 0.32 } else { 0.42 };
        k.roof(w, d, top, rise, 0.9, roof, wall.lit(0.97));
        let (cx, cz) = (w * 0.32, -d * 0.24);
        k.cube(cx, top + rise * 0.8, cz, 1.2, rise + 1.4, 1.2, hex(0x8e837c), mat::STONE);
        let p = k.at(cx, top + rise * 1.5 + 0.9, cz);
        k.chimneys.push(p);
        // the sign over the door
        let sy = if h.up > 0.0 { 4.9 } else { 4.15 };
        k.cube(0., sy, d * 0.5 + 0.30, 5.4, 1.15, 0.14, WOOD, mat::WOOD);
        k.cube(0., sy, d * 0.5 + 0.38, 5.1, 0.88, 0.06, hex(0xf0dfb8), mat::PLAIN);
        let p = k.at(0., sy, d * 0.5 + 0.5);
        k.labels.push((p, h.name, h.sub));
        let p = k.at(0., hh - 1.2, 0.);
        k.lamps.push(p);
        k.b().next().lathe(v3(0., hh - 1.2, 0.), &[(0.0, 0.0), (0.42, 0.0), (0.46, 0.08), (0.40, 0.12), (0.0, 0.10)], 12, hex(0x4c4652), mat::METAL);
        for i in 0..6 {
            let a = i as f32 / 6.0 * TAU;
            k.b().next().lathe(v3(a.sin() * 0.36, hh - 1.10, a.cos() * 0.36), &[(0.0, 0.0), (0.05, 0.0), (0.05, 0.16), (0.03, 0.22), (0.0, 0.30)], 5, hex(0xffe6a8), mat::GLOW);
        }
        k.cube(0., hh - 0.6, 0., 0.05, 1.1, 0.05, hex(0x4c4652), mat::METAL);
        if h.id.starts_with("lot") {
            for (x, z) in [(-3.0, -2.0), (2.5, -3.4), (3.6, 1.0)] {
                k.crate_(x, z, 1.0, 0.0);
            }
            return;
        }
        // the counter
        let b = -d * 0.5 + 3.1;
        let cw = (w * 0.44).min(7.5);
        k.cube(0., 0.55, b, cw, 1.1, 0.8, roof.lit(0.85), mat::WOOD);
        k.cube(0., 1.14, b, cw + 0.24, 0.12, 1.05, hex(0xa97b55), mat::WOOD);
        k.solid(0., b, cw * 0.5 + 0.1, 0.5, 1.2);
        k.cube(0., 0.09, b + 3.2, 3.6, 0.04, 4.2, roof, mat::CLOTH);
        k.cube(0., 0.10, b + 3.2, 3.2, 0.04, 3.8, roof.mix(CREAM, 0.45), mat::CLOTH);
        k.cube(0., 0.11, b + 3.2, 2.9, 0.04, 3.5, roof, mat::CLOTH);
        let goods = match h.id {
            "potions" => "bottle",
            "tomes" | "guild" => "book",
            _ => "mug",
        };
        shelf(k, -w * 0.24, -d * 0.5 + 0.5, w * 0.40, false, r, goods);
        shelf(k, w * 0.24, -d * 0.5 + 0.5, w * 0.40, false, r, goods);
        let (keep, desk) = (k.at(0., 0., b - 1.25), k.at(0., 0., b + 1.6));
        spots.counters.push((h.id, keep, desk, h.yaw()));
        match h.id {
            "guild" | "inn" => {
                for (x, z) in [(-w * 0.30, d * 0.16), (w * 0.30, d * 0.10), (-w * 0.28, -d * 0.12), (w * 0.31, d * 0.34)] {
                    table(k, x, z);
                }
                // a fire in the wall
                k.cube(w * 0.5 - 0.6, 1.3, -d * 0.08, 1.0, 2.6, 2.6, hex(0x9a9088), mat::STONE);
                k.cube(w * 0.5 - 1.05, 0.75, -d * 0.08, 0.3, 1.1, 1.5, hex(0x2a2028), mat::PLAIN);
                k.b().next().lathe(v3(w * 0.5 - 1.1, 0.25, -d * 0.08), &[(0.0, 0.0), (0.24, 0.05), (0.20, 0.25), (0.08, 0.50), (0.0, 0.70)], 7, hex(0xff9a3c), mat::GLOW);
                let p = k.at(w * 0.5 - 1.5, 1.0, -d * 0.08);
                k.lamps.push(p);
                spots.fire.push(p);
                k.solid(w * 0.5 - 0.6, -d * 0.08, 0.6, 1.3, 2.6);
            }
            "weapons" => {
                for i in 0..5 {
                    let x = -w * 0.5 + 0.32;
                    let z = -1.6 + i as f32 * 0.9;
                    k.cube(x, 2.2, z, 0.06, 1.5, 0.14, hex(0xcfd6da), mat::METAL);
                    k.cube(x, 1.42, z, 0.08, 0.09, 0.46, GOLD, mat::METAL);
                    k.cube(x, 1.24, z, 0.07, 0.28, 0.08, hex(0x3b3442), mat::WOOD);
                }
                k.cube(w * 0.5 - 2.2, 0.35, 1.2, 0.7, 0.7, 0.7, hex(0x3b3442), mat::WOOD);
                k.cube(w * 0.5 - 2.2, 0.85, 1.2, 1.4, 0.34, 0.6, hex(0x6a6c78), mat::METAL);
                k.solid(w * 0.5 - 2.2, 1.2, 0.7, 0.4, 1.0);
            }
            "armour" => {
                for (x, z) in [(-w * 0.5 + 1.4, 0.4), (-w * 0.5 + 1.4, 2.8), (w * 0.5 - 1.4, 0.4), (w * 0.5 - 1.4, 2.8)] {
                    let c = hex(*r.pick(&[0xaab4c0, 0x7a5a42, 0x5b6683, 0xb08a4a]));
                    let b = k.b().next();
                    b.lathe(v3(x, 0., z), &[(0.0, 0.0), (0.40, 0.0), (0.38, 0.08), (0.06, 0.14), (0.06, 0.95), (0.0, 0.95)], 9, WOOD, mat::WOOD);
                    b.next().lathe(v3(x, 0.95, z), &[(0.0, 0.0), (0.30, 0.0), (0.24, 0.22), (0.31, 0.55), (0.20, 0.72), (0.0, 0.76)], 12, c, mat::METAL);
                    b.next().ball(v3(x, 1.95, z), v3(0.15, 0.19, 0.17), c, mat::METAL, 7);
                    k.post(x, z, 0.4, 2.0);
                }
            }
            "potions" => {
                let (x, z) = (w * 0.5 - 2.0, 1.6);
                let b = k.b().next();
                b.lathe(v3(x, 0.1, z), &[(0.0, 0.0), (0.45, 0.05), (0.80, 0.40), (0.82, 0.80), (0.70, 1.02), (0.78, 1.10), (0.66, 1.10), (0.64, 1.0), (0.0, 1.0)], 14, hex(0x3b3442), mat::METAL);
                b.next().lathe(v3(x, 1.10, z), &[(0.62, 0.0), (0.0, 0.03)], 14, hex(0xa6e25a), mat::GLOW);
                k.post(x, z, 0.85, 1.2);
            }
            _ => {}
        }
        if h.id == "guild" {
            // the board with work on it, and Mira beside it
            let x = -w * 0.5 + 0.35;
            k.cube(x, 2.2, 1.0, 0.16, 2.5, 4.4, WOOD, mat::WOOD);
            k.cube(x + 0.10, 2.2, 1.0, 0.06, 2.2, 4.0, hex(0xb98a5c), mat::WOOD);
            for i in 0..14 {
                let c = hex(*r.pick(&[0xf4ead2, 0xf8f2e4, 0xe9d9b4, 0xf2dfc4]));
                k.tilt(v3(x + 0.15 + i as f32 * 0.001, 1.45 + (i % 3) as f32 * 0.68 + r.range(-0.06, 0.06), -0.65 + (i / 3) as f32 * 0.80 + r.range(-0.08, 0.08)), v3(0.02, 0.56, 0.44), v3(r.range(-0.07, 0.07), 0., 0.), c, mat::PLAIN);
            }
            spots.mira = k.at(-w * 0.5 + 2.4, 0., 4.4);
            spots.mira_yaw = h.yaw() + 0.7;
        }
    });
}
fn plaza(k: &mut Kit) {
    k.frame(PLAZA[0], PLAZA[1], 0.0, CITY.h, |k| {
        let b = k.b().next();
        b.lathe(Vec3::ZERO, &[(0.0, 0.0), (5.3, 0.0), (5.3, 0.18), (4.9, 0.20), (4.9, 0.85), (5.05, 0.95), (4.95, 1.08), (4.35, 1.08), (4.30, 0.30), (0.0, 0.30)], 36, STONE, mat::STONE);
        b.next().lathe(Vec3::ZERO, &[(0.0, 0.3), (0.95, 0.3), (0.80, 0.9), (0.42, 1.3), (0.38, 1.9), (1.95, 2.25), (2.10, 2.45), (2.00, 2.52), (1.75, 2.42), (0.0, 2.30)], 24, STONE.lit(1.03), mat::STONE);
        b.next().lathe(Vec3::ZERO, &[(0.0, 2.3), (0.30, 2.4), (0.24, 3.2), (0.98, 3.45), (1.06, 3.60), (0.98, 3.64), (0.80, 3.56), (0.0, 3.5)], 18, STONE.lit(1.05), mat::STONE);
        b.next().lathe(Vec3::ZERO, &[(0.0, 3.5), (0.22, 3.55), (0.12, 4.1), (0.20, 4.3), (0.0, 4.65)], 10, GOLD, mat::METAL);
        k.post(0., 0., 5.15, 1.1);
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU + 0.39;
            k.lamp(a.sin() * 17.6, a.cos() * 17.6);
        }
        for i in 0..4 {
            let a = i as f32 * PI / 2.0 + PI / 4.0;
            let (s, c) = a.sin_cos();
            k.tilt(v3(s * 9.0, 0.48, c * 9.0), v3(2.6, 0.12, 0.75), v3(0., a, 0.), hex(0x9a6c48), mat::WOOD);
            k.tilt(v3(s * 8.66, 0.92, c * 8.66), v3(2.6, 0.5, 0.10), v3(0., a, 0.), hex(0x9a6c48), mat::WOOD);
            for t in [-1.0, 1.0] {
                k.tilt(v3(s * 9.0 + c * t, 0.22, c * 9.0 - s * t), v3(0.14, 0.45, 0.65), v3(0., a, 0.), hex(0x3b3442), mat::METAL);
            }
        }
    });
}
fn stall(k: &mut Kit, x: f32, z: f32, yaw: f32, c: Rgb, r: &mut Rng) {
    k.frame(x, z, yaw, CITY.h, |k| {
        k.cube(0., 0.5, 0., 3.2, 1.0, 1.2, hex(0x8d6748), mat::WOOD);
        for i in [-1.0, 1.0] {
            k.cube(i * 1.55, 1.6, 0.7, 0.12, 3.2, 0.12, WOOD, mat::WOOD);
            k.cube(i * 1.55, 1.8, -1.9, 0.12, 3.6, 0.12, WOOD, mat::WOOD);
        }
        for i in -3..=3 {
            let q = if i % 2 == 0 { c } else { CREAM };
            k.tilt(v3(i as f32 * 0.5, 3.42, -0.55), v3(0.5, 0.08, 3.5), v3(0.13, 0., 0.), q, mat::CLOTH);
            k.cube(i as f32 * 0.5, 3.02, 1.20, 0.5, 0.42, 0.05, q, mat::CLOTH);
        }
        for i in 0..5 {
            let cx = -1.25 + i as f32 * 0.62;
            k.cube(cx, 1.10, 0.05, 0.54, 0.20, 0.8, hex(0xa97b50), mat::WOOD);
            let col = hex(*r.pick(&[0xc8483f, 0xe0a441, 0x7fa356, 0xd87a4a, 0x8a5aa0]));
            for j in 0..7 {
                let p = v3(cx + (j % 3) as f32 * 0.16 - 0.16, 1.25 + (j / 6) as f32 * 0.1, -0.2 + (j / 3) as f32 * 0.22);
                k.b().next().ball(p, v3(0.095, 0.09, 0.095), col.lit(r.range(0.9, 1.1)), mat::PLAIN, 5);
            }
        }
        k.solid(0., 0., 1.7, 0.7, 1.1);
    });
}
fn castle(k: &mut Kit) {
    let white = hex(0xe9e2d4);
    k.frame(0., -212., 0., CITY.h, |k| {
        // the curtain wall around the court
        for s in [-1.0, 1.0] {
            k.cube(s * 64., 5.0, 3.0, 2.6, 11.0, 118., STONE, mat::STONE);
            k.solid(s * 64., 3.0, 1.4, 59., 11.);
            tower(k, s * 64., 62., 9.0, 17., BLUE);
            tower(k, s * 64., -54., 9.0, 17., BLUE);
            k.cube(s * 36.5, 5.0, 62., 55., 11.0, 2.6, STONE, mat::STONE);
            k.solid(s * 36.5, 62., 27.5, 1.4, 11.);
            tower(k, s * 9.0, 62., 6.4, 15., RED);
            k.banner(s * 5.0, 9.6, 63.5, BLUE, 4.0);
        }
        k.cube(0., 10.4, 62., 12., 3.0, 3.2, STONE, mat::STONE);
        k.cube(0., 5.0, -56., 128., 11.0, 2.6, STONE, mat::STONE);
        k.solid(0., -56., 64., 1.4, 11.);
        // the keep in three steps, with a tall spire in the middle
        for (w, h, d, z, y) in [(56.0f32, 15.0f32, 34.0f32, -28.0f32, 0.0f32), (38.0, 11.0, 24.0, -30.0, 15.0), (20.0, 12.0, 16.0, -32.0, 26.0)] {
            k.cube(0., y + h * 0.5, z, w, h, d, white, mat::STONE);
            k.cube(0., y + h, z, w + 1.2, 0.7, d + 1.2, DARK_STONE, mat::STONE);
            for i in 0..(w / 2.6) as usize {
                k.cube(-w * 0.5 + 1.0 + i as f32 * 2.6, y + h + 0.85, z + d * 0.5 + 0.3, 1.3, 1.1, 0.6, white.lit(1.04), mat::STONE);
            }
            for i in 0..(w / 6.0) as usize {
                let x = -w * 0.5 + 3.0 + i as f32 * (w - 6.0) / ((w / 6.0) as usize - 1).max(1) as f32;
                if y > 0.0 || x.abs() > 5.0 {
                    k.window(x, y + h * 0.58, z + d * 0.5, 0.0, 1.5, 3.4, hex(0xb9a98c));
                }
            }
        }
        k.solid(0., -28., 28., 17., 15.);
        for s in [-1.0, 1.0] {
            tower(k, s * 30., -12., 9.0, 24., BLUE);
            tower(k, s * 30., -44., 9.0, 28., BLUE);
            tower(k, s * 17., -20., 6.0, 34., RED);
            k.banner(s * 7.5, 11.0, -10.7, RED, 6.5);
            k.lamp(s * 6.0, 2.0);
            k.lamp(s * 6.0, 22.0);
            k.lamp(s * 6.0, 42.0);
        }
        tower(k, 0., -32., 11.0, 50., BLUE);
        // the great doors, shut for now
        k.cube(0., 4.0, -10.8, 7.4, 8.4, 0.8, DARK_STONE, mat::STONE);
        for s in [-1.0, 1.0] {
            k.cube(s * 1.45, 3.4, -10.4, 2.8, 6.8, 0.4, hex(0x6a4032), mat::WOOD);
            for y in [1.4, 3.6, 5.8] {
                k.cube(s * 1.45, y, -10.15, 2.7, 0.22, 0.12, hex(0x3b3442), mat::METAL);
            }
        }
        k.cube(0., 0.12, -8.0, 14., 0.30, 6.0, DARK_STONE, mat::STONE);
        let p = k.at(0., 9.2, -10.);
        k.labels.push((p, "King’s Castle", "Closed until the audience hall is ported"));
    });
}
fn grounds(k: &mut Kit, spots: &mut Spots) {
    let [x, z, a, b] = YARD;
    k.frame(x, z, 0., CITY.h, |k| {
        for (x1, z1, x2, z2) in [(-a, b, a, b), (-a, -b, -4., -b), (4., -b, a, -b), (-a, -b, -a, b), (a, -b, a, b)] {
            k.fence(x1, z1, x2, z2);
        }
        for (x, z) in [(-10., 6.), (-5., 8.), (0., 9.), (5., 8.), (10., 6.)] {
            let p = k.at(x, 0., z);
            spots.dummies.push(p);
        }
        k.barrel(-15., -12.);
        k.crate_(-14., -10., 1.0, 0.0);
        for x in [-14.0, 13.0] {
            k.cube(x, 1.0, 11.5, 2.4, 2.0, 0.3, hex(0x5e4033), mat::WOOD);
            for i in -2..3 {
                k.cube(x + i as f32 * 0.4, 1.5, 11.3, 0.1, 1.5, 0.05, hex(0xcfd6da), mat::METAL);
            }
        }
        let p = k.at(0., 3.4, -b);
        k.labels.push((p, "Training Yard", "Practice makes perfect"));
    });
    k.frame(ARENA[0], ARENA[1], 0., CITY.h, |k| {
        let r = ARENA[2];
        for i in 0..28 {
            let t = (i as f32 + 0.5) / 28.0 * TAU;
            if i == 13 || i == 14 {
                continue;
            }
            let (s, c) = t.sin_cos();
            k.tilt(v3(s * r, 0.8, c * r), v3(3.5, 1.6, 0.7), v3(0., t, 0.), STONE, mat::STONE);
            k.tilt(v3(s * r, 1.66, c * r), v3(3.6, 0.2, 0.95), v3(0., t, 0.), DARK_STONE, mat::STONE);
            k.post(s * r, c * r, 1.2, 1.6);
            if i % 4 == 1 {
                k.cube(s * (r + 0.9), 2.4, c * (r + 0.9), 0.14, 4.8, 0.14, WOOD, mat::WOOD);
                k.tilt(v3(s * (r + 0.86), 3.7, c * (r + 0.86)), v3(0.9, 1.8, 0.05), v3(0., t, 0.), if i % 8 == 1 { RED } else { BLUE }, mat::CLOTH);
            }
        }
        let p = k.at(0., 4.4, -r);
        k.labels.push((p, "The Arena", ""));
    });
    // the stable and the watch house
    let [x, z, a, b] = STABLE;
    k.frame(x, z, PI, CITY.h, |k| {
        k.cube(0., 2.0, -7.0, a * 2.0, 4.0, 0.4, CREAM, mat::PLAIN);
        k.solid(0., -7.0, a, 0.3, 4.0);
        for s in [-1.0, 1.0] {
            k.cube(s * a, 2.0, -3.5, 0.4, 4.0, 7.0, CREAM, mat::PLAIN);
            k.solid(s * a, -3.5, 0.3, 3.5, 4.0);
        }
        for i in -2..=2 {
            k.cube(i as f32 * a * 0.5, 2.0, 0., 0.3, 4.0, 0.3, WOOD, mat::WOOD);
            k.cube(i as f32 * a * 0.4, 0.35, -5.4, 2.6, 0.7, 1.4, hex(0xd9b95e), mat::PLAIN);
        }
        let m = Mat4::at(v3(0., 0., -3.5));
        k.b().push(m);
        k.roof(a * 2.0, 7.4, 4.0, 2.6, 0.8, hex(0xb06844), CREAM);
        k.b().pop();
        let _ = b;
    });
    let [x, z, a, b] = GAOL;
    k.frame(x, z, 0., CITY.h, |k| {
        k.cube(0., 2.6, 0., a * 2.0, 5.2, b * 2.0, STONE.lit(0.85), mat::STONE);
        k.cube(0., 5.4, 0., a * 2.0 + 0.9, 0.5, b * 2.0 + 0.9, DARK_STONE, mat::STONE);
        for i in -3..=3 {
            k.cube(i as f32 * 2.1, 6.1, b + 0.2, 1.1, 1.0, 0.5, STONE.lit(0.9), mat::STONE);
        }
        k.cube(0., 1.5, b + 0.1, 2.0, 3.0, 0.3, hex(0x4c4652), mat::METAL);
        k.banner(-3.4, 4.6, b + 0.12, BLUE, 2.6);
        k.banner(3.4, 4.6, b + 0.12, BLUE, 2.6);
        k.solid(0., 0., a, b, 5.4);
        let p = k.at(0., 4.3, b + 0.4);
        k.labels.push((p, "Watch House", ""));
    });
    // the cathedral
    let [x, z, a, b] = CHAPEL;
    k.frame(x, z, 0., CITY.h, |k| {
        let w = hex(0xece4d4);
        k.cube(0., 5., 0., a * 2.0 - 2.0, 10., b * 2.0, w, mat::STONE);
        k.solid(0., 0., a, b, 10.);
        k.b().push(Mat4::trs(Vec3::ZERO, Quat::axis(Vec3::Y, PI / 2.0), Vec3::ONE));
        k.roof(b * 2.0, a * 2.0 - 2.0, 10., 7.5, 0.7, hex(0x4a5f86), w);
        k.b().pop();
        for s in [-1.0, 1.0] {
            for i in -2..=2 {
                k.cube(s * (a - 0.6), 3.6, i as f32 * 5.6, 1.3, 7.2, 1.1, DARK_STONE, mat::STONE);
                if i < 2 {
                    k.window(s * (a - 1.0), 5.2, i as f32 * 5.6 + 2.8, s, 1.5, 4.6, DARK_STONE);
                }
            }
            tower(k, s * (a - 0.6), b, 4.6, 16., hex(0x4a5f86));
        }
        k.b().next().push(Mat4::trs(v3(0., 9.2, b + 0.05), Quat::axis(v3(1., 0., 0.), PI / 2.0), Vec3::ONE)).lathe(Vec3::ZERO, &[(0.0, 0.0), (2.0, 0.0), (2.1, 0.22), (1.75, 0.26), (0.0, 0.26)], 20, hex(0xf6d489), mat::WINDOW).pop();
        k.cube(0., 2.3, b + 0.1, 3.4, 4.6, 0.4, DARK_STONE, mat::STONE);
        for s in [-1.0, 1.0] {
            k.cube(s * 0.72, 2.0, b + 0.32, 1.36, 4.0, 0.16, hex(0x7a4a34), mat::WOOD);
        }
    });
}
fn district(k: &mut Kit, r: &mut Rng) {
    let mut taken: Vec<[f32; 4]> = HALLS.iter().map(|h| [h.x, h.z, h.half().0 + 2.0, h.half().1 + 2.0]).collect();
    for [x, z, a, b] in [YARD, STABLE, GAOL, CHAPEL, PARK] {
        taken.push([x, z, a + 2.5, b + 2.5]);
    }
    taken.push([ARENA[0], ARENA[1], ARENA[2] + 5.0, ARENA[2] + 5.0]);
    taken.push([MARKET[0], MARKET[1], MARKET[2] + 3.0, MARKET[2] + 3.0]);
    let free = |t: &[[f32; 4]], x: f32, z: f32, a: f32, b: f32| {
        !t.iter().any(|q| (x - q[0]).abs() < a + q[2] && (z - q[1]).abs() < b + q[3])
            && x.abs() + a < 145.0
            && z + b < 153.0
            && z - b > -146.0
            && [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.), (0., 1.), (0., -1.), (1., 0.), (-1., 0.)].iter().all(|(u, v)| street(x + u * a, z + v * b) > 0.5)
    };
    for &[x1, z1, x2, z2, hw] in &STREETS {
        let tall = x1 == x2;
        let l = if tall { (z2 - z1).abs() } else { (x2 - x1).abs() };
        for side in [-1.0f32, 1.0] {
            let mut t = 4.0;
            while t < l - 4.0 {
                let (w, d) = (6.4 + r.f() * 2.6, 6.4 + r.f() * 1.8);
                let off = side * (hw + 1.8 + d * 0.5);
                let (x, z, turn) = if tall { (x1 + off, z1.min(z2) + t, if side > 0.0 { 3 } else { 1 }) } else { (x1.min(x2) + t, z1 + off, if side > 0.0 { 2 } else { 0 }) };
                let (a, b) = if turn % 2 == 1 { (d * 0.5 + 0.5, w * 0.5 + 0.5) } else { (w * 0.5 + 0.5, d * 0.5 + 0.5) };
                if free(&taken, x, z, a, b) {
                    taken.push([x, z, a, b]);
                    let (roof, wall, h) = (hex(*r.pick(&ROOFS)), hex(*r.pick(&WALLS)), 5.2 + r.f() * 2.4);
                    let mut q = Rng::new(r.u32());
                    k.frame(x, z, turn as f32 * PI / 2.0, CITY.h, |k| house(k, w, d, h, roof, wall, &mut q));
                    t += w;
                }
                t += 1.5;
            }
        }
    }
    let clear = |t: &[[f32; 4]], x: f32, z: f32, m: f32| !t.iter().any(|q| (x - q[0]).abs() < q[2] + m && (z - q[1]).abs() < q[3] + m);
    for &[x1, z1, x2, z2, hw] in &STREETS {
        let tall = x1 == x2;
        let l = if tall { (z2 - z1).abs() } else { (x2 - x1).abs() };
        let mut t = 6.0;
        while t < l {
            for s in [-1.0, 1.0] {
                let (x, z) = if tall { (x1 + s * (hw + 0.5), z1.min(z2) + t) } else { (x1.min(x2) + t, z1 + s * (hw + 0.5)) };
                if x.abs() < 146.0 && z < 154.0 && z > -146.0 && street(x, z) > 0.2 && clear(&taken, x, z, 0.3) {
                    k.frame(x, z, 0., CITY.h, |k| k.lamp(0., 0.));
                }
            }
            t += 17.0;
        }
    }
    let mut trees: Vec<[f32; 2]> = Vec::new();
    for _ in 0..3000 {
        if trees.len() > 170 {
            break;
        }
        let (x, z) = (r.range(-145., 145.), r.range(-145., 152.));
        if street(x, z) > 2.0 && clear(&taken, x, z, 1.4) && !trees.iter().any(|t| (t[0] - x).hypot(t[1] - z) < 5.0) {
            trees.push([x, z]);
        }
    }
    for i in 0..60 {
        let (x, z) = (r.range(-140., 140.), r.range(-140., 148.));
        if street(x, z) > 0.8 && clear(&taken, x, z, 0.8) && !trees.iter().any(|t| (t[0] - x).hypot(t[1] - z) < 2.0) {
            k.frame(x, z, r.f() * TAU, CITY.h, |k| if i % 2 == 0 { k.barrel(0., 0.) } else { k.crate_(0., 0., 0.9, 0.0) });
        }
    }
    k.trees = trees;
}
/// A village: a few houses around a well, a lamp by the road.
fn village(k: &mut Kit, x: f64, z: f64, i: usize) {
    let mut r = Rng::new(900 + i as u32 * 77);
    let h = soil64(x, z) as f32;
    let (x, z) = (x as f32, z as f32);
    let mut n = 0;
    for j in 0..26 {
        let a = j as f32 * 2.4 + r.f();
        let d = 13.0 + r.f() * 7.0;
        let (px, pz) = (x + a.sin() * d, z + a.cos() * d);
        let clear = (0..8).all(|q| {
            let b = q as f32 / 8.0 * TAU;
            road((px + b.sin() * 5.6) as f64, (pz + b.cos() * 5.6) as f64) > 2.6
        });
        if n < 6 && clear && !k.solids.blocked(px, pz, 6.0) {
            n += 1;
            // turned towards the middle, in quarter turns so that walls and shadows agree
            let yaw = ((x - px).atan2(z - pz) / (PI / 2.0)).round() * PI / 2.0;
            let (roof, wall) = (hex(*r.pick(&ROOFS)), hex(*r.pick(&WALLS)));
            let mut q = Rng::new(r.u32());
            k.frame(px, pz, yaw, h, |k| house(k, 6.8, 6.6, 4.9 + (n % 2) as f32 * 1.6, roof, wall, &mut q));
        }
    }
    k.frame(x + 4.5, z + 4.5, 0., h, |k| {
        k.b().next().lathe(Vec3::ZERO, &[(0.0, 0.0), (1.15, 0.0), (1.15, 0.95), (0.85, 0.95), (0.85, 0.2), (0.0, 0.2)], 14, STONE, mat::STONE);
        for s in [-1.0, 1.0] {
            k.cube(s, 1.4, 0., 0.16, 2.4, 0.16, WOOD, mat::WOOD);
        }
        k.b().next().lathe(v3(0., 2.6, 0.), &[(0.0, 0.0), (1.7, 0.0), (0.0, 1.0)], 4, hex(0xa14a40), mat::ROOF);
        k.post(0., 0., 1.15, 1.0);
        k.lamp(3.0, -1.0);
    });
}
/// The towns of the other realms: a round wall with three gates, streets of houses and a square.
fn seat(k: &mut Kit, s: &Seat, i: usize) {
    let mut r = Rng::new(4000 + i as u32 * 131);
    let h = soil64(s.x, s.z) as f32;
    let (x, z, rad) = (s.x as f32, s.z as f32, s.r as f32);
    let (stone, roofs): (Rgb, [u32; 3]) = match s.realm {
        Realm::Elf => (hex(0xe4e8e6), [0x1f7f74, 0x4a9a8a, 0x8fd0bd]),
        Realm::Beast => (hex(0xc79a6a), [0xb9641f, 0xa84a28, 0xd89a4a]),
        Realm::Human => (hex(0xb9c0ca), [0x3a62a8, 0x5a7ab8, 0x46607f]),
        Realm::Empire => (STONE, [0xa14a40, 0xb06844, 0x7f567c]),
    };
    let n = (rad * TAU / 6.0) as usize;
    for j in 0..n {
        let a = (j as f32 + 0.5) / n as f32 * TAU;
        let gate = [0.0, PI / 2.0, -PI / 2.0].iter().any(|g| turn(a, *g).abs() * rad < 6.5);
        if gate {
            continue;
        }
        k.frame(x + a.sin() * rad, z + a.cos() * rad, a, h, |k| {
            k.cube(0., 2.6, 0., rad * TAU / n as f32 + 0.3, 5.8, 1.6, stone, mat::STONE);
            k.cube(-1.4, 5.9, 0.4, 1.3, 1.0, 0.5, stone.lit(1.05), mat::STONE);
            k.cube(1.4, 5.9, 0.4, 1.3, 1.0, 0.5, stone.lit(1.05), mat::STONE);
            for d in [-2.0, 0.0, 2.0] {
                k.post(d, 0., 1.25, 6.0);
            }
        });
    }
    for g in [0.0f32, PI / 2.0, -PI / 2.0] {
        k.frame(x + g.sin() * rad, z + g.cos() * rad, g, h, |k| {
            for q in [-1.0, 1.0] {
                tower(k, q * 7.2, 0., 4.8, 9., hex(roofs[0]));
                k.lamp(q * 4.6, 3.0);
            }
            k.cube(0., 7.4, 0., 11., 1.6, 1.8, stone, mat::STONE);
        });
    }
    k.frame(x, z, 0., h, |k| {
        k.b().next().lathe(Vec3::ZERO, &[(0.0, 0.0), (2.6, 0.0), (2.5, 0.7), (2.1, 0.7), (2.1, 0.25), (0.0, 0.25)], 20, stone, mat::STONE);
        tower(k, 0., 0., 1.6, 5.0, hex(roofs[1]));
        k.post(0., 0., 2.6, 1.0);
        let p = k.at(0., 6.5, 0.);
        k.labels.push((p, s.name, ""));
    });
    for ring in [0.42f32, 0.80] {
        let c = (rad * ring * TAU / 11.5) as usize;
        for j in 0..c {
            let a = j as f32 / c as f32 * TAU + 0.18;
            let (px, pz) = (x + a.sin() * rad * ring, z + a.cos() * rad * ring);
            let (dx, dz) = ((px - x).abs(), (pz - z).abs());
            if dx.min(dz) < 9.0 && !(dz < 9.0 && dx < 9.0 && ring < 0.5 && s.core < 1.0) {
                continue;
            }
            let yaw = ((x - px).atan2(z - pz) / (PI / 2.0)).round() * PI / 2.0;
            let (roof, wall) = (hex(roofs[j % 3]), stone.mix(hex(*r.pick(&WALLS)), 0.6));
            let (w, hh) = (6.6 + r.f() * 1.6, 5.0 + r.f() * 2.4);
            let mut q = Rng::new(r.u32());
            k.frame(px, pz, yaw, h, |k| house(k, w, 6.6, hh, roof, wall, &mut q));
            if j % 3 == 0 {
                k.frame(px + (x - px) * 0.18, pz + (z - pz) * 0.18, 0., h, |k| k.lamp(0., 0.));
            }
        }
    }
}
/// A camp: tents around a fire, stakes and banners.
fn camp(k: &mut Kit, c: &Camp, i: usize, spots: &mut Spots) {
    let mut r = Rng::new(7000 + i as u32 * 53);
    let h = soil64(c.x, c.z) as f32;
    let col = match c.kind {
        "orc" => hex(0x7a3f34),
        "goblin" => hex(0x5e7a3f),
        _ => hex(0xa53038),
    };
    let rad = c.r as f32;
    k.frame(c.x as f32, c.z as f32, 0., h, |k| {
        let b = k.b().next();
        b.lathe(Vec3::ZERO, &[(0.0, 0.05), (0.9, 0.0), (1.05, 0.22), (0.8, 0.26), (0.0, 0.12)], 12, hex(0x77707a), mat::STONE);
        b.next().lathe(v3(0., 0.15, 0.), &[(0.0, 0.0), (0.45, 0.1), (0.38, 0.5), (0.14, 1.0), (0.0, 1.4)], 8, hex(0xff9a3c), mat::GLOW);
        let p = k.at(0., 1.1, 0.);
        k.lamps.push(p);
        spots.fire.push(p);
        for j in 0..(rad / 3.2) as usize {
            let a = j as f32 * 2.399 + 0.7;
            let d = rad * r.range(0.50, 0.80);
            let (x, z) = (a.sin() * d, a.cos() * d);
            let s = r.range(1.9, 2.7);
            let b = k.b().next();
            b.lathe(v3(x, 0., z), &[(s, 0.0), (s * 0.90, s * 0.35), (0.14, s * 1.5), (0.0, s * 1.52)], 9, col.lit(r.range(0.85, 1.12)), mat::CLOTH);
            for q in 0..3 {
                let g = q as f32 * 2.1;
                b.next().bar(v3(x, s * 1.35, z), v3(x + g.sin() * 0.35, s * 1.85, z + g.cos() * 0.35), 0.05, 0.03, 5, WOOD, mat::WOOD);
            }
            b.next().block(v3(x - a.sin() * s * 0.80, 0.75, z - a.cos() * s * 0.80), v3(0.95, 1.5, 0.5), v3(0., a, 0.), hex(0x2a2028), mat::PLAIN);
            k.post(x, z, s * 0.9, s * 1.4);
        }
        for j in 0..(rad * 2.2) as usize {
            let a = j as f32 / (rad * 2.2) * TAU;
            if (a * 2.0).sin().abs() < 0.22 {
                continue;
            }
            let (x, z) = (a.sin() * (rad - 0.5), a.cos() * (rad - 0.5));
            let l = r.range(1.9, 2.7);
            k.b().next().bar(v3(x, -0.3, z), v3(x * 1.05, l, z * 1.05), 0.17, 0.03, 6, hex(0x7a5a44).lit(r.range(0.9, 1.1)), mat::WOOD);
            k.post(x, z, 0.3, 2.0);
        }
    });
}
pub fn build() -> (Kit, Spots) {
    let mut k = Kit::default();
    let mut spots = Spots::default();
    let mut r = Rng::new(17);
    let c = &CITY;
    for (x1, x2) in [(c.x0, -6.4), (6.4, c.x1)] {
        wall(&mut k, x1, c.z1, x2, c.z1);
    }
    for x in [c.x0, c.x1] {
        wall(&mut k, x, 16.4, x, c.z1);
        wall(&mut k, x, c.z0, x, 3.6);
    }
    wall(&mut k, c.x0, c.z0, -64., c.z0);
    wall(&mut k, 64., c.z0, c.x1, c.z0);
    for (i, (x, z)) in [(c.x0, c.z1), (c.x1, c.z1), (c.x0, c.z0), (c.x1, c.z0), (-52., c.z1), (52., c.z1), (-102., c.z1), (102., c.z1), (-107., c.z0), (107., c.z0), (c.x0, 60.), (c.x1, 60.), (c.x0, 110.), (c.x1, 110.), (c.x0, -46.), (c.x1, -46.), (c.x0, -100.), (c.x1, -100.)].into_iter().enumerate() {
        k.frame(x, z, 0., c.h, |k| tower(k, 0., 0., 6.4, 11., if i % 3 == 0 { RED } else { BLUE }));
    }
    gate(&mut k, 0., c.z1, 0.);
    gate(&mut k, c.x0, 10., -PI / 2.0);
    gate(&mut k, c.x1, 10., PI / 2.0);
    plaza(&mut k);
    for h in &HALLS {
        hall(&mut k, h, &mut r, &mut spots);
    }
    grounds(&mut k, &mut spots);
    castle(&mut k);
    k.frame(MARKET[0], MARKET[1], 0., c.h, |k| {
        k.b().next().lathe(Vec3::ZERO, &[(0.0, 0.0), (2.4, 0.0), (2.4, 0.65), (2.0, 0.65), (2.0, 0.3), (0.5, 0.3), (0.35, 1.8), (0.9, 2.1), (0.0, 2.1)], 20, STONE, mat::STONE);
        k.post(0., 0., 2.4, 1.0);
    });
    for (i, col) in [RED, BLUE, hex(0x4d7a5a), hex(0xc08a3a), hex(0x7a5276)].into_iter().enumerate() {
        let a = i as f32 / 5.0 * TAU;
        stall(&mut k, MARKET[0] + a.sin() * 7.6, MARKET[1] + a.cos() * 7.6, a + PI, col, &mut r);
    }
    district(&mut k, &mut r);
    for (i, s) in STOPS.iter().enumerate() {
        village(&mut k, s.x, s.z, i);
    }
    for (i, s) in SEATS.iter().enumerate() {
        seat(&mut k, s, i);
    }
    for (i, c) in CAMPS.iter().enumerate() {
        camp(&mut k, c, i, &mut spots);
    }
    (k, spots)
}
