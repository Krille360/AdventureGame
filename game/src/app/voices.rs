//! Voices: the microphone while one speaks, what the others say, and the people in the world who are spoken to.
//!
//! The microphone is only open while somebody could want to speak: from when the key is held until a while after it was
//! let go, or all the time if that has been chosen. What it hears is thrown away unless one is speaking, and nothing of
//! it is written down anywhere.

use super::*;
use crate::actors::mouth::Lips;
use ink::audio::Mic;
use lobby::{GOLD, PAPER};
use std::collections::{BTreeMap, VecDeque};
use wire::voice::{Packer, Shape, Unpacker, PIECE, RATE};

const INKED: u32 = 0x241d2e;
/// The key one holds to speak, as `ACTIONS` has it.
pub(super) const TALK: u16 = 29;
/// How long the microphone stays open after somebody has spoken, so that the next word is not cut off.
const LINGER: f32 = 15.0;
/// How long one goes on being heard after the key was let go, and after it has become quiet.
const TAIL: f32 = 0.22;
const HUSH: f32 = 0.70;
/// Pieces of sound from just before one began, which are sent as well.
const BEFORE: usize = 4;
/// How long one waits for the server to have understood something.
const PATIENCE: f32 = 7.0;
const SECS: f32 = PIECE as f32 / RATE as f32;
/// Where the numbers of voices begin among everything that sounds.
const FIRST: u32 = 0x4000_0000;

