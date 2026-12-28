//! Vectors, quaternions, matrices, noise and random numbers.

use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

pub use std::f32::consts::{PI, TAU};

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Smooth step from 0 at `a` to 1 at `b`. Works backwards too.
pub fn ease(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Moves towards a target at a rate that does not depend on the frame time.
pub fn damp(a: f32, b: f32, rate: f32, dt: f32) -> f32 {
    lerp(b, a, (-rate * dt).exp())
}
/// Shortest way around the circle from one angle to another.
pub fn turn(from: f32, to: f32) -> f32 {
    let d = to - from;
    d.sin().atan2(d.cos())
}
pub fn bump(v: f32, c: f32, s: f32) -> f32 {
    (-((v - c) / s).powi(2)).exp()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub const fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}
impl Vec3 {
    pub const ZERO: Vec3 = v3(0.0, 0.0, 0.0);
    pub const ONE: Vec3 = v3(1.0, 1.0, 1.0);
    pub const Y: Vec3 = v3(0.0, 1.0, 0.0);
    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Vec3) -> Vec3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    /// Length seen from above.
    pub fn flat(self) -> f32 {
        self.x.hypot(self.z)
    }
    pub fn norm(self) -> Vec3 {
        let l = self.len();
        if l > 1e-9 {
            self * (1.0 / l)
        } else {
            Vec3::Y
        }
    }
    pub fn lerp(self, o: Vec3, t: f32) -> Vec3 {
        self + (o - self) * t
    }
    pub fn scale(self, o: Vec3) -> Vec3 {
        v3(self.x * o.x, self.y * o.y, self.z * o.z)
    }
    pub fn min(self, o: Vec3) -> Vec3 {
        v3(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }
    pub fn max(self, o: Vec3) -> Vec3 {
        v3(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }
    /// Unit vector on the ground for a heading, 0 = +z.
    pub fn heading(yaw: f32) -> Vec3 {
        v3(yaw.sin(), 0.0, yaw.cos())
    }
    pub fn yaw(self) -> f32 {
        self.x.atan2(self.z)
    }
}
impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, k: f32) -> Vec3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}
impl Div<f32> for Vec3 {
    type Output = Vec3;
    fn div(self, k: f32) -> Vec3 {
        self * (1.0 / k)
    }
}
impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        self * -1.0
    }
}
impl AddAssign for Vec3 {
    fn add_assign(&mut self, o: Vec3) {
        *self = *self + o
    }
}
impl SubAssign for Vec3 {
    fn sub_assign(&mut self, o: Vec3) {
        *self = *self - o
    }
}
impl MulAssign<f32> for Vec3 {
    fn mul_assign(&mut self, k: f32) {
        *self = *self * k
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
impl Default for Quat {
    fn default() -> Self {
        Quat::ID
    }
}
impl Quat {
    pub const ID: Quat = Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
    pub fn axis(a: Vec3, angle: f32) -> Quat {
        let (s, c) = (angle * 0.5).sin_cos();
        Quat { x: a.x * s, y: a.y * s, z: a.z * s, w: c }
    }
    /// Euler angles applied as X, then Y, then Z in the parent's frame order used by the poses.
    pub fn euler(e: Vec3) -> Quat {
        Quat::axis(v3(1.0, 0.0, 0.0), e.x) * Quat::axis(Vec3::Y, e.y) * Quat::axis(v3(0.0, 0.0, 1.0), e.z)
    }
    /// The shortest rotation that takes one unit vector to another.
    pub fn between(a: Vec3, b: Vec3) -> Quat {
        let d = a.dot(b);
        if d < -0.9999 {
            let side = if a.x.abs() < 0.9 { v3(1.0, 0.0, 0.0) } else { Vec3::Y };
            return Quat::axis(a.cross(side).norm(), PI);
        }
        let c = a.cross(b);
        Quat { x: c.x, y: c.y, z: c.z, w: 1.0 + d }.norm()
    }
    pub fn norm(self) -> Quat {
        let k = 1.0 / (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt().max(1e-9);
        Quat { x: self.x * k, y: self.y * k, z: self.z * k, w: self.w * k }
    }
    pub fn inv(self) -> Quat {
        Quat { x: -self.x, y: -self.y, z: -self.z, w: self.w }
    }
    pub fn slerp(self, o: Quat, t: f32) -> Quat {
        let s = if self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w < 0.0 { -1.0 } else { 1.0 };
        let f = |a: f32, b: f32| lerp(a, b * s, t);
        Quat { x: f(self.x, o.x), y: f(self.y, o.y), z: f(self.z, o.z), w: f(self.w, o.w) }.norm()
    }
    pub fn rot(self, v: Vec3) -> Vec3 {
        let q = v3(self.x, self.y, self.z);
        let t = q.cross(v) * 2.0;
        v + t * self.w + q.cross(t)
    }
}
impl Mul for Quat {
    type Output = Quat;
    fn mul(self, b: Quat) -> Quat {
        let a = self;
        Quat {
            x: a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
            y: a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
            z: a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
            w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
        }
    }
}

/// Column-major, the way shaders want it.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Mat4(pub [f32; 16]);
impl Default for Mat4 {
    fn default() -> Self {
        Mat4::ID
    }
}
impl Mat4 {
    pub const ID: Mat4 = Mat4([1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]);
    pub fn trs(t: Vec3, r: Quat, s: Vec3) -> Mat4 {
        let (a, b, c) = (r.rot(v3(s.x, 0., 0.)), r.rot(v3(0., s.y, 0.)), r.rot(v3(0., 0., s.z)));
        Mat4([a.x, a.y, a.z, 0., b.x, b.y, b.z, 0., c.x, c.y, c.z, 0., t.x, t.y, t.z, 1.])
    }
    pub fn at(t: Vec3) -> Mat4 {
        Mat4::trs(t, Quat::ID, Vec3::ONE)
    }
    pub fn perspective(fovy: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
        let f = 1.0 / (fovy * 0.5).tan();
        let d = 1.0 / (near - far);
        Mat4([f / aspect, 0., 0., 0., 0., f, 0., 0., 0., 0., (far + near) * d, -1., 0., 0., 2. * far * near * d, 0.])
    }
    pub fn ortho(r: f32, t: f32, near: f32, far: f32) -> Mat4 {
        let d = 1.0 / (near - far);
        Mat4([1. / r, 0., 0., 0., 0., 1. / t, 0., 0., 0., 0., 2. * d, 0., 0., 0., (far + near) * d, 1.])
    }
    pub fn look(eye: Vec3, to: Vec3) -> Mat4 {
        let f = (to - eye).norm();
        let up = if f.y.abs() > 0.999 { v3(0., 0., 1.) } else { Vec3::Y };
        let r = f.cross(up).norm();
        let u = r.cross(f);
        Mat4([r.x, u.x, -f.x, 0., r.y, u.y, -f.y, 0., r.z, u.z, -f.z, 0., -r.dot(eye), -u.dot(eye), f.dot(eye), 1.])
    }
    pub fn point(&self, p: Vec3) -> Vec3 {
        let m = &self.0;
        v3(
            m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12],
            m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13],
            m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14],
        )
    }
    pub fn dir(&self, p: Vec3) -> Vec3 {
        let m = &self.0;
        v3(
            m[0] * p.x + m[4] * p.y + m[8] * p.z,
            m[1] * p.x + m[5] * p.y + m[9] * p.z,
            m[2] * p.x + m[6] * p.y + m[10] * p.z,
        )
    }
    pub fn pos(&self) -> Vec3 {
        v3(self.0[12], self.0[13], self.0[14])
    }
    /// Screen position in -1..1 and the distance in front of the camera.
    pub fn project(&self, p: Vec3) -> (f32, f32, f32) {
        let m = &self.0;
        let w = m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15];
        let q = self.point(p);
        (q.x / w, q.y / w, w)
    }
    /// Inverse of a matrix made of rotation, uniform scale and translation.
    pub fn inv_rigid(&self) -> Mat4 {
        let m = &self.0;
        let k = 1.0 / (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).max(1e-12);
        let r = Mat4([m[0] * k, m[4] * k, m[8] * k, 0., m[1] * k, m[5] * k, m[9] * k, 0., m[2] * k, m[6] * k, m[10] * k, 0., 0., 0., 0., 1.]);
        let t = r.dir(self.pos());
        let mut o = r;
        o.0[12] = -t.x;
        o.0[13] = -t.y;
        o.0[14] = -t.z;
        o
    }
    /// General inverse, needed for the camera.
    pub fn inverse(&self) -> Mat4 {
        let mut a = [[0f64; 8]; 4];
        for (r, row) in a.iter_mut().enumerate() {
            for (c, v) in row.iter_mut().enumerate() {
                *v = if c < 4 { self.0[c * 4 + r] as f64 } else { (c - 4 == r) as u8 as f64 };
            }
        }
        for i in 0..4 {
            let p = (i..4).max_by(|&x, &y| a[x][i].abs().total_cmp(&a[y][i].abs())).unwrap();
            a.swap(i, p);
            let d = a[i][i];
            a[i].iter_mut().for_each(|v| *v /= d);
            let pivot = a[i];
            for (r, row) in a.iter_mut().enumerate() {
                if r != i {
                    let k = row[i];
                    row.iter_mut().zip(pivot).for_each(|(v, q)| *v -= q * k);
                }
            }
        }
        let mut o = [0f32; 16];
        for r in 0..4 {
            for c in 0..4 {
                o[c * 4 + r] = a[r][c + 4] as f32;
            }
        }
        Mat4(o)
    }
}
impl Mul for Mat4 {
    type Output = Mat4;
    fn mul(self, b: Mat4) -> Mat4 {
        let mut o = [0f32; 16];
        for c in 0..4 {
            for r in 0..4 {
                o[c * 4 + r] = (0..4).map(|k| self.0[k * 4 + r] * b.0[c * 4 + k]).sum();
            }
        }
        Mat4(o)
    }
}

