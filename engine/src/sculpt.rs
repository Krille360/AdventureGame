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
pub fn carve(f: impl Fn(Vec3) -> f32 + Sync, lo: Vec3, hi: Vec3, step: f32) -> Shape {
    carve_with(f, lo, hi, step, 1, &|| false)
}
/// The same shape to the last corner, made by several at once. When `stop` says that nobody wants it any longer, what there
/// is of it is given back, and is not worth keeping.
pub fn carve_with(f: impl Fn(Vec3) -> f32 + Sync, lo: Vec3, hi: Vec3, step: f32, hands: usize, stop: &(dyn Fn() -> bool + Sync)) -> Shape {
    const B: usize = 4;
    const E: usize = B + 1;
    const NONE: u32 = u32::MAX;
    let n = |a: f32, b: f32| (((b - a) / step).ceil() as usize + 1).div_ceil(B);
    let (nx, ny, nz) = (n(lo.x, hi.x), n(lo.y, hi.y), n(lo.z, hi.z));
    let at = |i: usize, j: usize, k: usize| lo + v3(i as f32, j as f32, k as f32) * step;
    // only blocks near the surface get any room: `slot` says which, by block
    let mut slot = vec![NONE; nx * ny * nz];
    let of = |i: usize, j: usize, k: usize| i + nx * (j + ny * k);
    let mut blocks: Vec<[usize; 3]> = Vec::new();
    let reach = step * B as f32 * 0.5 * 1.7321 * 2.6;
    // large blocks first, so that empty space costs next to nothing
    const S: usize = 4;
    for sk in 0..nz.div_ceil(S) {
        if stop() {
            break;
        }
        for sj in 0..ny.div_ceil(S) {
            for si in 0..nx.div_ceil(S) {
                let h = (B * S) as f32 * 0.5;
                if f(at(si * B * S, sj * B * S, sk * B * S) + v3(h, h, h) * step).abs() > reach * S as f32 {
                    continue;
                }
                for bk in sk * S..((sk + 1) * S).min(nz) {
                    for bj in sj * S..((sj + 1) * S).min(ny) {
                        for bi in si * S..((si + 1) * S).min(nx) {
                            let h = B as f32 * 0.5;
                            if f(at(bi * B, bj * B, bk * B) + v3(h, h, h) * step).abs() <= reach {
                                slot[of(bi, bj, bk)] = blocks.len() as u32;
                                blocks.push([bi, bj, bk]);
                            }
                        }
                    }
                }
            }
        }
    }
    // Everybody takes a stretch of the blocks. Those that lie next to each other mostly do so in the list too.
    let hands = hands.min(blocks.len() / 200).max(1);
    let each = blocks.len().div_ceil(hands).max(1);
    let (blocks, slot) = (&blocks, &slot);
    let measure = |first: usize| {
        let mut val: Vec<[f32; E * E * E]> = Vec::with_capacity(each);
        for (n, &[bi, bj, bk]) in blocks.iter().enumerate().skip(first).take(each) {
            if n % 16 == 0 && stop() {
                val.resize((blocks.len() - first).min(each), [1.0; E * E * E]);
                break;
            }
            // corners shared with a block that is done already are copied from it
            let old = |a: usize, b: usize, c: usize| if a > bi || b > bj || c > bk { NONE } else { slot[of(bi - a, bj - b, bk - c)] };
            let done = [old(1, 0, 0), old(0, 1, 0), old(0, 0, 1)].map(|s| if s != NONE && (first..n).contains(&(s as usize)) { s as usize - first } else { usize::MAX });
            let mut v = [0f32; E * E * E];
            for k in 0..E {
                for j in 0..E {
                    for i in 0..E {
                        v[i + E * (j + E * k)] = if i == 0 && done[0] != usize::MAX {
                            val[done[0]][B + E * (j + E * k)]
                        } else if j == 0 && done[1] != usize::MAX {
                            val[done[1]][i + E * (B + E * k)]
                        } else if k == 0 && done[2] != usize::MAX {
                            val[done[2]][i + E * (j + E * B)]
                        } else {
                            f(at(bi * B + i, bj * B + j, bk * B + k))
                        };
                    }
                }
            }
            val.push(v);
        }
        val
    };
    let e = step * 0.2;
    // the corners of a stretch, counted from its own beginning
    let settle = |first: usize, val: &[[f32; E * E * E]]| {
        let mut cell = vec![[NONE; B * B * B]; val.len()];
        let mut s = Shape { pos: Vec::new(), normal: Vec::new(), idx: Vec::new() };
        for (n, v) in val.iter().enumerate() {
            if n % 16 == 0 && stop() {
                break;
            }
            let [bi, bj, bk] = blocks[first + n];
            for k in 0..B {
                for j in 0..B {
                    for i in 0..B {
                        let c: [f32; 8] = std::array::from_fn(|q| v[i + (q & 1) + E * (j + (q >> 1 & 1) + E * (k + (q >> 2)))]);
                        let inside = c.iter().filter(|v| **v < 0.0).count();
                        if inside == 0 || inside == 8 {
                            continue;
                        }
                        let (mut sum, mut m) = (Vec3::ZERO, 0.0);
                        for q in 0..8usize {
                            for b in [1usize, 2, 4] {
                                if q & b == 0 && (c[q] < 0.0) != (c[q | b] < 0.0) {
                                    let t = c[q] / (c[q] - c[q | b]);
                                    let w = |bit: usize, axis: usize| (q >> axis & 1) as f32 + if b == bit { t } else { 0.0 };
                                    sum += v3(w(1, 0), w(2, 1), w(4, 2));
                                    m += 1.0;
                                }
                            }
                        }
                        let mut p = at(bi * B + i, bj * B + j, bk * B + k) + sum * (step / m);
                        let g = gradient(&f, p, e);
                        for _ in 0..2 {
                            p -= g * f(p).clamp(-step * 0.5, step * 0.5);
                        }
                        let g = gradient(&f, p, e);
                        cell[n][i + B * (j + B * k)] = s.pos.len() as u32;
                        s.pos.push(p);
                        s.normal.push(g);
                    }
                }
            }
        }
        (cell, s)
    };
    let work = |first: usize| {
        let val = measure(first);
        let (cell, s) = settle(first, &val);
        (val, cell, s)
    };
    let mut parts: Vec<_> = if hands == 1 { vec![work(0)] } else {
        let work = &work;
        std::thread::scope(|t| {
            let l: Vec<_> = (0..blocks.len()).step_by(each).map(|first| t.spawn(move || {
                crate::platform::give_way();
                work(first)
            })).collect();
            l.into_iter().map(|h| h.join().unwrap()).collect()
        })
    };
    let (mut val, mut cell, mut s) = parts.remove(0);
    for (v, c, more) in parts {
        let base = s.pos.len() as u32;
        val.extend(v);
        cell.extend(c.into_iter().map(|c| c.map(|i| if i == NONE { NONE } else { i + base })));
        s.pos.extend(more.pos);
        s.normal.extend(more.normal);
    }
    if stop() {
        return s;
    }
    let mut quad = |a: u32, b: u32, c: u32, d: u32, flip: bool| {
        if [a, b, c, d].contains(&NONE) {
            return;
        }
        s.idx.extend(if flip { [a, c, b, b, c, d] } else { [a, b, c, b, d, c] });
    };
    let at_cell = |i: usize, j: usize, k: usize| match slot[of(i / B, j / B, k / B)] {
        NONE => NONE,
        n => cell[n as usize][i % B + B * (j % B + B * (k % B))],
    };
    for (n, &[bi, bj, bk]) in blocks.iter().enumerate() {
        let v = |i: usize, j: usize, k: usize| val[n][i + E * (j + E * k)] < 0.0;
        for c in 0..B * B * B {
            let (x, y, z) = (c % B, c / B % B, c / (B * B));
            let (i, j, k) = (bi * B + x, bj * B + y, bk * B + z);
            if i == 0 || j == 0 || k == 0 {
                continue;
            }
            let u = v(x, y, z);
            if u != v(x + 1, y, z) {
                quad(at_cell(i, j - 1, k - 1), at_cell(i, j, k - 1), at_cell(i, j - 1, k), at_cell(i, j, k), !u);
            }
            if u != v(x, y + 1, z) {
                quad(at_cell(i - 1, j, k - 1), at_cell(i, j, k - 1), at_cell(i - 1, j, k), at_cell(i, j, k), u);
            }
            if u != v(x, y, z + 1) {
                quad(at_cell(i - 1, j - 1, k), at_cell(i, j - 1, k), at_cell(i - 1, j, k), at_cell(i, j, k), !u);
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
        // however many there are who make it, it is the same one
        let s = carve(|p| r.dist(p), v3(-0.3, -0.5, -0.3), v3(0.3, 0.4, 0.3), 0.006);
        for hands in [2, 3, 7] {
            let o = carve_with(|p| r.dist(p), v3(-0.3, -0.5, -0.3), v3(0.3, 0.4, 0.3), 0.006, hands, &|| false);
            assert!(o.pos == s.pos && o.normal == s.normal && o.idx == s.idx, "{hands}");
        }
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
