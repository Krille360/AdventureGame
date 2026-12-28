//! What stands in the way. The large walls, roofs and hills near the eye are drawn by the processor into a very small
//! picture that only says how far away they are. Whatever lies wholly behind them is neither made ready nor sent to the
//! card. When in doubt something counts as seen: it is there a moment before it comes into the picture, never after. Only
//! what is seen through a slit narrower than a point, some eight of the screen's, may be missed.

use crate::math::*;

const W: usize = 192;
const H: usize = 108;
/// Nothing closer than this hides anything: the eye may stand halfway into a corner.
const CLOSE: f32 = 0.35;
/// The smallest wall worth drawing here, in square metres.
const LARGE: f32 = 1.0;

/// The large, flat pieces of something that does not move.
#[derive(Default)]
pub struct Walls {
    list: Vec<[Vec3; 3]>,
    two_sided: bool,
}
impl Walls {
    /// Takes out what is large and cannot be seen through.
    pub fn of(verts: &[crate::mesh::Vert], idx: &[u32], two_sided: bool) -> Walls {
        use crate::mesh::mat;
        let solid = |m: u8| matches!(m, mat::PLAIN | mat::WOOD | mat::STONE | mat::ROCK | mat::ROOF);
        let list = idx.chunks_exact(3).filter_map(|t| {
            let v = [t[0], t[1], t[2]].map(|i| &verts[i as usize]);
            let [a, b, c] = v.map(|v| v.pos);
            (v.iter().all(|v| solid(v.colour[3])) && (b - a).cross(c - a).len() * 0.5 > LARGE).then_some([a, b, c])
        }).collect();
        Walls { list, two_sided }
    }
    pub fn new(list: Vec<[Vec3; 3]>) -> Walls {
        Walls { list, two_sided: false }
    }
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}
pub struct Veil {
    view: Mat4,
    eye: Vec3,
    /// How much a metre to the side is on the picture, one metre away.
    wide: [f32; 2],
    /// One through how far away the nearest wall is in each point. Nought where there is none.
    near: Vec<f32>,
}
impl Veil {
    pub fn new(view: Mat4, eye: Vec3) -> Veil {
        let row = |i: usize| v3(view.0[i], view.0[i + 4], view.0[i + 8]).len();
        Veil { view, eye, wide: [row(0), row(1)], near: vec![0.0; W * H] }
    }
    /// The same place on the picture, and how far into it. What is behind the eye is less than nought away.
    fn at(&self, p: Vec3) -> [f32; 3] {
        let m = &self.view.0;
        let row = |i: usize| m[i] * p.x + m[i + 4] * p.y + m[i + 8] * p.z + m[i + 12];
        [row(0), row(1), row(3)]
    }
    /// Hangs up some walls. `but` leaves out those that have a hole that the shape itself does not show, such as a doorway.
    pub fn hang(&mut self, w: &Walls, but: impl Fn(Vec3) -> bool) {
        for t in &w.list {
            if !w.two_sided && (t[1] - t[0]).cross(t[2] - t[0]).dot(self.eye - t[0]) <= 0.0 || but((t[0] + t[1] + t[2]) * (1.0 / 3.0)) {
                continue;
            }
            self.wall(t);
        }
    }
    fn wall(&mut self, t: &[Vec3; 3]) {
        let q = t.map(|p| self.at(p));
        // cut off what is right in front of the eye or behind it
        let mut cut = [[0f32; 3]; 4];
        let mut n = 0;
        for i in 0..3 {
            let (a, b) = (q[i], q[(i + 1) % 3]);
            if a[2] >= CLOSE {
                cut[n] = a;
                n += 1;
            }
            if (a[2] >= CLOSE) != (b[2] >= CLOSE) {
                let k = (CLOSE - a[2]) / (b[2] - a[2]);
                cut[n] = std::array::from_fn(|j| a[j] + (b[j] - a[j]) * k);
                n += 1;
            }
        }
        if n < 3 {
            return;
        }
        let p = cut.map(|c| {
            let d = 1.0 / c[2].max(CLOSE);
            [(c[0] * d * 0.5 + 0.5) * W as f32, (0.5 - c[1] * d * 0.5) * H as f32, d]
        });
        for i in 1..n - 1 {
            self.fill(p[0], p[i], p[i + 1]);
        }
    }
    fn fill(&mut self, a: [f32; 3], b: [f32; 3], c: [f32; 3]) {
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area.abs() < 0.5 {
            return;
        }
        // how the nearness changes along the picture, and the least it can be anywhere in a point
        let (u, v) = (b[2] - a[2], c[2] - a[2]);
        let dx = (u * (c[1] - a[1]) - v * (b[1] - a[1])) / area;
        let dy = (v * (b[0] - a[0]) - u * (c[0] - a[0])) / area;
        let least = (dx.abs() + dy.abs()) * 0.5;
        let y0 = a[1].min(b[1]).min(c[1]).max(0.0);
        let y1 = a[1].max(b[1]).max(c[1]).min(H as f32);
        let mut y = (y0 - 0.5).ceil().max(0.0) as usize;
        while (y as f32 + 0.5) < y1 && y < H {
            let v = y as f32 + 0.5;
            // where this row goes in and out
            let (mut l, mut r) = (f32::MAX, f32::MIN);
            for (p, q) in [(a, b), (b, c), (c, a)] {
                if (p[1] <= v) != (q[1] <= v) {
                    let x = p[0] + (q[0] - p[0]) * (v - p[1]) / (q[1] - p[1]);
                    l = l.min(x);
                    r = r.max(x);
                }
            }
            let (from, to) = ((l - 0.5).ceil().max(0.0), (r - 0.5).floor().min(W as f32 - 1.0));
            if from <= to {
                let mut d = a[2] + (from + 0.5 - a[0]) * dx + (v - a[1]) * dy - least;
                for q in &mut self.near[y * W + from as usize..=y * W + to as usize] {
                    *q = q.max(d);
                    d += dx;
                }
            }
            y += 1;
        }
    }
    /// Whether all of a ball lies behind walls.
    pub fn hides(&self, centre: Vec3, radius: f32) -> bool {
        let c = self.at(centre);
        let near = c[2] - radius;
        if near < CLOSE * 2.0 {
            return false;
        }
        let side = |i: usize| {
            let r = radius * self.wide[i];
            let (lo, hi) = (c[i] - r, c[i] + r);
            let (a, b) = (1.0 / near, 1.0 / (c[2] + radius));
            ((lo * a).min(lo * b), (hi * a).max(hi * b))
        };
        let ((l, r), (d, u)) = (side(0), side(1));
        if l > 1.0 || r < -1.0 || d > 1.0 || u < -1.0 {
            return false;
        }
        // one point more on every side: it may stick out beside a wall by less than a point
        let x = |v: f32, o: f32| ((v * 0.5 + 0.5) * W as f32 + o).floor().clamp(0.0, W as f32 - 1.0) as usize;
        let y = |v: f32, o: f32| ((0.5 - v * 0.5) * H as f32 + o).floor().clamp(0.0, H as f32 - 1.0) as usize;
        let edge = 1.0 / near * 1.004;
        (y(u, -1.0)..=y(d, 1.0)).all(|j| self.near[j * W + x(l, -1.0)..=j * W + x(r, 1.0)].iter().all(|n| *n > edge))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wall(x0: f32, x1: f32, y0: f32, y1: f32, z: f32) -> Walls {
        let [a, b, c, d] = [v3(x0, y0, z), v3(x1, y0, z), v3(x1, y1, z), v3(x0, y1, z)];
        Walls { list: vec![[a, b, c], [a, c, d]], two_sided: true }
    }
    fn veil(l: &[Walls]) -> Veil {
        let eye = v3(0., 1.7, 0.);
        let mut v = Veil::new(Mat4::perspective(1.0, 16.0 / 9.0, 0.12, 1400.) * Mat4::look(eye, v3(0., 1.7, 10.)), eye);
        l.iter().for_each(|w| v.hang(w, |_| false));
        v
    }
    #[test]
    fn what_is_behind_a_wall_is_hidden_and_what_looks_out_is_not() {
        let v = veil(&[wall(-4., 4., 0., 4., 10.)]);
        assert!(v.hides(v3(0., 1.5, 14.), 1.0));
        assert!(v.hides(v3(3., 1.5, 14.), 1.0));
        // in front of it, through it, above it, beside it, and behind the eye
        for (p, r) in [(v3(0., 1.5, 6.), 1.0), (v3(0., 1.5, 10.5), 1.0), (v3(0., 5.2, 14.), 1.0), (v3(5.4, 1.5, 14.), 1.0), (v3(0., 1.5, -14.), 1.0)] {
            assert!(!v.hides(p, r), "{p:?}");
        }
        assert!(!veil(&[]).hides(v3(0., 1.5, 14.), 1.0));
    }
    #[test]
    fn nothing_that_can_be_seen_is_hidden() {
        // walls here and there, and balls behind them: whenever a ray gets to a ball, the ball has to count as seen
        let mut r = Rng::new(5);
        for _ in 0..60 {
            let l: Vec<[f32; 5]> = (0..6).map(|_| {
                let (x, y, z) = (r.range(-14., 14.), r.range(0., 2.), r.range(3., 24.));
                [x, x + r.range(1.5, 9.), y, y + r.range(1.5, 7.), z]
            }).collect();
            let v = veil(&l.iter().map(|w| wall(w[0], w[1], w[2], w[3], w[4])).collect::<Vec<_>>());
            for _ in 0..80 {
                let (c, k) = (v3(r.range(-16., 16.), r.range(0., 5.), r.range(4., 40.)), r.range(0.3, 3.0));
                if !v.hides(c, k) {
                    continue;
                }
                for _ in 0..60 {
                    let on = c + v3(r.range(-1., 1.), r.range(-1., 1.), r.range(-1., 1.)).norm() * (k * 0.999);
                    let d = on - v.eye;
                    let q = v.at(on);
                    if q[0].abs() > q[2] || q[1].abs() > q[2] {
                        continue;
                    }
                    // a slit between two walls that is narrower than a point may be missed
                    let shut = l.iter().any(|w| {
                        let t = (w[4] - v.eye.z) / d.z;
                        let h = v.eye + d * t;
                        let k = w[4] * 0.5f32.tan() / H as f32;
                        t > 0. && t < 1. && h.x >= w[0] - k && h.x <= w[1] + k && h.y >= w[2] - k && h.y <= w[3] + k
                    });
                    assert!(shut, "{on:?} of {c:?} {k} is seen");
                }
            }
        }
    }
    #[test]
    fn walls_right_by_the_eye_and_behind_it_do_no_harm() {
        let v = veil(&[wall(-4., 4., 0., 4., 0.1), wall(-4., 4., 0., 4., -3.)]);
        assert!(!v.hides(v3(0., 1.5, 14.), 1.0));
        // a floor that runs past the eye on both sides hides what is under it
        let list = vec![[v3(-50., 0., -50.), v3(50., 0., 50.), v3(50., 0., -50.)], [v3(-50., 0., -50.), v3(-50., 0., 50.), v3(50., 0., 50.)]];
        let mut v = veil(&[]);
        v.hang(&Walls::new(list), |_| false);
        assert!(v.hides(v3(0., -4., 14.), 1.0) && !v.hides(v3(0., 1.2, 14.), 1.0));
    }
}
