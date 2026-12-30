//! A server for Eldoria. Start it, let others in through the port, and they can meet.

mod base;
mod config;
mod desk;
mod ears;
mod guild;
mod hub;
mod manager;
mod realm;
mod store;
mod watch;

use config::Config;
use desk::{log, Desk, Then, ORDERS};
use eldoria::play::online::double::{self, News};
use guild::{Guest, Guild};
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
use store::Store;
use wire::glic::{self, Trouble};
use wire::*;

/// Messages that may wait for one player before the server gives up on them: about ten seconds' worth.
const QUEUE: usize = 4096;
/// Connections that have not said who they are yet, and connections from one address.
const KNOCKING: usize = 64;
const EACH: usize = 16;
/// The game sends about a hundred messages a second when most is going on.
const PACE: f64 = 500.0;
/// Seconds between the times GLic is told who is here.
const BEAT: u64 = 60;

enum Event {
    Open(u32, TcpStream, IpAddr, hub::Out, Arc<AtomicBool>),
    Say(u32, Say),
    Gone(u32),
    /// What GLic says about a ticket, and about those who are here.
    Guest(u32, Result<Guest, Trouble>),
    Beat(Vec<String>, Result<glic::Beat, String>),
    /// What GLic shows of this server in the game's list, or nothing when it is not there.
    Listed(Option<glic::Official>),
    Order(String),
    /// What somebody said to one of the people in the world.
    Heard(u32, String),
    /// Something from the players' doubles.
    Double(News),
    /// The manager wants something, and waits for an answer.
    Ask(Ask, manager::Answer),
}
/// Listens to one connection until it is over.
fn serve(id: u32, ip: IpAddr, s: TcpStream, to: Sender<Event>, trusted: Arc<AtomicBool>) {
    let _ = s.set_nodelay(true);
    // a stranger has a ticket to fetch before the next word
    let _ = s.set_read_timeout(Some(Duration::from_secs(25)));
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
    h.store.write_world(&h.realm.text());
}
/// A server that somebody has put beside this one, to take its place at the next restart.
fn heir(me: &Path) -> PathBuf {
    let end = me.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy()));
    me.with_file_name(format!("{}-new{end}", me.file_stem().unwrap_or_default().to_string_lossy()))
}
fn run(conf: Config, store: Store, guild: Option<Arc<Guild>>, l: TcpListener, console: bool) -> Result<Then, String> {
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
    let back = to.clone();
    std::thread::spawn(move || listen(l, to));
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
    let mut h = Hub::new(conf, store, seed)?;
    // everybody who lives in the world is moved in a thread of its own
    let (stage, cues) = channel();
    let news = back.clone();
    std::thread::Builder::new().name("world".into()).stack_size(8 << 20).spawn(move || double::stage(cues, move |n| drop(news.send(Event::Double(n))))).map_err(|e| format!("The world could not be set in motion: {e}"))?;
    h.stage = Some(stage);
    // and what is said to them is listened to in another, a few at a time
    let (ears, said) = sync_channel(3);
    let heard = back.clone();
    std::thread::Builder::new().name("ears".into()).spawn(move || ears::listen(said, move |id, t| drop(heard.send(Event::Heard(id, t))))).map_err(|e| format!("Nobody can listen: {e}"))?;
    if let Some(g) = &guild {
        h.known = (g.id.clone(), g.product.clone());
    }
    // whether GLic has been told who is here, when, and what came of it the last time
    let (mut told, mut asking, mut well, mut seen) = (None::<Instant>, false, true, String::new());
    // where it stands in the game's list, once that is known
    let mut listed = None::<Option<String>>;
    // where the panel says that the server is, and where GLic has seen it come from
    let (panel, mut from) = (std::env::var("SERVER_IP").unwrap_or_default(), String::new());
    let six = h.conf.address.contains(':');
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
                desk::note("net", &format!("connection {id} from {ip}"));
                h.open(id, ip, out, trusted);
            }
            Ok(Event::Say(id, m)) => {
                if let Some(l) = h.hear(id, m) {
                    log(&l);
                }
                for s in std::mem::take(&mut h.spoken) {
                    // when too many speak at once, some have to say it again
                    if let Err(TrySendError::Full(s) | TrySendError::Disconnected(s)) = ears.try_send(s) {
                        h.tell(s.0, &Hear::Heard { text: String::new() });
                    }
                }
                for (id, ticket, made) in std::mem::take(&mut h.wants) {
                    let (Some(g), to) = (guild.clone(), back.clone()) else { break };
                    std::thread::spawn(move || to.send(Event::Guest(id, g.redeem(&ticket, &made))));
                }
            }
            Ok(Event::Heard(id, text)) => h.tell(id, &Hear::Heard { text }),
            Ok(Event::Double(n)) => match n {
                News::Say(id, m) => {
                    if let Some(l) = h.hear(id, m) {
                        log(&l);
                    }
                }
                News::Fell(id) => {
                    if let Some(l) = h.stumbled(id) {
                        log(&l);
                    }
                }
                News::Note(t) => desk::note("world", &t),
            },
            Ok(Event::Gone(id)) => {
                sockets.remove(&id);
                desk::note("net", &format!("connection {id} is over"));
                if let Some(l) = h.close(id) {
                    log(&l);
                }
            }
            Ok(Event::Guest(id, r)) => {
                if let Some(l) = h.guest(id, r) {
                    log(&l);
                }
            }
            Ok(Event::Beat(asked, r)) => {
                asking = false;
                match &r {
                    // those who are here can stay when GLic is out of reach
                    Err(e) if well => log(&format!("GLic could not be told who is here: {e}")),
                    Ok(_) if !well => log("GLic hears this server again"),
                    _ => {}
                }
                well = r.is_ok();
                if let Ok(b) = r {
                    // GLic may know better than the server where it is. The first time that is told at once
                    let before = guild::standing(&panel, &from, six);
                    let new = std::mem::replace(&mut from, b.from).is_empty();
                    let again = new && h.conf.host.is_empty() && before != guild::standing(&panel, &from, six);
                    if again {
                        told = None;
                    }
                    if b.seen != seen && !again {
                        let (port, at) = h.conf.outside(&guild::standing(&panel, &from, six));
                        guild::seen(&b.seen, port, &at).iter().for_each(|l| log(l));
                        (seen, listed) = (b.seen, None);
                    }
                    if let Some(good) = b.stay {
                        h.sift(&asked, &good).iter().for_each(|l| log(l));
                    }
                }
            }
            Ok(Event::Listed(one)) => {
                let at = one.as_ref().map(|s| s.host.clone());
                if listed.as_ref() != Some(&at) {
                    log(&guild::shown_to_all(one.as_ref()));
                    listed = Some(at);
                }
                if let Some(s) = one.filter(|s| s.name != s.id) {
                    if h.conf.called != s.name && h.conf.name.is_empty() {
                        log(&format!("GLic calls this server {}", s.name));
                    }
                    h.conf.called = s.name;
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
            Err(RecvTimeoutError::Disconnected) => return Ok(Then::Stop),
        }
        let now = Instant::now();
        if now < next {
            continue;
        }
        let since = (now - last).as_secs_f64();
        if since > 0.35 {
            desk::note("slow", &format!("{:.0} ms between two moments", since * 1000.0));
        }
        h.tick(since);
        if now.elapsed().as_millis() > 100 {
            desk::note("slow", &format!("one moment took {} ms", now.elapsed().as_millis()));
        }
        last = now;
        next = (next + step).max(now);
        let then = desk.tick(&mut h);
        if let Some(g) = guild.clone().filter(|_| !asking && told.is_none_or(|t| t.elapsed().as_secs() >= BEAT)) {
            (told, asking) = (Some(now), true);
            let ((port, host), l, to) = (h.conf.outside(&guild::standing(&panel, &from, six)), h.accounts(), back.clone());
            std::thread::spawn(move || {
                let r = g.beat(&l, port, &host);
                let public = r.as_ref().is_ok_and(|b| b.seen == "public");
                let _ = to.send(Event::Beat(l, r));
                if let Some(Ok(one)) = public.then(|| g.listed()) {
                    let _ = to.send(Event::Listed(one));
                }
            });
        }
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
                if !h.store.end() {
                    log("The database did not answer, and what was done last may not be written down");
                }
                std::thread::sleep(Duration::from_millis(500));
                return Ok(t);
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
/// So many days of logs are kept.
const DAYS: u64 = 14;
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
    let (mut c, store) = Config::read(&args).unwrap_or_else(|e| fail(e));
    let logs = c.dir.join("logs");
    match wire::log::begin(&logs, Some(DAYS)) {
        Ok(()) => desk::note("server", &format!("Eldoria server {} (protocol {PROTOCOL}) on {} {}, {} at a time. All times are UTC", build(), std::env::consts::OS, std::env::consts::ARCH, std::thread::available_parallelism().map_or(1, |n| n.get()))),
        Err(e) => eprintln!("Nothing can be written in {}: {e}", logs.display()),
    }
    // whatever breaks has to be found again, and nobody may be looking at the screen
    std::panic::set_hook(Box::new(|i| {
        eprintln!("{i}");
        desk::note("broken", &format!("{i}\n{}", std::backtrace::Backtrace::force_capture()));
        // the world around one player can be made anew. Anything else that breaks takes the whole server with it, so
        // that whoever watches over it starts it again
        if std::thread::current().name() != Some("world") {
            std::process::abort();
        }
    }));
    for (k, v) in c.all() {
        desk::note("setting", &format!("{k} = {}", if k == "password" { if v.is_empty() { "none" } else { "(set)" } } else { &v }));
    }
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
    let guild = Guild::load(&c);
    c.called = guild.as_ref().map_or(String::new(), |g| g.called.clone());
    log(&format!("{} is open on port {} for {} players{}{}", c.title(), c.port, c.players, if c.password.is_empty() { "" } else { ", with a password" }, if c.pvp { ", who can kill each other everywhere" } else if c.wild { ", who can kill each other in the wild" } else { "" }));
    log(&format!("This is version {}. Everything is kept in {}", build(), base::shown(&c.database)));
    let guild = match guild {
        Ok(g) => {
            log(&format!("GLic is at {}, where this server is {} for {}", g.home, g.id, g.product));
            if c.name.is_empty() && c.called.is_empty() {
                log(&format!("{} does not say what this server is called. It gets its name when GLic has it in the list, or when somebody writes set name", guild::IDENTITY));
            }
            Some(Arc::new(g))
        }
        Err(e) => {
            log(&format!("Nobody can come in yet, since GLic does not know this server: {e}"));
            None
        }
    };
    println!("{ORDERS}");
    match run(c, store, guild, l, true) {
        Ok(Then::Restart) => fail(again(&me)),
        Ok(_) => {}
        Err(e) => fail(e),
    }
}

