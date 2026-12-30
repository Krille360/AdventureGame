//! Engraved field equipment. Local +Y along the haft or out of the boss.
use ink::{mesh::*, *};

/// How big the head of a hammer is, next to that of the first one.
pub fn size(tier: usize) -> f32 {
    1. + lore::arms::tier(tier) as f32 * 0.036
}
pub fn hammer(n: usize) -> Builder {
    let tier = lore::arms::tier(n);
    let made = lore::arms::manner('w', n);
    let (steel, trim) = if n == tier { crate::actors::outfit::METALS[tier] } else { (made.look[0], made.look[1]) };
    let (steel, gold, blue) = (hex(steel), hex(trim), hex(0x243558));
    let mut b = Builder::new();
    b.lathe(
        Vec3::ZERO,
        &[
            (0., -0.412),
            (0.061, -0.36),
            (0.049, -0.31),
            (0.032, -0.29),
            (0.032, 0.65),
            (0.05, 0.89),
        ],
        16,
        hex(0x573025),
        mat::WOOD,
    );
    for j in 0..15 {
        let y = -0.265 + j as f32 * 0.042;
        b.lathe(
            Vec3::ZERO,
            &[(0.032, y), (0.035, y + 0.006), (0.034, y + 0.035), (0.032, y + 0.042)],
            12,
            hex(if j % 2 == 0 { 0x543842 } else { 0x6a4537 }),
            mat::WOOD,
        );
    }
    for y in [-0.31, 0.37, 0.59, 0.725] {
        b.next().lathe(
            Vec3::Y * y,
            &[(0.031, -0.015), (0.046, -0.009), (0.045, 0.015), (0.031, 0.023)],
            16,
            gold,
            mat::METAL,
        );
    }
    b.next().lathe(
        Vec3::ZERO,
        &[
            (0.02, 0.69),
            (0.055, 0.73),
            (0.079, 0.84),
            (0.139, 0.91),
            (0.075, 1.31),
            (0., 1.49),
        ],
        8,
        steel,
        mat::METAL,
    );
    let head = Vec3::Y * 1.08;
    let size = size(tier);
    b.push(Mat4::trs(head, Quat::axis(v3(1., 0., 0.), PI * 0.5), Vec3::ONE * size));
    b.next().lathe(
        Vec3::ZERO,
        &[(0.19, -0.246), (0.213, -0.155), (0.226, 0.), (0.213, 0.155), (0.19, 0.246)],
        8,
        blue,
        mat::METAL,
    );
    for side in [-1., 1.] {
        b.push(Mat4::trs(
            Vec3::ZERO,
            Quat::axis(v3(1., 0., 0.), (1. - side) * PI * 0.5),
            Vec3::ONE,
        ));
        b.next().lathe(
            Vec3::ZERO,
            &[
                (0.195, 0.14),
                (0.232, 0.165),
                (0.236, 0.193),
                (0.19, 0.218),
                (0.225, 0.24),
                (0.23, 0.295),
                (0.201, 0.318),
                (0., 0.318),
            ],
            8,
            steel,
            mat::METAL,
        );
        for y in [0.135, 0.252] {
            b.next().lathe(
                Vec3::ZERO,
                &[(0.207, y - 0.022), (0.24, y - 0.012), (0.24, y + 0.012), (0.211, y + 0.019)],
                8,
                gold,
                mat::METAL,
            );
        }
        b.pop();
        let loc = |x: f32| v3(x * side, 0., 0.);
        b.next().bar(loc(0.175), loc(0.221), 0.143, 0.124, 4, gold, mat::METAL);
        b.next().bar(loc(0.22), loc(0.235), 0.099, 0.07, 8, steel, mat::METAL);
        b.ball(
            loc(0.235),
            v3(0.042, 0.067, 0.067),
            if made.look[2] > 0 { hex(made.look[2]) } else if tier < 4 { hex(0x27dbff) } else { gold },
            if made.look[2] > 0 { mat::GLOW } else { mat::METAL },
            10,
        );
    }
    b.pop();
    if n != tier {
        // what makes it what it is stands on top of the head, clear of both faces
        let o = crate::actors::arsenal::ornament(n);
        b.push(Mat4::trs(head + Vec3::Y * (0.20 * size), Quat::axis(Vec3::Y, PI * 0.5), Vec3::ONE * 0.24));
        b.append(&o.verts, &o.idx);
        b.pop();
    }
    b
}

pub fn compass(b: &mut Builder) {
    let (gold, light, dark) = (hex(0xe4ac46), hex(0xffdf8f), hex(0xa26230));
    for i in 0..16 {
        let (s, c) = (i as f32 * TAU / 16.).sin_cos();
        let at = |r: f32, x: f32, y: f32| v3(r * s + x * c, y, r * c - x * s);
        if i % 2 == 0 {
            let (r, y) = if i % 4 == 0 { (0.374, 0.05) } else { (0.305, 0.074) };
            let tip = at(r, 0., y);
            let spine = at(0.14, 0., 0.14);
            let a = at(0.094, -0.057, 0.107);
            let d = at(0.094, 0.057, 0.107);
            b.tri([a, tip, spine], light, mat::METAL);
            b.tri([spine, tip, d], gold, mat::METAL);
            b.tri([a, spine, d], dark, mat::METAL);
        } else {
            for sign in [-1., 1.] {
                let arc: Vec<_> = (0..=16)
                    .map(|k| {
                        let t = k as f32 / 16.;
                        let x = (t * PI).sin() * 0.039 * sign;
                        (at(0.239 + t * 0.119, x, 0.081 - 0.034 * t), 0.004, gold)
                    })
                    .collect();
                b.tube(&arc, 6, mat::METAL);
            }
            b.ball(at(0.293, 0., 0.069), v3(0.014, 0.01, 0.014), light, mat::METAL, 8);
        }
    }
    b.next().lathe(
        Vec3::ZERO,
        &[(0.381, 0.037), (0.376, 0.047), (0.371, 0.045)],
        96,
        light,
        mat::METAL,
    );
    b.next().lathe(
        Vec3::ZERO,
        &[(0.084, 0.127), (0.073, 0.148), (0.062, 0.155), (0.059, 0.145)],
        32,
        dark,
        mat::METAL,
    );
    b.next().lathe(
        Vec3::ZERO,
        &[(0.066, 0.15), (0.046, 0.177), (0.025, 0.186), (0., 0.186)],
        12,
        hex(0x17bfdc),
        mat::METAL,
    );
    // Laminated wood, held by two brass bands on the inner face.
    for r in [0.22, 0.34] {
        let y = if r > 0.3 { 0.029 } else { 0.059 };
        b.next().lathe(
            Vec3::ZERO,
            &[
                (r - 0.015, y + 0.007),
                (r - 0.009, y - 0.006),
                (r + 0.009, y - 0.009),
                (r + 0.015, y),
            ],
            64,
            dark,
            mat::METAL,
        );
    }
}

#[test]
fn hammers_keep_the_grip_and_striking_axis() {
    for tier in 0..14 {
        let b = hammer(tier);
        assert!(b.idx.iter().all(|&i| (i as usize) < b.verts.len()));
        let mut ends = [false; 2];
        for v in b.verts {
            let p = v.pos;
            assert!(p.len().is_finite());
            if p.y.abs() < 0.18 {
                assert!(p.flat() <= 0.036);
            }
            if p.z.abs() > 0.31 && (p.y - 1.08).abs() < 0.02 {
                ends[(p.z > 0.) as usize] = true;
            }
        }
        assert_eq!(ends, [true, true]);
    }
}
