//! Blender exports and the playable spaces around them.
use super::*;

pub(crate) fn model(bytes: &[u8], dye: Option<Rgb>) -> Builder {
    let mut b = Builder::new();
    assert_eq!(bytes.len() % 22, 0);
    for tri in bytes.chunks_exact(22) {
        let c = Rgb(tri[1], tri[2], tri[3]);
        let colour = match (tri[0], dye) {
            (mat::CLOTH, Some(d)) if c != hex(0xdb9f50) => d.lit(c.0 as f32 / 160.),
            _ => c,
        };
        let f = |i: usize| i16::from_le_bytes([tri[i], tri[i + 1]]) as f32 * 0.001;
        b.tri([4, 10, 16].map(|i| v3(f(i), f(i + 2), f(i + 4))), colour, tri[0]);
    }
    b
}

type Signs = Vec<(String, String, [f32; 6])>;
const CAMP: [(&str, f32, f32, f32, f32, u32); 7] = [
    ("Adventure Guild", -419., 105., -PI / 2., 1.24, 0x9c3036),
    ("Guest tent", -435., 123., PI, 1.08, 0x534483),
    ("Mess tent", -425., 123., PI, 1.18, 0x42715a),
    ("Remedies", -430., 97., 0., 0.93, 0x397d81),
    ("Weapons", -443., 105., PI / 2., 0.99, 0x9e4228),
    ("Armour", -443., 115., PI / 2., 0.91, 0x53608c),
    ("", -437., 98., 0., 0.79, 0xc17b35),
];

pub(super) fn replaced(x: f32, z: f32) -> bool {
    (7.5..20.6).contains(&(x + 430.).hypot(z - 110.))
}

pub(super) fn shelter(x: f32, z: f32) -> bool {
    CAMP.iter().any(|&(_, a, b, _, s, _)| (x - a).hypot(z - b) < s * 2.96)
}

fn post(solids: &mut Solids, p: Vec3, r: f32, h: f32) {
    solids.block(Block {
        x: p.x,
        z: p.z,
        a: r,
        b: r,
        h,
        round: true,
    });
}

