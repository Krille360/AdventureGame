//! Whether a signature is GLic's: ES256, that is ECDSA on the curve P-256 with SHA-256. Here signatures are only
//! checked, with keys that anybody may know, so it does not matter that this takes its time.

use crate::secret::{hash, un64};
use std::cmp::Ordering;

/// A large number, the least part first.
type N = [u64; 4];
const fn n(h: [u64; 4]) -> N {
    [h[3], h[2], h[1], h[0]]
}
const P: N = n([0xffffffff00000001, 0x0000000000000000, 0x00000000ffffffff, 0xffffffffffffffff]);
const Q: N = n([0xffffffff00000000, 0xffffffffffffffff, 0xbce6faada7179e84, 0xf3b9cac2fc632551]);
const B: N = n([0x5ac635d8aa3a93e7, 0xb3ebbd55769886bc, 0x651d06b0cc53b0f6, 0x3bce3c3e27d2604b]);
const G: [N; 2] = [
    n([0x6b17d1f2e12c4247, 0xf8bce6e563a440f2, 0x77037d812deb33a0, 0xf4a13945d898c296]),
    n([0x4fe342e2fe1a7f9b, 0x8ee7eb4a7c0f9e16, 0x2bce33576b315ece, 0xcbb6406837bf51f5]),
];
const ONE: N = [1, 0, 0, 0];

fn cmp(a: &N, b: &N) -> Ordering {
    a.iter().rev().cmp(b.iter().rev())
}
fn plus(a: &N, b: &N) -> (N, bool) {
    let (mut o, mut c) = ([0; 4], false);
    for i in 0..4 {
        let (x, p) = a[i].overflowing_add(b[i]);
        let (x, q) = x.overflowing_add(c as u64);
        (o[i], c) = (x, p | q);
    }
    (o, c)
}
fn minus(a: &N, b: &N) -> (N, bool) {
    let (mut o, mut c) = ([0; 4], false);
    for i in 0..4 {
        let (x, p) = a[i].overflowing_sub(b[i]);
        let (x, q) = x.overflowing_sub(c as u64);
        (o[i], c) = (x, p | q);
    }
    (o, c)
}
fn add(a: &N, b: &N, m: &N) -> N {
    let (s, over) = plus(a, b);
    if over || cmp(&s, m) != Ordering::Less { minus(&s, m).0 } else { s }
}
fn sub(a: &N, b: &N, m: &N) -> N {
    let (s, under) = minus(a, b);
    if under { plus(&s, m).0 } else { s }
}
fn bit(a: &N, i: usize) -> bool {
    a[i / 64] >> (i % 64) & 1 == 1
}
fn mul(a: &N, b: &N, m: &N) -> N {
    let mut o = [0; 4];
    for i in (0..256).rev() {
        o = add(&o, &o, m);
        if bit(b, i) {
            o = add(&o, a, m);
        }
    }
    o
}
/// One divided by a number: raised to the largest power but one, which is the same thing.
fn inverse(a: &N, m: &N) -> N {
    let e = minus(m, &[2, 0, 0, 0]).0;
    let mut o = ONE;
    for i in (0..256).rev() {
        o = mul(&o, &o, m);
        if bit(&e, i) {
            o = mul(&o, a, m);
        }
    }
    o
}
/// A point on the curve, written with a third number so that nothing has to be divided. Nought there is nowhere.
type Point = [N; 3];
const NOWHERE: Point = [ONE, ONE, [0; 4]];

fn double(p: &Point) -> Point {
    let [x, y, z] = p;
    if *z == [0; 4] || *y == [0; 4] {
        return NOWHERE;
    }
    let (f, g) = (|a: &N, b: &N| mul(a, b, &P), |a: &N, b: &N| add(a, b, &P));
    let (zz, yy) = (f(z, z), f(y, y));
    let s = { let t = f(x, &yy); let t = g(&t, &t); g(&t, &t) };
    // three times (x - z²)(x + z²), since the curve has minus three in it
    let m = { let t = f(&sub(x, &zz, &P), &g(x, &zz)); g(&g(&t, &t), &t) };
    let x3 = sub(&f(&m, &m), &g(&s, &s), &P);
    let y4 = { let t = f(&yy, &yy); let t = g(&t, &t); let t = g(&t, &t); g(&t, &t) };
    let y3 = sub(&f(&m, &sub(&s, &x3, &P)), &y4, &P);
    let z3 = { let t = f(y, z); g(&t, &t) };
    [x3, y3, z3]
}
fn sum(p: &Point, q: &Point) -> Point {
    if p[2] == [0; 4] {
        return *q;
    }
    if q[2] == [0; 4] {
        return *p;
    }
    let f = |a: &N, b: &N| mul(a, b, &P);
    let (pp, qq) = (f(&p[2], &p[2]), f(&q[2], &q[2]));
    let (u1, u2) = (f(&p[0], &qq), f(&q[0], &pp));
    let (s1, s2) = (f(&p[1], &f(&qq, &q[2])), f(&q[1], &f(&pp, &p[2])));
    if u1 == u2 {
        return if s1 == s2 { double(p) } else { NOWHERE };
    }
    let (h, r) = (sub(&u2, &u1, &P), sub(&s2, &s1, &P));
    let hh = f(&h, &h);
    let (hhh, v) = (f(&hh, &h), f(&u1, &hh));
    let x = sub(&sub(&f(&r, &r), &hhh, &P), &add(&v, &v, &P), &P);
    let y = sub(&f(&r, &sub(&v, &x, &P)), &f(&s1, &hhh), &P);
    [x, y, f(&h, &f(&p[2], &q[2]))]
}
fn times(p: &Point, k: &N) -> Point {
    let mut o = NOWHERE;
    for i in (0..256).rev() {
        o = double(&o);
        if bit(k, i) {
            o = sum(&o, p);
        }
    }
    o
}
fn number(b: &[u8]) -> N {
    let w = |i: usize| u64::from_be_bytes(b[i..i + 8].try_into().unwrap());
    [w(24), w(16), w(8), w(0)]
}

