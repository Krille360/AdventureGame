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
    /// Where `server.txt`, `world.txt` and the accounts lie.
    pub dir: PathBuf,
}
impl Default for Config {
    fn default() -> Config {
        Config { name: "Eldoria".into(), motd: "Welcome to Eldoria.".into(), address: "0.0.0.0".into(), port: wire::PORT, password: String::new(), players: 16, pvp: false, newcomers: true, dir: ".".into() }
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
            "players" => self.players = v.parse().ok().filter(|n| (1..=64).contains(n)).ok_or_else(bad)?,
            "pvp" | "newcomers" => {
                let on = match v {
                    "" | "on" | "yes" | "true" | "1" => true,
                    "off" | "no" | "false" | "0" => false,
                    _ => return Err(bad()),
                };
                if k == "pvp" { self.pvp = on } else { self.newcomers = on }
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
    pub fn text(&self) -> String {
        format!(
            "# The settings of an Eldoria server. They are read when it starts.\nname {}\nmotd {}\naddress {}\nport {}\n# what one has to know to be let in; nothing lets everybody in\npassword {}\nplayers {}\n# whether players can hurt each other everywhere; duels are always possible\npvp {}\n# whether somebody without an account can make one\nnewcomers {}\n",
            self.name, self.motd, self.address, self.port, self.password, self.players, if self.pvp { "on" } else { "off" }, if self.newcomers { "on" } else { "off" }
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
