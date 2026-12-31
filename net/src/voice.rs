//! Voices, made small enough to be sent. Sound comes as 16 000 numbers a second between -1 and 1, and every fortieth of a
//! second and a half of it (`PIECE` numbers, 40 ms) becomes a piece of about 120 bytes. Every piece can be understood
//! without those before it, so that whoever comes near in the middle of a word hears the rest.
//!
//! The sound is taken apart into tones (`turn`). How loud each of twenty bands is is written first, and then the tones
//! themselves, the coarser the louder the band is around them: an ear does not hear what stands right beside something
//! loud. What comes out as nothing is filled with a little hiss. How likely each number is follows from how loud its band
//! is, and what is likely takes little room (`Writer`). All of that is worked out with whole numbers, or with nothing but
//! sums and products, so that it is the same on every computer.

use std::f32::consts::PI;
use std::sync::OnceLock;

pub const RATE: usize = 16_000;
/// Tones that are looked at together, and how many of those make a piece.
const HOP: usize = 320;
const HOPS: usize = 2;
pub const PIECE: usize = HOP * HOPS;
/// No piece is larger than this, whatever is said.
pub const LONGEST: usize = 160;
/// How large one should be.
const ROOM: usize = 118;
const BANDS: usize = 20;
const EDGES: [usize; BANDS + 1] = [0, 4, 8, 12, 16, 20, 24, 28, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 240, 288];
/// Loudness goes in steps of one and a half decibels: four of them double it.
const QUIET: i32 = 2;
const LOUD: i32 = 56;

/// The waves the sound is taken apart into, and the hill it is seen through.
struct Waves {
    table: Vec<f32>,
    hill: [f32; 2 * HOP],
    /// How likely it is that a number is nothing, and that one goes on being larger, by how much louder the band is than
    /// the steps it is written in.
    odds: [(u32, u32); 64],
}
fn waves() -> &'static Waves {
    static W: OnceLock<Waves> = OnceLock::new();
    W.get_or_init(|| Waves {
        table: (0..HOP * HOP).map(|i| ((i / HOP) as f32 + 0.5) * ((i % HOP) as f32 + 0.5) * PI / HOP as f32).map(|a| a.cos() * (2.0 / HOP as f32).sqrt()).collect(),
        hill: std::array::from_fn(|i| ((i as f32 + 0.5) * PI / (2 * HOP) as f32).sin()),
        odds: std::array::from_fn(|d| {
            // e to the power of -a, by nothing but products
            let fall = |a: f64| (0..20).fold(1.0 - a / 1048576.0, |v: f64, _| v * v);
            // how many steps loud: a doubling for every four, counted from an eighth of one
            let mut loud = 0.125f64;
            for _ in 0..d {
                loud *= 1.189_207_115_002_721;
            }
            let a = std::f64::consts::SQRT_2 / loud;
            let p = |v: f64| ((v * 65536.0) as u32).clamp(300, 65236);
            (p(1.0 - fall(a * 0.5)), p(fall(a)))
        }),
    })
}
/// Sound to tones, and tones to sound: it is the same thing both ways.
fn turn(x: &[f32; HOP]) -> [f32; HOP] {
    let t = &waves().table;
    std::array::from_fn(|k| {
        let mut sum = [0.0f32; 8];
        for (a, b) in x.chunks_exact(8).zip(t[k * HOP..(k + 1) * HOP].chunks_exact(8)) {
            for i in 0..8 {
                sum[i] += a[i] * b[i];
            }
        }
        sum.iter().sum()
    })
}

