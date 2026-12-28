//! Before the game: the heroes one has, and the mirror where a new one is made.

use crate::actors::{body::*, clips, gestures, hair, person::*};
use crate::play::fx::Prop;
use crate::input::Input;
use crate::play::data::CLASSES;
use crate::play::fighter::{stance_of, uniform};
use crate::play::icons;
use crate::play::kinds::class;
use crate::play::scene::{arms, Arms};
use crate::play::stage::{Shot2, Stage};
use crate::play::*;
use crate::save::*;
use crate::shelf::{Shelf, ROOM};
use crate::ui::*;
use crate::actors::anim::*;
use ink::mesh::*;
use ink::platform::key;
use ink::render::*;
use ink::ui::*;
use ink::*;
use std::rc::Rc;
use wire::Preset;

mod presets;
pub mod wardrobe;

pub const INK: u32 = 0x241d2e;
pub const PAPER: u32 = 0xefe6d2;
pub const PAPER2: u32 = 0xe2d5ba;
pub const RED: u32 = 0xa93a3f;
const FINE: u32 = 0x6b5d63;
pub const GOLD: u32 = 0xf3dfa8;
/// Bad news, on something dark.
pub const BAD: u32 = 0xffa08f;
/// Where the pages before the game stand: in the dark street to the left, so that nobody stands in front of the
/// painting, and under the crest and the name.
pub const LEFT: f32 = 0.045;
pub const TOP: f32 = 188.0;

/// Skin as people have it: four fair tones, four golden ones and four dark ones, each group from the lightest down. The warm default follows the original twelve.
const SKIN: [u32; 13] = [0xf6dccb, 0xefcab2, 0xe2b496, 0xcf9c7c, 0xf3d6b3, 0xe6be95, 0xd0a077, 0xae7d57, 0x936347, 0x774d38, 0x5d3d2f, 0x483029, 0xf0bb99];
/// Elves are mostly fair, the way people are, and one in a while is as pale as the moon.
const FAIR: [u32; 8] = [0xf8e1d3, 0xf3d2be, 0xe9c2a8, 0xd9ab8e, 0xf3d6b3, 0xcf9c74, 0x774d38, 0xdcd4e2];
const GREEN: [u32; 8] = [0x7f9a5c, 0x6b8a4f, 0x8fa86a, 0x9aa05c, 0x6f8f7a, 0xa08a62, 0x5f7a6a, 0xb0a070];
const HELL: [u32; 8] = [0xd8a0a0, 0xb9a2b8, 0xc96a5a, 0x8a5a7a, 0xa9b0d0, 0x7a6a9a, 0xe8d6dc, 0x6a4a5a];
const HAIR: [u32; 12] = [0x2a2434, 0x5a3a2a, 0x8a4a30, 0xc98a5a, 0xe0bb5c, 0xefe6c8, 0xdfe6ea, 0xb0403d, 0xd98a9b, 0x7a5ac0, 0x4f86b8, 0x4c8f7a];
const EYES: [u32; 8] = [0x4f86b8, 0x5a8a5a, 0x7a5a3a, 0xd9a441, 0xc0453f, 0x8a62b0, 0x4fb0a8, 0x8a8790];
const CLOTH: [u32; 10] = [0x2d4468, 0x7c2f38, 0x3f6b48, 0x4a4377, 0x7a5a3d, 0xc08a3a, 0x3a3547, 0xd8dcd4, 0x8f6f9a, 0x2f7f84];
const FUR: [u32; 8] = [0x8a8790, 0xd89a55, 0xc8662f, 0x6b4a34, 0x3a3540, 0xefe4d2, 0xd3a45a, 0xb99a78];
const HORN: [u32; 6] = [0x2a1f28, 0xe6dcc4, 0x7c2f38, 0xc99a45, 0x4a4377, 0xd8dcd4];
const EMBER: [u32; 6] = [0xff4a5a, 0xff8a3a, 0xb05aff, 0x4fd0ff, 0x6af07a, 0xffd24a];
const LEGC: [u32; 6] = [0x2a2434, 0xf4efe6, 0x7c2f38, 0x35507f, 0x5b4a3a, 0x8f6f9a];
const SHOEC: [u32; 6] = [0x6d4634, 0x2a2434, 0x7c2f38, 0xd8dcd4, 0x35507f, 0xc08a3a];
/// How a bust is held, and what one is told about it.
const HELD: [(&str, &str); 7] = [("As the clothes are sewn", ""), ("Natural", "Nothing holds it. Lower, softer, a little apart."), ("Lifted", "Carried from below, full on top."), ("Pushed together", "Up and in, with a deep line between."), ("Banded", "A band straight across that it swells over."), ("Apart", "Each side for itself, with room between."), ("Bound flat", "Pressed close to the ribs. Good for archery.")];
type List = &'static [(u8, &'static str)];
const TOPS: [List; 2] = [&[(41, "Pearl petal bodice"), (39, "Sunspire doublet"), (40, "Frost lily blouse"), (35, "Moonveil robe"), (36, "Embercourt robe"), (34, "Khazrun forge tunic"),
    (37, "Dawn petal crop"), (38, "Sable wrap crop"), (25, "Velvet heart crop"), (26, "Laced crop vest"), (27, "Dancer bolero"),
    (28, "Sun halter"), (29, "One-shoulder top"), (30, "Starlight cutout"),
    (0, "Blouse"), (1, "Embroidered vest"), (2, "Corset"), (3, "Off the shoulder"), (4, "Crop top"), (5, "Bustier"), (6, "Plunging halter"), (7, "Battle bustier"), (8, "Short jacket"), (9, "Long coat"), (10, "Shirt"), (11, "Knit scoop top"), (12, "Keyhole and harness"), (13, "Halter with airy sleeves"), (14, "Gold-seamed corset"), (16, "Push-up corset"), (17, "Underbust corset"), (18, "Tube top"), (19, "Laced leather"), (21, "Zipped suit"), (22, "Crossed halter"), (23, "Square neck"), (24, "Tied shirt"), (15, "Chest wrap"), (20, "Beach top")], &[(42, "Marshal crosscoat"), (39, "Sunspire doublet"), (40, "Frost lily blouse"), (35, "Moonveil robe"), (36, "Embercourt robe"), (34, "Khazrun forge tunic"),(31, "Miner’s henley"), (32, "Guard tunic"), (33, "Sleeveless gambeson"), (10, "Shirt"), (1, "Embroidered vest"), (8, "Short jacket"), (9, "Long coat")]];
const BOTTOMS: [List; 2] = [&[(0, "Pleated miniskirt"), (1, "Tartan miniskirt"), (2, "Swinging miniskirt"), (3, "Leather miniskirt"), (4, "Layered miniskirt"), (5, "Long skirt with slit"), (6, "Shorts"), (7, "High-cut shorts"), (8, "Sarong"), (9, "Ribbon briefs"), (10, "Battle skirt"), (12, "Bodysuit and train"), (13, "Wrap miniskirt"), (11, "Trousers")], &[(11, "Trousers"), (6, "Shorts"), (14, "Riding breeches"), (15, "Scout trousers")]];
const LEGS: List = &[(0, "Bare"), (1, "Thigh-highs"), (2, "Garter straps"), (3, "Sheer tights"), (4, "Fishnet tights"), (7, "Fishnet thigh-highs"), (5, "Leather straps"), (6, "One stocking")];
const SHOES: [List; 2] = [&[(0, "Ankle boots"), (8, "Sunwing boots"), (9, "Ribbon heels"), (12, "Briar lace-ups"), (13, "Snowpass boots"), (1, "Knee boots"), (2, "Thigh boots"), (3, "Pumps"), (6, "Strapped heels"), (7, "Buckled ankle boots"), (14, "Harbour moccasins"), (15, "Dragoon boots"), (16, "Moon slippers"), (17, "Copper gaiters"), (4, "Sandals"), (5, "Barefoot")], &[(1, "Boots"), (10, "Ironkeep greaves"), (11, "Forge boots"), (12, "Briar lace-ups"), (13, "Snowpass boots"), (0, "Short boots"), (7, "Buckled ankle boots"), (14, "Harbour moccasins"), (15, "Dragoon boots"), (16, "Moon slippers"), (17, "Copper gaiters"), (4, "Sandals"), (5, "Barefoot")]];
const SHOW: [List; 2] = [&[(0, "Covered"), (1, "Fitted"), (2, "Daring"), (3, "Bold")], &[(0, "Buttoned"), (1, "Open collar"), (2, "Open shirt"), (3, "Bare chest")]];
const KIN: List = &[(1, "Cat"), (2, "Wolf"), (3, "Fox"), (4, "Hare"), (5, "Bear"), (6, "Lion")];
const NAMES: [[&[&str]; 2]; 6] = [
    [&["Mira", "Runa", "Sable", "Tamsin", "Elin"], &["Kai", "Alden", "Ivo", "Leif", "Soren"]],
    [&["Aerin", "Nimue", "Thessaly", "Lirien"], &["Lorien", "Sylas", "Caelum", "Ilphas"]],
    [&["Tikka", "Saffi", "Nyx", "Zuri"], &["Ruk", "Brann", "Grove", "Hask"]],
    [&["Ushka", "Shara", "Zelga", "Varka"], &["Gorrak", "Drogh", "Thokk", "Rendar"]],
    [&["Lilura", "Vesna", "Mirax", "Oriel", "Sethra"], &["Azrik", "Malvo", "Corvin", "Zarel", "Dezmor"]],
    [&["Brynja", "Edda", "Hilda", "Runa"], &["Borin", "Sten", "Orvar", "Torvald"]],
];
pub(super) const PEOPLES: [(&str, Race, &str, &str); 6] = [
    ("human", Race::Human, "Human", "Everywhere, and always late for something."),
    ("elf", Race::Elf, "Elf", "Long ears, longer opinions. At home in Elowyn."),
    ("beast", Race::Beast, "Beastfolk", "Ears, tail and claws. At home in Rukhara."),
    ("orc", Race::Orc, "Orc", "Tusks, shoulders and a short temper. You begin among the outcasts in the wilds: folk fear you, and city guards draw steel on sight."),
    ("demon", Race::Demon, "Demon", "Horns, wings and a very bad reputation. You begin among the outcasts in the wilds: folk fear you, and city guards draw steel on sight."),
    ("dwarf", Race::Dwarf, "Dwarf", "Short, broad-shouldered folk of the mountain halls."),
];
fn skins(p: usize) -> &'static [u32] {
    [&SKIN[..], &FAIR, &SKIN, &GREEN, &HELL, &SKIN][p]
}
/// Coat, cape and scarf as each class wears them.
fn dyes(cls: &str) -> (u32, Option<u32>, Option<u32>) {
    match cls {
        "knight" => (0x35507f, Some(0x7c2f38), None),
        "hunter" => (0x4c6b48, Some(0x3e5a41), Some(0xa93a3f)),
        "mage" => (0x4a4377, None, None),
        "alchemist" => (0x7a5a3d, None, Some(0xa93a3f)),
        "smith" => (0x6b4030, None, Some(0xa93a3f)),
        _ => (0x2d4468, Some(0x2d4468), Some(0xa93a3f)),
    }
}
/// Somebody of each class for the pictures one chooses from.
pub fn model_of(cls: &'static str) -> Look {
    let (f, style, hair, iris) = match cls {
        "knight" => (true, hair::Style::Braid, 0xe0bb5c, 0x4f86b8),
        "hunter" => (true, hair::Style::Ponytail, 0x8a4a30, 0x5a8a5a),
        "mage" => (true, hair::Style::Long, 0x7a5ac0, 0x8a62b0),
        "alchemist" => (false, hair::Style::Wild, 0xdfe6ea, 0x4fb0a8),
        "smith" => (false, hair::Style::Short, 0x8a4a30, 0x7a5a3a),
        _ => (false, hair::Style::Wild, 0x2a2434, 0x4f86b8),
    };
    let (coat, cape, scarf) = dyes(cls);
    let mut l = Look { build: Build { female: f, muscle: if cls == "smith" { 0.9 } else if f { 0.25 } else { 0.5 }, bust: 0.55, ..Default::default() }, hair: hex(hair), iris: hex(iris), style, outfit: uniform(cls), main: hex(coat), second: hex(cape.unwrap_or(0x3a3547)), ..Default::default() };
    l.wear = Wear { chosen: true, cape: cape.map(hex), scarf: scarf.map(hex), hat: cls == "mage", show: if f { 2 } else { 1 }, ..l.wear };
    l.extra.beard = if cls == "smith" { 1 } else { 0 };
    l
}