/// Everything around a point moved to another place as it is, and turned some quarters of the way round. A quarter turn is
/// exact: nothing is blurred by it, however often it is done.
#[derive(Clone, Copy, Debug)]
pub struct Carry {
    pub from: Vec3,
    pub to: Vec3,
    pub turn: u8,
}
impl Carry {
    pub fn dir(&self, v: Vec3) -> Vec3 {
        match self.turn & 3 {
            0 => v,
            1 => v3(v.z, v.y, -v.x),
            2 => v3(-v.x, v.y, -v.z),
            _ => v3(-v.z, v.y, v.x),
        }
    }
    pub fn point(&self, p: Vec3) -> Vec3 {
        self.to + self.dir(p - self.from)
    }
    pub fn yaw(&self) -> f32 {
        turn(0.0, (self.turn & 3) as f32 * PI * 0.5)
    }
    /// The same for something that is already turned and placed.
    pub fn mat(&self, m: &Mat4) -> Mat4 {
        let mut o = *m;
        for c in 0..3 {
            let v = self.dir(v3(m.0[c * 4], m.0[c * 4 + 1], m.0[c * 4 + 2]));
            (o.0[c * 4], o.0[c * 4 + 1], o.0[c * 4 + 2]) = (v.x, v.y, v.z);
        }
        let p = self.point(m.pos());
        (o.0[12], o.0[13], o.0[14]) = (p.x, p.y, p.z);
        o
    }
}
#[test]
fn a_carry_turns_as_a_heading_does() {
    for turn in 0..4 {
        let c = Carry { from: v3(3., 1., -2.), to: v3(2900., 4., 50.), turn };
        for a in [0.1f32, 1.3, 2.9, 4.4] {
            assert!((c.dir(Vec3::heading(a)) - Vec3::heading(a + c.yaw())).len() < 1e-6);
            let m = Mat4::trs(v3(4., 2., 7.), Quat::axis(v3(0.3, 1., 0.1).norm(), a), Vec3::ONE * 1.2);
            let p = v3(0.4, -0.2, 0.9);
            assert!((c.mat(&m).point(p) - c.point(m.point(p))).len() < 1e-3);
        }
    }
}


