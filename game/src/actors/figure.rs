//! Puts a figure together: skin, clothes and hair as one mesh with bones.

use super::body::*;
use super::rig::*;
use ink::mesh::*;
use ink::platform::give_way;
use ink::sculpt::*;
use ink::*;
use std::sync::Arc;

/// The same thing done for each of so many, by several at once, in their order.
fn share<T: Send>(n: usize, hands: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let hands = hands.min(n / 4000).max(1);
    if hands == 1 {
        return (0..n).map(f).collect();
    }
    let (f, each) = (&f, n.div_ceil(hands));
    std::thread::scope(|t| {
        let l: Vec<_> = (0..n).step_by(each).map(|a| t.spawn(move || {
            give_way();
            (a..(a + each).min(n)).map(f).collect::<Vec<T>>()
        })).collect();
        l.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}
#[derive(Default)]
pub struct Model {
    pub verts: Vec<SkinVert>,
    pub idx: Vec<u32>,
}
impl Model {
    pub fn add(&mut self, s: &Shape, hands: usize, f: impl Fn(Vec3, Vec3) -> SkinVert + Sync) {
        let base = self.verts.len() as u32;
        self.verts.extend(share(s.pos.len(), hands, |i| f(s.pos[i], s.normal[i])));
        self.idx.extend(s.idx.iter().map(|i| i + base));
    }
    /// Leaves out triangles where every corner is hidden, and the corners nobody uses.
    pub fn prune(&mut self, from: usize, hands: usize, hidden: impl Fn(Vec3) -> bool + Sync) {
        let h: Vec<bool> = share(self.verts.len(), hands, |i| hidden(self.verts[i].v.pos));
        let tail: Vec<u32> = self.idx[from..].chunks(3).filter(|t| !t.iter().all(|i| h[*i as usize])).flatten().copied().collect();
        self.idx.truncate(from);
        self.idx.extend(tail);
        let mut map = vec![u32::MAX; self.verts.len()];
        let mut out = Vec::new();
        for i in &mut self.idx {
            let k = &mut map[*i as usize];
            if *k == u32::MAX {
                *k = out.len() as u32;
                out.push(self.verts[*i as usize]);
            }
            *i = *k;
        }
        self.verts = out;
    }
    /// The same figure with far fewer corners, for seeing from afar: all corners in one little box become one.
    pub fn thin(&self, size: f32) -> Model {
        let mut at: std::collections::HashMap<(i16, i16, i16, u8, u8, bool, bool), u32> = Default::default();
        let mut o = Model::default();
        let mut sum: Vec<(Vec3, Vec3, f32, [f32; 2])> = Vec::new();
        let map: Vec<u32> = self.verts.iter().map(|v| {
            // Keep fingers, ears and face from collapsing into a single cell.
            let fine = v.v.colour[3] == mat::SKIN || v.v.colour[3] == 28;
            let grid = if fine && (v.v.pos.x.abs() > 0.44 || v.v.pos.y > 1.47) { size*0.58 } else { size };
            let k = |a: f32| (a / grid).floor() as i16;
            let p = v.v.pos;
            let n = v.v.normal;
            let i = *at.entry((k(p.x), k(p.y), k(p.z), n[3] as u8, v.v.colour[3], v.uv[0] >= 0.0, grid < size)).or_insert_with(|| {
                o.verts.push(*v);
                sum.push((Vec3::ZERO, Vec3::ZERO, 0.0, [0.0; 2]));
                o.verts.len() as u32 - 1
            });
            let s = &mut sum[i as usize];
            s.0 += p;
            s.1 += v3(n[0] as f32, n[1] as f32, n[2] as f32);
            s.2 += 1.0;
            s.3 = [s.3[0] + v.uv[0], s.3[1] + v.uv[1]];
            i
        }).collect();
        for (v, (p, n, c, uv)) in o.verts.iter_mut().zip(&sum) {
            // a place in the face picture belongs to a point, so that one stays where it was
            if v.uv[0] < 0.0 {
                v.v.pos = *p * (1.0 / c);
                if v.v.colour[3] == mat::SKIN {
                    v.uv = uv.map(|u| u / c);
                }
            }
            v.v.normal = pack(n.norm(), v.v.normal[3] as u8);
        }
        for t in self.idx.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| map[i as usize]);
            if a != b && b != c && a != c {
                // where corners have been drawn together a small piece may have turned its back to the eye. It is turned
                // round again, or it would be lit from the wrong side and get a dark dot of ink
                let outwards = |m: &Model, t: [u32; 3]| {
                    let [p, q, r] = t.map(|i| &m.verts[i as usize].v);
                    let n = [p, q, r].iter().fold(Vec3::ZERO, |n, v| n + v3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32));
                    (q.pos - p.pos).cross(r.pos - p.pos).dot(n) >= 0.0
                };
                let same = outwards(self, [t[0], t[1], t[2]]) == outwards(&o, [a, b, c]);
                o.idx.extend(if same { [a, b, c] } else { [a, c, b] });
            }
        }
        o
    }
    pub fn upload(&self) -> gl::Mesh {
        gl::Mesh::new(&self.verts, &self.idx, &SKINNED)
    }
}
pub const NO_FACE: [f32; 2] = [-9.0, -9.0];
/// Where a point of the body lies as seen from the navel, for whoever draws that. It never comes near a place in the face,
/// and the back is as far away as can be.
fn from_navel(q: Vec3) -> [f32; 2] {
    [-5.0 + q.x * 4.0, -5.0 + q.y * 4.0 + (0.03 - q.z).max(0.0) * 60.0]
}