/// What one wants done with the heroes one has.
pub enum Wish {
    Nothing,
    Play(u32),
    /// Home from the server.
    Leave,
    Delete(u32),
    /// How they look is to be kept as a preset.
    Keep(u32),
}
/// The heroes one has on a server. Nobody lives anywhere else.
#[derive(Default)]
pub struct Lobby {
    pub heroes: Vec<Save>,
    pub maker: Option<Box<Maker>>,
    /// Who is chosen, by the place they have on the server.
    chosen: Option<u32>,
    /// Asked twice before a hero is let go.
    sure: Option<u32>,
    scroll: f32,
    /// Why one is back here, when it was not one's own idea.
    pub note: String,
    pub server: String,
}
fn text_button(ui: &mut Ui, r: Rect, t: &str, main: bool, see: f32) -> bool {
    let over = ui.over(r);
    if main {
        ui.fill(r, tint(if over { INK } else { RED }, see));
        ui.text(r.x + r.w * 0.5, r.y + r.h * 0.5 + 6.5, HEAD_F, 18.0, Align::Mid, tint(PAPER, see), t);
    } else {
        let w = ui.text(r.x + r.w * 0.5, r.y + r.h * 0.5 + 5.0, BOLD, 14.0, Align::Mid, tint(if over { RED } else { INK }, see), t);
        ui.fill(rect(r.x + (r.w - w) * 0.5, r.y + r.h * 0.5 + 8.0, w, 1.2), tint(if over { RED } else { INK }, see));
    }
    ui.pressed(r)
}
/// How the figure in the creator stands: what the button says, what the body does, where the hands are, how fast the legs
/// go, and whether a weapon is held ready. The first is how everybody stands until something else is chosen: straight,
/// and turned towards whoever looks.
struct Pose {
    name: &'static str,
    clip: Option<&'static crate::actors::anim::Clip>,
    hands: Option<Hands>,
    speed: f32,
    ready: bool,
}
const fn pose(name: &'static str) -> Pose {
    Pose { name, clip: None, hands: None, speed: 0.0, ready: false }
}
static POSES: [Pose; 14] = [
    pose("Straight"),
    pose("Relaxed"),
    Pose { hands: Some(Hands::OnHips), ..pose("Hands on hips") },
    Pose { hands: Some(Hands::Crossed), ..pose("Arms crossed") },
    Pose { ready: true, ..pose("Ready to fight") },
    Pose { clip: Some(&gestures::THINK), ..pose("Thinking") },
    Pose { clip: Some(&clips::WAVE), ..pose("Waving") },
    Pose { clip: Some(&gestures::BOW), ..pose("Bowing") },
    Pose { clip: Some(&clips::CHEER), ..pose("Cheering") },
    Pose { clip: Some(&clips::LAUGH), ..pose("Laughing") },
    Pose { clip: Some(&gestures::KNEELING), ..pose("Kneeling") },
    Pose { speed: fighter::WALK, ..pose("Walking") },
    Pose { speed: fighter::JOG, ..pose("Jogging") },
    Pose { speed: fighter::RUN, ..pose("Sprinting") },
];
/// Where the buttons for them stand, from the right edge. In a narrow window there is only one, which goes on to the next.
const POSE_W: f32 = 150.0;
const POSE_TOP: f32 = 92.0;
const POSE_STEP: f32 = 37.0;
/// Dark glass in front of the painting, with a thread of gold around it.
pub fn glass(ui: &mut Ui, r: Rect) {
    ui.glow(r, 4., 26., tint(0x05060f, 0.45));
    ui.shaded(r, 0., tint(0x1b1a38, 0.93), tint(0x0e0f24, 0.95));
    ui.frame(r, 0., 1.5, tint(GOLD, 0.42));
}
/// The gem of the crest, `s` high from the middle.
pub fn gem(ui: &mut Ui, x: f32, y: f32, s: f32, see: f32) {
    let w = s * 0.64;
    let at = |k: f32| [[x, y - s * k], [x + w * k, y], [x, y + s * k], [x - w * k, y]];
    ui.shape(&at(1.22), tint(INK, see), tint(INK, see));
    ui.shape(&at(1.), tint(0xc9fbff, see), tint(0x1c8fe8, see));
    ui.shape(&[[x, y - s], [x, y + s], [x - w, y]], tint(0xffffff, 0.85 * see), tint(0x4fdcf5, 0.5 * see));
}
/// A page of glass with its name, a line of gold under it and a gem on the line. Gives the room inside.
pub fn page(ui: &mut Ui, r: Rect, title: &str, small: &str) -> Rect {
    glass(ui, r);
    ui.label(r.x + 28., r.y + 48., HEAD_F, 30., Align::Left, tint(PAPER, 1.), title);
    ui.text(r.x + r.w - 28., r.y + 45., BOLD, 14., Align::Right, tint(GOLD, 0.95), small);
    ui.sideways(rect(r.x + 28., r.y + 68., r.w - 56., 1.5), tint(GOLD, 0.9), tint(GOLD, 0.12));
    gem(ui, r.x + 28., r.y + 68.7, 8., 1.);
    rect(r.x + 28., r.y + 84., r.w - 56., r.h - 84. - 26.)
}
/// Something to press. The one thing most people want is red.
pub fn press(ui: &mut Ui, r: Rect, t: &str, main: bool) -> bool {
    let over = ui.over(r);
    let cut = 10. / r.w;
    let c = match (main, over) { (true, true) => 0xc9474c, (true, false) => RED, (false, true) => 0x43427a, (false, false) => 0x2b2b52 };
    ui.plate(r, cut, tint(c, 0.97));
    ui.plate_frame(r, cut, 1.5, tint(GOLD, if over { 0.95 } else if main { 0.55 } else { 0.28 }));
    let size = if r.h > 60. { 26. } else if r.h > 44. { 19. } else { 15. };
    ui.text(r.x + r.w * 0.5, r.y + r.h * 0.5 + size * 0.36, HEAD_F, size, Align::Mid, tint(if over { 0xffffff } else { PAPER }, 1.), t);
    ui.pressed(r)
}
/// Words that can be pressed, with no more than a line under them. `end` is where they end.
pub fn link(ui: &mut Ui, end: f32, y: f32, t: &str, c: u32) -> bool {
    let w = ui.width(BOLD, 14., t);
    let r = rect(end - w - 8., y - 20., w + 16., 30.);
    let c = if ui.over(r) { 0xffffff } else { c };
    ui.text(end, y, BOLD, 14., Align::Right, tint(c, 1.), t);
    ui.fill(rect(end - w, y + 4., w, 1.), tint(c, 0.6));
    ui.pressed(r)
}
impl Lobby {
    pub fn of(mut heroes: Vec<Save>, server: String) -> Lobby {
        heroes.sort_by(|a, b| b.get("played").total_cmp(&a.get("played")));
        Lobby { chosen: heroes.first().map(|s| s.slot), heroes, server, ..Default::default() }
    }
    /// Somebody new, or somebody as they are now, comes first in the list.
    pub fn put(&mut self, s: Save) {
        self.chosen = Some(s.slot);
        self.heroes.retain(|q| q.slot != s.slot);
        self.heroes.insert(0, s);
    }
    pub fn gone(&mut self, slot: u32) {
        self.heroes.retain(|s| s.slot != slot);
        self.chosen = self.heroes.first().map(|s| s.slot);
    }
    /// The heroes, beside the painting.
    pub fn roster(&mut self, ui: &mut Ui, stage: &mut Stage, input: &Input, shelf: &Shelf) -> Wish {
        const ROW: f32 = 100.;
        let mut wish = Wish::Nothing;
        let n = self.heroes.len();
        let free = n < 12;
        let rows = (n + free as usize) as f32;
        // bad news can take a few lines
        let w = 560.;
        let news = if self.note.is_empty() { Vec::new() } else { ui.wrap(BOLD, 14., w - 56., &self.note) };
        let news: Vec<String> = news.into_iter().take(4).map(String::from).collect();
        let head = 84. + if news.is_empty() { 0. } else { news.len() as f32 * 19. + 10. };
        let h = (head + rows * ROW + 88.).min(ui.h - TOP - 34.);
        let r = rect(ui.w * LEFT, TOP, w, h);
        let q = page(ui, r, &self.server, &if n == 1 { "1 hero".into() } else { format!("{n} heroes") });
        for (i, l) in news.iter().enumerate() {
            ui.text(q.x, q.y + 12. + i as f32 * 19., BOLD, 14., Align::Left, tint(BAD, 1.), l);
        }
        let view = rect(q.x - 6., r.y + head, q.w + 12., h - head - 88.);
        let most = (rows * ROW - view.h).max(0.);
        if view.has(ui.mouse.pos) {
            self.scroll -= ui.mouse.wheel * 60.;
        }
        self.scroll = self.scroll.clamp(0., most);
        ui.clip(view);
        let mut y = view.y - self.scroll;
        let mut gone = None;
        for s in &self.heroes {
            let q = rect(q.x, y, q.w, ROW - 10.);
            y += ROW;
            let (on, over) = (self.chosen == Some(s.slot), ui.over(q));
            ui.sideways(q, tint(if on { 0x3d3b78 } else if over { 0x302f5e } else { 0x232247 }, 0.95), tint(if on { 0x2a2856 } else { 0x1b1a38 }, 0.95));
            if on {
                ui.frame(q, 0., 2., tint(GOLD, 0.95));
            }
            let face = rect(q.x + 9., q.y + 9., 72., 72.);
            ui.fill(face.inset(-1.5), tint(GOLD, if on { 0.9 } else { 0.4 }));
            ui.fill(face, tint(0x6d8fb0, 1.));
            let name = format!("card.{}", s.slot);
            stage.want(&name, &attired(s), "", 0, Shot2::Bust);
            if ui.has_picture(&name) {
                ui.picture(face, &name, [0., 1., 1., 0.], [1.; 4]);
            } else {
                ui.picture(face.inset(12.), "crest", [0., 0., 1., 1.], [1., 1., 1., 0.45]);
            }
            ui.text(q.x + 98., q.y + 38., HEAD_F, 22., Align::Left, tint(PAPER, 1.), &s.name);
            let at = s.word("at");
            ui.text(q.x + 98., q.y + 63., BODY, 14.5, Align::Left, tint(PAPER, 0.75), &format!("Level {} {}  ·  {}", s.level(), class(s.cls()).name, if at.is_empty() { "Lightholm" } else { at }));
            let sure = self.sure == Some(s.slot);
            if on {
                if shelf.has(s.cls(), &look_text(&s.look)) {
                    ui.text(q.x + q.w - 18., q.y + 36., BODY, 14., Align::Right, tint(PAPER, 0.6), "Saved as a preset");
                } else if !shelf.full() && link(ui, q.x + q.w - 18., q.y + 36., "Save as preset", GOLD) {
                    wish = Wish::Keep(s.slot);
                }
            }
            if on && link(ui, q.x + q.w - 18., q.y + 63., if sure { "Really delete?" } else { "Delete" }, if sure { BAD } else { PAPER }) {
                if sure { gone = Some(s.slot) } else { self.sure = Some(s.slot) }
            } else if ui.pressed(q) && !on {
                (self.chosen, self.sure) = (Some(s.slot), None);
            }
        }
        if free {
            let q = rect(q.x, y, q.w, ROW - 10.);
            let over = ui.over(q);
            ui.fill(q, tint(if over { 0x302f5e } else { 0x1d1c3c }, 0.9));
            ui.frame(q, 0., 1.5, tint(GOLD, if over { 0.9 } else { 0.25 }));
            ui.text(q.x + 45., q.y + 60., HEAD_F, 42., Align::Mid, tint(GOLD, 1.), "+");
            ui.text(q.x + 98., q.y + 38., HEAD_F, 22., Align::Left, tint(PAPER, 1.), "New hero");
            ui.text(q.x + 98., q.y + 63., BODY, 14.5, Align::Left, tint(PAPER, 0.75), &if n == 0 { "Somebody has to be the first".into() } else { format!("Room for {} more", 12 - n) });
            if ui.pressed(q) {
                self.maker = Some(Box::new(Maker::new()));
            }
        }
        ui.unclip();
        if most > 0. {
            // there are more of them than one sees
            let (x, long) = (r.x + r.w - 15., view.h - 10.);
            let k = view.h / (rows * ROW);
            ui.fill(rect(x, view.y, 3., long), tint(GOLD, 0.15));
            ui.fill(rect(x, view.y + self.scroll / most * long * (1. - k), 3., long * k), tint(GOLD, 0.8));
        }
        let y = r.y + h - 74.;
        if press(ui, rect(q.x, y, 170., 50.), "Leave server", false) || input.hit.contains(&key::ESC) {
            wish = Wish::Leave;
        }
        let go = rect(q.x + q.w - 230., y, 230., 50.);
        match self.chosen {
            Some(slot) if press(ui, go, "Play", true) || input.hit.contains(&key::ENTER) => wish = Wish::Play(slot),
            None if press(ui, go, "Make a hero", true) || input.hit.contains(&key::ENTER) => self.maker = Some(Box::new(Maker::new())),
            _ => {}
        }
        // up and down goes through them
        let step = input.hit.contains(&key::DOWN) as i32 - input.hit.contains(&key::UP) as i32;
        if let Some(i) = self.heroes.iter().position(|s| Some(s.slot) == self.chosen).filter(|_| step != 0) {
            let i = (i as i32 + step).clamp(0, n as i32 - 1);
            (self.chosen, self.sure) = (Some(self.heroes[i as usize].slot), None);
            self.scroll = self.scroll.clamp((i as f32 + 1.) * ROW - view.h, i as f32 * ROW);
        }
        if let Some(slot) = gone {
            // the server says when they are gone
            self.sure = None;
            return Wish::Delete(slot);
        }
        wish
    }
}
/// The clothes of somebody saved, as they wear them.
pub fn attired(s: &Save) -> Look {
    let mut l = fighter::attire(&s.look, s.cls(), s.gear(s.cls(), 'a'));
    l.extra.helm = false;
    l
}

