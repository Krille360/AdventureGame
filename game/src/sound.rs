//! Every sound and every tune, worked out when the game starts.

use ink::audio::*;
use ink::*;
use std::sync::{Arc, Mutex};

pub type Wave = Arc<Vec<f32>>;
pub struct Bank {
    pub swing: [Wave; 2],
    pub hit: [Wave; 2],
    pub heavy: Wave,
    pub step: [Wave; 2],
    pub grass: [Wave; 2],
    pub hurt: Wave,
    pub squish: Wave,
    pub growl: Wave,
    pub grunt: Wave,
    pub stone: Wave,
    pub coin: Wave,
    pub click: Wave,
    pub level: Wave,
    pub drink: Wave,
    pub cast: Wave,
    pub boom: Wave,
    pub parry: Wave,
    pub roll: Wave,
    pub quest: Wave,
    pub death: Wave,
    pub wind: Wave,
    pub birds: Wave,
    pub crickets: Wave,
    tunes: Arc<Mutex<Vec<Option<Wave>>>>,
}
fn fall(t: f32, k: f32) -> f32 {
    (-t * k).exp()
}
/// A voice: a buzzing tone through two hollow spaces.
fn voice(sec: f32, f0: f32, f1: f32, rough: f32, seed: u32, level: impl Fn(f32) -> f32) -> Wave {
    let mut r = Rng::new(seed);
    let mut ph = 0.0f32;
    let mut s = [[0.0f32; 2]; 2];
    synth(sec, move |t| {
        let f = lerp(f0, f1, t / sec) * (1.0 + rough * (r.f() - 0.5));
        ph = (ph + f / RATE as f32).fract();
        let x = (ph * 2.0 - 1.0) * 0.5 + (r.f() - 0.5) * rough;
        let mut o = 0.0;
        for (i, (fr, q)) in [(520.0f32, 0.10f32), (1150.0, 0.14)].into_iter().enumerate() {
            let k = 2.0 * (PI * fr / RATE as f32).sin();
            let h = x - s[i][1] - q * 6.0 * s[i][0];
            s[i][0] += k * h;
            s[i][1] += k * s[i][0];
            o += s[i][0];
        }
        o * level(t)
    })
}
impl Bank {
    pub fn new() -> Bank {
        let bell = |notes: &'static [(f32, f32)], ring: f32| {
            let end = notes.last().unwrap().0 + ring;
            synth(end, move |t| notes.iter().filter(|n| t >= n.0).map(|n| { let u = t - n.0; (tone(n.1, u) + 0.35 * tone(n.1 * 2.76, u) * fall(u, 9.0) + 0.2 * tone(n.1 * 2.0, u)) * fall(u, 4.5) * 0.22 }).sum())
        };
        let step = |seed, hard: f32| hiss(0.10, seed, move |t| lerp(0.05, 0.35, hard) * fall(t, 20.0), |t| fall(t, 42.0) * 0.50);
        let tunes = Arc::new(Mutex::new(vec![None, None, None, None]));
        let give = tunes.clone();
        // the tunes take a moment to write, so that is done while the player reads the title
        std::thread::spawn(move || {
            for i in 0..4 {
                let w = compose(i);
                give.lock().unwrap()[i] = Some(w);
            }
        });
        Bank {
            swing: [3, 4].map(|s| hiss(0.22, s, |t| 0.05 + 0.40 * (t * 14.0).sin().max(0.0), |t| (t * 14.3).sin().max(0.0) * 0.55)),
            hit: [5, 6].map(|s| { let n = hiss(0.20, s, |t| 0.5 * fall(t, 18.0) + 0.05, |t| fall(t, 26.0) * 0.9); let l = n.len(); Arc::new((0..l).map(|i| { let t = i as f32 / RATE as f32; n[i] + tone(150.0 - t * 420.0, t) * fall(t, 22.0) * 0.6 }).collect()) }),
            heavy: synth(0.5, |t| tone(82.0 - t * 60.0, t) * fall(t, 9.0) * 0.9),
            step: [step(11, 1.0), step(12, 0.8)],
            grass: [step(13, 0.25), step(14, 0.15)],
            hurt: voice(0.24, 340.0, 230.0, 0.22, 20, |t| fall(t, 9.0) * 0.7 * ease(0.0, 0.015, t)),
            squish: synth(0.28, |t| (TAU * (220.0 + (t * 46.0).sin() * 90.0 - t * 300.0) * t).sin() * fall(t, 11.0) * 0.5),
            growl: voice(0.6, 96.0, 70.0, 0.55, 21, |t| (t / 0.6 * PI).sin() * 0.7),
            grunt: voice(0.32, 128.0, 86.0, 0.40, 22, |t| fall(t, 7.0) * 0.9 * ease(0.0, 0.02, t)),
            stone: hiss(0.55, 23, |t| 0.02 + 0.07 * fall(t, 6.0), |t| fall(t, 5.5) * 1.1),
            coin: bell(&[(0.0, 1318.5), (0.07, 1975.5)], 0.5),
            click: synth(0.06, |t| tone(880.0, t) * fall(t, 90.0) * 0.35),
            level: bell(&[(0.0, 523.3), (0.11, 659.3), (0.22, 784.0), (0.33, 1046.5), (0.46, 1318.5)], 1.6),
            drink: synth(0.55, |t| (TAU * (330.0 + (t * 9.0).fract() * 260.0) * t).sin() * (1.0 - (t * 9.0).fract()) * 0.30 * fall(t, 1.5)),
            cast: synth(0.5, |t| (tone(440.0 + t * 900.0, t) * 0.25 + tone(663.0 + t * 1300.0, t) * 0.18) * (t * 6.3).sin().max(0.0)),
            boom: hiss(0.8, 24, |t| 0.02 + 0.28 * fall(t, 8.0), |t| fall(t, 5.0) * 1.3),
            parry: synth(0.6, |t| (tone(1860.0, t) + tone(2790.0, t) * 0.6 + tone(4210.0, t) * 0.35) * fall(t, 10.0) * 0.26),
            roll: hiss(0.30, 25, |_| 0.07, |t| (t / 0.30 * PI).sin() * 0.45),
            quest: bell(&[(0.0, 587.3), (0.14, 880.0), (0.30, 1174.7)], 1.6),
            death: synth(1.6, |t| (tone(196.0 - t * 30.0, t) + tone(233.0 - t * 34.0, t) * 0.7) * fall(t, 2.0) * 0.4),
            wind: { let w = hiss(9.0, 26, |t| 0.010 + 0.006 * (t * TAU / 9.0).sin(), |t| 0.22 + 0.10 * (t * TAU / 4.5).sin()); looped(&w, 1.0) },
            birds: { let mut r = Rng::new(44); let calls: Vec<(f32, f32, f32)> = (0..22).map(|_| (r.range(0.0, 13.0), r.range(2300.0, 4300.0), r.range(0.4, 1.0))).collect(); synth(14.0, move |t| calls.iter().map(|c| { let u = t - c.0; if (0.0..0.5).contains(&u) { let p = (u * 9.0).fract(); (TAU * (c.1 * u - 260.0 * (u * 28.0).cos() / 28.0)).sin() * (p * PI).sin() * 0.045 * c.2 } else { 0.0 } }).sum()) },
            crickets: synth(4.0, |t| { let g = if (t * 1.5).fract() < 0.5 { (t * 19.0 * PI).sin().abs() } else { 0.0 }; tone(4300.0, t) * g * 0.030 }),
            tunes,
        }
    }
    pub fn tune(&self, i: usize) -> Option<Wave> {
        self.tunes.lock().unwrap()[i].clone()
    }
}
/// Folds the end over the beginning, so that a loop has no seam.
fn looped(w: &Wave, sec: f32) -> Wave {
    let k = (sec * RATE as f32) as usize;
    let n = w.len() - k;
    Arc::new((0..n).map(|i| if i < k { let t = i as f32 / k as f32; w[i] * t + w[n + i] * (1.0 - t) } else { w[i] }).collect())
}
struct Song {
    bpm: f32,
    scale: &'static [i32],
    chords: &'static [[i32; 5]],
}
/// Town, the wilds, night and battle. The same chords as in the first game.
const SONGS: [Song; 4] = [
    Song { bpm: 74.0, scale: &[60, 62, 64, 67, 69, 72, 74, 76, 79, 81], chords: &[[41, 57, 60, 64, 67], [43, 59, 62, 64, 67], [40, 55, 59, 62, 67], [45, 57, 60, 64, 67], [38, 57, 60, 65, 69], [43, 55, 59, 62, 65], [36, 55, 60, 62, 64], [36, 55, 59, 62, 64]] },
    Song { bpm: 62.0, scale: &[62, 64, 66, 69, 71, 74, 76, 78, 81, 83], chords: &[[43, 59, 62, 66, 69], [45, 57, 61, 64, 69], [42, 57, 61, 64, 66], [47, 59, 62, 66, 69], [43, 55, 59, 62, 66], [42, 57, 61, 64, 69], [40, 55, 59, 62, 66], [45, 57, 62, 64, 69]] },
    Song { bpm: 54.0, scale: &[57, 60, 62, 64, 67, 69, 72, 74, 76, 79], chords: &[[41, 57, 60, 64, 67], [40, 55, 59, 62, 67], [38, 57, 60, 64, 65], [45, 57, 59, 64, 67], [41, 57, 60, 64, 67], [36, 55, 60, 64, 67]] },
    Song { bpm: 104.0, scale: &[57, 60, 62, 64, 67, 69, 72], chords: &[[45, 57, 60, 64, 69], [41, 57, 60, 65, 69], [43, 55, 59, 62, 67], [40, 56, 59, 64, 68], [45, 57, 60, 64, 72], [38, 57, 62, 65, 69], [40, 56, 59, 64, 68], [45, 57, 60, 64, 69]] },
];
fn compose(which: usize) -> Wave {
    let s = &SONGS[which];
    let beat = 60.0 / s.bpm / 2.0;
    let bars = 16;
    let total = beat * 8.0 * bars as f32;
    let tail = 3.0;
    let mut o = vec![0f32; ((total + tail) * RATE as f32) as usize];
    let hz = |n: i32| 440.0 * 2f32.powf((n - 69) as f32 / 12.0);
    let mut r = Rng::new(100 + which as u32);
    let mut put = |t: f32, len: f32, f: &mut dyn FnMut(f32) -> f32| {
        let a = (t * RATE as f32) as usize;
        for i in 0..(len * RATE as f32) as usize {
            if let Some(v) = o.get_mut(a + i) {
                *v += f(i as f32 / RATE as f32);
            }
        }
    };
    let pluck = |n: i32, v: f32| move |t: f32| { let f = hz(n); (tone(f, t) + 0.35 * tone(f * 2.0, t) * fall(t, 3.0) + 0.14 * tone(f * 3.01, t) * fall(t, 6.0)) * v * fall(t, 2.6) * ease(0.0, 0.006, t) };
    let mut motif = [None; 16];
    let mut at = 4i32;
    for (k, m) in motif.iter_mut().enumerate() {
        at = (at + *r.pick(&[-1, 1, 1, -1, 2, -2, 0])).clamp(0, s.scale.len() as i32 - 1);
        *m = (r.f() < if k % 4 == 0 { 0.85 } else { 0.36 }).then_some(at);
    }
    let battle = which == 3;
    for bar in 0..bars {
        let ch = s.chords[bar % s.chords.len()];
        let t0 = bar as f32 * beat * 8.0;
        let long = beat * 8.4;
        // strings: a few slightly mistuned tones with their edges taken off
        for n in &ch[1..] {
            let f = hz(*n);
            put(t0, long, &mut |t| { let e = (t / long * PI).sin(); let mut v = 0.0; for d in [0.9977, 1.0029] { for h in 1..5 { v += tone(f * d * h as f32, t) / (h * h) as f32; } } v * e * if battle { 0.012 } else { 0.015 } });
        }
        put(t0, long, &mut |t| { let f = hz(ch[0] + 12); let w = 1.0 + 0.0035 * (t * 30.0).sin() * ease(0.3, 1.5, t); (tone(f * w, t) + 0.45 * tone(f * 2.0 * w, t) + 0.2 * tone(f * 3.0 * w, t)) * (t / long * PI).sin().powf(0.6) * 0.028 });
        for b in 0..8usize {
            let t = t0 + b as f32 * beat + r.f() * 0.012;
            if battle {
                if [0, 3, 4, 6, 7].contains(&b) {
                    let v = if b == 0 { 0.30 } else { 0.16 };
                    put(t, 0.5, &mut |t| tone(78.0 - t * 50.0, t) * fall(t, 11.0) * v);
                }
                put(t, 0.35, &mut pluck(ch[1 + (b % 2) * 2] - 12, 0.10));
                if b % 2 == 1 { put(t, 0.05, &mut |t| ((t * 91234.5).sin() * 43758.5).fract() * fall(t, 80.0) * 0.05); }
            }
            if b == 0 { put(t, 2.8, &mut pluck(ch[0], 0.13)); } else if b == 4 { put(t, 2.4, &mut pluck(ch[0] + 12, 0.07)); }
            let pat = [1, 2, 3, 4, 3, 2, 4, 3];
            if b != 0 && r.f() < [0.72, 0.62, 0.42, 0.55][which] {
                let n = ch[pat[(b + bar) % 8]] + if r.f() < 0.16 { 12 } else { 0 };
                put(t, 2.0, &mut pluck(n, 0.052 + r.f() * 0.03));
            }
            if matches!(bar % 8, 2 | 3 | 6 | 7) {
                if let Some(i) = motif[(bar % 2) * 8 + b] {
                    let f = hz(s.scale[i as usize]);
                    let d = beat * if b % 4 == 0 { 3.2 } else { 1.7 };
                    let v = if battle { 0.045 } else { 0.055 };
                    put(t, d + 0.4, &mut |t| { let w = 0.006 * ease(0.2, 0.6, t) / 4.7 * (TAU * 4.7 * t).cos(); ((TAU * f * (t - w)).sin() + 0.14 * tone(f * 2.0, t)) * v * ease(0.0, 0.07, t) * ease(d + 0.38, d - 0.1, t) });
                }
            }
        }
    }
    // a room around it: a few echoes that lose their edge
    let n = o.len();
    for (d, g) in [(0.0371, 0.26), (0.0713, 0.20), (0.1137, 0.16), (0.1871, 0.12), (0.2913, 0.08)] {
        let k = (d * RATE as f32) as usize;
        for i in k..n {
            o[i] += o[i - k] * g * 0.5;
        }
    }
    looped(&Arc::new(o), tail)
}
