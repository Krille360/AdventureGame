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

/// What one picture cost. Times are in seconds.
#[derive(Clone, Copy, Default)]
pub struct Beat {
    /// From the beginning of the one before it to its own.
    pub whole: f32,
    /// To work it out and hand it to the graphics card, and to have it shown, which is mostly waiting for the card.
    pub work: f32,
    pub show: f32,
    /// What the card says it needed for the last one it is done with. Nothing if it does not say.
    pub card: Option<f32>,
    pub asked: ink::gl::Tally,
}
/// How it runs: collects every picture, sums them up now and then, and says at once when one of them took far too long and
/// what there was to do in it. Nothing is written for a picture like the others, however many there are.
#[derive(Default)]
pub struct Pulse {
    t: f32,
    l: Vec<Beat>,
    /// How long a picture usually takes, in seconds, to tell when one does not.
    usual: f32,
    /// Seconds until the next slow one may be written down, and how many have been left out.
    quiet: f32,
    left: u32,
}
const MS: f32 = 1000.0;
fn part(l: &mut [f32], k: f32) -> f32 {
    l.sort_by(f32::total_cmp);
    l.get(((l.len() as f32 - 1.0) * k).round() as usize).copied().unwrap_or(0.0)
}
impl Pulse {
    /// Gives what there is to write down. `closely` is for whoever wants to find out what is slow, and says more often how
    /// it goes and sooner that something took long. `memory` is only asked for when it is needed.
    pub fn beat(&mut self, b: Beat, closely: bool, memory: impl FnOnce() -> Option<(u32, u32)>) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        self.t += b.whole;
        self.l.push(b);
        self.quiet -= b.whole;
        let busy = b.work + b.show;
        let usual = if self.usual == 0.0 { busy } else { self.usual };
        let (least, times, pause) = if closely { (0.022, 1.7, 0.2) } else { (0.045, 2.5, 2.0) };
        if busy > least && busy > usual * times {
            if self.quiet > 0.0 {
                self.left += 1;
            } else {
                let mut l = format!("a picture took {:.0} ms, where {:.0} is usual: {:.0} to work out and {:.0} to show, and the card ", busy * MS, usual * MS, b.work * MS, b.show * MS);
                l += &b.card.map_or("does not say".into(), |c| format!("needed {:.0} for the last it is done with", c * MS));
                l += &format!(". {} draws, {:.1} MB sent there", b.asked.draws, b.asked.sent);
                if b.asked.programs > 0 {
                    l += &format!(", {} programs made ready", b.asked.programs);
                }
                if self.left > 0 {
                    l += &format!(". {} more like it since the last that was written down", self.left);
                }
                (self.quiet, self.left) = (pause, 0);
                out.push(("slow", l));
            }
        }
        // one that took far too long says nothing about what is usual
        self.usual = usual + (busy.min(usual * 2.0) - usual) * 0.04;
        if self.t >= if closely { 5.0 } else { 30.0 } {
            let n = self.l.len() as f32;
            let of = |f: fn(&Beat) -> f32, k: f32| part(&mut self.l.iter().map(f).collect::<Vec<_>>(), k) * MS;
            let whole = |b: &Beat| b.whole;
            let mut l = format!("{:.0} pictures a second: half within {:.1} ms, 99 of 100 within {:.1}, the slowest {:.0}", n / self.t, of(whole, 0.5), of(whole, 0.99), of(whole, 1.0));
            l += &format!(". Worked out in {:.1} ms (99 of 100 within {:.1})", of(|b| b.work, 0.5), of(|b| b.work, 0.99));
            let mut card: Vec<f32> = self.l.iter().filter_map(|b| b.card).collect();
            l += &if card.is_empty() { ", the card does not say".into() } else { format!(", by the card in {:.1} ({:.1})", part(&mut card, 0.5) * MS, part(&mut card, 0.99) * MS) };
            let sum = |f: fn(&Beat) -> f32| self.l.iter().map(f).sum::<f32>();
            l += &format!(". {:.0} draws and {:.2} million triangles in each, {:.1} MB sent a second", sum(|b| b.asked.draws as f32) / n, sum(|b| b.asked.triangles as f32 / 1e6) / n, sum(|b| b.asked.sent) / self.t);
            l += &memory().map_or(". How much of its memory is taken it does not say".into(), |(all, taken)| format!(". {taken} of its {all} MB are taken"));
            (self.t, self.l) = (0.0, Vec::new());
            out.push(("pace", l));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_as_usual_is_summed_up_and_what_is_not_is_told_at_once() {
        for closely in [false, true] {
            let mut p = Pulse::default();
            let usual = Beat { whole: 0.010, work: 0.004, show: 0.006, card: Some(0.007), asked: ink::gl::Tally { draws: 500, triangles: 2_000_000, sent: 0.1, programs: 0 } };
            let mut told: Vec<(&str, String)> = Vec::new();
            for i in 0..3100 {
                // ten in a row are slow, a while after the beginning
                let b = if (2000..2010).contains(&i) { Beat { whole: 0.080, work: 0.070, card: None, asked: ink::gl::Tally { programs: 2, ..usual.asked }, ..usual } } else { usual };
                told.extend(p.beat(b, closely, || (i > 2500).then_some((12288, 3000))));
            }
            let of = |k: &str| told.iter().filter(|l| l.0 == k).map(|l| l.1.as_str()).collect::<Vec<_>>();
            let (slow, pace) = (of("slow"), of("pace"));
            assert_eq!(pace.len(), if closely { 6 } else { 1 }, "{pace:?}");
            assert!(pace[pace.len() - 1].contains("half within 10.0 ms") && pace[pace.len() - 1].contains("500 draws and 2.00 million triangles") && pace[pace.len() - 1].contains("3000 of its 12288 MB"), "{pace:?}");
            assert!(slow[0].starts_with("a picture took 76 ms, where 10 is usual: 70 to work out and 6 to show, and the card does not say") && slow[0].contains("2 programs made ready"), "{slow:?}");
            // a bad moment does not fill the log
            assert_eq!(slow.len(), if closely { 4 } else { 1 }, "{slow:?}");
        }
    }
    #[test]
    fn a_slow_computer_is_not_told_so_with_every_picture() {
        let mut p = Pulse::default();
        let n: usize = (0..2000).map(|i| p.beat(Beat { whole: 0.09, work: 0.02, show: 0.07 + (i % 3) as f32 * 0.01, ..Default::default() }, true, || None).iter().filter(|l| l.0 == "slow").count()).sum();
        assert_eq!(n, 0);
    }
}
