//! Paints the face. Six expressions lie side by side in one picture.

use super::body::Race;
use ink::paint::*;
use ink::*;

pub const CALM: usize = 0;
pub const SHUT: usize = 1;
pub const TALK: usize = 2;
pub const GLAD: usize = 3;
pub const ANGRY: usize = 4;
pub const PAIN: usize = 5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Paint {
    pub female: bool,
    pub race: Race,
    pub skin: Rgb,
    pub iris: Rgb,
    pub brow: Rgb,
    pub lips: f32,
    /// Size and tilt of the eyes, height of the brows, width of the mouth. 0.5 is the middle.
    pub eyes: f32,
    pub tilt: f32,
    pub brows: f32,
    pub mouth: f32,
    pub scar: bool,
    pub makeup: bool,
    /// Lines that glow under the eyes of a demon. Black for none.
    pub mark: Rgb,
    /// Millimetres outwards and upwards from where eyes and mouth usually are.
    pub gap: f32,
    pub eye_y: f32,
    pub mouth_y: f32,
    pub muzzle: bool,
}
const INK: Rgb = hex(0x2a1a28);

/// Scale and offset that pick out one expression.
pub fn mood(i: usize) -> [f32; 4] {
    [1.0 / 3.0, 0.5, (i % 3) as f32 / 3.0, (i / 3) as f32 * 0.5]
}
pub fn face(p: &Paint, s: usize) -> gl::Texture {
    let mut px = vec![0u8; s * s * 6 * 4];
    let parts: Vec<Vec<u8>> = std::thread::scope(|t| (0..6).map(|i| t.spawn(move || one(p, s, i))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    for (i, q) in parts.iter().enumerate() {
        for y in 0..s {
            let to = ((i / 3 * s + y) * s * 3 + i % 3 * s) * 4;
            px[to..to + s * 4].copy_from_slice(&q[y * s * 4..(y + 1) * s * 4]);
        }
    }
    gl::Texture::new(s as u32 * 3, s as u32 * 2, gl::Kind::Rgba8, Some(&px), true, true)
}
/// Drawn in millimetres on the head, the middle of the face at zero and y downwards.
fn one(p: &Paint, s: usize, mood: usize) -> Vec<u8> {
    let mut c = Canvas::new(s, s);
    let k = s as f32 / 170.0;
    let mid = s as f32 / 2.0;
    let (f, beast) = (p.female, matches!(p.race, Race::Orc | Race::Goblin));
    c.scale = [k, k];
    c.origin = [mid, mid];
    // everything lies on a clear film of skin, so that soft edges do not go dark
    c.px.chunks_mut(4).for_each(|q| q.copy_from_slice(&[p.skin.0, p.skin.1, p.skin.2, 0]));
    let warm = p.skin.mix(hex(0xf0605a), 0.55);
    let low = p.skin.mix(hex(0x8a3f48), 0.42);
    let soft = |x: f32, y: f32, rx: f32, ry: f32, col: Rgb, a: f32| Fill::Radial([x, y], [rx, ry], vec![(0.0, col, a), (0.45, col, a * 0.6), (1.0, col, 0.0)]);
    let lash = p.brow.mix(INK, 0.80);
    let size = (0.90 + p.eyes * 0.20) * if f { 1.30 } else { 1.20 };
    let ex = if f { 34.5 } else { 33.5 } + p.gap;
    let ey = if f { 12.5 } else { 11.0 } - p.eye_y;
    for side in [-1.0f32, 1.0] {
        c.scale = [k * side, k];
        c.origin = [mid, mid];
        if !beast {
            let a = if f { 0.30 } else { 0.10 } + if mood == GLAD { 0.12 } else { 0.0 };
            c.fill(&ellipse(41.0, 33.0, 20.0, 12.0), soft(41.0, 33.0, 20.0, 12.0, warm, a));
        }
        // the hollow around the eye
        c.fill(&ellipse(ex - 2.0, ey - 8.0, 25.0, 13.0), soft(ex - 2.0, ey - 8.0, 25.0, 13.0, low, if f { 0.20 } else { 0.26 }));
        if p.makeup {
            // shadow over the lid, stronger outwards
            c.fill(&ellipse(ex + 3.0, ey - 11.0, 20.0, 10.0), soft(ex + 3.0, ey - 11.0, 20.0, 10.0, p.skin.mix(hex(0x8a2f5a), 0.75), 0.85));
        }
        if p.mark != hex(0) {
            // embers that shine through the skin
            for (x, l, w) in [(ex + 6.0, 24.0, 2.6), (ex - 5.0, 15.0, 2.0)] {
                let y = ey + 17.0;
                let claw = |w: f32| [To(x - w, y), Quad(x, y - 1.8, x + w, y - 0.8), Quad(x + w * 0.6, y + l * 0.55, x - 1.5, y + l), Quad(x - w * 0.8, y + l * 0.5, x - w, y)];
                c.fill(&claw(w * 1.7), Fill::Flat(p.mark, 0.28));
                c.fill(&claw(w), Fill::Flat(p.mark, 0.95));
                c.fill(&claw(w * 0.45), Fill::Flat(p.mark.mix(hex(0xffffff), 0.6), 0.9));
            }
        }
        c.scale = [k * side * size, k * size];
        c.origin = [mid + side * ex * k, mid + ey * k];
        eye(&mut c, p, mood, lash, low);
        c.scale = [k * side, k];
        c.origin = [mid, mid];
        // brow
        let by = ey - if f { 25.5 } else { 19.0 } - (p.brows - 0.5) * 6.0;
        let (a, b, d) = match mood {
            ANGRY => (5.5, 2.5, -1.0),
            PAIN => (-3.5, -1.0, 2.0),
            GLAD | TALK => (-1.0, -1.8, -0.5),
            _ => (0.0, 0.0, 0.0),
        };
        let w = if f { 2.5 } else { 4.4 };
        let col = if beast { INK } else { p.brow.mix(INK, 0.35) };
        c.stroke(&[To(ex - 19.0, by + 2.0 + a), Cubic(ex - 9.0, by - 2.5 + b, ex + 5.0, by - 4.5 + b, ex + 17.0, by + 2.0 + d)], w, 0.25, Fill::Flat(col, 0.92));
    }
    c.scale = [k, k];
    c.origin = [mid, mid];
    if p.muzzle {
        snout(&mut c, p, mood);
        return c.px;
    }
    // under the nose
    c.fill(&ellipse(0.0, 45.5, 6.5, 2.4), soft(0.0, 45.5, 6.5, 2.4, low, 0.65));
    if beast {
        for s in [-1.0, 1.0] {
            c.fill(&ellipse(s * 6.0, 43.0, 2.6, 1.8), Fill::Flat(p.skin.mix(INK, 0.7), 0.8));
        }
    }
    let my = 68.2 - p.mouth_y;
    let mw = (if f { 10.5 } else { 13.5 }) * (0.85 + p.mouth * 0.30) * if beast { 1.5 } else { 1.0 };
    let line = p.skin.mix(hex(0x6e2333), 0.78);
    let lip = p.skin.mix(hex(0xd4495c), 0.30 + p.lips * 0.5 + if p.makeup { 0.22 } else { 0.0 });
    match mood {
        TALK | PAIN => {
            let h = if mood == TALK { 7.5 } else { 4.5 };
            let w = mw * 0.78;
            let shape = [To(-w, my - 0.5), Cubic(-w * 0.4, my - 2.2, w * 0.4, my - 2.2, w, my - 0.5), Cubic(w * 0.7, my + h, -w * 0.7, my + h, -w, my - 0.5)];
            c.fill(&shape, Fill::Flat(hex(0x7a2433), 1.0));
            c.clip(&shape);
            c.fill(&ellipse(0.0, my + h * 0.95, w * 0.62, h * 0.5), Fill::Flat(hex(0xe0707c), 1.0));
            c.fill(&[To(-w, my - 3.0), Line(w, my - 3.0), Line(w, my + 0.6), Line(-w, my + 0.6)], Fill::Flat(hex(0xfffaf4), 1.0));
            c.unclip();
            c.stroke(&[To(-w - 0.6, my - 0.6), Cubic(-w * 0.4, my - 2.4, w * 0.4, my - 2.4, w + 0.6, my - 0.6)], 0.95, 0.5, Fill::Flat(line, 1.0));
        }
        _ => {
            let up = match mood {
                GLAD => 2.6,
                ANGRY => -1.6,
                _ if f => 1.0,
                _ => 0.3,
            };
            if f || beast {
                c.fill(&[To(-mw * 0.80, my), Cubic(-mw * 0.45, my - 2.5, -mw * 0.16, my - 3.4, 0.0, my - 2.5), Cubic(mw * 0.16, my - 3.4, mw * 0.45, my - 2.5, mw * 0.80, my), Cubic(mw * 0.35, my + 0.8, -mw * 0.35, my + 0.8, -mw * 0.80, my)], Fill::Flat(lip, 0.42 + p.lips * 0.4));
                c.fill(&[To(-mw * 0.66, my + 0.6), Cubic(-mw * 0.35, my + 1.0, mw * 0.35, my + 1.0, mw * 0.66, my + 0.6), Cubic(mw * 0.36, my + 5.2, -mw * 0.36, my + 5.2, -mw * 0.66, my + 0.6)], Fill::Flat(lip, 0.40 + p.lips * 0.4));
                c.fill(&ellipse(0.0, my + 2.6, 3.0, 0.8), Fill::Flat(hex(0xffffff), 0.22));
            } else {
                c.fill(&ellipse(0.0, my + 6.0, 7.0, 1.8), soft(0.0, my + 6.0, 7.0, 1.8, low, 0.6));
            }
            c.stroke(&[To(-mw, my - up), Cubic(-mw * 0.45, my + up * 0.7, mw * 0.45, my + up * 0.7, mw, my - up)], 1.15, 0.30, Fill::Flat(line, 1.0));
        }
    }
    if p.race == Race::Orc {
        for s in [-1.0, 1.0] {
            c.fill(&[To(s * mw * 0.62, my + 1.5), Quad(s * mw * 0.60, my - 7.0, s * mw * 0.72, my - 9.5), Quad(s * mw * 0.92, my - 5.0, s * mw * 0.88, my + 1.5)], Fill::Linear([0.0, my - 9.0], [0.0, my + 2.0], vec![(0.0, hex(0xfff8e6), 1.0), (1.0, hex(0xd8c79c), 1.0)]));
        }
    }
    if p.scar {
        c.stroke(&[To(22.0, -26.0), Quad(30.0, 0.0, 28.0, 34.0)], 1.9, 0.3, Fill::Flat(p.skin.mix(hex(0xb04a50), 0.65), 0.9));
    }
    c.px
}
/// Nose, mouth and whiskers of an animal.
fn snout(c: &mut Canvas, p: &Paint, mood: usize) {
    let pale = p.skin.mix(hex(0xfff6ea), 0.62);
    let dark = p.skin.mix(INK, 0.80);
    c.fill(&ellipse(0.0, 63.0, 27.0, 21.0), Fill::Radial([0.0, 63.0], [27.0, 21.0], vec![(0.0, pale, 1.0), (0.62, pale, 0.9), (1.0, pale, 0.0)]));
    c.fill(&[To(-10.5, 39.0), Quad(0.0, 34.5, 10.5, 39.0), Quad(9.0, 46.0, 0.0, 49.5), Quad(-9.0, 46.0, -10.5, 39.0)], Fill::Flat(p.skin.mix(hex(0x3a2028), 0.88), 1.0));
    c.fill(&ellipse(-3.5, 39.6, 3.4, 1.3), Fill::Flat(hex(0xffffff), 0.45));
    let up = match mood {
        GLAD => 3.4,
        ANGRY | PAIN => -1.5,
        _ => 1.4,
    };
    if matches!(mood, TALK | PAIN | ANGRY) {
        c.fill(&[To(-13.0, 61.0), Quad(0.0, 57.0, 13.0, 61.0), Quad(8.0, 73.0, 0.0, 73.5), Quad(-8.0, 73.0, -13.0, 61.0)], Fill::Flat(hex(0x7a2433), 1.0));
        c.fill(&ellipse(0.0, 70.0, 6.0, 3.0), Fill::Flat(hex(0xe0707c), 1.0));
        for s in [-1.0, 1.0] {
            c.fill(&[To(s * 10.0, 59.6), Line(s * 5.6, 58.6), Line(s * 7.6, 66.0)], Fill::Flat(hex(0xfffaf0), 1.0));
        }
    }
    c.stroke(&[To(0.0, 49.0), Line(0.0, 57.5)], 1.5, 0.6, Fill::Flat(dark, 1.0));
    for s in [-1.0f32, 1.0] {
        c.stroke(&[To(0.0, 57.0), Cubic(s * 5.0, 62.5, s * 11.0, 62.5, s * 17.0, 60.0 - up)], 1.6, 0.3, Fill::Flat(dark, 1.0));
        for i in 0..3 {
            let y = 53.0 + i as f32 * 4.6;
            c.fill(&ellipse(s * (13.0 + i as f32), y, 0.9, 0.9), Fill::Flat(dark, 0.8));
            c.stroke(&[To(s * 18.0, y), Quad(s * 34.0, y - 3.0 + i as f32 * 2.0, s * 52.0, y - 4.0 + i as f32 * 5.0)], 0.7, 0.1, Fill::Flat(hex(0xfffaf0), 0.85));
        }
    }
}
/// One eye, x growing outwards.
fn eye(c: &mut Canvas, p: &Paint, mood: usize, lash: Rgb, low: Rgb) {
    let f = p.female;
    let t = (p.tilt - 0.5) * 5.0;
    // corners and the heights of the lids
    let (w, up, down) = if f { (13.5, 11.8, 9.2) } else { (13.0, 7.6, 5.8) };
    let inner = (-w, 3.4 + t * 0.4);
    let outer = (w + 0.6, -0.8 - t);
    let (up, down) = match mood {
        ANGRY => (up * 0.80, down * 0.85),
        PAIN => (up * 0.66, down * 0.9),
        _ => (up, down),
    };
    if mood == SHUT || mood == GLAD {
        // shut looks down, glad curves up
        let y = if mood == GLAD { -up * 0.75 } else { down * 0.85 };
        let b = if mood == GLAD { 4.0 } else { 1.5 };
        let base = [To(inner.0, b), Cubic(-w * 0.5, b + y * 1.15, w * 0.45, b + y * 1.15, outer.0, b - 0.6)];
        c.stroke(&base, if f { 2.6 } else { 2.2 }, 0.30, Fill::Flat(lash, 1.0));
        if f {
            for (x, y0, a, l) in [(11.0, 1.4, 0.5, 4.2), (8.0, 3.2, 0.85, 3.6)] {
                let s = if mood == GLAD { -0.6 } else { 1.0 };
                c.stroke(&[To(x, b + y0 * s), Line(x + l * (a as f32).cos(), b + y0 * s + l * (a as f32).sin() * s)], 1.1, 0.2, Fill::Flat(lash, 1.0));
            }
        }
        return;
    }
    let brow_in = if mood == ANGRY { 2.6 } else { 0.0 };
    let top = [Cubic(-w * 0.80, -up * 0.66 + brow_in, -w * 0.38, -up + brow_in * 0.5, 0.0, -up), Cubic(w * 0.45, -up, w * 0.86, -up * 0.56 - t * 0.5, outer.0, outer.1)];
    let bottom = [Cubic(w * 0.92, down * 0.62 - t * 0.3, w * 0.52, down, w * 0.08, down), Cubic(-w * 0.42, down, -w * 0.82, down * 0.72, inner.0, inner.1)];
    let shape = [To(inner.0, inner.1), top[0], top[1], bottom[0], bottom[1]];
    let white = if p.race == Race::Goblin { hex(0xf4e9a8) } else { hex(0xfffdfb) };
    c.fill(&shape, Fill::Linear([0.0, -up], [0.0, down], vec![(0.0, hex(0xb9b3cf), 1.0), (0.42, white, 1.0), (1.0, white, 1.0)]));
    c.clip(&shape);
    let (rx, ry) = if f { (8.7, 11.0) } else { (6.6, 7.7) };
    let iy = if f { -0.8 } else { -0.7 };
    let dark = p.iris.mix(hex(0x12081e), 0.68);
    let light = p.iris.mix(hex(0xffffff), 0.42);
    c.fill(&ellipse(0.0, iy, rx + 0.5, ry + 0.5), Fill::Flat(dark.mix(INK, 0.4), 1.0));
    c.fill(&ellipse(0.0, iy, rx - 0.5, ry - 0.5), Fill::Linear([0.0, iy - ry], [0.0, iy + ry], vec![(0.0, dark, 1.0), (0.42, p.iris.mix(dark, 0.25), 1.0), (0.75, p.iris.mix(light, 0.35), 1.0), (1.0, light, 1.0)]));
    // streaks out from the pupil
    for i in 0..18 {
        let a = i as f32 / 18.0 * TAU + 0.2;
        let (s, q) = a.sin_cos();
        let (r0, r1) = (0.50, 0.86);
        c.stroke(&[To(q * rx * r0, iy + s * ry * r0), Line(q * rx * r1, iy + s * ry * r1)], 0.7, 0.1, Fill::Flat(if i % 2 == 0 { light } else { dark }, 0.32));
    }
    c.fill(&ellipse(0.0, iy + ry * 0.60, rx * 0.66, ry * 0.34), Fill::Radial([0.0, iy + ry * 0.60], [rx * 0.66, ry * 0.34], vec![(0.0, light.mix(hex(0xffffff), 0.35), 0.85), (1.0, light, 0.0)]));
    let slit = matches!(p.race, Race::Goblin | Race::Demon | Race::Beast);
    c.fill(&ellipse(0.0, iy - 0.2, if slit { 1.6 } else { rx * 0.40 }, ry * 0.44), Fill::Radial([0.0, iy], [rx * 0.40, ry * 0.44], vec![(0.0, hex(0x0c0614), 1.0), (0.8, hex(0x0c0614), 1.0), (1.0, dark, 0.9)]));
    // shade of the lid
    c.fill(&[To(-w - 2.0, -up - 2.0), Line(w + 2.0, -up - 2.0), Line(w + 2.0, -up * 0.42), Quad(0.0, -up * 0.62, -w - 2.0, -up * 0.30)], Fill::Linear([0.0, -up], [0.0, -up * 0.40], vec![(0.0, hex(0x2a1838), 0.55), (1.0, hex(0x2a1838), 0.12)]));
    let g = if f { 1.0 } else { 0.62 };
    c.fill(&ellipse(-3.2 * g, iy - 4.6 * g, 2.9 * g, 3.5 * g), Fill::Flat(hex(0xffffff), 1.0));
    c.fill(&ellipse(3.5 * g, iy + 5.2 * g, 1.6 * g, 1.9 * g), Fill::Flat(hex(0xffffff), 0.85));
    c.unclip();
    // the upper lid: a line that swells outwards and ends in a small wing
    let (thick, wing) = if f { (2.9, 5.2) } else { (1.9, 1.6) };
    let lid = [
        To(inner.0 - 0.8, inner.1 + 0.8),
        Cubic(-w * 0.86, -up * 0.72 + brow_in, -w * 0.42, -up - thick * 0.70 + brow_in * 0.5, 0.0, -up - thick * 0.72),
        Cubic(w * 0.52, -up - thick * 0.80, w * 0.94, -up * 0.66 - thick * 0.4 - t * 0.5, outer.0 + 1.0, outer.1 - thick * 0.9),
        Quad(outer.0 + wing * 0.6, outer.1 - thick * 0.7, outer.0 + wing, outer.1 - thick * 1.6 - t * 0.3),
        Quad(outer.0 + wing * 0.6, outer.1 + 0.8, outer.0 - 0.6, outer.1 + 1.6),
        Cubic(w * 0.80, -up * 0.42 - t * 0.5, w * 0.42, -up + thick * 0.34, 0.0, -up + thick * 0.30),
        Cubic(-w * 0.36, -up + thick * 0.32 + brow_in * 0.5, -w * 0.76, -up * 0.58 + brow_in, inner.0 + 0.4, inner.1 + 0.2),
    ];
    c.fill(&lid, Fill::Flat(lash, 1.0));
    if f {
        c.stroke(&[To(outer.0 - 1.5, outer.1 - 1.6), Quad(outer.0 + 2.4, outer.1 - 2.6, outer.0 + 3.8, outer.1 - 6.2)], 1.5, 0.15, Fill::Flat(lash, 1.0));
        // lower lashes
        c.stroke(&[To(outer.0 - 0.8, outer.1 + 2.2), Quad(w * 0.80, down * 0.72, w * 0.36, down + 0.3)], 1.0, 0.25, Fill::Flat(lash, 0.85));
        c.stroke(&[To(w * 0.78, down * 0.58), Line(w * 0.98, down * 0.86)], 0.8, 0.2, Fill::Flat(lash, 0.8));
        c.stroke(&[To(w * 0.55, down * 0.84), Line(w * 0.70, down * 1.12)], 0.8, 0.2, Fill::Flat(lash, 0.8));
    } else {
        c.stroke(&[To(w * 0.9, down * 0.55), Quad(w * 0.5, down + 0.2, -w * 0.3, down + 0.2)], 0.8, 0.2, Fill::Flat(low.mix(INK, 0.45), 0.8));
    }
    c.stroke(&[To(-w * 0.70, -up * 0.98 - 1.2 + brow_in), Cubic(-w * 0.3, -up - 5.0, w * 0.5, -up - 4.6, w * 0.98, -up * 0.72 - 2.6)], 0.85, 0.15, Fill::Flat(low.mix(INK, 0.25), 0.75));
}
