//! Add architectural details to the town kit. Match the dimensions of
//! whole modules, not their colour, so the different towns keep their dyes.
use super::wares;
use ink::{mesh::*, *};

#[derive(Clone, Copy)]
pub(super) enum Detail {
    Light,
    Eaves(Vec3),
    Casement { large: bool, side: bool },
    Timber { width: f32, height: f32, side: bool },
    Fringe(Rgb),
    Counter,
    Door,
    Seat,
}

pub(super) fn module(s: Vec3, lit: bool, c: Rgb) -> Option<Detail> {
    let fits = |x, y, z| (s - v3(x, y, z)).len() < 0.002;
    use Detail::*;
    Some(if lit && fits(0.44, 0.7, 0.44) {
        Light
    } else if lit && fits(1.02, 1.08, 0.1) {
        Casement {
            large: false,
            side: false,
        }
    } else if lit && (fits(1.44, 1.7, 0.56) || fits(0.56, 1.7, 1.44)) {
        Casement {
            large: true,
            side: s.x < s.z,
        }
    } else if !lit
        && s.y >= 4.8
        && s.y < 8.
        && (s.x.min(s.z) - 0.4).abs() < 0.002
        && s.x.max(s.z) > 3.
        && c.0 > 175
        && c.1 > 160
    {
        Timber {
            width: s.x.max(s.z),
            height: s.y,
            side: s.x < s.z,
        }
    } else if (s.y - 0.22).abs() < 0.001 && s.x.min(s.z) > 3. && c == hex(0x6b4538) {
        Eaves(s)
    } else if fits(0.53, 0.42, 0.06) {
        Fringe(c)
    } else if fits(3.2, 1., 1.2) {
        Counter
    } else if fits(1.5, 2.9, 0.1) {
        Door
    } else if fits(2.4, 0.12, 0.7) {
        Seat
    } else {
        return None;
    })
}

fn beam(b: &mut Builder, a: Vec3, z: Vec3, w: f32, col: Rgb) {
    b.push(Mat4::trs((a + z) * 0.5, Quat::between(Vec3::Y, (z - a).norm()), Vec3::ONE));
    b.cube(Vec3::ZERO, v3(w, (z - a).len(), w), col, mat::WOOD);
    b.pop();
}