/// A key anybody may know.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key([N; 2]);
impl Key {
    /// From its two numbers, if there is such a point on the curve.
    pub fn new(x: &[u8], y: &[u8]) -> Option<Key> {
        if x.len() != 32 || y.len() != 32 {
            return None;
        }
        let (x, y) = (number(x), number(y));
        let f = |a: &N, b: &N| mul(a, b, &P);
        let three = add(&add(&x, &x, &P), &x, &P);
        let right = add(&sub(&f(&f(&x, &x), &x), &three, &P), &B, &P);
        (cmp(&x, &P) == Ordering::Less && cmp(&y, &P) == Ordering::Less && f(&y, &y) == right).then_some(Key([x, y]))
    }
    /// From the lines of a `.pem` file. The two numbers stand at its end.
    pub fn pem(t: &str) -> Option<Key> {
        let b: String = t.lines().filter(|l| !l.starts_with("-----")).map(str::trim).collect();
        let b = un64(&b)?;
        let p = b.len().checked_sub(65)?;
        if b[p] != 4 { None } else { Key::new(&b[p + 1..p + 33], &b[p + 33..]) }
    }
    /// Whether this is the signature of that, made with the other half of this key. It is sixty-four bytes long.
    pub fn signed(&self, what: &[u8], by: &[u8]) -> bool {
        if by.len() != 64 {
            return false;
        }
        let (r, s) = (number(&by[..32]), number(&by[32..]));
        if [r, s].iter().any(|v| *v == [0; 4] || cmp(v, &Q) != Ordering::Less) {
            return false;
        }
        let e = number(&hash(what));
        let e = if cmp(&e, &Q) == Ordering::Less { e } else { minus(&e, &Q).0 };
        let w = inverse(&s, &Q);
        let p = sum(&times(&[G[0], G[1], ONE], &mul(&e, &w, &Q)), &times(&[self.0[0], self.0[1], ONE], &mul(&r, &w, &Q)));
        if p[2] == [0; 4] {
            return false;
        }
        let z = inverse(&p[2], &P);
        let x = mul(&p[0], &mul(&z, &z, &P), &P);
        let x = if cmp(&x, &Q) == Ordering::Less { x } else { minus(&x, &Q).0 };
        x == r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secret::unhex;
    #[test]
    fn signatures_from_the_book_are_right() {
        // RFC 6979, A.2.5, with SHA-256
        let h = |t: &str| unhex(t).unwrap();
        let k = Key::new(&h("60fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb6"), &h("7903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299")).unwrap();
        let s = h("efd48b2aacb6a8fd1140dd9cd45e81d69d2c877b56aaf991c34d0ea84eaf3716f7cb1c942d657c41d436c7a1b6e29f65f3e900dbb9aff4064dc4ab2f843acda8");
        assert!(k.signed(b"sample", &s));
        assert!(!k.signed(b"simple", &s));
        let t = h("f1abb023518351cd71d881567b1ea663ed3efcf6c5132b354f28d3b0b7d38367019f4113742a2b14bd25926b49c649155f267e60d3814b4c0cc84250e46f0083");
        assert!(k.signed(b"test", &t) && !k.signed(b"sample", &t));
        for i in [0, 20, 40, 63] {
            let mut s = s.clone();
            s[i] ^= 1;
            assert!(!k.signed(b"sample", &s));
        }
        assert!(!k.signed(b"sample", &[0; 64]) && !k.signed(b"sample", &[255; 64]) && !k.signed(b"sample", &s[..63]));
        // a point that is not on the curve is no key
        assert!(Key::new(&[1; 32], &[1; 32]).is_none());
    }
}
