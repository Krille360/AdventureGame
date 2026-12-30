//! What Eldoria and its server say to each other.
//!
//! Every message is a length (four bytes, the smallest first) and then the message itself, over one TCP connection.
//! The server knows who there is and keeps their heroes, what the time and the weather are, what is left in the shops,
//! and whose machine moves which monsters and people. How a fight goes is worked out by the players' own programs, but
//! what a hero has and is worth is worked out again by the server from what they say has been done.

pub mod bytes;
pub mod curve;
pub mod glic;
pub mod json;
pub mod link;
pub mod log;
pub mod purse;
pub mod secret;
pub mod voice;
pub mod web;
pub mod world;

pub use bytes::{Reader, Wire};
use std::io::{self, Read, Write};

/// Goes up whenever the messages change. Both sides must have the same. `Hello` and `Refused` never change, so that
/// even the oldest game can be told what is wrong with it.
pub const PROTOCOL: u32 = 8;
/// Which version of the game this is, exactly: the number it was given, and one worked out from its source.
pub fn build() -> &'static str {
    env!("ELDORIA_BUILD")
}
/// Where a server listens unless told otherwise.
pub const PORT: u16 = 4747;
/// No message is longer than this, and none before one has been let in is longer than that.
pub const LONGEST: usize = 1024 * 1024;
pub const SHORT: usize = 12 * 1024;
/// A hero as text is no longer than this.
pub const HERO: usize = 600 * 1024;
/// How long a chat line can be, and a name.
pub const LINE: usize = 200;
pub const NAME: usize = 20;
/// How many heroes one account has room for.
pub const HEROES: u8 = 12;
/// How many can go together.
pub const PARTY: usize = 6;
/// Seconds from one dawn to the next.
pub const DAY: f64 = 1500.0;
/// Groups from here on are dungeon floors, and those from there on belong to one player: this number and their own.
pub const FLOORS: u32 = 200_000;
pub const ABOVE: u32 = 300_000;
pub const PERSONAL: u32 = 500_000;
/// The place of somebody who is too far off to be seen. Where that is has to be found out in some other way.
pub const ELSEWHERE: u16 = u16::MAX;

