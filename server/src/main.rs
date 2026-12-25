//! A server for Eldoria. Start it, let others in through the port, and they can meet.

mod config;
mod hub;

use config::Config;
use hub::Hub;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{IpAddr, Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::*;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use wire::*;

/// Messages that may wait for one player before the server gives up on them: about ten seconds' worth.
const QUEUE: usize = 2048;
/// Connections that have not said who they are yet, and connections from one address.
const KNOCKING: usize = 64;
const EACH: usize = 16;
/// The game sends about eighty messages a second when most is going on.
const PACE: f64 = 400.0;

enum Event {
    Hello { protocol: u32, password: String, card: Card, socket: TcpStream, answer: SyncSender<Option<u16>> },
    Say(u16, Say),
    Gone(u16),
    Order(String),
}
fn log(t: &str) {
    let s = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    println!("{:02}:{:02}:{:02}  {t}", s / 3600 % 24, s / 60 % 60, s % 60);
}
/// Listens to one player until they are gone.
fn serve(s: TcpStream, to: Sender<Event>, knocking: Arc<AtomicUsize>) {
    struct Knock(Arc<AtomicUsize>);
    impl Drop for Knock {
        fn drop(&mut self) {
            self.0.fetch_sub(1, Ordering::Relaxed);
        }
    }
    let knock = Knock(knocking);
    let _ = s.set_nodelay(true);
    let _ = s.set_read_timeout(Some(Duration::from_secs(8)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(8)));
    let Ok(socket) = s.try_clone() else { return };
    let mut r = BufReader::new(&s);
    let Ok(Say::Hello { protocol, password, card }) = read::<Say>(&mut r, 8 * 1024) else {
        let _ = s.shutdown(Shutdown::Both);
        return;
    };
    let (answer, wait) = sync_channel(1);
    if to.send(Event::Hello { protocol, password, card, socket, answer }).is_err() {
        return;
    }
    let Ok(Some(id)) = wait.recv() else { return };
    drop(knock);
    let _ = s.set_read_timeout(Some(Duration::from_secs(30)));
    let (mut room, mut last) = (PACE, Instant::now());
    while let Ok(m) = read::<Say>(&mut r, LONGEST) {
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
    let knocking = Arc::new(AtomicUsize::new(0));
    let from: Arc<std::sync::Mutex<HashMap<IpAddr, usize>>> = Default::default();
    for s in l.incoming() {
        let Ok(s) = s else {
            // too many open files, most likely: wait for some to close
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        let Ok(ip) = s.peer_addr().map(|a| a.ip()) else { continue };
        {
            let mut f = from.lock().unwrap();
            let n = f.entry(ip).or_insert(0);
            if *n >= EACH || knocking.load(Ordering::Relaxed) >= KNOCKING {
                continue;
            }
            *n += 1;
        }
        knocking.fetch_add(1, Ordering::Relaxed);
        let (to, knocking, from) = (to.clone(), knocking.clone(), from.clone());
        std::thread::spawn(move || {
            serve(s, to, knocking);
            let mut f = from.lock().unwrap();
            if let Some(n) = f.get_mut(&ip) {
                *n -= 1;
                if *n == 0 {
                    f.remove(&ip);
                }
            }
        });
    }
}
const ORDERS: &str = "list · say TEXT · kick NAME · time 0-24 · weather clear|windy|overcast|rain|storm · stop";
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
            Some(id) => h.kick(id),
            None => println!("There is nobody called {v:?}."),
        },
        "time" => match v.parse::<f64>().ok().filter(|v| (0.0..=24.0).contains(v)) {
            // the day is counted from seven in the morning
            Some(v) => {
                h.clock = ((v - 7.0) / 24.0).rem_euclid(1.0);
                h.tell_world();
            }
            None => println!("An hour from 0 to 24."),
        },
        "weather" => match hub::NAMES.iter().position(|n| *n == v) {
            Some(i) => h.weather(i as u8),
            None => println!("One of {}.", hub::NAMES.join(", ")),
        },
        "stop" | "quit" | "exit" => return false,
        _ => println!("{ORDERS}"),
    }
    true
}
fn keep(h: &Hub) {
    // to a new file first, so that a power cut cannot take the old one along
    let f = h.conf.dir.join("world.txt");
    let n = h.conf.dir.join("world.new");
    if let Err(e) = std::fs::write(&n, h.text()).and_then(|_| std::fs::rename(&n, &f)) {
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
    if let Ok(t) = std::fs::read_to_string(h.conf.dir.join("world.txt")) {
        h.recall(&t);
    }
    let mut sockets: HashMap<u16, TcpStream> = HashMap::new();
    let step = Duration::from_millis(50);
    let mut next = Instant::now() + step;
    let mut last = Instant::now();
    let mut saved = Instant::now();
    loop {
        match events.recv_timeout(next.saturating_duration_since(Instant::now())) {
            Ok(Event::Hello { protocol, password, card, mut socket, answer }) => {
                let (out, queue) = sync_channel::<Arc<Vec<u8>>>(QUEUE);
                match h.arrive(protocol, &password, card, out) {
                    Ok(id) => {
                        log(&format!("{} has arrived ({} of {})", h.name(id), h.count(), h.conf.players));
                        if let Ok(s) = socket.try_clone() {
                            sockets.insert(id, s);
                        }
                        std::thread::spawn(move || {
                            while let Ok(f) = queue.recv() {
                                if socket.write_all(&f).is_err() {
                                    break;
                                }
                            }
                            let _ = socket.shutdown(Shutdown::Both);
                        });
                        let _ = answer.send(Some(id));
                    }
                    Err(why) => {
                        std::thread::spawn(move || {
                            let _ = write(&mut socket, &Hear::Refused { why });
                            let _ = socket.shutdown(Shutdown::Write);
                            let _ = answer.send(None);
                        });
                    }
                }
            }
            Ok(Event::Say(id, m)) => {
                if let Some(l) = h.hear(id, m) {
                    log(&l);
                }
            }
            Ok(Event::Gone(id)) => {
                // a number is only used again once its thread has said goodbye
                if sockets.remove(&id).is_some() {
                    log(&format!("{} has left", h.name(id)));
                    h.leave(id);
                }
            }
            Ok(Event::Order(t)) => {
                if !order(&mut h, &t) {
                    h.announce("The server is closing.");
                    keep(&h);
                    // time for the last words to arrive
                    std::thread::sleep(Duration::from_millis(300));
                    return;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let now = Instant::now();
        if now >= next {
            h.tick((now - last).as_secs_f64());
            last = now;
            next = (next + step).max(now);
            for id in h.lost() {
                // its reading thread notices and says that it is gone
                if let Some(s) = sockets.get(&id) {
                    let _ = s.shutdown(Shutdown::Both);
                }
            }
            if saved.elapsed().as_secs() > 60 {
                saved = now;
                keep(&h);
            }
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
    use wire::link::Link;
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
        let t = Instant::now();
        while t.elapsed().as_secs() < 5 {
            match l.hear() {
                Some(m) if f(&m) => return m,
                Some(_) => {}
                None => std::thread::sleep(Duration::from_millis(5)),
            }
        }
        panic!("nothing was heard: {:?}", l.over)
    }
    fn dir(n: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("eldoria-server-{n}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    #[test]
    fn two_players_meet_over_a_real_connection() {
        let at = open(Config { password: "p".into(), dir: dir("meet"), ..Default::default() });
        assert_eq!(Link::open(&at, "q", card("A")).err().unwrap(), "That is not the password.");
        let (mut a, w) = Link::open(&at, "p", card("A")).unwrap();
        assert_eq!((w.name.as_str(), w.pvp), ("A", false));
        let (mut b, v) = Link::open(&at, "p", card("B")).unwrap();
        until(&mut a, |m| matches!(m, Hear::Join { id, .. } if *id == v.you));
        b.say(Say::Chat { text: "hej".into() });
        until(&mut a, |m| *m == Hear::Chat { id: v.you, text: "hej".into() });
        until(&mut b, |m| *m == Hear::Chat { id: v.you, text: "hej".into() });
        drop(b);
        until(&mut a, |m| *m == Hear::Leave { id: v.you });
    }
    #[test]
    fn strangers_who_talk_nonsense_do_no_harm() {
        let at = open(Config { dir: dir("odd"), ..Default::default() });
        for b in [&b"GET / HTTP/1.1\r\n\r\n"[..], &[0; 4], &[255; 64], &[5, 0, 0, 0, 1, 2, 3, 4, 5]] {
            let mut s = TcpStream::connect(&at).unwrap();
            let _ = s.write_all(b);
        }
        let (mut a, _) = Link::open(&at, "", card("A")).unwrap();
        a.say(Say::Ping { t: 3 });
        until(&mut a, |m| *m == Hear::Pong { t: 3 });
    }
}
