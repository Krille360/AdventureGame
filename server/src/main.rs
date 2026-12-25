//! A server for Eldoria. Start it, let others in through the port, and they can meet.

mod config;
mod hub;
mod realm;
mod store;

use config::Config;
use hub::Hub;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{IpAddr, Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::*;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use wire::*;

/// Messages that may wait for one player before the server gives up on them: about ten seconds' worth.
const QUEUE: usize = 4096;
/// Connections that have not said who they are yet, and connections from one address.
const KNOCKING: usize = 64;
const EACH: usize = 16;
/// The game sends about a hundred messages a second when most is going on.
const PACE: f64 = 500.0;

enum Event {
    Open(u32, TcpStream, IpAddr, hub::Out, Arc<AtomicBool>),
    Say(u32, Say),
    Gone(u32),
    Order(String),
}
fn log(t: &str) {
    let s = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    println!("{:02}:{:02}:{:02}  {t}", s / 3600 % 24, s / 60 % 60, s % 60);
}
/// Listens to one connection until it is over.
fn serve(id: u32, ip: IpAddr, s: TcpStream, to: Sender<Event>, trusted: Arc<AtomicBool>) {
    let _ = s.set_nodelay(true);
    let _ = s.set_read_timeout(Some(Duration::from_secs(12)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(8)));
    let (Ok(mut speaks), Ok(held)) = (s.try_clone(), s.try_clone()) else { return };
    let (out, queue) = sync_channel::<Arc<Vec<u8>>>(QUEUE);
    std::thread::spawn(move || {
        while let Ok(f) = queue.recv() {
            if speaks.write_all(&f).is_err() {
                break;
            }
        }
        let _ = speaks.shutdown(Shutdown::Both);
    });
    if to.send(Event::Open(id, held, ip, out, trusted.clone())).is_err() {
        return;
    }
    let mut r = BufReader::new(&s);
    let (mut room, mut last, mut known) = (PACE, Instant::now(), false);
    // strangers are only listened to for a moment, and only to short words
    while let Ok(m) = read_up_to::<Say>(&mut r, || if trusted.load(Ordering::Relaxed) { LONGEST } else { SHORT }) {
        if !known && trusted.load(Ordering::Relaxed) {
            known = true;
            let _ = s.set_read_timeout(Some(Duration::from_secs(30)));
        }
        let now = Instant::now();
        room = (room + (now - last).as_secs_f64() * PACE).min(PACE * 2.0) - 1.0;
        last = now;
        if room < 0.0 || to.send(Event::Say(id, m)).is_err() {
            break;
        }
    }
    let _ = s.shutdown(Shutdown::Both);
    let _ = to.send(Event::Gone(id));
}
/// Opens the door, and keeps count of who stands in it.
fn listen(l: TcpListener, to: Sender<Event>) {
    let from: Arc<Mutex<HashMap<IpAddr, Vec<Arc<AtomicBool>>>>> = Default::default();
    let mut id = 0;
    for s in l.incoming() {
        let Ok(s) = s else {
            // too many open files, most likely: wait for some to close
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        let Ok(ip) = s.peer_addr().map(|a| a.ip()) else { continue };
        let trusted = Arc::new(AtomicBool::new(false));
        {
            let mut f = from.lock().unwrap_or_else(|e| e.into_inner());
            let strangers = f.values().flatten().filter(|t| !t.load(Ordering::Relaxed)).count();
            let l = f.entry(ip).or_default();
            if l.len() >= EACH || strangers >= KNOCKING {
                continue;
            }
            l.push(trusted.clone());
        }
        // a number is never used again, so that nobody is taken for somebody who has left
        id += 1;
        let (to, from) = (to.clone(), from.clone());
        std::thread::spawn(move || {
            serve(id, ip, s, to, trusted.clone());
            let mut f = from.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(l) = f.get_mut(&ip) {
                l.retain(|t| !Arc::ptr_eq(t, &trusted));
                if l.is_empty() {
                    f.remove(&ip);
                }
            }
        });
    }
}
const ORDERS: &str = "list · say TEXT · kick NAME · unlock ACCOUNT · time 0-24 · weather clear|windy|overcast|rain|storm · stop";
/// What is typed where the server runs. Gives false when it should stop.
fn order(h: &mut Hub, t: &str) -> bool {
    let (k, v) = t.trim().split_once(' ').unwrap_or((t.trim(), ""));
    let v = v.trim();
    match k {
        "" => {}
        "list" => {
            println!("{} of {} players", h.count(), h.conf.players);
            h.list().iter().for_each(|l| println!("{l}"));
        }
        "say" if !v.is_empty() => h.announce(v),
        "kick" => match h.find(v) {
            Some(id) => {
                h.tell(id, &Hear::Refused { why: "You were shown the door.".into() });
                h.kick(id);
            }
            None => println!("There is nobody called {v:?}."),
        },
        "unlock" => println!("{}", if h.unlock(v) { "The password is gone. Whoever chooses New account with that name next has the heroes in it." } else { "There is no such account." }),
        "time" => match v.parse::<f64>().ok().filter(|v| (0.0..=24.0).contains(v)) {
            // the day is counted from seven in the morning
            Some(v) => {
                h.realm.clock = ((v - 7.0) / 24.0).rem_euclid(1.0);
                h.tell_world();
            }
            None => println!("An hour from 0 to 24."),
        },
        "weather" => match realm::NAMES.iter().position(|n| *n == v) {
            Some(i) => {
                h.realm.weather(i as u8);
                h.tell_world();
            }
            None => println!("One of {}.", realm::NAMES.join(", ")),
        },
        "stop" | "quit" | "exit" => return false,
        _ => println!("{ORDERS}"),
    }
    true
}
fn keep(h: &Hub) {
    if let Err(e) = h.store.write_world(&h.realm.text()) {
        log(&format!("The world could not be saved: {e}"));
    }
}
fn run(conf: Config, l: TcpListener, console: bool) {
    let (to, events) = channel();
    if console {
        let to = to.clone();
        std::thread::spawn(move || {
            // without a keyboard, as a service for instance, there is simply nothing to read
            for l in std::io::stdin().lock().lines() {
                let Ok(l) = l else { return };
                if to.send(Event::Order(l)).is_err() {
                    return;
                }
            }
        });
    }
    std::thread::spawn(move || listen(l, to));
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
    let mut h = Hub::new(conf, seed);
    keep(&h);
    let mut sockets: HashMap<u32, TcpStream> = HashMap::new();
    let step = Duration::from_millis(50);
    let mut next = Instant::now() + step;
    let mut last = Instant::now();
    let mut saved = Instant::now();
    // when the server is about to stop
    let mut end: Option<Instant> = None;
    loop {
        match events.recv_timeout(next.saturating_duration_since(Instant::now())) {
            Ok(Event::Open(id, s, ip, out, trusted)) => {
                sockets.insert(id, s);
                h.open(id, ip, out, trusted);
            }
            Ok(Event::Say(id, m)) => {
                if let Some(l) = h.hear(id, m) {
                    log(&l);
                }
            }
            Ok(Event::Gone(id)) => {
                sockets.remove(&id);
                if let Some(l) = h.close(id) {
                    log(&l);
                }
            }
            Ok(Event::Order(t)) => {
                if !order(&mut h, &t) && end.is_none() {
                    // everybody has a moment to send their heroes home
                    h.announce("The server is closing.");
                    h.tell_everybody(&Hear::Closing {});
                    end = Some(Instant::now() + Duration::from_millis(1500));
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        let now = Instant::now();
        if now < next {
            continue;
        }
        h.tick((now - last).as_secs_f64());
        last = now;
        next = (next + step).max(now);
        for id in h.lost() {
            // its reading thread notices and says that it is gone. What was said last gets time to arrive
            if let Some(s) = sockets.remove(&id) {
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(400));
                    let _ = s.shutdown(Shutdown::Both);
                });
            }
        }
        if saved.elapsed().as_secs() >= 20 {
            saved = now;
            keep(&h);
        }
        if end.is_some_and(|e| now > e) {
            h.write_all();
            keep(&h);
            h.tell_everybody(&Hear::Refused { why: "The server has closed.".into() });
            std::thread::sleep(Duration::from_millis(300));
            break;
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| matches!(a.as_str(), "-h" | "--help")) {
        return print!("{}", config::HELP);
    }
    if args.iter().any(|a| matches!(a.as_str(), "-V" | "--version")) {
        return println!("eldoria-server {} (protocol {PROTOCOL})", env!("CARGO_PKG_VERSION"));
    }
    let fail = |t: String| -> ! {
        eprintln!("{t}");
        std::process::exit(1)
    };
    let c = Config::read(&args).unwrap_or_else(|e| fail(e));
    let l = TcpListener::bind((c.address.trim_matches(['[', ']']), c.port)).unwrap_or_else(|e| fail(format!("Port {} on {} could not be opened: {e}", c.port, c.address)));
    log(&format!("{} is open on port {} for {} players{}{}", c.name, c.port, c.players, if c.password.is_empty() { "" } else { ", with a password" }, if c.pvp { ", who can hurt each other" } else { "" }));
    log(ORDERS);
    run(c, l, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use wire::link::{Link, Pass};
    fn open(c: Config) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = l.local_addr().unwrap().to_string();
        std::thread::spawn(move || run(c, l, false));
        at
    }
    fn card(name: &str) -> Card {
        Card { name: name.into(), class: "mage".into(), level: 5, weapon: 1, armour: 1, might: 1.0, look: "body 1".into() }
    }
    fn until(l: &mut Link, f: impl Fn(&Hear) -> bool) -> Hear {
        l.wait(Duration::from_secs(5), f).unwrap_or_else(|| panic!("nothing was heard: {:?}", l.over))
    }
    fn pass(who: &str, fresh: bool) -> Pass {
        Pass { account: who.into(), password: "hemligt".into(), door: "p".into(), fresh }
    }
    #[test]
    fn two_players_meet_over_a_real_connection() {
        let dir = store::scratch("meet");
        let at = open(Config { password: "p".into(), dir: dir.clone(), ..Default::default() });
        assert_eq!(Link::open(&at, &Pass { door: "q".into(), ..pass("Anna", true) }).err().unwrap(), "That is not the server's password.");
        assert!(Link::open(&at, &pass("Anna", false)).err().unwrap().contains("no such account"));
        let (mut a, w) = Link::open(&at, &pass("Anna", true)).unwrap();
        assert_eq!((w.account.as_str(), w.pvp, w.heroes.len()), ("anna", false, 0));
        let text = "eldoria 11\nname Mira\n".to_string() + &"# x 1\n".repeat(30_000);
        a.say(Say::Make { text: text.clone() });
        until(&mut a, |m| matches!(m, Hear::Hero { slot: 0, .. }));
        a.say(Say::Enter { slot: 0, card: card("Mira") });
        until(&mut a, |m| matches!(m, Hear::Entered { .. }));
        let (mut b, _) = Link::open(&at, &pass("Bo", true)).unwrap();
        b.say(Say::Make { text: "eldoria 11\nname Kai\n".into() });
        b.say(Say::Enter { slot: 0, card: card("Kai") });
        let Hear::Entered { you, .. } = until(&mut b, |m| matches!(m, Hear::Entered { .. })) else { panic!() };
        until(&mut a, |m| matches!(m, Hear::Join { id, .. } if *id == you));
        b.say(Say::Chat { text: "hej".into() });
        until(&mut a, |m| *m == Hear::Chat { id: you, text: "hej".into() });
        until(&mut b, |m| *m == Hear::Chat { id: you, text: "hej".into() });
        drop(b);
        until(&mut a, |m| *m == Hear::Leave { id: you });
        // the hero is there when one comes back, from another computer or the same
        a.say(Say::Quit { text: "eldoria 11\nname Mira\n# gold 7\n".into() });
        until(&mut a, |m| *m == Hear::Saved { ok: true });
        drop(a);
        let (_a, w) = Link::open(&at, &pass("ANNA", false)).unwrap();
        assert_eq!(w.heroes, [(0, "eldoria 11\nname Mira\n# gold 7\n".to_string())]);
        assert!(Link::open(&at, &Pass { password: "fel".into(), ..pass("anna", false) }).is_err());
    }
    #[test]
    fn strangers_who_talk_nonsense_do_no_harm() {
        let at = open(Config { password: "p".into(), dir: store::scratch("odd"), ..Default::default() });
        for b in [&b"GET / HTTP/1.1\r\n\r\n"[..], &[0; 4], &[255; 64], &[5, 0, 0, 0, 1, 2, 3, 4, 5]] {
            let mut s = TcpStream::connect(&at).unwrap();
            let _ = s.write_all(b);
        }
        let (mut a, _) = Link::open(&at, &pass("anna", true)).unwrap();
        a.say(Say::Ping { t: 3 });
        until(&mut a, |m| *m == Hear::Pong { t: 3 });
    }
}
