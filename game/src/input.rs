//! What the hands are doing: keys held, keys struck this frame, and the mouse.

use ink::platform::*;
use std::collections::HashSet;

#[derive(Default, Clone)]
pub struct Input {
    pub held: HashSet<u16>,
    pub hit: HashSet<u16>,
    pub buttons: [bool; 3],
    pub pressed: [bool; 3],
    pub look: [f32; 2],
    pub wheel: f32,
    pub pointer: [f32; 2],
    /// How far the pointer went since the last picture.
    pub drag: [f32; 2],
    pub text: String,
    pub close: bool,
    pub lost: bool,
    /// How many letters are to be rubbed out of what is being written: one when the key is struck, and more and more of
    /// them while it is held.
    pub rubs: usize,
    pub since: Option<std::time::Instant>,
    pub rubbed: usize,
}
/// How many letters are gone after the key that rubs them out has been held for so many seconds.
fn rubbed(held: f32) -> usize {
    1 + if held > 0.4 { ((held - 0.4) * 28.0 + (held - 1.4).max(0.0) * 40.0) as usize } else { 0 }
}
impl Input {
    pub fn take(&mut self, ev: &[Event]) {
        self.hit.clear();
        self.pressed = [false; 3];
        self.look = [0.0; 2];
        self.wheel = 0.0;
        let was = self.pointer;
        self.text.clear();
        self.lost = false;
        for e in ev {
            match *e {
                Event::Key(k, true) => {
                    if self.held.insert(k) {
                        self.hit.insert(k);
                    }
                }
                Event::Key(k, false) => {
                    self.held.remove(&k);
                }
                Event::Char(c) => self.text.push(c),
                Event::Look(x, y) => {
                    self.look[0] += x;
                    self.look[1] += y;
                }
                Event::Pointer(x, y) => self.pointer = [x, y],
                Event::Button(b, d) if b < 3 => {
                    self.buttons[b as usize] = d;
                    self.pressed[b as usize] |= d;
                }
                Event::Wheel(w) => self.wheel += w,
                Event::Focus(false) => {
                    self.held.clear();
                    self.buttons = [false; 3];
                    self.lost = true;
                }
                Event::Close => self.close = true,
                _ => {}
            }
        }
        self.drag = [self.pointer[0] - was[0], self.pointer[1] - was[1]];
        // not every system says again and again that a key is held, and none is asked to
        let now = std::time::Instant::now();
        if self.hit.contains(&key::BACKSPACE) {
            (self.since, self.rubbed) = (Some(now), 0);
        } else if !self.held.contains(&key::BACKSPACE) {
            self.since = None;
        }
        let gone = self.since.map_or(0, |t| rubbed((now - t).as_secs_f32()));
        self.rubs = gone.saturating_sub(self.rubbed);
        self.rubbed = gone;
    }
    /// Takes away what has been rubbed out of a line.
    pub fn rub(&self, line: &mut String) {
        for _ in 0..self.rubs {
            line.pop();
        }
    }
    pub fn axis(&self) -> [f32; 2] {
        let k = |a: u16, b: u16| (self.held.contains(&a) || self.held.contains(&b)) as i32 as f32;
        let (x, z) = (k(key::D, key::RIGHT) - k(key::A, key::LEFT), k(key::W, key::UP) - k(key::S, key::DOWN));
        let l = x.hypot(z).max(1.0);
        [x / l, z / l]
    }
}

