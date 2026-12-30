//! Every sound and every tune, worked out from numbers. Each noise is made of hiss and tones through filters, the
//! first time it is heard, and kept.

use ink::audio::*;
use ink::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub type Wave = Arc<Vec<f32>>;
#[derive(Clone, Copy, PartialEq)]
enum Form {
    Sine,
    Triangle,
    Saw,
    Square,
}
#[derive(Clone, Copy, PartialEq)]
enum Cut {
    Band,
    Low,
}
fn shape(k: Form, ph: f32) -> f32 {
    match k {
        Form::Sine => (ph * TAU).sin(),
        Form::Triangle => 1.0 - 4.0 * (ph - 0.5).abs(),
        Form::Saw => 2.0 * ph - 1.0,
        Form::Square => if ph < 0.5 { 1.0 } else { -1.0 },
    }
}
/// Hiss through a filter that glides from one height to another.
#[derive(Clone, Copy)]
struct N {
    a: f32,
    d: f32,
    f: f32,
    f1: f32,
    q: f32,
    cut: Cut,
    gain: f32,
}
const N0: N = N { a: 0.003, d: 0.1, f: 1200.0, f1: 0.0, q: 1.0, cut: Cut::Band, gain: 1.0 };
/// A tone that glides, perhaps trembling.
#[derive(Clone, Copy)]
struct T {
    a: f32,
    d: f32,
    f: f32,
    f1: f32,
    form: Form,
    gain: f32,
    vib: f32,
    vr: f32,
}
const T0: T = T { a: 0.003, d: 0.15, f: 300.0, f1: 0.0, form: Form::Sine, gain: 1.0, vib: 0.0, vr: 20.0 };
/// A throat: a rough tone through two hollows.
#[derive(Clone, Copy)]
struct G {
    at: f32,
    f: f32,
    mid: f32,
    f1: f32,
    d: f32,
    a: f32,
    ff: [f32; 2],
    fe: [f32; 2],
    rough: f32,
    rr: f32,
    gain: f32,
    breath: f32,
    form: Form,
}
const G0: G = G { at: 0.0, f: 100.0, mid: 0.0, f1: 80.0, d: 0.5, a: 0.04, ff: [600.0, 1100.0], fe: [0.0; 2], rough: 0.3, rr: 32.0, gain: 1.0, breath: 0.3, form: Form::Saw };
#[derive(Default, Clone, Copy)]
struct Sieve(f32, f32);
impl Sieve {
    fn step(&mut self, x: f32, f: f32, q: f32) -> (f32, f32) {
        let g = (PI * f.clamp(16.0, 18000.0) / RATE as f32).tan();
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let v3 = x - self.1;
        let v1 = a1 * self.0 + a2 * v3;
        let v2 = self.1 + a2 * self.0 + g * a2 * v3;
        self.0 = 2.0 * v1 - self.0;
        self.1 = 2.0 * v2 - self.1;
        (v1 * k, v2)
    }
}
struct Tape {
    b: Vec<f32>,
    r: Rng,
    /// Pitch of everything on it.
    k: f32,
}
fn env(t: f32, a: f32, peak: f32, d: f32) -> f32 {
    if t < a { peak * t / a } else { peak * (0.0001 / peak).powf((t - a) / d) }
}
fn glide(a: f32, b: f32, t: f32) -> f32 {
    a * (b.max(12.0) / a).powf(t.min(1.0))
}
impl Tape {
    fn new(seed: u32) -> Tape {
        Tape { b: Vec::new(), r: Rng::new(seed), k: 1.0 }
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        self.r.range(a, b)
    }
    fn on(&mut self, t: f32, len: f32, mut f: impl FnMut(&mut Rng, f32) -> f32) {
        let a = (t * RATE as f32) as usize;
        let n = (len * RATE as f32) as usize;
        if self.b.len() < a + n {
            self.b.resize(a + n, 0.0);
        }
        for i in 0..n {
            self.b[a + i] += f(&mut self.r, i as f32 / RATE as f32);
        }
    }
    fn n(&mut self, t: f32, o: N) -> &mut Self {
        let f1 = if o.f1 > 0.0 { o.f1 } else { o.f };
        let mut s = Sieve::default();
        let len = o.a + o.d;
        let mut f = o.f;
        let mut i = 0;
        let q = if o.cut == Cut::Low { 10f32.powf(o.q / 20.0) } else { o.q };
        self.on(t, len, |r, t| {
            if i % 16 == 0 {
                f = glide(o.f, f1, t / len);
            }
            i += 1;
            let (band, low) = s.step(r.f() * 2.0 - 1.0, f, q);
            (if o.cut == Cut::Low { low } else { band }) * env(t, o.a, o.gain, o.d)
        });
        self
    }
    fn t(&mut self, t: f32, o: T) -> &mut Self {
        let k = self.k;
        let f1 = if o.f1 > 0.0 { o.f1 } else { o.f };
        let len = o.a + o.d;
        let mut ph = 0.0f32;
        self.on(t, len, |_, t| {
            let f = glide(o.f, f1, t / len) * k + o.vib * (TAU * o.vr * t).sin();
            ph = (ph + f / RATE as f32).fract();
            shape(o.form, ph.abs()) * env(t, o.a, o.gain, o.d)
        });
        self
    }
    fn g(&mut self, o: G) -> &mut Self {
        let k = self.k;
        let len = o.a + o.d;
        let fe = if o.fe[0] > 0.0 { o.fe } else { o.ff };
        let mut ph = [0.0f32, 0.3];
        let mut s = [Sieve::default(); 2];
        let mut ff = o.ff;
        let mut i = 0;
        self.on(o.at, len, |r, t| {
            let u = t / len;
            let f = if o.mid > 0.0 { if u < 0.35 { glide(o.f, o.mid, u / 0.35) } else { glide(o.mid, o.f1, (u - 0.35) / 0.65) } } else { glide(o.f, o.f1, u) } * k;
            let mut x = 0.0;
            for (p, det) in ph.iter_mut().zip([1.0, 1.012]) {
                *p = (*p + f * det / RATE as f32).fract();
                x += shape(o.form, *p) * 0.5;
            }
            x += (r.f() * 2.0 - 1.0) * o.breath;
            x *= 1.0 - o.rough / 2.0 + o.rough * shape(Form::Triangle, (t * o.rr).fract());
            if i % 16 == 0 {
                ff = [0, 1].map(|j| glide(o.ff[j], fe[j], u));
            }
            i += 1;
            (s[0].step(x, ff[0], 4.0).0 * 1.5 + s[1].step(x, ff[1], 3.0).0 * 0.7) * env(t, o.a, o.gain, o.d)
        });
        self
    }
    /// A room around it: many small echoes that lose their edge.
    fn room(mut self, wet: f32, long: f32) -> Wave {
        let n = self.b.len();
        let tail = (long * RATE as f32) as usize;
        let dry = self.b.clone();
        self.b.resize(n + tail, 0.0);
        let mut out = vec![0.0f32; n + tail];
        for (i, d) in [0.0297f32, 0.0371, 0.0411, 0.0437, 0.0533, 0.0617].into_iter().enumerate() {
            let k = (d * RATE as f32) as usize;
            let g = 0.001f32.powf(d / long);
            let mut line = vec![0.0f32; k];
            let mut low = 0.0;
            for (j, o) in out.iter_mut().enumerate() {
                let y = line[j % k];
                low += (y - low) * 0.42;
                line[j % k] = dry.get(j).copied().unwrap_or(0.0) + low * g;
                *o += if i % 2 == 0 { y } else { -y };
            }
        }
        for (b, o) in self.b.iter_mut().zip(&out) {
            *b += *o * wet * 0.34;
        }
        // the last bit fades so that nothing clicks
        let all = self.b.len();
        for (i, b) in self.b.iter_mut().rev().take(600).enumerate() {
            *b *= i as f32 / 600.0;
        }
        let _ = all;
        Arc::new(self.b)
    }
}
fn effect(name: &str, seed: u32) -> Option<Wave> {
    let mut z = Tape::new(seed);
    let (mut wet, mut long) = (0.22, 0.45);
    let tri = Form::Triangle;
    match name {
        "swing" => { z.n(0., N { a: 0.03, d: 0.13, f: 900., f1: 3200., q: 1.2, gain: 0.5, ..N0 }); }
        "swingHeavy" => { z.n(0., N { a: 0.09, d: 0.2, f: 260., f1: 1100., gain: 0.9, ..N0 }).t(0., T { a: 0.08, d: 0.18, f: 90., f1: 60., gain: 0.3, ..T0 }); }
        "hit" => { z.n(0., N { d: 0.07, f: 2600., f1: 700., q: 0.7, gain: 0.9, ..N0 }).t(0., T { d: 0.12, f: 190., f1: 62., gain: 0.9, ..T0 }); }
        "hitHeavy" => { z.n(0., N { d: 0.16, f: 1500., f1: 200., q: 0.5, gain: 1.2, ..N0 }).t(0., T { d: 0.3, f: 130., f1: 36., gain: 1.4, ..T0 }).n(0.02, N { d: 0.3, f: 300., f1: 90., cut: Cut::Low, gain: 0.8, ..N0 }); }
        "stone" => {
            z.n(0., N { d: 0.12, f: 900., f1: 300., q: 2., gain: 1.1, ..N0 });
            for i in 0..4 { let f = 1700. * z.range(0.7, 1.3); z.n(0.04 + i as f32 * 0.05, N { d: 0.04, f, q: 5., gain: 0.5, ..N0 }); }
        }
        "squish" => { z.t(0., T { d: 0.16, f: 180., f1: 460., gain: 0.5, ..T0 }).n(0., N { d: 0.14, f: 500., f1: 1500., q: 3., gain: 0.7, ..N0 }); }
        "clang" => { for f in [820., 1370., 2210., 3130.] { z.t(0., T { d: 0.28, f, f1: f * 0.985, form: tri, gain: 0.22, ..T0 }); } z.n(0., N { d: 0.05, f: 5000., q: 0.8, gain: 0.6, ..N0 }); }
        "parry" => { for f in [1244., 1865., 2489., 3730.] { z.t(0., T { d: 0.75, f, f1: f * 0.995, gain: 0.22, ..T0 }); } z.n(0., N { d: 0.07, f: 6500., q: 0.7, gain: 0.8, ..N0 }); }
        "hurt" => { z.n(0., N { d: 0.1, f: 900., f1: 260., q: 0.6, gain: 1.2, ..N0 }).t(0., T { d: 0.2, f: 150., f1: 44., gain: 1.3, ..T0 }).g(G { at: 0.02, f: 190., mid: 235., f1: 130., d: 0.2, a: 0.015, ff: [720., 1250.], fe: [520., 1050.], rough: 0.15, gain: 1.1, breath: 0.35, ..G0 }); }
        "arrow" => { z.t(0., T { d: 0.12, f: 340., f1: 150., form: tri, gain: 0.7, ..T0 }).n(0.01, N { a: 0.01, d: 0.2, f: 3800., f1: 1200., q: 2., gain: 0.45, ..N0 }); }
        "draw" => { for i in 0..5 { z.n(i as f32 * 0.06, N { d: 0.03, f: 500. + i as f32 * 90., q: 7., gain: 0.3, ..N0 }); } }
        "thunk" => { z.n(0., N { d: 0.05, f: 1800., q: 1.5, gain: 0.8, ..N0 }).t(0., T { d: 0.08, f: 240., f1: 110., gain: 0.8, ..T0 }); }
        "fire" => { z.n(0., N { a: 0.02, d: 0.32, f: 500., f1: 1900., q: 0.7, gain: 0.8, ..N0 }).t(0., T { d: 0.2, f: 240., f1: 90., gain: 0.3, ..T0 }); }
        "ice" => { for i in 0..6 { let f = z.range(1500., 4200.); z.t(i as f32 * 0.035, T { d: 0.3, f, form: tri, gain: 0.16, ..T0 }); } z.n(0., N { d: 0.35, f: 5200., f1: 2200., gain: 0.5, ..N0 }); }
        "zap" => { for i in 0..5 { let f = z.range(1800., 5200.); z.n(i as f32 * 0.035, N { d: 0.03, f, q: 0.8, gain: 0.8, ..N0 }); } z.t(0., T { d: 0.2, f: 90., f1: 50., form: Form::Saw, gain: 0.35, ..T0 }); }
        "thunder" => { z.n(0., N { d: 0.12, f: 2400., f1: 500., cut: Cut::Low, q: 0.5, gain: 0.7, ..N0 }).n(0.06, N { d: 3.4, f: 420., f1: 45., cut: Cut::Low, q: 0.7, gain: 1.5, ..N0 }).n(0.7, N { d: 2.4, f: 210., f1: 38., cut: Cut::Low, q: 0.6, gain: 1.1, ..N0 }).t(0., T { d: 1.6, f: 58., f1: 24., gain: 0.9, ..T0 }); }
        "boom" => { (wet, long) = (0.7, 1.4); z.n(0., N { d: 0.8, f: 900., f1: 60., cut: Cut::Low, q: 0.6, gain: 1.6, ..N0 }).t(0., T { d: 0.7, f: 92., f1: 26., gain: 1.6, ..T0 }).n(0., N { d: 0.05, f: 3000., q: 0.5, ..N0 }); }
        "glass" => { for _ in 0..7 { let (at, d, f) = (z.range(0., 0.07), z.range(0.06, 0.22), z.range(2300., 6200.)); z.t(at, T { d, f, form: tri, gain: 0.13, ..T0 }); } z.n(0., N { d: 0.08, f: 5200., q: 0.8, gain: 0.7, ..N0 }); }
        "bubble" => { for i in 0..5 { let (j, f, f1) = (z.range(0., 0.03), z.range(260., 480.), z.range(700., 1100.)); z.t(i as f32 * 0.07 + j, T { d: 0.06, f, f1, gain: 0.35, ..T0 }); } }
        "heal" => { (wet, long) = (0.5, 1.2); for (i, f) in [523., 659., 784., 1047.].into_iter().enumerate() { z.t(i as f32 * 0.08, T { a: 0.02, d: 0.6, f, gain: 0.22, ..T0 }); } }
        "cast" => { z.t(0., T { a: 0.15, d: 0.5, f: 220., f1: 660., form: tri, gain: 0.25, ..T0 }).n(0., N { a: 0.2, d: 0.4, f: 800., f1: 3000., q: 3., gain: 0.3, ..N0 }); }
        "dash" => { z.n(0., N { a: 0.03, d: 0.2, f: 500., f1: 2200., q: 0.8, gain: 0.6, ..N0 }); }
        "blink" => { z.t(0., T { d: 0.16, f: 1400., f1: 200., gain: 0.4, ..T0 }).t(0.1, T { d: 0.18, f: 300., f1: 1600., gain: 0.4, ..T0 }); }
        "jump" => { z.n(0., N { a: 0.01, d: 0.12, f: 420., f1: 900., gain: 0.35, ..N0 }); }
        "land" => { z.n(0., N { d: 0.09, f: 260., cut: Cut::Low, gain: 0.9, ..N0 }); }
        "stepStone" => { z.n(0., N { d: 0.035, f: 1500., f1: 700., q: 1.2, gain: 0.3, ..N0 }).t(0., T { d: 0.04, f: 170., f1: 90., gain: 0.25, ..T0 }); }
        "stepWood" => { z.t(0., T { d: 0.07, f: 140., f1: 75., gain: 0.55, ..T0 }).n(0., N { d: 0.03, f: 700., gain: 0.25, ..N0 }); }
        "step" | "stepGrass" => { z.n(0., N { d: 0.05, f: 420., f1: 200., q: 0.9, gain: 0.22, ..N0 }); }
        "stomp" => { z.t(0., T { d: 0.22, f: 78., f1: 32., ..T0 }).n(0., N { d: 0.16, f: 240., cut: Cut::Low, gain: 0.8, ..N0 }); }
        "butcher" => { z.n(0., N { a: 0.02, d: 0.1, f: 2400., f1: 900., q: 1.5, gain: 0.6, ..N0 }).n(0.05, N { d: 0.12, f: 420., f1: 240., q: 2., gain: 0.9, ..N0 }); }
        "munch" => { for i in 0..3 { let f = z.range(800., 1900.); z.n(i as f32 * 0.045, N { d: 0.035, f, q: 1.6, gain: 0.6, ..N0 }); } }
        "sizzle" => { z.n(0., N { a: 0.1, d: 1.1, f: 5200., f1: 3800., q: 0.7, gain: 0.35, ..N0 }); }
        "coin" => { z.t(0., T { d: 0.09, f: 988., form: tri, gain: 0.3, ..T0 }).t(0.07, T { d: 0.3, f: 1319., form: tri, gain: 0.3, ..T0 }); }
        "pickup" | "pick" => { z.t(0., T { d: 0.1, f: 520., f1: 780., form: tri, gain: 0.35, ..T0 }); }
        "level" => { (wet, long) = (0.5, 1.2); for (i, f) in [392., 494., 587., 784., 988.].into_iter().enumerate() { z.t(i as f32 * 0.1, T { a: 0.01, d: 0.8, f, form: tri, gain: 0.25, ..T0 }); } }
        "quest" => { for (i, f) in [587., 740., 880.].into_iter().enumerate() { z.t(i as f32 * 0.12, T { a: 0.01, d: 0.6, f, form: tri, gain: 0.25, ..T0 }); } }
        "ui" => { z.t(0., T { d: 0.07, f: 620., f1: 820., form: tri, gain: 0.22, ..T0 }); }
        "deny" => { z.t(0., T { d: 0.1, f: 220., f1: 170., form: tri, gain: 0.35, ..T0 }); }
        "bell" => { (wet, long) = (0.8, 3.0); for (m, g, d) in [(0.5, 0.24, 2.8), (1., 0.3, 2.6), (1.19, 0.16, 1.8), (1.5, 0.11, 1.4), (2., 0.2, 1.5), (2.74, 0.08, 0.8), (4.07, 0.05, 0.4)] { z.t(0., T { a: 0.004, d, f: 294. * m, gain: g, ..T0 }); } z.n(0., N { d: 0.03, f: 2600., q: 1., gain: 0.3, ..N0 }); }
        "horn" => { (wet, long) = (0.7, 1.6); for (at, f, d) in [(0., 110., 0.5), (0.5, 146.8, 1.5)] { for h in 1..4 { let h = h as f32; z.t(at, T { a: 0.09, d, f: f * h, form: Form::Saw, gain: 0.28 / h, vib: 1.4, vr: 5., ..T0 }); } } }
        "breath" => { z.n(0., N { a: 0.1, d: 0.5, f: 420., f1: 800., q: 0.5, gain: 1.1, ..N0 }); }
        "flap" => { z.n(0., N { a: 0.07, d: 0.22, f: 170., f1: 340., q: 0.7, gain: 1.4, ..N0 }); }
        "splash" => { z.n(0., N { a: 0.01, d: 0.16, f: 1100., f1: 500., q: 0.8, gain: 0.7, ..N0 }).n(0.04, N { d: 0.1, f: 3200., q: 1.2, gain: 0.25, ..N0 }); }
        "creak" => { z.t(0., T { d: 0.16, f: 330., f1: 250., gain: 0.10, ..T0 }).n(0., N { d: 0.14, f: 620., q: 7.0, gain: 0.5, ..N0 }).n(0.09, N { d: 0.1, f: 480., q: 8.0, gain: 0.4, ..N0 }); }
        "hoof" => { z.t(0., T { d: 0.05, f: 210., f1: 90., gain: 0.9, ..T0 }).n(0., N { d: 0.035, f: 900., q: 1.4, gain: 0.7, ..N0 }).t(0.09, T { d: 0.05, f: 180., f1: 80., gain: 0.6, ..T0 }); }
        "neigh" => { z.g(G { f: 520., mid: 900., f1: 330., d: 1., a: 0.05, ff: [900., 2000.], fe: [700., 1500.], rough: 0.7, rr: 13., form: tri, gain: 1.4, ..G0 }); }
        "snort" => { z.n(0., N { a: 0.03, d: 0.25, f: 420., f1: 260., gain: 0.9, ..N0 }); }
        "whistle" => { for (at, d) in [(0., 0.14), (0.22, 0.55)] { z.t(at, T { a: 0.01, d, f: 2300., f1: 2380., form: Form::Square, gain: 0.12, vib: 90., vr: 26. }); } }
        "chop" => { z.n(0., N { d: 0.05, f: 1500., f1: 500., gain: 1.2, ..N0 }).t(0., T { d: 0.09, f: 240., f1: 110., gain: 0.8, ..T0 }); }
        "timber" => { z.g(G { f: 50., mid: 120., f1: 45., d: 1.1, a: 0.1, ff: [700., 1500.], rough: 1., rr: 17., breath: 0.2, gain: 0.6, ..G0 }); }
        "anvil" | "craft" => { for f in [1180., 1890., 2960., 4100.] { z.t(0., T { d: 0.5, f, f1: f * 0.99, gain: 0.14, ..T0 }); } z.n(0., N { d: 0.03, f: 4200., q: 0.7, gain: 0.4, ..N0 }); }
        "door" => { z.g(G { f: 60., mid: 95., f1: 70., d: 0.4, a: 0.06, ff: [900., 1700.], rough: 1., rr: 22., breath: 0.05, gain: 0.3, ..G0 }).n(0.35, N { d: 0.07, f: 260., cut: Cut::Low, gain: 0.7, ..N0 }); }
        "page" => { z.n(0., N { a: 0.05, d: 0.13, f: 2600., f1: 5200., q: 0.8, gain: 0.5, ..N0 }).n(0.13, N { d: 0.05, f: 1800., q: 0.8, gain: 0.35, ..N0 }); }
        "learn" => { for (i, f) in [440., 554., 659., 880., 1109., 1319.].into_iter().enumerate() { z.t(i as f32 * 0.07, T { a: 0.01, d: 1., f, form: tri, gain: 0.2, ..T0 }); } }
        "equip" => { z.n(0., N { a: 0.02, d: 0.16, f: 3400., f1: 5400., q: 2., gain: 0.5, ..N0 }); for f in [1560., 2340.] { z.t(0.1, T { d: 0.5, f, gain: 0.13, ..T0 }); } }
        "bird" => { let n = 2 + z.r.below(4); let s = z.range(0.09, 0.16); for i in 0..n { let (d, f, f1) = (z.range(0.04, 0.1), z.range(2400., 4200.), z.range(2600., 5200.)); z.t(i as f32 * s, T { a: 0.01, d, f, f1, gain: 0.12, ..T0 }); } }
        "owl" => { for (at, d) in [(0., 0.34), (0.42, 0.1), (0.62, 0.34)] { z.t(at, T { a: 0.05, d, f: 390., f1: 350., gain: 0.22, vib: 6., vr: 7., ..T0 }); } }
        "gull" => { for i in 0..3 { z.g(G { at: i as f32 * 0.32, f: 900., mid: 1250., f1: 780., d: 0.22, a: 0.03, ff: [1500., 2900.], breath: 0.1, form: tri, gain: 0.5, ..G0 }); } }
        "crackle" => { for _ in 0..4 { let (at, f, gain) = (z.range(0., 0.5), z.range(1500., 5200.), z.range(0.1, 0.5)); z.n(at, N { d: 0.02, f, q: 2., gain, ..N0 }); } }
        "cheer" | "crowd" => {
            for _ in 0..9 {
                let (at, f, mid, f1, d, a, b) = (z.range(0., 0.5), z.range(140., 330.), z.range(220., 460.), z.range(160., 300.), z.range(0.6, 1.5), z.range(600., 900.), z.range(1100., 1700.));
                z.g(G { at, f, mid, f1, d, a: 0.12, ff: [a, b], rough: 0.2, breath: 0.25, gain: 0.22, ..G0 });
            }
            z.n(0., N { a: 0.3, d: 1.6, f: 1400., q: 0.5, gain: 0.35, ..N0 });
        }
        "death" => { for (i, f) in [330., 262., 220., 165.].into_iter().enumerate() { z.t(i as f32 * 0.22, T { a: 0.02, d: 0.9, f, form: tri, gain: 0.25, ..T0 }); } }
        "strum" => { for (i, n) in [57, 60, 64, 69].into_iter().enumerate() { z.t(i as f32 * 0.025, T { d: 0.9, f: hz(n), form: tri, gain: 0.26, ..T0 }); } }
        "string" => { let n = [57, 60, 64, 67, 69, 72][z.r.below(6)]; z.t(0., T { d: 0.7, f: hz(n), form: tri, gain: 0.3, ..T0 }); }
        _ => return None,
    }
    Some(z.room(wet, long))
}
/// Cries. What they are about: alert, attack, hurt, die.
fn cry(who: &str, m: &str, seed: u32) -> Wave {
    let mut z = Tape::new(seed);
    let tri = Form::Triangle;
    let die = m == "die";
    match who {
        "slime" => {
            match m {
                "hurt" => z.t(0., T { d: 0.12, f: 420., f1: 240., gain: 0.5, ..T0 }),
                "die" => z.t(0., T { d: 0.5, f: 520., f1: 90., gain: 0.5, vib: 40., vr: 14., ..T0 }),
                _ => z.t(0., T { a: 0.04, d: 0.14, f: 220., f1: 560., gain: 0.5, ..T0 }),
            };
            z.t(0., T { d: 0.16, f: 180., f1: 460., gain: 0.5, ..T0 }).n(0., N { d: 0.14, f: 500., f1: 1500., q: 3., gain: 0.7, ..N0 });
        }
        "wolf" => match m {
            "alert" => { z.g(G { f: 260., mid: 520., f1: 380., d: 1.3, a: 0.2, ff: [620., 1100.], rough: 0.05, breath: 0.08, form: tri, gain: 1.2, ..G0 }); }
            "attack" => { z.g(G { f: 105., f1: 90., d: 0.32, ff: [420., 900.], rough: 0.8, rr: 38., ..G0 }).g(G { at: 0.26, f: 240., f1: 120., d: 0.14, a: 0.01, ff: [800., 1500.], gain: 1.4, ..G0 }); }
            _ => { z.g(G { f: 620., mid: 820., f1: 380., d: if die { 0.55 } else { 0.17 }, a: 0.01, ff: [1000., 2100.], rough: 0.1, breath: 0.1, form: tri, gain: 1.3, ..G0 }); }
        },
        "goblin" => match m {
            "attack" => { for at in [0., 0.09, 0.18] { z.g(G { at, f: 330. + at * 500., f1: 260., d: 0.07, a: 0.01, ff: [900., 2000.], rough: 0.4, rr: 50., ..G0 }); } }
            "hurt" => { z.g(G { f: 480., mid: 600., f1: 300., d: 0.16, a: 0.01, ff: [1000., 2200.], ..G0 }); }
            "die" => { z.g(G { f: 560., f1: 130., d: 0.6, a: 0.01, ff: [1000., 2100.], fe: [500., 1200.], rough: 0.5, ..G0 }); }
            _ => { z.g(G { f: 300., mid: 460., f1: 360., d: 0.28, ff: [800., 1900.], rough: 0.4, ..G0 }); }
        },
        "golem" => {
            z.n(0., N { a: 0.05, d: if die { 1.2 } else { 0.4 }, f: 160., f1: 90., q: 2., gain: 1.6, ..N0 }).t(0., T { a: 0.05, d: 0.4, f: 60., f1: 42., form: Form::Saw, gain: 0.4, ..T0 }).n(0.05, N { d: 0.12, f: 900., f1: 300., q: 2., gain: 1.1, ..N0 });
            for i in 0..4 { let f = 1700. * z.range(0.7, 1.3); z.n(0.09 + i as f32 * 0.05, N { d: 0.04, f, q: 5., gain: 0.5, ..N0 }); }
        }
        "dragon" => return dragon(z, m),
        "boar" => {
            if m == "hurt" || die {
                z.g(G { f: 520., mid: 700., f1: 260., d: if die { 0.7 } else { 0.25 }, a: 0.01, ff: [900., 1900.], rough: 0.6, ..G0 });
            } else {
                for at in [0., 0.12] { z.g(G { at, f: 95., f1: 75., d: 0.09, ff: [380., 800.], rough: 0.8, rr: 45., gain: 1.3, ..G0 }); }
            }
        }
        "deer" => { z.g(G { f: 330., mid: 390., f1: 210., d: if die { 0.6 } else { 0.28 }, a: 0.03, ff: [620., 1350.], rough: 0.25, form: tri, gain: 1.4, ..G0 }); }
        "fox" => { z.g(G { f: 640., mid: 880., f1: 420., d: 0.18, a: 0.01, ff: [1200., 2300.], gain: 0.8, ..G0 }); }
        "hare" => { z.t(0., T { d: 0.16, f: 1500., f1: 2300., form: tri, gain: 0.25, ..T0 }); }
        "human" => {
            z.g(match m {
                "die" => G { f: 230., mid: 190., f1: 90., d: 0.6, a: 0.02, ff: [700., 1200.], fe: [450., 900.], rough: 0.25, ..G0 },
                "alert" => G { f: 210., mid: 300., f1: 250., d: 0.22, a: 0.02, ff: [760., 1300.], gain: 0.9, ..G0 },
                "attack" => G { f: 180., mid: 250., f1: 150., d: 0.13, a: 0.01, ff: [720., 1250.], rough: 0.1, gain: 0.8, ..G0 },
                _ => G { f: 210., f1: 120., d: 0.22, a: 0.01, ff: [700., 1200.], rough: 0.15, ..G0 },
            });
        }
        _ => {
            z.g(match m {
                "attack" => G { f: 88., mid: 130., f1: 80., d: 0.38, a: 0.06, ff: [480., 950.], fe: [650., 1100.], rough: 0.6, rr: 30., gain: 1.5, ..G0 },
                "hurt" => G { f: 150., f1: 85., d: 0.2, a: 0.01, ff: [560., 1000.], rough: 0.5, gain: 1.4, ..G0 },
                "die" => G { f: 145., mid: 115., f1: 48., d: 1., a: 0.02, ff: [600., 1000.], fe: [300., 700.], rough: 0.7, rr: 22., gain: 1.5, ..G0 },
                _ => G { f: 95., mid: 170., f1: 110., d: 0.75, a: 0.08, ff: [520., 1000.], fe: [720., 1250.], rough: 0.55, gain: 1.6, ..G0 },
            });
        }
    }
    z.room(0.25, 0.5)
}
/// A dragon in many layers: chest, throat, shriek, and a breath that makes the ground tremble.
fn dragon(mut z: Tape, m: &str) -> Wave {
    fn sub(z: &mut Tape, at: f32, d: f32, f: f32, gain: f32) {
        z.t(at, T { a: 0.12, d, f, f1: f * 0.55, gain, vib: 5., vr: 11., ..T0 });
    }
    fn air(z: &mut Tape, at: f32, d: f32, f: f32, f1: f32, gain: f32) {
        z.n(at, N { a: d * 0.25, d: d * 0.75, f, f1, q: 0.5, gain, ..N0 });
    }
    match m {
        "alert" => {
            air(&mut z, 0., 0.7, 260., 700., 0.8);
            sub(&mut z, 0.35, 2.6, 58., 0.9);
            z.g(G { at: 0.35, f: 58., mid: 112., f1: 40., d: 2.7, a: 0.16, ff: [310., 720.], fe: [560., 1050.], rough: 0.85, rr: 23., breath: 1., gain: 2., ..G0 });
            z.g(G { at: 0.35, f: 172., mid: 330., f1: 84., d: 2.2, a: 0.14, ff: [880., 1900.], fe: [620., 1300.], rough: 0.7, rr: 39., breath: 0.5, gain: 0.9, ..G0 });
            z.g(G { at: 0.45, f: 420., mid: 760., f1: 210., d: 1.5, a: 0.2, ff: [1500., 2900.], fe: [1100., 2200.], rough: 0.5, rr: 57., gain: 0.32, ..G0 });
            air(&mut z, 2.6, 1.3, 520., 160., 0.7);
        }
        "attack" => {
            sub(&mut z, 0., 0.9, 64., 0.9);
            z.g(G { f: 78., mid: 140., f1: 52., d: 0.85, a: 0.05, ff: [380., 860.], fe: [600., 1100.], rough: 0.8, rr: 28., breath: 0.8, gain: 1.9, ..G0 }).g(G { at: 0.02, f: 240., mid: 390., f1: 130., d: 0.6, a: 0.05, ff: [1000., 2100.], rough: 0.6, rr: 44., breath: 0.4, gain: 0.7, ..G0 });
        }
        "shriek" => { z.g(G { f: 330., mid: 720., f1: 240., d: 0.75, ff: [1300., 2600.], fe: [900., 1900.], rough: 0.55, rr: 52., breath: 0.4, gain: 1.3, ..G0 }).g(G { at: 0.03, f: 110., mid: 170., f1: 70., d: 0.7, ff: [500., 1000.], rough: 0.8, rr: 30., breath: 0.6, gain: 1.2, ..G0 }); }
        "growl" => {
            sub(&mut z, 0., 1.5, 44., 0.6);
            z.g(G { f: 46., mid: 56., f1: 38., d: 1.7, a: 0.3, ff: [240., 560.], fe: [300., 640.], rough: 1., rr: 17., breath: 0.7, gain: 1.7, ..G0 });
        }
        "chuff" => {
            for q in [0., 0.28] {
                air(&mut z, q, 0.24, 300., 170., 1.1);
                sub(&mut z, q, 0.2, 60., 0.6);
            }
        }
        "hiss" => {
            air(&mut z, 0., 0.75, 2600., 4200., 0.7);
            air(&mut z, 0.05, 0.6, 900., 1500., 0.5);
            z.g(G { f: 70., f1: 60., d: 0.6, a: 0.1, ff: [400., 900.], rough: 1., rr: 34., breath: 0.9, gain: 0.6, ..G0 });
        }
        "inhale" => { z.n(0., N { a: 0.85, d: 0.15, f: 240., f1: 1500., q: 0.6, gain: 1.5, ..N0 }).t(0., T { a: 0.8, d: 0.2, f: 50., f1: 120., form: Form::Saw, gain: 0.3, ..T0 }); }
        "snore" => {
            air(&mut z, 0., 1.5, 150., 260., 0.8);
            z.g(G { at: 0.1, f: 34., mid: 40., f1: 30., d: 1.2, a: 0.3, ff: [180., 420.], rough: 1., rr: 13., breath: 0.6, ..G0 });
            air(&mut z, 1.9, 1.3, 420., 180., 0.5);
        }
        "yawn" => {
            air(&mut z, 0., 1.1, 200., 620., 0.8);
            z.g(G { at: 0.5, f: 92., mid: 128., f1: 48., d: 1.7, a: 0.4, ff: [340., 780.], fe: [240., 600.], rough: 0.35, rr: 15., breath: 0.8, gain: 1.1, ..G0 });
        }
        "die" => {
            sub(&mut z, 0., 3.6, 52., 1.1);
            z.g(G { f: 130., mid: 210., f1: 24., d: 3.4, a: 0.06, ff: [620., 1300.], fe: [140., 420.], rough: 0.9, rr: 20., breath: 0.9, gain: 1.8, ..G0 }).g(G { f: 360., mid: 520., f1: 60., d: 2.4, a: 0.05, ff: [1300., 2500.], fe: [400., 900.], rough: 0.7, rr: 36., breath: 0.5, gain: 0.8, ..G0 });
            air(&mut z, 3., 1.8, 400., 90., 0.9);
        }
        _ => { z.g(G { f: 96., mid: 150., f1: 60., d: 0.55, a: 0.02, ff: [460., 980.], rough: 0.8, rr: 30., breath: 0.7, gain: 1.6, ..G0 }); }
    }
    z.room(0.75, 1.8)
}

