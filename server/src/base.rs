//! The database: a file of SQLite beside the server, or a MySQL or MariaDB somewhere. Both are spoken to in the few
//! words of SQL they have in common.

use mysql::prelude::Queryable;
use std::path::Path;
use std::time::Duration;

/// What stands in a field.
#[derive(Clone, Debug, PartialEq)]
pub enum V {
    None,
    Int(i64),
    Text(String),
}
impl V {
    pub fn int(&self) -> i64 {
        match self { V::Int(n) => *n, V::Text(t) => t.parse().unwrap_or(0), V::None => 0 }
    }
    pub fn text(&self) -> String {
        match self { V::Text(t) => t.clone(), V::Int(n) => n.to_string(), V::None => String::new() }
    }
}
impl From<&str> for V {
    fn from(t: &str) -> V {
        V::Text(t.into())
    }
}
impl From<i64> for V {
    fn from(n: i64) -> V {
        V::Int(n)
    }
}
pub enum Base {
    Lite(rusqlite::Connection),
    My(Box<mysql::Conn>, mysql::Opts),
}
const TABLES: [&str; 7] = [
    "settings (name VARCHAR(64) NOT NULL PRIMARY KEY, value TEXT NOT NULL)",
    // everybody who has been here, by the number their account has at GLic
    "players (account VARCHAR(100) NOT NULL PRIMARY KEY, tag VARCHAR(100) NOT NULL, address VARCHAR(64) NOT NULL, first_seen BIGINT NOT NULL, last_seen BIGINT NOT NULL)",
    // `id` is the name in small letters, since no two heroes are called the same. The hero is written as in a saved game
    "heroes (id VARCHAR(80) NOT NULL PRIMARY KEY, account VARCHAR(100) NOT NULL, slot INTEGER NOT NULL, name VARCHAR(80) NOT NULL, class VARCHAR(40) NOT NULL, level INTEGER NOT NULL, saved BIGINT NOT NULL, hero LONGTEXT NOT NULL)",
    // how somebody looks, kept to make heroes after. One without a look has been thrown away: see `eldoria::shelf`
    "presets (account VARCHAR(100) NOT NULL, id CHAR(16) NOT NULL, name VARCHAR(80) NOT NULL, class VARCHAR(40) NOT NULL, changed BIGINT NOT NULL, look TEXT NOT NULL, PRIMARY KEY (account, id))",
    "fallen (name VARCHAR(80) NOT NULL, account VARCHAR(100) NOT NULL, level INTEGER NOT NULL, class VARCHAR(40) NOT NULL, how VARCHAR(200) NOT NULL, day BIGINT NOT NULL)",
    "banned (who VARCHAR(100) NOT NULL PRIMARY KEY, since BIGINT NOT NULL)",
    // the hour, the shops, the quest board and everything else that is the same for all
    "world (name VARCHAR(180) NOT NULL PRIMARY KEY, value LONGTEXT NOT NULL)",
];
/// So that they can live among others in one database.
pub const START: &str = "eldoria_";

