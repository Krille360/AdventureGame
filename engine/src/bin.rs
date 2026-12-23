//! Packed files: reads what was squeezed with deflate, and takes numbers and words out of it one by one.

struct Bits<'a> {
    d: &'a [u8],
    i: usize,
    hold: u32,
    n: u32,
}
impl Bits<'_> {
    fn take(&mut self, n: u32) -> u32 {
        while self.n < n {
            self.hold |= (*self.d.get(self.i).unwrap_or(&0) as u32) << self.n;
            self.i += 1;
            self.n += 8;
        }
        let v = self.hold & ((1u32 << n) - 1);
        self.hold >>= n;
        self.n -= n;
        v
    }
}
/// The codes of one block: how many there are of each length, and which signs they stand for.
struct Codes {
    count: [u16; 16],
    sign: Vec<u16>,
}
impl Codes {
    fn new(len: &[u8]) -> Codes {
        let mut count = [0u16; 16];
        len.iter().for_each(|&l| count[l as usize] += 1);
        count[0] = 0;
        let mut at = [0u16; 16];
        for i in 1..16 {
            at[i] = at[i - 1] + count[i - 1];
        }
        let mut sign = vec![0u16; len.len()];
        for (s, &l) in len.iter().enumerate().filter(|l| *l.1 > 0) {
            sign[at[l as usize] as usize] = s as u16;
            at[l as usize] += 1;
        }
        Codes { count, sign }
    }
    fn read(&self, b: &mut Bits) -> usize {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for l in 1..16 {
            code |= b.take(1) as i32;
            let c = self.count[l] as i32;
            if code - c < first {
                return self.sign[(index + code - first) as usize] as usize;
            }
            index += c;
            first = (first + c) << 1;
            code <<= 1;
        }
        panic!("a packed file is damaged");
    }
}
const LEN: [(u16, u8); 29] = [(3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 1), (13, 1), (15, 1), (17, 1), (19, 2), (23, 2), (27, 2), (31, 2), (35, 3), (43, 3), (51, 3), (59, 3), (67, 4), (83, 4), (99, 4), (115, 4), (131, 5), (163, 5), (195, 5), (227, 5), (258, 0)];
const BACK: [(u16, u8); 30] = [(1, 0), (2, 0), (3, 0), (4, 0), (5, 1), (7, 1), (9, 2), (13, 2), (17, 3), (25, 3), (33, 4), (49, 4), (65, 5), (97, 5), (129, 6), (193, 6), (257, 7), (385, 7), (513, 8), (769, 8), (1025, 9), (1537, 9), (2049, 10), (3073, 10), (4097, 11), (6145, 11), (8193, 12), (12289, 12), (16385, 13), (24577, 13)];

/// Unpacks deflate, with the full size written in front as four bytes.
pub fn unpack(d: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(u32::from_le_bytes(d[..4].try_into().unwrap()) as usize);
    let mut b = Bits { d, i: 4, hold: 0, n: 0 };
    loop {
        let last = b.take(1);
        let kind = b.take(2);
        if kind == 0 {
            (b.hold, b.n) = (0, 0);
            let n = u16::from_le_bytes([b.d[b.i], b.d[b.i + 1]]) as usize;
            out.extend(&b.d[b.i + 4..b.i + 4 + n]);
            b.i += 4 + n;
        } else {
            let (lit, back) = if kind == 1 {
                let l: Vec<u8> = (0..288).map(|i| if i < 144 { 8 } else if i < 256 { 9 } else if i < 280 { 7 } else { 8 }).collect();
                (Codes::new(&l), Codes::new(&[5; 30]))
            } else {
                let (nl, nd, nc) = (b.take(5) as usize + 257, b.take(5) as usize + 1, b.take(4) as usize + 4);
                let mut l = [0u8; 19];
                for i in &[16usize, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15][..nc] {
                    l[*i] = b.take(3) as u8;
                }
                let c = Codes::new(&l);
                let mut l: Vec<u8> = Vec::new();
                while l.len() < nl + nd {
                    let (v, n) = match c.read(&mut b) {
                        16 => (l[l.len() - 1], 3 + b.take(2)),
                        17 => (0, 3 + b.take(3)),
                        18 => (0, 11 + b.take(7)),
                        s => (s as u8, 1),
                    };
                    l.resize(l.len() + n as usize, v);
                }
                (Codes::new(&l[..nl]), Codes::new(&l[nl..]))
            };
            loop {
                let s = lit.read(&mut b);
                if s < 256 {
                    out.push(s as u8);
                } else if s == 256 {
                    break;
                } else {
                    let (n, x) = LEN[s - 257];
                    let n = n as usize + b.take(x as u32) as usize;
                    let (f, x) = BACK[back.read(&mut b)];
                    let from = out.len() - f as usize - b.take(x as u32) as usize;
                    (0..n).for_each(|i| out.push(out[from + i]));
                }
            }
        }
        if last == 1 {
            return out;
        }
    }
}

pub struct Bin {
    d: Vec<u8>,
    i: usize,
}
impl Bin {
    pub fn new(packed: &[u8]) -> Bin {
        Bin { d: unpack(packed), i: 0 }
    }
    fn next<const N: usize>(&mut self) -> [u8; N] {
        self.i += N;
        self.d[self.i - N..self.i].try_into().unwrap()
    }
    pub fn u8(&mut self) -> u8 {
        self.next::<1>()[0]
    }
    pub fn i16(&mut self) -> i16 {
        i16::from_le_bytes(self.next())
    }
    pub fn i32(&mut self) -> i32 {
        i32::from_le_bytes(self.next())
    }
    pub fn f32(&mut self) -> f32 {
        f32::from_le_bytes(self.next())
    }
    pub fn floats<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| self.f32())
    }
    pub fn text(&mut self) -> String {
        let n = self.i16() as usize;
        self.i += n;
        String::from_utf8_lossy(&self.d[self.i - n..self.i]).into_owned()
    }
    pub fn rgb(&mut self) -> crate::Rgb {
        crate::hex(self.i32() as u32)
    }
    pub fn list<T>(&mut self, mut f: impl FnMut(&mut Bin) -> T) -> Vec<T> {
        let n = self.i32();
        (0..n).map(|_| f(self)).collect()
    }
    pub fn done(&self) -> bool {
        self.i == self.d.len()
    }
}
