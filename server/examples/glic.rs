//! A small GLic for trying things out at home: `cargo run -p eldoria-server --example glic -- PORT DIR`. It makes one
//! server, writes its identity in the folder and lets anybody make an account. Nothing is kept, and nothing is safe:
//! it is no more than what the game and the server need to hear.

use p256::ecdsa::signature::{Signer, Verifier};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use p256::pkcs8::{EncodePrivateKey, EncodePublicKey};
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex};
use wire::glic::{beating, now, redeeming};
use wire::json::Json;
use wire::secret::{b64, chance, hex, un64};

const SERVER: &str = "srv-test-1";
const PRODUCT: &str = "eldoria";
#[derive(Default)]
pub struct State {
    /// By e-mail: account, gamertag, password.
    accounts: HashMap<String, (String, String, String)>,
    pub refresh: HashMap<String, String>,
    tickets: HashMap<String, (String, String)>,
    used: HashSet<String>,
    /// Accounts without a licence, and what the last heartbeat said.
    pub unlicensed: HashSet<String>,
    pub beat: Vec<String>,
}
pub struct Glic {
    pub at: SocketAddr,
    pub state: Arc<Mutex<State>>,
}
fn new_key() -> SigningKey {
    loop {
        if let Ok(k) = SigningKey::from_slice(&chance()) {
            return k;
        }
    }
}
/// Opens it, and writes who the server is into a folder.
pub fn open(at: &str, dir: &Path, host: &str) -> Glic {
    let l = TcpListener::bind(at).unwrap();
    let at = l.local_addr().unwrap();
    let (mine, theirs) = (new_key(), new_key());
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("server-private.pem"), theirs.to_pkcs8_pem(Default::default()).unwrap().as_bytes()).unwrap();
    std::fs::write(dir.join("server-identity.json"), format!("{{\"serverId\":\"{SERVER}\",\"productId\":\"{PRODUCT}\",\"authApiUrl\":\"http://{at}\"}}")).unwrap();
    let state = Arc::new(Mutex::new(State::default()));
    let (s, host) = (state.clone(), host.to_string());
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            let _ = serve(c, &s, &mine, theirs.verifying_key(), &host);
        }
    });
    Glic { at, state }
}
fn token(k: &SigningKey, j: Json) -> String {
    let said = b64(j.to_string().as_bytes());
    let s: Signature = k.sign(said.as_bytes());
    format!("{said}.{}", b64(&s.to_bytes()))
}
fn no(code: u16, t: &str) -> (u16, Json) {
    (code, Json::map(&[("errorCode", t.into())]))
}
fn serve(mut c: TcpStream, s: &Mutex<State>, mine: &SigningKey, server: &VerifyingKey, host: &str) -> std::io::Result<()> {
    c.set_read_timeout(Some(std::time::Duration::from_secs(3)))?;
    let mut r = BufReader::new(c.try_clone()?);
    let (mut first, mut size, mut key) = (String::new(), 0, String::new());
    r.read_line(&mut first)?;
    loop {
        let mut l = String::new();
        if r.read_line(&mut l)? == 0 || l.trim().is_empty() {
            break;
        }
        let (k, v) = l.split_once(':').unwrap_or((&l, ""));
        match k.to_ascii_lowercase().as_str() {
            "content-length" => size = v.trim().parse().unwrap_or(0),
            "authorization" => key = v.trim().trim_start_matches("Bearer ").into(),
            _ => {}
        }
    }
    let mut b = vec![0; size];
    r.read_exact(&mut b)?;
    let j = Json::read(&String::from_utf8_lossy(&b)).unwrap_or(Json::Null);
    let w = |k: &str| j.word(&[k]).unwrap_or_default();
    let path = first.split(' ').nth(1).unwrap_or("").split('?').next().unwrap_or("").to_string();
    let mut s = s.lock().unwrap();
    // everything is put as in GLic.Shared, AuthModels.cs
    let session = |s: &mut State, email: &str| {
        let (account, tag, _) = s.accounts[email].clone();
        let refresh = b64(&chance());
        s.refresh.insert(refresh.clone(), email.into());
        let until = Json::Num((now() + 900) as f64);
        let access = token(mine, Json::map(&[("accountId", account.as_str().into()), ("displayName", tag.as_str().into()), ("entitlements", Json::List(vec![PRODUCT.into()])), ("issuedAtUnix", Json::Num(now() as f64)), ("expiresAtUnix", until.clone())]));
        Json::map(&[("accountId", account.as_str().into()), ("displayName", tag.as_str().into()), ("accessToken", access.as_str().into()), ("refreshToken", refresh.as_str().into()), ("expiresAtUnix", until), ("entitlements", Json::List(vec![PRODUCT.into()]))])
    };
    let me = wire::glic::peek(&key).filter(|j| token(mine, j.clone()) == key).and_then(|j| j.word(&["accountId"]));
    let right = |t: String, by: String| un64(&by).and_then(|b| Signature::from_slice(&b).ok()).is_some_and(|s| server.verify(t.as_bytes(), &s).is_ok());
    let (code, a) = match path.as_str() {
        "/v1/auth/jwks" => {
            let pem = mine.verifying_key().to_public_key_pem(Default::default()).unwrap();
            (200, Json::map(&[("keys", Json::List(vec![Json::map(&[("algorithm", "ES256".into()), ("publicKeyPem", pem.as_str().into())])]))]))
        }
        "/v1/auth/register" => {
            if s.accounts.contains_key(&w("email")) {
                no(409, "email_taken")
            } else if w("password").chars().count() < 8 {
                (400, Json::map(&[("message", "The password has to be at least 8 letters.".into())]))
            } else {
                let h = hex(&chance());
                let account = format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32]);
                s.accounts.insert(w("email"), (account.clone(), w("displayName"), w("password")));
                let v = session(&mut s, &w("email"));
                (200, Json::map(&[("accountId", account.as_str().into()), ("email", w("email").as_str().into()), ("displayName", w("displayName").as_str().into()), ("verificationRequired", Json::Bool(false)), ("message", "Welcome.".into()), ("session", v)]))
            }
        }
        "/v1/auth/login" => if s.accounts.get(&w("email")).is_some_and(|a| a.2 == w("password")) { (200, session(&mut s, &w("email"))) } else { no(401, "invalid_credentials") },
        "/v1/auth/refresh" => match s.refresh.remove(&w("refreshToken")) {
            Some(e) => (200, session(&mut s, &e)),
            None => no(401, "invalid_refresh_token"),
        },
        "/v1/auth/logout" => {
            s.refresh.remove(&w("refreshToken"));
            (200, Json::map(&[("ok", Json::Bool(true))]))
        }
        "/v1/servers/official" => (200, Json::List(vec![Json::map(&[("serverId", SERVER.into()), ("displayName", "Lightholm".into()), ("hostHint", host.into())])])),
        "/v1/tickets" => match me {
            Some(a) if w("serverId") == SERVER && (16..=64).contains(&w("clientNonce").len()) => {
                let t = token(mine, Json::map(&[("t", b64(&chance()).as_str().into())]));
                s.tickets.insert(t.clone(), (a, w("clientNonce")));
                (200, Json::map(&[("ticket", t.as_str().into())]))
            }
            Some(_) => no(400, "unknown_server"),
            None => no(401, "unauthorized"),
        },
        "/v1/tickets/redeem" => {
            let at = j.num(&["timestampUnix"]).unwrap_or(0.0) as u64;
            if at.abs_diff(now()) > 120 {
                no(400, "clock_skew")
            } else if !right(redeeming(SERVER, &w("ticket"), &w("clientNonce"), PRODUCT, at), w("serverSignature")) {
                no(400, "invalid_server_signature")
            } else if s.used.contains(&w("ticket")) {
                no(400, "ticket_used")
            } else {
                match s.tickets.get(&w("ticket")).cloned() {
                    Some((a, n)) if n == w("clientNonce") => {
                        s.used.insert(w("ticket"));
                        if s.unlicensed.contains(&a) {
                            (200, Json::map(&[("allowed", Json::Bool(false)), ("errorCode", "missing_license".into())]))
                        } else {
                            let tag = s.accounts.values().find(|v| v.0 == a).map(|v| v.1.clone()).unwrap_or_default();
                            let receipt = token(mine, Json::map(&[("accountId", a.as_str().into()), ("serverId", SERVER.into()), ("displayName", tag.as_str().into()), ("clientNonce", n.as_str().into()), ("ticketId", "t-1".into()), ("requiredEntitlement", PRODUCT.into()), ("issuedAtUnix", Json::Num(now() as f64)), ("expiresAtUnix", Json::Num((now() + 3600) as f64))]));
                            (200, Json::map(&[("allowed", Json::Bool(true)), ("accountId", a.as_str().into()), ("displayName", tag.as_str().into()), ("sessionReceipt", receipt.as_str().into())]))
                        }
                    }
                    _ => no(400, "invalid_ticket"),
                }
            }
        }
        "/v1/servers/heartbeat" => {
            let l: Vec<String> = j.get("accountIds").map_or(vec![], |l| l.list().iter().map(|a| if let Json::Text(t) = a { t.clone() } else { String::new() }).collect());
            if right(beating(SERVER, j.num(&["timestampUnix"]).unwrap_or(0.0) as u64, &l), w("serverSignature")) {
                let good = l.iter().filter(|a| !s.unlicensed.contains(*a)).map(|a| a.as_str().into()).collect();
                s.beat = l;
                (200, Json::map(&[("ok", Json::Bool(true)), ("licensedAccounts", Json::List(good))]))
            } else {
                no(400, "invalid_server_signature")
            }
        }
        _ => no(404, "not_found"),
    };
    let t = a.to_string();
    c.write_all(format!("HTTP/1.1 {code} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{t}", t.len()).as_bytes())
}
#[allow(dead_code)]
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [port, dir, ..] = &a[..] else { return eprintln!("glic PORT DIR [ADDRESS OF THE GAME SERVER]") };
    let g = open(&format!("127.0.0.1:{port}"), Path::new(dir), a.get(2).map_or("127.0.0.1:4747", |h| h));
    println!("A small GLic answers at http://{} and has written who the server is in {dir}", g.at);
    loop {
        std::thread::park();
    }
}
