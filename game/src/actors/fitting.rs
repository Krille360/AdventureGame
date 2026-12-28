//! Blender sewing pieces. Solid layers carry triangle indices, hanging pieces
//! carry a rectangular net whose first row stays sewn to the character.
use super::{
    body::{Body, Build},
    figure::{cloth_piece, Garment},
    tailor::Pattern,
};
use ink::{
    sculpt::{gradient, Shape},
    *,
};
use std::sync::OnceLock;

pub(super) struct Piece {
    id: u8,
    material: u8,
    trim: bool,
    pub cols: usize,
    closed: bool,
    fit: Vec<Vec3>,
    cut: Vec<Vec3>,
    triangles: Vec<u32>,
}
fn library() -> &'static [Vec<Piece>; 126] {
    static DATA: OnceLock<[Vec<Piece>; 126]> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut pieces: [Vec<Piece>; 126] = std::array::from_fn(|_| vec![]);
        let mut bytes = include_bytes!("../../../art/cuts.mesh").as_slice();
        while !bytes.is_empty() {
            let (head, rest) = bytes.split_at(12);
            let n = u16::from_le_bytes(head[6..8].try_into().unwrap()) as usize;
            let m = u32::from_le_bytes(head[8..].try_into().unwrap()) as usize;
            let (points, rest) = rest.split_at(12 * n);
            let (indices, more) = rest.split_at(2 * m);
            bytes = more;
            let vec3 = |p: &[u8], scale: f32| {
                let get = |i: usize| i16::from_le_bytes([p[i], p[i + 1]]) as f32 / scale;
                v3(get(0), get(2), get(4))
            };
            pieces[head[0] as usize].push(Piece {
                id: head[1],
                material: head[2],
                trim: head[3] != 0,
                cols: head[4] as usize,
                closed: head[5] != 0,
                fit: points.chunks_exact(12).map(|p| vec3(p, 16000.)).collect(),
                cut: points
                    .chunks_exact(12)
                    .map(|p| vec3(&p[6..], 32000.))
                    .collect(),
                triangles: indices
                    .chunks_exact(2)
                    .map(|p| u16::from_le_bytes([p[0], p[1]]) as u32)
                    .collect(),
            });
        }
        pieces
    })
}
impl Pattern {
    pub(super) fn piece(self, id: u8) -> Option<&'static Piece> {
        library()[self.0].iter().find(|p| p.id == id)
    }
}
impl Piece {
    pub fn rows(&self) -> usize {
        self.fit.len() / self.cols
    }
    pub fn point(&self, r: usize, c: usize) -> Vec3 {
        let i = r * self.cols + c % self.cols;
        self.fit[i] + self.cut[i]
    }
    // Resample in seam space. Long and short versions can have different
    // numbers of simulation rows. Never displace the row of attachment pins.
    pub fn hang(&self, rest: &mut [Vec3], cols: usize, closed: bool) {
        if self.cols == 0 || self.closed != closed {
            return;
        }
        let rows = rest.len() / cols;
        let sample = |r: usize, c: usize| {
            let y = r as f32 * (self.rows() - 1) as f32 / (rows - 1) as f32;
            let j = (y as usize).min(self.rows() - 2);
            let seam = usize::from(!closed);
            let x = c as f32 * (self.cols - seam) as f32 / (cols - seam) as f32;
            let col = (x as usize).min(self.cols - 1);
            let row = |r: usize| {
                let i = r * self.cols;
                self.cut[i + col].lerp(self.cut[i + (col + 1) % self.cols], x - col as f32)
            };
            row(j).lerp(row(j + 1), y - j as f32)
        };
        for c in 0..cols {
            let seam = sample(0, c);
            for r in 1..rows {
                rest[r * cols + c] += sample(r, c) - seam;
            }
        }
    }
}

// Transfer the three distinct lengths (leg, trunk and sleeve) about their
// joints before projecting onto the skin. Feet keep their distance to ground.
fn pose(b: &Body, base: &Body, p: Vec3) -> Vec3 {
    let (a, t) = (base.at, b.at);
    let s = p.x.signum();
    let hip_delta = t.hip.y - a.hip.y;
    let leg = ease(a.hip.y + 0.04, a.hip.y - 0.09, p.y);
    let neck = ease(a.hip.y, a.neck, p.y);
    let y =
        p.y + hip_delta * ease(0.16, a.hip.y - 0.12, p.y) + (t.neck - a.neck - hip_delta) * neck;
    let arm = ease(-0.035, 0.035, base.spot(p).hole);
    let sleeve = base.to_arm(v3(p.x.abs(), p.y, p.z));
    let end = ease(0., a.upper + a.fore, -sleeve.y) * ((t.upper + t.fore) - (a.upper + a.fore));
    let x = p.x + s * (t.hip.x - a.hip.x) * leg;
    v3(x, y, p.z).lerp(
        p + v3(
            s * (t.shoulder.x - a.shoulder.x + end * super::rig::ARM_OUT.sin()),
            t.shoulder.y - a.shoulder.y - end * super::rig::ARM_OUT.cos(),
            0.,
        ),
        arm,
    )
}
fn mannequin(female: bool) -> &'static Body {
    static BASE: [OnceLock<Body>; 2] = [OnceLock::new(), OnceLock::new()];
    BASE[female as usize].get_or_init(|| {
        Body::new(Build {
            female,
            ..Build::default()
        })
    })
}

