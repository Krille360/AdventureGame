//! Who is logged in on this computer, from one time to the next. What GLic gives to log in with again lies in a file
//! that only whoever uses this computer can read. The password lies nowhere.

use crate::glic::{self, Session, Trouble};
use crate::link::{Link, No, Pass, Way, Welcome};
use crate::secret::{b64, un64};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct Purse {
    file: PathBuf,
    home: String,
    now: Mutex<Option<Session>>,
    /// What one logs in with again is good once, so only one at a time does that.
    turn: Mutex<()>,
    /// Where the launcher says who plays, if it was the launcher that said it.
    from: Mutex<Option<PathBuf>>,
}
fn held<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
/// A launcher keeps what it logs in again with for itself.
const SPENT: &str = "The login from the launcher is over. Start Eldoria from the launcher again, or log in here.";
impl Purse {
    pub fn open(file: PathBuf, home: String) -> Purse {
        let p = Purse { file, home, now: Mutex::new(None), turn: Mutex::new(()), from: Mutex::new(None) };
        *held(&p.now) = p.read();
        p
    }
    /// Whoever is logged in in the launcher plays, and not whoever was here the last time. Nothing of it is written down.
    /// `from` is the file it stood in.
    pub fn hand(&self, s: Session, from: Option<PathBuf>) {
        *held(&self.from) = from;
        *held(&self.now) = Some(s);
    }
    pub fn home(&self) -> &str {
        &self.home
    }
    /// The gamertag of whoever is logged in, as far as this computer knows.
    pub fn tag(&self) -> Option<String> {
        held(&self.now).as_ref().map(|s| s.tag.clone())
    }
    /// The number their account has at GLic, which stays the same when they call themselves something else. It is known once
    /// GLic has been asked for something in their name.
    pub fn account(&self) -> Option<String> {
        held(&self.now).as_ref()?.account()
    }
    fn read(&self) -> Option<Session> {
        let t = String::from_utf8(os::open(&un64(std::fs::read_to_string(&self.file).ok()?.trim())?)?).ok()?;
        let l: Vec<&str> = t.lines().collect();
        // what one GLic has given is for no other
        let [home, tag, refresh] = l[..] else { return None };
        (home == self.home && !refresh.is_empty()).then(|| Session { refresh: refresh.into(), tag: tag.into(), ..Default::default() })
    }
    fn save(&self, s: &Session) {
        if let Some(b) = os::shut(format!("{}\n{}\n{}\n", self.home, s.tag, s.refresh).as_bytes()).filter(|_| !s.refresh.is_empty()) {
            let _ = write(&self.file, &b64(&b));
        }
    }
    fn keep(&self, s: Session) -> Session {
        self.save(&s);
        *held(&self.now) = Some(s.clone());
        s
    }
    fn forget(&self) -> Option<Session> {
        let _ = std::fs::remove_file(&self.file);
        held(&self.now).take()
    }
    pub fn login(&self, email: &str, password: &str) -> Result<(), Trouble> {
        let s = glic::login(&self.home, email, password)?;
        self.keep(s);
        Ok(())
    }
    /// Makes an account. Says whether one is logged in at once: otherwise the e-mail address has to be confirmed.
    pub fn register(&self, email: &str, tag: &str, password: &str) -> Result<bool, Trouble> {
        Ok(glic::register(&self.home, email, tag, password)?.map(|s| self.keep(s)).is_some())
    }
    pub fn logout(&self) {
        let _t = held(&self.turn);
        let s = self.read();
        // the launcher stays logged in: that is its own business
        if let Some(s) = self.forget().map(|n| s.unwrap_or(n)).filter(|s| !s.refresh.is_empty()) {
            glic::logout(&self.home, &s.refresh);
        }
    }
    /// What shows GLic who one is. It is got anew when it is too old, or when somebody did not believe it.
    pub fn access(&self, anew: bool) -> Result<String, Trouble> {
        let _t = held(&self.turn);
        let Some(s) = held(&self.now).clone() else { return Err(Trouble { code: String::new(), http: 401, text: "Log in first.".into() }) };
        // what a launcher has handed over is good until GLic says that it is not
        let given = s.refresh.is_empty();
        if !anew && s.fresh() {
            return Ok(s.access);
        }
        // the launcher may have got a new one since, and put it where the old one was. If somebody else has logged in there, that
        // is not who plays here
        if given {
            let n = held(&self.from).as_deref().and_then(glic::look);
            if let Some(n) = n.filter(|n| n.access != s.access && n.fresh() && n.account().is_some() && n.account() == s.account()) {
                *held(&self.now) = Some(n.clone());
                return Ok(n.access);
            }
        }
        let spent = || {
            held(&self.now).take();
            Err(Trouble { code: String::new(), http: 401, text: SPENT.into() })
        };
        if given && !anew {
            return Ok(s.access);
        }
        // another game on this computer may have been here in between
        let mut with = self.read().map_or(s.refresh.clone(), |s| s.refresh);
        if with.is_empty() {
            return spent();
        }
        for _ in 0..2 {
            match glic::refresh(&self.home, &with) {
                Ok(mut n) => {
                    // somebody may have logged in here themselves once, and need not be whoever the launcher spoke of
                    if given && (n.account().is_none() || n.account() != s.account()) {
                        self.save(&n);
                        return spent();
                    }
                    if n.tag.is_empty() {
                        n.tag = s.tag;
                    }
                    return Ok(self.keep(n).access);
                }
                Err(e) if matches!(e.http, 400 | 401 | 403) => match self.read().filter(|n| n.refresh != with) {
                    Some(n) => with = n.refresh,
                    None => {
                        self.forget();
                        if given {
                            return spent();
                        }
                        return Err(Trouble { text: glic::explain(&e.code).unwrap_or("Log in again.").into(), ..e });
                    }
                },
                // out of reach is not logged out
                Err(e) => return Err(e),
            }
        }
        Err(Trouble { code: String::new(), http: 0, text: "Two games want to log in at once. Try again.".into() })
    }
    /// Goes to a server as whoever is logged in.
    pub fn enter(&self, to: &str, door: &str, tell: &dyn Fn(Way)) -> Result<(Link, Welcome), No> {
        let go = |anew| {
            tell(Way::Who);
            let access = self.access(anew).map_err(|e| No::Because(e.text))?;
            Link::open(to, &Pass { home: self.home.clone(), access, door: door.into() }, tell)
        };
        match go(false) {
            Err(No::Stranger) => match go(true) {
                Err(No::Stranger) => Err(No::Because("GLic does not recognise you. Log out and in again.".into())),
                r => r,
            },
            r => r,
        }
    }
}
/// Writes it whole or not at all, and for nobody else to read.
fn write(p: &Path, t: &str) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let half = p.with_extension("new");
    let _ = std::fs::remove_file(&half);
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(&half)?;
    f.write_all(t.as_bytes())?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&half, p)
}
/// Windows locks it with a key that belongs to whoever is logged in there. Elsewhere it is enough that nobody else can
/// read the file.
#[cfg(windows)]
mod os {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    #[repr(C)]
    struct Blob {
        n: u32,
        p: *mut u8,
    }
    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(from: *const Blob, what: *const u16, salt: *const Blob, zero: *mut c_void, ask: *const c_void, flags: u32, to: *mut Blob) -> i32;
        fn CryptUnprotectData(from: *const Blob, what: *mut *mut u16, salt: *const Blob, zero: *mut c_void, ask: *const c_void, flags: u32, to: *mut Blob) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(p: *mut c_void) -> *mut c_void;
    }
    fn through(b: &[u8], open: bool) -> Option<Vec<u8>> {
        let from = Blob { n: b.len() as u32, p: b.as_ptr() as *mut u8 };
        let mut to = Blob { n: 0, p: null_mut() };
        // SAFETY: what goes in is only read. What comes out is as long as it says, and is given back once it is copied
        unsafe {
            let ok = if open { CryptUnprotectData(&from, null_mut(), null(), null_mut(), null(), 1, &mut to) } else { CryptProtectData(&from, null(), null(), null_mut(), null(), 1, &mut to) };
            if ok == 0 || to.p.is_null() {
                return None;
            }
            let v = std::slice::from_raw_parts(to.p, to.n as usize).to_vec();
            LocalFree(to.p as *mut c_void);
            Some(v)
        }
    }
    pub fn shut(b: &[u8]) -> Option<Vec<u8>> {
        through(b, false)
    }
    pub fn open(b: &[u8]) -> Option<Vec<u8>> {
        through(b, true)
    }
}
#[cfg(not(windows))]
mod os {
    pub fn shut(b: &[u8]) -> Option<Vec<u8>> {
        Some(b.to_vec())
    }
    pub fn open(b: &[u8]) -> Option<Vec<u8>> {
        Some(b.to_vec())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_login_outlives_the_game() {
        let d = std::env::temp_dir().join(format!("eldoria-purse-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let f = d.join("deep/login.txt");
        let p = Purse::open(f.clone(), "http://a".into());
        assert_eq!(p.tag(), None);
        p.keep(Session { access: "a".into(), refresh: "hemlig".into(), until: 1, tag: "Åke".into() });
        let on = std::fs::read(&f).unwrap();
        assert!(!on.windows(6).any(|w| w == b"hemlig"));
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&f).unwrap().permissions()) & 0o777, 0o600);
        // the next time the game starts. The old one is not good any more, so there is only the way to a new one
        let q = Purse::open(f.clone(), "http://a".into());
        assert_eq!((q.tag(), held(&q.now).clone().unwrap().refresh), (Some("Åke".into()), "hemlig".into()));
        assert_eq!(Purse::open(f.clone(), "http://b".into()).tag(), None, "another GLic gets nothing");
        q.forget();
        assert!(!f.exists() && Purse::open(f, "http://a".into()).tag().is_none());
        let _ = std::fs::remove_dir_all(&d);
    }
}
