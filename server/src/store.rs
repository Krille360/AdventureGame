//! What is kept on disk: accounts, their heroes, those who have fallen, and the world.
//!
//! ```text
//! accounts/616e6e61/account.txt    the name, and a lock that can check a password but not tell it
//! accounts/616e6e61/hero0.txt      a hero, in the same words as a saved game
//! banned.txt                       those who are not let in any more
//! fallen.txt                       those who are no more
//! world.txt                        the hour, the shops, the quest board
//! ```

use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::path::{Path, PathBuf};
use wire::secret::{hex, unhex};
use wire::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Account {
    pub salt: Vec<u8>,
    pub rounds: u32,
    /// Empty when the password has been taken away. Whoever makes the account anew has the heroes in it.
    pub lock: Vec<u8>,
}
pub struct Store {
    dir: PathBuf,
    /// Which account a hero belongs to, by name in small letters. No two heroes are called the same.
    names: HashMap<String, (String, u8)>,
}
/// To a new file first and all the way down to the disk, so that a power cut cannot take the old one along.
fn put(to: &Path, t: &str) -> std::io::Result<()> {
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = to.with_extension("new");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(t.as_bytes())?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, to)
}
/// The name in a hero's text, if it is a hero at all.
pub fn called(t: &str) -> Option<String> {
    let mut l = t.lines();
    l.next()?.strip_prefix("eldoria ")?.parse::<u32>().ok()?;
    let n = l.next()?.strip_prefix("name ")?;
    (!n.is_empty() && clean(n, NAME) == n).then(|| n.to_string())
}
impl Store {
    pub fn open(dir: &Path) -> Store {
        let mut s = Store { dir: dir.into(), names: HashMap::new() };
        for d in std::fs::read_dir(dir.join("accounts")).into_iter().flatten().flatten() {
            let Some(who) = d.file_name().to_str().and_then(unhex).and_then(|b| String::from_utf8(b).ok()) else { continue };
            for (slot, t) in s.heroes(&who) {
                if let Some(n) = called(&t) {
                    s.names.insert(n.to_lowercase(), (who.clone(), slot));
                }
            }
        }
        s
    }
    // names are written as numbers: some letters cannot stand in a file's name, and some systems mix up others
    fn home(&self, who: &str) -> PathBuf {
        self.dir.join("accounts").join(hex(who.as_bytes()))
    }
    fn hero(&self, who: &str, slot: u8) -> PathBuf {
        self.home(who).join(format!("hero{slot}.txt"))
    }
    pub fn account(&self, who: &str) -> Option<Account> {
        let t = std::fs::read_to_string(self.home(who).join("account.txt")).ok()?;
        let mut a = Account::default();
        for l in t.lines() {
            match l.split_once(' ').unwrap_or((l, "")) {
                ("salt", v) => a.salt = unhex(v)?,
                ("rounds", v) => a.rounds = v.parse().ok()?,
                ("lock", v) => a.lock = unhex(v)?,
                _ => {}
            }
        }
        Some(a)
    }
    pub fn write_account(&self, who: &str, a: &Account) -> std::io::Result<()> {
        put(&self.home(who).join("account.txt"), &format!("name {who}\nsalt {}\nrounds {}\nlock {}\n", hex(&a.salt), a.rounds, hex(&a.lock)))
    }
    pub fn heroes(&self, who: &str) -> BTreeMap<u8, String> {
        (0..HEROES).filter_map(|i| std::fs::read_to_string(self.hero(who, i)).ok().map(|t| (i, t))).collect()
    }
    /// A new hero. Gives the place, or why there can be none.
    pub fn make(&mut self, who: &str, t: &str) -> Result<u8, String> {
        let name = called(t).ok_or("That hero makes no sense.")?;
        if self.names.contains_key(&name.to_lowercase()) {
            return Err(format!("Somebody here is called {name} already."));
        }
        let slot = (0..HEROES).find(|i| !self.hero(who, *i).exists()).ok_or("There is no room for another hero.")?;
        self.save(who, slot, t).map_err(|_| "The server could not write it down.")?;
        self.names.insert(name.to_lowercase(), (who.into(), slot));
        Ok(slot)
    }
    pub fn save(&self, who: &str, slot: u8, t: &str) -> std::io::Result<()> {
        put(&self.hero(who, slot), t)
    }
    pub fn drop_hero(&mut self, who: &str, slot: u8) {
        let _ = std::fs::remove_file(self.hero(who, slot));
        self.names.retain(|_, v| !(v.0 == who && v.1 == slot));
    }
    pub fn bury(&self, line: &str) {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(self.dir.join("fallen.txt")) {
            let _ = writeln!(f, "{line}");
        }
    }
    /// Finds a hero by name: whose it is, in which place, and the hero.
    pub fn find(&self, name: &str) -> Option<(String, u8, lore::Hero)> {
        let (who, slot) = self.names.get(&name.to_lowercase())?.clone();
        let t = std::fs::read_to_string(self.hero(&who, slot)).ok()?;
        Some((who, slot, lore::Hero::read(&t)?))
    }
    /// Everybody who has an account here, and how many heroes they have.
    pub fn accounts(&self) -> Vec<(String, usize)> {
        let mut l: Vec<(String, usize)> = std::fs::read_dir(self.dir.join("accounts")).into_iter().flatten().flatten().filter_map(|d| unhex(d.file_name().to_str()?).and_then(|b| String::from_utf8(b).ok())).map(|w| { let n = (0..HEROES).filter(|i| self.hero(&w, *i).exists()).count(); (w, n) }).collect();
        l.sort();
        l
    }
    /// Accounts and addresses that are not let in any more.
    pub fn exiles(&self) -> Vec<String> {
        std::fs::read_to_string(self.dir.join("banned.txt")).unwrap_or_default().lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
    }
    pub fn banned(&self, who: &str) -> bool {
        self.exiles().iter().any(|l| l == who)
    }
    pub fn ban(&self, who: &str, on: bool) -> bool {
        let mut l = self.exiles();
        let was = l.iter().any(|q| q == who);
        l.retain(|q| q != who);
        if on {
            l.push(who.into());
        }
        was != on && put(&self.dir.join("banned.txt"), &(l.join("\n") + "\n")).is_ok()
    }
    pub fn world(&self) -> Option<String> {
        std::fs::read_to_string(self.dir.join("world.txt")).ok()
    }
    pub fn write_world(&self, t: &str) -> std::io::Result<()> {
        put(&self.dir.join("world.txt"), t)
    }
}
#[cfg(test)]
pub fn scratch(n: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let d = std::env::temp_dir().join(format!("eldoria-{n}-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heroes_are_kept_apart_and_come_back() {
        let d = scratch("store");
        let mut s = Store::open(&d);
        assert!(s.account("åsa/../x").is_none());
        let a = Account { salt: vec![1, 2], rounds: 9, lock: vec![7; 32] };
        s.write_account("åsa/../x", &a).unwrap();
        assert_eq!(s.make("åsa/../x", "eldoria 11\nname Mira\n# gold 5\n"), Ok(0));
        assert!(s.make("bo", "eldoria 11\nname mira\n").is_err(), "the name is taken");
        assert!(s.make("bo", "eldoria 11\nname \n").is_err() && s.make("bo", "hello").is_err());
        assert_eq!(s.make("bo", "eldoria 11\nname Kai\n"), Ok(0));
        let mut s = Store::open(&d);
        assert_eq!(s.account("åsa/../x"), Some(a));
        assert_eq!(s.heroes("åsa/../x").len(), 1);
        assert!(s.make("bo", "eldoria 11\nname MIRA\n").is_err(), "and still is after a rest");
        s.drop_hero("åsa/../x", 0);
        assert_eq!(s.make("bo", "eldoria 11\nname Mira\n"), Ok(1));
        // nothing was written outside the folder
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
    }
}
