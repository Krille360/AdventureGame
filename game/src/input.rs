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
                    // only the key that rubs out letters repeats while it is held
                    if self.held.insert(k) || k == key::BACKSPACE {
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
    }
    pub fn axis(&self) -> [f32; 2] {
        let k = |a: u16, b: u16| (self.held.contains(&a) || self.held.contains(&b)) as i32 as f32;
        let (x, z) = (k(key::D, key::RIGHT) - k(key::A, key::LEFT), k(key::W, key::UP) - k(key::S, key::DOWN));
        let l = x.hypot(z).max(1.0);
        [x / l, z / l]
    }
}
