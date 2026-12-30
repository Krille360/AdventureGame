//! The sheet all menus are written on: headings, text, lists, cards and buttons that find their own places.

use super::*;
use crate::ui::*;
use ink::ui::*;

pub type Act = Box<dyn FnOnce(&mut Play)>;
pub fn act(f: impl FnOnce(&mut Play) + 'static) -> Option<Act> {
    Some(Box::new(f))
}

// ---------- marks inside text ----------
pub fn b(t: impl std::fmt::Display) -> String {
    format!("\x02{t}\x02")
}
pub fn good(t: impl std::fmt::Display) -> String {
    format!("\x03{t}\x05")
}
pub fn bad(t: impl std::fmt::Display) -> String {
    format!("\x04{t}\x05")
}
pub fn faint(t: impl std::fmt::Display) -> String {
    format!("\x06{t}\x06")
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Skin {
    Paper,
    System,
    Board,
    Grave,
}
pub struct Look2 {
    ink: Col,
    soft: Col,
    red: Col,
    box_: Col,
    good: Col,
    bad: Col,
    faces: [usize; 3],
}
impl Skin {
    fn look(self) -> Look2 {
        match self {
            Skin::Paper => Look2 { ink: tint(0x241d2e, 1.0), soft: tint(0x6b5d63, 1.0), red: tint(0xa93a3f, 1.0), box_: tint(0xe2d5ba, 1.0), good: tint(0x4d7a3a, 1.0), bad: tint(0xa93a3f, 1.0), faces: [BODY, BOLD, HEAD_F] },
            Skin::System => Look2 { ink: tint(0xd8f1ff, 1.0), soft: tint(0x94bfe0, 1.0), red: tint(0x1f7fd0, 1.0), box_: tint(0x0f335c, 0.5), good: tint(0x8ff0b0, 1.0), bad: tint(0xff8a7a, 1.0), faces: [SYS, SYSB, SYSB] },
            Skin::Board => Look2 { ink: tint(0xefe6d2, 1.0), soft: tint(0xe2d5ba, 1.0), red: tint(0xa93a3f, 1.0), box_: tint(0xe2d5ba, 1.0), good: tint(0x4d7a3a, 1.0), bad: tint(0xa93a3f, 1.0), faces: [BODY, BOLD, HEAD_F] },
            Skin::Grave => Look2 { ink: tint(0xe6dcc8, 1.0), soft: tint(0xa99cab, 1.0), red: tint(0xa93a3f, 1.0), box_: tint(0x2a2333, 1.0), good: tint(0x8fae62, 1.0), bad: tint(0xd0605a, 1.0), faces: [BODY, BOLD, HEAD_F] },
        }
    }
}
pub struct Button {
    pub t: String,
    pub act: Option<Act>,
    pub off: bool,
    pub on: bool,
}
pub fn button(t: impl Into<String>, f: impl FnOnce(&mut Play) + 'static) -> Button {
    Button { t: t.into(), act: act(f), off: false, on: false }
}
impl Button {
    pub fn off(mut self, b: bool) -> Button {
        self.off = b;
        self
    }
    pub fn on(mut self, b: bool) -> Button {
        self.on = b;
        self
    }
}
#[derive(Default)]
pub struct Row {
    /// Two colours: metal and stone.
    pub gem: Option<(u32, u32)>,
    pub umbrella: Option<&'static str>,
    pub title: String,
    pub small: String,
    pub right: String,
    pub now: bool,
    pub off: bool,
    pub act: Option<Act>,
}
pub fn row(title: impl Into<String>, small: impl Into<String>, right: impl Into<String>, f: impl FnOnce(&mut Play) + 'static) -> Row {
    Row { title: title.into(), small: small.into(), right: right.into(), act: act(f), ..Default::default() }
}
impl Row {
    pub fn now(mut self, b: bool) -> Row {
        self.now = b;
        self
    }
    pub fn off(mut self, b: bool) -> Row {
        self.off = b;
        self
    }
    pub fn gem(mut self, metal: u32, stone: u32) -> Row {
        self.gem = Some((metal, stone));
        self
    }
}
pub struct Card {
    pub id: String,
    pub title: String,
    pub note: String,
    pub text: String,
    pub acts: Vec<Button>,
}
/// A skill: icon, name, how much it has been practised, what it does, and something to press.
#[derive(Default)]
pub struct Art {
    pub icon: &'static str,
    pub title: String,
    pub grade: Option<(&'static str, u32)>,
    pub pips: Option<(u32, f32)>,
    pub text: String,
    pub soft: String,
    pub key: String,
    pub acts: Vec<Button>,
    pub small: bool,
    pub faded: bool,
    pub boxed: bool,
    pub have: bool,
}
pub struct Note {
    pub title: String,
    pub text: String,
    pub rank: &'static str,
    pub gold: String,
    pub hunt: bool,
    pub shut: bool,
    pub act: Option<Act>,
}
pub struct Gift {
    pub rank: &'static str,
    pub hue: u32,
    pub icon: &'static str,
    pub name: &'static str,
    pub text: &'static str,
    pub small: String,
}
pub struct Trait {
    pub name: &'static str,
    pub value: u32,
    pub add: u32,
    pub text: String,
    pub act: Option<Act>,
}
pub struct Status {
    pub level: u32,
    pub ident: Vec<(&'static str, String)>,
    pub title: Option<Act>,
    pub gauges: Vec<(String, f32, String, String, [u32; 2])>,
    pub points: i32,
    pub traits: Vec<Trait>,
    /// What it all comes to, in groups. A line whose name begins with a dot tells what the one above it is made of.
    pub derived: Vec<(&'static str, Vec<(String, String)>)>,
    pub crafts: Vec<(String, u32, f32)>,
    pub worn: Vec<(&'static str, String, String)>,
}
/// A whole outfit, as a drawing.
pub struct Ware {
    /// The name of its picture, and what stands there until that has been taken.
    pub pic: String,
    pub garment: String,
    pub colour: u32,
    pub name: String,
    pub told: String,
    pub own: bool,
    pub on: bool,
    pub act: Option<Act>,
}
pub struct Rack {
    pub wares: Vec<Ware>,
    pub title: String,
    pub text: String,
    pub dyes: Vec<(u32, bool, Option<Act>)>,
    pub buy: Vec<Button>,
    pub back: Button,
    pub next: Button,
    pub count: String,
}
/// A place on the body, and what is there. Four of them stand to the left of the figure and the rest to the right.
pub struct Worn {
    pub place: &'static str,
    /// The button that uses it, for what is held in the hands.
    pub key: String,
    pub name: String,
    pub face: Face,
    /// What is told about it when it is picked. Nothing for what is only there to be seen.
    pub pick: &'static str,
    pub on: bool,
    /// Something else is worn over it.
    pub under: bool,
}
pub enum Face {
    Nothing,
    Goods(String),
    Line(&'static str, Rgb),
    Art(&'static str, u32),
}
/// One place for something that is carried.
pub struct Slot {
    pub id: String,
    /// What it is, for whoever points at it.
    pub name: String,
    /// How many. Nought for what is not counted.
    pub n: u32,
    pub key: String,
    pub on: bool,
}
/// Something one has learned, on the page where it is laid on a key.
pub struct Spell {
    pub id: &'static str,
    pub icon: &'static str,
    pub name: String,
    pub grade: Option<(&'static str, u32)>,
    pub level: (u32, f32),
    pub text: String,
    pub cost: String,
    /// The key it lies on, if it lies on one.
    pub key: String,
    /// It has a key of its own, or needs none.
    pub fixed: bool,
    pub on: bool,
}
pub struct SpellKey {
    pub at: &'static str,
    pub label: String,
    pub id: &'static str,
    pub icon: &'static str,
    pub fixed: bool,
}
pub struct Spells {
    /// Two rows of nine, as in the corner of the screen.
    pub keys: Vec<SpellKey>,
    pub known: Vec<Spell>,
    /// How many of them were learned. Those after that came with the class.
    pub learned: usize,
    pub hint: String,
}
/// What came of pressing, dragging or Shift-clicking something that is carried.
pub enum Moved {
    Pick(String),
    Belt(usize, String),
    Bag(usize),
    Lowest(String),
    Wear(String),
    /// What is worn is dragged off.
    Strip(&'static str),
    /// An ability is laid on a key, taken off one, or laid on the first that is free.
    Key(&'static str, String),
    Unkey(&'static str),
    FreeKey(String),
}
#[derive(Clone, Copy, PartialEq)]
enum From {
    Bag,
    Belt(usize),
    Body(&'static str),
    /// Out of the tome, and off one of its keys.
    Tome,
    Key(&'static str),
}
/// Something held with the mouse: what, from where, where the mouse was then, and whether it has gone from there.
struct Held {
    id: String,
    from: From,
    at: [f32; 2],
    away: bool,
}
pub enum Block {
    P(String),
    Soft(String),
    Head(String),
    Rank(&'static str, String),
    Says(String),
    List(Vec<Row>),
    Two(Vec<Row>),
    Cards(Vec<Card>),
    /// What one carries: what one wears and holds, nine places with a key each, and the bag. Things are dragged from one
    /// to the other.
    Goods { worn: Vec<Worn>, belt: Vec<Slot>, bag: Vec<Slot> },
    /// What one has learned, and the keys it lies on.
    Spells(Box<Spells>),
    /// Clothes in a shop, with pictures, and the hero with what is picked on.
    Rack(Box<Rack>),
    Tabs(Vec<Button>),
    Craft(String, u32, f32),
    Arts(Vec<Art>, bool),
    Notes(Vec<Note>),
    Slider(&'static str, String, f32, Box<dyn FnOnce(&mut Play, f32)>),
    /// A line to write in: what it is for, and the key under which it is kept.
    Input(&'static str, String),
    Trials(Vec<(bool, String)>),
    Chat { says: String, soft: String, mood: f32 },
    Gifts(Vec<Gift>),
    Legend(Vec<String>, String),
    Status(Box<Status>),
    World,
}
pub struct Sheet {
    pub title: String,
    pub skin: Skin,
    pub wide: bool,
    pub must: bool,
    pub tab: Option<usize>,
    pub pic: Option<&'static str>,
    pub body: Vec<Block>,
    pub opts: Vec<Button>,
}
impl Sheet {
    pub fn new(title: impl Into<String>, body: Vec<Block>, opts: Vec<Button>) -> Sheet {
        Sheet { title: title.into(), skin: Skin::Paper, wide: false, must: false, tab: None, pic: None, body, opts }
    }
    pub fn wide(mut self) -> Sheet {
        self.wide = true;
        self
    }
    pub fn tab(mut self, i: usize) -> Sheet {
        (self.tab, self.skin, self.wide) = (Some(i), Skin::System, true);
        self
    }
    pub fn skin(mut self, s: Skin) -> Sheet {
        self.skin = s;
        self
    }
    pub fn pic(mut self, p: &'static str) -> Sheet {
        self.pic = Some(p);
        self
    }
    pub fn must(mut self) -> Sheet {
        self.must = true;
        self
    }
}
/// The third is a tome for a mage: see `Play::book`.
pub const TABS: [(&str, &str); 9] = [("Stats", "I"), ("Skills", "K"), ("Abilities", "N"), ("Bag", "B"), ("Quests", "J"), ("Party", "P"), ("Map", "M"), ("Crafting", "C"), ("Building", "L")];
/// What the sheet remembers between pictures.
#[derive(Default)]
pub struct Desk {
    title: String,
    scroll: f32,
    high: f32,
    open: f32,
    held: Option<Held>,
    /// The name of what the mouse points at.
    about: String,
    pub typing: Option<String>,
    pub typed: String,
}
pub enum Done {
    Nothing,
    Back,
    Close,
    Tab(usize),
    Do(Act),
    Slide(Box<dyn FnOnce(&mut Play, f32)>, f32),
    Travel(usize),
    /// Something was written under a key.
    Wrote(String, String),
}
struct Pen<'a, 'b> {
    ui: &'a mut Ui,
    look: Look2,
    skin: Skin,
    done: &'b mut Done,
    draw: bool,
}
type Span = (String, usize, Option<Col>, bool);

impl Pen<'_, '_> {
    /// Splits marked text into words with their face and colour.
    fn spans(&self, t: &str, base: Col) -> Vec<Span> {
        let mut out: Vec<Span> = Vec::new();
        let (mut bold, mut c, mut cap) = (false, base, false);
        let mut cur = String::new();
        let faces = self.look.faces;
        let strong = if self.skin == Skin::System { tint(0xffffff, 1.0) } else { base };
        let flush = |cur: &mut String, out: &mut Vec<Span>, bold: bool, c: Col, cap: bool| {
            if !cur.is_empty() {
                out.push((std::mem::take(cur), if bold || cap { faces[1] } else { faces[0] }, Some(if bold { strong } else { c }), cap));
            }
        };
        for ch in t.chars() {
            match ch {
                '\x02'..='\x07' => {
                    flush(&mut cur, &mut out, bold, c, cap);
                    match ch {
                        '\x02' => bold = !bold,
                        '\x03' => c = self.look.good,
                        '\x04' => c = self.look.bad,
                        '\x05' => c = base,
                        '\x06' => c = if c == base { [base[0], base[1], base[2], base[3] * 0.72] } else { base },
                        _ => cap = !cap,
                    }
                }
                ' ' if !cap => {
                    cur.push(' ');
                    flush(&mut cur, &mut out, bold, c, cap);
                }
                '\n' => {
                    flush(&mut cur, &mut out, bold, c, cap);
                    out.push(("\n".into(), 0, None, false));
                }
                c => cur.push(c),
            }
        }
        flush(&mut cur, &mut out, bold, c, cap);
        out
    }
    /// Text with marks, broken into lines. Gives the height.
    #[allow(clippy::too_many_arguments)]
    fn rich(&mut self, x: f32, y: f32, w: f32, size: f32, high: f32, c: Col, t: &str) -> f32 {
        let l = self.spans(t, c);
        let (mut at, mut line) = (0.0, 0.0f32);
        let mut i = 0;
        while i < l.len() {
            if l[i].0 == "\n" {
                (at, line) = (0.0, line + 1.0);
                i += 1;
                continue;
            }
            // pieces without a space between them stay together
            let mut j = i;
            let mut wide = 0.0;
            while j < l.len() && l[j].0 != "\n" {
                wide += self.ui.width(l[j].1, if l[j].3 { size * 0.76 } else { size }, l[j].0.trim_end()) + if l[j].3 { 12.0 } else { 0.0 };
                j += 1;
                if l[j - 1].0.ends_with(' ') || l[j - 1].3 {
                    break;
                }
            }
            if at > 0.0 && at + wide > w {
                (at, line) = (0.0, line + 1.0);
            }
            for s in &l[i..j] {
                let foot = y + (line + 0.5) * size * high + size * 0.36;
                if s.3 {
                    let z = size * 0.76;
                    let q = self.ui.width(s.1, z, &s.0) + 12.0;
                    if self.draw {
                        let r = rect(x + at, foot - z * 1.12, q, z * 1.62);
                        self.cap(r, z, &s.0);
                    }
                    at += q + 3.0;
                } else {
                    if self.draw {
                        self.ui.text(x + at, foot, s.1, size, Align::Left, s.2.unwrap_or(c), &s.0);
                    }
                    at += self.ui.width(s.1, size, &s.0);
                }
            }
            i = j;
        }
        (line + 1.0) * size * high
    }
    /// The little plate a key is written on.
    fn cap(&mut self, r: Rect, size: f32, t: &str) {
        if self.skin == Skin::System {
            self.ui.panel(r, 3.0, tint(0xd8f1ff, 0.12));
            self.ui.text(r.x + r.w * 0.5, r.y + r.h * 0.5 + size * 0.36, SYS, size, Align::Mid, tint(0xbfe8ff, 1.0), t);
        } else {
            self.ui.panel(rect(r.x, r.y + 1.5, r.w, r.h), 3.0, tint(0xa99b7e, 1.0));
            self.ui.panel(r, 3.0, tint(0xefe6d2, 1.0));
            self.ui.text(r.x + r.w * 0.5, r.y + r.h * 0.5 + size * 0.36, BOLD, size, Align::Mid, tint(0x241d2e, 1.0), t);
        }
    }
    fn hit(&mut self, r: Rect, a: Option<Act>) {
        if self.draw && self.ui.pressed(r) {
            if let Some(a) = a {
                *self.done = Done::Do(a);
            }
        }
    }
    fn size_of(&self, t: &str, size: f32, px: f32) -> f32 {
        self.ui.width(self.look.faces[1], size, t) + px * 2.0
    }
    /// A solid button. `main` stands out from the others.
    fn press(&mut self, r: Rect, b: Button, size: f32, main: bool) {
        if !self.draw {
            return;
        }
        let over = !b.off && self.ui.over(r);
        let (back, ink) = match self.skin {
            Skin::System if b.off => (tint(0x12304f, 1.0), tint(0x6d90ad, 1.0)),
            Skin::System => (if over { tint(0x1f9dff, 1.0) } else if main { tint(0x1f7fd0, 1.0) } else { tint(0x134372, 1.0) }, tint(0xe6f6ff, 1.0)),
            _ => (if over != main { self.look.red } else { tint(0x241d2e, 1.0) }, tint(0xefe6d2, 1.0)),
        };
        let see = if b.off && self.skin != Skin::System { 0.4 } else { 1.0 };
        if over && self.skin == Skin::System {
            self.ui.glow(r, 0.0, 12.0, tint(0x1f9dff, 0.45));
        }
        self.ui.fill(r, [back[0], back[1], back[2], back[3] * see]);
        self.ui.text(r.x + r.w * 0.5, r.y + r.h * 0.5 + size * 0.36, self.look.faces[1], size, Align::Mid, [ink[0], ink[1], ink[2], see], &b.t);
        if !b.off {
            self.hit(r, b.act);
        }
    }
    /// Small keys and tabs: pale, and lit when chosen.
    fn chip(&mut self, r: Rect, b: Button, size: f32) {
        if !self.draw {
            return;
        }
        let over = !b.off && self.ui.over(r);
        let sys = self.skin == Skin::System;
        let (back, ink) = if sys {
            if b.on || over { (tint(0x1f9dff, 1.0), tint(0xffffff, 1.0)) } else { (tint(0x0b2a4d, 1.0), tint(0xa9dcff, 1.0)) }
        } else if b.on || over {
            (self.look.red, tint(0xefe6d2, 1.0))
        } else {
            (tint(0xe2d5ba, 1.0), tint(0x241d2e, 1.0))
        };
        if b.on && sys {
            self.ui.glow(r, 0.0, 8.0, tint(0x1f9dff, 0.5));
        }
        self.ui.fill(r, back);
        if sys {
            self.ui.frame(r, 0.0, 1.0, tint(0x4fc3ff, 0.25));
        }
        self.ui.text(r.x + r.w * 0.5, r.y + r.h * 0.5 + size * 0.36, self.look.faces[1], size, Align::Mid, ink, &b.t);
        self.hit(r, b.act);
    }
    /// Buttons side by side, broken into rows.
    fn buttons(&mut self, x: f32, y: f32, w: f32, l: Vec<Button>, size: f32, pad: [f32; 2], main: bool) -> f32 {
        let (mut at, mut top) = (0.0, y);
        let h = size * 1.45 + pad[1] * 2.0;
        let n = l.len();
        for (i, b) in l.into_iter().enumerate() {
            let bw = self.size_of(&b.t, size, pad[0]).min(w);
            if at > 0.0 && at + bw > w {
                at = 0.0;
                top += h + 8.0;
            }
            if main {
                self.press(rect(x + at, top, bw, h), b, size, i == 0);
            } else {
                self.chip(rect(x + at, top, bw, h), b, size);
            }
            at += bw + if main { 8.0 } else { 5.0 };
        }
        if n == 0 { 0.0 } else { top + h - y }
    }
    fn list_row(&mut self, x: f32, y: f32, w: f32, r: Row) -> f32 {
        let sys = self.skin == Skin::System;
        let size = 15.0;
        let left = if r.gem.is_some() { 44.0 } else if r.umbrella.is_some() { 66.0 } else { 0.0 };
        let right = if r.right.is_empty() { 0.0 } else { self.ui.width(self.look.faces[0], 12.5, &r.right).min(w * 0.45) + 14.0 };
        let tw = w - 32.0 - left - right;
        let mut o = Pen { ui: self.ui, look: self.skin.look(), skin: self.skin, done: self.done, draw: false };
        let th = if r.title.is_empty() { 0.0 } else { o.rich(0., 0., tw, size, 1.45, [0.0; 4], &b(&r.title)) };
        let sh = if r.small.is_empty() { 0.0 } else { o.rich(0., 0., tw, 12.5, 1.45, [0.0; 4], &r.small) };
        let h = (th + sh + 18.0).max(if r.umbrella.is_some() { 70.0 } else { 0.0 });
        if !self.draw {
            return h;
        }
        let q = rect(x, y, w, h);
        let over = !r.off && self.ui.over(q);
        let see = if r.off { 0.4 } else { 1.0 };
        let fade = self.ui.fade;
        self.ui.fade *= see;
        let (back, ink) = match (sys, over) {
            (true, true) => (tint(0x1f5f9f, 1.0), tint(0xffffff, 1.0)),
            (true, false) => (tint(0x0f335c, 0.5), tint(0xe6f6ff, 1.0)),
            (false, true) => (tint(0x241d2e, 1.0), tint(0xefe6d2, 1.0)),
            _ if self.skin == Skin::Grave => (self.look.box_, self.look.ink),
            _ => (tint(0xe2d5ba, 1.0), tint(0x241d2e, 1.0)),
        };
        self.ui.fill(q, back);
        if sys {
            self.ui.frame(q, 0.0, 1.0, tint(0x4fc3ff, 0.2));
        }
        if r.now {
            self.ui.fill(rect(x, y, if sys { 4.0 } else { 5.0 }, h), if sys { tint(0x7fe0ff, 1.0) } else { tint(0xa93a3f, 1.0) });
        }
        if let Some((metal, stone)) = r.gem {
            let (cx, cy) = (x + 31.0, y + h * 0.5);
            for (k, c) in [(15.3, stone), (11.2, metal)] {
                self.ui.shape(&[[cx, cy - k], [cx + k, cy], [cx, cy + k], [cx - k, cy]], tint(c, 1.0), tint(c, 1.0));
            }
        }
        if let Some(u) = r.umbrella {
            self.ui.round_picture(x + 42.0, y + h * 0.5, 26.0, &format!("parasol.{u}"), [0.0, 0.0, 1.0, 1.0], 0.0);
            self.ui.circle(x + 42.0, y + h * 0.5, 27.0, 2.0, tint(0x241d2e, 1.0));
        }
        let y0 = y + (h - th - sh) * 0.5;
        let strong = self.look.faces[1];
        let _ = strong;
        self.rich(x + 16.0 + left, y0, tw, size, 1.45, ink, &b(&r.title));
        let pale = [ink[0], ink[1], ink[2], 0.8];
        self.rich(x + 16.0 + left, y0 + th, tw, 12.5, 1.45, pale, &r.small);
        if !r.right.is_empty() {
            self.ui.text(x + w - 16.0, y + h * 0.5 + 4.5, self.look.faces[0], 12.5, Align::Right, pale, &r.right);
        }
        self.ui.fade = fade;
        if !r.off {
            self.hit(q, r.act);
        }
        h
    }
    fn rows(&mut self, x: f32, y: f32, w: f32, l: Vec<Row>, two: bool) -> f32 {
        let mut top = y;
        if !two {
            for r in l {
                top += self.list_row(x, top, w, r) + 6.0;
            }
            return top - y - 6.0;
        }
        let half = (w - 6.0) * 0.5;
        let mut l = l.into_iter();
        while let Some(a) = l.next() {
            let mut h = self.list_row(x, top, half, a);
            if let Some(b) = l.next() {
                h = h.max(self.list_row(x + half + 6.0, top, half, b));
            }
            top += h + 6.0;
        }
        top - y - 6.0
    }
    fn cards(&mut self, x: f32, y: f32, w: f32, l: Vec<Card>) -> f32 {
        let n = (((w + 8.0) / 238.0) as usize).max(1);
        let cw = (w - 8.0 * (n as f32 - 1.0)) / n as f32;
        let sys = self.skin == Skin::System;
        let mut top = y;
        let mut l = l.into_iter().peekable();
        while l.peek().is_some() {
            let line: Vec<Card> = l.by_ref().take(n).collect();
            // all cards of a line are as tall as the tallest
            let mut wide = Vec::new();
            let mut high = 58.0f32;
            for c in &line {
                let bw = c.acts.iter().map(|b| self.size_of(&b.t, 13.0, 10.0)).fold(0.0, f32::max);
                let tw = cw - 20.0 - 52.0 - if bw > 0.0 { bw + 10.0 } else { 0.0 };
                let mut o = Pen { ui: self.ui, look: self.skin.look(), skin: self.skin, done: self.done, draw: false };
                let title = format!("{}{}", b(&c.title), if c.note.is_empty() { String::new() } else { faint(format!(" {}", c.note)) });
                let th = o.rich(0., 0., tw, 14.0, 1.2, [0.0; 4], &title);
                let sh = if c.text.is_empty() { 0.0 } else { o.rich(0., 0., tw, 12.0, 1.25, [0.0; 4], &c.text) };
                let ah = c.acts.len() as f32 * 34.9 - 4.0;
                high = high.max(th + sh + 16.0).max(ah + 16.0);
                wide.push((bw, tw, th, sh, ah, title));
            }
            if self.draw {
                for (i, (c, m)) in line.into_iter().zip(wide).enumerate() {
                    let r = rect(x + i as f32 * (cw + 8.0), top, cw, high);
                    self.ui.fill(r, self.look.box_);
                    if sys {
                        self.ui.frame(r, 0.0, 1.0, tint(0x4fc3ff, 0.2));
                    }
                    goods(self.ui, rect(r.x + 10.0, r.y + high * 0.5 - 21.0, 42.0, 42.0), &c.id, 1.0);
                    let y0 = r.y + (high - m.2 - m.3) * 0.5;
                    let ink = self.look.ink;
                    self.rich(r.x + 62.0, y0, m.1, 14.0, 1.2, ink, &m.5);
                    let pale = if sys { self.look.soft } else { tint(0x5f5258, 1.0) };
                    self.rich(r.x + 62.0, y0 + m.2, m.1, 12.0, 1.25, pale, &c.text);
                    let bx = r.x + cw - 10.0 - m.0;
                    let mut by = r.y + (high - m.4) * 0.5;
                    for a in c.acts {
                        self.press(rect(bx, by, m.0, 30.9), a, 13.0, false);
                        by += 34.9;
                    }
                }
            }
            top += high + 8.0;
        }
        (top - y - 8.0).max(0.0)
    }
    /// The hero to the left with what is picked on, and the rack to the right.
    fn rack(&mut self, x: f32, y: f32, w: f32, r: Rack) {
        let ink = self.look.ink;
        let soft = self.look.soft;
        let fig = rect(x, y, 226.0, 323.0);
        self.ui.fill(fig, tint(0x241d2e, 1.0));
        self.ui.fill(fig.inset(3.0), tint(0x0d2747, 1.0));
        self.ui.picture(fig.inset(3.0), "try", [0.0, 1.0, 1.0, 0.0], [1.0; 4]);
        let mut top = fig.y + fig.h + 6.0;
        top += self.rich(x, top, fig.w, 16.0, 1.2, ink, &b(&r.title));
        top += self.rich(x, top + 2.0, fig.w, 12.5, 1.3, soft, &r.text) + 10.0;
        for (i, (c, on, a)) in r.dyes.into_iter().enumerate() {
            let q = rect(x + i as f32 * 22.6, top, 20.0, 20.0);
            let over = self.ui.over(q);
            self.ui.panel(q, 3.0, if on || over { tint(0xa93a3f, 1.0) } else { tint(0x241d2e, 1.0) });
            self.ui.panel(q.inset(if on { 3.0 } else { 1.5 }), 2.0, tint(c, 1.0));
            self.hit(q, a);
        }
        self.buttons(x, top + 28.0, fig.w, r.buy, 15.0, [16.0, 9.0], true);
        // eight pieces, each with its picture, its name and its price
        let (left, gap) = (x + fig.w + 26.0, 10.0);
        let cw = (w - fig.w - 26.0 - gap * 3.0) / 4.0;
        for (i, a) in r.wares.into_iter().enumerate() {
            let q = rect(left + (i % 4) as f32 * (cw + gap), y + (i / 4) as f32 * 212.0, cw, 202.0);
            let over = self.ui.over(q);
            self.ui.fill(q, tint(if a.on { 0x241d2e } else if over { 0xfff6e0 } else { 0xe2d5ba }, 1.0));
            let pic = rect(q.x + 5.0, q.y + 5.0, cw - 10.0, 146.0);
            self.ui.fill(pic, tint(0xa2a39b, 1.0));
            if self.ui.has_picture(&a.pic) {
                // the pictures are square: what is above and below the middle is left out
                let k = (1.0 - pic.h / pic.w).max(0.0) * 0.5;
                self.ui.picture(pic, &a.pic, [0.0, 1.0 - k, 1.0, k], [1.0; 4]);
            } else {
                goods(self.ui,rect(pic.x+(pic.w-140.)*0.5,pic.y,140.,140.),&a.garment,1.);
            }
            self.ui.fill(rect(pic.x, pic.y + pic.h - 4.0, pic.w, 4.0), tint(a.colour, 1.0));
            let ink = if a.on { tint(0xefe6d2, 1.0) } else { ink };
            let size = (13.5 * (cw - 14.0) / self.ui.width(BOLD, 13.5, &a.name)).min(13.5);
            self.ui.text(q.x + 8.0, q.y + 170.0, BOLD, size, Align::Left, ink, &a.name);
            if !a.own {
                self.ui.art(rect(q.x + 8.0, q.y + 177.0, 16.0, 16.0), 38.0, icons::art("coin", false), 1.0);
            }
            let good = if a.on { 0xf3dfa8 } else { 0x4f6b35 };
            self.ui.text(q.x + if a.own { 8.0 } else { 28.0 }, q.y + 190.0, BODY, 13.0, Align::Left, if a.own { tint(good, 1.0) } else { ink }, &a.told);
            self.hit(q, a.act);
        }
        let foot = y + 212.0 * 2.0 + 6.0;
        self.press(rect(left, foot, 100.0, 32.0), r.back, 14.0, false);
        self.ui.text(left + (w - fig.w - 26.0) * 0.5, foot + 21.0, BODY, 14.0, Align::Mid, soft, &r.count);
        self.press(rect(x + w - 100.0, foot, 100.0, 32.0), r.next, 14.0, false);
    }
    fn art(&mut self, x: f32, y: f32, w: f32, a: Art) -> f32 {
        let pad = if a.boxed { 8.0 } else { 0.0 };
        let sys = self.skin == Skin::System;
        let size = if a.small { 12.0 } else { 13.0 };
        let bp = if a.small { [8.0, 4.0] } else { [10.0, 7.0] };
        let bw: f32 = a.acts.iter().map(|b| self.size_of(&b.t, size, bp[0]) + 4.0).sum::<f32>() + if a.key.is_empty() { 0.0 } else { self.ui.width(self.look.faces[1], 11.0, &a.key) + 18.0 };
        let stacked = a.small && bw > w * 0.38;
        let bw = if stacked { 0.0 } else { bw };
        let tw = w - 56.0 - pad * 2.0 - if bw > 0.0 { bw + 12.0 } else { 0.0 };
        let mut th = 15.0 * 1.45;
        let mut o = Pen { ui: self.ui, look: self.skin.look(), skin: self.skin, done: self.done, draw: false };
        let ph = o.rich(0., 0., tw, 13.5, 1.35, [0.0; 4], &a.text);
        let sh = if a.soft.is_empty() { 0.0 } else { o.rich(0., 0., tw, 13.5, 1.35, [0.0; 4], &a.soft) };
        th += ph + sh;
        let mut extra = 0.0;
        if stacked {
            let mut used = 0.0;
            for b in &a.acts {
                let width = self.size_of(&b.t, size, bp[0]);
                if used + width > tw { used = 0.0; }
                if used == 0.0 { extra += size * 1.45 + bp[1] * 2.0 + 5.0; }
                used += width + 4.0;
            }
        }
        let h = th.max(44.0) + pad * 2.0 + extra;
        if !self.draw {
            return h;
        }
        let fade = self.ui.fade;
        if a.faded {
            self.ui.fade *= 0.62;
        }
        let r = rect(x, y, w, h);
        if a.boxed && !a.have {
            self.ui.fill(r, self.look.box_);
        } else if a.have && sys {
            self.ui.fill(r, tint(0x1f9dff, 0.18));
            self.ui.frame(r, 0.0, 1.5, tint(0x61cbff, 0.9));
        } else if a.have {
            self.ui.frame(r, 0.0, 2.0, self.look.box_);
        }
        let i = rect(x + pad, y + pad + if a.boxed { 0.0 } else { (h - 44.0) * 0.5 }, 44.0, 44.0);
        self.ui.fill(i, if sys { tint(0x0b2a4d, 1.0) } else { tint(0x241d2e, 1.0) });
        if sys {
            self.ui.frame(i, 0.0, 1.0, tint(0x4fc3ff, 0.4));
        }
        self.ui.icon(i.inset(7.0), icons::line(a.icon), 2.2, if sys { tint(0xbff0ff, 1.0) } else { tint(0xefe6d2, 1.0) });
        let (tx, mut ty) = (x + pad + 56.0, y + pad + if a.boxed || stacked { 0.0 } else { (h - th) * 0.5 });
        let strong = if sys { tint(0xffffff, 1.0) } else { self.look.ink };
        let mut nx = tx + self.ui.text(tx, ty + 16.0, self.look.faces[1], 15.0, Align::Left, strong, &a.title);
        if let Some((g, c)) = a.grade {
            self.ui.fill(rect(nx + 8.0, ty + 1.5, 22.0, 19.0), tint(c, 1.0));
            self.ui.text(nx + 19.0, ty + 16.0, HEAD_F, 14.0, Align::Mid, tint(0x1c1424, 1.0), g);
            nx += 32.0;
        }
        if let Some((l, k)) = a.pips {
            for i in 0..10u32 {
                let p = rect(nx + 12.0 + i as f32 * 12.0, ty + 6.5, 9.0, 9.0);
                let (lit, dull, edge) = if sys { (tint(0x7fe0ff, 1.0), tint(0x4fc3ff, 0.12), tint(0x4fc3ff, 0.33)) } else { (tint(0xd9a441, 1.0), tint(0x000000, 0.13), tint(0x241d2e, 0.4)) };
                self.ui.fill(p, if i < l { lit } else { dull });
                if i == l && k > 0.0 {
                    self.ui.fill(rect(p.x, p.y, 9.0 * k, 9.0), lit);
                }
                self.ui.frame(p, 0.0, 1.0, edge);
            }
        }
        ty += 21.75;
        let c = if sys { tint(0xb9d9ee, 1.0) } else { self.look.ink };
        self.rich(tx, ty, tw, 13.5, 1.35, c, &a.text);
        let soft = self.look.soft;
        self.rich(tx, ty + ph, tw, 13.5, 1.35, soft, &a.soft);
        let mut bx = x + w - pad - bw;
        let bh = size * 1.45 + bp[1] * 2.0;
        let by = if a.boxed { y + pad } else { y + (h - bh) * 0.5 };
        if !a.key.is_empty() {
            let kw = self.ui.width(self.look.faces[1], 11.0, &a.key) + 14.0;
            self.cap(rect(x + w - pad - kw, y + h * 0.5 - 9.0, kw, 18.0), 11.0, &a.key);
        }
        let mut by = by;
        if stacked { bx = tx; by = y + h - extra - pad + 4.0; }
        for b in a.acts {
            let w = self.size_of(&b.t, size, bp[0]);
            if stacked && bx > tx && bx + w > tx + tw { bx = tx; by += bh + 5.0; }
            if a.small {
                self.chip(rect(bx, by, w, bh), b, size);
            } else {
                self.press(rect(bx, by, w, bh), b, size, false);
            }
            bx += w + 4.0;
        }
        self.ui.fade = fade;
        h
    }
    fn notes(&mut self, x: f32, y: f32, w: f32, l: Vec<Note>) -> f32 {
        let inner = w - 42.0;
        let n = (((inner + 14.0) / 194.0) as usize).max(1);
        let cw = (inner - 14.0 * (n as f32 - 1.0)) / n as f32;
        let rows = l.len().div_ceil(n);
        let high = 158.0;
        let h = 50.0 + rows as f32 * high + (rows as f32 - 1.0).max(0.0) * 18.0;
        if !self.draw {
            return h;
        }
        self.ui.fill(rect(x, y, w, h), tint(0xa97d53, 1.0));
        for j in 0..(h / 11.0) as i32 {
            for i in 0..(w / 9.0) as i32 {
                let (a, b) = (x + 5.0 + i as f32 * 9.0, y + 6.0 + j as f32 * 11.0);
                if self.seen(b) {
                    self.ui.fill(rect(a, b, 1.7, 1.7), tint(0x8a6240, 0.8));
                }
            }
        }
        self.ui.frame(rect(x, y, w, h), 0.0, 5.0, tint(0x3a2520, 1.0));
        let mut top = None;
        for (i, note) in l.into_iter().enumerate() {
            let r = rect(x + 21.0 + (i % n) as f32 * (cw + 14.0), y + 25.0 + (i / n) as f32 * (high + 18.0), cw, high);
            if !self.seen(r.y) && !self.seen(r.y + high) {
                continue;
            }
            if self.ui.over(r) {
                top = Some((r, note));
            } else {
                let lean = ((i * 37 % 7) as f32 - 3.0) * 0.55f32.to_radians();
                self.note(r, lean, &note, false);
            }
        }
        if let Some((r, note)) = top {
            self.note(r.inset(-4.0), 0.0, &note, true);
            self.hit(r, note.act);
        }
        h
    }
    fn seen(&self, y: f32) -> bool {
        y > -40.0 && y < self.ui.h + 40.0
    }
    fn note(&mut self, r: Rect, lean: f32, n: &Note, up: bool) {
        let [mx, my] = r.mid();
        let (s, c) = lean.sin_cos();
        let q = |x: f32, y: f32| [mx + (x - mx) * c - (y - my) * s, my + (x - mx) * s + (y - my) * c];
        let four = |r: Rect| [q(r.x, r.y), q(r.x + r.w, r.y), q(r.x + r.w, r.y + r.h), q(r.x, r.y + r.h)];
        let sh = four(rect(r.x + 3.0, r.y + 5.0, r.w, r.h));
        self.ui.shape(&sh, tint(0, 0.33), tint(0, 0.33));
        let mut paper = tint(if up { 0xfffaf0 } else if n.hunt { 0xe6d7ae } else { 0xf4ead4 }, 1.0);
        if n.shut {
            paper = mix(paper, tint(0x8d8578, 1.0), 0.38);
        }
        self.ui.shape(&four(r), paper, paper);
        let p = q(mx, r.y + 13.5);
        self.ui.disc(p[0], p[1], 7.5, tint(0x241d2e, 1.0));
        self.ui.disc(p[0], p[1], 5.5, tint(0xa93a3f, 1.0));
        let ink = tint(0x241d2e, 1.0);
        let l = self.ui.wrap(HEAD_F, 17.0, r.w - 28.0, &n.title);
        let mut y = r.y + 24.0;
        for t in &l {
            let p = q(r.x + 14.0, y + 15.0);
            self.ui.text(p[0], p[1], HEAD_F, 17.0, Align::Left, ink, t);
            y += 19.6;
        }
        y += 5.0;
        for t in self.ui.wrap(BODY, 13.0, r.w - 28.0, &n.text) {
            let p = q(r.x + 14.0, y + 12.0);
            self.ui.text(p[0], p[1], BODY, 13.0, Align::Left, ink, &t);
            y += 16.9;
        }
        let p = q(r.x + 14.0, r.y + r.h - 17.0);
        self.ui.text(p[0], p[1], HEAD_F, 22.0, Align::Left, tint(if n.rank.len() > 1 { 0xa93a3f } else { 0x35507f }, 1.0), n.rank);
        let p = q(r.x + r.w - 14.0, r.y + r.h - 17.0);
        self.ui.text(p[0], p[1], BOLD, 15.0, Align::Right, tint(0x7a5a1c, 1.0), &n.gold);
    }
    fn craft(&mut self, x: f32, y: f32, w: f32, name: &str, l: u32, k: f32) -> f32 {
        if self.draw {
            let sys = self.skin == Skin::System;
            let ink = if sys { tint(0xffffff, 1.0) } else { self.look.ink };
            self.ui.text(x, y + 15.5, self.look.faces[1], 14.0, Align::Left, ink, name);
            self.ui.text(x + w, y + 15.5, self.look.faces[0], 14.0, Align::Right, self.look.ink, &format!("{l} / 20"));
            let r = rect(x, y + 26.0, w, 9.0);
            self.ui.fill(r, if sys { tint(0x4fc3ff, 0.4) } else { tint(0x241d2e, 1.0) });
            self.ui.fill(r.inset(2.0), if sys { tint(0x0f335c, 1.0) } else { tint(0xe2d5ba, 1.0) });
            let i = r.inset(2.0);
            self.ui.fill(rect(i.x, i.y, i.w * k, i.h), if sys { tint(0x4fc3ff, 1.0) } else { tint(0xa93a3f, 1.0) });
        }
        39.0
    }
    fn status(&mut self, x: f32, y: f32, w: f32, s: Status) -> f32 {
        // three columns: the figure, who one is, and the five traits
        let c = [212.0, (w - 212.0 - 44.0) / 2.25, (w - 212.0 - 44.0) / 2.25 * 1.25];
        let (x1, x2) = (x + c[0] + 22.0, x + c[0] + c[1] + 44.0);
        let line = tint(0x4fc3ff, 0.33);
        let mut heights = Vec::new();
        for t in &s.traits {
            let n = self.ui.wrap(SYS, 12.0, c[2] - 28.0, &t.text).len() as f32;
            heights.push(37.0 + n * 15.0);
        }
        let ab = 14.0 + 26.0 + heights.iter().sum::<f32>();
        let ident = s.ident.len() as f32 * 25.75 + 8.0 + s.gauges.len() as f32 * 44.5;
        let up = ab.max(ident).max(302.0);
        let rows = s.derived.iter().map(|g| g.1.len()).max().unwrap_or(0) as f32;
        let sums = 38.0 + rows * 21.0 + 8.0;
        let rest = 12.0 + sums + 12.0 + 39.0 + 12.0 + 73.0;
        if !self.draw {
            return up + rest;
        }
        let white = tint(0xffffff, 1.0);
        let pale = tint(0x94bfe0, 1.0);
        let fig = rect(x, y, c[0], 302.0);
        self.ui.glow(fig, 0.0, 16.0, tint(0x1f9dff, 0.28));
        self.ui.fill(fig, tint(0x0d2747, 1.0));
        self.ui.picture(fig, "figure", [0.0, 1.0, 1.0, 0.0], [1.0; 4]);
        for i in 0..60 {
            self.ui.fill(rect(fig.x, fig.y + i as f32 * 5.0, fig.w, 1.0), tint(0x4fc3ff, 0.07));
        }
        self.ui.shaded(rect(fig.x, fig.y + 180.0, fig.w, 122.0), 0.0, tint(0x071a33, 0.0), tint(0x071a33, 0.9));
        self.ui.frame(fig, 0.0, 1.0, tint(0x4fc3ff, 0.6));
        let lw = self.ui.text(fig.x + 12.0, fig.y + 284.0, SYS, 16.0, Align::Left, pale, "Level");
        self.ui.shine(fig.x + 20.0 + lw, fig.y + 284.0, SYSB, 58.0, Align::Left, white, tint(0x5fc8ff, 1.0), &s.level.to_string());
        // who one is
        let mut yy = y;
        let gap = s.ident.iter().map(|i| self.ui.width(SYS, 15.0, i.0)).fold(0.0, f32::max) + 14.0;
        let mut title = s.title;
        for (k, v) in &s.ident {
            self.ui.text(x1, yy + 16.0, SYS, 15.0, Align::Left, pale, k);
            if *k == "Title" {
                let v = &format!("{v}  ›");
                let tw = self.ui.width(SYSB, 15.0, v) + 12.0;
                let r = rect(x1 + gap, yy, tw, 23.0);
                let over = self.ui.over(r);
                let caption = if over { "Cosmetic · click to change" } else { v.as_str() };
                self.ui.shine(x1 + gap + 6.0, yy + 16.0, SYSB, 15.0, Align::Left, if over { white } else { tint(0xffe08a, 1.0) }, tint(0xffcf4a, 0.5), caption);
                for i in 0..(tw / 6.0) as i32 {
                    self.ui.fill(rect(r.x + i as f32 * 6.0, r.y + 22.0, 3.5, 1.0), tint(0xffe08a, 0.55));
                }
                let t = title.take();
                self.hit(r, t);
            } else {
                let coin = *k == "Gold";
                if coin {
                    self.ui.art(rect(x1 + gap, yy + 2.0, 18.0, 18.0), 38.0, icons::art("coin", false), 1.0);
                }
                self.ui.text(x1 + gap + if coin { 23.0 } else { 0.0 }, yy + 16.0, SYSB, 15.0, Align::Left, white, v);
            }
            yy += 25.75;
        }
        yy += 8.0;
        for (name, k, a, b, cs) in &s.gauges {
            self.ui.text(x1, yy + 17.0, SYS, 14.0, Align::Left, self.look.ink, name);
            let r = rect(x1 + 84.0, yy + 5.0, c[1] - 84.0, 13.0);
            let skew = |r: Rect| [[r.x + 2.1, r.y], [r.x + r.w + 2.1, r.y], [r.x + r.w - 2.1, r.y + r.h], [r.x - 2.1, r.y + r.h]];
            self.ui.shape(&skew(r), tint(0x4fc3ff, 0.33), tint(0x4fc3ff, 0.33));
            let i = r.inset(1.0);
            self.ui.shape(&skew(i), tint(0x0b2a4d, 1.0), tint(0x0b2a4d, 1.0));
            let f = rect(i.x, i.y, i.w * k.clamp(0.0, 1.0), i.h);
            if f.w > 1.0 {
                self.ui.blend(&skew(f), |p| mix(tint(cs[0], 1.0), tint(cs[1], 1.0), (p[0] - i.x) / i.w));
            }
            let bw = self.ui.width(SYS, 12.0, &format!(" / {b}"));
            self.ui.text(x1 + c[1], yy + 36.0, SYS, 12.0, Align::Right, pale, &format!(" / {b}"));
            self.ui.text(x1 + c[1] - bw, yy + 36.0, SYSB, 14.0, Align::Right, white, a);
            yy += 44.5;
        }
        // the traits
        let r = rect(x2, y, c[2], ab);
        self.ui.fill(r, tint(0x0f335c, 0.33));
        self.ui.frame(r, 0.0, 1.0, line);
        let (tx, tw) = (x2 + 14.0, c[2] - 28.0);
        self.ui.text(tx, y + 27.0, SYSB, 17.0, Align::Left, tint(0x9fe3ff, 1.0), "Abilities");
        let gold = if s.points > 0 { tint(0xffe08a, 1.0) } else { pale };
        let nw = self.ui.width(SYSB, 20.0, &s.points.to_string());
        self.ui.shine(tx + tw, y + 28.0, SYSB, 20.0, Align::Right, gold, tint(0xffcf4a, if s.points > 0 { 0.6 } else { 0.0 }), &s.points.to_string());
        self.ui.text(tx + tw - nw - 5.0, y + 28.0, SYSB, 15.0, Align::Right, gold, "Points");
        let mut yy = y + 37.0;
        for (t, h) in s.traits.into_iter().zip(heights) {
            self.ui.fill(rect(tx, yy, tw, 1.0), tint(0x4fc3ff, 0.13));
            self.ui.text(tx, yy + 24.0, SYSB, 16.0, Align::Left, tint(0xcfeeff, 1.0), t.name);
            self.ui.shine(tx + tw - 94.0, yy + 26.0, SYSB, 23.0, Align::Right, white, tint(0x5fc8ff, 0.7), &t.value.to_string());
            if t.add > 0 {
                self.ui.text(tx + tw - 86.0, yy + 25.0, SYSB, 12.5, Align::Left, tint(0x8ff0b0, 1.0), &format!("+{}", t.add));
            }
            let off = t.act.is_none();
            self.press(rect(tx + tw - 34.0, yy + 4.0, 32.0, 30.0), Button { t: "+".into(), act: t.act, off, on: false }, 19.0, false);
            self.ui.paragraph(tx, yy + 34.0, tw, SYS, 12.0, 1.25, tint(0x86b3d4, 1.0), &t.text);
            yy += h;
        }
        // what it all comes to
        let mut yy = y + up + 12.0;
        let cell = |p: &mut Self, r: Rect, a: &str, b: &str, size: f32, e: &str| {
            p.ui.fill(r, tint(0x0f335c, 0.4));
            p.ui.fill(rect(r.x, r.y, 2.0, r.h), tint(0x4fc3ff, 1.0));
            p.ui.text(r.x + 14.0, r.y + 18.0, SYS, 12.0, Align::Left, pale, a);
            p.ui.text(r.x + 14.0, r.y + 41.0, SYSB, size, Align::Left, tint(0xffffff, 1.0), b);
            if !e.is_empty() {
                p.ui.text(r.x + 14.0, r.y + 61.0, SYS, 12.0, Align::Left, tint(0x7fe0ff, 1.0), e);
            }
        };
        let n = s.derived.len() as f32;
        let dw = (w - 12.0 * (n - 1.0)) / n;
        for (i, (name, l)) in s.derived.iter().enumerate() {
            let r = rect(x + i as f32 * (dw + 12.0), yy, dw, sums);
            self.ui.fill(r, tint(0x0f335c, 0.4));
            self.ui.fill(rect(r.x, r.y, 2.0, r.h), tint(0x4fc3ff, 1.0));
            self.ui.text(r.x + 14.0, r.y + 25.0, SYSB, 17.0, Align::Left, tint(0x9fe3ff, 1.0), name);
            for (j, (a, b)) in l.iter().enumerate() {
                let y = r.y + 51.0 + j as f32 * 21.0;
                let part = a.strip_prefix('.');
                let (dx, size, ink) = if part.is_some() { (14.0, 13.0, pale) } else { (0.0, 15.0, white) };
                self.ui.text(r.x + 14.0 + dx, y, SYS, size, Align::Left, pale, part.unwrap_or(a));
                self.ui.text(r.x + r.w - 14.0, y, if part.is_some() { SYS } else { SYSB }, size, Align::Right, ink, b);
            }
        }
        yy += sums + 12.0;
        let half = (w - 26.0) * 0.5;
        for (i, (name, l, k)) in s.crafts.iter().enumerate() {
            self.craft(x + i as f32 * (half + 26.0), yy, half, name, *l, *k);
        }
        yy += 51.0;
        let n = s.worn.len() as f32;
        let dw = (w - 8.0 * (n - 1.0)) / n;
        for (i, (a, b, e)) in s.worn.iter().enumerate() {
            cell(self, rect(x + i as f32 * (dw + 8.0), yy, dw, 73.0), a, b, 15.0, e);
        }
        up + rest
    }
    fn gifts(&mut self, x: f32, y: f32, w: f32, l: Vec<Gift>, t: f32) -> f32 {
        if l.is_empty() {
            return 0.0;
        }
        let n = l.len() as f32;
        let high = 20.0 + 72.0 + 32.0 + 74.0 + 46.0;
        if self.draw {
            let mut gx = x + (w - n * 230.0 - (n - 1.0) * 14.0) * 0.5;
            for g in l {
                let k = (t * 1.4).min(1.0);
                let k = 1.0 - (1.0 - k).powi(3) * (1.0 - 1.6 * k * (1.0 - k) * 3.0);
                let r = rect(gx, y + 18.0, 230.0, high);
                let [cx, cy] = r.mid();
                let r = rect(cx - r.w * 0.5 * k, cy - r.h * 0.5 * k, r.w * k, r.h * k);
                self.ui.glow(r, 0.0, 34.0, tint(g.hue, 0.55));
                self.ui.fill(r.inset(-3.0), tint(g.hue, 1.0));
                self.ui.fill(r, tint(0x241d2e, 1.0));
                if k > 0.96 {
                    let paper = tint(0xefe6d2, 1.0);
                    self.ui.text(r.x + 12.0, r.y + 46.0, HEAD_F, 42.0, Align::Left, tint(g.hue, 1.0), g.rank);
                    self.ui.icon(rect(cx - 36.0, r.y + 20.0, 72.0, 72.0), icons::line(g.icon), 2.0, tint(g.hue, 1.0));
                    self.ui.text(cx, r.y + 116.0, HEAD_F, 20.0, Align::Mid, paper, g.name);
                    for (i, t) in self.ui.wrap(BODY, 13.0, 198.0, g.text).iter().enumerate() {
                        self.ui.text(cx, r.y + 140.0 + i as f32 * 17.5, BODY, 13.0, Align::Mid, paper, t);
                    }
                    let l = self.ui.wrap(BODY, 12.0, 198.0, &g.small);
                    for (i, t) in l.iter().enumerate() {
                        self.ui.text(cx, r.y + r.h - 14.0 - (l.len() - 1 - i) as f32 * 15.0, BODY, 12.0, Align::Mid, tint(g.hue, 1.0), t);
                    }
                }
                gx += 244.0;
            }
        }
        high + 36.0
    }
}
/// A picture of some goods.
/// The colour of some cloth, never too dark to be seen on a dark page.
fn bright(c: Rgb, see: f32) -> Col {
    [c.0, c.1, c.2].map(|v| v as f32 / 255.0 * 0.78 + 0.22).into_iter().chain([see]).collect::<Vec<_>>().try_into().unwrap()
}
pub fn goods(ui: &mut Ui, r: Rect, id: &str, see: f32) {
    wares(ui, r, id, see);
    // whatever is not made in the plain manner has a sign in the corner that says how
    let Some((slot, _, n)) = gear_of(id) else { return };
    use crate::actors::arsenal::{motif, Motif};
    let sign = match motif(slot, n) {
        Motif::Plain => return,
        Motif::Edge => "M5 27L27 5M20 5H27V12",
        Motif::Weight => "M8 8H24V24H8ZM13 13H19V19H13Z",
        Motif::Wing => "M4 7Q22 6 28 25Q12 24 4 7ZM4 7L20 18",
        Motif::Fur => "M4 22Q8 10 12 21Q16 8 20 21Q24 10 28 22",
        Motif::Flame => "M16 3Q27 15 22 25Q16 31 10 25Q5 16 16 3ZM16 17Q20 22 17 26",
        Motif::Ice => "M16 3V29M5 9L27 23M27 9L5 23",
        Motif::Bolt => "M18 3L8 18H15L13 29L24 13H17Z",
        Motif::Venom => "M16 4Q27 19 22 25Q16 30 10 25Q5 19 16 4Z",
        Motif::Thorn => "M16 29V8M16 12L8 5M16 17L25 10M16 23L7 16",
        Motif::Horn => "M5 4Q4 20 16 23Q28 20 27 4Q24 14 16 15Q8 14 5 4Z",
        Motif::Halo => "M8 7Q16 1 24 7Q16 13 8 7ZM16 28Q3 26 4 14Q12 16 16 28Q20 16 28 14Q29 26 16 28Z",
    };
    let k = r.w.min(r.h) * 0.36;
    let q = rect(r.x + r.w - k - 1.0, r.y + r.h - k - 1.0, k, k);
    let c = hex(gems(slot, n).1);
    ui.plate(q, 0.2, [0.07, 0.05, 0.10, 0.86 * see]);
    ui.icon(q.inset(k * 0.14), sign, 2.6, bright(c, see));
}
fn wares(ui: &mut Ui, r: Rect, id: &str, see: f32) {
    if id.starts_with("closet.")||id.starts_with("wardrobe.")||id.starts_with("a."){
        let key=format!("bag.{id}");
        if !ui.has_picture(&key){
            let (class,dye)=if let Some((s,c,t))=gear_of(id){(c.id,gems(s,t).0)}
                else if let Some(c)=crate::lobby::wardrobe::Cloth::read(id){("",c.colour)}
                else{("",GARMENTS.iter().find(|q|id.strip_prefix("wardrobe.")==Some(q.0)).map_or(0xd8c7a6,|q|q.3))};
            let pixels=crate::actors::fitting::swatch(id,fighter::uniform(class),hex(dye));
            ui.set_picture(&key,96,96,&pixels);
        }
        return ui.picture(r,&key,[0.,1.,1.,0.],[1.,1.,1.,see]);
    }
    let tool = match id {
        "anvil" => "M2 8H30V13L21 16L19 22L25 25V27H8V25L13 22L11 16H7L2 11Z",
        "furnace" => "M4 28V15L10 9V3H22V9L28 15V28ZM10 28V21Q16 10 22 21V28M5 15H27",
        "tongs" => "M7 4L5 10L14 17L21 29M17 4L19 10L10 17L4 29M22 10H30V15H22ZM26 15V29",
        "workshop" => "M3 26V13L7 9V4H16V9L19 13M7 26V20Q10 14 14 20V26M16 15H30V19L25 21V24L29 27H17L21 24V21L16 18Z",
        _ => "",
    };
    if !tool.is_empty(){return ui.icon(r,tool,2.1,bright(hex(if id=="furnace" {0xf6a060}else{0xbfdce7}),see))}
    if matches!(id, "waterskin" | "tent" | "campfire" | "arrows") {
        return ui.art(r, 38.0, icons::art(id, false), see);
    }
    if let Some((slot, c, t)) = gear_of(id) {
        let metal = gems(slot, t).0;
        let kind = match (slot, c.id) {
            ('w', "hunter") => "bow",
            ('w', "mage") => "staff",
            ('w', "smith") => "hammer",
            ('w', "alchemist") => "potion",
            ('w', _) => "blade",
            _ => "plate",
        };
        return ui.art(r, 38.0, &icons::art(kind, false).replace("{c}", &format!("#{metal:06x}")), see);
    }
    let Some(i) = item(id) else { return };
    ui.art(r, 38.0, &icons::art(i.kind, i.big).replace("{c}", &format!("#{:06x}", i.colour)), see);
}
fn moved(m: Moved) -> Done {
    Done::Do(Box::new(move |p| p.shift(m)))
}
/// Metal and stone of something, whatever manner it is made in.
pub fn gems(slot: char, n: usize) -> (u32, u32) {
    let m = lore::arms::manner(slot, n);
    let g = GEMS[lore::arms::tier(n)];
    if m.name.is_empty() { g } else { (m.look[0], if m.look[2] > 0 { m.look[2] } else { g.1 }) }
}
/// Metal and stone for each tier of gear.
pub const GEMS: [(u32, u32); 14] = [(0xb9bfc2, 0x8a8f96), (0xdfe6ea, 0x6fb7d8), (0xcfdbe6, 0x7fae58), (0xa9d3e6, 0x5b8fe0), (0x8f7fb0, 0xd478e8), (0xf3d48f, 0xe0683c), (0xd2555a, 0xffd76a), (0xbff0ee, 0x4fe0d0), (0xdfe3ff, 0x7a8cff), (0x7f98d8, 0xfff27a), (0x5b6b62, 0x6fffb0), (0xffb347, 0xff5a3c), (0xfff3d8, 0xff8ad8), (0xffffff, 0x8ff0ff)];

impl Desk {
    pub fn new() -> Desk {
        Desk { title: String::new(), scroll: 0.0, high: 0.0, open: 0.0, held: None, about: String::new(), typing: None, typed: String::new() }
    }
    fn block(p: &mut Pen, desk: &mut Desk, play: &Play, atlas: &mut atlas::Atlas, b: Block, x: f32, y: f32, w: f32) -> f32 {
        let zero = p.ui.width(p.look.faces[0], 1.0, "0");
        let (ink, soft) = (p.look.ink, p.look.soft);
        match b {
            Block::P(t) => p.rich(x, y + 8.0, w.min(62.0 * zero * 15.0), 15.0, 1.45, ink, &t) + 8.0,
            Block::Soft(t) => p.rich(x, y + 8.0, w.min(62.0 * zero * 14.0), 14.0, 1.45, soft, &t) + 8.0,
            Block::Says(t) => p.rich(x, y + 6.0, w, 19.0, 1.45, ink, &t) + 8.0,
            Block::Head(t) => {
                if p.draw {
                    let c = if p.skin == Skin::System { tint(0x9fe3ff, 1.0) } else { ink };
                    p.ui.text(x, y + 34.0, p.look.faces[2], 17.0, Align::Left, c, &t);
                }
                43.0
            }
            Block::Rank(r, t) => {
                if p.draw {
                    let q = p.ui.text(x, y + 30.0, HEAD_F, 22.0, Align::Left, tint(if r.len() > 1 { 0xa93a3f } else { 0x35507f }, 1.0), r);
                    p.ui.text(x + q + 12.0, y + 29.0, BODY, 15.0, Align::Left, ink, &t);
                }
                40.0
            }
            Block::List(l) => p.rows(x, y + 10.0, w, l, false) + 20.0,
            Block::Two(l) => p.rows(x, y + 10.0, w, l, true) + 20.0,
            Block::Goods { worn, belt, bag } => {
                let left = 4.0 + 68.0 * 3.0 + 196.0 + 26.0;
                let step = (w - left) / 9.0;
                let rows = bag.len().div_ceil(9).max(4);
                let high = (72.0 + rows as f32 * 58.0).max(4.0 * 74.0);
                if p.draw {
                    desk.worn(p, worn, x, y + 6.0);
                    desk.goods(p, belt, bag, x + left, y + 6.0, step, rows);
                    desk.settle(p, rect(x, y + 6.0, left - 26.0, 4.0 * 74.0), rect(x + left, y + 6.0 + 72.0, step * 9.0, high - 72.0));
                    let t = std::mem::take(&mut desk.about);
                    p.ui.text(x, y + high + 24.0, SYS, 14.0, Align::Left, ink, if t.is_empty() { "Point at something to see what it is." } else { &t });
                }
                high + 40.0
            }
            Block::Spells(s) => desk.spells(p, *s, x, y + 6.0, w),
            Block::Rack(r) => {
                if p.draw {
                    p.rack(x, y + 14.0, w, *r);
                }
                14.0 + 470.0
            }
            Block::Cards(l) => p.cards(x, y + 12.0, w, l) + 24.0,
            Block::Tabs(l) => p.buttons(x, y + 10.0, w, l, 14.0, [14.0, 7.0], false) + 14.0,
            Block::Craft(n, l, k) => p.craft(x, y + 8.0, w.min(420.0), &n, l, k) + 16.0,
            Block::Arts(l, false) => {
                let mut top = y;
                for a in l {
                    let gap = if a.boxed { 8.0 } else { 7.0 };
                    top += p.art(x, top + 7.0, w, a) + gap;
                }
                top - y + 7.0
            }
            Block::Arts(l, true) => {
                let half = (w - 26.0) * 0.5;
                let mut top = y + 4.0;
                let mut l = l.into_iter();
                while let Some(a) = l.next() {
                    let gap = if a.boxed { 8.0 } else { 14.0 };
                    let mut h = p.art(x, top, half, a);
                    if let Some(b) = l.next() {
                        h = h.max(p.art(x + half + 26.0, top, half, b));
                    }
                    top += h + gap;
                }
                top - y
            }
            Block::Notes(l) => p.notes(x, y + 8.0, w, l) + 8.0,
            Block::Slider(name, text, v, f) => {
                if p.draw {
                    p.ui.text(x, y + 23.0, p.look.faces[0], 15.0, Align::Left, ink, name);
                    let tail = if text.is_empty() { 0.0 } else { 190.0 };
                    let mut k = v;
                    let r = rect(x + 150.0, y + 8.0, w - 150.0 - tail, 20.0);
                    let id = name.bytes().fold(7u64, |a, b| a.wrapping_mul(31) + b as u64);
                    if p.ui.slider(id, r, &mut k, tint(0xa93a3f, 1.0), tint(0xffffff, 0.8)) && (k - v).abs() > 1e-4 {
                        *p.done = Done::Slide(f, k);
                    }
                    p.ui.text(x + w - tail + 16.0, y + 23.0, p.look.faces[0], 14.0, Align::Left, soft, &text);
                }
                32.0
            }
            Block::Input(name, value) => {
                if p.draw {
                    p.ui.text(x, y + 28.0, p.look.faces[0], 15.0, Align::Left, ink, name);
                    let r = rect(x + 150.0, y + 6.0, (w - 150.0).min(360.0), 34.0);
                    let mine = desk.typing.as_deref() == Some(name);
                    if p.ui.mouse.clicked {
                        if p.ui.over(r) {
                            if !mine {
                                desk.typing = Some(name.into());
                                desk.typed = value.clone();
                            }
                        } else if mine {
                            desk.typing = None;
                            *p.done = Done::Wrote(name.into(), desk.typed.trim().to_string());
                        }
                    }
                    p.ui.fill(r, tint(0x241d2e, 1.0));
                    p.ui.fill(r.inset(2.0), tint(0xfffaf0, 1.0));
                    // the end of a long line is what one is writing
                    let mut from = 0;
                    while mine && p.ui.width(BODY, 16.0, &desk.typed[from..]) > r.w - 28.0 {
                        from += desk.typed[from..].chars().next().map_or(1, char::len_utf8);
                    }
                    let t = if mine { format!("{}{}", &desk.typed[from..], if (play.time * 2.0).fract() < 0.5 { "|" } else { "" }) } else { value };
                    p.ui.text(r.x + 10.0, r.y + 23.0, BODY, 16.0, Align::Left, tint(0x241d2e, 1.0), &t);
                }
                46.0
            }
            Block::Trials(l) => {
                let n = l.len() as f32;
                if p.draw {
                    for (i, (ok, t)) in l.into_iter().enumerate() {
                        let c = if ok { p.look.good } else { p.look.bad };
                        p.rich(x, y + 8.0 + i as f32 * 33.0, w, 15.0, 1.45, c, &format!("{} {t}", if ok { "✓" } else { "·" }));
                    }
                }
                n * 33.0 + 8.0
            }
            Block::Chat { says, soft: note, mood } => {
                let tw = w - 146.0;
                let mut o = Pen { ui: p.ui, look: p.skin.look(), skin: p.skin, done: p.done, draw: false };
                let h1 = o.rich(0., 0., tw, 19.0, 1.45, ink, &says);
                let h2 = o.rich(0., 0., tw, 14.0, 1.45, soft, &note);
                if p.draw {
                    let r = rect(x, y + 4.0, 128.0, 128.0);
                    p.ui.fill(rect(r.x + 4.0, r.y + 4.0, r.w, r.h), tint(0x241d2e, 1.0));
                    p.ui.fill(r, tint(0x241d2e, 1.0));
                    p.ui.fill(r.inset(3.0), tint(0x6d8fb0, 1.0));
                    p.ui.picture(r.inset(3.0), "mug", [0.0, 1.0, 1.0, 0.0], [1.0; 4]);
                    let tx = x + 146.0;
                    p.rich(tx, y + 4.0, tw, 19.0, 1.45, ink, &says);
                    p.rich(tx, y + 20.0 + h1, tw, 14.0, 1.45, soft, &note);
                    let bar = rect(tx, y + 30.0 + h1 + h2, 280.0f32.min(tw), 8.0);
                    p.ui.fill(bar, tint(0x241d2e, 1.0));
                    p.ui.fill(bar.inset(2.0), tint(0xe2d5ba, 1.0));
                    let half = (bar.w - 4.0) * 0.5;
                    let m = bar.x + 2.0 + half;
                    let q = half * (mood.abs() / 100.0).min(1.0);
                    p.ui.fill(rect(if mood < 0.0 { m - q } else { m }, bar.y + 2.0, q, 4.0), tint(if mood < 0.0 { 0xa93a3f } else { 0x5f9a5a }, 1.0));
                    p.ui.fill(rect(m - 1.0, bar.y - 3.0, 2.0, 14.0), tint(0x241d2e, 1.0));
                }
                (h1 + h2 + 46.0).max(136.0) + 12.0
            }
            Block::Gifts(l) => p.gifts(x, y, w, l, desk.open),
            Block::Legend(lines, small) => {
                let tw = w - 264.0;
                let mut o = Pen { ui: p.ui, look: p.skin.look(), skin: p.skin, done: p.done, draw: false };
                let hs: Vec<f32> = lines.iter().map(|t| o.rich(0., 0., tw, 15.0, 1.45, ink, t) + 16.0).collect();
                let h2 = o.rich(0., 0., tw, 14.0, 1.45, soft, &small);
                let all = hs.iter().sum::<f32>() + h2;
                let h = all.max(340.0);
                if p.draw {
                    let r = rect(x, y, 240.0, 340.0);
                    p.ui.fill(r, tint(0x6b5d63, 1.0));
                    p.ui.picture(r.inset(3.0), "figure", [0.0, 1.0, 1.0, 0.0], [0.62, 0.60, 0.66, 1.0]);
                    let mut ty = y + (h - all) * 0.5;
                    for (t, q) in lines.iter().zip(hs) {
                        p.rich(x + 264.0, ty, tw, 15.0, 1.45, ink, t);
                        ty += q;
                    }
                    p.rich(x + 264.0, ty, tw, 14.0, 1.45, soft, &small);
                }
                h
            }
            Block::Status(s) => p.status(x, y, w, *s),
            Block::World => {
                let side = (p.ui.h * 0.66).min(w);
                if p.draw {
                    let r = rect(x, y, w, side);
                    p.ui.glow(r, 0.0, 22.0, tint(0x1f9dff, 0.33));
                    if let Some(i) = play.world_map(p.ui, atlas, r.inset(1.0)) {
                        *p.done = Done::Travel(i);
                    }
                    p.ui.frame(r, 0.0, 1.0, tint(0x4fc3ff, 1.0));
                    let me = play.men[0].pos;
                    for (i, t) in ["+", "−", "◎"].into_iter().enumerate() {
                        let q = rect(r.x + r.w - 56.0, r.y + 12.0 + i as f32 * 50.0, 44.0, 44.0);
                        let over = p.ui.over(q);
                        p.ui.fill(q, tint(if over { 0x1f9dff } else { 0x134372 }, 1.0));
                        p.ui.text(q.x + 22.0, q.y + 30.0, SYSB, 22.0, Align::Mid, tint(0xe6f6ff, 1.0), t);
                        if p.ui.pressed(q) {
                            match i {
                                0 => atlas.zoom = (atlas.zoom * 1.5).min(48.0),
                                1 => atlas.zoom = (atlas.zoom / 1.5).max(1.0),
                                _ => {
                                    atlas.zoom = atlas.zoom.max(3.4);
                                    atlas.at = [me.x, me.z];
                                }
                            }
                        }
                    }
                }
                side
            }
        }
    }
    /// A place for something, with what lies there. Gives whether the mouse is over it.
    fn place(&self, p: &mut Pen, r: Rect, lit: bool, on: bool, full: bool) -> bool {
        p.ui.fill(r, tint(if lit { 0x17406b } else { 0x102944 }, 0.78));
        p.ui.frame(r, 0.0, 1.0, tint(if lit { 0x9fd4ff } else { 0x69acdf }, if lit { 0.6 } else { 0.32 }));
        let over = p.ui.over(r);
        if on || over && (full || self.held.as_ref().is_some_and(|h| h.away)) {
            p.ui.frame(r, 0.0, 2.0, tint(0x61cbff, 1.0));
        }
        over
    }
    /// The figure, with what it holds and wears on both sides.
    fn worn(&mut self, p: &mut Pen, l: Vec<Worn>, x: f32, y: f32) {
        let fig = rect(x + 68.0, y, 196.0, 4.0 * 74.0 - 4.0);
        p.ui.fill(fig, tint(0x0d2747, 1.0));
        p.ui.picture(fig, "figure", [0.02, 1.0, 0.98, 0.0], [1.0; 4]);
        p.ui.frame(fig, 0.0, 1.0, tint(0x4fc3ff, 0.6));
        for (i, s) in l.into_iter().enumerate() {
            let (col, row) = (i / 4, i % 4);
            let r = rect(x + [0.0, 268.0, 336.0][col.min(2)], y + row as f32 * 74.0, 64.0, 56.0);
            let over = self.place(p, r, col == 0, s.on, !matches!(s.face, Face::Nothing));
            let q = rect(r.x + 13.0, r.y + 9.0, 38.0, 38.0);
            let see = if s.under { 0.35 } else { 1.0 };
            match &s.face {
                Face::Nothing => {}
                Face::Goods(id) => goods(p.ui, q, id, see),
                Face::Line(d, c) => p.ui.icon(q, d, 2.6, bright(*c, see)),
                Face::Art(k, c) => p.ui.art(q, 38.0, &icons::art(k, false).replace("{c}", &format!("#{c:06x}")), see),
            }
            let place = match s.place { "Weapon" => "Primary", "Off hand" => "Secondary", p => p };
            p.ui.text(r.x + 32.0, r.y + 68.0, SYS, 11.0, Align::Mid, tint(0x94bfe0, 1.0), place);
            if !s.key.is_empty() {
                let w = 8.0 + 7.0 * s.key.chars().count() as f32;
                p.ui.panel(rect(r.x + 3.0, r.y + 3.0, w, 14.0), 3.0, tint(0x0d2747, 0.85));
                p.ui.text(r.x + 3.0 + w * 0.5, r.y + 13.5, SYSB, 9.5, Align::Mid, tint(0xbfe8ff, 1.0), &s.key);
            }
            if over {
                let with = if s.key.is_empty() { String::new() } else { format!(" [{}]", s.key) };
                self.about = format!("{place}{with}: {}", if s.name.is_empty() { "nothing" } else { &s.name });
            }
            if !s.pick.is_empty() && p.ui.pressed(r) {
                let id = if let Face::Goods(id) = s.face { id } else { String::new() };
                if p.ui.mouse.shift {
                    *p.done = moved(Moved::Strip(s.pick));
                    continue;
                }
                self.held = Some(Held { id, from: From::Body(s.pick), at: p.ui.mouse.pos, away: false });
            }
        }
    }
    /// The nine keys, and the bag under them.
    #[allow(clippy::too_many_arguments)]
    fn goods(&mut self, p: &mut Pen, belt: Vec<Slot>, bag: Vec<Slot>, x: f32, y: f32, step: f32, rows: usize) {
        let ink = p.look.ink;
        let empty = (bag.len()..rows * 9).map(|_| Slot { id: String::new(), name: String::new(), n: 0, key: String::new(), on: false });
        let places = belt.into_iter().enumerate().map(|(i, s)| (From::Belt(i), rect(x + i as f32 * step, y, step - 4.0, 60.0), s))
            .chain(bag.into_iter().chain(empty).enumerate().map(|(i, s)| (From::Bag, rect(x + (i % 9) as f32 * step, y + 72.0 + (i / 9) as f32 * 58.0, step - 4.0, 54.0), s)));
        for (from, r, s) in places {
            let key = from != From::Bag;
            let over = self.place(p, r, key, s.on, !s.id.is_empty());
            if !s.id.is_empty() {
                let gone = self.held.as_ref().is_some_and(|h| h.away && h.id == s.id);
                goods(p.ui, rect(r.x + r.w * 0.5 - 19.0, r.y + 4.0 + (r.h - 54.0) * 0.8, 38.0, 38.0), &s.id, if gone { 0.25 } else { 1.0 });
                if s.n > 0 {
                    p.ui.text(r.x + r.w - 5.0, r.y + r.h - 5.0, SYSB, 12.5, Align::Right, ink, &s.n.to_string());
                }
            }
            if key {
                p.ui.panel(rect(r.x + 4.0, r.y + 4.0, 17.0, 17.0), 3.0, tint(0xd8f1ff, 0.16));
                p.ui.text(r.x + 12.5, r.y + 16.5, SYSB, 11.5, Align::Mid, tint(0xbfe8ff, 1.0), &s.key);
            }
            if over && !s.id.is_empty() {
                self.about = s.name.clone();
            }
            // let go of here
            if let (true, From::Belt(i), Some(h)) = (over && p.ui.let_go(), from, self.held.as_ref().filter(|h| h.away)) {
                *p.done = moved(Moved::Belt(i, h.id.clone()));
                self.held = None;
            }
            if !s.id.is_empty() && p.ui.pressed(r) {
                if !p.ui.mouse.shift {
                    self.held = Some(Held { id: s.id, from, at: p.ui.mouse.pos, away: false });
                } else if let From::Belt(i) = from {
                    *p.done = moved(Moved::Bag(i));
                } else {
                    *p.done = moved(Moved::Lowest(s.id));
                }
            }
        }
    }
    /// The keys in two rows with a word about whatever the mouse points at beside them, and under that everything one knows.
    fn spells(&mut self, p: &mut Pen, s: Spells, x: f32, y: f32, w: f32) -> f32 {
        const KEY: f32 = 58.0;
        let step = KEY + 6.0;
        let bar = step * 9.0 - 6.0;
        let (wide, high) = ((w - 24.0) / 3.0, 92.0);
        let rows = |n: usize| n.div_ceil(3) as f32 * (high + 10.0);
        let top = y + 2.0 * (KEY + 22.0) + 16.0;
        let learned = s.learned.min(s.known.len());
        let all = 2.0 * (KEY + 22.0) + 16.0 + 30.0 + rows(learned).max(high * 0.4) + 34.0 + rows(s.known.len() - learned);
        if !p.draw {
            return all;
        }
        let (ink, soft) = (p.look.ink, p.look.soft);
        let line = |p: &mut Pen, r: Rect, icon: &str, see: f32| p.ui.icon(r, icons::line(icon), 2.2, tint(0xbff0ff, see));
        let mut told: Option<usize> = s.known.iter().position(|q| q.on);
        let away = self.held.as_ref().filter(|h| h.away).map(|h| h.id.clone());
        for (i, k) in s.keys.iter().enumerate() {
            let r = rect(x + (i % 9) as f32 * step, y + (i / 9) as f32 * (KEY + 22.0), KEY, KEY);
            let over = self.place(p, r, !k.fixed, false, !k.id.is_empty());
            if !k.id.is_empty() {
                let gone = away.as_deref() == Some(k.id) && self.held.as_ref().is_some_and(|h| h.from == From::Key(k.at));
                line(p, r.inset(12.0), k.icon, if gone { 0.25 } else if k.fixed { 0.6 } else { 1.0 });
                if over {
                    told = s.known.iter().position(|q| q.id == k.id);
                }
            }
            p.ui.text(r.x + KEY * 0.5, r.y + KEY + 14.0, SYSB, 11.5, Align::Mid, tint(0xbfe8ff, if k.fixed { 0.6 } else { 1.0 }), &k.label);
            if k.fixed || !over {
                continue;
            }
            // let go of here
            if let (true, Some(h)) = (p.ui.let_go(), self.held.as_ref().filter(|h| h.away)) {
                *p.done = moved(Moved::Key(k.at, h.id.clone()));
                self.held = None;
            } else if p.ui.pressed(r) {
                let picked = s.known.iter().find(|q| q.on && !q.fixed);
                if p.ui.mouse.shift && !k.id.is_empty() {
                    *p.done = moved(Moved::Unkey(k.at));
                } else if let Some(q) = picked {
                    *p.done = moved(Moved::Key(k.at, q.id.into()));
                } else if !k.id.is_empty() {
                    self.held = Some(Held { id: k.id.into(), from: From::Key(k.at), at: p.ui.mouse.pos, away: false });
                }
            }
        }
        let n = s.known.len();
        for (i, q) in s.known.iter().enumerate() {
            let (first, from) = if i < learned { (0, top + 30.0) } else { (learned, top + 30.0 + rows(learned).max(high * 0.4) + 34.0) };
            let r = rect(x + ((i - first) % 3) as f32 * (wide + 12.0), from + ((i - first) / 3) as f32 * (high + 10.0), wide, high);
            let over = self.place(p, r, !q.fixed, q.on, true);
            let gone = away.as_deref() == Some(q.id);
            let box_ = rect(r.x + 10.0, r.y + 10.0, 44.0, 44.0);
            p.ui.fill(box_, tint(0x0b2a4d, 1.0));
            p.ui.frame(box_, 0.0, 1.0, tint(0x4fc3ff, 0.4));
            line(p, box_.inset(7.0), q.icon, if gone { 0.25 } else { 1.0 });
            let tx = r.x + 64.0;
            let mut nx = tx + p.ui.text(tx, r.y + 24.0, SYSB, 15.0, Align::Left, tint(0xffffff, 1.0), &q.name);
            if let Some((g, c)) = q.grade {
                p.ui.fill(rect(nx + 8.0, r.y + 10.0, 20.0, 18.0), tint(c, 1.0));
                p.ui.text(nx + 18.0, r.y + 24.0, HEAD_F, 13.0, Align::Mid, tint(0x1c1424, 1.0), g);
                nx += 28.0;
            }
            let _ = nx;
            if !q.key.is_empty() {
                let cw = p.ui.width(SYSB, 11.5, &q.key) + 12.0;
                let c = rect(r.x + r.w - 10.0 - cw, r.y + 10.0, cw, 18.0);
                p.ui.panel(c, 3.0, tint(0x1f9dff, if q.fixed { 0.35 } else { 0.85 }));
                p.ui.text(c.x + cw * 0.5, c.y + 13.5, SYSB, 11.5, Align::Mid, tint(0xffffff, 1.0), &q.key);
            }
            p.ui.text(tx, r.y + 42.0, SYS, 12.5, Align::Left, soft, &q.cost);
            for k in 0..10u32 {
                let b = rect(tx + k as f32 * 11.0, r.y + 49.0, 8.0, 6.0);
                p.ui.fill(b, if k < q.level.0 { tint(0x7fe0ff, 1.0) } else { tint(0x4fc3ff, 0.16) });
                if k == q.level.0 && q.level.1 > 0.0 {
                    p.ui.fill(rect(b.x, b.y, b.w * q.level.1, b.h), tint(0x7fe0ff, 1.0));
                }
            }
            for (l, t) in p.ui.wrap(SYS, 12.0, wide - 20.0, &q.text).iter().take(2).enumerate() {
                p.ui.text(r.x + 10.0, r.y + 71.0 + l as f32 * 15.0, SYS, 12.0, Align::Left, soft, t);
            }
            if over {
                told = Some(i);
            }
            if p.ui.pressed(r) {
                if p.ui.mouse.shift && !q.fixed {
                    *p.done = moved(Moved::FreeKey(q.id.into()));
                } else {
                    self.held = Some(Held { id: if q.fixed { String::new() } else { q.id.into() }, from: From::Tome, at: p.ui.mouse.pos, away: false });
                }
            }
        }
        for (t, yy, some) in [("Learned", top + 16.0, true), ("Yours from the beginning, on keys of their own", top + 30.0 + rows(learned).max(high * 0.4) + 20.0, n > learned)] {
            if some {
                p.ui.text(x, yy, SYSB, 15.0, Align::Left, tint(0x9fe3ff, 1.0), t);
            }
        }
        // beside the keys: what the mouse points at, or how it is done
        let side = rect(x + bar + 26.0, y, w - bar - 26.0, 2.0 * (KEY + 22.0) - 8.0);
        p.ui.fill(side, tint(0x0d2747, 0.7));
        p.ui.frame(side, 0.0, 1.0, tint(0x4fc3ff, 0.3));
        let (tx, tw) = (side.x + 14.0, side.w - 28.0);
        if let Some(q) = told.and_then(|i| s.known.get(i)) {
            p.ui.text(tx, side.y + 26.0, SYSB, 16.0, Align::Left, tint(0xffffff, 1.0), &q.name);
            p.ui.text(tx, side.y + 46.0, SYS, 13.0, Align::Left, tint(0x9fe3ff, 1.0), &format!("Level {}{}{}", q.level.0, if q.cost.is_empty() { "" } else { " · " }, q.cost));
            p.rich(tx, side.y + 54.0, tw, 13.0, 1.4, ink, &q.text);
        } else {
            p.rich(tx, side.y + 12.0, tw, 13.5, 1.45, soft, &s.hint);
        }
        self.settle_spell(p, rect(x, y, bar, 2.0 * (KEY + 22.0)));
        all
    }
    /// An ability is let go of beside the keys: off its key, or picked if it never went anywhere.
    fn settle_spell(&mut self, p: &mut Pen, bar: Rect) {
        let at = p.ui.mouse.pos;
        if let Some(h) = &mut self.held {
            h.away |= !h.id.is_empty() && (at[0] - h.at[0]).hypot(at[1] - h.at[1]) > 6.0;
        }
        let Some(h) = self.held.take_if(|_| p.ui.let_go()) else { return };
        *p.done = moved(match h.from {
            From::Key(k) if h.away && !p.ui.over(bar) => Moved::Unkey(k),
            From::Key(_) | From::Tome if !h.away && !h.id.is_empty() => Moved::Pick(h.id),
            _ => return,
        });
    }
    /// What is held is let go of over the body, over the bag or over nothing at all.
    fn settle(&mut self, p: &mut Pen, body: Rect, bag: Rect) {
        let at = p.ui.mouse.pos;
        if let Some(h) = &mut self.held {
            h.away |= !h.id.is_empty() && (at[0] - h.at[0]).hypot(at[1] - h.at[1]) > 6.0;
        }
        let Some(h) = self.held.take_if(|_| p.ui.let_go()) else { return };
        let m = match h.from {
            From::Body(k) if !h.away => Moved::Strip(k),
            _ if !h.away && (h.id.starts_with("closet.")||h.id.starts_with("wardrobe.")||gear_of(&h.id).is_some())=>Moved::Wear(h.id),
            _ if !h.away => Moved::Pick(h.id),
            From::Body(k) if p.ui.over(bag) => Moved::Strip(k),
            From::Belt(i) if p.ui.over(bag) => Moved::Bag(i),
            From::Belt(_) | From::Bag if p.ui.over(body) => Moved::Wear(h.id),
            _ => return,
        };
        *p.done = moved(m);
    }
    /// Takes in what is written while a line is open.
    pub fn write(&mut self, input: &crate::input::Input, most: usize) -> Option<(String, String)> {
        use ink::platform::key;
        let name = self.typing.clone()?;
        input.rub(&mut self.typed);
        for c in input.text.chars().filter(|c| !c.is_control()) {
            if self.typed.chars().count() < most {
                self.typed.push(c);
            }
        }
        // what one was about to say can be taken back
        if input.hit.contains(&key::ESC) && name == super::panels::SAY {
            self.typed.clear();
        }
        if input.hit.contains(&key::ENTER) || input.hit.contains(&key::ESC) {
            self.typing = None;
            return Some((name, self.typed.trim().to_string()));
        }
        None
    }
    /// Lays the sheet out, draws it, and tells what was pressed.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, ui: &mut Ui, s: Sheet, play: &Play, atlas: &mut atlas::Atlas, more: bool, dt: f32, twin: Sheet) -> Done {
        if self.title != s.title {
            self.held = None;
            (self.scroll, self.open) = (0.0, if self.title.is_empty() { 0.0 } else { 0.2 });
            self.title = s.title.clone();
        }
        self.open += dt;
        let sys = s.skin == Skin::System;
        let (pad, top_pad) = if sys { (26.0, 20.0) } else { (28.0, 26.0) };
        let wide = if sys { 1080.0 } else if s.wide { 1060.0 } else { 620.0f32 }.min(ui.w * 0.96);
        let inner = wide - pad * 2.0;
        let nav = if s.must { 20.0 } else if sys { 51.0 } else { 58.0 };
        let mut done = Done::Nothing;
        // first a round without drawing, to know how tall it is
        let head = |ui: &Ui, w: f32| if sys { 53.0 } else { ui.wrap(HEAD_F, 27.0, w, &s.title).len() as f32 * 32.4 + 10.0 };
        let pic_w = if s.pic.is_some() { 240.0 } else { 0.0 };
        let text_w = if s.pic.is_some() { inner - pic_w - 18.0 } else { inner };
        let mut high = head(ui, text_w);
        {
            let mut p = Pen { ui, look: s.skin.look(), skin: s.skin, done: &mut done, draw: false };
            for b in twin.body {
                high += Desk::block(&mut p, self, play, atlas, b, 0.0, 0.0, text_w);
            }
            if s.pic.is_some() {
                high = high.max(162.0);
            }
            if !twin.opts.is_empty() {
                high += 16.0 + p.buttons(0.0, 0.0, inner, twin.opts, 15.0, [16.0, 9.0], true);
            }
        }
        let all = top_pad + nav + high + 26.0;
        let h = all.min(ui.h * 0.9);
        self.high = high;
        let r = rect((ui.w - wide) * 0.5, (ui.h - h) * 0.5, wide, h);
        let room = h - top_pad - nav - 22.0;
        let most = (high - room).max(0.0);
        if ui.mouse.wheel != 0.0 && r.has(ui.mouse.pos) && s.tab != Some(5) {
            self.scroll -= ui.mouse.wheel * 60.0;
        }
        self.scroll = self.scroll.clamp(0.0, most);
        // the veil over the world, and the sheet itself
        ui.fill(rect(0.0, 0.0, ui.w, ui.h), tint(0x1a1422, 0.69));
        let k = (self.open / 0.18).min(1.0);
        ui.fade = 0.3 + 0.7 * k;
        match s.skin {
            Skin::System => {
                ui.glow(r.inset(-5.0), 0.0, 46.0, tint(0x1f9dff, 0.36));
                ui.frame(r.inset(-5.0), 0.0, 1.0, tint(0x4fc3ff, 0.4));
                ui.frame(r.inset(-4.0), 0.0, 4.0, tint(0x071a33, 0.8));
                ui.shaded(r, 0.0, tint(0x0a2547, 0.95), tint(0x05122a, 0.97));
                let mut y = r.y;
                while y < r.y + r.h {
                    ui.fill(rect(r.x, y, r.w, 1.0), tint(0xffffff, 0.030));
                    y += 4.0;
                }
                ui.frame(r, 0.0, 1.0, tint(0x4fc3ff, 1.0));
            }
            _ => {
                let (back, edge) = match s.skin {
                    Skin::Board => (0x7a4f39, 0x3a2520),
                    Skin::Grave => (0x1b1622, 0x6b5d63),
                    _ => (0xefe6d2, 0x241d2e),
                };
                ui.fill(rect(r.x + 9.0, r.y + 9.0, r.w, r.h), tint(0x241d2e, 1.0));
                ui.fill(r, tint(edge, 1.0));
                ui.fill(r.inset(3.0), tint(back, 1.0));
            }
        }
        let look = s.skin.look();
        if !s.must {
            let plain = |ui: &mut Ui, r: Rect, t: &str, cap: &str| {
                let over = ui.over(r);
                let ink = look.ink;
                if sys {
                    ui.fill(r, tint(if over { 0x1f9dff } else { 0x134372 }, 1.0));
                    ui.frame(r, 0.0, 1.0, tint(0x4fc3ff, 0.4));
                } else {
                    ui.frame(r, 0.0, 2.0, ink);
                    if over {
                        ui.fill(r, ink);
                    }
                }
                let c = if sys { tint(if over { 0xffffff } else { 0xa9dcff }, 1.0) } else if over { tint(if s.skin == Skin::Board { 0x7a4f39 } else { 0xefe6d2 }, 1.0) } else { ink };
                let w = ui.text(r.x + 13.0, r.y + r.h * 0.5 + 5.0, if sys { SYS } else { BOLD }, 14.0, Align::Left, c, t);
                if !cap.is_empty() {
                    let q = rect(r.x + 13.0 + w + 9.0, r.y + r.h * 0.5 - 8.5, ui.width(if sys { SYS } else { BOLD }, 11.0, cap) + 12.0, 17.0);
                    ui.panel(q, 3.0, if sys { tint(0xd8f1ff, 0.12) } else { tint(0x241d2e, 1.0) });
                    ui.text(q.x + q.w * 0.5, q.y + 12.5, if sys { SYS } else { BOLD }, 11.0, Align::Mid, tint(if sys { 0xbfe8ff } else { 0xefe6d2 }, 1.0), cap);
                }
                ui.pressed(r)
            };
            let y = r.y + if sys { 13.0 } else { 26.0 };
            let face = if sys { SYS } else { BOLD };
            let cw = ui.width(face, 14.0, "Close") + ui.width(face, 11.0, "Esc") + 12.0 + 9.0 + 26.0;
            if plain(ui, rect(r.x + r.w - if sys { pad } else { 16.0 } - cw, y, cw, if sys { 34.0 } else { 36.0 }), "Close", "Esc") {
                done = Done::Close;
            }
            if let Some(tab) = s.tab {
                let mut x = r.x + pad;
                for (i, &(name, cap)) in TABS.iter().enumerate() {
                    let (name, cap) = (if i == 2 { play.book() } else { name }, play.bindings.label(cap));
                    let cap = cap.as_str();
                    let w = ui.width(SYSB, 14.0, name) + ui.width(SYS, 11.0, cap) + 49.0;
                    let q = rect(x, y, w, 36.0);
                    let over = ui.over(q);
                    if i == tab {
                        ui.shaded(q, 0.0, tint(0x1f9dff, 0.2), tint(0x1f9dff, 0.53));
                    } else {
                        ui.fill(q, if over { tint(0x1f9dff, 1.0) } else { tint(0x0f335c, 0.4) });
                    }
                    ui.fill(rect(q.x, q.y + 34.0, w, 2.0), if i == tab { tint(0xbff0ff, 1.0) } else { tint(0x4fc3ff, 0.25) });
                    let c = tint(if i == tab || over { 0xffffff } else { 0xa9dcff }, 1.0);
                    let tw = ui.text(q.x + 15.0, q.y + 22.0, SYSB, 14.0, Align::Left, c, name);
                    let k = rect(q.x + 15.0 + tw + 7.0, q.y + 9.0, ui.width(SYS, 11.0, cap) + 12.0, 17.0);
                    ui.panel(k, 3.0, tint(0xd8f1ff, 0.12));
                    ui.text(k.x + k.w * 0.5, k.y + 12.5, SYS, 11.0, Align::Mid, tint(0xbfe8ff, 1.0), cap);
                    if ui.pressed(q) && i != tab {
                        done = Done::Tab(i);
                    }
                    x += w + 4.0;
                }
            } else if more {
                let w = ui.width(BOLD, 14.0, "← Back") + 26.0;
                if plain(ui, rect(r.x + 16.0, y, w, 36.0), "← Back", "") {
                    done = Done::Back;
                }
            }
        }
        // the part that can be scrolled
        let view = rect(r.x + 3.0, r.y + top_pad + nav - 10.0, r.w - 6.0, room + 24.0);
        ui.clip(view);
        let x = r.x + pad;
        let mut y = r.y + top_pad + nav - self.scroll;
        let y0 = y;
        if sys {
            let tw = ui.width(SYSB, 26.0, &s.title) + 68.0;
            let q = rect(r.x + (r.w - tw) * 0.5, y, tw, 42.0);
            ui.fill(q, tint(0x1f9dff, 0.12));
            ui.frame(q, 0.0, 1.0, tint(0x4fc3ff, 0.5));
            ui.shine(r.x + r.w * 0.5, y + 30.0, SYSB, 26.0, Align::Mid, tint(0xffffff, 1.0), tint(0x5fc8ff, 1.0), &s.title);
        } else {
            let ink = look.ink;
            for (i, t) in ui.wrap(HEAD_F, 27.0, text_w, &s.title).iter().enumerate() {
                ui.text(x, y + 25.5 + i as f32 * 32.4, HEAD_F, 27.0, Align::Left, ink, t);
            }
        }
        if let Some(pic) = s.pic {
            let q = rect(x + inner - 240.0, y, 240.0, 150.0);
            ui.fill(q, tint(0x241d2e, 1.0));
            ui.picture(q.inset(3.0), pic, [0.0, 0.0, 1.0, 1.0], [1.0; 4]);
        }
        y += head(ui, text_w);
        let mut inside = Done::Nothing;
        {
            let mut p = Pen { ui, look: s.skin.look(), skin: s.skin, done: &mut inside, draw: true };
            for b in s.body {
                y += Desk::block(&mut p, self, play, atlas, b, x, y, text_w);
            }
            if s.pic.is_some() {
                y = y.max(y0 + 162.0);
            }
            if !s.opts.is_empty() {
                p.buttons(x, y + 16.0, inner, s.opts, 15.0, [16.0, 9.0], true);
            }
        }
        ui.unclip();
        if most > 0.0 {
            let t = rect(r.x + r.w - 12.0, view.y + 6.0, 5.0, view.h - 12.0);
            ui.panel(t, 2.5, [look.ink[0], look.ink[1], look.ink[2], 0.15]);
            let k = room / high;
            let q = rect(t.x, t.y + t.h * (1.0 - k) * self.scroll / most, t.w, t.h * k);
            ui.panel(q, 2.5, [look.ink[0], look.ink[1], look.ink[2], 0.55]);
            if ui.drag(99, rect(t.x - 6.0, t.y, t.w + 12.0, t.h)) {
                self.scroll = ((ui.mouse.pos[1] - t.y) / t.h - k * 0.5).clamp(0.0, 1.0 - k) / (1.0 - k).max(0.01) * most;
            }
        }
        ui.fade = 1.0;
        // what is held goes with the mouse, over everything else
        if let Some(h) = self.held.as_ref().filter(|h| h.away) {
            let [x, y] = ui.mouse.pos;
            let q = rect(x - 23.0, y - 23.0, 46.0, 46.0);
            match tome(&h.id).filter(|_| matches!(h.from, From::Tome | From::Key(_))) {
                Some(t) => ui.icon(q.inset(5.0), icons::line(t.skill.icon), 2.4, tint(0xffffff, 1.0)),
                None => goods(ui, q, &h.id, 0.95),
            }
        }
        if matches!(done, Done::Nothing) { inside } else { done }
    }
    pub fn closed(&mut self) {
        self.title.clear();
        self.typing = None;
        self.held = None;
        self.scroll = 0.0;
    }
}
