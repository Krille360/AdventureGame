//! Fingerprints, chance, and bytes written as letters.

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];
pub type Key = [u8; 32];

#[derive(Clone)]
struct Sha {
    h: [u32; 8],
    b: [u8; 64],
    n: usize,
    all: u64,
}
impl Sha {
    fn new() -> Sha {
        Sha { h: [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19], b: [0; 64], n: 0, all: 0 }
    }
    fn stir(&mut self) {
        let mut w = [0u32; 64];
        for (i, c) in self.b.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
        }
        for i in 16..64 {
            let a = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let b = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(a).wrapping_add(w[i - 7]).wrapping_add(b);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.h;
        for i in 0..64 {
            let s = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let t = h.wrapping_add(s).wrapping_add((e & f) ^ (!e & g)).wrapping_add(K[i]).wrapping_add(w[i]);
            let s = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let u = s.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t), c, b, a, t.wrapping_add(u));
        }
        for (x, y) in self.h.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *x = x.wrapping_add(y);
        }
    }
    fn add(mut self, t: &[u8]) -> Sha {
        self.all += t.len() as u64;
        for c in t {
            self.b[self.n] = *c;
            self.n += 1;
            if self.n == 64 {
                self.stir();
                self.n = 0;
            }
        }
        self
    }
    fn end(mut self) -> Key {
        let bits = self.all * 8;
        self = self.add(&[0x80]);
        while self.n != 56 {
            self = self.add(&[0]);
        }
        self = self.add(&bits.to_be_bytes());
        let mut o = [0; 32];
        for (c, h) in o.chunks_exact_mut(4).zip(self.h) {
            c.copy_from_slice(&h.to_be_bytes());
        }
        o
    }
}
pub fn hash(t: &[u8]) -> Key {
    Sha::new().add(t).end()
}
/// A keyed hash, with the work that only depends on the key done once.
struct Mac(Sha, Sha);
impl Mac {
    fn new(key: &[u8]) -> Mac {
        let mut k = [0; 64];
        if key.len() > 64 { k[..32].copy_from_slice(&hash(key)) } else { k[..key.len()].copy_from_slice(key) }
        Mac(Sha::new().add(&k.map(|b| b ^ 0x36)), Sha::new().add(&k.map(|b| b ^ 0x5c)))
    }
    fn of(&self, t: &[u8]) -> Key {
        self.1.clone().add(&self.0.clone().add(t).end()).end()
    }
}
pub fn mac(key: &[u8], t: &[u8]) -> Key {
    Mac::new(key).of(t)
}
/// PBKDF2: turns a password into a key, slowly.
pub fn stretch(password: &str, salt: &[u8], rounds: u32) -> Key {
    let m = Mac::new(password.as_bytes());
    let mut u = m.of(&[salt, &1u32.to_be_bytes()].concat());
    let mut o = u;
    for _ in 1..rounds {
        u = m.of(&u);
        o.iter_mut().zip(u).for_each(|(a, b)| *a ^= b);
    }
    o
}
/// Compares without telling by its speed how much was right.
pub fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |o, (x, y)| o | (x ^ y)) == 0
}
/// Bytes nobody can foresee. The standard library has no other door to the system's own source of chance than the
/// keys it gives its hash tables, so those are what is stirred here.
pub fn chance() -> Key {
    use std::hash::{BuildHasher, Hasher};
    let mut t = Vec::new();
    for i in 0..4u64 {
        // every table made on a new thread has keys of its own, straight from the system
        let v = std::thread::spawn(move || {
            let mut h = std::collections::hash_map::RandomState::new().build_hasher();
            h.write_u64(i);
            h.finish()
        }).join().unwrap_or(0);
        t.extend(v.to_le_bytes());
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    t.extend(now.to_le_bytes());
    hash(&t)
}
pub fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}
pub fn unhex(t: &str) -> Option<Vec<u8>> {
    if !t.len().is_multiple_of(2) || !t.is_ascii() {
        return None;
    }
    (0..t.len()).step_by(2).map(|i| u8::from_str_radix(&t[i..i + 2], 16).ok()).collect()
}

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
/// Bytes as letters that can stand in an address: base64url, with nothing at the end.
pub fn b64(b: &[u8]) -> String {
    let mut o = String::new();
    for c in b.chunks(3) {
        let v = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        (0..=c.len()).for_each(|i| o.push(LETTERS[(v >> (18 - 6 * i) & 63) as usize] as char));
    }
    o
}
/// The other way round. The ordinary letters of base64 are understood too.
pub fn un64(t: &str) -> Option<Vec<u8>> {
    let mut o = Vec::new();
    let (mut v, mut n) = (0u32, 0);
    for c in t.trim_end_matches('=').bytes() {
        let c = match c { b'+' => b'-', b'/' => b'_', c => c };
        v = v << 6 | LETTERS.iter().position(|l| *l == c)? as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            o.push((v >> n) as u8);
        }
    }
    (n < 6).then_some(o)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_published_examples_come_out_right() {
        assert_eq!(hex(&hash(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(&hash(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(hex(&hash(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq")), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
        assert_eq!(hex(&hash(&[b'a'; 1_000_000])), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
        // RFC 4231, cases 2 and 6
        assert_eq!(hex(&mac(b"Jefe", b"what do ya want for nothing?")), "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
        assert_eq!(hex(&mac(&[0xaa; 131], b"Test Using Larger Than Block-Size Key - Hash Key First")), "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54");
        // RFC 7914
        assert_eq!(hex(&stretch("passwd", b"salt", 1)), "55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc");
    }
    #[test]
    fn letters_come_back() {
        assert_eq!(unhex(&hex(&[0, 255, 16])), Some(vec![0, 255, 16]));
        assert!(unhex("abc").is_none() && unhex("zz").is_none() && unhex("åå").is_none());
        for (a, b) in [("", ""), ("f", "Zg"), ("fo", "Zm8"), ("foo", "Zm9v"), ("foob", "Zm9vYg")] {
            assert_eq!((b64(a.as_bytes()).as_str(), un64(b)), (b, Some(a.as_bytes().to_vec())));
        }
        assert_eq!((b64(&[251, 255]), un64("+/8="), un64("a b"), un64("a")), ("-_8".into(), Some(vec![251, 255]), None, None));
    }
}
