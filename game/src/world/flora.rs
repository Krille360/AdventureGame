//! Trees, bushes, stones, flowers and grass. The same place always grows the same things.

use super::ground::colour;
use super::map::*;
use ink::mesh::*;
use ink::render::*;
use ink::sculpt::*;
use ink::*;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Broad,
    Pine,
    Silver,
    Acacia,
    Bush,
    Rock,
    Glowcap,
    /// A handful of small stones that can be picked up.
    Pebble,
}
const KINDS: [Kind; 8] = [Kind::Broad, Kind::Pine, Kind::Silver, Kind::Acacia, Kind::Bush, Kind::Rock, Kind::Glowcap, Kind::Pebble];
/// A stone larger than this is a boulder: it stands in the way, and it takes a pickaxe.
pub const BOULDER: f32 = 0.6;

/// Leaves scattered over a few balls. Each leaf is lit as if it were the ball, which gives soft, whole crowns.
/// With `fine` there are more of them, smaller, each with a point and a fold along the middle.
fn crown(b: &mut Builder, balls: &[[f32; 4]], leaves: usize, size: f32, flat: f32, fine: bool, r: &mut Rng) {
    // Let long shoots break up the outline of the clipped leaf masses.
    if leaves >= 300 {
        let shoot = super::built::frontier::model(include_bytes!("../../assets/spray.mesh"), None);
        for &[x,y,z,radius] in balls {
            for i in 0..if fine { 9 } else { 5 } {
                let yaw = i as f32 * 2.4 + x * 3.7 + z;
                let u = (0.32 + 0.19 * (i % 4) as f32).min(0.94);
                let d = Vec3::heading(yaw) * (1.-u*u).sqrt() + Vec3::Y * (flat*u);
                let rot = Quat::axis(Vec3::Y,yaw) * Quat::axis(v3(1.,0.,0.),1.1-u);
                b.push(Mat4::trs(v3(x,y,z) + d*(radius*0.86), rot, Vec3::ONE * radius * 0.9));
                b.append(&shoot.verts,&shoot.idx);
                b.pop();
            }
        }
    }
    let total: f32 = balls.iter().map(|q| q[3] * q[3]).sum();
    let (leaves, size) = if fine { (leaves * 13 / 5, size * 0.66) } else { (leaves, size) };
    b.next();
    for q in balls {
        let c = v3(q[0], q[1], q[2]);
        // a darker core, so that no sky shows through
        let core = if fine { 0.74 } else { 0.80 };
        b.ball(c, v3(q[3] * core, q[3] * core * flat, q[3] * core), hex(if fine { 0x565656 } else { 0x6a6a6a }), mat::LEAVES, if fine { 9 } else if leaves < 300 { 3 } else { 5 });
        for _ in 0..(leaves as f32 * q[3] * q[3] / total) as usize {
            let (u, a) = (r.range(-0.75, 1.0), r.f() * TAU);
            let k = (1.0 - u * u).sqrt();
            let n = v3(a.cos() * k, u, a.sin() * k);
            let p = c + v3(n.x, n.y * flat, n.z) * (q[3] * r.range(if fine { 0.74 } else { 0.82 }, 1.04));
            if balls.iter().any(|o| o != q && (p - v3(o[0], o[1], o[2])).len() < o[3] * 0.72) {
                continue;
            }
            let tilt = (n + v3(r.range(-0.5, 0.5), r.range(-0.7, 0.2), r.range(-0.5, 0.5))).norm();
            let side = tilt.cross(v3(0.13, 1.0, 0.09)).norm();
            let down = side.cross(tilt);
            let s = size * r.range(0.75, 1.25);
            // deep inside the crown it is darker
            let inside = if fine { 0.90 + 0.12 * ease(0.74, 1.0, ((p - c).len() / q[3]).min(1.0)) } else { 1.0 };
            let tone = Rgb(134, 132, 118).lit((0.69 + 0.43 * (u * 0.5 + 0.5) + r.range(-0.07, 0.07)) * inside);
            let vein = (n * 0.72 + tilt * 0.28).norm();
            let i = b.verts.len() as u32;
            if fine {
                // turned around its own stalk, so that no two hang alike
                let g = r.range(-0.7, 0.7);
                let (side, down) = (side * g.cos() + down * g.sin(), down * g.cos() - side * g.sin());
                for (x, y, up) in [(0.0f32, 0.95f32, 0.0f32), (0.46, 0.38, 0.0), (0.50, -0.30, 0.0), (0.0, -1.30, -0.22), (-0.50, -0.30, 0.0), (-0.46, 0.38, 0.0), (0.0, 0.02, 0.10)] {
                    let normal = (vein + side * (x * 0.55)).norm();
                    let fold = tilt * (s * (0.22 * x.abs() - up));
                    b.verts.push(vert(p + side * (x * s) + down * (y * s) - fold, normal, tone.lit(1.0 - y * 0.07 + if x == 0.0 { 0.07 } else { 0.0 }), mat::LEAVES, b.part));
                }
                for k in 0..6 {
                    b.idx.extend([i + 6, i + k, i + (k + 1) % 6]);
                }
                continue;
            }
            for (x, y) in [(0.0, 1.0), (0.62, 0.0), (0.0, -1.15), (-0.62, 0.0)] {
                let normal = (vein + side * (x * 0.31)).norm();
                let fold = tilt * (s * 0.16 * x.abs());
                b.verts.push(vert(p + side * (x * s) + down * (y * s) - fold, normal, tone.lit(1.0 - y * 0.09), mat::LEAVES, b.part));
            }
            b.idx.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
        }
    }
}
/// Clothes the crowns of a modelled tree. They come as clipped masses with flat sides, like something cut out of
/// cardboard: each becomes a dark, rounded core with leaves scattered all over it, lit as if they were the mass itself.
/// Everything else in the model, bark and vines and the long shoots at the edges, stays as it is.
pub(crate) fn leafy(m: Builder, care: usize, leaves: usize, size: f32) -> Builder {
    let key = |p: Vec3| ((p.x * 500.0).round() as i32, (p.y * 500.0).round() as i32, (p.z * 500.0).round() as i32);
    let tris: Vec<[u32; 3]> = m.idx.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
    let green = |t: &[u32; 3]| m.verts[t[0] as usize].colour[3] == mat::LEAVES;
    // what hangs together belongs to one mass
    let mut at: HashMap<(i32, i32, i32), usize> = HashMap::new();
    let mut up: Vec<usize> = Vec::new();
    fn top(up: &mut [usize], mut i: usize) -> usize {
        while up[i] != i {
            up[i] = up[up[i]];
            i = up[i];
        }
        i
    }
    for t in tris.iter().filter(|t| green(t)) {
        let c = t.map(|i| {
            let n = at.len();
            *at.entry(key(m.verts[i as usize].pos)).or_insert_with(|| {
                up.push(n);
                n
            })
        });
        let a = top(&mut up, c[0]);
        for i in &c[1..] {
            let b = top(&mut up, *i);
            up[b] = a;
        }
    }
    let mut masses: HashMap<usize, Vec<[u32; 3]>> = HashMap::new();
    let mut o = Builder::new();
    for t in &tris {
        if green(t) {
            let k = top(&mut up, at[&key(m.verts[t[0] as usize].pos)]);
            masses.entry(k).or_default().push(*t);
        }
    }
    // a mass is closed all round; ferns and shoots have edges
    masses.retain(|_, l| {
        let mut edges: HashMap<_, usize> = HashMap::new();
        for t in l.iter() {
            for k in 0..3 {
                let (a, b) = (key(m.verts[t[k] as usize].pos), key(m.verts[t[(k + 1) % 3] as usize].pos));
                *edges.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
        l.len() >= 16 && edges.values().filter(|n| **n == 2).count() * 10 >= edges.len() * 9
    });
    let mut keep = vec![u32::MAX; m.verts.len()];
    for t in &tris {
        if green(t) && masses.contains_key(&top(&mut up, at[&key(m.verts[t[0] as usize].pos)])) {
            continue;
        }
        for i in t {
            if keep[*i as usize] == u32::MAX {
                keep[*i as usize] = o.verts.len() as u32;
                o.verts.push(m.verts[*i as usize]);
            }
            o.idx.push(keep[*i as usize]);
        }
    }
    // in the same order every time, whatever the table thinks
    let mut masses: Vec<Vec<[u32; 3]>> = masses.into_values().collect();
    let p = |i: u32| m.verts[i as usize].pos;
    let mids: Vec<(Vec3, Vec3)> = masses.iter().map(|l| {
        let (lo, hi) = l.iter().flatten().fold((Vec3::ONE * 1e9, Vec3::ONE * -1e9), |(a, b), i| (a.min(p(*i)), b.max(p(*i))));
        ((lo + hi) * 0.5, (hi - lo) * 0.5)
    }).collect();
    let mut order: Vec<usize> = (0..masses.len()).collect();
    order.sort_by_key(|&i| key(mids[i].0));
    let area = |t: &[u32; 3]| (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).len() * 0.5;
    let total: f32 = masses.iter().flatten().map(area).sum();
    let mut r = Rng::new(4711 + leaves as u32);
    o.part = m.part;
    o.next();
    for k in order {
        let l = std::mem::take(&mut masses[k]);
        let (c, half) = mids[k];
        // round where the model has corners
        let round = |q: Vec3| v3((q.x - c.x) / half.x.max(0.05), (q.y - c.y) / half.y.max(0.05), (q.z - c.z) / half.z.max(0.05));
        let normal = |q: Vec3| { let u = round(q); v3(u.x / half.x, u.y / half.y, u.z / half.z).norm() };
        let mean = l.iter().fold([0.0f32; 3], |s, t| { let q = m.verts[t[0] as usize].colour; [s[0] + q[0] as f32, s[1] + q[1] as f32, s[2] + q[2] as f32] }).map(|v| (v / l.len() as f32) as u8);
        let mean = Rgb(mean[0], mean[1], mean[2]);
        let core = [0.93, 0.90, 0.88][care];
        for t in &l {
            for i in t {
                let q = p(*i);
                let u = round(q);
                o.idx.push(o.verts.len() as u32);
                o.verts.push(vert(c + (q - c) * core, normal(q), mean.lit([0.76, 0.66, 0.60][care] + 0.16 * u.y), mat::LEAVES, o.part));
            }
        }
        for t in &l {
            let want = leaves as f32 * area(t) / total;
            for _ in 0..(want + r.f()) as usize {
                let (mut a, mut b) = (r.f(), r.f());
                if a + b > 1.0 {
                    (a, b) = (1.0 - a, 1.0 - b);
                }
                let q = p(t[0]) + (p(t[1]) - p(t[0])) * a + (p(t[2]) - p(t[0])) * b;
                let q = c + (q - c) * r.range(0.90, 1.05);
                if mids.iter().enumerate().any(|(j, (d, h))| j != k && v3((q.x - d.x) / h.x, (q.y - d.y) / h.y, (q.z - d.z) / h.z).len() < 0.78) {
                    continue;
                }
                let n = normal(q);
                let u = round(q).y.clamp(-1.0, 1.0);
                let tilt = (n + v3(r.range(-0.5, 0.5), r.range(-0.7, 0.2), r.range(-0.5, 0.5))).norm();
                let side = tilt.cross(v3(0.13, 1.0, 0.09)).norm();
                let down = side.cross(tilt);
                let g = r.range(-0.6, 0.6);
                let (side, down) = (side * g.cos() + down * g.sin(), down * g.cos() - side * g.sin());
                let s = size * r.range(0.72, 1.28);
                let tone = mean.lit(0.76 + 0.40 * (u * 0.5 + 0.5) + r.range(-0.08, 0.08));
                let vein = (n * 0.72 + tilt * 0.28).norm();
                let i = o.verts.len() as u32;
                let ring: &[(f32, f32, f32)] = if care > 1 {
                    &[(0.0, 0.95, 0.0), (0.46, 0.38, 0.0), (0.50, -0.30, 0.0), (0.0, -1.30, -0.22), (-0.50, -0.30, 0.0), (-0.46, 0.38, 0.0), (0.0, 0.02, 0.10)]
                } else {
                    &[(0.0, 1.0, 0.0), (0.62, 0.0, 0.0), (0.0, -1.15, 0.0), (-0.62, 0.0, 0.0)]
                };
                let tip = |&(x, y, z): &(f32, f32, f32)| q + side * (x * s) + down * (y * s) - tilt * (s * (0.20 * x.abs() - z));
                // the tree is as tall from afar, where the leaves are large, as it is close by
                let over = (ring.iter().map(|l| tip(l).y).fold(f32::MIN, f32::max) - c.y - half.y).max(0.0);
                for l in ring {
                    let &(x, y, _) = l;
                    o.verts.push(vert(tip(l) - Vec3::Y * over, (vein + side * (x * 0.4)).norm(), tone.lit(1.0 - y * 0.08), mat::LEAVES, o.part));
                }
                if care > 1 {
                    (0..6).for_each(|k| o.idx.extend([i + 6, i + k, i + (k + 1) % 6]));
                } else {
                    o.idx.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
                }
            }
        }
    }
    o
}
/// Paints what was made in middle grey.
fn paint(l: &mut [Vert], c: Rgb) {
    for v in l {
        let k = v.colour[0] as f32 / 128.0;
        let f = |c: u8| (c as f32 * k).min(255.) as u8;
        v.colour = [f(c.0), f(c.1), f(c.2), v.colour[3]];
    }
}
/// A clipped bush in a garden, with leaves instead of a smooth skin.
pub fn shrub(b: &mut Builder, r: Vec3, c: Rgb, seed: f32) {
    let w = r.x.max(r.z);
    if r.y < w * 0.3 {
        b.ball(Vec3::ZERO, r, c, mat::LEAVES, 14);
        return;
    }
    let mut one = Builder::new();
    let size = (0.055 + 0.030 * w).min(0.16) / w;
    let n = (2.6 / (size * size)).min(5200.0) as usize;
    crown(&mut one, &[[0., 0., 0., 1.0]], n * 5 / 13, size / 0.66, 1.0, true, &mut Rng::new((seed.abs() * 131.0) as u32 | 1));
    paint(&mut one.verts, c);
    b.push(Mat4::trs(Vec3::ZERO, Quat::ID, r));
    b.append(&one.verts, &one.idx);
    b.pop();
}
/// A trunk that stands on its roots: they run out from it as ridges, and the bark is furrowed all the way up.
fn trunk(b: &mut Builder, h: f32, r: f32, c: Rgb, care: usize, seed: f32) {
    let (sides, rings) = ([7, 16, 48][care], [5, 14, 52][care]);
    let sunk = 0.35;
    let at = |a: f32, y: f32| {
        let low = (-y.max(0.0) * 1.94).exp();
        let lobes = (0.5 + 0.5 * (a * 5.0 + seed + 0.58*y + 0.8 * (a * 2.0 + seed).sin()).cos()).powf(1.6);
        let mut d = r * lerp(1.0, 0.52, (y / h).clamp(0.0, 1.0)) + r * low * (0.22 + 1.21 * lobes) + r * 0.5 * (-y).max(0.0);
        if care > 0 {
            d *= 1.0 + 0.030 * (a * 11.0 + 1.6 * (y * 1.7 + a * 2.0).sin()).sin() * (1.0 - low * 0.5);
        }
        if care > 1 {
            d *= 1.0 + 0.020 * (a * 23.0 - 2.1 * (y * 2.9 + a).sin()).sin() + 0.012 * (a * 5.0 + y * 7.0).sin();
        }
        let sway = v3((y * 0.9 + seed).sin() - seed.sin(), 0., (y * 0.7 + seed * 2.0).cos() - (seed * 2.0).cos()) * 0.05;
        v3(a.sin() * d, y, a.cos() * d) + sway
    };
    b.next();
    let base = b.verts.len() as u32;
    for i in 0..=rings {
        // closer together where the roots leave the trunk
        let t = i as f32 / rings as f32;
        let y = t.powf(1.7) * (h + sunk) - sunk;
        for k in 0..=sides {
            let a = k as f32 / sides as f32 * TAU;
            let e = 0.02;
            let n = (at(a + e, y) - at(a - e, y)).cross(at(a, y + e) - at(a, y - e)).norm() * -1.0;
            let n = if n.dot(v3(a.sin(), 0., a.cos())) < 0.0 { n * -1.0 } else { n };
            let furrow = if care > 0 { 0.11 * (a * 11.0 + 1.6 * (y * 1.7 + a * 2.0).sin()).sin() } else { 0.0 };
            // green on the side the weather comes from
            let moss = if care > 0 { 0.55 * ease(0.9, 0.0, y) * ease(-0.1, 0.8, (a - 0.6).cos()) } else { 0.0 };
            let col = c.lit(0.99 + furrow - 0.14 * ease(0.35, 0.0, y)).mix(hex(0x66773a), moss * 0.6);
            b.verts.push(vert(at(a, y), n, col, mat::BARK, b.part));
        }
    }
    let w = sides as u32 + 1;
    for i in 0..rings as u32 {
        for k in 0..sides as u32 {
            let q = base + i * w + k;
            b.idx.extend([q, q + 1, q + w + 1, q, q + w + 1, q + w]);
        }
    }
}
/// Branches from the trunk out into each part of the crown, and twigs from those.
fn branches(b: &mut Builder, from: f32, r: f32, balls: &[[f32; 4]], c: Rgb, care: usize, rng: &mut Rng) {
    if care == 0 {
        return;
    }
    let n = [1, 3, 9][care];
    for q in balls {
        let to = v3(q[0], q[1], q[2]);
        if to.flat() < 0.3 {
            continue;
        }
        let start = v3(0., from + (to.y - from) * 0.35 * rng.f(), 0.);
        let bow = v3(to.x * 0.35, (to.y - start.y) * -0.10, to.z * 0.35);
        let line = |t: f32| start.lerp(to, t) + bow * (t * (1.0 - t) * 1.6);
        let pts: Vec<(Vec3, f32, Rgb)> = (0..=n).map(|i| i as f32 / n as f32).map(|t| (line(t), r * lerp(0.52, 0.14, t), c.lit(0.92))).collect();
        b.next().tube(&pts, [4, 6, 14][care], mat::BARK);
        if care > 1 {
            for k in 0..4 {
                let t = 0.45 + k as f32 * 0.15;
                let p = line(t);
                let d = v3(rng.range(-1., 1.), rng.range(0.2, 1.0), rng.range(-1., 1.)).norm() * (q[3] * 0.75);
                b.next().tube(&[(p, r * 0.17, c.lit(0.9)), (p + d * 0.5 + v3(0., -0.05, 0.), r * 0.11, c.lit(0.9)), (p + d, r * 0.03, c)], 7, mat::BARK);
            }
        }
    }
}
/// `care`: 0 from afar, 1 as usual, 2 for the highest settings and right by it.
fn shape(k: Kind, care: usize) -> Builder {
    let mut b = Builder::new();
    let mut r = Rng::new(31 + k as u32);
    let (near, fine) = (care > 0, care > 1);
    let q = |n: usize| if near { n } else { n / 14 };
    let s = |v: f32| if near { v } else { v * 3.0 };
    match k {
        Kind::Broad => return leafy(super::built::frontier::model(match care {
            0 => include_bytes!("../../assets/oak_far.mesh"),
            1 => include_bytes!("../../assets/oak.mesh"),
            _ => include_bytes!("../../assets/oak_close.mesh"),
        }, None), care, [230, 2600, 5200][care], [0.40, 0.20, 0.155][care]),
        Kind::Glowcap => {
            for (x, z, h, w) in [(0.0, 0.0, 0.30, 0.17), (0.16, 0.08, 0.20, 0.11), (-0.12, 0.12, 0.15, 0.09)] {
                b.next().bar(v3(x, 0., z), v3(x, h, z), 0.035, 0.025, [6, 8, 18][care], hex(0xe6e2ea), mat::PLAIN);
                b.next().lathe(v3(x, h - 0.03, z), &[(w, 0.0), (w * 0.86, w * 0.35), (w * 0.45, w * 0.66), (0.0, w * 0.74)], [10, 14, 32][care], Rgb(150, 150, 150), mat::GLOW);
            }
        }
        Kind::Pine => {
            if near {
                let boughs = super::built::frontier::model(include_bytes!("../../assets/pine_sprigs.mesh"), None);
                b.append(&boughs.verts, &boughs.idx);
            }
            trunk(&mut b, 5.4, 0.25, hex(0x674a40), care, 1.9);
            // boughs in storeys
            let n = [4, 7, 11][care];
            b.next();
            for i in 0..n {
                let t = i as f32 / (n - 1) as f32;
                let (y, rad) = (1.3 + t * 4.6, lerp(1.75, 0.42, t));
                let c = Rgb(128, 128, 128).lit(0.86 + 0.18 * t);
                b.next();
                let m = [7, 13, 15][care];
                for j in 0..m {
                    // each storey is a star of drooping boughs
                    let a0 = j as f32 / m as f32 * TAU + i as f32 * 0.7;
                    let w = PI / m as f32 * 1.25;
                    let p = |a: f32, r: f32, y: f32| v3(a.sin() * r, y, a.cos() * r);
                    let tip = rad * r.range(0.88, 1.12);
                    let top = v3(0., y + rad * 0.95, 0.);
                    let nrm = v3(a0.sin(), 0.75, a0.cos()).norm();
                    let i0 = b.verts.len() as u32;
                    for (v, k) in [(top, 1.06), (p(a0 - w, tip * 0.70, y + rad * 0.16), 0.95), (p(a0, tip, y - rad * 0.14), 1.0), (p(a0 + w, tip * 0.70, y + rad * 0.16), 0.95), (p(a0, tip * 0.35, y - rad * 0.02), 0.55)] {
                        b.verts.push(vert(v, nrm, c.lit(k), mat::LEAVES, b.part));
                    }
                    b.idx.extend([i0, i0 + 1, i0 + 2, i0, i0 + 2, i0 + 3, i0 + 4, i0 + 2, i0 + 1, i0 + 4, i0 + 3, i0 + 2]);
                    if near {
                        // Alternating sprays along each side soften the triangular tiers.
                        let sprays = if fine { 30 } else { 7 };
                        for k in 0..sprays {
                            let side = if k % 2 == 0 { 1. } else { -1. };
                            let t = 0.38 + k as f32 / sprays as f32 * 0.61;
                            let a = a0 + side * w * (1. - t);
                            let root = top.lerp(p(a, tip, y - rad * 0.14), t);
                            let leaf = p(a + side * w * r.range(0.45, 0.80), tip * (t + r.range(0.12, 0.22)), root.y - rad * r.range(0.08, 0.27));
                            let index = b.verts.len() as u32;
                            let cross = p(a + PI * 0.5, if fine { 0.036 } else { 0.081 } * rad, 0.);
                            for (v, light) in [(root - cross, 0.83), (root + cross, 1.03), (leaf, 1.21)] {
                                b.verts.push(vert(v, nrm, c.lit(light), mat::LEAVES, b.part));
                            }
                            b.idx.extend([index, index + 1, index + 2]);
                        }
                    }
                }
            }
        }
        Kind::Silver => return leafy(super::built::frontier::model(match care {
            0 => include_bytes!("../../assets/canopy.mesh"),
            1 => include_bytes!("../../assets/rainforest.mesh"),
            _ => include_bytes!("../../assets/rainforest_close.mesh"),
        }, None), care, [320, 3400, 6400][care], [0.80, 0.40, 0.31][care]),
        Kind::Acacia => {
            if near {
                let forks = leafy(super::built::frontier::model(include_bytes!("../../assets/acacia_forks.mesh"), None), care, [0, 500, 1100][care], [0.0, 0.15, 0.10][care]);
                b.append(&forks.verts, &forks.idx);
            }
            let l = [[0., 4.9, 0., 1.9], [1.7, 4.7, 0.4, 1.4], [-1.6, 4.75, -0.5, 1.5], [0.3, 4.7, -1.6, 1.3], [-0.4, 4.75, 1.6, 1.3]];
            trunk(&mut b, 4.8, 0.25, hex(0x7a5540), care, 4.1);
            branches(&mut b, 2.9, 0.26, &l, hex(0x7a5540), care, &mut r);
            crown(&mut b, &l, q(2000), s(0.150), 0.42, fine, &mut r);
        }
        Kind::Bush => crown(&mut b, &[[0., 0.5, 0., 0.75], [0.6, 0.38, 0.2, 0.52], [-0.5, 0.42, -0.3, 0.58]], q(620), s(0.105), 0.9, fine, &mut r),
        Kind::Pebble => {
            // a few round ones that the rain has washed together
            for i in 0..7 {
                let a = i as f32 * 2.4;
                let d = 0.05 + 0.085 * (i as f32).sqrt();
                let k = [0.115, 0.095, 0.075, 0.085, 0.06, 0.05, 0.045][i];
                let c = v3(a.sin() * d, k * 0.42, a.cos() * d);
                let tone = Rgb(128, 128, 128).lit(r.range(0.82, 1.16));
                let (n, turn) = ([4, 9, 18][care], r.range(0.0, TAU));
                b.next().push(Mat4::trs(c, Quat::euler(v3(r.range(-0.25, 0.25), turn, r.range(-0.25, 0.25))), Vec3::ONE));
                b.ball(Vec3::ZERO, v3(k * r.range(0.95, 1.25), k * r.range(0.55, 0.72), k * r.range(0.8, 1.0)), tone, mat::ROCK, n);
                b.pop();
            }
        }
        Kind::Rock => {
            let f = |p: Vec3| {
                let n = |k: f32, a: f32| ((p.x * k + a).sin() + (p.y * k * 1.3 + a * 2.0).sin() + (p.z * k * 0.9 + a * 3.0).sin()) * 0.05;
                let e = egg(p, v3(0., 0.05, 0.), v3(1.0, 0.72, 0.92));
                // a few flat faces, as if it had been split
                let cut_ = [v3(0.7, 0.6, 0.2), v3(-0.5, 0.7, 0.5), v3(0.1, 0.5, -0.8), v3(-0.8, 0.1, -0.4), v3(0.4, 0.2, 0.9), v3(0.0, 1.0, 0.1)].iter().fold(e, |a, d| cut(a, p.dot(d.norm()) - 0.66, 0.10));
                // weathered: ledges and hollows that only show from close by
                let worn = if fine { ((p.y * 17.0 + (p.x * 4.0).sin() + (p.z * 5.0).sin()).sin().max(0.0)) * 0.012 + ((p.x * 13.0 + p.y * 5.0).sin() * (p.z * 11.0 - p.y * 7.0).sin()) * 0.014 } else { 0.0 };
                cut_ + n(3.1, 0.4) * 0.35 + worn
            };
            let s = carve(f, v3(-1.3, -0.9, -1.3), v3(1.3, 1.1, 1.3), [0.28, 0.10, 0.042][care]);
            let v: Vec<Vert> = s.pos.iter().zip(&s.normal).map(|(p, n)| vert(*p, *n, Rgb(128, 128, 128).lit(0.86 + 0.20 * ease(-0.2, 0.8, n.y)), mat::ROCK, 3)).collect();
            b.append(&v, &s.idx);
        }
    }
    b
}
/// A tuft of grass, or a flower.
fn tuft(flower: bool, ultra: bool) -> Builder {
    let mut b = Builder::new();
    if !flower {
        let seed = super::built::frontier::model(include_bytes!("../../assets/awns.mesh"), None);
        b.append(&seed.verts, &seed.idx);
    }
    let mut r = Rng::new(77);
    let n = if flower { 3 } else if ultra { 13 } else { 9 };
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU + r.f();
        let d = r.range(0.02, 0.20);
        let o = v3(a.sin() * d, 0., a.cos() * d);
        let h = r.range(0.24, 0.48) * if flower { 0.85 } else { 1.0 };
        let lean = v3(a.sin(), 0., a.cos()) * r.range(0.055, 0.22);
        let side = v3(a.cos(), 0., -a.sin()) * if flower { 0.010 } else { 0.021 };
        let i0 = b.verts.len() as u32;
        let green = |k: f32| if flower { hex(0x6a9a4a).lit(k) } else { Rgb(128, 128, 128).lit(k) };
        if ultra {
            let width = side * r.range(0.42, 0.9);
            let tint = r.range(0.86, 1.13);
            let curl = side * r.range(-2., 2.);
            for j in 0..=4 {
                let t = j as f32 * 0.25;
                let centre = o + Vec3::Y * (h*t) + lean*(1.4*t*t) + curl*(t*t*t);
                let blade = width * (1.0 - t.powf(1.6)).max(0.012);
                for sign in [-1.0,1.0] {
                    let normal = (Vec3::Y - lean * (t*3.2) + side*(sign*9.)).norm();
                    b.verts.push(vert(centre+blade*sign, normal, green(tint*(0.62+0.65*t)), mat::LEAVES, 0));
                }
                if j > 0 {
                    let a = i0 + (j-1)*2;
                    b.idx.extend([a,a+1,a+2,a+2,a+1,a+3]);
                }
            }
            continue;
        }
        let stem = if flower { mat::CLOTH } else { mat::LEAVES };
        for (p, k) in [(o - side, 0.63), (o + side, 0.63), (o + lean * 0.4 - side * 0.8 + v3(0., h * 0.55, 0.), 1.0), (o + lean * 0.4 + side * 0.8 + v3(0., h * 0.55, 0.), 1.0), (o + lean + v3(0., h, 0.), 1.16)] {
            let normal = (Vec3::Y - lean * (k * 2.7) + (p - o) * 0.45).norm();
            b.verts.push(vert(p, normal, green(k), stem, 0));
        }
        b.idx.extend([i0, i0 + 1, i0 + 2, i0 + 2, i0 + 1, i0 + 3, i0 + 2, i0 + 3, i0 + 4]);
        if flower {
            let c = o + lean + v3(0., h, 0.);
            for j in 0..5 {
                let g = j as f32 / 5.0 * TAU;
                let k = b.verts.len() as u32;
                let e = |g: f32, d: f32, y: f32| c + v3(g.sin() * d, y, g.cos() * d);
                for p in [c, e(g - 0.5, 0.040, 0.012), e(g, 0.062, 0.018), e(g + 0.5, 0.040, 0.012)] {
                    b.verts.push(vert(p, Vec3::Y, Rgb(128, 128, 128), mat::LEAVES, 0));
                }
                b.idx.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
            }
            b.ball(c + v3(0., 0.012, 0.), Vec3::ONE * 0.016, hex(0xf2c94e), mat::CLOTH, 3);
        }
    }
    b
}

#[derive(Clone, Copy)]
struct Plant {
    origin: Vec3,
    kind: Kind,
    at: Inst,
    /// How often it has been picked from.
    picks: u32,
    /// The day it was last picked or cut, and whether it is gone.
    day: f64,
    gone: bool,
}
/// Something that grows within reach.
#[derive(Clone, Copy)]
pub struct Grown {
    pub key: (i32, i32),
    pub n: usize,
    pub kind: Kind,
    pub pos: Vec3,
    pub size: f32,
    pub picks: u32,
    pub day: f64,
}
/// How wide something is that one cannot walk through.
fn girth(kind: Kind, size: f32) -> f32 {
    match kind {
        Kind::Rock if size > BOULDER => size * 0.92,
        Kind::Rock | Kind::Bush | Kind::Glowcap | Kind::Pebble => 0.0,
        Kind::Silver => 0.5,
        _ => 0.36,
    }
}
/// Where a palisade is: its middle, how far out, where on the circle it begins, as a part of it, and how much there is of it.
struct Belt {
    c: [f32; 2],
    r: f32,
    from: f32,
    done: f32,
}
impl Belt {
    fn has(&self, x: f32, z: f32, girth: f32) -> bool {
        let (dx, dz) = (x - self.c[0], z - self.c[1]);
        (dx.hypot(dz) - self.r).abs() < girth + 1.6 && (dx.atan2(dz) / TAU - self.from).rem_euclid(1.0) <= self.done
    }
}
/// Whether something that would grow there stands on ground where people build houses.
fn cleared(kind: Kind, size: f32, x: f32, z: f32) -> bool {
    lore::sites::gap(x, z) < match kind { Kind::Bush => 0.8 * size, Kind::Rock | Kind::Pebble | Kind::Glowcap => 0.3 + 0.9 * size.min(4.0) * (kind == Kind::Rock) as u8 as f32, k => girth(k, size) + 0.6 }
}
fn tint(c: Rgb) -> [u8; 4] {
    // half strength means the colour itself, as the leaves are painted in middle grey
    [c.0, c.1, c.2, 255]
}
type Wood = (f32, &'static [(Kind, &'static [u32], f32, f32)], &'static [u32], u32);
const GREENS: [u32; 4] = [0x6f9b46, 0x82aa4b, 0x5b8a48, 0x93b052];
const PINKS: [u32; 3] = [0xe7a3ad, 0xefb9bf, 0xd98a9b];
const AMBER: [u32; 4] = [0xd0843a, 0xc2622f, 0xdba545, 0xb9512f];
const FIRS: [u32; 3] = [0x3c6b57, 0x4a7a55, 0x345f58];
const FROST: [u32; 3] = [0xa9c4c4, 0xc5d8d8, 0x8fb0b4];
const SILVER: [u32; 4] = [0x7fc4ae, 0xa8d8c0, 0x5fae9c, 0x8fd0c4];
const OLIVE: [u32; 4] = [0x9a9a3f, 0xb0a24a, 0x7f8a3a, 0xa8883c];
const HEATHER: [u32; 3] = [0x9a78ac, 0xb18fbd, 0x87905c];
/// How dense the forest is, which trees with colour, size and share, the bushes, and the stone.
fn wood(b: Biome) -> Wood {
    match b {
        Biome::Meadow => (0.50, &[(Kind::Broad, &GREENS, 1.12, 0.8), (Kind::Pine, &FIRS, 1.1, 1.0)], &GREENS, 0x8d8a96),
        Biome::Mint => (0.52, &[(Kind::Broad, &PINKS, 1.12, 0.75), (Kind::Broad, &GREENS, 1.1, 1.0)], &GREENS, 0x8d8a96),
        Biome::Autumn => (0.55, &[(Kind::Broad, &AMBER, 1.15, 0.9), (Kind::Pine, &FIRS, 1.1, 1.0)], &AMBER, 0x8d8a96),
        Biome::Deep => (0.68, &[(Kind::Pine, &FIRS, 1.25, 0.8), (Kind::Broad, &GREENS, 1.2, 1.0)], &GREENS, 0x83808c),
        Biome::Wheat => (0.20, &[(Kind::Broad, &AMBER, 1.0, 0.4), (Kind::Broad, &GREENS, 1.1, 1.0)], &AMBER, 0x9a9088),
        Biome::Snow => (0.50, &[(Kind::Pine, &FROST, 1.2, 0.82), (Kind::Pine, &FIRS, 1.2, 1.0)], &FROST, 0xaeb8c4),
        Biome::Elven => (0.62, &[(Kind::Silver, &SILVER, 1.15, 0.8), (Kind::Broad, &SILVER, 1.0, 1.0)], &SILVER, 0x9aa8a8),
        Biome::Savanna => (0.26, &[(Kind::Acacia, &OLIVE, 1.1, 1.0)], &OLIVE, 0xa8653f),
        Biome::Coast => (0.24, &[(Kind::Pine, &FIRS, 0.82, 0.86), (Kind::Broad, &OLIVE, 0.75, 1.0)], &HEATHER, 0x8f959e),
    }
}
const TILE: f64 = 96.0;
const PATCH: f32 = 8.0;

