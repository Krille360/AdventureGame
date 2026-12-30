//! What the one who runs the server has decided. The settings lie in the database and are changed in the manager.
//! Where the database is stands in `server.txt`, and what is written on the command line comes before both.

use crate::store::Store;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// What somebody here has decided that the server is called. Empty for what GLic calls it.
    pub name: String,
    /// What GLic calls it, once that is known. It is not a setting.
    pub called: String,
    pub motd: String,
    pub address: String,
    pub port: u16,
    pub password: String,
    pub players: usize,
    pub pvp: bool,
    pub wild: bool,
    /// Whether somebody who has never been here before is let in.
    pub newcomers: bool,
    /// Whether somebody whose game says what cannot be so is sent away, or only written about.
    pub strict: bool,
    /// Whether the log tells of everything the server did not agree with.
    pub loud: bool,
    /// Whether players hear each other's voices, and whether the people in the world hear what is said to them.
    pub voices: bool,
    pub ears: bool,
    /// How many days, as people outside count them, a shop waits for a tenant who does not come. 0 is for ever.
    pub lease: u32,
    /// Where the right version of the game can be found, for those who have another.
    pub download: String,
    /// Where the server is found from outside, if it has a name of its own there or cannot work it out.
    pub host: String,
    /// Where the manager answers, or nothing when there is none.
    pub manager: String,
    /// Where GLic is, and what the game is called there. Empty for what stands in the server's identity.
    pub glic: String,
    pub product: String,
    /// `sqlite:FILE` or `mysql://USER:PASSWORD@HOST/DATABASE`.
    pub database: String,
    /// Where `server.txt`, the identity and the file with the database lie.
    pub dir: PathBuf,
}
impl Default for Config {
    fn default() -> Config {
        Config { name: String::new(), called: String::new(), motd: "Welcome to Eldoria.".into(), address: "0.0.0.0".into(), port: wire::PORT, password: String::new(), players: 16, pvp: false, wild: true, newcomers: true, strict: true, loud: false, voices: true, ears: true, lease: 14, download: String::new(), host: String::new(), manager: "127.0.0.1:4748".into(), glic: String::new(), product: String::new(), database: "sqlite:eldoria.db".into(), dir: ".".into() }
    }
}
pub const HELP: &str = "\
eldoria-server [options]

  --dir PATH        where the server keeps its files (here)
  --database URL    sqlite:FILE, or mysql://USER:PASSWORD@HOST/DATABASE (sqlite:eldoria.db)
  --glic URL        where GLic is, if server-identity.json does not say it
  --product ID      what the game is called at GLic, if server-identity.json does not say it
  --port N          the port to listen on (4747)
  --host A:PORT     where players find the server, if it cannot work that out itself
  --address A       the address to listen on (0.0.0.0, or :: for IPv6)
  --name TEXT       what the server is called, if not what GLic calls it
  --motd TEXT       a greeting to everybody who arrives
  --password TEXT   what one has to know to be let in, besides having an account (nothing)
  --players N       how many there is room for, 1 to 64 (16)
  --pvp             players can hurt each other everywhere, in towns as well (off)
  --wild on|off     players can kill each other outside the towns (on)
  --newcomers on|off  whether those who have never been here are let in (on)
  --strict on|off   whether games that cheat are sent away, or only written about (on)
  --loud on|off     whether the log tells of everything that did not add up (off)
  --voices on|off   whether players can speak to each other (on)
  --ears on|off     whether the people in the world hear what is said to them, which takes 90 MB once somebody does (on)
  --lease DAYS      how long a rented shop waits for a tenant who does not come, 0 for ever (14)
  --download TEXT   where to find the right version, for those who have another
  --manager A:PORT  where the manager answers, or off (127.0.0.1:4748)

