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
    pub nose_y: f32,
    pub muzzle: bool,
    /// Which beard there is. See `hair::BEARDS`.
    pub beard: u8,
}
const INK: Rgb = hex(0x2a1a28);
impl Paint {
    /// Where the eyes are, in millimetres from the middle of the face, and how large.
    fn eyes_at(&self) -> ([f32; 2], f32) {
        let f = self.female;
        let hewn = if self.race != Race::Dwarf { 0.0 } else if f { 0.5 } else { 1.0 };
        let size = (0.84 + self.eyes * 0.31) * if f { 1.49 } else { 1.45 } * (1.0 - 0.08 * hewn);
        ([if f { 32.0 } else { 31.6 } + self.gap, if f { 21.5 } else { 18.5 } - self.eye_y], size)
    }
    /// The same as parts of the picture, with how wide and high they are: what can move when somebody looks aside.
    pub fn eyes_in(&self) -> [f32; 4] {
        let ([x, y], size) = self.eyes_at();
        let (w, h) = if self.female { (16.4, 10.0) } else { (15.4, 7.3) };
        [x, y - size, w * size, h * size].map(|v| v / 170.0)
    }
}
impl Paint {
    /// Where the mouth is, in millimetres down from the middle of the face.
    fn mouth_at(&self) -> f32 {
        (if matches!(self.race, Race::Orc | Race::Goblin) { 68.2 } else if self.female { 61.0 } else { 65.8 }) - self.mouth_y
    }
    /// The same as a part of the picture, with half of how wide and how high everything is that moves when somebody speaks.
    pub fn mouth_in(&self) -> [f32; 3] {
        let y = if self.muzzle { 60.0 - self.mouth_y * 0.60 } else { self.mouth_at() };
        [0.5 + y / 170.0, 34.0 / 170.0, if self.muzzle { 21.0 } else { 19.5 } / 170.0]
    }
}
/// How far the eyes can turn, in radians, and how far that moves them in the picture.
pub const TURNS: [f32; 2] = [0.38, 0.26];
pub fn gaze(look: [f32; 2], eyes: [f32; 4]) -> [f32; 2] {
    let k = |i: usize, far: f32| (look[i] / TURNS[i]).clamp(-1.0, 1.0) * far * eyes[2 + i];
    [k(0, 0.32), k(1, 0.24)]
}

