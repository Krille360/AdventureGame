//! Someone in the world: a body, clothes, a face, and everything that moves on them.

use super::anim::*;
use super::body::*;
use super::cloth::*;
use super::face::{self, Paint};
use super::figure::*;
use super::hair::{self, Style};
use super::outfit::*;
use super::rig::*;
use crate::world::map::Beside;
use ink::render::*;
use ink::*;
use std::rc::Rc;

/// Everything needed to make someone.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    pub build: Build,
    pub skin: Rgb,
    pub hair: Rgb,
    pub iris: Rgb,
    pub style: Style,
    /// How far down over the forehead the hair hangs: 0 high up, 0.5 the way it is cut, 1 over the brows and the eyelids.
    pub fringe: f32,
    pub outfit: Outfit,
    pub main: Rgb,
    pub second: Rgb,
    pub tall: f32,
    pub lips: f32,
    pub eyes: f32,
    pub tilt: f32,
    pub brows: f32,
    pub mouth: f32,
    pub seed: u32,
    pub extra: Extra,
    pub wear: Wear,
}
/// What some have besides a body: ears of an animal, horns, a crown or a helmet.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Extra {
    /// Cat, wolf, fox, hare, bear, lion.
    pub kin: u8,
    pub horns: f32,
    pub crown: bool,
    pub helm: bool,
    /// A number from `hair::BEARDS`.
    pub beard: u8,
    pub glasses: bool,
    pub scar: bool,
    pub makeup: bool,
    /// The whole head of an animal instead of only its ears.
    pub full: bool,
    pub shaved: bool,
    pub fur: Rgb,
    pub wings: f32,
    pub horn: Rgb,
    /// Lines that glow in the skin of a demon. Black for none.
    pub mark: Rgb,
}
/// No outer garment in the top or bottom slot. Existing piece IDs stay stable.
pub const BASE: u8 = u8::MAX;

