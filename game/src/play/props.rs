//! What townsfolk have in their hands: a cloth, a pen, a ladle, a small hammer and a lute. Local +Y is along the handle.

use super::scene::contact;
use crate::actors::{person::Person, rig::*};
use ink::{gl, mesh::*, render::*, *};

/// Closes the right hand around it, or leaves it open.
pub fn grip(p: &mut Person, name: &str) {
    p.anim.grip = !matches!(name, "" | "hand.lute" | "hand.cloth" | "hand.harp" | "hand.drum" | "hand.flute");
    p.anim.left_grip = name == "hand.lute";
    p.anim.shaft = match name { "hand.hammer" => [-0.12, 0.27], "hand.ladle" => [-0.36, 0.17], _ => [0.0; 2] };
    p.anim.handle = match name { "hand.pen" => 0.007, "hand.ladle" | "hand.rag" => 0.010, "hand.hammer" => 0.015, "mug" => 0.0395, _ => 0.016 };
}
/// Draws it where it is held.
pub fn put<'a>(s: &mut Scene<'a>, p: &Person, name: &str, mesh: &'a gl::Mesh) {
    let x = v3(1., 0., 0.);
    let fist = p.hold(HAND_R) * Mat4::trs(p.socket(false), Quat::axis(x, PI * 0.5), Vec3::ONE);
    let at = match name {
        "hand.lute" => {
            // in front of the belly, with the neck in the left hand
            let hand = p.hold(HAND_L).point(p.socket(true));
            let at = p.at(CHEST, v3(-0.035, -0.085, 0.212));
            let y = (hand - at).norm();
            let ahead = p.hold(CHEST).dir(v3(-0.1, 0.22, 1.0)).norm();
            let z = (ahead - y * ahead.dot(y)).norm();
            let q = Quat::between(Vec3::Y, y);
            let was = q.rot(v3(0., 0., 1.));
            let twist = z.dot(y.cross(was)).atan2(z.dot(was));
            Mat4::trs(at, Quat::axis(y, twist) * q, Vec3::ONE * p.scale)
        }
        "hand.harp" => {
            // upright between the hands, leaning against the shoulder
            let at = p.at(CHEST, v3(0.0, -0.05, 0.255));
            Mat4::trs(at, Quat::axis(Vec3::Y, p.yaw + 0.18) * Quat::axis(x, -0.16), Vec3::ONE * p.scale)
        }
        "hand.flute" => {
            // from the lips to between the hands
            let lips = p.at(HEAD, v3(0., 0.045, 0.118));
            let mid = p.hold(HAND_L).point(p.socket(true)).lerp(p.hold(HAND_R).point(p.socket(false)), 0.5);
            Mat4::trs(lips, Quat::between(Vec3::Y, (lips - mid).norm()), Vec3::ONE * p.scale)
        }
        "hand.drum" => {
            // the left hand holds the frame from behind, and the skin is turned to the right one
            let hand = p.hold(HAND_L).point(p.socket(true));
            let to = (p.hold(HAND_R).point(p.socket(false)) - hand).norm();
            let ahead = Quat::axis(Vec3::Y, p.yaw).rot(v3(-0.55, 0.10, 0.45)).norm();
            let y = (to * 0.35 + ahead).norm();
            Mat4::trs(hand + Vec3::Y * (0.055 * p.scale) + y * (0.050 * p.scale), Quat::between(Vec3::Y, y), Vec3::ONE * p.scale)
        }
        "hand.hammer" => p.hold(WEAPON),
        // whatever the hand does, a cloth hangs straight down
        "hand.rag" => Mat4::trs(fist.pos(), Quat::axis(Vec3::Y, p.yaw), Vec3::ONE * p.scale),
        _ => fist,
    };
    if !matches!(name, "hand.lute" | "hand.cloth" | "hand.rag" | "hand.harp" | "hand.drum" | "hand.flute") {
        contact(s, at, false, p.anim.handle);
    }
    s.fixed.push(Fixed { mesh, model: at, centre: p.pos, radius: 2.5, shadow: true, two_sided: true, flash: [0.; 4] });
}

