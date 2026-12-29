//! What the game draws with: models, figures that are sculpted when someone is about to be seen, and small things.

use super::fx::*;
use crate::actors::{models::*, person::*};
use ink::mesh::*;
use ink::platform::{aside, hands};
use ink::render::*;
use ink::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::mpsc::{sync_channel, Receiver};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};

/// Somebody who is to be made: how much care it takes, how far off they are, and when they were last asked for.
#[derive(Clone, Copy)]
struct Order {
    care: u8,
    look: Look,
    far: f32,
    last: f32,
}
impl Order {
    /// The hero comes first, and then whoever is nearest. Those with a name or a counter of their own count as a little nearer
    /// than they are, and those nobody has asked for lately, because everybody has left, wait for all the others.
    fn haste(&self, now: f32) -> (bool, bool, f32) {
        (self.care >= 2, now - self.last < 1.5, self.care as f32 * 8.0 - self.far)
    }
}
type Queue = Arc<(Mutex<(Vec<Order>, f32)>, Condvar)>;
/// Makes figures in the background, those that matter most first, and keeps them as long as they are used.
pub struct Studio {
    hero: Cell<u8>,
    queue: Queue,
    made: Receiver<(u8, Draft, Vec<u8>)>,
    done: RefCell<Vec<(Rc<Cast>, f32, u8)>>,
    asked: RefCell<Vec<(u8, Look)>>,
    time: Cell<f32>,
    mirror: std::cell::OnceCell<Mirror>,
}
/// Whoever stands before the mirror and changes their mind all the time. Somebody of their own works for them alone, on
/// nothing but the last thing they wished for: first quickly, so that there is something to see at once, and then properly.
struct Mirror {
    wish: Arc<Wish>,
    seen: Receiver<Glimpse>,
    /// What has been asked for and has not come yet.
    awaited: Cell<Option<(u8, Look)>>,
    /// What came last, which the next one may have the face or all but the face in common with.
    last: RefCell<Option<Rc<Cast>>>,
    came: Cell<f32>,
    /// Whether that was made for any of the wishes there have been since everything had come.
    recent: Cell<bool>,
}
#[derive(Default)]
struct Wish {
    /// Goes up with each wish, so that whoever works can see that theirs has grown old.
    count: AtomicU64,
    what: Mutex<Option<(u8, Look)>>,
    bell: Condvar,
}
struct Glimpse {
    asked: Look,
    care: u8,
    /// None when only the face is another than the last time, and then nothing else.
    draft: Option<Box<Draft>>,
    pixels: Option<Vec<u8>>,
}
/// How long the mirror remembers what stood before it when nobody wishes for anything, in seconds. It is a lot to remember.
const REMEMBER: u64 = 20;
impl Mirror {
    fn new() -> Mirror {
        let wish: Arc<Wish> = Default::default();
        let (show, seen) = sync_channel(1);
        let w = wish.clone();
        aside(move || Mirror::work(&w, |g| show.send(g).is_ok()));
        Mirror { wish, seen, awaited: Cell::new(None), last: Default::default(), came: Cell::new(0.0), recent: Cell::new(false) }
    }
    fn ask(&self, care: u8, l: &Look) {
        if self.awaited.get() == Some((care, *l)) {
            return;
        }
        if self.awaited.replace(Some((care, *l))).is_none() {
            self.recent.set(false);
        }
        {
            // both at once: whoever takes a wish has to know which one it was
            let mut what = self.wish.what.lock().unwrap();
            *what = Some((care, *l));
            self.wish.count.fetch_add(1, Ordering::SeqCst);
        }
        self.wish.bell.notify_one();
    }
    fn work(wish: &Arc<Wish>, show: impl Fn(Glimpse) -> bool) {
        let hands = hands();
        let mut kept: Option<Kept> = None;
        // what was shown last: how finely, whether in a hurry, the figure and the face
        let mut last: Option<(u8, bool, Look, crate::actors::face::Paint)> = None;
        loop {
            let mut what = wish.what.lock().unwrap();
            let (care, asked) = loop {
                if let Some(w) = what.take() {
                    break w;
                }
                let (q, late) = wish.bell.wait_timeout(what, std::time::Duration::from_secs(REMEMBER)).unwrap();
                what = q;
                if late.timed_out() && what.is_none() {
                    (kept, last) = (None, None);
                    if Arc::strong_count(wish) == 1 {
                        return;
                    }
                }
            };
            let mine = wish.count.load(Ordering::SeqCst);
            drop(what);
            let old = || wish.count.load(Ordering::SeqCst) != mine;
            let (fine, px) = PORTRAITS[care as usize];
            let (whole, paint) = (asked.whole(), asked.whole().paint());
            let face = |last: &Option<(u8, bool, Look, crate::actors::face::Paint)>| (!last.as_ref().is_some_and(|l| l.0 == care && l.3 == paint)).then(|| crate::actors::face::pixels(&paint, px, hands));
            if last.as_ref().is_some_and(|l| (l.0, l.1) == (care, false) && l.2 == whole.flesh()) {
                if !show(Glimpse { asked, care, draft: None, pixels: face(&last) }) {
                    return;
                }
                last = Some((care, false, whole.flesh(), paint));
                continue;
            }
            // whatever has only got another colour or other hair is made properly at once
            for hurry in if kept.as_ref().is_some_and(|k| k.is_enough_for(&whole, fine)) { &[false][..] } else { &[true, false] } {
                let never = || false;
                let how = Making { hands, hurry: *hurry, kept: kept.as_ref(), stop: if *hurry { &never } else { &old } };
                let Some((draft, pieces)) = Draft::make(asked, fine, &how) else { break };
                let pixels = face(&last);
                if !show(Glimpse { asked, care, draft: Some(Box::new(draft)), pixels }) {
                    return;
                }
                last = Some((care, *hurry, whole.flesh(), paint));
                if !hurry {
                    kept = Some(pieces);
                } else if old() {
                    break;
                }
            }
        }
    }
    /// Takes in what has come. Gives it when it is worth keeping.
    fn look(&self, time: f32) -> Option<(Rc<Cast>, u8)> {
        let Ok(g) = self.seen.try_recv() else {
            // by now it has forgotten too
            if self.awaited.get().is_none() && time - self.came.get() > REMEMBER as f32 * 1.5 {
                self.last.take();
            }
            return None;
        };
        self.came.set(time);
        self.recent.set(true);
        let last = self.last.take();
        let face = match (&g.pixels, &last) {
            (Some(px), _) => Rc::new(crate::actors::face::upload(px, PORTRAITS[g.care as usize].1)),
            (None, Some(l)) => l.face.clone(),
            (None, None) => return None,
        };
        let c = Rc::new(match (g.draft, last) {
            (Some(d), _) => d.upload_with(face),
            (None, Some(l)) => l.repainted(g.asked, face),
            (None, None) => return None,
        });
        *self.last.borrow_mut() = Some(c.clone());
        if c.hurried {
            return None;
        }
        if self.awaited.get() == Some((g.care, g.asked)) {
            self.awaited.set(None);
        }
        Some((c, g.care))
    }
}
// Mesh step and width of each expression in the atlas. Keep the two
// crowd budgets independent of the hero to bound residency in a city.
const PORTRAITS: [(f32, usize); 6] = [
    (2.13, 320), (1.42, 640), (1.05, 896), (0.94, 1152), (0.85, 1344), (0.79, 1536),
];
impl Studio {
    pub fn quality(&self, surfaces: u8) {
        self.hero.set(match surfaces { 0..=2 => 2, 3..=4 => 3, 5 => 4, _ => 5 });
    }