An option counts for this time only. Settings are changed for good in the manager,
and the database is chosen in server.txt.
";
const FILE: &str = "\
# Where everything is kept: accounts, heroes, the world and all other settings.
#   database sqlite:eldoria.db
#   database mysql://USER:PASSWORD@HOST:3306/DATABASE    also for MariaDB
";
/// What one thinks of when one hears yes and no.
fn on(b: bool) -> String {
    if b { "on" } else { "off" }.into()
}
impl Config {
    pub fn set(&mut self, k: &str, v: &str) -> Result<(), String> {
        let bad = || format!("{k}: {v:?} will not do");
        match k {
            "name" => self.name = wire::clean(v, 40),
            "motd" => self.motd = wire::clean(v, wire::LINE),
            "address" => self.address = v.into(),
            "port" => self.port = v.parse().map_err(|_| bad())?,
            "password" => self.password = v.into(),
            "download" => self.download = wire::clean(v, wire::LINE),
            "host" => self.host = wire::clean(v, 255),
            "manager" => self.manager = if matches!(v, "off" | "no" | "") { String::new() } else if v.contains(':') { v.into() } else { format!("127.0.0.1:{}", v.parse::<u16>().map_err(|_| bad())?) },
            "lease" => self.lease = v.parse().map_err(|_| bad())?,
            "players" => self.players = v.parse().ok().filter(|n| (1..=64).contains(n)).ok_or_else(bad)?,
            "glic" => self.glic = wire::glic::tidy(v),
            "product" => self.product = wire::clean(v, 100),
            "database" => self.database = v.into(),
            "pvp" | "wild" | "newcomers" | "strict" | "loud" | "voices" | "ears" => {
                let on = match v {
                    "" | "on" | "yes" | "true" | "1" => true,
                    "off" | "no" | "false" | "0" => false,
                    _ => return Err(bad()),
                };
                match k {
                    "pvp" => self.pvp = on,
                    "wild" => self.wild = on,
                    "newcomers" => self.newcomers = on,
                    "strict" => self.strict = on,
                    "voices" => self.voices = on,
                    "ears" => self.ears = on,
                    _ => self.loud = on,
                }
            }
            _ => return Err(format!("nobody here knows what {k:?} means")),
        }
        Ok(())
    }
    /// What the server is called: what somebody here has decided, or else what GLic calls it.
    pub fn title(&self) -> &str {
        [&self.name, &self.called].into_iter().find(|n| !n.is_empty()).map_or("Eldoria", |n| n)
    }
    /// Where players find the server, the way GLic is told: the port out there, which a router may have changed, and the
    /// address with that port. `found` is where the server is as far as it knows, when nobody has said it.
    pub fn outside(&self, found: &str) -> (u16, String) {
        let at = wire::place(if self.host.is_empty() { found } else { &self.host }, self.port);
        (at.rsplit_once(':').and_then(|(_, p)| p.parse().ok()).unwrap_or(self.port), at)
    }
    /// Everything that lies in the database, by name.
    pub fn all(&self) -> Vec<(&'static str, String)> {
        vec![
            ("name", self.name.clone()), ("motd", self.motd.clone()), ("address", self.address.clone()), ("port", self.port.to_string()), ("password", self.password.clone()),
            ("players", self.players.to_string()), ("pvp", on(self.pvp)), ("wild", on(self.wild)), ("newcomers", on(self.newcomers)), ("strict", on(self.strict)), ("loud", on(self.loud)), ("voices", on(self.voices)), ("ears", on(self.ears)), ("lease", self.lease.to_string()),
            ("download", self.download.clone()), ("host", self.host.clone()), ("manager", if self.manager.is_empty() { "off".into() } else { self.manager.clone() }), ("glic", self.glic.clone()), ("product", self.product.clone()),
        ]
    }
    /// What to add when somebody has the wrong version.
    pub fn where_to(&self) -> String {
        if self.download.is_empty() { " Start the game from the launcher to get the right one.".into() } else { format!(" Get the right one here: {}", self.download) }
    }
    /// Reads everything there is to read, and opens the database.
    pub fn read(args: &[String]) -> Result<(Config, Store), String> {
        let mut c = Config::default();
        let mut l: Vec<(&str, &str)> = Vec::new();
        let mut i = 0;
        while i < args.len() {
            let k = args[i].strip_prefix("--").ok_or_else(|| format!("{:?} is not an option", args[i]))?;
            i += 1;
            if k == "pvp" {
                l.push((k, "on"));
                continue;
            }
            let v = args.get(i).ok_or_else(|| format!("--{k} needs something after it"))?;
            i += 1;
            if k == "dir" { c.dir = v.into() } else { l.push((k, v)) }
        }
        std::fs::create_dir_all(&c.dir).map_err(|e| format!("{}: {e}", c.dir.display()))?;
        let f = c.dir.join("server.txt");
        // a password can stand in it, so it is nobody else's to read
        let write = |c: &Config| crate::store::own(&f, &format!("{FILE}database {}\n", c.database)).map_err(|e| format!("{}: {e}", f.display()));
        // everything but the database: from the time when all settings lay in the file
        let mut old: Vec<(String, String)> = Vec::new();
        match std::fs::read_to_string(&f) {
            Ok(t) => {
                for l in t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
                    let (k, v) = l.split_once(char::is_whitespace).unwrap_or((l, ""));
                    if k == "database" { c.set(k, v.trim())? } else { old.push((k.into(), v.trim().into())) }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => write(&c)?,
            Err(e) => return Err(format!("{}: {e}", f.display())),
        }
        let stands = c.database.clone();
        if let Some((_, v)) = l.iter().find(|l| l.0 == "database") {
            c.set("database", v)?;
        }
        let store = Store::open(&c.database, &c.dir)?;
        let kept = store.settings()?;
        if !old.is_empty() {
            for (k, v) in &old {
                Config::default().set(k, v).map_err(|e| format!("server.txt: {e}"))?;
                if !kept.iter().any(|q| q.0 == *k) {
                    store.setting(k, v);
                }
            }
            store.settle();
            write(&Config { database: stands, ..c.clone() })?;
        }
        for (k, v) in store.settings()? {
            // one of them may be from a newer server than this
            let _ = c.set(&k, &v);
        }
        for (k, v) in l {
            c.set(k, v)?;
        }
        Ok((c, store))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::scratch;
    #[test]
    fn settings_move_from_the_file_to_the_database() {
        let d = scratch("config");
        std::fs::write(d.join("server.txt"), "# old\nname Mitt rike\npassword två ord\nplayers 5\npvp on\n").unwrap();
        let args = |l: &[&str]| ["--dir", d.to_str().unwrap()].iter().chain(l).map(|s| s.to_string()).collect::<Vec<_>>();
        let (c, s) = Config::read(&args(&["--port", "9000", "--pvp"])).unwrap();
        assert_eq!((c.name.as_str(), c.password.as_str(), c.players, c.pvp, c.port), ("Mitt rike", "två ord", 5, true, 9000));
        assert!(std::fs::read_to_string(d.join("server.txt")).unwrap().ends_with("database sqlite:eldoria.db\n"));
        s.setting("players", "7");
        s.settle();
        drop(s);
        // what was said on the command line was for that time only
        let (c, _) = Config::read(&args(&[])).unwrap();
        assert_eq!((c.name.as_str(), c.players, c.port), ("Mitt rike", 7, wire::PORT));
        let mut e = Config::default();
        c.all().iter().for_each(|(k, v)| e.set(k, v).unwrap());
        assert_eq!(e, Config { dir: ".".into(), ..c });
        // GLic only has a say while nobody here has decided
        let mut c = Config::default();
        assert_eq!(c.title(), "Eldoria");
        c.called = "Lightholm".into();
        assert_eq!(c.title(), "Lightholm");
        c.set("name", "Mitt rike").unwrap();
        assert_eq!(c.title(), "Mitt rike");
        c.set("name", "").unwrap();
        assert_eq!(c.title(), "Lightholm");
        // the port that counts is the one players go to
        let at = |host: &str| Config { port: 25570, host: host.into(), ..Default::default() }.outside("203.0.113.9");
        assert_eq!((at(""), at("spel.example.se")), ((25570, "203.0.113.9:25570".into()), (25570, "spel.example.se:25570".into())));
        assert_eq!((at("spel.example.se:4747"), at("2001:db8::1")), ((4747, "spel.example.se:4747".into()), (25570, "[2001:db8::1]:25570".into())));
        assert!(Config::read(&args(&["--players", "900"])).is_err() && Config::read(&args(&["--colour", "blue"])).is_err());
    }
}
