//! The player's end of the line. Two threads do the talking, so that the game never waits for the network.

use crate::*;
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::mpsc::*;
use std::time::Duration;

pub struct Link {
    say: Sender<Vec<u8>>,
    hear: Receiver<Result<Hear, String>>,
    socket: TcpStream,
    /// What ended the connection, once something has.
    pub over: Option<String>,
}
/// What a server says about itself when it lets somebody in.
#[derive(Clone, Debug)]
pub struct Welcome {
    pub you: u16,
    pub name: String,
    pub server: String,
    pub motd: String,
    pub pvp: bool,
    pub clock: f64,
    pub sky: u8,
}
impl Link {
    /// Goes to a server and asks to be let in. This can take several seconds: call it from a thread of its own.
    pub fn open(to: &str, password: &str, card: Card) -> Result<(Link, Welcome), String> {
        let to = address(to);
        let l: Vec<_> = to.to_socket_addrs().map_err(|_| format!("There is no server called {to}."))?.collect();
        let mut s = None;
        for a in &l {
            if let Ok(t) = TcpStream::connect_timeout(a, Duration::from_secs(6)) {
                s = Some(t);
                break;
            }
        }
        let mut s = s.ok_or_else(|| format!("Nobody answers at {to}."))?;
        let fail = |e: io::Error| match e.kind() {
            io::ErrorKind::InvalidData => "That is not an Eldoria server, or it has another version.".to_string(),
            _ => "The server closed the door.".to_string(),
        };
        let _ = s.set_nodelay(true);
        let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
        let _ = s.set_write_timeout(Some(Duration::from_secs(10)));
        write(&mut s, &Say::Hello { protocol: PROTOCOL, password: password.into(), card }).map_err(fail)?;
        let w = match read::<Hear>(&mut s, LONGEST).map_err(fail)? {
            Hear::Welcome { you, name, server, motd, pvp, clock, sky } => Welcome { you, name, server, motd, pvp, clock, sky },
            Hear::Refused { why } => return Err(why),
            _ => return Err("The server speaks in riddles.".into()),
        };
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
                let m = read::<Hear>(&mut a, LONGEST);
                let end = m.is_err();
                if back.send(m.map_err(|_| "The connection to the server was lost.".to_string())).is_err() || end {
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
        match self.hear.try_recv() {
            Ok(Ok(m)) => Some(m),
            Ok(Err(e)) => {
                self.over.get_or_insert(e);
                None
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.over.get_or_insert("The connection to the server was lost.".into());
                None
            }
        }
    }
}
impl Drop for Link {
    fn drop(&mut self) {
        let _ = self.socket.shutdown(Shutdown::Both);
    }
}