// ---------- the mirror ----------
struct Show {
    meshes: Vec<gl::Mesh>,
}
impl Show {
    fn new() -> Show {
        let stone = |b: &mut Builder| {
            b.bar(v3(0., -0.24, 0.), v3(0., -0.02, 0.), 1.30, 1.34, 48, hex(0x8f869a), mat::STONE);
            b.next().bar(v3(0., -0.05, 0.), v3(0., 0.0, 0.), 1.12, 1.10, 48, hex(0xc9c0b4), mat::STONE);
            for i in 0..12 {
                let a = i as f32 / 12.0 * TAU;
                b.next().block(v3(a.sin() * 1.22, 0.0, a.cos() * 1.22), Vec3::ONE * 0.09, v3(0.6, a, 0.6), hex(if i % 3 > 0 { 0xd9a441 } else { 0x8fd0ea }), if i % 3 > 0 { mat::METAL } else { mat::GLOW });
            }
        };
        let mut b = Builder::new();
        stone(&mut b);
        // mountains far behind, three rows deep
        let mut m = Builder::new();
        let mut r = Rng::new(7);
        for (row, (z, y, a, c)) in [(-46.0f32, -1.6f32, 9.6f32, 0x9db4d2), (-38.0, -2.6, 6.4, 0x7f98bb), (-30.0, -3.4, 4.0, 0x5f7a94), (-24.0, -4.2, 2.6, 0x42604f)].into_iter().enumerate() {
            // a ridge folded again and again, finer each time
            let mut h: Vec<f32> = (0..=12).map(|_| r.f()).collect();
            let mut k = 0.30;
            for _ in 0..4 {
                let mut n = Vec::new();
                for w in h.windows(2) {
                    n.push(w[0]);
                    n.push((w[0] + w[1]) * 0.5 + (r.f() - 0.5) * k);
                }
                n.push(h[h.len() - 1]);
                h = n;
                k *= 0.56;
            }
            let n = h.len() - 1;
            let p = |i: usize| v3((i as f32 / n as f32 - 0.5) * 120.0, y + h[i].max(0.0) * a, z);
            let haze = hex(0xd8c8bc);
            for i in 0..n {
                let (u, v) = (p(i), p(i + 1));
                let base = hex(c);
                let deep = if row < 2 { a * (0.16 + 0.16 * h[i]) } else { 0.0 };
                let (cu, cv) = (u - v3(0., deep * (0.6 + 0.8 * ((i * 7 % 5) as f32 / 5.0)), 0.), v - v3(0., deep * (0.6 + 0.8 * (((i + 1) * 7 % 5) as f32 / 5.0)), 0.));
                if deep > 0.0 {
                    m.quad([cu, cv, v, u], if u.y < v.y { hex(0xf6f3f4) } else { hex(0xd3dcec) }, mat::GLOW);
                }
                for q in 0..4 {
                    let f = |c: Vec3, q: usize| v3(c.x, lerp(c.y, y - 7.0, q as f32 / 4.0), z);
                    m.quad([f(cu, q + 1), f(cv, q + 1), f(cv, q), f(cu, q)], base.mix(haze, 0.13 * q as f32 * if row < 3 { 1.0 } else { 0.0 }), mat::GLOW);
                }
                let (lu, lv) = (v3(u.x, y - 7.0, z), v3(v.x, y - 7.0, z));
                m.quad([v3(u.x, -40.0, z), v3(v.x, -40.0, z), lv, lu], base.mix(haze, if row < 3 { 0.52 } else { 0.0 }), mat::GLOW);
            }
            m.next();
        }
        Show { meshes: vec![b.upload(), m.upload()] }
    }
}
pub struct Maker {
    pub look: Look,
    pub cls: usize,
    people: usize,
    pub name: String,
    page: usize,
    /// The presets lie on top of whichever page it is.
    library: bool,
    /// Asked twice before a preset is thrown away.
    sure: Option<String>,
    /// Presets that have been kept or thrown away here, and that the server has to hear of.
    pub kept: Vec<Preset>,
    closet: wardrobe::Browser,
    sections: [u8;2],
    typing: bool,
    dyed: bool,
    furred: bool,
    roll: f32,
    high: f32,
    err: String,
    /// Which palette stands open: hue, colour and light.
    mix: Option<(&'static str, [f32; 3])>,
    orbiting: bool,
    axis: Option<usize>,
    drag_sum: [f32;2],
    yaw: f32,
    pitch: f32,
    tilt: f32,
    zoom: f32,
    z: f32,
    model: Option<(Person, Look)>,
    armed: bool,
    pub pose: usize,
    show: Show,
    rng: Rng,
    time: f32,
}
fn seg(ui: &mut Ui, x: f32, y: &mut f32, w: f32, l: &[(u8, &str)], on: u8) -> Option<u8> {
    let mut hit = None;
    let (mut at, mut row) = (0.0, 0.0);
    for (v, t) in l {
        let b = ui.width(BOLD, 14.0, t) + 26.0;
        if at > 0.0 && at + b > w {
            (at, row) = (0.0, row + 1.0);
        }
        let r = rect(x + at, *y + row * 41.0, b, 36.0);
        let over = ui.over(r);
        ui.panel(r,4.,tint(if *v==on {0x302f53} else if over {0xfff4d8}else{PAPER2},1.));
        if *v==on {ui.fill(rect(r.x+7.,r.y+r.h-3.,r.w-14.,2.),tint(GOLD,1.));}
        ui.text(r.x + 13.0, r.y + 23.0, BOLD, 14.0, Align::Left, tint(if *v == on { PAPER } else { INK }, 1.0), t);
        if ui.pressed(r) {
            hit = Some(*v);
        }
        at += b + 5.0;
    }
    *y += (row + 1.0) * 41.0 - 5.0;
    hit
}
fn title(ui: &mut Ui, x: f32, y: &mut f32, t: &str) {
    ui.text(x, *y + 28.0, BOLD, 14.0, Align::Left, tint(INK, 1.0), t);
    *y += 40.0;
}
fn slide(ui: &mut Ui, id: u64, x: f32, y: &mut f32, w: f32, v: &mut f32) {
    ui.slider(id, rect(x, *y, w-35., 18.), v, tint(RED,1.), tint(0xcbbd9f,1.));
    ui.text(x+w,*y+14.,BOLD,12.,Align::Right,tint(FINE,1.),&format!("{:.0}",*v*100.));
    *y += 24.0;
}
fn note(ui: &mut Ui, x: f32, y: &mut f32, w: f32, t: &str) {
    let h = ui.paragraph(x, *y + 8.0, w, BODY, 12.5, 1.4, tint(FINE, 1.0), t);
    *y += h + 10.0;
}
fn from_hsv(c: [f32; 3]) -> Rgb {
    let f = |n: f32| {
        let k = (n + c[0] * 6.0) % 6.0;
        ((c[2] * (1.0 - c[1] * k.min(4.0 - k).clamp(0.0, 1.0))) * 255.0).round() as u8
    };
    Rgb(f(5.0), f(3.0), f(1.0))
}
fn to_hsv(c: Rgb) -> [f32; 3] {
    let (r, g, b) = (c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let d = hi - lo;
    let h = if d < 1e-4 { 0.0 } else if hi == r { ((g - b) / d).rem_euclid(6.0) } else if hi == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    [h / 6.0, if hi > 0.0 { d / hi } else { 0.0 }, hi]
}
// Shared by the face tab and the full roll. Keep dye, hair, ears and body intact.
pub(crate) fn randomize_face(l: &mut Look, r: &mut Rng) {
    let b = &mut l.build;
    let breadth = r.f();
    let angle = r.f();
    b.head = 0.21 + 0.69 * r.f();
    b.width = breadth;
    b.jaw = 0.38 * breadth + 0.62 * angle;
    b.point = 0.54 * (1.0 - angle) + 0.46 * r.f();
    b.cheeks = 0.30 * (1.0 - angle) + 0.70 * r.f();
    b.chin = r.f();
    b.nose = r.f();
    b.nose_y = 0.15 + 0.70 * r.f();
    b.gap = 0.12 + 0.76 * r.f();
    b.eye_y = r.f();
    b.mouth_y = 0.10 + 0.80 * r.f();
    l.eyes = r.f();
    l.tilt = r.f();
    l.brows = r.f();
    l.mouth = r.f();
}

impl Maker {
    pub fn new() -> Maker {
        let (coat, cape, _) = dyes("swordsman");
        let mut look = Look { build: Build { bust: 0.5, hips: 0.55, seat: 0.5, muscle: 0.2, ..Default::default() }, skin: hex(SKIN[12]), hair: hex(HAIR[1]), iris: hex(EYES[0]), outfit: uniform("swordsman"), main: hex(coat), second: hex(cape.unwrap()), ..Default::default() };
        look.wear = wardrobe::base_layer(true);
        Maker { look, closet: Default::default(), cls: 0, people: 0, name: String::new(), page: 0, library: false, sure: None, kept: Vec::new(), sections:[0,2], typing: false, dyed: false, furred: false, roll: 0.0, high: 0.0, err: String::new(), mix: None, orbiting: false, axis: None, drag_sum:[0.;2], yaw: 0.0, pitch: 0.0, tilt: 0.0, zoom: 0.0, z: 0.0, model: None, armed: false, pose: 0, show: Show::new(), rng: Rng::new((std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.subsec_nanos())) | 1), time: 0.0 }
    }
    /// The mirror as it is after some choices, for whoever wants to look at a page of it.
    pub fn open_at(people: &str, female: bool, page: usize, part: u8) -> Maker {
        let mut m = Maker::new();
        m.of_sex(female);
        m.of_people(PEOPLES.iter().position(|p| p.0 == people).unwrap_or(0));
        // the one after the last page is the presets
        m.library = page > 3;
        m.page = if m.library { 0 } else { page };
        if page < 2 { m.sections[page] = part; }
        m.zoom = if page == 1 { 1.0 } else { 0.0 };
        m
    }
    /// How the figure looks with what is chosen now.
    fn worn(&self) -> Look {
        let mut l = fighter::attire(&self.look, CLASSES[self.cls].id, 0);
        // nobody hides the face while it is being made
        if self.page == 1 {
            (l.extra.helm, l.wear.hat) = (false, false);
        }
        // the straps come with the weapons
        if self.page != 3 {
            l.wear.slung = 0;
        }
        l
    }
    /// The figure on its pedestal. Gives what has to be drawn.
    pub fn stand(&mut self, a: &Rc<assets::Assets>, input: &Input, panel: bool, dt: f32) {
        self.time += dt;
        let want = self.worn();
        let armed = self.page == 3;
        // Apply scale immediately while the new leg proportions are sculpted.
        let sculpt = want;
        if let Some((m, _)) = &mut self.model {
            m.scale = want.scale();
        }
        if self.model.as_ref().is_none_or(|m| m.1 != sculpt || !a.studio.current(&m.0.cast)) {
            // first one made in a hurry, and then the proper one
            if let Some(c) = a.studio.latest(&sculpt).filter(|c| self.model.as_ref().is_none_or(|m| !Rc::ptr_eq(c, &m.0.cast))) {
                let mut p = Person::new(c, Stance::None, 0.31);
                if let Some((old, _)) = &mut self.model {
                    let spread = p.anim.spread;
                    std::mem::swap(&mut p.anim, &mut old.anim);
                    p.anim.spread = spread;
                }
                p.scale = want.scale();
                let shown = p.cast.asked;
                self.model = Some((p, shown));
            }
        }
        if input.pressed[0] {
            self.orbiting = !panel;
            self.axis = None;
            self.drag_sum = [0.;2];
        }
        if !input.buttons[0] { self.orbiting = false; }
        if self.orbiting && input.buttons[0] && !input.pressed[0] {
            for i in 0..2 { self.drag_sum[i] += input.drag[i]; }
            let [x,y] = self.drag_sum.map(f32::abs);
            if self.axis.is_none() && x.max(y) >= 3. { self.axis = Some((y > x) as usize); }
            match self.axis {
                Some(0) => self.yaw += input.drag[0] * 0.012,
                Some(_) => self.pitch = (self.pitch + input.drag[1] * 0.009).clamp(-1.15,1.35),
                None => {}
            }
        }
        if !panel {
            self.zoom = (self.zoom + input.wheel * 0.16).clamp(0.0, 1.0);
        }
        self.z = damp(self.z, self.zoom, 6.0, dt);
        self.tilt = damp(self.tilt, self.pitch, 12.0, dt);
        let time = self.time;
        if let Some((m, _)) = &mut self.model {
            let c = &CLASSES[self.cls];
            m.pos = Vec3::ZERO;
            m.yaw = self.yaw;
            m.anim.rest = fighter::rest_of(c.id, 0);
            m.anim.stance = if armed && !matches!(c.id, "hunter" | "alchemist") { stance_of(c.stance) } else { Stance::None };
            m.anim.grip = armed && c.id != "hunter";
            m.anim.bow = armed && c.id=="hunter";
            m.anim.left_grip = armed && matches!(c.id, "hunter" | "knight");
            if armed {
                let name = crate::play::scene::weapon_of(c.id, 0);
                if a.models.has(&name) { m.anim.handle = a.models.get(&name).handle.max(0.012); }
            }
            let q = &POSES[self.pose];
            let same = |c: Option<&'static crate::actors::anim::Clip>| c.zip(q.clip).is_some_and(|(a, b)| std::ptr::eq(a, b));
            if q.clip.is_some() && !same(m.anim.clip) {
                m.anim.play(q.clip.unwrap(), 1.0);
            } else if q.clip.is_none() && m.anim.clip.is_some() {
                m.anim.clip = None;
            }
            // for as long as it is chosen
            m.anim.again = true;
            (m.anim.plain, m.anim.hands) = (self.pose == 0, q.hands.filter(|_| !armed));
            let speed = if self.page == 2 && self.closet.speed() > 0.0 { self.closet.speed() } else { q.speed };
            m.update(dt, time, Gait { ready: q.ready, ..Gait::of(speed, want.stature_ratio()) }, self.closet.wind(time), true);
        }
        self.armed = armed;
    }
    pub fn camera(&self, aspect: f32) -> Camera {
        let (skull, k) = self.model.as_ref().map_or((1.63, 1.0), |(m, l)| (m.cast.body.skull.y, l.scale()));
        let head = skull * k;
        // Centre on the remaining canvas. Leave room above long ears.
        let width = aspect * 900.;
        let panel = Self::bounds(width);
        let edge = panel.x + panel.w;
        let mut extra = 0.;
        let mut span = 0.46;
        if let Some((m,l)) = &self.model {
            let b = &m.cast.body;
            if l.extra.kin > 0 {
                extra = crate::actors::extras::ear_base(b,l.extra.kin,1.).2 * k;
            } else if !b.b.race.round_eared() {
                span += 0.24 * b.b.ear_length * b.b.ears;
            }
        }
        let visible = ((width-edge)/900.).max(0.28);
        let fov = 30.0f32.to_radians();
        let portrait = (0.62+extra).max(span/visible);
        let d = lerp(2.74f32.max((head+extra+0.13)*1.21),portrait,self.z)/(2.*(fov*0.5).tan());
        let y = lerp(0.47*head + 0.13 + extra*0.4,head-0.02+extra*0.42,self.z);
        let off = -edge/900.*d*(fov*0.5).tan();
        let dir = v3(0., self.tilt.sin(), self.tilt.cos());
        let at = v3(off, y, 0.);
        Camera { eye: at + dir * d, to: at, fov }
    }
    pub fn env(&self) -> Env {
        let mut e = crate::world::sky::env(10.5, self.time);
        let wind = self.closet.wind(self.time);
        e.wind = [wind.x, wind.z];
        (e.top, e.low) = (hex(0x2b4a7a).vec(), hex(0xe2c8a6).vec());
        (e.sun, e.sun_col, e.shade) = (v3(0.45, 0.80, 0.70).norm(), v3(1.02, 0.97, 0.90), v3(0.70, 0.68, 0.82));
        (e.fog, e.cloud, e.push) = (0.0, -0.2, [0.0; 4]);
        e
    }
    pub fn scene<'a>(&'a self, a: &'a assets::Assets, eye: Vec3) -> Scene<'a> {
        let mut s = Scene::default();
        let turn = Mat4::trs(Vec3::ZERO, Quat::axis(Vec3::Y, self.yaw * 0.3), Vec3::ONE);
        for (i, m) in self.show.meshes.iter().enumerate() {
            s.fixed.push(Fixed { mesh: m, model: if i == 0 { turn } else { Mat4::ID }, centre: Vec3::ZERO, radius: 200.0, shadow: i == 0, two_sided: i > 0, flash: [0.0; 4] });
        }
        if let Some((m, _)) = &self.model {
            s.preview = true;
            m.draw(&mut s, self.time, eye);
            if self.armed {
                let c = CLASSES[self.cls].id;
                arms(a, &mut s, m, c, 0, Arms { out: c != "hunter", ready: true, held: true });
            }
        }
        // sparks that rise around the pedestal
        for i in 0..26 {
            let f = i as f32;
            let r = |k: f32| ((f * 12.9 + k).sin() * 43758.5).fract().abs();
            let y = (r(1.0) * 3.0 + self.time * (0.2 + r(2.0) * 0.4)) % 3.2;
            let b = r(3.0) * TAU + y;
            let d = 1.0 + r(4.0) * 1.8;
            let p = v3(b.sin() * d, y, b.cos() * d - 0.4);
            a.put(&mut s, Prop::Glow, Mat4::trs(p, Quat::axis(Vec3::Y, self.time * 2.0), Vec3::ONE * 0.12), p, 0.1, hex([0xffe9a8, 0x8fd0ea, 0xffffff][i % 3]), 1.0);
        }
        s
    }
    fn bounds(width:f32) -> Rect {
        let margin = if width < 1240. { 16. } else { 34. };
        rect(margin,24.,(width*0.32).clamp(436.,512.),852.)
    }
    pub fn covers(p: [f32; 2], width:f32) -> bool {
        let r = Self::bounds(width);
        p[0] <= r.x+r.w+4. || p[1] >= 807. || Self::poses_fit(width) && p[0] >= width - POSE_W - 24. && (POSE_TOP - 34.0..POSE_TOP + POSE_STEP * POSES.len() as f32).contains(&p[1])
    }
    fn poses_fit(width: f32) -> bool {
        let r = Self::bounds(width);
        width - r.x - r.w > 640.
    }
    fn switch_to(&mut self, page:usize) {
        self.page=page;
        self.library=false;
        self.sure=None;
        self.roll=0.;
        self.high=0.;
        self.mix=None;
        self.zoom=if page==1 {1.} else {0.};
        self.typing=false;
    }
    fn surprise(&mut self) {
        let r = &mut self.rng;
        let p = r.below(PEOPLES.len());
        let f = r.f() < 0.5;
        let s = !f as usize;
        self.people = p;
        self.name = r.pick(NAMES[p][s]).to_string();
        let mut three = |k: f32| ((r.f() + r.f() + r.f() - 1.5) * 0.35 * k + 0.5).clamp(0.0, 1.0);
        let l = &mut self.look;
        l.build = Build { female: f, race: PEOPLES[p].1, ears: three(1.0), wide: three(1.4), waist: three(1.35), bust_width: three(1.4), projection: three(1.4), spacing: three(1.2), drape: three(1.4), ..Default::default() };
        l.tall = three(0.9);
        randomize_face(l, r);
        let b = &mut l.build;
        (b.bust, b.seat, b.hips, b.muscle) = (r.f() * 0.9, 0.1 + r.f() * 0.8, 0.2 + r.f() * 0.7, if f { r.f() * 0.6 } else { 0.2 + r.f() * 0.8 });
        // green and red skin have two tones at the end that only suit whoever chooses them
        l.skin = hex(skins(p)[r.below(if p == 0 || p == 2 || p == 5 { SKIN.len() } else { 6 })]);
        l.style = if f { styles(true)[r.below(styles(true).len() - 1)].0 }
            else { *r.pick(&[hair::Style::Short,hair::Style::Swept,hair::Style::Wild,hair::Style::Spiky,hair::Style::Wolf,hair::Style::Bald]) };
        l.hair = hex(*r.pick(&HAIR));
        l.iris = hex(*r.pick(&EYES));
        l.seed = r.u32() % 900;
        l.extra = Extra { kin: if p == 2 { 1 + r.below(6) as u8 } else { 0 }, horns: if p == 4 { 0.6 + r.f() } else { 0.0 }, wings: if p == 4 { *r.pick(&[0.0, 0.8, 0.8, 1.15]) } else { 0.0 }, horn: hex(*r.pick(&HORN)), mark: if p == 4 { hex(*r.pick(&EMBER)) } else { hex(0) }, fur: hex(*r.pick(&FUR)), full: p == 2 && !f && r.f() < 0.5, beard: if f { 0 } else if PEOPLES[p].1 == Race::Dwarf { *r.pick(&DWARF_BEARDS) } else if r.f() < 0.4 { hair::BEARDS[1 + r.below(hair::BEARDS.len() - 1)].0 } else { 0 }, glasses: r.f() < 0.14, scar: r.f() < 0.15, makeup: f && r.f() < 0.4, ..Default::default() };
        let mut one = |l: List| l[r.below(l.len())].0;
        let (top, bottom, legs, shoes) = (one(TOPS[s]), one(BOTTOMS[s]), if f { one(LEGS) } else { 0 }, one(SHOES[s]));
        l.wear = Wear { slung: 0, cape_cut: 0, scarf_cut: 0, jacket_colour: None, own: 2, jacket: if !matches!(top,8|9|35|36) && r.f() < 0.34 { 1+r.below(3) as u8 } else { 0 }, top, bottom, legs, shoes, show: r.below(if f {4} else {3}) as u8, accent: hex(*r.pick(&CLOTH)), leg: hex(*r.pick(&LEGC[..3])), shoe: hex(*r.pick(&SHOEC[..3])), cape: (r.f() < 0.7).then(|| hex(*r.pick(&CLOTH))), scarf: (r.f() < 0.6).then(|| hex(*r.pick(&CLOTH))), hat: true, tier: 0, chosen: true, hold: 0, bra: l.wear.bra, briefs: l.wear.briefs, lingerie: if f { [r.below(8) as u8, r.below(6) as u8] } else { [0;2] } };
        l.main = hex(*r.pick(&CLOTH));
        l.second = l.wear.cape.unwrap_or(hex(*r.pick(&CLOTH)));
        self.dyed = true;
    }
    /// A row of colours, with a palette for any other. Gives the choice; black out of range means none.
    #[allow(clippy::too_many_arguments)]
    fn colours(&mut self, ui: &mut Ui, key: &'static str, x: f32, y: &mut f32, w: f32, l: &[u32], now: Option<Rgb>, none: bool) -> Option<Option<Rgb>> {
        let mut hit = None;
        let n = l.len() + 1 + none as usize;
        let per = ((w + 7.0) / 43.0) as usize;
        for i in 0..n {
            let r = rect(x + (i % per) as f32 * 43.0, *y + (i / per) as f32 * 43.0, 36.0, 36.0);
            let c = (i as i32 - none as i32).try_into().ok().and_then(|k: usize| l.get(k)).map(|c| hex(*c));
            let last = i == n - 1;
            let on = if last { now.is_some_and(|q| !l.iter().any(|c| hex(*c) == q)) } else { now == c };
            if on {
                ui.frame(r.inset(-5.0), 0.0, 4.0, tint(RED, 1.0));
            }
            ui.fill(r, tint(INK, 1.0));
            let q = r.inset(2.0);
            if last {
                let m = q.mid();
                for (k, a) in [0xe2493c, 0xe8b44c, 0x7fa356, 0x4f86b8, 0x8a62b0].into_iter().enumerate() {
                    let p = |t: f32| { let a = t / 5.0 * TAU; let (s, c) = a.sin_cos(); let d = 16.0 / s.abs().max(c.abs()); [m[0] + s * d, m[1] - c * d] };
                    let k = k as f32;
                    ui.shape(&[m, p(k), p(k + 0.5), p(k + 1.0)], tint(a, 1.0), tint(a, 1.0));
                }
            } else {
                ui.fill(q, c.map_or(tint(PAPER2, 1.0), |c| col(c, 1.0)));
                if c.is_none() {
                    ui.circle(r.x + 18.0, r.y + 18.0, 8.0, 2.0, tint(INK, 1.0));
                    ui.line(&[[r.x + 11.0, r.y + 25.0], [r.x + 25.0, r.y + 11.0]], 2.0, tint(INK, 1.0), false);
                }
            }
            if ui.pressed(r) {
                if last {
                    self.mix = if self.mix.is_some_and(|m| m.0 == key) { None } else { Some((key, to_hsv(now.unwrap_or(hex(0x888888))))) };
                } else {
                    self.mix = None;
                    hit = Some(c);
                }
            }
        }
        *y += n.div_ceil(per) as f32 * 43.0 - 3.0;
        if let Some((_, mut c)) = self.mix.filter(|m| m.0 == key) {
            // light and depth in the square, hue in the strip below
            let r = rect(x, *y + 4.0, w, 92.0);
            let full = from_hsv([c[0], 1.0, 1.0]);
            ui.fill(r.inset(-2.0), tint(INK, 1.0));
            for k in 0..24 {
                let s = |k: f32| k / 24.0;
                let k = k as f32;
                let q = rect(r.x + r.w * s(k), r.y, r.w / 24.0 + 0.5, r.h);
                ui.shaded(q, 0.0, col(Rgb(255, 255, 255).mix(full, s(k + 0.5)), 1.0), [0.0, 0.0, 0.0, 1.0]);
            }
            let m = ui.mouse.pos;
            let mut moved = false;
            if ui.drag(901, r) {
                (c[1], c[2]) = (((m[0] - r.x) / r.w).clamp(0.0, 1.0), 1.0 - ((m[1] - r.y) / r.h).clamp(0.0, 1.0));
                moved = true;
            }
            ui.circle(r.x + c[1] * r.w, r.y + (1.0 - c[2]) * r.h, 6.0, 2.0, tint(if c[2] > 0.5 { INK } else { PAPER }, 1.0));
            let h = rect(x, r.y + r.h + 8.0, w, 16.0);
            ui.fill(h.inset(-2.0), tint(INK, 1.0));
            for k in 0..48 {
                let k = k as f32 / 48.0;
                ui.fill(rect(h.x + h.w * k, h.y, h.w / 48.0 + 0.5, h.h), col(from_hsv([k, 1.0, 1.0]), 1.0));
            }
            if ui.drag(902, h) {
                c[0] = ((m[0] - h.x) / h.w).clamp(0.0, 0.999);
                moved = true;
            }
            ui.frame(rect(h.x + c[0] * h.w - 3.0, h.y - 3.0, 6.0, h.h + 6.0), 0.0, 2.0, tint(INK, 1.0));
            if moved {
                self.mix = Some((key, c));
                hit = Some(Some(from_hsv(c)));
            }
            *y += 134.0;
        }
        hit
    }

    /// Draws the panel. Gives true for a finished hero, false for one who gives up.
    pub fn panel(&mut self, ui: &mut Ui, stage: &mut Stage, input: &Input, shelf: &mut Shelf) -> Option<bool> {
        let r = Self::bounds(ui.w);
        let was_typing = self.typing;
        let mut out = None;
        glass(ui,r);
        let right = r.x+r.w;
        let steps = [(0,"Body"),(1,"Face & hair"),(3,"Class"),(2,"Wardrobe")];
        let step = steps.iter().position(|q|q.0==self.page).unwrap_or(0);
        ui.text(r.x+22.,r.y+36.,HEAD_F,25.,Align::Left,tint(PAPER,1.),"Create your hero");
        ui.text(right-21.,r.y+34.,BOLD,13.,Align::Right,tint(GOLD,1.),&if self.library { format!("{} / {ROOM} PRESETS",shelf.list().len()) } else { format!("STEP {} / 4",step+1) });
        ui.sideways(rect(r.x+22.,r.y+49.,r.w-44.,1.5),tint(GOLD,0.96),tint(GOLD,0.15));
        gem(ui,r.x+22.,r.y+49.,6.,1.);
        let field = rect(r.x + 19.,r.y+62.,r.w-136.,42.);
        if ui.mouse.clicked {
            self.typing = ui.over(field);
        }
        if self.typing {
            input.rub(&mut self.name);
            for c in input.text.chars().filter(|c| !c.is_control()) {
                if self.name.chars().count() < 16 {
                    self.name.push(c);
                }
            }
            if input.hit.contains(&key::ENTER) || input.hit.contains(&key::ESC) {
                self.typing = false;
            }
            self.err.clear();
        }
        ui.fill(field, tint(if self.typing { 0x4f86b8 } else { INK }, 1.0));
        ui.fill(field.inset(2.0), tint(0xfffaf0, 1.0));
        let blink = self.typing && (self.time * 2.0).fract() < 0.5;
        let empty = self.name.is_empty() && !self.typing;
        ui.text(field.x + 14.0, field.y + 28.0, HEAD_F, 19.0, Align::Left, tint(if empty { 0x9a8f86 } else { INK }, 1.0), &if empty { "Name your hero".into() } else { format!("{}{}", self.name, if blink { "|" } else { "" }) });
        let dice = rect(right-61.,r.y+62.,42.,42.);
        ui.plate_frame(dice,0.14,1.4,tint(GOLD,0.68));
        ui.icon(dice.inset(8.0), icons::line("dice"), 2.0, tint(PAPER, 1.0));
        if ui.pressed(dice) {
            self.surprise();
            self.roll=0.;
            self.mix=None;
            self.closet=Default::default();
            self.sections=[0,2];
        }
        let book = rect(right-109.,r.y+62.,42.,42.);
        if self.library { ui.plate(book,0.14,tint(GOLD,0.95)); }
        ui.plate_frame(book,0.14,1.4,tint(GOLD,0.68));
        ui.icon(book.inset(8.0), presets::MARK, 2.0, tint(if self.library {INK}else{PAPER}, 1.0));
        if ui.pressed(book) {
            self.library ^= true;
            self.sure=None;
            self.mix=None;
            self.roll=0.;
            self.high=0.;
        }
        let nav = r.y+113.;
        let pitch = (r.w-16.)/4.;
        for (i,&(page,label)) in steps.iter().enumerate() {
            let q=rect(r.x+8.+i as f32*pitch,nav,pitch,41.);
            let active = self.page == page && !self.library;
            let over = ui.over(q);
            if active || over {
                ui.fill(q,tint(if active {PAPER} else {0x39385a},1.));
                ui.fill(rect(q.x,q.y,q.w,2.5),tint(GOLD,1.));
            }
            ui.text(q.x+pitch*0.5,q.y+26.,HEAD_F,16.,Align::Mid,tint(if active {INK}else{GOLD},1.),label);
            if !active && ui.pressed(q) { self.switch_to(page); }
        }
        let foot = r.y+r.h-68.;
        ui.fill(rect(r.x+8.,nav+41.,r.w-16.,foot-nav-41.),tint(PAPER,1.));
        if ui.over(dice) {
            ui.label(right+14.,dice.y+28.,BOLD,15.,Align::Left,tint(PAPER,1.),"Randomize hero");
        } else if ui.over(book) {
            ui.label(right+14.,dice.y+28.,BOLD,15.,Align::Left,tint(PAPER,1.),"Presets");
        }
        // Keep section navigation accessible while measurements scroll.
        let mut start = nav + 41.;
        if self.library {
            self.keeping(ui,shelf,r.x+21.,&mut start,r.w-48.);
        } else if self.page < 2 {
            let headings: &[(u8,&str)] = match self.page {
                0 if self.look.build.female => &[(0,"People"),(1,"Proportions"),(2,"Bust shape")],
                0 => &[(0,"People"),(1,"Proportions")],
                _ => &[(2,"Face & ears"),(1,"Skin & eyes"),(0,if self.look.build.female {"Hair"} else {"Hair & beard"})],
            };
            start+=10.;
            if let Some(i)=seg(ui,r.x+21.,&mut start,r.w-48.,headings,self.sections[self.page]) {
                self.sections[self.page]=i;
                self.roll=0.;
                self.mix=None;
            }
            start+=6.;
            ui.fill(rect(r.x+18.,start,r.w-36.,1.),tint(INK,0.2));
        }
        if !self.library && self.page == 1 && self.sections[1]==2 {
            if text_button(ui, rect(r.x + 21., start + 5., r.w - 48., 30.), "Randomize face", false, 1.) {
                randomize_face(&mut self.look, &mut self.rng);
            }
            start += 44.;
        }
        if !self.library && self.page==2 { self.rack(ui,r.x+21.,&mut start,r.w-48.); }
        let view = rect(r.x + 8.0, start, r.w - 16.0, foot - start - if self.err.is_empty() { 0.0 } else { 46.0 });
        let most = (self.high - view.h + 20.0).max(0.0);
        if view.has(ui.mouse.pos) && ui.mouse.wheel != 0.0 {
            self.roll -= ui.mouse.wheel * 60.0;
        }
        self.roll = self.roll.clamp(0.0, most);
        ui.clip(view);
        let (x, w) = (r.x + 21.0, r.w - 48.0);
        let y0 = view.y + 10.0 - self.roll;
        let mut y = y0;
        match self.page {
            _ if self.library => self.presets(ui, stage, shelf, view, x, &mut y, w),
            0 => self.people(ui, stage, x, &mut y, w),
            1 => self.face(ui, x, &mut y, w),
            2 => self.clothes(ui, stage, x, &mut y, w),
            _ => self.classes(ui, stage, x, &mut y, w),
        }
        self.high = y - y0 + 10.0;
        ui.unclip();
        if most > 0.0 {
            let k = view.h / (view.h + most);
            let t = rect(r.x + r.w - 13.0, view.y + 4.0, 5.0, view.h - 8.0);
            ui.panel(t, 2.5, tint(INK, 0.15));
            ui.panel(rect(t.x, t.y + t.h * (1.0 - k) * self.roll / most, 5.0, t.h * k), 2.5, tint(INK, 0.55));
            if ui.drag(903, rect(t.x - 5.0, t.y, 15.0, t.h)) {
                self.roll = (((ui.mouse.pos[1] - t.y) / t.h - k * 0.5) / (1.0 - k)).clamp(0.0, 1.0) * most;
            }
        }
        if !self.err.is_empty() {
            let q = rect(r.x + 19.0, foot - 44.0, r.w - 38.0, 36.0);
            ui.fill(q, tint(RED, 1.0));
            ui.text(q.x + 12.0, q.y + 23.0, BOLD, 13.5, Align::Left, tint(PAPER, 1.0), &self.err);
        }
        let action_y = foot+13.;
        if press(ui,rect(r.x+16.,action_y,80.,42.),if step==0 && !self.library {"Cancel"}else{"Back"},false) {
            if self.library {self.switch_to(self.page);} else if step==0 {out=Some(false);} else {self.switch_to(steps[step-1].0);}
        }
        if self.library {
            ui.text(r.x+112.,action_y+26.,BOLD,14.,Align::Left,tint(GOLD,1.),CLASSES[self.cls].name);
        } else if step+1<steps.len() {
            let next=steps[step+1];
            if press(ui,rect(r.x+104.,action_y,r.w-250.,42.),&format!("Next · {}",next.1),false) {
                self.switch_to(next.0);
            }
        } else {
            ui.text(r.x+112.,action_y+26.,BOLD,14.,Align::Left,tint(GOLD,1.),CLASSES[self.cls].name);
        }
        if press(ui, rect(right-138.,action_y,122.,42.), "Begin",true) {
            if self.name.trim().chars().count() < 2 {
                self.err = "Your hero needs a name of at least two letters.".into();
                self.typing = true;
            } else {
                out = Some(true);
            }
        }
        // Preview actions never scroll away with the garment list.
        let centre = (right+ui.w)*0.5;
        let free = ui.w-right-32.;
        let width = (free/4.).clamp(72.,119.);
        for (i,label) in ["Full body","Portrait","Turn","Reset view"].iter().enumerate() {
            let q = rect(centre+(i as f32-2.)*width+3.,819.,width-6.,40.);
            if press(ui,q,label,false) {
                match i {
                    0=>self.zoom=0.,
                    1=>self.zoom=1.,
                    2=>self.yaw+=PI*0.5,
                    _=>{self.yaw=0.; self.pitch=0.; self.pose=0; self.zoom=if self.page==1 {1.}else{0.};}
                }
            }
        }
        // how the figure stands. In a narrow window one button goes through them all
        if Self::poses_fit(ui.w) {
            let x = ui.w - POSE_W - 18.0;
            ui.label(x + POSE_W * 0.5, POSE_TOP - 12.0, HEAD_F, 17.0, Align::Mid, tint(PAPER, 1.0), "Poses");
            for (i, q) in POSES.iter().enumerate() {
                let r = rect(x, POSE_TOP + i as f32 * POSE_STEP, POSE_W, POSE_STEP - 5.0);
                if press(ui, r, q.name, i == self.pose) {
                    self.pose = i;
                }
            }
        } else {
            let r = rect(centre - 95.0, 772.0, 190.0, 38.0);
            if press(ui, r, &format!("Pose · {}", POSES[self.pose].name), false) {
                self.pose = (self.pose + 1) % POSES.len();
            }
        }
        if free>385. {
            ui.label(centre,884.,BOLD,13.,Align::Mid,tint(PAPER,1.),"Drag to turn or tilt   ·   Scroll to zoom");
        }
        if input.hit.contains(&key::ESC) && !was_typing && out.is_none() {
            if self.library { self.switch_to(self.page); } else { out = Some(false); }
        }
        out
    }
    fn of_sex(&mut self, f: bool) {
        let l = &mut self.look;
        l.build.female = f;
        if f { l.extra.beard = 0; } else if self.sections[0]==2 { self.sections[0]=1; }
        if !styles(f).iter().any(|s| s.0 == l.style) {
            l.style = styles(f)[0].0;
        }
        l.build.muscle = if f { 0.2 } else { 0.55 };
        let s = !f as usize;
        for (k, t) in [(&mut l.wear.top, TOPS[s]), (&mut l.wear.bottom, BOTTOMS[s]), (&mut l.wear.shoes, SHOES[s])] {
            if *k != BASE && !t.iter().any(|q| q.0 == *k) {
                *k = t[0].0;
            }
        }
        if !f {
            l.wear.legs = 0;
        }
    }
    fn of_people(&mut self, v: usize) {
        self.people = v;
        let l = &mut self.look;
        // a dwarf without a beard is somebody's choice, and never an oversight
        let (was, is) = (l.build.race == Race::Dwarf, PEOPLES[v].1 == Race::Dwarf);
        if !l.build.female && !was && is && l.extra.beard == 0 {
            l.extra.beard = DWARF_BEARDS[0];
        } else if was && !is && l.extra.beard == DWARF_BEARDS[0] {
            l.extra.beard = 0;
        }
        l.build.race = PEOPLES[v].1;
        if l.build.race == Race::Dwarf && l.wear.own == 0 {
            l.wear.chosen = true;
            l.wear.own = 2;
            l.wear.top = 34;
            l.wear.bottom = 11;
            l.wear.shoes = 1;
            l.wear.legs = 0;
            l.wear.accent = hex(0x9b4829);
        }
        if !skins(v).iter().any(|c| hex(*c) == l.skin) {
            l.skin = hex(skins(v)[match v { 1 => 1, 3|4 => 0, _ => 12 }]);
        }
        l.extra.kin = if v == 2 { 1 } else { 0 };
        l.extra.full = false;
        (l.extra.horns, l.extra.wings, l.extra.mark) = if v == 4 { (1.0, 0.8, hex(EMBER[0])) } else { (0.0, 0.0, hex(0)) };
        if v == 2 && !self.furred {
            self.furred = true;
            l.extra.fur = hex(*self.rng.pick(&FUR));
        }
    }
    fn people(&mut self, ui: &mut Ui, stage: &mut Stage, x: f32, y: &mut f32, w: f32) {
        let f = self.look.build.female;
        if self.sections[0]==0 {
            if let Some(v) = seg(ui, x, y, w, &[(0, "Woman"), (1, "Man")], !f as u8) {
                self.of_sex(v == 0);
            }
            title(ui, x, y, "People");
            let pitch = (w + 8.) / 3.;
            for (i, &(id, race, name, _)) in PEOPLES.iter().enumerate() {
                let card = rect(x + (i%3) as f32 * pitch, *y + (i/3) as f32 * 112., pitch-8., 104.);
                let on = i == self.people;
                let key = format!("origin.{id}.{f}");
                if !ui.has_picture(&key) {
                    let mut sample = Look::default();
                    sample.build.female = f;
                    sample.build.race = race;
                    sample.skin = hex(skins(i)[match i { 1 => 1, 3|4 => 0, _ => 12 }]);
                    sample.hair = hex(HAIR[[1,4,0,2,6,7][i]]);
                    sample.style = styles(f)[0].0;
                    sample.extra.kin = (i==2) as u8;
                    if i==4 { sample.extra.horns=1.; }
                    if i==5 && !f { sample.extra.beard=DWARF_BEARDS[0]; }
                    stage.want(&key,&sample,"",0,Shot2::Bust);
                }
                let over = ui.over(card);
                ui.panel(card,5.,tint(if on {0x302f53} else if over {0xfff4d8} else {PAPER2},1.));
                if ui.has_picture(&key) {
                    ui.picture(rect(card.x+card.w*0.5-37.,card.y+3.,74.,74.),&key,[0.,1.,1.,0.],[1.;4]);
                }
                ui.text(card.x+card.w*0.5,card.y+94.,BOLD,14.,Align::Mid,tint(if on {PAPER}else{INK},1.),name);
                if on { ui.fill(rect(card.x+9.,card.y+101.,card.w-18.,2.),tint(GOLD,1.)); }
                if ui.pressed(card) && !on { self.of_people(i); self.mix=None; }
            }
            *y += 224.;
            note(ui, x, y, w, PEOPLES[self.people].3);
            title(ui, x, y, "Skin tone");
            if let Some(Some(c)) = self.colours(ui, "skin", x, y, w, skins(self.people), Some(self.look.skin), false) {
                self.look.skin = c;
            }
            if self.people == 2 {
                title(ui, x, y, "Kin");
                if let Some(v) = seg(ui, x, y, w, KIN, self.look.extra.kin) {
                    self.look.extra.kin = v;
                }
                title(ui, x, y, "Face");
                if let Some(v) = seg(ui, x, y, w, &[(0, "Mostly human"), (1, "Full beast")], self.look.extra.full as u8) {
                    self.look.extra.full = v == 1;
                }
                title(ui, x, y, "Coat");
                if let Some(v) = seg(ui, x, y, w, &[(0, "Furred"), (1, "Shaved")], self.look.extra.shaved as u8) {
                    self.look.extra.shaved = v == 1;
                }
                title(ui, x, y, "Fur");
                if let Some(Some(c)) = self.colours(ui, "fur", x, y, w, &FUR, Some(self.look.extra.fur), false) {
                    self.look.extra.fur = c;
                }
            }
            if self.people == 4 {
                title(ui, x, y, "Horns");
                let mut v = (self.look.extra.horns - 0.4) / 1.4;
                slide(ui, 910, x, y, w, &mut v);
                self.look.extra.horns = 0.4 + v * 1.4;
                *y += 6.0;
                if let Some(Some(c)) = self.colours(ui, "horn", x, y, w, &HORN, Some(self.look.extra.horn), false) {
                    self.look.extra.horn = c;
                }
                title(ui, x, y, "Wings");
                let on = if self.look.extra.wings == 0.0 { 0 } else if self.look.extra.wings < 1.0 { 1 } else { 2 };
                if let Some(v) = seg(ui, x, y, w, &[(0, "Hidden"), (1, "Small"), (2, "Large")], on) {
                    self.look.extra.wings = [0.0, 0.8, 1.15][v as usize];
                }
                title(ui, x, y, "Ember in the skin");
                if let Some(Some(c)) = self.colours(ui, "mark", x, y, w, &EMBER, Some(self.look.extra.mark), false) {
                    self.look.extra.mark = c;
                }
            }
            return;
        }
        let l = &mut self.look;
        let f = l.build.female;
        let height = format!("Height · {} cm", l.height_cm());
        let b = &mut l.build;
        if self.sections[0]==1 {
            let controls = [
                (920, height.as_str(), &mut l.tall), (921, "Build", &mut b.wide),
                (922, "Muscles", &mut b.muscle), (935, "Ribcage width", &mut b.ribcage),
                (934, "Waist width", &mut b.waist), (924, "Hip width", &mut b.hips),
                (936, "Thigh width", &mut b.thigh_width), (937, "Calf width", &mut b.calf_width),
                (925, "Bottom", &mut b.seat),
                (923, if f { "Bust volume" } else { "Genital size" }, if f { &mut b.bust } else { &mut b.genital_size }),
            ];
            let columns = if w >= 320. { 2 } else { 1 };
            let pitch = (w + 20.) / columns as f32;
            for (i, (id, name, value)) in controls.into_iter().enumerate() {
                let left = x + (i % columns) as f32 * pitch;
                let mut row = *y;
                title(ui, left, &mut row, name);
                slide(ui, id, left, &mut row, pitch - 20., value);
                if (i + 1) % columns == 0 { *y = row; }
            }
            if text_button(ui,rect(x,*y+6.,180.,34.),"Reset proportions",false,1.) {
                let d=Look::default();
                l.tall=d.tall;
                b.wide=d.build.wide; b.muscle=if f {0.2}else{0.55};
                b.ribcage=d.build.ribcage; b.thigh_width=d.build.thigh_width; b.calf_width=d.build.calf_width; b.genital_size=d.build.genital_size;
                b.hips=d.build.hips; b.seat=d.build.seat; b.waist=d.build.waist; b.bust=d.build.bust;
            }
            *y+=46.;
        } else if f {
            title(ui, x, y, "Bust shape");
            note(ui, x, y, w, "Size affects natural drop. Support changes the shape and how much it moves.");
            for (i, (name, value)) in [("Width", &mut b.bust_width), ("Projection", &mut b.projection), ("Spacing", &mut b.spacing), ("Natural drop", &mut b.drape)].into_iter().enumerate() {
                title(ui, x, y, name);
                slide(ui, 926 + i as u64, x, y, w, value);
            }
        }
    }
    fn face(&mut self, ui: &mut Ui, x: f32, y: &mut f32, w: f32) {
        let f = self.look.build.female;
        if self.sections[1]==0 {
            for shared in [false, true] {
                title(ui, x, y, if shared { "Unisex hairstyles" } else if f { "Women's hairstyles" } else { "Men's hairstyles" });
                let choices: Vec<_> = styles(f).iter().enumerate()
                    .filter(|(_, s)| styles(!f).iter().any(|other| other.0 == s.0) == shared)
                    .map(|(i, s)| (i as u8, s.1)).collect();
                let on = styles(f).iter().position(|s| s.0 == self.look.style).unwrap_or(0);
                if let Some(v) = seg(ui, x, y, w, &choices, on as u8) {
                    self.look.style = styles(f)[v as usize].0;
                }
            }
            if hair::has_fringe(self.look.style) {
                title(ui, x, y, "Length of the fringe");
                slide(ui, 930, x, y, w, &mut self.look.fringe);
            }
            // the snout of an animal has whiskers of its own
            if !f && !(self.look.extra.full && self.look.extra.kin > 0) {
                title(ui, x, y, "Beard");
                if let Some(v) = seg(ui, x, y, w, &hair::BEARDS, self.look.extra.beard) {
                    self.look.extra.beard = v;
                }
            }
            title(ui, x, y, if f { "Hair colour" } else { "Colour of hair and beard" });
            if let Some(Some(c)) = self.colours(ui, "hair", x, y, w, &HAIR, Some(self.look.hair), false) {
                self.look.hair = c;
            }
            return;
        }
        if self.sections[1]==1 {
            title(ui, x, y, "Skin");
            if let Some(Some(c)) = self.colours(ui, "skin", x, y, w, skins(self.people), Some(self.look.skin), false) {
                self.look.skin = c;
            }
            title(ui, x, y, "Eyes");
            if let Some(Some(c)) = self.colours(ui, "iris", x, y, w, &EYES, Some(self.look.iris), false) {
                self.look.iris = c;
            }
            title(ui, x, y, "Features");
            let e = &mut self.look.extra;
            let mut at = x;
            for (t, v) in [("Make-up", &mut e.makeup), ("Scar", &mut e.scar), ("Glasses", &mut e.glasses)] {
                let b = ui.width(BOLD, 14.0, t) + 26.0;
                let q = rect(at, *y, b, 36.0);
                ui.fill(q, tint(if *v { INK } else { PAPER2 }, 1.0));
                ui.text(q.x + 13.0, q.y + 23.0, BOLD, 14.0, Align::Left, tint(if *v { PAPER } else { INK }, 1.0), t);
                if ui.pressed(q) {
                    *v = !*v;
                }
                at += b + 5.0;
            }
            *y += 36.0;
            return;
        }
        let l = &mut self.look;
        let b = &mut l.build;
        let half = (w - 14.0) * 0.5;
        let mut n = 0u64;
        for (t, rows) in [
            ("Head", vec![("Head size", &mut b.head), ("Face width", &mut b.width), ("Ear size", &mut b.ears), ("Ear length", &mut b.ear_length)]),
            ("Jaw and chin", vec![("Jaw", &mut b.jaw), ("Cheeks", &mut b.cheeks), ("Chin length", &mut b.chin), ("Pointed chin", &mut b.point)]),
            ("Eyes", vec![("Eye size", &mut l.eyes), ("Distance between eyes", &mut b.gap), ("Eye height", &mut b.eye_y), ("Eye tilt", &mut l.tilt), ("Eyebrows", &mut l.brows)]),
            ("Nose and mouth", vec![("Nose size", &mut b.nose), ("Nose height", &mut b.nose_y), ("Mouth size", &mut l.mouth), ("Mouth height", &mut b.mouth_y), ("Lip colour", &mut l.lips)]),
        ] {
            title(ui, x, y, t);
            let k = rows.len();
            for (i, (t, v)) in rows.into_iter().enumerate() {
                let (cx, cy) = (x + (i % 2) as f32 * (half + 14.0), *y + (i / 2) as f32 * 46.0);
                ui.text(cx, cy + 10.0, BOLD, 13.0, Align::Left, tint(INK, 1.0), t);
                let mut q = cy + 18.0;
                slide(ui, 940 + n, cx, &mut q, half, v);
                n += 1;
            }
            *y += k.div_ceil(2) as f32 * 46.0;
        }
        if text_button(ui, rect(x, *y + 2.0, 120.0, 32.0), "Reset face", false, 1.0) {
            let (l, d) = (&mut self.look, Look::default());
            let b = &mut l.build;
            b.ear_length = d.build.ear_length;
            (b.jaw, b.cheeks, b.nose, b.ears) = (d.build.jaw, d.build.cheeks, d.build.nose, d.build.ears);
            (b.chin, b.point, b.width, b.head) = (d.build.chin, d.build.point, d.build.width, d.build.head);
            (b.gap, b.eye_y, b.mouth_y, b.nose_y) = (d.build.gap, d.build.eye_y, d.build.mouth_y, d.build.nose_y);
            (l.eyes, l.tilt, l.brows, l.mouth, l.lips) = (d.eyes, d.tilt, d.brows, d.mouth, d.lips);
        }
        *y += 40.0;
    }
    fn tailoring(&mut self, ui: &mut Ui, x: f32, y: &mut f32, w: f32) {
        let s = !self.look.build.female as usize;
        title(ui, x, y, if self.look.wear.own == 2 { "How daring" } else { "Style" });
        if let Some(v) = seg(ui, x, y, w, SHOW[s], self.look.wear.show) {
            self.look.wear.show = v;
        }
        if s == 0 {
            title(ui, x, y, "Bust");
            let l: Vec<(u8, &str)> = HELD.iter().enumerate().map(|(i, h)| (i as u8, h.0)).collect();
            if let Some(v) = seg(ui, x, y, w, &l, self.look.wear.hold) {
                self.look.wear.hold = v;
            }
            // what it is just now, also when the clothes decide
            let now = HOLDS.iter().position(|h| *h == self.look.held()).unwrap_or(0);
            note(ui, x, y, w, if now == 0 { "Held where it is." } else { HELD[now].1 });
        }
        title(ui, x, y, "Helmet, for heavy knights");
        if let Some(v) = seg(ui, x, y, w, &[(0, "Show my face"), (1, "Wear helmet")], self.look.extra.helm as u8) {
            self.look.extra.helm = v == 1;
        }
        title(ui, x, y, "Hat, for mages");
        if let Some(v) = seg(ui, x, y, w, &[(1, "Pointy hat"), (0, "No hat")], self.look.wear.hat as u8) {
            self.look.wear.hat = v == 1;
        }
        note(ui, x, y, w, "Armour you buy later changes metal and trim. Your colours stay.");
    }
    fn classes(&mut self, ui: &mut Ui, stage: &mut Stage, x: f32, y: &mut f32, w: f32) {
        *y += 6.0;
        let c = (w - 16.0) / 3.0;
        for (i, k) in CLASSES.iter().enumerate() {
            let r = rect(x + (i % 3) as f32 * (c + 8.0), *y + (i / 3) as f32 * (c + 60.0), c, c + 52.0);
            let on = i == self.cls;
            ui.fill(r, tint(if on { RED } else { PAPER2 }, 1.0));
            let q = r.inset(3.0);
            let over = ui.over(r);
            ui.fill(q, tint(if over { 0xf6e6bd } else { PAPER2 }, 1.0));
            let name = format!("class.{}", k.id);
            stage.want(&name, &fighter::attire(&model_of(k.id), k.id, 0), k.id, 1, Shot2::Class);
            ui.fill(rect(q.x, q.y, q.w, q.w), tint(0x8f9688, 1.0));
            ui.picture(rect(q.x, q.y, q.w, q.w), &name, [0.0, 1.0, 1.0, 0.0], [1.0; 4]);
            ui.text(q.x + q.w * 0.5, q.y + q.w + 19.0, HEAD_F, 14.0, Align::Mid, tint(INK, 1.0), k.name);
            ui.text(q.x + q.w * 0.5, q.y + q.w + 36.0, BODY, 12.5, Align::Mid, tint(FINE, 1.0), k.role);
            if ui.pressed(r) {
                self.cls = i;
                self.armed = false;
                if self.look.wear.own == 0 { self.look.wear.hat = k.id == "mage"; }
                if !self.dyed && self.look.wear.own == 0 {
                    let (coat, cape, scarf) = dyes(k.id);
                    self.look.main = hex(coat);
                    self.look.second = hex(cape.unwrap_or(0x3a3547));
                    (self.look.wear.cape, self.look.wear.scarf) = (cape.map(hex), scarf.map(hex));
                }
            }
        }
        *y += 2.0 * (c + 60.0);
        let k = &CLASSES[self.cls];
        title(ui, x, y, k.tagline);
        *y += ui.paragraph(x, *y + 6.0, w, BODY, 14.0, 1.45, tint(INK, 1.0), k.about) + 8.0;
        match k.id {
            "hunter" => note(ui,x,y,w,"Primary draws the bow. Secondary uses the knife. Start with 50 arrows. Craft arrows in your bag or visit a weaponsmith."),
            "mage" => note(ui,x,y,w,"Start with 120 mana. A fireball costs 12. Pause casting for three seconds to recover or drink a mana potion."),
            _ => note(ui,x,y,w,&format!("Starting attack · {}",k.basic.name)),
        }
        note(ui,x,y,w,"Your class is permanent.");
    }
    /// The finished hero.
    /// Shows why the hero cannot be as they are, by the name.
    pub fn object(&mut self, why: String) {
        self.err = why;
    }
    pub fn done(&self, slot: u32) -> Save {
        let c = &CLASSES[self.cls];
        let mut s = Save::fresh(self.name.trim(), c.id, PEOPLES[self.people].0);
        s.slot = slot;
        s.look = self.look;
        s.look.outfit = uniform(c.id);
        s.look.extra.helm = self.look.extra.helm && c.id == "knight";
        s
    }
}
/// What a dwarf wears on his chin. The first is what he gets unless he says otherwise.
const DWARF_BEARDS: [u8; 6] = [9, 8, 10, 1, 9, 8];
fn styles(female: bool) -> &'static [(hair::Style, &'static str)] {
    if female { hair::WOMEN } else { hair::MEN }
}

#[test]
fn face_roll_keeps_the_rest_of_the_character() {
    let mut r = Rng::new(267);
    let mut l = Look::default();
    l.build.waist = 0.28;
    l.wear.top = 36;
    let old = l;
    let mut range = (1.0_f32, 0.0_f32);
    for _ in 0..64 {
        randomize_face(&mut l, &mut r);
        range.0 = range.0.min(l.build.width);
        range.1 = range.1.max(l.build.width);
        assert_eq!(l.wear, old.wear);
        assert_eq!((l.skin, l.hair, l.style, l.seed), (old.skin, old.hair, old.style, old.seed));
        assert_eq!((l.build.waist, l.build.bust, l.build.ears), (0.28, old.build.bust, old.build.ears));
    }
    assert!(range.1 - range.0 > 0.8);
}