pub struct Flora {
    close: Vec<gl::Mesh>,
    near: Vec<gl::Mesh>,
    far: Vec<gl::Mesh>,
    grass: gl::Mesh,
    meadow: gl::Mesh,
    flower: gl::Mesh,
    flint: gl::Mesh,
    tiles: HashMap<(i32, i32), Vec<Plant>>,
    lawn: HashMap<(i32, i32), [Vec<Inst>; 3]>,
    batches: Vec<[Vec<Inst>; 3]>,
    blades: [Vec<Inst>; 3],
    patches: [Vec<Cluster>; 3],
    prepared: Option<(Vec3, [u8; 4], f32)>,
    pub city: Vec<[f32; 2]>,
    pub reach: f32,
    /// How near a tree is drawn with all its leaves.
    pub lod: u8,
    /// How far away grass grows, and how close it stands.
    pub spread: u8,
    pub density: u8,
    /// How closely surfaces are looked at: at the two highest settings the nearest trees are made with more care.
    pub quality: u8,
    /// How close and how far the grass that stands there was sown, and whether that has just been changed: then whoever
    /// did it looks at the ground and waits.
    sown: [u8; 2],
    anew: bool,
    streaming: bool,
    ring: Vec<(i32, i32)>,
    /// The day it is, for what grows back.
    pub today: f64,
    /// What others have cut down or picked on a server, by tile and number: the first is the day it is back, the
    /// second the day after it was picked. For glowcaps the second is a Unix
    /// deadline while absent and its negative seeds the next location.
    marks: HashMap<(i32, i32), HashMap<usize, [f64; 2]>>,
    /// Where people have felled everything, for their palisades.
    rings: Vec<Belt>,
}
/// Room for something to grow: not on a road, in a town, or in anything that was built.
fn free(x: f64, z: f64, gap: f64, s: &Solids) -> bool {
    if gate_near(x as f32,z as f32).is_some() || road(x, z) <= gap || in_city(x as f32, z as f32, 7.0) || s.founded(x as f32, z as f32, 2.0) {
        return false;
    }
    !flats(x, z).iter().any(|f| {
        let l = (x - f.x).hypot(z - f.z);
        l < match f.kind {
            FlatKind::Camp(_) | FlatKind::Hollow => f.r + 3.0,
            FlatKind::Stop(_) => 26.0,
            FlatKind::Seat(_) => f.r + 6.0,
            FlatKind::Yard => f.r + 2.0,
        }
    })
}
/// The crowns and boulders in a piece of the land, as they look from above: where, how wide and which colour. The same
/// trees as one walks among, though those that somebody has felled are drawn as well.
pub fn crowns(city: &[[f32; 2]], built: &Solids, x0: f32, z0: f32, x1: f32, z1: f32) -> Vec<(f32, f32, f32, Rgb)> {
    let f = |v: f32| (v as f64 / TILE).floor() as i32;
    let t = TILE as f32;
    (f(x0 - 5.0)..=f(x1 + 5.0)).flat_map(|i| (f(z0 - 5.0)..=f(z1 + 5.0)).map(move |j| (i, j))).flat_map(|(i, j)| {
        let mut s = built.within(i as f32 * t - 12.0, j as f32 * t - 12.0, (i + 1) as f32 * t + 12.0, (j + 1) as f32 * t + 12.0);
        Flora::sow(city, i, j, &mut s)
    }).filter(|p| !p.gone).filter_map(|p| {
        let wide = match p.kind {
            Kind::Broad => 2.3,
            Kind::Pine => 1.7,
            Kind::Silver => 2.0,
            Kind::Acacia => 2.7,
            Kind::Bush => 0.8,
            Kind::Rock if p.at.scale > BOULDER => 0.9,
            _ => return None,
        };
        Some((p.at.pos.x, p.at.pos.z, wide * p.at.scale, Rgb(p.at.tint[0], p.at.tint[1], p.at.tint[2])))
    }).collect()
}
/// How thick the forest is, from nought to one, without asking every tree.
pub fn thicket(x: f64, z: f64) -> f32 {
    let w = wood(biome(x, z));
    ((noise(x * 0.013 + 11.0, z * 0.013) as f32 - 0.84 + w.0) / 0.22 + 0.1).clamp(0.0, 1.0)
}
impl Flora {
    pub fn new(city: Vec<[f32; 2]>) -> Flora {
        let up = |b: Builder| b.upload().instanced::<Inst>(&INSTANCE);
        let shape = |k: Kind, care: usize| if gl::is_blind() { Builder::new() } else { shape(k, care) };
        Flora {
            close: Vec::new(),
            near: KINDS.iter().map(|k| up(shape(*k, 1))).collect(),
            far: KINDS.iter().map(|k| up(shape(*k, 0))).collect(),
            grass: up(tuft(false,false)),
            meadow: up(tuft(false,true)),
            flower: up(tuft(true,false)),
            flint: up(super::built::frontier::model(include_bytes!("../../assets/flint.mesh"),None)),
            tiles: HashMap::new(),
            lawn: HashMap::new(),
            batches: (0..KINDS.len()).map(|_| Default::default()).collect(),
            blades: Default::default(),
            patches: Default::default(),
            prepared: None,
            city,
            reach: if gl::is_blind() { 120.0 } else { 300.0 },
            lod: 2,
            spread: 2, density: 2, sown: [2; 2], anew: false,
            quality: 3, streaming: false, ring: Vec::new(),
            today: 0.0,
            marks: HashMap::new(),
            rings: Vec::new(),
        }
    }
    fn sow(city: &[[f32; 2]], i: i32, j: i32, solids: &mut Solids) -> Vec<Plant> {
        let mut r = Rng::new(((i + 60) as u32).wrapping_mul(7919) ^ ((j + 60) as u32).wrapping_mul(104729) ^ 17);
        // every tile is sown by itself and never looks at its neighbours, so that the same trees stand everywhere
        let mut o: Vec<Plant> = Vec::new();
        let crowded = |o: &[Plant], x: f64, z: f64, r: f32| o.iter().any(|q| {
            let hit = girth(q.kind, q.at.scale);
            hit > 0.0 && (q.at.pos.x - x as f32).hypot(q.at.pos.z - z as f32) < hit + r
        });
        let put = |o: &mut Vec<Plant>, solids: &mut Solids, r: &mut Rng, kind: Kind, x: f32, z: f32, c: Rgb, size: f32| {
            let size = size * r.range(0.84, 1.32);
            let y = soil(x, z);
            let y = if kind == Kind::Rock { y - size * 0.12 } else { y };
            let hit = girth(kind, size);
            // nothing lies in the way of a wagon
            if hit > 0.0 && road(x as f64, z as f64) < lore::routes::verge(x as f64, z as f64) + hit as f64 {
                return;
            }
            // and where people are going to build it has been cleared, but keeps its place among the others, so that they stand
            // where they always stood
            let gone = cleared(kind, size, x, z);
            if hit > 0.0 && !gone {
                solids.block(Block { x, z, a: hit, b: hit, h: if kind == Kind::Rock { size * 0.60 } else { 4.0 }, round: true });
            }
            o.push(Plant { origin: v3(x, y, z), kind, at: Inst { pos: v3(x, y, z), scale: size, yaw: r.f() * TAU, tint: tint(c) }, picks: 0, day: -9.0, gone });
        };
        let (x0, z0) = (i as f64 * TILE, j as f64 * TILE);
        for (n, t) in city.iter().enumerate().filter(|(_, t)| (t[0] as f64 / TILE).floor() as i32 == i && (t[1] as f64 / TILE).floor() as i32 == j) {
            let c = if n % 3 == 0 { hex(*r.pick(&GREENS)) } else { hex(*r.pick(&PINKS)) };
            put(&mut o, solids, &mut r, Kind::Broad, t[0], t[1], c, 0.82);
        }
        if shore(x0 + TILE / 2.0, z0 + TILE / 2.0) < -90.0 {
            return o;
        }
        for n in 0..84 {
            let (x, z) = (x0 + r.f() as f64 * TILE, z0 + r.f() as f64 * TILE);
            let h = soil64(x, z);
            if h < WATER as f64 + 0.5 || shore(x, z) < 12.0 || !free(x, z, 5.0, solids) || crowded(&o, x, z, 2.0) {
                continue;
            }
            let w = wood(biome(x, z));
            let thick = noise(x * 0.013 + 11.0, z * 0.013) as f32;
            let (fx, fz) = (x as f32, z as f32);
            // forests and glades instead of trees spread evenly
            if n % 11 != 0 && thick < 0.84 - w.0 + r.f() * 0.22 {
                if n % 5 == 0 {
                    let c = hex(*r.pick(w.2));
                    let s = r.range(0.6, 1.2);
                    put(&mut o, solids, &mut r, Kind::Bush, fx, fz, c, s);
                }
                continue;
            }
            if n % 13 == 0 || h > 44.0 {
                let s = r.range(1.2, 4.0);
                put(&mut o, solids, &mut r, Kind::Rock, fx, fz, if h > 47.0 { hex(0xc6cfd8) } else { hex(w.3) }, s);
                continue;
            }
            if h > 20.0 {
                let c = if h > 32.0 { hex(0xa9bfc0) } else { hex(*r.pick(&FIRS)) };
                put(&mut o, solids, &mut r, Kind::Pine, fx, fz, c, 1.12);
            } else {
                let t = r.f();
                let k = w.1.iter().find(|k| t <= k.3).unwrap_or(&w.1[0]);
                let c = hex(*r.pick(k.1));
                put(&mut o, solids, &mut r, k.0, fx, fz, c, k.2);
            }
            if matches!(biome(x, z), Biome::Deep | Biome::Elven) && n % 2 == 0 {
                for _ in 0..3 {
                    let (a, b, s) = (fx + r.range(-2.4, 2.4), fz + r.range(-2.4, 2.4), r.range(0.5, 1.3));
                    let c = hex(*r.pick(&[0x8fe6e0, 0xb9a6ff, 0xffd8f0]));
                    put(&mut o, solids, &mut r, Kind::Glowcap, a, b, c, s);
                }
            }
        }
        for _ in 0..7 {
            let (x, z) = (x0 + r.f() as f64 * TILE, z0 + r.f() as f64 * TILE);
            if shore(x, z) > 6.0 && free(x, z, 3.5, solids) && !crowded(&o, x, z, 2.0) {
                let s = r.range(0.3, 1.2);
                put(&mut o, solids, &mut r, Kind::Rock, x as f32, z as f32, hex(wood(biome(x, z)).3), s);
            }
        }
        // small stones lie here and there: along the roads, in the open, and most of all around the boulders.
        // They are laid out with dice of their own, so that everything else stands where it always stood
        let mut r = Rng::new(((i + 91) as u32).wrapping_mul(15485863) ^ ((j + 47) as u32).wrapping_mul(32452843) ^ 5);
        let near: Vec<(Vec3, f32)> = o.iter().filter(|q| q.kind == Kind::Rock && q.at.scale > BOULDER).map(|q| (q.at.pos, q.at.scale)).collect();
        let mut small = Vec::new();
        for (p, s) in near {
            for _ in 0..1 + (r.f() < 0.5) as usize {
                let a = r.f() * TAU;
                small.push((p.x + a.sin() * (s + r.range(0.3, 1.3)), p.z + a.cos() * (s + r.range(0.3, 1.3))));
            }
        }
        small.extend((0..26).map(|_| (x0 as f32 + r.f() * TILE as f32, z0 as f32 + r.f() * TILE as f32)));
        for (x, z) in small {
            let (dx, dz) = (x as f64, z as f64);
            let h = soil64(dx, dz);
            if h < WATER as f64 + 0.35 || shore(dx, dz) < 5.0 || in_city(x, z, 4.0) || solids.founded(x, z, 0.25) || crowded(&o, dx, dz, 0.25) || solids.paved(x, z, 0.3) || !(2.6..60.0).contains(&road(dx, dz)) {
                continue;
            }
            if flats(dx, dz).iter().any(|f| (dx - f.x).hypot(dz - f.z) < if matches!(f.kind, FlatKind::Stop(_)) { 7.0 } else { f.r }) {
                continue;
            }
            let c = hex(wood(biome(dx, dz)).3).mix(hex(0xb8b2ac), r.f() * 0.35);
            o.push(Plant { origin: v3(x, h as f32, z), kind: Kind::Pebble, at: Inst { pos: v3(x, h as f32 - 0.01, z), scale: r.range(0.85, 1.35), yaw: r.f() * TAU, tint: tint(c) }, picks: 0, day: if cleared(Kind::Pebble, 1.0, x, z) { f64::MAX } else { -9.0 }, gone: cleared(Kind::Pebble, 1.0, x, z) });
        }
        // Append rather than interleave, keeping existing saved harvest indices stable.
        if x0+TILE>590. && x0<1520. && z0<330. {
            for _ in 0..105 {
                let x=x0+r.f() as f64*TILE;
                let z=z0+r.f() as f64*TILE;
                if biome(x,z)!=Biome::Elven || shore(x,z)<13. || soil64(x,z)<0.3
                    || !free(x,z,5.,solids) || crowded(&o,x,z,3.8) {continue;}
                let scale=r.range(0.82,1.44);
                let tint=hex(*r.pick(&SILVER));
                put(&mut o,solids,&mut r,Kind::Silver,x as f32,z as f32,tint,scale);
            }
        }
        o
    }
    fn lawn(density: u8, i: i32, j: i32, solids: &Solids) -> [Vec<Inst>; 3] {
        let mut r = Rng::new((i as u32).wrapping_mul(73_856_093) ^ (j as u32).wrapping_mul(19_349_663));
        let mut o: [Vec<Inst>; 3] = Default::default();
        // Decorative shingle has its own random stream and never changes
        // harvest indices or the distribution of flowers.
        let mut shingle = r.clone();
        let coast = (i as f32 * PATCH).hypot(j as f32 * PATCH) > 1480.;
        for n in 0..[0, 45, 110, 148, 210][density.min(4) as usize] {
            let (x, z) = ((i as f32 + r.f()) * PATCH, (j as f32 + r.f()) * PATCH);
            let (dx, dz) = (x as f64, z as f64);
            let h = soil64(dx, dz);
            let city = in_city(x, z, 3.0);
            if coast && n % 6 == 0 && (WATER as f64 - 0.4..0.6).contains(&h)
                && (-12.0..5.0).contains(&shore(dx,dz)) && !solids.paved(x,z,0.3) {
                let palette = [0x6a6566, 0x948170, 0xc0ad98, 0x575964];
                let colour = hex(palette[(n / 6) % palette.len()]);
                let count = if noise(dx*0.21,dz*0.21)>0.58 { 5 } else { 1 };
                for k in 0..count {
                    let x = x + shingle.range(-0.49,0.49);
                    let z = z + shingle.range(-0.49,0.49);
                    o[2].push(Inst {
                        pos: v3(x,soil(x,z),z),
                        scale: shingle.range(0.52,1.67)/(1.+0.34*k as f32),
                        yaw: shingle.f()*TAU,
                        tint: tint(colour),
                    });
                }
            }
            // no grass on stone, on roads, on sand or under water
            if h < WATER as f64 + 0.9 || h > 30.0 || (if city { street(x, z) < 0.5 } else { road(dx, dz) < 3.6 }) || solids.blocked(x, z, 0.12) || solids.paved(x, z, 0.16) || lore::tribes::worn(x, z) {
                continue;
            }
            if city && (z < -150.0 && x.abs() < 40.0 || hall_at(x, z).is_some()) {
                continue;
            }
            if (x - ARENA[0]).hypot(z - ARENA[1]) < ARENA[2] || yard_at(x, z, 0.0).is_some() {
                continue;
            }
            if flats(dx, dz).iter().any(|f| match f.kind {
                FlatKind::Seat(i) => seat_street(&super::data::SEATS[i], dx, dz) < 0.55,
                FlatKind::Stop(_) => (dx - f.x).hypot(dz - f.z) < 11.0,
                _ => (dx - f.x).hypot(dz - f.z) < f.r,
            }) || dx.hypot(dz) > 1500.0 && shore(dx, dz) < 13.0 {
                continue;
            }
            let c = colour(dx, dz, h);
            let thick = noise(dx * 0.09 + 3.0, dz * 0.09) as f32;
            let bloom = noise(dx * 0.05 + 60.0, dz * 0.05) as f32;
            if n % 9 == 0 && bloom > 0.55 && h < 24.0 {
                let c = hex([0xf4eee2, 0xe88aa0, 0xf2c94e, 0xb59be0, 0x8ab4e8][(bloom * 40.0) as usize % 5]);
                o[1].push(Inst { pos: v3(x, h as f32, z), scale: r.range(0.8, 1.2), yaw: r.f() * TAU, tint: [c.0, c.1, c.2, 0] });
            } else if thick + 0.13 > r.f() * 0.55 {
                let c = c.mix(hex(0xdfb865), ease(0.52, 0.86, bloom) * 0.31)
                    .lit(0.87 + thick * 0.23 + 0.1 * noise(dx*1.7,dz*1.7) as f32);
                o[0].push(Inst { pos: v3(x, h as f32 - 0.02, z), scale: r.range(0.75, 1.25) * (0.7 + thick * 0.6), yaw: r.f() * TAU, tint: [c.0, c.1, c.2, 0] });
            }
        }
        o
    }
    /// Lets things grow around the hero and sorts out what is near and what is far.
    pub fn update(&mut self, p: Vec3, solids: &mut Solids, budget: usize) {
        let t = |v: f32| (v as f64 / TILE).floor() as i32;
        let n = (self.reach as f64 / TILE).ceil() as i32;
        // Reuse the populated rings until the observer moves. Never skip
        // outstanding streaming work, a graphics change or a felled tree.
        let reuse = self.prepared.is_some_and(|(at, lod, reach)| {
            let d = p - at;
            lod == [self.lod, self.quality, self.spread, self.density] && reach == self.reach && d.x*d.x + d.z*d.z < 2.25
        });
        if reuse && !self.streaming { return; }
        let mut made = 0;
        if self.sown != [self.density, self.spread] {
            if self.sown[0] != self.density {
                self.lawn.clear();
            }
            self.sown = [self.density, self.spread];
            self.anew = true;
        }
        if self.ring.len() != ((2*n+1) as usize).pow(2) {
            self.ring = (-n..=n).flat_map(|i| (-n..=n).map(move |j| (i, j))).collect();
            self.ring.sort_by_key(|(i, j)| i * i + j * j);
        }
        for index in 0..self.ring.len() {
            if made == budget { break; }
            let (i,j) = self.ring[index];
            let k = (t(p.x) + i, t(p.z) + j);
            if !self.tiles.contains_key(&k) {
                made += 1;
                let l = Self::sow(&self.city, k.0, k.1, solids);
                self.tiles.insert(k, l);
                for (n, m) in self.marks.get(&k).cloned().unwrap_or_default() {
                    self.apply(k, n, m, solids);
                }
                self.clear(k, solids);
            }
        }
        let lod = self.lod.min(3) as usize;
        self.streaming = made == budget;
        if gl::is_blind() {
            // the trees stand in the way, and that is all they do
            self.prepared = Some((p, [self.lod, self.quality, self.spread, self.density], self.reach));
            return;
        }
        let f = |v: f32| (v / PATCH).floor() as i32;
        let r = [3, 4, 5, 7, 10][self.spread.min(4) as usize];
        // Crossing a patch boundary exposes an entire strip at once. Spread
        // new grass across frames while the old strip is still fading out.
        let mut left = if budget > 1 { usize::MAX } else if self.anew { 24 } else { 1 };
        for i in f(p.x) - r..=f(p.x) + r {
            for j in f(p.z) - r..=f(p.z) + r {
                if !self.lawn.contains_key(&(i, j)) {
                    if left == 0 {
                        self.streaming = true;
                        continue;
                    }
                    left -= 1;
                    let g = Self::lawn(self.density, i, j, solids);
                    self.lawn.insert((i, j), g);
                }
            }
        }
        self.anew &= self.streaming;
        // Streaming a distant strip need not repack every visible blade each frame.
        // Refresh when the queue drains, after movement or on a local change.
        if reuse && self.streaming && self.prepared.is_some() { return; }
        self.prepared = Some((p, [self.lod, self.quality, self.spread, self.density], self.reach));
        let close = match self.quality { 0..=4 => 0.0, 5 => 9.0, _ => 15.0 };
        if close > 0.0 && self.close.is_empty() {
            self.close = KINDS.iter().map(|k| shape(*k, 2).upload().instanced::<Inst>(&INSTANCE)).collect();
        }
        let lists = &mut self.batches;
        for batch in lists.iter_mut().flatten() { batch.clear(); }
        for &(i,j) in &self.ring {
            let Some(l) = self.tiles.get(&(t(p.x)+i,t(p.z)+j)) else { continue };
            for q in l.iter().filter(|q| !q.gone || q.kind == Kind::Pebble && self.today >= q.day + 2.0) {
                let d = (q.at.pos - p).flat();
                if d < self.reach && (q.kind != Kind::Bush || d < 170.0) && (!matches!(q.kind, Kind::Glowcap | Kind::Pebble) || d < 95.0) {
                    let list = if d < close { 2 } else { (d > [32., 48., 70., 96.][lod]) as usize };
                    lists[q.kind as usize][list].push(q.at);
                }
            }
        }
        let mut l = std::mem::take(&mut self.blades);
        for batch in &mut l { batch.clear(); }
        for i in f(p.x) - r..=f(p.x) + r {
            for j in f(p.z) - r..=f(p.z) + r {
                let Some(g) = self.lawn.get(&(i,j)) else { continue };
                for (out, patch) in l.iter_mut().zip(g) { out.extend_from_slice(patch); }
            }
        }
        if self.lawn.len() > 900 {
            self.lawn.retain(|k, _| (k.0 - f(p.x)).abs() < r + 2 && (k.1 - f(p.z)).abs() < r + 2);
        }
        // blades shrink towards the edge, so that the lawn has no border
        for q in l.iter_mut().flatten() {
            let d = (q.pos - p).flat();
            q.scale *= ease(PATCH * r as f32, PATCH * r as f32 * 0.7, d);
        }
        for batch in &mut l { batch.retain(|q| q.scale > 0.015); }
        // Lawn instances are already in patch order. Keep batches combined
        // for one draw call but skip groups outside the current viewport.
        for (clusters, batch) in self.patches.iter_mut().zip(&l) {
            clusters.clear();
            for (index, group) in batch.chunks(64).enumerate() {
                let mut lo = group[0].pos;
                let mut hi = lo;
                for blade in group {
                    let extent = Vec3::ONE * (1.35*blade.scale);
                    lo = lo.min(blade.pos-extent);
                    hi = hi.max(blade.pos+extent);
                }
                let start = 64*index;
                clusters.push(Cluster { range:start..start+group.len(),
                    centre:(lo+hi)*0.5, radius:(hi-lo).len()*0.5 });
            }
        }
        self.blades = l;
    }
    /// People put up a palisade, and fell what stands in its way: around this middle, so far out, from where on the circle and
    /// how much of it. Nothing grows back there.
    pub fn clear_ring(&mut self, c: [f32; 2], r: f32, from: f32, done: f32, solids: &mut Solids) {
        self.rings.retain(|q| q.c != c);
        if done > 0.0 {
            self.rings.push(Belt { c, r, from, done });
        }
        let t = |v: f32| (v as f64 / TILE).floor() as i32;
        let l: Vec<(i32, i32)> = self.tiles.keys().filter(|k| (t(c[0] - r - 2.0)..=t(c[0] + r + 2.0)).contains(&k.0) && (t(c[1] - r - 2.0)..=t(c[1] + r + 2.0)).contains(&k.1)).copied().collect();
        for k in l {
            self.clear(k, solids);
        }
    }
    /// Somebody marks out a plot of their own, and what grows on it is taken away.
    pub fn clear_plot(&mut self, c: [f32; 2], solids: &mut Solids) {
        let t = |v: f32| (v as f64 / TILE).floor() as i32;
        let l: Vec<(i32, i32)> = self.tiles.keys().filter(|k| (t(c[0] - 12.0)..=t(c[0] + 12.0)).contains(&k.0) && (t(c[1] - 12.0)..=t(c[1] + 12.0)).contains(&k.1)).copied().collect();
        for k in l {
            self.clear(k, solids);
        }
    }
    /// It is gone again, and the land takes it back: what grew there is there the next time somebody comes by, and grass at once.
    pub fn regrow(&mut self, c: [f32; 2], _: &mut Solids) {
        self.mown(v3(c[0], 0., c[1]), 8.0);
    }
    /// Takes away what stands in one square where a palisade is, or a plot of a player's.
    fn clear(&mut self, key: (i32, i32), solids: &mut Solids) {
        let l: Vec<Grown> = self.tiles[&key].iter().enumerate().filter(|(_, q)| !q.gone && (self.rings.iter().any(|b| b.has(q.origin.x, q.origin.z, girth(q.kind, q.at.scale))) || lore::estates::gap(q.origin.x, q.origin.z) < girth(q.kind, q.at.scale) + 0.3 || lore::tribes::gap(q.origin.x, q.origin.z) < girth(q.kind, q.at.scale) - 2.0)).map(|(n, q)| Grown { key, n, kind: q.kind, pos: q.at.pos, size: q.at.scale, picks: q.picks, day: q.day }).collect();
        for g in l {
            self.fell(&g, true, solids);
        }
    }
    /// Grass grows anew around a place, where there is still ground for it.
    pub fn mown(&mut self, p: Vec3, r: f32) {
        let f = |v: f32| (v / PATCH).floor() as i32;
        self.lawn.retain(|k, _| k.0 < f(p.x - r) || k.0 > f(p.x + r) || k.1 < f(p.z - r) || k.1 > f(p.z + r));
        (self.prepared, self.anew) = (None, true);
    }
    /// The nearest thing of some sorts that can be picked or cut.
    pub fn growing(&self, p: Vec3, r: f32, kinds: &[Kind]) -> Option<Grown> {
        let t = |v: f32| (v as f64 / TILE).floor() as i32;
        let mut best: Option<(f32, Grown)> = None;
        for i in -1..=1 {
            for j in -1..=1 {
                let key = (t(p.x) + i, t(p.z) + j);
                for (n, q) in self.tiles.get(&key).into_iter().flatten().enumerate() {
                    if q.gone && !(q.kind == Kind::Pebble && self.today >= q.day + 2.0) || !kinds.contains(&q.kind) {
                        continue;
                    }
                    let d = (q.at.pos - p).flat() - if q.kind == Kind::Rock { q.at.scale * 0.8 } else { 0.0 };
                    if d < best.as_ref().map_or(r, |b| b.0) {
                        best = Some((d, Grown { key, n, kind: q.kind, pos: q.at.pos, size: q.at.scale, picks: q.picks, day: q.day }));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }
    pub fn pick(&mut self, g: &Grown, day: f64) {
        if let Some(q) = self.tiles.get_mut(&g.key).and_then(|l| l.get_mut(g.n)) {
            q.picks += 1;
            q.day = day;
            // what is picked up whole is gone from the ground
            if matches!(q.kind, Kind::Pebble | Kind::Glowcap) || q.kind == Kind::Rock && q.at.scale <= BOULDER {
                q.gone = true;
                self.prepared = None;
            }
        }
    }
    /// Cuts something down, or lets it stand again. Gives how it looked.
    pub fn fell(&mut self, g: &Grown, gone: bool, solids: &mut Solids) -> Option<Inst> {
        let q = self.tiles.get_mut(&g.key)?.get_mut(g.n)?;
        self.prepared = None;
        q.gone = gone;
        q.picks = 0;
        let at = q.at;
        let (r, h) = if q.kind == Kind::Rock { (at.scale * 0.92, at.scale * 0.60) } else { (0.36, 4.0) };
        if gone {
            solids.unblock(at.pos.x, at.pos.z);
        } else {
            solids.block(Block { x: at.pos.x, z: at.pos.z, a: r, b: r, h, round: true });
        }
        Some(at)
    }
    /// Somebody else has cut something down (0) or picked it (1), or it has grown back: then `v` is nought. Gives what
    /// it was if it can be seen here, and whether that has changed anything.
    pub fn mark(&mut self, key: (i32, i32), n: usize, what: usize, v: f64, solids: &mut Solids) -> Option<Grown> {
        let m = self.marks.entry(key).or_default().entry(n).or_default();
        m[what.min(1)] = v;
        let m = *m;
        if m == [0.0; 2] {
            self.marks.get_mut(&key)?.remove(&n);
        }
        self.apply(key, n, m, solids)
    }
    /// It has grown back, but whoever saw it fall is still there: it stands up when they have gone.
    pub fn unmark(&mut self, key: (i32, i32), n: usize, what: usize) {
        if let Some(m) = self.marks.get_mut(&key).and_then(|l| l.get_mut(&n)) {
            m[what.min(1)] = 0.0;
        }
    }
    /// Whether something is cut down or picked up, if it is close enough to know.
    pub fn gone(&self, key: (i32, i32), n: usize) -> Option<bool> {
        self.tiles.get(&key)?.get(n).map(|q| q.gone)
    }
    /// How something stands, or stood.
    pub fn look(&self, g: &Grown) -> Option<Inst> {
        self.tiles.get(&g.key)?.get(g.n).map(|q| q.at)
    }
    fn apply(&mut self, key: (i32, i32), n: usize, m: [f64; 2], solids: &mut Solids) -> Option<Grown> {
        let q = self.tiles.get_mut(&key)?.get_mut(n)?;
        let g = Grown { key, n, kind: q.kind, pos: q.at.pos, size: q.at.scale, picks: q.picks, day: q.day };
        if cleared(q.kind, q.at.scale, q.origin.x, q.origin.z) || self.rings.iter().any(|b| b.has(q.origin.x, q.origin.z, girth(q.kind, q.at.scale))) {
            return None;
        }
        let small = matches!(q.kind, Kind::Pebble | Kind::Glowcap) || q.kind == Kind::Rock && q.at.scale <= BOULDER;
        if q.kind == Kind::Glowcap && m[1] < 0.0 {
            let mut rng = Rng::new((-m[1] as u32).wrapping_add(n as u32) | 1);
            q.day = -9.;
            q.picks = 0;
            q.at.pos = q.origin;
            for _ in 0..10 {
                let p = q.origin + Vec3::heading(rng.f() * TAU) * rng.range(1.0, 5.0);
                let h = soil(p.x, p.z);
                if h > WATER + 0.3 && (h - q.origin.y).abs() < 1.5 && free(p.x as f64, p.z as f64, 3.5, solids) && !solids.blocked(p.x, p.z, 0.3) {
                    q.at.pos = v3(p.x, h, p.z);
                    break;
                }
            }
            self.prepared = None;
        }
        if m[1] > 0.0 {
            q.day = m[1] - 1.0;
        }
        let gone = m[0] > 0.0 || small && m[1] > 0.0;
        if gone == q.gone {
            return None;
        }
        self.prepared = None;
        if small {
            q.gone = gone;
        } else {
            self.fell(&g, gone, solids);
        }
        Some(g)
    }
    pub fn tree(&self, k: Kind) -> &gl::Mesh {
        if self.quality > 4 && !self.close.is_empty() { &self.close[k as usize] } else { &self.near[k as usize] }
    }
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>) {
        for (k, batch) in self.batches.iter().enumerate() {
            // Centre height and conservative radius in local metres, including wind.
            let (height, radius) = match KINDS[k] {
                Kind::Silver => (7.2, 10.1),
                Kind::Pebble => (0.05, 0.5),
                Kind::Bush | Kind::Rock | Kind::Glowcap => (0.7, 2.8),
                _ => (3.0, 5.2),
            };
            s.crowds.push(Crowd { clusters: &[], mesh: &self.near[k], caster: None, instances: &batch[0], height, radius, shadow: true, apart: ANYWHERE });
            s.crowds.push(Crowd { clusters: &[], mesh: &self.far[k], caster: None, instances: &batch[1], height, radius, shadow: false, apart: ANYWHERE });
            if !batch[2].is_empty() {
                s.crowds.push(Crowd { clusters: &[], mesh: &self.close[k], caster: Some(&self.near[k]), instances: &batch[2], height, radius, shadow: true, apart: ANYWHERE });
            }
        }
        // from here on a blade is thinner than a point of the screen, and half as many corners do
        const FINE: f32 = 20.0;
        let fine = if s.graphics.surfaces >= 3 { FINE } else { 0.0 };
        for (i, mesh, apart) in [(0, &self.meadow, [0.0, fine]), (0, &self.grass, [fine, f32::MAX]), (1, &self.flower, ANYWHERE), (2, &self.flint, ANYWHERE)] {
            if self.blades[i].is_empty() || apart[0] >= apart[1] { continue; }
            s.crowds.push(Crowd { clusters: &self.patches[i], mesh, caster: None, instances: &self.blades[i], height: 0.25, radius: 1.1, shadow: false, apart });
        }
    }
}
const ANYWHERE: [f32; 2] = [0.0, f32::MAX];

#[test]
fn beach_flint_follows_the_sand_at_every_density() {
    let solids = Solids::default();
    let coast = (400..501).find(|&i| shore(i as f64 * PATCH as f64,0.)<=0.).unwrap();
    assert!(Flora::lawn(0, coast, 0, &solids).iter().all(Vec::is_empty));
    for density in 1..=4 {
        let stones: Vec<_> = (coast-2..=coast+2).flat_map(|i| Flora::lawn(density,i,0,&solids).into_iter().nth(2).unwrap()).collect();
        assert!(!stones.is_empty());
        for stone in stones {
            assert_eq!(stone.pos.y, soil(stone.pos.x, stone.pos.z));
        }
    }
}

#[test]
fn forest_detail_levels_keep_their_height_and_fit_the_draw_bounds() {
    for (kind, centre, radius) in [(Kind::Broad, 3., 5.2), (Kind::Silver, 7.2, 10.1)] {
        let mut previous = 0;
        let mut top = 0.0;
        for care in 0..3 {
            let b = shape(kind, care);
            assert!(b.idx.len() > previous);
            previous = b.idx.len();
            assert!(b.verts.iter().all(|v| (v.pos - Vec3::Y * centre).len() < radius));
            let height = b.verts.iter().map(|v| v.pos.y).fold(0.0, f32::max);
            assert!(care == 0 || (height - top).abs() < 0.1, "{height} and {top}");
            top = height;
        }
    }
}
