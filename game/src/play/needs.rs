//! Hunger, thirst, cold, the weather, the hours of the day, and the gifts one is born with.

use super::*;
use crate::world::map::{biome, city_at, haven, Biome};

/// Seconds from full to starving, and from slaked to parched.
const FOOD: f32 = 1700.0;
const DRINK: f32 = 1250.0;
/// A day and a night, in seconds.
pub const DAY: f32 = 1500.0;

/// Wave coefficients shared by the water mesh, its normals and gameplay.
/// Each row is kx, kz, integrated phase and amplitude in metres.
#[derive(Clone, Debug)]
pub struct Surface {
    pub waves: [[f32; 4]; 3],
    pub wakes: [[f32; 4]; 6],
    pub drift: Vec3,
    pub wet: f32,
}
impl Default for Surface {
    fn default() -> Self {
        Self {
            waves: [[0.59, 0.26, 0., 0.067], [-0.32, 0.94, 1.7, 0.036], [1.32, -0.56, 3.2, 0.019]],
            wakes: [[0.; 4]; 6], drift: Vec3::ZERO, wet: 0.,
        }
    }
}
impl Surface {
    fn advance(&mut self, dt: f32, wind: Vec3, rain: f32) {
        // Integrate the velocity rather than multiplying a gust by the age of the world.
        self.drift += wind * dt;
        self.drift.x = self.drift.x.rem_euclid(26.);
        self.drift.z = self.drift.z.rem_euclid(26.);
        self.wet = damp(self.wet, rain, if rain > self.wet { 0.7 } else { 0.035 }, dt);
        for (i, wave) in self.waves.iter_mut().enumerate() {
            let k = wave[0].hypot(wave[1]);
            let push = wind.x * wave[0] + wind.z * wave[1];
            let speed = (9.81 * k).sqrt() + (push * 0.095).clamp(-1.2, 1.5);
            wave[2] = (wave[2] - dt * speed).rem_euclid(TAU);
            let target = [0.061, 0.034, 0.018][i] * (1. + 0.15 * wind.flat().min(12.));
            wave[3] = damp(wave[3], target, 0.52, dt);
        }
        for wake in &mut self.wakes {
            wake[2] += dt;
            if wake[2] >= 1.5 { wake[3] = 0.; }
        }
    }
    pub fn height(&self, x: f32, z: f32, floor: f32) -> f32 {
        if floor >= WATER { return WATER; }
        let wave = self.waves.iter().map(|w| w[3] * (w[0]*x + w[1]*z + w[2]).sin()).sum::<f32>();
        WATER + wave * ease(0., 1.2, WATER - floor)
    }
    pub fn disturb(&mut self, p: Vec3, strength: f32) {
        self.wakes.rotate_right(1);
        self.wakes[0] = [p.x, p.z, 0., strength.clamp(0., 1.)];
    }
}

