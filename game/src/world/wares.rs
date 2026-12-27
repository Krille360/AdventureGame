//! What lies on the market stalls, and other small round things that used to be plain balls: fruit with stems and
//! dimples, vegetables, fish on ice, loaves, cheeses, rolls of cloth, pots, and the flowers under the windows.
//! Everything comes in three degrees of care: from afar, as usual, and for whoever turns the graphics up.

use ink::mesh::*;
use ink::*;

/// How finely something is made: 0 from afar, 1 as usual, 2 up close at the highest settings.
pub type Care = usize;
/// What a stall sells. The page behind the counter goes by the same names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trade {
    Fruit,
    Greens,
    Fish,
    Bread,
    Cheese,
    Cloth,
    Pots,
    Flasks,
    Arms,
    Leather,
    Flowers,
    Stew,
    /// Some of everything a kitchen needs.
    Larder,
}

fn pick(care: Care, l: [usize; 3]) -> usize {
    l[care.min(2)]
}
/// A thing turned on a lathe, coloured by how far up and around a place is.
fn turned(b: &mut Builder, prof: &[(f32, f32)], sides: usize, m: u8, colour: impl Fn(f32, f32) -> Rgb, lobes: Option<(f32, f32)>) {
    let start = b.verts.len();
    b.next().lathe(Vec3::ZERO, prof, sides, Rgb(255, 255, 255), m);
    let (lo, hi) = prof.iter().fold((1e9f32, -1e9f32), |l, p| (l.0.min(p.1), l.1.max(p.1)));
    let w = sides + 1;
    for (i, v) in b.verts[start..].iter_mut().enumerate() {
        let (ring, k) = (i / w, i % w);
        let a = k as f32 / sides as f32 * TAU;
        let mut c = colour((prof[ring].1 - lo) / (hi - lo).max(1e-5), a);
        if let Some((n, deep)) = lobes {
            // the bottom of a rib is darker
            c = c.lit(1.0 - deep * (0.5 - 0.5 * (a * n).cos()));
        }
        v.colour = [c.0, c.1, c.2, m];
    }
}
fn arc(n: usize, f: impl Fn(f32) -> (f32, f32)) -> Vec<(f32, f32)> {
    (0..=n).map(|i| f(i as f32 / n as f32 * PI)).collect()
}
fn stem(b: &mut Builder, y: f32, h: f32, r: f32, care: Care) {
    if care > 0 {
        b.next().bar(v3(0., y, 0.), v3(h * 0.22, y + h, h * 0.10), r, r * 0.75, pick(care, [3, 5, 8]), hex(0x5b4030), mat::WOOD);
    }
}
/// A leaf with a fold along the middle, bent over its own weight.
fn leaf(b: &mut Builder, at: Vec3, yaw: f32, l: f32, w: f32, c: Rgb, care: Care) {
    if care == 0 {
        return;
    }
    let n = pick(care, [1, 2, 6]);
    b.next().push(Mat4::trs(at, Quat::axis(Vec3::Y, yaw), Vec3::ONE));
    let row = |i: usize| {
        let t = i as f32 / n as f32;
        let k = (t * PI).sin().powf(0.75).max(0.04) * w;
        (v3(0., 0.30 * l * (t * 2.2).sin() - 0.10 * l * t * t, l * t), k)
    };
    for i in 0..n {
        let ((a, p), (d, q)) = (row(i), row(i + 1));
        for s in [-1.0f32, 1.0] {
            let up = v3(0., 0.22, 0.);
            let e = [a, d, d + v3(s * q, 0., 0.) + up * q, a + v3(s * p, 0., 0.) + up * p];
            let e = if s > 0.0 { [e[0], e[3], e[2], e[1]] } else { e };
            b.quad([e[0], e[3], e[2], e[1]], c.lit(0.9), mat::PLAIN);
            b.quad(e, c.lit(1.0 + 0.06 * s), mat::PLAIN);
        }
    }
    b.pop();
}
/// One fruit of a sort, resting on its lower side, about as large as `r`.
pub fn fruit(b: &mut Builder, sort: usize, r: f32, seed: f32, care: Care) {
    let (n, sides) = (pick(care, [4, 8, 16]), pick(care, [5, 11, 24]));
    let own = 0.94 + 0.10 * (seed * 7.3).sin();
    let blush = seed * 5.0;
    match sort {
        // apples, red and green
        0 | 1 => {
            let prof = arc(n, |a| {
                let dimple = ((a - 2.55) / (PI - 2.55)).max(0.0);
                let foot = (0.45 - a).max(0.0) / 0.45;
                (a.sin() * (1.0 + 0.06 * (a * 2.0).cos()) * r, r * (0.92 - a.cos() * 0.90 - dimple * dimple * 0.26 + foot * foot * 0.09))
            });
            let (deep, light) = if sort == 0 { (hex(0xa81f24), hex(0xdf8a3c)) } else { (hex(0x7aa83c), hex(0xc9d068)) };
            turned(b, &prof, sides, mat::FRUIT, |t, a| {
                let cheek = 0.5 + 0.5 * (a - blush).cos();
                let streak = 0.5 + 0.5 * (a * 11.0 + t * 3.0).sin();
                deep.mix(light, (0.55 * ease(0.70, 1.0, t) + 0.30 * cheek * cheek + 0.10 * streak).min(0.85)).lit(own * lerp(0.80, 1.05, t))
            }, None);
            stem(b, r * 1.52, r * 0.52, r * 0.055, care);
            if (seed * 13.0).sin() > 0.1 {
                leaf(b, v3(r * 0.06, r * 1.72, r * 0.03), blush, r * 0.85, r * 0.26, hex(0x5b8f3c), care);
            }
        }
        // pears
        2 => {
            let prof = arc(n + 3, |a| {
                let t = a / PI;
                let body = a.sin() * (1.0 - 0.52 * ease(0.42, 0.86, t));
                (body.max(0.0) * r * 0.98, r * (1.20 - a.cos() * 1.22))
            });
            turned(b, &prof, sides, mat::FRUIT, |t, a| hex(0xb8b848).mix(hex(0xc98a3a), (0.45 * (0.5 + 0.5 * (a - blush).cos()) * (1.0 - t)).min(0.6)).mix(hex(0x8a7a34), 0.4 * ease(0.86, 1.0, t)).lit(own * lerp(0.84, 1.06, t)), None);
            stem(b, r * 2.38, r * 0.50, r * 0.06, care);
        }
        // oranges
        3 => {
            let prof = arc(n, |a| (a.sin() * r, r * (0.95 - a.cos() * 0.95 - 0.05 * (1.0 - ((PI - a) / 0.35).min(1.0)))));
            turned(b, &prof, sides, mat::PEEL, |t, _| hex(0xe8892c).mix(hex(0xf0a63c), t * 0.5).lit(own * lerp(0.82, 1.04, t)), None);
            if care > 0 {
                b.next().ball(v3(0., r * 1.86, 0.), v3(r * 0.11, r * 0.05, r * 0.11), hex(0x6a8a3a), mat::PLAIN, 5);
            }
        }
        // plums, with their crease and the bloom on them
        4 => {
            let prof = arc(n, |a| (a.sin() * r * 0.86, r * (0.98 - a.cos() * 0.98)));
            turned(b, &prof, sides, mat::FRUIT, |t, a| {
                let crease = (1.0 - ((a - blush).sin().abs() * 9.0).min(1.0)) * if (a - blush).cos() > 0.0 { 1.0 } else { 0.0 };
                hex(0x4a2f6a).mix(hex(0x8a78b8), 0.45 * ease(0.35, 0.95, t)).mix(hex(0x2e1c44), crease * 0.7).lit(own)
            }, None);
            stem(b, r * 1.90, r * 0.35, r * 0.05, care);
        }
        // a bunch of grapes, lying down
        _ => {
            let (n, k) = (pick(care, [6, 16, 32]), pick(care, [3, 4, 8]));
            let c = if (seed * 3.0).sin() > 0.0 { hex(0x6a2f5a) } else { hex(0x9aae4a) };
            for i in 0..n {
                let t = i as f32 / n as f32;
                let (a, wide) = (i as f32 * 2.39996, r * 0.95 * (1.0 - t * 0.72));
                let q = v3(a.sin() * wide * 0.8, r * 0.36 + (a.cos() * 0.5 + 0.5) * wide * 0.72, r * (1.5 - t * 2.9));
                b.next().ball(q, Vec3::ONE * r * 0.36, c.lit(0.86 + 0.28 * (i as f32 * 1.7).sin().abs()), mat::FRUIT, k);
            }
            if care > 0 {
                b.next().bar(v3(0., r * 0.7, r * 1.3), v3(0.1 * r, r * 1.0, r * 2.3), r * 0.07, r * 0.05, 6, hex(0x6b5038), mat::WOOD);
                leaf(b, v3(0., r * 0.9, r * 1.5), seed * 4.0, r * 1.3, r * 0.55, hex(0x6a9a42), care);
            }
        }
    }
}
/// Carrots, potatoes, cabbages, onions, pumpkins and mushrooms.
pub fn vegetable(b: &mut Builder, sort: usize, r: f32, seed: f32, care: Care) {
    let (n, sides) = (pick(care, [4, 9, 15]), pick(care, [5, 12, 24]));
    let own = 0.93 + 0.12 * (seed * 7.3).sin();
    match sort {
        0 => {
            // lying on its side, thick end back
            b.push(Mat4::trs(v3(0., r * 0.36, -r * 1.2), Quat::axis(v3(1., 0., 0.), PI * 0.5), Vec3::ONE));
            let m = pick(care, [3, 8, 18]);
            let prof: Vec<(f32, f32)> = (0..=m).map(|i| i as f32 / m as f32).map(|t| ((r * 0.40 * (1.0 - t).powf(0.62) * (1.0 + 0.035 * (t * 46.0).sin())) * ease(-0.02, 0.05, t).max(0.2), t * r * 3.2)).collect();
            turned(b, &prof, sides, mat::FRUIT, |t, a| hex(0xe0762c).mix(hex(0xf09a4a), 0.4 * (a.cos() * 0.5 + 0.5)).lit(own * if (t * 23.0).fract() < 0.18 { 0.86 } else { 1.0 }), None);
            b.pop();
            for i in 0..pick(care, [1, 4, 9]) {
                let a = i as f32 * 2.1 + seed;
                b.next().bar(v3(0., r * 0.36, -r * 1.2), v3(a.sin() * r * 0.55, r * (0.45 + 0.35 * (a * 1.3).cos()), -r * (2.5 + 0.4 * (a * 2.0).sin())), r * 0.06, r * 0.025, pick(care, [3, 4, 6]), hex(0x5f9a3e).lit(0.85 + 0.25 * (a * 3.0).sin().abs()), mat::PLAIN);
            }
        }
        1 => {
            let prof = arc(n, |a| (a.sin() * r * (0.84 + 0.05 * (a * 3.0 + seed).sin()), r * (0.72 - a.cos() * 0.72)));
            turned(b, &prof, sides, mat::PEEL, |t, a| hex(0xb8915a).mix(hex(0x8a6a40), 0.35 * (0.5 + 0.5 * (a * 3.0 + t * 7.0 + seed).sin())).lit(own), None);
        }
        2 => {
            let heart = arc(n, |a| (a.sin() * r, r * (0.95 - a.cos() * 0.92)));
            turned(b, &heart, sides, mat::PLAIN, |t, a| hex(0xb4c878).mix(hex(0xe9ecc0), 0.7 * (1.0 - ((a * 2.5).sin().abs() * 5.0).min(1.0)) * t).lit(own * lerp(0.76, 1.05, t)), None);
            for i in 0..pick(care, [0, 6, 9]) {
                // outer leaves, open at the top and curling away from the head
                let a = i as f32 * 2.39996 + seed;
                let k = pick(care, [2, 4, 10]);
                let f = |u: f32, v: f32| {
                    let (x, up) = ((u - 0.5) * 1.9 * (v * PI * 0.62 + 0.35).sin(), -1.25 + v * 2.05);
                    let out = r * (1.03 + 0.30 * v * v * v + 0.07 * (u * 21.0 + i as f32).sin() * v);
                    let w = Vec3::heading(a + x);
                    v3(w.x * up.cos() * out, r * 0.95 + up.sin() * out, w.z * up.cos() * out)
                };
                b.next();
                for p in 0..k {
                    for q in 0..k {
                        let g = |i: usize, j: usize| f(i as f32 / k as f32, j as f32 / k as f32);
                        let rib = 1.0 - ((p as f32 + 0.5) / k as f32 - 0.5).abs() * 2.0;
                        let c = hex(0x6f9f48).mix(hex(0xc4d69a), 0.75 * rib * rib * rib).lit(own * (0.84 + 0.26 * q as f32 / k as f32));
                        let e = [g(p, q), g(p + 1, q), g(p + 1, q + 1), g(p, q + 1)];
                        b.quad(e, c, mat::PLAIN);
                        b.quad([e[3], e[2], e[1], e[0]], c.lit(1.1), mat::PLAIN);
                    }
                }
            }
        }
        3 => {
            let prof = arc(n + 2, |a| {
                let t = a / PI;
                (a.sin().max(0.0) * r * (1.0 - 0.35 * ease(0.62, 1.0, t)) + r * 0.05 * ease(0.8, 1.0, t), r * (0.86 - a.cos() * 0.86 + 0.42 * ease(0.86, 1.0, t)))
            });
            turned(b, &prof, sides, mat::FRUIT, |t, a| hex(0xc98a42).mix(hex(0x9a5a2c), 0.45 * (0.5 + 0.5 * (a * 14.0).cos())).mix(hex(0xe0c490), ease(0.82, 1.0, t)).lit(own * lerp(0.82, 1.04, t)), None);
        }
        4 => {
            // ribs all round
            let sides = pick(care, [10, 20, 40]);
            let prof = arc(n, |a| (a.sin().powf(0.8) * r * 1.12, r * (0.80 - a.cos() * 0.80 - 0.16 * ((a - 2.5) / (PI - 2.5)).max(0.0).powi(2))));
            turned(b, &prof, sides, mat::FRUIT, |t, _| hex(0xd9742c).mix(hex(0xe89a3c), t * 0.4).lit(own), Some((10.0, 0.30)));
            stem(b, r * 1.36, r * 0.50, r * 0.13, care);
        }
        _ => {
            b.next().lathe(Vec3::ZERO, &[(r * 0.30, 0.0), (r * 0.24, r * 0.35), (r * 0.28, r * 0.75)], sides, hex(0xefe4d0), mat::PLAIN);
            let cap = arc(n, |a| (a.sin() * r * 0.86, r * (0.90 - (a * 0.5 + PI * 0.5).cos() * 0.62)));
            let cap: Vec<(f32, f32)> = cap.into_iter().map(|p| (p.0.max(0.0), p.1)).collect();
            turned(b, &cap, sides, mat::PLAIN, |t, _| hex(0xc9a888).mix(hex(0xe0ccb0), 1.0 - t).lit(own), None);
        }
    }
}
/// A fish lying on its side, nose towards the front.
pub fn fish(b: &mut Builder, sort: usize, l: f32, seed: f32, care: Care) {
    let (back, belly) = [(hex(0x5b7488), hex(0xdfe6ea)), (hex(0x7a7a4a), hex(0xe8dcb0)), (hex(0xb0655a), hex(0xf0d0c0))][sort % 3];
    let (n, sides) = (pick(care, [4, 10, 22]), pick(care, [5, 10, 20]));
    let (part, mut body) = (b.next().part, Builder::new());
    let ring = |t: f32| {
        // from the nose to the root of the tail
        let h = l * 0.17 * (t * 1.02).powf(0.55).min(1.0) * (1.0 - t * 0.98).max(0.0).powf(0.62) * 1.55;
        (h.max(l * 0.018), h * 0.46 + l * 0.006)
    };
    let bow = |t: f32| (t * PI + seed).sin() * l * 0.03;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let (h, w) = ring(t);
        for k in 0..=sides {
            let a = k as f32 / sides as f32 * TAU;
            let (s, c) = a.sin_cos();
            let p = v3(c * h + bow(t), w + s * w, l * (0.5 - t * 0.86));
            let nrm = v3(c / h, s / w, 0.15).norm();
            let tone = belly.mix(back, ease(-0.35, 0.75, c)).lit(if care > 1 { 1.0 + 0.05 * ((t * 60.0).sin() * (a * 9.0).cos()) } else { 1.0 });
            body.verts.push(vert(p, nrm, tone, mat::GILL, 0));
        }
    }
    for i in 0..n as u32 {
        for k in 0..sides as u32 {
            let a = i * (sides as u32 + 1) + k;
            let q = a + sides as u32 + 1;
            body.idx.extend([a, a + 1, q + 1, a, q + 1, q]);
        }
    }
    b.part = part;
    b.append(&body.verts, &body.idx);
    let end = l * (0.5 - 0.86);
    let y = ring(1.0).1 * 1.2;
    for (s, z) in [(-1.0f32, 0.0f32), (1.0, 0.01)] {
        let c = back.lit(0.92);
        let q = [v3(bow(1.0), y, end + l * 0.02), v3(s * l * 0.02 + bow(1.0), y, end - l * 0.04), v3(s * l * 0.13, y, end - l * (0.15 + z)), v3(s * l * 0.035, y, end - l * 0.09)];
        b.next().quad(q, c, mat::PLAIN);
        b.quad([q[3], q[2], q[1], q[0]], c, mat::PLAIN);
    }
    if care > 0 {
        let (h, w) = ring(0.12);
        b.next().ball(v3(h * 0.28 + bow(0.12), w * 1.86, l * 0.40), Vec3::ONE * l * 0.022, hex(0xf3ead0), mat::GILL, 7);
        b.next().ball(v3(h * 0.28 + bow(0.12), w * 1.86 + l * 0.010, l * 0.402), Vec3::ONE * l * 0.014, hex(0x1c1820), mat::GILL, 7);
        // fins along the back and behind the gill
        let fin = |b: &mut Builder, p: [Vec3; 3]| {
            b.next().tri(p, back.lit(0.80), mat::PLAIN);
            b.tri([p[2], p[1], p[0]], back.lit(0.80), mat::PLAIN);
        };
        fin(b, [v3(l * 0.12, w, l * 0.16), v3(l * 0.205, w, -l * 0.02), v3(l * 0.10, w, -l * 0.14)]);
        fin(b, [v3(l * 0.01, w * 2.0, l * 0.20), v3(-l * 0.05, w * 2.05, l * 0.07), v3(l * 0.04, w * 2.0, l * 0.12)]);
    }
}
/// Loaves, long ones, buns, and a pie.
pub fn bread(b: &mut Builder, sort: usize, r: f32, seed: f32, care: Care) {
    let (n, sides) = (pick(care, [4, 9, 16]), pick(care, [6, 14, 28]));
    let own = 0.92 + 0.12 * (seed * 5.0).sin().abs();
    let crust = |t: f32, _: f32| hex(0xb87434).mix(hex(0x7d4420), 0.55 * ease(0.45, 1.0, t)).lit(own);
    let (len, cuts) = [(1.35, 6.0), (2.9, 14.0), (0.86, 0.0), (1.0, 0.0)][sort % 4];
    if sort % 4 == 3 {
        b.next().lathe(Vec3::ZERO, &[(r * 0.78, 0.0), (r * 1.0, r * 0.34), (r * 1.08, r * 0.40)], sides, hex(0x9a9088), mat::METAL);
        let prof: Vec<(f32, f32)> = (0..=n).map(|i| i as f32 / n as f32).map(|t| (r * 1.12 * (1.0 - t), r * (0.38 + 0.26 * (t * PI * 0.5).sin()))).collect();
        turned(b, &prof, sides, mat::CRUST, |t, a| if (0.18..0.30).contains(&t) && (a * 9.0).sin() > 0.0 { hex(0xe0b070) } else { hex(0xc98a48).lit(own * (0.94 + 0.10 * (a * 20.0).sin().abs())) }, None);
        return;
    }
    let mut loaf = Builder::new();
    let prof = arc(n, |a| (a.sin().max(0.0).powf(0.8) * r * 0.62, r * (0.44 - a.cos() * 0.44)));
    turned(&mut loaf, &prof, sides, mat::CRUST, crust, None);
    for v in &mut loaf.verts {
        // drawn out along its length, and scored across before it went into the oven
        v.pos.z *= len / 0.62;
        let along = v.pos.z / (r * len);
        if cuts > 0.0 && v.pos.y > r * 0.58 && (along * cuts + v.pos.x / r * 1.5).sin() > 0.55 {
            let c = hex(0xe6c488).lit(own);
            (v.colour[0], v.colour[1], v.colour[2]) = (c.0, c.1, c.2);
        }
    }
    b.next().append(&loaf.verts, &loaf.idx);
}
/// Wheels, a cut wedge, a jar of honey, a jug of milk, a basket of eggs.
pub fn dairy(b: &mut Builder, sort: usize, r: f32, seed: f32, care: Care) {
    let sides = pick(care, [8, 18, 40]);
    match sort {
        0 => {
            let rind = [hex(0xd9a23c), hex(0xb8452f), hex(0xe0cfa0)][(seed.abs() * 10.0) as usize % 3];
            let h = r * 0.62;
            b.next().lathe(Vec3::ZERO, &[(0.0, 0.0), (r * 0.94, 0.0), (r, h * 0.10), (r * 1.02, h * 0.5), (r, h * 0.90), (r * 0.94, h), (0.0, h)], sides, rind, mat::FRUIT);
        }
        1 => {
            // a wedge with holes in it
            let (a, h) = (0.62f32, r * 0.62);
            let c = hex(0xf0cf6a);
            let p = |t: f32, y: f32| v3((t * a).sin() * r, y, (t * a).cos() * r);
            b.next();
            let o = |y: f32| v3(0., y, 0.);
            b.quad([o(0.), p(-1., 0.), p(-1., h), o(h)], c, mat::PLAIN);
            b.quad([p(1., 0.), o(0.), o(h), p(1., h)], c.lit(0.95), mat::PLAIN);
            let k = pick(care, [1, 3, 8]);
            for i in 0..k {
                let (u, v) = (i as f32 / k as f32 * 2.0 - 1.0, (i + 1) as f32 / k as f32 * 2.0 - 1.0);
                b.quad([p(u, 0.), p(v, 0.), p(v, h), p(u, h)], hex(0xc98a2c), mat::PLAIN);
                b.tri([o(h), p(u, h), p(v, h)], c.lit(1.04), mat::PLAIN);
            }
            if care > 0 {
                for i in 0..7 {
                    let q = (i as f32 * 0.37 + seed).fract();
                    let s = if i % 2 == 0 { -1.0 } else { 1.0 };
                    b.next().ball(p(s, 0.) * (0.2 + 0.7 * q) + v3(0., h * (0.2 + 0.6 * (q * 3.3).fract()), 0.), Vec3::ONE * r * (0.05 + 0.04 * q), hex(0xc9983c), mat::PLAIN, 6);
                }
            }
        }
        2 | 3 => {
            let (body, top) = if sort == 2 { (hex(0xe0952c), hex(0xd9c49a)) } else { (hex(0xe6e0d4), hex(0x7a5a48)) };
            b.next().lathe(Vec3::ZERO, &[(0.0, 0.0), (r * 0.52, 0.0), (r * 0.62, r * 0.14), (r * 0.64, r * 0.70), (r * 0.50, r * 1.02), (r * 0.42, r * 1.10), (r * 0.42, r * 1.22), (r * 0.46, r * 1.26)], sides, body, if sort == 2 { mat::FRUIT } else { mat::GLAZE });
            b.next().lathe(v3(0., r * 1.20, 0.), &[(r * 0.52, 0.0), (r * 0.50, r * 0.06), (r * 0.40, r * 0.16), (0.0, r * 0.20)], sides, top, mat::CLOTH);
            if care > 0 {
                b.next().lathe(v3(0., r * 1.17, 0.), &[(r * 0.455, 0.0), (r * 0.475, r * 0.03), (r * 0.455, r * 0.06)], sides, hex(0x8a5a3a), mat::CLOTH);
            }
        }
        _ => {
            // straw plaited round, and eggs on top
            let prof = [(r * 0.70, 0.0), (r * 0.95, r * 0.30), (r * 1.05, r * 0.55), (r * 0.98, r * 0.58), (r * 0.86, r * 0.34)];
            turned(b, &prof, sides, mat::WOOD, |t, a| hex(0xb8894a).lit(0.82 + 0.28 * (0.5 + 0.5 * ((a * 16.0).sin() * (t * 16.0).cos()))), None);
            for i in 0..pick(care, [4, 9, 9]) {
                let a = i as f32 * 2.39996;
                let d = r * 0.24 * (i as f32).sqrt();
                b.next().ball(v3(a.sin() * d, r * (0.58 - 0.012 * i as f32), a.cos() * d), v3(r * 0.19, r * 0.24, r * 0.19), [hex(0xf3e6cf), hex(0xe0bd98), hex(0xf7efe0)][i % 3], mat::FRUIT, pick(care, [4, 7, 12]));
            }
        }
    }
}
/// Rolls of cloth standing or lying, folded lengths, and boots for the leather man.
pub fn cloth(b: &mut Builder, sort: usize, c: Rgb, care: Care) {
    let sides = pick(care, [7, 16, 32]);
    match sort {
        0 => {
            // a roll on its side, with the turns showing at the end
            b.push(Mat4::trs(v3(0., 0.075, 0.), Quat::axis(v3(1., 0., 0.), PI * 0.5), Vec3::ONE));
            b.next().lathe(v3(0., -0.34, 0.), &[(0.075, 0.0), (0.075, 0.68)], sides, c, mat::CLOTH);
            for (y, up) in [(-0.34, -1.0f32), (0.34, 1.0)] {
                for k in 0..pick(care, [1, 3, 6]) {
                    let (p, q) = (0.075 * (1.0 - k as f32 * 0.16), 0.075 * (1.0 - (k + 1) as f32 * 0.16));
                    let tone = c.lit(if k % 2 == 0 { 0.80 } else { 1.12 });
                    let l = if up > 0.0 { [(p, 0.0), (q.max(0.0), 0.002 * k as f32)] } else { [(q.max(0.0), -0.002 * k as f32), (p, 0.0)] };
                    b.next().lathe(v3(0., y, 0.), &l, sides, tone, mat::CLOTH);
                }
                b.next().lathe(v3(0., y, 0.), if up > 0.0 { &[(0.02, 0.012), (0.0, 0.012)] } else { &[(0.0, -0.012), (0.02, -0.012)] }, 8, hex(0xb08a5a), mat::WOOD);
            }
            // the loose end hangs over the edge
            b.next().block(v3(0.074, 0., -0.03), v3(0.012, 0.66, 0.10), v3(0., 0., 0.), c.lit(0.9), mat::CLOTH);
            b.pop();
        }
        _ => {
            for k in 0..3 {
                let y = 0.03 + k as f32 * 0.055;
                let tone = c.lit([0.92, 1.06, 0.98][k]);
                let w = 0.30 - k as f32 * 0.01;
                // folded over at the front, so that edge is round
                b.next().cube(v3(0., y, -0.02), v3(w, 0.050, 0.34), tone, mat::CLOTH);
                b.push(Mat4::trs(v3(-w * 0.5, y, 0.15), Quat::axis(v3(0., 0., 1.), -PI * 0.5), Vec3::ONE));
                b.next().lathe(Vec3::ZERO, &[(0.025, 0.0), (0.025, w)], pick(care, [5, 10, 16]), tone.lit(1.05), mat::CLOTH);
                b.pop();
            }
        }
    }
}
/// A joint of meat with the bone in it.
pub fn roast(b: &mut Builder, seed: f32, care: Care) {
    let (n, sides) = (pick(care, [4, 9, 16]), pick(care, [6, 14, 28]));
    b.push(Mat4::trs(v3(0., 0.062, 0.), Quat::axis(v3(0., 0., 1.), PI * 0.42), Vec3::ONE));
    let prof = arc(n, |a| (a.sin().max(0.0).powf(0.9) * 0.078 * (1.0 - 0.45 * ease(0.45, 1.0, a / PI)), -0.02 - a.cos() * 0.115));
    turned(b, &prof, sides, mat::CRUST, |t, a| hex(0xa0562c).mix(hex(0x5e2c18), (0.5 + 0.5 * (a * 3.0 + t * 9.0 + seed).sin()) * 0.55), None);
    b.next().lathe(Vec3::ZERO, &[(0.013, 0.06), (0.011, 0.155), (0.019, 0.168), (0.017, 0.186), (0.0, 0.190)], pick(care, [4, 8, 14]), hex(0xeee2cc), mat::PEEL);
    b.pop();
}
/// A goblet on a foot.
pub fn goblet(b: &mut Builder, c: Rgb, care: Care) {
    let n = pick(care, [6, 16, 40]);
    b.next().lathe(Vec3::ZERO, &[(0.0, 0.0), (0.052, 0.0), (0.054, 0.006), (0.040, 0.014), (0.014, 0.026), (0.011, 0.050), (0.020, 0.062), (0.012, 0.074), (0.030, 0.092), (0.056, 0.124), (0.064, 0.170), (0.062, 0.216), (0.058, 0.216), (0.058, 0.186)], n, c, mat::METAL);
    b.next().lathe(v3(0., 0.186, 0.), &[(0.058, 0.0), (0.0, 0.001)], n, hex(0x6a1f34), mat::GILL);
}
/// A plate with a rim.
pub fn dish(b: &mut Builder, r: f32, c: Rgb, care: Care) {
    let n = pick(care, [9, 26, 56]);
    b.next().lathe(Vec3::ZERO, &[(0.0, 0.0), (r * 0.58, 0.0), (r * 0.66, 0.010), (r * 0.98, 0.036), (r, 0.042), (r * 0.98, 0.046), (r * 0.70, 0.024), (r * 0.62, 0.014), (0.0, 0.012)], n, c, mat::GLAZE);
    if care > 0 {
        b.next().lathe(Vec3::ZERO, &[(r * 0.955, 0.0445), (r * 0.90, 0.0405)], n, hex(0x5b7fae), mat::GLAZE);
    }
}
/// A whole roast bird, legs up, on its own fat.
pub fn bird(b: &mut Builder, k: f32, seed: f32, care: Care) {
    let (n, sides) = (pick(care, [5, 12, 24]), pick(care, [7, 18, 40]));
    let skin = |t: f32, a: f32| hex(0xb0632c).mix(hex(0x6e3418), (0.5 + 0.5 * (a * 2.0 + t * 7.0 + seed).sin()) * 0.5);
    let part = |b: &mut Builder, p: Vec3, q: Quat, r: Vec3| {
        b.push(Mat4::trs(p, q, r));
        turned(b, &arc(n, |a| (a.sin(), -a.cos())), sides, mat::CRUST, skin, None);
        b.pop();
    };
    let x = v3(1., 0., 0.);
    part(b, v3(0., 0.20, 0.) * k, Quat::axis(x, 0.10), v3(0.27, 0.205, 0.36) * k);
    part(b, v3(0., 0.25, 0.15) * k, Quat::ID, v3(0.225, 0.17, 0.22) * k);
    for s in [-1.0f32, 1.0] {
        // drumsticks, tied at the ankles
        part(b, v3(s * 0.205, 0.20, -0.17) * k, Quat::axis(x, -0.55) * Quat::axis(Vec3::Y, s * 0.3), v3(0.105, 0.115, 0.185) * k);
        let (from, to) = (v3(s * 0.165, 0.28, -0.29) * k, v3(s * 0.055, 0.37, -0.44) * k);
        b.next().bar(from, to, 0.050 * k, 0.024 * k, pick(care, [4, 8, 18]), hex(0x9a5228), mat::CRUST);
        b.next().ball(to, Vec3::ONE * 0.034 * k, hex(0xeee2cc), mat::PEEL, pick(care, [3, 6, 12]));
        part(b, v3(s * 0.265, 0.20, 0.13) * k, Quat::axis(Vec3::Y, -s * 0.5), v3(0.055, 0.08, 0.17) * k);
    }
    // greens around it
    for i in 0..pick(care, [6, 16, 30]) {
        let a = i as f32 * 2.39996;
        let at = v3(a.sin() * 0.30, 0.012, a.cos() * 0.40) * k;
        b.push(Mat4::trs(at, Quat::axis(Vec3::Y, a), Vec3::ONE));
        leaf(b, Vec3::ZERO, 0.0, 0.17 * k, 0.055 * k, hex(0x5f8f45).lit(0.85 + 0.3 * (a * 3.0).sin().abs()), care.max(1));
        b.pop();
    }
}
/// An umbrella rolled up tight, lying down.
fn umbrella(b: &mut Builder, c: Rgb, care: Care) {
    let sides = pick(care, [6, 16, 40]);
    b.push(Mat4::trs(Vec3::ZERO, Quat::axis(v3(1., 0., 0.), PI * 0.5), Vec3::ONE));
    turned(b, &[(0.010, -0.36), (0.022, -0.34), (0.042, -0.10), (0.036, 0.20), (0.012, 0.26)], sides, mat::CLOTH, |_, _| c, Some((8.0, 0.45)));
    b.next().bar(v3(0., 0.24, 0.), v3(0., 0.46, 0.), 0.009, 0.009, pick(care, [4, 7, 12]), hex(0x8a5a38), mat::WOOD);
    b.next().bar(v3(0., -0.42, 0.), v3(0., -0.35, 0.), 0.004, 0.009, pick(care, [4, 6, 10]), hex(0xc99a45), mat::METAL);
    b.pop();
}
/// A bowl of stew, with a spoon in it.
fn stew(b: &mut Builder, r: f32, seed: f32, care: Care) {
    pot(b, 1, r, hex(0x8a6a4c), care);
    b.next().lathe(v3(0., r * 0.56, 0.), &[(r * 0.86, 0.0), (0.0, r * 0.03)], pick(care, [7, 14, 28]), hex(0x9a5a30), mat::GILL);
    for i in 0..pick(care, [0, 7, 12]) {
        let a = i as f32 * 2.39996 + seed;
        let d = r * 0.20 * (i as f32).sqrt().min(3.4);
        b.next().block(v3(a.sin() * d, r * 0.59, a.cos() * d), Vec3::ONE * r * 0.17, v3(a, a * 2.0, 0.4), [hex(0xe0803a), hex(0xd9b878), hex(0x7a4028), hex(0x7fa356)][i % 4], mat::PEEL);
    }
    if care > 0 {
        b.next().bar(v3(r * 0.2, r * 0.6, 0.), v3(r * 1.35, r * 1.05, 0.), r * 0.05, r * 0.07, pick(care, [4, 6, 12]), hex(0xa07a50), mat::WOOD);
    }
}
/// Bowls, jars, jugs and mugs, glazed or plain.
pub fn pot(b: &mut Builder, sort: usize, r: f32, c: Rgb, care: Care) {
    let sides = pick(care, [7, 18, 40]);
    let band = c.mix(hex(0xf0e6d0), 0.55);
    let prof: &[(f32, f32)] = match sort % 5 {
        0 => &[(0.0, 0.0), (0.42, 0.0), (0.50, 0.08), (0.86, 0.62), (0.96, 1.00), (0.88, 1.32), (0.56, 1.62), (0.50, 1.76), (0.60, 1.88), (0.52, 1.88), (0.42, 1.72)],
        1 => &[(0.0, 0.0), (0.40, 0.0), (0.44, 0.08), (0.78, 0.34), (1.02, 0.66), (1.06, 0.74), (0.98, 0.72), (0.70, 0.40), (0.30, 0.20), (0.0, 0.17)],
        2 => &[(0.0, 0.0), (0.46, 0.0), (0.62, 0.26), (0.68, 0.66), (0.52, 1.16), (0.36, 1.50), (0.40, 1.80), (0.48, 1.90), (0.38, 1.86)],
        3 => &[(0.0, 0.0), (0.46, 0.0), (0.48, 0.06), (0.46, 0.50), (0.50, 0.92), (0.44, 0.92), (0.40, 0.50), (0.0, 0.16)],
        _ => &[(0.0, 0.0), (0.50, 0.0), (0.72, 0.30), (0.80, 0.70), (0.70, 1.06), (0.44, 1.22), (0.44, 1.30), (0.78, 1.34), (0.60, 1.42), (0.16, 1.50), (0.12, 1.62), (0.0, 1.66)],
    };
    let fine: Vec<(f32, f32)> = if care < 2 { prof.iter().map(|p| (p.0 * r, p.1 * r)).collect() } else {
        // rounder between the turning marks
        let at = |i: isize| prof[i.clamp(0, prof.len() as isize - 1) as usize];
        (0..prof.len() - 1).flat_map(|i| (0..3).map(move |k| (i as isize, k as f32 / 3.0))).map(|(i, t)| {
            let (a, p, q, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            let f = |a: f32, p: f32, q: f32, d: f32| 0.5 * (2.0 * p + (q - a) * t + (2.0 * a - 5.0 * p + 4.0 * q - d) * t * t + (3.0 * p - a - 3.0 * q + d) * t * t * t);
            (f(a.0, p.0, q.0, d.0).max(0.0) * r, f(a.1, p.1, q.1, d.1) * r)
        }).chain([(prof[prof.len() - 1].0 * r, prof[prof.len() - 1].1 * r)]).collect()
    };
    turned(b, &fine, sides, mat::GLAZE, |t, _| if (0.60..0.68).contains(&t) || (0.72..0.75).contains(&t) { band } else { c.lit(lerp(0.84, 1.06, t)) }, None);
    if matches!(sort % 5, 2 | 3) && care > 0 {
        let (lo, hi) = if sort % 5 == 2 { (0.62, 1.62) } else { (0.22, 0.78) };
        let n = pick(care, [4, 8, 16]);
        let line: Vec<(Vec3, f32, Rgb)> = (0..=n).map(|i| i as f32 / n as f32).map(|t| (v3(r * (0.42 + 0.44 * (t * PI).sin()), r * lerp(lo, hi, t), 0.), r * 0.065, c)).collect();
        b.next().tube(&line, pick(care, [4, 6, 12]), mat::GLAZE);
    }
}
/// A flask with something in it, and a cork.
pub fn flask(b: &mut Builder, r: f32, c: Rgb, care: Care) {
    let sides = pick(care, [6, 14, 28]);
    b.next().lathe(Vec3::ZERO, &[(0.0, 0.0), (r * 0.45, 0.0), (r * 0.80, r * 0.28), (r * 0.90, r * 0.66), (r * 0.74, r * 1.06), (r * 0.30, r * 1.36), (r * 0.24, r * 1.80), (r * 0.30, r * 1.86)], sides, c, mat::FRUIT);
    if care>0 {
        let brass=hex(0xd8ae64);
        for (y,width) in [(0.23,0.80),(1.43,0.32),(1.78,0.34)] {
            b.next().lathe(Vec3::Y*(y*r),&[(width*r*0.84,0.),(width*r,r*0.02),(width*r,r*0.09),(width*r*0.84,r*0.11)],sides,brass,mat::METAL);
        }
        b.next().ball(v3(0.,r*0.76,r*0.868),v3(r*0.27,r*0.35,r*0.065),brass,mat::METAL,4);
        b.next().ball(v3(0.,r*0.76,r*0.91),v3(r*0.17,r*0.23,r*0.064),c.lit(1.45),mat::GLOW,4);
    }
    b.next().lathe(v3(0., r * 1.84, 0.), &[(r * 0.22, 0.0), (r * 0.24, r * 0.26), (0.0, r * 0.28)], sides.min(12), hex(0xa07a50), mat::WOOD);
}
/// What grows in the boxes under the windows: a cushion of green with blossoms in it.
pub fn blossoms(b: &mut Builder, c: Rgb, seed: f32, care: Care) {
    let green = hex(0x5f8f45);
    if care == 0 {
        b.next().ball(v3(0., 0.02, 0.), v3(0.15, 0.12, 0.15), green, mat::PLAIN, 3);
        b.next().ball(v3(0.02, 0.09, 0.02), v3(0.11, 0.075, 0.11), c, mat::PLAIN, 3);
        return;
    }
    let mut r = Rng::new((seed.abs() * 977.0) as u32 | 1);
    b.next().ball(v3(0., -0.025, 0.), v3(0.092, 0.070, 0.092), green.lit(0.42), mat::PLAIN, pick(care, [4, 6, 8]));
    for i in 0..pick(care, [0, 20, 64]) {
        let a = i as f32 * 2.39996;
        let u = -0.55 + 1.50 * r.f();
        let d = v3(a.sin() * (1.0 - u * u).sqrt(), u, a.cos() * (1.0 - u * u).sqrt());
        leaf(b, d.scale(v3(0.10, 0.075, 0.10)), a + r.range(-0.4, 0.4), 0.080, 0.026, green.lit(r.range(0.74, 1.25)), 1.min(care));
    }
    let petals = 5;
    for i in 0..pick(care, [0, 5, 8]) {
        let a = i as f32 * 2.39996 + seed;
        let d = 0.10 * ((i as f32 + 0.4) / 8.0).sqrt() * 1.25;
        let at = v3(a.sin() * d, 0.115 - d * 0.42 + r.range(-0.012, 0.018), a.cos() * d);
        let tilt = Quat::between(Vec3::Y, v3(a.sin() * d * 5.0, 1.0, a.cos() * d * 5.0).norm());
        let k = r.range(0.034, 0.046);
        let tone = c.lit(r.range(0.90, 1.12));
        b.next().push(Mat4::trs(at, tilt, Vec3::ONE));
        for p in 0..petals {
            let g = p as f32 / petals as f32 * TAU + seed * 3.0;
            let e = |t: f32, d: f32, y: f32| v3((g + t).sin() * d * k, y * k, (g + t).cos() * d * k);
            if care < 2 {
                b.quad([e(0., 0.1, 0.), e(0.55, 0.85, 0.28), e(0., 1.15, 0.22), e(-0.55, 0.85, 0.28)], tone, mat::PLAIN);
            } else {
                // cupped, with a notch at the tip
                for s in [-1.0f32, 1.0] {
                    let q = [e(0., 0.08, 0.), e(0., 0.62, 0.10), e(s * 0.60, 0.78, 0.36), e(s * 0.20, 0.20, 0.06)];
                    let w = [e(0., 0.62, 0.10), e(0., 1.02, 0.26), e(s * 0.26, 1.16, 0.34), e(s * 0.60, 0.78, 0.36)];
                    for (z, l) in [(q, 0.92), (w, 1.05)] {
                        let z = if s > 0.0 { z } else { [z[0], z[3], z[2], z[1]] };
                        b.quad([z[0], z[3], z[2], z[1]], tone.lit(l), mat::PLAIN);
                        b.quad(z, tone.lit(l), mat::PLAIN);
                    }
                }
            }
        }
        b.next().ball(v3(0., 0.10 * k, 0.), v3(k * 0.24, k * 0.16, k * 0.24), hex(0xf0c040), mat::PLAIN, pick(care, [3, 4, 7]));
        b.pop();
    }
}
fn crate_(b: &mut Builder, w: f32, d: f32, h: f32) {
    let wood = hex(0x9a7048);
    b.next().cube(v3(0., 0.012, 0.), v3(w, 0.024, d), wood.lit(0.7), mat::WOOD);
    for s in [-1.0f32, 1.0] {
        for k in 0..2 {
            let y = 0.035 + k as f32 * (h * 0.5);
            b.next().cube(v3(s * (w * 0.5 - 0.009), y + h * 0.18, 0.), v3(0.018, h * 0.42, d), wood.lit(1.0 - 0.06 * k as f32), mat::WOOD);
            b.next().cube(v3(0., y + h * 0.18, s * (d * 0.5 - 0.009)), v3(w, h * 0.42, 0.018), wood.lit(0.96 + 0.06 * k as f32), mat::WOOD);
        }
        for e in [-1.0f32, 1.0] {
            b.next().cube(v3(s * (w * 0.5 - 0.022), h * 0.5, e * (d * 0.5 - 0.022)), v3(0.026, h * 1.04, 0.026), wood.lit(0.82), mat::WOOD);
        }
    }
}
/// Everything on the table of a stall. The table is 3.2 by 1.2 with its top at nought, and buyers stand at the far side of z.
pub fn stall(trade: Trade, seed: u32, care: Care) -> Builder {
    let mut b = Builder::new();
    let mut r = Rng::new(seed | 1);
    // a cloth over the counter, so that the goods do not lie on bare planks
    let felt = match trade {
        Trade::Fish => hex(0x6f8a98),
        Trade::Bread | Trade::Cheese => hex(0xe6dcc8),
        Trade::Cloth | Trade::Leather => hex(0x6b5a4a),
        _ => hex(0x7d6a50),
    };
    b.next().cube(v3(0., 0.006, 0.), v3(3.1, 0.012, 1.14), felt, mat::CLOTH);
    let crates = 5;
    // boxes that lean towards the buyer, each with its own sort in it, heaped up
    let heap = |b: &mut Builder, r: &mut Rng, across: usize, deep: usize, size: f32, one: &mut dyn FnMut(&mut Builder, &mut Rng, usize, f32, f32)| {
        for k in 0..crates {
            let x = (k as f32 - 2.0) * 0.61;
            b.push(Mat4::trs(v3(x, 0.10, 0.02), Quat::axis(v3(1., 0., 0.), 0.17), Vec3::ONE));
            crate_(b, 0.56, 0.78, 0.13);
            // bunches are larger than single fruit
            let (across, deep) = if trade == Trade::Fruit && k == 4 { (3, 3) } else { (across, deep) };
            for layer in 0..2 {
                let (nx, nz) = (across - layer, deep - layer);
                for i in 0..nx {
                    for j in 0..nz {
                        if care < 2 && layer == 0 && i > 0 && j > 0 && i < nx - 1 && j < nz - 1 {
                            continue;
                        }
                        let (px, pz) = ((i as f32 - (nx - 1) as f32 * 0.5) * 0.49 / across as f32, (j as f32 - (nz - 1) as f32 * 0.5) * 0.70 / deep as f32);
                        let p = v3(px + r.range(-0.006, 0.006), 0.030 + layer as f32 * size * 1.45, pz + r.range(-0.008, 0.008));
                        let turn = Quat::axis(Vec3::Y, r.f() * TAU) * Quat::axis(v3(1., 0., 0.), r.range(-0.32, 0.32));
                        b.push(Mat4::trs(p, turn, Vec3::ONE));
                        { let s = r.f() * 10.0; let z = size * r.range(0.92, 1.08); one(b, r, k, s, z); }
                        b.pop();
                    }
                }
            }
            b.pop();
        }
    };
    match trade {
        Trade::Fruit => heap(&mut b, &mut r, 4, 5, 0.062, &mut |b, _, k, s, z| match k {
            4 => fruit(b, 5, z * 0.80, s, care),
            k => fruit(b, k, z * [1.0, 1.0, 0.86, 1.02][k], s, care),
        }),
        Trade::Greens => heap(&mut b, &mut r, 3, 4, 0.078, &mut |b, r, k, s, z| match k {
            0 => {
                // carrots lie side by side
                b.push(Mat4::trs(Vec3::ZERO, Quat::axis(Vec3::Y, r.range(-0.15, 0.15)), Vec3::ONE));
                vegetable(b, 0, z * 0.80, s, care);
                b.pop();
            }
            1 => vegetable(b, 1, z * 0.86, s, care),
            2 => vegetable(b, 2, z * 1.12, s, care),
            3 => vegetable(b, 3, z * 0.88, s, care),
            _ => vegetable(b, 5, z * 0.86, s, care),
        }),
        Trade::Fish => {
            // a tray of crushed ice
            let ice = |b: &mut Builder, r: &mut Rng| {
                for _ in 0..pick(care, [40, 260, 900]) {
                    let p = v3(r.range(-1.48, 1.48), 0.036 + r.range(0.0, 0.018), r.range(-0.51, 0.51));
                    b.next().block(p, Vec3::ONE * r.range(0.022, 0.052), v3(r.f() * 3.0, r.f() * 3.0, r.f() * 3.0), hex(0xd4ecf4).lit(r.range(0.90, 1.06)), mat::GILL);
                }
            };
            b.next().cube(v3(0., 0.02, 0.), v3(3.0, 0.04, 1.06), hex(0xc4dde8), mat::PLAIN);
            for s in [-1.0f32, 1.0] {
                b.next().cube(v3(0., 0.05, s * 0.54), v3(3.06, 0.10, 0.03), hex(0x8a6a4c), mat::WOOD);
                b.next().cube(v3(s * 1.52, 0.05, 0.), v3(0.03, 0.10, 1.08), hex(0x8a6a4c), mat::WOOD);
            }
            ice(&mut b, &mut r);
            for i in 0..15 {
                let x = -1.33 + i as f32 * 0.19;
                let l = [0.70, 0.78, 0.62][i % 3] * r.range(0.94, 1.08);
                b.push(Mat4::trs(v3(x, 0.066, r.range(-0.03, 0.03)), Quat::axis(Vec3::Y, 0.16 + r.range(-0.08, 0.08)), Vec3::ONE));
                fish(&mut b, i / 5, l, r.f() * 6.0, care);
                b.pop();
            }
            // the rods lie along the front
            for i in 0..2 {
                let z = 0.545 - i as f32 * 0.05;
                b.next().bar(v3(-1.45, 0.122, z), v3(1.42, 0.114, z - 0.02), 0.014, 0.005, pick(care, [4, 7, 14]), hex([0xa07a50, 0x6b4538][i]), mat::WOOD);
                b.next().bar(v3(-1.45, 0.122, z), v3(-1.05, 0.121, z), 0.020, 0.017, pick(care, [4, 8, 16]), hex(0x3a2d33), mat::CLOTH);
            }
            // half a lemon here and there
            for i in 0..4 {
                b.push(Mat4::trs(v3(-1.1 + i as f32 * 0.72, 0.09, 0.42), Quat::ID, Vec3::ONE));
                b.next().ball(Vec3::ZERO, v3(0.045, 0.036, 0.045), hex(0xe8cf3c), mat::PEEL, pick(care, [4, 7, 12]));
                b.pop();
            }
        }
        Trade::Bread => {
            for i in 0..6 {
                b.push(Mat4::trs(v3(-1.28 + i as f32 * 0.215, 0.014, r.range(-0.03, 0.03)), Quat::axis(Vec3::Y, r.range(-0.08, 0.08)), Vec3::ONE));
                bread(&mut b, 0, 0.145, r.f() * 9.0, care);
                b.pop();
            }
            for i in 0..5 {
                b.push(Mat4::trs(v3(0.10 + i as f32 * 0.115, 0.014 + (i % 2) as f32 * 0.02, 0.0), Quat::axis(Vec3::Y, r.range(-0.05, 0.05)), Vec3::ONE));
                bread(&mut b, 1, 0.115, r.f() * 9.0, care);
                b.pop();
            }
            for i in 0..14 {
                let (c, row, layer) = (i % 3, (i / 3) % 3, i / 9);
                b.push(Mat4::trs(v3(0.80 + c as f32 * 0.155 + layer as f32 * 0.07, 0.014 + layer as f32 * 0.085, -0.34 + row as f32 * 0.165 + layer as f32 * 0.06), Quat::axis(Vec3::Y, r.f() * 3.0), Vec3::ONE));
                bread(&mut b, 2, 0.10, r.f() * 9.0, care);
                b.pop();
            }
            for i in 0..2 {
                b.push(Mat4::trs(v3(0.90 + i as f32 * 0.36, 0.014, 0.33), Quat::ID, Vec3::ONE));
                bread(&mut b, 3, 0.15, r.f() * 9.0, care);
                b.pop();
            }
        }
        Trade::Cheese => {
            for (i, (x, z, y)) in [(-1.22, -0.18, 0.0), (-1.22, -0.18, 0.155), (-0.70, -0.20, 0.0), (-0.96, 0.30, 0.0), (-0.30, -0.24, 0.0), (-0.30, -0.24, 0.14)].into_iter().enumerate() {
                b.push(Mat4::trs(v3(x, 0.014 + y, z), Quat::axis(Vec3::Y, i as f32), Vec3::ONE));
                dairy(&mut b, 0, if y > 0.0 { 0.20 } else { 0.23 }, i as f32 * 0.137 + 0.05, care);
                b.pop();
            }
            for i in 0..4 {
                b.push(Mat4::trs(v3(-0.42 + i as f32 * 0.25, 0.014, 0.18 + 0.06 * (i % 2) as f32), Quat::axis(Vec3::Y, 0.4 + i as f32 * 0.5), Vec3::ONE));
                dairy(&mut b, 1, 0.24, r.f(), care);
                b.pop();
            }
            for i in 0..8 {
                b.push(Mat4::trs(v3(0.42 + (i % 4) as f32 * 0.17, 0.014, -0.34 + (i / 4) as f32 * 0.22), Quat::ID, Vec3::ONE));
                dairy(&mut b, 2 + i / 4, 0.115, r.f(), care);
                b.pop();
            }
            for i in 0..2 {
                b.push(Mat4::trs(v3(0.78 + i as f32 * 0.46, 0.014, 0.30), Quat::ID, Vec3::ONE));
                dairy(&mut b, 4, 0.185, r.f(), care);
                b.pop();
            }
        }
        Trade::Cloth | Trade::Leather => {
            let l: [u32; 7] = if trade == Trade::Cloth { [0xa93a3f, 0x35507f, 0x4d7a5a, 0xb7a0d0, 0xd9a441, 0x2f6f78, 0xe6d8c0] } else { [0x7a5a3d, 0x5b6a88, 0xc9a45a, 0x4a3a30, 0x8c6a4c, 0x6d4030, 0x9a7a58] };
            for i in 0..10 {
                let layer = i / 7;
                b.push(Mat4::trs(v3(-1.36 + (i % 7) as f32 * 0.165 + layer as f32 * 0.085, 0.014 + layer as f32 * 0.135, -0.05), Quat::axis(Vec3::Y, r.range(-0.03, 0.03)), Vec3::ONE));
                cloth(&mut b, 0, hex(l[(i * 3 + 1) % 7]), care);
                b.pop();
            }
            let folded = if trade == Trade::Cloth { 5 } else { 8 };
            for i in 0..folded {
                b.push(Mat4::trs(v3(0.12 + (i % 4) as f32 * 0.37, 0.014, -0.26 + (i / 4) as f32 * 0.46), Quat::axis(Vec3::Y, r.range(-0.07, 0.07)), Vec3::ONE));
                cloth(&mut b, 1, hex(l[(i * 2) % 7]), care);
                b.pop();
            }
            for i in folded..8 {
                // umbrellas, rolled up
                b.push(Mat4::trs(v3(0.96, 0.050, 0.06 + (i - folded) as f32 * 0.14), Quat::axis(Vec3::Y, PI * 0.5 + r.range(-0.05, 0.05)), Vec3::ONE));
                umbrella(&mut b, hex([0xa93a3f, 0x35507f, 0xe0b04a][i - folded]), care);
                b.pop();
            }
        }
        Trade::Pots => {
            let l = [0xa8643c, 0x5b6a88, 0x8a6a3c, 0x4d7a6a, 0xb8553c, 0xd8c8a8];
            for i in 0..18 {
                let (c, row) = (i % 6, i / 6);
                let k = [0.135, 0.105, 0.10][row];
                b.push(Mat4::trs(v3(-1.25 + c as f32 * 0.50 + row as f32 * 0.05, 0.014, -0.36 + row as f32 * 0.36), Quat::axis(Vec3::Y, r.f() * TAU), Vec3::ONE));
                pot(&mut b, i * 7 + row, k * r.range(0.92, 1.08), hex(l[(i * 5 + row) % 6]), care);
                b.pop();
            }
        }
        Trade::Flasks => {
            for i in 0..15 {
                b.push(Mat4::trs(v3(-1.2 + (i % 5) as f32 * 0.6 + (i / 5) as f32 * 0.09, 0.014, -0.34 + (i / 5) as f32 * 0.33), Quat::ID, Vec3::ONE));
                flask(&mut b, 0.11 * r.range(0.85, 1.15), hex([0xc8504a, 0x5b8fc4, 0x7fae58, 0x9a6fb5, 0xd9a441][(i * 2) % 5]), care);
                b.pop();
            }
        }
        Trade::Flowers => {
            let l = [0xd9737c, 0xe8b44c, 0xb7a0d0, 0xefe6d2, 0xe7a3ad, 0xc8504a, 0x8ab4e8];
            for i in 0..14 {
                let (c, row) = (i % 7, i / 7);
                b.push(Mat4::trs(v3(-1.29 + c as f32 * 0.43, 0.014, -0.27 + row as f32 * 0.50 + 0.04 * (c % 2) as f32), Quat::axis(Vec3::Y, r.f() * TAU), Vec3::ONE));
                let pot = [(0.075, 0.0), (0.105, 0.15), (0.115, 0.15), (0.115, 0.175), (0.095, 0.175), (0.09, 0.15), (0.0, 0.14)];
                b.next().lathe(Vec3::ZERO, &pot, pick(care, [7, 14, 32]), hex(0xb0633f).lit(r.range(0.9, 1.1)), mat::PEEL);
                b.push(Mat4::trs(v3(0., 0.20, 0.), Quat::ID, Vec3::ONE * r.range(1.05, 1.30)));
                blossoms(&mut b, hex(l[(i * 3 + row) % 7]), r.f() * 9.0, care);
                b.pop();
                b.pop();
            }
        }
        Trade::Stew => {
            for (x, z, k) in [(-1.15, -0.10, 0.23), (-0.55, -0.18, 0.19)] {
                b.push(Mat4::trs(v3(x, 0.014, z), Quat::axis(Vec3::Y, x), Vec3::ONE));
                pot(&mut b, 0, k, hex(0x4a4048), care);
                b.pop();
            }
            for i in 0..7 {
                b.push(Mat4::trs(v3(-0.05 + (i % 4) as f32 * 0.32 + (i / 4) as f32 * 0.12, 0.014, 0.30 - (i / 4) as f32 * 0.34), Quat::axis(Vec3::Y, r.f() * TAU), Vec3::ONE));
                stew(&mut b, 0.115, r.f() * 9.0, care);
                b.pop();
            }
            for i in 0..3 {
                b.push(Mat4::trs(v3(0.35 + i as f32 * 0.24, 0.014, -0.40), Quat::axis(Vec3::Y, 1.4 + r.range(-0.2, 0.2)), Vec3::ONE));
                bread(&mut b, 0, 0.13, r.f() * 9.0, care);
                b.pop();
            }
            for i in 0..4 {
                b.push(Mat4::trs(v3(1.22 + (i % 2) as f32 * 0.16, 0.014, -0.30 + (i / 2) as f32 * 0.17), Quat::axis(Vec3::Y, r.f() * TAU), Vec3::ONE));
                pot(&mut b, 3, 0.10, hex(0x8a6a4c), care);
                b.pop();
            }
        }
        Trade::Larder => {
            // greens and roots in boxes, and bread, cheese, eggs and something warm beside them
            for (k, x) in [(0, -1.24), (1, -0.64)] {
                b.push(Mat4::trs(v3(x, 0.10, 0.02), Quat::axis(v3(1., 0., 0.), 0.17), Vec3::ONE));
                crate_(&mut b, 0.56, 0.78, 0.13);
                for i in 0..9 {
                    let p = v3((i % 3) as f32 * 0.155 - 0.155, 0.035 + 0.02 * (i % 2) as f32, (i / 3) as f32 * 0.21 - 0.21);
                    b.push(Mat4::trs(p, Quat::axis(Vec3::Y, if k == 0 { r.range(-0.15, 0.15) } else { r.f() * TAU }), Vec3::ONE));
                    vegetable(&mut b, k, if k == 0 { 0.066 } else { 0.074 }, r.f() * 10.0, care);
                    b.pop();
                }
                b.pop();
            }
            for i in 0..4 {
                b.push(Mat4::trs(v3(-0.18 + i as f32 * 0.215, 0.014, -0.18), Quat::axis(Vec3::Y, r.range(-0.08, 0.08)), Vec3::ONE));
                bread(&mut b, 0, 0.135, r.f() * 9.0, care);
                b.pop();
            }
            for i in 0..3 {
                b.push(Mat4::trs(v3(-0.16 + i as f32 * 0.27, 0.014, 0.36), Quat::axis(Vec3::Y, r.f() * TAU), Vec3::ONE));
                stew(&mut b, 0.105, r.f() * 9.0, care);
                b.pop();
            }
            for (x, y, z, sort, k) in [(0.93, 0.0, -0.28, 0, 0.21), (0.93, 0.13, -0.28, 0, 0.18), (1.32, 0.0, -0.30, 4, 0.175), (0.76, 0.0, 0.34, 1, 0.22), (1.12, 0.0, 0.30, 2, 0.11), (1.30, 0.0, 0.34, 3, 0.11), (1.40, 0.0, 0.12, 3, 0.11)] {
                b.push(Mat4::trs(v3(x, 0.014 + y, z), Quat::axis(Vec3::Y, 0.4 + x), Vec3::ONE));
                dairy(&mut b, sort, k, x * 0.31, care);
                b.pop();
            }
        }
        Trade::Arms => {}
    }
    b
}

/// Something to eat or drink in a hand. It stands along y with the grip at nought, and the end that goes to the mouth is up.
pub struct Held {
    pub mesh: Builder,
    /// How thick it is where the fingers close.
    pub handle: f32,
    /// How far up the mouth is, and how far from the middle the lips are: they go to the rim of a mug, not to its foam.
    pub top: f32,
    pub rim: f32,
}
pub fn held(name: &str, care: Care) -> Option<Held> {
    let mut b = Builder::new();
    let set = |b: &mut Builder, p: Vec3, q: Quat| { b.push(Mat4::trs(p, q, Vec3::ONE)); };
    let lying = Quat::axis(v3(1., 0., 0.), -PI * 0.5);
    let sides = pick(care, [8, 20, 44]);
    let (handle, top, rim) = match name {
        "apple" | "pear" | "orange" | "plum" | "grapes" => {
            let k = ["apple", "pear", "orange", "plum", "grapes"].iter().position(|n| *n == name).unwrap_or(0);
            let r = [0.040, 0.036, 0.040, 0.030, 0.028][k];
            if k == 4 {
                // held by its stalk, the grapes hanging up towards the mouth
                set(&mut b, v3(0., 0.065, -r * 0.8), Quat::axis(v3(1., 0., 0.), PI * 0.5));
            } else {
                set(&mut b, v3(0., -r * 0.90, 0.), Quat::ID);
            }
            fruit(&mut b, [0, 2, 3, 4, 5][k], r, 1.3, care);
            b.pop();
            [(0.036, 0.034, 0.0), (0.034, 0.046, 0.0), (0.036, 0.034, 0.0), (0.028, 0.026, 0.0), (0.012, 0.105, 0.0)][k]
        }
        "carrot" => {
            set(&mut b, v3(0., -0.030, 0.0), lying);
            vegetable(&mut b, 0, 0.042, 1.0, care);
            b.pop();
            (0.017, 0.080, 0.0)
        }
        "cabbage" | "onion" => {
            let r = if name == "onion" { 0.036 } else { 0.052 };
            set(&mut b, v3(0., -r * 0.9, 0.), Quat::ID);
            vegetable(&mut b, if name == "onion" { 3 } else { 2 }, r, 1.0, care);
            b.pop();
            (0.036, r * 0.9, 0.0)
        }
        "bread" => {
            set(&mut b, v3(0., 0.030, -0.034), lying);
            bread(&mut b, 0, 0.078, 1.0, care);
            b.pop();
            (0.034, 0.115, 0.0)
        }
        "cheese" => {
            // the point of the wedge goes first
            set(&mut b, v3(0., 0.10, -0.030), Quat::axis(v3(1., 0., 0.), PI * 0.5));
            dairy(&mut b, 1, 0.125, 0.3, care);
            b.pop();
            (0.032, 0.095, 0.0)
        }
        "slice" => {
            // a piece of pie: crust in the hand, the tip at the mouth
            let (a, l, h) = (0.42f32, 0.15f32, 0.036f32);
            let p = |t: f32, d: f32, y: f32| v3((t * a).sin() * d, 0.105 - (t * a).cos() * d, y);
            let n = pick(care, [2, 5, 12]);
            for i in 0..n {
                let (u, v) = (i as f32 / n as f32 * 2.0 - 1.0, (i + 1) as f32 / n as f32 * 2.0 - 1.0);
                b.next();
                b.part = 11;
                b.tri([p(0., 0., h), p(u, l, h), p(v, l, h)], hex(0xc98a48), mat::CRUST);
                b.tri([p(v, l, 0.), p(u, l, 0.), p(0., 0., 0.)], hex(0xb87a3c), mat::CRUST);
                b.part = 60;
                b.next().tube(&[(p(u, l, h * 0.6), h * 0.42, hex(0xb87434)), (p(v, l, h * 0.6), h * 0.42, hex(0xb87434))], pick(care, [4, 7, 14]), mat::CRUST);
            }
            for t in [-1.0f32, 1.0] {
                let q = [p(t, 0., 0.), p(t, l, 0.), p(t, l, h), p(t, 0., h)];
                let q = if t > 0.0 { [q[3], q[2], q[1], q[0]] } else { q };
                b.next().quad(q, hex(0x8a3f3a), mat::FRUIT);
                b.quad([q[3], q[2], q[1], q[0]], hex(0x8a3f3a), mat::FRUIT);
            }
            (0.024, 0.100, 0.0)
        }
        "fish" => {
            b.next().bar(v3(0., -0.10, 0.), v3(0., 0.20, 0.), 0.006, 0.004, pick(care, [4, 7, 14]), hex(0xa07a50), mat::WOOD);
            set(&mut b, v3(0., 0.115, -0.016), lying);
            fish(&mut b, 1, 0.21, 1.0, care);
            b.pop();
            (0.012, 0.195, 0.0)
        }
        "meat" => {
            b.next().lathe(Vec3::ZERO, &[(0.0, -0.066), (0.015, -0.062), (0.017, -0.046), (0.010, -0.034), (0.011, 0.045)], pick(care, [5, 10, 22]), hex(0xeee2cc), mat::PEEL);
            let n = pick(care, [5, 11, 22]);
            let prof = arc(n, |a| (a.sin().max(0.0).powf(0.85) * 0.043 * (0.72 + 0.28 * ease(0.1, 0.65, a / PI)), 0.095 - a.cos() * 0.070));
            turned(&mut b, &prof, sides, mat::CRUST, |t, a| hex(0xa0562c).mix(hex(0x5e2c18), (0.5 + 0.5 * (a * 3.0 + t * 9.0).sin()) * 0.6), None);
            (0.013, 0.155, 0.0)
        }
        "skewer" => {
            b.next().bar(v3(0., -0.10, 0.), v3(0., 0.225, 0.), 0.0045, 0.003, pick(care, [4, 6, 12]), hex(0xa07a50), mat::WOOD);
            for i in 0..5 {
                let c = [hex(0x8a4a2c), hex(0xd9a441), hex(0x9a5a34), hex(0xb8452f), hex(0x8a4a2c)][i];
                b.next().ball(v3(0., 0.055 + i as f32 * 0.036, 0.), v3(0.024, 0.017, 0.022), c, mat::CRUST, pick(care, [4, 8, 16]));
            }
            (0.012, 0.205, 0.0)
        }
        "egg" | "dumpling" | "riceball" => {
            let c = [("egg", 0xf3e6cf), ("dumpling", 0xf0e6d8), ("riceball", 0xf7f3ea)].iter().find(|n| n.0 == name).map_or(hex(0xffffff), |n| hex(n.1));
            b.next().ball(Vec3::ZERO, v3(0.030, 0.036, 0.030), c, mat::PEEL, pick(care, [5, 10, 20]));
            if name == "riceball" {
                b.next().lathe(Vec3::ZERO, &[(0.0315, -0.018), (0.0325, 0.0), (0.0315, 0.012)], sides, hex(0x2f3a34), mat::CLOTH);
            }
            (0.028, 0.030, 0.0)
        }
        "leaf" => {
            for i in 0..5 {
                let a = i as f32 * 1.26;
                leaf(&mut b, v3(0., 0.01, 0.), a, 0.085, 0.022, hex(0x5f9a4a).lit(0.85 + 0.08 * i as f32), care.max(1));
            }
            b.next().bar(v3(0., -0.06, 0.), v3(0., 0.015, 0.), 0.005, 0.004, 6, hex(0x5b8a48), mat::PLAIN);
            (0.012, 0.045, 0.0)
        }
        "bowl" => {
            // cupped from below; one drinks from the edge
            let c = hex(0xa8643c);
            turned(&mut b, &[(0.0, -0.036), (0.030, -0.036), (0.034, -0.026), (0.052, 0.004), (0.061, 0.034), (0.063, 0.038), (0.058, 0.037), (0.045, 0.010), (0.0, 0.0)], sides, mat::GLAZE, |t, _| if (0.80..0.90).contains(&t) { hex(0xe8d8b8) } else { c }, None);
            b.next().lathe(v3(0., 0.021, 0.), &[(0.053, 0.0), (0.0, 0.001)], sides, Rgb(255, 255, 255), mat::GILL);
            (0.040, 0.038, 0.060)
        }
        "mug" => {
            // staves held together by two hoops
            let staves = 10.0;
            turned(&mut b, &[(0.0, -0.050), (0.036, -0.050), (0.0385, -0.045), (0.0375, 0.0), (0.0385, 0.046), (0.0365, 0.050), (0.0335, 0.048), (0.0325, 0.030)], pick(care, [10, 20, 60]), mat::WOOD, |_, a| hex(0x9a6a40).lit(0.88 + 0.16 * ((a / TAU * staves).floor() * 2.4).sin().abs()), Some((staves, 0.22)));
            for y in [-0.034, 0.030] {
                b.next().lathe(v3(0., y, 0.), &[(0.0385, -0.006), (0.0402, -0.005), (0.0402, 0.005), (0.0385, 0.006)], sides, hex(0x5a545e), mat::METAL);
            }
            // the ear points away from the palm
            let n = pick(care, [4, 9, 18]);
            let ear: Vec<(Vec3, f32, Rgb)> = (0..=n).map(|i| i as f32 / n as f32 * PI).map(|a| (v3(-0.037 - a.sin() * 0.030, a.cos() * 0.030, 0.), 0.0055, hex(0x7a5236))).collect();
            b.next().tube(&ear, pick(care, [4, 7, 14]), mat::WOOD);
            // drink, with foam on it
            b.next().lathe(v3(0., 0.040, 0.), &[(0.0335, 0.0), (0.0, 0.002)], sides, hex(0xf2e8cf), mat::PEEL);
            for i in 0..pick(care, [0, 7, 16]) {
                let a = i as f32 * 2.39996;
                let d = 0.026 * (i as f32 / 16.0).sqrt();
                b.next().ball(v3(a.sin() * d, 0.041, a.cos() * d), v3(0.008, 0.005, 0.008), hex(0xfbf4e4), mat::PEEL, pick(care, [3, 5, 9]));
            }
            (0.0395, 0.050, 0.0365)
        }
        "jug" => {
            turned(&mut b, &[(0.0, -0.072), (0.034, -0.072), (0.044, -0.050), (0.043, -0.020), (0.029, 0.018), (0.024, 0.042), (0.031, 0.062), (0.028, 0.060), (0.021, 0.040)], sides, mat::GLAZE, |t, _| if (0.55..0.60).contains(&t) { hex(0x5b8fc4) } else { hex(0xe0d6c4) }, None);
            (0.027, 0.062, 0.030)
        }
        "mushroom" => {
            set(&mut b, v3(0., -0.030, 0.), Quat::ID);
            vegetable(&mut b, 5, 0.040, 1.0, care);
            b.pop();
            (0.016, 0.034, 0.0)
        }
        "waterskin" => {
            turned(&mut b, &[(0.0, -0.170), (0.030, -0.166), (0.058, -0.135), (0.062, -0.095), (0.044, -0.050), (0.017, -0.022), (0.013, 0.014), (0.016, 0.018), (0.016, 0.030), (0.010, 0.030)], sides, mat::CLOTH, |t, _| if t > 0.88 { hex(0xe6dcc4) } else { hex(0x7a5236).lit(0.86 + 0.2 * t) }, Some((2.0, 0.18)));
            for y in [-0.024, -0.016] {
                b.next().lathe(v3(0., y, 0.), &[(0.017, -0.003), (0.0215, 0.0), (0.017, 0.003)], sides, hex(0x3a2d33), mat::CLOTH);
            }
            (0.016, 0.030, 0.011)
        }
        "bottle" => {
            turned(&mut b, &[(0.0, -0.110), (0.030, -0.110), (0.046, -0.092), (0.048, -0.066), (0.034, -0.036), (0.016, -0.018), (0.014, 0.018), (0.018, 0.022), (0.017, 0.030), (0.011, 0.030), (0.010, 0.012)], sides, mat::GLAZE, |t, _| if t < 0.52 { Rgb(255, 255, 255) } else { hex(0xc9d8d4) }, None);
            (0.016, 0.030, 0.012)
        }
        _ => return None,
    };
    Some(Held { mesh: b, handle, top, rim })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A stall is one of many things in sight. Nobody should have to pay for grapes with their frame rate.
    #[test]
    fn stalls_and_flowers_stay_affordable() {
        for trade in [Trade::Fruit, Trade::Greens, Trade::Fish, Trade::Bread, Trade::Cheese, Trade::Cloth, Trade::Pots, Trade::Flasks, Trade::Leather, Trade::Flowers, Trade::Stew, Trade::Larder] {
            let n = [0, 1, 2].map(|care| stall(trade, 7, care).idx.len() / 3);
            println!("{trade:?} {n:?}");
            assert!(n[0] < 13_000 && n[1] < 48_000 && n[2] < 260_000, "{trade:?} has {n:?} triangles");
        }
        let n = [0, 1, 2].map(|care| {
            let mut b = Builder::new();
            blossoms(&mut b, hex(0xd9737c), 1.0, care);
            b.idx.len() / 3
        });
        println!("blossoms {n:?}");
        assert!(n[0] < 90 && n[1] < 900);
        for name in ["apple", "pear", "orange", "plum", "grapes", "carrot", "cabbage", "onion", "bread", "cheese", "slice", "fish", "meat", "skewer", "egg", "dumpling", "riceball", "leaf", "bowl", "mug", "jug", "mushroom", "waterskin", "bottle"] {
            let h = held(name, 1).unwrap_or_else(|| panic!("nothing to hold for {name}"));
            assert!(h.handle > 0.005 && h.handle < 0.05 && h.top > 0.0 && h.top < 0.25, "{name}");
            assert!(h.mesh.verts.iter().all(|v| v.pos.len().is_finite() && v.pos.len() < 0.4), "{name} has corners far away");
        }
    }
}
