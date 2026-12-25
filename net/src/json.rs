//! Just enough JSON to talk to GLic: read whatever comes, and write what one means.

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}
/// Nobody nests deeper than this with good intentions.
const DEEP: usize = 32;

struct Eye<'a> {
    t: &'a str,
    at: usize,
}
impl Eye<'_> {
    fn next(&mut self) -> Option<char> {
        let c = self.t[self.at..].chars().next()?;
        self.at += c.len_utf8();
        Some(c)
    }
    fn space(&mut self) {
        self.at += self.t[self.at..].len() - self.t[self.at..].trim_start_matches([' ', '\n', '\r', '\t']).len();
    }
    fn is(&mut self, w: &str) -> bool {
        let ok = self.t[self.at..].starts_with(w);
        self.at += if ok { w.len() } else { 0 };
        ok
    }
    fn hex(&mut self) -> Option<u32> {
        let v = u32::from_str_radix(self.t.get(self.at..self.at + 4)?, 16).ok()?;
        self.at += 4;
        Some(v)
    }
    fn text(&mut self) -> Option<String> {
        let mut o = String::new();
        loop {
            match self.next()? {
                '"' => return Some(o),
                '\\' => o.push(match self.next()? {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    'u' => {
                        let a = self.hex()?;
                        let c = if (0xd800..0xdc00).contains(&a) && self.is("\\u") { 0x10000 + ((a - 0xd800) << 10) + self.hex()?.checked_sub(0xdc00)? } else { a };
                        char::from_u32(c).unwrap_or('\u{fffd}')
                    }
                    c => c,
                }),
                c => o.push(c),
            }
        }
    }
    fn value(&mut self, deep: usize) -> Option<Json> {
        if deep > DEEP {
            return None;
        }
        self.space();
        if self.is("\"") {
            return self.text().map(Json::Text);
        }
        for (w, v) in [("null", Json::Null), ("true", Json::Bool(true)), ("false", Json::Bool(false))] {
            if self.is(w) {
                return Some(v);
            }
        }
        let (map, end) = if self.is("{") { (true, "}") } else if self.is("[") { (false, "]") } else {
            let rest = &self.t[self.at..];
            let n = rest.find(|c: char| !(c.is_ascii_digit() || "+-.eE".contains(c))).unwrap_or(rest.len());
            self.at += n;
            return rest[..n].parse::<f64>().ok().filter(|v| v.is_finite()).map(Json::Num);
        };
        let (mut m, mut l) = (Vec::new(), Vec::new());
        self.space();
        if !self.is(end) {
            loop {
                if map {
                    self.space();
                    let k = if self.is("\"") { self.text()? } else { return None };
                    self.space();
                    if !self.is(":") {
                        return None;
                    }
                    m.push((k, self.value(deep + 1)?));
                } else {
                    l.push(self.value(deep + 1)?);
                }
                self.space();
                if self.is(end) {
                    break;
                }
                if !self.is(",") {
                    return None;
                }
            }
        }
        Some(if map { Json::Map(m) } else { Json::List(l) })
    }
}
impl Json {
    pub fn read(t: &str) -> Option<Json> {
        let mut e = Eye { t, at: 0 };
        let v = e.value(0)?;
        e.space();
        (e.at == t.len()).then_some(v)
    }
    /// What stands under a name. Whether letters are large or small makes no difference.
    pub fn get(&self, k: &str) -> Option<&Json> {
        let Json::Map(m) = self else { return None };
        m.iter().find(|q| q.0 == k).or_else(|| m.iter().find(|q| q.0.eq_ignore_ascii_case(k))).map(|q| &q.1).filter(|v| **v != Json::Null)
    }
    /// The first of several names that there is, as a word.
    pub fn word(&self, l: &[&str]) -> Option<String> {
        l.iter().find_map(|k| match self.get(k)? {
            Json::Text(t) if !t.is_empty() => Some(t.clone()),
            Json::Num(n) => Some(n.to_string()),
            _ => None,
        })
    }
    pub fn num(&self, l: &[&str]) -> Option<f64> {
        l.iter().find_map(|k| match self.get(k)? {
            Json::Num(n) => Some(*n),
            Json::Text(t) => t.parse().ok(),
            _ => None,
        })
    }
    pub fn yes(&self, k: &str) -> bool {
        self.get(k) == Some(&Json::Bool(true))
    }
    pub fn list(&self) -> &[Json] {
        if let Json::List(l) = self { l } else { &[] }
    }
    pub fn map(l: &[(&str, Json)]) -> Json {
        Json::Map(l.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
    }
}
impl From<&str> for Json {
    fn from(t: &str) -> Json {
        Json::Text(t.into())
    }
}
/// A word as it is written in JSON, and safe in the middle of a page too.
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
impl std::fmt::Display for Json {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Json::Null => f.write_str("null"),
            Json::Bool(b) => write!(f, "{b}"),
            Json::Num(n) => write!(f, "{n}"),
            Json::Text(t) => f.write_str(&quote(t)),
            Json::List(l) => write!(f, "[{}]", l.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",")),
            Json::Map(m) => write!(f, "{{{}}}", m.iter().map(|(k, v)| format!("{}:{v}", quote(k))).collect::<Vec<_>>().join(",")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_written_can_be_read() {
        let j = Json::read(" { \"a\" : [1, -2.5e1, true, null], \"B\":{\"c\":\"å\\u00e5\\n\\\"\\ud83d\\ude00\"} } ").unwrap();
        assert_eq!(j.get("a").unwrap().list()[1], Json::Num(-25.0));
        assert_eq!(j.get("b").unwrap().word(&["x", "C"]).unwrap(), "åå\n\"😀");
        assert_eq!(Json::read(&j.to_string()), Some(j));
        for bad in ["", "{", "{\"a\"}", "[1,]", "nope", "\"a", "[1] 2", "1e999", "\"\\ud800\\u0001\"", &"[".repeat(500)] {
            assert_eq!(Json::read(bad), None, "{bad}");
        }
        assert_eq!(quote("a\"b\\<c>\n\u{1}å"), "\"a\\\"b\\\\\\u003cc>\\n\\u0001å\"");
    }
}
