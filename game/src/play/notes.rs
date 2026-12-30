//! The notes on the quest board in the houses of the Guild, painted anew whenever they change.

use super::quests::Quest;
use super::*;
use ink::paint::*;
use ink::render::Figure;

pub struct Board {
    paint: gl::Texture,
    mesh: gl::Mesh,
    seen: Vec<u32>,
}
const W: usize = 1400;
const H: usize = 820;
/// Half its width and half its height.
const SIZE: (f32, f32) = (1.25, 0.74);
/// The nearest one, and how far off that is.
fn nearest(p: Vec3) -> (Vec3, f32, f32) {
    let h = lore::places::HOUSES.iter().filter(|h| h.what == lore::places::Use::Guild).min_by(|a, b| (a.x - p.x).hypot(a.z - p.z).total_cmp(&(b.x - p.x).hypot(b.z - p.z))).unwrap();
    let (q, yaw) = crate::world::built::houses::pinboard(h);
    (q, yaw, (q - p).flat())
}

impl Board {
    fn new(l: &[Quest]) -> Board {
        let f = crate::ui::fonts();
        let (head, bold) = (&f[crate::ui::HEAD_F], &f[crate::ui::BOLD]);
        let mut c = Canvas::new(W, H);
        let mut r = Rng::new(99);
        let boxed = |x: f32, y: f32, w: f32, h: f32| vec![Seg::To(x, y), Seg::Line(x + w, y), Seg::Line(x + w, y + h), Seg::Line(x, y + h)];
        c.fill(&boxed(0., 0., W as f32, H as f32), Fill::Flat(hex(0x9a7048), 1.0));
        for i in 0..1500 {
            let q = boxed(r.f() * W as f32, r.f() * H as f32, 3.0 + r.f() * 7.0, 2.0 + r.f() * 4.0);
            c.fill(&q, Fill::Flat(hex([0x8a6240, 0xa97d53, 0x7d5838][i % 3]), 1.0));
        }
        let (cw, ch) = (W as f32 / 6.0, H as f32 / 2.0);
        for (i, q) in l.iter().take(12).enumerate() {
            let (mx, my) = (((i % 6) as f32 + 0.5) * cw, ((i / 6) as f32 + 0.5) * ch);
            let (s, k) = ((r.f() - 0.5) * 0.12).sin_cos();
            // everything on a note is askew in the same way
            let turn = |v: Vec<Seg>| -> Vec<Seg> {
                let t = |x: f32, y: f32| (mx + x * k - y * s, my + x * s + y * k);
                v.into_iter().map(|g| match g {
                    Seg::To(a, b) => Seg::To(t(a, b).0, t(a, b).1),
                    Seg::Line(a, b) => Seg::Line(t(a, b).0, t(a, b).1),
                    Seg::Quad(a, b, c, d) => Seg::Quad(t(a, b).0, t(a, b).1, t(c, d).0, t(c, d).1),
                    Seg::Cubic(a, b, c, d, e, f) => Seg::Cubic(t(a, b).0, t(a, b).1, t(c, d).0, t(c, d).1, t(e, f).0, t(e, f).1),
                }).collect()
            };
            let (w, h) = (cw * 0.86, ch * 0.86);
            let ink = Fill::Flat(hex(0x241d2e), 1.0);
            c.fill(&turn(boxed(-w / 2. + 6., -h / 2. + 8., w, h)), Fill::Flat(hex(0), 0.27));
            c.fill(&turn(boxed(-w / 2. - 1.5, -h / 2. - 1.5, w + 3., h + 3.)), ink.clone());
            c.fill(&turn(boxed(-w / 2. + 1.5, -h / 2. + 1.5, w - 3., h - 3.)), Fill::Flat(hex(if q.key.starts_with("ore:") { 0xf2e8d2 } else { 0xe9dcb8 }), 1.0));
            let mut y = -h / 2. + 62.;
            let write = |c: &mut Canvas, f: &font::Font, t: &str, x: f32, y: f32, size: f32, mid: bool, col: Fill| {
                let x = if mid { x - f.width(t, size) / 2.0 } else { x };
                c.fill(&turn(f.line(t, x, y, size)), col);
            };
            let mut line = String::new();
            for t in q.title.split(' ').chain([""]) {
                let next = if line.is_empty() { t.to_string() } else { format!("{line} {t}") };
                if t.is_empty() || head.width(&next, 25.) > w * 0.86 {
                    write(&mut c, head, &line, 0., y, 25., true, ink.clone());
                    y += 30.;
                    line = t.to_string();
                } else {
                    line = next;
                }
            }
            y -= 30.;
            for k in 0..5 {
                c.fill(&turn(boxed(-w * 0.38, y + 26. + k as f32 * 17., w * (0.5 + r.f() * 0.26), 4.)), Fill::Flat(hex(0x6b5d63), 1.0));
            }
            write(&mut c, head, q.rank, -w * 0.24, h / 2. - 26., 46., true, Fill::Flat(hex(if q.rank.len() > 1 { 0xa93a3f } else { 0x35507f }), 1.0));
            write(&mut c, bold, &format!("{} g", shop::thousands(q.gold as f64)), w * 0.2, h / 2. - 32., 27., true, Fill::Flat(hex(0x8a6a2c), 1.0));
            c.fill(&turn(ellipse(0., -h / 2. + 14., 12.5, 12.5).to_vec()), ink);
            c.fill(&turn(ellipse(0., -h / 2. + 14., 10., 10.).to_vec()), Fill::Flat(hex(0xa93a3f), 1.0));
        }
        let (a, b) = SIZE;
        let v: Vec<SkinVert> = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].into_iter().map(|(x, y)| SkinVert { v: vert(v3(x * a, y * b, 0.), v3(0., 0., 1.), Rgb(255, 255, 255), mat::PICTURE, 5), bones: [0; 4], weights: [255, 0, 0, 0], uv: [0.5 + x * 0.5, 0.5 - y * 0.5] }).collect();
        Board { paint: gl::Texture::new(W as u32, H as u32, gl::Kind::Rgba8, Some(&c.px), true, true), mesh: gl::Mesh::new(&v, &[0, 1, 2, 0, 2, 3], &SKINNED), seen: l.iter().map(|q| q.id).collect() }
    }
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>, eye: Vec3) {
        let (at, yaw, far) = nearest(eye);
        if far < 24.0 {
            s.figures.push(Figure { contact: [[0.;4];4], eyes: [0.;4], gaze: [0.;2], speech: None, only: None, shadow_mesh: None, mesh: &self.mesh, bones: vec![Mat4::trs(at, Quat::axis(Vec3::Y, yaw), Vec3::ONE)], face: Some(&self.paint), mood: [1.0, 1.0, 0.0, 0.0], flash: [0.0; 4], centre: at, radius: 2.0 });
        }
    }
}
impl Play {
    /// Looks after the board while one is near it.
    pub fn pin_notes(&mut self) {
        if nearest(self.men[0].pos).2 > 30.0 {
            return;
        }
        let l = self.board();
        if self.notes.as_ref().is_none_or(|b| b.seen.iter().copied().ne(l.iter().map(|q| q.id))) {
            self.notes = Some(Board::new(&l));
        }
    }
}
