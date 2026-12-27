//! What happens, written down line by line for whoever has to find out what went wrong. The game keeps the last two times
//! it was played, and the server a file for each day.
//!
//! No password, e-mail address, ticket, token or key is ever written here. Whatever looks like one is struck out.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

struct Book {
    dir: PathBuf,
    latest: File,
    /// How many days are kept, and the file of the day it is.
    days: Option<(u64, u64, Option<File>)>,
}
static BOOK: Mutex<Option<Book>> = Mutex::new(None);
/// No single line is longer than this.
const LONG: usize = 4000;

/// Days since 1970 as a year, a month and a day.
fn date(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    (yoe + era * 400 + (m <= 2) as u64, m, d)
}
fn named(day: u64) -> String {
    let (y, m, d) = date(day);
    format!("{y:04}-{m:02}-{d:02}.log")
}
/// Strikes out what nobody should read: tokens, keys and addresses.
fn safe(t: &str) -> String {
    let mut o = String::with_capacity(t.len());
    for (i, w) in t.split(' ').enumerate() {
        if i > 0 {
            o.push(' ');
        }
        let core = w.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let secret = core.starts_with("eyJ") || core.len() > 48 && core.chars().all(|c| c.is_ascii_alphanumeric() || "+/=_-.".contains(c)) && core.chars().any(|c| c.is_ascii_digit()) && !core.contains("..") && core.matches('/').count() < 3;
        let mail = core.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.'));
        o.push_str(if secret || mail { "(struck out)" } else { w });
    }
    if o.len() > LONG {
        let n = (0..=LONG).rev().find(|n| o.is_char_boundary(*n)).unwrap_or(0);
        o.truncate(n);
        o.push('…');
    }
    o
}
/// Begins a new `latest.log` in a folder. With `days`, everything is written to a file for the day as well, and those that are
/// older are thrown away. Without, the one before is kept as `previous.log`.
pub fn begin(dir: &Path, days: Option<u64>) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let latest = dir.join("latest.log");
    if days.is_none() {
        let _ = std::fs::rename(&latest, dir.join("previous.log"));
    }
    let book = Book { dir: dir.into(), latest: File::create(latest)?, days: days.map(|n| (n, 0, None)) };
    *BOOK.lock().unwrap_or_else(|e| e.into_inner()) = Some(book);
    Ok(())
}
/// Where it is written, if anywhere.
pub fn place() -> Option<PathBuf> {
    BOOK.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|b| b.dir.clone())
}
impl Book {
    fn today(&mut self, day: u64) {
        let Some((keep, at, file)) = &mut self.days else { return };
        if *at == day && file.is_some() {
            return;
        }
        (*at, *file) = (day, OpenOptions::new().create(true).append(true).open(self.dir.join(named(day))).ok());
        // only what looks like a day is ours to throw away
        let first = named(day.saturating_sub(keep.saturating_sub(1)));
        for f in std::fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let n = f.file_name().to_string_lossy().into_owned();
            let day = n.len() == 14 && n.ends_with(".log") && n[..10].chars().enumerate().all(|(i, c)| if i == 4 || i == 7 { c == '-' } else { c.is_ascii_digit() });
            if day && n < first {
                let _ = std::fs::remove_file(f.path());
            }
        }
    }
}
/// One line: when it was, what it is about, and what there is to say. All times are UTC, in the game and on the server, so
/// that the two can be laid side by side.
pub fn put(about: &str, t: &str) {
    let mut l = BOOK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(b) = &mut *l else { return };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let (s, ms) = (now.as_secs(), now.subsec_millis());
    let (y, m, d) = date(s / 86400);
    b.today(s / 86400);
    let head = format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}.{ms:03}  {about:<9}", s / 3600 % 24, s / 60 % 60, s % 60);
    let mut o = String::new();
    for t in t.lines() {
        o += &format!("{head} {}\n", safe(t));
    }
    let _ = b.latest.write_all(o.as_bytes());
    if let Some((_, _, Some(f))) = &mut b.days {
        let _ = f.write_all(o.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn days_have_names_and_secrets_have_none() {
        assert_eq!((named(0).as_str(), named(20_814).as_str(), named(11_016).as_str()), ("1970-01-01.log", "2026-12-27.log", "2000-02-29.log"));
        assert_eq!(safe("the token eyJhbGciOi.abc.def is here"), "the token (struck out) is here");
        assert_eq!(safe("somebody@example.org has come"), "(struck out) has come");
        assert_eq!(safe("[Krille] Mira has arrived (1 of 16)"), "[Krille] Mira has arrived (1 of 16)");
        assert_eq!(safe(&"a1".repeat(40)), "(struck out)");
        assert!(safe("C:\\Games\\Eldoria\\logs is where it is written down, and it is a long path to go").contains("Eldoria"));
    }
    #[test]
    fn old_days_are_thrown_away_and_the_latest_begins_anew() {
        let d = std::env::temp_dir().join(format!("eldoria-log-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for n in ["2001-01-01.log", "notes.log", "2001-01-01.txt"] {
            std::fs::write(d.join(n), "old").unwrap();
        }
        begin(&d, Some(14)).unwrap();
        put("two lines", "one\ntwo");
        // there is one book for the whole program, and another test may write in it at the same time
        let t = std::fs::read_to_string(d.join("latest.log")).unwrap();
        let l: Vec<&str> = t.lines().filter_map(|l| l.split_once("  two lines ").map(|l| l.1)).collect();
        assert_eq!(l, ["one", "two"], "{t}");
        assert!(!d.join("2001-01-01.log").exists() && d.join("notes.log").exists() && d.join("2001-01-01.txt").exists());
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 4, "today, the latest, and what is not ours");
        begin(&d, None).unwrap();
        assert!(d.join("previous.log").exists());
        *BOOK.lock().unwrap() = None;
        let _ = std::fs::remove_dir_all(&d);
    }
}
