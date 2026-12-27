//! Editable pinnae from art/Ears.blend. One positive-X ear per design.
//! Mirror the winding with the position and use inverse scales for normals.
use super::{
    body::*,
    figure::{Model, NO_FACE},
    person::Look,
    rig::HEAD,
};
use ink::{mesh::*, *};
use std::sync::OnceLock;

struct Ear {
    points: Vec<(Vec3, Vec3, f32, f32)>,
    indices: Vec<u16>,
}

fn library() -> &'static [Ear; 12] {
    static DATA: OnceLock<[Ear; 12]> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut bytes = &include_bytes!("../../../art/ears.mesh")[..];
        assert_eq!(&bytes[..4], b"EAR1");
        bytes = &bytes[4..];
        let short = |b: &[u8]| u16::from_le_bytes([b[0], b[1]]);
        let ears = std::array::from_fn(|_| {
            let (n, faces) = (short(bytes) as usize, short(&bytes[2..]) as usize);
            let points = bytes[4..4 + n * 11]
                .chunks_exact(11)
                .map(|p| {
                    let coord = |i| short(&p[i..]) as i16 as f32 * 0.00001;
                    let norm = |i: usize| p[i] as i8 as f32;
                    (
                        v3(coord(0), coord(2), coord(4)),
                        v3(norm(6), norm(7), norm(8)).norm(),
                        p[9] as f32 / 255.,
                        p[10] as f32 / 255.,
                    )
                })
                .collect();
            bytes = &bytes[4 + n * 11..];
            let indices = bytes[..faces * 6].chunks_exact(2).map(short).collect();
            bytes = &bytes[faces * 6..];
            Ear { points, indices }
        });
        assert!(bytes.is_empty());
        ears
    })
}

impl Body {
    // Size changes the whole ear. Length stretches only its longitudinal axis.
    pub(super) fn ear_scale(&self, animal: bool) -> Vec3 {
        let size = 2. * self.b.ears - 1.;
        let k = if animal {
            1. + 0.60 * size
        } else {
            1. + 0.55 * size
        };
        let k = k * if !animal && self.b.race == Race::Dwarf {
            1.14
        } else {
            1.
        };
        let length = 2. * self.b.ear_length - 1.;
        let factor = if animal {
            0.58
        } else if self.b.race.round_eared() {
            0.36
        } else {
            0.54
        };
        // The roots share a limited amount of room on the crown.
        let width = if animal { k.min(1.09) } else { k };
        let height = k * (1. + length * factor);
        v3(width, if animal { height.max(0.30) } else { height }, width) * self.big
    }

    fn ear_axes(&self) -> [Vec3; 3] {
        let (s, c) = 0.42f32.sin_cos();
        let tilt = |q: Vec3| v3(q.x * c - q.z * s, q.y, q.x * s + q.z * c);
        if self.b.race.round_eared() {
            return [tilt(v3(0., 0., -1.)), Vec3::Y, tilt(v3(1., 0., 0.))];
        }
        let along = v3(0.52, 0.42, -0.74).norm();
        let up = v3(0.10, 0.86, 0.50);
        let across = (along * along.dot(up) - up).norm();
        [tilt(across), tilt(along), tilt(across.cross(along))]
    }

    /// The hair only needs the outer envelope, never the folds inside it.
    pub(super) fn ear(&self, p: Vec3) -> f32 {
        let d = p - self.ear_root;
        let [x, y, z] = self.ear_axes();
        let scale = self.ear_scale(false);
        let (a, t, h) = (d.dot(x) / scale.x, d.dot(y) / scale.y, d.dot(z) / scale.z);
        let dist = if self.b.race.round_eared() {
            ink::sculpt::egg(v3(a, t, h), v3(0.005, 0., 0.004), v3(0.019, 0.031, 0.010))
        } else {
            let l = match self.b.race {
                Race::Elf => 0.092,
                Race::Goblin => 0.130,
                Race::Demon => 0.080,
                _ => 0.062,
            };
            let u = ((t + 0.016) / (l + 0.016)).clamp(0., 1.);
            let width = 0.023 * (1. - u.powf(1.8)).powf(0.76) + 0.001;
            ((a / width).hypot((h - 0.002) / 0.008) - 1.)
                .mul_add(0.008, 0.)
                .max(-0.016 - t)
                .max(t - l)
        };
        dist * scale.x
    }
}