    pub fn current(&self, cast: &Cast) -> bool {
        gl::is_blind() || !cast.hurried && cast.face.w == 3 * PORTRAITS[self.hero.get() as usize].1 as u32
    }

    fn new() -> Studio {
        let queue: Queue = Default::default();
        let (give, made) = sync_channel(2);
        let hands = if gl::is_blind() { 0 } else { hands() };
        for _ in 0..hands {
            let (queue, give) = (queue.clone(), give.clone());
            aside(move || loop {
                let mut q = queue.0.lock().unwrap();
                while q.0.is_empty() {
                    q = queue.1.wait(q).unwrap();
                }
                let now = q.1;
                let i = (0..q.0.len()).max_by(|a, b| q.0[*a].haste(now).partial_cmp(&q.0[*b].haste(now)).unwrap_or(std::cmp::Ordering::Equal).then(a.cmp(b))).unwrap();
                let Order { care: k, look: l, .. } = q.0.remove(i);
                drop(q);
                let d = Draft::new(l, PORTRAITS[k as usize].0);
                let pixels = crate::actors::face::pixels(&d.look.paint(), PORTRAITS[k as usize].1, 1);
                if give.send((k, d, pixels)).is_err() {
                    return;
                }
            });
        }
        Studio { hero: Cell::new(2), queue, made, done: Default::default(), asked: Default::default(), time: Cell::new(0.0), mirror: Default::default() }
    }
    /// `care`: 0 for the crowd, 1 for those one speaks with, 2 for the hero.
    pub fn cast(&self, l: &Look, care: u8) -> Option<Rc<Cast>> {
        self.cast_at(l, care, 30.0)
    }
    /// The same for somebody who stands so far away: whoever is nearest is made first.
    pub fn cast_at(&self, l: &Look, care: u8, far: f32) -> Option<Rc<Cast>> {
        let care = if care == 2 { self.hero.get() } else { care };
        // A portrait may finish before the hero enters the game. Never use a
        // thumbnail sculpt for the full-size figure just because its look matches.
        if let Some(c) = self.done.borrow_mut().iter_mut().find(|c| c.0.asked == *l && (c.2 == care || care < 2 && c.2 > care)) {
            c.1 = self.time.get();
            return Some(c.0.clone());
        }
        if gl::is_blind() {
            let c = Rc::new(Draft::bare(*l));
            self.done.borrow_mut().push((c.clone(), self.time.get(), 5));
            return Some(c);
        }
        let mut a = self.asked.borrow_mut();
        let mut q = self.queue.0.lock().unwrap();
        if !a.iter().any(|q| q.1 == *l) {
            a.push((care, *l));
            q.0.push(Order { care, look: *l, far, last: self.time.get() });
            self.queue.1.notify_one();
        } else if let Some(w) = q.0.iter_mut().find(|q| q.look == *l) {
            (w.far, w.last) = (far, self.time.get());
        }
        None
    }
    /// The figure somebody is trying things on with, or the best there is of it so far. Only the last wish counts, so that
    /// a pulled slider does not leave a hundred of them behind. While it is pulled one sees the last it got to on the way.
    pub fn latest(&self, l: &Look) -> Option<Rc<Cast>> {
        let care = self.hero.get();
        if gl::is_blind() || self.done.borrow().iter().any(|c| c.0.asked == *l && c.2 == care) {
            return self.cast(l, 2);
        }
        let m = self.mirror.get_or_init(Mirror::new);
        m.ask(care, l);
        m.last.borrow().as_ref().filter(|_| m.recent.get()).cloned()
    }
    pub fn waiting(&self) -> usize {
        self.asked.borrow().len() + self.mirror.get().is_some_and(|m| m.awaited.get().is_some()) as usize
    }
    /// Takes in one finished figure and forgets those nobody has looked at for long.
    pub fn update(&self, dt: f32) {
        self.time.set(self.time.get() + dt);
        self.queue.0.lock().unwrap().1 = self.time.get();
        if let Ok((k, d, pixels)) = self.made.try_recv() {
            self.asked.borrow_mut().retain(|l| l.1 != d.asked);
            let c = Rc::new(d.upload(&pixels, PORTRAITS[k as usize].1));
            let mut cache = self.done.borrow_mut();
            cache.retain(|prev| prev.0.asked != c.asked || k < 2 && prev.2 > k);
            cache.push((c, self.time.get(), k));
        }
        let mut d = self.done.borrow_mut();
        if let Some((c, k)) = self.mirror.get().and_then(|m| m.look(self.time.get())) {
            d.retain(|prev| prev.0.asked != c.asked);
            d.push((c, self.time.get(), k));
            // a hero is large. Of those that were only tried on the last few are kept, in case somebody changes their mind
            let mut few = 4;
            let keep: Vec<bool> = d.iter().rev().map(|c| c.2 < 2 || Rc::strong_count(&c.0) > 1 || { few -= 1; few >= 0 }).collect();
            let mut keep = keep.into_iter().rev();
            d.retain(|_| keep.next().unwrap());
        }
        if d.len() > 36 {
            let t = self.time.get();
            if let Some(i) = (0..d.len()).filter(|i| Rc::strong_count(&d[*i].0) == 1 && (d[*i].2 >= 2 || t - d[*i].1 > 12.0)).min_by(|a, b| d[*a].1.total_cmp(&d[*b].1)) {
                d.remove(i);
            }
        }
    }
}
/// Something in a hand on its way to a mouth.
pub struct Meal {
    pub mesh: gl::Mesh,
    pub handle: f32,
    pub top: f32,
    pub rim: f32,
}
pub struct Assets {
    pub wagon: super::haul::Wagon,
    pub yard: super::masons::Yard,
    #[allow(clippy::type_complexity)]
    meals: RefCell<HashMap<(String, bool), Option<&'static Meal>>>,
    wares: [gl::Mesh; 3],
    #[allow(clippy::type_complexity)]
    kept: RefCell<HashMap<String, Vec<(usize, &'static gl::Mesh)>>>,
    skins: std::cell::OnceCell<gl::Texture>,
    pub models: Models,
    pub studio: Studio,
    props: HashMap<Prop, gl::Mesh>,
    pub scabbard: gl::Mesh,
    pub suspension: gl::Mesh,
    pub hanger: gl::Mesh,
    pub knife_belt: gl::Mesh,
    pub knife_sheath: gl::Mesh,
    pub hammer_loops: gl::Mesh,
    pub shield: gl::Mesh,
    pub quiver: gl::Mesh,
    pub empty_quiver: gl::Mesh,
    pub bows: [gl::Mesh; 14],
    sword_lengths: [std::cell::OnceCell<f32>; 14],
    sword_widths: [std::cell::OnceCell<f32>; 14],
    pub knife: gl::Mesh,
    /// Each umbrella: shaft and canopy.
    pub parasols: HashMap<&'static str, (gl::Mesh, gl::Mesh)>,
    pub chest: [gl::Mesh; 2],
    pub stone: [gl::Mesh; 2],
    pub hearth: gl::Mesh,
    pub guest_room: gl::Mesh,
    pub guest_door: gl::Mesh,
    pub tent: gl::Mesh,
    pub log: gl::Mesh,
    pub bob: gl::Mesh,
    pub thread: gl::Mesh,
}
const WHITE: Rgb = Rgb(255, 255, 255);
fn prop(p: Prop) -> Builder {
    let mut b = Builder::new();
    let wood = hex(0x6d4634);
    let z = |t: f32| v3(0., 0., t);
    match p {
        Prop::Arrow => {
            b.bar(z(-0.45), z(0.45), 0.022, 0.022, 5, wood, mat::WOOD).next().bar(z(0.42), z(0.62), 0.055, 0.002, 5, hex(0xd9dde0), mat::METAL);
            b.next().cube(z(-0.38), v3(0.13, 0.012, 0.18), hex(0xc0453f), mat::CLOTH).cube(z(-0.38), v3(0.012, 0.13, 0.18), hex(0xc0453f), mat::CLOTH);
        }
        Prop::Spear => {
            b.bar(z(-0.95), z(0.95), 0.03, 0.03, 6, wood, mat::WOOD).next().bar(z(0.85), z(1.10), 0.02, 0.075, 6, hex(0x8e939c), mat::METAL).bar(z(1.10), z(1.42), 0.075, 0.002, 6, hex(0x8e939c), mat::METAL);
        }
        Prop::Glow | Prop::Orb => {
            b.ball(Vec3::ZERO, Vec3::ONE * if p == Prop::Glow { 0.16 } else { 1.0 }, WHITE, mat::GLOW, 8);
        }
        Prop::Flask => {
            b.ball(Vec3::ZERO, Vec3::ONE * 0.15, WHITE, mat::GLOW, 8).next().bar(v3(0., 0.12, 0.), v3(0., 0.26, 0.), 0.045, 0.05, 8, hex(0xdfeef0), mat::METAL).next().ball(v3(0., 0.27, 0.), Vec3::ONE * 0.05, hex(0x9a6a44), mat::WOOD, 6);
        }
        Prop::Rock => {
            b.block(Vec3::ZERO, v3(0.8, 0.9, 0.8), v3(0.4, 0.3, 0.5), WHITE, mat::STONE).next().block(Vec3::ZERO, v3(0.85, 0.75, 0.9), v3(1.1, 0.8, 0.2), WHITE, mat::STONE);
        }
        Prop::Spike => {
            b.bar(z(-0.7), z(0.1), 0.02, 0.14, 6, WHITE, mat::GLOW).bar(z(0.1), z(0.85), 0.14, 0.002, 6, WHITE, mat::GLOW);
        }
        Prop::Icicle => {
            b.bar(Vec3::ZERO, v3(0., 1.0, 0.), 0.22, 0.01, 6, WHITE, mat::METAL);
        }
        Prop::Wave => {
            for i in 0..12 {
                let q = |i: usize| {
                    let a = (i as f32 / 12.0 - 0.5) * 2.4;
                    v3(a.sin() * 1.25, 0., a.cos() * 1.25 - 0.9)
                };
                let r = |i: usize| 0.012 + 0.09 * (i as f32 / 12.0 * PI).sin();
                b.bar(q(i), q(i + 1), r(i), r(i + 1), 6, WHITE, mat::GLOW);
            }
        }
        Prop::Star => {
            for (d, l) in [(v3(0., 1., 0.), 1.0), (v3(1., 0., 0.), 0.6), (z(1.0), 0.6)] {
                b.next().bar(d * -l, Vec3::ZERO, 0.002, 0.24, 6, WHITE, mat::GLOW).bar(Vec3::ZERO, d * l, 0.24, 0.002, 6, WHITE, mat::GLOW);
            }
        }
        Prop::Anvil => {
            b.cube(v3(0., 0.12, 0.), v3(0.55, 0.24, 0.42), WHITE, mat::METAL).next().cube(v3(0., 0.34, 0.), v3(0.30, 0.24, 0.24), WHITE, mat::METAL).next().cube(v3(0., 0.56, 0.), v3(0.70, 0.22, 0.34), WHITE, mat::METAL).next().bar(v3(0.34, 0.58, 0.), v3(0.72, 0.62, 0.), 0.13, 0.01, 8, WHITE, mat::METAL);
        }
        Prop::Judge => {
            // a great sword that comes point first
            b.bar(v3(0., -2.2, 0.), v3(0., -1.5, 0.), 0.01, 0.34, 4, WHITE, mat::GLOW).bar(v3(0., -1.5, 0.), v3(0., 2.4, 0.), 0.34, 0.30, 4, WHITE, mat::GLOW);
            b.next().cube(v3(0., 2.5, 0.), v3(1.9, 0.26, 0.36), hex(0xe0a840), mat::METAL).next().bar(v3(0., 2.6, 0.), v3(0., 3.5, 0.), 0.11, 0.11, 8, hex(0x5a3a30), mat::WOOD).next().ball(v3(0., 3.6, 0.), Vec3::ONE * 0.2, hex(0xe0a840), mat::METAL, 8);
        }
        Prop::Barrel => {
            b.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.34, 0.0), (0.44, 0.25), (0.46, 0.5), (0.44, 0.75), (0.34, 1.0), (0.0, 1.0)], 14, WHITE, mat::WOOD);
            for y in [0.14, 0.82] {
                b.next().lathe(v3(0., y, 0.), &[(0.40, 0.0), (0.455, 0.02), (0.455, 0.07), (0.40, 0.09)], 14, hex(0x6a6470), mat::METAL);
            }
        }
        Prop::Trap | Prop::TrapShut => {
            let shut = p == Prop::TrapShut;
            b.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.42, 0.0), (0.42, 0.05), (0.0, 0.06)], 14, hex(0x5b5d68), mat::METAL);
            for i in 0..12 {
                let a = i as f32 / 12.0 * TAU;
                let d = v3(a.sin(), 0., a.cos());
                let e = if shut { d * 0.10 + v3(0., 0.42, 0.) } else { d * 0.62 + v3(0., 0.16, 0.) };
                b.next().bar(d * 0.42 + v3(0., 0.03, 0.), e, 0.03, 0.002, 5, hex(0xb8bcc8), mat::METAL);
            }
        }
        Prop::Falcon => {
            let c = hex(0x8a5a3a);
            b.ball(Vec3::ZERO, v3(0.10, 0.09, 0.24), c, mat::CLOTH, 8).next().ball(v3(0., 0.05, 0.24), Vec3::ONE * 0.085, hex(0xefe4d0), mat::CLOTH, 8).next().bar(v3(0., 0.04, 0.30), v3(0., 0.0, 0.40), 0.03, 0.002, 5, hex(0xe0a030), mat::PLAIN);
            for s in [-1.0f32, 1.0] {
                b.next().quad([v3(s * 0.06, 0.03, 0.14), v3(s * 0.75, 0.16, 0.02), v3(s * 0.70, 0.16, -0.16), v3(s * 0.06, 0.02, -0.12)], c.lit(1.2), mat::CLOTH);
                b.quad([v3(s * 0.06, 0.02, -0.12), v3(s * 0.70, 0.15, -0.16), v3(s * 0.75, 0.15, 0.02), v3(s * 0.06, 0.02, 0.14)], c.lit(0.9), mat::CLOTH);
            }
            b.next().quad([v3(-0.05, 0., -0.2), v3(0.05, 0., -0.2), v3(0.13, 0.01, -0.5), v3(-0.13, 0.01, -0.5)], c, mat::CLOTH);
        }
        Prop::Phoenix => {
            let (a, c) = (hex(0xffd070), hex(0xf2803d));
            b.ball(Vec3::ZERO, v3(0.34, 0.30, 0.80), a, mat::GLOW, 8).next().ball(v3(0., 0.2, 0.85), Vec3::ONE * 0.26, hex(0xfff0b0), mat::GLOW, 8);
            for s in [-1.0f32, 1.0] {
                for i in 0..5 {
                    let t = i as f32 / 5.0;
                    b.next().bar(v3(s * 0.25, 0.1, 0.4 - t * 0.5), v3(s * (2.4 - t * 0.9), 0.7 - t * 0.3, 0.1 - t * 1.6), 0.20, 0.01, 5, a.mix(c, t), mat::GLOW);
                }
            }
            for i in -2..=2 {
                b.next().bar(v3(0., 0., -0.6), v3(i as f32 * 0.4, 0.1, -2.6), 0.16, 0.01, 5, c, mat::GLOW);
            }
        }
        Prop::Bloom => {
            b.bar(Vec3::ZERO, v3(0., 0.9, 0.), 0.10, 0.07, 8, hex(0x5a9a6a), mat::CLOTH);
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU;
                let d = v3(a.sin(), 0., a.cos());
                b.next().bar(v3(0., 0.9, 0.), d * 0.55 + v3(0., 1.35, 0.), 0.05, 0.16, 6, hex(0x8fe0d2), mat::GLOW).bar(d * 0.55 + v3(0., 1.35, 0.), d * 1.0 + v3(0., 1.20, 0.), 0.16, 0.01, 6, hex(0xb9a6ff), mat::GLOW);
            }
            b.next().ball(v3(0., 1.1, 0.), Vec3::ONE * 0.20, hex(0xfff2b8), mat::GLOW, 8);
        }
        Prop::Banner => {
            b.bar(Vec3::ZERO, v3(0., 3.4, 0.), 0.05, 0.05, 8, wood, mat::WOOD).next().bar(v3(-0.75, 3.2, 0.), v3(0.75, 3.2, 0.), 0.035, 0.035, 7, hex(0xdba544), mat::METAL).next().ball(v3(0., 3.45, 0.), Vec3::ONE * 0.10, hex(0xdba544), mat::METAL, 8);
            for (z, f) in [(0.06, 1.0f32), (0.05, -1.0)] {
                let mut q = [v3(-0.68, 3.2, z), v3(-0.68, 1.5, z), v3(0.68, 1.5, z), v3(0.68, 3.2, z)];
                if f < 0.0 {
                    q.reverse();
                }
                b.next().quad(q, WHITE, mat::CLOTH);
            }
            b.next().ball(v3(0., 2.45, 0.07), v3(0.34, 0.34, 0.02), hex(0xf0c052), mat::METAL, 10);
        }
        Prop::Dome => {
            b.ball(Vec3::ZERO, Vec3::ONE, WHITE, mat::GLOW, 14);
        }
        Prop::Shield => shield(&mut b),
        Prop::Web => {
            b.ball(Vec3::ZERO, Vec3::ONE * 0.26, WHITE, mat::GLOW, 5);
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU;
                b.next().bar(Vec3::ZERO, v3(a.sin(), a.cos(), 0.) * 0.5, 0.03, 0.005, 4, WHITE, mat::GLOW);
            }
        }
        Prop::Meat => {
            b.ball(Vec3::ZERO, v3(0.16, 0.12, 0.12), hex(0xa8503c), mat::CLOTH, 8).next().bar(v3(0.12, 0., 0.), v3(0.32, 0., 0.), 0.03, 0.03, 6, hex(0xf0e6d4), mat::PLAIN);
        }
    }
    b
}
/// A round shield, seen from the front along z.
/// A shield with what the hand holds it by: that lies at zero, and the face looks along z.
pub fn held_shield() -> Builder {
    let mut s = Builder::new();
    shield(&mut s);
    s.next().bar(v3(0.,-0.085,0.), v3(0.,0.085,0.), 0.016,0.016,12,hex(0x643a25),mat::WOOD);
    for y in [-0.085,0.085] {
        s.next().bar(v3(0.,y,0.), v3(0.,y,0.09), 0.013,0.017,8,hex(0xc59751),mat::METAL);
    }
    s
}
fn shield(b: &mut Builder) {
    let n = 72;
    b.push(Mat4::trs(Vec3::ZERO, Quat::axis(v3(1., 0., 0.), PI * 0.5), Vec3::ONE));
    // a shallow dome, painted in front and bare wood behind
    b.next().lathe(Vec3::ZERO, &[(0.40, 0.028), (0.36, 0.044), (0.30, 0.062), (0.225, 0.079)], n, hex(0x1b3667), mat::METAL);
    b.next().lathe(Vec3::ZERO, &[(0.225, 0.079), (0.219, 0.087), (0.212, 0.087), (0.206, 0.083)], n, hex(0xdba544), mat::METAL);
    b.next().lathe(Vec3::ZERO, &[(0.206, 0.083), (0.15, 0.092), (0.09, 0.098), (0.0, 0.102)], n, hex(0x305b83), mat::METAL);
    b.next().lathe(Vec3::ZERO, &[(0.0, 0.080), (0.10, 0.078), (0.22, 0.060), (0.34, 0.030), (0.40, 0.008)], n, hex(0x6d4634), mat::WOOD);
    // the rim is one ring, held by rivets
    b.next().lathe(Vec3::ZERO, &[(0.385, 0.002), (0.402, -0.006), (0.420, 0.002), (0.427, 0.020), (0.420, 0.037), (0.402, 0.045), (0.385, 0.038)], n, hex(0xdba544), mat::METAL);
    for i in 0..18 {
        let (s, c) = (i as f32 / 18.0 * TAU).sin_cos();
        b.next().ball(v3(s * 0.405, 0.044, c * 0.405), v3(0.0085, 0.006, 0.0085), hex(0xf0cf7a), mat::METAL, 8);
    }
    b.next().lathe(Vec3::ZERO, &[(0.112, 0.094), (0.110, 0.103), (0.100, 0.105), (0.093, 0.118), (0.074, 0.138), (0.045, 0.152), (0.0, 0.158)], n, hex(0xdba544), mat::METAL);
    super::forge::compass(b);
    b.pop();
}
/// Paper on bamboo ribs, painted by the square. The canopy sits around its own middle, a little below its top.
fn parasol(paper: u32, ring: u32, mark: &str) -> (gl::Mesh, gl::Mesh) {
    let (wood, dark) = (hex(0xc39a5e), hex(0x3a2a28));
    let mut s = Builder::new();
    s.bar(v3(0., -0.14, 0.), v3(0., 0.94, 0.), 0.0125, 0.0125, 8, wood, mat::WOOD).next().bar(v3(0., -0.09, 0.), v3(0., 0.09, 0.), 0.018, 0.018, 8, dark, mat::WOOD);
    s.next().lathe(v3(0., 0.92, 0.), &[(0.0, 0.0), (0.045, 0.0), (0.03, 0.05), (0.0, 0.06)], 12, dark, mat::WOOD);
    let gold = hex(0xd9a94a);
    let colour = |a: f32, t: f32| -> Rgb {
        let r = t * 254.0;
        let (x, y) = (a.sin() * r, a.cos() * r);
        let mut c = hex(paper);
        if ring > 0 && (121.0..179.0).contains(&r) {
            c = hex(ring);
        }
        let k = |n: f32| (a / TAU * n).fract() - 0.5;
        match mark {
            "flower" => {
                for i in 0..22 {
                    let (b, q) = (i as f32 * 2.4, 13.0 + (i % 3) as f32 * 7.0);
                    let m = 60.0 + ((i * 47) % 180) as f32;
                    let (u, v) = (x - b.sin() * m, y - b.cos() * m);
                    let l = u.hypot(v);
                    let petal = (u.atan2(v) * 2.5).cos().abs();
                    if l < q * (0.45 + 0.75 * petal) {
                        c = if l < q * 0.25 { gold } else { hex(if i % 3 > 0 { 0xfbf1ea } else { 0xc9566a }) };
                    }
                }
            }
            "wave" => {
                let (u, v) = (k(24.0) * TAU / 24.0 * 216.0, r - 216.0);
                let l = u.hypot(v);
                if v > -4.0 && (12.0..29.0).contains(&l) && (l / 8.0).fract() > 0.45 {
                    c = hex(0x8fb0d0);
                }
            }
            "leaf" => {
                let (u, v) = (k(9.0) * TAU / 9.0 * r, 214.0 - r);
                let fan = (u.atan2(v + 34.0) * 7.5).cos().abs();
                if u.hypot(v) < 24.0 + 22.0 * fan {
                    c = hex(0x2f4f34);
                }
            }
            "crane" => {
                let (u, v) = (k(5.0) * TAU / 5.0 * r, r - 150.0);
                let wing = 10.0 + 24.0 * (u.abs() / 58.0 * PI).sin().max(0.0);
                if u.abs() < 58.0 && (v - 6.0 - u.abs() * 0.12).abs() < wing * 0.42 || u.abs() < 5.0 && (-26.0..44.0).contains(&v) || r > 236.0 {
                    c = gold;
                }
            }
            _ => {}
        }
        if r < 22.0 { hex(0x2a1f28) } else if k(36.0).abs() < 0.035 { c.lit(0.8) } else { c }
    };
    let (rings, seg) = (22, 144);
    let mut b = Builder::new();
    let at = |i: usize, j: usize| {
        let (t, a) = (i as f32 / rings as f32, j as f32 / seg as f32 * TAU);
        let dip = 0.012 * t * (0.5 - 0.5 * (a * 36.0).cos());
        v3(a.sin() * 0.74 * t, 0.27 * (1.0 - t.powf(1.35)) - dip, a.cos() * 0.74 * t)
    };
    for i in 0..rings {
        for j in 0..seg {
            let c = colour((j as f32 + 0.5) / seg as f32 * TAU, (i as f32 + 0.5) / rings as f32);
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            b.quad(q, c, mat::CLOTH);
            let low = q.map(|p| p - v3(0., 0.004, 0.));
            b.quad([low[3], low[2], low[1], low[0]], c.lit(0.78), mat::CLOTH);
        }
    }
    for k in 0..18 {
        let a = k as f32 / 18.0 * TAU;
        let d = v3(a.sin(), 0., a.cos());
        b.bar(v3(0., -0.02, 0.), d * 0.33 + v3(0., 0.17, 0.), 0.004, 0.004, 4, wood, mat::WOOD);
    }
    (s.upload(), b.upload())
}
fn chest() -> [gl::Mesh; 2] {
    let (wood, gold) = (hex(0x7a4c38), hex(0xc99a45));
    let mut b = Builder::new();
    b.cube(v3(0., 0.31, 0.), v3(1.4, 0.62, 0.88), wood, mat::WOOD);
    let mut l = Builder::new();
    let round = |b: &mut Builder, x0: f32, x1: f32, r: f32, c: Rgb, m: u8| {
        for i in 0..12 {
            let q = |i: usize| (i as f32 / 12.0 * PI).sin_cos();
            let ((s0, c0), (s1, c1)) = (q(i), q(i + 1));
            b.quad([v3(x0, s0 * r, 0.42 + c0 * r), v3(x1, s0 * r, 0.42 + c0 * r), v3(x1, s1 * r, 0.42 + c1 * r), v3(x0, s1 * r, 0.42 + c1 * r)], c, m);
            for x in [x0, x1] {
                b.tri([v3(x, 0., 0.42), v3(x, s0 * r, 0.42 + c0 * r), v3(x, s1 * r, 0.42 + c1 * r)], c, m);
            }
        }
    };
    round(&mut l, -0.7, 0.7, 0.44, hex(0x8a5842), mat::WOOD);
    for x in [-0.5f32, 0.5] {
        b.next().cube(v3(x, 0.32, 0.), v3(0.13, 0.66, 0.92), gold, mat::METAL);
        l.next();
        round(&mut l, x - 0.07, x + 0.07, 0.475, gold, mat::METAL);
    }
    b.next().cube(v3(0., 0.55, 0.46), v3(0.22, 0.26, 0.07), hex(0xe3c35a), mat::METAL).next().ball(v3(0., 0.55, 0.), v3(0.6, 0.15, 0.35), hex(0xf0d27a), mat::METAL, 10);
    [b.upload(), l.upload()]
}
fn waystone() -> [gl::Mesh; 2] {
    let (dark, pale, blue) = (hex(0x7b7386), hex(0x8f869a), hex(0x8fd0ea));
    let mut b = Builder::new();
    b.lathe(Vec3::ZERO, &[(0.0, 0.0), (1.15, 0.0), (1.15, 0.36), (0.8, 0.36), (0.8, 0.52), (0.0, 0.52)], 28, dark, mat::STONE);
    for x in [-1.0f32, 1.0] {
        b.next().block(v3(x * 0.62, 1.5, 0.), v3(0.34, 2.4, 0.5), v3(0., 0., x * 0.1), dark, mat::STONE);
        b.next().block(v3(x * 0.63, 1.5, 0.26), v3(0.07, 1.2, 0.03), v3(0., 0., x * 0.1), blue, mat::GLOW);
    }
    b.next().block(v3(0., 2.85, 0.), v3(1.5, 0.3, 0.62), v3(0., 0., 0.05), pale, mat::STONE);
    let mut g = Builder::new();
    for i in 0..4 {
        let q = |i: usize| { let (s, c) = (i as f32 * PI / 2.0).sin_cos(); v3(s * 0.25, 0., c * 0.25) };
        g.tri([q(i), q(i + 1), v3(0., 0.47, 0.)], blue, mat::GLOW);
        g.tri([q(i + 1), q(i), v3(0., -0.47, 0.)], blue, mat::GLOW);
    }
    [b.upload(), g.upload()]
}
fn hearth() -> Builder {
    let mut b = Builder::new();
    for i in 0..9 {
        let a = i as f32 / 9.0 * TAU;
        let k = 0.9 + 0.2 * (i as f32 * 2.3).sin();
        b.next().push(Mat4::trs(v3(a.sin() * 0.52, 0.07, a.cos() * 0.52), Quat::euler(v3(0.2 * a, a, 0.1)), Vec3::ONE));
        b.ball(Vec3::ZERO, v3(0.165, 0.115 * k, 0.135 * k), hex([0x8b858f, 0x9a949c, 0x7b7580][i % 3]), mat::PLAIN, 9);
        b.pop();
    }
    for i in 0..4 {
        let a = i as f32 / 4.0 * TAU + 0.4;
        let d = v3(a.sin(), 0., a.cos());
        b.next().bar(d * 0.42 + v3(0., 0.07, 0.), d * -0.12 + v3(0., 0.34, 0.), 0.06, 0.05, 7, hex(0x6b4a38), mat::WOOD);
    }
    b.next().ball(v3(0., 0.08, 0.), v3(0.26, 0.08, 0.26), hex(0xff9a40), mat::GLOW, 8);
    b
}
/// Cloth with two sides that are a thumb's breadth apart, so that neither shines through the other.
fn canvas(b: &mut Builder, n: usize, m: usize, c: impl Fn(f32, f32) -> Rgb, f: impl Fn(f32, f32) -> Vec3) {
    b.next();
    let e = 0.01;
    for side in [1.0f32, -1.0] {
        let base = b.verts.len() as u32;
        for j in 0..=m {
            for i in 0..=n {
                let (u, v) = (i as f32 / n as f32, j as f32 / m as f32);
                let d = |a: f32, q: f32| f((u + a).clamp(0.0, 1.0), (v + q).clamp(0.0, 1.0));
                let k = (d(e, 0.0) - d(-e, 0.0)).cross(d(0.0, e) - d(0.0, -e)).norm() * side;
                b.verts.push(vert(f(u, v) + k * 0.007, k, c(u, v).lit(if side > 0.0 { 1.0 } else { 0.72 }), mat::CLOTH, b.part));
            }
        }
        for j in 0..m as u32 {
            for i in 0..n as u32 {
                let a = base + j * (n as u32 + 1) + i;
                let (q, r, t) = (a + 1, a + n as u32 + 1, a + n as u32 + 2);
                b.idx.extend(if side > 0.0 { [a, q, r, q, t, r] } else { [a, r, q, q, r, t] });
            }
        }
    }
}
fn tent() -> Builder {
    let mut b = Builder::new();
    let (hide, pole, rope) = (hex(0xc9a878), hex(0x6b4a38), hex(0xd9c9a0));
    let (h, w, l) = (1.9, 1.45, 1.55);
    // the ridge hangs a little between the poles
    let ridge = move |z: f32| h - 0.07 * (1.0 - (z / l).powi(2));
    for s in [-1.0f32, 1.0] {
        let wall = move |u: f32, v: f32| {
            let z = (u * 2.0 - 1.0) * l;
            let sag = (v * PI).sin() * (0.085 + 0.018 * (z * 9.0).cos()) + 0.012 * (z * 17.0 + v * 5.0).sin() * v;
            let y = lerp(ridge(z), 0.02, v) - sag * 0.35;
            v3(s * (w * v - sag * 0.8), y, z * (1.0 + 0.03 * v))
        };
        let (n, m) = (30, 14);
        // three hides sewn together, darker along the seams and where the ground has splashed it
        let shade = move |u: f32, v: f32| {
            let part = (u * 3.0).floor().min(2.0);
            let seam = ((u * 3.0 - 1.0).abs().min((u * 3.0 - 2.0).abs()) * 14.0).min(1.0);
            hide.lit([1.0, 0.93, 1.04][part as usize] * lerp(0.74, 1.0, seam) * lerp(1.0, 0.82, ease(0.82, 1.0, v)))
        };
        if s > 0.0 { canvas(&mut b, n, m, shade, move |u, v| wall(1.0 - u, v)); } else { canvas(&mut b, n, m, shade, wall); }
        for z in [-l - 0.05, l + 0.05] {
            b.next().bar(v3(s * (w + 0.05), 0., z), v3(-s * 0.18, h + 0.25, z), 0.035, 0.03, 10, pole, mat::WOOD);
        }
        // flaps by the way in, folded back and tied to the sides
        let flap = move |u: f32, v: f32| {
            let top = v3(0., ridge(l) - 0.02, l + 0.01);
            let out = v3(s * w * 0.97, 0.02, l + 0.03);
            let inn = v3(s * w * (0.60 + 0.05 * (v * 9.0).sin()), 0.02, l + 0.07 + 0.05 * (u * PI).sin());
            top.lerp(out.lerp(inn, u), v) + v3(0., 0., 0.035 * (u * 9.0).sin() * v)
        };
        let c = move |u: f32, v: f32| hide.lit(0.86 + 0.05 * (u * 9.0).cos() * v);
        if s > 0.0 { canvas(&mut b, 8, 10, c, flap); } else { canvas(&mut b, 8, 10, c, move |u, v| flap(1.0 - u, v)); }
        // ropes to pegs in the ground
        for z in [-l * 0.92, 0.0, l * 0.92] {
            let (from, peg) = (v3(s * w * 0.52, lerp(ridge(z), 0.02, 0.52), z), v3(s * (w + 0.55), 0.03, z * 1.12));
            b.next().bar(from, peg + v3(0., 0.09, 0.), 0.008, 0.008, 5, rope, mat::CLOTH);
            b.next().bar(peg - v3(-s * 0.03, 0.05, 0.), peg + v3(s * 0.03, 0.14, 0.), 0.018, 0.022, 6, pole, mat::WOOD);
        }
    }
    canvas(&mut b, 10, 10, move |_, v| hide.lit(0.82 - 0.06 * v), move |u, v| v3((1.0 - u * 2.0) * w * v, lerp(h - 0.02, 0.02, v), -l + 0.05 * (u * PI).sin() * (v * PI).sin()));
    b.next().bar(v3(0., h + 0.02, -l - 0.2), v3(0., h + 0.02, l + 0.2), 0.035, 0.035, 10, pole, mat::WOOD);
    b.next().cube(v3(0.35, 0.07, -0.1), v3(0.8, 0.12, 2.1), hex(0x7a5a5a), mat::CLOTH).next().ball(v3(0.35, 0.18, -0.95), v3(0.32, 0.09, 0.16), hex(0xe6dcc4), mat::CLOTH, 12);
    b
}
/// A log to sit on by a fire.
fn log_seat() -> Builder {
    let mut b = Builder::new();
    let (bark, cut) = (hex(0x6b4a38), hex(0xc9a06a));
    let r = |a: f32| 0.17 + 0.012 * (a * 5.0).sin() + 0.008 * (a * 11.0).cos();
    b.push(Mat4::trs(v3(0., 0.16, 0.), Quat::axis(v3(0., 0., 1.), PI * 0.5), Vec3::ONE));
    b.lathe(v3(0., -0.55, 0.), &[(r(0.0), 0.0), (r(1.0), 0.3), (r(2.0), 0.7), (r(3.0), 1.1)], 16, bark, mat::WOOD);
    for (y, n) in [(-0.55, -1.0f32), (0.55, 1.0)] {
        b.next().lathe(v3(0., y, 0.), if n > 0.0 { &[(0.168, 0.0), (0.0, 0.006)] } else { &[(0.0, -0.006), (0.168, 0.0)] }, 16, cut, mat::WOOD);
        b.next().lathe(v3(0., y + n * 0.004, 0.), if n > 0.0 { &[(0.10, 0.0), (0.0, 0.006)] } else { &[(0.0, -0.006), (0.10, 0.0)] }, 14, cut.lit(0.86), mat::WOOD);
    }
    b.pop();
    b
}
fn bob() -> Builder {
    let mut b = Builder::new();
    b.ball(Vec3::ZERO, Vec3::ONE * 0.07, hex(0xd9452f), mat::PLAIN, 8).next().ball(v3(0., -0.03, 0.), v3(0.062, 0.06, 0.062), hex(0xf6efe0), mat::PLAIN, 8).next().bar(v3(0., 0.05, 0.), v3(0., 0.17, 0.), 0.01, 0.008, 5, hex(0x3a2a28), mat::PLAIN);
    b
}
// String and arrow are separate from the stave, anchored to the moving hands.
fn longbow(tier:usize) -> Builder {
    let mut b=Builder::new();
    let wood=hex([0x784226,0x56372e,0x3e3442,0x304451][(tier/4).min(3)]);
    let trim=if tier<4 {hex(0xba8647)} else {hex(0xe4c064)};
    b.bar(v3(0.,-0.09,0.),v3(0.,0.09,0.),0.016,0.016,12,hex(0x432d24),mat::WOOD);
    for side in [-1.,1.] {
        let mut line=Vec::new();
        for j in 0..=24 {
            let t=j as f32/24.;
            let y=side*(0.075+0.605*t);
            let z=0.034*(t*PI).sin()-0.20*t*t+0.045*ease(0.82,1.,t);
            let col=if j<2 || j>=23 || (tier>3 && j==16) {trim} else {wood};
            line.push((v3(0.,y,z),0.021-0.014*t,col));
        }
        b.next().tube(&line,10,mat::WOOD);
        for i in 0..5 {
            let y=side*(0.010+0.014*i as f32);
            b.next().bar(v3(0.,y,0.),v3(0.,y+0.004*side,0.),0.0168,0.0168,10,hex(0xa56636),mat::WOOD);
        }
    }
    b
}
fn hunter_knife() -> Builder {
    let mut b=Builder::new();
    let gold=hex(0xdcb064);
    b.bar(v3(0.,-0.085,0.),v3(0.,0.073,0.),0.015,0.015,10,hex(0x593024),mat::WOOD);
    b.next().bar(v3(0.,0.073,-0.05),v3(0.,0.073,0.05),0.009,0.009,8,gold,mat::METAL);
    b.next().bar(v3(0.,0.077,0.),v3(0.,0.27,0.008),0.023,0.014,4,hex(0xcbd6de),mat::METAL);
    b.next().bar(v3(0.,0.27,0.008),v3(0.,0.346,0.019),0.014,0.001,4,hex(0xf5f8fc),mat::METAL);
    b
}
fn thread() -> Builder {
    let mut b = Builder::new();
    b.bar(Vec3::ZERO, Vec3::Y, 0.004, 0.004, 4, hex(0xf2ede0), mat::PLAIN);
    b
}
/// Goods as they stand on a shelf: something wrapped, a bottle, or a lump of ore.
fn ware(kind: u8) -> Builder {
    let mut b = Builder::new();
    match kind {
        1 => {
            b.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.05, 0.0), (0.075, 0.05), (0.07, 0.13), (0.026, 0.18), (0.024, 0.24), (0.0, 0.24)], 10, WHITE, mat::GLOW).next().lathe(v3(0., 0.24, 0.), &[(0.025, 0.0), (0.025, 0.04), (0.0, 0.04)], 8, hex(0x7a5140), mat::WOOD);
        }
        2 => {
            b.block(v3(0., 0.08, 0.), v3(0.17, 0.15, 0.14), v3(0.5, 0.3, 0.6), WHITE, mat::STONE);
        }
        _ => {
            b.ball(v3(0., 0.08, 0.), v3(0.085, 0.08, 0.085), WHITE, mat::CLOTH, 8).next().ball(v3(0.06, 0.05, 0.06), Vec3::ONE * 0.05, hex(0xc9a878), mat::CLOTH, 6);
        }
    }
    b
}
impl Default for Assets {
    fn default() -> Self {
        Assets::new()
    }
}
impl Assets {
    pub fn new() -> Assets {
        use Prop::*;
        let props = [Arrow, Glow, Flask, Orb, Rock, Spear, Spike, Icicle, Wave, Star, Anvil, Judge, Barrel, Trap, TrapShut, Falcon, Phoenix, Bloom, Banner, Dome, Shield, Web, Meat].into_iter().map(|p| (p, prop(p).upload())).collect();
        let s = held_shield();
        let mut q = Builder::new();
        // stitched leather, with a rim of its own and two bands around it
        let hide = hex(0x7a4c30);
        q.lathe(Vec3::ZERO, &[(0.0, -0.245), (0.048, -0.243), (0.058, -0.232), (0.061, -0.18), (0.066, 0.05), (0.073, 0.225), (0.076, 0.240), (0.071, 0.244), (0.067, 0.235), (0.060, 0.10), (0.0, 0.09)], 30, hide, mat::CLOTH);
        for (y, r, c) in [(-0.205, 0.0605, 0x4a2f22), (0.02, 0.0665, 0x4a2f22), (0.222, 0.0750, 0xc99a45)] {
            let m = if c == 0xc99a45 { mat::METAL } else { mat::CLOTH };
            q.next().lathe(v3(0., y, 0.), &[(r, -0.011), (r + 0.004, -0.008), (r + 0.004, 0.008), (r, 0.011)], 30, hex(c), m);
        }
        for i in 0..14 {
            let y = -0.165 + i as f32 * 0.027;
            q.next().block(v3(0.0665 + 0.006 * (y + 0.17), y, 0.), v3(0.004, 0.013, 0.005), v3(0.5, 0., 0.), hex(0xd8b98a), mat::CLOTH);
        }
        let empty_quiver=q.upload();
        for i in 0..6 {
            let a = i as f32 * 2.4;
            let p = v3(a.sin() * 0.035, 0.2, a.cos() * 0.035);
            q.next().bar(p, p + v3(0., 0.25, 0.), 0.0052, 0.0052, 9, hex(0xd8c8a0), mat::WOOD);
            // three feathers each, cut slanting at the front
            for k in 0..3 {
                let a = k as f32 * TAU / 3.0 + i as f32;
                let e = |d: f32, y: f32| p + v3(a.sin() * d, y, a.cos() * d);
                let c = if k == 0 { hex(0xe8d8b8) } else { hex(0xc0453f) };
                let f = [e(0.004, 0.150), e(0.021, 0.172), e(0.021, 0.236), e(0.004, 0.243)];
                q.next().quad(f, c, mat::CLOTH);
                q.quad([f[3], f[2], f[1], f[0]], c.lit(0.9), mat::CLOTH);
            }
        }
        let mut room = Builder::new();
        let timber = hex(0x643a29);
        for (x,z,w,d,y,h) in [(27.27,24.,3.04,0.14,2.60,5.20),(30.39,25.32,0.14,2.64,2.60,5.20),(29.56,24.,1.54,0.14,3.83,2.74)] {
            room.next().cube(v3(x,y,z),v3(w,h,d),hex(0xe4c79e),mat::PLAIN);
            room.next().cube(v3(x,y-h*0.5+0.12,z),v3(w+0.012,0.24,d+0.038),timber,mat::WOOD);
        }
        for x in [25.88,27.28,28.79,30.39] {
            room.next().cube(v3(x,2.59,24.),v3(0.16,5.18,0.23),timber,mat::WOOD);
        }
        room.next().cube(v3(29.56,2.55,24.),v3(1.75,0.20,0.25),timber,mat::WOOD);
        room.next().cube(v3(29.41,0.014,25.34),v3(1.4,0.025,1.7),hex(0x963c41),mat::CLOTH);
        let mut door = Builder::new();
        door.cube(v3(29.56,1.22,24.),v3(1.51,2.44,0.11),hex(0x955337),mat::WOOD);
        for y in [0.26,2.18] { door.next().cube(v3(29.56,y,24.),v3(1.5,0.1,0.14), timber,mat::WOOD); }
        door.next().ball(v3(30.08,1.1,23.90),Vec3::ONE*0.085,hex(0xe2af55),mat::METAL,12);
        Assets { wagon: super::haul::Wagon::new(), yard: super::masons::Yard::new(), sword_lengths: Default::default(), sword_widths: Default::default(), guest_room:room.upload(), guest_door:door.upload(), models: Models::load(), studio: Studio::new(), props, scabbard: crate::actors::gear::scabbard(), suspension: crate::actors::gear::suspension(), hanger: crate::actors::gear::hanger(), knife_belt: crate::actors::gear::knife_belt(), knife_sheath: crate::actors::gear::knife_sheath(), hammer_loops: crate::actors::gear::hammer_loops(), shield: s.upload(), quiver: q.upload(), empty_quiver, bows:std::array::from_fn(|i|longbow(i).upload()), knife:hunter_knife().upload(), parasols: super::data::UMBRELLAS.iter().map(|u| (u.0, parasol(u.3, u.4, u.5))).collect(), chest: chest(), stone: waystone(), hearth: hearth().upload(), tent: tent().upload(), log: log_seat().upload(), bob: bob().upload(), thread: thread().upload(), wares: [0, 1, 2].map(|k| ware(k).upload()), kept: Default::default(), meals: Default::default(), skins: Default::default() }
    }
    pub fn cast(&self, l: &Look, care: u8) -> Option<Rc<Cast>> {
        self.studio.cast(l, care)
    }
    pub fn cast_at(&self, l: &Look, care: u8, far: f32) -> Option<Rc<Cast>> {
        self.studio.cast_at(l, care, far)
    }
    pub fn prop(&self, p: Prop) -> &gl::Mesh {
        &self.props[&p]
    }
    /// A small thing somewhere. Those that glow are drawn after the rest; coloured by `c`; `see` below one lets light through.
    #[allow(clippy::too_many_arguments)]
    pub fn put<'a>(&'a self, s: &mut Scene<'a>, p: Prop, m: Mat4, centre: Vec3, r: f32, c: Rgb, see: f32) {
        let f = [c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0, -see.clamp(0.02, 1.0)];
        let clear = see < 0.99;
        let o = Fixed { mesh: &self.props[&p], model: m, centre, radius: r, shadow: !clear, two_sided: true, flash: f };
        if clear { &mut s.glass } else { &mut s.fixed }.push(o);
    }
    /// The mesh of a model in one of its colours. It stays for as long as the program runs.
    pub fn sword_length(&self, tier: usize) -> f32 {
        *self.sword_lengths[tier.min(13)].get_or_init(||
            self.models.get(&format!("sword{tier}")).blade_length())
    }
    /// Half as wide as the blade is, for the scabbard it has to fit into.
    pub fn sword_width(&self, tier: usize) -> f32 {
        *self.sword_widths[tier.min(13)].get_or_init(|| self.models.get(&format!("sword{tier}")).blade_width())
    }
    pub fn mesh(&self, name: &str, colour: usize) -> &'static gl::Mesh {
        if let Some(m) = self.kept.borrow().get(name).and_then(|l| l.iter().find(|m| m.0 == colour)) {
            return m.1;
        }
        let mesh = match name.strip_prefix("hammer").and_then(|n| n.parse::<usize>().ok()) {
            Some(tier) => Rc::new(super::forge::hammer(tier).upload()),
            None if name.starts_with("hand.") => Rc::new(super::props::make(&name[5..]).upload()),
            None => self.models.get(name).still(colour),
        };
        let m: &'static Rc<gl::Mesh> = Box::leak(Box::new(mesh));
        self.kept.borrow_mut().entry(name.into()).or_default().push((colour, m));
        m
    }
    /// Food and drink the way it is held, made with more care when the settings ask for it.
    pub fn meal(&self, name: &str, fine: bool) -> Option<&'static Meal> {
        let key = (name.to_string(), fine);
        if let Some(m) = self.meals.borrow().get(&key) {
            return *m;
        }
        let m = crate::world::wares::held(name, 1 + fine as usize).map(|h| &*Box::leak(Box::new(Meal { mesh: h.mesh.upload(), handle: h.handle, top: h.top, rim: h.rim })));
        self.meals.borrow_mut().insert(key, m);
        m
    }
    pub fn skins(&self) -> &gl::Texture {
        self.skins.get_or_init(super::shop::paint_skins)
    }
    /// A piece of furniture in some wood and some cloth.
    #[allow(clippy::too_many_arguments)]
    pub fn home<'a>(&'a self, s: &mut Scene<'a>, k: usize, wood: usize, cloth: usize, m: Mat4, centre: Vec3, flash: [f32; 4]) {
        use super::furniture::*;
        let soft = matches!(FURNITURE[k].kind, "seat" | "soft" | "wall") || wood == 0;
        let v = if cloth > 0 && soft { WOODS.len() + cloth } else { wood };
        s.fixed.push(Fixed { mesh: self.mesh(&format!("home.{}", FURNITURE[k].id), v), model: m, centre, radius: 2.5, shadow: true, two_sided: true, flash });
    }
    pub fn ware<'a>(&'a self, s: &mut Scene<'a>, kind: u8, c: Rgb, m: Mat4, centre: Vec3) {
        let f = [c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0, -1.0];
        s.fixed.push(Fixed { mesh: &self.wares[kind as usize], model: m, centre, radius: 0.3, shadow: false, two_sided: true, flash: f });
    }
    /// A model at a place.
    pub fn model<'a>(&'a self, s: &mut Scene<'a>, mesh: &'a gl::Mesh, m: Mat4, centre: Vec3, r: f32) {
        s.fixed.push(Fixed { mesh, model: m, centre, radius: r, shadow: true, two_sided: true, flash: [0.0; 4] });
    }
}
