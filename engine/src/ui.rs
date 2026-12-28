//! Text, panels, icons and pictures drawn on top of the world. Rebuilt every frame, in units of which the window
//! is always `HIGH` tall. Letters and small drawings are painted at the size they are shown, so they stay sharp.

use crate::font::Font;
use crate::gl::{self, Attr, Kind, Mesh, Program, Texture};
use crate::math::Rgb;
use crate::paint::*;
use crate::svg;
use std::collections::HashMap;

pub const HIGH: f32 = 900.0;
const SIDE: u32 = 2048;

pub(crate) const SHADERS: [&str; 2] = [include_str!("shaders/ui.vert"), include_str!("shaders/ui.frag")];
#[derive(Clone, Copy)]
#[repr(C)]
struct V {
    p: [f32; 2],
    uv: [f32; 2],
    c: [u8; 4],
}
pub type Col = [f32; 4];
pub fn col(c: Rgb, a: f32) -> Col {
    [c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0, a]
}
/// A colour written as `0xrrggbb`, with its opacity.
pub fn tint(c: u32, a: f32) -> Col {
    [(c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0, a]
}
pub fn mix(a: Col, b: Col, t: f32) -> Col {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
impl Rect {
    pub fn has(&self, p: [f32; 2]) -> bool {
        p[0] >= self.x && p[0] < self.x + self.w && p[1] >= self.y && p[1] < self.y + self.h
    }
    pub fn inset(self, d: f32) -> Rect {
        rect(self.x + d, self.y + d, self.w - 2.0 * d, self.h - 2.0 * d)
    }
    pub fn mid(&self) -> [f32; 2] {
        [self.x + self.w * 0.5, self.y + self.h * 0.5]
    }
    fn meet(self, o: Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        rect(x, y, ((self.x + self.w).min(o.x + o.w) - x).max(0.0), ((self.y + self.h).min(o.y + o.h) - y).max(0.0))
    }
}
#[derive(Default, Clone, Copy)]
pub struct Mouse {
    pub pos: [f32; 2],
    pub down: bool,
    pub clicked: bool,
    pub right: bool,
    pub wheel: f32,
    /// Shift is held down.
    pub shift: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Mid,
    Right,
}
/// Something painted into the sheet: where it is there, and where it goes around the pen, in pixels.
#[derive(Clone, Copy)]
struct Patch {
    uv: [f32; 4],
    off: [f32; 2],
    size: [f32; 2],
}
struct Cmd {
    picture: usize,
    clip: Option<Rect>,
    first: u32,
}
pub struct Ui {
    prog: Program,
    mesh: Mesh,
    fonts: Vec<Font>,
    /// Letters and icons, white where they take their colour from the one who draws them.
    sheet: Texture,
    shelf: [u32; 3],
    letters: HashMap<(u8, char, u16, u8), (Patch, f32)>,
    drawings: HashMap<(String, u32), Patch>,
    pictures: Vec<(String, Texture)>,
    verts: Vec<V>,
    idx: Vec<u32>,
    cmds: Vec<Cmd>,
    clips: Vec<Rect>,
    /// Pixels for each unit.
    pub k: f32,
    pub w: f32,
    pub h: f32,
    pub mouse: Mouse,
    held: Option<u64>,
    /// Set while the pointer is over something to press.
    pub hot: bool,
    pub sound: bool,
    /// Everything drawn is multiplied by this opacity.
    pub fade: f32,
}
impl Ui {
    pub fn new(fonts: Vec<Font>) -> Ui {
        Ui {
            prog: Program::new("ui", SHADERS[0], SHADERS[1]),
            mesh: Mesh::new::<V>(&[], &[], &[Attr::F32(0, 2), Attr::F32(1, 2), Attr::U8n(2, 4)]),
            fonts,
            sheet: Texture::new(SIDE, SIDE, Kind::Rgba8, None, true, false),
            shelf: [1, 1, 0],
            letters: HashMap::new(),
            drawings: HashMap::new(),
            pictures: Vec::new(),
            verts: Vec::new(),
            idx: Vec::new(),
            cmds: Vec::new(),
            clips: Vec::new(),
            k: 1.0,
            w: 1600.0,
            h: HIGH,
            mouse: Mouse::default(),
            held: None,
            hot: false,
            sound: false,
            fade: 1.0,
        }
    }
    /// A picture kept under a name, such as a map or a face.
    pub fn set_picture(&mut self, name: &str, w: u32, h: u32, px: &[u8]) {
        let t = Texture::new(w, h, Kind::Rgba8, Some(px), true, true);
        self.put_picture(name, t);
    }
    /// Some rows of a picture that is painted a little at a time. The first of them make the picture, as high as it is wide.
    pub fn patch_picture(&mut self, name: &str, side: u32, row: u32, rows: u32, px: &[u8]) {
        if !self.has_picture(name) {
            self.put_picture(name, Texture::new(side, side, Kind::Rgba8, None, true, false));
        }
        if let Some((_, t)) = self.pictures.iter().find(|p| p.0 == name) {
            t.patch(0, row, side, rows, px);
        }
    }
    pub fn put_picture(&mut self, name: &str, t: Texture) {
        match self.pictures.iter_mut().find(|p| p.0 == name) {
            Some(p) => p.1 = t,
            None => self.pictures.push((name.into(), t)),
        }
    }
    pub fn has_picture(&self, name: &str) -> bool {
        self.pictures.iter().any(|p| p.0 == name)
    }
    pub fn drop_pictures(&mut self, start: &str) {
        // something drawn this very frame may still need them: they only lose their names until the next one begins
        self.pictures.iter_mut().filter(|p| p.0.starts_with(start)).for_each(|p| p.0.clear());
    }
    pub fn begin(&mut self, w: u32, h: u32, mouse: Mouse) {
        self.k = h.max(1) as f32 / HIGH;
        self.h = HIGH;
        self.w = w as f32 / self.k;
        self.mouse = Mouse { pos: [mouse.pos[0] / self.k, mouse.pos[1] / self.k], ..mouse };
        if !mouse.down && !mouse.clicked {
            self.held = None;
        }
        self.pictures.retain(|p| !p.0.is_empty());
        self.verts.clear();
        self.idx.clear();
        self.cmds.clear();
        self.cmds.push(Cmd { picture: 0, clip: None, first: 0 });
        self.clips.clear();
        self.hot = false;
        self.sound = false;
        self.fade = 1.0;
        // a full sheet starts over, and whatever is in use is painted again
        if self.shelf[1] > SIDE - 200 {
            self.shelf = [1, 1, 0];
            self.letters.clear();
            self.drawings.clear();
        }
    }
    fn uses(&mut self, picture: usize) {
        let clip = self.clips.last().copied();
        let first = self.idx.len() as u32;
        let c = self.cmds.last_mut().unwrap();
        if c.picture == picture && c.clip == clip {
            return;
        }
        if c.first == first {
            (c.picture, c.clip) = (picture, clip);
        } else {
            self.cmds.push(Cmd { picture, clip, first });
        }
    }
    /// Shows only what lies inside a rectangle, until `unclip`.
    pub fn clip(&mut self, r: Rect) {
        let r = self.clips.last().map_or(r, |c| c.meet(r));
        self.clips.push(r);
    }
    pub fn unclip(&mut self) {
        self.clips.pop();
    }
    fn v(&mut self, x: f32, y: f32, uv: [f32; 2], c: Col) -> u32 {
        let f = self.fade;
        self.verts.push(V { p: [x, y], uv, c: [c[0], c[1], c[2], c[3] * f].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8) });
        self.verts.len() as u32 - 1
    }
    fn quad(&mut self, r: Rect, uv: [f32; 4], c: Col) {
        let a = self.v(r.x, r.y, [uv[0], uv[1]], c);
        self.v(r.x + r.w, r.y, [uv[2], uv[1]], c);
        self.v(r.x + r.w, r.y + r.h, [uv[2], uv[3]], c);
        self.v(r.x, r.y + r.h, [uv[0], uv[3]], c);
        self.idx.extend([a, a + 1, a + 2, a, a + 2, a + 3]);
    }

    // ---------- shapes ----------
    /// Any convex shape with a soft edge, changing colour from top to bottom.
    pub fn shape(&mut self, pts: &[[f32; 2]], top: Col, bottom: Col) {
        let (lo, hi) = pts.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p[1]), a.1.max(p[1])));
        self.blend(pts, |p| mix(top, bottom, (p[1] - lo) / (hi - lo).max(1e-6)));
    }
    pub fn blend(&mut self, pts: &[[f32; 2]], colour: impl Fn([f32; 2]) -> Col) {
        self.uses(0);
        let n = pts.len();
        let area: f32 = (0..n).map(|i| pts[i][0] * pts[(i + 1) % n][1] - pts[(i + 1) % n][0] * pts[i][1]).sum();
        let side = if area > 0.0 { 1.0 } else { -1.0 };
        let base = self.verts.len() as u32;
        let soft = 0.5 / self.k;
        for i in 0..n {
            let (a, p, b) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let nrm = |a: [f32; 2], b: [f32; 2]| {
                let (x, y) = (b[1] - a[1], a[0] - b[0]);
                let l = x.hypot(y).max(1e-6);
                (x / l * side, y / l * side)
            };
            let (u, w) = (nrm(a, p), nrm(p, b));
            let (mut x, mut y) = (u.0 + w.0, u.1 + w.1);
            let k = 1.0 / ((x * x + y * y) * 0.5).max(0.4) * soft;
            x *= k;
            y *= k;
            let c = colour(p);
            self.v(p[0] - x, p[1] - y, [-1.0; 2], c);
            self.v(p[0] + x, p[1] + y, [-1.0; 2], [c[0], c[1], c[2], 0.0]);
        }
        let n = n as u32;
        for i in 1..n - 1 {
            self.idx.extend([base, base + i * 2, base + i * 2 + 2]);
        }
        for i in 0..n {
            let (a, b) = (base + i * 2, base + (i + 1) % n * 2);
            self.idx.extend([a, a + 1, b + 1, a, b + 1, b]);
        }
    }
    fn round(r: Rect, k: f32) -> Vec<[f32; 2]> {
        let k = k.min(r.w * 0.5).min(r.h * 0.5).max(0.01);
        let n = if k > 24.0 { 14 } else if k > 0.6 { 6 } else { 0 };
        let mut o = Vec::new();
        for (i, (cx, cy)) in [(r.x + r.w - k, r.y + k), (r.x + r.w - k, r.y + r.h - k), (r.x + k, r.y + r.h - k), (r.x + k, r.y + k)].into_iter().enumerate() {
            for j in 0..=n {
                let a = (i as f32 - 1.0 + j as f32 / (n.max(1)) as f32) * std::f32::consts::FRAC_PI_2;
                o.push(if n == 0 { [[r.x + r.w, r.y], [r.x + r.w, r.y + r.h], [r.x, r.y + r.h], [r.x, r.y]][i] } else { [cx + a.cos() * k, cy + a.sin() * k] });
            }
        }
        o
    }
    pub fn fill(&mut self, r: Rect, c: Col) {
        // whole pixels, and never less than one, so that thin lines do not fade away
        let (x, y) = ((r.x * self.k).round(), (r.y * self.k).round());
        let (w, h) = ((r.w * self.k).round().max(1.0), (r.h * self.k).round().max(1.0));
        let r = if r.w < 4.0 || r.h < 4.0 { rect(x / self.k, y / self.k, w / self.k, h / self.k) } else { r };
        self.panel(r, 0.0, c);
    }
    pub fn panel(&mut self, r: Rect, k: f32, c: Col) {
        self.shape(&Self::round(r, k), c, c);
    }
    pub fn shaded(&mut self, r: Rect, k: f32, top: Col, bottom: Col) {
        self.shape(&Self::round(r, k), top, bottom);
    }
    /// From one colour at the left to another at the right.
    pub fn sideways(&mut self, r: Rect, a: Col, b: Col) {
        self.blend(&Self::round(r, 0.0), |p| mix(a, b, (p[0] - r.x) / r.w.max(1e-6)));
    }
    /// The slanted plate everything in the corners sits on. `cut` is how much the slope takes, as a part of the width.
    pub fn plate(&mut self, r: Rect, cut: f32, c: Col) {
        let d = r.w * cut;
        self.shape(&[[r.x + d, r.y], [r.x + r.w, r.y], [r.x + r.w - d, r.y + r.h], [r.x, r.y + r.h]], c, c);
    }
    pub fn plate_frame(&mut self, r: Rect, cut: f32, w: f32, c: Col) {
        let d = r.w * cut;
        let p = |r: Rect, d: f32| [[r.x + d, r.y], [r.x + r.w, r.y], [r.x + r.w - d, r.y + r.h], [r.x, r.y + r.h]];
        let q = r.inset(w);
        self.ring(&p(r, d), &p(q, d * q.w / r.w), c);
    }
    /// A line along a closed or open path.
    pub fn line(&mut self, pts: &[[f32; 2]], w: f32, c: Col, closed: bool) {
        let n = pts.len();
        for i in 0..if closed { n } else { n - 1 } {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy).max(1e-6);
            let (x, y) = (-dy / l * w * 0.5, dx / l * w * 0.5);
            self.shape(&[[a[0] + x, a[1] + y], [b[0] + x, b[1] + y], [b[0] - x, b[1] - y], [a[0] - x, a[1] - y]], c, c);
        }
    }
    pub fn frame(&mut self, r: Rect, k: f32, w: f32, c: Col) {
        if k == 0.0 && w < 4.0 {
            self.fill(rect(r.x, r.y, r.w, w), c);
            self.fill(rect(r.x, r.y + r.h - w, r.w, w), c);
            self.fill(rect(r.x, r.y + w, w, r.h - w * 2.0), c);
            self.fill(rect(r.x + r.w - w, r.y + w, w, r.h - w * 2.0), c);
            return;
        }
        let (a, mut b) = (Self::round(r, k), Self::round(r.inset(w), (k - w).max(0.0)));
        if a.len() != b.len() {
            // the inner corner is sharp where the outer one is round
            b = a.iter().map(|p| [p[0].clamp(r.x + w, r.x + r.w - w), p[1].clamp(r.y + w, r.y + r.h - w)]).collect();
        }
        self.ring(&a, &b, c);
    }
    fn ring(&mut self, a: &[[f32; 2]], b: &[[f32; 2]], c: Col) {
        self.uses(0);
        let base = self.verts.len() as u32;
        let n = a.len().min(b.len()) as u32;
        for i in 0..n as usize {
            self.v(a[i][0], a[i][1], [-1.0; 2], c);
            self.v(b[i][0], b[i][1], [-1.0; 2], c);
        }
        for i in 0..n {
            let (p, q) = (base + i * 2, base + (i + 1) % n * 2);
            self.idx.extend([p, q, q + 1, p, q + 1, p + 1]);
        }
    }
    /// Light around a box, brightest at its edge.
    pub fn glow(&mut self, r: Rect, k: f32, far: f32, c: Col) {
        let a = Self::round(r, k.max(1.0));
        let b = Self::round(r.inset(-far), k.max(1.0) + far);
        self.uses(0);
        let base = self.verts.len() as u32;
        let n = a.len() as u32;
        // three rings make the fall look round rather than straight
        for (t, s) in [(0.0f32, 1.0f32), (0.25, 0.56), (0.55, 0.20), (1.0, 0.0)] {
            for i in 0..n as usize {
                let j = i * b.len() / a.len();
                self.v(a[i][0] + (b[j][0] - a[i][0]) * t, a[i][1] + (b[j][1] - a[i][1]) * t, [-1.0; 2], [c[0], c[1], c[2], c[3] * s]);
            }
        }
        for q in 0..3 {
            for i in 0..n {
                let (p, o) = (base + q * n + i, base + q * n + (i + 1) % n);
                self.idx.extend([p, o, o + n, p, o + n, p + n]);
            }
        }
    }
    pub fn disc(&mut self, x: f32, y: f32, r: f32, c: Col) {
        self.panel(rect(x - r, y - r, r * 2.0, r * 2.0), r, c);
    }
    pub fn circle(&mut self, x: f32, y: f32, r: f32, w: f32, c: Col) {
        let p = |r: f32| (0..48).map(|i| (i as f32 / 48.0 * std::f32::consts::TAU).sin_cos()).map(|(s, q)| [x + q * r, y + s * r]).collect::<Vec<_>>();
        self.ring(&p(r), &p(r - w), c);
    }

    // ---------- letters ----------
    fn room(&mut self, w: u32, h: u32) -> (u32, u32) {
        if self.shelf[0] + w + 1 > SIDE {
            self.shelf = [1, self.shelf[1] + self.shelf[2] + 1, 0];
        }
        let at = (self.shelf[0], self.shelf[1].min(SIDE - h - 1));
        self.shelf[0] += w + 1;
        self.shelf[2] = self.shelf[2].max(h);
        at
    }
    fn paste(&mut self, w: u32, h: u32, off: [f32; 2], px: &[u8]) -> Patch {
        let (x, y) = self.room(w, h);
        self.sheet.patch(x, y, w, h, px);
        let s = SIDE as f32;
        Patch { uv: [x as f32 / s, y as f32 / s, (x + w) as f32 / s, (y + h) as f32 / s], off, size: [w as f32, h as f32] }
    }
    /// Some signs are in none of the fonts and are drawn here, on a square of one by one above the line.
    fn sign(c: char) -> Option<Vec<Seg>> {
        let pen = |l: &[&[(f32, f32)]], w: f32| {
            let mut o = Vec::new();
            for p in l {
                let q: Vec<Seg> = p.iter().enumerate().map(|(i, p)| if i == 0 { To(p.0, p.1) } else { Line(p.0, p.1) }).collect();
                o.extend(svg::pen(&q, w));
            }
            o
        };
        Some(match c {
            '←' => pen(&[&[(0.12, -0.36), (0.86, -0.36)], &[(0.40, -0.62), (0.12, -0.36), (0.40, -0.10)]], 0.10),
            '→' => pen(&[&[(0.12, -0.36), (0.86, -0.36)], &[(0.58, -0.62), (0.86, -0.36), (0.58, -0.10)]], 0.10),
            '✓' => pen(&[&[(0.10, -0.34), (0.34, -0.08), (0.80, -0.66)]], 0.12),
            '☰' => pen(&[&[(0.12, -0.62), (0.88, -0.62)], &[(0.12, -0.36), (0.88, -0.36)], &[(0.12, -0.10), (0.88, -0.10)]], 0.09),
            '▼' => vec![To(0.08, -0.72), Line(0.92, -0.72), Line(0.5, -0.02)],
            '▲' => vec![To(0.08, -0.02), Line(0.92, -0.02), Line(0.5, -0.72)],
            '◎' => {
                let mut o = svg::pen(&ellipse(0.5, -0.36, 0.36, 0.36), 0.09);
                o.extend(ellipse(0.5, -0.36, 0.13, 0.13));
                o
            }
            '★' => (0..10).map(|i| { let (a, r) = (i as f32 * 0.6283, if i % 2 == 0 { 0.46 } else { 0.19 }); let p = (0.5 + a.sin() * r, -0.38 - a.cos() * r); if i == 0 { To(p.0, p.1) } else { Line(p.0, p.1) } }).collect(),
            _ => return None,
        })
    }
    fn letter(&mut self, font: usize, c: char, px: u16, sub: u8) -> (Patch, f32) {
        let key = (font as u8, c, px, sub);
        if let Some(l) = self.letters.get(&key) {
            return *l;
        }
        let s = px as f32 / 4.0;
        let f = if self.fonts[font].has(c) { &self.fonts[font] } else { &self.fonts[0] };
        let (path, wide) = match Self::sign(c) {
            Some(p) => (p.into_iter().map(|q| match q {
                To(x, y) => To(x * s, y * s),
                Line(x, y) => Line(x * s, y * s),
                Quad(a, b, x, y) => Quad(a * s, b * s, x * s, y * s),
                Cubic(a, b, d, e, x, y) => Cubic(a * s, b * s, d * s, e * s, x * s, y * s),
            }).collect(), 1.0),
            None => (f.letter(c, s), f.advance(c)),
        };
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for q in &path {
            let l = match *q {
                To(x, y) | Line(x, y) => [(x, y); 3],
                Quad(a, b, x, y) => [(a, b), (x, y), (x, y)],
                Cubic(a, b, d, e, x, y) => [(a, b), (d, e), (x, y)],
            };
            for (x, y) in l {
                b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
            }
        }
        let p = if path.is_empty() {
            Patch { uv: [0.0; 4], off: [0.0; 2], size: [0.0; 2] }
        } else {
            let shift = sub as f32 / 4.0;
            let (x0, y0) = ((b[0] + shift).floor() - 1.0, b[1].floor() - 1.0);
            let (w, h) = ((b[2] + shift).ceil() + 1.0 - x0, b[3].ceil() + 1.0 - y0);
            let (w, h) = ((w as usize).clamp(1, 600), (h as usize).clamp(1, 600));
            let m = coverage(&path, w, h, |x, y| (x + shift - x0, y - y0));
            let px: Vec<u8> = m.iter().flat_map(|v| [255, 255, 255, (v * 255.0).round() as u8]).collect();
            self.paste(w as u32, h as u32, [x0, y0], &px)
        };
        self.letters.insert(key, (p, wide));
        (p, wide)
    }
    pub fn width(&self, font: usize, size: f32, s: &str) -> f32 {
        s.chars().map(|c| if Self::sign(c).is_some() { 1.0 } else if self.fonts[font].has(c) { self.fonts[font].advance(c) } else { self.fonts[0].advance(c) }).sum::<f32>() * size
    }
    /// One line of text with its foot at `y`. Gives how wide it is.
    pub fn text(&mut self, x: f32, y: f32, font: usize, size: f32, align: Align, c: Col, s: &str) -> f32 {
        let w = self.width(font, size, s);
        let k = self.k;
        let mut at = k * match align {
            Align::Left => x,
            Align::Mid => x - w * 0.5,
            Align::Right => x - w,
        };
        let foot = (y * k).round();
        let px = (size * k * 4.0).round().clamp(8.0, 2000.0) as u16;
        self.uses(0);
        for ch in s.chars() {
            let sub = ((at - at.floor()) * 4.0) as u8 & 3;
            let (p, wide) = self.letter(font, ch, px, sub);
            if p.size[0] > 0.0 {
                self.quad(rect((at.floor() + p.off[0]) / k, (foot + p.off[1]) / k, p.size[0] / k, p.size[1] / k), p.uv, c);
            }
            at += wide * px as f32 / 4.0;
        }
        w
    }
    /// Text with a dark edge that can be read against anything.
    pub fn label(&mut self, x: f32, y: f32, font: usize, size: f32, align: Align, c: Col, s: &str) -> f32 {
        let d = (size * 0.055).clamp(1.0, 2.4);
        let dark = tint(0x241d2e, c[3]);
        for (a, b) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.)] {
            self.text(x + a * d, y + b * d, font, size, align, dark, s);
        }
        self.text(x, y, font, size, align, c, s)
    }
    /// Text that shines.
    pub fn shine(&mut self, x: f32, y: f32, font: usize, size: f32, align: Align, c: Col, light: Col, s: &str) -> f32 {
        for (r, a) in [(4.0, 0.05), (2.4, 0.09), (1.2, 0.15)] {
            for i in 0..8 {
                let (u, v) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                self.text(x + u * r, y + v * r, font, size, align, [light[0], light[1], light[2], light[3] * a], s);
            }
        }
        self.text(x, y, font, size, align, c, s)
    }
    /// Breaks text into lines that fit.
    pub fn wrap(&self, font: usize, size: f32, w: f32, s: &str) -> Vec<String> {
        let mut out = Vec::new();
        for para in s.split('\n') {
            let mut line = String::new();
            for word in para.split(' ') {
                let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                if self.width(font, size, &next) > w && !line.is_empty() {
                    out.push(std::mem::replace(&mut line, word.to_string()));
                } else {
                    line = next;
                }
            }
            out.push(line);
        }
        out
    }
    /// Several lines from a top edge. Gives the height used.
    #[allow(clippy::too_many_arguments)]
    pub fn paragraph(&mut self, x: f32, y: f32, w: f32, font: usize, size: f32, high: f32, c: Col, s: &str) -> f32 {
        let l = self.wrap(font, size, w, s);
        for (i, t) in l.iter().enumerate() {
            self.text(x, y + (i as f32 + 0.5) * size * high + size * 0.36, font, size, Align::Left, c, t);
        }
        l.len() as f32 * size * high
    }

    // ---------- pictures ----------
    /// A small drawing on a grid of `grid` units, painted at the size it is shown.
    fn drawing(&mut self, key: String, grid: f32, side: f32, paint: impl FnOnce(&mut Canvas)) -> Patch {
        let n = ((side * self.k).round() as u32).clamp(4, 512);
        if let Some(p) = self.drawings.get(&(key.clone(), n)) {
            return *p;
        }
        let mut c = Canvas::new(n as usize, n as usize);
        c.scale = [n as f32 / grid; 2];
        paint(&mut c);
        let p = self.paste(n, n, [0.0; 2], &c.px);
        self.drawings.insert((key, n), p);
        p
    }
    /// A line drawing: the `d` of a path on a grid of 32, drawn with a pen.
    pub fn icon(&mut self, r: Rect, d: &str, pen: f32, c: Col) {
        let key = format!("{pen}{d}");
        let p = self.drawing(key, 32.0, r.w, |cv| cv.fill(&svg::pen(&svg::path(d), pen), Fill::Flat(Rgb(255, 255, 255), 1.0)));
        self.uses(0);
        self.quad(self.snap(r), p.uv, c);
    }
    /// A picture written as SVG on a grid of `grid`.
    pub fn art(&mut self, r: Rect, grid: f32, svg_: &str, see: f32) {
        let p = self.drawing(svg_.to_string(), grid, r.w, |cv| svg::draw(cv, svg_));
        self.uses(0);
        self.quad(self.snap(r), p.uv, [1.0, 1.0, 1.0, see]);
    }
    /// Whatever a painter makes, kept under a key.
    pub fn painted(&mut self, r: Rect, key: &str, grid: f32, c: Col, paint: impl FnOnce(&mut Canvas)) {
        let p = self.drawing(key.to_string(), grid, r.w, paint);
        self.uses(0);
        self.quad(self.snap(r), p.uv, c);
    }
    fn snap(&self, r: Rect) -> Rect {
        rect((r.x * self.k).round() / self.k, (r.y * self.k).round() / self.k, r.w, r.h)
    }
    pub fn picture(&mut self, r: Rect, name: &str, uv: [f32; 4], c: Col) {
        let Some(i) = self.pictures.iter().position(|p| p.0 == name) else { return };
        self.uses(i + 1);
        self.quad(r, uv, c);
    }
    /// A picture on four corners given one by one.
    pub fn slanted_picture(&mut self, p: [[f32; 2]; 4], name: &str, uv: [f32; 4], c: Col) {
        let Some(i) = self.pictures.iter().position(|p| p.0 == name) else { return };
        self.uses(i + 1);
        let a = self.v(p[0][0], p[0][1], [uv[0], uv[1]], c);
        self.v(p[1][0], p[1][1], [uv[2], uv[1]], c);
        self.v(p[2][0], p[2][1], [uv[2], uv[3]], c);
        self.v(p[3][0], p[3][1], [uv[0], uv[3]], c);
        self.idx.extend([a, a + 1, a + 2, a, a + 2, a + 3]);
    }
    /// The picture cut to a circle and turned.
    pub fn round_picture(&mut self, x: f32, y: f32, r: f32, name: &str, uv: [f32; 4], turn: f32) {
        let Some(i) = self.pictures.iter().position(|p| p.0 == name) else { return };
        self.uses(i + 1);
        let base = self.v(x, y, [(uv[0] + uv[2]) * 0.5, (uv[1] + uv[3]) * 0.5], [1.0; 4]);
        for i in 0..=48u32 {
            let a = i as f32 / 48.0 * std::f32::consts::TAU;
            let b = a + turn;
            let t = [(uv[0] + uv[2]) * 0.5 + b.cos() * (uv[2] - uv[0]) * 0.5, (uv[1] + uv[3]) * 0.5 + b.sin() * (uv[3] - uv[1]) * 0.5];
            self.v(x + a.cos() * r, y + a.sin() * r, t, [1.0; 4]);
            if i > 0 {
                self.idx.extend([base, base + i, base + i + 1]);
            }
        }
    }

    // ---------- things to press ----------
    pub fn over(&mut self, r: Rect) -> bool {
        let o = r.has(self.mouse.pos) && self.clips.last().is_none_or(|c| c.has(self.mouse.pos));
        self.hot |= o;
        o
    }
    pub fn pressed(&mut self, r: Rect) -> bool {
        let hit = self.over(r) && self.mouse.clicked;
        self.sound |= hit;
        hit
    }
    /// The button is up, and has not just been struck: whatever was held is let go of.
    pub fn let_go(&self) -> bool {
        !self.mouse.down && !self.mouse.clicked
    }
    /// Keeps hold of something once it has been pressed, until the button is let go.
    pub fn drag(&mut self, id: u64, r: Rect) -> bool {
        if self.over(r) && self.mouse.clicked {
            self.held = Some(id);
        }
        self.held == Some(id)
    }
    /// A slider from 0 to 1. Gives true while it is dragged.
    pub fn slider(&mut self, id: u64, r: Rect, v: &mut f32, bar: Col, empty: Col) -> bool {
        let held = self.drag(id, rect(r.x - 8.0, r.y - 4.0, r.w + 16.0, r.h + 8.0));
        if held {
            *v = ((self.mouse.pos[0] - r.x) / r.w).clamp(0.0, 1.0);
        }
        let y = r.y + r.h * 0.5;
        self.panel(rect(r.x, y - 4.0, r.w, 8.0), 4.0, empty);
        self.panel(rect(r.x, y - 4.0, (r.w * *v).max(4.0), 8.0), 4.0, bar);
        self.disc(r.x + r.w * *v, y, if held { 9.0 } else { 8.0 }, bar);
        held
    }
    pub fn end(&mut self) {
        if self.idx.is_empty() {
            return;
        }
        gl::disable(gl::DEPTH_TEST);
        gl::disable(gl::CULL);
        gl::enable(gl::BLEND);
        gl::blend_func(0x0302, 0x0303);
        self.prog.bind().vec2("uSize", self.w, self.h).int("uImage", 0);
        self.mesh.refill(&self.verts, Some(&self.idx));
        for i in 0..self.cmds.len() {
            let end = self.cmds.get(i + 1).map_or(self.idx.len() as u32, |c| c.first);
            let c = &self.cmds[i];
            if end <= c.first {
                continue;
            }
            if c.picture == 0 { &self.sheet } else { &self.pictures[c.picture - 1].1 }.bind(0);
            match c.clip {
                Some(r) => {
                    gl::enable(gl::SCISSOR);
                    let k = self.k;
                    gl::scissor((r.x * k).round() as i32, ((self.h - r.y - r.h) * k).round() as i32, (r.w * k).round() as i32, (r.h * k).round() as i32);
                }
                None => gl::disable(gl::SCISSOR),
            }
            self.mesh.draw_part(c.first, end - c.first);
        }
        gl::disable(gl::SCISSOR);
        gl::disable(gl::BLEND);
    }
}
