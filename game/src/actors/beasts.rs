//! Those who are not people: slimes, wolves and the stone wardens.

use super::body::pack_weights;
use super::figure::*;
use super::rig::*;
use ink::mesh::*;
use ink::sculpt::*;
use ink::*;

/// A slime with a crown a little too small for it.
pub fn slime(c: Rgb) -> gl::Mesh {
    let mut b = Builder::new();
    let f = |p: Vec3| {
        let o = egg(p, v3(0., 0.36, 0.), v3(0.62, 0.56, 0.58));
        let o = melt(o, egg(p, v3(0., 0.08, 0.), v3(0.74, 0.16, 0.70)), 0.16);
        cut(o, -p.y, 0.04)
    };
    let s = carve(f, v3(-0.85, -0.05, -0.85), v3(0.85, 1.05, 0.85), 0.055);
    let v: Vec<Vert> = s
        .pos
        .iter()
        .zip(&s.normal)
        .map(|(p, n)| vert(*p, *n, c.mix(hex(0xffffff), 0.32 * ease(0.55, 0.0, p.y) + 0.10 * ease(0.4, 0.9, p.y)), mat::METAL, 1))
        .collect();
    b.append(&v, &s.idx);
    for s in [-1.0, 1.0] {
        b.next().ball(v3(s * 0.20, 0.46, 0.545), v3(0.070, 0.105, 0.045), hex(0x241a30), mat::PLAIN, 8);
        b.next().ball(v3(s * 0.20 - 0.022, 0.505, 0.585), v3(0.024, 0.030, 0.014), hex(0xffffff), mat::GLOW, 5);
        b.next().ball(v3(s * 0.335, 0.375, 0.475), v3(0.055, 0.030, 0.03), hex(0xf08a96), mat::PLAIN, 5);
    }
    b.next().block(v3(0., 0.365, 0.585), v3(0.10, 0.022, 0.03), Vec3::ZERO, hex(0x241a30), mat::PLAIN);
    // the crown
    let g = hex(0xe8b54a);
    b.next().lathe(v3(0., 0.88, 0.), &[(0.205, 0.0), (0.235, 0.02), (0.235, 0.10), (0.200, 0.115), (0.190, 0.02)], 16, g, mat::METAL);
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU;
        let p = v3(a.sin() * 0.216, 0.98, a.cos() * 0.216);
        b.next().bar(p, p + v3(a.sin() * 0.03, 0.14, a.cos() * 0.03), 0.050, 0.004, 5, g, mat::METAL);
        b.next().ball(p + v3(a.sin() * 0.032, 0.148, a.cos() * 0.032), Vec3::ONE * 0.024, hex(0xd8454f), mat::METAL, 5);
    }
    b.upload()
}

pub const W_BODY: usize = 0;
pub const W_CHEST: usize = 1;
pub const W_NECK: usize = 2;
pub const W_HEAD: usize = 3;
pub const W_TAIL: usize = 4;
pub const W_TAIL2: usize = 5;
/// Four legs of two bones each: front left, front right, hind left, hind right.
pub const W_LEGS: usize = 6;
pub const W_BONES: usize = 14;

