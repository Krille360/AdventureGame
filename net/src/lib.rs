//! What Eldoria and its server say to each other.
//!
//! Every message is a length (four bytes, the smallest first) and then the message itself, over one TCP connection.
//! The server knows who is there, what the time and the weather are, and whose machine moves which monsters. What a
//! hero can do and how hard it hits is worked out by the players' own programs.

pub mod bytes;
pub mod link;

pub use bytes::{Reader, Wire};
use std::io::{self, Read, Write};

/// Goes up whenever the messages change. Both sides must have the same.
pub const PROTOCOL: u32 = 1;
/// Where a server listens unless told otherwise.
pub const PORT: u16 = 4747;
/// No message is longer than this.
pub const LONGEST: usize = 64 * 1024;
/// How long a chat line can be, and a name.
pub const LINE: usize = 200;
pub const NAME: usize = 20;
/// Seconds from one dawn to the next.
pub const DAY: f64 = 1500.0;

/// Which way something was turned, at whom or what.
pub mod aim {
    pub const NOBODY: u8 = 0;
    pub const PLAYER: u8 = 1;
    pub const FOE: u8 = 2;
}
/// What somebody is doing, one bit each.
pub mod doing {
    pub const ALIVE: u16 = 1;
    pub const GUARD: u16 = 2;
    pub const FIGHT: u16 = 4;
    pub const SPRINT: u16 = 8;
    pub const RUSH: u16 = 16;
    pub const FLOAT: u16 = 32;
    pub const HIDDEN: u16 = 64;
}
/// How a monster is, one bit each.
pub mod mood {
    pub const FIGHT: u16 = 1;
    pub const STUN: u16 = 2;
    pub const SLOW: u16 = 4;
    pub const FROZEN: u16 = 8;
    pub const BURN: u16 = 16;
    pub const ACID: u16 = 32;
    pub const RAGE: u16 = 64;
    pub const HARE: u16 = 128;
}
/// What a blow was like, one bit each.
pub mod blow {
    pub const DOT: u16 = 1;
    pub const CRIT: u16 = 2;
    pub const HEAVY: u16 = 4;
    pub const TAUNT: u16 = 8;
    pub const SKILL: u16 = 16;
    pub const ARROW: u16 = 32;
    pub const FLASK: u16 = 64;
}

record! {
    /// Who somebody is and how they look. Sent when one arrives and whenever it changes.
    Card {
        name: String,
        class: String,
        level: u16,
        weapon: u8,
        armour: u8,
        might: f32,
        /// The figure, in the same lines as in a saved game.
        look: String,
    }
}
record! {
    /// Where somebody is just now.
    Move {
        /// 0 is the open world, anything else a floor of a dungeon.
        place: u16,
        pos: [f32; 3],
        vel: [f32; 2],
        air: f32,
        yaw: f32,
        aim_yaw: f32,
        aim_at: [f32; 3],
        life: f32,
        max: f32,
        flags: u16,
        /// The colour of the horse, or 255 on foot.
        horse: u8,
        /// Which umbrella is up, or 255.
        umbrella: u8,
        /// What is in the hands besides a weapon.
        tool: String,
        eats: String,
        sips: u32,
    }
}
record! {
    /// A skill that is used, with everything needed to do it again elsewhere.
    Cast {
        skill: String,
        pos: [f32; 3],
        yaw: f32,
        aim_yaw: f32,
        aim_at: [f32; 3],
        /// Kind and number of what it is aimed at. See `aim`.
        on: (u8, u32),
        /// Which way one is walking.
        wish: [f32; 2],
        m: f32,
        combo: u8,
        brew: u8,
        /// How long a bow was drawn, or below nought when this is not the letting go of one.
        drawn: f32,
    }
}
record! {
    /// A monster as whoever moves it sees it.
    Beast {
        key: u32,
        group: u32,
        kind: u8,
        tier: u8,
        pos: [f32; 3],
        vel: [f32; 2],
        air: f32,
        yaw: f32,
        hp: f32,
        max: f32,
        flags: u16,
    }
}
record! {
    /// A monster begins an attack.
    Assault {
        key: u32,
        group: u32,
        attack: u8,
        on: (u8, u32),
        hold: f32,
        land: [f32; 3],
    }
}
record! {
    /// Somebody strikes a monster that another player's program moves.
    Blow {
        key: u32,
        group: u32,
        n: f32,
        dir: [f32; 3],
        kb: f32,
        stun: f32,
        elem: u8,
        freeze: f32,
        root: f32,
        lift: f32,
        flags: u16,
    }
}
message! {
    /// From a player to the server.
    Say {
        1 Hello { protocol: u32, password: String, card: Card }
        2 Card { card: Card }
        3 Move { at: Move }
        4 Cast { cast: Cast }
        /// A movement of the body that is not a skill: a flip, a bite of bread, a fall.
        5 Gesture { clip: u8, rate: f32 }
        /// One has come near the home of some monsters, given by group and where it is.
        6 Near { group: u32, at: [f32; 2] }
        7 Far { group: u32 }
        8 Beasts { place: u16, beasts: Vec<Beast> }
        9 Assault { what: Assault }
        /// A monster has died. `secs` is how long until another takes its place.
        10 Slain { key: u32, group: u32, by: u16, secs: f32 }
        11 Blow { blow: Blow }
        12 Stagger { key: u32, group: u32, secs: f32 }
        13 Chat { text: String }
        14 Ping { t: u32 }
    }
}
message! {
    /// From the server to a player.
    Hear {
        1 Welcome { you: u16, name: String, server: String, motd: String, pvp: bool, clock: f64, sky: u8 }
        2 Refused { why: String }
        3 Join { id: u16, card: Card }
        4 Leave { id: u16 }
        5 Moves { at: Vec<(u16, Move)> }
        6 Cast { id: u16, cast: Cast }
        7 Gesture { id: u16, clip: u8, rate: f32 }
        /// These monsters are yours to move. Those named are dead for so many seconds yet.
        8 Yours { group: u32, dead: Vec<(u32, f32)> }
        /// Somebody else moves these.
        9 NotYours { group: u32, dead: Vec<(u32, f32)> }
        10 Beasts { beasts: Vec<Beast> }
        11 Assault { what: Assault }
        12 Slain { key: u32, by: u16 }
        13 Blow { id: u16, blow: Blow }
        14 Stagger { key: u32, secs: f32 }
        /// `id` is 0 when the server itself speaks.
        15 Chat { id: u16, text: String }
        16 World { clock: f64, sky: u8 }
        17 Pong { t: u32 }
        18 Pings { ms: Vec<(u16, u16)> }
    }
}