/// Writes yes and no, each in as little room as how likely it was.
#[derive(Default)]
struct Writer {
    out: Vec<u8>,
    low: u64,
    wide: u64,
}
impl Writer {
    fn new() -> Writer {
        Writer { out: Vec::new(), low: 0, wide: 1 << 32 }
    }
    /// `p` of 65536 is how likely a yes is.
    fn put(&mut self, yes: bool, p: u32) {
        let cut = (self.wide * p as u64) >> 16;
        if yes {
            self.wide = cut;
        } else {
            self.low += cut;
            self.wide -= cut;
        }
        while self.wide <= 1 << 24 {
            if self.low >= 1 << 32 {
                self.carry();
            }
            self.out.push((self.low >> 24) as u8);
            self.low = (self.low << 8) & 0xffff_ffff;
            self.wide <<= 8;
        }
        if self.low >= 1 << 32 {
            self.carry();
            self.low &= 0xffff_ffff;
        }
    }
    fn carry(&mut self) {
        for b in self.out.iter_mut().rev() {
            *b = b.wrapping_add(1);
            if *b != 0 {
                break;
            }
        }
        self.low &= 0xffff_ffff;
    }
    fn end(mut self) -> Vec<u8> {
        // anything between `low` and `low + wide` will do: the one with the most nothings at the end
        let v = (self.low + self.wide - 1) & !((1 << 24) - 1);
        let v = if v >= self.low { v } else { self.low + self.wide - 1 };
        if v >= 1 << 32 {
            self.carry();
        }
        let v = v & 0xffff_ffff;
        self.out.extend([(v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8]);
        while self.out.last() == Some(&0) {
            self.out.pop();
        }
        self.out
    }
}
struct Reader<'a> {
    from: &'a [u8],
    at: usize,
    low: u64,
    wide: u64,
}
impl<'a> Reader<'a> {
    fn new(from: &'a [u8]) -> Reader<'a> {
        let mut r = Reader { from, at: 0, low: 0, wide: 1 << 32 };
        (0..4).for_each(|_| r.more());
        r
    }
    fn more(&mut self) {
        self.low = self.low << 8 | self.from.get(self.at).copied().unwrap_or(0) as u64;
        self.at += 1;
    }
    fn get(&mut self, p: u32) -> bool {
        let cut = (self.wide * p as u64) >> 16;
        let yes = self.low < cut;
        if yes {
            self.wide = cut;
        } else {
            self.low -= cut;
            self.wide -= cut;
        }
        while self.wide <= 1 << 24 {
            self.wide <<= 8;
            self.more();
        }
        yes
    }
}
/// The same way through a piece for whoever writes it and whoever reads it.
trait Pen {
    fn bit(&mut self, yes: bool, p: u32) -> bool;
    /// A whole number that is mostly near nothing.
    fn small(&mut self, v: i32, zero: u32, more: u32) -> i32 {
        if self.bit(v == 0, zero) {
            return 0;
        }
        let minus = self.bit(v < 0, 32768);
        let mut n = 1;
        while n < 60 && self.bit(v.abs() > n, more) {
            n += 1;
        }
        if minus { -n } else { n }
    }
}
impl Pen for Writer {
    fn bit(&mut self, yes: bool, p: u32) -> bool {
        self.put(yes, p);
        yes
    }
}
impl Pen for Reader<'_> {
    fn bit(&mut self, _: bool, p: u32) -> bool {
        self.get(p)
    }
}
/// How fine the steps of a band are, for how loud it is and how much room there is.
fn step(loud: i32, room: i32) -> i32 {
    room + loud * 5 / 8
}
fn size(steps: i32) -> f32 {
    // sums and products only, for the same reason as above
    let mut v = if steps < 0 { 1.0f32 / (1u64 << ((-steps) as u32).div_ceil(4)) as f32 } else { (1u64 << (steps / 4)) as f32 };
    for _ in 0..steps.rem_euclid(4) {
        v *= 1.189_207_1;
    }
    v / 32768.0
}
/// Goes through one moment: how loud the bands are and all the tones in them. Whoever reads gets them back in `tones`.
fn moment(pen: &mut impl Pen, loud: &mut [i32; BANDS], before: Option<&[i32; BANDS]>, tones: &mut [i32; HOP], room: i32) {
    let mut last = 20;
    for b in 0..BANDS {
        // beside the band below, or beside what it was the moment before
        let guess = match before {
            Some(l) => (l[b] * 3 + (l[b] + if b > 0 { loud[b - 1] - l[b - 1] } else { 0 })) / 4,
            None => last,
        };
        let d = pen.small(loud[b] - guess, if before.is_some() { 15000 } else { 9000 }, if before.is_some() { 38000 } else { 48000 });
        loud[b] = (guess + d).clamp(QUIET, LOUD);
        last = loud[b];
        let over = loud[b] - step(loud[b], room);
        let at = &mut tones[EDGES[b]..EDGES[b + 1]];
        if loud[b] <= QUIET || over < -5 {
            at.fill(0);
            continue;
        }
        let (zero, more) = waves().odds[(over + 12).clamp(0, 63) as usize];
        for t in at {
            *t = pen.small(*t, zero, more);
        }
    }
}

