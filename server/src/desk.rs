//! Whoever runs the server gives orders, on the keyboard or in the manager, and both understand the same words.

use crate::hub::Hub;
use crate::realm;
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use wire::*;

pub const ORDERS: &str = "list · say TEXT · kick NAME [WHY] · ban NAME · unban NAME · move HERO GAMERTAG · give NAME THING N · send NAME X Z · set SETTING VALUE\n\
          time 0-24 · weather clear|windy|overcast|rain|storm · siege TOWN · version\n\
          close [MINUTES] [WHY] · open · restart [MINUTES] · stop [MINUTES]";
const UPDATE: &str = "The server is closed for an update. Come back in a while.";

/// The last lines of the log, with numbers, for the manager to show.
static LINES: Mutex<(u64, VecDeque<(u64, String)>)> = Mutex::new((0, VecDeque::new()));
pub fn log(t: &str) {
    let s = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let t = format!("{:02}:{:02}:{:02}  {t}", s / 3600 % 24, s / 60 % 60, s % 60);
    println!("{t}");
    wire::log::put("server", &t[10..]);
    let mut l = LINES.lock().unwrap_or_else(|e| e.into_inner());
    l.0 += 1;
    let n = l.0;
    l.1.push_back((n, t));
    if l.1.len() > 600 {
        l.1.pop_front();
    }
}
/// What only somebody who looks for a fault wants to know. It is written in the files in `logs/`, and not on the screen.
pub fn note(about: &str, t: &str) {
    wire::log::put(about, t);
}
pub fn lines(after: u64) -> Vec<(u64, String)> {
    LINES.lock().unwrap_or_else(|e| e.into_inner()).1.iter().filter(|l| l.0 > after).cloned().collect()
}