pub(super) fn add(model: &mut Model, b: &Body, l: &Look, warm: Rgb) {
    let kin = l.extra.kin.min(6);
    let beast = kin != 0;
    let id = if beast {
        5 + kin as usize
    } else {
        match b.b.race {
            Race::Dwarf => 1,
            Race::Elf => 2,
            Race::Orc => 3,
            Race::Goblin => 4,
            Race::Demon => 5,
            _ => 0,
        }
    };
    let ear = &library()[id];
    let (origin, [x, y, z]) = if beast {
        let (root, up, ..) = super::extras::ear_base(b, kin, 1.);
        let across = v3(up.y, -up.x, 0.).norm();
        (root + Vec3::Y * b.at.head, [across, up, across.cross(up)])
    } else {
        (b.ear_root, b.ear_axes())
    };
    let scale = b.ear_scale(beast);
    let (base, lining, material) = if beast {
        (
            if l.wear.chosen { l.extra.fur } else { l.hair },
            hex(0xf1ad99),
            mat::CLOTH,
        )
    } else {
        (l.skin, warm, mat::SKIN)
    };
    for side in [1., -1.] {
        let mirror = |p: Vec3| v3(side * p.x, p.y, p.z);
        let start = model.verts.len() as u32;
        for &(p, n, tint, shade) in &ear.points {
            let p =
                mirror(origin + x * (p.x * scale.x) + y * (p.y * scale.y) + z * (p.z * scale.z));
            let n = mirror(x * (n.x / scale.x) + y * (n.y / scale.y) + z * (n.z / scale.z)).norm();
            let c = base.mix(lining, tint).lit(1. - shade);
            model.verts.push(SkinVert {
                v: vert(p, n, c, material, 1),
                bones: [HEAD as u8, 0, 0, 0],
                weights: [255, 0, 0, 0],
                uv: NO_FACE,
            });
        }
        for tri in ear.indices.chunks_exact(3) {
            let mut ids = [tri[0], tri[1], tri[2]].map(|i| start + i as u32);
            if side < 0. {
                ids.swap(1, 2);
            }
            model.idx.extend(ids);
        }
    }
}

#[test]
fn the_blender_library_mirrors_and_scales_on_every_head() {
    for race in RACES {
        for kin in 0..=if race == Race::Beast { 6 } else { 0 } {
            for female in [false, true] {
                for width in [0., 1.] {
                    let mut l = Look::default();
                    l.extra.kin = kin;
                    let mut old = 0.;
                    for (ears, ear_length) in [(0., 0.), (0.5, 0.5), (1., 1.)] {
                        l.build = Build {
                            female,
                            race,
                            width,
                            ears,
                            ear_length,
                            ..Build::default()
                        };
                        let b = Body::new(l.build);
                        let mut model = Model::default();
                        add(&mut model, &b, &l, l.skin);
                        let n = model.verts.len() / 2;
                        let mut extent = 0.0f32;
                        let mut rooted = false;
                        for (a, c) in model.verts[..n].iter().zip(&model.verts[n..]) {
                            let p = a.v.pos;
                            assert_eq!(v3(-p.x, p.y, p.z), c.v.pos);
                            assert_eq!(a.bones[0], HEAD as u8);
                            extent = extent.max((p - model.verts[0].v.pos).len());
                            rooted |= b.face(p) < 0.;
                        }
                        assert!(
                            rooted && extent > old,
                            "{race:?} kin={kin} ears={ears} rooted={rooted}"
                        );
                        old = extent;
                        assert!(model.idx.iter().all(|i| (*i as usize) < 2 * n));
                    }
                }
            }
        }
    }
}
