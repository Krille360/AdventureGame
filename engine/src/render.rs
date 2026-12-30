//! Draws a scene: shadows, light in two tones, ink lines, sky and water.

use crate::gl::{self, Attr, Kind, Mesh, Program, Target, Texture};
use crate::math::*;
use crate::mesh::{Inst, INSTANCE};
use crate::veil::Veil;

const COMMON: &str = include_str!("shaders/common.glsl");
const SCENE: &str = include_str!("shaders/scene.vert");
/// What stands still, what has bones, and what there are many of.
const KINDS: [&str; 3] = ["", "#define SKIN\n", "#define INST\n"];
/// Quality is chosen once per view, including the character mirror and split screen.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Graphics {
    pub aa: u8,
    /// How near houses, people and trees have to be to be drawn with all their detail.
    pub lod: u8,
    pub people: u8,
    pub hair: u8,
    pub trees: u8,
    /// How far away grass grows, and how close it stands.
    pub grass: u8,
    pub density: u8,
    /// How far one sees.
    pub view: u8,
    pub lighting: u8,
    /// How soft the edges of shadows are, how finely they are drawn, and how far from the hero they fall.
    pub shadows: u8,
    pub shadow_map: u8,
    pub shadow_far: u8,
    pub particles: u8,
    /// Rain and snow.
    pub weather: u8,
    pub water: u8,
    pub surfaces: u8,
    pub occlusion: u8,
    pub contact: u8,
    pub bloom: u8,
    pub shafts: u8,
    /// What wet stones and, at the highest, metal show of what is around them.
    pub mirrors: u8,
}
pub const SHADOW_MAPS: [u32; 6] = [1024, 1536, 2048, 3072, 4096, 6144];
pub const SHADOW_FAR: [f32; 5] = [30., 45., 58., 80., 110.];
impl Graphics {
    /// From 0, for a computer that has a hard time, to 5.
    pub fn preset(level: u8) -> Self {
        let Some(level) = level.min(5).checked_sub(1) else {
            return Self {
                aa: 1, lod: 0, people: 0, hair: 0, trees: 0, grass: 0, density: 1, view: 0, lighting: 0,
                shadows: 0, shadow_map: 0, shadow_far: 0, particles: 0, weather: 0, water: 0,
                surfaces: 1, occlusion: 0, contact: 0, bloom: 0, shafts: 0, mirrors: 0,
            };
        };
        let q = (level + 2).min(3);
        Self {
            aa: if level < 2 { 2 } else { 3 },
            lod: q, people: q, hair: q, trees: q, grass: q, density: if level < 4 { 2 } else { 3 }, view: 2,
            lighting: q, shadows: q, shadow_map: q + 1, shadow_far: 2, particles: q, weather: q, water: q,
            surfaces: level + 2, occlusion: q,
            contact: level.saturating_sub(2),
            bloom: level.saturating_sub(2),
            shafts: (q == 3) as u8,
            mirrors: level.saturating_sub(1),
        }
    }
    fn shadow_size(self) -> u32 {
        if self.shadows == 0 { 1 } else { SHADOW_MAPS[self.shadow_map.min(5) as usize] }
    }
    fn shadow_reach(self) -> f32 {
        SHADOW_FAR[self.shadow_far.min(4) as usize]
    }
    /// How many tiles of ground there are in every direction. Everything else that is far away ends where they do, and
    /// the haze is thick enough there to hide it.
    pub fn tiles(self) -> i32 {
        [7, 10, 13, 18][self.view.min(3) as usize]
    }
    pub fn horizon(self) -> f32 {
        [460., 660., 900., 1250.][self.view.min(3) as usize]
    }
    pub fn woods(self) -> f32 {
        [160., 230., 300., 420.][self.view.min(3) as usize]
    }
    pub fn haze(self) -> f32 {
        [1.9, 1.32, 1., 0.74][self.view.min(3) as usize]
    }
}
impl Default for Graphics {
    fn default() -> Self { Self::preset(1) }
}
/// What is done to the finished picture, for a screen that is too dark or eyes that want it calmer. All from 0 to 1.
/// Pictures that are kept, such as portraits, stay as they are.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Picture {
    pub brightness: f32,
    pub contrast: f32,
    pub colour: f32,
    pub sharpness: f32,
    pub vignette: f32,
}
impl Default for Picture {
    fn default() -> Self { Self { brightness: 0.5, contrast: 0.5, colour: 0.5, sharpness: 0., vignette: 1. } }
}
impl Picture {
    /// The exponent, how much further from grey, how much colour, and how much sharper. The first three are 1 in the middle.
    fn grade(self) -> [f32; 4] {
        [((0.5 - self.brightness) * 1.2).exp2(), 0.75 + self.contrast * 0.5, self.colour * 2., self.sharpness]
    }
}
#[test]
fn an_untouched_picture_is_left_alone() {
    assert_eq!(Picture::default().grade(), [1., 1., 1., 0.]);
}
#[test]
fn every_choice_has_a_shadow_map_and_a_horizon_inside_the_view() {
    for level in 0..=5 {
        let mut g = Graphics::preset(level);
        assert_eq!(g.shadow_size() == 1, g.shadows == 0);
        for view in 0..4 {
            g.view = view;
            assert!(g.woods() < g.horizon() && g.horizon() < FAR && g.tiles() as f32 * 64. <= g.horizon());
        }
    }
}
const NEAR: f32 = 0.12;
const FAR: f32 = 1400.0;

