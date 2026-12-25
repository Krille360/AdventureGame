//! What the one who runs the server has decided: first the file, then what stands on the command line.

use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub name: String,
    pub motd: String,
    pub address: String,
    pub port: u16,
    pub password: String,
    pub players: usize,
    pub pvp: bool,
    /// Whether somebody without an account can make one.
    pub newcomers: bool,
    /// Whether somebody whose game says what cannot be so is sent away, or only written about.
    pub strict: bool,
    /// Whether the log tells of everything the server did not agree with.
    pub loud: bool,
    /// How many days, as people outside count them, a shop waits for a tenant who does not come. 0 is for ever.
    pub lease: u32,
    /// Where the right version of the game can be found, for those who have another.
    pub download: String,
    /// Where the manager answers, or nothing when there is none.
    pub manager: String,
    /// Where `server.txt`, `world.txt` and the accounts lie.
    pub dir: PathBuf,
}
impl Default for Config {
    fn default() -> Config {
        Config { name: "Eldoria".into(), motd: "Welcome to Eldoria.".into(), address: "0.0.0.0".into(), port: wire::PORT, password: String::new(), players: 16, pvp: false, newcomers: true, strict: true, loud: false, lease: 14, download: String::new(), manager: "127.0.0.1:4748".into(), dir: ".".into() }
    }
}
pub const HELP: &str = "\
eldoria-server [options]

  --port N          the port to listen on (4747)
  --address A       the address to listen on (0.0.0.0, or :: for IPv6)
  --name TEXT       what the server is called
  --motd TEXT       a greeting to everybody who arrives
  --password TEXT   what one has to know to be let in (nothing)
  --players N       how many there is room for, 1 to 64 (16)
  --pvp             players can hurt each other everywhere (off)
  --newcomers on|off  whether new accounts can be made (on)
  --strict on|off   whether games that cheat are sent away, or only written about (on)
  --loud on|off     whether the log tells of everything that did not add up (off)
  --lease DAYS      how long a rented shop waits for a tenant who does not come, 0 for ever (14)
  --download TEXT   where to find the right version, for those who have another
  --manager A:PORT  where the manager answers, or off (127.0.0.1:4748)
  --dir PATH        where server.txt, world.txt and all heroes are kept (here)

The same names without the dashes work in server.txt, one on each line:
  name My server
  pvp on
";
impl Config {
    fn set(&mut self, k: &str, v: &str) -> Result<(), String> {
        let bad = || format!("{k}: {v:?} will not do");
        match k {
            "name" => self.name = wire::clean(v, 40),
            "motd" => self.motd = wire::clean(v, wire::LINE),
            "address" => self.address = v.into(),
            "port" => self.port = v.parse().map_err(|_| bad())?,
            "password" => self.password = v.into(),
            "download" => self.download = wire::clean(v, wire::LINE),
            "manager" => self.manager = if matches!(v, "off" | "no" | "") { String::new() } else if v.contains(':') { v.into() } else { format!("127.0.0.1:{}", v.parse::<u16>().map_err(|_| bad())?) },
            "lease" => self.lease = v.parse().map_err(|_| bad())?,
            "players" => self.players = v.parse().ok().filter(|n| (1..=64).contains(n)).ok_or_else(bad)?,
            "pvp" | "newcomers" | "strict" | "loud" => {
                let on = match v {
                    "" | "on" | "yes" | "true" | "1" => true,
                    "off" | "no" | "false" | "0" => false,
                    _ => return Err(bad()),
                };
                match k {
                    "pvp" => self.pvp = on,
                    "newcomers" => self.newcomers = on,
                    "strict" => self.strict = on,
                    _ => self.loud = on,
                }
            }
            _ => return Err(format!("nobody here knows what {k:?} means")),
        }
        Ok(())
    }
    /// Reads the file's lines. Lines that begin with # are remarks.
    pub fn file(&mut self, t: &str) -> Result<(), String> {
        for l in t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let (k, v) = l.split_once(char::is_whitespace).unwrap_or((l, ""));
            self.set(k, v.trim()).map_err(|e| format!("server.txt: {e}"))?;
        }
        Ok(())
    }
    /// Changes one setting while the server runs, and writes them all down.
    pub fn change(&mut self, k: &str, v: &str) -> Result<(), String> {
        self.set(k, v)?;
        std::fs::write(self.dir.join("server.txt"), self.text()).map_err(|e| format!("server.txt could not be written: {e}"))
    }
    /// What to add when somebody has the wrong version.
    pub fn where_to(&self) -> String {
        if self.download.is_empty() { " Get the same version as everybody else here.".into() } else { format!(" Get the right one here: {}", self.download) }
    }
    pub fn text(&self) -> String {
        let on = |b: bool| if b { "on" } else { "off" };
        format!(
            "# The settings of an Eldoria server. They are read when it starts.\nname {}\nmotd {}\naddress {}\nport {}\n# what one has to know to be let in; nothing lets everybody in\npassword {}\nplayers {}\n# whether players can hurt each other everywhere; duels are always possible\npvp {}\n# whether somebody without an account can make one\nnewcomers {}\n# whether games that say what cannot be so are sent away, or only written about\nstrict {}\n# whether the log tells of everything that did not add up\nloud {}\n# days a rented shop waits for a tenant who does not come, 0 for ever\nlease {}\n# where the right version of the game can be found, for those who have another\ndownload {}\n# where the manager answers, or off\nmanager {}\n",
            self.name, self.motd, self.address, self.port, self.password, self.players, on(self.pvp), on(self.newcomers), on(self.strict), on(self.loud), self.lease, self.download, if self.manager.is_empty() { "off" } else { &self.manager }
        )
    }
    pub fn read(args: &[String]) -> Result<Config, String> {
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
        match std::fs::read_to_string(&f) {
            Ok(t) => c.file(&t)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                // so that there is something to change
                std::fs::write(&f, c.text()).map_err(|e| format!("{}: {e}", f.display()))?;
            }
            Err(e) => return Err(format!("{}: {e}", f.display())),
        }
        for (k, v) in l {
            c.set(k, v)?;
        }
        Ok(c)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_file_comes_back_as_it_was() {
        let c = Config { name: "Mitt rike".into(), password: "två ord".into(), players: 5, pvp: true, newcomers: false, port: 9000, ..Default::default() };
        let mut d = Config::default();
        d.file(&c.text()).unwrap();
        assert_eq!(c, d);
        assert!(d.file("players 900").is_err());
        assert!(d.file("colour blue").is_err());
    }
}
