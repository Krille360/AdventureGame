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
    /// The letters of a line as shapes, with the baseline's left end at a point and y growing downwards.
    pub fn line(&self, text: &str, x: f32, y: f32, size: f32) -> Vec<Seg> {
        let (mut out, mut at, k) = (Vec::new(), 0.0, size / self.units);
        for c in text.chars() {
            let mut one = Vec::new();
            self.outline(*self.map.get(&c).unwrap_or(&0) as usize, &mut one, 0.0, 0.0, [1.0, 1.0]);
            let f = |a: f32, b: f32| (x + at + a * k, y - b * k);
            out.extend(one.into_iter().map(|s| match s {
                To(a, b) => To(f(a, b).0, f(a, b).1),
                Line(a, b) => Line(f(a, b).0, f(a, b).1),
                Quad(a, b, c, d) => Quad(f(a, b).0, f(a, b).1, f(c, d).0, f(c, d).1),
                s => s,
            }));
            at += self.advance(c) * size;
        }
        out
    }
    pub fn width(&self, text: &str, size: f32) -> f32 {
        text.chars().map(|c| self.advance(c)).sum::<f32>() * size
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
impl Font {
    /// The outline of one letter with its foot on the line, `y` downwards.
    pub fn letter(&self, c: char, size: f32) -> Vec<Seg> {
        self.line(&c.to_string(), 0.0, 0.0, size)
    }
}
