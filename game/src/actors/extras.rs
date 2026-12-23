//! What some people have on their heads and behind them: horns, ears, manes, crowns, helmets and tails.

use super::body::*;
use super::person::Look;
use super::rig::*;
use ink::mesh::*;
use ink::*;

/// The point on the head in a direction from its middle, a little way out.
fn on(b: &Body, yaw: f32, up: f32, out: f32) -> (Vec3, Vec3) {
    let c = b.skull;
    let d = v3(yaw.sin() * up.cos(), up.sin(), yaw.cos() * up.cos());
    let mut r = 0.22 * b.big;
    for _ in 0..18 {
        r -= (b.skin(c + d * r, 0.04) - out) * 0.7;
    }
    (c + d * r - v3(0., b.at.head, 0.), d)
}
fn ring(b: &mut Builder, c: Vec3, r: [f32; 2], h: f32, thick: f32, col: Rgb, m: u8) {
    let n = 28;
    for i in 0..n {
        let p = |i: usize| {
            let a = i as f32 / n as f32 * TAU;
            c + v3(a.sin() * r[0], 0., a.cos() * r[1])
        };
        b.bar(p(i), p(i + 1), thick, thick, 6, col, m);
        if h > 0.0 {
            b.bar(p(i) + v3(0., h, 0.), p(i + 1) + v3(0., h, 0.), thick, thick, 6, col, m);
        }
    }
}
pub fn worn(b: &Body, l: &Look) -> Vec<(usize, gl::Mesh)> {
    let e = l.extra;
    let mut out = Vec::new();
    let mut h = Builder::new();
    let mut any = false;
    if e.horns > 0.0 {
        any = true;
        let c = l.hair.lit(0.55).mix(hex(0x4a3038), 0.6);
        for s in [-1.0f32, 1.0] {
            let (p, d) = on(b, s * 0.62, 0.95, -0.006);
            // out and back, then up in a curve
            let mut a = p;
            let len = 0.055 * e.horns;
            for i in 0..9 {
                let t = i as f32 / 9.0;
                let dir = (v3(d.x * (1.5 - t * 2.2), 0.55 + t * 0.75, d.z * (0.6 - t * 1.4) - 0.35 * (1.0 - t))).norm();
                let q = a + dir * len;
                let r = |t: f32| 0.0205 * (1.0 - t).powf(0.75) * (0.7 + 0.3 * e.horns) + 0.002;
                h.next().bar(a, q, r(t), r(t + 1.0 / 9.0), 10, c.mix(hex(0xe8d8c0), t * 0.55), mat::PLAIN);
                a = q;
            }
        }
    }
    if (1..=6).contains(&e.kin) {
        any = true;
        // up from the head: how far to the side, how tall, how wide, how round
        let (side, tall, wide, round) = [(0.62, 0.105, 0.052, 0.0), (0.60, 0.120, 0.055, 0.0), (0.66, 0.135, 0.060, 0.0), (0.34, 0.240, 0.038, 0.6), (0.80, 0.070, 0.050, 1.0), (0.82, 0.072, 0.050, 1.0)][e.kin as usize - 1];
        for s in [-1.0f32, 1.0] {
            let (p, d) = on(b, s * 1.25, 1.35 - side * 0.8, -0.012);
            let up = (v3(d.x * 0.8, 1.2, -0.05)).norm();
            let x = v3(up.y, -up.x, 0.).norm();
            for (k, col, fwd) in [(1.0, l.hair, 0.0f32), (0.68, l.hair.mix(hex(0xf6c8c0), 0.7), 0.014)] {
                let n = 9;
                h.next();
                for i in 0..n {
                    let f = |i: usize| i as f32 / n as f32;
                    let w = |t: f32| wide * k * if round > 0.5 { (1.0 - (t * 1.02).powi(3)).max(0.0).sqrt() } else { (1.0 - t).powf(0.72) * (1.0 + 0.55 * t) };
                    let at = |t: f32| p + up * (tall * (0.10 * (1.0 - k) + t * (0.10 + 0.90 * k))) + v3(0., 0., fwd * (1.0 - t));
                    let (a, c) = (at(f(i)), at(f(i + 1)));
                    let (wa, wc) = (w(f(i)), w(f(i + 1)));
                    for q in [-1.0f32, 1.0] {
                        // two thin wedges that meet in a fold at the back
                        h.bar(a + x * (q * wa * 0.45), c + x * (q * wc * 0.45), wa * 0.52 + 0.002, wc * 0.52 + 0.001, 8, col, mat::CLOTH);
                    }
                }
            }
        }
    }
    if e.crown {
        any = true;
        let (f, _) = on(b, 0.0, 0.78, 0.010);
        let (s, _) = on(b, PI / 2.0, 0.78, 0.012);
        let c = v3(0., f.y + 0.010, 0.);
        let r = [s.x.abs(), f.z];
        let gold = hex(0xf0c052);
        ring(&mut h, c, r, 0.030, 0.0042, gold, mat::METAL);
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU;
            let p = c + v3(a.sin() * r[0], 0.0, a.cos() * r[1]);
            h.next().bar(p, p + v3(0., 0.030, 0.), 0.010, 0.010, 6, gold, mat::METAL);
            h.next().bar(p + v3(0., 0.028, 0.), p + v3(a.sin() * 0.006, if i % 2 == 0 { 0.082 } else { 0.060 }, a.cos() * 0.006), 0.012, 0.0015, 6, gold, mat::METAL);
            h.next().ball(p + v3(a.sin() * 0.006, 0.016, a.cos() * 0.006), Vec3::ONE * 0.0075, hex(if i % 2 == 0 { 0xc0304a } else { 0x3f7fd0 }), mat::GLOW, 6);
        }
    }
    if e.helm {
        any = true;
        let steel = hex(0xa8b4c4);
        let gold = hex(0xdba544);
        h.next();
        // a bowl over the crown of the head, open towards the face
        let (n, m) = (30, 9);
        let pt = |i: usize, j: usize| {
            let a = i as f32 / n as f32 * TAU;
            let low = if a.cos() > 0.45 { 0.42 } else { lerp(0.42, -0.42, ((0.45 - a.cos()) / 0.8).clamp(0.0, 1.0)) };
            let (p, d) = on(b, a, lerp(low, PI / 2.0 - 0.001, j as f32 / m as f32), 0.030);
            (p, d)
        };
        for j in 0..m {
            for i in 0..n {
                let q = [pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)];
                h.quad(q.map(|p| p.0), steel, mat::METAL);
            }
        }
        for i in 0..n {
            h.next().bar(pt(i, 0).0, pt(i + 1, 0).0, 0.0055, 0.0055, 6, gold, mat::METAL);
        }
        let (t, _) = on(b, 0.0, PI / 2.0 - 0.01, 0.03);
        h.next().ball(t, Vec3::ONE * 0.016, gold, mat::METAL, 8);
        // a plume behind
        for i in 0..7 {
            let k = i as f32 / 7.0;
            let p = |k: f32| t + v3(0., 0.05 * (k * 3.0).min(1.0) - 0.17 * k * k, -0.03 - 0.17 * k);
            h.next().bar(p(k), p(k + 1.0 / 7.0), 0.012 + 0.018 * (k * PI).sin(), 0.012 + 0.018 * ((k + 1.0 / 7.0) * PI).sin(), 8, l.second, mat::CLOTH);
        }
    }
    if e.beard {
        any = true;
        for i in 0..11 {
            let a = (i as f32 - 5.0) * 0.20;
            let (p, d) = on(b, a, -0.62, -0.004);
            h.next().bar(p, p + v3(d.x * 0.01, -0.055 + 0.03 * a * a, d.z * 0.018), 0.016, 0.003, 7, l.hair, mat::CLOTH);
        }
    }
    if any {
        out.push((HEAD, h.upload()));
    }
    // tails, from the small of the back
    if matches!(e.kin, 1..=6) || l.build.race == Race::Demon {
        let mut t = Builder::new();
        let start = v3(0., 0.035, -0.095);
        let (len, r, tip, bend) = match e.kin {
            1 => (0.72, 0.020, l.hair.lit(0.8), 0.9),
            2 => (0.52, 0.055, l.hair.lit(1.25), 0.25),
            3 => (0.62, 0.075, hex(0xf6efe4), 0.35),
            4 => (0.07, 0.050, hex(0xf6efe4), 0.0),
            5 => (0.06, 0.045, l.hair, 0.0),
            6 => (0.78, 0.014, l.hair.lit(0.6), 0.9),
            _ => (0.86, 0.013, l.hair.lit(0.5), 1.0),
        };
        let n = 12;
        let p = |k: f32| start + v3(0.05 * (k * 4.0).sin() * bend, -len * k * (0.85 - bend * 0.55 * k), -len * (0.55 * k + 0.12 * (k * PI).sin()));
        let w = |k: f32| match e.kin {
            2 | 3 => r * (0.35 + 1.1 * (k * 2.9 + 0.2).sin().max(0.0)) * if k > 0.95 { 0.3 } else { 1.0 },
            4 | 5 => r,
            _ => r * (1.0 - 0.45 * k),
        };
        let skin = if e.kin == 0 { l.skin.lit(0.6).mix(hex(0x5a2030), 0.5) } else { l.hair };
        for i in 0..n {
            let (a, c) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let col = if (2..=3).contains(&e.kin) && a > 0.62 { tip } else { skin };
            t.bar(p(a), p(c), w(a).max(0.004), w(c).max(0.003), 10, col, mat::CLOTH);
        }
        if e.kin == 6 {
            t.next().ball(p(1.0), v3(0.035, 0.05, 0.035), tip, mat::CLOTH, 8);
        }
        if e.kin == 0 {
            let q = p(1.0);
            t.next().bar(q, q + v3(0., -0.03, -0.06), 0.028, 0.002, 4, skin.lit(0.8), mat::CLOTH);
        }
        out.push((HIPS, t.upload()));
    }
    out
}
