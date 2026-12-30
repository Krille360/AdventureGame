//! Weapons and shoulder pieces that are not made in the plain manner (`lore::arms`). A blade is drawn from an outline, with a
//! ridge, two ground edges and perhaps something that glows in the fuller. What makes a manner what it is, flames, ice, horns or
//! wings, is one ornament (`crest`), and it sits on a guard, on the head of a hammer or a staff, on a bow and on a shoulder.
//! The grip of everything is at zero, and the blade goes upwards, as in `gear`.

use ink::mesh::*;
use ink::*;
use lore::arms::{self, Manner};

/// What something is adorned with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motif {
    Plain,
    Edge,
    Weight,
    Wing,
    Fur,
    Flame,
    Ice,
    Bolt,
    Venom,
    Thorn,
    Horn,
    Halo,
}
use Motif::*;
/// In the same order as the manners of weapons and of armour.
const BLADES: [Motif; 11] = [Plain, Edge, Weight, Wing, Flame, Ice, Bolt, Venom, Thorn, Horn, Halo];
const PLATES: [Motif; 9] = [Plain, Weight, Wing, Fur, Flame, Ice, Thorn, Horn, Halo];
pub fn motif(slot: char, n: usize) -> Motif {
    let l: &[Motif] = if slot == 'w' { &BLADES } else { &PLATES };
    l.get(n / arms::TIERS).copied().unwrap_or(Plain)
}
struct Paint {
    metal: Rgb,
    edge: Rgb,
    glow: Rgb,
    gem: Rgb,
}
fn paint(m: &Manner, tier: usize) -> Paint {
    let gem = hex(crate::play::sheet::GEMS[tier].1);
    Paint { metal: hex(m.look[0]), edge: hex(m.look[1]), glow: if m.look[2] > 0 { hex(m.look[2]) } else { gem }, gem }
}

