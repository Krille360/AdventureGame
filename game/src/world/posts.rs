//! Where the coaches stop: a post with a board beside the road, at both ends of every line (`lore::wagons::COACHES`).
use super::*;
use lore::routes::{name, way};
use lore::wagons::COACHES;

#[derive(Clone)]
/// A post: which coach stops there, in which place, where it goes from there, where the post is, and which way it looks.
pub struct Stop {
    pub coach: usize,
    pub town: usize,
    pub to: usize,
    pub at: Vec3,
    pub yaw: f32,
}
/// Beside the road into a place, where nothing else is, near to where the coach waits.
fn beside(solids: &Solids, town: usize, to: usize, home: bool) -> Option<(Vec3, f32)> {
    let w = way(town, to)?;
    let far = if home { [21.0f32, 25.0, 17.0, 29.0, 33.0] } else { [11.0, 15.0, 31.0, 35.0, 39.0] };
    far.into_iter().flat_map(|s| [6.0f32, -6.0, 7.5, -7.5, 9.0, -9.0].map(|o| (s, o))).find_map(|(s, o)| {
        let (p, d) = (w.at(s), w.dir(s));
        let q = v3(p[0] - d[1] * o, 0., p[1] + d[0] * o);
        let y = solids.height(q.x, q.z);
        let level = (y - solids.height(p[0], p[1])).abs() < 1.2;
        // it looks at the road
        let to = v3(p[0] - q.x, 0., p[1] - q.z);
        (level && y > WATER + 0.4 && !solids.founded(q.x, q.z, 1.1)).then(|| (v3(q.x, y, q.z), to.yaw()))
    })
}
pub fn build(solids: &mut Solids, signs: &mut Vec<(String, String, [f32; 6])>) -> (Vec<Stop>, Vec<Still>) {
    let (mut stops, mut still): (Vec<Stop>, Vec<Still>) = (Vec::new(), Vec::new());
    for (i, (a, b)) in COACHES.into_iter().enumerate() {
        for (town, to, home) in [(a, b, true), (b, a, false)] {
            let Some((at, yaw)) = beside(solids, town, to, home) else { continue };
            solids.pave(Slab { x: at.x, z: at.z, a: 0.8, b: 0.8, side: v3(1., 0., 0.), round: true });
            solids.block(Block { x: at.x, z: at.z, a: 0.16, b: 0.16, h: 2.6, round: true });
            stops.push(Stop { coach: lore::routes::PLACES + i, town, to, at, yaw });
            let q = Quat::axis(Vec3::Y, yaw);
            let sign = at + q.rot(v3(0., 2.06, 0.075));
            signs.push(("Coach".into(), format!("to {}", name(to)), [sign.x, sign.y, sign.z, yaw, 1.36, 0.50]));
            if ink::gl::is_blind() { continue; }
            let mut m = Builder::new();
            let (oak, iron) = (hex(0x7a5238), hex(0x3f3a45));
            m.push(Mat4::trs(at, q, Vec3::ONE));
            m.next().lathe(v3(0., -0.3, 0.), &[(0.085, 0.0), (0.075, 2.75), (0.10, 2.78), (0.10, 2.84), (0.0, 2.98)], 9, oak, mat::WOOD);
            m.next().lathe(v3(0., -0.12, 0.), &[(0.26, 0.0), (0.22, 0.20), (0.0, 0.24)], 9, hex(0x8f8a86), mat::ROCK);
            m.next().cube(v3(0., 2.06, 0.05), v3(1.46, 0.60, 0.045), oak.lit(1.15), mat::WOOD);
            for x in [-0.60f32, 0.60] { m.next().ball(v3(x, 2.06, 0.075), Vec3::ONE * 0.022, iron, mat::METAL, 6); }
            // a horseshoe over the board, for luck and for those who cannot read
            let l: Vec<(Vec3, f32, Rgb)> = (0..=12).map(|i| { let a = PI * (-0.25 + 1.5 * i as f32 / 12.0); (v3(a.cos() * 0.12, 2.52 + a.sin() * 0.14, 0.09), 0.022, iron) }).collect();
            m.next().tube(&l, 6, mat::METAL);
            m.pop();
            still.push(Still::new(m, 150.0, false));
        }
    }
    (stops, still)
}
