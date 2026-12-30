//! The player's end of the line. Two threads do the talking, so that the game never waits for the network.

use crate::*;
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::mpsc::*;
use std::time::{Duration, Instant};

enum Mouth {
    Wire(Sender<Vec<u8>>),
    /// Straight into the ear of somebody in the same program.
    Here(Box<dyn Fn(Say) + Send>),
}
pub struct Link {
    say: Mouth,
    hear: Receiver<Result<Hear, String>>,
    socket: Option<TcpStream>,
    /// What ended the connection, once something has.
    pub over: Option<String>,
}
/// How far one has come on the way to a server.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// GLic is shown who one is.
    Who,
    Knock,
    /// GLic is asked for a ticket.
    Ticket,
    /// The server asks GLic about the ticket.
    Door,
    /// One is let in, and is told of the heroes one has there.
    Heroes,
}
/// What one needs to be let in: an account at GLic, and what the server itself asks for.
#[derive(Clone, Debug, Default)]
pub struct Pass {
    /// Where GLic is.
    pub home: String,
    /// What GLic gave when one logged in.
    pub access: String,
    /// The server's own password, if it has one.
    pub door: String,
}
/// What a server says about itself when it lets somebody in.
#[derive(Default, Clone, Debug)]
pub struct Welcome {
    /// One's name at GLic, as the server has heard it from there.
    pub tag: String,
    pub server: String,
    pub motd: String,
    pub pvp: bool,
    pub wild: bool,
    /// Whether the server could show that it was GLic who let one in.
    pub vouched: bool,
    /// The heroes that are kept there, and the presets.
    pub heroes: Vec<(u8, String)>,
    pub presets: Vec<Preset>,
}
/// Why one was not let in.
#[derive(Clone, Debug, PartialEq)]
pub enum No {
    /// One has to log in again.
    Stranger,
    Because(String),
}
impl From<String> for No {
    fn from(t: String) -> No {
        No::Because(t)
    }
}
/// The server's password as it is shown at the door.
pub fn door(password: &str, nonce: &[u8]) -> secret::Key {
    secret::mac(&secret::stretch(password, nonce, 4000), b"door")
}
/// Says that two programs are not the same version.
pub fn another(game: &str, server: &str, more: &str) -> String {
    let game = if game.is_empty() { "an old one" } else { game };
    format!("Your game is another version than this server. Yours is {game}, the server has {server}.{more}")
}
/// A ticket is only for the server it was made for, so nobody should be able to ask for one in another's name. When GLic
/// says where a server lives, that is where one has to have come, unless it stands in one's own house.
fn genuine(home: &str, id: &str, product: &str, to: &str, l: &[std::net::SocketAddr]) -> Result<(), No> {
    if id.is_empty() {
        return Err("This server is not known to GLic yet. Whoever runs it has to give it an identity.".to_string().into());
    }
    if l.iter().any(|a| web::near(a.ip())) {
        return Ok(());
    }
    let Some(s) = glic::servers(home, product).ok().and_then(|l| l.into_iter().find(|s| s.id == id)) else { return Ok(()) };
    let there = address(&s.host);
    let same = there.eq_ignore_ascii_case(to) || there.to_socket_addrs().is_ok_and(|mut t| t.any(|t| l.contains(&t)));
    if same { Ok(()) } else { Err(format!("This server says that it is {}, but that one lives at {there}.", s.name).into()) }
}
impl Link {
    /// A line that never leaves the program.
    pub fn beside(say: impl Fn(Say) + Send + 'static, hear: Receiver<Result<Hear, String>>) -> Link {
        Link { say: Mouth::Here(Box::new(say)), hear, socket: None, over: None }
    }
    /// Goes to a server and asks to be let in. This can take several seconds: call it from a thread of its own.
    /// `tell` hears how far one has come.
    pub fn open(to: &str, pass: &Pass, tell: &dyn Fn(Way)) -> Result<(Link, Welcome), No> {
        tell(Way::Knock);
        let to = address(to);
        let l: Vec<_> = to.to_socket_addrs().map_err(|_| format!("There is no server called {to}."))?.collect();
        let s = l.iter().find_map(|a| TcpStream::connect_timeout(a, Duration::from_secs(6)).ok());
        let mut s = s.ok_or_else(|| format!("Nobody answers at {to}."))?;
        let fail = |e: io::Error| No::Because(match e.kind() {
            io::ErrorKind::InvalidData => "That is not an Eldoria server, or it has another version.".to_string(),
            _ => "The server closed the door.".to_string(),
        });
        let riddles = || No::Because("The server speaks in riddles.".into());
        let _ = s.set_nodelay(true);
        let _ = s.set_read_timeout(Some(Duration::from_secs(20)));
        let _ = s.set_write_timeout(Some(Duration::from_secs(10)));
        // who one is comes later: from GLic, and not from oneself
        write(&mut s, &Say::Hello { protocol: PROTOCOL, account: String::new() }).map_err(fail)?;
        let (salt, locked, id, product, theirs) = match read::<Hear>(&mut s, LONGEST).map_err(fail)? {
            Hear::Door { nonce, locked, id, product, build, .. } => (nonce, locked, id, product, build),
            Hear::Refused { why } => return Err(why.into()),
            _ => return Err(riddles()),
        };
        let (mut ticket, nonce) = (String::new(), glic::nonce());
        // the server has its own words for another version, and may know where the right one is
        if theirs == build() {
            if locked && pass.door.is_empty() {
                return Err("This server asks for a password of its own.".to_string().into());
            }
            tell(Way::Ticket);
            genuine(&pass.home, &id, &product, &to, &l)?;
            ticket = glic::ticket(&pass.home, &pass.access, &id, &nonce).map_err(|e| if e.http == 401 { No::Stranger } else { No::Because(e.text) })?;
        }
        let door = if locked { door(&pass.door, &salt).to_vec() } else { Vec::new() };
        tell(Way::Door);
        write(&mut s, &Say::Login { ticket, nonce: nonce.clone(), door, build: build().into() }).map_err(fail)?;
        let mut w = match read::<Hear>(&mut s, LONGEST).map_err(fail)? {
            Hear::Welcome { tag, server, motd, pvp, wild, receipt } => {
                let vouched = glic::key(&pass.home).is_ok_and(|k| glic::receipt(&receipt, &k, &id, &nonce, &product).is_ok());
                Welcome { tag, server, motd, pvp, wild, vouched, heroes: Vec::new(), presets: Vec::new() }
            }
            Hear::Refused { why } => return Err(why.into()),
            _ => return Err(riddles()),
        };
        tell(Way::Heroes);
        loop {
            match read::<Hear>(&mut s, LONGEST).map_err(fail)? {
                Hear::Hero { slot, text } => w.heroes.push((slot, text)),
                Hear::Preset { preset } => w.presets.push(preset),
                Hear::Ready {} => break,
                _ => {}
            }
        }
        let _ = s.set_read_timeout(Some(Duration::from_secs(20)));
        let (say, out) = channel::<Vec<u8>>();
        let (back, hear) = channel();
        let (mut a, mut b) = match (s.try_clone(), s.try_clone()) {
            (Ok(a), Ok(b)) => (a, b),
            _ => return Err("The connection could not be used.".to_string().into()),
        };
        std::thread::spawn(move || {
            let mut a = io::BufReader::new(&mut a);
            loop {
                let m = match read::<Hear>(&mut a, LONGEST) {
                    Ok(Hear::Refused { why }) => Err(why),
                    m => m.map_err(|_| "The connection to the server was lost.".to_string()),
                };
                let end = m.is_err();
                if back.send(m).is_err() || end {
                    return;
                }
            }
        });
        std::thread::spawn(move || {
            loop {
                // while the game is busy painting the world, this keeps the line open
                let f = match out.recv_timeout(Duration::from_secs(3)) {
                    Ok(f) => f,
                    Err(RecvTimeoutError::Timeout) => frame(&Say::Ping { t: 0 }),
                    Err(RecvTimeoutError::Disconnected) => break,
                };
                if b.write_all(&f).is_err() {
                    break;
                }
            }
            let _ = b.shutdown(Shutdown::Both);
        });
        Ok((Link { say: Mouth::Wire(say), hear, socket: Some(s), over: None }, w))
    }
    pub fn say(&self, m: Say) {
        match &self.say {
            Mouth::Wire(w) => drop(w.send(frame(&m))),
            Mouth::Here(f) => f(m),
        }
    }
    /// The next thing that was said, if there is one.
    pub fn hear(&mut self) -> Option<Hear> {
        let m = self.hear.try_recv();
        self.took(m.map_err(|e| e == TryRecvError::Disconnected))
    }
    fn took(&mut self, m: Result<Result<Hear, String>, bool>) -> Option<Hear> {
        match m {
            Ok(Ok(m)) => Some(m),
            Ok(Err(e)) => {
                self.over.get_or_insert(e);
                None
            }
            Err(false) => None,
            Err(true) => {
                self.over.get_or_insert("The connection to the server was lost.".into());
                None
            }
        }
    }
    /// Waits for an answer for a while. Everything else that is said meanwhile is lost.
    pub fn wait(&mut self, most: Duration, f: impl Fn(&Hear) -> bool) -> Option<Hear> {
        let end = Instant::now() + most;
        while self.over.is_none() {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            let m = self.hear.recv_timeout(left);
            if let Some(m) = self.took(m.map_err(|e| e == RecvTimeoutError::Disconnected)).filter(&f) {
                return Some(m);
            }
        }
        None
    }
}
impl Drop for Link {
    fn drop(&mut self) {
        if let Some(s) = &self.socket {
            let _ = s.shutdown(Shutdown::Both);
        }
    }
}