/// The same value noise as the first version of the game, so that the continent keeps its shape.
pub fn noise(x: f64, y: f64) -> f64 {
    let hash = |x: f64, y: f64| {
        let s = (x * 127.1 + y * 311.7).sin() * 43758.5453;
        s - s.floor()
    };
    let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (smooth(x - i), smooth(y - j));
    let mix = |a: f64, b: f64, t: f64| a + (b - a) * t;
    mix(mix(hash(i, j), hash(i + 1.0, j), u), mix(hash(i, j + 1.0), hash(i + 1.0, j + 1.0), u), v)
}

/// Small, fast random numbers. The same seed always gives the same world.
#[derive(Clone)]
pub struct Rng(pub u32);
impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed.wrapping_mul(2654435761).max(1))
    }
    pub fn u32(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    pub fn f(&mut self) -> f32 {
        (self.u32() >> 8) as f32 / 16777216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.f() * n as f32) as usize % n.max(1)
    }
    pub fn pick<'a, T>(&mut self, l: &'a [T]) -> &'a T {
        &l[self.below(l.len())]
    }
}

/// Colours are stored as sRGB bytes and mixed in the shader.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rgb(pub u8, pub u8, pub u8);
pub const fn hex(h: u32) -> Rgb {
    Rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
}
impl Rgb {
    pub fn mix(self, o: Rgb, t: f32) -> Rgb {
        let f = |a: u8, b: u8| lerp(a as f32, b as f32, t).round().clamp(0., 255.) as u8;
        Rgb(f(self.0, o.0), f(self.1, o.1), f(self.2, o.2))
    }
    pub fn lit(self, k: f32) -> Rgb {
        let f = |a: u8| (a as f32 * k).round().clamp(0., 255.) as u8;
        Rgb(f(self.0), f(self.1), f(self.2))
    }
    pub fn vec(self) -> Vec3 {
        v3(self.0 as f32, self.1 as f32, self.2 as f32) / 255.0
    }
    pub fn a(self, a: f32) -> [f32; 4] {
        let v = self.vec();
        [v.x, v.y, v.z, a]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matrices_invert() {
        let m = Mat4::perspective(1.0, 1.6, 0.1, 900.0) * Mat4::look(v3(3., 4., 5.), v3(0., 1., 0.));
        let i = m * m.inverse();
        for (a, b) in i.0.iter().zip(Mat4::ID.0) {
            assert!((a - b).abs() < 1e-2, "{a} {b}");
        }
        let r = Mat4::trs(v3(1., 2., 3.), Quat::axis(Vec3::Y, 0.7), Vec3::ONE * 2.0);
        assert!((r.inv_rigid().point(r.point(v3(4., 5., 6.))) - v3(4., 5., 6.)).len() < 1e-4);
    }
    #[test]
    fn quaternions_turn() {
        let q = Quat::between(v3(0., -1., 0.), v3(1., 0., 0.));
        assert!((q.rot(v3(0., -1., 0.)) - v3(1., 0., 0.)).len() < 1e-5);
    }
}
