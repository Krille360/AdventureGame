//! Relief fitted to the finished garment, before skinning. The frontmost
//! triangle wins, including over padded clothes and overlapping plates.
use super::{body::Body, figure::Model, outfit::Outfit, person::Look};
use ink::{mesh::*, *};

const N: usize = 96;
const STEP: f32 = 0.0035;

struct Front {
    depth: Vec<f32>,
    top: f32,
}

impl Front {
    fn new(model: &Model, top: f32) -> Self {
        let mut depth = vec![0f32; N * N];
        for t in model.idx.chunks_exact(3) {
            let at = |i: u32| model.verts[i as usize].v.pos;
            let a = at(t[0]);
            if a.y < top - 0.35 || a.y > top + 0.04 || a.z < 0.0 || a.x.abs() > 0.2 {
                continue;
            }
            let (b, c) = (at(t[1]), at(t[2]));
            let (u, v) = (b - a, c - a);
            let det = u.x * v.y - u.y * v.x;
            if det.abs() < 1e-10 {
                continue;
            }
            let lo = a.min(b).min(c);
            let hi = a.max(b).max(c);
            let mid = N as f32 * 0.5;
            for j in ((top - hi.y) / STEP).ceil() as usize..=(((top - lo.y) / STEP) as usize).min(N - 1) {
                let y = top - j as f32 * STEP - a.y;
                for i in (mid + lo.x / STEP).ceil() as usize..=((mid + hi.x / STEP) as usize).min(N - 1) {
                    let x = (i as f32 - mid) * STEP - a.x;
                    let r = (x * v.y - y * v.x) / det;
                    let s = (y * u.x - x * u.y) / det;
                    if r >= -0.0001 && s >= -0.0001 && r + s <= 1.0001 {
                        depth[j * N + i] = depth[j * N + i].max(a.z + r * u.z + s * v.z);
                    }
                }
            }
        }
        Self { depth, top }
    }
    fn at(&self, x: f32, drop: f32) -> Vec3 {
        let i = (N as f32 * 0.5 + x / STEP).round() as usize;
        let j = (drop / STEP).round() as usize;
        let mut z = 0f32;
        // Bridge narrow seams and keep the thread above the outer layer.
        for y in j.saturating_sub(1)..=(j + 1).min(N - 1) {
            for x in i.saturating_sub(1)..=(i + 1).min(N - 1) {
                z = z.max(self.depth[y * N + x]);
            }
        }
        v3(x, self.top - drop, z + 0.002)
    }
}

