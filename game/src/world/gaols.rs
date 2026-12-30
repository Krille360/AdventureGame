//! Where the guards of each land put those they have caught. The capital has had a gaol from the beginning. The others had
//! none, and threw everybody out through the gate; now each has a lock-up of two cells close to its southern gate.
use super::*;

/// Whose it is, the middle of it, which way its front looks, and half its width and depth as one sees it from there.
const GAOLS: [(&str, Realm, [f32; 2], [f32; 2], [f32; 2]); 4] = [
    ("elf", Realm::Elf, [1062.6, -463.4], [-1., 0.], [4.4, 3.0]),
    ("beast", Realm::Beast, [1053.0, 866.4], [-1., 0.], [4.0, 3.0]),
    ("human", Realm::Human, [1570.8, 85.5], [-1., 0.], [2.75, 4.0]),
    ("dwarf", Realm::Dwarf, [-1557.6, 1652.6], [-1., 0.], [4.4, 3.0]),
];
/// The ground each of them takes, roof and flags and all: its middle, which way it looks, and half of it each way.
pub(super) fn plots() -> impl Iterator<Item = (f32, f32, f32, f32, f32)> {
    GAOLS.iter().map(|&(_, _, [x, z], [u, v], [w, d])| (x, z, v3(u, 0., v).yaw(), w + 0.45, d + 0.65))
}
const HIGH: f32 = 3.1;
/// Half the way in to a cell.
const DOOR: f32 = 0.72;