pub struct Weather {
    pub surface: Surface,
    pub kind: usize,
    pub wind: f32,
    pub cloud: f32,
    pub rain: f32,
    pub flash: f32,
    pub dir: f32,
    pub snow: bool,
    pub inside: bool,
    pub gust: f32,
    /// How cold it is just now after clothes and shelter, and how good the shelter is.
    pub cold: f32,
    pub shelter: f32,
    left: f32,
    gust_t: f32,
    gust_to: f32,
    bolt: f32,
    again: f32,
    thunder: f32,
    told: usize,
    warned: [f32; 3],
    t: f32,
    gnaw: f32,
}
pub struct Sky {
    pub name: &'static str,
    wind: f32,
    cloud: f32,
    rain: f32,
    t: [f32; 2],
    next: &'static [(usize, f32)],
}
pub static SKIES: [Sky; 5] = [
    Sky { name: "Clear", wind: 1.1, cloud: 0.0, rain: 0.0, t: [200., 420.], next: &[(1, 5.), (2, 4.)] },
    Sky { name: "Windy", wind: 5.2, cloud: 0.18, rain: 0.0, t: [120., 260.], next: &[(0, 4.), (2, 4.)] },
    Sky { name: "Overcast", wind: 2.6, cloud: 0.75, rain: 0.0, t: [70., 170.], next: &[(3, 6.), (0, 3.), (1, 2.)] },
    Sky { name: "Rain", wind: 2.9, cloud: 0.95, rain: 0.6, t: [130., 280.], next: &[(2, 5.), (4, 3.), (0, 2.)] },
    Sky { name: "Storm", wind: 8.6, cloud: 1.0, rain: 1.0, t: [70., 150.], next: &[(3, 6.), (1, 2.)] },
];
impl Weather {
    /// Keeps to one kind of weather for a long while, for testing.
    pub fn hold(&mut self, kind: usize) {
        (self.kind, self.told, self.left) = (kind, kind, 9000.0);
    }
    pub fn new(s: &Save) -> Weather {
        let kind = (s.u("sky") as usize).min(4);
        let k = &SKIES[kind];
        Weather { surface: Surface::default(), kind, wind: k.wind, cloud: k.cloud, rain: k.rain, flash: 0.0, dir: 0.7, snow: false, inside: false, gust: 1.0, cold: 0.0, shelter: 1.0, left: s.f("sky.left").max(40.0), gust_t: 0.0, gust_to: 1.0, bolt: 9.0, again: -1.0, thunder: -1.0, told: kind, warned: [-1e9; 3], t: 0.0, gnaw: 0.0 }
    }
    pub fn name(&self) -> &'static str {
        if self.rain > 0.1 && self.snow { if self.kind == 4 { "Snowstorm" } else { "Snow" } } else { SKIES[self.kind].name }
    }
}
/// What rank a gift has, how rare it is, how strong, and its colour.
pub const RANKS: [(&str, f64, u32); 7] = [("S", 1e-7, 0xf0c25a), ("A", 1e-5, 0xe2493c), ("B", 1e-3, 0xe0683c), ("C", 1e-1, 0x8a62b0), ("D", 0.2, 0x5b9ec4), ("E", 0.3, 0x8fae62), ("F", 1.0, 0x9a94a0)];
pub fn hue(rank: &str) -> u32 {
    RANKS.iter().find(|r| r.0 == rank).map_or(0x9a94a0, |r| r.2)
}