fn camp(solids: &mut Solids, signs: &mut Signs, lamps: &mut Vec<Lamp>) -> Builder {
    let mut b = Builder::new();
    let ribs = model(include_bytes!("../../assets/tusk_frame.mesh"), None);
    for (name, x, z, yaw, s, dye) in CAMP {
        let base = v3(x, soil(x, z), z);
        let q = Quat::axis(Vec3::Y, yaw);
        let at = |p: Vec3| base + q.rot(p * s);
        let tent = model(include_bytes!("../../assets/pavilion.mesh"), Some(hex(dye)));
        b.push(Mat4::trs(base, q, Vec3::ONE * s));
        b.append(&tent.verts, &tent.idx);
        b.append(&ribs.verts, &ribs.idx);
        // Trace the fourteen canvas panels. Leave both front bays clear.
        for i in 1..15 {
            let a = Vec3::heading(i as f32 * TAU / 16.) * 3.;
            let c = Vec3::heading((i + 1) as f32 * TAU / 16.) * 3.;
            for j in 0..4 {
                post(solids, at(a.lerp(c, j as f32 / 4.)), 0.16 * s, 3.1);
            }
        }
        post(solids, at(Vec3::heading(-TAU / 16.) * 3.), 0.16 * s, 3.1);
        b.next().lathe(
            Vec3::ZERO,
            &[(0., 0.035), (2.93, 0.035), (2.93, 0.052), (0., 0.052)],
            16,
            hex(0x714734),
            mat::WOOD,
        );
        b.next()
            .cube(v3(0., 0.061, 0.), v3(2.1, 0.015, 3.8), hex(dye), mat::CLOTH);
        for side in [-1., 1.] {
            b.next()
                .cube(v3(side * 0.92, 0.074, 0.), v3(0.055, 0.012, 3.6), GOLD, mat::CLOTH);
        }
        if !name.is_empty() {
            let p = at(v3(0., 2.74, 3.5));
            b.next()
                .cube(v3(0., 2.74, 3.42), v3(3.12, 0.64, 0.12), hex(0x513427), mat::WOOD);
            signs.push((name.into(), String::new(), [p.x, p.y, p.z, yaw, 3. * s, 0.55 * s]));
        }
        lamps.push(Lamp::out(at(v3(0., 2.12, 2.77))));
        if name == "Guest tent" || name.is_empty() {
            for side in [-1., 1.] {
                let p = v3(side * 1.52, 0., -0.35);
                for (y, r, c) in [(0.23, 0.35, 0x674234), (0.47, 0.17, 0xe6ca91), (0.59, 0.09, dye)] {
                    b.next().cube(
                        p + Vec3::Y * y,
                        v3(1., r, 2.24),
                        hex(c),
                        if y < 0.4 { mat::WOOD } else { mat::CLOTH },
                    );
                }
                b.next().ball(
                    p + v3(0., 0.7, -0.83),
                    v3(0.44, 0.13, 0.27),
                    hex(0xffdfb8),
                    mat::CLOTH,
                    6,
                );
                for d in [-0.65, 0., 0.65] {
                    post(solids, at(p + v3(0., 0., d)), 0.47 * s, 0.64 * s);
                }
            }
        } else if name == "Mess tent" {
            for side in [-1., 1.] {
                let p = v3(side * 1.66, 0., 0.35);
                b.next()
                    .cube(p + Vec3::Y * 0.85, v3(0.77, 0.1, 2.12), WOODEN, mat::WOOD);
                for d in [-0.78, 0., 0.78] {
                    let foot = p + v3(0., 0., d);
                    b.next()
                        .bar(foot, foot + Vec3::Y * 0.82, 0.1, 0.1, 7, WOODEN, mat::WOOD);
                    b.push(Mat4::at(foot + Vec3::Y * 0.90));
                    wares::dish(&mut b, 0.23, hex(0xc98954), 1);
                    b.next()
                        .ball(Vec3::Y * 0.075, v3(0.15, 0.07, 0.15), hex(0xb4572f), mat::PLAIN, 5);
                    b.pop();
                    post(solids, at(foot), 0.38 * s, 0.91 * s);
                }
            }
        } else if name != "Adventure Guild" {
            b.next()
                .cube(v3(0., 0.51, 0.74), v3(2.65, 0.94, 0.56), WOODEN, mat::WOOD);
            for j in -2..=2 {
                let p = v3(j as f32 * 0.54, 1., 0.74);
                post(solids, at(p), 0.31 * s, s);
                b.push(Mat4::at(p));
                match name {
                    "Remedies" => wares::flask(
                        &mut b,
                        0.18,
                        hex([0xb64752, 0x68ad77, 0x7798dc][(j + 2) as usize % 3]),
                        2,
                    ),
                    "Weapons" => {
                        let sword = crate::actors::gear::Weapon::Dagger.model();
                        b.push(Mat4::at(Vec3::Y * 0.10));
                        b.append(&sword.verts, &sword.idx);
                        b.pop();
                    }
                    _ => wares::cloth(&mut b, 0, hex(dye), 1),
                }
                b.pop();
            }
        }
        b.pop();
    }
    b
}