pub fn sew(model: &mut Model, body: &Body, look: &Look, fine: f32) {
    use Outfit::*;
    let style = if look.wear.chosen && look.wear.own == 1 {
        Regalia
    } else {
        look.outfit
    };
    if fine > 2.
        || (look.wear.chosen && look.wear.own == 2)
        || !matches!(style, Knight | Guard | Ranger | Mage | Regalia | Traveller | Gown | Coat)
    {
        return;
    }
    let surface = Front::new(model, body.at.shoulder.y + 0.012);
    let at = |x, y| surface.at(x, y);
    let mut b = Builder::new();
    b.part = 81;
    let gold = hex(0xf6c568);
    let shadow = hex(0x814722);
    let jewel = match style {
        Ranger => 0x35cf92,
        Mage | Gown => 0xa785fc,
        Traveller | Coat => 0xe44938,
        _ => 0x30c7ed,
    };
    let armour = matches!(style, Knight | Guard | Regalia);
    let pin = if armour {
        0.077
    } else if style == Ranger {
        0.131
    } else {
        0.104
    };
    let scale = if armour { 1. } else { 0.73 };
    let sides = if fine < 1. { 10 } else { 6 };
    for side in [-1., 1.] {
        let p = |x, y| at(x * side, y);
        // Two festoons meet at the central setting. Short lengths let the
        // chain follow the same bend as the bones below it.
        for row in 0..if armour || style == Mage { 2 } else { 1 } {
            let chain = |t: f32| {
                p(
                    0.113 * t,
                    pin * (1. - t) + 0.029 * t + (0.028 + row as f32 * 0.068) * t * (1. - t),
                )
            };
            let line: Vec<_> = (0..=20).map(|i| (chain(i as f32 / 20.), 0.0019, gold)).collect();
            b.tube(&line, 6, mat::METAL);
            for i in 2..10 {
                b.ball(chain(i as f32 / 10.), Vec3::ONE * 0.003, hex(0xffe6ae), mat::METAL, 5);
            }
        }
        b.ball(p(0.113, 0.029), v3(0.011, 0.011, 0.006), gold, mat::METAL, sides);
        if armour {
            // Three swept feathers, each with a raised spine.
            for j in 0..3 {
                let f = j as f32;
                let tip = 0.105 - 0.017 * f;
                let mut last: Option<[Vec3; 3]> = None;
                for i in 0..=14 {
                    let t = i as f32 / 14.;
                    let x = 0.012 + (tip - 0.012) * t;
                    let y = pin + 0.023 + 0.016 * f - 0.045 * t * t + 0.007 * t;
                    let w = 0.0075 * (1. - t * t);
                    let strip = [p(x, y - w * side), p(x, y) + v3(0., 0., 1.) * 0.006, p(x, y + w * side)];
                    if let Some([a, c, d]) = last {
                        b.tri([a, c, strip[0]], gold, mat::METAL);
                        b.tri([strip[0], c, strip[1]], gold, mat::METAL);
                        b.tri([c, d, strip[1]], shadow, mat::METAL);
                        b.tri([strip[1], d, strip[2]], shadow, mat::METAL);
                    }
                    last = Some(strip);
                }
            }
            for row in 0..2 {
                let line: Vec<_> = (0..=24)
                    .map(|i| {
                        let t = i as f32 / 24.;
                        (
                            p(t * 0.108, 0.264 - 0.11 * t * t + 0.019 * row as f32),
                            if row == 0 { 0.005 } else { 0.002 },
                            if row == 0 { hex(0x253d71) } else { gold },
                        )
                    })
                    .collect();
                b.tube(&line, 6, mat::METAL);
            }
        } else if matches!(style, Ranger | Coat | Mage) {
            for i in 0..4 {
                let y = 0.194 + i as f32 * 0.033;
                b.ball(p(0.028, y), Vec3::ONE * 0.0055, gold, mat::METAL, sides);
                let cord: Vec<_> = (0..=8)
                    .map(|k| {
                        let t = k as f32 / 8.;
                        (p(0.028 * t, y + 0.008 * (1. - t * t)), 0.0025, gold)
                    })
                    .collect();
                b.tube(&cord, 5, mat::METAL);
            }
        }
    }
    let centre = at(0., pin) + v3(0., 0., 1.) * 0.006;
    for (z, w, h, c) in [
        (0., 0.027, 0.037, shadow),
        (0.003, 0.025, 0.035, gold),
        (0.007, 0.019, 0.027, hex(0x182349)),
        (0.010, 0.016, 0.024, hex(jewel)),
    ] {
        b.ball(centre + v3(0., 0., 1.) * z, v3(w, h, 0.009) * scale, c, mat::METAL, sides + 4);
    }
    b.ball(
        centre + v3(-0.005, 0.009, 0.018) * scale,
        Vec3::ONE * 0.003,
        hex(0xffffff),
        mat::METAL,
        6,
    );
    let pin = crate::world::built::frontier::model(include_bytes!("../../assets/sunpin.mesh"), None);
    b.push(Mat4::trs(centre, Quat::ID, Vec3::ONE * scale));
    b.append(&pin.verts, &pin.idx);
    b.pop();
    let base = model.verts.len() as u32;
    model.verts.extend(b.verts.into_iter().map(|v| {
        let (bones, weights) = body.weights(v.pos);
        SkinVert {
            v,
            bones,
            weights,
            uv: [-9.; 2],
        }
    }));
    model.idx.extend(b.idx.into_iter().map(|i| i + base));
}

#[test]
fn fittings_follow_the_outer_layer_and_keep_bone_weights() {
    let look = Look {
        outfit: Outfit::Knight,
        ..Default::default()
    };
    let body = Body::new(look.build);
    let top = body.at.shoulder.y + 0.012;
    let mut b = Builder::new();
    for depth in [0.14, 0.10] {
        b.cube(v3(0., top - 0.15, depth), v3(0.31, 0.34, 0.02), hex(0x443399), mat::CLOTH);
    }
    let mut model = Model {
        idx: b.idx,
        verts: b
            .verts
            .into_iter()
            .map(|v| SkinVert {
                v,
                bones: [0; 4],
                weights: [255, 0, 0, 0],
                uv: [-9.; 2],
            })
            .collect(),
    };
    let start = model.verts.len();
    sew(&mut model, &body, &look, 2.13);
    assert_eq!(model.verts.len(), start);
    sew(&mut model, &body, &look, 0.9);
    assert!(model.verts.len() > start);
    assert!(model.idx.iter().all(|&i| (i as usize) < model.verts.len()));
    for v in &model.verts[start..] {
        assert!(v.v.pos.z > 0.14 && v.v.pos.z < 0.19);
        assert_eq!(v.weights.iter().map(|x| *x as i32).sum::<i32>(), 255);
    }
}
