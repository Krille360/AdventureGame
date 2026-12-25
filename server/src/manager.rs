//! The manager: a page in the browser from which the server is run. It answers on this computer only, unless somebody
//! has decided otherwise, and only to those who have its key.

use crate::desk::{lines, log, Desk, Then};
use crate::hub::Hub;
use crate::Event;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{sync_channel, Sender, SyncSender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use wire::secret;

const PAGE: &str = include_str!("manager.html");
/// Nobody needs more than a few at a time.
const MOST: usize = 24;

/// What the page wants to know, or wants done.
pub enum Ask {
    /// How things are, and the log after a certain line.
    State(u64),
    Order(String),
}
pub type Answer = SyncSender<String>;

/// The key to the manager. It is made the first time and lies beside the settings. Says whether it is new.
pub fn key(dir: &Path) -> std::io::Result<(String, bool)> {
    let p = dir.join("manager.txt");
    if let Ok(t) = std::fs::read_to_string(&p) {
        let t = t.trim();
        if t.len() >= 16 {
            return Ok((t.into(), false));
        }
    }
    let k = secret::hex(&secret::chance()[..16]);
    let mut o = std::fs::OpenOptions::new();
    o.create(true).write(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    o.open(&p)?.write_all(format!("{k}\n").as_bytes())?;
    Ok((k, true))
}
pub fn open(at: &str, key: String, to: Sender<Event>) -> std::io::Result<std::net::SocketAddr> {
    let l = TcpListener::bind(at)?;
    let here = l.local_addr()?;
    crate::door(&l);
    let busy = Arc::new(AtomicUsize::new(0));
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            if crate::shut() {
                return;
            }
            if busy.load(Ordering::Relaxed) >= MOST {
                continue;
            }
            busy.fetch_add(1, Ordering::Relaxed);
            let (key, to, busy) = (key.clone(), to.clone(), busy.clone());
            std::thread::spawn(move || {
                let _ = visit(s, &key, &to);
                busy.fetch_sub(1, Ordering::Relaxed);
            });
        }
    });
    Ok(here)
}
fn reply(s: &mut TcpStream, code: &str, kind: &str, body: &str) -> std::io::Result<()> {
    let head = format!(
        "HTTP/1.1 {code}\r\nContent-Type: {kind}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; img-src data:; base-uri 'none'; form-action 'none'\r\n\r\n",
        body.len()
    );
    s.write_all(head.as_bytes())?;
    s.write_all(body.as_bytes())
}
/// One question and one answer.
fn visit(mut s: TcpStream, key: &str, to: &Sender<Event>) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    s.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut r = BufReader::new(s.try_clone()?.take(64 * 1024));
    let mut first = String::new();
    r.read_line(&mut first)?;
    let (mut mine, mut size) = (String::new(), 0usize);
    loop {
        let mut l = String::new();
        if r.read_line(&mut l)? == 0 || l.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            match k.trim().to_ascii_lowercase().as_str() {
                "x-key" => mine = v.trim().into(),
                "content-length" => size = v.trim().parse().unwrap_or(0),
                _ => {}
            }
        }
    }
    let p: Vec<&str> = first.split_whitespace().collect();
    let [way, path, ..] = p[..] else { return reply(&mut s, "400 Bad Request", "text/plain", "What?") };
    let (path, more) = path.split_once('?').unwrap_or((path, ""));
    if (way, path) == ("GET", "/") {
        return reply(&mut s, "200 OK", "text/html", PAGE);
    }
    // the key goes in a line of its own, which no other page can make a browser send
    if !secret::same(mine.as_bytes(), key.as_bytes()) {
        std::thread::sleep(Duration::from_millis(500));
        return reply(&mut s, "403 Forbidden", "text/plain", "That is not the key.");
    }
    let ask = match (way, path) {
        ("GET", "/state") => Ask::State(more.strip_prefix("after=").and_then(|n| n.parse().ok()).unwrap_or(0)),
        ("POST", "/do") if size <= 8000 => {
            let mut b = vec![0; size];
            r.read_exact(&mut b)?;
            Ask::Order(wire::clean(&String::from_utf8_lossy(&b), 2000))
        }
        _ => return reply(&mut s, "404 Not Found", "text/plain", "There is nothing here."),
    };
    let kind = if matches!(ask, Ask::State(_)) { "application/json" } else { "text/plain" };
    let (a, b) = sync_channel(1);
    match to.send(Event::Ask(ask, a)).ok().and_then(|_| b.recv_timeout(Duration::from_secs(5)).ok()) {
        Some(t) => reply(&mut s, "200 OK", kind, &t),
        None => reply(&mut s, "503 Service Unavailable", "text/plain", "The server does not answer."),
    }
}