// Logical key, default label, action. Mouse buttons use codes outside the keyboard range.
pub const ACTIONS: [(u16,&str,&str); 49] = [
    (201,"LMB","Primary"),
    (202,"RMB","Secondary"),
    (33,"F","Dodge / Bastion"),
    (44,"Z","Skill Z"),
    (45,"X","Skill X"),
    (35,"H","Third skill"),
    (19,"R","Skill R"),
    (34,"G","Skill G"),
    (47,"V","Skill V"),
    (20,"T","Skill T"),
    (16,"Q","Ultimate"),
    (59,"F1","Extra 1"),
    (60,"F2","Extra 2"),
    (61,"F3","Extra 3"),
    (62,"F4","Extra 4"),
    (63,"F5","Extra 5"),
    (64,"F6","Extra 6"),
    (65,"F7","Extra 7"),
    (2,"1","Item 1"),
    (3,"2","Item 2"),
    (4,"3","Item 3"),
    (5,"4","Item 4"),
    (6,"5","Item 5"),
    (7,"6","Item 6"),
    (8,"7","Item 7"),
    (9,"8","Item 8"),
    (10,"9","Item 9"),
    (48,"B","Inventory"),
    (23,"I","Stats"),
    (37,"K","Skills"),
    (36,"J","Quests"),
    (50,"M","Map"),
    (25,"P","Party"),
    (46,"C","Crafting"),
    (11,"0","Umbrella"),
    (21,"Y","Horse"),
    (17,"W","Forward"),
    (31,"S","Back / cancel"),
    (30,"A","Left"),
    (32,"D","Right"),
    (42,"Shift","Jog · twice: sprint"),
    (57,"Space","Jump"),
    (18,"E","Interact"),
    (24,"O","Alternate"),
    (22,"U","View"),
    (56,"Alt","Look around"),
    (49,"N","Tome / Abilities"),
    (38,"L","Building"),
    (29,"Ctrl","Talk · hold"),
];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Bindings(pub [u16; ACTIONS.len()]);
impl Default for Bindings {
    fn default() -> Self { Self(std::array::from_fn(|i| ACTIONS[i].0)) }
}
impl Bindings {
    pub fn valid(k:u16) -> bool { matches!(k,2..=13|15..=27|29..=41|42..=68|201..=203) }
    pub fn assign(&mut self, i:usize, code:u16) {
        if i >= self.0.len() || !Self::valid(code) { return; }
        if let Some(j) = self.0.iter().position(|k| *k == code) { self.0.swap(i,j); }
        else { self.0[i] = code; }
    }
    pub fn label(&self, default:&str) -> String {
        let Some(i) = ACTIONS.iter().position(|a| a.1 == default) else {return default.into()};
        let k = self.0[i];
        if let Some(a) = ACTIONS.iter().find(|a| a.0 == k) {return a.1.into();}
        match k {
            15=>"Tab".into(), 29=>"Ctrl".into(), 49=>"N".into(), 54=>"RShift".into(),
            56=>"Alt".into(), 59..=68=>format!("F{}",k-58), 203=>"MMB".into(), _=>format!("#{k}"),
        }
    }
    pub fn map(&self, input:&Input) -> Input {
        let mut out=input.clone();
        let physical = |k:u16, down:bool| if k>=201 {
            let b=(k-201) as usize;
            if down {input.buttons[b]} else {input.pressed[b]}
        } else if down {input.held.contains(&k)} else {input.hit.contains(&k)};
        for (i,&(dst,_,_)) in ACTIONS.iter().enumerate() {
            let k=self.0[i];
            if dst>=201 {
                out.buttons[(dst-201) as usize]=physical(k,true);
                out.pressed[(dst-201) as usize]=physical(k,false);
            } else {
                if physical(k,true) {out.held.insert(dst);} else {out.held.remove(&dst);}
                if physical(k,false) {out.hit.insert(dst);} else {out.hit.remove(&dst);}
            }
        }
        if self.0.contains(&203) {out.buttons[2]=false; out.pressed[2]=false;}
        out
    }
}
#[cfg(test)]
mod binding_tests {
    use super::*;
    #[test]
    fn swapping_attack_with_inventory_keeps_both_available() {
        let mut b=Bindings::default();
        b.assign(0,key::B);
        let mut input=Input::default();
        input.hit.insert(key::B);
        let m=b.map(&input);
        assert!(m.pressed[0] && !m.hit.contains(&key::B));
        assert_eq!(b.label("B"),"LMB");
        assert_eq!(b.label("LMB"),"B");
    }
}

#[test]
fn a_held_key_rubs_out_more_than_one_letter() {
    let mut i = Input::default();
    let mut t = String::from("hello there");
    i.take(&[Event::Key(key::BACKSPACE, true)]);
    i.rub(&mut t);
    assert_eq!(t, "hello ther");
    // the system says the same again, or nothing: neither rubs out anything by itself
    i.take(&[Event::Key(key::BACKSPACE, true)]);
    i.rub(&mut t);
    assert_eq!((t.as_str(), i.hit.is_empty()), ("hello ther", true));
    i.since = i.since.map(|s| s - std::time::Duration::from_millis(600));
    i.take(&[]);
    i.rub(&mut t);
    assert_eq!(t, "hello");
    i.take(&[Event::Key(key::BACKSPACE, false)]);
    i.rub(&mut t);
    assert_eq!(t, "hello");
    assert!(rubbed(0.0) == 1 && rubbed(0.39) == 1 && rubbed(3.0) > 100);
}