/// Which clothes somebody has chosen, piece by piece, for those who do not wear what their class does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Wear {
    /// 0 the clothes of the class, 1 an adventurer's regalia, 2 one's own wardrobe.
    pub own: u8,
    pub top: u8,
    pub jacket: u8,
    pub bottom: u8,
    pub legs: u8,
    pub shoes: u8,
    /// How much skin it shows, 0 to 3.
    pub show: u8,
    pub accent: Rgb,
    pub leg: Rgb,
    pub shoe: Rgb,
    pub cape_cut: u8,
    pub scarf_cut: u8,
    pub jacket_colour: Option<Rgb>,
    pub cape: Option<Rgb>,
    pub scarf: Option<Rgb>,
    pub hat: bool,
    /// How good the armour is. Shows in metal and trim.
    pub tier: u8,
    /// Set for those who wear a cape or not by choice, unset for people whose clothes decide.
    pub chosen: bool,
    /// How the bust is held: 0 as the clothes are sewn, otherwise a place in `HOLDS`.
    pub hold: u8,
    /// Independently equipped foundation pieces.
    pub bra: bool,
    pub briefs: bool,
    /// Independently chosen foundation cuts, upper then lower.
    pub lingerie: [u8; 2],
    /// The straps that what is carried on the back hangs in: 1 over the left shoulder, 2 over the right one, 3 both. It
    /// comes with the class and is nothing one chooses.
    pub slung: u8,
}
impl Extra {
    pub fn tail(&self) -> bool {
        self.kin > 0
    }
}
impl Default for Wear {
    fn default() -> Self {
        Wear { own: 0, jacket: 0, top: 2, bottom: 0, legs: 1, shoes: 0, show: 1, accent: hex(0x7c2f38), leg: hex(0x2a2434), shoe: hex(0x6d4634), cape_cut: 0, scarf_cut: 0, jacket_colour: None, cape: None, scarf: None, hat: false, tier: 0, chosen: false, hold: 0, bra: false, briefs: false, slung: 0, lingerie: [0; 2] }
    }
}
impl Default for Extra {
    fn default() -> Self {
        Extra { kin: 0, horns: 0.0, crown: false, helm: false, beard: 0, glasses: false, scar: false, makeup: false, full: false, shaved: false, fur: hex(0x8a8790), wings: 0.0, horn: hex(0x2a1f28), mark: hex(0) }
    }
}
impl Default for Look {
    fn default() -> Self {
        Look {
            build: Build::default(),
            skin: hex(0xefcab2),
            hair: hex(0x7a4a2c),
            iris: hex(0x3f7fc0),
            style: Style::Long,
            fringe: 0.5,
            outfit: Outfit::Traveller,
            main: hex(0x2f4f86),
            second: hex(0x7c4a34),
            tall: 0.5,
            lips: 0.35,
            eyes: 0.5,
            tilt: 0.5,
            brows: 0.5,
            mouth: 0.5,
            seed: 5,
            extra: Extra::default(),
            wear: Wear::default(),
        }
    }
}
impl Look {
    /// Someone with the whole head of an animal has fur all over.
    pub fn whole(mut self) -> Look {
        self.build.stature = self.effective_height() - 0.5;
        if self.build.race == Race::Dwarf {
            self.build.wide = 0.48 + 0.52 * self.build.wide;
            self.build.muscle = 0.50 + 0.50 * self.build.muscle;
            self.build.waist = 0.32 + 0.68 * self.build.waist;
            self.build.jaw = 0.38 + 0.62 * self.build.jaw;
        }
        if self.extra.full && self.extra.kin > 0 {
            self.build.muzzle = true;
            if !self.extra.shaved { self.skin = self.extra.fur; }
        } else {
            // fair skin is drawn a little paler and rosier than its swatch, and the more so the fairer it is
            self.skin = self.skin.mix(hex(0xfff0ea), 0.26 * ease(0.60, 0.90, self.skin.2 as f32 / 255.0));
        }
        let (hold, edge) = super::outfit::hold(&self);
        // whoever wants it another way than the clothes do gets it, but then no edge is pressed into it
        (self.build.hold, self.build.edge) = match HOLDS.get(self.wear.hold as usize) {
            Some(h) if self.wear.hold > 0 => (*h, edge && *h != Hold::Flat),
            _ => (hold, edge),
        };
        self
    }
    /// Which beard there is to see: none on a woman, and none on the snout of an animal.
    pub fn bearded(&self) -> u8 {
        if self.build.female || self.build.muzzle || self.extra.full && self.extra.kin > 0 { 0 } else { self.extra.beard }
    }
    /// How the bust is held in what is worn now.
    pub fn held(&self) -> Hold {
        self.whole().build.hold
    }
    fn effective_height(&self) -> f32 {
        if self.build.race == Race::Dwarf { 0.08 + 0.52 * self.tall.clamp(0., 1.) } else { self.tall }
    }
    // The middle half of the slider covers the usual range. The ends
    // remain available for unusually short and tall characters.
    fn height_metres(&self) -> f32 {
        let t = self.effective_height().clamp(0., 1.) - 0.5;
        let human = if self.build.female { 1.665 + t * 0.34 } else { 1.78 + t * 0.40 };
        human * match self.build.race {
            Race::Orc => 1.10,
            Race::Goblin => 0.64,
            Race::Dwarf => 0.72,
            _ => 1.0,
        }
    }
    pub fn height_cm(&self) -> u32 {
        (100. * self.height_metres()).round() as u32
    }
    /// Ratio to a standard adult of the same sex for stride and camera placement.
    pub fn stature_ratio(&self) -> f32 {
        self.height_metres() / if self.build.female { 1.665 } else { 1.78 }
    }
    fn leg_adjustment(&self) -> f32 {
        (self.effective_height() - 0.5) * 0.15 - if self.build.race == Race::Dwarf { 0.095 } else { 0. }
    }
    pub fn scale(&self) -> f32 {
        // Match Body::face's crown, excluding hair, ears and horns.
        let (head, offset) = if self.build.female { (1.560, 0.084) } else { (1.648, 0.095) };
        let crown = head + self.leg_adjustment() + (offset + 0.1235) * self.build.head_scale();
        self.height_metres() / crown
    }
}
/// The parts that take time to make and that several people can share.
pub struct Cast {
    pub look: Look,
    /// The look somebody asked for, before it was made whole: the one to find this figure by.
    pub asked: Look,
    pub belt: Vec3,
    /// How far back the clothes reach, between the shoulder blades and at the waist.
    pub spine: [f32; 2],
    pub tail_root: Vec3,
    pub body: Body,
    pub rig: Rig,
    pub mesh: Rc<gl::Mesh>,
    medium: Option<Rc<gl::Mesh>>,
    /// For across the street, where a point of the screen is a centimetre.
    small: Rc<gl::Mesh>,
    /// The same figure with far fewer corners, for a distance.
    pub low: Rc<gl::Mesh>,
    pub face: Rc<gl::Texture>,
    /// Where the eyes are in that picture.
    eyes: [f32; 4],
    /// Where the mouth is in the same picture, and on the skull: see `ink::render::Speech`.
    mouth: [f32; 3],
    jaw: [f32; 4],
    /// Made in a hurry, and only shown until there is a better one.
    pub hurried: bool,
    /// Horns, ears, tails and hats, each on its bone.
    pub worn: Rc<Vec<(usize, gl::Mesh)>>,
    strands: Vec<Vec<Vec3>>,
    /// The loose clothes as they were cut. Everybody who looks like this gets their own of the same kind.
    drapes: Vec<Drape>,
}
/// Made away from the graphics card, so that it can be done in the background.
pub struct Draft {
    pub look: Look,
    /// The look somebody asked for, before it was made whole: the one to find this figure by.
    pub asked: Look,
    hurry: bool,
    model: Model,
    medium: Option<Model>,
    small: Model,
    low: Model,
    strands: Vec<Vec<Vec3>>,
    /// The loose clothes as they were cut. Everybody who looks like this gets their own of the same kind.
    drapes: Vec<Drape>,
}
/// Where the mouth is on somebody who stands still, and how far their jaw hangs when it is wide open.
fn jaw(l: &Look, b: &Body) -> [f32; 4] {
    [b.skull.y + (0.5 - l.paint().mouth_in()[0]) * 0.17 * b.big, b.skull.z, b.big, 0.0068]
}
/// Somebody who has been made, and what they were carved into: the next one takes over whatever has stayed the same.
pub struct Kept {
    look: Look,
    fine: f32,
    pieces: Pieces,
}
/// How to go about making a figure.
pub struct Making<'a> {
    /// How many work at it at once.
    pub hands: usize,
    /// Only to have something to show until there is a better one.
    pub hurry: bool,
    pub kept: Option<&'a Kept>,
    /// Whether nobody wants it any longer.
    pub stop: &'a (dyn Fn() -> bool + Sync),
}
impl Making<'_> {
    pub fn alone() -> Self {
        Making { hands: 1, hurry: false, kept: None, stop: &|| false }
    }
}
impl Look {
    /// The same figure as far as the shape of body and clothes goes: whatever only gives them their colours, is painted on
    /// the face or grows on the head is left out.
    fn carved(mut self) -> Look {
        let (none, d) = (hex(0), Look::default());
        (self.skin, self.hair, self.iris, self.main, self.second) = (none, none, none, none, none);
        (self.style, self.fringe, self.extra.beard, self.extra.shaved) = (d.style, d.fringe, 0, false);
        (self.extra.fur, self.extra.horn, self.extra.mark) = (none, none, none);
        (self.wear.accent, self.wear.leg, self.wear.shoe) = (none, none, none);
        self.wear.jacket_colour = None;
        (self.wear.cape, self.wear.scarf) = (self.wear.cape.map(|_| none), self.wear.scarf.map(|_| none));
        self.flesh()
    }
    /// The same figure but for what is painted on the face and nowhere else.
    pub fn flesh(mut self) -> Look {
        let d = Look::default();
        self.iris = hex(0);
        (self.lips, self.eyes, self.tilt, self.brows, self.mouth) = (d.lips, d.eyes, d.tilt, d.brows, d.mouth);
        (self.extra.scar, self.extra.makeup) = (false, false);
        self
    }
    /// With the face everybody has.
    fn faceless(mut self) -> Look {
        let (b, d) = (&mut self.build, Build::default());
        b.ear_length = d.ear_length;
        (b.jaw, b.cheeks, b.nose, b.nose_y, b.ears) = (d.jaw, d.cheeks, d.nose, d.nose_y, d.ears);
        (b.chin, b.point, b.width, b.gap, b.eye_y, b.mouth_y) = (d.chin, d.point, d.width, d.gap, d.eye_y, d.mouth_y);
        self
    }
    pub fn paint(&self) -> Paint {
        let l = self;
        let body = Body::new(l.build);
        Paint { female: l.build.female, race: l.build.race, skin: l.skin, iris: l.iris, brow: l.hair, lips: l.lips, eyes: l.eyes, tilt: l.tilt, brows: l.brows, mouth: l.mouth, scar: l.extra.scar, makeup: l.extra.makeup, mark: l.extra.mark, gap: (l.build.gap - 0.5) * 6.0 + (body.girth() - 1.0) * 30.0, eye_y: (l.build.eye_y - 0.5) * 8.0, mouth_y: (l.build.mouth_y - 0.5) * 13.0 - (l.build.chin - 0.5) * 5.6, nose_y: (l.build.nose_and_mouth().0 - Build { nose_y: 0.5, ..l.build }.nose_and_mouth().0) * 1000.0, muzzle: l.build.muzzle, beard: l.bearded() }
    }
}
impl Kept {
    #[cfg(test)]
    fn taken_over(&self, from: &Kept) -> usize {
        self.pieces.shared(&from.pieces)
    }
    /// Whether somebody can be made from this without carving anything.
    pub fn is_enough_for(&self, whole: &Look, fine: f32) -> bool {
        self.fine == fine && self.look.carved() == whole.carved()
    }
}
impl Draft {
    /// The figure as it is drawn close by and from farther and farther off.
    #[cfg(test)]
    pub(super) fn drawn(&self) -> Vec<&Model> {
        [Some(&self.model), self.medium.as_ref(), Some(&self.small), Some(&self.low)].into_iter().flatten().collect()
    }
    pub fn new(look: Look, fine: f32) -> Draft {
        Draft::make(look, fine, &Making::alone()).unwrap().0
    }
    /// Makes somebody, unless they are no longer wanted before they are done.
    pub fn make(look: Look, fine: f32, how: &Making) -> Option<(Draft, Kept)> {
        let asked = look;
        let look = look.whole();
        let time = std::time::Instant::now();
        let body = Body::new(look.build);
        let skin = Skin { fur: look.extra.kin > 0 && look.extra.full && !look.extra.shaved, colour: look.skin, warm: look.skin.mix(hex(0xe06a58), lerp(0.16, 0.42, face::fairness(look.skin))), beard: (look.bearded(), look.skin.mix(look.hair.mix(hex(0x2a1a28), 0.45), 0.80)) };
        let d = garments(&body, &look);
        let old = how.kept.filter(|k| k.fine == fine).map(|k| {
            let was = Body::new(k.look.build);
            let wear = garments(&was, &k.look);
            (k, was, wear)
        });
        let before = old.as_ref().map(|(k, was, wear)| {
            let (then, now) = (k.look.carved(), look.carved());
            let naked = |l: Look| Look { build: l.build, ..Look::default() };
            Before {
                body: was, wear, pieces: &k.pieces,
                built: then.build == now.build,
                but_face: naked(then).faceless() == naked(now).faceless(),
                dressed: Look { build: now.build, ..then } == now && wear.len() == d.len(),
            }
        });
        let pieces = carved(&body, &d, &Carving { fine, hurry: how.hurry, hands: how.hands, before, stop: how.stop });
        if (how.stop)() {
            return None;
        }
        let mut model = sculpt(&body, &skin, &d, &pieces, how.hands);
        super::ears::add(&mut model, &body, &look, skin.warm);
        super::finery::sew(&mut model, &body, &look, fine);
        if look.wear.own == 2 && matches!(look.wear.shoes, 3 | 6 | 9) {
            // Raise the lining, foot and upper together. The toe stays planted.
            let lift = if look.wear.shoes == 3 { 0.058 } else { 0.078 };
            for v in &mut model.verts {
                let p = &mut v.v.pos;
                if p.y < 0.32 {
                    p.y += lift * ease(0.115, -0.024, p.z) * ease(0.32, 0.105, p.y);
                }
            }
            for (sign, bone) in [(1., FOOT_L), (-1., FOOT_R)] {
                let mut heel = ink::mesh::Builder::new();
                let base = v3(sign*body.foot_x(), 0., -0.043);
                let shade = look.wear.shoe.lit(0.52);
                heel.lathe(base, &[(0.,0.), (0.014,0.), (0.013,0.008), (0.009,lift*0.46),
                    (0.018,lift*0.84), (0.028,lift+0.006), (0.,lift+0.009)], 12, shade, ink::mesh::mat::WOOD);
                let start = model.verts.len() as u32;
                model.idx.extend(heel.idx.into_iter().map(|j| start+j));
                model.verts.extend(heel.verts.into_iter().map(|v| ink::mesh::SkinVert {
                    v, bones:[bone as u8;4], weights:[255,0,0,0], uv:[-9.;2]
                }));
            }
        }
        // under a skirt the legs are a finger slimmer than they look, so that no step brings skin through the cloth
        let hip = body.at.hip.y;
        let drapes = dress(&body, &look).drapes;
        for skirt in drapes.iter().filter_map(|d| d.cover()) {
            for v in &mut model.verts {
                if !matches!(v.bones[0] as usize, HIPS | LEG_L | LEG_R | SHIN_L | SHIN_R | SEAT_L | SEAT_R) {
                    continue;
                }
                if let Some(t) = skirt.over(v.v.pos - Vec3::Y * hip) {
                    let n = v3(v.v.normal[0] as f32, 0., v.v.normal[2] as f32) * (1.0 / 127.0);
                    v.v.pos -= n * (0.017 * ease(0.02, 0.16, t) * ease(0.80, 0.45, t));
                }
            }
        }
        if std::env::var("COUNT").is_ok() {
            eprintln!("without hair {} after {:?}", model.idx.len() / 3, time.elapsed());
        }
        let bald = model.verts.len();
        let chains = hair::grow(&mut model, &body, look.style, look.hair, look.seed, fine, look.extra.horns, look.extra.kin, look.fringe);
        if look.extra.helm {
            super::extras::tucked(&body, &mut model.verts[bald..]);
        }
        if look.bearded() > 0 {
            hair::beard(&mut model, &body, look.bearded(), look.hair, look.seed, fine);
        }
        if std::env::var("COUNT").is_ok() {
            eprintln!("fine {fine}: {} triangles after {:?}", model.idx.len() / 3, time.elapsed());
        }
        // Preserve the full sculpt at portrait distances. Only the densest
        // casts justify an extra buffer for normal third-person distances.
        let half = || (!how.hurry && model.idx.len() > 3 * 170_000).then(|| model.thin(0.0075));
        let (medium, small, low) = if how.hands == 1 { (half(), model.thin(0.014), model.thin(0.027)) } else {
            std::thread::scope(|t| {
                let m = t.spawn(|| {
                    ink::platform::give_way();
                    half()
                });
                let (small, low) = (model.thin(0.014), model.thin(0.027));
                (m.join().unwrap(), small, low)
            })
        };
        if std::env::var("COUNT").is_ok() {
            eprintln!("all after {:?}, {} triangles close by, {} across the street and {} from afar", time.elapsed(), medium.as_ref().map_or(0, |m: &Model| m.idx.len() / 3), small.idx.len() / 3, low.idx.len() / 3);
        }
        Some((Draft { look, asked, hurry: how.hurry, model, medium, small, low, strands: chains.points, drapes }, Kept { look, fine, pieces }))
    }
    /// Blender workbench with the game’s hair, face and attachments.
    pub fn scout(data: &[u8], sample: &Look, shape: [f32; 6], tunic: bool, belt: bool) -> std::io::Result<Self> {
        // Nose paint rides on the original UVs as the vertices move.
        let race = sample.build.race;
        let extra = Extra { kin: sample.extra.kin, wings: sample.extra.wings, horns: sample.extra.horns, ..Default::default() };
        let asked = Look { build: Build { female: sample.build.female, race, ears: sample.build.ears, ear_length: sample.build.ear_length,
            ribcage: sample.build.ribcage, waist: shape[1], hips: sample.build.hips,
            thigh_width: sample.build.thigh_width, calf_width: sample.build.calf_width, ..Default::default() }, extra, tall: sample.tall, style: sample.style, eyes: 0.09, brows: 0.35, mouth: 0.64, lips: 0.35 + 0.45 * shape[4], ..Default::default() };
        let look = asked.whole();
        let body = Body::new(look.build);
        let mut model = super::scout::load(data, &body, shape, tunic, belt)?;
        if extra.kin > 0 { super::ears::add(&mut model, &body, &look, look.skin); }
        let chains = hair::grow(&mut model, &body, look.style, look.hair, look.seed, 1.0, extra.horns, extra.kin, look.fringe);
        let (small, low) = (model.thin(0.014), model.thin(0.027));
        Ok(Self { asked, look, model, medium: None, small, low, hurry: false, strands: chains.points, drapes: Vec::new() })
    }
    pub fn finish(self, face_px: usize) -> Cast {
        let pixels = face::pixels(&self.look.paint(), face_px, 1);
        self.upload(&pixels, face_px)
    }
    /// Somebody who can move and is never seen: bones without a body.
    pub fn bare(look: Look) -> Cast {
        let nothing = || Model { verts: Vec::new(), idx: Vec::new() };
        let whole = look.whole();
        let mut c = Draft { look: whole, asked: look, hurry: false, model: nothing(), medium: None, small: nothing(), low: nothing(), strands: Vec::new(), drapes: Vec::new() }.upload(&[], 0);
        c.worn = Rc::default();
        c
    }
    pub fn upload(self, pixels: &[u8], face_px: usize) -> Cast {
        self.upload_with(Rc::new(face::upload(pixels, face_px)))
    }
    /// With a face that somebody else has as well.
    pub fn upload_with(self, face: Rc<gl::Texture>) -> Cast {
        let body = Body::new(self.look.build);
        let rig = Rig::new(body.at);
        let l = &self.look;
        let y = body.at.hip.y + 0.075;
        let belt = v3(body.ring(y, PI * 0.5, 0.012).x, 1.0, body.ring(y, 0.0, 0.014).z.max(-body.ring(y, PI, 0.014).z));
        let spine = [body.at.chest + 0.07, body.at.hip.y + 0.16].map(|y| body.ring(y, PI, 0.022).z);
        Cast { belt, spine, tail_root: super::extras::tail_root(&body), worn: Rc::new(super::extras::worn(&body, l)), mesh: Rc::new(self.model.upload()), medium: self.medium.map(|m| Rc::new(m.upload())), small: Rc::new(self.small.upload()), low: Rc::new(self.low.upload()), face, eyes: self.look.paint().eyes_in(), mouth: self.look.paint().mouth_in(), jaw: jaw(&self.look, &body), hurried: self.hurry, body, rig, strands: self.strands, drapes: self.drapes, look: self.look, asked: self.asked }
    }
}
impl Cast {
    /// The same figure with something else painted on the face.
    pub fn repainted(&self, asked: Look, face: Rc<gl::Texture>) -> Cast {
        let look = asked.whole();
        let body = Body::new(look.build);
        let jaw = jaw(&asked.whole(), &body);
        Cast { look, asked, belt: self.belt, spine: self.spine, tail_root: self.tail_root, rig: Rig::new(body.at), body, mesh: self.mesh.clone(), medium: self.medium.clone(), small: self.small.clone(), low: self.low.clone(), face, eyes: asked.whole().paint().eyes_in(), mouth: asked.whole().paint().mouth_in(), jaw, hurried: self.hurried, worn: self.worn.clone(), strands: self.strands.clone(), drapes: self.drapes.iter().map(|d| d.twin()).collect() }
    }
}
fn garments(b: &Body, l: &Look) -> Vec<Garment> {
    dress_only(b, l)
}

