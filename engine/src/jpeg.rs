//! Reads photographs and paintings kept as plain (not progressive) JPEG files.

const ZIG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];
#[derive(Clone, Default)]
struct Codes {
    count: [u16; 17],
    sign: Vec<u8>,
}
struct Bits<'a> {
    d: &'a [u8],
    i: usize,
    hold: u32,
    n: u32,
}
impl Bits<'_> {
    fn bit(&mut self) -> u32 {
        if self.n == 0 {
            let b = self.d.get(self.i).copied().unwrap_or(0);
            // a full byte is followed by an empty one, so that it cannot be taken for a marker
            self.i += if b == 0xff { 2 } else { 1 };
            (self.hold, self.n) = (b as u32, 8);
        }
        self.n -= 1;
        self.hold >> self.n & 1
    }
    fn read(&mut self, c: &Codes) -> u8 {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for l in 1..17 {
            code |= self.bit() as i32;
            let n = c.count[l] as i32;
            if code - n < first {
                return c.sign.get((index + code - first) as usize).copied().unwrap_or(0);
            }
            index += n;
            first = (first + n) << 1;
            code <<= 1;
        }
        0
    }
    fn number(&mut self, n: u32) -> i32 {
        let v = (0..n).fold(0i32, |v, _| v << 1 | self.bit() as i32);
        if n > 0 && v < 1 << (n - 1) { v - (1 << n) + 1 } else { v }
    }
}
#[derive(Clone, Default)]
struct Part {
    id: u8,
    h: usize,
    v: usize,
    q: usize,
    dc: usize,
    ac: usize,
    last: i32,
    wide: usize,
    px: Vec<u8>,
}
/// Width, height and four bytes for each pixel.
pub fn read(d: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let mut quant = [[0i32; 64]; 4];
    let (mut dc, mut ac) = (vec![Codes::default(); 4], vec![Codes::default(); 4]);
    let mut parts: Vec<Part> = Vec::new();
    let (mut w, mut h, mut every) = (0usize, 0usize, 0usize);
    let word = |i: usize| Some((*d.get(i)? as usize) << 8 | *d.get(i + 1)? as usize);
    let mut cos = [[0.0f32; 8]; 8];
    for (x, row) in cos.iter_mut().enumerate() {
        for (u, c) in row.iter_mut().enumerate() {
            *c = ((2 * x + 1) as f32 * u as f32 * std::f32::consts::PI / 16.0).cos() * if u == 0 { 0.125f32.sqrt() } else { 0.5 };
        }
    }
    let mut i = 2;
    loop {
        let mark = *d.get(i + 1)?;
        let len = word(i + 2)?;
        let b = d.get(i + 4..i + 2 + len)?;
        match mark {
            0xdb => {
                let mut k = 0;
                while k < b.len() {
                    let (wide, t) = (b[k] >> 4 > 0, (b[k] & 3) as usize);
                    k += 1;
                    for z in ZIG {
                        quant[t][z] = if wide { (*b.get(k)? as i32) << 8 | *b.get(k + 1)? as i32 } else { *b.get(k)? as i32 };
                        k += 1 + wide as usize;
                    }
                }
            }
            0xc4 => {
                let mut k = 0;
                while k + 17 <= b.len() {
                    let mut c = Codes::default();
                    let n = (1..17).map(|l| { c.count[l] = b[k + l] as u16; b[k + l] as usize }).sum::<usize>();
                    c.sign = b.get(k + 17..k + 17 + n)?.to_vec();
                    (if b[k] >> 4 == 0 { &mut dc } else { &mut ac })[(b[k] & 3) as usize] = c;
                    k += 17 + n;
                }
            }
            0xc0 | 0xc1 => {
                (h, w) = ((b[1] as usize) << 8 | b[2] as usize, (b[3] as usize) << 8 | b[4] as usize);
                for p in b[6..].chunks_exact(3) {
                    parts.push(Part { id: p[0], h: (p[1] >> 4) as usize, v: (p[1] & 15) as usize, q: (p[2] & 3) as usize, ..Default::default() });
                }
            }
            0xc2 => return None,
            0xdd => every = (b[0] as usize) << 8 | b[1] as usize,
            0xda => {
                for s in b[1..].chunks_exact(2).take(b[0] as usize) {
                    let p = parts.iter_mut().find(|p| p.id == s[0])?;
                    (p.dc, p.ac) = ((s[1] >> 4 & 3) as usize, (s[1] & 3) as usize);
                }
                i += 2 + len;
                break;
            }
            _ => {}
        }
        i += 2 + len;
    }
    let (hm, vm) = (parts.iter().map(|p| p.h).max()?, parts.iter().map(|p| p.v).max()?);
    let (across, down) = (w.div_ceil(8 * hm), h.div_ceil(8 * vm));
    for p in &mut parts {
        p.wide = across * p.h * 8;
        p.px = vec![0; p.wide * down * p.v * 8];
    }
    let mut bits = Bits { d, i, hold: 0, n: 0 };
    for m in 0..across * down {
        if every > 0 && m > 0 && m % every == 0 {
            bits.n = 0;
            bits.i += 2;
            parts.iter_mut().for_each(|p| p.last = 0);
        }
        for p in &mut parts {
            for b in 0..p.h * p.v {
                let mut f = [0.0f32; 64];
                let n = bits.read(&dc[p.dc]) as u32;
                p.last += bits.number(n);
                f[0] = (p.last * quant[p.q][0]) as f32;
                let mut k = 1;
                let mut flat = true;
                while k < 64 {
                    let s = bits.read(&ac[p.ac]);
                    let (run, n) = ((s >> 4) as usize, (s & 15) as u32);
                    if n == 0 {
                        if run < 15 {
                            break;
                        }
                        k += 16;
                        continue;
                    }
                    k += run;
                    if k > 63 {
                        break;
                    }
                    f[ZIG[k]] = (bits.number(n) * quant[p.q][ZIG[k]]) as f32;
                    flat = false;
                    k += 1;
                }
                let (x0, y0) = (((m % across) * p.h + b % p.h) * 8, ((m / across) * p.v + b / p.h) * 8);
                if flat {
                    let v = (f[0] / 8.0 + 128.5).clamp(0.0, 255.0) as u8;
                    (0..8).for_each(|y| p.px[(y0 + y) * p.wide + x0..][..8].fill(v));
                    continue;
                }
                // first along the rows, then down the columns
                let mut t = [0.0f32; 64];
                for r in 0..8 {
                    for x in 0..8 {
                        t[r * 8 + x] = (0..8).map(|u| f[r * 8 + u] * cos[x][u]).sum();
                    }
                }
                for y in 0..8 {
                    for x in 0..8 {
                        let v: f32 = (0..8).map(|u| t[u * 8 + x] * cos[y][u]).sum();
                        p.px[(y0 + y) * p.wide + x0 + x] = (v + 128.5).clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
    }
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let at = |p: &Part| p.px[(y * p.v / vm) * p.wide + x * p.h / hm] as f32;
            let l = at(&parts[0]);
            let (b, r) = if parts.len() > 2 { (at(&parts[1]) - 128.0, at(&parts[2]) - 128.0) } else { (0.0, 0.0) };
            for v in [l + 1.402 * r, l - 0.344136 * b - 0.714136 * r, l + 1.772 * b] {
                out.push((v + 0.5).clamp(0.0, 255.0) as u8);
            }
            out.push(255);
        }
    }
    Some((w as u32, h as u32, out))
}
#[cfg(test)]
mod tests {
    #[test]
    fn rubbish_is_turned_away() {
        assert!(super::read(b"").is_none());
        assert!(super::read(&[0xff, 0xd8, 0xff, 0xda, 0, 9, 1, 2, 3]).is_none());
    }
}
