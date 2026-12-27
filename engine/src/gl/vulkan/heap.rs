//! Room on the graphics card. The driver only hands out a few thousand pieces of memory, so large ones are taken and
//! shared out here.

/// Which places are free in something of a certain size.
pub struct Room {
    /// Where each free stretch begins and how long it is, in order, and never two that touch.
    free: Vec<(u64, u64)>,
    size: u64,
}
impl Room {
    pub fn new(size: u64) -> Room {
        Room { free: vec![(0, size)], size }
    }
    /// The first place with room for `len`. `align` is a power of two.
    pub fn take(&mut self, len: u64, align: u64) -> Option<u64> {
        for i in 0..self.free.len() {
            let (at, n) = self.free[i];
            let from = at.next_multiple_of(align);
            if from + len > at + n {
                continue;
            }
            let after = (from + len, at + n - from - len);
            match (from > at, after.1 > 0) {
                (true, true) => {
                    self.free[i] = (at, from - at);
                    self.free.insert(i + 1, after);
                }
                (true, false) => self.free[i] = (at, from - at),
                (false, true) => self.free[i] = after,
                (false, false) => {
                    self.free.remove(i);
                }
            }
            return Some(from);
        }
        None
    }
    pub fn give(&mut self, at: u64, len: u64) {
        let i = self.free.partition_point(|f| f.0 < at);
        let joins_next = self.free.get(i).is_some_and(|f| at + len == f.0);
        let joins_last = i > 0 && self.free[i - 1].0 + self.free[i - 1].1 == at;
        match (joins_last, joins_next) {
            (true, true) => {
                let n = self.free.remove(i).1;
                self.free[i - 1].1 += len + n;
            }
            (true, false) => self.free[i - 1].1 += len,
            (false, true) => self.free[i] = (at, len + self.free[i].1),
            (false, false) => self.free.insert(i, (at, len)),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.free == [(0, self.size)]
    }
}

#[test]
fn room_is_shared_out_and_comes_back_whole() {
    let mut m = Room::new(1000);
    let mut r = crate::Rng::new(3);
    let mut held: Vec<(u64, u64)> = Vec::new();
    for i in 0..4000 {
        if r.f() < 0.55 {
            let len = 1 + (r.f() * 90.0) as u64;
            if let Some(at) = m.take(len, 16) {
                assert!(at % 16 == 0 && at + len <= 1000);
                assert!(held.iter().all(|h| at + len <= h.0 || h.0 + h.1 <= at), "two in the same place after {i}");
                held.push((at, len));
            }
        } else if !held.is_empty() {
            let (at, len) = held.swap_remove((r.f() * held.len() as f32) as usize % held.len());
            m.give(at, len);
        }
        assert!(m.free.windows(2).all(|w| w[0].0 + w[0].1 < w[1].0));
    }
    held.drain(..).for_each(|(at, len)| m.give(at, len));
    assert!(m.is_empty());
}
