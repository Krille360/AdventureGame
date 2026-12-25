//! Numbers and words as bytes. Reading never trusts what it reads: anything odd gives nothing at all.

pub struct Reader<'a> {
    b: &'a [u8],
}
impl<'a> Reader<'a> {
    pub fn new(b: &'a [u8]) -> Reader<'a> {
        Reader { b }
    }
    pub fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.b.len() < n {
            return None;
        }
        let (a, b) = self.b.split_at(n);
        self.b = b;
        Some(a)
    }
    pub fn left(&self) -> usize {
        self.b.len()
    }
}
pub trait Wire: Sized {
    fn put(&self, o: &mut Vec<u8>);
    fn get(r: &mut Reader) -> Option<Self>;
}
macro_rules! whole {
    ($($t:ty),*) => { $(impl Wire for $t {
        fn put(&self, o: &mut Vec<u8>) { o.extend(self.to_le_bytes()); }
        fn get(r: &mut Reader) -> Option<Self> {
            Some(<$t>::from_le_bytes(r.take(std::mem::size_of::<$t>())?.try_into().ok()?))
        }
    })* };
}
whole!(u8, i8, u16, u32, u64);
macro_rules! real {
    ($($t:ty),*) => { $(impl Wire for $t {
        fn put(&self, o: &mut Vec<u8>) { o.extend(self.to_le_bytes()); }
        fn get(r: &mut Reader) -> Option<Self> {
            // infinities and numbers that are none would spread through a whole world
            Some(<$t>::from_le_bytes(r.take(std::mem::size_of::<$t>())?.try_into().ok()?)).filter(|v| v.is_finite())
        }
    })* };
}
real!(f32, f64);
impl Wire for bool {
    fn put(&self, o: &mut Vec<u8>) {
        o.push(*self as u8);
    }
    fn get(r: &mut Reader) -> Option<Self> {
        Some(u8::get(r)? != 0)
    }
}
impl Wire for String {
    fn put(&self, o: &mut Vec<u8>) {
        let mut n = self.len().min(u16::MAX as usize);
        while !self.is_char_boundary(n) {
            n -= 1;
        }
        (n as u16).put(o);
        o.extend(&self.as_bytes()[..n]);
    }
    fn get(r: &mut Reader) -> Option<Self> {
        let n = u16::get(r)? as usize;
        String::from_utf8(r.take(n)?.to_vec()).ok()
    }
}
impl<T: Wire> Wire for Vec<T> {
    fn put(&self, o: &mut Vec<u8>) {
        let n = self.len().min(u16::MAX as usize);
        (n as u16).put(o);
        self[..n].iter().for_each(|v| v.put(o));
    }
    fn get(r: &mut Reader) -> Option<Self> {
        let n = u16::get(r)? as usize;
        // everything takes at least one byte, so a short message cannot ask for a long list
        if n > r.left() {
            return None;
        }
        (0..n).map(|_| T::get(r)).collect()
    }
}
impl<const N: usize> Wire for [f32; N] {
    fn put(&self, o: &mut Vec<u8>) {
        self.iter().for_each(|v| v.put(o));
    }
    fn get(r: &mut Reader) -> Option<Self> {
        let mut a = [0.0; N];
        for v in &mut a {
            *v = f32::get(r)?;
        }
        Some(a)
    }
}
impl<A: Wire, B: Wire> Wire for (A, B) {
    fn put(&self, o: &mut Vec<u8>) {
        self.0.put(o);
        self.1.put(o);
    }
    fn get(r: &mut Reader) -> Option<Self> {
        Some((A::get(r)?, B::get(r)?))
    }
}
/// A bundle of values that travel together.
#[macro_export]
macro_rules! record {
    ($(#[$m:meta])* $n:ident { $($(#[$k:meta])* $f:ident: $t:ty),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Debug, PartialEq)]
        pub struct $n { $($(#[$k])* pub $f: $t),* }
        impl $crate::bytes::Wire for $n {
            fn put(&self, o: &mut Vec<u8>) { $(self.$f.put(o);)* }
            fn get(r: &mut $crate::bytes::Reader) -> Option<Self> { Some($n { $($f: <$t>::get(r)?),* }) }
        }
    };
}
/// One of several things that can be said, each with a number of its own.
#[macro_export]
macro_rules! message {
    ($(#[$m:meta])* $n:ident { $($(#[$k:meta])* $id:literal $v:ident { $($f:ident: $t:ty),* $(,)? })* }) => {
        $(#[$m])*
        #[derive(Clone, Debug, PartialEq)]
        pub enum $n { $($(#[$k])* $v { $($f: $t),* }),* }
        impl $crate::bytes::Wire for $n {
            fn put(&self, o: &mut Vec<u8>) {
                match self { $($n::$v { $($f),* } => { o.push($id); $($f.put(o);)* })* }
            }
            fn get(r: &mut $crate::bytes::Reader) -> Option<Self> {
                Some(match u8::get(r)? { $($id => $n::$v { $($f: <$t>::get(r)?),* },)* _ => return None })
            }
        }
    };
}