pub struct Beast {
    pub mesh: gl::Mesh,
    /// Joints in the resting shape, and the bone each hangs from.
    pub joint: [Vec3; W_BONES],
    pub parent: [usize; W_BONES],
}
pub fn wolf() -> Beast {
    let joint: [Vec3; W_BONES] = [
        v3(0., 0.66, -0.30),
        v3(0., 0.68, 0.12),
        v3(0., 0.76, 0.42),
        v3(0., 0.95, 0.60),
        v3(0., 0.72, -0.50),
        v3(0., 0.62, -0.80),
        v3(0.115, 0.58, 0.32),
        v3(0.120, 0.33, 0.27),
        v3(-0.115, 0.58, 0.32),
        v3(-0.120, 0.33, 0.27),
        v3(0.115, 0.60, -0.36),
        v3(0.130, 0.30, -0.42),
        v3(-0.115, 0.60, -0.36),
        v3(-0.130, 0.30, -0.42),
    ];
    let parent = [usize::MAX, W_BODY, W_CHEST, W_NECK, W_BODY, W_TAIL, W_CHEST, 6, W_CHEST, 8, W_BODY, 10, W_BODY, 12];
    let tuft = |p: Vec3| 0.010 * ((p.x * 34.0 + p.y * 9.0).sin() * (p.z * 26.0 - p.y * 20.0).sin());
    let f = |p: Vec3| {
        let q = v3(p.x.abs(), p.y, p.z);
        let mut o = egg(q, v3(0., 0.665, 0.20), v3(0.165, 0.215, 0.30));
        o = melt(o, rod(v3(0., 0.68, 0.10), v3(0., 0.67, -0.38), 0.150, 0.135).dist(q), 0.10);
        o = melt(o, egg(q, v3(0.06, 0.63, -0.38), v3(0.105, 0.160, 0.165)), 0.06);
        // the thick fur of the neck
        o = melt(o, rod(v3(0., 0.74, 0.36), v3(0., 0.93, 0.56), 0.165, 0.110).dist(q), 0.08);
        o = melt(o, rod(v3(0., 0.66, 0.40), v3(0., 0.80, 0.52), 0.10, 0.085).dist(q), 0.06);
        o += tuft(q) * ease(0.35, 0.55, q.y) * ease(0.72, 0.60, q.z);
        o = melt(o, egg(q, v3(0., 0.985, 0.655), v3(0.098, 0.092, 0.115)), 0.04);
        o = melt(o, rod(v3(0., 0.955, 0.73), v3(0., 0.925, 0.905), 0.055, 0.036).flat(v3(1.0, 0.92, 1.0)).dist(q), 0.035);
        o = melt(o, egg(q, v3(0.055, 0.955, 0.665), v3(0.052, 0.06, 0.06)), 0.04);
        // ears
        let ear = rod(v3(0.058, 1.045, 0.620), v3(0.082, 1.165, 0.605), 0.036, 0.004).flat(v3(1.0, 1.0, 0.55)).dist(q);
        o = melt(o, ear, 0.012);
        // tail
        let tail = melt(rod(v3(0., 0.72, -0.48), v3(0., 0.64, -0.76), 0.050, 0.078).dist(q), rod(v3(0., 0.64, -0.76), v3(0., 0.54, -1.02), 0.078, 0.012).dist(q), 0.03) + tuft(p) * 0.8;
        o = melt(o, tail, 0.04);
        // legs
        let fl = melt(rod(v3(0.105, 0.62, 0.30), v3(0.120, 0.34, 0.27), 0.082, 0.045).dist(q), rod(v3(0.120, 0.34, 0.27), v3(0.120, 0.065, 0.29), 0.042, 0.032).dist(q), 0.02);
        let fl = melt(fl, egg(q, v3(0.120, 0.035, 0.325), v3(0.046, 0.036, 0.066)), 0.02);
        let hl = melt(rod(v3(0.105, 0.62, -0.36), v3(0.130, 0.42, -0.28), 0.115, 0.060).dist(q), rod(v3(0.130, 0.42, -0.28), v3(0.130, 0.26, -0.44), 0.055, 0.036).dist(q), 0.03);
        let hl = melt(hl, rod(v3(0.130, 0.26, -0.44), v3(0.130, 0.065, -0.39), 0.034, 0.030).dist(q), 0.02);
        let hl = melt(hl, egg(q, v3(0.130, 0.035, -0.355), v3(0.044, 0.035, 0.064)), 0.02);
        o = melt(o, melt(fl, hl, 0.01), 0.045);
        cut(o, -q.y, 0.01)
    };
    let s = carve(f, v3(-0.32, -0.04, -1.12), v3(0.32, 1.24, 1.02), 0.022);
    let (dark, light) = (hex(0x6a7488), hex(0xdfe6ee));
    let mut m = Model::default();
    let ends: [(usize, Vec3, Vec3); W_BONES] = [
        (W_BODY, joint[0] + v3(0., 0., -0.12), joint[1]),
        (W_CHEST, joint[1], joint[2]),
        (W_NECK, joint[2], joint[3]),
        (W_HEAD, joint[3], v3(0., 0.93, 0.90)),
        (W_TAIL, joint[4], joint[5]),
        (W_TAIL2, joint[5], v3(0., 0.54, -1.02)),
        (6, joint[6], joint[7]),
        (7, joint[7], v3(0.12, 0.03, 0.31)),
        (8, joint[8], joint[9]),
        (9, joint[9], v3(-0.12, 0.03, 0.31)),
        (10, joint[10], joint[11]),
        (11, joint[11], v3(0.13, 0.03, -0.37)),
        (12, joint[12], joint[13]),
        (13, joint[13], v3(-0.13, 0.03, -0.37)),
    ];
    let weigh = |p: Vec3| {
        let mut w = [0f32; BONES];
        for (b, a, z) in ends {
            let r = if b < 3 { 0.10 } else { 0.0 };
            w[b] = 1.0 / ((rod(a, z, r, r).dist(p).max(0.0) + 0.012).powi(5));
        }
        pack_weights(&w)
    };
    m.add(&s, 1, |p, n| {
        let under = ease(0.25, -0.5, n.y) * ease(0.30, 0.45, p.y) + ease(0.965, 0.90, p.y) * ease(0.62, 0.72, p.z) + ease(0.22, 0.10, p.y) * 0.8;
        let c = dark.lit(0.90 + 0.18 * ease(0.4, 1.0, p.y)).mix(light, under.min(1.0));
        let c = if p.z > 0.895 && p.y > 0.915 { hex(0x2a2430) } else { c };
        let (bones, weights) = weigh(p);
        SkinVert { v: vert(p, n, c, mat::HAIR, 1), bones, weights, uv: NO_FACE }
    });
    let mut b = Builder::new();
    for s in [-1.0, 1.0] {
        b.next().ball(v3(s * 0.057, 0.990, 0.742), v3(0.017, 0.013, 0.012), hex(0xffd75a), mat::GLOW, 6);
        b.next().ball(v3(s * 0.060, 0.990, 0.752), v3(0.006, 0.010, 0.005), hex(0x1a1420), mat::PLAIN, 4);
    }
    let (bones, weights) = ([W_HEAD as u8, 0, 0, 0], [255, 0, 0, 0]);
    let base = m.verts.len() as u32;
    m.verts.extend(b.verts.iter().map(|v| SkinVert { v: *v, bones, weights, uv: NO_FACE }));
    m.idx.extend(b.idx.iter().map(|i| i + base));
    Beast { mesh: m.upload(), joint, parent }
}
impl Beast {
    /// Places the bones: a turn for each joint, and a shift of the whole.
    pub fn solve(&self, turn: &[Vec3; W_BONES], root: Mat4) -> Vec<Mat4> {
        let mut world = [Mat4::ID; W_BONES];
        let mut o = Vec::with_capacity(BONES);
        for i in 0..W_BONES {
            let (p, base) = if i == 0 { (root, Vec3::ZERO) } else { (world[self.parent[i]], self.joint[self.parent[i]]) };
            world[i] = p * Mat4::trs(self.joint[i] - base, Quat::euler(turn[i]), Vec3::ONE);
            o.push(world[i] * Mat4::at(-self.joint[i]));
        }
        o.resize(BONES, Mat4::ID);
        o
    }
}