/// A damped spring in world space driven by changes in the anchor velocity.
/// Uniform travel produces no drift. Distances are in unscaled model metres.
#[derive(Clone, Copy, Default)]
struct Spring {
    sample: Option<(Vec3, Option<Vec3>)>,
    offset: Vec3,
    speed: Vec3,
}
impl Spring {
    fn step(&mut self, anchor: Vec3, dt: f32, give: f32, size: f32) -> Vec3 {
        let Some((prev, last)) = self.sample else {
            self.sample = Some((anchor, None));
            return Vec3::ZERO;
        };
        let delta = anchor - prev;
        if !(0.0001..=0.1).contains(&dt) || delta.len() > 0.1 + 16.0 * dt {
            *self = Self { sample: Some((anchor, None)), ..Default::default() };
            return Vec3::ZERO;
        }
        let v = delta / dt;
        self.sample = Some((anchor, Some(v)));
        let Some(last) = last else { return Vec3::ZERO };
        let load = give * (0.25 + 0.75 * size);
        let omega = 34.0 - 13.0 * load;
        let limit = 0.022 * load;
        let accel = ((last - v) / dt).scale(v3(0.13, 0.44, 0.18)) * load;
        let force = accel * (18.0 / accel.len().max(18.0));
        let steps = (dt * 180.0).ceil() as usize;
        let h = dt / steps as f32;
        for _ in 0..steps {
            self.speed += (force - self.offset * (omega * omega) - self.speed * (1.14 * omega)) * h;
            self.offset += self.speed * h;
            if self.offset.len() > limit {
                let n = self.offset.norm();
                self.offset = n * limit;
                self.speed -= n * self.speed.dot(n).max(0.0);
            }
        }
        self.offset
    }
}