/// A word as it is written in JSON.
pub fn quote(t: &str) -> String {
    let mut o = String::from("\"");
    for c in t.chars() {
        match c {
            '"' => o += "\\\"",
            '\\' => o += "\\\\",
            '\n' => o += "\\n",
            c if c.is_control() || matches!(c, '<' | '\u{2028}' | '\u{2029}') => o += &format!("\\u{:04x}", c as u32),
            c => o.push(c),
        }
    }
    o + "\""
}
fn list(l: impl Iterator<Item = String>) -> String {
    format!("[{}]", l.collect::<Vec<_>>().join(","))
}
/// How things are, for the page to show.
pub fn state(h: &Hub, d: &Desk, after: u64, began: Instant, waiting: bool) -> String {
    let c = &h.conf;
    let plan = d.plan.as_ref().map_or("null".into(), |p| format!("{{\"in\":{},\"then\":{},\"why\":{}}}", p.at.saturating_duration_since(Instant::now()).as_secs(), quote(match p.then { Then::Wait => "close", Then::Restart => "restart", Then::Stop => "stop" }), quote(&p.why)));
    let settings = [("name", &c.name), ("motd", &c.motd), ("password", &c.password), ("download", &c.download)].map(|(k, v)| format!("{}:{}", quote(k), quote(v))).join(",");
    format!(
        "{{\"build\":{},\"up\":{},\"port\":{},\"shut\":{},\"plan\":{plan},\"waiting\":{waiting},\"day\":{},\"clock\":{:.4},\"sky\":{},\"settings\":{{{settings},\"players\":{},\"lease\":{},\"pvp\":{},\"newcomers\":{},\"strict\":{}}},\"players\":{},\"shops\":{},\"accounts\":{},\"banned\":{},\"log\":{}}}",
        quote(wire::build()), began.elapsed().as_secs(), c.port, h.shut.as_ref().map_or("null".into(), |w| quote(w)), h.realm.day, h.realm.clock, h.realm.sky,
        c.players, c.lease, c.pvp, c.newcomers, c.strict,
        list(h.players().into_iter()), list(h.shops().into_iter()),
        list(h.store.accounts().into_iter().map(|(n, k)| format!("[{},{k}]", quote(&n)))),
        list(h.store.exiles().iter().map(|e| quote(e))),
        list(lines(after).into_iter().map(|(n, t)| format!("[{n},{}]", quote(&t)))),
    )
}
/// Shows the page to whoever sits at this computer.
pub fn show(url: &str) {
    #[cfg(windows)]
    let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    #[cfg(not(windows))]
    log(&format!("Open this in a browser: {url}"));
    #[cfg(windows)]
    log(&format!("The manager is here: {url}"));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ask(at: std::net::SocketAddr, t: &str) -> String {
        let mut s = TcpStream::connect(at).unwrap();
        s.write_all(t.as_bytes()).unwrap();
        let mut o = String::new();
        let _ = s.read_to_string(&mut o);
        o
    }
    #[test]
    fn only_those_with_the_key_are_answered() {
        let dir = crate::store::scratch("manager");
        let (k, new) = key(&dir).unwrap();
        assert!(new && k.len() == 32 && key(&dir).unwrap() == (k.clone(), false));
        let (to, events) = std::sync::mpsc::channel();
        let at = open("127.0.0.1:0", k.clone(), to).unwrap();
        std::thread::spawn(move || {
            for e in events {
                if let Event::Ask(a, back) = e {
                    let _ = back.send(match a { Ask::State(n) => format!("state {n}"), Ask::Order(t) => format!("did {t}") });
                }
            }
        });
        let page = ask(at, "GET / HTTP/1.1\r\n\r\n");
        assert!(page.contains("Eldoria manager") && !page.contains(&k));
        assert!(ask(at, "GET /state?after=4 HTTP/1.1\r\nX-Key: 00\r\n\r\n").starts_with("HTTP/1.1 403"));
        assert!(ask(at, "POST /do HTTP/1.1\r\nContent-Length: 4\r\n\r\nstop").starts_with("HTTP/1.1 403"));
        assert!(ask(at, &format!("GET /state?after=4 HTTP/1.1\r\nX-Key: {k}\r\n\r\n")).ends_with("state 4"));
        assert!(ask(at, &format!("POST /do HTTP/1.1\r\nX-Key: {k}\r\nContent-Length: 4\r\n\r\nlist")).ends_with("did list"));
        assert!(ask(at, "rubbish\r\n\r\n").starts_with("HTTP/1.1 400"));
    }
    #[test]
    fn words_are_written_safely() {
        assert_eq!(quote("a\"b\\<c>\n\u{1}å"), "\"a\\\"b\\\\\\u003cc>\\n\\u0001å\"");
    }
}
