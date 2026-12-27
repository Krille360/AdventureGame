//! What one sees before the world: Lightholm in the evening rain, the crest, and how far everything has come while one
//! waits for it.
use super::*;
use lobby::{gem, press, BAD, GOLD, INK, LEFT, PAPER, RED};

const GEM: u32 = 0x4fdcf5;
/// Nothing is shown for a shorter time than this. A page that only flashes by looks like a mistake.
pub(super) const LEAST: f32 = 0.7;
const TIPS: [&str; 10] = [
    "Hold Shift to walk fast. Press it twice while you walk forward, and you run.",
    "Jump twice to get over a fence.",
    "Rain soaks you to the skin. An umbrella, a roof or a fire helps.",
    "The map starts out blank and fills in as you explore. The Guild sells road maps.",
    "Boulders need a pickaxe. Pebbles can be picked up by hand.",
    "Townsfolk go inside when it rains, and run for the nearest door when monsters come.",
    "What lies on the table of a market stall is what the stall sells.",
    "Press M for the map, J for the journal and B for what you carry.",
    "Enter opens the chat, and Tab shows who is here.",
    "U changes between looking over the hero's shoulder and through their eyes.",
];
/// Something that takes its time, as it is told to whoever waits.
#[derive(Clone, Default)]
pub(super) struct Wait {
    /// Where one is on the way to, what it is about, and what is being done just now.
    pub to: String,
    pub head: String,
    pub note: String,
    /// The name of the picture of a hero, if it is about one.
    pub face: Option<String>,
    /// How much of it is done, from 0 to 1.
    pub done: f32,
}
/// How the waiting looks: how far the bar has come, since when, and which piece of advice is given.
#[derive(Default)]
pub(super) struct Bar {
    k: f32,
    since: f32,
    seen: u32,
    tip: usize,
}
/// Hands the painting and the crest over to those who draw. The crest is kept with its colours to the left, and to the
/// right how much one sees of each point.
pub(super) fn hang(ui: &mut Ui) {
    if let Some((w, h, px)) = jpeg::read(include_bytes!("../../assets/title.jpg")) {
        ui.set_picture("title", w, h, &px);
    }
    if let Some((w, h, px)) = jpeg::read(include_bytes!("../../assets/logo.jpg")) {
        let (row, half) = (w as usize * 4, w as usize * 2);
        let l: Vec<u8> = px.chunks_exact(row).flat_map(|r| r[..half].chunks_exact(4).zip(r[half..].chunks_exact(4)).flat_map(|(c, a)| [c[0], c[1], c[2], a[0]])).collect();
        ui.set_picture("crest", w / 2, h, &l);
    }
}
pub(super) fn crest(ui: &mut Ui, r: Rect) {
    ui.picture(r, "crest", [0., 0., 1., 1.], [1.; 4]);
}
/// The painting covers everything. A narrow window loses most of the houses to the left, a wide one the sky.
fn painting(ui: &mut Ui) {
    let (w, h) = (ui.w, ui.h);
    let (k, a) = (1672.0f32 / 941.0, w / h);
    let (sw, sh) = if a > k { (1.0, k / a) } else { (a / k, 1.0) };
    let (x, y) = ((1.0 - sw) * 0.25, (1.0 - sh) * 0.7);
    ui.fill(rect(0., 0., w, h), tint(INK, 1.0));
    ui.picture(rect(0., 0., w, h), "title", [x, y, x + sw, y + sh], [1.0; 4]);
}
/// The name of the game, with a line of ink around it.
fn name(ui: &mut Ui, x: f32, y: f32, size: f32, align: Align) {
    for i in 0..12 {
        let (s, c) = (i as f32 / 12. * TAU).sin_cos();
        ui.text(x + c * size * 0.039, y + s * size * 0.039 + 1., HEAD_F, size, align, tint(INK, 1.), "Eldoria");
    }
    ui.text(x, y, HEAD_F, size, align, tint(PAPER, 1.), "Eldoria");
}
/// The crest, and the name beside it.
fn brand(ui: &mut Ui) {
    let x = ui.w * LEFT;
    crest(ui, rect(x - 6., 28., 138., 138.));
    name(ui, x + 146., 118., 88., Align::Left);
    ui.label(x + 150., 152., HEAD_F, 23., Align::Left, tint(GOLD, 1.), "Rank Zero");
}
/// Behind the pages one meets first. The name is left out where a large page would cover half of it.
pub(super) fn front(ui: &mut Ui, named: bool, note: &str) {
    painting(ui);
    let (w, h) = (ui.w, ui.h);
    // the street is dark already, and a little darker still behind what one reads
    ui.sideways(rect(0., 0., w * 0.55, h), tint(0x0d0f24, 0.55), tint(0x0d0f24, 0.));
    if named {
        brand(ui);
    }
    ui.label(w - 22., h - 18., BODY, 13., Align::Right, tint(PAPER, 0.75), note);
}
/// What one wants on the first page.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum First {
    Play,
    Settings,
    Quit,
    LogOut,
}
/// Where the first page and the menu in the game stand: the left edge and the width of what one presses, and how far down
/// it begins.
const WIDE: f32 = 440.;
const DOWN: f32 = 462.;
fn column(ui: &Ui) -> f32 {
    ui.w * LEFT + 10.
}
/// The crest over the name, as large as they get.
fn masthead(ui: &mut Ui, time: f32) {
    let mid = column(ui) + WIDE * 0.5;
    // the light from the gem falls on whatever is behind it
    ui.glow(rect(mid - 60., 90., 120., 120.), 60., 190., tint(GEM, 0.13 + 0.03 * (time * 1.7).sin()));
    crest(ui, rect(mid - 128., 22., 256., 256.));
    name(ui, mid, 372., 122., Align::Mid);
    ui.label(mid, 416., HEAD_F, 26., Align::Mid, tint(GOLD, 1.), "Rank Zero");
    for (a, b) in [(mid - 200., mid - 82.), (mid + 82., mid + 200.)] {
        let (out, near) = (tint(GOLD, 0.), tint(GOLD, 0.85));
        let left = a < mid;
        ui.sideways(rect(a, 406., b - a, 1.5), if left { out } else { near }, if left { near } else { out });
        gem(ui, if left { b } else { a }, 406.7, 6., 1.);
    }
}
/// Things to do, one under the other. The first is what most people want. `pick` is the one that is chosen with the keys,
/// and `y` comes out below the last of them.
fn ladder<T: Copy>(ui: &mut Ui, input: &Input, pick: &mut usize, all: &[(T, &str)], y: &mut f32, gap: f32, time: f32) -> Option<T> {
    let (x, n) = (column(ui), all.len());
    let mut done = None;
    let step = input.hit.contains(&key::DOWN) as usize + input.hit.contains(&key::UP) as usize * (n - 1);
    *pick = (*pick + step) % n;
    for (i, (what, t)) in all.iter().enumerate() {
        let r = rect(x, *y, WIDE, if i == 0 { 78. } else { 58. });
        *y += r.h + gap;
        if ui.over(r) && input.drag != [0.; 2] {
            *pick = i;
        }
        if press(ui, r, t, i == 0) {
            done = Some(*what);
        }
        if *pick == i {
            let sway = (time * 3.).sin() * 2.5;
            gem(ui, r.x - 4. - sway, r.y + r.h * 0.5, 11., 1.);
            gem(ui, r.x + r.w + 4. + sway, r.y + r.h * 0.5, 11., 1.);
        }
    }
    if input.hit.contains(&key::ENTER) {
        done = Some(all[*pick].0);
    }
    done
}
/// Who one is, and something seldom wanted beside it. Gives whether that was pressed.
fn footnote(ui: &mut Ui, y: f32, t: &str, other: &str) -> bool {
    let (a, b) = (ui.width(BODY, 15., t), ui.width(BOLD, 14., other));
    let from = column(ui) + (WIDE - a - b - 18.) * 0.5;
    ui.label(from, y, BODY, 15., Align::Left, tint(PAPER, 0.9), t);
    lobby::link(ui, from + a + 18. + b, y, other, GOLD)
}
/// The first page: the crest, the name, and three things to do. `pick` is the one that is chosen with the keys.
pub(super) fn first_page(ui: &mut Ui, input: &Input, pick: &mut usize, tag: Option<&str>, news: &str, time: f32) -> Option<First> {
    masthead(ui, time);
    let (x, w) = (column(ui), WIDE);
    let mut y = DOWN;
    if !news.is_empty() {
        let l: Vec<String> = ui.wrap(BOLD, 15., w - 40., news).into_iter().take(4).map(String::from).collect();
        let r = rect(x, y - 14., w, l.len() as f32 * 21. + 24.);
        ui.fill(r, tint(0x2a1020, 0.9));
        ui.fill(rect(r.x, r.y, 4., r.h), tint(RED, 1.));
        for (i, l) in l.iter().enumerate() {
            ui.text(r.x + 22., r.y + 27. + i as f32 * 21., BOLD, 15., Align::Left, tint(BAD, 1.), l);
        }
        y += r.h + 8.;
    }
    let done = ladder(ui, input, pick, &[(First::Play, "Play"), (First::Settings, "Settings"), (First::Quit, "Quit")], &mut y, 14., time);
    if tag.is_some_and(|tag| footnote(ui, y + 22., &format!("Logged in as {tag}"), "Log out")) {
        return Some(First::LogOut);
    }
    done
}
/// What one wants when one has stopped in the middle of the game.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Rest {
    Return,
    Settings,
    Heroes,
    Leave,
    Exit,
    Retire,
}
/// Evening falls over the left half of the world, so that one can read what stands there. The rest is seen as it is.
pub(super) fn dusk(ui: &mut Ui) {
    let (w, h) = (ui.w, ui.h);
    ui.fill(rect(0., 0., w, h), tint(0x0d0f24, 0.22));
    ui.sideways(rect(0., 0., w * 0.66, h), tint(0x0d0f24, 0.88), tint(0x0d0f24, 0.));
}
/// The first page once more, with the world behind it instead of the painting. `who` is the hero, and `news` what went
/// wrong, if anything did.
pub(super) fn rest_page(ui: &mut Ui, input: &Input, pick: &mut usize, who: &str, news: &str, time: f32) -> Option<Rest> {
    const ALL: [(Rest, &str); 5] = [(Rest::Return, "Return to game"), (Rest::Settings, "Settings"), (Rest::Heroes, "Change hero"), (Rest::Leave, "Leave server"), (Rest::Exit, "Exit to desktop")];
    dusk(ui);
    masthead(ui, time);
    let mut y = DOWN;
    let done = ladder(ui, input, pick, &ALL, &mut y, 11., time);
    let retire = footnote(ui, y + 20., who, "Retire hero");
    if !news.is_empty() {
        ui.label(column(ui) + WIDE * 0.5, y + 46., BOLD, 15., Align::Mid, tint(BAD, 1.), news);
    }
    let (w, h) = (ui.w, ui.h);
    ui.shaded(rect(0., h - 90., w, 90.), 0., tint(0x0d0f24, 0.), tint(0x0d0f24, 0.6));
    ui.label(w - 22., h - 18., BODY, 14., Align::Right, tint(PAPER, 0.95), "The world goes on while you are here");
    if retire { Some(Rest::Retire) } else { done }
}
/// Asks once more. Gives yes or no when one has answered.
pub(super) fn sure(ui: &mut Ui, input: &Input, title: &str, what: &str, yes: &str, news: &str, time: f32) -> Option<bool> {
    dusk(ui);
    masthead(ui, time);
    let r = lobby::page(ui, rect(column(ui), DOWN, WIDE, 262.), title, "");
    ui.paragraph(r.x, r.y + 4., r.w, BODY, 16., 1.4, tint(PAPER, 0.95), what);
    ui.text(r.x, r.y + 82., BOLD, 14., Align::Left, tint(BAD, 1.), news);
    let foot = r.y + r.h - 50.;
    if press(ui, rect(r.x, foot, 120., 50.), "Cancel", false) || input.hit.contains(&key::ESC) || input.hit.contains(&key::BACKSPACE) {
        return Some(false);
    }
    (press(ui, rect(r.x + 134., foot, r.w - 134., 50.), yes, true) || input.hit.contains(&key::ENTER)).then_some(true)
}
/// The page one waits on. `time` is for what moves.
fn page(ui: &mut Ui, m: &Wait, k: f32, tip: usize, time: f32) {
    painting(ui);
    let (w, h) = (ui.w, ui.h);
    ui.shaded(rect(0., h * 0.46, w, h * 0.54), 0., tint(0x0d0f24, 0.), tint(0x0d0f24, 0.94));
    brand(ui);
    let x = w * LEFT;
    let mut at = x;
    let bar = h - 96.;
    if let Some(face) = &m.face {
        let q = rect(x, bar - 158., 130., 130.);
        ui.fill(q, tint(INK, 1.));
        ui.fill(q.inset(3.), tint(0x6d8fb0, 1.));
        if ui.has_picture(face) {
            ui.picture(q.inset(3.), face, [0., 1., 1., 0.], [1.; 4]);
        } else {
            // until they have been drawn
            ui.picture(q.inset(18.), "crest", [0., 0., 1., 1.], [1., 1., 1., 0.45]);
        }
        at += 154.;
    }
    ui.label(at + 2., bar - 122., BOLD, 15., Align::Left, tint(GOLD, 1.), &m.to);
    ui.label(at, bar - 74., HEAD_F, 46., Align::Left, tint(PAPER, 1.), &m.head);
    let dots = ["", ".", "..", "..."][(time * 2.5) as usize % 4];
    ui.label(at + 2., bar - 36., BODY, 18., Align::Left, tint(PAPER, 0.95), &format!("{}{dots}", m.note));
    // a bar of gold with the gem of the crest at its end
    let long = w - 2. * x;
    ui.label(x + long, bar - 20., BOLD, 15., Align::Right, tint(PAPER, 0.95), &format!("{:.0} %", k * 100.));
    ui.fill(rect(x - 2., bar - 2., long + 4., 12.), tint(INK, 0.9));
    ui.fill(rect(x, bar, long, 8.), tint(0x4a4560, 0.9));
    ui.sideways(rect(x, bar, (long * k).max(1.), 8.), tint(0xc98f35, 1.), tint(0xffe08a, 1.));
    let (gx, gy) = (x + long * k, bar + 4.);
    ui.glow(rect(gx - 5., gy - 5., 10., 10.), 5., 20., tint(GEM, 0.35 + 0.15 * (time * 4.).sin()));
    gem(ui, gx, gy, 17., 1.);
    ui.label(x + 2., h - 40., BODY, 16., Align::Left, tint(PAPER, 0.85), TIPS[tip % TIPS.len()]);
}
/// The very first picture, before there is anything else.
pub(super) fn first(ui: &mut Ui, win: &mut Window) {
    let (w, h) = win.size();
    gl::screen(w, h);
    ui.begin(w, h, Mouse::default());
    page(ui, &Wait { to: "Loading".into(), head: "Lightholm".into(), note: "Lighting the lamps".into(), ..Default::default() }, 0., 0, 0.);
    ui.end();
    win.swap();
}
/// What is done at each part of the way when the world is made. See `World::new`.
fn doing(k: f32) -> &'static str {
    match k {
        k if k < 0.05 => "Unrolling the map",
        k if k < 0.35 => "Raising houses and towers",
        _ => "Painting the shop signs",
    }
}
impl App {
    /// Draws the page one waits on. The bar never goes back while it is about the same thing.
    pub(super) fn wait(&mut self, m: &Wait, dt: f32) {
        // it has not been shown for a while: this is something new
        if self.bar.seen + 1 < self.frames {
            self.bar = Bar { since: self.time, tip: self.bar.tip + 1, ..Default::default() };
        }
        self.bar.seen = self.frames;
        self.bar.k = self.bar.k.max(lerp(self.bar.k, m.done.clamp(0., 1.), 1. - (-dt * 9.).exp()));
        page(&mut self.ui, m, self.bar.k, self.bar.tip, self.time);
    }
    /// Whether one has seen the page long enough to have seen it at all.
    pub(super) fn waited(&self) -> bool {
        self.seen_for(LEAST)
    }
    pub(super) fn seen_for(&self, t: f32) -> bool {
        self.bar.seen + 1 >= self.frames && self.time - self.bar.since > t
    }
    /// The picture of a hero: the one in the list, if they came from there, or else one that is drawn now.
    pub(super) fn portrait(&mut self, slot: u32, look: &crate::actors::person::Look) -> String {
        let card = format!("card.{slot}");
        if self.ui.has_picture(&card) {
            return card;
        }
        self.stage.want("card.now", look, "", 0, Shot2::Bust);
        "card.now".into()
    }
    /// What there is to say while the world is made: `k` is how much of that is done.
    pub(super) fn making(&self, k: f32) -> Wait {
        let to = self.host.as_ref().map_or("Eldoria".into(), |h| h.name().to_string());
        match &self.entering {
            Some((s, _)) => Wait { to, head: s.name.clone(), note: doing(k).into(), face: Some(format!("card.{}", s.slot)), done: 0.15 + 0.6 * k },
            None => Wait { to: "Loading".into(), head: "Lightholm".into(), note: doing(k).into(), face: None, done: k },
        }
    }
    /// Shows how far it has come in the middle of something that keeps everything else waiting.
    pub(super) fn meanwhile(&mut self, m: &Wait, dt: f32) {
        self.time += dt;
        self.size = self.win.size();
        let (w, h) = self.size;
        self.r.canvas(w, h);
        self.ui.begin(w, h, Mouse::default());
        self.wait(m, dt);
        self.ui.end();
        self.win.swap();
        // the system would think that nobody is at home. What was pressed is dealt with afterwards
        self.win.poll(&mut self.late);
    }
}
