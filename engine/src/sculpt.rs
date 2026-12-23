//! Sculpts models as distance fields and turns them into triangles.
//!
//! A body, its hands and its clothes are the same formula. A garment is the body a little
//! farther out, cut where the cloth ends, so there are no seams and nothing pokes through.

use crate::math::*;

/// Union with a rounded inner corner of size `k`.
pub fn melt(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}
/// The other way around: the part both have, with a rounded edge.
pub fn cut(a: f32, b: f32, k: f32) -> f32 {
    -melt(-a, -b, k)
}
/// A rod with a different radius at each end.
#[derive(Clone, Copy, Debug)]
pub struct Rod {
    a: Vec3,
    d: Vec3,
    inv: f32,
    r0: f32,
    r1: f32,
    /// Flattens the rod sideways or front to back.
    pub squash: Vec3,
}
pub fn rod(a: Vec3, b: Vec3, r0: f32, r1: f32) -> Rod {
    let d = b - a;
    Rod { a, d, inv: 1.0 / d.dot(d).max(1e-9), r0, r1, squash: Vec3::ONE }
}
impl Rod {
    pub fn flat(mut self, s: Vec3) -> Rod {
        self.squash = s;
        self.a = self.a.scale(v3(1. / s.x, 1. / s.y, 1. / s.z));
        self.d = self.d.scale(v3(1. / s.x, 1. / s.y, 1. / s.z));
        self.inv = 1.0 / self.d.dot(self.d).max(1e-9);
        self
    }
    pub fn dist(&self, p: Vec3) -> f32 {
        let s = self.squash;
        let q = v3(p.x / s.x, p.y / s.y, p.z / s.z) - self.a;
        let t = (q.dot(self.d) * self.inv).clamp(0.0, 1.0);
        ((q - self.d * t).len() - lerp(self.r0, self.r1, t)) * s.x.min(s.y).min(s.z)
    }
}
/// Distance to an ellipsoid. Close to exact near the surface, which is where it matters.
pub fn egg(p: Vec3, c: Vec3, r: Vec3) -> f32 {
    let q = p - c;
    let a = v3(q.x / r.x, q.y / r.y, q.z / r.z);
    let k0 = a.len();
    let k1 = v3(a.x / r.x, a.y / r.y, a.z / r.z).len();
    if k1 < 1e-6 {
        return -r.x.min(r.y).min(r.z);
    }
    k0 * (k0 - 1.0) / k1
}
pub fn slab(p: Vec3, c: Vec3, half: Vec3, round: f32) -> f32 {
    let q = (p - c).scale(Vec3::ONE);
    let d = v3(q.x.abs(), q.y.abs(), q.z.abs()) - half + Vec3::ONE * round;
    d.max(Vec3::ZERO).len() + d.x.max(d.y).max(d.z).min(0.0) - round
}