/// One layer of clothing: how far out from the body, and where it ends.
pub struct Garment {
    pub(super) layer: u8,
    pub(super) pattern: Option<super::tailor::Pattern>,
    pub colour: Rgb,
    pub mat: u8,
    /// Thickness of the cloth beyond the body.
    pub out: Box<dyn Fn(&Spot) -> f32 + Send + Sync>,
    /// Below zero where there is cloth, in metres to the nearest edge.
    pub edge: Box<dyn Fn(&Spot) -> f32 + Send + Sync>,
    pub snug: f32,
    pub relief: f32,
    /// A shape of its own to add, such as the sole of a boot.
    pub extra: Option<Box<dyn Fn(&Body, Vec3) -> f32 + Send + Sync>>,
    /// Trims do not hide what lies under them.
    pub trim: bool,
    /// Smaller than one for things with fine shapes.
    pub detail: f32,
}
pub fn garment(colour: Rgb, out: f32, edge: impl Fn(&Spot) -> f32 + Send + Sync + 'static) -> Garment {
    Garment { layer: 0, pattern: None, colour, mat: mat::CLOTH, out: Box::new(move |_| out), edge: Box::new(edge), snug: 0.022, relief: 0.0, extra: None, trim: false, detail: 1.0 }
}
impl Garment {
    pub fn loose(mut self, f: impl Fn(&Spot) -> f32 + Send + Sync + 'static) -> Self {
        self.out = Box::new(f);
        self
    }
    pub fn of(mut self, m: u8) -> Self {
        self.mat = m;
        self
    }
    pub fn snug(mut self, s: f32) -> Self {
        self.snug = s;
        self
    }
    pub fn trim(mut self) -> Self {
        self.trim = true;
        self.detail = 0.50;
        self
    }
    pub fn detail(mut self, d: f32) -> Self {
        self.detail = d;
        self
    }
    pub fn with(mut self, f: impl Fn(&Body, Vec3) -> f32 + Send + Sync + 'static) -> Self {
        self.extra = Some(Box::new(f));
        self
    }
}

