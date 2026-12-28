//! What the musicians in the towns play, on what they hold in their hands: lute, harp, flute and drum. Every tune is
//! written out in notes and every string is worked out, there are no recordings.
//!
//! Greensleeves is as old as everybody says. The others were made up for Eldoria.

use ink::audio::RATE;
use ink::math::{ease, Rng, TAU};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Lute,
    Harp,
    Flute,
    Drum,
}
pub struct Tune {
    /// Only for whoever reads this, and for the tests.
    #[cfg_attr(not(test), allow(dead_code))]
    pub name: &'static str,
    pub kind: Kind,
    /// Beats a minute, and how many times it goes round.
    bpm: f32,
    round: usize,
    /// Notes as `a4:2`, a letter with its sharp, which octave and how many beats. Several at once are joined by `+`, and a
    /// dot is a rest. A drum knows `D`, `t` and `k`.
    air: &'static str,
    /// A chord for so many beats, and the pattern the accompaniment goes in: root, fifth and so on.
    chords: &'static str,
    bar: f32,
    pattern: &'static [usize],
}
pub static TUNES: [Tune; 10] = [
    Tune { name: "Greensleeves", kind: Kind::Lute, bpm: 196., round: 2, bar: 6., pattern: &[0, 1, 2, 3, 2, 1],
        air: "c5:2 d5 e5:1.5 f#5:.5 e5 d5:2 b4 g4:1.5 a4:.5 b4 c5:2 a4 a4:1.5 g#4:.5 a4 b4:2 g#4 e4:2 a4 c5:2 d5 e5:1.5 f#5:.5 e5 d5:2 b4 g4:1.5 a4:.5 b4 c5:1.5 b4:.5 a4 g#4:1.5 f#4:.5 g#4 a4:6 \
              g5:3 g5:1.5 f#5:.5 e5 d5:2 b4 g4:1.5 a4:.5 b4 c5:2 a4 a4:1.5 g#4:.5 a4 b4:2 g#4 e4:3 g5:3 g5:1.5 f#5:.5 e5 d5:2 b4 g4:1.5 a4:.5 b4 c5:1.5 b4:.5 a4 g#4:1.5 f#4:.5 g#4 a4:6",
        chords: "am g am e am g am/3 e/3 am c g am e c g am/3 e/3 am" },
    Tune { name: "The Geese of Goosegate", kind: Kind::Lute, bpm: 318., round: 3, bar: 6., pattern: &[0, 2, 3, 1, 3, 2],
        air: "a4 d5 f#5 a5:2 f#5 g5 f#5 e5 f#5:2 d5 b4 d5 g5 b5:2 g5 a5 f#5 d5 e5:3 a4 d5 f#5 a5:2 f#5 g5 f#5 e5 f#5:2 d5 b4 c#5 d5 e5 f#5 g5 f#5 e5 c#5 d5:3 \
              f#5 g5 a5 a5 b5 a5 g5 f#5 e5 e5:3 e5 f#5 g5 g5 a5 g5 f#5 e5 d5 d5:3 b4 d5 g5 b5 a5 g5 f#5 a5 f#5 d5:3 e5 g5 e5 c#5 e5 a4 d5:3 d5:3",
        chords: "d d g a d d g/3 a/3 d d a a d g d a d" },
    Tune { name: "Lanterns by the Lighthouse", kind: Kind::Lute, bpm: 104., round: 1, bar: 3., pattern: &[0, 2, 3],
        air: "g4 b4 d5 e5:2 d5 c5 b4 a4 b4:3 e4 g4 b4 a4:2 g4 f#4 a4 c5 b4:3 g4 b4 d5 g5:2 f#5 e5 d5 c5 d5:3 c5 e5 d5 b4:2 g4 a4 g4 f#4 g4:3 \
              d5 e5 f#5 g5:2 d5 e5 c5 e5 d5:3 c5 d5 e5 d5:2 b4 a4 b4 c5 b4:3 e5 f#5 g5 f#5:2 d5 e5 d5 b4 a4:3 g4 b4 d5 c5:2 a4 b4 a4 f#4 g4:3",
        chords: "g c d g em am d g g em am d c g d g d g c g c g am em c d em d g c d g" },
    Tune { name: "The King Mends His Roof", kind: Kind::Lute, bpm: 250., round: 3, bar: 4., pattern: &[0, 2, 1, 2],
        air: "e4 a4 b4 c5 d5 c5 b4 a4 g4 b4 d5 g5 e5:2 d5:2 c5 e5 d5 c5 b4 d5 c5 b4 a4 c5 b4 g#4 a4:2 e4:2 \
              e5 e5 f5 g5 g5 f5 e5 d5 c5 d5 e5 c5 d5:2 g4:2 f5 e5 d5 c5 b4 c5 d5 b4 c5 b4 a4 g#4 a4:4",
        chords: "am am g c am em am/2 e/2 am c g am g dm g am/2 e/2 am" },
    Tune { name: "Moonfall", kind: Kind::Harp, bpm: 92., round: 2, bar: 4., pattern: &[0, 1, 2, 3, 4, 3, 2, 1],
        air: "e5:2 f#5 g5 a5:3 f#5 g5:2 e5 d5 f#5:4 e5:2 g5 b5 d6:3 b5 c6:2 a5 g5 f#5:4 e5 g5 c6:2 b5:3 g5 a5:2 c6 a5 g5:4 e5 g5 e5 c5 d5 f#5 a5:2 g5 f#5 d5 f#5 e5:4",
        chords: "em d c d em g am d c g am em c d em em" },
    Tune { name: "The Well in Winter", kind: Kind::Harp, bpm: 126., round: 2, bar: 3., pattern: &[0, 2, 3, 4, 3, 2],
        air: "a4:2 c5 e5:2 d5 c5 b4 a4 b4:2 g4 a4 c5 e5 a5:2 g5 e5 f5 d5 e5:3 f5:2 e5 d5:2 c5 b4 c5 d5 e5:2 c5 a4 b4 c5 b4:2 g#4 a4:3 a4:3 \
              c5:2 e5 g5:2 e5 f5 a5 g5 e5:3 d5:2 f5 a5:2 f5 g5 f5 d5 e5:3 f5 a5 c6 b5:2 g5 a5 g5 e5 f5:2 d5 e5 d5 b4 c5:2 b4 a4:3 a4:3",
        chords: "am c am g am am dm em f dm g c f e am am c c f c dm dm g c f g am dm em em am am" },
    Tune { name: "Three Hundred Springs", kind: Kind::Flute, bpm: 72., round: 1, bar: 4., pattern: &[],
        air: "d5:3 e5 f#5:2 a5:2 g5 f#5 e5 d5 e5:3 . d5:3 e5 f#5:2 b5:2 a5 f#5 e5 f#5 d5:3 . a5:3 b5 c6:2 b5 a5 g5 a5 b5 g5 a5:3 . f#5:2 a5 f#5 e5 d5 b4 d5 e5:2 f#5:.5 e5:1.5 d5:3 .",
        chords: "" },
    Tune { name: "The Leaf That Would Not Fall", kind: Kind::Flute, bpm: 232., round: 2, bar: 4., pattern: &[],
        air: "a5 b5 c6 a5 b5 g5 e5 g5 a5 e5 c5 e5 d5:2 b4:2 a5 b5 c6 d6 e6 d6 c6 b5 c6 a5 b5 g#5 a5:3 . e6:2 d6 c6 d6:2 c6 b5 c6 b5 a5 g5 a5:2 e5:2 f5 a5 c6 a5 g5 b5 d6 b5 c6 b5 a5 g#5 a5:3 .",
        chords: "" },
    Tune { name: "Round the Fire", kind: Kind::Drum, bpm: 420., round: 6, bar: 8., pattern: &[],
        air: "D . t k D t . t D . t k D k t k D . t k D t . t D D t . t k t .", chords: "" },
    Tune { name: "The Long March Home", kind: Kind::Drum, bpm: 330., round: 7, bar: 6., pattern: &[],
        air: "D . k t . k D k t t . . D . k t . k D D t k t k D t k D t k D . t t . .", chords: "" },
];
/// Notes above c1, from a name such as `f#4`.
fn note(t: &str) -> Option<i32> {
    let mut c = t.chars();
    let k = "c d ef g a b".find(c.next()?)? as i32;
    let r = c.as_str();
    let (up, o) = match r.strip_prefix('#') { Some(o) => (1, o), None => (0, r) };
    Some(12 * (o.parse::<i32>().ok()? + 1) + k + up)
}
/// Every note: which, when in beats, and how long.
fn read(t: &'static str) -> (Vec<(&'static str, f32, f32)>, f32) {
    let (mut l, mut at) = (Vec::new(), 0.0);
    for w in t.split_whitespace() {
        let (n, long) = w.split_once(':').map_or((w, 1.0), |(n, d)| (n, d.parse().unwrap_or(1.0)));
        if n != "." {
            n.split('+').for_each(|n| l.push((n, at, long)));
        }
        at += long;
    }
    (l, at)
}
impl Tune {
    /// How long it takes, with the last string dying away.
    pub fn length(&self) -> f32 {
        read(self.air).1 * self.round as f32 * 60.0 / self.bpm + 2.4
    }
    pub fn play(&self) -> Vec<f32> {
        let mut b = Band { b: vec![0.0; (self.length() * RATE as f32) as usize + 8], r: Rng::new(self.bpm as u32 + 7) };
        let beat = 60.0 / self.bpm;
        let (l, long) = read(self.air);
        for turn in 0..self.round {
            let from = turn as f32 * long;
            for (i, (n, at, d)) in l.iter().enumerate() {
                // nobody plays like a clock: a little early, a little late, and the first in a bar with more weight
                let first = (at / self.bar).fract() < 0.01;
                let t = ((from + at) * beat + b.r.range(-0.006, 0.010)).max(0.0);
                let v = b.r.range(0.82, 1.0) * if first { 1.0 } else { 0.84 };
                match self.kind {
                    Kind::Drum => b.drum(n, t, v),
                    Kind::Flute => {
                        let next = l.get(i + 1).is_some_and(|q| (q.1 - at - d).abs() < 0.01);
                        b.flute(note(n).unwrap(), t, d * beat * if next { 1.0 } else { 0.92 }, v);
                    }
                    k => b.string(note(n).unwrap(), t, v * 0.62, k == Kind::Harp),
                }
            }
            self.accompany(&mut b, from, beat, turn);
        }
        let top = b.b.iter().fold(0.0f32, |a, v| a.max(v.abs())).max(1e-3);
        let loud = (b.b.iter().map(|v| v * v).sum::<f32>() / b.b.len() as f32).sqrt().max(1e-3);
        // as loud as the others, whatever it is played on
        let k = (0.62 / top).min(0.085 / loud);
        b.b.iter_mut().for_each(|v| *v *= k);
        // no crack at the end
        let n = b.b.len();
        for i in 0..(RATE as usize).min(n) {
            b.b[n - 1 - i] *= i as f32 / RATE as f32;
        }
        b.b
    }
    fn accompany(&self, b: &mut Band, from: f32, beat: f32, turn: usize) {
        let mut at = from;
        for w in self.chords.split_whitespace() {
            let (n, long) = w.split_once('/').map_or((w, self.bar), |(n, d)| (n, d.parse().unwrap_or(self.bar)));
            let minor = n.ends_with('m');
            let root = note(&format!("{}2", n.trim_end_matches('m'))).unwrap();
            // the deepest string is an e, so whatever is below that goes up
            let root = if root < 40 { root + 12 } else { root };
            let third = if minor { 15 } else { 16 };
            let steps = [0, 7, 12, third, 19];
            let step = self.bar / self.pattern.len() as f32;
            let n = (long / step).round() as usize;
            for i in 0..n {
                let k = self.pattern[i % self.pattern.len()];
                // the first time round one plays it plainly
                if turn == 0 && self.kind == Kind::Lute && i % 2 == 1 {
                    continue;
                }
                let v = if i == 0 { 0.42 } else { 0.24 } * b.r.range(0.85, 1.0);
                let t = (at + i as f32 * step) * beat + b.r.range(0.0, 0.012);
                b.string(root + steps[k], t, v, self.kind == Kind::Harp);
            }
            at += long;
        }
    }
}
struct Band {
    b: Vec<f32>,
    r: Rng,
}
fn hz(n: i32) -> f32 {
    440.0 * 2f32.powf((n - 69) as f32 / 12.0)
}
impl Band {
    /// A string that is plucked: a burst of noise that goes round and round and loses its edge on the way.
    fn string(&mut self, n: i32, t: f32, v: f32, harp: bool) {
        // a lute has two strings for each note, not quite the same
        for (cents, v) in if harp { [(0.0f32, v), (0.0, 0.0)] } else { [(-2.2, v * 0.6), (2.6, v * 0.5)] } {
            if v == 0.0 {
                continue;
            }
            let f = hz(n) * 2f32.powf(cents / 1200.0);
            // the edge that is lost each time round takes a moment as well, or high notes come out flat
            let dull = if harp { 0.46 } else { 0.34 };
            let len = RATE as f32 / f - dull;
            let whole = len.ceil() as usize;
            let part = whole as f32 - len;
            // where it is plucked decides which overtones are missing
            let pick = (whole as f32 * if harp { 0.42 } else { 0.17 }) as usize + 1;
            let mut s: Vec<f32> = (0..whole).map(|_| self.r.range(-1.0, 1.0)).collect();
            let soft = if harp { 7 } else { 4 };
            for _ in 0..soft {
                for i in 1..s.len() {
                    s[i] = 0.5 * (s[i] + s[i - 1]);
                }
            }
            let raw = s.clone();
            for i in 0..s.len() {
                s[i] = raw[i] - raw[(i + s.len() - pick % raw.len()) % raw.len()];
            }
            let top = s.iter().fold(0.0f32, |a, v| a.max(v.abs())).max(1e-3);
            s.iter_mut().for_each(|x| *x /= top);
            // deep strings ring longer
            let ring = if harp { 3.4 } else { 1.9 } * (220.0 / f).powf(0.42);
            let keep = 0.001f32.powf(1.0 / (f * ring));
            let from = (t * RATE as f32) as usize;
            let n = s.len();
            let (mut i, mut last) = (0usize, 0.0f32);
            let (mut body, mut deep) = (0.0f32, 0.0f32);
            for k in 0..((ring * 1.25).min(4.2) * RATE as f32) as usize {
                let a = s[i];
                let b = s[(i + 1) % n];
                let x = a + (b - a) * part;
                let y = (x * (1.0 - dull) + last * dull) * keep;
                last = x;
                s[i] = y;
                i = (i + 1) % n;
                // the box answers: warm around two hundred, and a little air
                body += (x - body) * 0.030;
                deep += (body - deep) * 0.012;
                let o = x * 0.72 + (body - deep) * if harp { 1.1 } else { 1.7 };
                let rise = (k as f32 / 60.0).min(1.0);
                if let Some(q) = self.b.get_mut(from + k) {
                    *q += o * v * rise;
                }
            }
        }
    }
    fn flute(&mut self, n: i32, t: f32, d: f32, v: f32) {
        let f = hz(n);
        let from = (t * RATE as f32) as usize;
        let (mut ph, mut air, mut low) = (0.0f32, 0.0f32, 0.0f32);
        for k in 0..((d + 0.10) * RATE as f32) as usize {
            let s = k as f32 / RATE as f32;
            let level = ease(0.0, 0.055, s) * ease(d + 0.09, d * 0.86, s);
            // the breath swells, and a long note begins to tremble
            let swell = 0.86 + 0.14 * (s / d.max(0.2) * std::f32::consts::PI).sin();
            let shake = 1.0 + 0.0042 * ease(0.25, 0.8, s) * (TAU * 5.1 * s).sin();
            // the pitch slides up into place
            let slide = 1.0 - 0.018 * (-s * 45.0).exp();
            ph = (ph + f * shake * slide / RATE as f32).fract();
            let p = ph * TAU;
            let tone = p.sin() + 0.24 * (2.0 * p).sin() + 0.085 * (3.0 * p).sin() + 0.02 * (4.0 * p).sin();
            let noise = self.r.range(-1.0, 1.0);
            air += (noise - air) * 0.22;
            low += (air - low) * 0.05;
            let breath = (air - low) * (0.030 + 0.17 * (-s * 38.0).exp());
            if let Some(q) = self.b.get_mut(from + k) {
                *q += (tone * 0.34 + breath) * level * swell * v;
            }
        }
    }
    /// `D` is the middle of the skin, `t` the rim, and `k` a lighter touch.
    fn drum(&mut self, n: &str, t: f32, v: f32) {
        let from = (t * RATE as f32) as usize;
        let (deep, v) = match n { "D" => (true, v), "t" => (false, v * 0.55), _ => (false, v * 0.32) };
        let (mut ph, mut slow, mut fast) = (0.0f32, 0.0f32, 0.0f32);
        for k in 0..((if deep { 0.6 } else { 0.22 }) * RATE as f32) as usize {
            let s = k as f32 / RATE as f32;
            let noise = self.r.range(-1.0, 1.0);
            slow += (noise - slow) * if deep { 0.04 } else { 0.30 };
            fast += (slow - fast) * if deep { 0.01 } else { 0.10 };
            let f = if deep { 78.0 + 60.0 * (-s * 34.0).exp() } else { 246.0 + 50.0 * (-s * 60.0).exp() };
            ph = (ph + f / RATE as f32).fract();
            let o = if deep {
                (ph * TAU).sin() * (-s * 8.5).exp() + 0.35 * (ph * TAU * 1.59).sin() * (-s * 15.0).exp() + (slow - fast) * 2.2 * (-s * 40.0).exp()
            } else {
                0.42 * (ph * TAU).sin() * (-s * 26.0).exp() + (slow - fast) * 1.5 * (-s * 46.0).exp()
            };
            if let Some(q) = self.b.get_mut(from + k) {
                *q += o * v * (k as f32 / 25.0).min(1.0);
            }
        }
    }
}
/// How long somebody rests between two tunes.
const REST: f32 = 8.0;
/// What somebody plays at a moment, and how far they have come in it, or nothing while they rest. It goes by the hour of
/// the world and not by who listens, so that two who stand together hear the same.
pub fn now(kind: Kind, who: usize, time: f64) -> Option<(usize, f32)> {
    static LONG: OnceLock<Vec<f32>> = OnceLock::new();
    let long = LONG.get_or_init(|| TUNES.iter().map(Tune::length).collect());
    let l: Vec<usize> = (0..TUNES.len()).filter(|i| TUNES[*i].kind == kind).collect();
    let all: f64 = l.iter().map(|i| (long[*i] + REST) as f64).sum();
    let mut t = (time + who as f64 * 41.3).rem_euclid(all);
    for k in 0..l.len() {
        // not everybody begins with the same one
        let i = l[(k + who) % l.len()];
        if t < long[i] as f64 {
            return Some((i, t as f32));
        }
        t -= long[i] as f64;
        if t < REST as f64 {
            return None;
        }
        t -= REST as f64;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_tune_can_be_read_and_the_chords_last_as_long_as_the_air() {
        for t in &TUNES {
            let (l, long) = read(t.air);
            assert!(!l.is_empty() && l.iter().all(|n| if t.kind == Kind::Drum { "Dtk".contains(n.0) } else { note(n.0).is_some_and(|n| (52..90).contains(&n)) }), "{}", t.name);
            assert!((long / t.bar).fract() < 0.01, "{} lasts {long} beats in bars of {}", t.name, t.bar);
            if !t.chords.is_empty() {
                let c: f32 = t.chords.split_whitespace().map(|w| w.split_once('/').map_or(t.bar, |(_, d)| d.parse().unwrap())).sum();
                assert_eq!(c, long, "{}", t.name);
            }
            assert!((18.0..100.0).contains(&t.length()), "{} takes {} s", t.name, t.length());
        }
        assert_eq!((note("a4"), note("c4"), note("f#5")), (Some(69), Some(60), Some(78)));
    }
    #[test]
    fn strings_are_in_tune_and_nothing_cracks() {
        for (n, harp) in [(45, false), (69, false), (76, true), (57, true)] {
            let mut b = Band { b: vec![0.0; RATE as usize], r: Rng::new(3) };
            b.string(n, 0.0, 1.0, harp);
            // how well it matches itself one period later, for periods near the right one
            let at = |lag: f32| -> f32 { (4000..24000).map(|i| { let j = i as f32 + lag; let k = j as usize; b.b[i] * (b.b[k] * (1.0 - j.fract()) + b.b[k + 1] * j.fract()) }).sum() };
            let right = RATE as f32 / hz(n);
            let best = (-40i32..=40).map(|c| (c, at(right * 2f32.powf(-c as f32 / 1200.0)))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0;
            assert!(best.abs() <= 12, "note {n} is {best} cents off");
        }
        for t in [&TUNES[0], &TUNES[6], &TUNES[8]] {
            let w = t.play();
            assert!(w.iter().all(|v| v.is_finite() && v.abs() < 0.7) && w.last().unwrap().abs() < 0.01, "{}", t.name);
        }
    }
    #[test]
    fn whoever_stands_together_hears_the_same() {
        let (a, b) = (now(Kind::Lute, 5, 1000.0), now(Kind::Lute, 5, 1003.0));
        if let (Some(a), Some(b)) = (a, b) {
            assert!(a.0 != b.0 || (b.1 - a.1 - 3.0).abs() < 0.01);
        }
        let quiet = (0..4000).filter(|t| now(Kind::Harp, 2, *t as f64).is_none()).count();
        assert!((300..1200).contains(&quiet), "{quiet}");
    }
}