pub(super) fn build(solids: &mut Solids, signs: &mut Vec<(String, String, [f32; 6])>, lamps: &mut Vec<Lamp>, spots: &mut HashMap<String, Spot>) -> Vec<Still> {
    GAOLS.iter().map(|&(id, realm, [x, z], [u, v], [w, d])| {
        let yaw = v3(u, 0., v).yaw();
        let turn = Quat::axis(Vec3::Y, yaw);
        // level with the highest ground under it, on a plinth that reaches down to the lowest
        let y = (-2..=2).flat_map(|i| (-2..=2).map(move |j| (i, j))).map(|(i, j)| {
            let p = turn.rot(v3(w * i as f32 * 0.5, 0., d * j as f32 * 0.5));
            soil(x + p.x, z + p.z)
        }).fold(f32::MIN, f32::max) + 0.05;
        let at = v3(x, y, z);
        let put = |p: Vec3| at + turn.rot(p);
        let mut wall = |c: Vec3, s: Vec3| {
            let p = put(c);
            let (a, b) = if u != 0.0 { (s.z, s.x) } else { (s.x, s.z) };
            solids.block(Block { x: p.x, z: p.z, a: a * 0.5, b: b * 0.5, h: HIGH, round: false });
        };
        let (stone, roof) = match realm {
            Realm::Elf => (hex(0xc3d2c9), hex(0x2f7a70)),
            Realm::Beast => (hex(0xa98a66), hex(0x8a4a2c)),
            Realm::Human => (hex(0xb9b4aa), hex(0x3a62a8)),
            _ => (hex(0x77727c), hex(0x4a3a34)),
        };
        let iron = hex(0x3a3640);
        let mut b = Builder::new();
        b.push(Mat4::trs(at, turn, Vec3::ONE));
        b.next().cube(v3(0., -0.45, 0.), v3(w * 2.0 + 0.5, 0.94, d * 2.0 + 0.5), stone.lit(0.72), mat::STONE);
        // flags a little way out in front, down to the ground
        for i in 0..3 {
            b.next().cube(v3(0., -0.36 - i as f32 * 0.05, d + 0.45 + i as f32 * 0.42), v3(w * 1.3, 0.72, 0.44), stone.lit(0.80 + 0.04 * (i % 2) as f32), mat::STONE);
        }
        let thick = 0.4;
        let mut courses = |c: Vec3, s: Vec3, k: i32| {
            // walls of big stones, each course its own
            for r in 0..5 {
                let h = HIGH / 5.0;
                let t = 0.93 + 0.05 * ((r * 7 + k * 3) % 4) as f32;
                let out = 0.02 * ((r + k) % 2) as f32;
                b.next().cube(c + Vec3::Y * ((r as f32 + 0.5) * h), v3(s.x + out, h - 0.012, s.z + out), stone.lit(t), mat::STONE);
            }
        };
        let back = (v3(0., 0., -d + thick * 0.5), v3(w * 2.0, HIGH, thick));
        let sides = [-1.0f32, 1.0].map(|s| (v3(s * (w - thick * 0.5), 0., 0.), v3(thick, HIGH, d * 2.0 - thick * 2.0 - 0.02)));
        let middle = (v3(0., 0., -0.2), v3(0.26, HIGH, d * 2.0 - thick * 2.0 - 0.45));
        for (k, (c, s)) in [back, sides[0], sides[1], middle].into_iter().enumerate() {
            courses(c, s, k as i32);
            wall(c, s);
        }
        // the front of each cell: bars from floor to beam, and a door of bars that somebody has left open
        let cell = (w - thick - 0.13) * 0.5;
        for s in [-1.0f32, 1.0] {
            let mid = s * (0.13 + cell);
            let front = d - thick * 0.5;
            for (a, z) in [(mid - cell, mid - DOOR), (mid + DOOR, mid + cell)] {
                if z - a < 0.05 { continue; }
                let n = ((z - a) / 0.17).ceil() as usize;
                for i in 0..=n {
                    let p = a + (z - a) * i as f32 / n as f32;
                    b.next().bar(v3(p, 0., front), v3(p, 2.72, front), 0.024, 0.024, 6, iron, mat::METAL);
                }
                for y in [0.28, 1.45, 2.45] {
                    b.next().cube(v3((a + z) * 0.5, y, front), v3(z - a, 0.055, 0.07), iron, mat::METAL);
                }
                wall(v3((a + z) * 0.5, 0., front), v3(z - a, HIGH, 0.12));
            }
            // swung out to the side
            b.push(Mat4::trs(v3(mid - s * DOOR, 0., front), Quat::axis(Vec3::Y, s * -1.95), Vec3::ONE));
            for i in 0..8 {
                let p = s * (0.05 + i as f32 * 0.185);
                b.next().bar(v3(p, 0.06, 0.), v3(p, 2.35, 0.), 0.022, 0.022, 6, iron, mat::METAL);
            }
            for y in [0.10, 1.2, 2.32] {
                b.next().cube(v3(s * 0.70, y, 0.), v3(1.36, 0.05, 0.06), iron, mat::METAL);
            }
            b.next().cube(v3(s * 1.28, 1.2, 0.02), v3(0.16, 0.22, 0.10), hex(0x8a7a4a), mat::METAL);
            b.pop();
            b.next().cube(v3(mid, 2.60, front), v3(DOOR * 2.0, 0.26, 0.14), iron, mat::METAL);
            // a plank to sleep on, straw, and a bucket nobody talks about
            let far = -d + thick;
            b.next().cube(v3(mid, 0.46, far + 0.42), v3(cell * 1.86, 0.08, 0.78), WOODEN, mat::WOOD);
            for k in [-1.0, 1.0] {
                b.next().bar(v3(mid + k * cell * 0.86, 0.48, far + 0.78), v3(mid + k * cell * 0.86, 1.5, far + 0.02), 0.014, 0.014, 5, iron, mat::METAL);
            }
            b.next().ball(v3(mid - cell * 0.3, 0.05, far + 1.5), v3(0.62, 0.09, 0.44), hex(0xd9b75c), mat::CLOTH, 7);
            b.next().lathe(v3(mid + s * (cell - 0.3), 0., d - 1.0), &[(0.0, 0.0), (0.15, 0.0), (0.19, 0.30), (0.17, 0.30), (0.14, 0.05), (0.0, 0.05)], 14, hex(0x7a5a3a), mat::WOOD);
            // a slit for light, high up
            b.next().cube(v3(mid, 2.35, -d - 0.005), v3(0.62, 0.30, 0.04), hex(0x17131c), mat::PLAIN);
            for k in -1..=1 {
                b.next().bar(v3(mid + k as f32 * 0.17, 2.2, -d - 0.03), v3(mid + k as f32 * 0.17, 2.5, -d - 0.03), 0.02, 0.02, 5, iron, mat::METAL);
            }
        }
        // a beam along the front, and a roof that leans back over it all
        b.next().cube(v3(0., 2.92, d - 0.2), v3(w * 2.0 + 0.1, 0.40, 0.46), WOODEN, mat::WOOD);
        let tilt = Quat::axis(v3(1., 0., 0.), 0.13);
        for i in 0..7 {
            let l = (d * 2.0 + 1.2) / 7.0;
            let p = tilt.rot(v3(0., 0., -d - 0.6 + (i as f32 + 0.5) * l));
            b.next().hewn(v3(0., HIGH + 0.36 - i as f32 * 0.004, 0.) + p * -1.0 + v3(0., 0., 0.), tilt, v3(w * 2.0 + 0.9, 0.11, l + 0.05), roof.lit(0.94 + 0.04 * (i % 3) as f32), mat::ROOF, i as f32 * 0.137);
        }
        b.pop();
        let face = put(v3(0., 2.92, d + 0.06));
        signs.push(("Gaol".into(), String::new(), [face.x, face.y, face.z, yaw, 1.5, 0.36]));
        for s in [-1.0, 1.0] {
            let p = put(v3(s * (w - 0.1), 2.35, d + 0.24));
            b.next().ball(p, v3(0.10, 0.15, 0.10), hex(0xffd27a), mat::LAMP, 6);
            b.next().cube(p + Vec3::Y * 0.19, v3(0.26, 0.05, 0.26), iron, mat::METAL);
            b.next().cube(p - Vec3::Y * 0.18, v3(0.22, 0.05, 0.22), iron, mat::METAL);
            lamps.push(Lamp::out(p + turn.rot(v3(0., 0., 0.3))));
        }
        // nothing grows in there
        solids.pave(Slab { x, z, a: w + 0.3, b: d + 0.3, side: turn.rot(v3(1., 0., 0.)), round: false });
        solids.deck(Deck { x0: x - if u != 0.0 { d } else { w } - 0.25, x1: x + if u != 0.0 { d } else { w } + 0.25, z0: z - if u != 0.0 { w } else { d } - 0.25, z1: z + if u != 0.0 { w } else { d } + 0.25, h0: y, h1: y, across: false });
        spots.insert(format!("gaol.{id}"), Spot { pos: put(v3(0.13 + cell, 0., -0.4)), yaw, r: 0.0 });
        Still::new(b, 230., true)
    }).collect()
}