pub struct Skin {
    pub fur: bool,
    pub colour: Rgb,
    pub warm: Rgb,
    /// Which beard grows there, and what its shadow looks like.
    pub beard: (u8, Rgb),
}
/// Skin that lies in a fold is darker and warmer. `open` is one where nothing is in the way of the light.
fn shade(c: Rgb, warm: Rgb, open: f32) -> Rgb {
    let k = (0.94 - open).clamp(0.0, 0.85);
    c.mix(warm.lit(0.80), k * 0.62)
}
/// What a figure is carved into before it gets any colours: the body, the head, one hand, and each of the clothes.
#[derive(Clone)]
pub struct Pieces {
    skin: [Arc<Shape>; 3],
    wear: Vec<Arc<Shape>>,
}
#[cfg(test)]
impl Pieces {
    /// How many of them are the very same.
    pub fn shared(&self, o: &Pieces) -> usize {
        self.skin.iter().chain(&self.wear).filter(|a| o.skin.iter().chain(&o.wear).any(|b| Arc::ptr_eq(a, b))).count()
    }
}
/// Somebody carved before, whose pieces are taken over where they are the same.
pub struct Before<'a> {
    pub body: &'a Body,
    pub wear: &'a [Garment],
    pub pieces: &'a Pieces,
    /// Whether they are built the same, or all but the face is, and whether they have the same clothes.
    pub built: bool,
    pub but_face: bool,
    pub dressed: bool,
}
/// How to carve somebody.
pub struct Carving<'a> {
    /// The size of the smallest detail: 1 for the hero, more for a crowd.
    pub fine: f32,
    /// Only until there is a better one: what has to be carved anew is carved in a hurry.
    pub hurry: bool,
    pub hands: usize,
    pub before: Option<Before<'a>>,
    pub stop: &'a (dyn Fn() -> bool + Sync),
}
impl Carving<'_> {
}
/// Where the skin is cut into three, finer where there is more to see: at the neck, and at the wrists.
fn cuts(b: &Body) -> (f32, f32) {
    (b.at.neck + 0.012, b.at.upper + b.at.fore)
}
fn skin_piece(b: &Body, piece: usize, p: Vec3, covered: bool) -> f32 {
    let (cut_y, l) = cuts(b);
    match piece {
        0 => {
            let a = b.to_arm(v3(p.x.abs(), p.y, p.z));
            b.skin_layer(p, 0.0, covered).max(p.y - cut_y - 0.006).max(if a.x.abs() < 0.12 { -a.y - l - 0.004 } else { -1.0 })
        }
        1 => b.skin(p, 0.0).max(cut_y - 0.006 - p.y),
        _ => b.skin(p, 0.0).max(l - 0.008 + b.to_arm(p).y),
    }
}
pub(super) fn cloth_piece(b: &Body, g: &Garment, p: Vec3) -> f32 {
    let s = b.spot(p);
    let e = (g.edge)(&s);
    if e > 0.12 && g.extra.is_none() {
        return e;
    }
    let relief = if g.relief > 0.0 { g.relief * b.relief(p) } else { 0.0 };
    let o = cut(b.skin_layer(p, g.snug, true) - (g.out)(&s) - relief, e, 0.0035);
    match &g.extra {
        Some(x) => o.min(x(b, p)),
        None => o,
    }
}
/// Whether a surface is where it was. Only somebody's face is another, and that cannot be noticed farther down than this.
fn untouched(s: &Shape, neck: f32, now: impl Fn(Vec3) -> f32, then: impl Fn(Vec3) -> f32) -> bool {
    s.pos.iter().zip(&s.normal).step_by(3).filter(|p| p.0.y > neck - 0.16).all(|(p, n)| [*p, *p + *n * 0.006].into_iter().all(|q| now(q) == then(q)))
}
/// Split an edge only when both ends are in the detail patch. Its two
/// incident triangles then agree on the new point even at the boundary.
fn refine_skin(shape: &mut Shape, b: &Body, covered: bool, step: f32) {
    let (chest, radius) = b.chest();
    let inside: Vec<_> = shape.pos.iter().map(|p| {
        let y = p.y - b.at.hip.y;
        if p.z < 0. {
            return !covered && p.x.abs() < 0.025 && (-0.10..0.065).contains(&y);
        }
        p.z > 0.014 && ((!covered && p.x.abs() < 0.044 && (-0.17..-0.032).contains(&y))
            || (b.b.female && p.x.abs() < 0.026 && (y - chest.y).abs() < radius))
    }).collect();
    let field = |p| b.skin_layer(p, 0., covered);
    let mut edges = std::collections::HashMap::new();
    let mut split = |a: u32, b: u32| *edges.entry((a.min(b), a.max(b))).or_insert_with(|| {
        let mut p = (shape.pos[a as usize] + shape.pos[b as usize]) * 0.5;
        let e = step * 0.09;
        p -= gradient(&field, p, e) * field(p).clamp(-step * 0.24, step * 0.24);
        shape.pos.push(p);
        shape.normal.push(gradient(&field, p, e));
        (shape.pos.len() - 1) as u32
    });
    let count = shape.idx.len();
    for i in (0..count).step_by(3) {
        let tri = [shape.idx[i], shape.idx[i+1], shape.idx[i+2]];
        let flags = tri.map(|v| inside[v as usize]);
        let Some(j) = (0..3).find(|&j| flags[j] && flags[(j+1)%3]) else { continue };
        let [a, b, c] = [tri[j], tri[(j+1)%3], tri[(j+2)%3]];
        let ab = split(a, b);
        if flags[(j+2)%3] {
            let (bc, ca) = (split(b, c), split(c, a));
            shape.idx[i..i+3].copy_from_slice(&[a, ab, ca]);
            shape.idx.extend([ab, b, bc, ca, bc, c, ab, bc, ca]);
        } else {
            shape.idx[i..i+3].copy_from_slice(&[a, ab, c]);
            shape.idx.extend([ab, b, c]);
        }
    }
}

