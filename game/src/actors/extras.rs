//! What some people have on their heads and behind them: horns, ears, manes, crowns, helmets and tails.

use super::body::*;
use super::outfit::Outfit;
use super::person::Look;
use super::rig::*;
use ink::mesh::*;
use ink::*;

pub(super) fn tail_root(b: &Body) -> Vec3 {
    v3(0., 0.045, b.ring(b.at.hip.y + 0.045, PI, -0.012).z)
}
/// The point on the head in a direction from its middle, a little way out.
pub(super) fn on(b: &Body, yaw: f32, up: f32, out: f32) -> (Vec3, Vec3) {
    let c = b.skull;
    let d = v3(yaw.sin() * up.cos(), up.sin(), yaw.cos() * up.cos());
    let mut r = 0.22 * b.big;
    for _ in 0..18 {
        r -= (b.skin(c + d * r, 0.04) - out) * 0.7;
    }
    (c + d * r - v3(0., b.at.head, 0.), d)
}
// Shared by the ear mesh and the opening in the hair. In head-bone space.
pub(crate) fn ear_base(b: &Body, kin: u8, sign: f32) -> (Vec3, Vec3, f32, f32, f32) {
    let (side, tall, wide, round) = [
        (0.62, 0.105, 0.052, 0.0), (0.60, 0.120, 0.055, 0.0),
        (0.66, 0.135, 0.060, 0.0), (0.34, 0.240, 0.038, 0.6),
        (0.80, 0.070, 0.050, 1.0), (0.82, 0.072, 0.050, 1.0),
    ][kin.clamp(1, 6) as usize - 1];
    let (root, d) = on(b, sign * 1.25, 1.35 - side * 0.8, 0.);
    (root - d * (0.003 * b.big), v3(d.x * 0.8, 1.2, -0.05).norm(),
     tall * b.ear_scale(true).y, wide * b.ear_scale(true).x, round)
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
/// How far down a helmet reaches in that direction, as an angle from the middle of the head.
fn rim(yaw: f32) -> f32 {
    if yaw.cos() > 0.45 { 0.42 } else { lerp(0.42, -0.42, ((0.45 - yaw.cos()) / 0.8).clamp(0.0, 1.0)) }
}
/// Hair lies flat under a helmet, and comes out again below the edge of it.
pub(super) fn tucked(b: &Body, hair: &mut [ink::mesh::SkinVert]) {
    for v in hair {
        let d = v.v.pos - b.skull;
        let l = d.len().max(1e-4);
        let below = rim(d.x.atan2(d.z)) - (d.y / l).clamp(-1.0, 1.0).asin();
        if below > 0.30 {
            continue;
        }
        if below < 0.02 {
            // and does not sway in there
            (v.bones, v.weights) = ([HEAD as u8, 0, 0, 0], [255, 0, 0, 0]);
        }
        let most = 0.019 * b.big.min(1.15) + (below - 0.03).max(0.0) * 0.20;
        for _ in 0..10 {
            let out = b.skin(v.v.pos, 0.04) - most;
            if out <= 0.0004 {
                break;
            }
            v.v.pos -= d * (out / l);
        }
    }
}
pub fn worn(b: &Body, l: &Look) -> Vec<(usize, gl::Mesh)> {
    let e = l.extra;
    let mut out = Vec::new();
    let mut h = Builder::new();
    let mut any = false;
    // those who chose their fur have ears and tail of it
    let fur = if l.wear.chosen { e.fur } else { l.hair };
    if e.horns > 0.0 {
        any = true;
        let c = if l.wear.chosen { e.horn } else { l.hair.lit(0.55).mix(hex(0x4a3038), 0.6) };
        for s in [-1.0f32, 1.0] {
            let (p, d) = on(b, s * 0.62, 0.95, -0.006);
            // out and back, then up in a curve
            let mut a = p;
            let len = 0.041 * e.horns.powf(0.8);
            let mut line = Vec::new();
            for i in 0..=18 {
                let t = i as f32 / 18.0;
                // rings of growth near the root
                let r = 0.0215 * (1.0 - t).powf(0.75) * (0.7 + 0.3 * e.horns) + 0.0015;
                line.push((a, r * (1.0 + 0.07 * (t * 60.0).sin() * (1.0 - t)), c.mix(hex(0xe8d8c0), (t - 0.3).max(0.0) * 0.6)));
                // outwards and back first, then up with the tips forward
                let dir = v3(d.x * (1.9 - t * 2.6), 0.42 + t * 0.95, -0.55 * (1.0 - t * 1.35)).norm();
                a += dir * (len * 0.5);
            }
            h.next().tube(&line, 14, mat::PLAIN);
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
        // the joint of the head lies that much behind the middle of the body
        let fore = v3(0., 0., 0.012);
        // a bowl over the crown of the head, open towards the face
        let (n, m) = (30, 9);
        let pt = |i: usize, j: usize| {
            let a = i as f32 / n as f32 * TAU;
            let (p, d) = on(b, a, lerp(rim(a), PI / 2.0 - 0.001, j as f32 / m as f32), 0.030);
            (p + fore, d)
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
        let t = on(b, 0.0, PI / 2.0 - 0.01, 0.03).0 + fore;
        h.next().ball(t, Vec3::ONE * 0.016, gold, mat::METAL, 8);
        // a plume behind
        for i in 0..7 {
            let k = i as f32 / 7.0;
            let p = |k: f32| t + v3(0., 0.05 * (k * 3.0).min(1.0) - 0.17 * k * k, -0.03 - 0.17 * k);
            h.next().bar(p(k), p(k + 1.0 / 7.0), 0.012 + 0.018 * (k * PI).sin(), 0.012 + 0.018 * ((k + 1.0 / 7.0) * PI).sin(), 8, l.second, mat::CLOTH);
        }
    }
    if e.glasses && !e.full {
        any = true;
        let gold = hex(0xdba544);
        let g = b.girth();
        let c = |s: f32| v3(s * (0.0345 + (b.b.gap - 0.5) * 0.006) * b.big * g, b.skull.y - b.at.head + (-0.0100 + (b.b.eye_y - 0.5) * 0.008) * b.big, b.skull.z + 0.1010 * b.big);
        for s in [-1.0f32, 1.0] {
            let (c, r) = (c(s), 0.0240 * b.big);
            let p = |i: usize| {
                let a = i as f32 / 24.0 * TAU;
                c + v3(a.sin() * r, a.cos() * r, -(a.sin() * r * s).max(-0.004) * 0.35)
            };
            for i in 0..24 {
                h.next().bar(p(i), p(i + 1), 0.0013, 0.0013, 5, gold, mat::METAL);
            }
            let temple = v3(s * 0.0800 * b.big * g, c.y + 0.004, b.skull.z + 0.010);
            h.next().bar(p(if s > 0.0 { 6 } else { 18 }), temple, 0.0013, 0.0013, 5, gold, mat::METAL);
        }
        let k = 0.0240 * b.big;
        h.next().bar(c(-1.0) + v3(k, 0.003, 0.), c(1.0) + v3(-k, 0.003, 0.), 0.0013, 0.0013, 5, gold, mat::METAL);
    }
    // hats sit on the hair
    let top = |up: f32, out: f32| {
        let (f, _) = on(b, 0.0, up, out);
        let (s, _) = on(b, PI / 2.0, up, out);
        let (k, _) = on(b, PI, up, out);
        (v3(0., f.y, (f.z + k.z) * 0.5), s.x.abs().max((f.z - k.z) * 0.5))
    };
    let own = l.wear.chosen && l.wear.own == 0;
    if l.wear.hat && !e.helm {
        any = true;
        let (cloth, edge) = (l.main, hex(0xdba544));
        let (c, r) = top(0.62, 0.030);
        let tilt = |p: Vec3| Mat4::trs(c, Quat::axis(v3(1., 0., 0.), -0.13), Vec3::ONE).point(p);
        let hat = super::tailor::HAT.piece(0).expect("Blender hat");
        let n = hat.cols;
        let pt = |j: usize, i: usize| {
            let p = hat.point(j, i);
            let u = (2.*i as f32/n as f32).min(2.-2.*i as f32/n as f32);
            let stitch = super::tailor::HAT.sample(u,j as f32/(hat.rows()-1) as f32);
            let a = TAU*i as f32/n as f32;
            tilt(v3(p.x*r/0.12 + stitch.relief*a.sin(), p.y+stitch.hem, p.z*r/0.12+stitch.relief*a.cos()))
        };
        h.next();
        for j in 0..hat.rows() - 1 {
            for i in 0..n {
                let u = 1.-(2.*(i as f32+0.5)/n as f32-1.).abs();
                let fabric = super::tailor::HAT.sample(u,j as f32/(hat.rows()-1) as f32).dye(cloth,0.8);
                h.quad([pt(j, i), pt(j, i + 1), pt(j + 1, i + 1), pt(j + 1, i)], fabric, mat::CLOTH);
            }
        }
        for i in 0..n {
            let a = |i: usize| i as f32 / n as f32 * TAU;
            let p = |i: usize, y: f32| tilt(v3(a(i).sin() * r * 1.02, y, a(i).cos() * r * 1.02));
            h.next().quad([p(i, 0.018), p(i + 1, 0.018), p(i + 1, 0.046), p(i, 0.046)], edge, mat::CLOTH);
        }
        h.next().ball(tilt(v3(0., 0.032, r * 1.03)), v3(0.014, 0.019, 0.008), hex(crate::play::sheet::gems('a', l.wear.tier.max(1) as usize).0), mat::GLOW, 10);
    }
    if own && l.outfit == Outfit::Smith && !e.helm {
        any = true;
        let (c, r) = top(0.50, 0.034);
        let red = l.wear.scarf.unwrap_or(hex(0xa93a3f));
        ring(&mut h, c, [r * 0.98, r], 0.016, 0.0115, red, mat::CLOTH);
        for s in [-1.0f32, 1.0] {
            let p = c + v3(s * 0.006, 0.0, -r - 0.006);
            h.next().bar(p, p + v3(s * 0.030, -0.085, -0.020), 0.011, 0.017, 6, red, mat::CLOTH);
        }
    }
    if own && l.outfit == Outfit::Coat && !e.helm {
        any = true;
        let (c, r) = top(0.56, 0.034);
        ring(&mut h, c, [r * 0.98, r], 0.0, 0.0085, hex(0x5a3a28), mat::WOOD);
        for s in [-1.0f32, 1.0] {
            let p = c + v3(s * 0.034, 0.004, r - 0.004);
            let d = v3(s * 0.10, 0.22, 1.0).norm();
            h.next().bar(p, p + d * 0.026, 0.027, 0.029, 16, hex(0xb08a4c), mat::METAL);
            h.next().bar(p + d * 0.0262, p + d * 0.0285, 0.0225, 0.0200, 16, hex(0xf0b050), mat::GLOW);
        }
    }
    if any {
        out.push((HEAD, h.upload()));
    }
    let hide = hex(0x3a1f2f);
    // tails, from the small of the back
    if matches!(e.kin, 1..=6) || l.build.race == Race::Demon {
        let mut t = Builder::new();
        let start = tail_root(b);
        let (len, r, tip, bend) = match e.kin {
            1 => (0.72, 0.020, fur.lit(0.8), 0.9),
            2 => (0.52, 0.055, fur.lit(1.25), 0.25),
            3 => (0.62, 0.075, hex(0xf6efe4), 0.35),
            4 => (0.07, 0.050, hex(0xf6efe4), 0.0),
            5 => (0.06, 0.045, fur, 0.0),
            6 => (0.78, 0.014, fur.lit(0.6), 0.9),
            _ => (0.86, 0.016, hide, 1.0),
        };
        let n = 12;
        let p = |k: f32| {
            if len < 0.1 { return start + v3(0., len * k * 0.24, -len * k * 1.45); }
            if matches!(e.kin, 2 | 3) {
                // A soft S curve, leaving the pelvis before dropping and lifting the tip.
                return start + v3(0.16 * len * k*k, len * (0.08*k - 1.12*k*k + 0.82*k.powi(4)),
                    -len * (0.98*k - 0.31*k*k + 0.08*k.powi(3)));
            }
            let curl = k.powi(4) * bend;
            start + v3(0.055 * bend * k * k, len * (-0.84 * k * k + 0.44 * curl),
                -len * (0.90 * k - 0.31 * k * k + 0.09 * curl))
        };
        let w = |k: f32| match e.kin {
            2 | 3 => r * (0.43 + 0.69 * (PI * k).sin()) * ease(1.03,0.78,k).sqrt(),
            4 | 5 => r * (1.0 - (k * 1.65 - 0.65).powi(2)).max(0.0).sqrt(),
            _ => r * (1.12 - 0.57 * k),
        };
        let skin = if e.kin == 0 { l.skin.mix(hide, 0.55) } else { fur };
        let line: Vec<(Vec3, f32, Rgb)> = (0..=n * 3).map(|i| {
            let k = i as f32 / (n * 3) as f32;
            // bushy ones have locks along them, and all end in a tip
            let lock = if (2..=5).contains(&e.kin) { 1.0 + 0.018 * (k * 34.0).sin().abs() } else { 1.0 };
            let end = ((1.0 - k) * 12.0).min(1.0).sqrt();
            (p(k), (w(k) * lock * end).max(0.0015), if matches!(e.kin, 2 | 3) { skin.mix(tip, ease(0.64, 0.79, k)) } else { skin })
        }).collect();
        t.tube(&line, 20, if e.kin == 0 { mat::CLOTH } else { mat::HAIR });
        if matches!(e.kin, 2 | 3) {
            for j in 0..32 {
                let k = 0.22 + 0.56 * (j as f32 / 32.);
                let a = j as f32 * 2.4;
                let axis = (p(k+0.01)-p(k)).norm();
                let side = Vec3::Y.cross(axis).norm();
                let dir = side*a.cos()+axis.cross(side)*a.sin();
                let tuft = [0.,0.055,0.12].map(|u| {
                    let col = skin.mix(tip,ease(0.62,0.74,k+u)).lit(0.91+u);
                    (p(k+u)+dir*(w(k+u)*(0.78+u*2.7)), r*(0.24-1.96*u), col)
                });
                t.tube(&tuft,6,mat::HAIR);
            }
        }
        if e.kin == 6 {
            t.next().ball(p(1.0), v3(0.035, 0.05, 0.035), tip, mat::CLOTH, 8);
        }
        if e.kin == 0 {
            let q = p(1.0);
            for s in [-1.0f32, 1.0] {
                t.next().bar(q + v3(0., 0.01, 0.01), q + v3(s * 0.045, -0.020, -0.075), 0.020, 0.0015, 4, hide, mat::CLOTH);
            }
        }
        out.push((HIPS, t.upload()));
    }
    if e.wings > 0.0 {
        let cape = if l.wear.cape.is_some() || l.outfit == Outfit::Coat { 0.085 } else { 0.035 };
        out.push((CHEST, wings(b, e.wings, hide, cape).upload()));
    }
    out
}
/// Bat wings between the shoulder blades, half folded.
fn wings(b: &Body, k: f32, hide: Rgb, clearance: f32) -> Builder {
    let mut w = Builder::new();
    let y = b.at.shoulder.y - b.at.chest - 0.02;
    let z = b.ring(b.at.shoulder.y - 0.06, PI, 0.0).z;
    for s in [-1.0f32, 1.0] {
        let root = v3(s * 0.045, y, z - clearance);
        let p = |x: f32, up: f32, d: f32| root + v3(s * x * k, up * k, d * (0.6 + 0.4 * k));
        let wrist = p(0.27, 0.33, -0.15);
        let tips = [p(0.62, 0.20, -0.26), p(0.64, -0.14, -0.28), p(0.47, -0.42, -0.25), p(0.20, -0.46, -0.16)];
        // skin between the fingers, hanging in between them
        let fan: Vec<Vec3> = std::iter::once(wrist).chain(tips).chain([root]).collect();
        w.next();
        for i in 1..fan.len() - 1 {
            let (a, c) = (fan[i], fan[i + 1]);
            const N: usize = 7;
            const M: usize = 5;
            let q = |i: usize, j: usize| {
                let (u, v) = (i as f32 / N as f32, j as f32 / M as f32);
                let edge = lerp3(a, c, u);
                let sag = (u * PI).sin();
                let e = edge + (wrist - edge) * (0.24 * sag);
                lerp3(wrist, e, v) + v3(0., 0., 0.030 * sag * v)
            };
            for i in 0..N {
                for j in 0..M {
                    let f = [q(i, j), q(i + 1, j), q(i + 1, j + 1), q(i, j + 1)];
                    w.quad(f, hide.lit(1.25), mat::CLOTH);
                    // the other side of the same skin
                    w.quad([f[3], f[2], f[1], f[0]].map(|p| p + v3(0., 0., -0.004)), hide, mat::CLOTH);
                }
            }
        }
        let bone = hide.lit(0.62);
        let shoulder = root + v3(0., -0.024, clearance + 0.019);
        w.next().tube(&[(shoulder,0.034,bone), (root,0.028,hide),
            (root.lerp(wrist,0.21),0.019,bone)], 12, mat::PLAIN);
        w.next().tube(&[(root,0.021,bone), (root.lerp(wrist,0.50),0.016,hide),
            (wrist,0.015,bone)], 12, mat::PLAIN);
        w.ball(wrist, v3(0.018,0.018,0.018),bone,mat::PLAIN,6);
        for t in tips {
            w.next().bar(wrist, t, 0.0095, 0.0025, 6, bone, mat::PLAIN);
        }
        w.next().bar(wrist, wrist + v3(s * 0.010, 0.060, 0.012), 0.011, 0.001, 6, hex(0xe8dcc8), mat::PLAIN);
    }
    w
}
fn lerp3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::{hair::Style, person::Draft};
    #[test]
    fn no_hair_comes_through_a_helmet() {
        for (style, female) in [(Style::Short, false), (Style::Long, true)] {
            let mut look = Look { style, tall: 0.55, ..Default::default() };
            (look.build.female, look.extra.helm) = (female, true);
            if !female {
                // one of the guards
                look = crate::play::people::LOOKS.iter().find(|l| l.helm).unwrap().look(77);
            }
            let d = Draft::new(look, 0.7);
            let b = Body::new(d.look.build);
            for (k, m) in d.drawn().into_iter().enumerate() {
                let mut worst = (-1.0, Vec3::ZERO, 0, [0u8; 4]);
                for v in m.verts.iter().filter(|v| v.v.pos.y > b.at.head) {
                    let d = v.v.pos - b.skull;
                    let (yaw, up) = (d.x.atan2(d.z), (d.y / d.len()).clamp(-1.0, 1.0).asin());
                    if up > rim(yaw) + 0.02 {
                        let out = d.len() - (on(&b, yaw, up, 0.030).0 + v3(0., b.at.head, 0.) - b.skull).len();
                        if out > worst.0 {
                            worst = (out, v3(yaw, up, d.len()), v.v.colour[3], v.bones);
                        }
                    }
                }
                assert!(worst.0 < -0.005, "{style:?}, {k}: {worst:?}");
            }
        }
    }
}
