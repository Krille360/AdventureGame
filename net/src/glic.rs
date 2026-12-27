//! GLic keeps everybody's accounts, for this game and for others. The game logs in there and nowhere else. To get into
//! a server it asks GLic for a ticket, which is good once, for that server and for a moment. The server hands the
//! ticket in, signed with its own key, and is told who has come.

use crate::curve::Key;
use crate::json::Json;
use crate::secret::{b64, chance, un64};
use crate::web::{ask, trusted, Reply};
use std::path::Path;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

/// Where GLic lives unless somebody says otherwise. The address and the product can be given when the game is built, and
/// a launcher says it when it starts the game, or in its `launcher-settings.json`.
pub const HOME: &str = match option_env!("GLIC_URL") { Some(u) if !u.is_empty() => u, _ => "https://glic.natverkstjanst.se" };
/// What this game is called there. It is not the name people know it by: GLic answers 404 to that one.
pub const PRODUCT: &str = match option_env!("GLIC_PRODUCT") { Some(p) if !p.is_empty() => p, _ => "adventuregame" };

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
/// What a launcher puts in the environment when it starts the game: where its GLic is, and what shows GLic who plays.
const WHERE: [&str; 2] = ["GLIC_AUTH_API_URL", "GLIC_AUTH_URL"];
const WHO: &str = "GLIC_ACCESS_TOKEN";
static HANDED: OnceLock<(Option<String>, Option<String>)> = OnceLock::new();
/// Takes what the launcher has handed over, and puts it where no program that the game starts gets to see it. Has to be
/// called before there is more than one thread.
pub fn take_over() {
    let took = |k: &str| std::env::var(k).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    HANDED.get_or_init(|| (WHERE.iter().find_map(|k| took(k)).map(|u| tidy(&u)).filter(|u| trusted(u)), took(WHO)));
    std::env::remove_var(WHO);
}
/// A launcher has started the game, or lies beside it, and has not said who plays.
pub fn silent() -> bool {
    let (at, who) = handed();
    who.is_none() && at.or_else(written).is_some()
}
/// What the launcher has handed over, in words, for whoever wonders why one has to log in.
pub fn handover() -> String {
    let (at, who) = handed();
    let at = match at.or_else(written) { Some(a) => format!("the launcher's GLic is {a}"), None => "no launcher has said where its GLic is".into() };
    format!("{at}, and {}", if who.is_some() { "it has said who plays".into() } else { format!("it has not said who plays: there was no {WHO}") })
}
/// The launcher's own GLic, as it stands in its settings beside the game.
fn written() -> Option<String> {
    launcher("authApiUrl").map(|u| tidy(&u)).filter(|u| trusted(u))
}
fn handed() -> (Option<String>, Option<String>) {
    HANDED.get().cloned().unwrap_or_default()
}
/// Where to log in: what the launcher that started the game says, or what was decided when it was built.
pub fn home() -> String {
    let said = std::env::var("ELDORIA_GLIC").ok().or_else(|| handed().0);
    tidy(&said.or_else(written).unwrap_or_else(|| HOME.into()))
}
/// Whoever is logged in in the launcher, if it has said so. What one GLic has given is for no other, so it has to say
/// which one that was.
pub fn from_launcher(home: &str) -> Option<Session> {
    let (at, token) = handed();
    // said when it started the game, or written in its settings
    at.or_else(written).filter(|a| a == home).and(token).and_then(|t| Session::handed(&t))
}
/// What the launcher has written about something in its own settings.
fn settled(d: &Path, what: &str) -> Option<String> {
    Json::read(std::fs::read_to_string(d.join("launcher-settings.json")).ok()?.trim_start_matches('\u{feff}'))?.word(&[what])
}
fn launcher(what: &str) -> Option<String> {
    std::env::current_exe().ok().and_then(|p| p.ancestors().skip(1).take(5).find_map(|d| settled(d, what)))
}
/// The server the launcher thinks one wants to go to, if it thinks anything.
pub fn favourite() -> Option<String> {
    launcher("defaultServerId")
}
pub fn tidy(url: &str) -> String {
    let u = url.trim().trim_end_matches('/');
    if u.contains("://") || u.is_empty() { u.into() } else { format!("https://{u}") }
}