fn pelvis_covered(body: &Body, garments: &[Garment]) -> bool {
    let s = body.spot(v3(0., body.at.hip.y - 0.058, 0.07));
    garments.iter().any(|g| !g.trim && (g.edge)(&s) < 0.)
}

/// Carves body and clothes, or takes over what is there already.
pub fn carved(b: &Body, wear: &[Garment], how: &Carving) -> Pieces {
    let at = b.at;
    let (cut_y, l) = cuts(b);
    let reach = at.shoulder.x + (l + 0.24) * ARM_OUT.sin();
    let (sn, cs) = ARM_OUT.sin_cos();
    let wrist = at.shoulder + v3(sn, -cs, 0.0) * (l - 0.01);
    let tip = wrist + v3(sn, -cs, 0.0) * 0.21;
    let lo = wrist.min(tip) - v3(0.05, 0.05, 0.06);
    let hi = wrist.max(tip) + v3(0.05, 0.05, 0.085);
    let wide = 0.095 * b.big * b.girth().max(1.0) + if b.b.race.round_eared() { 0.026 } else { 0.14 * b.big };
    let top = b.skull.y + 0.16 * b.big;
    let boxes = [
        (v3(-reach, -0.02, -0.26), v3(reach, cut_y + 0.03, 0.30), 0.00485),
        (v3(-wide, cut_y - 0.02, -0.16 * b.big), v3(wide, top, 0.16 * b.big), 0.00255),
        (lo, hi, 0.0020),
    ];
    // When trousers or underwear cover the pelvis the body must fit inside them.
    // Include this in the reuse decision when the player changes layers.
    let fitted = pelvis_covered(b, wear);
    let old = how.before.as_ref();
    let same_layer = old.is_some_and(|o| fitted == pelvis_covered(o.body, o.wear));
    // a face loses its nose when it is carved too coarsely, and the rest of somebody only a fold or two
    let fine = |face: bool| if !how.hurry { how.fine } else { how.fine.max(if face { 1.45 } else { 2.1 }) };
    std::thread::scope(|t| {
        let skin: [_; 3] = std::array::from_fn(|i| t.spawn(move || {
            give_way();
            let kept = old.filter(|_| i != 0 || same_layer).filter(|o| o.built || o.but_face && i != 1 && untouched(&o.pieces.skin[i], at.neck, |p| skin_piece(b, i, p, fitted), |p| skin_piece(o.body, i, p, fitted)));
            kept.map_or_else(|| {
                let step = boxes[i].2 * fine(i == 1);
                let mut shape = carve_with(|p| skin_piece(b, i, p, fitted), boxes[i].0, boxes[i].1,
                    step, how.hands, how.stop);
                if i == 0 && !how.hurry && how.fine <= 1.1 && !(how.stop)() {
                    refine_skin(&mut shape, b, fitted, step);
                }
                Arc::new(shape)
            }, |o| o.pieces.skin[i].clone())
        }));
        let wear: Vec<_> = wear.iter().enumerate().map(|(i, g)| t.spawn(move || {
            give_way();
            let kept = old.filter(|o| o.dressed && (o.built || o.but_face && untouched(&o.pieces.wear[i], at.neck, |p| cloth_piece(b, g, p), |p| cloth_piece(o.body, &o.wear[i], p))));
            kept.map_or_else(|| {
                if let Some(shape) = super::fitting::fit(b, g, fine(false), how.stop) {
                    return Arc::new(shape);
                }
                let fine = fine(false);
                let s = 0.00535 * fine * g.detail;
                // Narrow trims fall to pieces when carved too coarsely.
                let step = if g.detail < 0.8 && fine < 2.0 { s.min(0.0044) } else if g.detail < 0.8 && fine < 3.0 { s.min(0.0060) } else { s };
                let mut shape = carve_with(|p| cloth_piece(b, g, p), v3(-reach, -0.03, -0.30), v3(reach, at.neck + 0.12, 0.34), step, how.hands, how.stop);
                if !(how.stop)() {
                    super::fitting::transfer(g, &mut shape);
                }
                Arc::new(shape)
            }, |o| o.pieces.wear[i].clone())
        })).collect();
        Pieces { skin: skin.map(|h| h.join().unwrap()), wear: wear.into_iter().map(|h| h.join().unwrap()).collect() }
    })
}
/// Gives body and clothes their colours, and their bones.
pub fn sculpt(b: &Body, skin: &Skin, wear: &[Garment], pieces: &Pieces, hands: usize) -> Model {
    let skin_mat = if skin.fur { 28 } else { mat::SKIN };
    let at = b.at;
    let l = at.upper + at.fore;
    let vert_ = |p: Vec3, n: Vec3, c: Rgb, m: u8, part: u8, uv: [f32; 2]| {
        let (bones, weights) = b.weights(p);
        SkinVert { v: vert(p, n, c, m, part), bones, weights, uv }
    };
    let covered = pelvis_covered(b, wear);
    let tint = |p: Vec3, n: Vec3| {
        let s = b.spot(p);
        let k = at.thigh;
        let warm = 0.32 * bump(s.leg, k, 0.030) * ease(0.0, 0.6, n.z)
            + 0.30 * bump(s.arm, at.upper, 0.025) * ease(0.0, -0.6, n.z)
            + 0.40 * ease(l + 0.075, l + 0.17, s.arm)
            + 0.20 * bump(s.arm, l + 0.09, 0.012)
            + if p.y < 0.03 { 0.25 } else { 0.0 };
        // Long occlusion probes wash a warm shadow across narrow folds.
        let local = ease(0.055, 0.022, p.x.abs()) * ease(0.012, 0.05, p.z)
            * (ease(0.13, 0.07, (s.y - b.chest().0.y).abs())
                + ease(0.09, 0.05, (s.y + 0.085).abs()));
        let probe = lerp(0.026, 0.006, local);
        let open = b.skin_layer(p + n * probe, 0., covered) / probe;
        let c = shade(skin.colour.mix(skin.warm, warm.min(0.6)), skin.warm, open);
        if p.z < 0.0 {
            return if covered { c } else { c.lit(1. - b.rear_detail(p).1) };
        }
        let (dist, radius) = b.chest_detail(p.x.abs(), s.y);
        let d = dist / radius;
        let tone = ease(0.055, 0.083, p.z) * (0.40 * ease(1.21, 0.72, d) + 0.27 * ease(0.46, 0.14, d));
        let c = c.mix(skin.warm.lit(0.61), tone);
        if covered { return c; }
        let (warmth, depth) = b.pelvic_tone(p);
        c.mix(skin.warm.lit(0.72), warmth).lit(1. - depth)
    };
    let ([bs, hs, fs], ws) = (&pieces.skin, &pieces.wear);
    if std::env::var("COUNT").is_ok() {
        eprintln!("body {} head {} hand {} clothes {:?}", bs.idx.len() / 3, hs.idx.len() / 3, fs.idx.len() / 3, ws.iter().map(|w| w.idx.len() / 3).collect::<Vec<_>>());
    }
    let mut m = Model::default();
    let navel = v3(0., at.hip.y + b.navel(), 0.);
    m.add(bs, hands, |p, n| vert_(p, n, tint(p, n), skin_mat, 1, from_navel(p - navel)));
    m.prune(0, hands, |p| {
        let s = b.spot(p);
        wear.iter().any(|g| !g.trim && (g.edge)(&s) < -0.022)
    });
    let k = 1.0 / (0.17 * b.big);
    m.add(hs, hands, |p, n| {
        let q = p - b.skull;
        // the sides of the nose are as much a part of the face as what looks straight ahead
        let front = n.z > 0.02 && q.z > 0.018 * b.big || q.z > 0.068 * b.big && q.x.abs() < 0.026 * b.big;
        // the face is lit as one calm shape, the way it is drawn
        let calm = v3(q.x * 1.10, q.y * 0.34 + 0.006, q.z + 0.03).norm();
        let k2 = if q.y > -0.086 * b.big { 0.65 * ease(-0.01, 0.03, q.z) } else { 0.0 };
        let n = n.lerp(calm, k2).norm();
        let c = if q.y > -0.080 * b.big && q.z > 0.0 { skin.colour } else { shade(skin.colour, skin.warm, b.skin(p + n * 0.026, 0.0) / 0.026) };
        let c = c.mix(skin.beard.1, super::hair::shadow(skin.beard.0, q * (1.0 / b.big)));
        vert_(p, n, c, skin_mat, 1, if front { [q.x * k + 0.5, 0.5 - q.y * k] } else { NO_FACE })
    });
    m.add(fs, hands, |p, n| vert_(p, n, tint(p, n), skin_mat, 1, NO_FACE));
    let mut other = Shape { pos: fs.pos.iter().map(|p| v3(-p.x, p.y, p.z)).collect(), normal: fs.normal.iter().map(|n| v3(-n.x, n.y, n.z)).collect(), idx: fs.idx.clone() };
    other.idx.chunks_mut(3).for_each(|t| t.swap(1, 2));
    m.add(&other, hands, |p, n| vert_(p, n, tint(p, n), skin_mat, 1, NO_FACE));
    for (i, (g, s)) in wear.iter().zip(ws).enumerate() {
        let (lo,hi) = s.pos.iter().fold((f32::MAX,f32::MIN),|(lo,hi),p|(lo.min(p.y),hi.max(p.y)));
        let fit = |p:Vec3,n:Vec3,c:Rgb| {
            let Some(pattern) = g.pattern else { return (p,c) };
            let stitch = pattern.fitted(b,p,lo,hi);
            let weight = if g.trim {0.24} else if matches!(g.mat,mat::NET|mat::SHEER) {0.32} else {0.79};
            let mut point = p + n * (stitch.relief * if g.trim {0.96}else{0.62});
            // Only the hanging panels can extend the whole scallop.
            if !g.trim && p.y>b.at.hip.y+0.04 && hi-lo>0.14 {
                point.y += stitch.hem*0.15;
            }
            (point,stitch.dye(c,weight))
        };
        if matches!(g.mat, mat::NET | mat::SHEER) {
            // the skin itself, with threads drawn on it
            let k = |v: u8| ((v as f32 / 255.0).sqrt() * 15.0).round();
            let (x0, y0) = ((k(g.colour.0) * 16.0 + k(g.colour.1)) * 64.0, k(g.colour.2) * 256.0);
            let first = m.idx.len();
            m.add(s, hands, |p, n| {
                let q = b.to_leg(v3(p.x.abs(), p.y, p.z));
                // counted from the front to the back on both sides
                let (p,c) = fit(p,n,tint(p,n));
                vert_(p, n, c, g.mat, 1, [x0 + q.x.atan2(q.z) / PI * 26.0, y0 - q.y.min(0.5) * 91.0])
            });
            // where the two counts meet at the back, one corner of each such face goes on counting past the end
            let mut past: std::collections::HashMap<u32, u32> = Default::default();
            for t in first / 3..m.idx.len() / 3 {
                let i = [m.idx[t * 3], m.idx[t * 3 + 1], m.idx[t * 3 + 2]];
                let x = i.map(|i| m.verts[i as usize].uv[0]);
                let hi = x[0].max(x[1]).max(x[2]);
                for k in 0..3 {
                    if hi - x[k] > 26.0 {
                        let v = *past.entry(i[k]).or_insert_with(|| {
                            let mut v = m.verts[i[k] as usize];
                            v.uv[0] += 52.0;
                            m.verts.push(v);
                            m.verts.len() as u32 - 1
                        });
                        m.idx[t * 3 + k] = v;
                    }
                }
            }
            continue;
        }
        m.add(s, hands, |p, n| {
            let colour = if g.trim || g.mat == mat::GLOW { g.colour } else {
                let o = b.skin(p + n * 0.034, 0.012) / 0.034;
                g.colour.lit(1.0 - 0.38 * (0.92 - o).clamp(0.0, 0.8))
            };
            let (p,c) = fit(p,n,colour);
            vert_(p, n, c, g.mat, 10 + ((i * 23) % 110) as u8, if g.mat == mat::WOUND { let s = b.spot(p); [if s.hole > 0.0 { s.arm / 0.022 + p.z * 5.0 } else { (s.y + 0.17 * p.x + 0.010 * (p.x * 26.0).sin()) / 0.030 }, 0.0] } else if g.mat == mat::KNIT { let s = b.spot(p); [if s.hole > 0.0 { p.z * 90.0 } else { s.round * 13.0 }, 0.0] } else { NO_FACE })
        });
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::outfit::*;
    #[test]
    fn partial_detail_subdivision_keeps_shared_edges_closed() {
        let b = Body::new(Build::default());
        let c = v3(0.040, b.at.hip.y-0.073, 0.067);
        let mut mesh = carve(|p| (p-c).len()-0.018, c-Vec3::ONE*0.027, c+Vec3::ONE*0.027, 0.004);
        let old = mesh.idx.len();
        refine_skin(&mut mesh, &b, false, 0.004);
        assert!(mesh.idx.len() > old && mesh.idx.len() < 4*old);
        let mut edges = std::collections::HashMap::new();
        for tri in mesh.idx.chunks_exact(3) {
            for j in 0..3 {
                let (a,b) = (tri[j],tri[(j+1)%3]);
                *edges.entry((a.min(b),a.max(b))).or_insert(0) += 1;
            }
        }
        assert!(edges.values().all(|n| *n == 2));
    }

    #[test]
    fn clothes_have_no_holes() {
        let b = Body::new(Build::default());
        let d = dress_only(&b, &crate::actors::person::Look { outfit: Outfit::Ranger, ..Default::default() });
        for (i, g) in d.iter().enumerate().filter(|g| g.1.extra.is_none()) {
            let f = |p: Vec3| {
                let s = b.spot(p);
                cut(b.skin(p, g.snug) - (g.out)(&s), (g.edge)(&s), 0.0035)
            };
            let s = carve(f, v3(-0.7, -0.03, -0.26), v3(0.7, 1.62, 0.30), 0.0085);
            let mut edges = std::collections::HashMap::new();
            for t in s.idx.chunks(3) {
                for (x, y) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    *edges.entry((x.min(y), x.max(y))).or_insert(0) += 1;
                }
            }
            let open: Vec<Vec3> = edges.iter().filter(|e| *e.1 == 1).map(|e| s.pos[e.0 .0 as usize]).collect();
            assert!(open.is_empty(), "garment {i} is open at {:?}", open.first());
        }
    }
}
