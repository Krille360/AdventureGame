//! The training yards. The capital has had one from the beginning; every other city has a smaller one, inside its
//! wall if there is room and beside the road in to it if there is not. Here is where everything in them stands, and
//! the fence, the racks and the straw are put up.
use super::*;
use lore::{lands::SEATS, places::YARDS};

/// A yard with its gate towards the road or the middle of town.
#[derive(Clone, Copy)]
pub struct Yard {
    pub at: Vec3,
    /// Out through the gate.
    pub front: Vec3,
    /// Half its width, seen from the gate, and half its depth.
    pub w: f32,
    pub d: f32,
}
impl Yard {
    pub fn all() -> impl Iterator<Item = Yard> {
        YARDS.iter().skip(1).zip(&SEATS).map(|(y, s)| {
            let [x, z, a, b] = *y;
            let (u, v) = (s.x as f32 - x, s.z as f32 - z);
            let way = if u.hypot(v) < s.r as f32 {
                v3(u, 0., v)
            } else {
                // the road is closest where the ground is nearest to one
                let far = |d: Vec3| road((x + d.x * 14.0) as f64, (z + d.z * 14.0) as f64);
                [v3(1., 0., 0.), v3(-1., 0., 0.), v3(0., 0., 1.), v3(0., 0., -1.)].into_iter().min_by(|p, q| far(*p).total_cmp(&far(*q))).unwrap()
            };
            let front = if way.x.abs() > way.z.abs() { v3(way.x.signum(), 0., 0.) } else { v3(0., 0., way.z.signum()) };
            let (w, d) = if front.x == 0.0 { (a, b) } else { (b, a) };
            Yard { at: v3(x, soil(x, z), z), front, w, d }
        })
    }
    /// To the right, for somebody who stands in the gate and looks in.
    pub fn right(&self) -> Vec3 {
        v3(self.front.z, 0., -self.front.x) * -1.0
    }
    /// A place in it: so far to the right of the middle, so far out towards the gate.
    pub fn at(&self, u: f32, v: f32) -> Vec3 {
        let p = self.at + self.right() * u + self.front * v;
        v3(p.x, soil(p.x, p.z), p.z)
    }
}
const GATE: f32 = 1.9;
fn fence(b: &mut Builder, solids: &mut Solids, a: Vec3, c: Vec3) {
    let l = (c - a).flat();
    let n = (l / 2.1).round().max(1.0) as usize;
    let q = |i: usize| {
        let p = a.lerp(c, i as f32 / n as f32);
        v3(p.x, soil(p.x, p.z), p.z)
    };
    for i in 0..=n {
        let p = q(i);
        b.next().cube(p + Vec3::Y * 0.52, v3(0.15, 1.24, 0.15), WOODEN, mat::WOOD);
        if i < n {
            for (y, t) in [(0.42, 0.11), (0.86, 0.13)] {
                b.next().bar(p + Vec3::Y * y, q(i + 1) + Vec3::Y * (y + 0.02), t * 0.5, t * 0.5, 6, WOODEN.lit(1.1), mat::WOOD);
            }
        }
    }
    let m = (a + c) * 0.5;
    solids.block(Block { x: m.x, z: m.z, a: ((c.x - a.x).abs() * 0.5).max(0.09), b: ((c.z - a.z).abs() * 0.5).max(0.09), h: 1.1, round: false });
}
/// Spears, swords and shields for whoever came without.
fn rack(b: &mut Builder, solids: &mut Solids, p: Vec3, yaw: f32) {
    b.push(Mat4::trs(p, Quat::axis(Vec3::Y, yaw), Vec3::ONE));
    for x in [-1.05, 1.05] {
        b.next().cube(v3(x, 0.72, 0.), v3(0.12, 1.44, 0.14), WOODEN, mat::WOOD);
        b.next().cube(v3(x, 0.05, 0.), v3(0.16, 0.10, 0.72), WOODEN, mat::WOOD);
    }
    for (y, z) in [(1.18, 0.05), (0.30, 0.05)] {
        b.next().cube(v3(0., y, z), v3(2.2, 0.09, 0.10), WOODEN.lit(1.08), mat::WOOD);
    }
    for i in 0..5 {
        let x = -0.8 + i as f32 * 0.4;
        let foot = v3(x, 0.08, 0.26);
        let up = v3(x + (i as f32 * 2.3).sin() * 0.03, 1.0, -0.13).norm();
        let long = if i % 2 == 0 { 2.0 } else { 1.05 };
        b.next().bar(foot, foot + up * long, 0.028, 0.024, 7, hex(0x9a7448), mat::WOOD);
        if i % 2 == 0 {
            b.next().bar(foot + up * long, foot + up * (long + 0.30), 0.052, 0.004, 5, hex(0xb9c2cc), mat::METAL);
        } else {
            b.next().bar(foot + up * 0.74, foot + up * 1.42, 0.034, 0.012, 5, hex(0xb08a58), mat::WOOD);
            b.next().bar(foot + up * 0.74 - Vec3::ONE * 0.0 + v3(-0.13, 0., 0.), foot + up * 0.74 + v3(0.13, 0., 0.), 0.026, 0.026, 6, hex(0x7a5a3a), mat::WOOD);
        }
    }
    b.pop();
    let along = Vec3::heading(yaw + PI * 0.5);
    solids.block(Block { x: p.x, z: p.z, a: 0.2 + along.x.abs() * 0.95, b: 0.2 + along.z.abs() * 0.95, h: 1.3, round: false });
}
pub(super) fn build(solids: &mut Solids, signs: &mut Vec<(String, String, [f32; 6])>, lamps: &mut Vec<Lamp>) -> Vec<Still> {
    Yard::all().zip(&SEATS).map(|(y, s)| {
        let mut b = Builder::new();
        let (w, d) = (y.w - 0.2, y.d - 0.2);
        let (out, yaw) = (y.front, y.front.yaw());
        let corner = |u: f32, v: f32| y.at(u, v);
        for (p, q) in [((-w, d), (-GATE, d)), ((GATE, d), (w, d)), ((w, d), (w, -d)), ((w, -d), (-w, -d)), ((-w, -d), (-w, d))] {
            fence(&mut b, solids, corner(p.0, p.1), corner(q.0, q.1));
        }
        // the gate: two posts, a board across and a lantern on each
        let c = [0x35507f, 0x2f7a70, 0xa8562c, 0x3a62a8, 0x7a4a34][match s.realm { Realm::Elf => 1, Realm::Beast => 2, Realm::Human => 3, Realm::Dwarf => 4, _ => 0 }];
        for k in [-1.0, 1.0] {
            let p = y.at(GATE * k, d);
            b.next().bar(p - Vec3::Y * 0.2, p + Vec3::Y * 3.1, 0.13, 0.11, 9, WOODEN, mat::WOOD);
            b.next().ball(p + Vec3::Y * 3.18, Vec3::ONE * 0.16, GOLD, mat::METAL, 7);
            solids.block(Block { x: p.x, z: p.z, a: 0.2, b: 0.2, h: 3.0, round: true });
            // a banner in the colours of the land
            b.push(Mat4::trs(p + out * 0.14, Quat::axis(Vec3::Y, yaw), Vec3::ONE));
            b.next().cube(v3(0., 1.72, 0.), v3(0.52, 1.35, 0.03), hex(c), mat::CLOTH);
            b.next().cube(v3(0., 1.72, 0.02), v3(0.10, 1.05, 0.02), hex(0xe9d9a8), mat::CLOTH);
            b.pop();
            lamps.push(Lamp { pos: p + Vec3::Y * 2.7 - out * 0.3, street: true });
        }
        let m = y.at(0.0, d) + Vec3::Y * 2.72;
        b.push(Mat4::trs(m, Quat::axis(Vec3::Y, yaw), Vec3::ONE));
        b.next().cube(Vec3::ZERO, v3(GATE * 2.0 + 0.5, 0.56, 0.12), hex(0x513427), mat::WOOD);
        b.pop();
        let face = m + out * 0.08;
        signs.push(("Training Yard".into(), String::new(), [face.x, face.y, face.z, yaw, 3.0, 0.46]));
        rack(&mut b, solids, y.at(w - 0.55, d - 2.6), (y.right() * -1.0).yaw());
        // straw to fall on, and something to drink
        for (u, v, up) in [(-w + 1.1, d - 1.0, 0.0), (-w + 1.1, d - 2.2, 0.0), (-w + 1.05, d - 1.6, 0.72)] {
            let p = y.at(u, v) + Vec3::Y * (0.36 + up);
            b.next().block(p, v3(1.05, 0.70, 1.05), v3(0., yaw + u * 0.7 + v, 0.), hex(0xd9b75c), mat::CLOTH);
            for k in [-0.26, 0.26] {
                b.push(Mat4::trs(p, Quat::axis(Vec3::Y, yaw + u * 0.7 + v), Vec3::ONE));
                b.next().cube(v3(k, 0., 0.), v3(0.05, 0.73, 1.08), hex(0x8a6a3c), mat::CLOTH);
                b.pop();
            }
        }
        let p = y.at(-w + 1.1, d - 1.6);
        solids.block(Block { x: p.x, z: p.z, a: 1.05, b: 1.05, h: 1.4, round: false });
        let p = y.at(w - 0.8, d - 0.9);
        b.next().lathe(p, &[(0.0, 0.0), (0.27, 0.0), (0.35, 0.28), (0.36, 0.45), (0.33, 0.72), (0.28, 0.9), (0.25, 0.9), (0.25, 0.82), (0.0, 0.82)], 18, hex(0x8a5c38), mat::WOOD);
        for (h, r) in [(0.16, 0.325), (0.68, 0.345)] {
            b.next().lathe(p + Vec3::Y * h, &[(r, 0.0), (r + 0.02, 0.01), (r + 0.02, 0.06), (r, 0.07)], 18, hex(0x5d5a62), mat::METAL);
        }
        solids.block(Block { x: p.x, z: p.z, a: 0.36, b: 0.36, h: 0.9, round: true });
        Still::new(b, 230., true)
    }).collect()
}
#[test]
fn every_city_has_a_yard_with_a_way_in() {
    assert_eq!(YARDS.len(), SEATS.len() + 1);
    let mut s = Solids::default();
    build(&mut s, &mut Vec::new(), &mut Vec::new());
    for (y, seat) in Yard::all().zip(&SEATS) {
        for k in 0..12 {
            let p = y.at(0.0, y.d + 3.0 - k as f32 * 0.5);
            assert!(!s.blocked(p.x, p.z, 0.4), "{}: {p:?}", seat.name);
        }
        let far = (y.at.x - seat.x as f32).hypot(y.at.z - seat.z as f32);
        assert!(far < seat.r as f32 + 60.0, "{} has its yard too far away", seat.name);
        // level enough to fight on
        let (lo, hi) = (-4..=4).flat_map(|i| (-4..=4).map(move |j| (i, j))).map(|(i, j)| y.at(y.w * i as f32 / 4.0, y.d * j as f32 / 4.0).y).fold((1e9f32, -1e9f32), |a, h| (a.0.min(h), a.1.max(h)));
        assert!(hi - lo < 0.6, "{}: {lo} to {hi}", seat.name);
    }
}
#[test]
#[ignore]
fn where_masters_stand() {
    for y in Yard::all() {
        let p = y.at(-2.6, y.d - 2.2);
        println!("MASTER {:.2} {:.2} {:.3}", p.x, p.z, y.front.yaw());
    }
}
