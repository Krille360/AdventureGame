//! What the stairs to the dungeons look like. `lore::wells` says where every step is; here they are laid in stone, with
//! walls, a ceiling and torches around them, and with a frame for each kind of door they end in.
use super::*;
use lore::wells::*;

/// Colours of a dungeon, the same as on its floors.
struct Theme {
    wall: [Rgb; 3],
    floor: [Rgb; 3],
    trim: Rgb,
    top: Rgb,
}
const THEMES: [Theme; 3] = [
    Theme { wall: [hex(0x6b5648), hex(0x5e4a3e), hex(0x76604f)], floor: [hex(0x7a6450), hex(0x6d5946), hex(0x846d58)], trim: hex(0x4a3a30), top: hex(0x3a2e28) },
    Theme { wall: [hex(0x6d7486), hex(0x5f6678), hex(0x7a8294)], floor: [hex(0x5d6374), hex(0x525868), hex(0x676e80)], trim: hex(0x3d4354), top: hex(0x2a2f3d) },
    Theme { wall: [hex(0x4a3f55), hex(0x3f3549), hex(0x564a62)], floor: [hex(0x4d4357), hex(0x433a4d), hex(0x584d63)], trim: hex(0xc0532f), top: hex(0x1f1926) },
];
const DARK: Rgb = hex(0x0c0910);
fn light(d: usize) -> Rgb {
    hex(lore::tables::DUNGEONS[d].light)
}
/// The torches: where on the wall, and which way out from it.
const TORCHES: [(Vec3, Vec3); 5] = [
    (v3(HALF, 0., 2.3), v3(-1., 0., 0.)),
    (v3(0., 0., BACK), v3(0., 0., -1.)),
    (v3(MID[0], 0., NEAR), v3(0., 0., 1.)),
    (v3(OUT[0], 0., NEAR), v3(0., 0., 1.)),
    (v3(LAND, 0., OUT[2] - 2.3), v3(1., 0., 0.)),
];
/// Where their light comes from.
pub fn lamps() -> [Vec3; 5] {
    TORCHES.map(|(p, n)| {
        let q = p + n * 0.6;
        v3(q.x, floor(q.x, q.z) + 2.5, q.z)
    })
}
/// The same number for the same stone, every time.
fn roll(a: i32, b: i32, c: i32) -> f32 {
    let n = (a.wrapping_mul(374761393) ^ b.wrapping_mul(668265263) ^ c.wrapping_mul(2147001325)) as u32;
    let n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) & 0xffff) as f32 / 65536.0
}
const COURSE: f32 = 0.56;
/// A wall of dressed stones from one point on the floor to another, seen from the side the normal points to. How high
/// it starts and ends is asked for along the way.
fn masonry(b: &mut Builder, t: &Theme, from: Vec3, to: Vec3, n: Vec3, low: impl Fn(Vec3) -> f32, high: impl Fn(Vec3) -> f32, own: i32) {
    let (len, dir) = ((to - from).len(), (to - from).norm());
    let at = |u: f32| from + dir * u.clamp(0.02, len - 0.02) + n * 0.2;
    let (mut y0, mut y1) = (f32::MAX, f32::MIN);
    for i in 0..=24 {
        let p = at(len * i as f32 / 24.0);
        (y0, y1) = (y0.min(low(p)), y1.max(high(p)));
    }
    // mortar, a little behind the stones
    let back = n * -0.05;
    let (p, q) = (from + back, to + back);
    let mut quad = [v3(p.x, y0 - 0.6, p.z), v3(q.x, y0 - 0.6, q.z), v3(q.x, y1 + 0.6, q.z), v3(p.x, y1 + 0.6, p.z)];
    if (quad[1] - quad[0]).cross(quad[3] - quad[0]).dot(n) < 0.0 {
        quad.swap(0, 1);
        quad.swap(2, 3);
    }
    b.next().quad(quad, t.wall[1].lit(0.5), mat::STONE);
    let (r0, r1) = (((y0 - 0.1) / COURSE).floor() as i32, ((y1 + 0.1) / COURSE).ceil() as i32);
    for r in r0..r1 {
        let mut u = -roll(own, r, 0) * 0.9;
        let mut k = 0;
        while u < len {
            let long = 0.72 + 0.62 * roll(own, r, k * 2 + 1);
            let (a, z) = (u.max(0.0), (u + long).min(len));
            let y = (r as f32 * COURSE, (r + 1) as f32 * COURSE);
            let shown = (0..=4).map(|i| at(a + (z - a) * i as f32 / 4.0)).any(|p| y.1 > low(p) - 0.05 && y.0 < high(p) + 0.05);
            if z - a > 0.05 && shown {
                let proud = 0.012 + 0.045 * roll(own, r, k * 2 + 2);
                let c = from + dir * ((a + z) * 0.5) + n * (proud - 0.2) + Vec3::Y * ((y.0 + y.1) * 0.5);
                let (w, h) = (z - a - 0.022, COURSE - 0.022);
                let s = if n.x.abs() > 0.5 { v3(0.4, h, w) } else { v3(w, h, 0.4) };
                let c3 = t.wall[(roll(own, r, k * 2 + 77) * 3.0) as usize % 3];
                b.next().hewn(c, Quat::ID, s, c3, mat::STONE, roll(own, r, k + 991));
            }
            u += long;
            k += 1;
        }
    }
}
/// Eight sides that shine.
fn gem(b: &mut Builder, p: Vec3, s: Vec3, c: Rgb) {
    b.next();
    for i in 0..4 {
        let (a, z) = (i as f32 * PI / 2.0, (i + 1) as f32 * PI / 2.0);
        let (u, v) = (p + v3(a.sin() * s.x, 0., a.cos() * s.z), p + v3(z.sin() * s.x, 0., z.cos() * s.z));
        b.tri([u, v, p + v3(0., s.y, 0.)], c, mat::GLOW);
        b.tri([v, u, p - v3(0., s.y, 0.)], c, mat::GLOW);
    }
}
fn torch(b: &mut Builder, p: Vec3, n: Vec3, c: Rgb) {
    let q = p + n * 0.24;
    b.next().bar(p - n * 0.05 - Vec3::Y * 0.52, q - Vec3::Y * 0.10, 0.045, 0.055, 7, hex(0x3a2d33), mat::METAL);
    b.next().bar(q - Vec3::Y * 0.16, q + Vec3::Y * 0.10, 0.07, 0.17, 10, hex(0x4a3a40), mat::METAL);
    gem(b, q + Vec3::Y * 0.34, v3(0.14, 0.32, 0.14), c);
    gem(b, q + Vec3::Y * 0.27, v3(0.08, 0.18, 0.08), hex(0xfff2c8));
}
/// The whole stairwell, from the middle of its upper door. Everything is seen from inside.
pub fn whole(d: usize) -> Builder {
    let t = &THEMES[d % THEMES.len()];
    let mut b = Builder::new();
    let high = |p: Vec3| floor(p.x, p.z) + HIGH;
    let low = |p: Vec3| floor(p.x, p.z);
    let g = |x: f32, z: f32| v3(x, 0., z);
    for (i, (p, q, n)) in [
        (g(-HALF, 0.), g(-HALF, BACK), g(1., 0.)),
        (g(HALF, 0.), g(HALF, NEAR), g(-1., 0.)),
        (g(-HALF, BACK), g(LAND, BACK), g(0., -1.)),
        (g(HALF, NEAR), g(EDGE, NEAR), g(0., 1.)),
        (g(EDGE, NEAR), g(EDGE, OUT[2]), g(-1., 0.)),
        (g(LAND, BACK), g(LAND, OUT[2]), g(1., 0.)),
    ].into_iter().enumerate() {
        masonry(&mut b, t, p, q, n, low, high, 31 + i as i32 * 7);
    }
    // the steps: two stones in each, worn a little differently
    let mut tread = |k: i32, across: Vec3, c: Vec3, deep: f32, y: f32| {
        let wide = 2.0 * HALF + 0.16;
        let cut = wide * (0.32 + 0.36 * roll(k, 5, 1));
        for (i, (a, w)) in [(-wide * 0.5, cut), (cut - wide * 0.5, wide - cut)].into_iter().enumerate() {
            let own = roll(k, i as i32, 9);
            let sunk = 0.012 * roll(k, i as i32, 3);
            let s = if across.x > 0.5 { v3(w - 0.012, 0.62, deep) } else { v3(deep, 0.62, w - 0.012) };
            let p = c + across * (a + w * 0.5) + Vec3::Y * (y - 0.31 - sunk);
            b.next().hewn(p, Quat::ID, s, t.floor[(own * 3.0) as usize % 3].lit(1.10), mat::STONE, own);
        }
    };
    let (x, z) = (v3(1., 0., 0.), v3(0., 0., 1.));
    let lip = 0.035;
    tread(0, x, g(0., SILL * 0.5 + 0.02), SILL + 0.04, 0.0);
    for k in 1..STEPS[0] as i32 {
        tread(k, x, g(0., SILL + (k as f32 - 0.5) * RUN + lip * 0.5), RUN + lip, -k as f32 * RISE);
    }
    let deep = STEPS[0] as f32 * RISE;
    for k in 1..STEPS[1] as i32 {
        tread(100 + k, z, g(HALF + (k as f32 - 0.5) * RUN + lip * 0.5, NEAR + TURN * 0.5), RUN + lip, -deep - k as f32 * RISE);
    }
    let deep2 = deep + STEPS[1] as f32 * RISE;
    for k in 1..STEPS[2] as i32 {
        tread(200 + k, x, g(OUT[0], BACK + (k as f32 - 0.5) * RUN + lip * 0.5), RUN + lip, -deep2 - k as f32 * RISE);
    }
    tread(300, x, g(OUT[0], OUT[2] - SILL * 0.5 + 0.02), SILL + 0.04, OUT[1]);
    // flags on the landings
    for (j, (x0, y)) in [(-HALF, -deep), (LAND, -deep2)].into_iter().enumerate() {
        let (nx, nz) = (3, 3);
        let (w, l) = (2.0 * HALF / nx as f32, (TURN + 0.1) / nz as f32);
        for i in 0..nx * nz {
            let own = roll(i, j as i32, 41);
            let c = v3(x0 + ((i % nx) as f32 + 0.5) * w, y - 0.1 - 0.01 * roll(i, j as i32, 6), NEAR - 0.05 + ((i / nx) as f32 + 0.5) * l);
            b.next().hewn(c, Quat::ID, v3(w - 0.014, 0.2, l - 0.014), t.floor[(own * 3.0) as usize % 3], mat::STONE, own);
        }
    }
    // the ceiling: long stones from wall to wall, each a little lower than the last
    let slab = |b: &mut Builder, k: i32, c: Vec3, s: Vec3| {
        let own = roll(k, 17, 23);
        b.next().hewn(c + Vec3::Y * (HIGH + 0.2), Quat::ID, v3(s.x, 0.4, s.z), t.top.mix(t.wall[(own * 3.0) as usize % 3], 0.45), mat::STONE, own);
    };
    let (n0, n1) = (9, 7);
    for k in 0..n0 {
        let l = NEAR / n0 as f32;
        let m = (k as f32 + 0.5) * l;
        slab(&mut b, k, v3(0., floor(0., m), m), v3(2.0 * HALF + 0.3, 0., l + 0.01));
        slab(&mut b, 60 + k, v3(OUT[0], floor(OUT[0], BACK + m), BACK + m), v3(2.0 * HALF + 0.3, 0., l + 0.01));
    }
    for k in 0..n1 {
        let l = (LAND - HALF) / n1 as f32;
        let m = HALF + (k as f32 + 0.5) * l;
        slab(&mut b, 30 + k, v3(m, floor(m, MID[2]), MID[2]), v3(l + 0.01, 0., TURN + 0.3));
    }
    for k in 0..4 {
        let l = TURN / 4.0;
        let m = NEAR + (k as f32 + 0.5) * l;
        slab(&mut b, 80 + k, v3(0., -deep, m), v3(2.0 * HALF + 0.3, 0., l + 0.01));
        slab(&mut b, 90 + k, v3(OUT[0], -deep2, m), v3(2.0 * HALF + 0.3, 0., l + 0.01));
    }
    for (p, n) in TORCHES {
        let q = p + n * 0.3;
        torch(&mut b, v3(p.x, floor(q.x, q.z) + 2.1, p.z), n, light(d));
    }
    b
}