/// Something that throws light: where it is and how far it reaches. A reach below nought is the cool light of a fountain,
/// and below minus 32 that of the elves' lanterns, which reach as far as is left of it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lamp {
    pub at: [f32; 4],
    /// The room it hangs in, which its light does not leave: the first corner, how wide it is both ways, and how far above
    /// the lamp the ceiling is. Out in the open it is nought wide.
    pub room: [f32; 5],
}
impl Lamp {
    pub fn new(p: Vec3, reach: f32) -> Lamp {
        Lamp { at: [p.x, p.y, p.z, reach], room: [0.0; 5] }
    }
    pub fn reach(&self) -> f32 {
        let r = self.at[3].abs();
        if self.at[3] < -32.0 { r - 32.0 } else { r }
    }
    /// The room as the shader takes it: the widths in quarters of a metre, and the ceiling as what is left of the first.
    fn walls(&self) -> [f32; 4] {
        let r = self.room;
        let quarters = |v: f32| (v * 4.0).round().clamp(0.0, 4000.0);
        [r[0], r[1], quarters(r[2]) + (r[4] / 16.0).clamp(0.0, 0.98), quarters(r[3])]
    }
}
/// How many lamps shine at the same time, and how many of them on the same spot. The numbers stand in the shader as well.
pub const LAMPS: usize = 80;
const ON_ONE: usize = 8;
/// The ground around the eye in squares, so many to a side and so many metres each. Each knows which lamps shine on it, so
/// that no point has to ask all of them.
const SQUARES: usize = 128;
const SQUARE: f32 = 4.0;
/// Which lamps shine where. It is only sent to the card when that changes.
#[derive(Default)]
struct Glow {
    map: Option<Texture>,
    at: [f32; 2],
    lamps: Vec<[i32; 5]>,
    lit: Vec<[f32; 4]>,
    rooms: Vec<[f32; 4]>,
    which: Vec<u8>,
}
/// Which lamps shine on each square of ground, the strongest first: numbers from 1, eight to a square, in two sheets of four.
fn shine(at: [f32; 2], lamps: &[[i32; 5]]) -> Vec<u8> {
    let mut best = vec![[(f32::MIN, 0u8); ON_ONE]; SQUARES * SQUARES];
    for (i, l) in lamps.iter().enumerate().take(LAMPS) {
        let (x, z) = (l[0] as f32 * 0.5 - at[0], l[2] as f32 * 0.5 - at[1]);
        // as far as it shines, and as far as it shows in wet stones
        let (r, far) = (l[3] as f32, l[3].max(l[4]) as f32 + SQUARE * 0.71 + 0.5);
        let to = |v: f32| (v / SQUARE).floor().clamp(0.0, SQUARES as f32) as usize;
        for b in to(z - far)..to(z + far + SQUARE) {
            for a in to(x - far)..to(x + far + SQUARE) {
                let d = ((a as f32 + 0.5) * SQUARE - x).hypot((b as f32 + 0.5) * SQUARE - z);
                if d > far {
                    continue;
                }
                let mut one = (r - d, i as u8 + 1);
                for q in &mut best[b * SQUARES + a] {
                    if one.0 > q.0 {
                        std::mem::swap(&mut one, q);
                    }
                }
            }
        }
    }
    let mut px = vec![0u8; SQUARES * SQUARES * ON_ONE];
    let (first, second) = px.split_at_mut(SQUARES * SQUARES * 4);
    for (i, b) in best.iter().enumerate() {
        for k in 0..4 {
            first[i * 4 + k] = b[k].1;
            second[i * 4 + k] = b[k + 4].1;
        }
    }
    px
}
impl Glow {
    fn lay(&mut self, cam: &Camera, e: &Env) {
        // most of it lies in front of the eye, and it moves in whole steps
        let f = v3(cam.to.x - cam.eye.x, 0., cam.to.z - cam.eye.z);
        let mid = cam.eye + if f.flat() > 0.01 { f.norm() * (SQUARES as f32 * SQUARE * 0.34) } else { Vec3::ZERO };
        let step = SQUARE * 8.0;
        let at = [mid.x, mid.z].map(|v| (v / step).round() * step - SQUARES as f32 * SQUARE * 0.5);
        let shown = if e.wet > 0.02 { 30 } else { 0 };
        let lamps: Vec<[i32; 5]> = e.lamps.iter().take(LAMPS).map(|l| [(l.at[0] * 2.0).round() as i32, 0, (l.at[2] * 2.0).round() as i32, l.reach().ceil() as i32, if l.at[1] > -900.0 { shown } else { 0 }]).collect();
        self.lit = e.lamps.iter().take(LAMPS).map(|l| l.at).collect();
        self.rooms = e.lamps.iter().take(LAMPS).map(Lamp::walls).collect();
        self.lit.resize(LAMPS, [0.0; 4]);
        self.rooms.resize(LAMPS, [0.0; 4]);
        if self.map.is_some() && self.at == at && self.lamps == lamps {
            return;
        }
        let which = shine(at, &lamps);
        let map = self.map.get_or_insert_with(|| Texture::new(SQUARES as u32, SQUARES as u32 * 2, Kind::Rgba8, None, false, false));
        // only the rows that have changed
        let row = SQUARES * 4;
        let new = self.which.is_empty();
        let mut changed = (0..SQUARES * 2).filter(|j| new || self.which[j * row..][..row] != which[j * row..][..row]).peekable();
        while let Some(from) = changed.next() {
            let mut to = from + 1;
            while changed.next_if_eq(&to).is_some() {
                to += 1;
            }
            map.patch(0, from as u32, SQUARES as u32, (to - from) as u32, &which[from * row..to * row]);
        }
        (self.which, self.at, self.lamps) = (which, at, lamps);
    }
}
#[test]
fn every_square_knows_the_lamps_that_shine_on_it() {
    let lamps: Vec<[i32; 5]> = (0..40).map(|i| [i * 24 % 700, 0, i * 38 % 500, 9 + i % 8, 0]).collect();
    let px = shine([0.0; 2], &lamps);
    let on = |x: f32, z: f32| {
        let i = (z / SQUARE) as usize * SQUARES + (x / SQUARE) as usize;
        let mut l = px[i * 4..][..4].to_vec();
        l.extend(&px[SQUARES * SQUARES * 4 + i * 4..][..4]);
        l
    };
    let mut r = Rng::new(3);
    let mut lit = 0;
    for _ in 0..4000 {
        let (x, z) = (r.range(0., 360.), r.range(0., 260.));
        let here = on(x, z);
        let mut want: Vec<u8> = lamps.iter().enumerate().filter(|(_, l)| (l[0] as f32 * 0.5 - x).hypot(l[2] as f32 * 0.5 - z) < l[3] as f32).map(|(i, _)| i as u8 + 1).collect();
        lit += want.len();
        want.retain(|w| !here.contains(w));
        assert!(want.is_empty() || here.iter().all(|h| *h > 0), "{want:?} do not shine at {x} {z}, only {here:?}");
        // none stands after an empty place
        assert!(here.windows(2).all(|w| w[0] > 0 || w[1] == 0));
    }
    assert!(lit > 500);
}

