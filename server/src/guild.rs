//! What the server has to do with GLic: it has a name and a key of its own there, hands in the tickets of those who
//! come, and tells once a minute who is here.

use crate::config::Config;
use p256::ecdsa::{signature::Signer, Signature, SigningKey};
use p256::pkcs8::DecodePrivateKey;
use std::path::Path;
use wire::glic::{self, Trouble};
use wire::json::Json;
use wire::secret::b64;

pub const IDENTITY: &str = "server-identity.json";
pub const KEY: &str = "server-private.pem";

pub struct Guild {
    /// Where GLic is.
    pub home: String,
    /// What this server is called there, and which game it is for.
    pub id: String,
    pub product: String,
    /// What people call it, if that stands in the identity.
    pub called: String,
    key: SigningKey,
}
/// Somebody GLic has vouched for.
#[derive(Clone, Debug, PartialEq)]
pub struct Guest {
    pub account: String,
    /// Nothing when GLic did not say it.
    pub tag: Option<String>,
    pub receipt: String,
    /// Something that whoever runs the server should know.
    pub odd: Option<String>,
}
fn signer(pem: &str) -> Option<SigningKey> {
    let pem = pem.trim().trim_start_matches('\u{feff}');
    SigningKey::from_pkcs8_pem(pem).ok().or_else(|| p256::SecretKey::from_sec1_pem(pem).ok().map(SigningKey::from))
}
impl Guild {
    /// Reads who the server is. Without that nobody can be let in.
    pub fn load(c: &Config) -> Result<Guild, String> {
        let read = |n: &str| std::fs::read_to_string(c.dir.join(n)).map_err(|_| format!("{} is missing. Make the server at GLic, in /admin under Servrar, and put {IDENTITY} and {KEY} in {}", n, shown(&c.dir)));
        let j = Json::read(read(IDENTITY)?.trim_start_matches('\u{feff}')).ok_or(format!("{IDENTITY} makes no sense"))?;
        let key = signer(&read(KEY)?).ok_or(format!("{KEY} holds no key for ES256"))?;
        let or = |said: &str, l: &[&str], else_: &str| if said.is_empty() { j.word(l).unwrap_or_else(|| else_.into()) } else { said.into() };
        let id = j.word(&["serverId", "id"]).ok_or(format!("{IDENTITY} does not say what the server is called"))?;
        let called = j.word(&["name", "serverName", "displayName"]).map_or(String::new(), |n| wire::clean(&n, 40));
        Ok(Guild { home: glic::tidy(&or(&c.glic, &["authApiUrl", "glicUrl", "authUrl"], glic::HOME)), id, product: or(&c.product, &["productId", "product"], glic::PRODUCT), called, key })
    }
    fn sign(&self, t: &str) -> String {
        let s: Signature = self.key.sign(t.as_bytes());
        b64(&s.to_bytes())
    }
    /// Hands in a ticket. It takes as long as GLic does to answer.
    pub fn redeem(&self, ticket: &str, nonce: &str) -> Result<Guest, Trouble> {
        let j = glic::redeem(&self.home, &self.id, ticket, nonce, &self.product, &|t| self.sign(t))?;
        let receipt = j.word(&["sessionReceipt", "receipt"]).unwrap_or_default();
        let told = glic::key(&self.home).map_err(|e| e.text).and_then(|k| glic::receipt(&receipt, &k, &self.id, nonce, &self.product));
        let odd = told.as_ref().err().map(|e| format!("GLic let them in, but {e}"));
        let inside = told.ok().or_else(|| glic::peek(&receipt)).unwrap_or(Json::Null);
        let (a, b) = (glic::who(&j), glic::who(&inside));
        let account = a.0.or(b.0).ok_or(Trouble { code: String::new(), http: 0, text: "GLic did not say who that was.".into() })?;
        // written as .NET writes a Guid, since that is what is signed in the heartbeat
        Ok(Guest { account: wire::clean(&account, 90).to_lowercase(), tag: a.1.or(b.1), receipt, odd })
    }
    /// What GLic calls this server today. It only says so of official servers that it sees from the internet.
    pub fn listed(&self) -> Option<String> {
        let l = glic::servers(&self.home, &self.product).ok()?;
        l.into_iter().find(|s| s.id == self.id && s.name != s.id).map(|s| s.name)
    }
    /// Tells GLic who is here, and where here is.
    pub fn beat(&self, accounts: &[String], port: u16, host: &str) -> Result<glic::Beat, String> {
        glic::beat(&self.home, &self.id, accounts, port, host, &|t| self.sign(t)).map_err(|e| e.text)
    }
}
/// What it means to whoever runs the server how GLic sees it.
pub fn seen(how: &str, port: u16) -> Option<String> {
    Some(match how {
        "public" => "GLic sees this server from the internet. If it is an official one, everybody finds it in the game's list".into(),
        "public_unreachable" => format!("GLic cannot get through to port {port} from the internet, so the server is not in the game's list. Open the port in the router and the firewall"),
        "local" => "GLic sees this server on a private network, so it is not in the game's list. Those on the same network write its address instead".into(),
        _ => return None,
    })
}
fn shown(d: &Path) -> String {
    std::fs::canonicalize(d).unwrap_or(d.into()).display().to_string().trim_start_matches(r"\\?\").to_string()
}