pub struct Shape {
    pub pos: Vec<Vec3>,
    pub normal: Vec<Vec3>,
    pub idx: Vec<u32>,
}
/// The direction straight out of the surface, from four samples.
pub fn gradient(f: &impl Fn(Vec3) -> f32, p: Vec3, e: f32) -> Vec3 {
    let c = [v3(1., -1., -1.), v3(-1., -1., 1.), v3(-1., 1., -1.), v3(1., 1., 1.)];
    c.iter().fold(Vec3::ZERO, |s, &d| s + d * f(p + d * e)).norm()
}
/// Surface nets: one point per cell the surface passes through, pulled on to the surface itself.
/// Blocks far from the surface are skipped, so a whole figure takes a few hundredths of a second.
pub fn carve(f: impl Fn(Vec3) -> f32, lo: Vec3, hi: Vec3, step: f32) -> Shape {
    const B: usize = 4;
    let n = |a: f32, b: f32| (((b - a) / step).ceil() as usize + 1).div_ceil(B) * B + 1;
    let (nx, ny, nz) = (n(lo.x, hi.x), n(lo.y, hi.y), n(lo.z, hi.z));
    let id = |i: usize, j: usize, k: usize| i + nx * (j + ny * k);
    let at = |i: usize, j: usize, k: usize| lo + v3(i as f32, j as f32, k as f32) * step;
    let mut val = vec![f32::NAN; nx * ny * nz];
    let mut blocks = Vec::new();
    let reach = step * B as f32 * 0.5 * 1.7321 * 2.6;
    for bk in 0..(nz - 1) / B {
        for bj in 0..(ny - 1) / B {
            for bi in 0..(nx - 1) / B {
                let h = B as f32 * 0.5;
                let c = at(bi * B, bj * B, bk * B) + v3(h, h, h) * step;
                if f(c).abs() > reach {
                    continue;
                }
                blocks.push((bi * B, bj * B, bk * B));
                for k in 0..=B {
                    for j in 0..=B {
                        for i in 0..=B {
                            let (i, j, k) = (bi * B + i, bj * B + j, bk * B + k);
                            let v = &mut val[id(i, j, k)];
                            if v.is_nan() {
                                *v = f(at(i, j, k));
                            }
                        }
                    }
                }
            }
        }
    }
    let mut cell = vec![u32::MAX; nx * ny * nz];
    let mut s = Shape { pos: Vec::new(), normal: Vec::new(), idx: Vec::new() };
    let e = step * 0.2;
    for &(bi, bj, bk) in &blocks {
        for k in bk..bk + B {
            for j in bj..bj + B {
                for i in bi..bi + B {
                    let c: [f32; 8] = std::array::from_fn(|q| val[id(i + (q & 1), j + (q >> 1 & 1), k + (q >> 2))]);
                    let inside = c.iter().filter(|v| **v < 0.0).count();
                    if inside == 0 || inside == 8 {
                        continue;
                    }
                    let (mut sum, mut n) = (Vec3::ZERO, 0.0);
                    for q in 0..8usize {
                        for b in [1usize, 2, 4] {
                            if q & b == 0 && (c[q] < 0.0) != (c[q | b] < 0.0) {
                                let t = c[q] / (c[q] - c[q | b]);
                                let w = |bit: usize, axis: usize| (q >> axis & 1) as f32 + if b == bit { t } else { 0.0 };
                                sum += v3(w(1, 0), w(2, 1), w(4, 2));
                                n += 1.0;
                            }
                        }
                    }
                    let mut p = at(i, j, k) + sum * (step / n);
                    let g = gradient(&f, p, e);
                    for _ in 0..2 {
                        p -= g * f(p).clamp(-step * 0.5, step * 0.5);
                    }
                    let g = gradient(&f, p, e);
                    cell[id(i, j, k)] = s.pos.len() as u32;
                    s.pos.push(p);
                    s.normal.push(g);
                }
            }
        }
    }
    let mut quad = |a: u32, b: u32, c: u32, d: u32, flip: bool| {
        if [a, b, c, d].contains(&u32::MAX) {
            return;
        }
        s.idx.extend(if flip { [a, c, b, b, c, d] } else { [a, b, c, b, d, c] });
    };
    for &(bi, bj, bk) in &blocks {
        for k in bk.max(1)..bk + B {
            for j in bj.max(1)..bj + B {
                for i in bi.max(1)..bi + B {
                    let u = val[id(i, j, k)] < 0.0;
                    if u != (val[id(i + 1, j, k)] < 0.0) {
                        quad(cell[id(i, j - 1, k - 1)], cell[id(i, j, k - 1)], cell[id(i, j - 1, k)], cell[id(i, j, k)], !u);
                    }
                    if u != (val[id(i, j + 1, k)] < 0.0) {
                        quad(cell[id(i - 1, j, k - 1)], cell[id(i, j, k - 1)], cell[id(i - 1, j, k)], cell[id(i, j, k)], u);
                    }
                    if u != (val[id(i, j, k + 1)] < 0.0) {
                        quad(cell[id(i - 1, j - 1, k)], cell[id(i, j - 1, k)], cell[id(i - 1, j, k)], cell[id(i, j, k)], !u);
                    }
                }
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_ball_is_closed_round_and_faces_out() {
        let r = rod(v3(0., -0.2, 0.), v3(0., 0.2, 0.), 0.2, 0.1);
        let s = carve(|p| r.dist(p), v3(-0.3, -0.5, -0.3), v3(0.3, 0.4, 0.3), 0.02);
        assert!(s.pos.len() > 500);
        let mut edges = std::collections::HashMap::new();
        for t in s.idx.chunks(3) {
            let (a, b, c) = (s.pos[t[0] as usize], s.pos[t[1] as usize], s.pos[t[2] as usize]);
            assert!((b - a).cross(c - a).dot(s.normal[t[0] as usize]) > -1e-6);
            for (x, y) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *edges.entry((x.min(y), x.max(y))).or_insert(0) += 1;
            }
        }
        assert!(edges.values().all(|n| *n == 2), "the surface has holes");
        assert!(s.pos.iter().all(|p| r.dist(*p).abs() < 0.002));
    }
}