#[cfg(test)]
#[path = "../examples/glic.rs"]
#[allow(dead_code)]
mod small;
#[cfg(test)]
mod tests {
    use super::*;
    use wire::link::{Link, Pass};
    use wire::link::No;
    /// A server that GLic knows, or somebody who plays the part of it.
    fn open(c: Config) -> (String, small::Glic) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = l.local_addr().unwrap().to_string();
        let glic = small::open("127.0.0.1:0", &c.dir, &at);
        let store = Store::open(&c.database, &c.dir).unwrap();
        let guild = Arc::new(Guild::load(&c).unwrap());
        std::thread::spawn(move || run(c, store, Some(guild), l, false));
        (at, glic)
    }
    fn card(name: &str) -> Card {
        Card { name: name.into(), class: "mage".into(), level: 5, weapon: 1, armour: 1, might: 1.0, look: "body 1".into() }
    }
    fn until(l: &mut Link, f: impl Fn(&Hear) -> bool) -> Hear {
        l.wait(Duration::from_secs(5), f).unwrap_or_else(|| panic!("nothing was heard: {:?}", l.over))
    }
    fn pass(g: &small::Glic, who: &str) -> Pass {
        let home = format!("http://{}", g.at);
        let mail = format!("{}@example.org", who.to_lowercase());
        let s = wire::glic::login(&home, &mail, "hemligt!").or_else(|_| wire::glic::register(&home, &mail, who, "hemligt!").map(Option::unwrap)).unwrap();
        Pass { home, access: s.access, door: "p".into() }
    }
    fn why<T>(r: Result<T, No>) -> String {
        match r { Err(No::Because(t)) => t, Err(No::Stranger) => "stranger".into(), Ok(_) => "in".into() }
    }
    #[test]
    fn two_players_meet_over_a_real_connection() {
        let dir = store::scratch("meet");
        let (at, g) = open(Config { password: "p".into(), dir: dir.clone(), ..Default::default() });
        let anna = pass(&g, "Anna");
        assert_eq!(why(Link::open(&at, &Pass { door: "q".into(), ..anna.clone() }, &|_| {})), "That is not the server's password.");
        assert!(why(Link::open(&at, &Pass { door: String::new(), ..anna.clone() }, &|_| {})).contains("password of its own"));
        // whoever is not logged in at GLic gets no ticket
        assert_eq!(why(Link::open(&at, &Pass { access: "made.up".into(), ..anna.clone() }, &|_| {})), "stranger");
        let (mut a, w) = Link::open(&at, &anna, &|_| {}).map_err(|e| format!("{e:?}")).unwrap();
        assert_eq!((w.tag.as_str(), w.pvp, w.vouched, w.heroes.len()), ("Anna", false, true, 0));
        let text = "eldoria 11\nname Mira\n".to_string() + &"# x 1\n".repeat(30_000);
        a.say(Say::Make { text: text.clone() });
        until(&mut a, |m| matches!(m, Hear::Hero { slot: 0, .. }));
        a.say(Say::Enter { slot: 0, card: card("Mira") });
        until(&mut a, |m| matches!(m, Hear::Entered { .. }));
        let (mut b, _) = Link::open(&at, &pass(&g, "Bo"), &|_| {}).map_err(|e| format!("{e:?}")).unwrap();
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
        let (_a, w) = Link::open(&at, &pass(&g, "Anna"), &|_| {}).map_err(|e| format!("{e:?}")).unwrap();
        let (0, t) = &w.heroes[0] else { panic!() };
        assert!(t.contains("# food 7") && t.contains("# gold 60"), "{t}");
        // an account without a licence gets a ticket, but it opens nothing
        let cid = pass(&g, "Cid");
        let who = wire::glic::who(&wire::glic::peek(&cid.access).unwrap()).0.unwrap();
        g.state.lock().unwrap().unlicensed.insert(who);
        assert!(why(Link::open(&at, &cid, &|_| {})).contains("no licence"));
        // every line about a player says who it is
        let l: Vec<String> = desk::lines(0).into_iter().map(|l| l.1).collect();
        for t in ["[Anna] has come here for the first time", "[Anna] has a new hero: Mira", "[Anna] Mira has arrived", "[Bo] <Kai> hej", "[Bo] Kai has left", "[Anna] has come in from"] {
            assert!(l.iter().any(|l| l.contains(t)), "{t}: {l:#?}");
        }
    }
    /// One logs in once, and is still logged in the next time the game starts.
    #[test]
    fn a_login_is_kept() {
        let dir = store::scratch("purse");
        let (at, g) = open(Config { dir: dir.clone(), ..Default::default() });
        let (home, f) = (format!("http://{}", g.at), dir.join("login.txt"));
        let game = || wire::purse::Purse::open(f.clone(), home.clone());
        let p = game();
        assert_eq!(p.login("a@b.se", "hemligt!").unwrap_err().http, 401);
        assert!(p.register("a@b.se", "Åke", "kort").is_err() && p.tag().is_none());
        assert_eq!((p.register("a@b.se", "Åke", "hemligt!"), p.tag()), (Ok(true), Some("Åke".into())));
        drop(p);
        let (p, q) = (game(), game());
        assert_eq!(p.enter(&at, "", &|_| {}).map_err(|e| format!("{e:?}")).unwrap().1.tag, "Åke");
        // two games at once each make what the other one has worthless, but both find the new one
        assert!(q.access(false).is_ok() && p.access(true).is_ok() && q.access(true).is_ok());
        // GLic out of reach is no reason to forget anybody
        let dead = wire::purse::Purse::open(dir.join("other.txt"), "http://127.0.0.1:9".into());
        assert!(dead.access(false).is_err());
        // but when it says no, one has to log in again
        g.state.lock().unwrap().refresh.clear();
        assert!(p.tag().is_some() && p.access(true).is_err() && p.tag().is_none() && !f.exists());
        p.login("a@b.se", "hemligt!").unwrap();
        p.logout();
        assert!(p.tag().is_none() && game().tag().is_none() && g.state.lock().unwrap().refresh.is_empty());
    }
    /// Whoever is logged in in the launcher is logged in in the game, for as long as GLic goes by what it handed over.
    #[test]
    fn the_launcher_logs_one_in() {
        use wire::glic::Session;
        use wire::purse::Purse;
        let dir = store::scratch("launcher");
        let (at, g) = open(Config { dir: dir.clone(), ..Default::default() });
        let (home, f) = (format!("http://{}", g.at), dir.join("login.txt"));
        let handed = |who: &str| Session::handed(&pass(&g, who).access).unwrap();
        let game = || Purse::open(f.clone(), home.clone());
        // nobody has logged in here, and there is nothing to write down
        let p = game();
        p.hand(handed("Anna"), None);
        assert_eq!((p.tag().as_deref(), p.enter(&at, "", &|_| {}).map_err(|e| format!("{e:?}")).unwrap().1.tag.as_str()), (Some("Anna"), "Anna"));
        assert!(!f.exists());
        // when it is over one is told what to do
        let e = p.access(true).unwrap_err();
        assert!(e.text.contains("from the launcher") && p.tag().is_none());
        // Bo has logged in here himself once. Anna does not become him when hers is over, and he stays logged in
        game().register("bosse@example.org", "Bo", "hemligt!").unwrap();
        let p = game();
        p.hand(handed("Anna"), None);
        assert_eq!(p.tag().as_deref(), Some("Anna"));
        assert!(p.access(true).is_err() && p.tag().is_none());
        assert_eq!((game().tag().as_deref(), game().access(false).is_ok()), (Some("Bo"), true));
        // but whoever has done both goes on
        let p = game();
        p.login("anna@example.org", "hemligt!").unwrap();
        p.hand(handed("Anna"), None);
        assert!(p.access(true).is_ok() && p.tag().as_deref() == Some("Anna"));
        // logging out here does not log the launcher out
        let before = g.state.lock().unwrap().refresh.len();
        let p = Purse::open(dir.join("other.txt"), home.clone());
        p.hand(handed("Anna"), None);
        p.logout();
        assert_eq!((p.tag(), g.state.lock().unwrap().refresh.len()), (None, before + 1));
        // a launcher that gets a new one puts it in the same file, and the game finds it there. Bo has nothing to do with Anna's game
        let t = dir.join("token");
        let p = Purse::open(dir.join("other.txt"), home.clone());
        let old = handed("Anna");
        p.hand(old.clone(), Some(t.clone()));
        std::fs::write(&t, pass(&g, "Bo").access).unwrap();
        assert_eq!(p.access(false).as_ref(), Ok(&old.access));
        let new = loop {
            let n = pass(&g, "Anna").access;
            if n != old.access {
                break n;
            }
            std::thread::sleep(Duration::from_millis(200));
        };
        std::fs::write(&t, &new).unwrap();
        assert_eq!((p.access(false).as_ref(), p.access(true).as_ref()), (Ok(&old.access), Ok(&new)));
        assert_eq!(p.enter(&at, "", &|_| {}).map_err(|e| format!("{e:?}")).unwrap().1.tag, "Anna");
        std::fs::write(&t, pass(&g, "Bo").access).unwrap();
        assert!(p.access(true).is_err() && p.tag().is_none());
    }
    #[test]
    fn glic_says_who_may_stay() {
        let dir = store::scratch("beat");
        let c = Config { dir: dir.clone(), ..Default::default() };
        let g = small::open("127.0.0.1:0", &dir, "x");
        let guild = Guild::load(&c).unwrap();
        g.state.lock().unwrap().unlicensed.insert("b".into());
        // it is told where the server is, or it does not listen
        assert!(guild.beat(&[], 4747, "").unwrap_err().contains("where the server is"));
        // what the server says of itself is what counts: a private address is in nobody's list, and the server is told so
        assert_eq!(guild.beat(&[], 4747, "10.0.0.5:4747").unwrap().seen, "local");
        assert!(guild.listed().unwrap().is_none() && guild::seen("local", 1, "10.0.0.5:4747").unwrap().contains("10.0.0.5:4747"));
        assert_eq!(guild.beat(&["a".into(), "b".into()], 4747, "spel.example.se"), Ok(glic::Beat { stay: Some(vec!["a".to_string()]), seen: "public".into(), from: "127.0.0.1".into() }));
        assert_eq!(g.state.lock().unwrap().beat, ["a", "b"]);
        assert_eq!(g.state.lock().unwrap().place, (4747, "spel.example.se".to_string()));
        assert!(guild::seen("public_unreachable", 4801, "").unwrap().contains("4801") && guild::seen("unknown", 1, "").is_none());
        assert_eq!(guild.listed().unwrap().unwrap().host, "spel.example.se:4747");
        g.state.lock().unwrap().unofficial = true;
        assert!(guild.listed().unwrap().is_none() && guild::shown_to_all(None).contains("official"));
        // the game asks for itself by the name it has at GLic, which knows no other
        assert!(glic::servers(&guild.home, glic::PRODUCT).is_ok());
        assert_eq!(glic::servers(&guild.home, "eldoria").unwrap_err().http, 404);
        // a key that is not this server's own is worth nothing
        small::open("127.0.0.1:0", &dir, "x");
        let other = Guild::load(&Config { glic: format!("http://{}", g.at), ..c }).unwrap();
        assert!(other.beat(&[], 1, "10.0.0.5:1").unwrap_err().contains("recognise"));
        assert_eq!(other.redeem("t", "0123456789abcdef").unwrap_err().code, "invalid_server_signature");
    }
    /// Nobody has to write the name of a server twice: it has one at GLic.
    #[test]
    fn a_server_is_called_what_glic_calls_it() {
        let dir = store::scratch("called");
        let c = Config { dir: dir.clone(), ..Default::default() };
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = l.local_addr().unwrap().to_string();
        let g = small::open("127.0.0.1:0", &dir, &at);
        // it may stand in the identity, and that is all there is to go by on a private network
        let f = dir.join(guild::IDENTITY);
        let who = std::fs::read_to_string(&f).unwrap();
        assert_eq!(Guild::load(&c).unwrap().called, "");
        std::fs::write(&f, who.replacen('{', r#"{"name":"Krilles v\u00E4rld","#, 1)).unwrap();
        let guild = Guild::load(&c).unwrap();
        assert_eq!(guild.called, "Krilles värld");
        // once GLic sees it from the internet it is in the list, and what stands there is newer
        assert!(guild.listed().unwrap().is_none());
        guild.beat(&[], 4747, "spel.example.se").unwrap();
        assert_eq!(guild.listed().unwrap().unwrap().name, "Lightholm");
        g.state.lock().unwrap().public = true;
        let c = Config { called: guild.called.clone(), ..c };
        let store = Store::open(&c.database, &c.dir).unwrap();
        std::thread::spawn(move || run(c, store, Some(Arc::new(guild)), l, false));
        let anna = pass(&g, "Anna");
        let name = || Link::open(&at, &anna, &|_| {}).map_err(|e| format!("{e:?}")).unwrap().1.server;
        assert!((0..50).any(|_| {
            std::thread::sleep(Duration::from_millis(100));
            name() == "Lightholm"
        }));
    }
    /// Nobody has written where it is, and still GLic gets to know it.
    #[test]
    fn a_server_works_out_where_it_is() {
        let of = |panel: &str, from: &str, six| guild::standing(panel, from, six);
        assert_eq!((of("203.0.113.7", "203.0.113.9", false), of("10.0.0.5", "203.0.113.9", false)), ("203.0.113.7".into(), "203.0.113.9".into()));
        assert_eq!((of("0.0.0.0", "::ffff:203.0.113.9", false), of("", "2a00:1450::1", true)), ("203.0.113.9".into(), "2a00:1450::1".into()));
        // it does not listen there, and the last one is shared with half a town
        assert!(of("", "2a00:1450::1", false) != "2a00:1450::1" && !guild::public("100.64.0.1".parse().unwrap()));
        let dir = store::scratch("standing");
        let (_, g) = open(Config { dir, port: 4801, ..Default::default() });
        g.state.lock().unwrap().active = "203.0.113.9".into();
        assert!((0..50).any(|_| {
            std::thread::sleep(Duration::from_millis(100));
            g.state.lock().unwrap().place == (4801, "203.0.113.9:4801".to_string())
        }), "{:?}", g.state.lock().unwrap().place);
    }
    #[test]
    fn a_receipt_says_who_it_is_for() {
        use p256::ecdsa::{signature::Signer, Signature, SigningKey};
        use p256::pkcs8::EncodePublicKey;
        let k = SigningKey::from_slice(&[7; 32]).unwrap();
        let glic = wire::curve::Key::pem(&k.verifying_key().to_public_key_pem(Default::default()).unwrap()).unwrap();
        let read = |account: &str, until: u64| {
            let said = wire::secret::b64(format!(r#"{{"accountId":"{account}","serverId":"s","clientNonce":"n","requiredEntitlement":"adventuregame","expiresAtUnix":{until}}}"#).as_bytes());
            let by: Signature = k.sign(said.as_bytes());
            wire::glic::receipt(&format!("{said}.{}", wire::secret::b64(&by.to_bytes())), &glic, "s", "n", "adventuregame")
        };
        let later = wire::glic::now() + 60;
        assert!(read("6f1d3c1e-0000-4000-8000-000000000001", later).is_ok());
        assert!(read("6f1d3c1e-0000-4000-8000-000000000001", 1).unwrap_err().contains("too old"));
        assert!(read("00000000-0000-0000-0000-000000000000", later).unwrap_err().contains("who it is for"));
    }
    #[test]
    fn strangers_who_talk_nonsense_do_no_harm() {
        let (at, g) = open(Config { password: "p".into(), dir: store::scratch("odd"), ..Default::default() });
        for b in [&b"GET / HTTP/1.1\r\n\r\n"[..], &[0; 4], &[255; 64], &[5, 0, 0, 0, 1, 2, 3, 4, 5]] {
            let mut s = TcpStream::connect(&at).unwrap();
            let _ = s.write_all(b);
        }
        let (mut a, _) = Link::open(&at, &pass(&g, "anna"), &|_| {}).map_err(|e| format!("{e:?}")).unwrap();
        a.say(Say::Ping { t: 3 });
        until(&mut a, |m| *m == Hear::Pong { t: 3 });
    }
}
