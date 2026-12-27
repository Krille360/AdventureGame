//! Mixes sounds and music. Every sound is made of numbers, there are no recordings.

use crate::math::{Rng, TAU};
use std::sync::{Arc, Mutex};

pub const RATE: u32 = 44100;

struct Voice {
    wave: Arc<Vec<f32>>,
    at: f32,
    rate: f32,
    gain: [f32; 2],
    repeat: bool,
    id: u32,
}
#[derive(Default)]
struct Mix {
    voices: Vec<Voice>,
    volume: f32,
    next: u32,
}
#[derive(Clone)]
pub struct Audio(Arc<Mutex<Mix>>);
impl Audio {
    pub fn start() -> Audio {
        let mix = Arc::new(Mutex::new(Mix { volume: 0.8, ..Default::default() }));
        let m = mix.clone();
        crate::platform::audio_thread(RATE, move |out| {
            let mut m = m.lock().unwrap_or_else(|e| e.into_inner());
            let vol = m.volume;
            for frame in out.chunks_mut(2) {
                let mut s = [0f32; 2];
                for v in &mut m.voices {
                    let i = v.at as usize;
                    let n = v.wave.len();
                    if i + 1 < n {
                        let f = v.at - i as f32;
                        let x = v.wave[i] * (1.0 - f) + v.wave[i + 1] * f;
                        s[0] += x * v.gain[0];
                        s[1] += x * v.gain[1];
                        v.at += v.rate;
                        if v.repeat && v.at as usize + 1 >= n {
                            v.at -= (n - 1) as f32;
                        }
                    }
                }
                for (o, x) in frame.iter_mut().zip(s) {
                    // a soft ceiling instead of a crack when much happens at once
                    *o = ((x * vol).tanh() * 32000.0) as i16;
                }
            }
            m.voices.retain(|v| (v.at as usize) + 1 < v.wave.len());
        });
        Audio(mix)
    }
    /// pan runs from -1 on the left to 1 on the right.
    pub fn play(&self, wave: &Arc<Vec<f32>>, gain: f32, pan: f32, rate: f32) -> u32 {
        self.add(wave, gain, pan, rate, false)
    }
    pub fn repeat(&self, wave: &Arc<Vec<f32>>, gain: f32) -> u32 {
        self.add(wave, gain, 0.0, 1.0, true)
    }
    fn add(&self, wave: &Arc<Vec<f32>>, gain: f32, pan: f32, rate: f32, repeat: bool) -> u32 {
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        m.next += 1;
        let id = m.next;
        if m.voices.len() < 40 {
            m.voices.push(Voice { wave: wave.clone(), at: 0.0, rate, gain: [gain * (1.0 - pan.max(0.0) * 0.7), gain * (1.0 + pan.min(0.0) * 0.7)], repeat, id });
        }
        id
    }
    /// Joins in where a long sound has come after so many seconds.
    pub fn join(&self, wave: &Arc<Vec<f32>>, secs: f32) -> u32 {
        let id = self.add(wave, 0.0, 0.0, 1.0, false);
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = m.voices.iter_mut().find(|v| v.id == id) {
            v.at = secs * RATE as f32;
        }
        id
    }
    /// How loud something is, and from which side it comes.
    pub fn place(&self, id: u32, g: f32, pan: f32) {
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = m.voices.iter_mut().find(|v| v.id == id) {
            v.gain = [g * (1.0 - pan.max(0.0) * 0.7), g * (1.0 + pan.min(0.0) * 0.7)];
        }
    }
    pub fn gain(&self, id: u32, g: f32) {
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = m.voices.iter_mut().find(|v| v.id == id) {
            v.gain = [g; 2];
        }
    }
    pub fn stop(&self, id: u32) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).voices.retain(|v| v.id != id);
    }
    pub fn volume(&self, v: f32) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).volume = v;
    }
}

/// Builds a sound from a function of time in seconds.
pub fn synth(seconds: f32, mut f: impl FnMut(f32) -> f32) -> Arc<Vec<f32>> {
    let n = (seconds * RATE as f32) as usize;
    Arc::new((0..n).map(|i| f(i as f32 / RATE as f32)).collect())
}
/// Filtered noise. `cut` gives the brightness over time, 0 dark to 1 bright.
pub fn hiss(seconds: f32, seed: u32, mut cut: impl FnMut(f32) -> f32, mut level: impl FnMut(f32) -> f32) -> Arc<Vec<f32>> {
    let mut r = Rng::new(seed);
    let (mut a, mut b) = (0.0f32, 0.0f32);
    synth(seconds, move |t| {
        let k = cut(t).clamp(0.002, 1.0);
        a += (r.f() * 2.0 - 1.0 - a) * k;
        b += (a - b) * k;
        b * level(t) / k.sqrt()
    })
}
pub fn tone(freq: f32, t: f32) -> f32 {
    (TAU * freq * t).sin()
}