/// A message with its length in front, ready to be sent.
pub fn frame(m: &impl Wire) -> Vec<u8> {
    let mut o = vec![0; 4];
    m.put(&mut o);
    let n = (o.len() - 4) as u32;
    o[..4].copy_from_slice(&n.to_le_bytes());
    o
}
/// Waits for the next message. Rubbish is an error, and so is a message with something left over.
pub fn read<M: Wire>(s: &mut impl Read, most: usize) -> io::Result<M> {
    let mut n = [0; 4];
    s.read_exact(&mut n)?;
    let n = u32::from_le_bytes(n) as usize;
    let bad = |t: &str| io::Error::new(io::ErrorKind::InvalidData, t.to_string());
    if n > most {
        return Err(bad("a message that is too long"));
    }
    let mut b = vec![0; n];
    s.read_exact(&mut b)?;
    let mut r = Reader::new(&b);
    M::get(&mut r).filter(|_| r.left() == 0).ok_or_else(|| bad("a message that makes no sense"))
}
pub fn write(s: &mut impl Write, m: &impl Wire) -> io::Result<()> {
    s.write_all(&frame(m))
}
/// One line without anything that could upset a screen, and no longer than it should be.
pub fn clean(t: &str, most: usize) -> String {
    t.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|c| !c.is_control()).take(most).collect::<String>().trim().to_string()
}
/// An address as people write it, with the usual port when none is given.
pub fn address(t: &str) -> String {
    let t = t.trim();
    // an address of the new kind has colons of its own and needs brackets before a port
    if t.starts_with('[') {
        if t.contains("]:") { t.into() } else { format!("{t}:{PORT}") }
    } else if t.matches(':').count() > 1 {
        format!("[{t}]:{PORT}")
    } else if t.contains(':') {
        t.into()
    } else {
        format!("{t}:{PORT}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn card() -> Card {
        Card { name: "Åsa".into(), class: "mage".into(), level: 12, weapon: 3, armour: 2, might: 1.5, look: "body 1\nface 2\n".into() }
    }
    #[test]
    fn messages_come_back_as_they_were() {
        let beast = Beast { key: 7, group: 7, kind: 3, tier: 1, pos: [1.0, 2.0, -3.0], vel: [0.5, 0.0], air: 0.0, yaw: 1.2, hp: 40.0, max: 60.0, flags: mood::FIGHT | mood::BURN };
        for m in [
            Say::Hello { protocol: PROTOCOL, password: "hemligt".into(), card: card() },
            Say::Beasts { place: 0, beasts: vec![beast.clone(), beast] },
            Say::Chat { text: "Hej på er".into() },
        ] {
            let f = frame(&m);
            assert_eq!(read::<Say>(&mut &f[..], LONGEST).unwrap(), m);
        }
        let m = Hear::Yours { group: 9, dead: vec![(9, 12.5)] };
        assert_eq!(read::<Hear>(&mut &frame(&m)[..], LONGEST).unwrap(), m);
    }
    #[test]
    fn rubbish_is_refused() {
        // too long, unknown, cut short, with a tail, and with a number that is none
        assert!(read::<Say>(&mut &[255u8, 255, 255, 255][..], LONGEST).is_err());
        assert!(read::<Say>(&mut &[1u8, 0, 0, 0, 200][..], LONGEST).is_err());
        let mut f = frame(&Say::Hello { protocol: 1, password: String::new(), card: card() });
        for n in 0..f.len() {
            assert!(read::<Say>(&mut &f[..n], LONGEST).is_err());
        }
        f.push(1);
        let n = (f.len() - 4) as u32;
        f[..4].copy_from_slice(&n.to_le_bytes());
        assert!(read::<Say>(&mut &f[..], LONGEST).is_err());
        let f = frame(&Say::Stagger { key: 1, group: 1, secs: f32::NAN });
        assert!(read::<Say>(&mut &f[..], LONGEST).is_err());
        // a list that claims to be longer than the message
        assert!(read::<Hear>(&mut &[3u8, 0, 0, 0, 18, 255, 255][..], LONGEST).is_err());
    }
    #[test]
    fn addresses_get_a_port() {
        assert_eq!(address(" spel.example.se "), "spel.example.se:4747");
        assert_eq!(address("10.0.0.5:9000"), "10.0.0.5:9000");
        assert_eq!(address("::1"), "[::1]:4747");
        assert_eq!(address("[::1]:9000"), "[::1]:9000");
    }
    #[test]
    fn lines_are_cleaned() {
        assert_eq!(clean("  hej\n\x07du\t! ", 20), "hej du !");
        assert_eq!(clean("abcdef", 3), "abc");
    }
}