/// What went wrong: GLic's own word for it, if it had one, and something to show.
#[derive(Clone, Debug, PartialEq)]
pub struct Trouble {
    pub code: String,
    /// The number of the answer, or nought when nobody answered or the answer itself was a no.
    pub http: u16,
    pub text: String,
}
impl Trouble {
    fn plain(t: impl Into<String>) -> Trouble {
        Trouble { code: String::new(), http: 0, text: t.into() }
    }
}
/// What GLic's words mean to somebody who plays.
pub fn explain(code: &str) -> Option<&'static str> {
    Some(match code {
        "invalid_credentials" | "invalid_login" => "That is not the right e-mail and password.",
        "email_not_verified" => "Confirm your e-mail address first. GLic has sent you a letter.",
        "account_banned" => "Your account is banned.",
        "missing_license" => "Your account has no licence for this game. Redeem a key in the launcher.",
        "email_taken" | "email_in_use" | "account_exists" => "There is an account with that e-mail address already. Log in instead.",
        "display_name_taken" => "Somebody has that gamertag already.",
        "ticket_used" | "invalid_ticket" | "ticket_mismatch" | "ticket_expired" => "Your ticket was not good any more. Try again.",
        "server_revoked" => "GLic does not vouch for this server any more.",
        "clock_skew" => "The server's clock is wrong. Tell whoever runs it.",
        "host_hint_required" => "GLic was not told where the server is.",
        "invalid_server_signature" | "server_key_in_use" | "unknown_server" => "GLic does not recognise this server. Tell whoever runs it.",
        _ => return None,
    })
}
/// The answer as JSON, or what was wrong.
pub fn answer(r: Reply) -> Result<Json, Trouble> {
    let j = Json::read(String::from_utf8_lossy(&r.body).trim_start_matches('\u{feff}')).unwrap_or(Json::Null);
    let code = j.word(&["errorCode", "code", "error"]).unwrap_or_default();
    if r.code / 100 == 2 {
        return Ok(j);
    }
    let told = j.word(&["message", "errorMessage", "detail", "title"]);
    let text = explain(&code).map(String::from).or(told).unwrap_or_else(|| match r.code {
        401 => "That is not the right e-mail and password.".into(),
        403 => "GLic does not allow that.".into(),
        404 => "GLic does not know of that.".into(),
        429 => "Too many tries. Wait a minute.".into(),
        c if code.is_empty() => format!("GLic has a problem of its own ({c})."),
        c => format!("GLic says no: {code} ({c})."),
    });
    Err(Trouble { code, http: r.code, text: crate::clean(&text, 300) })
}
fn call(way: &str, home: &str, path: &str, key: Option<&str>, body: Option<Json>) -> Result<(u16, Json), Trouble> {
    let r = ask(way, &format!("{home}{path}"), key, body.map(|b| b.to_string()).as_deref()).map_err(Trouble::plain)?;
    let c = r.code;
    answer(r).map(|j| (c, j))
}
/// What stands in a token, without asking who has signed it.
pub fn peek(token: &str) -> Option<Json> {
    let l: Vec<&str> = token.split('.').collect();
    // some have a head of their own before what they say
    Json::read(&String::from_utf8(un64(l[l.len().checked_sub(2)?])?).ok()?)
}
/// What stands in a token that was signed with a key.
pub fn verified(token: &str, key: &Key) -> Option<Json> {
    let (said, by) = token.rsplit_once('.')?;
    let by = un64(by)?;
    let raw = un64(said.rsplit('.').next()?)?;
    // the letters are signed, or what they stand for
    (key.signed(said.as_bytes(), &by) || key.signed(&raw, &by)).then(|| peek(token)).flatten()
}
/// The key GLic signs with.
pub fn key(home: &str) -> Result<Key, Trouble> {
    let j = call("GET", home, "/v1/auth/jwks", None, None)?.1;
    let one = |k: &Json| Key::new(&un64(&k.word(&["x"])?)?, &un64(&k.word(&["y"])?)?);
    let l = j.get("keys").map_or(&[][..], |k| k.list());
    let key = l.iter().chain([&j]).find_map(|k| one(k).or_else(|| Key::pem(&k.word(&["publicKeyPem", "publicKey", "pem"])?)));
    key.ok_or(Trouble::plain("GLic has shown no key."))
}

