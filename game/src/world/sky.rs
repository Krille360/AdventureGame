//! Time of day: where the sun stands and what colour everything gets.

use ink::render::Env;
use ink::*;

/// Sun, sky above, sky at the horizon, shade.
const HOURS: [(f32, [u32; 4]); 9] = [
    (0.0, [0x5a6a9a, 0x101a3c, 0x26345e, 0x4a5286]),
    (4.6, [0x5a6a9a, 0x18244c, 0x3c4a78, 0x4e568a]),
    (6.2, [0xffb98a, 0x5a78b8, 0xf6b89a, 0x8a7a9e]),
    (8.0, [0xffeccc, 0x5a98dc, 0xcfe2ee, 0xa09cc0]),
    (12.5, [0xfff8ea, 0x4a94e4, 0xc4e0f2, 0xa8a8c8]),
    (17.0, [0xffe8c0, 0x5a94d4, 0xe8dcc8, 0xa098bc]),
    (19.4, [0xff9e6a, 0x4a5a9a, 0xf49a78, 0x7a6a94]),
    (21.0, [0x6a70a8, 0x1c2650, 0x4a4a7c, 0x525890]),
    (24.0, [0x5a6a9a, 0x101a3c, 0x26345e, 0x4a5286]),
];
pub fn env(hour: f32, time: f32) -> Env {
    let i = HOURS.iter().position(|h| h.0 > hour).unwrap_or(HOURS.len() - 1).max(1);
    let (a, b) = (&HOURS[i - 1], &HOURS[i]);
    let t = ease(a.0, b.0, hour);
    let c = |k: usize| hex(a.1[k]).vec().lerp(hex(b.1[k]).vec(), t);
    let night = ease(18.6, 20.2, hour).max(1.0 - ease(5.2, 6.8, hour));
    // the sun by day and the moon by night, never quite at the horizon
    let day = (hour - 6.0) / 13.4;
    let a = if (0.0..1.0).contains(&day) { day * PI } else { ((hour + 24.0 - 19.4) % 24.0) / 10.6 * PI };
    let sun = v3(a.cos() * 0.85, a.sin().max(0.0) * 0.95 + 0.10, 0.42).norm();
    Env { moon: !(0.0..1.0).contains(&day), sun, sun_col: c(0) * lerp(1.06, 0.92, night), top: c(1), low: c(2), shade: c(3), night, fog: 0.00155, time, wind: [0.8, 0.45], rain: 0., waves: [[0.; 4]; 3], wakes: [[0.; 4]; 6], wet: 0.0, hurt: 0.0, cloud: 0.0, flash: 0.0, speed: 0.0, dim: 0.0, lamps: Vec::new(), dusk: night, sea: -1e9, push: [0.0; 4], ink: 1.0, cut: [[0.0; 4]; 2], show: [0.0; 4] }
}