// Reuse a midpoint on both faces. Splitting all three edges at once keeps
// neighbouring triangles watertight even on the boundary of the garment.
fn subdivide(points: &mut Vec<Vec3>, offsets: &mut Vec<Vec3>, indices: &mut Vec<u32>) {
    let mut edges = std::collections::HashMap::new();
    let mut split = |a: u32, b: u32| {
        *edges.entry((a.min(b), a.max(b))).or_insert_with(|| {
            let j = points.len() as u32;
            points.push(points[a as usize].lerp(points[b as usize], 0.5));
            offsets.push(offsets[a as usize].lerp(offsets[b as usize], 0.5));
            j
        })
    };
    let old = std::mem::take(indices);
    indices.reserve(old.len() * 4);
    for f in old.chunks_exact(3) {
        let [a, b, c] = [f[0], f[1], f[2]];
        let (x, y, z) = (split(a, b), split(b, c), split(c, a));
        indices.extend([a, x, z, x, b, y, z, y, c, x, y, z]);
    }
}

/// A change of coverage (e.g. tucking trousers into high boots) may require
/// a different topology. Remesh that layer if projection loses its fit.
pub(super) fn fit(
    b: &Body,
    g: &Garment,
    fine: f32,
    stop: &(dyn Fn() -> bool + Sync),
) -> Option<Shape> {
    let pattern = g.pattern?;
    let piece = pattern.piece(g.layer)?;
    if piece.cols != 0
        || piece.material != g.mat
        || piece.trim != g.trim
        || piece.triangles.is_empty()
    {
        return None;
    }
    let female = !matches!(pattern.0, 43..=45 | 54 | 69 | 70 | 89 | 90);
    // Tiny metal details and narrow bands need more samples than the
    // decimated cage contains. Retessellate those directly.
    if g.trim || piece.fit.len() < 100 || g.extra.is_some() {
        return None;
    }
    let base = mannequin(female);
    let field = |p| cloth_piece(b, g, p);
    let mut pos = Vec::with_capacity(piece.fit.len());
    for &point in &piece.fit {
        let p = pose(b, base, point);
        if field(p).abs() > 0.025 {
            return None;
        }
        pos.push(p);
    }
    let mut idx = piece.triangles.clone();
    let mut offsets = piece.cut.clone();
    let rounds = if fine <= 1.45 {
        2
    } else if fine <= 2.6 {
        1
    } else {
        0
    };
    for _ in 0..rounds {
        if stop() {
            return None;
        }
        subdivide(&mut pos, &mut offsets, &mut idx);
    }
    let mut normal = Vec::with_capacity(pos.len());
    for (i, p) in pos.iter_mut().enumerate() {
        if i % 1024 == 0 && stop() {
            return None;
        }
        let mut n = gradient(&field, *p, 0.001);
        for _ in 0..4 {
            let d = field(*p);
            if d.abs() < 0.00015 {
                break;
            }
            *p -= n * d.clamp(-0.012, 0.012);
            n = gradient(&field, *p, 0.001);
        }
        if field(*p).abs() > 0.0015 || n.dot(n) < 0.8 {
            return None;
        }
        *p += clearance(offsets[i], n);
        normal.push(n);
    }
    let mut inverted = 0;
    for face in idx.chunks_exact(3) {
        let [a, b, c] = [face[0] as usize, face[1] as usize, face[2] as usize];
        let cross = (pos[b] - pos[a]).cross(pos[c] - pos[a]);
        if cross.dot(normal[a] + normal[b] + normal[c]) < -0.000001 {
            inverted += 1;
        }
        if cross.len() > 0.0012 || inverted > idx.len() / 600 {
            return None;
        }
    }
    Some(Shape { pos, normal, idx })
}