/// Where the database is, without the password to it.
pub fn shown(url: &str) -> String {
    match (url.split_once("://"), url.rsplit_once('@')) {
        (Some((k, _)), Some((_, at))) => format!("{k}://{at}"),
        _ => url.into(),
    }
}
impl Base {
    /// `sqlite:FILE`, or `mysql://USER:PASSWORD@HOST:PORT/DATABASE`. A file without a path lies in the server's folder.
    pub fn open(url: &str, dir: &Path) -> Result<Base, String> {
        let mut b = if let Some(rest) = url.strip_prefix("mysql://").or_else(|| url.strip_prefix("mariadb://")) {
            let o = mysql::Opts::from_url(&format!("mysql://{rest}")).map_err(|e| format!("The address of the database makes no sense: {e}"))?;
            let o: mysql::Opts = mysql::OptsBuilder::from_opts(o).tcp_connect_timeout(Some(Duration::from_secs(5))).read_timeout(Some(Duration::from_secs(15))).write_timeout(Some(Duration::from_secs(15))).into();
            if o.get_db_name().is_none() {
                return Err("The address of the database has to end with the name of a database, as in mysql://user:password@host/eldoria".into());
            }
            Base::My(Box::new(mysql::Conn::new(o.clone()).map_err(|e| format!("The database cannot be reached: {e}"))?), o)
        } else {
            let f = dir.join(url.strip_prefix("sqlite:").unwrap_or(url));
            let no = |e: rusqlite::Error| format!("{} cannot be used: {e}", f.display());
            let c = rusqlite::Connection::open(&f).map_err(no)?;
            c.busy_timeout(Duration::from_secs(5)).map_err(no)?;
            // whatever is written is on the disk before anybody is told so, and a power cut takes nothing along
            c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;").map_err(no)?;
            #[cfg(unix)]
            if let Ok(m) = std::fs::metadata(&f) {
                use std::os::unix::fs::PermissionsExt;
                let mut p = m.permissions();
                p.set_mode(0o600);
                let _ = std::fs::set_permissions(&f, p);
            }
            Base::Lite(c)
        };
        let end = if matches!(b, Base::My(..)) { " ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_bin" } else { "" };
        for t in TABLES {
            b.run(&format!("CREATE TABLE IF NOT EXISTS {START}{t}{end}"), &[])?;
        }
        Ok(b)
    }
    /// Does something, and gives how many rows it touched. A `$` stands for the beginning of every table's name.
    pub fn run(&mut self, sql: &str, v: &[V]) -> Result<u64, String> {
        let sql = sql.replace('$', START);
        match self {
            Base::Lite(c) => c.prepare_cached(&sql).and_then(|mut s| s.execute(rusqlite::params_from_iter(v.iter().map(lite)))).map(|n| n as u64).map_err(|e| e.to_string()),
            Base::My(c, _) => c.exec_drop(&sql, my(v)).map(|_| c.affected_rows()).map_err(|e| e.to_string()),
        }
    }
    pub fn rows(&mut self, sql: &str, v: &[V]) -> Result<Vec<Vec<V>>, String> {
        let sql = sql.replace('$', START);
        match self {
            Base::Lite(c) => {
                let mut s = c.prepare_cached(&sql).map_err(|e| e.to_string())?;
                let n = s.column_count();
                let l = s.query_map(rusqlite::params_from_iter(v.iter().map(lite)), |r| (0..n).map(|i| Ok(match r.get_ref(i)? {
                    rusqlite::types::ValueRef::Integer(n) => V::Int(n),
                    rusqlite::types::ValueRef::Text(t) => V::Text(String::from_utf8_lossy(t).into_owned()),
                    _ => V::None,
                })).collect::<Result<Vec<V>, _>>()).map_err(|e| e.to_string())?;
                l.collect::<Result<_, _>>().map_err(|e| e.to_string())
            }
            Base::My(c, _) => {
                let l: Vec<mysql::Row> = c.exec(&sql, my(v)).map_err(|e| e.to_string())?;
                Ok(l.into_iter().map(|r| r.unwrap().into_iter().map(|v| match v {
                    mysql::Value::Int(n) => V::Int(n),
                    mysql::Value::UInt(n) => V::Int(n as i64),
                    mysql::Value::Bytes(b) => V::Text(String::from_utf8_lossy(&b).into_owned()),
                    _ => V::None,
                }).collect()).collect())
            }
        }
    }
    /// Several things at once: all of them happen, or none.
    pub fn together(&mut self, f: impl FnOnce(&mut Base) -> Result<(), String>) -> Result<(), String> {
        self.plain("BEGIN")?;
        let r = f(self).and_then(|_| self.plain("COMMIT"));
        if r.is_err() {
            let _ = self.plain("ROLLBACK");
        }
        r
    }
    fn plain(&mut self, sql: &str) -> Result<(), String> {
        match self {
            Base::Lite(c) => c.execute_batch(sql).map_err(|e| e.to_string()),
            Base::My(c, _) => c.query_drop(sql).map_err(|e| e.to_string()),
        }
    }
    /// Sees to it that somebody listens, after something has gone wrong.
    pub fn mend(&mut self) {
        if let Base::My(c, o) = self {
            if c.ping().is_err() {
                if let Ok(new) = mysql::Conn::new(o.clone()) {
                    **c = new;
                }
            }
        }
    }
}
fn lite(v: &V) -> rusqlite::types::Value {
    match v {
        V::None => rusqlite::types::Value::Null,
        V::Int(n) => (*n).into(),
        V::Text(t) => t.clone().into(),
    }
}
fn my(v: &[V]) -> mysql::Params {
    if v.is_empty() {
        return mysql::Params::Empty;
    }
    mysql::Params::Positional(v.iter().map(|v| match v {
        V::None => mysql::Value::NULL,
        V::Int(n) => (*n).into(),
        V::Text(t) => t.as_str().into(),
    }).collect())
}