/// Something that grows thinner towards its end and bends on the way: a horn, a thorn, a tongue of flame.
fn curl(b: &mut Builder, from: Vec3, way: Vec3, bend: Vec3, r: f32, from_c: Rgb, to_c: Rgb, m: u8) {
    let l: Vec<(Vec3, f32, Rgb)> = (0..=6).map(|i| {
        let t = i as f32 / 6.0;
        (from + way * t + bend * (t * t), (r * (1.0 - t).powf(0.75)).max(0.002), from_c.mix(to_c, t))
    }).collect();
    b.next().tube(&l, 7, m);
}
/// Something flat with a point: a feather, or a shard.
fn feather(b: &mut Builder, root: Vec3, way: Vec3, side: Vec3, wide: f32, thick: f32, c: Rgb, tip: Rgb, m: u8) {
    let out = way.cross(side).norm() * thick;
    let at = |t: f32, s: f32| root + way * t + side * (s * wide * (t * 6.0).min(1.0) * (1.0 - t * t * 0.86));
    b.next();
    for i in 0..4 {
        let (t0, t1) = (i as f32 / 4.0, (i + 1) as f32 / 4.0);
        let c = c.mix(tip, t0);
        for s in [-1.0f32, 1.0] {
            for f in [-1.0f32, 1.0] {
                let q = [at(t0, 0.0) + out * f, at(t0, s), at(t1, s), at(t1, 0.0) + out * (f * (1.0 - t1 * 0.8))];
                facing(b, q, out * f, if s > 0.0 { c } else { c.lit(0.9) }, m);
            }
        }
    }
}
/// A face that looks the way it is told to, in whatever order its corners come.
fn facing(b: &mut Builder, q: [Vec3; 4], to: Vec3, c: Rgb, m: u8) {
    let n = (q[1] - q[0]).cross(q[2] - q[0]) + (q[2] - q[0]).cross(q[3] - q[0]);
    b.quad(if n.x * to.x + n.y * to.y + n.z * to.z >= 0.0 { q } else { [q[3], q[2], q[1], q[0]] }, c, m);
}
/// The ornament of a manner. It stands on the origin and reaches about as far as one upwards and half as far to the sides.
fn crest(b: &mut Builder, k: Motif, p: &Paint) {
    let around = |i: usize, n: usize, r: f32| { let a = i as f32 * TAU / n as f32; v3(a.sin() * r, 0., a.cos() * r) };
    let side = v3(1., 0., 0.);
    match k {
        Plain => {}
        Edge => {
            for i in 0..3 {
                let x = (i as f32 - 1.0) * 0.30;
                feather(b, v3(x, 0., 0.), v3(x * 0.5, 0.95 - x.abs() * 0.9, 0.), v3(0., 0., 1.), 0.16, 0.05, p.metal, p.edge, mat::METAL);
            }
            b.next().ball(v3(0., 0.05, 0.), v3(0.16, 0.14, 0.16), p.gem, mat::GLOW, 10);
        }
        Weight => {
            b.next().lathe(Vec3::ZERO, &[(0.0, -0.10), (0.50, -0.10), (0.54, 0.0), (0.42, 0.16), (0.0, 0.22)], 8, p.metal, mat::METAL);
            for i in 0..5 {
                let q = if i == 4 { Vec3::ZERO } else { around(i, 4, 0.34) };
                b.next().lathe(q + v3(0., 0.12, 0.), &[(0.17, 0.0), (0.13, 0.10), (0.0, if i == 4 { 0.62 } else { 0.38 })], 4, p.edge, mat::METAL);
            }
        }
        Wing => {
            for s in [-1.0f32, 1.0] {
                for i in 0..4 {
                    let t = i as f32 / 3.0;
                    feather(b, v3(s * 0.10, 0.05 + t * 0.10, 0.), v3(s * (0.75 - 0.42 * t), 0.35 + 0.62 * t, 0.), v3(0., 1., 0.) * (1.0 - t) + side * (t * s), 0.10, 0.025, p.metal, p.edge, mat::METAL);
                }
            }
            b.next().ball(v3(0., 0.08, 0.), v3(0.12, 0.14, 0.12), p.gem, mat::GLOW, 10);
        }
        Fur => {
            let mut r = Rng::new(7);
            for i in 0..26 {
                let q = around(i, 13, if i < 13 { 0.46 } else { 0.24 });
                let up = if i < 13 { 0.02 } else { 0.18 };
                curl(b, q * 0.8 + v3(0., up, 0.), q * (0.5 + 0.2 * r.f()) + v3(0., 0.16 + 0.12 * r.f(), 0.), v3(0., -0.30, 0.), 0.15, p.metal.lit(r.range(0.85, 1.1)), p.edge, mat::FUR);
            }
        }
        Flame => {
            let hot = hex(0xffe27a);
            for i in 0..8 {
                let q = if i == 7 { Vec3::ZERO } else { around(i, 7, 0.34) };
                let h = if i == 7 { 1.15 } else { 0.55 + 0.30 * ((i * 5) % 3) as f32 / 2.0 };
                let turn = v3(-q.z, 0., q.x);
                curl(b, q + v3(0., -0.04, 0.), q * 0.25 + turn * 0.55 + v3(0., h, 0.), q * -0.75 - turn * 0.6, 0.17, hot, p.glow, mat::GLOW);
            }
        }
        Ice => {
            for i in 0..7 {
                let q = if i == 6 { Vec3::ZERO } else { around(i, 6, 0.30) };
                let h = if i == 6 { 1.05 } else { 0.45 + 0.30 * ((i * 3) % 4) as f32 / 3.0 };
                let up = (q * 0.9 + Vec3::Y).norm();
                b.push(Mat4::trs(q * 0.7, Quat::between(Vec3::Y, up), Vec3::ONE));
                b.next().lathe(Vec3::ZERO, &[(0.0, -0.08), (0.13, 0.0), (0.17, h * 0.52), (0.0, h)], 5, if i % 2 == 0 { p.metal } else { p.edge }, mat::METAL);
                b.pop();
            }
            b.next().ball(v3(0., 0.14, 0.), Vec3::ONE * 0.24, p.glow, mat::GLOW, 8);
        }
        Bolt => {
            for i in 0..4 {
                let q = around(i, 4, 1.0);
                let l: Vec<(Vec3, f32, Rgb)> = (0..6).map(|j| {
                    let t = j as f32 / 5.0;
                    let zig = if j % 2 == 0 { 0.13 } else { -0.13 } * (1.0 - t * 0.6);
                    (q * (0.16 + 0.34 * (t * PI).sin()) + v3(-q.z, 0., q.x) * zig + v3(0., t * 1.0, 0.), 0.06 * (1.0 - t * 0.85), p.edge.mix(p.glow, t))
                }).collect();
                b.next().tube(&l, 5, mat::GLOW);
            }
            b.next().ball(v3(0., 0.30, 0.), Vec3::ONE * 0.17, p.glow, mat::GLOW, 10);
        }
        Venom => {
            for i in 0..6 {
                let q = around(i, 6, 0.34);
                curl(b, q * 0.6, q * 1.0 + v3(0., 0.55, 0.), q * -0.8 + v3(0., 0.25, 0.), 0.10, p.metal, p.metal.lit(0.6), mat::WOOD);
                b.next().lathe(q * 1.05 + v3(0., 0.12, 0.), &[(0.0, -0.10), (0.06, -0.04), (0.04, 0.03), (0.0, 0.12)], 7, p.glow, mat::GLOW);
            }
            b.next().ball(v3(0., 0.26, 0.), v3(0.20, 0.24, 0.20), p.glow, mat::GLOW, 10);
        }
        Thorn => {
            for i in 0..7 {
                let q = if i == 6 { Vec3::ZERO } else { around(i, 6, 0.32) };
                curl(b, q * 0.7, q * 1.2 + v3(0., if i == 6 { 1.0 } else { 0.50 }, 0.), q * -0.5 + v3(0., 0.18, 0.), 0.12, p.metal, p.edge, mat::METAL);
            }
            b.next().ball(v3(0., 0.10, 0.30), Vec3::ONE * 0.13, p.glow, mat::GLOW, 10);
        }
        Horn => {
            for s in [-1.0f32, 1.0] {
                curl(b, v3(s * 0.16, 0., 0.), v3(s * 0.62, 0.25, 0.), v3(s * -0.34, 0.85, 0.), 0.17, p.metal, p.edge, mat::ROCK);
                for i in 0..4 {
                    let t = 0.16 + i as f32 * 0.17;
                    let at = v3(s * 0.16, 0., 0.) + v3(s * 0.62, 0.25, 0.) * t + v3(s * -0.34, 0.85, 0.) * (t * t);
                    b.next().ball(at, v3(0.045, 0.05, 0.19 * (1.0 - t)), p.edge, mat::METAL, 6);
                }
                curl(b, v3(s * 0.20, 0.02, 0.10), v3(s * 0.34, -0.06, 0.30), v3(0., 0.26, 0.), 0.07, p.metal, p.edge, mat::ROCK);
            }
            b.next().ball(v3(0., 0.14, 0.), v3(0.24, 0.17, 0.17), p.metal, mat::ROCK, 10);
            b.next().ball(v3(0., 0.15, 0.10), v3(0.15, 0.10, 0.11), p.glow, mat::GLOW, 10);
            b.next().ball(v3(0., 0.15, 0.19), v3(0.035, 0.095, 0.03), hex(0x1a0a10), mat::PLAIN, 6);
        }
        Halo => {
            wings(b, p);
            b.next().ball(v3(0., 0.12, 0.), v3(0.15, 0.17, 0.12), p.edge, mat::METAL, 10);
            b.next().ball(v3(0., 0.12, 0.07), v3(0.09, 0.11, 0.08), p.glow, mat::GLOW, 10);
            ring(b, v3(0., 0.98, 0.), 0.30, 0.030, p.glow);
        }
    }
}
/// A pair of wings, spread: two rows of feathers, the long ones behind the short ones.
fn wings(b: &mut Builder, p: &Paint) {
    for s in [-1.0f32, 1.0] {
        for (row, far, wide) in [(0, 1.0, 0.150), (1, 0.62, 0.125)] {
            for i in 0..6 {
                let t = i as f32 / 5.0;
                let way = v3(s * (1.0 - 0.62 * t), 0.06 + 0.92 * t, -0.05) * (far * (0.82 + 0.22 * (t * PI).sin()));
                feather(b, v3(s * 0.10, 0.02 + 0.15 * t, 0.045 * row as f32 - 0.012 * i as f32), way, v3(-way.y, way.x, 0.).norm(), wide, 0.020, hex(0xf2ede2), if row == 0 { p.edge.mix(hex(0xf2ede2), 0.45) } else { hex(0xfffaf0) }, mat::GLOW);
            }
        }
    }
}
fn ring(b: &mut Builder, c: Vec3, r: f32, thick: f32, col: Rgb) {
    let l: Vec<(Vec3, f32, Rgb)> = (0..=28).map(|i| { let a = i as f32 * TAU / 28.0; (c + v3(a.sin() * r, 0., a.cos() * r), thick, col) }).collect();
    b.next().tube(&l, 6, mat::GLOW);
}