pub fn make(name: &str) -> Builder {
    let mut b = Builder::new();
    let wood = hex(0x7a5236);
    match name {
        "hammer" => {
            b.lathe(Vec3::ZERO, &[(0., -0.12), (0.017, -0.118), (0.0155, -0.02), (0.013, 0.16), (0.013, 0.27), (0., 0.272)], 10, wood, mat::WOOD);
            b.next().cube(v3(0., 0.245, 0.012), v3(0.046, 0.050, 0.125), hex(0x8b8f98), mat::METAL);
            b.next().cube(v3(0., 0.245, 0.082), v3(0.054, 0.058, 0.020), hex(0xa5a9b2), mat::METAL);
        }
        "ladle" => {
            b.lathe(Vec3::ZERO, &[(0., -0.34), (0.009, -0.338), (0.0085, 0.0), (0.011, 0.15), (0.009, 0.17), (0., 0.172)], 8, wood, mat::WOOD);
            b.next().ball(v3(0., -0.355, 0.012), v3(0.046, 0.030, 0.046), hex(0x8a6242), mat::WOOD, 12);
        }
        "pen" => {
            // the tip down, and the feather over the thumb
            b.lathe(Vec3::ZERO, &[(0., -0.085), (0.0022, -0.070), (0.0030, 0.0), (0.0024, 0.20), (0., 0.205)], 6, hex(0xf0ead8), mat::GILL);
            for (side, w) in [(-1.0f32, 0.026f32), (1.0, 0.016)] {
                let n = 9;
                for i in 0..n {
                    let edge = |k: f32| w * (k * 3.05).sin().max(0.0).powf(0.7) * (1.0 - 0.35 * k);
                    let (a, c) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                    let at = |k: f32, x: f32| v3(side * x, 0.045 + k * 0.175, -0.018 * k * k);
                    let q = [at(a, 0.0), at(a, edge(a)), at(c, edge(c)), at(c, 0.0)];
                    b.next().quad(q, hex(0xf6f1e4), mat::GILL);
                    b.quad([q[3], q[2], q[1], q[0]], hex(0xe4dcc8), mat::GILL);
                }
            }
        }
        "rag" => {
            // held in the middle, so that both ends hang down
            let c = [hex(0xe9e2d0), hex(0xdcd3bd)];
            for side in [-1.0f32, 1.0] {
                let long = if side > 0.0 { 0.20 } else { 0.145 };
                let at = |i: usize, k: f32| {
                    let (x, y) = (i as f32 / 6.0 * 2.0 - 1.0, k * long);
                    let w = 0.018 + 0.030 * ease(0.1, 1.0, k);
                    v3(side * (0.006 + 0.008 * k) + (x * 7.0 + side).sin() * 0.007 * k, 0.012 - y, x * w)
                };
                for i in 0..6 {
                    for j in 0..5 {
                        let (a, b2) = (j as f32 / 5.0, (j + 1) as f32 / 5.0);
                        let q = [at(i, a), at(i, b2), at(i + 1, b2), at(i + 1, a)];
                        b.quad(q, c[i % 2], mat::CLOTH);
                        b.quad([q[3], q[2], q[1], q[0]], c[i % 2], mat::CLOTH);
                    }
                }
            }
        }
        "harp" => {
            // a curved neck, a pillar and a box, with eleven strings between them. They stand in the plane of y and z
            let gold = hex(0xc99a4a);
            let neck: Vec<(Vec3, f32, Rgb)> = (0..=12).map(|i| i as f32 / 12.0).map(|k| (v3(0., 0.185 + 0.070 * (k * 3.4 - 0.5).sin() - 0.03 * k, -0.115 + 0.255 * k), 0.017 - 0.004 * k, wood)).collect();
            b.tube(&neck, 9, mat::WOOD);
            let pillar: Vec<(Vec3, f32, Rgb)> = (0..=8).map(|i| i as f32 / 8.0).map(|k| (v3(0., 0.150 - 0.385 * k, 0.140 + 0.030 * (k * PI).sin() - 0.055 * k), 0.013, wood)).collect();
            b.next().tube(&pillar, 9, mat::WOOD);
            let box_: Vec<(Vec3, f32, Rgb)> = (0..=8).map(|i| i as f32 / 8.0).map(|k| (v3(0., 0.195 - 0.430 * k, -0.115 + 0.200 * k), 0.022 + 0.026 * k, hex(0x9a6a40))).collect();
            b.next().tube(&box_, 10, mat::WOOD);
            for (p, r) in [(v3(0., 0.150, 0.140), 0.022), (v3(0., -0.235, 0.085), 0.030), (v3(0., 0.200, -0.115), 0.026)] {
                b.next().ball(p, Vec3::ONE * r, gold, mat::METAL, 10);
            }
            for i in 0..11 {
                let k = (i as f32 + 1.0) / 12.0;
                let top = v3(0., 0.185 + 0.070 * (k * 3.4 - 0.5).sin() - 0.03 * k, -0.115 + 0.255 * k);
                let j = k * 0.86;
                let foot = v3(0., 0.195 - 0.430 * j, -0.115 + 0.200 * j);
                b.next().tube(&[(top, 0.0011, hex(0xf4eee0)), (foot, 0.0011, hex(0xf4eee0))], 4, mat::GILL);
            }
        }
        "flute" => {
            // the mouthpiece is where the lips are, and the rest hangs down from it
            let pale = hex(0xc79a62);
            b.lathe(Vec3::ZERO, &[(0., 0.012), (0.006, 0.010), (0.0095, -0.030), (0.0110, -0.050), (0.0092, -0.056), (0.0088, -0.300), (0.0125, -0.330), (0.0130, -0.345), (0.0080, -0.345)], 14, pale, mat::WOOD);
            for i in 0..7 {
                b.next().ball(v3(0., -0.100 - i as f32 * 0.028, -0.0086), v3(0.0034, 0.0034, 0.0016), hex(0x3a2620), mat::WOOD, 7);
            }
            for y in [-0.053, -0.312] {
                b.next().lathe(v3(0., y, 0.), &[(0.0090, -0.005), (0.0118, -0.003), (0.0118, 0.003), (0.0090, 0.005)], 14, hex(0xd9b45a), mat::METAL);
            }
        }
        "drum" => {
            // a hoop with a skin over it
            let (skin, rim) = (hex(0xe8dcc0), hex(0x7a4a30));
            b.lathe(Vec3::ZERO, &[(0.150, -0.030), (0.158, -0.030), (0.158, 0.026), (0.150, 0.026), (0.150, -0.030)], 30, rim, mat::WOOD);
            b.next().lathe(Vec3::ZERO, &[(0.156, 0.026), (0.150, 0.029), (0., 0.030)], 30, skin, mat::GILL);
            b.next().lathe(Vec3::ZERO, &[(0., 0.022), (0.150, 0.022)], 30, hex(0xc9b896), mat::GILL);
            for i in 0..12 {
                let a = i as f32 / 12.0 * TAU;
                b.next().ball(v3(a.sin() * 0.159, 0.004, a.cos() * 0.159), Vec3::ONE * 0.007, hex(0xd9b45a), mat::METAL, 6);
            }
        }
        "cloth" => {
            // bunched up in the palm, with the rest of it spread out under the hand
            let c = hex(0xe9e2d0);
            let at = |i: usize, j: usize| {
                let (u, v) = (i as f32 / 8.0 * 2.0 - 1.0, j as f32 / 8.0 * 2.0 - 1.0);
                let d = (u * u + v * v).sqrt();
                let fold = (u * 5.3 + v * 2.1).sin() * 0.006 + (v * 6.1 - u * 1.7).sin() * 0.005;
                // flat on the table at the rim, pulled up into the hand in the middle
                v3(0.030 + u * 0.085, -0.045 - 0.030 * ease(0.15, 0.8, d) + fold * d.min(1.0), 0.02 + v * 0.105)
            };
            for i in 0..8 {
                for j in 0..8 {
                    let q = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
                    let shade = if (i + j) % 2 == 0 { c } else { hex(0xe3dbc7) };
                    b.quad(q, shade, mat::CLOTH);
                    b.quad([q[3], q[2], q[1], q[0]], shade, mat::CLOTH);
                }
            }
        }
        _ => {
            // half a pear with a neck. The strings look along +Z, and the middle of the hole is the middle of it all
            let (dark, light) = (hex(0x6b3f27), hex(0xd9ab6c));
            for i in 0..7 {
                let a = (i as f32 - 3.0) / 3.0;
                b.next().ball(v3(a * 0.056, -0.045, -0.052 + 0.016 * a * a), v3(0.062, 0.168 - 0.034 * a * a, 0.062 - 0.016 * a * a), if i % 2 == 0 { dark } else { hex(0x8a5633) }, mat::WOOD, 14);
            }
            b.next().ball(v3(0., -0.045, 0.008), v3(0.128, 0.176, 0.016), light, mat::WOOD, 18);
            b.next().ball(v3(0., 0.115, 0.004), v3(0.052, 0.085, 0.016), light, mat::WOOD, 12);
            b.next().ball(v3(0., 0.0, 0.0235), v3(0.033, 0.033, 0.0035), hex(0x3a2620), mat::WOOD, 14);
            b.next().cube(v3(0., -0.125, 0.026), v3(0.075, 0.012, 0.012), dark, mat::WOOD);
            b.next().cube(v3(0., 0.315, 0.010), v3(0.040, 0.350, 0.022), hex(0x4b2d20), mat::WOOD);
            for i in 0..7 {
                b.next().cube(v3(0., 0.185 + i as f32 * 0.043, 0.0225), v3(0.041, 0.0035, 0.004), hex(0xe4d3a8), mat::GILL);
            }
            // the head bends back, with a row of pegs on each side
            let head = Mat4::trs(v3(0., 0.488, 0.006), Quat::axis(v3(1., 0., 0.), -1.05), Vec3::ONE);
            b.push(head);
            b.next().cube(v3(0., 0.058, 0.), v3(0.042, 0.118, 0.022), dark, mat::WOOD);
            for i in 0..4 {
                for s in [-1.0f32, 1.0] {
                    b.next().cube(v3(s * 0.032, 0.020 + i as f32 * 0.026, 0.), v3(0.026, 0.008, 0.012), hex(0xe4d3a8), mat::GILL);
                }
            }
            b.pop();
            for i in 0..5 {
                let x = (i as f32 - 2.0) * 0.0068;
                b.next().cube(v3(x, 0.18, 0.0285), v3(0.0014, 0.614, 0.0014), hex(0xf4eee0), mat::GILL);
            }
        }
    }
    b
}