pub struct Person {
    pub cast: std::rc::Rc<Cast>,
    pub anim: Anim,
    pub pos: Vec3,
    pub yaw: f32,
    /// Extra turn of the whole body, for rolls and falls.
    pub m: [Mat4; LOOSE],
    afar: bool,
    /// Worked out down to the fingers even when nobody sees anything, for tests.
    pub whole: bool,
    /// Whoever is some way off has their clothes and hair moved thirty times a second: how long since it was done, and
    /// where their head was then.
    metres: f32,
    rest: f32,
    head: Mat4,
    /// A little longer for some, so that not all of them are done in the same picture.
    turn: f32,
    drapes: Vec<Drape>,
    springs: [Spring; 4],
    strands: Option<Strands>,
    loose: Vec<Mat4>,
    pub flash: [f32; 4],
    pub scale: f32,
    /// What is within an arm's length. Hands, elbows and blades are kept out of it.
    pub walls: Beside,
    /// How far the arms are turned aside just now, to clear the body and what stands beside it.
    aside: [Turns; 2],
    /// Which way the shaft of an umbrella points.
    mast: Vec3,
    armful: Mat4,
    /// How far the bow is up, from 0 to 1.
    held: f32,
    /// How much one has a staff the way one walks or waits with it, and how much of that is to be ready to fight.
    leans: [f32; 2],
}
const ARMS: [usize; 6] = [ARM_L, FORE_L, HAND_L, ARM_R, FORE_R, HAND_R];
/// Turns for the bones in `ARMS`.
type Turns = [Quat; 6];
/// What clears an obstacle comes and goes by degrees. A hand that is moved out of a wall in one go looks like a mistake.
fn soften(held: &mut Turns, before: &[Quat; LOOSE], pose: &mut [Quat; LOOSE], k: f32) {
    for (h, b) in held.iter_mut().zip(ARMS) {
        *h = h.slerp(pose[b] * before[b].inv(), k);
        pose[b] = *h * before[b];
    }
}
/// Analytic two-link reach in unscaled world space. Keep the elbow on the
/// selected side of the reach plane and solve the palm orientation last.
fn reach(pose:&mut [Quat;LOOSE], arm:usize, chest:Quat, lengths:[f32;2], target:Vec3, pole:Vec3, wrist:Quat, weight:f32) {
    let [a,b]=lengths;
    let axis=target.norm();
    let d=target.len().clamp((a-b).abs()+0.002,a+b-0.002);
    let along=(a*a+d*d-b*b)/(2.*d);
    let bend=(pole-axis*pole.dot(axis)).norm();
    let elbow=axis*along+bend*(a*a-along*along).max(0.).sqrt();
    let down=v3(0.,-1.,0.);
    let upper=Quat::between(down,chest.inv().rot(elbow.norm()));
    let fore=Quat::between(down,(chest*upper).inv().rot((axis*d-elbow).norm()));
    let hand=(chest*upper*fore).inv()*wrist;
    for (i,q) in [upper,fore,hand].into_iter().enumerate() {
        pose[arm+i]=pose[arm+i].slerp(q,weight);
    }
}
/// How a hand is turned that is closed around something: which way that points on the side of the thumb, and roughly where
/// the knuckles do.
fn fist(along: Vec3, knuckles: Vec3) -> Quat {
    let y = along.norm();
    let q = Quat::between(v3(0., 0., 1.), y);
    let (was, to) = (q.rot(v3(0., -1., 0.)), knuckles - y * knuckles.dot(y));
    Quat::axis(y, to.dot(y.cross(was)).atan2(to.dot(was))) * q
}
/// How a hand is turned that lies against something: which way its palm looks, and which way the fingers point.
fn palm(left: bool, looks: Vec3, fingers: Vec3) -> Quat {
    let y = fingers.norm() * -1.0;
    let n = (looks - y * looks.dot(y)).norm();
    let x = if left { n * -1.0 } else { n };
    let q = Quat::between(Vec3::Y, y);
    let was = q.rot(v3(1., 0., 0.));
    Quat::axis(y, x.dot(y.cross(was)).atan2(x.dot(was))) * q
}
/// Something with its Y and its Z that way round, as nearly as can be.
fn stood(at: Vec3, y: Vec3, z: Vec3) -> Mat4 {
    let y = y.norm();
    let q = Quat::between(Vec3::Y, y);
    let was = q.rot(v3(0., 0., 1.));
    let z = z - y * z.dot(y);
    Mat4::trs(at, Quat::axis(y, z.dot(y.cross(was)).atan2(z.dot(was))) * q, Vec3::ONE)
}
/// Where a hand goes on an instrument: the wrist and how it is turned.
type Touch = (Vec3, Quat);
impl Person {
    /// Where the lips are, seen from the head.
    fn lips(&self) -> Vec3 {
        let b = &self.cast.body;
        b.skull - v3(0., self.cast.rig.at.head, 0.) + v3(0., -0.062 + (b.b.mouth_y - 0.5) * 0.013 - if b.b.female { 0. } else { 0.005 }, if b.b.muzzle { 0.137 } else { 0.084 }) * b.big
    }
    /// The instrument somebody plays, in the world.
    pub fn instrument(&self) -> Mat4 {
        let Some(i) = self.anim.plays else { return self.hold(CHEST) };
        Mat4::trs(Vec3::ZERO, Quat::ID, Vec3::ONE * self.scale) * self.strung(i, &self.m)
    }
    /// The same, as large as everybody is before they are given their height. It hangs from the body, or from the lips, and
    /// the hands come to it.
    fn strung(&self, i: Plays, m: &[Mat4; LOOSE]) -> Mat4 {
        let body = &self.cast.body;
        let c = &m[CHEST];
        // how far out the clothes reach at a height above the hips
        let front = |y: f32| body.ring(self.cast.rig.at.hip.y + y, 0.0, 0.020).z.max(0.10);
        let up = self.cast.rig.at.chest - self.cast.rig.at.hip.y;
        match i {
            Plays::Lute => {
                // against the belly on the right, with the neck up to the left
                let low = -0.115;
                stood(c.point(v3(-0.070, low, front(up + low) + 0.098)), c.dir(v3(0.84, 0.46, 0.13)), c.dir(v3(-0.06, 0.20, 1.0)))
            }
            Plays::Harp => {
                // on the left hand, leaning against the breast, and turned a little so that one sees the strings
                let y = 0.035;
                let z = front(up + 0.10).max(front(up + 0.02)) + 0.135;
                stood(c.point(v3(0.045, y, z)), c.dir(v3(0.04, 0.98, -0.16)), c.dir(v3(0.42, 0.14, 1.0)))
            }
            Plays::Flute => {
                let h = &m[HEAD];
                stood(h.point(self.lips()) + h.dir(v3(0., 0., 0.006)), h.dir(v3(0., 0.80, -0.60)), h.dir(v3(0., -0.60, -0.80)))
            }
            Plays::Drum => {
                let y = 0.02;
                stood(c.point(v3(0.115, y, front(up + y) + 0.170)), c.dir(v3(-0.78, 0.10, 0.60)), c.dir(v3(0., 1., 0.)))
            }
        }
    }
    /// The left hand and the right one when they lie on oneself, whatever shape one has.
    fn rests(&self, h: Hands, m: &[Mat4; LOOSE]) -> [(Touch, Vec3); 2] {
        let (body, at) = (&self.cast.body, &self.cast.rig.at);
        let touch = |on: Vec3, spot: Vec3, q: Quat| (on - q.rot(spot), q);
        match h {
            Hands::OnHips => [1.0f32, -1.0].map(|s| {
                let left = s > 0.0;
                let y = at.hip.y + 0.095;
                let side = body.ring(y, PI * 0.5 * s, 0.014);
                let b = &m[HIPS];
                let q = palm(left, b.dir(v3(-s, 0.10, 0.15)), b.dir(v3(-0.20 * s, -0.42, 0.90)));
                (touch(b.point(v3(side.x, 0.095, side.z + 0.020)), v3(-s * 0.026, -0.070, 0.), q), v3(s, -0.25, -0.60))
            }),
            Hands::Crossed => {
                let c = &m[CHEST];
                let front = |y: f32| body.ring(at.chest + y, 0.0, 0.016).z.max(0.10);
                // the right arm lies over the left one. Whoever has a bosom crosses them below it
                let y = if body.b.female { -0.105 } else { -0.045 };
                let z = front(y).max(front(y - 0.04));
                let under = palm(true, c.dir(v3(-0.10, 0.10, -1.0)), c.dir(v3(-1.0, 0.16, -0.18)));
                let over = palm(false, c.dir(v3(-0.10, -0.10, -1.0)), c.dir(v3(1.0, 0.20, -0.30)));
                [(touch(c.point(v3(-0.115, y - 0.022, z + 0.022)), v3(-0.020, -0.050, 0.), under), v3(0.9, -1.0, 0.10)),
                    (touch(c.point(v3(0.135, y + 0.026, z + 0.066)), v3(0.020, -0.050, 0.), over), v3(-0.9, -1.0, 0.10))]
            }
        }
    }
    /// The left hand and the right one on an instrument, and which way the elbows go, seen from the chest. `t` is how long they have been at it
    /// in this turn of the movement, and nothing at all when they only hold it.
    fn fingering(&self, i: Plays, at: &Mat4, t: Option<f32>) -> [(Touch, Vec3); 2] {
        let d = |x: f32, y: f32, z: f32| at.dir(v3(x, y, z)).norm();
        let p = |x: f32, y: f32, z: f32| at.point(v3(x, y, z));
        // where on the hand it is touched, and the wrist that brings that there
        let touch = |on: Vec3, spot: Vec3, q: Quat| (on - q.rot(spot), q);
        let pads = |left: bool| v3(if left { -0.026 } else { 0.026 }, -0.140, 0.);
        match i {
            Plays::Lute => {
                // the thumb behind the neck and the fingers on the strings, up and down it now and then
                let go = t.map_or(0.0, |t| (t * TAU).sin() * 0.018);
                let neck = touch(p(0., 0.372 + go, 0.008), self.socket(true), fist(d(0., 1., 0.), d(0.15, 0., 1.)));
                let sway = t.map_or(0.0, |t| (t * 2.0 * TAU).cos());
                let q = palm(false, d(0.10, 0.12, -1.), d(0.62 + 0.10 * sway, 0.74, -0.16));
                [(neck, v3(0.55, -1.0, 0.05)), (touch(p(0.034 * sway, -0.055, 0.036), pads(false), q), v3(-0.9, -0.75, -0.30))]
            }
            Plays::Harp => {
                // the left hand carries it, and the right one is among the strings
                let foot = touch(p(0.004, -0.262, 0.070), v3(-0.034, -0.085, 0.), palm(true, d(0., 1., 0.), d(-0.75, 0.05, 0.62)));
                let (reach, pull) = t.map_or((0.0, 0.0), |t| ((t / 1.6 * TAU).sin(), (t / 0.4 * TAU).cos().max(0.0)));
                let q = palm(false, d(1., 0.05, -0.12), d(0.20, 0.42, 1.0));
                [(foot, v3(0.7, -1.0, -0.4)), (touch(p(-0.010 - 0.018 * pull, 0.045 + 0.035 * reach, 0.028 + 0.030 * reach), pads(false), q), v3(-0.9, -1.0, -0.2))]
            }
            Plays::Flute => {
                // the fingers lie over it from either side, the left hand nearest to the mouth, and the thumbs are behind
                let go = t.map_or(0.0, |t| (t / 1.4 * TAU).sin() * 0.05);
                let left = palm(true, d(0., 0.05, 1.), d(1., 0.30 + go, 0.12));
                let right = palm(false, d(0., 0.05, 1.), d(-1., 0.34 - go, 0.12));
                let on = |y: f32| p(0., y, -0.010);
                let spot = |left: bool| v3(if left { -0.014 } else { 0.014 }, -0.118, 0.);
                [(touch(on(-0.135), spot(true), left), v3(0.60, -1.0, 0.05)), (touch(on(-0.245), spot(false), right), v3(-0.60, -1.0, 0.05))]
            }
            Plays::Drum => {
                // the hoop stands in the left hand, and the right one beats the skin a little below its middle
                let (n, r) = (v3(0., 1., 0.), v3(0.45, 0., -0.89));
                let t0 = r.cross(n);
                let hoop = touch(at.point(r * 0.150), self.socket(true), fist(at.dir(t0).norm(), at.dir(n * -1.0).norm()));
                let off = t.map_or(0.06, |t| 0.075 * (1.0 - ease(0.01, 0.13, t) * (1.0 - ease(0.15, 0.36, t))));
                let q = palm(false, d(0., -1., 0.), d(-0.25, 0.10 + 1.6 * off, 1.0));
                [(hoop, v3(0.8, -1.0, -0.3)), (touch(p(0.0, 0.032 + off, -0.035), pads(false), q), v3(-0.9, -1.0, -0.2))]
            }
        }
    }
    pub fn new(cast: std::rc::Rc<Cast>, stance: Stance, seed: f32) -> Person {
        let l = &cast.look;
        let drapes: Vec<Drape> = cast.drapes.iter().map(|d| d.twin()).collect();
        let head = cast.rig.inv[HEAD];
        let strands = (!cast.strands.is_empty()).then(|| Strands::new(&cast.strands, &head));
        let loose = vec![Mat4::ID; cast.strands.len() * hair::LINKS];
        let scale = l.scale();
        let mut anim = Anim::new(l.build.female, stance, seed);
        // the hands hang beside the skirt, not inside it
        let at = cast.rig.at;
        for d in drapes.iter().filter(|d| d.kind == Kind::Skirt) {
            let (w, low) = d.width();
            let hands = at.shoulder.y - at.hip.y - at.upper - at.fore - 0.12;
            let there = lerp(at.hip.x + 0.09, w, (hands / low).clamp(0.0, 1.0));
            anim.spread = ((there + 0.064 - at.shoulder.x) / (at.upper + at.fore)).clamp(0.0, 0.6).asin();
        }
        Person { anim, afar: false, whole: false, metres: 0.0, rest: 1.0, head: Mat4::ID, turn: 0.012 * (seed * 7.3).fract(), springs: [Spring::default(); 4], pos: Vec3::ZERO, yaw: 0.0, m: [Mat4::ID; LOOSE], drapes, strands, loose, flash: [0.0; 4], scale, walls: [None; 4], aside: [[Quat::ID; 6]; 2], mast: Vec3::Y, armful: Mat4::ID, held: 0.0, leans: [0.0; 2], cast }
    }
    pub fn caped(&self) -> bool {
        self.drapes.iter().any(|d| d.kind == Kind::Cape)
    }
    // hold() already applies the global race/height scale. Account only for
    // extra leg length here so small characters are not scaled twice.
    pub fn gear_ratio(&self) -> f32 {
        1.0 + self.cast.look.leg_adjustment() / 1.80
    }
    /// The world transform already includes stature. These dimensions also
    /// drive hand targets, scabbard clearance and the endpoints of trails.
    pub fn sword_length(&self, heavy: bool) -> f32 {
        (if heavy { 0.96 } else { 0.76 }) * self.gear_ratio()
    }
    fn sheath_scale(&self) -> f32 {
        self.sword_length(matches!(self.anim.rest, Rest::Knight)) / 1.03
    }
    pub fn knight_shield(&self) -> Mat4 {
        let [high, low] = self.cast.spine;
        let z = high.min(low) - if self.caped() { 0.093 } else { 0.065 };
        Mat4::trs(v3(0., -0.024, z), Quat::axis(Vec3::Y, PI), Vec3::ONE)
    }
    pub fn knife_rest(&self) -> Mat4 {
        Mat4::trs(v3(-self.cast.belt.x-0.032, 0.014, -0.013),
            Quat::axis(v3(1.,0.,0.), PI+0.38), Vec3::ONE)
    }
    pub fn bow_ratio(&self) -> f32 { 0.79 * self.gear_ratio() }
    pub fn quiver_mount(&self) -> Mat4 {
        Mat4::trs(v3(-0.066,0.075,self.cast.spine[0].min(self.cast.spine[1])-if self.caped() {0.102} else {0.082}), Quat::axis(v3(0.,0.,1.),0.39),
            Vec3::ONE * (0.82*self.gear_ratio()))
    }
    /// Where a hammer lies on the back, whose head is `size` times that of the smallest: the head up behind the left shoulder
    /// and the end of the haft at the right hip, where the hand finds it. It lies as close as it can, and is a little smaller
    /// than in the hand.
    pub fn hammer_rest(&self, size: f32) -> Mat4 {
        let (at, [high, low]) = (self.cast.rig.at, self.cast.spine);
        let k = 0.78 / size.sqrt();
        let r = 0.24 * size * k;
        let hip = v3(-0.13, at.hip.y + 0.10 - at.chest, low - 0.034);
        let edge = v3(at.shoulder.x + 0.035, at.shoulder.y - at.chest + 0.045, 0.);
        let along = v3(edge.x - hip.x, edge.y - hip.y, 0.).norm();
        let head = edge + along * (r + 0.110) + v3(0., 0., high - 0.045 - r * 0.62);
        let y = (head - hip).norm();
        let out = v3(0., 0., -1.);
        let x = (out - y * out.dot(y)).norm();
        let (z, p) = (x.cross(y), head - y * (1.08 * k));
        let (x, y, z) = (x * k, y * k, z * k);
        Mat4([x.x, x.y, x.z, 0., y.x, y.y, y.z, 0., z.x, z.y, z.z, 0., p.x, p.y, p.z, 1.])
    }
    /// Where a shield hangs over the haft of that hammer, with its face outwards. Its rim ends below the head, and it leans
    /// away from the back at the top, where the haft grows thicker: nothing of the one is ever inside the other.
    pub fn shield_rest(&self, size: f32) -> Mat4 {
        const RIM: f32 = 0.427;
        let h = self.hammer_rest(size);
        let (x, y) = (h.dir(v3(1., 0., 0.)), h.dir(Vec3::Y));
        let k = y.len();
        let (x, y) = (x * (1.0 / k), y * (1.0 / k));
        let far = 1.08 * k - 0.24 * size * k - 0.016 - RIM;
        // how thick the hammer is where the rim crosses it, above and below
        let thick = |t: f32| {
            let y = t / k;
            k * [(0.60, 0.047), (0.75, 0.062), (0.84, 0.083), (0.91, 0.143)].windows(2).fold(0.047, |r, w| if y > w[0].0 { lerp(w[0].1, w[1].1, ((y - w[0].0) / (w[1].0 - w[0].0)).min(1.0)) } else { r })
        };
        let (above, below) = (thick(far + RIM) + 0.014, 0.036 * k + 0.026);
        let lean = (above - below) / (2.0 * RIM);
        let (z, y) = ((x - y * lean).norm(), (y + x * lean).norm());
        let (w, p) = (y.cross(z), h.pos() + h.dir(Vec3::Y).norm() * far + x * ((above + below) * 0.5));
        Mat4([w.x, w.y, w.z, 0., y.x, y.y, y.z, 0., z.x, z.y, z.z, 0., p.x, p.y, p.z, 1.])
    }
    /// Where the bow lies on the back: flat, across the quiver.
    pub fn bow_rest(&self) -> Mat4 {
        let q = self.quiver_mount();
        let z = v3(0., 0., 1.);
        Mat4::trs(v3(0.025, 0.030, q.pos().z - 0.070 * 0.82 * self.gear_ratio() - 0.010), Quat::axis(z, -0.56) * Quat::axis(Vec3::Y, -PI * 0.5), Vec3::ONE)
    }
    fn dressed_limbs(look: &Look, body: &Body, m: &[Mat4; LOOSE]) -> Vec<Limb> {
        let mut rods = limbs(body, m);
        let wear = look.wear;
        let allowance = if matches!(wear.top, 13 | 40) { 0.026 } else if wear.jacket != 0 { 0.014 } else { 0. };
        for i in [8, 9, 11, 12] {
            rods[i].r0 += allowance;
            rods[i].r1 += allowance;
        }
        rods
    }
    /// `near` people have cloth and hair that move for real, the others keep theirs still.
    pub fn update(&mut self, dt: f32, time: f32, g: Gait, wind: Vec3, near: bool) {
        // an umbrella leans into the wind
        let gust = wind.flat();
        let lean = wind.scale(v3(1., 0., 1.)) * ((gust / 18.0).min(0.3) / gust.max(0.1));
        let gust_phase = time * 2.7 + self.pos.x * 0.31 + self.pos.z * 0.18;
        let wind = wind * ((0.72 + 0.16 * gust_phase.sin()) / (1.0 + wind.len() * 0.092));
        let wind = wind + Vec3::Y * (wind.flat() * 0.36 * (0.7 + 0.3 * (time * 2.1).sin()));
        let (mut pose, shift, whole) = self.anim.update(dt, time, g);
        // Keep the blade trajectory but transfer handle tilt to the wrist.
        if self.anim.grip && self.anim.stance != Stance::None {
            let across = Quat::axis(v3(1.,0.,0.), PI * 0.5);
            pose[HAND_R] = pose[HAND_R] * pose[WEAPON] * across.inv();
            pose[WEAPON] = across;
        }
        let hip = self.cast.rig.at.hip.y;
        // a roll turns around the hips, a fall around the feet
        let fallen = self.anim.clip.is_some_and(|c| c.fall > 0.0) && self.anim.felled > 0.02;
        let turn = if fallen {
            Mat4::trs(v3(0., 0.10 * (1.0 - whole.w.abs()) * 2.0, 0.), whole, Vec3::ONE)
        } else {
            Mat4::at(v3(0., hip, 0.)) * Mat4::trs(Vec3::ZERO, whole, Vec3::ONE) * Mat4::at(v3(0., -hip, 0.))
        };
        // cloth lives in metres of the figure's own size, so that everyone's cloth behaves alike
        let place = Mat4::trs(self.pos * (1.0 / self.scale), Quat::axis(Vec3::Y, self.yaw), Vec3::ONE);
        let rig = &self.cast.rig;
        let root = place * turn;
        let mut m = rig.solve(&pose, shift, root);
        if gl::is_blind() && !self.whole {
            // where the hands are is enough for what they throw
            self.m = m;
            return;
        }
        let calm = 1.0 - (-15.0 * dt).exp();
        let before = pose;
        // Keep the elbows and free wrists outside the torso capsule. Rotate
        // the shoulder in its parent's space so the hand remains on the arm.
        for _ in 0..if self.afar { 0 } else { 2 } {
            let colliders = limbs(&self.cast.body, &m);
            let torso = &colliders[7];
            for arm in [ARM_L, ARM_R] {
                let joint = m[arm].pos();
                let elbow = m[arm + 1].pos();
                let wrist = m[arm + 2].pos();
                let mut corrected = torso.push(elbow, 0.066);
                if self.anim.clip.is_none() && !g.ready {
                    corrected += (colliders[6].push(wrist, 0.068) - wrist) * 0.48;
                }
                let from = elbow - joint;
                let to = corrected - joint;
                if (corrected - elbow).len() > 0.0005 && from.len() > 0.01 && to.len() > 0.01 {
                    let inv = m[CHEST].inv_rigid();
                    let q = Quat::between(inv.dir(from).norm(), inv.dir(to).norm());
                    pose[arm] = q * pose[arm];
                    m = rig.solve(&pose, shift, root);
                }
            }
        }
        if !self.afar {
            soften(&mut self.aside[0], &before, &mut pose, calm);
            m = rig.solve(&pose, shift, root);
        }
        let seated=self.anim.dining && self.anim.playing(&super::clips::SITCHAIR);
        let eat=self.anim.playing(&super::clips::EAT) || seated && (1.1..4.1).contains(&self.anim.t);
        let drink=self.anim.playing(&super::clips::DRINK) || seated && (4.6..7.8).contains(&self.anim.t);
        if self.anim.carry > 0.01 && !self.anim.bow {
            let world = Quat::axis(Vec3::Y, self.yaw) * whole;
            let k = (rig.at.upper + rig.at.fore) / 0.53;
            // The fist is held in front of the shoulder, about as high as the heart, with the elbow close to the ribs.
            let joint = m[ARM_L].pos();
            let fist = joint + world.rot(v3(0.012, -0.165, 0.240)) * k;
            // from there the shaft leans back a little, so that one stands in the middle of the dry
            let over = m[HEAD].point(v3(0., 0.62, 0.)) - fist;
            let to = (over.norm() * 0.62 + Vec3::Y * 0.38 - lean).norm();
            self.mast = self.mast.lerp(to, if self.mast.dot(to) < 0.5 { 1.0 } else { 1.0 - (-7.0 * dt).exp() }).norm();
            // the thumb is up along the shaft and the knuckles point ahead, turned in as far as the forearm is
            let wrist = Quat::between(Vec3::Y, self.mast) * world * Quat::axis(Vec3::Y, -0.30) * Quat::axis(v3(1., 0., 0.), -PI * 0.5);
            let target = fist - wrist.rot(self.socket(true)) - joint;
            let chest = world * pose[HIPS] * pose[CHEST];
            reach(&mut pose, ARM_L, chest, [rig.at.upper, rig.at.fore], target, world.rot(v3(0.42, -1.0, -0.22)), wrist, ease(0., 1., self.anim.carry));
            m = rig.solve(&pose, shift, root);
        }
        if self.anim.burden > 0.01 && self.anim.carry < 0.01 && !self.anim.bow {
            let world = Quat::axis(Vec3::Y, self.yaw) * whole;
            let k = (rig.at.upper + rig.at.fore) / 0.53;
            let chest = world * pose[HIPS] * pose[CHEST];
            // the crate goes along with the chest, more upright than that, and in front of whatever belly there is
            let lean = Quat::ID.slerp(chest, 0.6);
            let mid = m[CHEST].pos() + lean.rot(v3(0., -0.13, 0.33 + 0.10 * (self.cast.body.big - 1.0).max(0.0))) * k;
            for (arm, x) in [(ARM_L, 1.0f32), (ARM_R, -1.0)] {
                let wrist = palm(x > 0.0, lean.rot(v3(-x * 0.75, 0.66, 0.)), lean.rot(v3(-x * 0.10, 0.02, 1.0)));
                let at = mid + lean.rot(v3(x * 0.27, -0.02, 0.)) * k;
                let target = at - wrist.rot(self.socket(x > 0.0)) - m[arm].pos();
                reach(&mut pose, arm, chest, [rig.at.upper, rig.at.fore], target, world.rot(v3(x * 0.55, -1.0, -0.35)), wrist, ease(0., 1., self.anim.burden));
            }
            m = rig.solve(&pose, shift, root);
            self.armful = Mat4::trs(mid, lean, Vec3::ONE);
        }
        // the bow arm comes up and goes down again, however suddenly the bow is put away
        self.held = if near { damp(self.held, self.anim.bow as u8 as f32, 13.0, dt) } else { self.anim.bow as u8 as f32 };
        if self.held > 0.02 || eat || drink {
            let world=Quat::axis(Vec3::Y,self.yaw)*whole;
            let chest=world*pose[HIPS]*pose[CHEST];
            let lengths=[rig.at.upper,rig.at.fore];
            let x=v3(1.,0.,0.);
            let t=if seated && eat {(self.anim.t-1.1)*0.45}
                else if seated && drink {(self.anim.t-4.6)*0.48} else {self.anim.t};
            if eat || drink {
                let b=&self.cast.body;
                let mouth=m[HEAD].point(self.lips());
                // The hand takes hold in front of the belt, and what is in it stays upright all the way up to the lips.
                // Only there is it tipped, around the lips and not around the hand, so that nothing is spilt.
                let end=if drink {1.5}else{1.32};
                let lift=ease(0.,0.17,t)*(1.-ease(end-0.20,end,t));
                let up=if drink {ease(0.08,0.50,t)*(1.-ease(1.14,1.42,t))} else {ease(0.06,0.43,t)*(1.-ease(0.87,1.20,t))};
                let tilt=if drink {ease(0.46,0.86,t)*(1.-ease(1.02,1.22,t))} else {0.};
                let bite=if eat {ease(0.45,0.60,t)*(1.-ease(0.61,0.8,t))} else {0.};
                let back=if drink {-0.06*up-(if self.anim.rim>0.05 {0.95}else{1.45})*tilt} else {-0.83*up};
                let item=world*Quat::axis(x,back);
                let wrist=item*Quat::axis(x,-PI*0.5);
                let lips=mouth+world.rot(v3(-0.02*bite, -0.065*bite,0.012+0.07*bite));
                let there=lips-item.rot(v3(0.,self.anim.bite_offset,-self.anim.rim));
                let waist=m[CHEST].pos()+world.rot(v3(-0.13,-0.16,0.30))*(1.0+0.12*(b.big-1.0));
                let centre=waist.lerp(there,up)+world.rot(v3(0.,0.,1.))*(0.05*(up*PI).sin());
                let target=centre-wrist.rot(self.socket(false))-m[ARM_R].pos();
                reach(&mut pose,ARM_R,chest,lengths,target,world.rot(v3(-0.62,-1.,0.10)),wrist,lift);
                if eat && up>0.8 { self.anim.mouth.part(super::mouth::Lips{open:0.75,wide:0.95},0.12); }
            } else {
                let (raise,draw,kick)=if self.anim.bow {self.anim.archery()} else {(0.,0.,0.)};
                let pitch=self.anim.pitch*raise;
                let aim=world*Quat::axis(x,-pitch);
                let shoulder=m[ARM_L].pos();
                let rest=shoulder+world.rot(v3(0.18,-0.38,0.21));
                let side=world.inv().rot(shoulder-m[HEAD].pos()).x;
                let high=shoulder+aim.rot(v3(-side-0.058,0.10+0.025*kick,(lengths[0]+lengths[1])*0.90+0.045));
                let grip=rest.lerp(high,raise);
                let wrist=world*Quat::axis(x,-0.49-raise*(PI*0.5-0.49)-pitch);
                reach(&mut pose,ARM_L,chest,lengths,grip-wrist.rot(self.socket(true))-shoulder,world.rot(v3(1.,-0.8,0.)),wrist,ease(0.,1.,self.held));
                let drawing = self.anim.playing(&super::clips::DRAW);
                if self.anim.bow && (drawing || raise>0.) {
                    let wrist=world*Quat::axis(x,-1.34-pitch);
                    let size=self.bow_ratio();
                    let nock=high+aim.rot(v3(-0.021*size-0.09*kick,0.028*size,
                        -0.155*size-0.35*draw.max(kick)-0.07*kick));
                    let (target, weight) = if drawing {
                        let socket = m[CHEST]*self.quiver_mount();
                        let pickup = socket.point(v3(0.,0.40,0.));
                        let lift = ease(0.14,0.23,t);
                        let forward = ease(0.22,0.34,t);
                        let high_hand = pickup + world.rot(v3(-0.12,0.15,0.09))*lift;
                        let arc = world.rot(v3(-0.19,0.11,0.08))*(4.*forward*(1.-forward));
                        (high_hand.lerp(nock,forward)+arc, ease(0.,0.135,t))
                    } else { (nock,raise) };
                    reach(&mut pose,ARM_R,chest,lengths,target-wrist.rot(self.socket(false))-m[ARM_R].pos(),
                        world.rot(v3(-1.,-0.28+0.40*draw,-0.35)),wrist,weight);
                }
            }
            m=rig.solve(&pose,shift,root);
        }
        // the hands come to the instrument, wherever the body has taken it
        if let Some(i) = self.anim.plays.filter(|_| !self.afar && self.anim.felled < 0.02) {
            let world = Quat::axis(Vec3::Y, self.yaw) * whole;
            let chest = world * pose[HIPS] * pose[CHEST];
            let on = self.strung(i, &m);
            let plays = self.anim.clip.filter(|c| c.repeat).map(|_| self.anim.t);
            for (arm, ((wrist, turn), elbow)) in [ARM_L, ARM_R].into_iter().zip(self.fingering(i, &on, plays)) {
                let joint = m[arm].pos();
                reach(&mut pose, arm, chest, [rig.at.upper, rig.at.fore], wrist - joint, chest.rot(elbow), turn, 1.0);
            }
            m = rig.solve(&pose, shift, root);
        }
        self.anim.put = damp(self.anim.put, self.anim.hands.is_some() as u8 as f32, 7.0, dt);
        if let Some(h) = self.anim.hands.filter(|_| !self.afar && self.anim.put > 0.01) {
            let chest = Quat::axis(Vec3::Y, self.yaw) * whole * pose[HIPS] * pose[CHEST];
            for (arm, ((wrist, turn), elbow)) in [ARM_L, ARM_R].into_iter().zip(self.rests(h, &m)) {
                let joint = m[arm].pos();
                reach(&mut pose, arm, chest, [rig.at.upper, rig.at.fore], wrist - joint, chest.rot(elbow), turn, ease(0., 1., self.anim.put));
            }
            m = rig.solve(&pose, shift, root);
        }
        // heel and ball of each foot: whichever is lowest stands on the ground, and how far it is from it now
        let low = if g.air || fallen || whole.w.abs() <= 0.999 { 0.0 } else {
            let ankle = rig.at.hip.y - (rig.at.thigh + rig.at.shin) * LEG_OUT.cos();
            let sole = |f: usize| m[f].point(v3(0., -ankle, -0.050)).y.min(m[f].point(v3(0., -ankle, 0.118)).y);
            let low = sole(FOOT_L).min(sole(FOOT_R)) - self.pos.y / self.scale - self.anim.hop;
            if low.abs() < 0.25 { low } else { 0.0 }
        };
        for (k, on) in [(0, self.anim.cane > 0.0 && self.anim.grip && !g.air && self.anim.clip.is_none()), (1, g.ready)] {
            self.leans[k] = damp(self.leans[k], on as u8 as f32, 7.0, dt);
        }
        let mut slide = 0.0;
        if !self.afar && self.leans[0] > 0.02 {
            let [leans, fights] = self.leans.map(|k| ease(0., 1., k));
            // upright beside the body like a walking stick, out of one's own sight
            let world = Quat::axis(Vec3::Y, self.yaw) * whole;
            let chest = world * pose[HIPS] * pose[CHEST];
            let k = (rig.at.upper + rig.at.fore) / 0.56;
            let ground = v3(m[ARM_R].pos().x, self.pos.y / self.scale + low, m[ARM_R].pos().z);
            let (ahead, lift) = self.anim.cane_goes();
            // held a little below the shoulder, so that the elbow is well bent. The hand takes the shaft higher up for that
            let high = rig.at.shoulder.y - 0.275 * k;
            let run = ease(3.2, 5.5, self.anim.pace());
            let foot = ground + world.rot(v3(-0.13 * k, lift, 0.25 * k + ahead * (1.0 - run)));
            let hand = ground + world.rot(v3(-0.11 * k, high + lift * 0.6 - 0.10 * run, (0.27 - 0.05 * run) * k + 0.22 * ahead));
            // whoever runs lets it trail, with the foot ahead of the hand
            let along = (hand - foot).norm().lerp(world.rot(v3(0., 0.86, -0.50)), run).norm();
            let held = self.anim.cane + 0.006 - (hand - foot).len();
            // and whoever fights has it up before them, taken hold of lower down: beside what one looks
            // at, and with its end above the hem of a robe
            let hand = hand.lerp(ground + world.rot(v3(-0.17 * k, high + 0.030, 0.36 * k)), fights);
            let along = along.lerp(world.rot(v3(-0.10, 0.96, 0.22)), fights).norm();
            let wrist = fist(along, world.rot(v3(0.22, -0.42, 1.0)));
            let target = hand - wrist.rot(self.socket(false)) - m[ARM_R].pos();
            reach(&mut pose, ARM_R, chest, [rig.at.upper, rig.at.fore], target, world.rot(v3(-0.50, -1.0, -0.30)), wrist, leans);
            slide = lerp(held, 0.20 * k, fights) * leans;
            pose[WEAPON] = pose[WEAPON].slerp(Quat::axis(v3(1., 0., 0.), PI * 0.5), leans);
            m = rig.solve(&pose, shift, root);
        }
        let hands = 1.0 - (self.anim.stow * 2.0 - 1.0).abs();
        if !self.afar && hands > 0.01 {
            self.put_back(&mut pose, &mut m, Quat::axis(Vec3::Y, self.yaw) * whole, ease(0.0, 0.85, hands), shift, root);
        }
        let before = pose;
        if self.anim.sheath && !self.anim.left_grip && !self.afar {
            self.clear_sheath(&mut pose, &mut m, shift, root);
        }
        if self.walls[0].is_some() && whole.w.abs() > 0.999 {
            let chest=Quat::axis(Vec3::Y,self.yaw)*whole*pose[HIPS]*pose[CHEST];
            self.fold(&mut pose, &mut m, chest, shift, root);
        }
        if !self.afar {
            soften(&mut self.aside[1], &before, &mut pose, calm);
            m = rig.solve(&pose, shift, root);
        }
        // the lower foot stands on the ground
        if low != 0.0 {
            m.iter_mut().for_each(|b| b.0[13] -= low);
        }
        let body = &self.cast.body;
        if near {
            let b = &body.b;
            let (chest, rump) = (body.chest().0, body.rump().0);
            for (i, sign) in [1.0, -1.0].into_iter().enumerate() {
                if b.female {
                    let p = m[CHEST].point(v3(sign * chest.x, chest.y + rig.at.hip.y - rig.at.chest, chest.z));
                    let d = self.springs[i].step(p, dt, b.hold.give(), b.bust);
                    m[BUST_L + i] = Mat4::at(d) * m[CHEST];
                }
                let p = m[HIPS].point(v3(sign * rump.x, rump.y, rump.z));
                let give = if b.female { 0.67 } else { 0.44 };
                let d = self.springs[i + 2].step(p, dt, give, b.seat);
                m[SEAT_L + i] = Mat4::at(d) * m[HIPS];
            }
        } else {
            self.springs = [Spring::default(); 4];
        }
        // The socket follows the palm, while the blade keeps its animated direction.
        let offset = m[HAND_R].point(self.socket(false)) - m[WEAPON].pos();
        // a staff that is leant on is held higher up, and so it hangs lower in the hand
        let offset = offset + m[WEAPON].dir(Vec3::Y).norm() * slide;
        m[WEAPON] = Mat4::at(offset) * m[WEAPON];
        self.m = m;
        if self.afar && !near {
            self.loose.fill(m[HEAD]);
            self.rest = 1.0;
            self.drapes.iter_mut().for_each(|d| d.hang());
            return;
        }
        if !near {
            self.loose.fill(m[HEAD]);
            self.rest = 1.0;
            // stiff cloth follows the hips
            for d in &mut self.drapes {
                d.settle(dt, &m, || Self::dressed_limbs(&self.cast.look, &self.cast.body, &m));
            }
            return;
        }
        self.rest += dt;
        if self.metres > 7.0 && self.rest < 0.024 + self.turn {
            let along = m[HEAD] * self.head.inv_rigid();
            self.loose.iter_mut().for_each(|l| *l = along * *l);
            self.head = m[HEAD];
            self.drapes.iter_mut().for_each(|d| d.wait());
            return;
        }
        let dt = if self.rest < 0.1 { self.rest } else { dt };
        (self.rest, self.head) = (0.0, m[HEAD]);
        let mut body = Self::dressed_limbs(&self.cast.look, &self.cast.body, &m);
        if self.anim.sheath {
            // a cape falls over it, not through it
            let long = self.sheath_scale();
            let rest = m[HIPS] * self.sheath(long);
            body.push(Limb { a: rest.point(v3(0., 0.10, 0.)), b: rest.point(v3(0., 0.98 * long, 0.)), r0: 0.042, r1: 0.032 });
        }
        let floor = self.pos.y / self.scale;
        let mut under = None;
        let back = m[CHEST].dir(v3(0., 0., -1.)).norm();
        if let (2 | 3, Rest::Hammer { size, .. }) = (self.anim.load, self.anim.rest) {
            // hair falls beside a hammer, not through it
            let h = m[CHEST] * self.hammer_rest(size);
            let k = h.dir(Vec3::Y).len();
            body.push(Limb { a: h.point(v3(0., 0.88, 0.)), b: h.point(v3(0., 1.22, 0.)), r0: 0.23 * size * k, r1: 0.23 * size * k });
        }
        let pack = match self.anim.load {
            1 => {
                let q = m[CHEST] * self.quiver_mount();
                Some(Pack { a: q.point(v3(0., -0.30, 0.)), b: q.point(v3(0., 0.30, 0.)), r: 0.060, depth: 0.048, back })
            }
            2 => {
                let c = match self.anim.rest { Rest::Knight => (m[CHEST]*self.knight_shield()).pos(), Rest::Hammer { size, .. } => (m[CHEST] * self.shield_rest(size)).pos(), _ => m[CHEST].point(v3(0., 0.05, -0.255)) };
                let axis = m[CHEST].dir(Vec3::Y) * 0.22;
                Some(Pack { a: c - axis, b: c + axis, r: 0.36, depth: 0.054, back })
            }
            3 => {
                let Rest::Hammer { size, .. } = self.anim.rest else { unreachable!("only a hammer is carried like that") };
                let h = m[CHEST] * self.hammer_rest(size);
                Some(Pack { a: h.point(v3(0., -0.38, 0.)), b: h.point(v3(0., 0.80, 0.)), r: 0.050, depth: 0.030, back })
            }
            _ => None,
        };
        for d in &mut self.drapes {
            d.step(dt, &m, &body, wind, floor, under.as_ref(), pack);
            if d.kind == Kind::Skirt {
                under = Some(d.shell(&m));
            }
        }
        if let Some(p) = pack.filter(|_| self.anim.load == 1) {
            body.push(Limb { a: p.a, b: p.b, r0: 0.052, r1: 0.052 });
        }
        if let Some(s) = &mut self.strands {
            let on = Back { body: &self.cast.body, solid: &body, chest: m[CHEST], hips: m[HIPS], capes: self.drapes.iter().filter(|d| d.kind == Kind::Cape).collect() };
            let flutter = 1.0 + 0.22 * (time * 4.1 + self.pos.x * 0.7).sin();
            s.step(dt, &m[HEAD], &on, wind * (2.1 * flutter), &mut self.loose);
        }
    }
    /// Tells how far off it is seen from. Whoever is a long way off is moved with far less care, and nobody can tell.
    pub fn seen_from(&mut self, metres: f32) {
        self.afar = metres > if self.afar { 33.0 } else { 38.0 };
        self.metres = metres;
    }
    /// Where the scabbard hangs, seen from the hips: at the left side, slanting down and back.
    pub fn sheath(&self, long: f32) -> Mat4 {
        Mat4::trs(v3(self.cast.belt.x + 0.031, 0.040, 0.012), Quat::axis(v3(1., 0., 0.), PI + 0.91) * Quat::axis(Vec3::Y, PI * 0.5), Vec3::ONE) * Mat4::at(v3(0., -0.15 * long, 0.))
    }
    /// The hands go to where the weapon rests, to leave it there or to take it.
    fn put_back(&self, pose: &mut [Quat; LOOSE], m: &mut [Mat4; LOOSE], world: Quat, much: f32, shift: Vec3, root: Mat4) {
        let rig = &self.cast.rig;
        let chest = world * pose[HIPS] * pose[CHEST];
        let lengths = [rig.at.upper, rig.at.fore];
        let mut to = |arm: usize, at: Mat4, knuckles: Vec3, elbow: Vec3| {
            let left = arm == ARM_L;
            let wrist = fist(at.dir(Vec3::Y), world.rot(knuckles));
            let target = at.pos() - wrist.rot(self.socket(left)) - m[arm].pos();
            reach(pose, arm, chest, lengths, target, world.rot(elbow), wrist, much);
        };
        match self.anim.rest {
            Rest::Hip | Rest::Knight => {
                to(ARM_R, m[HIPS] * self.sheath(self.sheath_scale()), v3(1.0,-0.3,0.2), v3(-0.8,-1.0,0.2));
                if matches!(self.anim.rest, Rest::Knight) {
                    to(ARM_L, m[CHEST] * self.knight_shield(), v3(-1.,-0.2,-0.1), v3(1.,-0.8,-0.5));
                }
            }
            Rest::Hammer { size, shield } => {
                to(ARM_R, m[CHEST] * self.hammer_rest(size), v3(0.5, -1.0, -0.3), v3(-1.0, -0.4, -0.9));
                if shield {
                    to(ARM_L, m[CHEST] * self.shield_rest(size), v3(-1.0, -0.2, -0.1), v3(1.0, -0.8, -0.5));
                }
            }
            Rest::Bow => to(ARM_L, m[CHEST] * self.bow_rest(), v3(-1.0, 0.1, -0.1), v3(1.0, -0.8, -0.4)),
        }
        *m = rig.solve(pose, shift, root);
    }
    /// Swings the left arm wide of the sword at the hip, hilt and scabbard both.
    fn clear_sheath(&self, pose: &mut [Quat; LOOSE], m: &mut [Mat4; LOOSE], shift: Vec3, root: Mat4) {
        let rig = &self.cast.rig;
        let long = self.sheath_scale();
        for _ in 0..3 {
            let rest = m[HIPS] * self.sheath(long);
            let (a, b) = (rest.point(v3(0., -0.17, 0.)), rest.point(v3(0., 0.98 * long, 0.)));
            let out = m[HIPS].dir(v3(1., 0., 0.)).norm();
            let d = b - a;
            let joint = m[ARM_L].pos();
            let line = [m[FORE_L].pos(), m[HAND_L].pos(), m[HAND_L].point(v3(0., -0.17, 0.))];
            // the place along the forearm and the hand that is deepest in
            let mut worst = (0.0015, Vec3::ZERO);
            for (p, q, thick) in [(line[0], line[1], 0.046f32), (line[1], line[2], 0.032)] {
                for i in 0..=5 {
                    let at = p.lerp(q, i as f32 / 5.0);
                    let t = ((at - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
                    let gap = at - (a + d * t);
                    let aside = gap.dot(out);
                    let across = (gap - out * aside).len();
                    // the guard is wider than the rest
                    let r = thick + if (0.17..0.36).contains(&t) { 0.058 } else { 0.031 };
                    if across < r {
                        let need = (r * r - across * across).sqrt() - aside;
                        if need > worst.0 && aside > -0.30 {
                            worst = (need, at);
                        }
                    }
                }
            }
            if worst.1 == Vec3::ZERO {
                return;
            }
            let from = worst.1 - joint;
            let to = from + out * worst.0;
            if from.len() < 0.05 {
                return;
            }
            let inv = m[CHEST].inv_rigid();
            pose[ARM_L] = Quat::between(inv.dir(from).norm(), inv.dir(to).norm()) * pose[ARM_L];
            *m = rig.solve(pose, shift, root);
        }
    }
    /// Next to a wall the arms fold in and the weapon comes up, instead of going through it.
    fn fold(&self, pose: &mut [Quat; LOOSE], m: &mut [Mat4; LOOSE], chest: Quat, shift: Vec3, root: Mat4) {
        let rig = &self.cast.rig;
        let k = 1.0 / self.scale;
        // in the figure's own measure, as the bones are
        let walls = self.walls.iter().flatten();
        let out = |p: Vec3, r: f32| {
            let mut q = p * self.scale;
            for _ in 0..2 {
                for w in walls.clone().filter(|w| p.y * self.scale < w.top) {
                    let (d, n) = w.skin(q);
                    if d < r {
                        q += n * (r - d);
                    }
                }
            }
            q * k
        };
        let lengths = [rig.at.upper, rig.at.fore];
        let striking = self.anim.clip.is_some_and(|c| c.hit > 0.0) && !self.anim.bow;
        for arm in [ARM_L, ARM_R] {
            let left = arm == ARM_L;
            let (joint, elbow, wrist) = (m[arm].pos(), m[arm + 1].pos(), m[arm + 2].pos());
            let palm = m[arm + 2].point(v3(0., -0.095, 0.));
            // a shield stands out from the back of the hand
            let room = if left && self.anim.bow { 0.150 } else if left && self.anim.left_grip { 0.115 } else { 0.060 };
            let mut turn = chest * pose[arm] * pose[arm + 1] * pose[arm + 2];
            let mut to = wrist + (out(palm, room) - palm);
            let clear = out(elbow, 0.070);
            let mut moved = (to - wrist).len() > 0.001 || (clear - elbow).len() > 0.001;
            if !left && self.anim.grip && !striking && self.anim.shaft[1] - self.anim.shaft[0] > 0.2 {
                let hand = to + turn.rot(v3(0., -0.076, 0.));
                for (end, sign) in [(self.anim.shaft[1], 1.0f32), (-self.anim.shaft[0], -1.0)] {
                    if end < 0.12 {
                        continue;
                    }
                    let along = m[WEAPON].dir(Vec3::Y).norm() * sign;
                    let along = (turn * (chest * pose[arm] * pose[arm + 1] * pose[arm + 2]).inv()).rot(along);
                    // where the shaft first goes in
                    let hit = (1..=10).map(|i| hand * self.scale + along * (end * i as f32 / 10.0)).find_map(|p| walls.clone().filter(|w| p.y < w.top).map(|w| (w, w.skin(p).0)).filter(|h| h.1 < 0.035).map(|h| h.0).next());
                    let Some(w) = hit else { continue };
                    let (a, n) = w.skin(hand * self.scale);
                    let least = ((0.045 - a) / end).clamp(-0.98, 0.35);
                    let now = along.dot(n);
                    if now >= least {
                        continue;
                    }
                    // turned up along the wall rather than pressed flat against it
                    let flat = along - n * now;
                    let side = (flat + Vec3::Y * (sign * 0.55 * (least - now).min(1.0))).norm();
                    let there = (side * (1.0 - least * least).sqrt() + n * least).norm();
                    turn = Quat::between(along, there) * turn;
                    // and drawn in towards the body, so that the wrist need not do it all
                    to += (n * 0.05 + Vec3::Y * 0.04) * (least - now).min(1.0);
                    moved = true;
                }
            }
            if moved {
                let pole = clear - joint + chest.rot(v3(if left { 0.10 } else { -0.10 }, -0.08, -0.05));
                reach(pose, arm, chest, lengths, to - joint, pole, turn, 1.0);
                *m = rig.solve(pose, shift, root);
            }
        }
    }
    pub fn at(&self, bone: usize, p: Vec3) -> Vec3 {
        self.m[bone].point(p) * self.scale
    }
    /// A matrix that places something in a bone, in the world.
    pub fn socket(&self, left: bool) -> Vec3 {
        let scale = if self.cast.look.build.female { 1.0 } else { 1.13 };
        let r = if left { 0.016 } else { self.anim.handle };
        v3((0.020 * scale + r) * if left { -1. } else { 1. }, -0.076 * scale, 0.)
    }
    /// Where the left hand holds a shaft, and which way that points: it goes through the fist whatever the arm does.
    /// Where something is that both arms hold: its middle, and how it is turned.
    pub fn armful(&self) -> Mat4 {
        Mat4::trs(Vec3::ZERO, Quat::ID, Vec3::ONE * self.scale) * self.armful
    }
    pub fn grasp(&self) -> (Vec3, Vec3) {
        let h = self.hold(HAND_L);
        (h.point(self.socket(true)), h.dir(v3(0., 0., 1.)).norm())
    }
    /// Moved to another place in the middle of a step, so that nothing of it can be seen: the clothes and the hair go on
    /// swinging as they did.
    pub fn carried(&mut self, c: &Carry) {
        self.pos = c.point(self.pos);
        self.yaw += c.yaw();
        // bones are as big as those of somebody of ordinary height, and so is the way between them
        let c = &Carry { from: c.from * (1.0 / self.scale), to: c.to * (1.0 / self.scale), turn: c.turn };
        self.m.iter_mut().chain(&mut self.loose).chain(std::iter::once(&mut self.head)).for_each(|m| *m = c.mat(m));
        self.mast = c.dir(self.mast);
        for s in &mut self.springs {
            s.sample = s.sample.map(|(p, v)| (c.point(p), v.map(|v| c.dir(v))));
            (s.offset, s.speed) = (c.dir(s.offset), c.dir(s.speed));
        }
        self.drapes.iter_mut().for_each(|d| d.carried(c));
        if let Some(s) = &mut self.strands {
            s.carried(c);
        }
    }
    pub fn hold(&self, bone: usize) -> Mat4 {
        Mat4::trs(Vec3::ZERO, Quat::ID, Vec3::ONE * self.scale) * self.m[bone]
    }
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>, time: f32, eye: Vec3) {
        self.draw_as(s, time, eye, false);
    }
    /// Somebody, or one's own body as one sees it when one looks down: without the head one looks out of, and closed where
    /// the neck begins. The shadow on the ground still has a head.
    pub fn draw_as<'a>(&'a self, s: &mut Scene<'a>, time: f32, eye: Vec3, own: bool) {
        let k = Mat4::trs(Vec3::ZERO, Quat::ID, Vec3::ONE * self.scale);
        let rig = &self.cast.rig;
        let mut bones: Vec<Mat4> = self.m.iter().zip(&rig.inv).map(|(m, i)| k * *m * *i).collect();
        bones.extend(self.loose.iter().map(|m| k * *m * rig.inv[HEAD]));
        bones.resize(BONES, Mat4::ID);
        let centre = self.pos + v3(0., 1.0, 0.);
        let distance = (centre - eye).len() / self.scale.max(0.1);
        let lod = s.graphics.people.min(3) as usize + s.graphics.surfaces.saturating_sub(4).min(2) as usize;
        let mesh = if s.preview || s.portrait {
            &self.cast.mesh
        } else if distance > [8., 11., 13., 15., 18., 22.][lod] {
            &self.cast.low
        } else if distance > [3.5, 4.2, 5.0, 6.0, 6.8, 7.6][lod] {
            &self.cast.small
        } else if distance > [2.0, 2.3, 2.6, 2.9, 3.2, 3.6][lod] {
            self.cast.medium.as_ref().unwrap_or(&self.cast.mesh)
        } else {
            &self.cast.mesh
        };
        let look = self.anim.face();
        // eyes that are shut do not look anywhere
        let gaze = if matches!(look, face::SHUT | face::GLAD) { [0.0; 2] } else { face::gaze(self.anim.gaze, self.cast.eyes) };
        let speech = self.anim.mouth.lips().filter(|_| distance < 26.0 || s.portrait).map(|l| {
            let at = self.cast.mouth;
            Speech { open: l.open, wide: l.wide, mouth: at, cell: [face::mood(face::TALK)[2], face::mood(face::TALK)[3]], jaw: { let j = self.cast.jaw; [j[0], j[1], j[2], j[3] * l.open] }, beard: self.cast.look.bearded() > 0 }
        });
        let figure = |bones, only| Figure { contact: [[0.;4];4], eyes: self.cast.eyes, gaze, speech, only, shadow_mesh: Some(&self.cast.low), mesh, bones, face: Some(&self.cast.face), mood: face::mood(look), flash: self.flash, centre, radius: 3.0 };
        if own {
            s.figures.push(figure(bones.clone(), Some(Seen::Shadow)));
            // all of the head and the neck is drawn together into one point between the shoulders
            let at = self.hold(CHEST).point(self.cast.rig.rest[NECK] - v3(0., 0.028, 0.012));
            let gone = Mat4::trs(at, Quat::ID, Vec3::ZERO);
            for (i, b) in bones.iter_mut().enumerate() {
                if matches!(i, NECK | HEAD) || i >= LOOSE {
                    *b = gone;
                }
            }
        }
        s.figures.push(figure(bones, own.then_some(Seen::Body)));
        for (b, mesh) in self.cast.worn.iter().filter(|w| !own || !matches!(w.0, NECK | HEAD)) {
            let mut m = self.m[*b];
            if *b == HIPS && (self.cast.look.extra.tail() || self.cast.look.build.race == Race::Demon) {
                // tails swing
                let pivot = self.cast.tail_root;
                m = m * Mat4::trs(pivot, Quat::axis(Vec3::Y, (time * 1.7 + self.cast.look.seed as f32).sin() * 0.105), Vec3::ONE) * Mat4::at(-pivot);
            }
            s.fixed.push(Fixed { mesh, model: k * m, centre, radius: 2.5, shadow: true, two_sided: false, flash: self.flash });
        }
        for (d, mesh) in self.drapes.iter().filter(|d| !own || d.kind != Kind::Scarf).filter_map(|d| Some((d, d.mesh.as_ref()?))) {
            s.fixed.push(Fixed { mesh, model: k * d.place(&self.m), centre, radius: 2.5, shadow: true, two_sided: true, flash: self.flash });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrist_reaches_target_in_rotated_chest_frame() {
        let chest=Quat::axis(Vec3::Y,-0.65);
        for (arm,sgn) in [(ARM_L,1.),(ARM_R,-1.)] {
            let mut pose=[Quat::ID;LOOSE];
            let wrist=Quat::axis(v3(1.,0.,0.),-PI*0.5);
            let target=v3(0.07*sgn,0.12,0.38);
            reach(&mut pose,arm,chest,[0.28,0.25],target,v3(sgn,-1.,0.),wrist,1.);
            let upper=chest*pose[arm];
            let fore=upper*pose[arm+1];
            let hand=fore*pose[arm+2];
            let got=upper.rot(v3(0.,-0.28,0.))+fore.rot(v3(0.,-0.25,0.));
            assert!((got-target).len()<0.0001);
            assert!((hand.rot(Vec3::Y)-wrist.rot(Vec3::Y)).len()<0.0001);
        }
    }

    #[test]
    fn short_release_preserves_partial_draw_and_finishes_at_rest() {
        let mut a=Anim::new(true,Stance::None,0.);
        a.bow=true;
        a.play(&super::super::clips::DRAW,1.);
        a.t=0.14;
        assert_eq!(a.archery().1,0.);
        a.t=0.48;
        let pull=a.archery().1;
        assert!(pull>0. && pull<1.);
        a.play(&super::super::clips::LOOSE,1.);
        assert_eq!(a.archery().1,pull);
        a.t=0.07;
        assert_eq!(a.archery().1,0.);
        a.t=0.40;
        assert_eq!(a.archery().0,0.);
    }

    #[test]
    fn common_heights_match_the_crown_and_allow_outliers() {
        for (female, low, high) in [(false, 168, 188), (true, 158, 175)] {
            for (tall, expected) in [(0.25, low), (0.75, high)] {
                for head in [0., 0.5, 1.] {
                    let l = Look { tall, build: Build { female, head, ..Default::default() }, ..Default::default() };
                    let b = Body::new(l.whole().build);
                    assert_eq!(l.height_cm(), expected);
                    assert!(((b.skull.y + 0.1235*b.big)*l.scale() - expected as f32 * 0.01).abs() < 0.0001);
                    assert!(Look {tall:0., ..l}.height_cm() < low);
                    assert!(Look {tall:1., ..l}.height_cm() > high);
                }
            }
        }
    }
    #[test]
    fn dwarves_are_shorter_and_height_is_monotone() {
        for t in 0..=100 {
            let tall = t as f32 / 100.;
            let l = Look {tall, ..Default::default()};
            let mut d = l;
            d.build.race = Race::Dwarf;
            assert!(d.stature_ratio() < l.stature_ratio()*0.8);
            if t > 0 { assert!(l.stature_ratio() > Look {tall:tall-0.01,..l}.stature_ratio()); }
            if t == 50 { assert!((l.stature_ratio()-1.).abs()<0.0001); }
        }
    }
    #[test]
    fn stature_changes_leg_length_but_preserves_ankle_height() {
        let body = |tall| Body::new(Look { tall, ..Default::default() }.whole().build).at;
        let (a,b) = (body(0.0),body(1.0));
        assert!(a.shin < b.shin && a.thigh < b.thigh);
        assert!(((a.hip.y-a.shin-a.thigh)-(b.hip.y-b.shin-b.thigh)).abs() < 0.0001);
    }
    #[test]
    fn fitting_room_mesh_and_hair_share_the_bone_budget() {
        for (top, bottom, size) in [(BASE, BASE, 0.1), (18, 7, 0.9), (24, 0, 0.55)] {
            let look = Look {
                build: Build { bust: size, drape: size, seat: size, ..Default::default() },
                wear: Wear { chosen: true, own: 2, top, bottom, legs: 0, shoes: 5, ..Default::default() },
                ..Default::default()
            };
            let draft = Draft::new(look, 1.7);
            assert!(LOOSE + draft.strands.len() * hair::LINKS <= BONES);
            for model in [&draft.model, &draft.low] {
                assert!(!model.idx.is_empty());
                assert!(model.idx.iter().all(|&i| (i as usize) < model.verts.len()));
                for vertex in &model.verts {
                    assert!(vertex.v.pos.len().is_finite());
                    assert!(vertex.bones.iter().all(|&i| (i as usize) < BONES));
                }
            }
        }
    }

    #[test]
    fn whoever_takes_over_from_another_is_the_same_as_one_made_from_nothing() {
        use Outfit::*;
        let mut r = Rng::new(5);
        let looks = [(Knight, true, Race::Human), (Mage, false, Race::Elf), (Ranger, true, Race::Beast), (Gown, true, Race::Demon), (Traveller, false, Race::Dwarf)];
        for (i, (outfit, female, race)) in looks.into_iter().enumerate() {
            let mut l = Look { outfit, build: Build { female, race, ..Default::default() }, extra: Extra { kin: (race == Race::Beast) as u8, horns: (race == Race::Demon) as u8 as f32, ..Default::default() }, ..Default::default() };
            let fine = 3.2;
            let mut kept = Draft::make(l, fine, &Making::alone()).unwrap().1;
            let mut reused = 0;
            for step in 0..8 {
                match (step + i) % 8 {
                    0 => (l.skin, l.hair, l.main, l.second) = (hex(0x8a5a3a), hex(0x202020), hex(0x336633), hex(0x993311)),
                    1 => (l.build.nose_y, l.build.jaw, l.build.chin) = (r.f(), r.f(), r.f()),
                    2 => (l.style, l.fringe) = (Style::Short, 0.2),
                    3 => (l.build.ears, l.build.width, l.build.cheeks) = (r.f(), r.f(), r.f()),
                    4 => (l.wear.own, l.wear.chosen, l.wear.top, l.wear.bottom, l.wear.shoes) = (2, true, 3 + i as u8, 2, 1),
                    5 => (l.build.bust, l.build.muscle) = (r.f(), r.f()),
                    6 => (l.wear.accent, l.wear.leg, l.wear.shoe, l.iris, l.lips) = (hex(0x123456), hex(0x654321), hex(0xabcdef), hex(0x55aa55), 0.9),
                    _ => (l.build.head, l.tall, l.extra.beard) = (r.f(), r.f(), 7),
                }
                let how = |kept| Making { hands: 3, hurry: false, kept, stop: &|| false };
                let ((new, _), (over, next)) = (Draft::make(l, fine, &Making::alone()).unwrap(), Draft::make(l, fine, &how(Some(&kept))).unwrap());
                for (a, b) in [(&new.model, &over.model), (&new.low, &over.low)] {
                    assert!(a.idx == b.idx, "{outfit:?} after {step}: {} and {} corners", a.verts.len(), b.verts.len());
                    let far = a.verts.iter().zip(&b.verts).map(|(a, b)| (a.v.pos - b.v.pos).len()).fold(0.0, f32::max);
                    // a hundredth of a millimetre here or there is as close as anybody can come
                    assert!(far < 1e-5, "{outfit:?} after {step}: {far} m");
                    let off = |a: &ink::mesh::SkinVert, b: &ink::mesh::SkinVert| (0..4).map(|i| (a.v.normal[i] as i32 - b.v.normal[i] as i32).abs().max((a.v.colour[i] as i32 - b.v.colour[i] as i32).abs())).max().unwrap();
                    let worst = a.verts.iter().zip(&b.verts).map(|(a, b)| off(a, b)).max().unwrap();
                    assert!(worst <= 2, "{outfit:?} after {step}: colours or light are {worst} off");
                }
                reused += next.taken_over(&kept);
                kept = next;
            }
            assert!(reused > 60, "{outfit:?}: only {reused} pieces were taken over");
        }
    }
    #[test]
    fn what_nobody_wants_is_given_up_at_once() {
        let l = Look { outfit: Outfit::Knight, ..Default::default() };
        let t = std::time::Instant::now();
        assert!(Draft::make(l, 0.5, &Making { hands: 2, hurry: false, kept: None, stop: &|| true }).is_none());
        assert!(t.elapsed().as_secs_f32() < 1.0);
    }
    #[test]
    fn springs_are_bounded_settle_and_ignore_teleports() {
        for fps in [30., 60., 144.] {
            let dt = 1. / fps;
            let response = |give| {
                let mut spring = Spring::default();
                let mut peak = 0.0f32;
                for i in 0..(fps * 2.) as usize {
                    let y = (i as f32 * dt * 2.).min(0.25);
                    let d = spring.step(Vec3::Y * y, dt, give, 0.8);
                    peak = peak.max(d.len());
                    assert!(d.len() <= 0.0221);
                }
                assert!(spring.offset.len() < 0.0001);
                assert_eq!(spring.step(Vec3::Y * 10., dt, give, 0.8), Vec3::ZERO);
                peak
            };
            assert!(response(1.) > response(0.3));
        }
    }
}