/// The outline of a blade at a point on its way from the guard, 0, to the point, 1: how far its middle lies to the side, and
/// how far it is from there to each edge.
fn outline(k: Motif, u: f32) -> [f32; 3] {
    let tip = |from: f32| ((1.0 - u) / (1.0 - from)).clamp(0.0, 1.0);
    let saw = |n: f32| { let q = (u * n).fract(); 1.0 - q };
    match k {
        // a long slender curve, ground on one side only
        Edge => [0.075 * u * u, 0.012 * tip(0.96), 0.022 * tip(0.90).sqrt()],
        // broad, and broadest near the end
        Weight => { let w = lerp(0.036, 0.058, ease(0.1, 0.8, u)) * tip(0.86).powf(0.8); [0.0, w * if (0.30..0.62).contains(&u) { 0.86 } else { 1.0 }, w] }
        Wing => [0.0, 0.021 * tip(0.70).powf(0.8), 0.021 * tip(0.70).powf(0.8)],
        // a flamberge
        Flame => { let w = 0.031 * tip(0.80).powf(0.8); [0.013 * (u * TAU * 3.0).sin() * (1.0 - u * 0.4) * (u * 8.0).min(1.0), w, w] }
        Ice => { let w = 0.034 * tip(0.62); [0.0, w * (0.72 + 0.5 * saw(4.0)), w * (0.72 + 0.5 * saw(5.0))] }
        Bolt => { let q = (u * 5.0).fract(); let z = if (u * 5.0) as i32 % 2 == 0 { q } else { 1.0 - q }; let w = 0.024 * tip(0.82); [0.062 * (z - 0.5) * (1.0 - u * 0.45) * (u * 7.0).min(1.0), w, w] }
        Venom => { let w = 0.029 * tip(0.78).powf(0.8); [0.018 * (u * PI).sin(), w * 0.8, w * (0.72 + 0.55 * saw(9.0))] }
        Thorn => { let w = 0.027 * tip(0.70).powf(0.7); [-0.030 * (u * PI).sin(), w * (1.0 + 0.8 * saw(3.0) * (1.0 - u)), w] }
        Horn => { let w = lerp(0.034, 0.050, ease(0.0, 0.3, u)) * tip(0.55).powf(0.75); [0.0, w * (0.70 + 0.55 * saw(6.0)), w * (0.70 + 0.55 * saw(6.0))] }
        Halo => { let w = lerp(0.022, 0.040, ease(0.02, 0.42, u)) * tip(0.42).powf(0.62); [0.0, w, w] }
        Plain | Fur => { let w = 0.030 * tip(0.92); [0.0, w, w] }
    }
}
/// A sword, for one hand or for two: how long it is from the grip is told by `reach`.
pub fn sword(n: usize) -> Builder {
    let (k, t) = (motif('w', n), arms::tier(n));
    let p = paint(arms::manner('w', n), t);
    let mut b = Builder::new();
    let wrap = match k { Halo => hex(0xe9dcc2), Horn | Thorn => hex(0x2a1620), Ice | Bolt => hex(0x2c3b58), _ => hex(0x3a2c36) };
    let gold = if matches!(k, Horn) { p.edge } else if matches!(k, Edge | Weight) { p.metal.lit(0.8) } else { p.edge };
    b.lathe(v3(0., -0.15, 0.), &[(0.0, 0.0), (0.0175, 0.0), (0.0195, 0.11), (0.0165, 0.26), (0.0, 0.26)], 10, wrap, mat::WOOD);
    for i in 0..7 {
        b.lathe(v3(0., -0.135 + i as f32 * 0.033, 0.), &[(0.017, 0.0), (0.0210, 0.005), (0.017, 0.010)], 10, wrap.lit(1.45), mat::CLOTH);
    }
    b.next().ball(v3(0., -0.172, 0.), v3(0.027, 0.029, 0.027), gold, mat::METAL, 10);
    b.next().ball(v3(0., -0.172, 0.021), v3(0.012, 0.014, 0.012), p.glow, mat::GLOW, 8);
    // the guard
    match k {
        Edge => { b.next().lathe(v3(0., 0.112, 0.), &[(0.0, 0.0), (0.052, 0.002), (0.056, 0.009), (0.052, 0.016), (0.0, 0.018)], 20, gold, mat::METAL); }
        Weight => {
            b.next().cube(v3(0., 0.120, 0.), v3(0.250, 0.040, 0.050), gold, mat::METAL);
            for s in [-1.0f32, 1.0] { b.next().cube(v3(s * 0.120, 0.120, 0.), v3(0.034, 0.066, 0.064), p.edge, mat::METAL); }
        }
        Horn | Halo | Wing => {
            b.next().bar(v3(-0.060, 0.115, 0.), v3(0.060, 0.115, 0.), 0.017, 0.017, 8, gold, mat::METAL);
            b.push(Mat4::trs(v3(0., 0.100, 0.), Quat::ID, Vec3::ONE * if k == Wing { 0.155 } else { 0.215 }));
            crest(&mut b, if k == Halo { Halo } else { k }, &p);
            b.pop();
        }
        _ => {
            b.next().bar(v3(-0.085, 0.118, 0.), v3(0.085, 0.118, 0.), 0.014, 0.014, 8, gold, mat::METAL);
            for s in [-1.0f32, 1.0] {
                b.push(Mat4::trs(v3(s * 0.080, 0.118, 0.), Quat::axis(v3(0., 0., 1.), -s * 1.05), Vec3::ONE * 0.082));
                crest(&mut b, k, &p);
                b.pop();
            }
        }
    }
    b.next().ball(v3(0., 0.120, 0.), v3(0.024, 0.026, 0.024), p.gem, mat::METAL, 10);
    // and the blade
    let (y0, y1, thick) = (0.132, 1.02 + 0.006 * t as f32, 0.0095);
    let steps = 60;
    let at = |i: usize| { let u = i as f32 / steps as f32; (lerp(y0, y1, u), outline(k, u), ((1.0 - u) * 7.0).min(1.0)) };
    b.next();
    for i in 0..steps {
        let ((a, p0, s0), (e, p1, s1)) = (at(i), at(i + 1));
        for f in [-1.0f32, 1.0] {
            let to = v3(0., 0., f);
            for side in [-1.0f32, 1.0] {
                let wide = |q: &[f32; 3]| if side < 0.0 { q[1] } else { q[2] };
                // from the ridge to where it begins to be ground, and from there to the edge
                let row = |y: f32, q: &[f32; 3], s: f32| [v3(q[0], y, thick * s * f), v3(q[0] + side * wide(q) * 0.66, y, thick * 0.55 * s * f), v3(q[0] + side * wide(q), y, 0.)];
                let (l, m) = (row(a, &p0, s0), row(e, &p1, s1));
                let shade = if side > 0.0 { 1.0 } else { 0.88 };
                facing(&mut b, [l[0], l[1], m[1], m[0]], to, p.metal.lit(shade), if k == Horn { mat::ROCK } else { mat::METAL });
                facing(&mut b, [l[1], l[2], m[2], m[1]], to, p.edge.lit(shade), mat::METAL);
            }
            // what glows in the fuller, or the hollow of a light one
            let u = i as f32 / steps as f32;
            let (lit, w) = match k {
                Edge | Weight | Plain | Fur => (None, 0.0),
                Wing => (Some((p.metal.lit(0.35), mat::PLAIN)), 0.0055),
                Horn => (Some((p.glow, mat::GLOW)), 0.004 + 0.007 * ((u * 23.0).sin() * (u * 9.0).cos()).abs()),
                Halo => (Some((p.glow, mat::GLOW)), 0.0042),
                _ => (Some((p.glow, mat::GLOW)), 0.0036),
            };
            if let Some((c, m)) = lit.filter(|_| (0.04..if k == Wing { 0.62 } else { 0.84 }).contains(&u)) {
                let z = |s: f32| (thick * s + 0.0007) * f;
                facing(&mut b, [v3(p0[0] - w, a, z(s0)), v3(p0[0] + w, a, z(s0)), v3(p1[0] + w, e, z(s1)), v3(p1[0] - w, e, z(s1))], to, c, m);
            }
        }
    }
    if k == Halo { ring(&mut b, v3(0., 0.30, 0.), 0.062, 0.0045, p.glow); }
    if k == Venom {
        for i in 0..4 { b.next().lathe(v3(0.040, 0.36 + i as f32 * 0.15, 0.), &[(0.0, -0.020), (0.0075, -0.010), (0.005, 0.0), (0.0, 0.014)], 7, p.glow, mat::GLOW); }
    }
    b
}
/// How long a sword is from its grip, and how far its edge is from its middle.
pub fn reach(n: usize) -> (f32, f32) {
    let k = motif('w', n);
    (1.02 + 0.006 * arms::tier(n) as f32, (8..60).map(|i| { let q = outline(k, i as f32 / 60.0); q[0].abs() + q[1].max(q[2]) }).fold(0.02, f32::max))
}
/// What comes on top of the head of a hammer or of a staff, or on the neck of a flask.
pub fn ornament(n: usize) -> Builder {
    let mut b = Builder::new();
    crest(&mut b, motif('w', n), &paint(arms::manner('w', n), arms::tier(n)));
    b
}
/// The stave of a bow. The arrow goes towards +z.
pub fn bow(n: usize) -> Builder {
    let (k, t) = (motif('w', n), arms::tier(n));
    let p = paint(arms::manner('w', n), t);
    let mut b = Builder::new();
    let (wood, trim) = match k { Horn => (p.metal, p.edge), Halo => (p.metal, p.edge), Ice => (p.metal, p.edge), _ => (p.metal.mix(hex(0x56372e), 0.55), p.metal) };
    let stuff = match k { Horn => mat::ROCK, Ice | Bolt | Edge | Weight => mat::METAL, _ => mat::WOOD };
    b.bar(v3(0., -0.09, 0.), v3(0., 0.09, 0.), 0.017, 0.017, 12, hex(0x35241f), mat::WOOD);
    let heavy = match k { Weight | Horn => 1.35, Wing | Edge => 0.82, _ => 1.0 };
    for side in [-1.0f32, 1.0] {
        let at = |t: f32| v3(if k == Bolt { 0.012 * (t * 20.0).sin() } else { 0.0 }, side * (0.075 + 0.605 * t), 0.034 * (t * PI).sin() - 0.20 * t * t + 0.045 * ease(0.82, 1., t));
        let line: Vec<_> = (0..=24).map(|j| { let t = j as f32 / 24.; (at(t), (0.021 - 0.014 * t) * heavy, if j < 2 || j >= 22 || j % 8 == 0 { trim } else { wood }) }).collect();
        b.next().tube(&line, 10, stuff);
        // what glows in it runs along its back
        if p.glow != p.gem {
            let line: Vec<_> = (2..=20).map(|j| { let t = j as f32 / 24.; (at(t) + v3(0., 0., (0.019 - 0.013 * t) * heavy), 0.0042, p.glow) }).collect();
            b.next().tube(&line, 5, mat::GLOW);
        }
        for (t, size) in [(0.42, 0.062), (0.90, 0.052)] {
            b.push(Mat4::trs(at(t) + v3(0., 0., 0.006), Quat::axis(v3(1., 0., 0.), PI * 0.5 - side * 0.55), Vec3::ONE * size));
            crest(&mut b, if matches!(k, Halo) { Wing } else { k }, &p);
            b.pop();
        }
    }
    b.push(Mat4::trs(v3(0., 0., 0.014), Quat::axis(v3(1., 0., 0.), PI * 0.5), Vec3::ONE * if matches!(k, Horn | Halo) { 0.15 } else { 0.075 }));
    crest(&mut b, k, &p);
    b.pop();
    b
}
/// What sits on a shoulder, outside of the plates that are there already.
pub fn shoulder(n: usize) -> Builder {
    let k = motif('a', n);
    let p = paint(arms::manner('a', n), arms::tier(n));
    let mut b = Builder::new();
    if k != Plain {
        b.lathe(Vec3::ZERO, &[(0.0, -0.10), (0.46, -0.08), (0.52, -0.02), (0.36, 0.05), (0.0, 0.08)], 16, p.metal, mat::METAL);
        if k == Halo {
            // turned so that they lie back over the shoulder
            b.push(Mat4::trs(v3(0., 0.02, 0.), Quat::axis(Vec3::Y, PI * 0.5), Vec3::ONE * 1.15));
            wings(&mut b, &p);
            b.pop();
            b.next().ball(v3(0., 0.12, 0.), v3(0.20, 0.17, 0.20), p.edge, mat::METAL, 12);
        } else { crest(&mut b, k, &p); }
    }
    b
}

