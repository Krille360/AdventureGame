//! What the server listens with when somebody speaks to one of the people in the world: a small model that writes down
//! speech, Whisper's `tiny.en` by OpenAI (MIT licence, see `server/ears/README.md`), worked out here from its weights and
//! nothing else. It needs no network and no graphics card, and one phrase takes a fraction of a second on one thread.
//!
//! Sound goes in as 16 000 numbers a second. It becomes a picture of which tones are heard when (`tones`), the first half
//! of the model makes out of it what was heard (`hear`), and the second half writes that down one piece of a word at a time
//! (`write`). In front of it stand the names of the places nearby, or nobody would ever have heard of Khazrun.

use std::f32::consts::PI;
use std::sync::OnceLock;

pub const RATE: usize = 16_000;
/// How long somebody may speak at a time, in seconds.
pub const LONGEST: usize = 9;
const WIDE: usize = 384;
const HEADS: usize = 6;
const HEAD: usize = WIDE / HEADS;
const LAYERS: usize = 4;
const BANDS: usize = 80;
static BAKED: &[u8] = include_bytes!("../ears/ears.bin");

/// A table that lines of numbers are multiplied with. It lies in strips of sixteen columns, the way it is read.
struct Table {
    rows: usize,
    cols: usize,
    strips: Vec<f32>,
}
const STRIP: usize = 16;
impl Table {
    /// `at(r, c)` for every row and column.
    fn new(rows: usize, cols: usize, at: impl Fn(usize, usize) -> f32) -> Table {
        let mut strips = Vec::with_capacity(rows * cols.div_ceil(STRIP) * STRIP);
        for s in (0..cols).step_by(STRIP) {
            for r in 0..rows {
                strips.extend((s..s + STRIP).map(|c| if c < cols { at(r, c) } else { 0.0 }));
            }
        }
        Table { rows, cols, strips }
    }
    /// Every line of `x`, which has as many numbers as there are rows here, times this table. Added to what stands in `y`.
    fn times(&self, x: &[f32], y: &mut [f32]) {
        let n = x.len() / self.rows;
        debug_assert_eq!(y.len(), n * self.cols);
        #[cfg(target_arch = "x86_64")]
        if fast() {
            // there are such instructions: that has just been asked
            return unsafe { self.quick(x, y) };
        }
        for (x, y) in x.chunks_exact(self.rows).zip(y.chunks_exact_mut(self.cols)) {
            for (s, y) in self.strips.chunks_exact(self.rows * STRIP).zip(y.chunks_mut(STRIP)) {
                let mut sum = [0.0f32; STRIP];
                for (a, row) in x.iter().zip(s.chunks_exact(STRIP)) {
                    for (t, b) in sum.iter_mut().zip(row) {
                        *t += a * b;
                    }
                }
                y.iter_mut().zip(sum).for_each(|(y, s)| *y += s);
            }
        }
    }
    /// The same, six lines at a time.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe fn quick(&self, x: &[f32], y: &mut [f32]) {
        use std::arch::x86_64::*;
        const AT_ONCE: usize = 6;
        let (rows, cols) = (self.rows, self.cols);
        let n = x.len() / rows;
        for l in (0..n).step_by(AT_ONCE) {
            let m = AT_ONCE.min(n - l);
            for (k, s) in self.strips.chunks_exact(rows * STRIP).enumerate() {
                let mut sum = [[_mm256_setzero_ps(); 2]; AT_ONCE];
                for (r, b) in s.chunks_exact(STRIP).enumerate() {
                    // each strip has sixteen numbers for a row, and `x` has `rows` for a line
                    let (b0, b1) = (_mm256_loadu_ps(b.as_ptr()), _mm256_loadu_ps(b.as_ptr().add(8)));
                    for (j, t) in sum.iter_mut().enumerate().take(m) {
                        let a = _mm256_set1_ps(*x.get_unchecked((l + j) * rows + r));
                        t[0] = _mm256_fmadd_ps(a, b0, t[0]);
                        t[1] = _mm256_fmadd_ps(a, b1, t[1]);
                    }
                }
                let wide = STRIP.min(cols - k * STRIP);
                for (j, t) in sum.iter().enumerate().take(m) {
                    let mut o = [0.0f32; STRIP];
                    _mm256_storeu_ps(o.as_mut_ptr(), t[0]);
                    _mm256_storeu_ps(o.as_mut_ptr().add(8), t[1]);
                    let at = (l + j) * cols + k * STRIP;
                    y[at..at + wide].iter_mut().zip(o).for_each(|(y, s)| *y += s);
                }
            }
        }
    }
}
#[cfg(target_arch = "x86_64")]
fn fast() -> bool {
    std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma")
}

