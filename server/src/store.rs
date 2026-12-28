//! What is kept: who plays here, their heroes, those who have fallen, the settings, and the world. It lies in a
//! database, and a thread of its own does the writing, so that nobody waits for a disk or a network.

use crate::base::{Base, V};
use crate::desk::log;
use lore::{growth, Hero};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, sync_channel, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use wire::glic::now;
use wire::secret::unhex;
use wire::*;

type Job = Box<dyn FnOnce(&mut Clerk) + Send>;
/// What the writing thread has before it: the database, and the world as it was last written.
struct Clerk {
    base: Base,
    world: BTreeMap<String, String>,
}
/// Presets that wait to be written down, by account and number. One without a preset is taken away.
type Shelved = BTreeMap<(String, String), Option<Preset>>;
/// Somebody who has played here.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Player {
    /// Their name at GLic.
    pub tag: String,
    pub heroes: usize,
    pub seen: i64,
}
pub struct Store {
    to: Sender<Job>,
    clerk: Option<std::thread::JoinHandle<()>>,
    /// Whether the database has not answered for a while.
    away: Arc<AtomicBool>,
    /// Which account a hero belongs to, by name in small letters. No two heroes are called the same.
    names: HashMap<String, (String, u8)>,
    players: BTreeMap<String, Player>,
    banned: BTreeSet<String>,
    shelved: Arc<Mutex<Shelved>>,
}
/// The name in a hero's text, if it is a hero at all.
pub fn called(t: &str) -> Option<String> {
    let mut l = t.lines();
    l.next()?.strip_prefix("eldoria ")?.parse::<u32>().ok()?;
    let n = l.next()?.strip_prefix("name ")?;
    (!n.is_empty() && clean(n, NAME) == n).then(|| n.to_string())
}
const HERO: &str = "REPLACE INTO $heroes (id, account, slot, name, class, level, saved, hero) VALUES (?, ?, ?, ?, ?, ?, ?, ?)";
fn row(who: &str, slot: u8, t: &str) -> Option<Vec<V>> {
    let h = Hero::read(t)?;
    Some(vec![h.name.to_lowercase().as_str().into(), who.into(), (slot as i64).into(), h.name.as_str().into(), growth::cls(&h).id.into(), (growth::level(&h) as i64).into(), (now() as i64).into(), t.into()])
}
/// The lines of the world, by name.
fn lines(t: &str) -> BTreeMap<String, String> {
    t.lines().filter_map(|l| {
        let (k, v) = l.split_once(' ')?;
        Some(if matches!(k, "#" | "=") { let (n, v) = v.split_once(' ')?; (format!("{k} {n}"), v.to_string()) } else { (k.to_string(), v.to_string()) })
    }).collect()
}
impl Store {
    /// Opens the books. If there are none yet, whatever an older server has left in files is copied into them.
    pub fn open(url: &str, dir: &Path) -> Result<Store, String> {
        std::fs::create_dir_all(dir).map_err(|e| format!("{} cannot be used: {e}", dir.display()))?;
        let mut base = Base::open(url, dir)?;
        old_files(&mut base, dir)?;
        let mut s = Store { to: channel().0, clerk: None, away: Default::default(), names: HashMap::new(), players: BTreeMap::new(), banned: BTreeSet::new(), shelved: Default::default() };
        for r in base.rows("SELECT account, tag, last_seen FROM $players", &[])? {
            s.players.insert(r[0].text(), Player { tag: r[1].text(), heroes: 0, seen: r[2].int() });
        }
        for r in base.rows("SELECT id, account, slot FROM $heroes", &[])? {
            s.players.entry(r[1].text()).or_default().heroes += 1;
            s.names.insert(r[0].text(), (r[1].text(), r[2].int() as u8));
        }
        s.banned = base.rows("SELECT who FROM $banned", &[])?.iter().map(|r| r[0].text()).collect();
        let world = base.rows("SELECT name, value FROM $world", &[])?.iter().map(|r| (r[0].text(), r[1].text())).collect();
        let (to, jobs) = channel::<Job>();
        s.clerk = Some(std::thread::spawn(move || {
            let mut d = Clerk { base, world };
            jobs.into_iter().for_each(|j| j(&mut d));
        }));
        s.to = to;
        Ok(s)
    }
    /// Asks for something and waits for it, but not for ever.
    fn ask<T: Send + 'static>(&self, f: impl Fn(&mut Clerk) -> Result<T, String> + Send + 'static) -> Result<T, String> {
        // the world does not stand still for a database that has been silent for a while already
        if self.away.load(Ordering::Relaxed) {
            return Err("the database is out of reach".into());
        }
        let (a, b) = sync_channel(1);
        let _ = self.to.send(Box::new(move |d| {
            // the line may have broken since the last time
            let r = f(d).or_else(|_| {
                d.base.mend();
                f(d)
            });
            let _ = a.send(r);
        }));
        b.recv_timeout(Duration::from_secs(8)).unwrap_or(Err("the database does not answer".into()))
    }
    /// Has something written down some time soon. It is tried until it works.
    fn tell(&self, what: &str, f: impl Fn(&mut Clerk) -> Result<(), String> + Send + 'static) {
        let (what, away) = (what.to_string(), self.away.clone());
        let _ = self.to.send(Box::new(move |d| {
            let mut tries = 0;
            while let Err(e) = f(d) {
                tries += 1;
                if tries == 2 {
                    away.store(true, Ordering::Relaxed);
                    log(&format!("{what} could not be written down: {e}. It is tried again"));
                }
                if tries > 120 {
                    return log(&format!("{what} was given up"));
                }
                d.base.mend();
                std::thread::sleep(Duration::from_millis(if tries < 2 { 0 } else { 500 }));
            }
            away.store(false, Ordering::Relaxed);
            if tries > 1 {
                log(&format!("{what} is written down"));
            }
        }));
    }
    /// Waits until everything that was told is written. Says whether it is.
    pub fn settle(&self) -> bool {
        let (a, b) = sync_channel(1);
        let _ = self.to.send(Box::new(move |_| { let _ = a.send(()); }));
        b.recv_timeout(Duration::from_secs(20)).is_ok()
    }
    /// The same, and then shuts the books, so that nothing is left lying beside the file. Nothing is written after this.
    pub fn end(&mut self) -> bool {
        let ok = self.settle();
        self.to = channel().0;
        if let Some(c) = self.clerk.take().filter(|_| ok) {
            let _ = c.join();
        }
        ok
    }

    // ---------- those who play ----------
    /// Somebody has come in.
    pub fn greet(&mut self, account: &str, tag: &str, address: &str) {
        let p = self.players.entry(account.into()).or_default();
        (p.tag, p.seen) = (tag.into(), now() as i64);
        let v: Vec<V> = vec![account.into(), tag.into(), address.into(), (now() as i64).into()];
        self.tell(&format!("[{tag}] The visit"), move |d| {
            if d.base.run("UPDATE $players SET tag = ?, address = ?, last_seen = ? WHERE account = ?", &[v[1].clone(), v[2].clone(), v[3].clone(), v[0].clone()])? == 0 && d.base.rows("SELECT account FROM $players WHERE account = ?", &v[..1])?.is_empty() {
                d.base.run("INSERT INTO $players (account, tag, address, first_seen, last_seen) VALUES (?, ?, ?, ?, ?)", &[v[0].clone(), v[1].clone(), v[2].clone(), v[3].clone(), v[3].clone()])?;
            }
            Ok(())
        });
    }
    /// Those who have played here, the latest first.
    pub fn players(&self) -> Vec<(&String, &Player)> {
        let mut l: Vec<_> = self.players.iter().collect();
        l.sort_by_key(|p| std::cmp::Reverse(p.1.seen));
        l
    }
    pub fn player(&self, account: &str) -> Option<&Player> {
        self.players.get(account)
    }
    /// The account behind a gamertag, or the account itself.
    pub fn account(&self, who: &str) -> Option<String> {
        if self.players.contains_key(who) {
            return Some(who.into());
        }
        self.players.iter().find(|p| p.1.tag.to_lowercase() == who.to_lowercase()).map(|p| p.0.clone())
    }
    /// Accounts and addresses that are not let in any more.
    pub fn exiles(&self) -> impl Iterator<Item = &String> {
        self.banned.iter()
    }
    pub fn banned(&self, who: &str) -> bool {
        self.banned.contains(who)
    }
    pub fn ban(&mut self, who: &str, on: bool) -> bool {
        let news = if on { self.banned.insert(who.into()) } else { self.banned.remove(who) };
        let who = who.to_string();
        if news {
            self.tell(&who.clone(), move |d| if on {
                d.base.run("REPLACE INTO $banned (who, since) VALUES (?, ?)", &[who.as_str().into(), (now() as i64).into()])
            } else {
                d.base.run("DELETE FROM $banned WHERE who = ?", &[who.as_str().into()])
            }.map(|_| ()));
        }
        news
    }

    // ---------- heroes ----------
    /// A hero as they are written in the log: whose it is comes first.
    fn line(&self, account: &str, name: &str) -> String {
        self.players.get(account).map_or(name.into(), |p| format!("[{}] {name}", p.tag))
    }
    pub fn heroes(&self, account: &str) -> Result<BTreeMap<u8, String>, String> {
        let a = account.to_string();
        self.ask(move |d| Ok(d.base.rows("SELECT slot, hero FROM $heroes WHERE account = ?", &[a.as_str().into()])?.iter().map(|r| (r[0].int() as u8, r[1].text())).collect()))
    }
    /// A new hero. Gives the place, or why there can be none.
    pub fn make(&mut self, account: &str, t: &str) -> Result<u8, String> {
        let name = called(t).ok_or("That hero makes no sense.")?;
        let id = name.to_lowercase();
        if self.names.contains_key(&id) {
            return Err(format!("Somebody here is called {name} already."));
        }
        let slot = (0..HEROES).find(|i| !self.names.values().any(|n| n.0 == account && n.1 == *i)).ok_or("There is no room for another hero.")?;
        self.save(account, slot, t, true).map_err(|_| "The server could not write it down.")?;
        self.names.insert(id, (account.into(), slot));
        self.players.entry(account.into()).or_default().heroes += 1;
        Ok(slot)
    }
    /// Writes a hero down: at once, when somebody waits to hear that it is done, and otherwise as soon as it can be.
    pub fn save(&self, account: &str, slot: u8, t: &str, at_once: bool) -> Result<(), String> {
        let v = row(account, slot, t).ok_or("that is no hero")?;
        let w = v.clone();
        if at_once {
            if let Err(e) = self.ask(move |d| d.base.run(HERO, &w)) {
                self.tell(&self.line(account, &v[3].text()), move |d| d.base.run(HERO, &v).map(|_| ()));
                return Err(e);
            }
        } else {
            self.tell(&self.line(account, &v[3].text()), move |d| d.base.run(HERO, &v).map(|_| ()));
        }
        Ok(())
    }
    pub fn drop_hero(&mut self, account: &str, slot: u8) {
        let Some(id) = self.names.iter().find(|n| n.1.0 == account && n.1.1 == slot).map(|n| n.0.clone()) else { return };
        self.names.remove(&id);
        if let Some(p) = self.players.get_mut(account) {
            p.heroes = p.heroes.saturating_sub(1);
        }
        self.tell(&self.line(account, &id), move |d| d.base.run("DELETE FROM $heroes WHERE id = ?", &[id.as_str().into()]).map(|_| ()));
    }
    /// Finds a hero by name: whose it is, in which place, and the hero.
    pub fn find(&self, name: &str) -> Option<(String, u8, Hero)> {
        let (who, slot) = self.names.get(&name.to_lowercase())?.clone();
        let t = self.heroes(&who).ok()?.remove(&slot)?;
        Some((who, slot, Hero::read(&t)?))
    }
    pub fn owner(&self, name: &str) -> Option<&(String, u8)> {
        self.names.get(&name.to_lowercase())
    }
    /// Gives a hero to somebody else.
    pub fn hand(&mut self, name: &str, to: &str) -> Result<(), String> {
        let id = name.to_lowercase();
        let (from, _) = self.names.get(&id).ok_or(format!("There is no hero called {name:?}."))?.clone();
        let slot = (0..HEROES).find(|i| !self.names.values().any(|n| n.0 == to && n.1 == *i)).ok_or("There is no room for another hero.")?;
        let v = [V::from(to), (slot as i64).into(), id.as_str().into()];
        self.ask(move |d| d.base.run("UPDATE $heroes SET account = ?, slot = ? WHERE id = ?", &v))?;
        self.names.insert(id, (to.into(), slot));
        if let Some(p) = self.players.get_mut(&from) {
            p.heroes = p.heroes.saturating_sub(1);
        }
        self.players.entry(to.into()).or_default().heroes += 1;
        Ok(())
    }
    // ---------- presets ----------
    pub fn presets(&self, account: &str) -> Result<Vec<Preset>, String> {
        let a = account.to_string();
        self.ask(move |d| Ok(d.base.rows("SELECT id, name, class, changed, look FROM $presets WHERE account = ?", &[a.as_str().into()])?.iter().map(|r| Preset { id: r[0].text(), name: r[1].text(), class: r[2].text(), changed: r[3].int() as u64, look: r[4].text() }).collect()))
    }
    pub fn keep_preset(&self, account: &str, p: &Preset) {
        self.shelve(account, &p.id, Some(p.clone()));
    }
    pub fn forget_preset(&self, account: &str, id: &str) {
        self.shelve(account, id, None);
    }
    /// A whole shelf can come at once, and a disk takes its time over every single thing it is told. Whatever has come
    /// before the writing thread gets there is written down together, and only the last of what was said about each.
    fn shelve(&self, account: &str, id: &str, p: Option<Preset>) {
        let mut l = self.shelved.lock().unwrap();
        let first = l.is_empty();
        l.insert((account.into(), id.into()), p);
        // the one who came first has asked for it to be done already
        if !first {
            return;
        }
        let (all, taken) = (self.shelved.clone(), OnceLock::new());
        self.tell("Presets", move |d| {
            // the same ones again if it has to be tried again
            let l: &Shelved = taken.get_or_init(|| std::mem::take(&mut *all.lock().unwrap()));
            d.base.together(|b| l.iter().try_for_each(|((account, id), p)| match p {
                Some(p) => b.run("REPLACE INTO $presets (account, id, name, class, changed, look) VALUES (?, ?, ?, ?, ?, ?)", &[account.as_str().into(), id.as_str().into(), p.name.as_str().into(), p.class.as_str().into(), (p.changed as i64).into(), p.look.as_str().into()]).map(|_| ()),
                None => b.run("DELETE FROM $presets WHERE account = ? AND id = ?", &[account.as_str().into(), id.as_str().into()]).map(|_| ()),
            }))
        });
    }

    // ---------- those who are no more ----------
    pub fn bury(&self, account: &str, name: &str, level: u16, class: &str, how: &str) {
        let v: Vec<V> = vec![name.into(), account.into(), (level as i64).into(), class.into(), how.into(), (now() as i64).into()];
        self.tell(&self.line(account, name), move |d| d.base.run("INSERT INTO $fallen (name, account, level, class, how, day) VALUES (?, ?, ?, ?, ?, ?)", &v).map(|_| ()));
    }

    // ---------- everything else ----------
    pub fn settings(&self) -> Result<Vec<(String, String)>, String> {
        self.ask(|d| Ok(d.base.rows("SELECT name, value FROM $settings", &[])?.iter().map(|r| (r[0].text(), r[1].text())).collect()))
    }
    pub fn setting(&self, k: &str, v: &str) {
        let v: Vec<V> = vec![k.into(), v.into()];
        self.tell("A setting", move |d| d.base.run("REPLACE INTO $settings (name, value) VALUES (?, ?)", &v).map(|_| ()));
    }
    pub fn world(&self) -> Result<String, String> {
        self.ask(|d| Ok(d.world.iter().map(|(k, v)| format!("{k} {v}\n")).collect()))
    }
    /// Writes down whatever in the world has changed since the last time.
    pub fn write_world(&self, t: &str) {
        let new = lines(t);
        self.tell("The world", move |d| {
            let gone: Vec<&String> = d.world.keys().filter(|k| !new.contains_key(*k)).collect();
            let changed: Vec<(&String, &String)> = new.iter().filter(|(k, v)| d.world.get(*k) != Some(*v)).collect();
            if gone.is_empty() && changed.is_empty() {
                return Ok(());
            }
            d.base.together(|b| {
                gone.iter().try_for_each(|k| b.run("DELETE FROM $world WHERE name = ?", &[k.as_str().into()]).map(|_| ()))?;
                changed.iter().try_for_each(|(k, v)| b.run("REPLACE INTO $world (name, value) VALUES (?, ?)", &[k.as_str().into(), v.as_str().into()]).map(|_| ()))
            })?;
            d.world = new.clone();
            Ok(())
        });
    }
}