// A different body or garment overlap can split a surface (for example
// around a tail). Transfer the layer's Cut key to this new topology using
// trilinear coordinates in the two pieces' local bounding boxes.
const N: usize = 12;
struct Bounds {
    lo: Vec3,
    scale: Vec3,
}
impl Bounds {
    fn new(points: &[Vec3]) -> Self {
        let (lo, hi) = points.iter().fold((points[0], points[0]), |(lo, hi), &p| {
            (lo.min(p), hi.max(p))
        });
        let size = hi - lo;
        let axis = |v: f32| (N - 1) as f32 / v.max(0.002);
        Self {
            lo,
            scale: v3(axis(size.x), axis(size.y), axis(size.z)),
        }
    }
    fn weights(&self, p: Vec3, mut visit: impl FnMut(usize, f32)) {
        let q = (p - self.lo).scale(self.scale);
        let x = (q.x as usize).min(N - 2);
        let y = (q.y as usize).min(N - 2);
        let z = (q.z as usize).min(N - 2);
        let d = q - v3(x as f32, y as f32, z as f32);
        for (k, c) in [1. - d.z, d.z].into_iter().enumerate() {
            for (j, b) in [1. - d.y, d.y].into_iter().enumerate() {
                let i = x + N * (y + j + N * (z + k));
                visit(i, (1. - d.x) * b * c);
                visit(i + 1, d.x * b * c);
            }
        }
    }
}
pub(super) fn transfer(g: &Garment, shape: &mut Shape) {
    let Some(pattern) = g.pattern else { return };
    if shape.pos.is_empty() {
        return;
    }
    let Some(piece) = pattern
        .piece(g.layer)
        .filter(|p| p.cols == 0 && p.trim == g.trim && p.material == g.mat)
        .or_else(|| {
            library()[pattern.0]
                .iter()
                .find(|p| p.cols == 0 && p.trim == g.trim)
        })
    else {
        return;
    };
    let from = Bounds::new(&piece.fit);
    let to = Bounds::new(&shape.pos);
    let mut grid = vec![(Vec3::ZERO, 0.); N * N * N];
    let mut add = |p, delta| {
        from.weights(p, |i, w| {
            grid[i].0 += delta * w;
            grid[i].1 += w;
        });
    };
    for (&p, &delta) in piece.fit.iter().zip(&piece.cut) {
        add(p, delta);
    }
    // A broad flat panel may have no vertices at its centre after
    // decimation. Sample triangle interiors as well as their corners.
    for face in piece.triangles.chunks_exact(3) {
        let centre = |v: &[Vec3]| {
            (v[face[0] as usize] + v[face[1] as usize] + v[face[2] as usize]) * (1. / 3.)
        };
        add(centre(&piece.fit), centre(&piece.cut));
    }
    for (p, n) in shape.pos.iter_mut().zip(&shape.normal) {
        let (mut sum, mut total) = (Vec3::ZERO, 0.);
        to.weights(*p, |i, w| {
            sum += grid[i].0 * w;
            total += grid[i].1 * w;
        });
        // Fade unsupported corners instead of extrapolating across a gap.
        let delta = sum * (1. / total.max(0.05));
        *p += clearance(delta, *n);
    }
}
// Don't pull the exterior through the liner. Keep tangential tailoring
// (length, darts and cuffs) independent of the normal displacement.
fn clearance(delta: Vec3, n: Vec3) -> Vec3 {
    delta - n * delta.dot(n).min(0.)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_blender_piece_has_complete_geometry() {
        for (slot, layers) in library().iter().enumerate() {
            assert_eq!(layers.is_empty(), matches!(slot, 71 | 84 | 93));
            for p in layers {
                assert_eq!(p.fit.len(), p.cut.len());
                if p.cols > 0 {
                    assert_eq!(p.fit.len() % p.cols, 0);
                    assert!(p.rows() > 1);
                    continue;
                }
                assert_eq!(p.triangles.len() % 3, 0);
                assert!(p.triangles.iter().all(|i| (*i as usize) < p.fit.len()));
            }
        }
    }
    #[test]
    fn hanging_panels_keep_their_seams_when_resized() {
        for panel in library()
            .iter()
            .flatten()
            .filter(|p| p.cols > 0 && p.id >= 100)
        {
            for cols in [panel.cols, panel.cols + 2] {
                let mut net = vec![Vec3::ZERO; cols * 9];
                panel.hang(&mut net, cols, panel.closed);
                assert!(net[..cols].iter().all(|p| *p == Vec3::ZERO));
                assert!(net[8 * cols..].iter().any(|p| p.len() > 0.003));
                assert!(net.iter().all(|p| p.len() < 0.1));
            }
        }
    }
}