/// A table and what is added afterwards.
struct Step {
    table: Table,
    add: Vec<f32>,
}
impl Step {
    fn go(&self, x: &[f32]) -> Vec<f32> {
        let mut y = if self.add.is_empty() { vec![0.0; x.len() / self.table.rows * self.table.cols] } else { self.add.repeat(x.len() / self.table.rows) };
        self.table.times(x, &mut y);
        y
    }
}
/// Evens out a line, so that no number in it runs away.
struct Even {
    by: Vec<f32>,
    add: Vec<f32>,
}
impl Even {
    fn go(&self, x: &[f32]) -> Vec<f32> {
        let mut o = Vec::with_capacity(x.len());
        for l in x.chunks_exact(WIDE) {
            let mean = l.iter().sum::<f32>() / WIDE as f32;
            let k = 1.0 / (l.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / WIDE as f32 + 1e-5).sqrt();
            o.extend(l.iter().zip(&self.by).zip(&self.add).map(|((v, b), a)| (v - mean) * k * b + a));
        }
        o
    }
}
/// Looks at everything else at once and takes what matters.
struct Heed {
    q: Step,
    k: Step,
    v: Step,
    out: Step,
}
/// What there is to look at: for each head a table to compare with and one to take from.
struct Seen(Vec<(Table, Table)>);
impl Heed {
    fn seen(&self, x: &[f32]) -> Seen {
        let (k, v) = (self.k.go(x), self.v.go(x));
        let n = x.len() / WIDE;
        Seen((0..HEADS).map(|h| (Table::new(HEAD, n, |r, c| k[c * WIDE + h * HEAD + r]), Table::new(n, HEAD, |r, c| v[r * WIDE + h * HEAD + c]))).collect())
    }
    /// `own`: how many there are before the first line of `x`, for whoever only sees what has been written so far.
    fn go(&self, x: &[f32], seen: &Seen, own: Option<usize>) -> Vec<f32> {
        let q = self.q.go(x);
        let (n, m) = (x.len() / WIDE, seen.0[0].1.rows);
        let mut o = vec![0.0; x.len()];
        let (mut line, mut near, mut got) = (vec![0.0; n * HEAD], vec![0.0; n * m], vec![0.0; n * HEAD]);
        for (h, (k, v)) in seen.0.iter().enumerate() {
            for t in 0..n {
                line[t * HEAD..][..HEAD].copy_from_slice(&q[t * WIDE + h * HEAD..][..HEAD]);
            }
            near.fill(0.0);
            k.times(&line, &mut near);
            for (t, l) in near.chunks_exact_mut(m).enumerate() {
                let far = own.map_or(m, |b| b + t + 1);
                l[far..].fill(0.0);
                let l = &mut l[..far];
                let top = l.iter().fold(f32::MIN, |a, b| a.max(*b));
                let mut sum = 0.0;
                for v in l.iter_mut() {
                    *v = ((*v - top) * 0.125).exp();
                    sum += *v;
                }
                l.iter_mut().for_each(|v| *v /= sum);
            }
            got.fill(0.0);
            v.times(&near, &mut got);
            for t in 0..n {
                o[t * WIDE + h * HEAD..][..HEAD].copy_from_slice(&got[t * HEAD..][..HEAD]);
            }
        }
        self.out.go(&o)
    }
}
struct Think {
    even: Even,
    a: Step,
    b: Step,
}
/// The bend of every number: x for what is large, nothing for what is far below zero, and round in between.
fn bend(x: &mut [f32]) {
    for v in x {
        // the integral of the bell curve, to about one in ten million
        let z = v.abs() * std::f32::consts::FRAC_1_SQRT_2;
        let t = 1.0 / (1.0 + 0.5 * z);
        let e = t * (-z * z - 1.265_512_2 + t * (1.000_023_7 + t * (0.374_091_97 + t * (0.096_784_18 + t * (-0.186_288_06 + t * (0.278_868_07 + t * (-1.135_203_98 + t * (1.488_515_9 + t * (-0.822_152_23 + t * 0.170_872_77))))))))).exp();
        *v *= if *v >= 0.0 { 1.0 - 0.5 * e } else { 0.5 * e };
    }
}
impl Think {
    fn add(&self, x: &mut [f32]) {
        let mut y = self.a.go(&self.even.go(x));
        bend(&mut y);
        plus(x, &self.b.go(&y));
    }
}
fn plus(x: &mut [f32], y: &[f32]) {
    x.iter_mut().zip(y).for_each(|(a, b)| *a += b);
}
struct Hearing {
    even: Even,
    heed: Heed,
    think: Think,
}
struct Writing {
    even: Even,
    own: Heed,
    across: Even,
    heed: Heed,
    think: Think,
}
pub struct Ears {
    /// What each piece of a word is made of. After them come the four signs that are not written.
    pieces: Vec<Vec<u8>>,
    folds: [Step; 2],
    hearing: Vec<Hearing>,
    heard: Even,
    /// What each piece means, as lines, and the same as a table to compare with.
    means: Vec<f32>,
    say: Table,
    places: Vec<f32>,
    writing: Vec<Writing>,
    last: Even,
    bands: Vec<(usize, Vec<f32>)>,
}
struct Read<'a>(&'a [u8]);
impl Read<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn floats(&mut self, n: usize) -> Option<Vec<f32>> {
        Some(self.take(n * 4)?.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect())
    }
    /// Rows of whole numbers, each with its own scale.
    fn rows(&mut self, rows: usize, cols: usize) -> Option<Vec<f32>> {
        let scale = self.floats(rows)?;
        let b = self.take(rows * cols)?;
        Some(b.chunks_exact(cols).zip(scale).flat_map(|(l, s)| l.iter().map(move |v| *v as i8 as f32 * s)).collect())
    }
    fn step(&mut self, from: usize, to: usize, add: bool) -> Option<Step> {
        let w = self.rows(to, from)?;
        Some(Step { table: Table::new(from, to, |r, c| w[c * from + r]), add: if add { self.floats(to)? } else { Vec::new() } })
    }
    fn even(&mut self) -> Option<Even> {
        Some(Even { by: self.floats(WIDE)?, add: self.floats(WIDE)? })
    }
    fn heed(&mut self) -> Option<Heed> {
        Some(Heed { q: self.step(WIDE, WIDE, true)?, k: self.step(WIDE, WIDE, false)?, v: self.step(WIDE, WIDE, true)?, out: self.step(WIDE, WIDE, true)? })
    }
    fn think(&mut self) -> Option<Think> {
        Some(Think { even: self.even()?, a: self.step(WIDE, WIDE * 4, true)?, b: self.step(WIDE * 4, WIDE, true)? })
    }
}
/// How many pieces there can be in front of what is said, and in what is said.
const BEFORE: usize = 180;
const MOST: usize = 56;

