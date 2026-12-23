//! Reads TrueType fonts and draws their letters.

use crate::paint::{coverage, Line, Quad, Seg, To};
use std::collections::HashMap;

pub struct Font {
    data: &'static [u8],
    loca: usize,
    glyf: usize,
    long: bool,
    hmtx: usize,
    metrics: usize,
    pub units: f32,
    pub ascent: f32,
    map: HashMap<char, u16>,
}
impl Font {
    pub fn new(data: &'static [u8]) -> Font {
        let u16_ = |o: usize| u16::from_be_bytes([data[o], data[o + 1]]) as usize;
        let u32_ = |o: usize| u32::from_be_bytes(data[o..o + 4].try_into().unwrap()) as usize;
        let table = |tag: &[u8]| (0..u16_(4)).map(|i| 12 + i * 16).find(|&o| &data[o..o + 4] == tag).map(|o| u32_(o + 8)).expect("font table");
        let (head, hhea, cmap) = (table(b"head"), table(b"hhea"), table(b"cmap"));
        let mut map = HashMap::new();
        // format 4 covers every letter the game uses
        let sub = (0..u16_(cmap + 2)).map(|i| cmap + u32_(cmap + 8 + i * 8)).find(|&o| u16_(o) == 4).expect("cmap 4");
        let n = u16_(sub + 6) / 2;
        let (end, start) = (sub + 14, sub + 16 + n * 2);
        let (delta, range) = (start + n * 2, start + n * 4);
        for i in 0..n {
            for c in u16_(start + i * 2)..=u16_(end + i * 2).min(0xfffe) {
                let r = u16_(range + i * 2);
                let g = if r == 0 { c } else { u16_(range + i * 2 + r + (c - u16_(start + i * 2)) * 2) };
                if g != 0 {
                    if let Some(ch) = char::from_u32(c as u32) {
                        map.insert(ch, (g + u16_(delta + i * 2)) as u16);
                    }
                }
            }
        }
        Font {
            data,
            loca: table(b"loca"),
            glyf: table(b"glyf"),
            long: u16_(head + 50) == 1,
            hmtx: table(b"hmtx"),
            metrics: u16_(hhea + 34),
            units: u16_(head + 18) as f32,
            ascent: u16_(hhea + 4) as f32,
            map,
        }
    }
    fn u16(&self, o: usize) -> usize {
        u16::from_be_bytes([self.data[o], self.data[o + 1]]) as usize
    }
    fn i16(&self, o: usize) -> f32 {
        i16::from_be_bytes([self.data[o], self.data[o + 1]]) as f32
    }
    pub fn has(&self, c: char) -> bool {
        self.map.contains_key(&c)
    }
    pub fn advance(&self, c: char) -> f32 {
        let g = *self.map.get(&c).unwrap_or(&0) as usize;
        self.u16(self.hmtx + g.min(self.metrics - 1) * 4) as f32 / self.units
    }
    fn outline(&self, g: usize, out: &mut Vec<Seg>, dx: f32, dy: f32, scale: [f32; 2]) {
        let at = |i: usize| if self.long { u32::from_be_bytes(self.data[self.loca + i * 4..][..4].try_into().unwrap()) as usize } else { self.u16(self.loca + i * 2) * 2 };
        let (o, end) = (self.glyf + at(g), self.glyf + at(g + 1));
        if o == end {
            return;
        }
        let n = self.i16(o) as i32;
        let mut p = o + 10;
        if n < 0 {
            // put together from other letters, such as Å from A and a ring
            loop {
                let (flags, part) = (self.u16(p), self.u16(p + 2));
                p += 4;
                let (x, y) = if flags & 1 != 0 { (self.i16(p), self.i16(p + 2)) } else { (self.data[p] as i8 as f32, self.data[p + 1] as i8 as f32) };
                p += if flags & 1 != 0 { 4 } else { 2 };
                let f2 = |o| self.i16(o) / 16384.0;
                let mut s = [1.0, 1.0];
                if flags & 8 != 0 {
                    s = [f2(p); 2];
                    p += 2;
                } else if flags & 0x40 != 0 {
                    s = [f2(p), f2(p + 2)];
                    p += 4;
                } else if flags & 0x80 != 0 {
                    s = [f2(p), f2(p + 6)];
                    p += 8;
                }
                self.outline(part, out, dx + x * scale[0], dy + y * scale[1], [s[0] * scale[0], s[1] * scale[1]]);
                if flags & 0x20 == 0 {
                    return;
                }
            }
        }
        let ends: Vec<usize> = (0..n as usize).map(|i| self.u16(p + i * 2)).collect();
        p += n as usize * 2;
        p += 2 + self.u16(p);
        let total = ends.last().map_or(0, |e| e + 1);
        let mut flags = Vec::with_capacity(total);
        while flags.len() < total {
            let f = self.data[p];
            p += 1;
            flags.push(f);
            if f & 8 != 0 {
                for _ in 0..self.data[p] {
                    flags.push(f);
                }
                p += 1;
            }
        }
        let mut axis = |short: u8, same: u8| {
            let mut v = 0.0;
            flags
                .iter()
                .map(|f| {
                    if f & short != 0 {
                        v += if f & same != 0 { self.data[p] as f32 } else { -(self.data[p] as f32) };
                        p += 1;
                    } else if f & same == 0 {
                        v += self.i16(p);
                        p += 2;
                    }
                    v
                })
                .collect::<Vec<f32>>()
        };
        let (xs, ys) = (axis(2, 16), axis(4, 32));
        let mut first = 0;
        for e in ends {
            let len = e + 1 - first;
            let pt = |i: usize| {
                let k = first + i % len;
                (xs[k] * scale[0] + dx, ys[k] * scale[1] + dy, flags[k] & 1 != 0)
            };
            let mid = |a: (f32, f32, bool), b: (f32, f32, bool)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            let s = (0..len).find(|&i| pt(i).2);
            let begin = s.map_or_else(|| mid(pt(0), pt(len - 1)), |i| (pt(i).0, pt(i).1));
            out.push(To(begin.0, begin.1));
            let off = s.map_or(0, |i| i + 1);
            let mut i = 0;
            while i < len {
                let a = pt(off + i);
                if a.2 {
                    out.push(Line(a.0, a.1));
                } else {
                    let b = pt(off + i + 1);
                    let m = if i + 1 >= len { begin } else if b.2 { (b.0, b.1) } else { mid(a, b) };
                    out.push(Quad(a.0, a.1, m.0, m.1));
                    if b.2 {
                        i += 1;
                    }
                }
                i += 1;
            }
            first = e + 1;
        }
    }
}