// ---------- music ----------
struct Song {
    name: &'static str,
    bpm: f32,
    scale: &'static [i32],
    chords: &'static [&'static [i32]],
}
const SONGS: [Song; 10] = [
    Song { name: "town", bpm: 74., scale: &[60, 62, 64, 67, 69, 72, 74, 76, 79, 81], chords: &[&[41, 57, 60, 64, 67], &[43, 59, 62, 64, 67], &[40, 55, 59, 62, 67], &[45, 57, 60, 64, 67], &[38, 57, 60, 65, 69], &[43, 55, 59, 62, 65], &[36, 55, 60, 62, 64], &[36, 55, 59, 62, 64]] },
    Song { name: "wild", bpm: 62., scale: &[62, 64, 66, 69, 71, 74, 76, 78, 81, 83], chords: &[&[43, 59, 62, 66, 69], &[45, 57, 61, 64, 69], &[42, 57, 61, 64, 66], &[47, 59, 62, 66, 69], &[43, 55, 59, 62, 66], &[42, 57, 61, 64, 69], &[40, 55, 59, 62, 66], &[45, 57, 62, 64, 69]] },
    Song { name: "night", bpm: 54., scale: &[57, 60, 62, 64, 67, 69, 72, 74, 76, 79], chords: &[&[41, 57, 60, 64, 67], &[40, 55, 59, 62, 67], &[38, 57, 60, 64, 65], &[45, 57, 59, 64, 67]] },
    Song { name: "guild", bpm: 104., scale: &[62, 64, 65, 67, 69, 71, 72, 74, 76, 77], chords: &[&[38, 57, 62, 65], &[43, 55, 59, 62], &[36, 55, 60, 64], &[45, 57, 60, 64], &[38, 57, 62, 65], &[41, 57, 60, 65], &[43, 55, 59, 62], &[38, 57, 62, 66]] },
    Song { name: "peak", bpm: 48., scale: &[56, 58, 61, 63, 65, 68, 70, 73], chords: &[&[37, 53, 56, 61], &[34, 53, 58, 61], &[42, 54, 58, 61], &[39, 54, 58, 63]] },
    Song { name: "dragon", bpm: 112., scale: &[56, 58, 59, 61, 63, 64, 68], chords: &[&[37, 52, 56, 61], &[33, 52, 57, 61], &[35, 51, 54, 59], &[32, 51, 56, 60]] },
    Song { name: "elf", bpm: 63., scale: &[62, 64, 66, 68, 69, 71, 73, 74, 76, 78], chords: &[&[38, 57, 62, 66, 73], &[40, 59, 64, 68, 71], &[35, 57, 62, 66, 71], &[42, 57, 61, 66, 69], &[43, 59, 62, 66, 73], &[38, 57, 61, 64, 69], &[40, 56, 59, 64, 71], &[45, 57, 61, 64, 69]] },
    Song { name: "beast", bpm: 94., scale: &[57, 60, 62, 64, 67, 69, 72, 74, 76, 79], chords: &[&[45, 57, 60, 64, 69], &[43, 55, 59, 62, 67], &[45, 57, 60, 64, 69], &[41, 57, 60, 65, 69], &[38, 57, 62, 65, 69], &[43, 55, 59, 62, 67], &[40, 55, 59, 64, 67], &[45, 57, 60, 64, 69]] },
    Song { name: "coast", bpm: 52., scale: &[64, 66, 67, 69, 71, 73, 74, 76, 78, 79], chords: &[&[40, 55, 59, 64, 67], &[38, 57, 62, 66, 69], &[43, 55, 59, 62, 67], &[45, 57, 61, 64, 69], &[40, 55, 59, 64, 71], &[36, 55, 60, 64, 67], &[38, 57, 62, 66, 69], &[40, 55, 59, 64, 67]] },
    Song { name: "battle", bpm: 96., scale: &[57, 60, 62, 64, 67, 69, 72], chords: &[&[45, 57, 60, 64], &[41, 57, 60, 65], &[43, 55, 59, 62], &[40, 56, 59, 64]] },
];
fn hz(n: i32) -> f32 {
    440.0 * 2f32.powf((n - 69) as f32 / 12.0)
}
struct Band {
    z: Tape,
}
impl Band {
    fn pluck(&mut self, n: i32, t: f32, v: f32, d: f32) {
        let f = hz(n);
        self.z.on(t, d, |_, t| {
            let tri = |m: f32| shape(Form::Triangle, (f * m * t).fract());
            (tri(1.0) + 0.28 * (TAU * f * 2.0 * t).sin() + 0.1 * (TAU * f * 3.01 * t).sin()) * env(t, 0.006, v, d - 0.006)
        });
    }
    /// Strings: slightly mistuned saws whose edges open and close.
    fn pad(&mut self, notes: &[i32], t: f32, d: f32) {
        let mut s = Sieve::default();
        let f: Vec<f32> = notes.iter().flat_map(|n| [0.9977, 1.0029].map(|k| hz(*n) * k)).collect();
        let mut cut = 420.0;
        let mut i = 0;
        self.z.on(t, d, |_, t| {
            if i % 32 == 0 {
                cut = if t < d * 0.5 { lerp(420., 900., t / d * 2.0) } else { lerp(900., 400., t / d * 2.0 - 1.0) };
            }
            i += 1;
            let x: f32 = f.iter().map(|f| 2.0 * (f * t).fract() - 1.0).sum();
            let g = if t < d * 0.3 { t / (d * 0.3) } else { (d - t) / (d * 0.7) } * 0.034;
            s.step(x, cut, 1.0).1 * g
        });
    }
    fn flute(&mut self, n: i32, t: f32, d: f32) {
        let f = hz(n);
        let mut ph = 0.0f32;
        self.z.on(t, d + 0.25, |_, t| {
            let v = f * 0.006 * (t / (d * 0.6)).min(1.0) * (TAU * 4.7 * t).sin();
            ph = (ph + (f + v) / RATE as f32).fract();
            ((ph * TAU).sin() + 0.13 * (TAU * f * 2.0 * t).sin()) * 0.075 * ease(0.0, 0.07, t) * ease(d + 0.24, d * 0.8, t)
        });
    }
    fn cello(&mut self, n: i32, t: f32, d: f32, v: f32) {
        let f = hz(n);
        let mut s = Sieve::default();
        self.z.on(t, d + 0.4, |_, t| {
            let w = 1.0 + 0.004 * (TAU * 5.0 * t).sin() * ease(0.3, 1.2, t);
            let x = 2.0 * (f * w * t).fract() - 1.0;
            s.step(x, 620.0, 1.0).1 * v * ease(0.0, 0.25, t) * ease(d + 0.38, d * 0.75, t)
        });
    }
    fn bell(&mut self, n: i32, t: f32, v: f32) {
        let f = hz(n);
        self.z.on(t, 2.6, |_, t| ((TAU * f * t).sin() + 0.4 * (TAU * f * 2.76 * t).sin() + 0.15 * (TAU * f * 5.4 * t).sin()) * env(t, 0.002, v, 2.6));
    }
    fn choir(&mut self, notes: &[i32], t: f32, d: f32, v: f32) {
        let f: Vec<f32> = notes.iter().flat_map(|n| [0.9948, 1.0, 1.0046].map(|k| hz(*n) * k)).collect();
        let mut s = [Sieve::default(); 2];
        self.z.on(t, d + 0.8, |_, t| {
            let x: f32 = f.iter().map(|f| 2.0 * (f * t).fract() - 1.0).sum();
            (s[0].step(x, 620., 3.).0 + s[1].step(x, 1080., 5.).0) * v * (t / 0.3).min(1.0) * if t > d * 0.8 { (-(t - d * 0.8) / 0.25).exp() } else { 1.0 }
        });
    }
    fn hat(&mut self, t: f32, v: f32) {
        let mut last = 0.0;
        self.z.on(t, 0.06, |r, t| {
            let x = r.f() * 2.0 - 1.0;
            let y = (x - last) * 0.6;
            last = x;
            y * env(t, 0.001, v, 0.059)
        });
    }
    fn drum(&mut self, t: f32, v: f32, f: f32) {
        self.z.t(t, T { a: 0.002, d: 0.5, f, f1: f * 0.30, gain: v, ..T0 });
    }
}
/// Writes a tune that can go round and round: harp, soft strings, and a flute that sometimes takes a turn.
fn compose(s: &Song, seed: u32) -> Wave {
    let mut b = Band { z: Tape::new(seed) };
    let q = 60.0 / s.bpm;
    let step = q / 2.0;
    let bars = if s.bpm > 90.0 { 32 } else { 24 };
    let mut motif: Vec<Option<usize>> = vec![None; 16];
    let m = s.name;
    let top = s.scale.len() as i32 - 1;
    for bar in 0..bars {
        let ch = s.chords[bar % s.chords.len()];
        for beat in 0..8usize {
            let t = (bar * 8 + beat) as f32 * step;
            let late = b.z.range(0.0, 0.018);
            let write = |b: &mut Band, every: f32, l: i32, h: i32, moves: &[i32]| {
                let mut i = b.z.range(l as f32, h as f32) as i32;
                (0..16).map(|k| {
                    i = (i + *b.z.r.pick(moves)).clamp(0, top);
                    (b.z.r.f() < if every > 0.5 { every } else if k % 4 == 0 { 0.85 } else { every }).then_some(i as usize)
                }).collect::<Vec<_>>()
            };
            match m {
                "guild" => {
                    // a tune for people who cannot sit still
                    if beat % 4 == 0 {
                        b.pluck(ch[0] + 12, t, 0.16, 0.8);
                        b.drum(t, 0.16, 120.);
                    }
                    if beat % 4 == 2 {
                        for n in &ch[1..] {
                            let j = b.z.range(0.0, 0.015);
                            b.pluck(*n, t + j, 0.06, 0.5);
                        }
                        b.hat(t, 0.05);
                    }
                    if beat % 2 == 1 {
                        b.hat(t, 0.022);
                    }
                    if beat == 0 && bar % 4 == 0 {
                        motif = write(&mut b, 0.72, 2, 6, &[-1, 1, -1, 1, 2, -2]);
                    }
                    if bar % 8 > 1 {
                        if let Some(i) = motif[(bar % 2) * 8 + beat] {
                            b.flute(s.scale[i], t, q * 0.42);
                        }
                    }
                    if beat == 0 && bar % 2 == 0 {
                        b.cello(ch[0] + 12, t, q * 3.0, 0.03);
                    }
                }
                "dragon" => {
                    if [0, 3, 4, 6].contains(&beat) {
                        b.drum(t, if beat == 0 { 0.6 } else { 0.34 }, if beat == 4 { 66. } else { 80. });
                    }
                    if bar % 2 == 1 && beat > 5 {
                        b.drum(t + step / 2.0, 0.24, 140.);
                    }
                    b.hat(t, if beat % 2 == 1 { 0.02 } else { 0.04 });
                    if beat == 0 {
                        b.choir(&ch[1..], t, q * 3.8, 0.085);
                        b.cello(ch[0], t, q * 3.4, 0.13);
                    }
                    b.pluck(ch[1 + (beat * 2 + bar) % 3] + if beat % 4 == 3 { 12 } else { 0 }, t, 0.075, 0.3);
                    if bar % 4 == 3 && beat % 2 == 0 {
                        b.cello(s.scale[(beat / 2 + bar) % s.scale.len()], t, q * 0.8, 0.07);
                    }
                }
                "battle" => {
                    if [0, 3, 6].contains(&beat) {
                        b.drum(t, if beat > 0 { 0.3 } else { 0.5 }, 84.);
                    }
                    if beat == 4 {
                        b.drum(t, 0.24, 130.);
                    }
                    if beat == 0 {
                        b.pad(&ch[1..], t, q * 4.2);
                    }
                    b.pluck(ch[1 + beat % 3] - if beat % 2 == 1 { 0 } else { 12 }, t, 0.09, 0.5);
                    if beat % 4 == 0 {
                        b.pluck(ch[0], t, 0.24, 1.0);
                    }
                }
                _ => {
                    if beat == 0 {
                        b.pad(&ch[1..], t, q * 4.4);
                        b.pluck(ch[0], t, 0.2, 2.6);
                        b.cello(ch[0] + if m == "peak" { 0 } else { 12 }, t, q * 3.6, 0.05);
                    }
                    if m == "beast" {
                        if [0, 3, 4, 6].contains(&beat) {
                            b.drum(t, if beat > 0 { 0.1 } else { 0.19 }, if beat == 4 { 105. } else if beat > 0 { 150. } else { 78. });
                        }
                        if beat % 2 == 1 {
                            b.hat(t, 0.018);
                        }
                    }
                    if beat == 4 && (m == "elf" || m == "town" && bar % 2 == 1) {
                        b.bell(ch[4] + 12, t, 0.035);
                    }
                    if beat == 4 {
                        b.pluck(ch[0] + 12, t, 0.09, 2.0);
                    }
                    // broken chords on the harp, with rests
                    let note = |k: usize| ch.get(k).copied().unwrap_or_else(|| ch[k - 3] + 12);
                    if beat != 0 && b.z.r.f() < if m == "night" { 0.42 } else { 0.7 } {
                        let up = if b.z.r.f() < 0.16 { 12 } else { 0 };
                        let v = b.z.range(0.07, 0.12);
                        b.pluck(note([1, 2, 3, 4, 3, 2, 4, 3][(beat + bar) % 8]) + up, t + late, v, 1.8);
                    }
                    let phrase = bar % 8;
                    if beat == 0 && phrase == 0 {
                        motif = write(&mut b, 0.34, 3, 7, &[-1, 1, 1, -1, 2, -2, 0]);
                    }
                    if matches!(phrase, 2 | 3) || matches!(phrase, 6 | 7) && b.z.r.f() < 0.9 {
                        if let Some(i) = motif[(phrase % 2) * 8 + beat] {
                            let i = if phrase > 5 && beat > 4 { i.saturating_sub(1) } else { i };
                            b.flute(s.scale[i], t + late, if beat % 4 == 0 { q * 1.7 } else { q * 0.8 });
                        }
                    }
                }
            }
        }
    }
    let n = (bars as f32 * 8.0 * step * RATE as f32) as usize;
    let w = b.z.room(0.8, 2.2);
    // what rings on after the end is laid over the beginning, so that the loop has no seam
    let mut o = w[..n.min(w.len())].to_vec();
    o.resize(n, 0.0);
    for (i, v) in w.iter().skip(n).enumerate() {
        o[i % n] += v;
    }
    o.push(o[0]);
    Arc::new(o)
}
/// Two seconds of plain hiss through one filter, to be repeated.
fn drone(f: f32, q: f32, cut: Cut, seed: u32) -> Wave {
    let mut r = Rng::new(seed);
    let mut s = Sieve::default();
    let n = RATE as usize * 4;
    let k = RATE as usize / 2;
    let v: Vec<f32> = (0..n + k).map(|_| { let (b, l) = s.step(r.f() * 2.0 - 1.0, f, q); if cut == Cut::Low { l } else { b } }).collect();
    Arc::new((0..n).map(|i| if i < k { let t = i as f32 / k as f32; v[i] * t.sqrt() + v[n + i] * (1.0 - t).sqrt() } else { v[i] }).collect())
}

