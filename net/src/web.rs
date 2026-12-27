//! Asking something of a web server. Whatever goes over the open net goes through the operating system, which knows
//! how to keep it secret and whom to trust: WinHTTP on Windows, libcurl on Linux. Plain `http` is only spoken with
//! machines in one's own house.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

/// How long one waits, and how much one listens to.
const PATIENCE: Duration = Duration::from_secs(12);
const MOST: usize = 4 << 20;
const NAME: &str = concat!("Eldoria/", env!("CARGO_PKG_VERSION"));

pub struct Reply {
    pub code: u16,
    pub body: Vec<u8>,
}
struct Url<'a> {
    safe: bool,
    host: &'a str,
    port: u16,
    path: &'a str,
}
fn parts(url: &str) -> Option<Url<'_>> {
    let (safe, rest) = if let Some(r) = url.strip_prefix("https://") { (true, r) } else { (false, url.strip_prefix("http://")?) };
    let (at, path) = rest.find('/').map_or((rest, "/"), |i| rest.split_at(i));
    let (host, port) = match at.rsplit_once(':').filter(|(h, _)| !h.ends_with(':') && (!h.contains(':') || h.ends_with(']'))) {
        Some((h, p)) => (h, p.parse().ok()?),
        None => (at, if safe { 443 } else { 80 }),
    };
    let ok = !host.is_empty() && !url.contains(|c: char| c.is_whitespace() || c.is_control()) && !host.contains('@');
    ok.then_some(Url { safe, host, port, path })
}
/// Whether an address belongs to one's own house: this computer, or the net it stands in.
pub fn near(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(i) => i.is_loopback() || i.is_private() || i.is_link_local(),
        IpAddr::V6(i) => i.is_loopback() || i.to_ipv4_mapped().is_some_and(|i| near(i.into())) || i.segments()[0] & 0xfe00 == 0xfc00 || i.segments()[0] & 0xffc0 == 0xfe80,
    }
}
/// Whether somebody else may say that this is where one logs in: only `https`, or a server on this very computer.
pub fn trusted(url: &str) -> bool {
    parts(url).is_some_and(|u| u.safe || u.host == "localhost" || u.host.trim_matches(['[', ']']).parse::<IpAddr>().is_ok_and(|i| i.is_loopback()))
}
/// Asks, and waits for the answer. `key` says who one is.
pub fn ask(way: &str, url: &str, key: Option<&str>, body: Option<&str>) -> Result<Reply, String> {
    let u = parts(url).ok_or_else(|| format!("{url} is no address."))?;
    let mut head = vec![("User-Agent", NAME.to_string()), ("Accept", "application/json".into())];
    if body.is_some() {
        head.push(("Content-Type", "application/json; charset=utf-8".into()));
    }
    if let Some(k) = key.filter(|k| !k.contains(['\r', '\n'])) {
        head.push(("Authorization", format!("Bearer {k}")));
    }
    let t = std::time::Instant::now();
    let r = if u.safe { os::ask(way, &u, url, &head, body) } else { plain(way, &u, &head, body) };
    // only where it went and how it went: what was said is nobody's business
    let path = u.path.split('?').next().unwrap_or("");
    let how = match &r { Ok(a) => a.code.to_string(), Err(e) => format!("no answer: {e}") };
    crate::log::put("https", &format!("{way} {}{path} {how} in {} ms", u.host, t.elapsed().as_millis()));
    r
}
fn plain(way: &str, u: &Url, head: &[(&str, String)], body: Option<&str>) -> Result<Reply, String> {
    let nobody = |_| format!("Nobody answers at {}:{}.", u.host, u.port);
    let l: Vec<SocketAddr> = (u.host.trim_matches(['[', ']']), u.port).to_socket_addrs().map_err(nobody)?.collect();
    if !l.iter().all(|a| near(a.ip())) {
        return Err(format!("{} is out on the open net, and has to be spoken with over https.", u.host));
    }
    let mut s = l.iter().find_map(|a| TcpStream::connect_timeout(a, Duration::from_secs(5)).ok()).ok_or_else(|| nobody(std::io::ErrorKind::NotFound.into()))?;
    let _ = (s.set_read_timeout(Some(PATIENCE)), s.set_write_timeout(Some(PATIENCE)));
    let mut t = format!("{way} {} HTTP/1.1\r\nHost: {}:{}\r\nConnection: close\r\nContent-Length: {}\r\n", u.path, u.host, u.port, body.map_or(0, str::len));
    head.iter().for_each(|(k, v)| t += &format!("{k}: {v}\r\n"));
    t += "\r\n";
    t += body.unwrap_or("");
    let odd = |_| "The answer broke off.".to_string();
    s.write_all(t.as_bytes()).map_err(odd)?;
    let mut r = BufReader::new(s.take(MOST as u64));
    let mut line = || -> Result<String, String> {
        let mut l = String::new();
        r.read_line(&mut l).map_err(odd)?;
        Ok(l.trim_end().to_string())
    };
    let first = line()?;
    let code = first.strip_prefix("HTTP/1.").and_then(|l| l.split(' ').nth(1)).and_then(|c| c.parse().ok()).ok_or("That is no web server.")?;
    let (mut size, mut pieces) = (None, false);
    loop {
        let l = line()?;
        let Some((k, v)) = l.split_once(':') else { break };
        match k.to_ascii_lowercase().as_str() {
            "content-length" => size = v.trim().parse::<usize>().ok(),
            "transfer-encoding" => pieces = v.to_ascii_lowercase().contains("chunked"),
            _ => {}
        }
    }
    let mut body = Vec::new();
    if pieces {
        loop {
            let mut l = String::new();
            r.read_line(&mut l).map_err(odd)?;
            let n = usize::from_str_radix(l.split(';').next().unwrap_or("").trim(), 16).map_err(|_| "The answer broke off.")?;
            if n == 0 {
                break;
            }
            if body.len() + n > MOST {
                return Err("The answer never ends.".into());
            }
            let at = body.len();
            body.resize(at + n, 0);
            r.read_exact(&mut body[at..]).map_err(odd)?;
            r.read_exact(&mut [0; 2]).map_err(odd)?;
        }
    } else if let Some(n) = size {
        if n > MOST {
            return Err("The answer never ends.".into());
        }
        body.resize(n, 0);
        r.read_exact(&mut body).map_err(odd)?;
    } else if code != 204 {
        r.read_to_end(&mut body).map_err(odd)?;
    }
    Ok(Reply { code, body })
}