fn detail(b: &mut Builder, item: Detail, seed: f32, fine: bool) {
    use Detail::*;
    let (oak, dark, brass, ink) = (hex(0x81482d), hex(0x492834), hex(0xe4ac57), hex(0x263049));
    let enamel = hex([0x206065, 0x922f40, 0x334777, 0x397561][seed.abs() as usize % 4]);
    match item {
        Timber { width, height, side } => {
            if side {
                b.push(Mat4::trs(Vec3::ZERO, Quat::axis(Vec3::Y, PI * 0.5), Vec3::ONE));
            }
            let n = (width / 3.2).round().max(1.) as usize;
            let (low, high) = (height * 0.06 + 0.07, height * 0.5 - 0.18);
            let span = width / n as f32;
            for face in [-1., 1.] {
                let at = |x, y| v3(x, y, 0.211 * face);
                b.cube(at(0., low), v3(width, 0.15, 0.18), dark, mat::WOOD);
                b.cube(at(0., high - 0.125), v3(width, 0.10, 0.23), oak, mat::WOOD);
                for i in 0..n {
                    let x = (i as f32 + 0.5) * span - width * 0.5;
                    for sign in [-1., 1.] {
                        let corner = x + sign * span * 0.5;
                        beam(b, at(corner, high), at(x + sign * 0.05, low), 0.135, dark);
                        if fine {
                            b.cube(at(x + sign * span * 0.33, high - 0.1), v3(0.11, 0.34, 0.34), oak, mat::WOOD);
                        }
                    }
                    b.cube(at(x, (low + high) * 0.5), v3(0.15, high - low, 0.16), oak, mat::WOOD);
                    if fine {
                        b.ball(
                            at(x, low + 0.16) + v3(0., 0., 0.09 * face),
                            Vec3::ONE * 0.063,
                            brass,
                            mat::METAL,
                            6,
                        );
                    }
                }
            }
            if side {
                b.pop();
            }
        }
        Casement { large, side } => {
            let (w, h, d): (f32, f32, f32) = if large { (0.89, 0.97, 0.30) } else { (0.60, 0.65, 0.087) };
            // In the hall kit the panes go all the way through the wall.
            for j in 0..if side { 2 } else { 1 } {
                let angle = if side { PI * (0.5 + j as f32) } else { 0. };
                b.push(Mat4::trs(Vec3::ZERO, Quat::axis(Vec3::Y, angle), Vec3::ONE));
                let at = |x, y, z| v3(x, y, d + z);
                if large || seed.abs() as usize % 3 == 0 {
                    let arch = super::built::frontier::model(include_bytes!("../../assets/tracery.mesh"), None);
                    b.push(Mat4::trs(at(0.,0.,0.067), Quat::ID, v3(w/0.55,h/0.56,1.)));
                    b.append(&arch.verts, &arch.idx);
                    b.pop();
                }
                b.cube(at(0., h, 0.06), v3(2. * w + 0.26, 0.13, 0.39), dark, mat::WOOD);
                b.cube(at(0., h + 0.073, 0.115), v3(2. * w + 0.32, 0.065, 0.42), enamel, mat::WOOD);
                b.cube(at(0., -h, 0.06), v3(2. * w + 0.24, 0.105, 0.43), oak, mat::WOOD);
                for s in [-1., 1.] {
                    beam(b, at(s * w, h - 0.38, 0.02), at(s * w, h - 0.075, 0.2), 0.075, oak);
                    b.cube(at(s * w, 0., 0.), v3(0.08, h * 2., 0.12), oak, mat::WOOD);
                    if fine {
                        b.cube(at(s * w * 0.82, 0., 0.02), v3(0.027, h * 1.76, 0.033), brass, mat::METAL);
                        b.cube(at(s * w, h - 0.09, 0.14), v3(0.127, 0.11, 0.23), brass, mat::METAL);
                    }
                }
                if fine {
                    b.cube(at(0., h, 0.26), v3(2. * w + 0.29, 0.037, 0.032), brass, mat::METAL);
                    b.ball(at(0., h, 0.28), v3(0.092, 0.136, 0.055), brass, mat::METAL, 8);
                    b.ball(at(0., h, 0.317), v3(0.062, 0.085, 0.039), enamel, mat::METAL, 7);
                }
                if large && !side {
                    b.cube(at(0., -h + 0.126, 0.176), v3(1.68, 0.217, 0.32), enamel, mat::WOOD);
                    b.cube(at(0., -h + 0.225, 0.18), v3(1.72, 0.041, 0.36), brass, mat::METAL);
                    for i in 0..8 {
                        b.push(Mat4::trs(
                            at((i as f32 - 3.5) * 0.202, -h + 0.27, 0.186),
                            Quat::ID,
                            Vec3::ONE * 1.29,
                        ));
                        wares::blossoms(
                            b,
                            hex([0xf66b82, 0xffcb55, 0xf6dacc, 0xa37ce6][(i + seed.abs() as usize) % 4]),
                            seed + i as f32,
                            fine as usize,
                        );
                        b.pop();
                    }
                }
                b.pop();
            }
        }
        Eaves(size) => {
            for i in 0..4 {
                let (w, d) = if i % 2 == 0 { (size.x, size.z) } else { (size.z, size.x) };
                b.push(Mat4::trs(Vec3::ZERO, Quat::axis(Vec3::Y, PI * 0.5 * i as f32), Vec3::ONE));
                let at = |x, y| v3(x, y, d * 0.5);
                b.cube(at(0., -0.095), v3(w, 0.12, 0.16), dark, mat::WOOD);
                for s in [-1., 1.] {
                    let end = s * (w * 0.5 - 0.18);
                    b.cube(at(end, -0.29), v3(0.20, 0.68, 0.25), oak, mat::WOOD);
                    beam(b, at(end, -1.19), at(end - s * 0.92, -0.12), 0.125, dark);
                    if fine {
                        b.cube(at(end, -0.51), v3(0.235, 0.067, 0.27), brass, mat::METAL);
                        b.cube(at(end, -0.21), v3(0.246, 0.132, 0.33), enamel, mat::WOOD);
                    }
                }
                if fine {
                    let count = (w / 0.55) as usize;
                    for k in 1..count {
                        b.cube(
                            at(w * (k as f32 / count as f32 - 0.5), -0.116),
                            v3(0.11, 0.26, 0.25),
                            oak,
                            mat::WOOD,
                        );
                    }
                }
                b.pop();
            }
        }
        Light => {
            // Copper collars, cast feet, four corner ribs and an acorn finial.
            for (r, y) in [
                (0.23, -3.12),
                (0.115, -2.91),
                (0.123, -0.81),
                (0.322, -0.40),
                (0.293, 0.335),
                (0.105, 0.81),
            ] {
                b.lathe(
                    Vec3::ZERO,
                    &[(r * 0.68, y - 0.08), (r, y - 0.028), (r, y + 0.019), (r * 0.68, y + 0.056)],
                    if fine { 20 } else { 8 },
                    brass,
                    mat::METAL,
                );
            }
            for i in 0..4 {
                let (s, c) = (PI * (0.25 + 0.5 * i as f32)).sin_cos();
                let at = |r, y| v3(s * r, y, c * r);
                b.bar(at(0.318, -0.38), at(0.318, 0.36), 0.033, 0.027, 6, ink, mat::METAL);
                b.bar(at(0.10, -0.79), at(0.306, -0.44), 0.028, 0.05, 6, dark, mat::METAL);
                if fine {
                    let arch: Vec<_> = (0..=10)
                        .map(|k| {
                            let t = k as f32 / 10.;
                            (at(0.32 * (1. - t) + 0.13 * t, 0.34 + 0.39 * t), 0.014, brass)
                        })
                        .collect();
                    b.tube(&arch, 5, mat::METAL);
                }
            }
            b.lathe(Vec3::ZERO, &[(0.065, 0.8), (0.09, 0.925), (0., 1.10)], 8, brass, mat::METAL);
        }
        Fringe(c) => {
            let edge = |t: f32| v3(t * 0.265, -0.205 - 0.16 * (1. - t * t), 0.032);
            for j in 0..10 {
                let t = j as f32 * 0.2 - 1.;
                let (a, z) = (edge(t), edge(t + 0.2));
                b.tri([v3(0., -0.18, 0.032), a, z], c, mat::CLOTH);
                b.bar(a, z, 0.013, 0.013, 5, brass, mat::METAL);
            }
            b.bar(edge(-1.), edge(-1.) - Vec3::Y * 0.195, 0.013, 0.033, 6, brass, mat::CLOTH);
        }
        Counter => {
            for y in [-0.39, 0.42] {
                b.cube(v3(0., y, 0.), v3(3.34, 0.12, 1.33), dark, mat::WOOD);
                b.cube(v3(0., y, 0.668), v3(3.34, 0.025, 0.038), brass, mat::METAL);
            }
            for x in [-1.52, 0., 1.52] {
                b.cube(v3(x, 0., 0.61), v3(0.135, 0.89, 0.105), oak, mat::WOOD);
                for y in [-0.27, 0.3] {
                    b.ball(v3(x, y, 0.675), Vec3::ONE * 0.039, brass, mat::METAL, 7);
                }
            }
            for s in [-1., 1.] {
                beam(b, v3(s * 0.13, -0.34, 0.6), v3(s * 1.45, 0.36, 0.6), 0.088, dark);
            }
        }
        Door => {
            let ring = super::built::frontier::model(include_bytes!("../../assets/knocker.mesh"), None);
            b.push(Mat4::trs(v3(0.42,0.28,0.065),Quat::ID,Vec3::ONE));
            b.append(&ring.verts, &ring.idx);
            b.pop();
            for y in [-1.19, 0., 1.19] {
                b.cube(v3(0., y, 0.055), v3(1.48, 0.097, 0.067), dark, mat::WOOD);
                b.cube(v3(-0.49, y, 0.098), v3(0.52, 0.075, 0.04), brass, mat::METAL);
            }
            for x in [-0.666, 0.666] {
                b.cube(v3(x, 0., 0.05), v3(0.092, 2.88, 0.085), oak, mat::WOOD);
            }
        }
        Seat => {
            for x in [-1., 1.] {
                beam(b, v3(x, -0.25, -0.33), v3(x, 0.66, -0.48), 0.086, dark);
                b.ball(v3(x, 0.66, -0.48), Vec3::ONE * 0.072, brass, mat::METAL, 9);
            }
            for y in [0.28, 0.51] {
                b.cube(v3(0., y, -0.33 - y * 0.17), v3(2.39, 0.185, 0.075), oak, mat::WOOD);
            }
        }
    }
}