/// The light and the weather.
#[derive(Clone)]
pub struct Env {
    pub moon: bool,
    pub sun: Vec3,
    pub sun_col: Vec3,
    pub top: Vec3,
    pub low: Vec3,
    pub shade: Vec3,
    pub night: f32,
    pub fog: f32,
    pub time: f32,
    pub wind: [f32; 2],
    pub wet: f32,
    pub rain: f32,
    pub waves: [[f32; 4]; 3],
    pub wakes: [[f32; 4]; 6],
    pub hurt: f32,
    /// How covered the sky is, and lightning.
    pub cloud: f32,
    pub flash: f32,
    /// Lines along the edges at great speed.
    pub speed: f32,
    /// Everything grows dark, as before a mighty blow.
    pub dim: f32,
    /// The first `LAMPS` of them shine. Whoever makes the list puts the ones that matter most first.
    pub lamps: Vec<Lamp>,
    /// How far the lamps along the streets have been lit, from 0 to 1.
    pub dusk: f32,
    /// How high the water stands. Far below everything where there is none.
    pub sea: f32,
    /// Where grass bends away: a point and how far around it.
    pub push: [f32; 4],
    pub ink: f32,
    /// Whatever lies on the wrong side of these planes is not drawn: a direction and how far along it. All zeros cut nothing.
    pub cut: [[f32; 4]; 2],
    /// Leaves between the camera and this place step aside. The fourth is how wide, zero for not at all.
    pub show: [f32; 4],
}
impl Env {
    /// Part of the way from one light to another. What belongs to whoever looks, and not to the place, stays as it is.
    pub fn towards(&self, o: &Env, k: f32) -> Env {
        let f = |a: f32, b: f32| a + (b - a) * k;
        Env {
            sun: self.sun.lerp(o.sun, k).norm(), sun_col: self.sun_col.lerp(o.sun_col, k), top: self.top.lerp(o.top, k), low: self.low.lerp(o.low, k),
            shade: self.shade.lerp(o.shade, k), night: f(self.night, o.night), fog: f(self.fog, o.fog), wet: f(self.wet, o.wet), rain: f(self.rain, o.rain),
            cloud: f(self.cloud, o.cloud), flash: f(self.flash, o.flash), dusk: f(self.dusk, o.dusk), ..self.clone()
        }
    }
}
/// A door to a place that is drawn by itself, such as the stairs down from a hillside. One sees the world on this side of
/// it, and the other place through it, or the other way round when one stands in there.
pub struct Doorway {
    /// The middle of the threshold, and which way is in.
    pub at: Vec3,
    pub dir: Vec3,
    /// Whether the eye is in there.
    pub inside: bool,
    /// How far round what is in there is turned. The same stairs stand in several places, and are the same in all of them.
    pub spun: f32,
    /// The light out in the world, and that in there. Whoever goes from one to the other is drawn in the light they stand in.
    pub outer: Env,
    pub within: Env,
}
pub struct Camera {
    pub eye: Vec3,
    pub to: Vec3,
    pub fov: f32,
}
pub struct Fixed<'a> {
    pub mesh: &'a Mesh,
    pub model: Mat4,
    pub centre: Vec3,
    pub radius: f32,
    pub shadow: bool,
    pub two_sided: bool,
    pub flash: [f32; 4],
}
pub struct Figure<'a> {
    pub contact: [[f32;4];4],
    pub shadow_mesh: Option<&'a Mesh>,
    pub mesh: &'a Mesh,
    pub bones: Vec<Mat4>,
    pub face: Option<&'a Texture>,
    /// Which part of the face picture to show: scale and offset.
    pub mood: [f32; 4],
    /// Where the eyes are in the face picture, to either side of its middle, and how wide and high. Nothing without any.
    pub eyes: [f32; 4],
    /// How far they have moved from looking straight ahead, in the same picture: to the left as they see it, and down.
    pub gaze: [f32; 2],
    /// The mouth of whoever speaks. Nothing for everybody else.
    pub speech: Option<Speech>,
    /// Only its shadow is seen, or only the figure itself.
    pub only: Option<Seen>,
    pub flash: [f32; 4],
    pub centre: Vec3,
    pub radius: f32,
}
/// How a mouth is held just now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Speech {
    /// How far the lips are apart and how wide the mouth is, compared to the open one in the picture.
    pub open: f32,
    pub wide: f32,
    /// How far down it is in the face picture, and half of how wide and how high all that moves around it is.
    pub mouth: [f32; 3],
    /// Where the open mouth begins in the picture.
    pub cell: [f32; 2],
    /// How high up the mouth is on whoever stands still, where the middle of the skull is from back to front, how large
    /// it is, and how far the jaw hangs, in metres.
    pub jaw: [f32; 4],
    pub beard: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Seen {
    Shadow,
    Body,
}
/// Contiguous groups in a dense instance buffer, bounded once when it changes.
pub struct Cluster {
    pub range: std::ops::Range<usize>,
    pub centre: Vec3,
    pub radius: f32,
}
pub struct Crowd<'a> {
    pub clusters: &'a [Cluster],
    pub mesh: &'a Mesh,
    /// Another shape for the shadow they cast, with fewer corners.
    pub caster: Option<&'a Mesh>,
    pub instances: &'a [Inst],
    pub height: f32,
    pub radius: f32,
    pub shadow: bool,
    /// From how far away and up to how far away from the eye they are drawn in this shape.
    pub apart: [f32; 2],
}
/// A corner of something painted on the ground or in the air: circles, warnings, pools, pillars, arcs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mark {
    pub pos: Vec3,
    pub k: [f32; 2],
    pub colour: [u8; 4],
    /// Which kind, time from 0 to 1, a number of its own, one more setting.
    pub par: [f32; 4],
}
const MARK: [Attr; 4] = [Attr::F32(0, 3), Attr::F32(1, 2), Attr::U8n(2, 4), Attr::F32(3, 4)];
#[derive(Default)]
pub struct Scene<'a> {
    pub frustum: Option<Frustum>,
    /// What stands in the way of the rest.
    pub veil: Option<Veil>,
    pub light: Option<Frustum>,
    pub fixed: Vec<Fixed<'a>>,
    pub doorway: Option<Doorway>,
    /// What is on the other side of the door.
    pub beyond: Vec<Fixed<'a>>,
    /// How many of the first of `fixed` belong to the world. The rest goes along with those who live in it, through doors too.
    pub world: usize,
    pub casters: Vec<Fixed<'a>>,
    /// The ground. It is drawn after everything that stands on it, so that nothing is painted where one cannot see it.
    pub land: Vec<Fixed<'a>>,
    pub figures: Vec<Figure<'a>>,
    pub crowds: Vec<Crowd<'a>>,
    pub water: Vec<(&'a Mesh, Vec3, f32)>,
    pub sprites: Vec<Inst>,
    /// Things one can see through: the fourth number of each normal says how much there is of them.
    pub glass: Vec<Fixed<'a>>,
    pub marks: (Vec<Mark>, Vec<u32>),
    /// Middle of the shadows, usually the hero.
    pub focus: Vec3,
    pub graphics: Graphics,
    pub preview: bool,
    /// A portrait: everything in it is looked at from close by, however far away the camera stands.
    pub portrait: bool,
}

