//! Sylvanor replaces the exported wall, gate rings and placeholder tree.
//! Both collision and masonry follow the same chords between piers.
use super::*;

const BAYS: i32 = 132;
const GATES: [i32; 3] = [0, BAYS / 4, BAYS * 3 / 4];
const JAMB: f32 = 4.4;

fn seat() -> &'static Seat {
    super::super::data::SEATS
        .iter()
        .find(|s| s.name == "Sylvanor")
        .unwrap()
}

fn distance(x: f32, z: f32) -> f32 {
    let c = seat();
    (x - c.x as f32).hypot(z - c.z as f32)
}

fn perimeter(d: f32) -> bool {
    (d - seat().r as f32).abs() < 0.2
}

pub(super) fn old_block(b: &[f32; 7]) -> bool {
    let d = distance(b[0], b[1]);
    (d < 0.01 && b[4] == 24.)
        || (perimeter(d)
            && ((b[4] == 4. && (b[2] - 1.72).abs() < 0.001)
                || (b[4] == 8. && (b[2] - 0.602).abs() < 0.001)))
}

pub(super) fn old_spire(v: &[f32; 5]) -> bool {
    perimeter(distance(v[0], v[2])) && (v[3] == 1.2 || v[3] == 2.2)
}

pub(super) fn old_part(p: Vec3, size: Vec3) -> bool {
    let d = distance(p.x, p.z);
    if d < 10. {
        return [
            v3(9., 24., 9.),
            v3(13., 4.6, 13.),
            v3(2.4, 7.5, 2.4),
            v3(1.3, 13., 1.3),
            v3(0.05, 4.4, 0.05),
            v3(0.7, 0.9, 0.7),
            Vec3::ONE * 0.3,
        ]
        .contains(&size);
    }
    perimeter(d)
        && [
            v3(4.4, 1.6, 0.8),
            v3(0.7, 3., 0.7),
            v3(1.3, 8., 1.3),
            v3(1., 1.8, 1.),
            v3(8.8, 8.8, 9.),
        ]
        .contains(&size)
}

fn post(s: &mut Solids, p: Vec3, radius: f32, h: f32) {
    s.block(Block {
        x: p.x,
        z: p.z,
        a: radius,
        b: radius,
        h,
        round: true,
    });
}

fn place(cells: &mut Cells, model: &Builder, p: Vec3, yaw: f32, width: f32) {
    let b = cell(cells, p, false);
    b.next()
        .push(Mat4::trs(p, Quat::axis(Vec3::Y, yaw), v3(width, 1., 1.)));
    b.append(&model.verts, &model.idx);
    b.pop();
}

fn origin() -> Vec3 {
    let c = seat();
    let (x, z) = (c.x as f32, c.z as f32);
    v3(x, soil(x, z), z)
}

fn bay(i: i32) -> Vec3 {
    let yaw = i as f32 * TAU / BAYS as f32;
    origin() + Vec3::heading(yaw) * seat().r as f32
}

fn span(cells: &mut Cells, solids: &mut Solids, wall: &Builder, a: Vec3, b: Vec3) {
    let delta = b - a;
    let length = delta.len();
    place(
        cells,
        wall,
        (a + b) * 0.5,
        delta.yaw() - PI * 0.5,
        length / 4.18,
    );
    // Centres at most 18 cm apart keep the edge within 1 cm of a
    // straight line for a walking character, even at diagonal walls.
    let steps = (length / 0.18).ceil() as usize;
    for i in 1..steps {
        post(solids, a.lerp(b, i as f32 / steps as f32), 0.40, 2.22);
    }
}

pub(super) fn walls(cells: &mut Cells, solids: &mut Solids) {
    let wall = frontier::model(include_bytes!("../../assets/sylvan_wall.mesh"), None);
    let pier = frontier::model(include_bytes!("../../assets/sylvan_pier.mesh"), None);
    let tower = frontier::model(include_bytes!("../../assets/sylvan_tower.mesh"), None);
    let arch = frontier::model(include_bytes!("../../assets/sylvan_arch.mesh"), None);
    let clear = |i: i32| {
        GATES
            .iter()
            .all(|gate| (i - gate + BAYS / 2).rem_euclid(BAYS).abs_diff(BAYS / 2) > 1)
    };
    for i in 0..BAYS {
        if !clear(i) {
            continue;
        }
        let p = bay(i);
        place(cells, &pier, p, i as f32 * TAU / BAYS as f32, 1.);
        post(solids, p, 0.49, 3.76);
        if clear(i + 1) {
            span(cells, solids, &wall, p, bay(i + 1));
        }
    }
    for i in GATES {
        let p = bay(i);
        let yaw = i as f32 * TAU / BAYS as f32;
        place(cells, &arch, p, yaw, 1.);
        for sign in [-1, 1] {
            let at = p + Vec3::heading(yaw + PI * 0.5) * (JAMB * sign as f32);
            place(cells, &tower, at, yaw, 1.);
            post(solids, at, 0.71, 8.);
            span(cells, solids, &wall, at, bay(i + sign * 2));
        }
    }
}

pub(super) fn tree(solids: &mut Solids) -> Builder {
    let root = origin();
    post(solids, root, 4.86, 24.);
    for i in 0..11 {
        let yaw = i as f32 * TAU / 11.;
        post(solids, root + Vec3::heading(yaw) * 5.25, 0.85, 1.14);
    }
    let mut b = Builder::new();
    // The local pivot keeps the 40 m tree in the signed millimetre format.
    b.push(Mat4::at(root + Vec3::Y * 18.));
    for bytes in [
        include_bytes!("../../assets/heartwood.mesh").as_slice(),
        include_bytes!("../../assets/moon_leaves.mesh").as_slice(),
    ] {
        let part = frontier::model(bytes, None);
        b.append(&part.verts, &part.idx);
    }
    b.pop();
    b
}

#[test]
fn wall_follows_the_stone_and_keeps_three_clear_gates() {
    let mut solids = Solids::default();
    walls(&mut Cells::new(), &mut solids);
    for i in GATES {
        let dir = (bay(i) - origin()).norm();
        let side = v3(dir.z, 0., -dir.x);
        for lane in [-3.1, 0., 3.1] {
            let mut p = bay(i) + side * lane - dir * 3.;
            assert!(!solids.walk(&mut p, dir.x * 6., dir.z * 6., 0.4));
        }
    }
    for i in [3, 15, 29, 65, 84, 119] {
        let a = bay(i);
        let b = bay(i + 1);
        let dir = ((a + b) * 0.5 - origin()).norm();
        for sign in [-1., 1.] {
            let at = (a + b) * 0.5;
            let mut p = at + dir * (sign * 2.);
            assert!(solids.walk(&mut p, -dir.x * sign * 4., -dir.z * sign * 4., 0.4));
            let clearance = (p - at).dot(dir) * sign;
            assert!((0.78..0.82).contains(&clearance), "{i} {clearance}");
        }
    }
}

#[test]
fn legacy_parts_are_replaced_only_at_sylvanor() {
    let h = heap(&mut Bin::new(include_bytes!("../../assets/world.bin")));
    let n = h
        .place
        .iter()
        .zip(&h.size)
        .filter(|(p, s)| old_part(**p, **s))
        .count();
    assert_eq!(n, 123 * 2 + 6 + 3 + 3 + 45);
}