/// What happens once everybody has been sent away.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Then {
    /// The doors stay shut and the server waits.
    Wait,
    Restart,
    Stop,
}
/// The server is about to close.
#[derive(Clone, Debug)]
pub struct Plan {
    pub at: Instant,
    pub then: Then,
    pub why: String,
    /// The last warning that was given, in seconds before the end.
    told: u64,
}
#[derive(Default)]
pub struct Desk {
    pub plan: Option<Plan>,
    /// Everybody has been told, and has a moment left to save.
    going: Option<(Instant, Then)>,
}
/// How long something is, in words.
fn span(s: u64) -> String {
    match s {
        0..=59 => format!("{s} seconds"),
        60..=119 => "one minute".into(),
        _ => format!("{} minutes", s / 60),
    }
}
/// Somebody who has been here, by gamertag, account or hero, or an address.
fn known(h: &Hub, v: &str) -> Option<String> {
    if v.parse::<std::net::IpAddr>().is_ok() || h.store.banned(v) {
        return Some(v.into());
    }
    h.store.account(v).or_else(|| Some(h.store.owner(v)?.0.clone()))
}
/// An account as it is written in the log.
fn mark(h: &Hub, account: &str) -> String {
    h.store.player(account).map_or(account.into(), |p| format!("[{}]", p.tag))
}
impl Desk {
    /// Warns those who play, and closes when it is time. Gives what to do once nobody is left.
    pub fn tick(&mut self, h: &mut Hub) -> Option<Then> {
        let now = Instant::now();
        if let Some(p) = &mut self.plan {
            let left = p.at.saturating_duration_since(now).as_secs();
            if p.at <= now {
                let p = self.plan.take().unwrap();
                h.close_doors(&p.why);
                self.going = Some((now + Duration::from_millis(1500), p.then));
            } else if let Some(t) = [600, 300, 240, 180, 120, 60, 30, 10].into_iter().rev().find(|t| left < *t && *t < p.told) {
                p.told = t;
                h.announce(&format!("The server closes in {}. Find a safe place.", span(t)));
            }
        }
        let (at, then) = self.going?;
        if now < at {
            return None;
        }
        self.going = None;
        h.empty_house();
        log("Everybody is out, and every hero is saved");
        Some(then)
    }
    fn close(&mut self, h: &mut Hub, v: &str, then: Then) -> String {
        if self.going.is_some() {
            return "It is closing already.".into();
        }
        let (a, b) = v.split_once(' ').unwrap_or((v, ""));
        let (minutes, why) = match a.parse::<f64>() {
            Ok(m) => (m.clamp(0.0, 24.0 * 60.0), b.trim()),
            _ => (0.0, v.trim()),
        };
        let why = match (why, then) {
            ("", Then::Wait) => UPDATE.to_string(),
            ("", Then::Restart) => "The server is being updated. Come back in a minute.".into(),
            ("", Then::Stop) => "The server has closed.".into(),
            (w, _) => clean(w, LINE),
        };
        let secs = (minutes * 60.0) as u64;
        self.plan = Some(Plan { at: Instant::now() + Duration::from_secs(secs), then, why, told: secs + 1 });
        if secs == 0 {
            return "Closing.".into();
        }
        h.announce(&format!("The server closes in {}.", span(secs)));
        format!("Closing in {}. Write open to change your mind.", span(secs))
    }
    /// Does what is asked. Gives an answer, if there is one.
    pub fn order(&mut self, h: &mut Hub, t: &str) -> String {
        let (k, v) = t.trim().split_once(' ').unwrap_or((t.trim(), ""));
        let v = v.trim();
        // names can have spaces in them: the longest that fits somebody counts
        let who = |h: &Hub| {
            let mut n = v.len();
            loop {
                if let Some(id) = h.find(v[..n].trim()) {
                    return Some((id, v[n..].trim().to_string()));
                }
                n = v[..n].rfind(' ')?;
            }
        };
        let nobody = format!("There is nobody called {v:?}.");
        match k {
            "" => String::new(),
            "list" => std::iter::once(format!("{} of {} players", h.count(), h.conf.players)).chain(h.list()).collect::<Vec<_>>().join("\n"),
            "say" if !v.is_empty() => {
                h.announce(v);
                log(&format!("<{}> {v}", h.conf.title()));
                String::new()
            }
            "kick" => match who(h) {
                Some((id, why)) => {
                    h.tell(id, &Hear::Refused { why: if why.is_empty() { "You were shown the door.".into() } else { clean(&why, LINE) } });
                    h.kick(id);
                    log(&format!("{}was sent away", h.mark(id)));
                    String::new()
                }
                None => nobody,
            },
            "ban" => {
                let id = h.find(v);
                let Some(account) = id.and_then(|i| h.account(i)).filter(|a| !a.is_empty()).or_else(|| known(h, v)) else { return nobody };
                if let Some(id) = id {
                    h.tell(id, &Hear::Refused { why: "You are not welcome here any more.".into() });
                    h.kick(id);
                }
                if h.store.ban(&account, true) {
                    log(&format!("{} is not let in any more", mark(h, &account)));
                    String::new()
                } else {
                    format!("{} was not let in before either.", mark(h, &account))
                }
            }
            "unban" => {
                let account = known(h, v).unwrap_or_else(|| v.into());
                if h.store.ban(&account, false) {
                    log(&format!("{} is let in again", mark(h, &account)));
                    String::new()
                } else {
                    format!("{v} is not on the list.")
                }
            }
            "move" => {
                // both can have spaces in their names
                let two = v.match_indices(' ').map(|(i, _)| (v[..i].trim(), v[i..].trim())).find_map(|(a, b)| Some((h.store.owner(a)?.0.clone(), a.to_string(), h.store.account(b)?)));
                let Some((from, hero, to)) = two else { return "move HERO GAMERTAG. The hero has to exist, and whoever gets it must have been here before.".into() };
                match h.hand(&hero, &to) {
                    Ok(()) => {
                        log(&format!("{} has {hero} now, who was with {}", mark(h, &to), mark(h, &from)));
                        String::new()
                    }
                    Err(e) => e,
                }
            }
            "give" => {
                let Some((id, rest)) = who(h) else { return nobody };
                let (what, n) = rest.split_once(' ').unwrap_or((&rest, "1"));
                match n.trim().parse::<f64>() {
                    Ok(n) if n.is_finite() => match h.gift(id, what, n) {
                        Ok(t) => {
                            log(&(h.mark(id) + &t));
                            String::new()
                        }
                        Err(e) => e,
                    },
                    _ => "How many?".into(),
                }
            }
            "send" => {
                let Some((id, rest)) = who(h) else { return nobody };
                match rest.split_whitespace().map(|v| v.parse::<f32>()).collect::<Result<Vec<_>, _>>().as_deref() {
                    Ok([x, z]) if x.abs() < lore::wells::DEPTH && z.abs() < lore::wells::DEPTH => {
                        h.send(id, *x, *z);
                        String::new()
                    }
                    _ => "Where to? Two numbers, as on the map.".into(),
                }
            }
            "set" => {
                let (a, b) = v.split_once(' ').unwrap_or((v, ""));
                if a == "database" {
                    return "Which database is used stands in server.txt.".into();
                }
                match h.conf.set(a, b.trim()) {
                    Ok(()) => {
                        if let Some((_, v)) = h.conf.all().iter().find(|s| s.0 == a) {
                            h.store.setting(a, v);
                        }
                        log(&format!("{a} is now {}", if a == "password" { "changed" } else if b.is_empty() { "empty" } else { b }));
                        if matches!(a, "address" | "port" | "manager" | "glic" | "product") { "It counts from the next start.".into() } else { String::new() }
                    }
                    Err(e) => e,
                }
            }
            "time" => match v.parse::<f64>().ok().filter(|v| (0.0..=24.0).contains(v)) {
                // the day is counted from seven in the morning
                Some(v) => {
                    h.realm.clock = ((v - 7.0) / 24.0).rem_euclid(1.0);
                    h.tell_world();
                    String::new()
                }
                None => "An hour from 0 to 24.".into(),
            },
            "weather" => match realm::NAMES.iter().position(|n| *n == v) {
                Some(i) => {
                    h.realm.weather(i as u8);
                    h.tell_world();
                    String::new()
                }
                None => format!("One of {}.", realm::NAMES.join(", ")),
            },
            // the bell rings at once, whoever is there
            "siege" => match (0..lore::routes::VILLAGES).find(|p| lore::routes::name(*p).to_lowercase() == v.to_lowercase()) {
                Some(p) => h.besiege(p).unwrap_or_else(|| "Somebody is on the way to a town already, or it is not long ago.".into()),
                None => format!("One of {}.", (0..lore::routes::VILLAGES).map(lore::routes::name).collect::<Vec<_>>().join(", ")),
            },
            "version" => format!("{}, protocol {PROTOCOL}. Only games of this very version are let in.", build()),
            "close" => self.close(h, v, Then::Wait),
            "restart" => self.close(h, v, Then::Restart),
            "stop" | "quit" | "exit" => self.close(h, v, Then::Stop),
            "open" => {
                if self.going.is_some() {
                    return "It is closing just now. Try again in a moment.".into();
                }
                if self.plan.take().is_some() {
                    h.announce("The server stays open after all.");
                }
                if h.shut.take().is_some() {
                    log("The doors are open again");
                }
                String::new()
            }
            _ => ORDERS.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    #[test]
    fn orders_are_carried_out() {
        let dir = crate::store::scratch("desk");
        let (mut h, mut d) = (crate::hub::trial(Config { dir: dir.clone(), ..Default::default() }), Desk::default());
        assert_eq!(d.order(&mut h, "list"), "0 of 16 players");
        assert!(d.order(&mut h, "kick nobody at all").contains("nobody") && d.order(&mut h, "dance").contains("close"));
        assert_eq!(d.order(&mut h, "set players 4"), "");
        assert!(d.order(&mut h, "set players many").contains("will not do") && d.order(&mut h, "set gravity 0").contains("gravity"));
        assert!(h.conf.players == 4 && h.store.settings().unwrap().contains(&("players".into(), "4".into())));
        h.store.greet("acc-1", "Bo Ek", "");
        h.store.greet("acc-2", "Anna", "");
        h.store.make("acc-1", "eldoria 11\nname Stora Mira\n").unwrap();
        assert_eq!((d.order(&mut h, "ban bo ek"), h.store.banned("acc-1"), d.order(&mut h, "unban stora mira"), h.store.banned("acc-1")), (String::new(), true, String::new(), false));
        assert!(d.order(&mut h, "ban Nobody").contains("nobody") && d.order(&mut h, "ban 10.0.0.7").is_empty() && h.store.banned("10.0.0.7"));
        assert!(d.order(&mut h, "move Mira Anna").contains("HERO") && d.order(&mut h, "move stora mira anna").is_empty() && h.store.owner("Stora Mira").unwrap().0 == "acc-2");
        assert!(d.order(&mut h, "siege atlantis").contains("Lightholm") && d.order(&mut h, "siege lightholm").contains("on the way to Lightholm") && d.order(&mut h, "siege Khazrun").contains("already"));
        // a while before it closes one can still change one's mind
        assert!(d.order(&mut h, "close 5 New dragons").contains("5 minutes") && d.plan.as_ref().unwrap().why == "New dragons");
        assert_eq!((d.tick(&mut h), h.shut.clone()), (None, None));
        d.order(&mut h, "open");
        assert!(d.plan.is_none());
        d.order(&mut h, "restart");
        d.tick(&mut h);
        assert!(h.shut.as_deref().unwrap().contains("updated"));
        std::thread::sleep(Duration::from_millis(1600));
        assert_eq!(d.tick(&mut h), Some(Then::Restart));
        d.order(&mut h, "open");
        assert!(h.shut.is_none());
    }
}
