//! Food stalls. The capital has a market, and the hollow and the hold have their own kettles. Every other town has one
//! stall where somebody sells what is eaten there, so that nobody has to buy bread from whoever sells remedies.
use super::*;
use lore::{lands::SEATS, places::LARDERS};

/// How far behind the middle of the table the seller stands.
pub const BEHIND: f32 = 1.4;
pub(super) fn build(solids: &mut Solids, signs: &mut Vec<(String, String, [f32; 6])>, lamps: &mut Vec<Lamp>) -> Vec<Still> {
    LARDERS.iter().map(|&(name, x, z, yaw)| {
        let at = v3(x, soil(x, z), z);
        let turn = Quat::axis(Vec3::Y, yaw);
        let out = Vec3::heading(yaw);
        // the cloth has the colour of the land
        let realm = SEATS.iter().min_by(|a, b| (a.x as f32 - x).hypot(a.z as f32 - z).total_cmp(&(b.x as f32 - x).hypot(b.z as f32 - z))).map(|s| s.realm);
        let c = hex(match realm { Some(Realm::Elf) => 0x2f7a70, Some(Realm::Beast) => 0xa8562c, Some(Realm::Human) => 0x3a62a8, _ => 0xa93a3f });
        let made = move |care: usize| {
            let mut b = Builder::new();
            b.push(Mat4::trs(at, turn, Vec3::ONE));
            // a table with boards down to the ground
            b.next().cube(v3(0., 0.96, 0.), v3(3.2, 0.08, 1.2), WOODEN.lit(1.15), mat::WOOD);
            for i in 0..9 {
                let u = (i as f32 - 4.0) * 0.345;
                b.next().cube(v3(u, 0.40, 0.50), v3(0.325, 1.06, 0.05), WOODEN.lit(0.94 + 0.05 * (i % 3) as f32), mat::WOOD);
            }
            for u in [-1.52, 1.52] {
                b.next().cube(v3(u, 0.40, -0.02), v3(0.06, 1.06, 1.04), WOODEN.lit(0.92), mat::WOOD);
            }
            for (u, v, h) in [(-1.6, 0.62, 2.36), (1.6, 0.62, 2.36), (-1.6, -0.62, 2.86), (1.6, -0.62, 2.86)] {
                b.next().bar(v3(u, -0.3, v), v3(u, h, v), 0.055, 0.05, if care == 0 { 5 } else { 9 }, WOODEN.lit(0.85), mat::WOOD);
            }
            for (v, h) in [(0.62, 2.34), (-0.62, 2.84)] {
                b.next().bar(v3(-1.72, h, v), v3(1.72, h, v), 0.045, 0.045, if care == 0 { 5 } else { 9 }, WOODEN.lit(0.85), mat::WOOD);
            }
            // striped cloth from the back down over the front, with a hem that hangs
            let (top, low) = (v3(0., 2.94, -0.86), v3(0., 2.30, 0.98));
            let tilt = Quat::axis(v3(1., 0., 0.), (top.y - low.y).atan2(low.z - top.z));
            let long = (low - top).len();
            for i in 0..10 {
                let u = (i as f32 - 4.5) * 0.37;
                let c = if i % 2 == 0 { c } else { hex(0xefe2c4) };
                b.push(Mat4::trs((top + low) * 0.5 + v3(u, 0., 0.), tilt, Vec3::ONE));
                b.next().cube(Vec3::ZERO, v3(0.37, 0.035, long), c, mat::CLOTH);
                b.pop();
                b.next().cube(v3(u, 2.20 - 0.05 * (i % 2) as f32, 0.97), v3(0.36, 0.26 + 0.05 * (i % 2) as f32, 0.03), c, mat::CLOTH);
            }
            for u in [-1.05, 1.05] {
                b.next().bar(v3(u, 2.45, 0.30), v3(u, 3.30, 0.30), 0.04, 0.035, if care == 0 { 5 } else { 9 }, WOODEN.lit(0.85), mat::WOOD);
            }
            // sacks beside it, for whoever cooks at home
            for (u, v, k) in [(2.02, -0.10, 1.0), (1.98, 0.42, 0.78)] {
                b.next().lathe(v3(u, 0., v), &[(0.0, 0.0), (0.26 * k, 0.0), (0.31 * k, 0.16 * k), (0.29 * k, 0.42 * k), (0.15 * k, 0.60 * k), (0.19 * k, 0.70 * k), (0.0, 0.66 * k)], if care == 0 { 8 } else { 18 }, hex(0xc2a878).lit(0.9 + 0.1 * k), mat::CLOTH);
            }
            b.push(Mat4::at(v3(0., 1.0, 0.)));
            let goods = wares::stall(wares::Trade::Larder, (x * 17.0 + z * 31.0).abs() as u32, care);
            b.append(&goods.verts, &goods.idx);
            b.pop();
            b.pop();
            b
        };
        let (a, d) = if out.x.abs() > 0.5 { (0.70, 1.68) } else { (1.68, 0.70) };
        solids.block(Block { x, z, a, b: d, h: 1.05, round: false });
        let side = at + v3(yaw.cos(), 0., -yaw.sin()) * 2.0 + out * 0.12;
        solids.block(Block { x: side.x, z: side.z, a: 0.42, b: 0.42, h: 0.6, round: true });
        // high enough that the name of whoever stands below does not lie over it
        let board = at + Vec3::Y * 3.22 + out * 0.36;
        signs.push((name.into(), "Food and drink".into(), [board.x, board.y, board.z, yaw, 2.5, 0.44]));
        lamps.push(Lamp { pos: at + Vec3::Y * 2.15 + out * 0.3, street: true });
        let mut s = Still::new(made(1), 130.0, true);
        let far = made(0);
        s.coarse = Some(Pending::new((far.verts, far.idx)));
        s.fine = Some(DetailMesh::new(move || made(2)));
        s
    }).collect()
}
#[test]
fn every_town_sells_food_where_one_can_get_at_it() {
    use crate::play::people::PEOPLE;
    let mut s = Solids::default();
    build(&mut s, &mut Vec::new(), &mut Vec::new());
    for &(name, x, z, yaw) in &LARDERS {
        let f = Vec3::heading(yaw);
        let cook = PEOPLE.iter().find(|p| p.shop == "cook" && p.sign == name).unwrap_or_else(|| panic!("nobody stands at {name}"));
        let p = v3(x, 0., z) - f * BEHIND;
        assert!((cook.x - p.x).hypot(cook.z - p.z) < 0.05 && Vec3::heading(cook.yaw).dot(f) > 0.99 && cook.keeper, "{} should stand at {p:?}", cook.name);
        assert!(!s.blocked(p.x, p.z, 0.4) && !s.blocked(x + f.x * 1.3, z + f.z * 1.3, 0.4) && s.blocked(x, z, 0.3), "{name}");
        // nobody else has their place there
        assert!(PEOPLE.iter().all(|q| std::ptr::eq(q, cook) || (q.x - x).hypot(q.z - z) > 2.6), "{name} stands on somebody's toes");
    }
    // wherever there are remedies there is food too, but not from the same hands
    for q in PEOPLE.iter().filter(|p| p.shop == "potions") {
        assert!(PEOPLE.iter().any(|p| matches!(p.shop, "cook" | "stewpot" | "bakery" | "inn") && (p.x - q.x).hypot(p.z - q.z) < 60.0), "there is nothing to eat near {}", q.name);
    }
}