#[cfg(test)]
mod told {
    use super::*;
    /// Whoever wakes up in a cell can walk out of it, past nothing and nobody, to the street.
    #[test]
    fn a_cell_is_left_through_its_door() {
        gl::blind();
        let f = crate::ui::fonts();
        let w = Built::new(&f[2], &f[0], &mut |_| {});
        for (id, _, at, front, [_, d]) in GAOLS {
            let s = w.spot(&format!("gaol.{id}"));
            assert!((s.pos.x - at[0]).hypot(s.pos.z - at[1]) < 3.0, "{id}");
            for k in 0..=24 {
                let p = s.pos + v3(front[0], 0., front[1]) * (k as f32 * 0.25);
                assert!(!w.solids.blocked(p.x, p.z, 0.36), "{id}: something is in the way at {p:?}");
                assert!((w.solids.height(p.x, p.z) - s.pos.y).abs() < if k as f32 * 0.25 < d { 0.02 } else { 0.9 }, "{id}: {} at {p:?}, the floor is at {}", w.solids.height(p.x, p.z), s.pos.y);
            }
            let seat = lore::lands::SEATS.iter().find(|q| realm_id(q.realm) == id).unwrap();
            assert!((s.pos.x - seat.x as f32).hypot(s.pos.z - seat.z as f32) < seat.r as f32, "{id} is outside the walls");
        }
    }
}