/// How fair skin is: 0 for the darkest there is and 1 for everybody pale.
pub fn fairness(c: Rgb) -> f32 {
    ease(0.22, 0.62, (0.30 * c.0 as f32 + 0.59 * c.1 as f32 + 0.11 * c.2 as f32) / 255.0)
}
/// Scale and offset that pick out one expression.
pub fn mood(i: usize) -> [f32; 4] {
    [1.0 / 3.0, 0.5, (i % 3) as f32 / 3.0, (i / 3) as f32 * 0.5]
}
pub fn pixels(p: &Paint, s: usize, hands: usize) -> Vec<u8> {
    let mut px = vec![0u8; s * s * 6 * 4];
    // The studio already has a worker pool. A crowd is painted one expression at a time instead of starting six more
    // threads and retaining six copies. Only whoever stands before the mirror waits for theirs.
    let mut done: Vec<_> = if hands == 1 { Vec::new() } else {
        std::thread::scope(|t| {
            let l: Vec<_> = (0..6).map(|i| t.spawn(move || {
                ink::platform::give_way();
                one(p, s, i)
            })).collect();
            l.into_iter().map(|h| h.join().unwrap()).collect()
        })
    };
    for i in 0..6 {
        let q = if hands == 1 { one(p, s, i) } else { std::mem::take(&mut done[i]) };
        for y in 0..s {
            let to = ((i / 3 * s + y) * s * 3 + i % 3 * s) * 4;
            px[to..to + s * 4].copy_from_slice(&q[y * s * 4..(y + 1) * s * 4]);
        }
    }
    px
}
pub fn upload(px: &[u8], s: usize) -> gl::Texture {
    gl::Texture::new(s as u32 * 3, s as u32 * 2, gl::Kind::Rgba8, Some(px), true, true)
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
    // blood shows through fair skin, and dark skin gets its shape from light and shade of its own colour
    let fair = fairness(p.skin);
    let warm = p.skin.mix(hex(0xf0605a), lerp(0.16, 0.55, fair));
    let low = p.skin.mix(hex(0x8a3f48), 0.42).mix(p.skin.lit(0.66), 1.0 - fair);
    let soft = |x: f32, y: f32, rx: f32, ry: f32, col: Rgb, a: f32| Fill::Radial([x, y], [rx, ry], vec![(0.0, col, a), (0.45, col, a * 0.6), (1.0, col, 0.0)]);
    let lash = p.brow.mix(INK, 0.80);
    let hewn = if p.race != Race::Dwarf { 0.0 } else if f { 0.5 } else { 1.0 };
    let ([ex, ey], size) = p.eyes_at();
    for side in [-1.0f32, 1.0] {
        c.scale = [k * side, k];
        c.origin = [mid, mid];
        if !beast {
            let a = if f { 0.43 } else { 0.15 + 0.22 * hewn } + if mood == GLAD { 0.12 } else { 0.0 };
            c.fill(&ellipse(43.0, 43.5, 18.0, 8.5), soft(43.0, 43.5, 18.0, 8.5, warm, a));
            if f {
                for i in 0..3 {
                    let x = 37.0 + i as f32 * 4.6;
                    c.stroke(&[To(x + 1.4, 42.0), Line(x - 1.0, 45.6)], 0.8, 0.1, Fill::Flat(warm, a * 0.9));
                }
            }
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
        let by = ey - if f { 23.0 } else { 16.5 } - (p.brows - 0.5) * 8.0;
        let (a, b, d) = match mood {
            ANGRY => (5.5, 2.5, -1.0),
            PAIN => (-3.5, -1.0, 2.0),
            GLAD | TALK => (-1.0, -1.8, -0.5),
            _ => (0.0, 0.0, 0.0),
        };
        let w = if f { 1.9 + 1.6 * hewn } else { 4.0 + 2.6 * hewn };
        let col = if beast { INK } else { p.brow.mix(INK, 0.35) };
        c.stroke(&[To(ex - 20.0, by + 2.6 + a), Cubic(ex - 9.0, by - 1.4 + b, ex + 6.0, by - 3.4 + b, ex + 21.0, by + 2.0 + d)], w, 0.25, Fill::Flat(col, 0.92));
    }
    c.scale = [k, k];
    c.origin = [mid, mid];
    if hewn > 0.0 && !p.muzzle {
        // a nose that has seen both frost and ale
        c.fill(&ellipse(0.0, 41.5 - p.nose_y, 13.0, 9.0), soft(0.0, 41.5 - p.nose_y, 13.0, 9.0, warm, 0.24 + 0.16 * hewn));
        if !f {
            for s in [-1.0, 1.0] {
                c.stroke(&[To(s * 14.0, 45.0), Quad(s * 20.5, 50.0, s * 22.0, 58.0)], 1.1, 0.15, Fill::Flat(low, 0.55));
            }
        }
    }
    if p.muzzle {
        snout(&mut c, p, mood);
        return c.px;
    }
    // under the nose
    let ny = if f { 45.4 } else { 48.0 } - p.nose_y;
    if p.beard == 2 {
        stubble(&mut c, p);
    }
    let nw = 4.6 + 3.2 * hewn;
    c.fill(&ellipse(0.8, ny, nw, 1.7), soft(0.8, ny, nw, 1.7, low, 0.85));
    // the ridge and the tip catch the light, and what slopes away from them on either side does not. No line anywhere
    let shine = p.skin.mix(hex(0xfff2e6), lerp(0.24, 0.72, fair));
    for s in [-1.0, 1.0] {
        let (x, y) = (s * (6.2 + 2.0 * hewn), ny - 9.0);
        c.fill(&ellipse(x, y, 4.6, 11.0), soft(x, y, 4.6, 11.0, low, if f { 0.42 } else { 0.52 }));
        // the fold behind each wing, and what it hides from the light underneath
        let x = s * (8.4 + 3.0 * hewn);
        c.fill(&ellipse(x, ny - 2.2, 2.4, 3.2), soft(x, ny - 2.2, 2.4, 3.2, low, if f { 0.52 } else { 0.62 }));
        let x = s * (2.9 + 1.4 * hewn);
        c.fill(&ellipse(x, ny + 0.2, 1.7 + 0.8 * hewn, 0.95), soft(x, ny + 0.2, 1.7 + 0.8 * hewn, 0.95, low.mix(INK, 0.35), 0.75));
    }
    c.fill(&ellipse(-0.3, ny - 13.0, 1.7, 9.0), soft(-0.3, ny - 13.0, 1.7, 9.0, shine, 0.34));
    c.fill(&ellipse(-0.4, ny - 5.0, 1.9, 2.4), soft(-0.4, ny - 5.0, 1.9, 2.4, shine, 0.70));
    if beast {
        for s in [-1.0, 1.0] {
            c.fill(&ellipse(s * 6.0, 43.0 - p.nose_y, 2.6, 1.8), Fill::Flat(p.skin.mix(INK, 0.7), 0.8));
        }
    }
    let my = p.mouth_at();
    let size = p.mouth.clamp(0., 1.);
    let mw = (if f { 7.5 } else { 9.0 }) + size * (if beast { 18. } else { 14. });
    let stroke = 1.3 + size * 0.95;
    let line = p.skin.mix(hex(0x542131), 0.88);
    let lip = p.skin.mix(hex(0xd4495c), (0.20 + p.lips * 0.73 + if p.makeup { 0.15 } else { 0.0 }).min(1.0));
    match mood {
        TALK | PAIN => {
            let h = (if mood == TALK { 8.0 } else { 5.0 }) * (0.8 + size * 0.45);
            let w = mw * 0.78;
            let shape = [To(-w, my - 0.5), Cubic(-w * 0.4, my - 2.2, w * 0.4, my - 2.2, w, my - 0.5), Cubic(w * 0.7, my + h, -w * 0.7, my + h, -w, my - 0.5)];
            c.fill(&shape, Fill::Flat(hex(0x7a2433), 1.0));
            c.clip(&shape);
            c.fill(&ellipse(0.0, my + h * 0.95, w * 0.62, h * 0.5), Fill::Flat(hex(0xe0707c), 1.0));
            c.fill(&[To(-w, my - 3.0), Line(w, my - 3.0), Line(w, my + 0.6), Line(-w, my + 0.6)], Fill::Flat(hex(0xfffaf4), 1.0));
            c.unclip();
            c.stroke(&[To(-w - 0.6, my - 0.6), Cubic(-w * 0.4, my - 2.4, w * 0.4, my - 2.4, w + 0.6, my - 0.6)], stroke * 0.8, 0.5, Fill::Flat(line, 1.0));
        }
        _ => {
            let up = match mood {
                GLAD => 2.6,
                ANGRY => -1.6,
                _ if f => 1.0,
                _ => 0.3,
            };
            if f && p.lips < 0.32 && !p.makeup {
                // only a hint of a lower lip
                c.fill(&ellipse(0.0, my + 3.4, mw * 0.46, 1.7), soft(0.0, my + 3.4, mw * 0.46, 1.7, lip, 0.55 + p.lips * 0.5));
                c.fill(&ellipse(0.0, my + 2.6, 1.6, 0.5), Fill::Flat(hex(0xffffff), 0.35));
            } else if f || beast || p.lips > 0.65 {
                c.fill(&[To(-mw * 0.80, my), Cubic(-mw * 0.45, my - 2.5, -mw * 0.16, my - 3.4, 0.0, my - 2.5), Cubic(mw * 0.16, my - 3.4, mw * 0.45, my - 2.5, mw * 0.80, my), Cubic(mw * 0.35, my + 0.8, -mw * 0.35, my + 0.8, -mw * 0.80, my)], Fill::Flat(lip, 0.42 + p.lips * 0.4));
                c.fill(&[To(-mw * 0.66, my + 0.6), Cubic(-mw * 0.35, my + 1.0, mw * 0.35, my + 1.0, mw * 0.66, my + 0.6), Cubic(mw * 0.36, my + 5.2, -mw * 0.36, my + 5.2, -mw * 0.66, my + 0.6)], Fill::Flat(lip, 0.40 + p.lips * 0.4));
                c.fill(&ellipse(0.0, my + 2.6, 3.0, 0.8), Fill::Flat(hex(0xffffff), 0.22));
            } else {
                c.fill(&ellipse(0., my + 3., mw * 0.62, 2.4), soft(0., my + 3., mw * 0.62, 2.4, lip, 0.64));
                c.fill(&ellipse(0., my + 6., mw * 0.48, 1.8), soft(0., my + 6., mw * 0.48, 1.8, low, 0.6));
            }
            c.stroke(&[To(-mw, my - up), Cubic(-mw * 0.45, my + up * 0.7, mw * 0.45, my + up * 0.7, mw, my - up)], stroke, 0.30, Fill::Flat(line, 1.0));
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
/// Each hair for itself on a chin that was shaved yesterday, always in the same places. The shadow is in the skin: see
/// `hair::shadow`.
fn stubble(c: &mut Canvas, p: &Paint) {
    let mut r = Rng::new(77);
    for _ in 0..620 {
        let (x, y) = (r.range(-64.0, 64.0), r.range(47.0, 84.0));
        let edge = 50.0 + (x.abs() - 20.0).max(0.0) * 0.20 - (x.abs() - 44.0).max(0.0) * 1.6;
        if y < edge || x.abs() < 14.0 && (60.0..72.0).contains(&(y + p.mouth_y)) {
            continue;
        }
        let end = ((84.0 - y) / 8.0).min((y - edge) / 5.0).clamp(0.0, 1.0);
        c.stroke(&[To(x, y), Line(x + x * 0.012, y + 1.5)], 0.52, 0.2, Fill::Flat(p.brow.mix(INK, 0.35), 0.42 * end));
    }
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
    let width = 0.66 + p.mouth.clamp(0., 1.) * 0.80;
    let dy = -p.mouth_y * 0.60;
    if matches!(mood, TALK | PAIN | ANGRY) {
        c.fill(&[To(-13.*width, 61.+dy), Quad(0.,57.+dy,13.*width,61.+dy), Quad(8.*width,73.+dy,0.,73.5+dy), Quad(-8.*width,73.+dy,-13.*width,61.+dy)], Fill::Flat(hex(0x7a2433), 1.0));
        c.fill(&ellipse(0.,70.+dy,6.*width,3.), Fill::Flat(hex(0xe0707c), 1.0));
        for s in [-width, width] {
            c.fill(&[To(s*10.,59.6+dy), Line(s*5.6,58.6+dy), Line(s*7.6,66.+dy)], Fill::Flat(hex(0xfffaf0), 1.0));
        }
    }
    c.stroke(&[To(0.,49.), Line(0.,57.5+dy)], 1.5, 0.6, Fill::Flat(dark, 1.0));
    for s in [-1.0f32, 1.0] {
        let x = s * width;
        c.stroke(&[To(0.,57.+dy), Cubic(x*5.,62.5+dy,x*11.,62.5+dy,x*17.,60.+dy-up)], 1.1 + width*0.8, 0.3, Fill::Flat(dark, 1.0));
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
    let (w, up, down) = if f { (15.9, 10.3, 7.8) } else { (14.9, 7.1, 5.6) };
    let inner = (-w + 0.6, 2.8 + t * 0.4);
    let outer = (w, -1.4 - t);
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
    // highest just inside the middle, then a long slope out to the corner
    let top = [Cubic(-w * 0.86, -up * 0.50 + brow_in, -w * 0.50, -up + brow_in * 0.5, -w * 0.06, -up), Cubic(w * 0.42, -up, w * 0.84, -up * 0.62 - t * 0.5, outer.0, outer.1)];
    let bottom = [Cubic(w * 0.90, down * 0.66 - t * 0.3, w * 0.56, down, w * 0.10, down), Cubic(-w * 0.42, down, -w * 0.84, down * 0.80, inner.0, inner.1)];
    let shape = [To(inner.0, inner.1), top[0], top[1], bottom[0], bottom[1]];
    let white = if p.race == Race::Goblin { hex(0xf4e9a8) } else { hex(0xfffdfb) };
    c.fill(&shape, Fill::Linear([0.0, -up], [0.0, down], vec![(0.0, hex(0xb9b3cf), 1.0), (0.42, white, 1.0), (1.0, white, 1.0)]));
    c.clip(&shape);
    let (rx, ry) = if f { (10.3, 11.3) } else { (8.0, 8.7) };
    // the lids cut off the iris above and just touch it below: a calm look, not a stare
    let iy = -1.0;
    let dark = p.iris.mix(hex(0x12081e), 0.68);
    let light = p.iris.mix(hex(0xffffff), 0.42);
    c.fill(&ellipse(0.0, iy, rx + 0.5, ry + 0.5), Fill::Flat(dark.mix(INK, 0.4), 1.0));
    c.fill(&ellipse(0.0, iy, rx - 0.5, ry - 0.5), Fill::Linear([0.0, iy - ry], [0.0, iy + ry], vec![(0.0, dark, 1.0), (0.42, p.iris.mix(dark, 0.25), 1.0), (0.75, p.iris.mix(light, 0.35), 1.0), (1.0, light, 1.0)]));
    // A crisp crescent where the iris catches light reflected from below.
    let rim = light.mix(hex(0xffefd0), 0.45);
    c.stroke(&[To(-rx * 0.72, iy + ry * 0.38), Quad(-rx * 0.23, iy + ry * 0.97, rx * 0.52, iy + ry * 0.62)], 1.15, 0.12, Fill::Flat(rim, 0.92));
    // streaks out from the pupil
    for i in 0..18 {
        let a = i as f32 / 18.0 * TAU + 0.2;
        let (s, q) = a.sin_cos();
        let (r0, r1) = (0.50, 0.86);
        c.stroke(&[To(q * rx * r0, iy + s * ry * r0), Line(q * rx * r1, iy + s * ry * r1)], 0.7, 0.1, Fill::Flat(if i % 2 == 0 { light } else { dark }, 0.32));
    }
    c.fill(&ellipse(0.0, iy + ry * 0.60, rx * 0.66, ry * 0.34), Fill::Radial([0.0, iy + ry * 0.60], [rx * 0.66, ry * 0.34], vec![(0.0, light.mix(hex(0xffffff), 0.35), 0.85), (1.0, light, 0.0)]));
    // specks of light in the lower half, like dust in amber
    if !matches!(p.race, Race::Orc | Race::Goblin) {
        for (x, y, r) in [(-0.42, 0.52, 0.9), (-0.12, 0.74, 1.15), (0.20, 0.66, 0.8), (0.46, 0.40, 0.95), (0.05, 0.50, 0.55), (-0.60, 0.26, 0.6)] {
            c.fill(&ellipse(x * rx, iy + y * ry, r, r), Fill::Flat(light.mix(hex(0xfffbe8), 0.72), 0.80));
        }
    }
    let slit = matches!(p.race, Race::Goblin | Race::Demon | Race::Beast);
    c.fill(&ellipse(0.0, iy - 0.2, if slit { 1.6 } else { rx * 0.47 }, ry * 0.49), Fill::Radial([0.0, iy], [rx * 0.47, ry * 0.49], vec![(0.0, hex(0x0c0614), 1.0), (0.8, hex(0x0c0614), 1.0), (1.0, dark, 0.9)]));
    // shade of the lid
    c.fill(&[To(-w - 2.0, -up - 2.0), Line(w + 2.0, -up - 2.0), Line(w + 2.0, -up * 0.42), Quad(0.0, -up * 0.62, -w - 2.0, -up * 0.30)], Fill::Linear([0.0, -up], [0.0, -up * 0.40], vec![(0.0, hex(0x2a1838), 0.55), (1.0, hex(0x2a1838), 0.12)]));
    // Both eyes reflect the same light source despite the mirrored canvas.
    let g = if f { 1.0 } else { 0.74 };
    let side = c.scale[0].signum();
    c.fill(&ellipse(-3.0 * g * side, iy - 3.9 * g, 2.85 * g, 3.13 * g), Fill::Flat(hex(0xffffff), 1.0));
    c.fill(&ellipse(3.7 * g * side, iy + 3.4 * g, 1.3 * g, 1.5 * g), Fill::Flat(hex(0xffffff), 0.85));
    let (x, y) = (6.2 * side * g, iy - 1.4 * g);
    c.fill(&[To(x, y - 2.2*g), Line(x + 1.1*g, y), Line(x, y + 2.2*g), Line(x - 1.1*g, y)], Fill::Flat(hex(0xfff8d2), 0.91));
    c.stroke(&[To(-rx*0.68, iy + ry*0.45), Quad(0., iy + ry*1.07, rx*0.65, iy+ry*0.47)], 1.15*g, 0.25, Fill::Flat(light.mix(hex(0x9bffff), 0.34), 0.91));
    c.unclip();
    // the upper lid: a dark sweep, thin at the nose, heavy outwards, ending in a wing
    let (thick, wing) = if f { (3.55, 5.1) } else { (2.35, 2.2) };
    let lid = [
        To(inner.0 - 0.9, inner.1 + 1.2),
        Cubic(-w * 0.92, -up * 0.56 + brow_in, -w * 0.52, -up - thick * 0.62 + brow_in * 0.5, -w * 0.06, -up - thick * 0.72),
        Cubic(w * 0.46, -up - thick * 0.86, w * 0.92, -up * 0.72 - thick * 0.55 - t * 0.5, outer.0 + 1.2, outer.1 - thick * 0.95),
        Quad(outer.0 + wing * 0.6, outer.1 - thick * 0.8, outer.0 + wing, outer.1 - thick * 1.35 - t * 0.3),
        Quad(outer.0 + wing * 0.55, outer.1 + 0.6, outer.0 - 0.4, outer.1 + 2.0),
        Cubic(w * 0.80, -up * 0.44 - t * 0.5, w * 0.42, -up + thick * 0.42, -w * 0.06, -up + thick * 0.26),
        Cubic(-w * 0.44, -up + thick * 0.22 + brow_in * 0.5, -w * 0.82, -up * 0.44 + brow_in, inner.0 + 0.3, inner.1 + 0.4),
    ];
    c.fill(&lid, Fill::Flat(lash, 1.0));
    // a warm glow where the dark line meets the skin
    c.stroke(&[To(-w * 0.70, -up * 0.80 - 0.8 + brow_in), Cubic(-w * 0.40, -up - thick * 0.9, w * 0.40, -up - thick * 1.0, w * 0.86, -up * 0.66 - thick * 0.9)], 0.7, 0.2, Fill::Flat(p.skin.mix(hex(0xc04a48), 0.55), 0.55));
    if f {
        for (x, y, dx, dy, k) in [(outer.0 - 1.0, outer.1 - 2.4, 3.6, -3.8, 1.35), (outer.0 - 4.0, outer.1 - 4.6, 2.2, -3.6, 1.05), (outer.0 - 7.4, outer.1 - 6.4, 1.2, -3.0, 0.85)] {
            c.stroke(&[To(x, y), Quad(x + dx * 0.65, y + dy * 0.25, x + dx, y + dy)], k, 0.1, Fill::Flat(lash, 1.0));
        }
        // lower lashes, only at the outer end
        c.stroke(&[To(outer.0 - 0.6, outer.1 + 2.6), Quad(w * 0.82, down * 0.78, w * 0.34, down + 0.4)], 1.0, 0.2, Fill::Flat(lash, 0.85));
        for (x, y) in [(0.84, 0.60), (0.66, 0.86)] {
            c.stroke(&[To(w * x, down * y), Line(w * x + 1.7, down * y + 2.0)], 0.75, 0.15, Fill::Flat(lash, 0.8));
        }
        c.stroke(&[To(-w * 0.62, down * 0.86), Quad(-w * 0.2, down + 0.5, w * 0.34, down + 0.4)], 0.55, 0.3, Fill::Flat(low.mix(hex(0xb0485a), 0.5), 0.55));
    } else {
        c.stroke(&[To(w * 0.92, down * 0.45), Quad(w * 0.5, down + 0.3, -w * 0.35, down + 0.3)], 0.8, 0.2, Fill::Flat(low.mix(INK, 0.45), 0.8));
    }
    // the fold of the eyelid
    c.stroke(&[To(-w * 0.62, -up - 2.4 + brow_in), Cubic(-w * 0.25, -up - 5.2, w * 0.45, -up - 5.2, w * 0.96, -up * 0.62 - 4.4)], 0.75, 0.1, Fill::Flat(low.mix(INK, 0.25), 0.70));
}
