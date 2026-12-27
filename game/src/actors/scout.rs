//! Blender round-trip for --lab. The normal character creator never reads this file.
use super::{
    body::{Body, Build, Race},
    figure::Model,
    rig::{Rig, LOOSE},
};
use ink::{mesh::*, *};
use std::io::{self, Read};

fn take<const N: usize>(data: &mut &[u8]) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    data.read_exact(&mut bytes)?;
    Ok(bytes)
}
fn number(data: &mut &[u8]) -> io::Result<f32> {
    let x = f32::from_le_bytes(take(data)?);
    if !x.is_finite() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(x)
}
fn point(data: &mut &[u8]) -> io::Result<Vec3> {
    Ok(v3(number(data)?, number(data)?, number(data)?))
}

pub fn load(
    mut data: &[u8],
    body: &Body,
    shape: [f32; 6],
    tunic: bool,
    belt: bool,
) -> io::Result<Model> {
    let invalid = io::ErrorKind::InvalidData;
    if take::<4>(&mut data)? != *b"ELD5" || !shape.iter().all(|v| (0.0..=1.0).contains(v)) {
        return Err(invalid.into());
    }
    let build = body.b;
    let widths = [
        build.ribcage,
        build.hips,
        build.thigh_width,
        build.calf_width,
    ];
    if !widths.iter().all(|v| (0.0..=1.0).contains(v)) {
        return Err(invalid.into());
    }
    let source = Rig::new(
        Body::new(Build {
            female: body.b.female,
            ..Default::default()
        })
        .at,
    );
    for inv in source.inv {
        if (point(&mut data)? - inv.inv_rigid().point(Vec3::ZERO)).len() > 0.0001 {
            return Err(io::Error::new(
                invalid,
                "Scout rest pose differs from rig.rs",
            ));
        }
    }
    let mut shape = shape;
    shape[1] = shape[1] * 2.0 - 1.0;
    let mut m = Model::default();
    let mut covered = Vec::new();
    let mut body_count = 0;
    for layer in 0..3 {
        let n = u32::from_le_bytes(take(&mut data)?);
        let faces = u32::from_le_bytes(take(&mut data)?);
        if n == 0 || n > 500_000 || faces == 0 || faces > 1_000_000 {
            return Err(invalid.into());
        }
        if layer == 0 {
            body_count = n;
        }
        let base = m.verts.len() as u32;
        for _ in 0..n {
            let mut p = point(&mut data)?;
            // Only the body carries the last three (facial) targets.
            for &v in &shape[..if layer == 0 { 6 } else { 3 }] {
                let mut offset = || take(&mut data).map(|b| i16::from_le_bytes(b) as f32);
                p += v3(offset()?, offset()?, offset()?) * (v * 0.000002);
            }
            for width in widths {
                p.x += i16::from_le_bytes(take(&mut data)?) as f32 * 0.000002 * (2. * width - 1.);
            }
            let uv = [number(&mut data)?, number(&mut data)?];
            let [r, g, b, surface, part] = take(&mut data)?;
            let bones = take::<4>(&mut data)?;
            let weights = take::<4>(&mut data)?;
            if bones.iter().any(|&i| i as usize >= LOOSE)
                || weights.iter().map(|&x| x as u16).sum::<u16>() != 255
            {
                return Err(invalid.into());
            }
            covered.push(part & 128 != 0);
            m.verts.push(SkinVert {
                v: vert(p, Vec3::ZERO, Rgb(r, g, b), surface, part),
                uv,
                bones,
                weights,
            });
        }
        let start = m.idx.len();
        for _ in 0..faces * 3 {
            let i = u32::from_le_bytes(take(&mut data)?);
            if i >= n {
                return Err(invalid.into());
            }
            m.idx.push(base + i);
        }
        if (layer == 1 && !tunic) || (layer == 2 && !belt) {
            m.idx.truncate(start);
            m.verts.truncate(base as usize);
            covered.truncate(base as usize);
        }
    }
    // Only the vertices near the ears differ. The human shape is the basis.
    for race in [Race::Elf, Race::Demon, Race::Dwarf, Race::Beast] {
        let count = u32::from_le_bytes(take(&mut data)?);
        if count > body_count {
            return Err(invalid.into());
        }
        let mut last = None;
        for _ in 0..count {
            let index = u32::from_le_bytes(take(&mut data)?);
            if index >= body_count || last.is_some_and(|i| i >= index) {
                return Err(invalid.into());
            }
            last = Some(index);
            let mut delta = || take(&mut data).map(|b| i16::from_le_bytes(b) as f32 * 0.00001);
            let offset = v3(delta()?, delta()?, delta()?);
            if race == body.b.race {
                m.verts[index as usize].v.pos += offset;
            }
        }
    }
    // Same joint axes, different bind positions. Keep boots, cuffs and sleeves
    // with the shorter dwarf limbs by sharing the skinning weights.
    if body.b.race == Race::Dwarf || body.b.stature != 0. || body.b.hips != 0.5 {
        let target = Rig::new(body.at);
        let shifts: [Vec3; LOOSE] = std::array::from_fn(|i| {
            target.inv[i].inv_rigid().pos() - source.inv[i].inv_rigid().pos()
        });
        for v in &mut m.verts {
            let p = v.v.pos;
            let mut offset = Vec3::ZERO;
            for (&bone, &weight) in v.bones.iter().zip(&v.weights) {
                offset += shifts[bone as usize] * (weight as f32 / 255.0);
            }
            if p.y < source.at.hip.y && p.x.abs() < 0.34 {
                let ankle = source.at.hip.y - source.at.thigh - source.at.shin;
                offset.y = (body.at.hip.y - source.at.hip.y)
                    * ((p.y - ankle) / (source.at.hip.y - ankle)).clamp(0., 1.);
            }
            let trunk = if body.b.race == Race::Dwarf {
                ease(0.9, 1.14, p.y) * ease(1.61, 1.48, p.y) * ease(0.24, 0.12, p.x.abs())
            } else {
                0.
            };
            v.v.pos += offset + v3(p.x * 0.16, 0., p.z * 0.12) * trunk;
        }
    }
    if !data.is_empty() {
        return Err(invalid.into());
    }
    // Area weighted normals after blending. This runs once per build, never per frame.
    let mut normals = vec![Vec3::ZERO; m.verts.len()];
    for t in m.idx.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.verts[i as usize].v.pos);
        let normal = (b - a).cross(c - a);
        for &i in t {
            normals[i as usize] += normal;
        }
    }
    for (v, n) in m.verts.iter_mut().zip(normals) {
        v.v.normal = pack(n.norm(), v.v.normal[3] as u8);
    }
    // Keep triangles crossing a cuff or neckline to avoid gaps at the seam.
    if tunic {
        m.idx = m
            .idx
            .chunks_exact(3)
            .filter(|t| !t.iter().all(|&i| covered[i as usize]))
            .flatten()
            .copied()
            .collect();
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::{
        body::{Body, Build},
        person::Look,
    };
    const FEMALE: &[u8] = include_bytes!("../../../art/ScoutFemale.eld");
    const DATA: &[u8] = include_bytes!("../../../art/Scout.eld");

    fn rig() -> Body {
        let look = Look {
            build: Build {
                female: false,
                ..Default::default()
            },
            ..Default::default()
        }
        .whole();
        Body::new(look.build)
    }

    #[test]
    fn separate_tunic_and_linear_morphs() {
        let rig = rig();
        let body = load(DATA, &rig, [0.; 6], false, false).unwrap();
        let base = load(DATA, &rig, [0.; 6], true, true).unwrap();
        let split = body.verts.len();
        assert!(base.verts.len() > split);
        assert!(base.idx.iter().filter(|&&i| (i as usize) < split).count() < body.idx.len());
        let mut sum = vec![Vec3::ZERO; base.verts.len()];
        for key in 0..6 {
            let mut shape = [0.; 6];
            shape[key] = 1.;
            let a = load(DATA, &rig, shape, true, true).unwrap();
            assert_eq!(a.idx, base.idx);
            let mut moved = [false; 2];
            for (i, (v, b)) in a.verts.iter().zip(&base.verts).enumerate() {
                let delta = v.v.pos - b.v.pos;
                sum[i] += delta;
                moved[usize::from(i >= split)] |= delta.len() > 0.001;
                if (key == 2 && b.v.pos.x.abs() < 0.15) || (key >= 3 && b.v.pos.y < 1.61) {
                    assert_eq!(delta.len(), 0.);
                }
            }
            assert_eq!(moved, [true, key < 3]);
        }
        let mix = load(DATA, &rig, [0.5; 6], true, true).unwrap();
        for (i, v) in mix.verts.iter().enumerate() {
            assert!((v.v.pos - base.verts[i].v.pos - sum[i] * 0.5).len() < 0.00001);
        }
    }

    #[test]
    fn tunic_and_belt_detach_and_the_chest_stays_with_the_torso() {
        use super::super::rig::{ARM_L, ARM_R};
        for (female, data) in [(true, FEMALE), (false, DATA)] {
            let rig = Body::new(Build {
                female,
                ..Default::default()
            });
            let sample = |shirt, belt| load(data, &rig, [0.5; 6], shirt, belt).unwrap();
            let base = sample(false, false).verts.len();
            let tunic = sample(true, false).verts.len() - base;
            let belt = sample(false, true).verts.len() - base;
            assert!(tunic > belt && belt > 0);
            let dressed = sample(true, true);
            assert_eq!(dressed.verts.len(), base + tunic + belt);
            if female {
                let mut count = 0;
                for v in dressed.verts {
                    let p = v.v.pos;
                    if p.x.abs() < 0.1 && p.z > 0.066 && (1.27..1.412).contains(&p.y) {
                        count += 1;
                        for (bone, weight) in v.bones.into_iter().zip(v.weights) {
                            if [ARM_L, ARM_R].contains(&(bone as usize)) {
                                assert_eq!(weight, 0);
                            }
                        }
                    }
                }
                assert!(count > 100);
            }
        }
    }

    #[test]
    fn morph_extremes_keep_triangle_orientation() {
        for (female, data) in [(true, FEMALE), (false, DATA)] {
            let rig = Body::new(Build {
                female,
                ..Default::default()
            });
            let base = load(data, &rig, [0.; 6], true, true).unwrap();
            let normal = |m: &Model, t: &[u32]| {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.verts[i as usize].v.pos);
                (b - a).cross(c - a)
            };
            // Face and torso targets have disjoint support, so vary each trio separately.
            for group in [0, 3] {
                for mask in 1..8 {
                    let mut shape = [0.; 6];
                    for i in 0..3 {
                        shape[group + i] = ((mask >> i) & 1) as f32;
                    }
                    let model = load(data, &rig, shape, true, true).unwrap();
                    for t in base.idx.chunks_exact(3) {
                        assert!(
                            normal(&base, t).dot(normal(&model, t)) > 0.0,
                            "{shape:?} at {t:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn ears_and_stature_follow_the_selected_body() {
        for (female, data) in [(true, FEMALE), (false, DATA)] {
            for race in [
                Race::Human,
                Race::Elf,
                Race::Demon,
                Race::Beast,
                Race::Dwarf,
            ] {
                for tall in [0.25, 0.75] {
                    let look = Look {
                        build: Build {
                            race,
                            female,
                            ..Default::default()
                        },
                        tall,
                        ..Default::default()
                    }
                    .whole();
                    let body = Body::new(look.build);
                    let m = load(data, &body, [0.5; 6], true, true).unwrap();
                    let mut crown = 0f32;
                    let mut width = 0f32;
                    let mut sole = f32::MAX;
                    for v in m.verts {
                        let p = v.v.pos;
                        crown = crown.max(p.y);
                        sole = sole.min(p.y);
                        if p.y > body.at.head + 0.04 {
                            width = width.max(p.x.abs());
                        }
                    }
                    assert!(sole.abs() < 0.015);
                    assert!((crown * look.scale() - look.height_cm() as f32 * 0.01).abs() < 0.006);
                    match race {
                        Race::Elf | Race::Demon => assert!(width > 0.15),
                        Race::Dwarf => assert!(width > 0.12 && width < 0.14),
                        Race::Beast => assert!(width < 0.113),
                        _ if female => assert!((width - 0.1225).abs() < 0.002),
                        _ => assert!((width - 0.1172).abs() < 0.002),
                    }
                }
            }
        }
    }

    #[test]
    fn rejects_bad_scout_data() {
        let rig = rig();
        for end in [0, 4, 328, DATA.len() - 1] {
            assert!(load(&DATA[..end], &rig, [0.; 6], true, true).is_err());
        }
        assert!(load(DATA, &rig, [f32::NAN; 6], false, false).is_err());
        let mut bytes = DATA.to_vec();
        bytes[4..8].copy_from_slice(&2f32.to_le_bytes());
        assert!(load(&bytes, &rig, [0.; 6], true, true).is_err());
    }
}