impl Play {
    pub(super) fn weather_turns(&mut self, kind: usize, quiet: bool) {
        let left = self.rng.range(SKIES[kind].t[0], SKIES[kind].t[1]);
        let k = &mut self.sky;
        (k.kind, k.left) = (kind, left);
        self.s.set("sky", kind as f64);
        let (snow, inside, told) = (self.sky.snow, self.sky.inside, self.sky.told);
        if !quiet && !inside && told != kind {
            self.tell(match kind {
                0 => "The sky clears.",
                1 => "The wind picks up. Hold on to your hat.",
                2 => "Clouds roll in.",
                3 if snow => "It starts to snow.",
                3 => "It starts to rain.",
                _ if snow => "A snowstorm sweeps in.",
                _ => "A storm breaks. Find a roof.",
            });
        }
        self.sky.told = kind;
    }
    pub fn weather(&mut self, dt: f32) {
        let p = self.men[0].pos;
        let deep = p.x > DEPTH;
        let b = biome(p.x as f64, p.z as f64);
        self.sky.inside = deep || hall_at(p.x, p.z).is_some();
        self.sky.snow = !deep && (b == Biome::Snow || p.y > 34.0);
        self.sky.left -= dt;
        if self.net.is_some() {
            // the server decides when the weather turns
            self.sky.left = self.sky.left.max(1.0);
        }
        if self.sky.left < 0.0 {
            let next = SKIES[self.sky.kind].next;
            let mut r = self.rng.f() * next.iter().map(|n| n.1).sum::<f32>();
            let to = next.iter().find(|n| { r -= n.1; r < 0.0 }).unwrap_or(&next[0]).0;
            self.weather_turns(to, false);
        }
        self.s.set("sky.left", self.sky.left.round() as f64);
        let dry = b == Biome::Savanna;
        let high = ((p.y - 10.0) / 40.0).clamp(0.0, 1.0);
        let k = &SKIES[self.sky.kind];
        let (gt, gto, bolt) = (self.rng.range(1.2, 5.5), if self.rng.f() < 0.3 { self.rng.range(1.4, 2.1) } else { self.rng.range(0.45, 1.1) }, self.rng.range(6.0, 20.0));
        let far = self.rng.range(0.4, 2.8);
        let w = &mut self.sky;
        w.wind = damp(w.wind, k.wind * (1.0 + high * 0.7) * if b == Biome::Coast { 1.3 } else { 1.0 }, 0.35, dt);
        w.cloud = damp(w.cloud, k.cloud * if dry { 0.5 } else { 1.0 }, 0.16, dt);
        w.rain = damp(w.rain, k.rain * if dry { 0.25 } else { 1.0 }, 0.3, dt);
        // the wind turns slowly and comes in gusts
        w.dir += dt * 0.02 * (self.time * 0.037 + 1.0).sin();
        w.gust_t -= dt;
        if w.gust_t < 0.0 {
            (w.gust_t, w.gust_to) = (gt, gto);
        }
        w.gust = damp(w.gust, w.gust_to, 1.8, dt);
        let blow = if w.inside { 0.12 } else { w.wind * w.gust };
        let breeze = v3(w.dir.sin(), 0., w.dir.cos());
        self.wind = self.wind.lerp(breeze * blow.min(16.), 1. - (-dt * 6.).exp());
        w.surface.advance(dt, breeze * (w.wind * w.gust).min(16.), if w.snow { 0. } else { w.rain });
        w.flash = (w.flash - dt * 3.2).max(0.0);
        let mut boom = false;
        if w.kind == 4 && w.rain > 0.5 && !w.snow {
            w.bolt -= dt;
            if w.bolt < 0.0 {
                w.bolt = bolt;
                if !w.inside {
                    (w.flash, w.again) = (1.0, 0.13);
                }
                w.thunder = far * 0.9;
            }
        }
        if w.again > 0.0 {
            w.again -= dt;
            if w.again <= 0.0 {
                w.flash = w.flash.max(0.8);
            }
        }
        if w.thunder > 0.0 {
            w.thunder -= dt;
            boom = w.thunder <= 0.0;
        }
        if boom {
            let k = if self.sky.inside { 0.35 } else { 1.0 / (0.6 + far * 0.5) };
            self.snd("thunder", None, k);
        }
    }
    /// How wet and windy it is for one who stands without a roof.
    pub fn exposure(&self, p: Vec3) -> f32 {
        if p.x > DEPTH || hall_at(p.x, p.z).is_some() {
            return 0.0;
        }
        self.sky.rain * if self.sky.snow { 0.28 } else { 0.36 } + ((self.sky.wind - 3.0) / 9.0).clamp(0.0, 1.0) * 0.16
    }
    /// How good the roof and the fire are. One means no danger at all.
    pub fn shelter(&self, p: Vec3) -> f32 {
        if self.camp.tent.as_ref().is_some_and(|t| (t.0 - p).flat() < 1.7) || self.others_tents().any(|t| (t.0 - p).flat() < 1.7) {
            return 1.0;
        }
        let deep = p.x > DEPTH;
        if !deep && hall_at(p.x, p.z).is_some() {
            return 1.0;
        }
        let mut k: f32 = if deep { 0.35 } else if city_at(p.x, p.z, 0.0).is_some() || haven(p.x, p.z) < 0.0 { 0.45 } else { 0.0 };
        for (q, size) in self.fires() {
            let d = (q - p).flat() - size;
            if d < 7.0 {
                k = k.max(1.25 - d * 0.13);
            }
        }
        k.min(1.0)
    }
    /// From mild to biting.
    pub fn chill(&self, p: Vec3) -> f32 {
        let cave = p.x > DEPTH;
        let b = if p.y > 34.0 { Biome::Snow } else { biome(p.x as f64, p.z as f64) };
        let mut c = self.night * 0.72 + if cave { 0.1 } else {
            match b {
                Biome::Snow => 0.55,
                Biome::Coast => 0.12,
                Biome::Savanna => -0.12,
                Biome::Deep => 0.06,
                _ => 0.0,
            }
        };
        if p.y > 24.0 && !cave {
            c += 0.2;
        }
        if p.y < WATER + 0.1 {
            c += 0.3;
        }
        let m = &self.men[0];
        c += self.exposure(p) * if m.umbrella.is_some() { 0.3 } else { 1.0 };
        (c - self.s.gear(m.cls.id, 'a') as f32 * 0.018 - if m.buff("fed") { 0.08 } else { 0.0 } - if m.buff("warm") { 1.4 } else { 0.0 }).clamp(0.0, 1.4)
    }
    fn remind(&mut self, i: usize, every: f32, text: &'static str) {
        if self.sky.warned[i] + every < self.time {
            self.sky.warned[i] = self.time;
            self.tell(text);
            self.snd("deny", None, 0.6);
        }
    }
    pub fn needs(&mut self, dt: f32) {
        if !self.men[0].alive || self.god {
            return;
        }
        let (p, speed, ride, sprint) = (self.men[0].pos, self.men[0].vel.flat(), self.men[0].mount.is_some(), self.men[0].sprint);
        let work = if ride { 0.8 } else if sprint && speed > 6.0 { 1.7 } else if speed > 1.0 { 1.1 } else { 0.8 };
        let dry = biome(p.x as f64, p.z as f64) == Biome::Savanna && self.night < 0.4;
        let mut food = (self.s.f("food") - dt * 100.0 / FOOD * work).max(0.0);
        let water = (self.s.f("water") - dt * 100.0 / DRINK * work * if dry { 1.35 } else { 1.0 }).max(0.0);
        food = food.min(100.0);
        self.sky.t -= dt;
        if self.sky.t < 0.0 {
            self.sky.t = 0.5;
            let h = self.shelter(p);
            (self.sky.cold, self.sky.shelter) = (self.chill(p) * (1.0 - h), h);
        }
        let bite = self.sky.cold;
        let warmth = (self.s.f("warmth") + if bite > 0.18 { -(bite - 0.18) * dt * 0.95 } else { dt * if self.sky.shelter > 0.5 { 9.0 } else { 2.2 } }).clamp(0.0, 100.0);
        for (k, v) in [("food", food), ("water", water), ("warmth", warmth)] {
            self.s.set(k, v as f64);
        }
        if food < 25.0 {
            self.remind(0, 90.0, if food < 1.0 { "You are starving. Eat something, now." } else { "You are getting hungry. Use food on 1–9 or order a meal." });
        }
        if water < 25.0 {
            self.remind(1, 90.0, if water < 1.0 { "You are dying of thirst. Find water." } else { "You are thirsty. Use a waterskin on 1–9." });
        }
        if warmth < 45.0 && bite > 0.18 {
            self.remind(2, 80.0, if warmth < 1.0 { "You are freezing to death. Find a fire." } else { "You are getting cold. Build a fire with H, or find a roof." });
        }
        // empty meters gnaw at life, slowly and without mercy
        let empty = (food <= 0.0) as u32 + (water <= 0.0) as u32 + (warmth <= 0.0) as u32;
        if empty > 0 && !self.men[0].in_bout {
            self.sky.gnaw += dt;
            if self.sky.gnaw > 4.0 {
                self.sky.gnaw = 0.0;
                let n = (self.men[0].max * 0.018 * empty as f32).ceil();
                self.men[0].life -= n;
                self.popup(p, format!("-{n}"), "pain");
                self.pain = self.pain.max(0.4);
                if self.men[0].life <= 0.0 {
                    let by = if water <= 0.0 { "thirst" } else if food <= 0.0 { "hunger" } else { "the cold" };
                    self.men[0].bane = by;
                    self.men[0].last_foe = Who::None;
                    self.fall(0);
                }
            }
        }
        if warmth <= 0.0 || water <= 0.0 {
            self.men[0].slow = self.men[0].slow.max(0.2);
        }
    }
    /// The sun goes round. Dawn counts the days.
    pub fn clock(&mut self, dt: f32) {
        let t = self.s.get("clock") + (dt / DAY) as f64;
        if self.net.is_some() {
            // the server counts the days
            self.s.put("clock", t.min(0.99999));
        } else if t >= 1.0 {
            self.s.set("clock", t - 1.0);
            self.dawn();
        } else {
            self.s.set("clock", t);
        }
        let d = self.s.f("clock");
        self.night = night(d);
    }
    pub fn dawn(&mut self) {
        self.s.add("day", 1.0);
    }

