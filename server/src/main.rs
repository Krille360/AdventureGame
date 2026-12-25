//! A server for Eldoria. Start it, let others in through the port, and they can meet.

mod config;
mod desk;
mod hub;
mod manager;
mod realm;
mod store;
mod watch;

use config::Config;
use desk::{log, Desk, Then, ORDERS};
use hub::Hub;
use manager::Ask;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, IsTerminal, Write};
use std::net::{IpAddr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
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
    /// The manager wants something, and waits for an answer.
    Ask(Ask, manager::Answer),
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
/// Where this program listens. Once it has shut for good, somebody else has to be able to listen there.
static DOORS: Mutex<Vec<SocketAddr>> = Mutex::new(Vec::new());
static SHUT: AtomicBool = AtomicBool::new(false);
pub fn door(l: &TcpListener) {
    DOORS.lock().unwrap_or_else(|e| e.into_inner()).extend(l.local_addr());
}
/// Whether the program has stopped listening. Asked whenever somebody has knocked.
pub fn shut() -> bool {
    SHUT.load(Ordering::Relaxed)
}
/// Lets go of the ports. Whoever listens only notices when somebody knocks.
#[cfg_attr(unix, allow(dead_code))]
fn let_go() {
    SHUT.store(true, Ordering::Relaxed);
    for mut a in std::mem::take(&mut *DOORS.lock().unwrap_or_else(|e| e.into_inner())) {
        if a.ip().is_unspecified() {
            a.set_ip(if a.is_ipv4() { std::net::Ipv4Addr::LOCALHOST.into() } else { std::net::Ipv6Addr::LOCALHOST.into() });
        }
        let _ = TcpStream::connect_timeout(&a, Duration::from_secs(1));
    }
}
/// Opens the door, and keeps count of who stands in it.
fn listen(l: TcpListener, to: Sender<Event>) {
    door(&l);
    let from: Arc<Mutex<HashMap<IpAddr, Vec<Arc<AtomicBool>>>>> = Default::default();
    let mut id = 0;
    for s in l.incoming() {
        if shut() {
            return;
        }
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
fn keep(h: &Hub) {
    if let Err(e) = h.store.write_world(&h.realm.text()) {
        log(&format!("The world could not be saved: {e}"));
    }
}
/// A server that somebody has put beside this one, to take its place at the next restart.
fn heir(me: &Path) -> PathBuf {
    let end = me.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy()));
    me.with_file_name(format!("{}-new{end}", me.file_stem().unwrap_or_default().to_string_lossy()))
}
fn run(conf: Config, l: TcpListener, console: bool) -> Then {
    let (to, events) = channel();
    let began = Instant::now();
    let me = std::env::current_exe().unwrap_or_default();
    if console {
        let keys = to.clone();
        std::thread::spawn(move || {
            // without a keyboard, as a service for instance, there is simply nothing to read
            for l in std::io::stdin().lock().lines() {
                let Ok(l) = l else { break };
                // once this server has stopped, whoever has taken over has the word
                if let Err(SendError(Event::Order(l))) = keys.send(Event::Order(l)) {
                    pass_on(&l);
                }
            }
            HEARS.lock().unwrap_or_else(|e| e.into_inner()).take();
        });
        if !conf.manager.is_empty() {
            match manager::key(&conf.dir).and_then(|(k, new)| Ok((manager::open(&conf.manager, k.clone(), to.clone())?, k, new))) {
                Ok((at, k, new)) => {
                    let at = if at.ip().is_unspecified() { format!("127.0.0.1:{}", at.port()) } else { at.to_string() };
                    let url = format!("http://{at}/#{k}");
                    // the key is not for the log of a service, where others may read it
                    if !std::io::stdout().is_terminal() {
                        log(&format!("The manager answers at http://{at}/ and its key is in {}", conf.dir.join("manager.txt").display()));
                    } else if new {
                        manager::show(&url);
                    } else {
                        println!("The manager: {url}");
                    }
                }
                Err(e) => log(&format!("There is no manager at {}: {e}", conf.manager)),
            }
        }
    }
    std::thread::spawn(move || listen(l, to));
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
    let mut h = Hub::new(conf, seed);
    let mut desk = Desk::default();
    keep(&h);
    let mut sockets: HashMap<u32, TcpStream> = HashMap::new();
    let step = Duration::from_millis(50);
    let mut next = Instant::now() + step;
    let mut last = Instant::now();
    let mut saved = Instant::now();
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
                let a = desk.order(&mut h, &t);
                if !a.is_empty() {
                    println!("{a}");
                }
            }
            Ok(Event::Ask(a, back)) => {
                let t = match a {
                    Ask::State(after) => manager::state(&h, &desk, after, began, heir(&me).is_file()),
                    Ask::Order(t) => desk.order(&mut h, &t),
                };
                let _ = back.try_send(t);
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Then::Stop,
        }
        let now = Instant::now();
        if now < next {
            continue;
        }
        h.tick((now - last).as_secs_f64());
        last = now;
        next = (next + step).max(now);
        let then = desk.tick(&mut h);
        for id in h.lost() {
            // its reading thread notices and says that it is gone. What was said last gets time to arrive
            if let Some(s) = sockets.remove(&id) {
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(400));
                    let _ = s.shutdown(Shutdown::Both);
                });
            }
        }
        if saved.elapsed().as_secs() >= 20 || then.is_some() {
            saved = now;
            keep(&h);
        }
        match then {
            Some(Then::Wait) => log("The doors are shut. Write open to let people in again, or stop to end"),
            Some(t) => {
                std::thread::sleep(Duration::from_millis(500));
                return t;
            }
            None => {}
        }
    }
}
/// Starts again with the same words as the first time. If a newer server lies beside this one, it takes its place.
fn again(me: &Path) -> String {
    let new = heir(me);
    if new.is_file() {
        let (stem, end) = (me.file_stem().unwrap_or_default().to_string_lossy(), me.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy())));
        // the one before the last may still be waiting, and then its file cannot be touched
        let old = (1..100).map(|n| me.with_file_name(format!("{stem}-old{}{end}", if n == 1 { String::new() } else { format!("-{n}") }))).find(|p| {
            let _ = std::fs::remove_file(p);
            !p.exists()
        }).unwrap_or_else(|| me.with_extension("old"));
        // a program that runs can be given another name, on Windows too
        if let Err(e) = std::fs::rename(me, &old).and_then(|_| std::fs::rename(&new, me).inspect_err(|_| { let _ = std::fs::rename(&old, me); })) {
            log(&format!("The new server could not take the old one's place: {e}"));
        } else {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(me, std::fs::Permissions::from_mode(0o755));
            }
            log("The new server takes over");
        }
    }
    let mut c = std::process::Command::new(me);
    c.args(std::env::args_os().skip(1)).env(AGAIN, "1");
    #[cfg(unix)]
    return format!("The server could not start again: {}", std::os::unix::process::CommandExt::exec(&mut c));
    #[cfg(not(unix))]
    hand_down(c)
}
/// What is typed is passed on to the server that has taken over, where one program cannot turn into another.
static HEARS: Mutex<Option<std::process::ChildStdin>> = Mutex::new(None);
fn pass_on(l: &str) {
    for _ in 0..100 {
        if let Some(c) = HEARS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            let _ = writeln!(c, "{l}").and_then(|_| c.flush());
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}
#[cfg_attr(unix, allow(dead_code))]
fn hand_down(mut c: std::process::Command) -> String {
    let_go();
    match c.stdin(std::process::Stdio::piped()).spawn() {
        // whoever waits for this program goes on waiting for the next one
        Ok(mut c) => {
            *HEARS.lock().unwrap_or_else(|e| e.into_inner()) = c.stdin.take();
            let _ = c.wait();
            std::process::exit(0)
        }
        Err(e) => format!("The server could not start again: {e}"),
    }
}
const AGAIN: &str = "ELDORIA_SERVER_AGAIN";
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| matches!(a.as_str(), "-h" | "--help")) {
        return print!("{}", config::HELP);
    }
    if args.iter().any(|a| matches!(a.as_str(), "-V" | "--version")) {
        return println!("eldoria-server {} (protocol {PROTOCOL})", build());
    }
    let fail = |t: String| -> ! {
        eprintln!("{t}");
        std::process::exit(1)
    };
    let me = std::env::current_exe().unwrap_or_default();
    let c = Config::read(&args).unwrap_or_else(|e| fail(e));
    let mut tries = if std::env::var_os(AGAIN).is_some() { 40 } else { 1 };
    let l = loop {
        match TcpListener::bind((c.address.trim_matches(['[', ']']), c.port)) {
            Ok(l) => break l,
            // the one before may need a moment to let go of it
            Err(_) if tries > 1 => {
                tries -= 1;
                std::thread::sleep(Duration::from_millis(250));
            }
            Err(e) => fail(format!("Port {} on {} could not be opened: {e}", c.port, c.address)),
        }
    };
    log(&format!("{} is open on port {} for {} players{}{}", c.name, c.port, c.players, if c.password.is_empty() { "" } else { ", with a password" }, if c.pvp { ", who can hurt each other" } else { "" }));
    log(&format!("This is version {}", build()));
    println!("{ORDERS}");
    if run(c, l, true) == Then::Restart {
        fail(again(&me));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wire::link::{Link, Pass};
    fn open(c: Config) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = l.local_addr().unwrap().to_string();
        std::thread::spawn(move || { run(c, l, false); });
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
        a.say(Say::Quit { text: "eldoria 11\nname Mira\n# gold 7\n# food 7\n".into() });
        until(&mut a, |m| *m == Hear::Saved { ok: true });
        drop(a);
        let (_a, w) = Link::open(&at, &pass("ANNA", false)).unwrap();
        let (0, t) = &w.heroes[0] else { panic!() };
        assert!(t.contains("# food 7") && t.contains("# gold 60"), "{t}");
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