pub struct Glyph {
    /// Place in the atlas.
    pub uv: [f32; 4],
    /// Offset from the pen and size, as parts of the letter height.
    pub off: [f32; 2],
    pub size: [f32; 2],
    pub advance: f32,
}
/// Letters drawn once into one picture, sharp from small text to headings.
pub struct Atlas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
    pub glyphs: Vec<HashMap<char, Glyph>>,
}
impl Atlas {
    /// Each font is drawn at its own pixel size.
    pub fn new(fonts: &[(&Font, f32)], letters: &str) -> Atlas {
        let (w, h) = (1024usize, 1024usize);
        let mut a = Atlas { w, h, px: vec![0; w * h], glyphs: Vec::new() };
        let (mut x, mut y, mut row) = (2usize, 2usize, 0usize);
        for (f, size) in fonts {
            let mut set = HashMap::new();
            let k = size / f.units;
            for c in letters.chars().filter(|c| f.has(*c)) {
                let mut path = Vec::new();
                f.outline(f.map[&c] as usize, &mut path, 0.0, 0.0, [1.0, 1.0]);
                let pts = path.iter().flat_map(|s| match *s {
                    To(a, b) | Line(a, b) => vec![(a, b)],
                    Quad(a, b, c, d) => vec![(a, b), (c, d)],
                    _ => vec![],
                });
                let b = pts.fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]);
                let mut g = Glyph { uv: [0.0; 4], off: [0.0; 2], size: [0.0; 2], advance: f.advance(c) };
                if !path.is_empty() {
                    let (x0, y1) = ((b[0] * k).floor() - 1.0, (b[3] * k).ceil() + 1.0);
                    let (gw, gh) = (((b[2] * k).ceil() + 1.0 - x0) as usize, (y1 - (b[1] * k).floor() + 1.0) as usize);
                    if x + gw + 2 > w {
                        (x, y, row) = (2, y + row + 2, 0);
                    }
                    assert!(y + gh < h, "the letters do not fit");
                    let c = coverage(&path, gw, gh, |px, py| (px * k - x0, y1 - py * k));
                    for r in 0..gh {
                        for q in 0..gw {
                            a.px[(y + r) * w + x + q] = (c[r * gw + q] * 255.0).round() as u8;
                        }
                    }
                    g.uv = [x as f32 / w as f32, y as f32 / h as f32, (x + gw) as f32 / w as f32, (y + gh) as f32 / h as f32];
                    g.off = [x0 / size, -y1 / size];
                    g.size = [gw as f32 / size, gh as f32 / size];
                    x += gw + 2;
                    row = row.max(gh);
                }
                set.insert(c, g);
            }
            a.glyphs.push(set);
        }
        a
    }
}