    // ---------- gifts ----------
    fn roll_rank(&mut self) -> &'static str {
        let r = self.rng.f() as f64 * 0.999 + self.rng.f() as f64 * 1e-6;
        let mut sum = 0.0;
        for (k, odds, _) in &RANKS[..6] {
            sum += odds;
            if r < sum {
                return k;
            }
        }
        "F"
    }
    /// The crystal reads somebody new. Most have one gift, some none, and very few two or three.
    pub fn birth(&mut self) -> Vec<(&'static str, &'static str)> {
        self.s.set("born", 1.0);
        let mut r = self.rng.f();
        let mut n = 0;
        for c in [0.04, 0.9489, 0.01] {
            r -= c;
            if r < 0.0 {
                break;
            }
            n += 1;
        }
        let cls = self.men[0].cls.id;
        let mut pool: Vec<&'static str> = data::LIBRARY.iter().filter(|t| t.cls == cls).map(|t| t.id).collect();
        let mut out = Vec::new();
        for _ in 0..n {
            if pool.is_empty() {
                break;
            }
            let id = pool.swap_remove(self.rng.below(pool.len()));
            let rank = self.roll_rank();
            self.s.say(&format!("gift.{id}"), rank);
            self.s.set(&format!("learned.{id}"), 1.0);
            if let Some(t) = data::LIBRARY.iter().find(|t| t.id == id) {
                if let Some(k) = t.slots.iter().copied().find(|k| self.s.word(&format!("slot.{cls}.{k}")).is_empty()) {
                    self.s.say(&format!("slot.{cls}.{k}"), id);
                }
            }
            out.push((id, rank));
        }
        self.refit();
        self.store();
        out
    }
}
/// How dark it is, from 0 at noon to 1 at midnight. The day starts at sunrise.
pub fn night(d: f32) -> f32 {
    ease(0.56, 0.72, d) * (1.0 - ease(0.90, 0.985, d))
}

#[cfg(test)]
mod surface_tests {
    use super::*;
    #[test]
    fn swell_fades_on_shore_and_rain_drains_slowly() {
        let mut water = Surface::default();
        for _ in 0..180 {
            water.advance(1./60., v3(6., 0., 2.), 1.);
            assert_eq!(water.height(3., 1., WATER), WATER);
            assert!((water.height(3., 1., WATER - 3.) - WATER).abs() < 0.33);
        }
        let wet = water.wet;
        assert!(wet > 0.8);
        water.disturb(Vec3::ZERO, 1.);
        for _ in 0..120 { water.advance(1./60., Vec3::ZERO, 0.); }
        assert!(water.wet > 0.65 && water.wet < wet);
        assert!(water.wakes.iter().all(|w| w[3] == 0.));
    }
    #[test]
    fn changing_wind_does_not_teleport_the_rain() {
        let mut water = Surface::default();
        for _ in 0..3600 { water.advance(1./30., v3(1., 0., 0.), 0.); }
        let x = water.drift.x;
        water.advance(1./30., v3(-3., 0., 0.), 0.);
        assert!((x - water.drift.x - 0.1).abs() < 0.001);
    }
}
