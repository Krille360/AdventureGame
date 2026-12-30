//! Mixes sounds and music. Every sound is made of numbers, there are no recordings.

use crate::math::{Rng, TAU};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU8, Ordering};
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
/// Sound that comes bit by bit, such as what somebody far away says. It is held back a little at first, because the bits
/// do not come at an even pace.
struct Stream {
    id: u32,
    wait: VecDeque<f32>,
    /// How far on the way from one number to the next, and the last four of them.
    at: f32,
    last: [f32; 4],
    /// Numbers for each one that is played.
    rate: f32,
    gain: [f32; 2],
    on: bool,
    idle: u32,
}
impl Stream {
    /// How much is held back before anything is heard, and how much there may be before some of it is left out, in seconds.
    const HELD: f32 = 0.07;
    const MOST: f32 = 0.45;
    fn next(&mut self) -> f32 {
        let second = self.rate * RATE as f32;
        if !self.on {
            if (self.wait.len() as f32) < second * Self::HELD {
                self.idle += 1;
                return 0.0;
            }
            (self.on, self.idle) = (true, 0);
        }
        // a little quicker when it has fallen behind, which nobody hears
        let late = self.wait.len() as f32 > second * Self::HELD * 2.4;
        self.at += self.rate * if late { 1.04 } else { 1.0 };
        while self.at >= 1.0 {
            self.at -= 1.0;
            self.last.rotate_left(1);
            self.last[3] = self.wait.pop_front().unwrap_or(0.0);
            // nothing more has come: from now on it is held back again
            if self.wait.is_empty() {
                self.idle += 1;
                self.on = self.idle < 8;
            }
        }
        let ([a, b, c, d], t) = (self.last, self.at);
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
    }
}
#[derive(Default)]
struct Mix {
    voices: Vec<Voice>,
    streams: Vec<Stream>,
    volume: f32,
    next: u32,
}
impl Mix {
    /// The next moment of everything that sounds, left and right in turn.
    fn fill(&mut self, out: &mut [i16]) {
        let vol = self.volume;
        for frame in out.chunks_mut(2) {
            let mut s = [0f32; 2];
            for v in &mut self.voices {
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
            for v in &mut self.streams {
                let x = v.next();
                s[0] += x * v.gain[0];
                s[1] += x * v.gain[1];
            }
            for (o, x) in frame.iter_mut().zip(s) {
                // a soft ceiling instead of a crack when much happens at once
                *o = ((x * vol).tanh() * 32000.0) as i16;
            }
        }
        self.voices.retain(|v| (v.at as usize) + 1 < v.wave.len());
        // somebody who has been quiet for half a minute is forgotten
        self.streams.retain(|v| v.idle < RATE * 30);
    }
}
#[derive(Clone)]
pub struct Audio(Arc<Mutex<Mix>>);
impl Audio {
    pub fn start() -> Audio {
        let mix = Arc::new(Mutex::new(Mix { volume: 0.8, ..Default::default() }));
        let m = mix.clone();
        crate::platform::audio_thread(RATE, move |out| {
            m.lock().unwrap_or_else(|e| e.into_inner()).fill(out);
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
    /// Joins in where a long sound has come after so many seconds, unless there is too much to hear already.
    pub fn join(&self, wave: &Arc<Vec<f32>>, secs: f32) -> Option<u32> {
        let id = self.add(wave, 0.0, 0.0, 1.0, false);
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let v = m.voices.iter_mut().find(|v| v.id == id)?;
        v.at = secs * RATE as f32;
        Some(id)
    }
    /// More of a sound that comes bit by bit, with so many numbers a second. The first time it is as loud as `gain`.
    pub fn stream(&self, id: u32, sound: &[f32], rate: u32, gain: [f32; 2]) {
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let i = m.streams.iter().position(|s| s.id == id).unwrap_or_else(|| {
            m.streams.push(Stream { id, wait: VecDeque::new(), at: 0.0, last: [0.0; 4], rate: rate as f32 / RATE as f32, gain, on: false, idle: 0 });
            m.streams.len() - 1
        });
        let s = &mut m.streams[i];
        s.wait.extend(sound);
        // too late is not at all
        let most = (rate as f32 * Stream::MOST) as usize;
        if s.wait.len() > most {
            let n = s.wait.len() - most / 3;
            s.wait.drain(..n);
        }
    }
    /// How loud such a sound is on the left and on the right.
    pub fn lean(&self, id: u32, gain: [f32; 2]) {
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(s) = m.streams.iter_mut().find(|s| s.id == id) {
            s.gain = gain;
        }
    }
    /// Nothing more of it, at once.
    pub fn cease(&self, id: u32) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).streams.retain(|s| s.id != id);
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

/// The microphone, open for as long as this is held on to.
pub struct Mic {
    sound: Arc<Mutex<Vec<f32>>>,
    /// 0 while it is being opened, 1 when there is something to hear, 2 when there is none, and 3 when nobody wants to hear.
    state: Arc<AtomicU8>,
}
impl Mic {
    pub fn open(rate: u32) -> Mic {
        let (sound, state) = (Arc::new(Mutex::new(Vec::new())), Arc::new(AtomicU8::new(0)));
        let (s, st, told) = (sound.clone(), state.clone(), state.clone());
        crate::platform::ear_thread(rate, move |well| { let _ = told.compare_exchange(0, if well { 1 } else { 2 }, Ordering::Relaxed, Ordering::Relaxed); }, move |l| {
            let mut s = s.lock().unwrap_or_else(|e| e.into_inner());
            // whoever does not fetch it misses the oldest
            if s.len() > rate as usize {
                s.clear();
            }
            s.extend(l.iter().map(|v| *v as f32 / 32768.0));
            st.load(Ordering::Relaxed) != 3
        });
        Mic { sound, state }
    }
    /// What has been heard since the last time.
    pub fn take(&self) -> Vec<f32> {
        std::mem::take(&mut *self.sound.lock().unwrap_or_else(|e| e.into_inner()))
    }
    /// Whether there is no microphone, or one is not allowed to use it.
    pub fn missing(&self) -> bool {
        self.state.load(Ordering::Relaxed) == 2
    }
}
impl Drop for Mic {
    fn drop(&mut self) {
        self.state.store(3, Ordering::Relaxed);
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

#[test]
fn whoever_comes_late_hears_the_rest_of_the_tune() {
    let a = Audio(Arc::new(Mutex::new(Mix { volume: 1.0, ..Default::default() })));
    // a second of silence and a second of sound
    let w = synth(2.0, |t| if t < 1.0 { 0.0 } else { 0.5 });
    let loud = |a: &Audio| { let mut o = [0i16; 200]; a.0.lock().unwrap().fill(&mut o); (o[198], o[199]) };
    let id = a.join(&w, 1.2).unwrap();
    assert_eq!(loud(&a), (0, 0), "it comes in softly");
    a.place(id, 1.0, 0.8);
    let (l, r) = loud(&a);
    assert!(r > 12000 && l > 1000 && l < r / 2, "{l} {r}");
    let b = a.join(&w, 0.2).unwrap();
    a.stop(id);
    a.place(b, 1.0, 0.0);
    assert_eq!(loud(&a), (0, 0), "it has not begun yet");
    assert!((0..60).filter_map(|_| a.join(&w, 0.0)).count() < 40);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A voice that comes in pieces is heard whole, a little later, and what comes far too late is left out.
    #[test]
    fn a_stream_is_even_although_it_comes_in_pieces() {
        let a = Audio(Arc::new(Mutex::new(Mix { volume: 1.0, ..Default::default() })));
        let tone: Vec<f32> = (0..16_000).map(|i| 0.4 * (i as f32 * 0.17).sin()).collect();
        let mut out = Vec::new();
        for (i, l) in tone.chunks(640).enumerate() {
            a.stream(7, l, 16_000, [1.0, 0.0]);
            // now and then two come at the same time
            for _ in 0..if i % 5 == 3 { 0 } else if i % 5 == 4 { 2 } else { 1 } {
                let mut b = [0i16; 1764 * 2];
                a.0.lock().unwrap().fill(&mut b);
                out.extend(b.chunks(2).map(|f| (f[0], f[1])));
            }
        }
        assert!(out.iter().all(|f| f.1 == 0), "only on the left");
        let from = out.iter().position(|f| f.0.abs() > 300).unwrap();
        assert!((1_000..9_000).contains(&from), "{from}");
        // no hole and no crack in the middle of it
        let l = &out[from + 200..out.len() - 4000];
        assert!(l.windows(60).all(|w| w.iter().any(|f| f.0.abs() > 5_000)), "no hole");
        assert!(l.windows(2).all(|w| (w[1].0 as i32 - w[0].0 as i32).abs() < 1_500), "no crack");
        a.stream(7, &vec![0.1; 40_000], 16_000, [1.0; 2]);
        assert!(a.0.lock().unwrap().streams[0].wait.len() < 4_000);
        a.cease(7);
        assert!(a.0.lock().unwrap().streams.is_empty());
    }
}
