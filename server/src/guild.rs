//! What the server has to do with GLic: it has a name and a key of its own there, hands in the tickets of those who
//! come, and tells once a minute who is here.

use crate::config::Config;
use p256::ecdsa::{signature::Signer, Signature, SigningKey};
use p256::pkcs8::DecodePrivateKey;
use std::net::{IpAddr, UdpSocket};
use std::path::Path;
use wire::glic::{self, Official, Trouble};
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
    /// What everybody sees of this server in the game's list today, if it is there: only official servers are that GLic
    /// sees from the internet.
    pub fn listed(&self) -> Result<Option<Official>, Trouble> {
        Ok(glic::servers(&self.home, &self.product)?.into_iter().find(|s| s.id == self.id))
    }
    /// Tells GLic who is here, and where here is.
    pub fn beat(&self, accounts: &[String], port: u16, host: &str) -> Result<glic::Beat, String> {
        glic::beat(&self.home, &self.id, accounts, port, host, &|t| self.sign(t)).map_err(|e| e.text)
    }
}
/// Whether an address can be reached from everywhere, by the rules GLic goes by.
pub fn public(ip: IpAddr) -> bool {
    // the third kind is shared by all who have the same provider
    let odd = matches!(ip, IpAddr::V4(i) if i.octets()[0] == 0 || i.octets()[0] == 100 && i.octets()[1] & 0xc0 == 64);
    !(odd || wire::web::near(ip) || ip.is_unspecified() || ip.is_multicast())
}
/// Where the server is, as far as it can tell when nobody has written it in `host`: what the panel it runs in says, where
/// GLic has seen it come from, or else what this computer is called on its own network. One that can be reached from
/// everywhere comes before one that cannot. `six` is whether it listens to addresses of the new kind.
pub fn standing(panel: &str, from: &str, six: bool) -> String {
    // nothing is sent: the system only says which way it would go
    let own = || UdpSocket::bind("0.0.0.0:0").and_then(|s| s.connect("192.0.2.1:9").and(s.local_addr())).ok().map(|a| a.ip());
    let l: Vec<IpAddr> = [panel.trim().parse().ok(), from.trim().parse().ok(), own()].into_iter().flatten().map(|i: IpAddr| i.to_canonical()).filter(|i| !i.is_unspecified() && (six || i.is_ipv4())).collect();
    l.iter().find(|i| public(**i)).or(l.first()).map_or("127.0.0.1".into(), |i| i.to_string())
}
/// What it means to whoever runs the server how GLic sees it. `at` is where the server has said that it is.
pub fn seen(how: &str, port: u16, at: &str) -> Option<String> {
    Some(match how {
        "public" => "GLic sees this server from the internet".into(),
        "public_unreachable" => format!("GLic cannot get through to port {port} at {at} from the internet, so the server is not in the game's list. Open the port in the router and the firewall"),
        "local" => format!("GLic was told that this server is at {at}. That is on a private network, so it is not in the game's list, and those on the same network write its address instead. If it can be reached from the internet, say where: set host ADDRESS:PORT"),
        _ => return None,
    })
}
/// What it means whether it is in the game's list, once GLic sees it from the internet.
pub fn shown_to_all(one: Option<&Official>) -> String {
    match one {
        Some(s) => format!("Everybody finds this server in the game's list, at {}", s.host),
        None => "GLic has not put this server in the game's list. Only official servers are there: see to it in GLic, in /admin under Servrar".into(),
    }
}
fn shown(d: &Path) -> String {
    std::fs::canonicalize(d).unwrap_or(d.into()).display().to_string().trim_start_matches(r"\\?\").to_string()
}