/// Writes a file that only whoever runs the server can read.
pub fn own(p: &Path, t: &str) -> std::io::Result<()> {
    let mut o = std::fs::OpenOptions::new();
    o.create(true).write(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(p)?;
    #[cfg(unix)]
    f.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    std::io::Write::write_all(&mut f, t.as_bytes())
}
/// Before there was a database everything lay in files. They are read once and put aside.
fn old_files(b: &mut Base, dir: &Path) -> Result<(), String> {
    let read = |n: &str| std::fs::read_to_string(dir.join(n)).unwrap_or_default();
    let names = ["accounts", "world.txt", "fallen.txt", "banned.txt"];
    if !names.iter().any(|n| dir.join(n).exists()) || !b.rows("SELECT name FROM $world LIMIT 1", &[])?.is_empty() || !b.rows("SELECT id FROM $heroes LIMIT 1", &[])?.is_empty() {
        return Ok(());
    }
    let mut n = 0;
    b.together(|b| {
        for d in std::fs::read_dir(dir.join("accounts")).into_iter().flatten().flatten() {
            let Some(who) = d.file_name().to_str().and_then(unhex).and_then(|b| String::from_utf8(b).ok()) else { continue };
            // those accounts were only this server's. Whoever runs it can hand the heroes to the right one at GLic
            let account = format!("old:{who}");
            b.run("REPLACE INTO $players (account, tag, address, first_seen, last_seen) VALUES (?, ?, '', 0, 0)", &[account.as_str().into(), format!("{who} (before GLic)").as_str().into()])?;
            for i in 0..HEROES {
                if let Some(v) = std::fs::read_to_string(d.path().join(format!("hero{i}.txt"))).ok().and_then(|t| row(&account, i, &t)) {
                    b.run(HERO, &v)?;
                    n += 1;
                }
            }
        }
        for (k, v) in lines(&read("world.txt")) {
            b.run("REPLACE INTO $world (name, value) VALUES (?, ?)", &[k.as_str().into(), v.as_str().into()])?;
        }
        for l in read("fallen.txt").lines() {
            if let [name, level, class, how] = l.split('\t').collect::<Vec<_>>()[..] {
                b.run("INSERT INTO $fallen (name, account, level, class, how, day) VALUES (?, '', ?, ?, ?, 0)", &[name.into(), level.parse::<i64>().unwrap_or(1).into(), class.into(), how.into()])?;
            }
        }
        for l in read("banned.txt").lines().map(str::trim).filter(|l| l.parse::<std::net::IpAddr>().is_ok()) {
            b.run("REPLACE INTO $banned (who, since) VALUES (?, 0)", &[l.into()])?;
        }
        Ok(())
    })?;
    let aside: PathBuf = dir.join("before-database");
    let _ = std::fs::create_dir_all(&aside);
    names.iter().for_each(|n| { let _ = std::fs::rename(dir.join(n), aside.join(n)); });
    log(&format!("The old files are in the database now, with {}. They themselves lie in {}", if n == 1 { "one hero".into() } else { format!("{n} heroes") }, aside.display()));
    if n > 0 {
        log("Write move HERO GAMERTAG to give an old hero to whoever it belongs to at GLic");
    }
    Ok(())
}
#[cfg(test)]
pub fn scratch(n: &str) -> PathBuf {
    use std::sync::atomic::AtomicU32;
    static N: AtomicU32 = AtomicU32::new(0);
    let d = std::env::temp_dir().join(format!("eldoria-{n}-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
#[cfg(test)]
mod tests {
    use super::*;
    fn hero(n: &str) -> String {
        format!("eldoria 11\nname {n}\n# gold 5\n= cls mage\n")
    }
    /// The same for both kinds of database.
    fn all(url: &str, d: &Path) {
        let mut s = Store::open(url, d).unwrap();
        s.greet("acc-1", "Åsa", "10.0.0.1");
        assert_eq!(s.make("acc-1", &hero("Mira")), Ok(0));
        assert!(s.make("acc-2", &hero("mira")).is_err(), "the name is taken");
        assert!(s.make("acc-2", &hero("")).is_err() && s.make("acc-2", "hello").is_err());
        assert_eq!((s.make("acc-1", &hero("Åke")), s.make("acc-2", &hero("Kai"))), (Ok(1), Ok(0)));
        s.save("acc-1", 0, &(hero("Mira") + "= note 😀 'x' ? $heroes\n"), false).unwrap();
        s.save("acc-1", 1, &hero("Åke").replace("gold 5", "gold 7"), true).unwrap();
        s.setting("motd", "Hej å");
        s.setting("motd", "Hej ö");
        s.ban("acc-9", true);
        s.ban("10.0.0.9", true);
        s.ban("acc-9", false);
        s.write_world("clock 0.5\nday 3\n# stock.a.b 4\n# stock.a.c 1\n= lot.x.name The Crooked Spoon\n");
        s.write_world("clock 0.6\nday 3\n# stock.a.b 5\n= lot.x.name The Crooked Spoon\n");
        s.bury("acc-1", "Bo", 3, "mage", "a goose");
        let one = Preset { id: "0123456789abcdef".into(), name: "Åsa".into(), class: "mage".into(), changed: 7, look: "body 1 2\nface 😀 'x' ? $heroes\n".into() };
        s.keep_preset("acc-1", &one);
        s.keep_preset("acc-1", &Preset { id: "0000000000000001".into(), ..one.clone() });
        s.keep_preset("acc-2", &Preset { name: "hers".into(), ..one.clone() });
        s.keep_preset("acc-1", &Preset { changed: i64::MAX as u64, ..one.clone() });
        s.forget_preset("acc-1", "0000000000000001");
        assert!(s.settle());
        drop(s);
        let mut s = Store::open(url, d).unwrap();
        assert_eq!(s.world().unwrap(), "# stock.a.b 5\n= lot.x.name The Crooked Spoon\nclock 0.6\nday 3\n");
        assert_eq!(s.presets("acc-1"), Ok(vec![Preset { changed: i64::MAX as u64, ..one.clone() }]));
        assert_eq!(s.presets("acc-2"), Ok(vec![Preset { name: "hers".into(), ..one }]));
        let h = s.heroes("acc-1").unwrap();
        assert!(h[&0].contains("😀 'x' ? $heroes") && h[&1].contains("gold 7") && h.len() == 2);
        assert_eq!((s.settings().unwrap(), s.banned("10.0.0.9"), s.banned("acc-9")), (vec![("motd".into(), "Hej ö".into())], true, false));
        assert_eq!((s.account("åsa"), s.player("acc-1").unwrap().heroes), (Some("acc-1".into()), 2));
        assert_eq!(s.find("MIRA").unwrap().2.name, "Mira");
        s.hand("mira", "acc-2").unwrap();
        assert!(s.heroes("acc-2").unwrap().len() == 2 && s.owner("Mira").unwrap() == &("acc-2".to_string(), 1));
        s.drop_hero("acc-1", 1);
        assert!(s.heroes("acc-1").unwrap().is_empty() && s.make("acc-3", &hero("Åke")).is_ok());
    }
    #[test]
    fn everything_comes_back_from_a_file() {
        let d = scratch("store");
        all("sqlite:eldoria.db", &d);
        assert!(d.join("eldoria.db").is_file());
    }
    /// Runs when there is a MySQL or a MariaDB to try it on.
    #[test]
    fn everything_comes_back_from_a_database_far_away() {
        let Ok(url) = std::env::var("ELDORIA_TEST_DB") else { return };
        let d = scratch("far");
        let mut b = Base::open(&url, &d).unwrap();
        for t in ["settings", "players", "heroes", "presets", "fallen", "banned", "world"] {
            b.run(&format!("DELETE FROM ${t}"), &[]).unwrap();
        }
        all(&url, &d);
    }
    #[test]
    fn old_files_are_taken_in_once() {
        let d = scratch("old");
        std::fs::create_dir_all(d.join("accounts/616e6e61")).unwrap();
        std::fs::write(d.join("accounts/616e6e61/hero2.txt"), hero("Mira")).unwrap();
        std::fs::write(d.join("world.txt"), "clock 0.5\nday 9\n# pact 1\n").unwrap();
        std::fs::write(d.join("fallen.txt"), "Bo\t3\tMage\ta goose\n").unwrap();
        let mut s = Store::open("sqlite:eldoria.db", &d).unwrap();
        assert!(s.world().unwrap().contains("day 9") && s.owner("mira").unwrap().0 == "old:anna" && s.player("old:anna").unwrap().heroes == 1);
        assert!(!d.join("world.txt").exists() && d.join("before-database/accounts").exists());
        s.greet("acc-1", "Anna", "");
        s.hand("Mira", "acc-1").unwrap();
        drop(s);
        assert_eq!(Store::open("sqlite:eldoria.db", &d).unwrap().heroes("acc-1").unwrap().len(), 1);
    }
}