/// A warden of cut stone with runes that glow. It moves with the bones people have.
pub fn golem(rig: &Rig) -> gl::Mesh {
    let at = rig.at;
    let mut m = Model::default();
    let (stone, dark, rune) = (hex(0x9a94a2), hex(0x77707f), hex(0x6fe0ff));
    let mut r = Rng::new(9);
    // (bone, middle in the bone, half size)
    let sh = at.shoulder.y - at.chest;
    let blocks: Vec<(usize, Vec3, Vec3, Rgb)> = vec![
        (HIPS, v3(0., 0.02, 0.), v3(0.20, 0.12, 0.16), dark),
        (CHEST, v3(0., -0.10, 0.), v3(0.17, 0.10, 0.14), dark),
        (CHEST, v3(0., sh * 0.62, 0.), v3(0.33, 0.21, 0.23), stone),
        (HEAD, v3(0., 0.06, 0.03), v3(0.13, 0.12, 0.13), stone),
        (ARM_L, v3(0.08, -0.02, 0.), v3(0.15, 0.14, 0.15), stone),
        (ARM_R, v3(-0.08, -0.02, 0.), v3(0.15, 0.14, 0.15), stone),
        (ARM_L, v3(0.04, -0.20, 0.), v3(0.09, 0.09, 0.09), dark),
        (ARM_R, v3(-0.04, -0.20, 0.), v3(0.09, 0.09, 0.09), dark),
        (FORE_L, v3(0.04, -0.13, 0.), v3(0.13, 0.16, 0.13), stone),
        (FORE_R, v3(-0.04, -0.13, 0.), v3(0.13, 0.16, 0.13), stone),
        (HAND_L, v3(0.03, -0.09, 0.), v3(0.12, 0.10, 0.12), stone),
        (HAND_R, v3(-0.03, -0.09, 0.), v3(0.12, 0.10, 0.12), stone),
        (LEG_L, v3(0.03, -0.20, 0.), v3(0.11, 0.20, 0.12), dark),
        (LEG_R, v3(-0.03, -0.20, 0.), v3(0.11, 0.20, 0.12), dark),
        (SHIN_L, v3(0.03, -0.20, 0.), v3(0.14, 0.20, 0.15), stone),
        (SHIN_R, v3(-0.03, -0.20, 0.), v3(0.14, 0.20, 0.15), stone),
        (FOOT_L, v3(0.03, -0.03, 0.05), v3(0.15, 0.06, 0.21), stone),
        (FOOT_R, v3(-0.03, -0.03, 0.05), v3(0.15, 0.06, 0.21), stone),
    ];
    let mut part = 3u8;
    for (bone, c, h, col) in blocks {
        part = (part + 29) & 127;
        let seed = r.range(0.0, 9.0);
        let f = |p: Vec3| slab(p, c, h, h.x.min(h.y).min(h.z) * 0.35) + 0.010 * ((p.x * 19.0 + seed).sin() + (p.y * 17.0 + seed * 2.0).sin() * (p.z * 21.0).cos());
        let s = carve(f, c - h * 1.25, c + h * 1.25, 0.030);
        let col = col.lit(r.range(0.93, 1.07));
        // sculpted in the bone's own frame; the matrices bring it there
        let back = rig.inv[bone].inv_rigid();
        m.add(&s, 1, |p, n| SkinVert { v: vert(back.point(p), back.dir(n).norm(), col, mat::STONE, part), bones: [bone as u8, 0, 0, 0], weights: [255, 0, 0, 0], uv: NO_FACE });
    }
    let mut glow = |bone: usize, f: &dyn Fn(&mut Builder)| {
        let mut b = Builder::new();
        f(&mut b);
        let back = rig.inv[bone].inv_rigid();
        let base = m.verts.len() as u32;
        m.verts.extend(b.verts.iter().map(|v| {
            let n = back.dir(v3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32)).norm();
            SkinVert { v: vert(back.point(v.pos), n, rune, mat::GLOW, 99), bones: [bone as u8, 0, 0, 0], weights: [255, 0, 0, 0], uv: NO_FACE }
        }));
        m.idx.extend(b.idx.iter().map(|i| i + base));
    };
    glow(HEAD, &|b| {
        for s in [-1.0, 1.0] {
            b.cube(v3(s * 0.052, 0.075, 0.158), v3(0.050, 0.020, 0.02), rune, mat::GLOW);
        }
    });
    glow(CHEST, &|b| {
        let y = sh * 0.62;
        b.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.0, 0.0)], 3, rune, mat::GLOW);
        for (x, dy, w, h) in [(0.0, 0.0, 0.026, 0.20), (0.055, 0.045, 0.11, 0.022), (-0.055, -0.035, 0.11, 0.022), (0.10, 0.0, 0.022, 0.09), (-0.10, 0.02, 0.022, 0.11)] {
            b.cube(v3(x, y + dy, 0.232), v3(w, h, 0.02), rune, mat::GLOW);
        }
    });
    for (bone, s) in [(FORE_L, 1.0f32), (FORE_R, -1.0)] {
        glow(bone, &move |b| {
            b.cube(v3(s * 0.172, -0.13, 0.), v3(0.02, 0.18, 0.024), rune, mat::GLOW);
            b.cube(v3(s * 0.172, -0.10, 0.03), v3(0.02, 0.022, 0.08), rune, mat::GLOW);
        });
    }
    m.upload()
}