#[cfg(windows)]
mod os {
    use super::*;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    type Handle = *mut c_void;
    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpOpen(agent: *const u16, access: u32, proxy: *const u16, bypass: *const u16, flags: u32) -> Handle;
        fn WinHttpSetTimeouts(h: Handle, resolve: i32, connect: i32, send: i32, receive: i32) -> i32;
        fn WinHttpConnect(h: Handle, host: *const u16, port: u16, zero: u32) -> Handle;
        fn WinHttpOpenRequest(h: Handle, way: *const u16, path: *const u16, version: *const u16, from: *const u16, accept: *const *const u16, flags: u32) -> Handle;
        fn WinHttpSetOption(h: Handle, option: u32, value: *const c_void, size: u32) -> i32;
        fn WinHttpSendRequest(h: Handle, head: *const u16, length: u32, body: *const c_void, size: u32, total: u32, context: usize) -> i32;
        fn WinHttpReceiveResponse(h: Handle, zero: *mut c_void) -> i32;
        fn WinHttpQueryHeaders(h: Handle, what: u32, name: *const u16, to: *mut c_void, size: *mut u32, index: *mut u32) -> i32;
        fn WinHttpReadData(h: Handle, to: *mut c_void, size: u32, got: *mut u32) -> i32;
        fn WinHttpCloseHandle(h: Handle) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLastError() -> u32;
    }
    struct Held(Handle);
    impl Drop for Held {
        fn drop(&mut self) {
            // SAFETY: only made from handles that WinHTTP has given, and closed once
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
    fn wide(t: &str) -> Vec<u16> {
        t.encode_utf16().chain([0]).collect()
    }
    pub(super) fn ask(way: &str, u: &Url, _: &str, head: &[(&str, String)], body: Option<&str>) -> Result<Reply, String> {
        let no = || {
            // SAFETY: only reads a number that belongs to this thread
            let e = unsafe { GetLastError() };
            match e {
                12002 | 12007 | 12029 | 12030 => format!("Nobody answers at {}.", u.host),
                12175 | 12037 | 12038 | 12044 | 12045 | 12157 | 12169 => format!("{} cannot prove that it is who it says.", u.host),
                e => format!("{} could not be asked (error {e}).", u.host),
            }
        };
        let held = |h: Handle| if h.is_null() { Err(no()) } else { Ok(Held(h)) };
        let (agent, host, verb, path) = (wide(NAME), wide(u.host), wide(way), wide(u.path));
        let lines = wide(&head.iter().map(|(k, v)| format!("{k}: {v}\r\n")).collect::<String>());
        let body = body.unwrap_or("").as_bytes();
        // SAFETY: every text ends with a nought and lives until the function is over, and every size is that of what it
        // belongs to. The handles are closed in the opposite order
        unsafe {
            let session = held(WinHttpOpen(agent.as_ptr(), 4, null(), null(), 0))?;
            let t = PATIENCE.as_millis() as i32;
            WinHttpSetTimeouts(session.0, t, t, t, t);
            let line = held(WinHttpConnect(session.0, host.as_ptr(), u.port, 0))?;
            let r = held(WinHttpOpenRequest(line.0, verb.as_ptr(), path.as_ptr(), null(), null(), null(), 0x0080_0000))?;
            // the key is for this address and no other: nobody is followed anywhere else
            let stay = 2u32;
            WinHttpSetOption(r.0, 63, &stay as *const u32 as *const c_void, 4);
            if WinHttpSendRequest(r.0, lines.as_ptr(), u32::MAX, body.as_ptr() as *const c_void, body.len() as u32, body.len() as u32, 0) == 0 || WinHttpReceiveResponse(r.0, null_mut()) == 0 {
                return Err(no());
            }
            let (mut code, mut size) = (0u32, 4u32);
            if WinHttpQueryHeaders(r.0, 19 | 0x2000_0000, null(), &mut code as *mut u32 as *mut c_void, &mut size, null_mut()) == 0 {
                return Err(no());
            }
            let mut out = Vec::new();
            let mut part = [0u8; 16384];
            loop {
                let mut got = 0;
                if WinHttpReadData(r.0, part.as_mut_ptr() as *mut c_void, part.len() as u32, &mut got) == 0 {
                    return Err(no());
                }
                if got == 0 {
                    break;
                }
                out.extend_from_slice(&part[..got as usize]);
                if out.len() > MOST {
                    return Err("The answer never ends.".into());
                }
            }
            Ok(Reply { code: code as u16, body: out })
        }
    }
}

#[cfg(unix)]
mod os {
    use super::*;
    use std::ffi::{c_char, c_int, c_long, c_void, CStr, CString};
    use std::sync::OnceLock;
    extern "C" {
        fn dlopen(name: *const c_char, how: c_int) -> *mut c_void;
        fn dlsym(from: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    type Easy = *mut c_void;
    struct Curl {
        init: unsafe extern "C" fn() -> Easy,
        // these two take whatever comes after the number, as `printf` does
        set: unsafe extern "C" fn(Easy, c_int, ...) -> c_int,
        info: unsafe extern "C" fn(Easy, c_int, ...) -> c_int,
        go: unsafe extern "C" fn(Easy) -> c_int,
        end: unsafe extern "C" fn(Easy),
        why: unsafe extern "C" fn(c_int) -> *const c_char,
        append: unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void,
        free: unsafe extern "C" fn(*mut c_void),
    }
    fn curl() -> Option<&'static Curl> {
        static CURL: OnceLock<Option<Curl>> = OnceLock::new();
        CURL.get_or_init(|| {
            // SAFETY: the names end with a nought, and the functions have looked like this for twenty years
            unsafe {
                let lib = [c"libcurl.so.4", c"libcurl-gnutls.so.4", c"libcurl.so"].into_iter().map(|n| dlopen(n.as_ptr(), 2)).find(|l| !l.is_null())?;
                let f = |n: &CStr| Some(dlsym(lib, n.as_ptr())).filter(|f| !f.is_null());
                let start: unsafe extern "C" fn(c_long) -> c_int = std::mem::transmute(f(c"curl_global_init")?);
                start(3);
                Some(Curl {
                    init: std::mem::transmute::<*mut c_void, unsafe extern "C" fn() -> Easy>(f(c"curl_easy_init")?),
                    set: std::mem::transmute::<*mut c_void, unsafe extern "C" fn(Easy, c_int, ...) -> c_int>(f(c"curl_easy_setopt")?),
                    info: std::mem::transmute::<*mut c_void, unsafe extern "C" fn(Easy, c_int, ...) -> c_int>(f(c"curl_easy_getinfo")?),
                    go: std::mem::transmute::<*mut c_void, unsafe extern "C" fn(Easy) -> c_int>(f(c"curl_easy_perform")?),
                    end: std::mem::transmute::<*mut c_void, unsafe extern "C" fn(Easy)>(f(c"curl_easy_cleanup")?),
                    why: std::mem::transmute::<*mut c_void, unsafe extern "C" fn(c_int) -> *const c_char>(f(c"curl_easy_strerror")?),
                    append: std::mem::transmute::<*mut c_void, unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void>(f(c"curl_slist_append")?),
                    free: std::mem::transmute::<*mut c_void, unsafe extern "C" fn(*mut c_void)>(f(c"curl_slist_free_all")?),
                })
            }
        }).as_ref()
    }
    extern "C" fn take(p: *const u8, size: usize, n: usize, to: *mut c_void) -> usize {
        // SAFETY: curl gives back the pointer it was given below, and as many bytes as it says
        let (to, b) = unsafe { (&mut *(to as *mut Vec<u8>), std::slice::from_raw_parts(p, size * n)) };
        if to.len() + b.len() > MOST {
            return 0;
        }
        to.extend_from_slice(b);
        b.len()
    }
    pub(super) fn ask(way: &str, u: &Url, url: &str, head: &[(&str, String)], body: Option<&str>) -> Result<Reply, String> {
        let c = curl().ok_or("libcurl is missing. Install it to play online (libcurl4 on Debian and Ubuntu, curl on Arch and Fedora).")?;
        let text = |t: &str| CString::new(t).map_err(|_| "That cannot be said.".to_string());
        let (url, way, body) = (text(url)?, text(way)?, text(body.unwrap_or(""))?);
        let lines = head.iter().map(|(k, v)| text(&format!("{k}: {v}"))).collect::<Result<Vec<_>, _>>()?;
        let mut out: Vec<u8> = Vec::new();
        // SAFETY: every text and the place for the answer live until the function is over, and every option is given
        // what curl's own manual says it takes
        unsafe {
            let e = (c.init)();
            if e.is_null() {
                return Err("libcurl does not work.".into());
            }
            let list = lines.iter().fold(std::ptr::null_mut(), |l, t| (c.append)(l, t.as_ptr()));
            (c.set)(e, 10002, url.as_ptr());
            (c.set)(e, 10036, way.as_ptr());
            (c.set)(e, 10023, list);
            if !body.as_bytes().is_empty() || way.as_bytes() != b"GET" {
                (c.set)(e, 60, body.as_bytes().len() as c_long);
                (c.set)(e, 10015, body.as_ptr());
            }
            (c.set)(e, 20011, take as extern "C" fn(*const u8, usize, usize, *mut c_void) -> usize);
            (c.set)(e, 10001, &mut out as *mut Vec<u8> as *mut c_void);
            (c.set)(e, 13, PATIENCE.as_secs() as c_long);
            // no signals, since there is more than one thread, and nothing but https
            (c.set)(e, 99, 1 as c_long);
            (c.set)(e, 181, 2 as c_long);
            let r = (c.go)(e);
            let mut code: c_long = 0;
            (c.info)(e, 0x200002, &mut code as *mut c_long);
            (c.end)(e);
            (c.free)(list);
            match r {
                0 => Ok(Reply { code: code as u16, body: out }),
                6 | 7 | 28 => Err(format!("Nobody answers at {}.", u.host)),
                35 | 51 | 58 | 60 | 77 | 83 | 90 => Err(format!("{} cannot prove that it is who it says.", u.host)),
                r => Err(format!("{} could not be asked: {}.", u.host, CStr::from_ptr((c.why)(r)).to_string_lossy())),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    #[test]
    fn addresses_are_taken_apart() {
        let p = |u: &str| parts(u).map(|u| (u.safe, u.host.to_string(), u.port, u.path.to_string()));
        assert_eq!(p("https://glic.example.se/v1/x?y=1"), Some((true, "glic.example.se".into(), 443, "/v1/x?y=1".into())));
        assert_eq!(p("http://10.0.0.5:8080"), Some((false, "10.0.0.5".into(), 8080, "/".into())));
        assert_eq!(p("http://[::1]:80/a"), Some((false, "[::1]".into(), 80, "/a".into())));
        for u in ["ftp://x", "http://", "https://a b/", "http://a@b/", "http://x:y/"] {
            assert!(parts(u).is_none(), "{u}");
        }
        for (ip, n) in [("10.100.1.56", true), ("127.0.0.1", true), ("192.168.3.4", true), ("8.8.8.8", false), ("::1", true), ("fd00::1", true), ("2001:db8::1", false), ("172.32.0.1", false)] {
            assert_eq!(near(ip.parse().unwrap()), n, "{ip}");
        }
        for (u, t) in [("https://glic.example.se", true), ("http://127.0.0.1:8099", true), ("http://localhost:5000", true), ("http://[::1]:80", true), ("http://10.0.0.5:8080", false), ("http://glic.example.se", false), ("http://localhost.example.se", false), ("file:///etc", false), ("", false)] {
            assert_eq!(trusted(u), t, "{u}");
        }
        assert!(ask("GET", "http://8.8.8.8/", None, None).err().unwrap().contains("https"), "nothing is said in the clear outside the house");
    }
    #[test]
    fn plain_answers_are_read_whole_or_in_pieces() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = l.local_addr().unwrap();
        std::thread::spawn(move || {
            for a in ["HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello", "HTTP/1.1 401 No\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n2;x\r\nde\r\n0\r\n\r\n", "HTTP/1.1 204 None\r\n\r\n", "HTTP/1.1 200 OK\r\nContent-Length: 50\r\n\r\nshort", "SSH-2.0\r\n\r\n"] {
                let (mut s, _) = l.accept().unwrap();
                let mut b = [0; 2048];
                let n = s.read(&mut b).unwrap();
                assert!(String::from_utf8_lossy(&b[..n]).starts_with("POST /v1 HTTP/1.1\r\n"));
                s.write_all(a.as_bytes()).unwrap();
            }
        });
        let go = || ask("POST", &format!("http://{at}/v1"), Some("k"), Some("{}")).map(|r| (r.code, String::from_utf8(r.body).unwrap()));
        assert_eq!(go(), Ok((200, "hello".into())));
        assert_eq!(go(), Ok((401, "abcde".into())));
        assert_eq!(go(), Ok((204, "".into())));
        assert!(go().is_err() && go().is_err());
    }
    /// Needs the open net, so it is only run when somebody asks for it.
    #[test]
    #[ignore]
    fn the_operating_system_keeps_it_secret() {
        let r = ask("GET", "https://index.crates.io/config.json", None, None).unwrap();
        assert!(r.code == 200 && String::from_utf8(r.body).unwrap().contains("crates.io"));
        assert_eq!(ask("GET", "https://index.crates.io/no/su/no-such-thing-at-all", None, None).unwrap().code / 100, 4);
        assert!(ask("GET", "https://no-such-host.invalid/", None, None).is_err());
    }
}
