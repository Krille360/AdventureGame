//! Text, panels and buttons drawn on top of the picture. Rebuilt every frame.

use crate::font::Atlas;
use crate::gl::{self, Attr, Kind, Mesh, Program, Texture};
use crate::math::Rgb;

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
}
#[derive(Default, Clone, Copy)]
pub struct Mouse {
    pub pos: [f32; 2],
    pub down: bool,
    pub clicked: bool,
    pub wheel: f32,
}
pub struct Ui {
    prog: Program,
    mesh: Mesh,
    font: Texture,
    image: Texture,
    atlas: Atlas,
    verts: Vec<V>,
    idx: Vec<u32>,
    /// Size of the picture in its own units: always 1080 high.
    pub w: f32,
    pub h: f32,
    pub mouse: Mouse,
    held: Option<u64>,
    /// Set while the pointer is over something to press.
    pub hot: bool,
    pub sound: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Mid,
    Right,
}
impl Ui {
    pub fn new(atlas: Atlas) -> Ui {
        let font = Texture::new(atlas.w as u32, atlas.h as u32, Kind::R8, Some(&atlas.px), true, true);
        Ui {
            prog: Program::new("ui", include_str!("shaders/ui.vert"), include_str!("shaders/ui.frag")),
            mesh: Mesh::new::<V>(&[], &[], &[Attr::F32(0, 2), Attr::F32(1, 2), Attr::U8n(2, 4)]),
            font,
            image: Texture::new(1, 1, Kind::Rgba8, Some(&[255; 4]), true, false),
            atlas,
            verts: Vec::new(),
            idx: Vec::new(),
            w: 1920.0,
            h: 1080.0,
            mouse: Mouse::default(),
            held: None,
            hot: false,
            sound: false,
        }
    }
    /// One picture can be shown at a time, such as the map.
    pub fn set_image(&mut self, w: u32, h: u32, px: &[u8]) {
        self.image = Texture::new(w, h, Kind::Rgba8, Some(px), true, false);
    }
    pub fn begin(&mut self, w: u32, h: u32, mouse: Mouse) {
        self.h = 1080.0;
        self.w = 1080.0 * w as f32 / h.max(1) as f32;
        let k = 1080.0 / h.max(1) as f32;
        self.mouse = Mouse { pos: [mouse.pos[0] * k, mouse.pos[1] * k], ..mouse };
        if !mouse.down && !mouse.clicked {
            self.held = None;
        }
        self.verts.clear();
        self.idx.clear();
        self.hot = false;
        self.sound = false;
    }
    fn v(&mut self, x: f32, y: f32, uv: [f32; 2], c: Col) -> u32 {
        self.verts.push(V { p: [x, y], uv, c: c.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8) });
        self.verts.len() as u32 - 1
    }
    fn quad(&mut self, r: Rect, uv: [f32; 4], c: Col) {
        let a = self.v(r.x, r.y, [uv[0], uv[1]], c);
        self.v(r.x + r.w, r.y, [uv[2], uv[1]], c);
        self.v(r.x + r.w, r.y + r.h, [uv[2], uv[3]], c);
        self.v(r.x, r.y + r.h, [uv[0], uv[3]], c);
        self.idx.extend([a, a + 1, a + 2, a, a + 2, a + 3]);
    }
    /// Any convex shape with a soft edge.
    pub fn shape(&mut self, pts: &[[f32; 2]], top: Col, bottom: Col) {
        let n = pts.len();
        let (lo, hi) = pts.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p[1]), a.1.max(p[1])));
        let area: f32 = (0..n).map(|i| pts[i][0] * pts[(i + 1) % n][1] - pts[(i + 1) % n][0] * pts[i][1]).sum();
        let side = if area > 0.0 { 1.0 } else { -1.0 };
        let base = self.verts.len() as u32;
        for i in 0..n {
            let (a, p, b) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let nrm = |a: [f32; 2], b: [f32; 2]| {
                let (x, y) = (b[1] - a[1], a[0] - b[0]);
                let l = x.hypot(y).max(1e-6);
                (x / l * side, y / l * side)
            };
            let (u, w) = (nrm(a, p), nrm(p, b));
            let (mut x, mut y) = (u.0 + w.0, u.1 + w.1);
            let k = 1.0 / ((x * x + y * y) * 0.5).max(0.4);
            x *= k;
            y *= k;
            let t = (p[1] - lo) / (hi - lo).max(1e-6);
            let c: Col = std::array::from_fn(|i| top[i] + (bottom[i] - top[i]) * t);
            self.v(p[0] - x * 0.5, p[1] - y * 0.5, [-1.0; 2], c);
            self.v(p[0] + x * 0.7, p[1] + y * 0.7, [-1.0; 2], [c[0], c[1], c[2], 0.0]);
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
        let n = if k > 1.0 { 6 } else { 0 };
        let mut o = Vec::new();
        for (i, (cx, cy)) in [(r.x + r.w - k, r.y + k), (r.x + r.w - k, r.y + r.h - k), (r.x + k, r.y + r.h - k), (r.x + k, r.y + k)].into_iter().enumerate() {
            for j in 0..=n {
                let a = (i as f32 - 1.0 + j as f32 / (n.max(1)) as f32) * std::f32::consts::FRAC_PI_2;
                o.push(if n == 0 { [[r.x + r.w, r.y], [r.x + r.w, r.y + r.h], [r.x, r.y + r.h], [r.x, r.y]][i] } else { [cx + a.cos() * k, cy + a.sin() * k] });
            }
        }
        o
    }
    pub fn panel(&mut self, r: Rect, k: f32, c: Col) {
        self.shape(&Self::round(r, k), c, c);
    }
    pub fn shaded(&mut self, r: Rect, k: f32, top: Col, bottom: Col) {
        self.shape(&Self::round(r, k), top, bottom);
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
        self.ring(&Self::round(r, k), &Self::round(r.inset(w), (k - w).max(0.0)), c);
    }
    fn ring(&mut self, a: &[[f32; 2]], b: &[[f32; 2]], c: Col) {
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
    pub fn disc(&mut self, x: f32, y: f32, r: f32, c: Col) {
        self.panel(rect(x - r, y - r, r * 2.0, r * 2.0), r, c);
    }
    pub fn width(&self, font: usize, size: f32, s: &str) -> f32 {
        s.chars().map(|c| self.atlas.glyphs[font].get(&c).map_or(0.3, |g| g.advance)).sum::<f32>() * size
    }
    pub fn text(&mut self, x: f32, y: f32, font: usize, size: f32, align: Align, c: Col, s: &str) -> f32 {
        let w = self.width(font, size, s);
        let mut x = match align {
            Align::Left => x,
            Align::Mid => x - w * 0.5,
            Align::Right => x - w,
        };
        for ch in s.chars() {
            let Some(g) = self.atlas.glyphs[font].get(&ch) else {
                x += size * 0.3;
                continue;
            };
            let (r, uv, a) = (rect(x + g.off[0] * size, y + g.off[1] * size, g.size[0] * size, g.size[1] * size), g.uv, g.advance);
            if r.w > 0.0 {
                self.quad(r, uv, c);
            }
            x += a * size;
        }
        w
    }
    /// Text with a dark edge that can be read against anything.
    pub fn label(&mut self, x: f32, y: f32, font: usize, size: f32, align: Align, c: Col, s: &str) {
        let d = (size * 0.07).max(1.4);
        for (a, b) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.), (0.7, 0.9), (-0.7, 0.9), (0.7, -0.7), (-0.7, -0.7)] {
            self.text(x + a * d, y + b * d, font, size, align, [0.07, 0.05, 0.10, c[3] * 0.72], s);
        }
        self.text(x, y, font, size, align, c, s);
    }
    /// Breaks text into lines that fit. Gives the height used.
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
    pub fn paragraph(&mut self, x: f32, y: f32, w: f32, font: usize, size: f32, c: Col, s: &str) -> f32 {
        let l = self.wrap(font, size, w, s);
        for (i, t) in l.iter().enumerate() {
            self.text(x, y + i as f32 * size * 1.45, font, size, Align::Left, c, t);
        }
        l.len() as f32 * size * 1.45
    }
    pub fn picture(&mut self, r: Rect, uv: [f32; 4], c: Col) {
        self.quad(r, uv.map(|v| v + 2.0), c);
    }
    /// The picture cut to a circle.
    pub fn round_picture(&mut self, x: f32, y: f32, r: f32, uv: [f32; 4], turn: f32) {
        let base = self.v(x, y, [2.0 + (uv[0] + uv[2]) * 0.5, 2.0 + (uv[1] + uv[3]) * 0.5], [1.0; 4]);
        for i in 0..=48u32 {
            let a = i as f32 / 48.0 * std::f32::consts::TAU;
            let b = a + turn;
            let t = [2.0 + (uv[0] + uv[2]) * 0.5 + b.cos() * (uv[2] - uv[0]) * 0.5, 2.0 + (uv[1] + uv[3]) * 0.5 + b.sin() * (uv[3] - uv[1]) * 0.5];
            self.v(x + a.cos() * r, y + a.sin() * r, t, [1.0; 4]);
            if i > 0 {
                self.idx.extend([base, base + i, base + i + 1]);
            }
        }
    }
    fn id(r: Rect) -> u64 {
        ((r.x * 4.0) as i64 as u64) << 32 ^ ((r.y * 4.0) as i64 as u64) << 12 ^ r.w as u64
    }
    pub fn over(&mut self, r: Rect) -> bool {
        let o = r.has(self.mouse.pos);
        self.hot |= o;
        o
    }
    pub fn button(&mut self, r: Rect, s: &str, size: f32, chosen: bool) -> bool {
        let o = self.over(r);
        let (top, bot, ink) = if chosen {
            ([0.98, 0.83, 0.47, 1.0], [0.90, 0.64, 0.27, 1.0], [0.20, 0.10, 0.05, 1.0])
        } else if o {
            ([0.40, 0.33, 0.52, 0.97], [0.29, 0.23, 0.40, 0.97], [1.0; 4])
        } else {
            ([0.22, 0.18, 0.31, 0.92], [0.15, 0.12, 0.22, 0.92], [0.94, 0.91, 0.98, 1.0])
        };
        let k = 10f32.min(r.h * 0.3);
        self.panel(rect(r.x, r.y + 3.0, r.w, r.h), k, [0.03, 0.02, 0.06, 0.55]);
        self.shaded(r, k, top, bot);
        self.frame(r, k, 1.5, if o || chosen { [1.0, 0.86, 0.55, 0.9] } else { [0.62, 0.55, 0.75, 0.45] });
        self.text(r.x + r.w * 0.5, r.y + r.h * 0.5 + size * 0.35, 1, size, Align::Mid, ink, s);
        let hit = o && self.mouse.clicked;
        self.sound |= hit;
        hit
    }
    /// A slider from 0 to 1. Gives true while it is dragged.
    pub fn slider(&mut self, r: Rect, v: &mut f32) -> bool {
        let id = Self::id(r);
        if self.over(rect(r.x - 8.0, r.y - 6.0, r.w + 16.0, r.h + 12.0)) && self.mouse.clicked {
            self.held = Some(id);
        }
        let held = self.held == Some(id);
        if held {
            *v = ((self.mouse.pos[0] - r.x) / r.w).clamp(0.0, 1.0);
        }
        let y = r.y + r.h * 0.5;
        self.panel(rect(r.x, y - 4.0, r.w, 8.0), 4.0, [0.08, 0.06, 0.13, 0.9]);
        self.panel(rect(r.x, y - 4.0, r.w * *v, 8.0), 4.0, [0.93, 0.70, 0.36, 1.0]);
        self.disc(r.x + r.w * *v, y, 11.0, [0.12, 0.08, 0.18, 1.0]);
        self.disc(r.x + r.w * *v, y, 9.0, if held { [1.0, 0.95, 0.80, 1.0] } else { [0.97, 0.86, 0.62, 1.0] });
        held
    }
    pub fn bar(&mut self, r: Rect, v: f32, late: f32, top: Col, bottom: Col) {
        self.panel(rect(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0), (r.h + 6.0) * 0.5, [0.06, 0.04, 0.10, 0.85]);
        let w = |v: f32| (r.w * v.clamp(0.0, 1.0)).max(r.h * 0.9);
        if late > v {
            self.panel(rect(r.x, r.y, w(late), r.h), r.h * 0.5, [1.0, 0.95, 0.85, 0.75]);
        }
        if v > 0.0 {
            self.shaded(rect(r.x, r.y, w(v), r.h), r.h * 0.5, top, bottom);
            self.panel(rect(r.x + 5.0, r.y + r.h * 0.16, (w(v) - 10.0).max(1.0), r.h * 0.2), r.h * 0.1, [1.0, 1.0, 1.0, 0.28]);
        }
    }
    pub fn end(&mut self) {
        if self.idx.is_empty() {
            return;
        }
        gl::disable(gl::DEPTH_TEST);
        gl::disable(gl::CULL);
        gl::enable(gl::BLEND);
        gl::blend_func(0x0302, 0x0303);
        self.font.bind(0);
        self.image.bind(1);
        self.prog.bind().vec2("uSize", self.w, self.h).int("uFont", 0).int("uImage", 1);
        self.mesh.refill(&self.verts, Some(&self.idx));
        self.mesh.draw();
        gl::disable(gl::BLEND);
    }
}
