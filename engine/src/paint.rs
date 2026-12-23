//! Paints smooth shapes into a picture on the processor. Faces, letters and icons are drawn here.

use crate::math::Rgb;

#[derive(Clone, Copy)]
pub enum Seg {
    To(f32, f32),
    Line(f32, f32),
    Quad(f32, f32, f32, f32),
    Cubic(f32, f32, f32, f32, f32, f32),
}
pub use Seg::*;

/// A colour that may change over the shape.
#[derive(Clone)]
pub enum Fill {
    Flat(Rgb, f32),
    /// From one point to another, with colours and opacities along the way.
    Linear([f32; 2], [f32; 2], Vec<(f32, Rgb, f32)>),
    /// From a centre outwards. The two radii make it an ellipse.
    Radial([f32; 2], [f32; 2], Vec<(f32, Rgb, f32)>),
}
impl Fill {
    fn at(&self, x: f32, y: f32) -> (Rgb, f32) {
        let stops = |l: &[(f32, Rgb, f32)], t: f32| {
            let i = l.iter().position(|s| s.0 >= t).unwrap_or(l.len() - 1);
            if i == 0 {
                return (l[0].1, l[0].2);
            }
            let (a, b) = (l[i - 1], l[i]);
            let k = ((t - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0);
            (a.1.mix(b.1, k), a.2 + (b.2 - a.2) * k)
        };
        match self {
            Fill::Flat(c, a) => (*c, *a),
            Fill::Linear(a, b, l) => {
                let d = [b[0] - a[0], b[1] - a[1]];
                stops(l, ((x - a[0]) * d[0] + (y - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-9))
            }
            Fill::Radial(c, r, l) => stops(l, ((x - c[0]) / r[0]).hypot((y - c[1]) / r[1])),
        }
    }
}

/// Steps through curves as short lines.
fn flatten(path: &[Seg], map: impl Fn(f32, f32) -> (f32, f32), mut line: impl FnMut((f32, f32), (f32, f32))) {
    let (mut p, mut start) = ((0.0, 0.0), (0.0, 0.0));
    let mut open = false;
    for s in path {
        match *s {
            To(x, y) => {
                if open {
                    line(map(p.0, p.1), map(start.0, start.1));
                }
                p = (x, y);
                start = p;
                open = true;
            }
            Line(x, y) => {
                line(map(p.0, p.1), map(x, y));
                p = (x, y);
            }
            Quad(..) | Cubic(..) => {
                let (a, b, c) = match *s {
                    Quad(a, b, x, y) => {
                        let q = |p: f32, c: f32| p + (c - p) * 2.0 / 3.0;
                        ((q(p.0, a), q(p.1, b)), (q(x, a), q(y, b)), (x, y))
                    }
                    Cubic(a, b, c, d, x, y) => ((a, b), (c, d), (x, y)),
                    _ => unreachable!(),
                };
                let (m0, m1, m2, m3) = (map(p.0, p.1), map(a.0, a.1), map(b.0, b.1), map(c.0, c.1));
                let l = (m1.0 - m0.0).hypot(m1.1 - m0.1) + (m2.0 - m1.0).hypot(m2.1 - m1.1) + (m3.0 - m2.0).hypot(m3.1 - m2.1);
                let n = (l * 0.35).ceil().clamp(4.0, 48.0) as usize;
                let mut last = m0;
                for i in 1..=n {
                    let t = i as f32 / n as f32;
                    let u = 1.0 - t;
                    let f = |a, b, c, d| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
                    let q = (f(m0.0, m1.0, m2.0, m3.0), f(m0.1, m1.1, m2.1, m3.1));
                    line(last, q);
                    last = q;
                }
                p = c;
            }
        }
    }
    if open {
        line(map(p.0, p.1), map(start.0, start.1));
    }
}

/// How much of each pixel a shape covers, 0 to 1. Exact area, so edges are always smooth.
pub fn coverage(path: &[Seg], w: usize, h: usize, map: impl Fn(f32, f32) -> (f32, f32)) -> Vec<f32> {
    let mut acc = vec![0f32; w * h + h + 2];
    let stride = w + 1;
    let mut rows = vec![0f32; stride * h + 2];
    flatten(path, map, |(x0, y0), (x1, y1)| {
        if y0 == y1 {
            return;
        }
        let (dir, x0, y0, x1, y1) = if y0 < y1 { (1.0, x0, y0, x1, y1) } else { (-1.0, x1, y1, x0, y0) };
        let slope = (x1 - x0) / (y1 - y0);
        let (mut y, end) = (y0.max(0.0), y1.min(h as f32));
        while y < end {
            let row = y as usize;
            let next = (row as f32 + 1.0).min(end);
            let (xa, xb) = (x0 + (y - y0) * slope, x0 + (next - y0) * slope);
            let dy = (next - y) * dir;
            let (lo, hi) = (xa.min(xb).clamp(0.0, w as f32), xa.max(xb).clamp(0.0, w as f32));
            let base = row * stride;
            let (i0, i1) = (lo as usize, (hi.ceil() as usize).max(lo as usize + 1));
            if i1 == i0 + 1 {
                let mid = (lo + hi) * 0.5 - i0 as f32;
                rows[base + i0] += dy * (1.0 - mid);
                rows[base + (i0 + 1).min(w)] += dy * mid;
            } else {
                // the line crosses several pixels: share out by where it passes
                let inv = 1.0 / (hi - lo);
                let mut before = 0.0;
                for i in i0..=i1.min(w) {
                    // area to the right of the line within pixels 0..=i
                    let a = |x: f32| {
                        let t = (x - lo).clamp(0.0, hi - lo);
                        t * t * 0.5 * inv + (x - hi).max(0.0)
                    };
                    let cover = (a(i as f32 + 1.0) - a(i as f32)).clamp(0.0, 1.0);
                    rows[base + i] += dy * (cover - before);
                    before = cover;
                }
            }
            y = next;
        }
    });
    for r in 0..h {
        let mut sum = 0.0;
        for x in 0..w {
            sum += rows[r * stride + x];
            acc[r * w + x] = sum.abs().min(1.0);
        }
    }
    acc.truncate(w * h);
    acc
}

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    /// RGBA, not multiplied by its opacity.
    pub px: Vec<u8>,
    /// Scale and offset from drawing units to pixels.
    pub scale: [f32; 2],
    pub origin: [f32; 2],
    clip: Option<Vec<f32>>,
}
impl Canvas {
    pub fn new(w: usize, h: usize) -> Canvas {
        Canvas { w, h, px: vec![0; w * h * 4], scale: [1.0; 2], origin: [0.0; 2], clip: None }
    }
    fn cover(&self, path: &[Seg]) -> Vec<f32> {
        let (s, o) = (self.scale, self.origin);
        coverage(path, self.w, self.h, |x, y| (x * s[0] + o[0], y * s[1] + o[1]))
    }
    /// Limits everything drawn until `unclip` to the inside of a shape.
    pub fn clip(&mut self, path: &[Seg]) {
        self.clip = Some(self.cover(path));
    }
    pub fn unclip(&mut self) {
        self.clip = None;
    }
    fn lay(&mut self, mask: impl Fn(usize) -> f32, fill: &Fill, area: [usize; 4]) {
        for i in (area[1]..area[3]).flat_map(|y| (area[0]..area[2]).map(move |x| (y, x))).map(|(y, x)| y * self.w + x).collect::<Vec<_>>() {
            let m = mask(i) * self.clip.as_ref().map_or(1.0, |c| c[i]);
            if m <= 0.002 {
                continue;
            }
            let (x, y) = ((i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5);
            let (c, a) = fill.at((x - self.origin[0]) / self.scale[0], (y - self.origin[1]) / self.scale[1]);
            let a = a * m;
            let p = &mut self.px[i * 4..i * 4 + 4];
            let old = p[3] as f32 / 255.0;
            let out = a + old * (1.0 - a);
            if out <= 0.0 {
                continue;
            }
            for (v, n) in p.iter_mut().zip([c.0, c.1, c.2]) {
                *v = ((n as f32 * a + *v as f32 * old * (1.0 - a)) / out).round() as u8;
            }
            p[3] = (out * 255.0).round() as u8;
        }
    }
    pub fn fill(&mut self, path: &[Seg], fill: Fill) {
        // only the part of the picture that the shape reaches
        let (s, o) = (self.scale, self.origin);
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        let mut see = |x: f32, y: f32| {
            let (x, y) = (x * s[0] + o[0], y * s[1] + o[1]);
            b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
        };
        for q in path {
            match *q {
                To(x, y) | Line(x, y) => see(x, y),
                Quad(a, b, x, y) => [(a, b), (x, y)].iter().for_each(|p| see(p.0, p.1)),
                Cubic(a, b, c, d, x, y) => [(a, b), (c, d), (x, y)].iter().for_each(|p| see(p.0, p.1)),
            }
        }
        let c = |v: f32, m: usize| v.clamp(0.0, m as f32) as usize;
        let (x0, y0, x1, y1) = (c(b[0] - 1.0, self.w), c(b[1] - 1.0, self.h), c(b[2] + 2.0, self.w), c(b[3] + 2.0, self.h));
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let w = x1 - x0;
        let m = coverage(path, w, y1 - y0, |x, y| (x * s[0] + o[0] - x0 as f32, y * s[1] + o[1] - y0 as f32));
        let full = self.w;
        self.lay(|i| m[(i / full - y0) * w + i % full - x0], &fill, [x0, y0, x1, y1]);
    }
    /// Paints a gradient over the whole picture, or what the clip lets through.
    pub fn wash(&mut self, fill: Fill) {
        self.lay(|_| 1.0, &fill, [0, 0, self.w, self.h]);
    }
    /// A brush line that is thickest in the middle and fades to `ends` of its width.
    pub fn stroke(&mut self, path: &[Seg], width: f32, ends: f32, fill: Fill) {
        let mut pts: Vec<(f32, f32)> = Vec::new();
        let k = self.scale[0].abs().max(1e-6);
        flatten(&path.to_vec(), |x, y| (x * k, y * k), |a, b| {
            if pts.is_empty() {
                pts.push(a);
            }
            pts.push(b);
        });
        pts.pop(); // the line that closes the shape
        let total: f32 = pts.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
        let (mut left, mut right, mut run) = (Vec::new(), Vec::new(), 0.0);
        for i in 0..pts.len() {
            let (a, b) = (pts[i.saturating_sub(1)], pts[(i + 1).min(pts.len() - 1)]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l = dx.hypot(dy).max(1e-6);
            if i > 0 {
                run += (pts[i].0 - pts[i - 1].0).hypot(pts[i].1 - pts[i - 1].1);
            }
            let t = run / total.max(1e-6);
            let w = width * 0.5 * (ends + (1.0 - ends) * (t * std::f32::consts::PI).sin());
            let (x, y) = (pts[i].0 / k, pts[i].1 / k);
            left.push((x - dy / l * w, y + dx / l * w));
            right.push((x + dy / l * w, y - dx / l * w));
        }
        right.reverse();
        let mut shape = Vec::new();
        for (i, p) in left.iter().chain(&right).enumerate() {
            shape.push(if i == 0 { To(p.0, p.1) } else { Line(p.0, p.1) });
        }
        self.fill(&shape, fill);
    }
}
pub fn ellipse(x: f32, y: f32, rx: f32, ry: f32) -> [Seg; 5] {
    let k = 0.5523;
    [
        To(x + rx, y),
        Cubic(x + rx, y + ry * k, x + rx * k, y + ry, x, y + ry),
        Cubic(x - rx * k, y + ry, x - rx, y + ry * k, x - rx, y),
        Cubic(x - rx, y - ry * k, x - rx * k, y - ry, x, y - ry),
        Cubic(x + rx * k, y - ry, x + rx, y - ry * k, x + rx, y),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn areas_are_exact() {
        let c = coverage(&ellipse(32.0, 32.0, 20.0, 12.0), 64, 64, |x, y| (x, y));
        let a: f32 = c.iter().sum();
        assert!((a - std::f32::consts::PI * 240.0).abs() < 4.0, "{a}");
        let t = coverage(&[To(3.5, 2.0), Line(40.25, 9.0), Line(7.0, 50.0)], 64, 64, |x, y| (x, y));
        let a: f32 = t.iter().sum();
        let want = ((40.25f32 - 3.5) * 48.0 - (7.0 - 3.5) * 7.0) / 2.0;
        assert!((a - want).abs() < 0.5, "{a} {want}");
    }
}