pub struct Renderer {
    fixed: Program,
    figure: Program,
    crowd: Program,
    dark: [Program; 3],
    sky: Program,
    water: Program,
    sprite: Program,
    mark: Program,
    marks: Mesh,
    rune: Texture,
    post: Program,
    smooth: Program,
    shadow: Target,
    graphics: Graphics,
    pub picture: Picture,
    visible: std::cell::RefCell<Vec<Inst>>,
    scene: Target,
    mid: Target,
    quad: Mesh,
    empty: Mesh,
    size: (u32, u32),
    pub scale: f32,
    /// Set while a picture is taken instead of shown.
    out: Option<Target>,
    /// Where in the window to draw when it is shared by two: left edge and width.
    pane: Option<(u32, u32)>,
    half: Option<(Target, Target)>,
    /// Where the lamps shine: where one stands, and on either side of a door.
    glow: [Glow; 3],
    pub view: Mat4,
    /// Triangles in the last picture, shadows included.
    pub count: std::cell::Cell<usize>,
    eye: std::cell::Cell<Vec3>,
}
/// Two magic circles drawn by hand, side by side: a wizard's and an alchemist's.
fn runes() -> Texture {
    use crate::paint::*;
    use crate::svg::pen;
    let mut c = Canvas::new(1024, 512);
    let white = |c: &mut Canvas, p: &[Seg], w: f32| c.fill(&pen(p, w), Fill::Flat(Rgb(255, 255, 255), 1.0));
    let poly = |n: usize, r: f32, o: f32, x: f32, y: f32| -> Vec<Seg> { (0..=n).map(|i| (i as f32 / n as f32 * TAU + o).sin_cos()).enumerate().map(|(i, (s, q))| if i == 0 { To(x + s * r, y + q * r) } else { Line(x + s * r, y + q * r) }).collect() };
    for kind in 0..2 {
        c.origin = [256.0 + 512.0 * kind as f32, 256.0];
        let ring = |c: &mut Canvas, r: f32, w: f32| white(c, &poly(72, r, 0., 0., 0.), w);
        ring(&mut c, 246., 7.);
        ring(&mut c, 196., 4.);
        if kind == 1 {
            white(&mut c, &poly(3, 196., 0., 0., 0.), 5.);
            white(&mut c, &poly(3, 196., PI, 0., 0.), 5.);
            ring(&mut c, 98., 4.);
            white(&mut c, &poly(4, 98., 0., 0., 0.), 5.);
            for i in 0..6 {
                let (s, q) = (i as f32 / 6.0 * TAU).sin_cos();
                white(&mut c, &poly(24, 24., 0., s * 146., q * 146.), 5.);
                white(&mut c, &poly(3, 13., (i % 2) as f32 * PI, s * 146., q * 146.), 4.);
            }
        } else {
            white(&mut c, &poly(4, 196., 0., 0., 0.), 5.);
            white(&mut c, &poly(4, 196., PI / 4., 0., 0.), 5.);
            ring(&mut c, 120., 4.);
            white(&mut c, &poly(8, 120., 0., 0., 0.), 3.);
            let star: Vec<Seg> = (0..=16).map(|i| ((i as f32 * PI / 8.).sin_cos(), if i % 2 == 0 { 96. } else { 34. })).enumerate().map(|(i, ((s, q), r))| if i == 0 { To(s * r, q * r) } else { Line(s * r, q * r) }).collect();
            white(&mut c, &star, 5.);
        }
        for i in 0..36i32 {
            let (s, q) = (i as f32 / 36.0 * TAU).sin_cos();
            let sign: Vec<Seg> = (0..4i32).map(|k| (((i * 13 + k * 29) % 19 - 9) as f32, (221 + (i * 7 + k * 17) % 25 - 12) as f32)).map(|(x, y)| (x * q + y * s, -x * s + y * q)).enumerate().map(|(k, (x, y))| if k == 0 { To(x, y) } else { Line(x, y) }).collect();
            white(&mut c, &sign, 4.);
        }
    }
    let px: Vec<u8> = c.px.chunks_exact(4).map(|p| p[3]).collect();
    Texture::new(1024, 512, Kind::R8, Some(&px), true, true)
}
#[derive(Clone, Copy)]
pub struct Frustum([[f32; 4]; 6]);
fn shadow_view(sun: Vec3, focus: Vec3, size: u32, r: f32) -> Mat4 {
    // shadows follow in whole steps so that their edges do not crawl
    let mut turn = Mat4::look(sun, Vec3::ZERO);
    (turn.0[12], turn.0[13], turn.0[14]) = (0.0, 0.0, 0.0);
    let mut c = turn.dir(focus);
    let step = 2.0 * r / size as f32;
    c = v3((c.x / step).floor() * step, (c.y / step).floor() * step, c.z);
    Mat4::ortho(r, r, -160.0, 160.0) * Mat4::at(-c) * turn
}
impl Frustum {
    pub fn light(sun: Vec3, focus: Vec3, graphics: Graphics) -> Self {
        Self(planes(&shadow_view(sun, focus, graphics.shadow_size(), graphics.shadow_reach())))
    }
    pub fn camera(cam: &Camera, aspect: f32) -> Self {
        Self(planes(&(Mat4::perspective(cam.fov, aspect, NEAR, FAR) * Mat4::look(cam.eye, cam.to))))
    }
    pub fn sees(&self, centre: Vec3, radius: f32) -> bool {
        seen(&self.0, centre, radius)
    }
}
impl Camera {
    /// An empty picture of what stands in the way for this camera.
    pub fn veil(&self, aspect: f32) -> Veil {
        Veil::new(Mat4::perspective(self.fov, aspect, NEAR, FAR) * Mat4::look(self.eye, self.to), self.eye)
    }
}
#[cfg(test)]
mod visibility_tests {
    use super::*;
    #[test]
    fn visibility_is_per_camera_and_includes_edges() {
        let volume = |z| Frustum::camera(&Camera {
            eye: Vec3::ZERO, to: v3(0.,0.,z), fov: 1.
        },1.);
        let front = volume(1.);
        let back = volume(-1.);
        let p = v3(0.,0.,10.);
        assert!(front.sees(p,0.2) && !back.sees(p,0.2));
        assert!(back.sees(-p,0.2) && !front.sees(-p,0.2));
        assert!(!front.sees(v3(18.,0.,10.),1.));
        assert!(front.sees(v3(5.6,0.,10.),1.));
    }
}
impl Scene<'_> {
    pub fn casts(&self, centre: Vec3, radius: f32) -> bool {
        self.graphics.shadows > 0 && self.light.is_none_or(|f| f.sees(centre,radius))
    }
    pub fn sees(&self, centre: Vec3, radius: f32) -> bool {
        self.frustum.is_none_or(|f| f.sees(centre, radius)) && self.veil.as_ref().is_none_or(|v| !v.hides(centre, radius))
    }
}
/// The six planes that bound what the camera sees.
fn planes(m: &Mat4) -> [[f32; 4]; 6] {
    let r = |i: usize| [m.0[i], m.0[i + 4], m.0[i + 8], m.0[i + 12]];
    let w = r(3);
    std::array::from_fn(|k| {
        let a = r(k / 2);
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let p: [f32; 4] = std::array::from_fn(|i| w[i] + a[i] * s);
        let l = v3(p[0], p[1], p[2]).len();
        p.map(|v| v / l)
    })
}
fn seen(pl: &[[f32; 4]; 6], c: Vec3, r: f32) -> bool {
    pl.iter().all(|p| p[0] * c.x + p[1] * c.y + p[2] * c.z + p[3] > -r)
}
impl Renderer {
    pub fn new(w: u32, h: u32) -> Renderer {
        let [fixed, figure, crowd] = Self::surfaces(Graphics::default());
        let mut l = Self::others().into_iter().map(|(n, v, f)| Program::new(n, &v, &f));
        let mut next = || l.next().unwrap();
        let dark = [next(), next(), next()];
        let [sky, water, sprite, mark, post, smooth] = std::array::from_fn(|_| next());
        let quad = [v3(-1., -1., 0.), v3(1., -1., 0.), v3(1., 1., 0.), v3(-1., 1., 0.)];
        let (scene, mid) = Self::targets(w, h);
        Renderer {
            fixed,
            figure,
            crowd,
            dark,
            sky,
            water,
            sprite,
            mark,
            marks: Mesh::new::<Mark>(&[], &[], &MARK),
            rune: runes(),
            post,
            smooth,
            graphics: Graphics::default(),
            picture: Picture::default(),
            visible: Default::default(),
            shadow: Self::shadow_map(Graphics::default().shadow_size()),
            scene,
            mid,
            quad: Mesh::new(&quad, &[0, 1, 2, 0, 2, 3], &[Attr::F32(0, 3)]).instanced::<Inst>(&INSTANCE),
            empty: Mesh::new(&quad, &[0, 1, 2], &[Attr::F32(0, 3)]),
            size: (w, h),
            scale: 1.0,
            out: None,
            pane: None,
            half: None,
            glow: Default::default(),
            view: Mat4::ID,
            count: Default::default(),
            eye: Default::default(),
        }
    }
    /// The shaders for everything solid, with only what this level of quality needs in them. What is left out costs nothing.
    fn surfaces(g: Graphics) -> [Program; 3] {
        let fs = Self::surface(g);
        KINDS.map(|d| Program::new("scene", &format!("{d}{SCENE}"), &fs))
    }
    fn surface(g: Graphics) -> String {
        format!("{COMMON}const float uLighting={}., uSurfaces={}., uWater={}.;\n{}", g.lighting, g.surfaces, g.water, include_str!("shaders/scene.frag"))
    }
    /// All other shaders, each with what it is called and its two halves: the three that only leave a shadow, and then the
    /// sky, the water, the sprites, the marks, and what is done to the finished picture.
    fn others() -> Vec<(&'static str, String, String)> {
        let full = include_str!("shaders/full.vert");
        let lit = |f: &str| format!("{COMMON}{f}");
        let mut l: Vec<_> = KINDS.iter().map(|d| ("shadow", format!("{d}{SCENE}"), include_str!("shaders/shadow.frag").to_string())).collect();
        l.extend([
            ("sky", full.into(), lit(include_str!("shaders/sky.frag"))),
            ("water", format!("#define SEA\n{SCENE}"), lit(include_str!("shaders/water.frag"))),
            ("sprite", include_str!("shaders/sprite.vert").into(), include_str!("shaders/sprite.frag").into()),
            ("mark", include_str!("shaders/mark.vert").into(), lit(include_str!("shaders/mark.frag"))),
            ("post", full.into(), lit(include_str!("shaders/post.frag"))),
            ("smooth", full.into(), include_str!("shaders/smooth.frag").into()),
        ]);
        l
    }
    /// Every shader there is, for whoever translates them.
    #[cfg(test)]
    pub(crate) fn shaders() -> Vec<(&'static str, String, String)> {
        let mut l: Vec<_> = KINDS.iter().map(|d| ("scene", format!("{d}{SCENE}"), Self::surface(Graphics::default()))).collect();
        l.extend(Self::others());
        l.push(("ui", crate::ui::SHADERS[0].into(), crate::ui::SHADERS[1].into()));
        l
    }
    fn shadow_map(size: u32) -> Target {
        Target::new(vec![], Some(Texture::new(size, size, Kind::Depth, None, true, false).compare()))
    }
    pub fn configure(&mut self, graphics: Graphics) {
        if self.shadow.w != graphics.shadow_size() {
            self.shadow = Self::shadow_map(graphics.shadow_size());
        }
        let level = |g: Graphics| (g.lighting, g.surfaces, g.water);
        if level(self.graphics) != level(graphics) {
            [self.fixed, self.figure, self.crowd] = Self::surfaces(graphics);
        }
        self.graphics = graphics;
    }
    fn targets(w: u32, h: u32) -> (Target, Target) {
        let t = |k, s| Texture::new(w.max(1), h.max(1), k, None, s, false);
        (Target::new(vec![t(Kind::Rgba16f, true), t(Kind::Rgba8, false)], Some(t(Kind::Depth, false))), Target::new(vec![t(Kind::Rgba8, true)], None))
    }
    pub fn resize(&mut self, w: u32, h: u32, scale: f32) {
        if (w, h) != self.size || scale != self.scale {
            self.size = (w, h);
            self.scale = scale;
            (self.scene, self.mid) = Self::targets((w as f32 * scale) as u32, (h as f32 * scale) as u32);
        }
    }
    /// A picture of a scene that is not shown but kept, upside down as the card stores it.
    pub fn photo(&mut self, w: u32, h: u32, cam: &Camera, e: &Env, s: &Scene) -> Texture {
        let (a, b) = Self::targets(w * 2, h * 2);
        let old = (std::mem::replace(&mut self.scene, a), std::mem::replace(&mut self.mid, b), self.view);
        self.out = Some(Target::new(vec![Texture::new(w, h, Kind::Rgba8, None, true, false)], None));
        self.frame(cam, e, s);
        (self.scene, self.mid, self.view) = old;
        self.out.take().unwrap().into_colour()
    }
    /// Draws in the left or the right half of the window.
    pub fn frame_half(&mut self, right: bool, cam: &Camera, e: &Env, s: &Scene) {
        let w = self.size.0 / 2;
        let want = ((w as f32 * self.scale) as u32, (self.size.1 as f32 * self.scale) as u32);
        let (a, b) = self.half.take().filter(|h| (h.0.w, h.0.h) == want).unwrap_or_else(|| Self::targets(want.0, want.1));
        let whole = (std::mem::replace(&mut self.scene, a), std::mem::replace(&mut self.mid, b));
        self.pane = Some((if right { self.size.0 - w } else { 0 }, w));
        self.frame(cam, e, s);
        self.pane = None;
        let (a, b) = (std::mem::replace(&mut self.scene, whole.0), std::mem::replace(&mut self.mid, whole.1));
        self.half = Some((a, b));
    }
    fn light(p: &Program, e: &Env, eye: Vec3) {
        p.bind().float("uTime", e.time).float("uNight", e.night).float("uMoon", if e.moon {1.} else {0.}).vec3("uSun", e.sun).vec3("uSunCol", e.sun_col);
        p.vec3("uSkyTop", e.top).vec3("uSkyLow", e.low).vec3("uShade", e.shade).vec3("uEye", eye).float("uFog", e.fog).float("uCloud", e.cloud).float("uBolt", e.flash).vec4("uCutA", e.cut[0]).vec4("uCutB", e.cut[1]).vec4("uShow", e.show);
    }
    /// The light for one of the programs that draw solid things.
    fn lit_by(&self, p: &Program, e: &Env, glow: usize) {
        Self::light(p, e, self.eye.get());
        p.float("uWet", e.wet).float("uRain", e.rain).float("uDusk", e.dusk).float("uSea", e.sea);
        let g = &self.glow[glow];
        p.vec4s("uLamp", &g.lit).vec4s("uRoom", &g.rooms).vec2("uGlowAt", g.at[0], g.at[1]).int("uGlow", 2);
        if let Some(t) = &g.map {
            t.bind(2);
        }
    }
    /// Everything that casts a shadow or has a colour, drawn with one of two sets of programs.
    fn solid(&self, s: &Scene, prog: [&Program; 3], view: &Mat4, e: &Env, shadow: bool) {
        let pl = planes(view);
        let mut previous = None;
        let mut sided = |two: bool| {
            if previous != Some(two) {
                if two { gl::disable(gl::CULL) } else { gl::enable(gl::CULL) }
                previous = Some(two);
            }
        };
        let [fixed, figure, crowd] = prog;
        fixed.bind().mat("uView", view);
        let mut put = |f: &Fixed| {
            sided(f.two_sided || shadow);
            fixed.mat("uModel", &f.model);
            if !shadow {
                fixed.vec4("uFlash", f.flash);
            }
            self.count.set(self.count.get() + f.mesh.count / 3);
            f.mesh.draw();
        };
        let extra = if shadow { s.casters.as_slice() } else { &[] };
        let all = |f: &&Fixed| (!shadow || f.shadow) && seen(&pl, f.centre, f.radius);
        let door = s.doorway.as_ref().filter(|_| !shadow);
        if let Some(d) = door {
            // which pixels are seen through the door: 1 keeps the others, 2 keeps those, 0 keeps all
            let (world, living) = s.fixed.split_at(s.world.min(s.fixed.len()));
            self.lit_by(fixed, &d.outer, 1);
            fixed.vec3("uDoor", d.at).vec3("uInward", if d.inside { d.dir * -1.0 } else { d.dir }).float("uThreshold", if d.inside { 2.0 } else { 1.0 });
            world.iter().filter(all).for_each(&mut put);
            self.lit_by(fixed, &d.within, 2);
            fixed.float("uThreshold", if d.inside { 0.0 } else { 2.0 }).vec2("uSpun", d.spun.cos(), d.spun.sin());
            s.beyond.iter().filter(all).for_each(&mut put);
            self.lit_by(fixed, e, 0);
            fixed.float("uThreshold", 0.0).vec2("uSpun", 0.0, 0.0);
            living.iter().filter(all).for_each(&mut put);
        } else {
            s.fixed.iter().chain(extra).filter(all).for_each(&mut put);
        }
        gl::disable(gl::CULL);
        figure.bind().mat("uView", view).vec2("uWind", e.wind[0], e.wind[1])
            .float("uClock", e.time).float("uHair", self.graphics.hair as f32);
        for f in s.figures.iter().filter(|f| f.only.is_none_or(|o| (o == Seen::Shadow) == shadow) && seen(&pl, f.centre, f.radius) && (!shadow || (f.centre - s.focus).flat() < self.graphics.shadow_reach() * 0.52)) {
            figure.mats("uBones", &f.bones);
            figure.vec4s("uContact", &f.contact);
            figure.vec4("uJaw", f.speech.map_or([0.0; 4], |s| s.jaw)).float("uBeard", f.speech.is_some_and(|s| s.beard) as u8 as f32);
            if !shadow {
                figure.vec4("uFlash", f.flash).vec4("uMood", f.mood).vec4("uEyes", f.eyes).vec2("uGaze", f.gaze[0], f.gaze[1]);
                let s = f.speech.unwrap_or(Speech { open: 0.0, wide: 1.0, mouth: [0.0, 1.0, 1.0], cell: [0.0; 2], jaw: [0.0; 4], beard: false });
                figure.vec4("uMouth", [s.mouth[0], s.mouth[1], s.mouth[2], 0.0]).vec3("uLips", v3(s.open, s.wide, f.speech.is_some() as u8 as f32)).vec2("uSpoken", s.cell[0], s.cell[1]);
                if let Some(t) = f.face {
                    t.bind(1);
                }
            }
            let mesh = if shadow { f.shadow_mesh.unwrap_or(f.mesh) } else { f.mesh };
            self.count.set(self.count.get() + mesh.count / 3);
            mesh.draw();
        }
        if let Some(d) = door {
            self.lit_by(crowd, &d.outer, 1);
        }
        crowd.bind().mat("uView", view).vec2("uWind", e.wind[0], e.wind[1]).float("uClock", e.time).vec4("uPush", e.push);
        if !shadow {
            crowd.vec4("uFlash", [0.0; 4]);
        }
        // Filter separately for each eye and the light. An off-screen tree
        // can still cast a visible shadow, or be visible to player two.
        let mut visible = self.visible.borrow_mut();
        let hidden = |c: Vec3, r: f32| !shadow && s.veil.as_ref().is_some_and(|v| v.hides(c, r));
        let eye = self.eye.get();
        for c in s.crowds.iter().filter(|c| !shadow || c.shadow) {
            visible.clear();
            let [from, to] = c.apart;
            let apart = |i: &Inst| shadow || (from..to).contains(&(i.pos - eye).flat());
            if c.clusters.is_empty() {
                visible.extend(c.instances.iter().copied().filter(|i| {
                    let (centre, r) = (i.pos + Vec3::Y * (c.height * i.scale), c.radius * i.scale);
                    apart(i) && seen(&pl, centre, r) && !hidden(centre, r)
                }));
                // the nearest first, so that less is painted over
                if !shadow {
                    visible.sort_unstable_by_key(|i| ((i.pos - eye).flat() * 4.0) as u32);
                }
            } else {
                let mut parts: Vec<(u32, &Cluster)> = c.clusters.iter().filter(|p| seen(&pl, p.centre, p.radius) && !hidden(p.centre, p.radius)).map(|p| (((p.centre - eye).flat() * 4.0) as u32, p)).collect();
                parts.sort_unstable_by_key(|p| p.0);
                for (_, p) in parts {
                    visible.extend(c.instances[p.range.clone()].iter().copied().filter(|i| apart(i) && seen(&pl, i.pos + Vec3::Y * (c.height * i.scale), c.radius * i.scale)));
                }
            }
            if !visible.is_empty() {
                let mesh = c.caster.filter(|_| shadow).unwrap_or(c.mesh);
                mesh.fill_instances(&visible);
                self.count.set(self.count.get() + mesh.count / 3 * visible.len());
                mesh.draw_many(visible.len());
            }
        }
        gl::enable(gl::CULL);
        if !shadow && !s.land.is_empty() {
            fixed.bind();
            if let Some(d) = door {
                self.lit_by(fixed, &d.outer, 1);
                fixed.float("uThreshold", if d.inside { 2.0 } else { 1.0 });
            }
            fixed.mat("uModel", &Mat4::ID).vec4("uFlash", [0.0; 4]);
            for f in s.land.iter().filter(|f| seen(&pl, f.centre, f.radius)) {
                self.count.set(self.count.get() + f.mesh.count / 3);
                f.mesh.draw();
            }
            if door.is_some() {
                self.lit_by(fixed, e, 0);
                fixed.float("uThreshold", 0.0);
            }
        }
    }
    pub fn frame(&mut self, cam: &Camera, e: &Env, s: &Scene) {
        self.count.set(0);
        let (w, h) = (self.scene.w, self.scene.h);
        let view = Mat4::perspective(cam.fov, w as f32 / h as f32, NEAR, FAR) * Mat4::look(cam.eye, cam.to);
        self.view = view;
        let reach = self.graphics.shadow_reach();
        self.eye.set(cam.eye);
        // out in the open there may be another light than where one stands
        let open = s.doorway.as_ref().map_or(e, |d| &d.outer);
        let sv = shadow_view(open.sun, s.focus, self.shadow.w, reach);
        gl::enable(gl::DEPTH_TEST);
        gl::depth_mask(1);
        gl::disable(gl::BLEND);
        let gfx = self.graphics;
        let shadows = if self.out.is_some() { 0 } else { gfx.shadows };
        if shadows != 0 {
            self.shadow.bind();
            gl::clear(0x100);
            gl::enable(gl::OFFSET);
            gl::polygon_offset(1.6, 2.5);
            self.dark[1].bind().float("uSurfaces", gfx.surfaces as f32);
            self.solid(s, [&self.dark[0], &self.dark[1], &self.dark[2]], &sv, e, true);
            gl::disable(gl::OFFSET);

        }
        self.glow[0].lay(cam, e);
        if let Some(d) = &s.doorway {
            self.glow[1].lay(cam, &d.outer);
            self.glow[2].lay(cam, &d.within);
        }
        self.scene.bind();
        gl::clear_color(0.0, 0.0, 0.0, 0.0);
        gl::clear(0x4100);
        self.shadow.depth.as_ref().unwrap().bind(0);
        for p in [&self.fixed, &self.figure, &self.crowd] {
            self.lit_by(p, e, 0);
            // points of a shadow that are larger than usual need more room before they fall on what throws them
            p.float("uShadows", shadows as f32).float("uGrain", (2. * reach / self.shadow.w as f32 / 0.0755).clamp(1., 2.5));
            p.float("uMirror", if gfx.mirrors > 2 { 1. } else { 0. });
            if std::ptr::eq(p, &self.figure) {
                p.float("uSurfaces", gfx.surfaces as f32);
            }
            p.int("uShadow", 0).int("uFace", 1).mat("uShadowMat", &sv);
        }
        self.solid(s, [&self.fixed, &self.figure, &self.crowd], &view, e, false);

        gl::disable(gl::CULL);
        gl::depth_mask(0);
        Self::light(&self.sky, open, cam.eye);
        self.sky.mat("uInv", &view.inverse());
        self.full();
        gl::enable(gl::BLEND);
        // the opacity left behind tells how much ink still shows through
        gl::blend_separate(0x0302, 0x0303, 0, 0x0303);
        gl::color_mask_i(1, 0, 0, 0, 0);
        if !s.water.is_empty() {
            Self::light(&self.water, open, cam.eye);
            self.water.float("uWater", gfx.water as f32).float("uRain", open.rain).vec4s("uWaves", &open.waves).vec4s("uWakes", &open.wakes).mat("uView", &view).mat("uModel", &Mat4::ID);
            let pl = planes(&view);
            for (mesh, centre, radius) in &s.water {
                if seen(&pl, *centre, *radius) { mesh.draw(); }
            }
        }
        if !s.glass.is_empty() {
            self.fixed.bind().float("uGlass", 0.85).vec4("uFlash", [0.0; 4]);
            for g in &s.glass {
                self.fixed.mat("uModel", &g.model);
                g.mesh.draw();
            }
            self.fixed.float("uGlass", 0.0);
        }
        if !s.marks.1.is_empty() {
            self.marks.refill(&s.marks.0, Some(&s.marks.1));
            Self::light(&self.mark, e, cam.eye);
            self.rune.bind(1);
            self.mark.mat("uView", &view).int("uRune", 1);
            self.marks.draw();
        }
        if !s.sprites.is_empty() {
            let f = (cam.to - cam.eye).norm();
            let right = f.cross(Vec3::Y).norm();
            self.sprite.bind().vec2("uWind", e.wind[0], e.wind[1]).float("uParticles", gfx.particles as f32).mat("uView", &view).vec3("uRight", right).vec3("uUp", right.cross(f));
            self.quad.fill_instances(&s.sprites);
            self.quad.draw_many(s.sprites.len());
        }
        gl::color_mask_i(1, 1, 1, 1, 1);
        gl::disable(gl::BLEND);
        gl::disable(gl::DEPTH_TEST);

        self.mid.bind();
        self.scene.colour[0].bind(0);
        self.scene.colour[1].bind(1);
        self.scene.depth.as_ref().unwrap().bind(2);
        self.post.bind().int("uCol", 0).int("uNorm", 1).int("uDepth", 2).vec2("uPx", 1.0 / w as f32, 1.0 / h as f32);
        let (sx, sy, front) = view.project(cam.eye + e.sun * 100.);
        let shafts = if gfx.shafts > 0 && self.out.is_none() && front > 0. && sx.abs() < 1. && sy.abs() < 1. {
            let fade = 1. - ease(0.75, 1., sx.abs().max(sy.abs()));
            [sx * 0.5 + 0.5, sy * 0.5 + 0.5, fade * (1. - e.night) * (1. - e.cloud) * if gfx.shafts > 1 { 2. } else { 1. }, 0.]
        } else { [0.; 4] };
        self.post.mat("uView", &view).mat("uInvView", &view.inverse()).vec3("uEye", cam.eye)
            .float("uReflection", 3. + gfx.mirrors as f32).float("uWet", e.wet).vec3("uSun", e.sun)
            .float("uContactRays", gfx.contact as f32)
            .float("uDay", (1. - e.night) * (1. - e.cloud))
            .float("uBloom", gfx.bloom as f32);
        let picture = if self.out.is_some() { Picture::default() } else { self.picture };
        self.post.vec4("uShafts", shafts).vec3("uSunCol", e.sun_col).float("uVignette", picture.vignette);
        self.post.float("uPreview", if s.preview { 1.0 } else { 0.0 }).float("uAO", gfx.occlusion as f32).float("uNear", NEAR).float("uFar", FAR).float("uInk", e.ink * (h as f32 / 1000.0).max(0.8)).float("uHurt", e.hurt).float("uSpeed", e.speed).float("uDim", e.dim).float("uTime", e.time);
        self.full();
        match &self.out {
            Some(t) => t.bind(),
            None => match self.pane {
                Some((x, w)) => gl::screen_part(x, w, self.size.1),
                None => gl::screen(self.size.0, self.size.1),
            },
        }
        self.mid.colour[0].bind(0);
        self.smooth.bind().vec4("uGrade", picture.grade()).float("uAA", gfx.aa as f32).int("uCol", 0).vec2("uPx", 1.0 / w as f32, 1.0 / h as f32);
        self.full();
    }
    /// Whatever is drawn next goes straight to the window.
    pub fn canvas(&self, w: u32, h: u32) {
        gl::screen(w, h);
    }
    pub fn clear(&self) {
        gl::screen(self.size.0, self.size.1);
        gl::clear_color(0.0, 0.0, 0.0, 1.0);
        gl::clear(0x4100);
    }
    fn full(&self) {
        self.empty.draw();
    }
}