/// Which way something was turned, at whom or what.
pub mod aim {
    pub const NOBODY: u8 = 0;
    pub const PLAYER: u8 = 1;
    /// A monster, an animal, a dragon or somebody who lives in a town, by number.
    pub const LIFE: u8 = 2;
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
    /// On the bench of a coach.
    pub const SEATED: u16 = 128;
}
/// What one can have to do with somebody the server moves. The first are for the server, the others come from it.
pub mod deal {
    /// One stands there and speaks with them.
    pub const HEED: u8 = 0;
    /// A dragon is asked for a friendly trial, or told to its face what one thinks of it.
    pub const SPAR: u8 = 1;
    pub const PROVOKE: u8 = 2;
    /// It thinks more or less of one than before.
    pub const PLEASE: u8 = 3;
    /// Aurelion is asked to go home.
    pub const PEACE: u8 = 4;
    /// An adventurer comes along for so many seconds.
    pub const FOLLOW: u8 = 5;
    /// The bout is over, and the server looks after the adventurer again.
    pub const BACK: u8 = 6;
    /// Somebody is asked to show the way: to one of the rooms upstairs.
    pub const LEAD: u8 = 7;
    /// The trial is over, and won or not.
    pub const SPARRED: u8 = 10;
    /// Aurelion has come down on a village: which one, and how many have died there if one was too far away to see it.
    pub const RAID: u8 = 11;
    pub const BURNT: u8 = 12;
}
/// The number of the program on the server that moves everybody around a player: the player's own number and this.
pub const DOUBLE: u32 = 1 << 26;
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
    /// Struck by a guard, an animal or somebody else no player answers for.
    pub const OTHER: u16 = 128;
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
        /// Whose guards are after them, or 255.
        wanted: u8,
        /// What is in the hands besides a weapon.
        tool: String,
        eats: String,
        sips: u32,
    }
}
impl Move {
    /// What somebody far off is told: that one lives, and how one fares, but not where.
    pub fn unseen(&self) -> Move {
        Move { place: ELSEWHERE, pos: [0.0; 3], vel: [0.0; 2], air: 0.0, yaw: 0.0, aim_yaw: 0.0, aim_at: [0.0; 3], life: self.life, max: self.max, flags: self.flags, horse: 255, umbrella: 255, wanted: 255, tool: String::new(), eats: String::new(), sips: 0 }
    }
}
record! {
    /// Somebody who is not a player but goes and fights like one: a companion, an adventurer, an opponent in the ring.
    Fig {
        key: u32,
        group: u32,
        name: String,
        class: String,
        level: u16,
        weapon: u8,
        might: f32,
        at: Move,
    }
}
record! {
    /// A skill that is used, with everything needed to do it again elsewhere.
    Cast {
        /// Whose: nought for the player, otherwise the number of a figure, and its group.
        key: u32,
        group: u32,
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
    /// A monster, an animal or a dragon as whoever moves it sees it.
    Beast {
        key: u32,
        group: u32,
        /// Monsters from 0, animals from 100, dragons from 200.
        kind: u8,
        tier: u8,
        pos: [f32; 3],
        vel: [f32; 2],
        air: f32,
        yaw: f32,
        hp: f32,
        max: f32,
        flags: u16,
        /// How it holds itself, for those that need more words than the rest.
        act: Vec<f32>,
    }
}
record! {
    /// Somebody who lives in a town.
    Soul {
        key: u32,
        pos: [f32; 3],
        yaw: f32,
        speed: f32,
        /// 0 calm, 1 running, 2 cowering, 3 behind a door.
        state: u8,
        foe: (u8, u32),
        hp: f32,
        max: f32,
    }
}
record! {
    /// What an adventurer of the Guild is up to, near or far away.
    Life {
        i: u8,
        at: [f32; 2],
        goal: [f32; 2],
        task: u8,
        left: f32,
        /// Their camp, if they have one: fire, tent, which way it faces, whether it burns and whether it is up.
        camp: Vec<f32>,
    }
}
record! {
    /// Somebody who is moved by a program begins an attack.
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
    /// Somebody strikes what another player's program moves.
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
record! {
    /// A quest that is shown to the others in a party. Bounties are written out: the note may be gone from the board.
    Quest {
        id: u32,
        hunt: u32,
        n: u32,
        gold: u32,
    }
}
record! {
    /// How somebody looks, kept to make heroes after. One that has been thrown away leaves its id and when that was,
    /// but no look, so that it does not come back from another computer or another server.
    Preset {
        /// Sixteen hexadecimal digits, made up where it was first kept.
        id: String,
        name: String,
        class: String,
        /// Seconds since 1970, and always more than before. The highest counts.
        changed: u64,
        /// The figure, in the same lines as in a saved game.
        look: String,
    }
}
message! {
    /// From a player to the server.
    Say {
        // ---------- at the door ----------
        1 Hello { protocol: u32, account: String }
        /// A ticket from GLic, and what was made up for it. `door` proves that one knows the server's own password.
        /// `build` is which version of the game this is, exactly.
        2 Login { ticket: String, nonce: String, door: Vec<u8>, build: String }
        // ---------- among one's heroes ----------
        3 Make { text: String }
        4 Drop { slot: u8 }
        5 Enter { slot: u8, card: Card }
        // ---------- in the world ----------
        6 Save { text: String }
        7 Bury { by: String }
        /// Saves for the last time and goes back to one's heroes.
        8 Quit { text: String }
        9 Card { card: Card }
        10 Move { at: Move }
        11 Cast { cast: Cast }
        /// A movement of the body that is not a skill: a flip, a bite of bread, a fall.
        12 Gesture { key: u32, group: u32, clip: u8, rate: f32 }
        /// One has come near the home of some, given by group and where it is.
        13 Near { list: Vec<(u32, [f32; 2])> }
        14 Far { list: Vec<u32> }
        /// One talks to them, or wants to: whoever does that moves them.
        15 Claim { group: u32 }
        16 Beasts { beasts: Vec<Beast> }
        17 Figs { figs: Vec<Fig> }
        18 Souls { souls: Vec<Soul> }
        19 Lives { lives: Vec<Life> }
        20 Assault { what: Assault }
        /// Somebody has died. `secs` is how long until another takes their place.
        21 Slain { key: u32, group: u32, by: u32, secs: f32 }
        22 Blow { blow: Blow }
        23 Stagger { key: u32, group: u32, secs: f32 }
        /// Said out loud by somebody one moves.
        24 Line { key: u32, group: u32, text: String }
        25 Shout { who: String, text: String }
        26 Chat { text: String }
        27 Ping { t: u32 }
        // ---------- what the world remembers ----------
        28 Set { key: String, v: f64 }
        29 Add { key: String, v: f64 }
        30 Word { key: String, text: String }
        /// A chest or a coffer is opened, for everybody who stands by.
        31 Open { what: String }
        32 Camp { fire: Vec<f32>, tent: Vec<f32> }
        // ---------- each other ----------
        33 Invite { to: u32, duel: bool }
        34 Answer { to: u32, duel: bool, yes: bool }
        35 Part {}
        /// One has lost, or run from, a duel.
        36 Yield {}
        37 Offer { quest: Quest }
        /// Something that has changed what one has or can: why, and by how much. The server works it out again.
        38 Deed { why: String, list: Vec<(String, f64)>, words: Vec<(String, String)> }
        /// One has to do with somebody the server moves: `deal` tells what, and `v` how much of it.
        39 Deal { key: u32, group: u32, what: u8, v: f32 }
        /// A preset to keep on the server as well, or one that has been thrown away.
        40 Preset { preset: Preset }
        /// Forty milliseconds of a voice, as `voice` packs them. `ask` when it is meant for somebody who lives in the world,
        /// and `last` when that is all of it.
        41 Voice { ask: bool, last: bool, sound: Vec<u8> }
    }
}
message! {
    /// From the server to a player.
    Hear {
        /// `id` and `product` are what GLic calls this server and its game.
        1 Door { nonce: Vec<u8>, locked: bool, server: String, id: String, product: String, build: String }
        2 Refused { why: String }
        /// `tag` is the player's name at GLic, and `receipt` is GLic's word that it let them in.
        /// `pvp` is whether players can hurt each other everywhere, and `wild` whether they can outside the towns.
        3 Welcome { tag: String, server: String, motd: String, pvp: bool, wild: bool, receipt: String }
        4 Hero { slot: u8, text: String }
        5 Gone { slot: u8 }
        /// All one's heroes and presets have been told.
        6 Ready {}
        /// Something one asked for could not be done.
        7 Sorry { why: String }
        8 Entered { you: u32, name: String, clock: f64, day: f64, sky: u8 }
        9 Numbers { list: Vec<(String, f64)> }
        10 Words { list: Vec<(String, String)> }
        11 Join { id: u32, card: Card }
        12 Leave { id: u32 }
        13 Moves { at: Vec<(u32, Move)> }
        14 Cast { id: u32, cast: Cast }
        15 Gesture { id: u32, key: u32, clip: u8, rate: f32 }
        /// These are yours to move. Those named are dead for so many seconds yet.
        16 Yours { groups: Vec<(u32, Vec<(u32, f32)>)> }
        /// Somebody else moves these.
        17 NotYours { groups: Vec<(u32, Vec<(u32, f32)>)> }
        18 Beasts { beasts: Vec<Beast> }
        19 Figs { id: u32, figs: Vec<Fig> }
        20 Souls { souls: Vec<Soul> }
        21 Lives { lives: Vec<Life> }
        22 Assault { what: Assault }
        23 Slain { key: u32, by: u32 }
        24 Blow { id: u32, blow: Blow }
        25 Stagger { key: u32, secs: f32 }
        26 Line { key: u32, text: String }
        27 Shout { who: String, text: String }
        /// `id` is 0 when the server itself speaks.
        28 Chat { id: u32, text: String }
        29 World { clock: f64, day: f64, sky: u8 }
        30 Pong { t: u32 }
        31 Pings { ms: Vec<(u32, u16)> }
        32 Open { id: u32, what: String }
        33 Camp { id: u32, fire: Vec<f32>, tent: Vec<f32> }
        /// Everybody in one's party, oneself included, or nobody.
        34 Party { members: Vec<u32> }
        35 Invite { from: u32, duel: bool }
        /// A duel with somebody begins, or is over and won or not.
        36 Duel { with: u32, on: bool, won: bool }
        37 Offer { from: u32, quest: Quest }
        38 Saved { ok: bool }
        /// What the server has in its own books, when it is not what the game thought.
        39 Truth { numbers: Vec<(String, f64)>, words: Vec<(String, String)> }
        /// The server is about to send everybody away: the last chance to save.
        40 Closing {}
        /// Nobody gets that far that fast. One is put back where one was.
        41 Back { pos: [f32; 3] }
        /// The landlord of a shop has been there. `own` is what was taken from the purse. `left` is how many days one can
        /// still owe, 0 when the locks have been changed and 255 when all is paid.
        42 Rent { lot: u8, own: f64, left: u8 }
        /// Whether the server moves everybody but the players themselves. If it does not, whoever is nearest does.
        43 Kept { on: bool }
        44 Deal { id: u32, key: u32, what: u8, v: f32 }
        /// One's share of the experience somebody else in the party has earned.
        45 Share { xp: f64 }
        /// A preset that is kept here, or a trace of one. All of them are told when one comes in.
        46 Preset { preset: Preset }
        /// Somebody speaks. `near` when they can be seen, and otherwise it is only known that they are in one's party.
        47 Voice { id: u32, near: bool, sound: Vec<u8> }
        /// What the server heard one say to somebody in the world. Empty when it could not make anything of it.
        48 Heard { text: String }
        /// Whether voices are passed on here, and whether the people in the world hear what is said to them.
        49 Voices { on: bool, ears: bool }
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
    read_up_to(s, || most)
}
/// The same, but how long a message may be is asked once one has begun.
pub fn read_up_to<M: Wire>(s: &mut impl Read, most: impl FnOnce() -> usize) -> io::Result<M> {
    let mut n = [0; 4];
    s.read_exact(&mut n)?;
    let n = u32::from_le_bytes(n) as usize;
    let bad = |t: &str| io::Error::new(io::ErrorKind::InvalidData, t.to_string());
    if n > most() {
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
    place(t, PORT)
}
/// An address as people write it, and the port to go to when it does not say one itself.
pub fn place(t: &str, port: u16) -> String {
    let t = t.trim();
    // an address of the new kind has colons of its own and needs brackets before a port
    if t.starts_with('[') {
        if t.contains("]:") { t.into() } else { format!("{t}:{port}") }
    } else if t.matches(':').count() > 1 {
        format!("[{t}]:{port}")
    } else if t.contains(':') {
        t.into()
    } else {
        format!("{t}:{port}")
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
        let beast = Beast { key: 7, group: 7, kind: 3, tier: 1, pos: [1.0, 2.0, -3.0], vel: [0.5, 0.0], air: 0.0, yaw: 1.2, hp: 40.0, max: 60.0, flags: mood::FIGHT | mood::BURN, act: vec![0.5, -1.0] };
        for m in [
            Say::Hello { protocol: PROTOCOL, account: "åsa".into() },
            Say::Deed { why: "buy kitchen empire bread".into(), list: vec![("gold".into(), -4.0)], words: vec![("a".into(), "b".into())] },
            Say::Enter { slot: 3, card: card() },
            Say::Beasts { beasts: vec![beast.clone(), beast] },
            Say::Save { text: "x".repeat(200_000) },
            Say::Preset { preset: Preset { id: "0123456789abcdef".into(), name: "Åsa".into(), class: "mage".into(), changed: u64::MAX, look: "body 1\n".into() } },
            Say::Part {},
        ] {
            let f = frame(&m);
            assert_eq!(read::<Say>(&mut &f[..], LONGEST).unwrap(), m);
        }
        let m = Hear::Yours { groups: vec![(9, vec![(9, 12.5)]), (10, vec![])] };
        assert_eq!(read::<Hear>(&mut &frame(&m)[..], LONGEST).unwrap(), m);
    }
    #[test]
    fn rubbish_is_refused() {
        // too long, unknown, cut short, with a tail, and with a number that is none
        assert!(read::<Say>(&mut &[255u8, 255, 255, 255][..], LONGEST).is_err());
        assert!(read::<Say>(&mut &[1u8, 0, 0, 0, 200][..], LONGEST).is_err());
        let mut f = frame(&Say::Enter { slot: 1, card: card() });
        for n in 0..f.len() {
            assert!(read::<Say>(&mut &f[..n], LONGEST).is_err());
        }
        f.push(1);
        let n = (f.len() - 4) as u32;
        f[..4].copy_from_slice(&n.to_le_bytes());
        assert!(read::<Say>(&mut &f[..], LONGEST).is_err());
        let f = frame(&Say::Stagger { key: 1, group: 1, secs: f32::NAN });
        assert!(read::<Say>(&mut &f[..], LONGEST).is_err());
        // a list and a word that claim to be longer than the message
        assert!(read::<Hear>(&mut &[3u8, 0, 0, 0, 31, 255, 255][..], LONGEST).is_err());
        assert!(read::<Hear>(&mut &[5u8, 0, 0, 0, 2, 255, 255, 255, 255][..], LONGEST).is_err());
    }
    #[test]
    fn addresses_get_a_port() {
        assert_eq!(address(" spel.example.se "), "spel.example.se:4747");
        assert_eq!(address("10.0.0.5:9000"), "10.0.0.5:9000");
        assert_eq!(address("::1"), "[::1]:4747");
        assert_eq!(address("[::1]:9000"), "[::1]:9000");
        assert_eq!((place("spel.example.se", 25570), place("spel.example.se:4800", 25570)), ("spel.example.se:25570".into(), "spel.example.se:4800".into()));
    }
    #[test]
    fn lines_are_cleaned() {
        assert_eq!(clean("  hej\n\x07du\t! ", 20), "hej du !");
        assert_eq!(clean("abcdef", 3), "abc");
    }
}