/// How loud something was, 0 to 1, and how bright: what a mouth looks like that says it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shape {
    pub loud: f32,
    /// 0 for an o and 1 for an e.
    pub bright: f32,
}

pub struct Packer {
    last: [f32; HOP],
}
impl Default for Packer {
    fn default() -> Packer {
        Packer { last: [0.0; HOP] }
    }
}
/// Folds two halves of what is seen through the hill into one, so that nothing is told twice.
fn fold(a: &[f32], b: &[f32]) -> [f32; HOP] {
    let (h, m) = (&waves().hill, HOP / 2);
    std::array::from_fn(|n| {
        if n < m {
            -b[m - 1 - n] * h[HOP + m - 1 - n] - b[m + n] * h[HOP + m + n]
        } else {
            a[n - m] * h[n - m] - a[HOP + m - 1 - n] * h[HOP + m - 1 - n]
        }
    })
}
impl Packer {
    /// The next 40 ms. They are heard 20 ms later than they are said.
    pub fn pack(&mut self, x: &[f32]) -> Vec<u8> {
        assert_eq!(x.len(), PIECE);
        let mut loud = [[0i32; BANDS]; HOPS];
        let mut all = [[0.0f32; HOP]; HOPS];
        for (i, x) in x.chunks_exact(HOP).enumerate() {
            all[i] = turn(&fold(&self.last, x));
            self.last.copy_from_slice(x);
            for b in 0..BANDS {
                let l = &all[i][EDGES[b]..EDGES[b + 1]];
                let e = (l.iter().map(|v| v * v).sum::<f32>() / l.len() as f32).sqrt() * 32768.0;
                loud[i][b] = if e > 1.0 { (e.log2() * 4.0).round() as i32 } else { 0 }.clamp(QUIET, LOUD);
            }
        }
        // the finest steps that leave it small enough
        let (mut low, mut high) = (-4, 34);
        let mut best = Vec::new();
        while low <= high {
            let room = (low + high) / 2;
            let mut pen = Writer::new();
            for i in 0..6 {
                pen.put((room + 4) >> i & 1 == 1, 32768);
            }
            let mut before: Option<[i32; BANDS]> = None;
            for i in 0..HOPS {
                let mut l = loud[i];
                let mut t = [0; HOP];
                for b in 0..BANDS {
                    let k = 1.0 / size(step(l[b], room));
                    for j in EDGES[b]..EDGES[b + 1] {
                        // a little below the middle still counts as the smaller one: it takes less room
                        let v = all[i][j] * k;
                        t[j] = (v.abs() + 0.40) as i32 * if v < 0.0 { -1 } else { 1 };
                    }
                }
                moment(&mut pen, &mut l, before.as_ref(), &mut t, room);
                before = Some(l);
            }
            let b = pen.end();
            if b.len() <= ROOM || room == 34 {
                best = b;
                high = room - 1;
            } else {
                low = room + 1;
            }
        }
        best.truncate(LONGEST);
        best
    }
}
pub struct Unpacker {
    over: [f32; HOP],
    hiss: u32,
}
impl Default for Unpacker {
    fn default() -> Unpacker {
        Unpacker { over: [0.0; HOP], hiss: 77 }
    }
}
impl Unpacker {
    /// Sound again. Whatever it is given, what comes out is sound: nobody is hurt by rubbish.
    pub fn unpack(&mut self, b: &[u8], out: &mut Vec<f32>) -> Shape {
        let mut pen = Reader::new(&b[..b.len().min(LONGEST)]);
        let room = (0..6).fold(0, |r, i| r | (pen.get(32768) as i32) << i) - 4;
        let mut before: Option<[i32; BANDS]> = None;
        let mut shape = Shape::default();
        for _ in 0..HOPS {
            let (mut l, mut t) = ([0; BANDS], [0; HOP]);
            moment(&mut pen, &mut l, before.as_ref(), &mut t, room);
            let mut x = [0.0f32; HOP];
            for b in 0..BANDS {
                let s = size(step(l[b], room));
                let around = size(l[b]);
                for j in EDGES[b]..EDGES[b + 1] {
                    x[j] = if t[j] != 0 {
                        t[j] as f32 * s
                    } else if l[b] > QUIET {
                        self.hiss = self.hiss.wrapping_mul(1664525).wrapping_add(1013904223);
                        // never more than what would have been written down
                        (self.hiss >> 16) as f32 / 32768.0 * (around * 0.55).min(s * 0.30) - (around * 0.55).min(s * 0.30)
                    } else {
                        0.0
                    };
                }
            }
            self.lay(&turn(&x), out);
            let power = |from: usize, to: usize| (from..to).map(|b| size(l[b]).powi(2) * (EDGES[b + 1] - EDGES[b]) as f32).sum::<f32>() + 1e-9;
            let all = power(1, 17);
            shape.loud = shape.loud.max(((all.log10() * 10.0 + 46.0) / 34.0).clamp(0.0, 1.0));
            // the second ring of a voice is high for an e and low for an o
            let bright = (power(12, 17) / power(3, 12)).log10() * 10.0;
            shape.bright += ((bright + 20.0) / 18.0).clamp(0.0, 1.0) / HOPS as f32;
            before = Some(l);
        }
        shape
    }
    fn lay(&mut self, y: &[f32; HOP], out: &mut Vec<f32>) {
        let (h, m) = (&waves().hill, HOP / 2);
        // unfolded again: the first half meets the second half of what came before it
        out.extend((0..HOP).map(|n| {
            let v = if n < m { y[m + n] } else { -y[HOP + m - 1 - n] };
            (v * h[n] + self.over[n]).clamp(-1.0, 1.0)
        }));
        for n in 0..HOP {
            let v = if n < m { -y[m - 1 - n] } else { -y[n - m] };
            self.over[n] = v * h[HOP + n];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Something like a voice: a deep tone with all that rings above it, and a hiss now and then.
    fn voice(n: usize) -> Vec<f32> {
        let mut r = 9u32;
        let mut at = 0.0f32;
        (0..n).map(|i| {
            let t = i as f32 / RATE as f32;
            at += (120.0 + 30.0 * (t * 5.0).sin()) / RATE as f32;
            r = r.wrapping_mul(1664525).wrapping_add(1013904223);
            let hiss = (r >> 16) as f32 / 32768.0 - 1.0;
            let say = (t * 7.0).sin().max(0.0);
            let tone: f32 = (1..24).map(|k| (at * k as f32 * 2.0 * PI).sin() / (1.0 + ((k as f32 * 120.0 - 700.0) / 400.0).powi(2))).sum();
            0.16 * say * tone + 0.02 * (1.0 - say) * hiss
        }).collect()
    }
    #[test]
    fn a_voice_comes_out_as_it_went_in() {
        let x = voice(PIECE * 50);
        let (mut p, mut u, mut y, mut most, mut sum) = (Packer::default(), Unpacker::default(), Vec::new(), 0, 0);
        for l in x.chunks_exact(PIECE) {
            let b = p.pack(l);
            (most, sum) = (most.max(b.len()), sum + b.len());
            u.unpack(&b, &mut y);
        }
        assert_eq!(y.len(), x.len());
        // it is heard one moment later
        let (x, y) = (&x[..x.len() - HOP], &y[HOP..]);
        let loud: f32 = x.iter().map(|v| v * v).sum();
        let wrong: f32 = x.iter().zip(y).map(|(a, b)| (a - b) * (a - b)).sum();
        let db = 10.0 * (loud / wrong).log10();
        println!("{db:.1} dB, {} bytes at most, {} in a second", most, sum / 2);
        assert!(db > 11.0, "a voice can be told from the noise around it: {db}");
        assert!(most <= ROOM && sum / 2 < 3000, "{most} {sum}");
    }
    #[test]
    fn silence_takes_no_room_and_rubbish_does_no_harm() {
        let (mut p, mut u, mut y) = (Packer::default(), Unpacker::default(), Vec::new());
        let b = p.pack(&[0.0; PIECE]);
        assert!(b.len() < 16, "{}", b.len());
        assert!(u.unpack(&b, &mut y).loud < 0.05);
        assert!(y.iter().all(|v| v.abs() < 1e-3));
        let mut r = 5u32;
        for n in 0..400 {
            let l: Vec<u8> = (0..n % 200).map(|_| { r = r.wrapping_mul(1664525).wrapping_add(1013904223); (r >> 24) as u8 }).collect();
            y.clear();
            let s = u.unpack(&l, &mut y);
            assert!(y.len() == PIECE && y.iter().all(|v| v.is_finite() && v.abs() <= 1.0) && (0.0..=1.0).contains(&s.loud) && (0.0..=1.0).contains(&s.bright));
        }
        // the loudest there is
        let l: Vec<f32> = (0..PIECE).map(|i| if i / 20 % 2 == 0 { 1.0 } else { -1.0 }).collect();
        assert!(p.pack(&l).len() <= LONGEST);
    }
    /// `VOICES=folder cargo test -p wire voice::tests::through -- --ignored`: every file.wav there goes in and comes out in
    /// `out/`, as sound and as the pieces it was sent in, each with its length in front.
    #[test]
    #[ignore]
    fn through() {
        // it is there to listen to, and proves nothing: whoever runs everything that is ignored has no such folder
        let Ok(dir) = std::env::var("VOICES").map(std::path::PathBuf::from) else { return println!("no folder with sounds in VOICES") };
        std::fs::create_dir_all(dir.join("out")).unwrap();
        for f in std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "wav")) {
            let b = std::fs::read(&f).unwrap();
            let mut x: Vec<f32> = b[44..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect();
            x.resize((x.len() + HOP).next_multiple_of(PIECE), 0.0);
            let (mut p, mut u, mut y, mut n) = (Packer::default(), Unpacker::default(), Vec::new(), 0);
            let mut small = Vec::new();
            for l in x.chunks_exact(PIECE) {
                let b = p.pack(l);
                n += b.len();
                small.push(b.len() as u8);
                small.extend_from_slice(&b);
                u.unpack(&b, &mut y);
            }
            std::fs::write(dir.join("out").join(f.file_name().unwrap()).with_extension("voice"), small).unwrap();
            let wrong: f32 = x.iter().zip(&y[HOP..]).map(|(a, b)| (a - b) * (a - b)).sum();
            println!("{} {:.1} kbit/s {:.1} dB", f.file_name().unwrap().to_string_lossy(), n as f32 * 8.0 / (x.len() as f32 / RATE as f32) / 1000.0, 10.0 * (x.iter().map(|v| v * v).sum::<f32>() / wrong).log10());
            let mut o = b[..44].to_vec();
            o[40..44].copy_from_slice(&(y.len() as u32 * 2).to_le_bytes());
            o[4..8].copy_from_slice(&(y.len() as u32 * 2 + 36).to_le_bytes());
            o.extend(y.iter().flat_map(|v| ((v * 32767.0) as i16).to_le_bytes()));
            std::fs::write(dir.join("out").join(f.file_name().unwrap()), o).unwrap();
        }
    }
}
