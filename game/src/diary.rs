//! What the game writes down while it runs, for whoever has to find out what went wrong. `logs/latest.log` lies where the
//! game is installed and begins anew each time. The time before that is kept as `previous.log`.

use std::path::PathBuf;
use wire::log::{begin, place, put};

/// Beside the program, or among one's own things where that is not allowed.
fn shelves() -> Vec<PathBuf> {
    let here = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("logs")));
    let own = ink::platform::data_dir().join("logs");
    here.into_iter().chain([own]).collect()
}
/// Begins a new log. `trial` is a script that tries the game out, which has no business where the game is installed.
pub fn open(trial: bool) {
    let l = shelves();
    let found = l[if trial { l.len() - 1 } else { 0 }..].iter().any(|d| begin(d, None).is_ok());
    if found {
        put("game", &format!("Eldoria {} (protocol {}) on {} {}, {} at a time. All times are UTC", wire::build(), wire::PROTOCOL, std::env::consts::OS, std::env::consts::ARCH, std::thread::available_parallelism().map_or(1, |n| n.get())));
        put("game", &format!("written in {}", place().unwrap_or_default().display()));
    }
}
/// Something broke that should not have. It is told where one looks for it, with the way there.
pub fn broke(i: &std::panic::PanicHookInfo) {
    let way = std::backtrace::Backtrace::force_capture();
    put("broken", &format!("{i}\n{way}"));
}

/// How it runs: collects each picture, and says every half minute what it was like.
#[derive(Default)]
pub struct Pulse {
    t: f32,
    n: u32,
    worst: f32,
    /// How many took longer than a tenth of a second.
    slow: u32,
}
impl Pulse {
    /// `dt` is how long the last picture really took. Gives a line when it is time for one.
    pub fn beat(&mut self, dt: f32) -> Option<String> {
        self.t += dt;
        self.n += 1;
        self.worst = self.worst.max(dt);
        self.slow += (dt > 0.1) as u32;
        if self.t < 30.0 {
            return None;
        }
        let l = format!("{:.0} pictures a second, the slowest {:.0} ms, {} slower than 100 ms", self.n as f32 / self.t, self.worst * 1000.0, self.slow);
        *self = Pulse::default();
        Some(l)
    }
}