impl Ears {
    /// Unpacked the first time somebody speaks, which takes about 90 MB from then on.
    pub fn get() -> &'static Ears {
        static E: OnceLock<Ears> = OnceLock::new();
        E.get_or_init(|| Ears::read(BAKED).expect("server/ears/ears.bin belongs to this version"))
    }
    fn read(b: &[u8]) -> Option<Ears> {
        let mut r = Read(b.strip_prefix(b"EARS1\0\0\0")?);
        let n = u32::from_le_bytes(r.take(4)?.try_into().ok()?) as usize;
        let mut pieces = Vec::with_capacity(n);
        for _ in 0..n {
            let l = r.take(1)?[0] as usize;
            pieces.push(r.take(l)?.to_vec());
        }
        let folds = [r.step(BANDS * 3, WIDE, true)?, r.step(WIDE * 3, WIDE, true)?];
        let mut hearing = Vec::new();
        for _ in 0..LAYERS {
            hearing.push(Hearing { even: r.even()?, heed: r.heed()?, think: r.think()? });
        }
        let heard = r.even()?;
        let means = r.rows(n + 4, WIDE)?;
        let places = r.rows(256, WIDE)?;
        let mut writing = Vec::new();
        for _ in 0..LAYERS {
            writing.push(Writing { even: r.even()?, own: r.heed()?, across: r.even()?, heed: r.heed()?, think: r.think()? });
        }
        let last = r.even()?;
        r.0.is_empty().then(|| Ears { pieces, folds, hearing, heard, say: Table::new(WIDE, n + 4, |r, c| means[c * WIDE + r]), means, places, writing, last, bands: bands() })
    }
    /// Text as the pieces the model knows. Whatever it has no piece for comes letter by letter.
    fn cut(&self, text: &str) -> Vec<usize> {
        static KNOWN: OnceLock<std::collections::HashMap<Vec<u8>, usize>> = OnceLock::new();
        let known = KNOWN.get_or_init(|| self.pieces.iter().enumerate().map(|(i, p)| (p.clone(), i)).collect());
        let mut out = Vec::new();
        // a word with the space in front of it, and signs for themselves
        let mut words: Vec<Vec<u8>> = Vec::new();
        let kind = |c: char| if c.is_alphabetic() { 0 } else if c.is_numeric() { 1 } else { 2 };
        let mut before = 3;
        for c in text.chars() {
            let k = if c == ' ' { 4 } else { kind(c) };
            if words.is_empty() || k == 4 || before != 4 && k != before {
                words.push(Vec::new());
            }
            before = k;
            let mut b = [0; 4];
            words.last_mut().unwrap().extend(c.encode_utf8(&mut b).bytes());
        }
        for w in words {
            let mut l: Vec<Vec<u8>> = w.iter().map(|b| vec![*b]).collect();
            // the two that belong together most come first: those with the lowest number
            while let Some((_, i)) = (1..l.len()).filter_map(|i| Some((*known.get(&[l[i - 1].as_slice(), &l[i]].concat())?, i))).min() {
                let b = l.remove(i);
                l[i - 1].extend(b);
            }
            out.extend(l.iter().filter_map(|p| known.get(p)));
        }
        out
    }
    /// What was heard, a line for each fiftieth of a second.
    fn hear(&self, sound: &[f32]) -> Vec<f32> {
        let mut x = tones(sound, &self.bands);
        let mut deep = BANDS;
        for (f, by) in self.folds.iter().zip([1, 2]) {
            // three lines beside each other at a time, those of one row after another
            let n = x.len() / deep;
            let mut wide = Vec::with_capacity(n.div_ceil(by) * deep * 3);
            for t in (0..n).step_by(by) {
                for d in 0..deep {
                    wide.extend([t.checked_sub(1).map_or(0.0, |t| x[t * deep + d]), x[t * deep + d], if t + 1 < n { x[(t + 1) * deep + d] } else { 0.0 }]);
                }
            }
            x = f.go(&wide);
            bend(&mut x);
            deep = WIDE;
        }
        for (t, l) in x.chunks_exact_mut(WIDE).enumerate() {
            for i in 0..WIDE / 2 {
                let a = t as f32 * (-(10_000f32.ln()) / (WIDE / 2 - 1) as f32 * i as f32).exp();
                l[i] += a.sin();
                l[i + WIDE / 2] += a.cos();
            }
        }
        for l in &self.hearing {
            let y = l.even.go(&x);
            let y = l.heed.go(&y, &l.heed.seen(&y), None);
            plus(&mut x, &y);
            l.think.add(&mut x);
        }
        self.heard.go(&x)
    }
    /// Writes down what is said. `names` stand in front of it: words that could come up. `room` is how many seconds of
    /// sound and silence are listened to at least: the more, the fewer mistakes, and the longer it takes.
    pub fn write(&self, sound: &[f32], names: &str, room: f32) -> String {
        let n = self.pieces.len();
        let (end, start, before, plain) = (n, n + 1, n + 2, n + 3);
        // the lips have to come to rest before the model believes that somebody has finished
        let mut s = sound[..sound.len().min(LONGEST * RATE)].to_vec();
        s.resize((s.len() + RATE).max((room * RATE as f32) as usize).next_multiple_of(320), 0.0);
        let heard = self.hear(&s);
        let across: Vec<Seen> = self.writing.iter().map(|w| w.heed.seen(&heard)).collect();
        let mut next: Vec<usize> = Vec::new();
        let names = self.cut(names);
        if !names.is_empty() {
            next.push(before);
            next.extend(names.iter().take(BEFORE));
        }
        next.extend([start, plain]);
        let mut past: Vec<Vec<f32>> = vec![Vec::new(); LAYERS];
        let (mut at, mut out) = (0, Vec::<usize>::new());
        while out.len() < MOST {
            let mut x: Vec<f32> = next.iter().enumerate().flat_map(|(i, p)| self.means[p * WIDE..][..WIDE].iter().zip(&self.places[(at + i) * WIDE..][..WIDE]).map(|(a, b)| a + b)).collect();
            for ((w, a), p) in self.writing.iter().zip(&across).zip(&mut past) {
                let y = w.even.go(&x);
                p.extend_from_slice(&y);
                let y = w.own.go(&y, &w.own.seen(p), Some(at));
                plus(&mut x, &y);
                let y = w.heed.go(&w.across.go(&x), a, None);
                plus(&mut x, &y);
                w.think.add(&mut x);
            }
            at += next.len();
            let l = self.last.go(&x[x.len() - WIDE..]);
            let mut g = vec![0.0; n + 4];
            self.say.times(&l, &mut g);
            let could = if out.is_empty() { &g[..n] } else { &g[..=end] };
            let best = (0..could.len()).max_by(|a, b| could[*a].total_cmp(&could[*b])).unwrap_or(end);
            if best == end {
                break;
            }
            out.push(best);
            // Whoever hears no end begins all over again.
            if let Some(k) = (2..=out.len() / 2).find(|k| out[out.len() - k..] == out[out.len() - 2 * k..out.len() - k]) {
                out.truncate(out.len() - k);
                break;
            }
            next = vec![best];
        }
        let b: Vec<u8> = out.iter().flat_map(|p| self.pieces[*p].iter().copied()).collect();
        String::from_utf8_lossy(&b).trim().to_string()
    }
}
/// Somebody who listens, in a thread of their own: to whom, what was said and which names could come up.
pub type Said = (u32, Vec<f32>, String);
/// How long an answer may take. Beyond that, less is listened to the next time.
const PATIENCE: f32 = 0.9;
/// Listens to one after another until nobody can say anything any more. Whoever only breathed gets an empty answer.
pub fn listen(from: std::sync::mpsc::Receiver<Said>, tell: impl Fn(u32, String)) {
    let mut room = 10.0f32;
    while let Ok((id, mut sound, names)) = from.recv() {
        let top = sound.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        if sound.len() < RATE / 5 || top < 0.01 {
            tell(id, String::new());
            continue;
        }
        sound.iter_mut().for_each(|v| *v *= 0.5 / top);
        let t = std::time::Instant::now();
        // whatever happens in there, the server goes on
        let text = std::panic::catch_unwind(|| Ears::get().write(&sound, &names, room)).unwrap_or_default();
        let took = t.elapsed().as_secs_f32();
        room = if took > PATIENCE { (room * 0.7).max(0.0) } else if took < PATIENCE * 0.4 { (room + 1.0).min(12.0) } else { room };
        tell(id, wire::clean(&text, wire::LINE));
    }
}
/// Which of the 201 tones belong to which of the eighty bands, and how much. The bands get wider the higher they are.
fn bands() -> Vec<(usize, Vec<f32>)> {
    let up = |h: f32| if h >= 1000.0 { 15.0 + (h / 1000.0).ln() * 27.0 / 6.4f32.ln() } else { h * 3.0 / 200.0 };
    let back = |m: f32| if m >= 15.0 { 1000.0 * ((m - 15.0) * 6.4f32.ln() / 27.0).exp() } else { m * 200.0 / 3.0 };
    let edge = |i: usize| back(up(8000.0) * i as f32 / (BANDS + 1) as f32);
    (0..BANDS).map(|i| {
        let (a, b, c) = (edge(i), edge(i + 1), edge(i + 2));
        let l: Vec<(usize, f32)> = (0..=200).map(|k| (k, k as f32 * 40.0)).filter(|(_, f)| *f > a && *f < c).map(|(k, f)| (k, ((f - a) / (b - a)).min((c - f) / (c - b)) * 2.0 / (c - a))).collect();
        (l.first().map_or(0, |l| l.0), l.iter().map(|l| l.1).collect())
    }).collect()
}
/// How loud each band is, a hundred times a second.
fn tones(sound: &[f32], bands: &[(usize, Vec<f32>)]) -> Vec<f32> {
    const N: usize = 400;
    static WAVES: OnceLock<(Vec<f32>, Table)> = OnceLock::new();
    let (hill, waves) = WAVES.get_or_init(|| {
        let turn = |i: usize| i as f32 * 2.0 * PI / N as f32;
        ((0..N).map(|i| 0.5 - 0.5 * turn(i).cos()).collect(), Table::new(N, 402, |i, k| if k < 201 { turn(i * k % N).cos() } else { turn(i * (k - 201) % N).sin() }))
    });
    let get = |i: isize| {
        // what comes before the beginning and after the end is what is there, backwards
        let n = sound.len() as isize;
        let i = i.abs();
        sound.get(if i < n { i } else { 2 * n - 2 - i }.max(0) as usize).copied().unwrap_or(0.0)
    };
    let n = sound.len() / 160;
    let mut frames = vec![0.0; n * N];
    for (t, f) in frames.chunks_exact_mut(N).enumerate() {
        f.iter_mut().zip(hill).enumerate().for_each(|(i, (v, h))| *v = get(t as isize * 160 + i as isize - 200) * h);
    }
    let mut seen = vec![0.0; n * 402];
    waves.times(&frames, &mut seen);
    let mut o = Vec::with_capacity(n * BANDS);
    for l in seen.chunks_exact(402) {
        let loud = |k: usize| l[k] * l[k] + l[k + 201] * l[k + 201];
        o.extend(bands.iter().map(|(from, w)| w.iter().enumerate().map(|(i, w)| w * loud(from + i)).sum::<f32>().max(1e-10).log10()));
    }
    let top = o.iter().fold(f32::MIN, |a, b| a.max(*b)) - 8.0;
    o.iter_mut().for_each(|v| *v = (v.max(top) + 4.0) * 0.25);
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use lore::talk::{understand, Goal, Meant};

    /// Somebody asks for Khazrun, and somebody for the guild, as they come out of the small form voices are sent in.
    #[test]
    fn what_is_said_is_heard() {
        let names: Vec<&str> = (0..).map(lore::routes::name).take_while(|n| !n.is_empty()).collect();
        let hint = lore::talk::hint(&names[..16]);
        for (b, m) in [
            (&include_bytes!("../ears/khazrun.voice")[..], Meant::Way(Goal::Named(9))),
            (&include_bytes!("../ears/guild.voice")[..], Meant::Way(Goal::Guild)),
            (&include_bytes!("../ears/hello.voice")[..], Meant::Hello),
        ] {
            let (mut u, mut s, mut b) = (wire::voice::Unpacker::default(), Vec::new(), b);
            while let Some((n, rest)) = b.split_first() {
                u.unpack(&rest[..*n as usize], &mut s);
                b = &rest[*n as usize..];
            }
            let t = Ears::get().write(&s, &hint, 10.0);
            assert_eq!(understand(&t, &names), m, "{t}");
        }
        // names it has no pieces for are spelt, and nothing is lost
        let e = Ears::get();
        for n in names.iter().chain(&["Zxqwy’s Åker"]) {
            assert_eq!(e.cut(n).iter().flat_map(|p| e.pieces[*p].clone()).collect::<Vec<u8>>(), n.as_bytes());
        }
        assert!(e.cut(&hint).len() < BEFORE, "{}", e.cut(&hint).len());
        assert_eq!(e.write(&vec![0.0; RATE], &hint, 0.0).len().min(60), e.write(&vec![0.0; RATE], &hint, 0.0).len(), "silence is not a speech");
    }

    /// `EARS=folder cargo test -p eldoria-server ears::tests::written -- --ignored --nocapture` writes down every file.wav there.
    #[test]
    #[ignore]
    fn written_down() {
        let dir = std::env::var("EARS").expect("a folder with sounds, 16 bits, one channel, 16 000 a second");
        let all: Vec<&str> = (0..).map(lore::routes::name).take_while(|n| !n.is_empty()).collect();
        let names = std::env::var("NAMES").unwrap_or_else(|_| lore::talk::hint(&all[..16]));
        let t = std::time::Instant::now();
        let e = Ears::get();
        println!("ready after {:?}, {} pieces in front", t.elapsed(), e.cut(&names).len());
        let mut l: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "wav")).collect();
        l.sort();
        for p in l {
            let b = std::fs::read(&p).unwrap();
            let s: Vec<f32> = b[44..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect();
            let t = std::time::Instant::now();
            let text = e.write(&s, &names, std::env::var("ROOM").map_or(10.0, |v| v.parse().unwrap()));
            println!("{}\t{:.0} ms\t{:.1} s\t{text}\t{:?}", p.file_name().unwrap().to_string_lossy(), t.elapsed().as_secs_f32() * 1e3, s.len() as f32 / RATE as f32, understand(&text, &all));
        }
    }
}