/// What a door is set in.
#[derive(Clone, Copy, PartialEq)]
pub enum Sort {
    /// Out in the land, under the old arch.
    Gate,
    /// Behind a guardian.
    Hall,
    /// In the wall of the room where a floor begins.
    Start,
}
/// How wide and high the opening is.
pub const DOOR: (f32, f32) = (1.44, 3.35);
/// Everything around a door, seen from the outside: `z` goes in through it, and its middle is on the floor.
pub fn frame(d: usize, sort: Sort) -> Builder {
    let t = &THEMES[d % THEMES.len()];
    let mut b = Builder::new();
    let (half, high) = DOOR;
    // from afar one only sees that it is dark in there. Nearer, the stairs are drawn in place of it
    b.next().quad([v3(half + 0.05, -0.02, 0.04), v3(-half - 0.05, -0.02, 0.04), v3(-half - 0.05, high + 0.05, 0.04), v3(half + 0.05, high + 0.05, 0.04)], DARK, mat::PLAIN);
    let stone = |b: &mut Builder, k: i32, c: Vec3, s: Vec3, tint: Rgb| {
        b.next().hewn(c, Quat::ID, s, tint, mat::STONE, roll(k, 3, d as i32 + 50));
    };
    let pale = [hex(0xb9ac9a), hex(0xd3c8b8)];
    // the stones on both sides, and the one across
    let (z0, z1, wide, tints) = match sort {
        Sort::Gate => (-0.42, 0.03, 1.82, pale),
        Sort::Hall => (-0.16, 0.03, 1.80, [t.trim.lit(1.12), t.trim]),
        Sort::Start => (-0.24, 0.40, 1.98, [t.trim.lit(1.12), t.trim]),
    };
    let rows = 6;
    for side in [-1.0f32, 1.0] {
        for r in 0..rows {
            let h = high / rows as f32;
            let out = if sort == Sort::Start && r % 2 == 0 { 0.10 } else { 0.0 };
            stone(&mut b, r + side as i32 * 20, v3(side * (half + wide + out) * 0.5, (r as f32 + 0.5) * h, (z0 + z1) * 0.5), v3(wide + out - half, h - 0.016, z1 - z0), tints[(r % 2) as usize]);
        }
    }
    let over = match sort { Sort::Gate => 0.52, Sort::Hall => 0.60, Sort::Start => 0.62 };
    let reach = if sort == Sort::Start { wide + 0.22 } else { wide };
    for (k, (x0, x1)) in [(-reach, -0.34), (-0.34, 0.34), (0.34, reach)].into_iter().enumerate() {
        let key = if k == 1 && sort != Sort::Hall { 0.07 } else { 0.0 };
        stone(&mut b, 90 + k as i32, v3((x0 + x1) * 0.5, high + over * 0.5, (z0 + z1 - key) * 0.5), v3(x1 - x0 - 0.014, over, z1 - z0 + key), tints[k % 2]);
    }
    match sort {
        Sort::Gate => {
            let arch=frontier::model(include_bytes!("../../assets/vault_gate.mesh"),None);
            b.append(&arch.verts,&arch.idx);
            // the round field under the arch
            for r in 0..4 {
                let y = high + 0.52 + (r as f32 + 0.5) * 0.47;
                let w = [1.82f32, 1.80, 1.66, 1.30][r];
                let n = 3 + r % 2;
                for i in 0..n {
                    let l = 2.0 * w / n as f32;
                    stone(&mut b, 200 + (r * 9 + i) as i32, v3(-w + (i as f32 + 0.5) * l, y, -0.06), v3(l - 0.014, 0.456, 0.20), t.wall[(r + i) % 3].mix(pale[0], 0.35));
                }
            }
            gem(&mut b, v3(0., high + 0.27, z0 - 0.09), v3(0.13, 0.17, 0.07), light(d));
            // worn flags up to the threshold
            for i in 0..6 {
                let (u, w) = ((i % 2) as f32 * 1.78 - 0.89, 0.62);
                stone(&mut b, 300 + i, v3(u, -0.09, -0.30 - (i / 2) as f32 * w), v3(1.766, 0.22, w - 0.014), pale[((i + i / 2) % 2) as usize].lit(0.86));
            }
        }
        Sort::Hall => {
            // masonry from the frame back to the wall of the hall
            for side in [-1.0f32, 1.0] {
                masonry(&mut b, t, v3(side * 2.52, 0., 0.15), v3(side * 2.52, 0., 1.7), v3(side, 0., 0.), |_| 0.0, |_| 4.4, 400 + side as i32);
            }
            for i in 0..3 {
                stone(&mut b, 420 + i, v3((i - 1) as f32 * 1.80, 4.52, 0.80), v3(1.786, 0.34, 1.75), t.trim.lit(0.9 + 0.1 * i as f32));
            }
        }
        Sort::Start => {
            for side in [-1.0f32, 1.0] {
                gem(&mut b, v3(side * 1.74, high + 0.98, z0 + 0.22), v3(0.15, 0.30, 0.15), light(d));
                stone(&mut b, 520 + side as i32, v3(side * 1.74, high + over + 0.05, z0 + 0.22), v3(0.46, 0.10, 0.44), t.trim);
            }
        }
    }
    b
}