pub(super) fn build(
    solids: &mut Solids,
    signs: &mut Signs,
    lamps: &mut Vec<Lamp>,
    spots: &mut HashMap<String, Spot>,
) -> Vec<Still> {
    let mut out = vec![Still::new(camp(solids, signs, lamps), 230., true)];
    // where the Guild has a house of its own, the board hangs in there
    for (kind, _, x, z) in BRANCHES.into_iter().filter(|b| lore::places::house_at(b.2, b.3).is_none()) {
        let yaw = if kind == "orc" { -PI / 2. } else { 0. };
        let p = v3(x, soil(x, z), z);
        let front = Vec3::heading(yaw);
        let at = p - front * 1.35;
        let mut b = Builder::new();
        b.push(Mat4::trs(at, Quat::axis(Vec3::Y, yaw), Vec3::ONE));
        for side in [-1., 1.] {
            b.next()
                .cube(v3(side * 1.12, 1.33, 0.), v3(0.15, 2.8, 0.16), WOODEN, mat::WOOD);
            b.next().ball(
                v3(side * 1.12, 2.77, 0.),
                v3(0.13, 0.25, 0.13),
                hex(0xffce73),
                mat::LAMP,
                5,
            );
        }
        lamps.push(Lamp::out(at + front * 0.3 + Vec3::Y * 2.77));
        b.next()
            .cube(v3(0., 1.55, 0.), v3(2.28, 1.48, 0.12), hex(0x603824), mat::WOOD);
        for j in 0..6 {
            b.next().block(
                v3((j % 3) as f32 * 0.63 - 0.63, 1.17 + (j / 3) as f32 * 0.5, 0.08),
                v3(0.48, 0.41, 0.02),
                v3(0., 0., (j as f32).sin() * 0.13),
                hex(0xefd591),
                mat::CLOTH,
            );
        }
        let sign = at + front * 0.12;
        signs.push((
            "Adventure Guild".into(),
            String::new(),
            [sign.x, sign.y + 2.18, sign.z, yaw, 2.12, 0.39],
        ));
        b.pop();
        solids.block(Block {
            x: at.x,
            z: at.z,
            a: if kind == "orc" { 0.12 } else { 1.2 },
            b: if kind == "orc" { 1.2 } else { 0.12 },
            h: 2.7,
            round: false,
        });
        if kind == "orc" {
            for key in ["hollow.posts.broker", "hollow.board"] {
                spots.insert(key.into(), Spot { pos: p, yaw, r: 0. });
            }
        }
        out.push(Still::new(b, 145., true));
    }
    for (i, d) in lore::tables::DUNGEONS.iter().enumerate() {
        let door = spots[&format!("gates2.{}.door", d.id)].pos;
        let exit = spots[&format!("gates2.{}.out", d.id)].pos;
        let yaw = (exit - door).yaw();
        let q = Quat::axis(Vec3::Y, yaw);
        let mut b = Builder::new();
        let ruin = model(include_bytes!("../../assets/ruin.mesh"), None);
        for side in [-1., 1.] {
            for j in 0..3 {
                let mut at = door + q.rot(v3(side * (4.9 + j as f32 * 0.57), 0., 3.8 + j as f32 * 3.4));
                at.y = soil(at.x, at.z);
                let height = [1.31, 0.46, 0.88, 1.55][(j + i + (side > 0.) as usize) % 4];
                b.push(Mat4::trs(
                    at,
                    Quat::axis(Vec3::Y, yaw + side * 0.21),
                    v3(1., height, 1.),
                ));
                b.append(&ruin.verts, &ruin.idx);
                b.pop();
                post(solids, at, 0.88, height * 3.4);
                for k in 0..4 {
                    let p = at + q.rot(v3(side * 1.35, 0., k as f32 * 0.6 - 1.));
                    b.next().block(
                        v3(p.x, soil(p.x, p.z), p.z),
                        v3(0.81, 0.52, 0.54),
                        v3(0.22, k as f32, 0.24),
                        hex(0x68626a),
                        mat::STONE,
                    );
                }
            }
        }
        out.push(Still::new(b, 230., true));
    }
    out
}

#[test]
fn camp_has_open_doors_and_a_clear_waystone() {
    let mut s = Solids::default();
    let b = camp(&mut s, &mut vec![], &mut vec![]);
    assert!(!b.idx.is_empty());
    for (name, x, z, yaw, scale, _) in CAMP {
        for j in 0..=14 {
            let p = v3(x, 0., z) + Vec3::heading(yaw) * (j as f32 * 0.24 + 1.5) * scale;
            assert!(!s.blocked(p.x, p.z, 0.32), "{name} at {p:?}");
        }
        assert!(!s.blocked(x, z, 0.32));
    }
    let (_, x, z) = super::super::data::SHRINES[lore::books::home_stone("orc")];
    for i in 0..=6 {
        let x = x + i as f32 * 0.5;
        assert!(!shelter(x, z) && !s.blocked(x, z, 0.55));
    }
}