const TAG: [&str; 5] = ["displayName", "gamertag", "accountName", "userName", "name"];
const ID: [&str; 4] = ["accountId", "userId", "sub", "id"];
/// Who somebody is, wherever in an answer it stands.
pub fn who(j: &Json) -> (Option<String>, Option<String>) {
    let inner = ["account", "user", "profile"].iter().filter_map(|k| j.get(k));
    let l: Vec<&Json> = std::iter::once(j).chain(inner).collect();
    let id = l.iter().find_map(|j| j.word(&ID[..3])).or_else(|| l.iter().skip(1).find_map(|j| j.word(&ID)));
    (id, l.iter().find_map(|j| j.word(&TAG)).map(|t| crate::clean(&t, 40)).filter(|t| !t.is_empty()))
}

/// Somebody who is logged in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Session {
    /// Says who one is, for a while.
    pub access: String,
    /// Gets a new one when that while is over. It is good once. A launcher gives none: it needs its own.
    pub refresh: String,
    pub until: u64,
    pub tag: String,
}
impl Session {
    fn read(j: &Json) -> Option<Session> {
        let j = j.get("session").unwrap_or(j);
        let access = j.word(&["accessToken"])?;
        let inside = peek(&access).unwrap_or(Json::Null);
        let tag = who(j).1.or(who(&inside).1).unwrap_or_default();
        let until = j.num(&["expiresAtUnix"]).or_else(|| inside.num(&["expiresAtUnix", "exp"])).unwrap_or(now() as f64 + 300.0) as u64;
        Some(Session { access, refresh: j.word(&["refreshToken"]).unwrap_or_default(), until, tag })
    }
    /// What a launcher has handed over.
    pub fn handed(token: &str) -> Option<Session> {
        let j = peek(token)?;
        let (Some(_), Some(tag)) = who(&j) else { return None };
        Some(Session { access: token.into(), refresh: String::new(), until: j.num(&["expiresAtUnix", "exp"])? as u64, tag })
    }
    /// The number of the account, as far as it is known.
    pub fn account(&self) -> Option<String> {
        who(&peek(&self.access)?).0.map(|a| a.to_lowercase())
    }
    /// Whether it is good for a while yet.
    pub fn fresh(&self) -> bool {
        self.until > now() + 30
    }
}
const ODD: &str = "GLic answered in a way this game does not understand.";
pub fn login(home: &str, email: &str, password: &str) -> Result<Session, Trouble> {
    let j = call("POST", home, "/v1/auth/login", None, Some(Json::map(&[("email", email.into()), ("password", password.into())])))?.1;
    Session::read(&j).ok_or(Trouble::plain(ODD))
}
/// Makes an account. Gives nothing when the e-mail address has to be confirmed first.
pub fn register(home: &str, email: &str, tag: &str, password: &str) -> Result<Option<Session>, Trouble> {
    let (code, j) = call("POST", home, "/v1/auth/register", None, Some(Json::map(&[("email", email.into()), ("displayName", tag.into()), ("password", password.into())])))?;
    if code == 202 {
        return Ok(None);
    }
    Ok(Session::read(&j))
}
/// Changes an old key for a new one. The old one is used up, whatever comes of it.
pub fn refresh(home: &str, old: &str) -> Result<Session, Trouble> {
    let j = call("POST", home, "/v1/auth/refresh", None, Some(Json::map(&[("refreshToken", old.into())])))?.1;
    Session::read(&j).ok_or(Trouble::plain(ODD))
}
pub fn logout(home: &str, refresh: &str) {
    let _ = call("POST", home, "/v1/auth/logout", None, Some(Json::map(&[("refreshToken", refresh.into())])));
}
/// A server GLic knows of.
#[derive(Clone, Debug, PartialEq)]
pub struct Official {
    pub id: String,
    pub name: String,
    pub host: String,
}
pub fn servers(home: &str, product: &str) -> Result<Vec<Official>, Trouble> {
    let j = call("GET", home, &format!("/v1/servers/official?product={}", escape(product)), None, None)?.1;
    // something else than a list is not the same as a list with nothing in it
    let Json::List(l) = j.get("servers").or_else(|| j.get("items")).unwrap_or(&j) else { return Err(Trouble::plain(ODD)) };
    Ok(l.iter().filter_map(official).take(100).collect())
}
fn official(s: &Json) -> Option<Official> {
    let (id, host) = (s.word(&["serverId", "id"])?, s.word(&["hostHint", "host", "address"])?);
    let name = s.word(&["displayName", "name"]).unwrap_or_else(|| id.clone());
    // the address may come without a port, and then the port stands beside it
    let port = s.num(&["gamePort"]).filter(|p| (1.0..=65535.0).contains(p)).map_or(crate::PORT, |p| p as u16);
    Some(Official { id: crate::clean(&id, 100), name: crate::clean(&name, 40), host: crate::place(&crate::clean(&host, 255), port) })
}
fn escape(t: &str) -> String {
    t.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
/// A few letters nobody can guess, for one ticket.
pub fn nonce() -> String {
    b64(&chance()[..24])
}
pub fn ticket(home: &str, access: &str, server: &str, nonce: &str) -> Result<String, Trouble> {
    let j = call("POST", home, "/v1/tickets", Some(access), Some(Json::map(&[("serverId", server.into()), ("clientNonce", nonce.into())])))?.1;
    j.word(&["ticket", "joinTicket", "token"]).ok_or(Trouble::plain(ODD))
}

/// What a receipt says, when it was made for this visit and is still good.
pub fn receipt(token: &str, key: &Key, server: &str, nonce: &str, product: &str) -> Result<Json, String> {
    let j = verified(token, key).ok_or("the receipt is not signed by GLic")?;
    let is = |k: &str, v: &str| j.word(&[k]).is_some_and(|w| w.eq_ignore_ascii_case(v));
    if !is("serverId", server) || j.word(&["clientNonce"]).as_deref() != Some(nonce) || !is("requiredEntitlement", product) {
        return Err("the receipt is for something else".into());
    }
    if j.num(&["expiresAtUnix"]).is_none_or(|t| (t as u64) < now()) {
        return Err("the receipt is too old".into());
    }
    // an empty Guid is what .NET writes when there is nobody
    if who(&j).0.is_none_or(|a| a.chars().all(|c| c == '0' || c == '-')) {
        return Err("the receipt does not say who it is for".into());
    }
    Ok(j)
}

// ---------- what a server says ----------
/// What a server signs to hand in a ticket, letter for letter as GLic puts it together.
pub fn redeeming(server: &str, ticket: &str, nonce: &str, product: &str, at: u64) -> String {
    format!("{server}|{ticket}|{nonce}|{product}|{at}")
}
/// Hands in a ticket. Gives the whole answer when GLic lets them in.
pub fn redeem(home: &str, server: &str, ticket: &str, nonce: &str, product: &str, sign: &dyn Fn(&str) -> String) -> Result<Json, Trouble> {
    let at = now();
    let by = sign(&redeeming(server, ticket, nonce, product, at));
    let j = call("POST", home, "/v1/tickets/redeem", None, Some(Json::map(&[
        ("ticket", ticket.into()),
        ("serverId", server.into()),
        ("clientNonce", nonce.into()),
        ("requiredEntitlement", product.into()),
        ("timestampUnix", Json::Num(at as f64)),
        ("serverSignature", by.as_str().into()),
    ])))?.1;
    if j.yes("allowed") {
        return Ok(j);
    }
    let code = j.word(&["errorCode"]).unwrap_or_default();
    let text = explain(&code).map(String::from).or(j.word(&["message"])).unwrap_or_else(|| format!("GLic says no ({code})."));
    Err(Trouble { code, http: 0, text: crate::clean(&text, 300) })
}
/// What a server signs once a minute to say who is there, letter for letter as well.
pub fn beating(server: &str, at: u64, accounts: &[String]) -> String {
    format!("heartbeat|{server}|{at}|{}", accounts.join(","))
}
/// What GLic says to a heartbeat.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Beat {
    /// Those who may stay, if it says.
    pub stay: Option<Vec<String>>,
    /// How GLic sees the server: `public`, `public_unreachable`, `local` or `unknown`. Only the first is shown to all.
    pub seen: String,
    /// The address the server came from, if it says. The server may not know that itself.
    pub from: String,
}
/// Tells GLic who is there, and where the server can be found from outside: its port, and its address, which GLic goes by
/// when it decides whether to show the server to all.
pub fn beat(home: &str, server: &str, accounts: &[String], port: u16, host: &str, sign: &dyn Fn(&str) -> String) -> Result<Beat, Trouble> {
    let at = now();
    let by = sign(&beating(server, at, accounts));
    let l = [
        ("serverId", server.into()),
        ("timestampUnix", Json::Num(at as f64)),
        ("serverSignature", by.as_str().into()),
        ("accountIds", Json::List(accounts.iter().map(|a| a.as_str().into()).collect())),
        ("gamePort", Json::Num(port as f64)),
        ("hostHint", host.into()),
    ];
    let j = call("POST", home, "/v1/servers/heartbeat", None, Some(Json::map(&l)))?.1;
    if !j.yes("ok") {
        let code = j.word(&["errorCode"]).unwrap_or_default();
        let text = explain(&code).map(String::from).or(j.word(&["message"])).unwrap_or_else(|| format!("GLic did not take the heartbeat ({code})."));
        return Err(Trouble { text, http: 0, code });
    }
    let stay = j.get("licensedAccounts").map(|l| l.list().iter().filter_map(|a| if let Json::Text(t) = a { Some(t.to_lowercase()) } else { None }).collect());
    Ok(Beat { stay, seen: j.word(&["exposure"]).unwrap_or_default(), from: j.word(&["activeIp"]).unwrap_or_default() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn answers_are_understood_however_they_are_put() {
        let inside = b64(br#"{"accountId":"a-1","displayName":"Krille","exp":99}"#);
        let j = Json::read(&format!(r#"{{"session":{{"accessToken":"{inside}.x","refreshToken":"r","expiresAtUnix":4102444800}}}}"#)).unwrap();
        let s = Session::read(&j).unwrap();
        assert_eq!((s.tag.as_str(), s.refresh.as_str(), s.fresh()), ("Krille", "r", true));
        assert_eq!(who(&Json::read(r#"{"allowed":true,"account":{"id":"7","displayName":" A\nB "}}"#).unwrap()), (Some("7".into()), Some("A B".into())));
        let no = |c, t: &str| answer(Reply { code: c, body: t.into() }).unwrap_err();
        assert_eq!(no(401, r#"{"errorCode":"email_not_verified"}"#).code, "email_not_verified");
        assert!(no(400, r#"{"message":"Too short"}"#).text == "Too short" && no(500, "<html>").text.contains("500") && no(429, "").text.contains("Wait"));
        assert_eq!((tidy("glic.example.se/"), tidy("http://10.0.0.1:80/")), ("https://glic.example.se".into(), "http://10.0.0.1:80".into()));
        assert!((16..=64).contains(&nonce().len()) && nonce() != nonce());
    }
    /// As they stand in GLic's guide, and without what it says can be missing.
    #[test]
    fn a_server_is_found_at_the_port_it_has_outside() {
        let at = |t: &str| official(&Json::read(t).unwrap()).map(|s| (s.name, s.host));
        let is = |n: &str, h: &str| Some((n.to_string(), h.to_string()));
        assert_eq!(at(r#"{"id":"eu-1-a1b2c3","name":"Official EU #1","productId":"adventuregame","hostHint":"eu1.example.com:7777","isOfficial":true,"isPublic":true,"exposure":"public","gamePort":7777,"portReachable":true,"lastHeartbeatAt":"2026-12-25T15:30:00Z"}"#), is("Official EU #1", "eu1.example.com:7777"));
        assert_eq!(at(r#"{"id":"a","name":"A","hostHint":"eu1.example.com","gamePort":25570}"#), is("A", "eu1.example.com:25570"));
        assert_eq!(at(r#"{"id":"a","hostHint":"203.0.113.7","gamePort":null}"#), is("a", "203.0.113.7:4747"));
        // the way the real one has been seen to write it, without a port in the address
        assert_eq!(at(r#"{"id":"official-eu-2-229378","name":"Official EU #2","productId":"adventuregame","hostHint":"203.0.113.39","isOfficial":true,"isPublic":true,"exposure":"public","gamePort":4748,"portReachable":true,"lastHeartbeatAt":"2026-12-26T12:41:33.182079Z"}"#), is("Official EU #2", "203.0.113.39:4748"));
        assert_eq!(at(r#"{"id":"a","name":"A"}"#), None);
    }
    #[test]
    fn a_launcher_says_who_plays() {
        let t = |j: &str| format!("{}.x", b64(j.as_bytes()));
        let s = Session::handed(&t(r#"{"AccountId":"A-1","DisplayName":"Krille","Entitlements":["adventuregame"],"IssuedAtUnix":1,"ExpiresAtUnix":4102444800}"#)).unwrap();
        assert_eq!((s.tag.as_str(), s.refresh.as_str(), s.until, s.account().as_deref()), ("Krille", "", 4102444800, Some("a-1")));
        for bad in ["", "x", "a.b", &t("{}"), &t(r#"{"displayName":"Krille","expiresAtUnix":4102444800}"#), &t(r#"{"accountId":"a","expiresAtUnix":1}"#)] {
            assert_eq!(Session::handed(bad), None, "{bad}");
        }
    }
}