// Mono 14.7 kHz signed PCM. Interpolate to the mixer rate once per bank.
fn weather_wave(bytes: &[u8]) -> Wave {
    let mut samples = Vec::with_capacity(bytes.len() / 2 * 3);
    let mut previous = 0.0;
    for b in bytes.chunks_exact(2) {
        let x = i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0;
        samples.extend([lerp(previous, x, 1.0/3.0), lerp(previous, x, 2.0/3.0), x]);
        previous = x;
    }
    Arc::new(samples)
}

/// What the ear needs to know about where one is.
pub struct Around {
    pub inside: bool,
    pub city: bool,
    pub high: f32,
    pub water: f32,
    pub crowd: f32,
    pub wind: f32,
    pub rain: f32,
    /// Under a roof or an umbrella.
    pub roof: bool,
    pub deep: bool,
}
type Tunes = Arc<Mutex<HashMap<&'static str, Option<Wave>>>>;
pub struct Bank {
    effects: HashMap<String, [Option<Wave>; 2]>,
    cries: HashMap<String, Wave>,
    last: HashMap<String, f32>,
    time: f32,
    rng: Rng,
    tunes: Tunes,
    playing: Option<(&'static str, u32, f32)>,
    old: Vec<(u32, f32)>,
    drops: Vec<Wave>,
    next_drop: f32,
    drones: Vec<(u32, f32, f32)>,
    gust: f32,
    /// What the musicians play: the tune, as soon as it has been written, and how long ago somebody heard it.
    concerts: Arc<Mutex<HashMap<usize, Option<Wave>>>>,
    unheard: HashMap<usize, f32>,
    bards: HashMap<u32, Bard>,
}
/// Somebody who plays within hearing.
struct Bard {
    tune: usize,
    voice: u32,
    gain: f32,
}
/// Who plays, which tune, how far they have come in it, how loud it is here and from which side it comes.
pub type Heard = (u32, usize, f32, f32, f32);
impl Default for Bank {
    fn default() -> Self {
        Bank::new()
    }
}
impl Bank {
    pub fn new() -> Bank {
        Bank { effects: HashMap::new(), cries: HashMap::new(), last: HashMap::new(), time: 0.0, rng: Rng::new(9), tunes: Default::default(), playing: None, old: Vec::new(), drops: Vec::new(), next_drop: 0.0, drones: Vec::new(), gust: 0.0, concerts: Default::default(), unheard: HashMap::new(), bards: HashMap::new() }
    }
    /// The tunes one is likely to need are written in the background, one after the other.
    pub fn rehearse(&self, names: &[&'static str]) {
        let l: Vec<&'static Song> = names.iter().filter_map(|n| SONGS.iter().find(|s| s.name == *n)).filter(|s| {
            let mut tunes = self.tunes.lock().unwrap();
            if tunes.contains_key(s.name) { return false; }
            tunes.insert(s.name, None);
            true
        }).collect();
        if l.is_empty() {
            return;
        }
        let t = self.tunes.clone();
        ink::platform::aside(move || {
            for s in l {
                let w = if s.name == "town" { weather_wave(include_bytes!("lanterns.pcm")) } else { compose(s, 71 + s.bpm as u32) };
                t.lock().unwrap().insert(s.name, Some(w));
            }
        });
    }
    fn recent(&mut self, key: &str, gap: f32) -> bool {
        let t = self.time;
        let l = self.last.entry(key.into()).or_insert(-9.0);
        let r = t - *l < gap;
        if !r {
            *l = t;
        }
        r
    }
    /// A sound at the ear, or somewhere to one side.
    pub fn play(&mut self, a: &Audio, name: &str, k: f32, pan: f32, rate: f32) {
        if self.recent(name, if name.starts_with("step") { 0.12 } else { 0.035 }) {
            return;
        }
        let i = self.rng.below(2);
        let e = self.effects.entry(name.into()).or_default();
        if e[i].is_none() {
            e[i] = effect(name, 5 + i as u32 * 31 + name.len() as u32);
        }
        if let Some(w) = &e[i] {
            a.play(w, 0.5 * k, pan, rate * self.rng.range(0.93, 1.07));
        }
    }
    pub fn cry(&mut self, a: &Audio, who: &str, what: &str, k: f32, pan: f32, size: f32) {
        let key = format!("{who} {what}");
        if self.recent(&key, 0.09) {
            return;
        }
        let w = self.cries.entry(key).or_insert_with(|| cry(who, what, 3 + who.len() as u32 * 7 + what.len() as u32));
        a.play(w, 0.55 * k, pan, self.rng.range(0.9, 1.12) / size.clamp(0.5, 2.0));
    }
    /// One has left the world: whoever played there is not heard any more, not even as an echo behind the music of the title page.
    pub fn leave(&mut self, a: &Audio) {
        for b in std::mem::take(&mut self.bards).into_values() {
            a.stop(b.voice);
        }
        // the wind and the rain stay outside as well
        for d in &mut self.drones {
            d.1 = 0.0;
            a.gain(d.0, 0.0);
        }
        self.unheard.clear();
        self.concerts.lock().unwrap().retain(|_, w| w.is_none());
    }
    /// The musicians near by.
    pub fn listen(&mut self, a: &Audio, dt: f32, l: &[Heard]) {
        for (who, tune, at, gain, pan) in l {
            self.unheard.insert(*tune, 0.0);
            let known = self.concerts.lock().unwrap().get(tune).cloned();
            let Some(w) = known else {
                // strings take a moment to tune: it is worked out beside everything else
                self.concerts.lock().unwrap().insert(*tune, None);
                let (c, tune) = (self.concerts.clone(), *tune);
                ink::platform::aside(move || {
                    let w: Wave = Arc::new(crate::tunes::TUNES[tune].play());
                    c.lock().unwrap().insert(tune, Some(w));
                });
                continue;
            };
            let Some(w) = w else { continue };
            if self.bards.get(who).is_some_and(|b| b.tune != *tune) {
                a.stop(self.bards.remove(who).unwrap().voice);
            }
            if !self.bards.contains_key(who) {
                let Some(voice) = a.join(&w, *at) else { continue };
                self.bards.insert(*who, Bard { tune: *tune, voice, gain: 0.0 });
            }
            let Some(b) = self.bards.get_mut(who) else { continue };
            b.gain = damp(b.gain, *gain, 5.0, dt);
            a.place(b.voice, b.gain, *pan);
        }
        self.bards.retain(|who, b| {
            if l.iter().any(|q| q.0 == *who) {
                return true;
            }
            b.gain -= dt * 0.5;
            a.gain(b.voice, b.gain.max(0.0));
            if b.gain <= 0.0 {
                a.stop(b.voice);
            }
            b.gain > 0.0
        });
        // a minute of music is ten megabytes, and nobody carries it along through the woods
        let c = self.concerts.clone();
        self.unheard.retain(|tune, t| {
            *t += dt;
            if *t > 45.0 {
                c.lock().unwrap().remove(tune);
            }
            *t <= 45.0
        });
    }
    /// Music for the mood, and wind, water, voices and rain for the place.
    pub fn update(&mut self, a: &Audio, dt: f32, mood: &'static str, music: f32, around: Option<&Around>) {
        self.time += dt;
        if mood.is_empty() {
            // out in the world there is only the world, and those who play in it
            self.old.extend(self.playing.take().map(|p| (p.1, p.2)));
        } else {
            self.leave(a);
            self.rehearse(&[mood]);
        }
        if !mood.is_empty() && self.playing.is_none_or(|p| p.0 != mood) {
            let w = self.tunes.lock().unwrap().get(mood).cloned().flatten();
            if let Some(w) = w {
                if let Some(p) = self.playing.take() {
                    self.old.push((p.1, p.2));
                }
                self.playing = Some((mood, a.repeat(&w, 0.0), 0.0));
            }
        }
        for o in &mut self.old {
            o.1 -= dt * 0.45;
            a.gain(o.0, o.1.max(0.0));
        }
        self.old.retain(|o| {
            if o.1 <= 0.0 {
                a.stop(o.0);
            }
            o.1 > 0.0
        });
        if let Some(p) = &mut self.playing {
            p.2 = damp(p.2, music * 0.9, 0.9, dt);
            a.gain(p.1, p.2);
        }
        if self.drones.is_empty() {
            for (i, (f, q, c)) in [(420., 0.6, Cut::Band), (3200., 0.7, Cut::Band), (900., 0.5, Cut::Band), (520., 1.6, Cut::Band), (2600., 0.4, Cut::Band), (620., 1.0, Cut::Low), (1150., 2.4, Cut::Band)].into_iter().enumerate() {
                let wave = match i {
                    0 => weather_wave(include_bytes!("wind.pcm")),
                    4 => {
                        let rain = weather_wave(include_bytes!("rain.pcm"));
                        self.drops = rain.chunks(RATE as usize / 2).map(|slice| {
                            let mut v = slice.to_vec();
                            let n = v.len();
                            for (j, x) in v.iter_mut().enumerate() {
                                *x *= (j.min(n - 1 - j) as f32 / 900.0).min(1.0);
                            }
                            Arc::new(v)
                        }).collect();
                        rain
                    }
                    5 => Arc::new(vec![0.0; 128]),
                    _ => drone(f, q, c, 40 + i as u32),
                };
                self.drones.push((a.repeat(&wave, 0.0), 0.0, 0.0));
            }
        }
        self.next_drop -= dt;
        if let Some(w) = around.filter(|w| !w.deep && !w.inside && w.rain > 0.05 && self.next_drop <= 0.0) {
            let i = self.rng.below(self.drops.len());
            a.play(&self.drops[i], 0.38 * w.rain, self.rng.range(-0.85, 0.85), self.rng.range(0.77, 1.16));
            self.next_drop = self.rng.range(0.36, 1.7) / w.rain.max(0.18);
        }
        self.gust += dt;
        let gust = 0.6 + 0.4 * (self.gust * 0.31).sin() * (self.gust * 0.13 + 2.0).sin();
        let want = around.map_or([0.0; 7], |w| {
            let water = if w.inside || w.water > 30.0 { 0.0 } else { 0.055 / (1.0 + (w.water / 7.0).powi(2)) };
            let talk = (w.crowd / 14.0).min(1.0) * if w.inside { 0.5 } else { 1.0 };
            let wind = if w.deep { 0.006 } else if w.inside { 0.004 } else if w.city { 0.012 } else { 0.022 + w.high * 0.09 };
            [wind * (w.wind * 3.2).min(15.0) * (0.8 + gust * 0.2), if w.inside || w.city || w.deep { 0.002 } else { 0.006 * gust * (1.0 - w.high) }, water, talk * 0.03, if w.deep { 0.0 } else { w.rain * if w.inside { 0.065 } else if w.roof { 0.16 } else { 0.29 } }, if w.deep { 0.0 } else { w.rain * if w.roof { 0.11 } else { 0.03 } }, talk * 0.014]
        });
        // voices rise and fall a little
        let babble = 0.75 + 0.35 * (self.gust * 5.1).sin() * (self.gust * 3.3 + 1.0).sin();
        for (i, (d, w)) in self.drones.iter_mut().zip(want).enumerate() {
            d.1 = damp(d.1, w * 2.2, 1.6, dt);
            a.gain(d.0, d.1 * if i == 3 || i == 6 { babble } else { 1.0 });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn everything_makes_a_sound() {
        let all = "swing swingHeavy hit hitHeavy stone squish clang parry hurt arrow draw thunk fire ice zap thunder boom glass bubble heal cast dash blink jump land stepStone stepWood step stomp butcher munch sizzle coin pickup level quest ui deny horn breath flap splash hoof neigh snort whistle chop timber anvil door page learn equip bird owl gull crackle cheer death strum string";
        for n in all.split(' ') {
            let w = effect(n, 3).unwrap();
            let top = w.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            assert!(w.iter().all(|v| v.is_finite()) && top > 0.02 && top < 6.0, "{n} {top}");
        }
        for who in ["slime", "wolf", "goblin", "orc", "golem", "boar", "deer", "fox", "hare", "human"] {
            for m in ["alert", "attack", "hurt", "die"] {
                assert!(cry(who, m, 3).iter().all(|v| v.is_finite()));
            }
        }
        for m in ["alert", "attack", "shriek", "growl", "chuff", "hiss", "inhale", "snore", "yawn", "hurt", "die"] {
            assert!(cry("dragon", m, 3).iter().all(|v| v.is_finite()));
        }
    }
    #[test]
    fn nobody_from_the_world_plays_on_the_title_page() {
        let (a, mut b) = (Audio::start(), Bank::new());
        b.concerts.lock().unwrap().insert(2, Some(Arc::new(vec![0.1; 400_000])));
        b.listen(&a, 0.1, &[(7, 2, 1.0, 0.8, 0.0)]);
        assert_eq!(b.bards.len(), 1);
        b.update(&a, 0.016, "town", 0.6, None);
        assert!(b.bards.is_empty() && b.concerts.lock().unwrap().is_empty());
        // and whoever comes back hears them again
        b.concerts.lock().unwrap().insert(2, Some(Arc::new(vec![0.1; 400_000])));
        b.update(&a, 0.016, "", 0.6, None);
        b.listen(&a, 0.1, &[(7, 2, 1.0, 0.8, 0.0)]);
        assert_eq!(b.bards.len(), 1);
    }
    #[test]
    fn tunes_are_neither_silent_nor_too_loud() {
        for s in [&SONGS[0], &SONGS[3], &SONGS[5]] {
            let w = compose(s, 7);
            let top = w.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            assert!(top > 0.1 && top < 3.0, "{} {top}", s.name);
        }
    }
}