pub(super) type Kit = Vec<(Detail, Vec3, Quat)>;
pub(super) fn make(kit: &Kit, fine: bool) -> Builder {
    let mut b = Builder::new();
    for &(item, p, q) in kit {
        b.next().push(Mat4::trs(p, q, Vec3::ONE));
        detail(&mut b, item, p.x * 7.9 + p.z * 2.7, fine);
        b.pop();
    }
    b
}

/// Raised mouldings follow the existing twenty-eight coping stones. Keep
/// all new stonework outside the water sheets and below the rim of the pool.
pub(super) fn basin(b: &mut Builder, p: Vec3) {
    let (blue, gold, stone) = (hex(0x235366), hex(0xe4b466), hex(0xf2e5ce));
    b.next().lathe(
        p,
        &[(4.87, 0.01), (4.87, 0.08), (4.80, 0.15), (4.72, 0.18), (4.68, 0.19)],
        112,
        stone,
        mat::STONE,
    );
    b.next().lathe(
        p,
        &[(4.71, 0.16), (4.75, 0.20), (4.736, 0.55), (4.695, 0.59)],
        112,
        blue,
        mat::METAL,
    );
    for y in [0.20, 0.55, 0.688, 0.94] {
        b.lathe(
            p,
            &[(4.69, y - 0.042), (4.77, y - 0.025), (4.77, y + 0.012), (4.68, y + 0.028)],
            112,
            gold,
            mat::METAL,
        );
    }
    for i in 0..28 {
        let angle = i as f32 * TAU / 28.;
        b.push(Mat4::trs(p, Quat::axis(Vec3::Y, angle), Vec3::ONE));
        let pt = |x, y| v3(x, y, 4.76);
        for s in [-1., 1.] {
            for y in [0.25, 0.50] {
                b.bar(pt(0., y), pt(0.37 * s, 0.375), 0.018, 0.012, 6, gold, mat::METAL);
            }
        }
        b.ball(pt(0., 0.38), v3(0.087, 0.086, 0.06), stone, mat::STONE, 9);
        if i % 2 == 0 {
            let foot = v3(0., 0., 4.57);
            b.next().lathe(
                foot,
                &[
                    (0.34, 0.),
                    (0.34, 0.15),
                    (0.27, 0.21),
                    (0.24, 0.73),
                    (0.33, 0.84),
                    (0.33, 0.99),
                    (0.26, 1.05),
                    (0., 1.05),
                ],
                8,
                stone,
                mat::STONE,
            );
            b.lathe(
                foot,
                &[(0.26, 0.71), (0.29, 0.74), (0.29, 0.8), (0.25, 0.81)],
                8,
                gold,
                mat::METAL,
            );
            b.ball(v3(0., 0.86, 4.91), v3(0.076, 0.119, 0.055), blue, mat::METAL, 10);
        }
        b.pop();
    }
    // A pierced crown around the crystal.
    for i in 0..6 {
        let angle = TAU * i as f32 / 6.;
        let ray = v3(angle.sin(), 0., angle.cos());
        let points: Vec<_> = (0..=24)
            .map(|k| {
                let t = k as f32 / 24.;
                (
                    p + Vec3::Y * (3.52 + 2.35 * t) + ray * (0.14 + 0.49 * (PI * t).sin() + 0.16 * t),
                    0.052 - 0.039 * t,
                    gold,
                )
            })
            .collect();
        b.tube(&points, 8, mat::METAL);
        b.ball(points[24].0, Vec3::ONE * 0.058, hex(0x92f4ff), mat::GLOW, 8);
    }
}

#[test]
fn detail_levels_share_the_kit_and_keep_its_origin() {
    let origin = v3(35., 12., -19.);
    let r = Quat::axis(Vec3::Y, PI * 0.5);
    for item in [
        Detail::Light,
        Detail::Casement {
            large: true,
            side: false,
        },
        Detail::Timber {
            width: 7.,
            height: 5.,
            side: true,
        },
        Detail::Eaves(v3(6., 0.22, 7.)),
        Detail::Fringe(hex(0xffcc88)),
        Detail::Counter,
        Detail::Door,
        Detail::Seat,
    ] {
        let kit = vec![(item, origin, r)];
        let standard = make(&kit, false);
        let fine = make(&kit, true);
        assert!(fine.idx.len() >= standard.idx.len());
        for b in [&standard, &fine] {
            assert!(!b.idx.is_empty());
            assert!(b.idx.iter().all(|&i| (i as usize) < b.verts.len()));
            assert!(b.verts.iter().all(|v| (v.pos - origin).len() < 6.));
        }
    }
    assert!(module(v3(1.02, 1.08, 0.10), false, hex(0xffffff)).is_none());
}