struct Other {
    unpacker: Unpacker,
    /// How long they are still heard, and whether they are near.
    left: f32,
    near: bool,
    lips: VecDeque<(f32, Lips)>,
}
/// Tells somebody who speaks from a room in which there is always something to hear.
#[derive(Default)]
struct Gate {
    /// How loud it is when nobody says anything, and for how many pieces it has been louder than that.
    floor: f32,
    loud: u8,
}
impl Gate {
    /// `power` is how loud 40 ms were, and `sensing` how quietly one can speak, 0 to 1.
    fn hears(&mut self, power: f32, sensing: f32) -> bool {
        self.floor = if self.floor == 0.0 { power } else if power < self.floor { lerp(self.floor, power, 0.3) } else { (self.floor * 1.006).min(power) }.max(1e-4);
        let much = (0.003 + 0.024 * (1.0 - sensing).powi(2)).max(self.floor * 3.0);
        self.loud = if power > much { self.loud.saturating_add(1) } else { 0 };
        // a key that is struck is over before anybody has said anything
        self.loud >= 2
    }
}
#[derive(Default)]
pub(super) struct Voices {
    mic: Option<Mic>,
    /// How long the microphone stays open yet, and how long nobody asks for one again after there was none.
    open: f32,
    none: f32,
    packer: Packer,
    own: Unpacker,
    heard: Vec<f32>,
    before: VecDeque<Vec<f32>>,
    /// Whether one is speaking, for how much longer although it is quiet, and how loud it is.
    on: bool,
    /// Whether that is while a key is held.
    held: bool,
    quiet: f32,
    level: f32,
    gate: Gate,
    /// By how much all is made louder.
    gain: f32,
    /// The last of what was let through by the filter that takes away what is too deep for a voice.
    deep: [f32; 2],
    /// Whom in the world one is speaking to, and whom one has asked something, and when.
    to: Option<u32>,
    asked: Option<(u32, f32)>,
    others: BTreeMap<u32, Other>,
    told: bool,
}
fn lips(s: Shape) -> Lips {
    Lips { open: (s.loud * 1.15 - 0.12).clamp(0.0, 1.0), wide: 0.66 + 0.50 * s.bright }
}
impl Voices {
    /// One has left the world.
    pub(super) fn stop(&mut self, audio: &Audio) {
        self.others.keys().for_each(|i| audio.cease(FIRST + i));
        *self = Voices::default();
    }
    /// `held` is whether the key is, and `may` whether one can speak at all just now.
    pub(super) fn update(&mut self, p: &mut Play, held: bool, may: bool, set: &Settings, audio: &Audio, dt: f32) {
        let Some(can) = p.net.as_ref().map(|n| n.can) else { return };
        self.others(p, set, audio, dt);
        self.answered(p, set.voice == 2, dt);
        self.none -= dt;
        self.open -= dt;
        self.held = set.voice == 1;
        let wants = may && (can.0 || can.1) && match set.voice { 0 => false, 1 => held, _ => true };
        if wants {
            self.open = if set.voice == 1 { LINGER } else { 1.0 };
        }
        if self.mic.is_none() && self.open > 0.0 && self.none <= 0.0 {
            self.mic = Some(Mic::open(RATE as u32));
            if !std::mem::replace(&mut self.told, true) {
                p.tell(if set.voice == 1 { "Your microphone is open while you hold the key. Under Settings, Audio you can leave it open and just speak." } else { "Your microphone is open. Look at somebody and speak, and they answer. Those near you and your party hear you too." });
            }
        }
        if self.mic.as_ref().is_some_and(Mic::missing) {
            self.mic = None;
            (self.open, self.none) = (0.0, 6.0);
            if wants {
                p.tell("There is no microphone, or the game may not use it. You can write to people instead.");
            }
        }
        if self.open <= 0.0 && !self.on {
            self.mic = None;
        }
        let Some(m) = &self.mic else {
            self.level = 0.0;
            return;
        };
        for v in m.take() {
            // away with everything below a voice
            let y = 0.969 * (self.deep[1] + v - self.deep[0]);
            self.deep = [v, y];
            self.heard.push(y);
        }
        while self.heard.len() >= PIECE {
            let mut piece: Vec<f32> = self.heard.drain(..PIECE).collect();
            let power = (piece.iter().map(|v| v * v).sum::<f32>() / PIECE as f32).sqrt();
            let loud = self.gate.hears(power, set.sensing);
            // those who speak softly are made louder, slowly, and nobody is made to shout
            let top = piece.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            if top > (self.gate.floor * 8.0).max(0.02) {
                self.gain = lerp(self.gain.clamp(1.0, 10.0), (0.45 / top).clamp(1.0, 10.0), if top * self.gain > 0.8 { 0.6 } else { 0.05 });
            }
            let k = self.gain.clamp(1.0, 10.0);
            piece.iter_mut().for_each(|v| *v = (*v * k).clamp(-1.0, 1.0));
            self.level = power * k;
            let speaks = may && match set.voice {
                0 => false,
                1 => held,
                _ => loud,
            };
            self.quiet = if speaks { 0.0 } else { self.quiet + SECS };
            let on = speaks || self.on && may && self.quiet < if set.voice == 1 { TAIL } else { HUSH };
            if on && !self.on {
                self.to = p.spoken_to();
                for l in std::mem::take(&mut self.before) {
                    self.send(p, &l, false);
                }
            }
            if on || self.on {
                self.to = self.to.or_else(|| p.spoken_to());
                self.send(p, &piece, !on);
            }
            if self.on && !on {
                if let Some(id) = self.to.take().filter(|_| can.1) {
                    self.asked = Some((id, 0.0));
                }
            }
            self.on = on;
            if !on {
                self.before.push_back(piece);
                if self.before.len() > BEFORE {
                    self.before.pop_front();
                }
            }
        }
    }
    fn send(&mut self, p: &mut Play, piece: &[f32], last: bool) {
        let sound = self.packer.pack(piece);
        let shape = self.own.unpack(&sound, &mut Vec::new());
        if let Some(q) = p.men[0].person_mut() {
            q.anim.mouth.part(lips(shape), 0.09);
        }
        let ask = p.net.as_ref().is_some_and(|n| n.can.1) && (self.to.is_some() || !last && p.anybody_hears());
        if let Some(n) = &p.net {
            n.link.say(wire::Say::Voice { ask, last, sound });
        }
    }
    /// What the server has understood goes to whoever it was said to. With an open microphone much is said that was not
    /// meant for whoever happens to stand there, and nobody answers what they could make nothing of.
    fn answered(&mut self, p: &mut Play, open: bool, dt: f32) {
        let heard = p.net.as_mut().and_then(|n| n.heard.take());
        let Some((id, t)) = &mut self.asked else { return };
        *t += dt;
        let (id, late) = (*id, *t > PATIENCE);
        match heard {
            Some(t) if !t.is_empty() => {
                if !open || p.concerns(id, &t) {
                    p.spoken(id, &t);
                }
            }
            None if !late => return,
            _ if open => {}
            _ => p.misheard(id),
        }
        self.asked = None;
    }
    fn others(&mut self, p: &mut Play, set: &Settings, audio: &Audio, dt: f32) {
        let new = p.net.as_mut().map(|n| std::mem::take(&mut n.voices)).unwrap_or_default();
        let mut sound = Vec::new();
        for (id, near, b) in new {
            let first = !self.others.contains_key(&id);
            let o = self.others.entry(id).or_insert_with(|| Other { unpacker: Unpacker::default(), left: 0.0, near, lips: VecDeque::new() });
            sound.clear();
            let shape = o.unpacker.unpack(&b, &mut sound);
            (o.left, o.near) = (0.35, near);
            // the lips wait for the sound
            o.lips.push_back((0.11, lips(shape)));
            audio.stream(FIRST + id, &sound, RATE as u32, if first { [0.0; 2] } else { Self::side(p, id, near, set.speech) });
        }
        for (id, o) in &mut self.others {
            o.left -= dt;
            audio.lean(FIRST + id, Self::side(p, *id, o.near, set.speech));
            o.lips.iter_mut().for_each(|l| l.0 -= dt);
            while o.lips.front().is_some_and(|l| l.0 <= 0.0) {
                let l = o.lips.pop_front().unwrap().1;
                let man = p.net.as_ref().and_then(|n| n.who(*id)).and_then(|w| w.1);
                if let Some(q) = man.and_then(|m| p.men.iter_mut().find(|f| f.id == m)).and_then(|f| f.person_mut()) {
                    q.anim.mouth.part(l, 0.09);
                }
            }
        }
        // whoever has left is forgotten, and so is whoever has been quiet for long
        let gone: Vec<u32> = self.others.iter().filter(|(i, o)| o.left < -20.0 || p.net.as_ref().is_none_or(|n| n.muted.contains(i) || n.who(**i).is_none())).map(|o| *o.0).collect();
        for i in gone {
            self.others.remove(&i);
            audio.cease(FIRST + i);
        }
    }
    /// How loud somebody is in each ear. Those in one's party who are far away are heard as if they spoke in one's head.
    fn side(p: &Play, id: u32, near: bool, k: f32) -> [f32; 2] {
        let man = p.net.as_ref().and_then(|n| n.who(id)).and_then(|w| w.1).and_then(|m| p.men.iter().find(|f| f.id == m));
        let Some(q) = man.filter(|_| near).map(|f| f.pos) else { return [if near { 0.25 } else { 0.75 } * k; 2] };
        let (d, yaw) = (q - p.men[0].pos, p.view.yaw);
        let far = d.flat();
        let loud = k * 1.2 / (1.0 + (far / 9.0).powi(2)) * ((34.0 - far) / 8.0).clamp(0.0, 1.0);
        let pan = ((-d.x * yaw.cos() + d.z * yaw.sin()) / (far + 4.0)).clamp(-1.0, 1.0) * 0.7;
        [loud * (1.0 - pan.max(0.0) * 0.7), loud * (1.0 + pan.min(0.0) * 0.7)]
    }
    /// Who is speaking just now, oneself first, and to whom.
    pub(super) fn draw(&self, ui: &mut Ui, p: &Play, time: f32) {
        let mut l: Vec<(String, f32)> = Vec::new();
        if self.on {
            let to = self.to.and_then(|id| p.folk.iter().find(|f| f.c.id == id)).map(|f| format!("You, to {}", p.name_of(f)));
            l.push((to.unwrap_or_else(|| "You".into()), (self.level * 4.5).clamp(0.0, 1.0)));
        } else if let Some((id, _)) = self.asked {
            if let Some(f) = p.folk.iter().find(|f| f.c.id == id) {
                l.push((format!("{} is thinking{}", p.name_of(f), &"..."[..(time * 3.0) as usize % 4]), 0.0));
            }
        }
        // whoever leaves it open can see that it is
        if l.is_empty() && self.mic.is_some() && self.open > 0.0 && p.open == Page::None && !self.held {
            l.push(("Microphone open".into(), (self.level * 4.5).clamp(0.0, 1.0)));
        }
        for id in self.others.iter().filter(|o| o.1.left > 0.0).map(|o| o.0) {
            if let Some((name, _)) = p.net.as_ref().and_then(|n| n.who(*id)) {
                l.push((name.into(), 0.35 + 0.65 * (time * 9.0 + *id as f32).sin().abs()));
            }
        }
        for (i, (name, loud)) in l.iter().take(7).enumerate() {
            let r = rect(24.0, ui.h * 0.40 + i as f32 * 32.0, ui.width(BOLD, 14.0, name) + 58.0, 27.0);
            ui.sideways(r, tint(INKED, 0.86), tint(INKED, 0.35));
            // three waves out of a mouth, as many as it is loud
            for k in 0..4 {
                let h = 5.0 + k as f32 * 4.0;
                let lit = *loud * 4.0 > k as f32;
                ui.panel(rect(r.x + 10.0 + k as f32 * 6.0, r.y + 13.5 - h * 0.5, 3.0, h), 1.5, tint(if lit { GOLD } else { 0x8d8697 }, if lit { 1.0 } else { 0.6 }));
            }
            ui.text(r.x + 42.0, r.y + 18.5, BOLD, 14.0, Align::Left, tint(PAPER, 1.0), name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::online::{Arrival, Online};
    use wire::link::{Link, Welcome};
    use wire::Hear;

    /// Without a key: a room that hums, a key that is struck and somebody who speaks are told apart.
    #[test]
    fn a_voice_is_told_from_the_room() {
        for room in [0.0004, 0.004, 0.02] {
            let mut g = Gate::default();
            let mut r = Rng::new(5);
            let mut noise = move || room * r.range(0.75, 1.25);
            assert!((0..250).all(|_| !g.hears(noise(), 0.5)), "a room of {room} says nothing");
            // one stroke, now and then
            assert!((0..100).all(|i| !g.hears(if i % 6 == 0 { room * 9.0 + 0.05 } else { noise() }, 0.5)));
            let voice = room * 4.0 + 0.012;
            let l: Vec<bool> = (0..75).map(|i| g.hears(if i % 9 < 6 { voice } else { noise() }, 0.5)).collect();
            assert!(l[1] && l.windows(8).all(|w| w.iter().any(|h| *h)), "whoever speaks for three seconds is heard all the time in {room}");
        }
    }
    /// Somebody else speaks: their lips move, the sound comes from where they are, and whoever does not want to hear them does not.
    #[test]
    fn whoever_speaks_is_seen_and_heard_to_speak() {
        ink::gl::blind();
        let f = crate::ui::fonts();
        let w = World::new(&f[2], &f[0], &mut |_| {});
        let mut p = Box::new(Play::new(Save::fresh("Mira", "hunter", "human"), w, Rc::new(Assets::new())));
        p.place(0, 0.0, 24.0);
        let (say, ear) = std::sync::mpsc::channel();
        let said = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let s = said.clone();
        p.connect(Online::new(Link::beside(move |m| s.lock().unwrap().push(m), ear), &Welcome::default(), &Arrival { you: 1, ..Arrival::default() }));
        let hear = |m| say.send(Ok(m)).unwrap();
        hear(Hear::Voices { on: true, ears: true });
        hear(Hear::Join { id: 2, card: wire::Card { name: "Bjarne".into(), class: "knight".into(), level: 3, ..p.card_of_mine() } });
        let me = p.pose_of_mine();
        hear(Hear::Moves { at: vec![(2, wire::Move { pos: [me.pos[0] + 5.0, me.pos[1], me.pos[2]], ..me })] });
        for _ in 0..5 {
            p.update(1.0 / 30.0);
        }
        let man = |p: &Play| p.net.as_ref().unwrap().who(2).unwrap().1.and_then(|m| p.men.iter().position(|f| f.id == m)).expect("he stands there");
        let (audio, set, mut v) = (Audio::start(), Settings { voice: 0, ..Default::default() }, Voices::default());
        let mut packer = Packer::default();
        let speak = |packer: &mut Packer| {
            let l: Vec<f32> = (0..PIECE).map(|i| (i as f32 * 0.29).sin() * 0.3 + (i as f32 * 0.045).sin() * 0.3).collect();
            Hear::Voice { id: 2, near: true, sound: packer.pack(&l) }
        };
        let mut open = 0.0f32;
        for _ in 0..20 {
            hear(speak(&mut packer));
            p.update(0.04);
            v.update(&mut p, false, true, &set, &audio, 0.04);
            let i = man(&p);
            let m = &mut p.men[i].person_mut().unwrap().anim.mouth;
            m.update(0.04);
            open = open.max(m.lips().map_or(0.0, |l| l.open));
        }
        assert!(open > 0.3, "{open}");
        assert!(v.others[&2].left > 0.0);
        // five metres to the side: heard more in one ear than in the other, and less than from close by
        let [l, r] = Voices::side(&p, 2, true, 1.0);
        assert!((l - r).abs() > 0.2 && l.max(r) < 1.1, "{l} {r}");
        assert_eq!(Voices::side(&p, 2, false, 1.0), [0.75; 2], "somebody far off in the party is in nobody's ear more than in the other");
        // and nothing was sent, for one's own microphone is off
        assert!(!said.lock().unwrap().iter().any(|m| matches!(m, wire::Say::Voice { .. })) && v.mic.is_none());
        p.net.as_mut().unwrap().muted.insert(2);
        for _ in 0..3 {
            hear(speak(&mut packer));
            p.update(0.04);
            v.update(&mut p, false, true, &set, &audio, 0.04);
        }
        assert!(v.others.is_empty());
    }
}
