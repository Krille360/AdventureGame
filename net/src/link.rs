//! The player's end of the line. Two threads do the talking, so that the game never waits for the network.

use crate::*;
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::mpsc::*;
use std::time::{Duration, Instant};

pub struct Link {
    say: Sender<Vec<u8>>,
    hear: Receiver<Result<Hear, String>>,
    socket: TcpStream,
    /// What ended the connection, once something has.
    pub over: Option<String>,
}
/// Who one says one is, and what one knows.
#[derive(Clone, Debug, Default)]
pub struct Pass {
    pub account: String,
    pub password: String,
    /// The server's own password, if it has one.
    pub door: String,
    /// There is no such account yet: make it.
    pub fresh: bool,
}
/// What a server says about itself when it lets somebody in.
#[derive(Clone, Debug)]
pub struct Welcome {
    pub account: String,
    pub server: String,
    pub motd: String,
    pub pvp: bool,
    /// The heroes that are kept there.
    pub heroes: Vec<(u8, String)>,
}
/// An account under the one name everybody writes the same way.
pub fn plain(account: &str) -> String {
    clean(account, NAME).to_lowercase()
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
impl Link {
    /// Goes to a server and asks to be let in. This can take several seconds: call it from a thread of its own.
    pub fn open(to: &str, pass: &Pass) -> Result<(Link, Welcome), String> {
        let to = address(to);
        let l: Vec<_> = to.to_socket_addrs().map_err(|_| format!("There is no server called {to}."))?.collect();
        let s = l.iter().find_map(|a| TcpStream::connect_timeout(a, Duration::from_secs(6)).ok());
        let mut s = s.ok_or_else(|| format!("Nobody answers at {to}."))?;
        let fail = |e: io::Error| match e.kind() {
            io::ErrorKind::InvalidData => "That is not an Eldoria server, or it has another version.".to_string(),
            _ => "The server closed the door.".to_string(),
        };
        let _ = s.set_nodelay(true);
        let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
        let _ = s.set_write_timeout(Some(Duration::from_secs(10)));
        let who = plain(&pass.account);
        write(&mut s, &Say::Hello { protocol: PROTOCOL, account: who.clone() }).map_err(fail)?;
        let (nonce, salt, rounds, known, locked, theirs) = match read::<Hear>(&mut s, LONGEST).map_err(fail)? {
            Hear::Door { nonce, salt, rounds, known, locked, build, .. } => (nonce, salt, rounds.min(2_000_000), known, locked, build),
            Hear::Refused { why } => return Err(why),
            _ => return Err("The server speaks in riddles.".into()),
        };
        // the server has its own words for this, and may know where the right version is
        let same = theirs == build();
        if same && locked && pass.door.is_empty() {
            return Err("This server asks for a password of its own.".into());
        }
        if same && known && pass.fresh {
            return Err("That name is taken. If it is yours, log in instead.".into());
        }
        if same && !known && !pass.fresh {
            return Err("There is no such account here. Choose New account to make it.".into());
        }
        let rounds = if same { rounds } else { 1 };
        let proof = secret::proof(&pass.password, &salt, rounds, &nonce, &who).to_vec();
        let key = if pass.fresh { secret::lock(&pass.password, &salt, rounds).to_vec() } else { Vec::new() };
        let door = if locked { door(&pass.door, &nonce).to_vec() } else { Vec::new() };
        write(&mut s, &Say::Login { proof, door, key, build: build().into() }).map_err(fail)?;
        let mut w = match read::<Hear>(&mut s, LONGEST).map_err(fail)? {
            Hear::Welcome { account, server, motd, pvp } => Welcome { account, server, motd, pvp, heroes: Vec::new() },
            Hear::Refused { why } => return Err(why),
            _ => return Err("The server speaks in riddles.".into()),
        };
        loop {
            match read::<Hear>(&mut s, LONGEST).map_err(fail)? {
                Hear::Hero { slot, text } => w.heroes.push((slot, text)),
                Hear::Ready {} => break,
                _ => {}
            }
        }
        let _ = s.set_read_timeout(Some(Duration::from_secs(20)));
        let (say, out) = channel::<Vec<u8>>();
        let (back, hear) = channel();
        let (mut a, mut b) = match (s.try_clone(), s.try_clone()) {
            (Ok(a), Ok(b)) => (a, b),
            _ => return Err("The connection could not be used.".into()),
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
        Ok((Link { say, hear, socket: s, over: None }, w))
    }
    pub fn say(&self, m: Say) {
        let _ = self.say.send(frame(&m));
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
        let _ = self.socket.shutdown(Shutdown::Both);
    }
}