/// Ribbed vaults only span straight corridors. Preserve the walkable width at junctions.
pub(crate) fn vaults(grid: &str, floor: usize) -> Vec<Still> {
    use crate::play::depths::{FLOOR, SIDE, TILE, Z0};
    let rows: Vec<_> = grid.split('/').map(str::as_bytes).collect();
    let mut cells = Cells::new();
    let theme = (0..lore::tables::DUNGEONS.len()).rev().find(|&d| floor >= lore::prey::number(d, 0)).unwrap_or(0);
    let light = hex(lore::tables::DUNGEONS[theme].light);
    let stone = hex([0x815e46, 0x697482, 0x504451, 0x54644a, 0x754533, 0x48677f][theme]);
    for i in 1..SIDE - 1 {
        for j in 1..SIDE - 1 {
            if rows[i][j] == b'0' {
                continue;
            }
            let p = v3(PIT + (i as f32 + 0.5) * TILE, FLOOR, Z0 + (j as f32 + 0.5) * TILE);
            let b = cell(&mut cells, p, false);
            let high = if j <= 8 { 10.5 } else { 5.4 };
            let shade = stone.lit(0.77 + ((i * 23 + j * 7 + floor) % 9) as f32 * 0.025);
            b.next().cube(p - Vec3::Y * 0.14, v3(TILE, 0.28, TILE), shade, mat::STONE);
            b.next().cube(p + Vec3::Y * (high + 0.15), v3(TILE, 0.3, TILE), stone.lit(0.5), mat::STONE);
            if (i + j + floor) % 7 == 0 {
                b.next().bar(p + Vec3::Y * high, p + Vec3::Y * 3.98, 0.035, 0.045, 6, stone, mat::METAL);
                b.next().ball(p + Vec3::Y * 3.94, v3(0.17, 0.3, 0.17), light, mat::GLOW, 5);
            }
            for (a, c, dx, dz) in [(i + 1, j, 1., 0.), (i - 1, j, -1., 0.), (i, j + 1, 0., 1.), (i, j - 1, 0., -1.)] {
                if rows[a][c] != b'0' || a == 19 && matches!(c, 1 | 37) {
                    continue;
                }
                let axis = v3(dx, 0., dz);
                let wall = p + axis * 2.15;
                let width = if dx == 0. { v3(4., 0., 0.3) } else { v3(0.3, 0., 4.) };
                b.next().cube(wall + Vec3::Y * high * 0.5, width + Vec3::Y * high, shade, mat::STONE);
                for y in [0.28, high - 0.42] {
                    b.next().cube(wall - axis * 0.09 + Vec3::Y * y, width + Vec3::Y * 0.32, stone.lit(1.34), mat::STONE);
                }
                if j <= 8 {
                    b.next().bar(wall - axis * 0.32, wall - axis * 0.32 + Vec3::Y * high, 0.51, 0.35, 8, stone, mat::STONE);
                    b.next().ball(wall - axis * 0.8 + Vec3::Y * 3.2, v3(0.19, 0.54, 0.19), light, mat::GLOW, 4);
                }
            }
            if (i + j) % 3 != 0 {
                continue;
            }
            let east = rows[i - 1][j] != b'0' && rows[i + 1][j] != b'0' && rows[i][j - 1] == b'0' && rows[i][j + 1] == b'0';
            let north = rows[i][j - 1] != b'0' && rows[i][j + 1] != b'0' && rows[i - 1][j] == b'0' && rows[i + 1][j] == b'0';
            if !east && !north {
                continue;
            }
            let p = v3(PIT + (i as f32 + 0.5) * TILE, FLOOR, Z0 + (j as f32 + 0.5) * TILE);
            let b = cell(&mut cells, p, false);
            b.push(Mat4::trs(p, Quat::axis(Vec3::Y, if east { PI * 0.5 } else { 0. }), Vec3::ONE));
            for side in [-1., 1.] {
                let x = side * 1.89;
                b.next().cube(v3(x, 1.31, 0.), v3(0.27, 2.62, 0.42), stone, mat::STONE);
                for y in [0.2, 2.48] {
                    b.next().cube(v3(x, y, 0.), v3(0.42, 0.22, 0.59), stone.lit(1.3), mat::STONE);
                }
                b.next().cube(v3(x, 1.48, 0.), v3(0.31, 0.085, 0.46), light, mat::GLOW);
                b.next().bar(v3(x, 2.6, 0.), v3(0., 3.84, 0.), 0.22, 0.16, 8, stone, mat::STONE);
            }
            b.next().ball(v3(0., 3.76, 0.), v3(0.2, 0.33, 0.21), light, mat::GLOW, 4);
            b.pop();
        }
    }
    stills(cells)
}
