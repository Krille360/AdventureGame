//! What a mouth does while somebody speaks. It goes by the letters of what is said, so that lips meet at an m and part
//! at an a, and rest where there is a comma. Somebody whose words nobody hears speaks in syllables all the same, and
//! whoever is heard through a microphone opens the mouth as much as there is to hear.

use ink::*;

/// How far the lips are apart, 0 to 1, and how wide the mouth is, 1 for as wide as it is painted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lips {
    pub open: f32,
    pub wide: f32,
}
const REST: Lips = Lips { open: 0.0, wide: 1.0 };
/// Letters in a second. People in books read somewhat slower than those who sell fish.
const PACE: f32 = 15.0;

#[derive(Default)]
pub struct Mouth {
    /// Until when a shape is held, in seconds from when they began.
    marks: Vec<(f32, Lips)>,
    next: usize,
    t: f32,
    /// Speaks without words for so long.
    murmur: f32,
    own: f32,
    /// What is heard of them, and how long that still counts.
    heard: Option<(Lips, f32)>,
    now: Option<Lips>,
}
/// What the lips do for a letter, and how long for. The ones before and after it round off the rest.
fn shape(c: char, after: char) -> (Lips, f32) {
    let l = |open, wide, long| (Lips { open, wide }, long);
    match c {
        'a' | 'å' | 'ä' => l(0.95, 1.0, 1.35),
        'e' => match after {
            // the e at the end of a word is not heard
            ' ' | '.' | ',' | '!' | '?' => l(0.20, 1.02, 0.5),
            _ => l(0.55, 1.12, 1.1),
        },
        'i' | 'y' => l(0.40, 1.16, 1.1),
        'o' | 'ö' => l(0.72, 0.70, 1.35),
        'u' => l(0.42, 0.62, 1.2),
        'w' | 'q' => l(0.24, 0.55, 0.9),
        'm' | 'b' | 'p' => l(0.0, 0.98, 1.15),
        'f' | 'v' => l(0.12, 1.02, 0.9),
        'r' => l(0.26, 0.84, 0.7),
        'l' | 'n' | 't' | 'd' => l(0.24, 1.04, 0.7),
        's' | 'z' | 'c' | 'x' | 'j' => l(0.16, 1.10, 0.8),
        'k' | 'g' | 'h' => l(0.30, 1.0, 0.6),
        ',' | ';' | ':' | '–' | '(' | ')' => (REST, 2.6),
        '.' | '!' | '?' | '…' => (REST, 4.4),
        ' ' => l(0.10, 1.0, 0.45),
        '0'..='9' => l(0.55, 1.0, 2.4),
        _ => l(0.0, 1.0, 0.0),
    }
}
impl Mouth {
    pub fn new(own: f32) -> Mouth {
        Mouth { own, ..Default::default() }
    }
    /// Says this, in no more than so many seconds.
    pub fn say(&mut self, text: &str, most: f32) {
        self.marks.clear();
        let l: Vec<char> = text.to_lowercase().chars().collect();
        let (mut t, mut last) = (0.0, '\0');
        for (i, c) in l.iter().enumerate() {
            let (s, long) = shape(*c, l.get(i + 1).copied().unwrap_or(' '));
            // two of the same are one that is held a little
            let long = if *c == last { long * 0.35 } else { long };
            last = *c;
            if long > 0.0 {
                t += long / PACE;
                self.marks.push((t, s));
            }
        }
        // nobody goes on moving their lips after the last word
        while self.marks.last().is_some_and(|m| m.1 == REST) {
            self.marks.pop();
        }
        let end = self.marks.last().map_or(0.0, |m| m.0);
        if end > most {
            self.marks.iter_mut().for_each(|m| m.0 *= most / end);
        }
        (self.t, self.next, self.murmur) = (0.0, 0, 0.0);
    }
    /// Speaks for a while, too far off for the words.
    pub fn murmur(&mut self, secs: f32) {
        self.marks.clear();
        (self.t, self.next, self.murmur) = (0.0, 0, secs);
    }
    /// Opens the mouth for a moment: for a bite, or for as much as is heard of them.
    pub fn part(&mut self, lips: Lips, secs: f32) {
        self.heard = Some((lips, secs));
    }
    pub fn hush(&mut self) {
        self.marks.clear();
        (self.murmur, self.heard) = (0.0, None);
    }
    pub fn speaks(&self) -> bool {
        self.murmur > 0.0 || self.next < self.marks.len() || self.heard.is_some()
    }
    /// How long until they have said it.
    pub fn left(&self) -> f32 {
        self.murmur.max(self.marks.last().map_or(0.0, |m| m.0 - self.t))
    }
    fn wants(&self) -> Lips {
        if let Some((l, _)) = self.heard {
            return l;
        }
        if let Some(m) = self.marks.get(self.next) {
            return m.1;
        }
        if self.murmur <= 0.0 {
            return REST;
        }
        // a handful of syllables, a breath, and so on: another tune for everybody
        let beat = self.t * 5.4 + self.own * 7.0;
        let r = |k: f32| ((beat.floor() * 12.9898 + self.own * 78.233 + k).sin() * 43758.547).rem_euclid(1.0);
        let word = ((beat.floor() / 7.0 + self.own).sin() * 4.0).rem_euclid(1.0);
        if word > 0.86 {
            return REST;
        }
        let u = beat.fract();
        Lips { open: (0.25 + 0.65 * r(0.0)) * (u * PI).sin().max(0.0).powf(0.7), wide: 0.66 + 0.46 * r(3.1) }
    }
    pub fn update(&mut self, dt: f32) {
        if self.now.is_none() && !self.speaks() {
            return;
        }
        self.t += dt;
        self.murmur -= dt;
        while self.marks.get(self.next).is_some_and(|m| m.0 <= self.t) {
            self.next += 1;
        }
        if self.next > 0 && self.next >= self.marks.len() {
            self.marks.clear();
            self.next = 0;
        }
        let to = self.wants();
        if let Some(h) = &mut self.heard {
            h.1 -= dt;
            if h.1 <= 0.0 {
                self.heard = None;
            }
        }
        let l = self.now.get_or_insert(REST);
        // lips close faster than they open, and the corners are the slowest
        l.open = damp(l.open, to.open, if to.open < l.open { 30.0 } else { 24.0 }, dt);
        l.wide = damp(l.wide, to.wide, 15.0, dt);
        if l.open < 0.02 && !self.speaks() {
            self.now = None;
        }
    }
    /// What there is to see, while there is anything.
    pub fn lips(&self) -> Option<Lips> {
        self.now
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(m: &mut Mouth, secs: f32) -> Vec<Lips> {
        (0..(secs * 60.0) as usize).map(|_| {
            m.update(1.0 / 60.0);
            m.lips().unwrap_or(REST)
        }).collect()
    }
    /// Lips meet where they do when somebody says it, part for vowels, and rest when it has been said.
    #[test]
    fn lips_follow_the_words() {
        let mut m = Mouth::new(0.3);
        m.say("mama", 9.0);
        let l = run(&mut m, 0.45);
        let far = |r: std::ops::Range<usize>| l[r].iter().map(|l| l.open).fold(0.0f32, f32::max);
        assert!(far(0..4) < 0.05, "the m keeps them shut: {:?}", &l[..4]);
        assert!(far(4..12) > 0.5, "and the a opens them");
        assert!(l[12..].iter().any(|l| l.open < 0.25), "and they meet again");
        run(&mut m, 1.0);
        assert!(!m.speaks() && m.lips().is_none(), "and all is quiet afterwards");
        m.say("ooo", 9.0);
        let o = run(&mut m, 0.13).last().unwrap().wide;
        m.hush();
        m.say("eeek", 9.0);
        let e = run(&mut m, 0.13).last().unwrap().wide;
        assert!(o < 0.85 && e > 1.0, "round for an o and wide for an e: {o} {e}");
    }
    /// However long it is, they are done when the words disappear, and nobody's lips move after the last full stop.
    #[test]
    fn nobody_goes_on_when_all_is_said() {
        let long = "The road to Emberfall is long, and there are wolves on it. Take a coach, if you can pay for one!";
        let mut m = Mouth::new(0.0);
        m.say(long, 3.0);
        assert!(m.left() <= 3.001);
        run(&mut m, 3.2);
        assert!(!m.speaks());
        m.say(long, 60.0);
        let secs = m.left();
        assert!((4.0..12.0).contains(&secs), "it takes about as long as it takes to say: {secs}");
        m.murmur(2.0);
        let l = run(&mut m, 2.0);
        assert!(l.iter().any(|l| l.open > 0.4) && l.iter().filter(|l| l.open < 0.12).count() > 8, "somebody far off speaks in syllables");
        run(&mut m, 0.5);
        assert!(m.lips().is_none());
    }
}