#[cfg(test)]
mod told {
    use super::*;
    /// Whatever is held is held where the hand is, and no longer or wider than it says.
    #[test]
    fn everything_has_a_grip_and_a_point() {
        for m in 1..BLADES.len() {
            for t in [arms::BLADES[m].from, 13] {
                let n = arms::number(t, m);
                assert!(arms::known('w', n));
                let (long, wide) = reach(n);
                for (what, b) in [("sword", sword(n)), ("bow", bow(n)), ("crest", ornament(n))] {
                    assert!(!b.idx.is_empty() && b.idx.iter().all(|i| (*i as usize) < b.verts.len()) && b.verts.iter().all(|v| v.pos.len().is_finite()), "{what} {n}");
                    assert!(b.idx.len() / 3 < 14000, "{what} {n}: {} triangles", b.idx.len() / 3);
                    let near = |a: f32, e: f32| b.verts.iter().filter(move |v| v.pos.y > a && v.pos.y < e).map(|v| v.pos);
                    if what == "sword" {
                        assert!(near(-0.10, 0.06).all(|p| p.flat() < 0.034), "one cannot close a hand around {n}");
                        assert!(b.verts.iter().all(|v| v.pos.y < long + 0.01) && near(long - 0.03, long + 0.01).count() > 0);
                        assert!(near(0.5, 1.2).all(|p| p.x.abs() < wide + 0.012), "{n} is wider than {wide}");
                    }
                    if what == "bow" { assert!(near(-0.06, 0.06).filter(|p| p.z < -0.01).all(|p| p.flat() < 0.05), "{n} is in the way of the hand"); }
                }
            }
        }
        for m in 1..PLATES.len() { assert!(!shoulder(arms::number(13, m)).idx.is_empty()); }
        assert_eq!((BLADES.len(), PLATES.len()), (arms::BLADES.len(), arms::PLATES.len()));
    }
}