/// The frame around the door at one end of some stairs, where it stands.
pub fn door(d: usize, sort: Sort, e: &End) -> Still {
    let (at, turn) = e.door();
    let mut b = Builder::new();
    b.push(Mat4::trs(v3(at[0], at[1], at[2]), Quat::axis(Vec3::Y, turn as f32 * PI * 0.5), Vec3::ONE));
    let f = frame(d, sort);
    b.append(&f.verts, &f.idx);
    b.pop();
    Still::new(b, 1e9, false)
}

#[cfg(test)]
mod told {
    use super::*;
    /// Whoever stands on the stairs sees stone wherever they look, and nothing of it stands in their way.
    #[test]
    fn one_cannot_see_out_through_the_walls() {
        for d in 0..3 {
            let b = whole(d);
            let hit = |from: Vec3, dir: Vec3| {
                b.idx.chunks_exact(3).filter_map(|t| {
                    let [p, q, r] = [t[0], t[1], t[2]].map(|i| b.verts[i as usize].pos);
                    let (u, v) = (q - p, r - p);
                    let h = dir.cross(v);
                    let a = u.dot(h);
                    // only what faces whoever looks is drawn
                    if a < 1e-7 { return None; }
                    let s = from - p;
                    let x = s.dot(h) / a;
                    let k = s.cross(u);
                    let y = dir.dot(k) / a;
                    let l = v.dot(k) / a;
                    (x >= -1e-5 && y >= -1e-5 && x + y <= 1.00001 && l > 0.0).then_some(l)
                }).fold(f32::MAX, f32::min)
            };
            let line = [v3(0., 0., 0.4), v3(0., 0., 3.0), v3(0., 0., MID[2]), v3(MID[0], 0., MID[2]), v3(OUT[0], 0., MID[2]), v3(OUT[0], 0., 9.0), v3(OUT[0], 0., OUT[2] - 0.4)];
            for p in line {
                let eye = v3(p.x + 0.13, floor(p.x, p.z) + 1.6, p.z + 0.07);
                for i in 0..26 {
                    for j in -6..=6 {
                        let (yaw, up) = (i as f32 * TAU / 26.0 + 0.031, j as f32 * 0.22 + 0.017);
                        let dir = v3(yaw.sin() * up.cos(), up.sin(), yaw.cos() * up.cos());
                        // out through one of the doors there is something else to see
                        let out = |z: f32, x: f32, y: f32| {
                            let l = (z - eye.z) / dir.z;
                            let q = eye + dir * l;
                            l > 0.0 && (q.x - x).abs() < HALF + 0.05 && (-0.1..HIGH + 0.3).contains(&(q.y - y))
                        };
                        let far = hit(eye, dir);
                        assert!(far < 25.0 || out(0.0, 0.0, 0.0) || out(OUT[2], OUT[0], OUT[1]), "{d}: from {eye:?} towards {yaw} {up}");
                        assert!(far > 0.35, "{d}: something hangs at {far} from {eye:?} towards {yaw} {up}");
                    }
                }
            }
        }
    }
}
