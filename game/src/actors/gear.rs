//! Weapons. All of them are built with the grip at zero and the blade upwards.

use ink::mesh::*;
use ink::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Weapon {
    Sword,
    Staff,
    Axe,
    Spear,
    Dagger,
    Club,
}
/// A leather suspension belt in hip coordinates, for a sword.
pub fn suspension() -> gl::Mesh {
    girdle().upload()
}
/// A stitched, buckled strap along local Y. The ends are fitted to the
/// actual belt, back or sheath instead of a fixed mannequin.
pub fn hanger() -> gl::Mesh {
    let mut b = Builder::new();
    b.cube(v3(0.,0.5,0.), v3(0.032,1.,0.009), hex(0x653c27), mat::WOOD);
    for side in [-1.,1.] {
        b.next().cube(v3(side*0.013,0.5,0.), v3(0.0016,0.98,0.010), hex(0xc69d63), mat::CLOTH);
    }
    b.next().cube(v3(0.,0.33,0.), v3(0.038,0.092,0.014), hex(0xe4b464), mat::METAL);
    b.upload()
}
/// The same belt for somebody with a knife, whose sheath hangs from it by itself.
pub fn knife_belt() -> gl::Mesh {
    girdle().upload()
}
fn girdle() -> Builder {
    let mut b = Builder::new();
    b.push(Mat4::trs(Vec3::ZERO, Quat::ID, v3(0.23, 1.0, 0.145)));
    b.lathe(v3(0., 0.05, 0.), &[(1.0, 0.0), (1.025, 0.004), (1.025, 0.045), (1.0, 0.050)], 32, hex(0x60402e), mat::WOOD);
    b.pop();
    b.next().cube(v3(0., 0.076, 0.151), v3(0.064, 0.047, 0.015), hex(0xdba544), mat::METAL);
    b
}
/// What a hunter's knife rests in, seen from the knife: a flat sheath around the blade, on a flap of leather that goes up
/// behind the handle and around the belt.
pub fn knife_sheath() -> gl::Mesh {
    let mut b = Builder::new();
    let (hide, gold) = (hex(0x5d3a28), hex(0xdba544));
    b.push(Mat4::trs(Vec3::ZERO, Quat::ID, v3(0.62, 1.0, 1.0)));
    b.lathe(Vec3::ZERO, &[(0.0, 0.088), (0.038, 0.086), (0.037, 0.20), (0.030, 0.30), (0.014, 0.366), (0.0, 0.372)], 14, hide, mat::WOOD);
    for (y, r, h) in [(0.084, 0.041, 0.020), (0.335, 0.026, 0.040)] {
        b.next().lathe(v3(0., y, 0.), &[(0.0, 0.0), (r, 0.002), (r * if h > 0.03 { 0.45 } else { 0.98 }, h), (0.0, h + 0.003)], 14, gold, mat::METAL);
    }
    b.pop();
    // the flap, sewn to the back of the sheath
    b.next().cube(v3(0.026, 0.028, 0.0), v3(0.008, 0.215, 0.044), hide.lit(0.85), mat::WOOD);
    for z in [-0.017, 0.017] {
        b.next().cube(v3(0.0215, 0.028, z), v3(0.002, 0.20, 0.0025), hex(0xd8b98a), mat::CLOTH);
    }
    b.upload()
}
/// Two rings of leather that hold the haft of a hammer to the strap, seen from the hammer. The wearer is on the side of -x.
pub fn hammer_loops() -> gl::Mesh {
    let mut b = Builder::new();
    let hide = hex(0x5d3a28);
    for y in [0.12, 0.50] {
        b.next().lathe(v3(0., y, 0.), &[(0.030, -0.032), (0.043, -0.030), (0.045, 0.0), (0.043, 0.030), (0.030, 0.032)], 18, hide, mat::WOOD);
        b.next().cube(v3(-0.050, y, 0.0), v3(0.030, 0.050, 0.060), hide.lit(0.85), mat::WOOD);
        b.next().ball(v3(0.045, y, 0.0), v3(0.006, 0.011, 0.011), hex(0xdba544), mat::METAL, 8);
    }
    b.upload()
}
/// What the sword rests in when nobody needs it.
pub fn scabbard() -> gl::Mesh {
    let mut b = Builder::new();
    let (hide, gold) = (hex(0x4a2f2a), hex(0xdba544));
    b.push(Mat4::trs(Vec3::ZERO, Quat::ID, v3(1.0, 1.0, 0.46)));
    b.lathe(v3(0., 0.15, 0.), &[(0.0, 0.0), (0.040, 0.0), (0.038, 0.45), (0.034, 0.80), (0.016, 0.90), (0.0, 0.905)], 12, hide, mat::WOOD);
    for (y, h) in [(0.145, 0.055), (0.42, 0.022), (0.93, 0.085)] {
        b.next().lathe(v3(0., y, 0.), &[(0.0, 0.0), (0.044, 0.004), (0.043, h), (0.0, h + 0.004)], 12, gold, mat::METAL);
    }
    b.pop();
    b.upload()
}
impl Weapon {
    /// Where the edge begins and ends, for the streak it leaves in the air.
    pub fn edge(self) -> (f32, f32) {
        match self {
            Weapon::Sword => (0.25, 1.02),
            Weapon::Staff => (0.6, 1.1),
            Weapon::Axe => (0.45, 0.92),
            Weapon::Spear => (0.9, 1.45),
            Weapon::Dagger => (0.10, 0.42),
            Weapon::Club => (0.35, 0.85),
        }
    }
    pub fn build(self) -> gl::Mesh { self.model().upload() }
    pub fn model(self) -> Builder {
        let mut b = Builder::new();
        let (steel, gold, dark, wood) = (hex(0xd3dbe2), hex(0xdba544), hex(0x3a2c36), hex(0x7a5038));
        let blade = |b: &mut Builder, y0: f32, y1: f32, w: f32, t: f32, c: Rgb| {
            // two bevels that meet in a ridge
            let tip = y1 - w * 1.6;
            for s in [1.0f32, -1.0] {
                for q in [1.0f32, -1.0] {
                    let k = s * q;
                    let (a, e, f, g) = (v3(0., y0, t * s), v3(w * q, y0, 0.), v3(w * 0.80 * q, tip, 0.), v3(0., tip, t * 0.8 * s));
                    let end = v3(0., y1, 0.);
                    let c = if q > 0.0 { c } else { c.lit(0.86) };
                    if k > 0.0 {
                        b.quad([a, e, f, g], c, mat::METAL);
                        b.tri([g, f, end], c, mat::METAL);
                    } else {
                        b.quad([e, a, g, f], c, mat::METAL);
                        b.tri([f, g, end], c, mat::METAL);
                    }
                }
            }
        };
        match self {
            Weapon::Sword => {
                b.lathe(v3(0., -0.14, 0.), &[(0.0, 0.0), (0.017, 0.0), (0.019, 0.10), (0.016, 0.24), (0.0, 0.24)], 8, dark, mat::WOOD);
                for i in 0..5 {
                    b.lathe(v3(0., -0.12 + i as f32 * 0.044, 0.), &[(0.017, 0.0), (0.0205, 0.006), (0.017, 0.012)], 8, dark.lit(1.4), mat::WOOD);
                }
                b.next().ball(v3(0., -0.165, 0.), v3(0.028, 0.030, 0.028), gold, mat::METAL, 7);
                b.next().bar(v3(-0.115, 0.125, 0.), v3(0.115, 0.125, 0.), 0.014, 0.014, 7, gold, mat::METAL);
                for s in [-1.0, 1.0] {
                    b.next().tube(&[(v3(s*0.036,0.12,0.),0.017,gold),
                        (v3(s*0.106,0.13,0.),0.015,gold),
                        (v3(s*0.148,0.166,0.),0.009,gold),
                        (v3(s*0.158,0.205,0.),0.001,gold)],8,mat::METAL);
                    b.next().ball(v3(0.,0.128,s*0.019),v3(0.017,0.025,0.009),hex(0x288888),mat::METAL,6);
                }
                b.next().ball(v3(0., 0.125, 0.), v3(0.026, 0.028, 0.020), hex(0x3f7fd0), mat::METAL, 6);
                b.next();
                blade(&mut b, 0.13, 1.02, 0.030, 0.0085, steel);
            }
            Weapon::Dagger => {
                b.lathe(v3(0., -0.08, 0.), &[(0.0, 0.0), (0.015, 0.0), (0.015, 0.16), (0.0, 0.16)], 7, wood, mat::WOOD);
                b.next().bar(v3(-0.05, 0.085, 0.), v3(0.05, 0.085, 0.), 0.011, 0.011, 6, dark, mat::METAL);
                b.next();
                blade(&mut b, 0.09, 0.42, 0.024, 0.007, steel.lit(0.8));
            }
            Weapon::Staff => {
                b.lathe(v3(0., -0.85, 0.), &[(0.0, 0.0), (0.016, 0.0), (0.019, 0.5), (0.018, 1.2), (0.021, 1.80), (0.0, 1.80)], 8, wood, mat::WOOD);
                for i in 0..4 {
                    // four curved prongs around the crystal
                    let a = i as f32 / 4.0 * TAU;
                    let p = |r: f32, y: f32| v3(a.sin() * r, y, a.cos() * r);
                    let path = [p(0.015, 0.92), p(0.062, 1.00), p(0.066, 1.09), p(0.030, 1.19)];
                    b.next();
                    for w in path.windows(2) {
                        b.bar(w[0], w[1], 0.010, 0.008, 5, gold, mat::METAL);
                    }
                }
                b.next().lathe(v3(0., 0.985, 0.), &[(0.0, 0.0), (0.040, 0.055), (0.036, 0.085), (0.0, 0.165)], 6, hex(0x7fd6ff), mat::GLOW);
                b.next().lathe(v3(0., 0.90, 0.), &[(0.020, 0.0), (0.028, 0.015), (0.020, 0.03)], 8, gold, mat::METAL);
            }
            Weapon::Axe => {
                b.lathe(v3(0., -0.30, 0.), &[(0.0, 0.0), (0.020, 0.0), (0.022, 0.5), (0.020, 1.16), (0.0, 1.18)], 8, wood, mat::WOOD);
                b.next().lathe(v3(0., 0.66, 0.), &[(0.030, 0.0), (0.034, 0.08), (0.030, 0.16)], 8, dark, mat::METAL);
                for s in [1.0f32, -1.0] {
                    b.next();
                    let (a, e) = (v3(s * 0.02, 0.68, 0.), v3(s * 0.02, 0.80, 0.));
                    let (f, g, h) = (v3(s * 0.22, 0.56, 0.), v3(s * 0.26, 0.74, 0.), v3(s * 0.21, 0.92, 0.));
                    for z in [0.014f32, -0.014] {
                        let q = |p: Vec3| p + v3(0., 0., z);
                        let c = steel.lit(if z > 0.0 { 0.78 } else { 0.70 });
                        if s * z > 0.0 {
                            b.quad([q(a), f, g, q(e)], c, mat::METAL);
                            b.tri([q(e), g, h], c, mat::METAL);
                        } else {
                            b.quad([f, q(a), q(e), g], c, mat::METAL);
                            b.tri([g, q(e), h], c, mat::METAL);
                        }
                    }
                }
            }
            Weapon::Spear => {
                b.lathe(v3(0., -0.9, 0.), &[(0.0, 0.0), (0.016, 0.0), (0.018, 1.0), (0.016, 2.05), (0.0, 2.05)], 8, wood, mat::WOOD);
                b.next().lathe(v3(0., 1.10, 0.), &[(0.018, 0.0), (0.028, 0.03), (0.018, 0.07)], 8, gold, mat::METAL);
                b.next();
                blade(&mut b, 1.16, 1.48, 0.040, 0.012, steel);
            }
            Weapon::Club => {
                b.lathe(v3(0., -0.18, 0.), &[(0.0, 0.0), (0.022, 0.0), (0.024, 0.3), (0.060, 0.75), (0.066, 0.95), (0.045, 1.04), (0.0, 1.06)], 9, wood.lit(0.85), mat::WOOD);
                for i in 0..9 {
                    let a = i as f32 * 2.4;
                    let y = 0.55 + (i % 3) as f32 * 0.12;
                    let d = v3(a.sin(), 0.1, a.cos());
                    b.next().bar(v3(0., y, 0.) + d * 0.05, v3(0., y, 0.) + d * 0.115, 0.014, 0.001, 5, steel.lit(0.7), mat::METAL);
                }
            }
        }
        b
    }
}
