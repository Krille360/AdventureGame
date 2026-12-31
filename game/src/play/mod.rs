//! The game itself: the hero, everyone else, and what happens when they meet.

pub mod assets;
pub mod forge;
pub mod atlas;
pub mod brain;
pub mod chart;
pub mod closet;
pub mod combat;
pub mod company;
pub mod craft;
pub mod decor;
pub mod depths;
pub mod dragon;
pub mod errands;
pub mod estate;
pub mod coach;
mod gleam;
pub mod guilds;
pub mod haul;
pub mod heard;
pub mod masons;
pub mod siege;
pub mod tribe;
pub mod strays;
pub mod fighter;
pub mod foes;
pub mod folk;
pub mod fx;
pub mod hands;
pub mod hud;
pub mod icons;
pub mod inns;
pub mod life;
pub use lore::{data, kinds, rooms as furniture};
pub mod market;
pub mod minds;
pub mod nav;
pub mod needs;
pub mod notes;
pub mod online;
pub mod panels;
pub mod party;
pub mod people;
pub mod props;
pub mod quests;
pub mod scene;
pub mod sheet;
pub mod shop;
pub mod stage;
pub mod stairs;
pub mod steps;
pub mod study;
pub mod skills;
pub mod town;
pub mod trade;
pub mod wild;
pub mod wilds;
pub mod words;
pub mod yard;

use wire::log::put;
use crate::actors::{anim::*, body::*, clips, hair::Style, models::*, outfit::Outfit, person::*, rig::{CHEST, HAND_L, HAND_R, HEAD, HIPS, WEAPON}};
use crate::save::*;
use crate::world::{built::*, data::*, flora::{Flora, Kind as Plant}, ground::*, map::*, shoals::Shoals};
use combat::*;
use data::*;
use fighter::*;
use fx::*;
use ink::mesh::*;
use ink::render::{Camera, Env, Figure, Fixed, Scene};
use ink::*;
use kinds::*;
use folk::Folk;
use words::*;
use std::collections::HashMap;
use std::rc::Rc;

pub struct World {
    pub built: Built,
    pub solids: Solids,
    pub ground: Ground,
    pub flora: Flora,
    pub shoals: Shoals,
    pub ways: nav::Ways,
}
impl World {
    /// Another one just like it, for a program that shows nothing. Only made from one that nothing has happened in.
    pub fn again(&self) -> World {
        World { solids: self.solids.clone(), ground: Ground::new(), flora: Flora::new(self.flora.city.clone()), shoals: Shoals::new(), ways: nav::Ways::new(), built: self.built.again() }
    }
    /// `tell` hears how much of it is done, from 0 to 1.
    pub fn new(title: &font::Font, plain: &font::Font, tell: &mut dyn FnMut(f32)) -> World {
        let mut built = Built::new(title, plain, tell);
        let mut solids = std::mem::take(&mut built.solids);
        for c in &CHESTS {
            solids.block(Block { x: c[0], z: c[1], a: 0.6, b: 0.5, h: 1.0, round: false });
        }
        for s in &SHRINES {
            solids.block(Block { x: s.1 + 3.0, z: s.2, a: 0.9, b: 0.5, h: 3.4, round: false });
        }
        solids.settle();
        let trees = std::mem::take(&mut built.trees);
        World { solids, ground: Ground::new(), flora: Flora::new(trees), shoals: Shoals::new(), ways: nav::Ways::new(), built }
    }
}
/// Which way the camera looks and how far away it is.
pub struct View {
    pub yaw: f32,
    /// Which way is ahead for whoever walks. It stays where it is while only the eyes and the head turn, and comes along
    /// when the body does.
    pub course: f32,
    /// What `yaw` was when that was last looked at. If it is something else now, somebody has been put somewhere.
    turned: f32,
    /// Looking around without the body minding it.
    pub free: bool,
    /// Where the hero looks: the same way as the player, but for when they walk around their hero to look at them.
    pub sight: [f32; 2],
    /// How far down the camera goes when one looks up: the greatest pitch it takes its place by.
    low: f32,
    pub pitch: f32,
    pub far: f32,
    pub now: f32,
    pub pivot: Vec3,
    /// Where the pivot was on its way to in the last picture.
    goal: Vec3,
    pub fov: f32,
    /// The camera as it was last worked out.
    pub cam: Camera,
}
/// How near the ground the camera goes.
const LOWEST: f32 = 0.16;
/// How far one can look aside before the body has to come along, eyes and neck together.
pub const NECK: f32 = 1.15;
impl View {
    /// How far to the right of one's shoulder the camera is. From below one stands in the middle of the picture.
    fn beside(&self, solo: bool, aims: bool) -> f32 {
        if !solo { 0.0 } else if aims { 1.0 } else { 0.62 * (1.0 - 0.80 * ease(0.40, 0.95, self.pitch.min(self.low))) }
    }
    /// It was one's own hand that turned the view.
    pub(crate) fn looked(&mut self) {
        self.turned = self.yaw;
        if !self.free {
            self.sight = [self.yaw, self.pitch];
        }
    }
    /// Takes the course along after the eyes: at once when one looks farther aside than the neck goes, a little later when
    /// one walks, and right away when one fights and has to face what one looks at. Whoever stands and looks about does
    /// not turn at all.
    pub(crate) fn steer(&mut self, walks: bool, faces: bool, dt: f32) {
        if turn(self.turned, self.yaw).abs() > 0.0001 {
            // somebody else has turned the view: it is where one stands now that is ahead
            self.course = self.yaw;
        }
        self.turned = self.yaw;
        if self.free {
            return;
        }
        let d = turn(self.course, self.yaw);
        let over = d.signum() * (d.abs() - NECK).max(0.0);
        let pull = if faces { 26.0 } else if walks { 5.5 } else { 0.0 };
        self.course += over * (1.0 - (-16.0 * dt).exp()) + (d - over) * (1.0 - (-pull * dt).exp());
    }
}
/// Follows something that was at one place and is at another now. As long as that moves evenly this stays exactly as far
/// behind it, however long each picture took. Otherwise whoever runs would jerk to and fro in the picture, and the more the
/// faster they went.
fn trail(v: f32, was: f32, to: f32, rate: f32, dt: f32) -> f32 {
    if dt <= 0.0 {
        return v;
    }
    let behind = (to - was) / dt / rate;
    to - behind + (v - was + behind) * (-rate * dt).exp()
}
/// What lies open on top of the world.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Page {
    #[default]
    None,
    Menu,
    Settings,
    /// Asked once more before one leaves the server, or the game.
    Leave,
    Exit,
    Retire,
    Bag,
    Journal,
    Map,
    Party,
    /// Somebody else's hero.
    Player(u32),
    Stats,
    Skills,
    /// What one has learned, and on which key it lies: a tome for a mage, abilities for everybody else.
    Spells,
    // ---------- the Guild ----------
    Board,
    Quest(u32),
    Reception,
    Maps,
    Backroom,
    Master,
    Help,
    // ---------- people ----------
    Named(u32),
    Audience(u32, bool),
    Queen,
    Elder(u32),
    Chat(u32, String),
    /// Someone who has said their last word for now.
    Said(u32, String),
    Ask(u32),
    View(u32, usize),
    Gifts(u32),
    Ways(u32),
    Rival(usize, String),
    Wyrm(usize, String),
    Riddle(usize, usize),
    // ---------- shops ----------
    /// Kind of buyer, title, what is said, and whether one sells.
    Trade(&'static str, String, String, bool),
    Potions,
    Tomes,
    Trainer,
    Techniques,
    Teacher,
    Fireside,
    Smithy(bool),
    Tools(bool),
    Draper,
    Angler,
    Gossip(usize),
    Stable,
    Arena,
    Bets(usize, usize),
    Steward,
    Tour,
    Broker,
    Lodge,
    /// The desk of the merchants, whoever leads them in that town, and what is wanted in others.
    Merchants,
    Trademaster,
    Wanted,
    Coaches,
    /// What one can build, something that is built or being built, and whether to tear it down.
    Build,
    Plot(usize),
    Raze(usize),
    Guard,
    // ---------- making things ----------
    Kitchen,
    Camp,
    Forge(usize, bool),
    Brew,
    Rest(bool),
    // ---------- a shop of one's own ----------
    Lot(usize),
    /// A shop somebody else keeps.
    Visit(usize),
    EndLease(usize),
    Shelves(usize),
    Decor(usize),
    // ---------- the rest ----------
    Crystal(Vec<(&'static str, &'static str)>),
    Legend(String),
}
pub struct Notice {
    pub title: String,
    pub lines: Vec<String>,
    pub t: f32,
}
pub type Heard = (&'static str, Option<Vec3>, f32, f32);

/// How the camera behaves, for those who want it calmer or wider.
#[derive(Clone, Copy)]
pub struct Comfort {
    /// How much more one sees than usual, as a factor on half the height of the view.
    pub lens: f32,
    /// How much blows shake the camera, from 0 to 1.
    pub shake: f32,
    /// Lines along the edges and a wider view at great speed.
    pub rush: bool,
}
impl Default for Comfort {
    fn default() -> Self {
        Comfort { lens: 1.0, shake: 1.0, rush: true }
    }
}
impl Comfort {
    fn wide(self, fov: f32) -> f32 {
        // beyond this first person looks like the inside of a goldfish bowl
        2.0 * ((fov * 0.5).tan() * self.lens).min(1.05).atan()
    }
}
#[test]
fn the_usual_lens_changes_nothing_and_a_wide_one_has_an_end() {
    for fov in [0.98f32, 1.29, 1.38] {
        assert!((Comfort::default().wide(fov) - fov).abs() < 1e-4);
        let c = Comfort { lens: 1.5, ..Default::default() };
        assert!(c.wide(fov) > fov && c.wide(fov) < 1.63);
    }
}

pub struct Play {
    bag_selection: String,
    /// Which part of the crafting page lies open: kits, cooking or potions.
    making: u8,
    /// In what manner a smith means to work.
    manner: usize,
    fit: closet::Fitting,
    /// Everybody is made ready to be looked at, also those out of sight.
    pub studied: bool,
    pub graphics: ink::render::Graphics,
    pub comfort: Comfort,
    pub aspect: f32,
    views: [Option<ink::render::Frustum>; 2],
    pub s: Save,
    pub w: World,
    pub a: Rc<assets::Assets>,
    pub men: Vec<Fighter>,
    pub foes: Vec<foes::Foe>,
    pub folk: Vec<folk::Folk>,
    /// Those who stand and talk, and everybody there is to walk around.
    pub talks: Vec<life::Talk>,
    crowd: Vec<steps::Body>,
    pub fx: Fx,
    pub rng: Rng,
    pub time: f32,
    pub night: f32,
    pub sky: needs::Weather,
    pub wind: Vec3,
    pub view: View,
    pub first: bool,
    /// How long since Shift was last struck, and whether it has done its work until it is let go.
    pub taps: (f32, bool),
    pub god: bool,
    pub shots: Vec<Shot>,
    pub zones: Vec<Zone>,
    /// Places it is wise to walk around, for a while.
    pub hazards: Vec<(Vec3, f32, f32)>,
    /// Sounds since the last frame.
    pub out: Vec<Heard>,
    pub cries: Vec<(&'static str, &'static str, Vec3, f32)>,
    pub slowmo: f32,
    pub shake: f32,
    pub pain: f32,
    pub dim: f32,
    pub lost: Option<(&'static str, f32)>,
    /// How long the hero has been gone for good, or zero.
    pub fallen: f32,
    /// Whoever the hero fell to. They may have gone, or be somebody else's to move, before it is written on the grave.
    slayer: String,
    /// How long ago the hero was knocked out, until they are on their feet again.
    pub knocked: Option<f32>,
    pub bout: Option<party::Bout>,
    pub lesson_t: f32,
    pub ids: u32,
    pub tokens: HashMap<Who, u32>,
    pub dens: Vec<foes::Den>,
    pub den_t: f32,
    pub folk_t: f32,
    pub out_there: Vec<bool>,
    pub rolled: bool,
    pub brains: brain::Brains,
    pub drill: Option<yard::Drill>,
    pub wanted: HashMap<Who, f32>,
    pub law_where: &'static str,
    /// Which land one is in.
    pub land: &'static str,
    pub scene: Option<(Vec3, f32)>,
    pub warned: f32,
    pub calm_t: f32,
    pub look_t: f32,
    pub raid_t: f32,
    /// Seconds since those who work out of doors were last seen to.
    errand_t: f32,
    /// The attack on a town there is just now, when it was last looked at, and what one has heard of it.
    siege: Option<lore::sieges::Siege>,
    siege_t: f32,
    siege_n: u32,
    siege_heard: siege::Heard,
    bell_t: f32,
    /// And until the next monsters without a home turn up.
    stray_t: f32,
    /// The wagons near by.
    pub rigs: Vec<haul::Rig>,
    /// What wagons have left by the road for the shops: where, how it is turned, what, and for how long it has lain there.
    left: Vec<(Vec3, f32, Vec<haul::Freight>, f32)>,
    pub homes: masons::Homes,
    /// The settlements of orcs, as they stand.
    stands: tribe::Stands,
    rig_t: f32,
    pub way: Option<(f32, f32, String)>,
    pub lives: Vec<party::Life>,
    pub cup: Vec<usize>,
    pub cup_foe: Option<usize>,
    pub next_cup: (f32, usize),
    pub buddy: Option<u32>,
    /// Two players who have gone separate ways see one half of the window each.
    pub split: bool,
    pub view2: View,
    /// Best of three between the two: how long until the next round, and the score.
    pub again: (f32, [u32; 2]),
    pub work: Option<wilds::Work>,
    pub angling: Option<wilds::Angle>,
    pub camp: wilds::Camp,
    /// Camps that adventurers have pitched.
    pub bivouacs: Vec<company::Bivouac>,
    /// What is drawn on the great map so far.
    pub chart: chart::Chart,
    /// The way the hero has been walking.
    pub trailing: f32,
    pub fallen_trees: Vec<wilds::Fallen>,
    /// Boulders that were broken up, and the day others lie there.
    pub broken: Vec<(crate::world::flora::Grown, f64)>,
    pub prowl_t: f32,
    pub grow_t: f32,
    pub bindings: crate::input::Bindings,
    /// The doors of the rooms at the inn.
    pub leaves: inns::Leaves,
    pub estate: estate::Estate,
    /// The coach one goes along with.
    pub aboard: Option<coach::Aboard>,
    pub shop_fires: Vec<(Vec3, f32)>,
    pub deep: Option<depths::Deep>,
    /// The floor that will be needed next, and from which floor one came up the stairs one is on.
    coming: Option<(usize, stairs::Coming)>,
    came_up: Option<u16>,
    pub rooms: Vec<shop::Room>,

    // ---------- what is shown ----------
    pub open: Page,
    /// The pages one came through.
    pub trail: Vec<Page>,
    /// Whom one is dealing with, and how much more they want to talk.
    pub host: Option<u32>,
    /// For how long a double's host still waits.
    pub(self) host_t: f32,
    pub talker: (u32, i32),
    /// What one said oneself, out loud or in writing, to whoever one talks to.
    pub aloud: String,
    /// What was last said to one on a page.
    pub(self) spoken: String,
    pub retired: bool,
    pub selling: bool,
    /// Set while one furnishes a room.
    pub notes: Option<notes::Board>,
    pub showing: Option<decor::Showing>,
    pub offers: [Option<wilds::Offer>; 2],
    pub toast: Option<(String, f32)>,
    pub said: Option<(String, String, f32)>,
    pub notices: Vec<Notice>,
    pub gains: Vec<(String, f32)>,
    /// The name of the place one just came to, a line below it, and the colour.
    pub banner: Option<(String, String, f32, u32)>,
    pub zone_name: &'static str,
    pub black: f32,
    pub reeling: bool,
    pub boss: Who,
    /// A visit upstairs, or a word that comes a moment later.
    pub later: Vec<(f32, String, String)>,
    pub quit: bool,
    /// The server one plays on, if any, what is to be said there, and whether what happens just now came from it.
    pub net: Option<Box<online::Online>>,
    pub outbox: Vec<wire::Say>,
    pub wired: bool,
    lids: Vec<f32>,
    step: f32,
    smoke_t: f32,
    was_in: Option<bool>,
}
pub const START: f32 = 0.08;

impl Play {
    pub fn new(s: Save, w: World, a: Rc<assets::Assets>) -> Play {
        haul::prepare();
        // what players have built belongs to one world only
        if !ink::gl::is_blind() {
            lore::estates::forget();
            (0..lore::tribes::SLOTS).for_each(|i| lore::tribes::put(i, None));
        }
        let seed = (s.get("exp") as u32).wrapping_mul(31).wrapping_add(s.u("gold") * 7 + s.slot * 977 + 3) | 1;
        let cls = s.cls();
        let mut hero = Fighter::new(0, &s.name, cls, s.dressed(), false, s.level());
        hero.measure(Some(&s));
        hero.life = hero.max;
        if s.on("energy.tracked") { hero.energy = s.f("energy").clamp(0., hero.stamina); }
        if hero.is("mage") && s.on("mana.tracked") {
            hero.res = s.f("mana.left").clamp(0.,hero.pool);
            if s.f("mana.wait") > 0. { hero.buffs.insert("mana_delay",s.f("mana.wait").min(3.)); }
        }
        let sky = needs::Weather::new(&s);
        let brains = brain::Brains::load(&s);
        let mut p = Play {
            bag_selection: String::new(),
            making: 0,
            manner: 0,
            fit: Default::default(),
            studied: false, graphics: Default::default(), comfort: Default::default(), aspect: 16./9., views: [None; 2],
            men: vec![hero], foes: Vec::new(), folk: Vec::new(), talks: Vec::new(), crowd: Vec::new(), fx: Fx::new(), rng: Rng::new(seed), time: 0.0, night: 0.0, sky, wind: v3(0.8, 0., 0.5),
            view: View { course: PI, turned: PI, free: false, sight: [0.0; 2], low: 0.42, yaw: PI, pitch: -0.2, far: s.f("zoom").max(2.4), now: 5.0, pivot: Vec3::ZERO, goal: Vec3::ZERO, fov: 0.98, cam: Camera { eye: Vec3::ZERO, to: Vec3::Y, fov: 0.98 } },
            first: s.on("first"), taps: (9.0, false), god: false, shots: Vec::new(), zones: Vec::new(), hazards: Vec::new(), out: Vec::new(), cries: Vec::new(), slowmo: 0.0, shake: 0.0, pain: 0.0, dim: 0.0, lost: None, fallen: 0.0, slayer: String::new(), knocked: None, bout: None, lesson_t: 0.0,
            ids: 1, tokens: HashMap::new(), dens: Vec::new(), den_t: 0.0, folk_t: 0.0, out_there: Vec::new(), rolled: false, brains, drill: None, wanted: HashMap::new(), law_where: "empire", land: "", scene: None, warned: 0.0, calm_t: 0.0, look_t: 0.0, raid_t: 0.0, errand_t: 0.0, siege: None, siege_t: 0.0, siege_n: 0, siege_heard: Default::default(), bell_t: 0.0, stray_t: 40.0, rigs: Vec::new(), left: Vec::new(), homes: Default::default(), stands: Default::default(), rig_t: 0.0, way: None,
            lives: Vec::new(), cup: Vec::new(), cup_foe: None, next_cup: (0.0, 0), buddy: None, split: false, view2: View { course: 0.0, turned: 0.0, free: false, sight: [0.0; 2], low: 0.42, yaw: 0.0, pitch: -0.22, far: 6.6, now: 5.0, pivot: Vec3::ZERO, goal: Vec3::ZERO, fov: 1.12, cam: Camera { eye: v3(0., 3., 0.), to: Vec3::ZERO, fov: 1.12 } }, again: (0.0, [0; 2]), work: None, angling: None, camp: wilds::Camp { fire: None, tent: None }, bivouacs: Vec::new(), chart: chart::Chart::read(""), trailing: PI, fallen_trees: Vec::new(), broken: Vec::new(), prowl_t: 60.0, grow_t: 0.0, bindings: Default::default(), leaves: Default::default(), estate: Default::default(), aboard: None, shop_fires: Vec::new(), deep: None, coming: None, came_up: None, rooms: Vec::new(),
            open: Page::None, trail: Vec::new(), host: None, host_t: 0.0, talker: (0, 0), spoken: String::new(), aloud: String::new(), retired: false, selling: false, showing: None, notes: None, offers: [None, None], toast: None, said: None, notices: Vec::new(), gains: Vec::new(), banner: None, zone_name: "", black: 0.0, reeling: false, boss: Who::None, later: Vec::new(), quit: false, net: None, outbox: Vec::new(), wired: false, lids: (0..CHESTS.len()).map(|i| s.on(&format!("chest.{i}")) as u32 as f32).collect(), step: 0.0, smoke_t: 0.0, was_in: None,
            s, w, a,
        };
        p.first_steps();
        // Move legacy invisible armour into the bag once.
        if !p.s.on("off.a") && p.s.word("dress.active")!="armour" {p.strip('a');}
        if !p.s.word("dress.active").is_empty(){p.clear_suit();}
        p.layers();
        p
    }
    /// Puts everyone in their place before the first picture.
    fn first_steps(&mut self) {
        let new = !self.s.on("began");
        if new {
            self.s.set("began", 1.0);
            if self.s.away.is_none() {
                self.s.set("clock", START as f64);
            }
            for (k, v) in [("sens", 1.0), ("volume", 0.8), ("music", 0.7), ("zoom", 6.4)] {
                if !self.s.on(k) {
                    self.s.set(k, v);
                }
            }
            self.view.far = 6.4;
        }
        self.open_chart();
        let (x, z) = (self.s.f("x"), self.s.f("z"));
        let old = !new && (x, z) != (0.0, 0.0) && !self.w.solids.blocked(x, z, 0.3);
        let (x, z) = if old { (x, z) } else if self.outcast() { let h = self.w.built.spot("hollow.spawn").pos; (h.x, h.z) } else {
            match self.s.word("people") {
                "elf" => (1050., -515.),
                "beast" => (1040., 822.),
                "dwarf" => (-1570., 1588.),
                _ => (0., 88.),
            }
        };
        self.place(0, x, z);
        // whoever went to sleep upstairs wakes up there
        if let Some(l) = self.w.solids.house(x, z).filter(|_| old && self.s.on("up")) {
            self.men[0].pos.y = l.floor(x, z);
        }
        let yaw = if old { self.s.f("yaw") } else { PI };
        self.men[0].yaw = yaw;
        self.view.yaw = yaw;
        if self.s.f("life") > 0.0 && !new {
            self.men[0].life = self.s.f("life").min(self.men[0].max);
        }
        self.night = needs::night(self.s.f("clock"));
        self.refit();
        self.sync_tent();
        if self.s.on("inn.rest") {
            self.s.set("inn.rest", 0.0);
            let healed = self.can_heal(0);
            let hero = &mut self.men[0];
            if healed { hero.life = hero.max; }
            hero.res = hero.pool;
            hero.buffs.remove("mana_delay");
            hero.energy = hero.stamina;
            hero.buffs.insert("rested", 600.0);
            self.tell("Well rested · full health and resource, 25% faster recovery for ten minutes.");
        }
        self.load_rooms();
        self.furnish_yard();
        self.awaken();
        self.enroll();
        self.sync_team();
        self.arrive();
        self.view.pivot = self.men[0].pos + v3(0., 1.75, 0.);
        self.zone_name = zone(x, z);
        self.land = realm_id(realm_at(x as f64, z as f64));
        if new {
            let outcast = self.outcast();
            self.tell(if outcast { "Cinderhollow, camp of the outcasts. Follow the yellow marker to Rook." } else { "Follow the yellow marker to the Adventure Guild. The door is open." });
        }
        if !self.s.on("born") {
            let g = self.birth();
            self.open = Page::Crystal(g);
        }
        self.store();
    }
    /// After a journey everything around is made ready at once, instead of growing forth.
    pub fn arrive(&mut self) {
        let p = self.men[0].pos;
        if p.x < DEPTH {
            for _ in 0..200 {
                self.w.flora.update(p, &mut self.w.solids, 24);
                if self.w.ground.update(p, true) >= 1.0 {
                    break;
                }
            }
        }
        self.view.pivot = p + v3(0., 1.75, 0.);
        self.view.now = self.view.far.min(5.0);
        self.folk_t = 0.0;
        self.den_t = 0.0;
        self.was_in = None;
    }
    pub fn store(&mut self) {
        if self.fallen > 0.0 || !self.men[0].alive {
            return;
        }
        self.s.why("");
        // below ground the entrance is remembered, not the place: the floor is laid anew next time
        let p = match &self.deep {
            Some(d) => self.gate(d.d).1,
            None => self.men[0].pos,
        };
        let up = self.w.solids.loft(p).is_some() as u32 as f32;
        for (k, v) in [("up", up), ("x", p.x), ("z", p.z), ("yaw", self.view.yaw), ("life", self.men[0].life), ("zoom", self.view.far)] {
            self.s.set(k, v as f64);
        }
        if self.men[0].is("mage") {
            self.s.set("mana.tracked",1.);
            self.s.set("mana.left",self.men[0].res as f64);
            self.s.set("mana.wait",self.men[0].buffs.get("mana_delay").copied().unwrap_or(0.) as f64);
        }
        self.s.set("energy.tracked", 1.);
        self.s.set("energy", self.men[0].energy as f64);
        self.s.set("first", self.first as u32 as f64);
        let known = self.chart.text();
        self.s.say("charted", &known);
    }

    // ---------- things that are told ----------
    pub fn tell(&mut self, t: impl Into<String>) {
        let t = t.into();
        if self.toast.as_ref().is_none_or(|q| q.0 != t) {
            put("told", &t);
        }
        self.toast = Some((t, 3.2));
    }
    /// Where the hero is and what is around, in a line, for the log.
    pub fn bearings(&self) -> String {
        let h = &self.men[0];
        let ghosts = (self.foes.iter().filter(|f| f.ghost.is_some()).count(), self.folk.iter().filter(|f| f.ghost.is_some()).count());
        let net = self.net.as_ref().map_or("alone".into(), |n| n.standing());
        format!("{} ({}, level {}) at {:.1} {:.1} {:.1}{}, life {:.0} of {:.0}{}, {} foes and {} folk ({} and {} moved elsewhere), {} fighters, {} shots, {net}", h.name, h.cls.id, self.s.level(), h.pos.x, h.pos.y, h.pos.z, if self.zone_name.is_empty() { String::new() } else { format!(" in {}", self.zone_name) }, h.life, h.max, if h.alive { "" } else { ", down" }, self.foes.len(), self.folk.len(), ghosts.0, ghosts.1, self.men.len(), self.shots.len())
    }
    /// Advice, given at most twice.
    pub fn hint(&mut self, key: &str, t: &str) {
        let k = format!("tip.{key}");
        if self.s.get(&k) < 2.0 {
            self.s.add(&k, 1.0);
            self.tell(t);
        }
    }
    pub fn shout(&mut self, who: impl Into<String>, t: impl Into<String>) {
        let (who, t) = (who.into(), t.into());
        put("said", &format!("{who}: {t}"));
        if self.is_double() {
            // it is meant for whoever stands there
            return self.outbox.push(wire::Say::Shout { who, text: t });
        }
        // whoever is near and has that name is the one who says it
        let me = self.men[0].pos;
        if let Some(p) = self.folk.iter_mut().find(|f| f.c.name == who && (f.c.pos - me).flat() < 40.0).and_then(|f| f.person()) {
            p.anim.mouth.say(&t, 3.6);
        } else if let Some(p) = self.men.iter_mut().find(|f| f.name == who).and_then(|f| f.person_mut()) {
            p.anim.mouth.say(&t, 3.6);
        }
        self.said = Some((who, t, 3.6));
    }
    pub fn notice(&mut self, title: &str, lines: &[String]) {
        self.notices.push(Notice { title: title.into(), lines: lines.to_vec(), t: 0.0 });
    }
    pub fn loot(&mut self, name: String, n: u32, _id: &str) {
        self.gains.push((format!("+{n} {name}"), 3.0));
        if self.gains.len() > 6 {
            self.gains.remove(0);
        }
    }
    /// How many share all experience between them.
    pub fn sharers(&self) -> usize {
        self.net.as_ref().map_or(1, |n| n.sharers())
    }
    /// The hero has learnt something. In a party it is shared out among all.
    pub fn earn(&mut self, xp: impl Into<f64>) {
        let xp = xp.into() / self.sharers() as f64;
        self.learnt(|s| {
            s.add("exp", xp);
        });
    }
    pub(super) fn learnt(&mut self, what: impl FnOnce(&mut Save)) {
        let l = self.s.level();
        what(&mut self.s);
        let now = self.s.level();
        if now <= l {
            return;
        }
        let healed = self.can_heal(0);
        let f = &mut self.men[0];
        f.level = now;
        f.measure(Some(&self.s));
        if healed { f.life = f.max; }
        let p = f.pos;
        self.snd("level", None, 1.0);
        let name = self.s.name.clone();
        self.notice("Level up", &[format!("{name} has reached level {now}."), format!("+{} ability points. Open Stats with I.", (now - l) * 3)]);
        self.fx.pillar(p, 1.2, 7.0, 0xf0d27a, 0.9);
        self.rune(p, 2.4, 0xf0d27a, 1.4, Paint::Magic, 1.0);

    }
    pub fn safe(&self, p: Vec3) -> bool {
        haven(p.x, p.z) < 0.0
    }
    /// Someone has beaten a monster, an animal or a person.
    pub fn on_kill(&mut self, id: u32, o: Hit) {
        let Some(f) = self.foe(id) else { return };
        let (mut xp, mut gold, p, boss, part) = (f.c.xp as f32, f.c.gold as f32, f.c.pos, f.c.boss, (f.c.by_me / f.c.max).min(1.0));
        let kind = f.kind().map(|k| k.id);
        let animal = matches!(f.sort, foes::Sort::Animal(_));
        let wyrm = if let foes::Sort::Dragon(d) = &f.sort { Some(d.i) } else { None };
        let Who::Man(by) = o.src else { return };
        // the prey of another adventurer: a share for whoever helped
        let (rival, follows) = { let m = self.m(by); (m.rival, m.follow > self.time) };
        if rival.is_some() && !follows {
            if let Some(r) = rival {
                self.s.add(&format!("rival.{r}.xp"), xp as f64 * 0.5);
            }
            if part < 0.15 {
                return;
            }
            (xp, gold) = ((xp * part).round(), (gold * part).round());
        }
        if self.men[0].is("alchemist") {
            self.men[0].gain(14.0);
        }
        if self.men[0].buff("midas") {
            gold *= 2.0;
            self.fx.spark(p, 0xf0d27a, 16, 5.0, 0.05, 0.5, None);
        }
        self.s.add("gold", gold as f64);
        let xp = lore::growth::share(xp as f64, self.sharers());
        self.learnt(|s| {
            s.add("exp", xp);
        });
        if gold > 0.0 {
            self.loot(format!("gold, {xp} XP"), gold as u32, "");
        }
        if animal {
            self.s.add("total.animal", 1.0);
            return;
        }
        let land = self.land;
        self.fame(land, if boss { 4.0 } else { 0.12 });
        if let Some(k) = kind {
            let n=self.s.add(&format!("total.{k}"), 1.0);
            if let Some((id,v))=lore::equipment::prize(k,n as u32,self.men[0].cls.id){
                if let Some(c)=crate::lobby::wardrobe::Cloth::read(&id){
                    if v>self.s.u(&id){
                        self.s.set(&id,v as f64);
                        self.loot(format!("{} · {}",c.name(self.s.look.build.female),lore::tables::LADDER[v as usize-1]),1,&id);
                    }
                }else{self.give(&id,1);}
            }
        }
        if let Some(i) = wyrm {
            self.s.add("total.dragon", 1.0);
            if i == 3 {
                self.give("dragon", 2);
                self.give("scale", 3);
                self.shout("Vesper", "“Enough. You fight like someone who returns things. Bring me my child.” She leaves a shed tail behind.");
            } else {
                let name = dragon::WYRMS[i].name;
                self.tell(format!("{name} is slain. The whole continent felt it."));
                if i == 4 {
                    self.s.set("oathbroken", 0.0);
                    self.s.set("pact", 0.0);
                    self.notice("The sky is empty", &["Aurelion is dead. The mountain above Lightholm is quiet for the first time in four hundred years.".into(), "Nobody in the city is quite sure whether to cheer.".into()]);
                }
            }
        }
        self.store();
    }
    /// How far the hero's eyes are open, from 0 to 1. They fall shut, blink at the light, shut once more and open.
    pub fn eyelids(&self) -> f32 {
        let Some(t) = self.knocked else { return 1.0 };
        let l = [(0.0, 1.0), (0.75, 1.0), (1.2, 0.0), (2.5, 0.0), (2.95, 0.26), (3.2, 0.20), (3.45, 0.0), (3.7, 0.0), (4.15, 0.55), (4.4, 0.40), (4.55, 0.12), (4.7, 0.30), (5.4, 1.0)];
        let Some(i) = l.iter().position(|k| k.0 > t).filter(|i| *i > 0) else { return 1.0 };
        let (a, b) = (l[i - 1], l[i]);
        lerp(a.1, b.1, ease(a.0, b.0, t))
    }
    /// The hero gets up again: out of the ring, out of a cell, or not at all.
    pub fn respawn(&mut self) {
        if self.men[0].arrested {
            self.men[0].arrested = false;
            let at = self.law_where;
            let fine = self.s.get("gold").min(self.owed(at));
            self.s.why(format!("gaol {at}"));
            self.s.add("gold", -fine);
            self.s.set(&format!("debts.{at}"), 0.0);
            self.wanted.clear();
            self.shots.clear();
            self.zones.clear();
            let f = &mut self.men[0];
            f.life = (f.max * 0.6).round();
            (f.burn, f.sick, f.slow) = (0.0, 0.0, 0.0);
            self.jail();
            self.arrive();
            let line = if self.outcast() { "They throw you out through the gate. Something hits the ground beside you. It is you.".into() } else if at == "empire" { format!("You wake up in the City Gaol. They kept {fine} gold and your dignity.") } else { format!("You wake up in the gaol of {}. They kept {fine} gold and your dignity. The door is open.", seat_of(at)) };
            self.tell(line);
            self.store();
            return;
        }
        if self.fallen > 0.0 {
            // nobody comes back from this
            self.men[0].alive = false;
            self.men[0].down_t = 1e9;
            let by = self.undoing();
            self.s.bury(&by);
            self.open = Page::Legend(by);
            return;
        }
        let f = &mut self.men[0];
        f.life = f.life.max(f.max * 0.4);
        f.immune = 2.0;
    }
    /// What the hero has died of, or is about to.
    pub fn undoing(&self) -> String {
        if !self.men[0].alive && !self.slayer.is_empty() {
            return self.slayer.clone();
        }
        match self.men[0].last_foe {
            Who::None if !self.men[0].bane.is_empty() => self.men[0].bane.into(),
            w => self.name_at(w),
        }
    }
    pub fn name_at(&self, w: Who) -> String {
        match w {
            Who::None => "the wild".into(),
            Who::Man(i) => self.men.iter().find(|m| m.id == i).map_or("the wild".into(), |m| m.name.clone()),
            Who::Foe(i) => self.foe(i).map_or("the wild".into(), |f| f.c.name.clone()),
            Who::Folk(i) => self.folk.iter().find(|f| f.c.id == i).map_or("the wild".into(), |f| self.name_of(f)),
        }
    }
    /// Through a waystone. Only those who stand close by come along.
    pub fn travel_to(&mut self, x: f32, z: f32) {
        if self.men[0].pos.x > DEPTH {
            return self.tell("The waystones cannot hear you down here.");
        }
        let p = self.men[0].pos;
        let mates: Vec<u32> = self.men.iter().filter(|m| m.id > 0 && m.mate.is_some() && m.rogue == Who::None && (m.pos - p).flat() < 14.0).map(|m| m.id).collect();
        self.dismount(0);
        self.black = 1.1;
        self.place(0, x, z);
        self.arrive();
        self.view.yaw = PI;
        let q = self.men[0].pos;
        self.fx.pillar(q, 1.0, 6.0, 0x8fd0ea, 0.6);
        self.snd("blink", None, 1.0);
        for id in mates {
            let dx = self.rng.range(-1.0, 1.0);
            self.place(id, x + dx, z + 1.5);
        }
        self.store();
    }
    // ---------- one moment of the world ----------
    // Pose preparation uses the previous camera plus a small movement margin.
    // The final scene uses the current camera separately for each viewport.
    fn needs_pose(&self, pos: Vec3, radius: f32) -> bool {
        self.studied || self.views[0].is_none() || self.views.iter().flatten()
            .any(|v| v.sees(pos + Vec3::Y, radius + 0.6))
    }
    pub fn update(&mut self, raw: f32) {
        self.listen();
        let volume = |v: &View| ((v.cam.to-v.cam.eye).len() > 0.01)
            .then(|| ink::render::Frustum::camera(&v.cam, self.aspect));
        self.views = [volume(&self.view), if self.split { volume(&self.view2) } else { None }];
        // time cannot stop for one when others are there
        self.slowmo = if self.net.is_some() { 0.0 } else { (self.slowmo - raw).max(0.0) };
        let dt = raw * if self.slowmo > 0.0 { 0.18 } else { 1.0 };
        self.time += dt;
        self.s.add("age", dt as f64);
        self.w.ways.refresh();
        let t = self.time;
        self.hazards.retain(|h| h.2 > t);
        self.lesson_t -= dt;
        self.weather(dt);
        self.umbrellas();
        self.fighter(0, dt);
        self.trail_update(dt);
        self.crowd_up();
        self.party_update(dt);
        self.camps_update(dt);
        self.law(dt);
        self.drill_update(dt);
        self.foes_update(dt);
        self.folk_update(dt);
        self.press_apart();
        self.fly(dt);
        self.needs(dt);
        self.wilds_update(dt);
        self.trade_update(dt);
        self.shops_update();
        self.depths_update(dt);
        self.siege_update(dt);
        self.wrath(dt);
        self.clock(dt);
        self.leaves_update(dt);
        self.estate_update();
        self.gleam(dt);
        self.places(dt);
        self.moods(dt);
        self.fx.eye = self.view.cam.eye;
        self.fx.update(dt);
        self.shake = (self.shake - raw * 1.7).max(0.0);
        self.pain = (self.pain - raw * 1.8).max(0.0);
        self.dim = (self.dim - raw).max(0.0);
        self.black = (self.black - raw).max(0.0);
        if self.fallen > 0.0 {
            self.fallen += raw;
        }
        if let Some(k) = &mut self.knocked {
            *k += raw;
            if *k > OUT_COLD + 4.5 {
                self.knocked = None;
            }
        }
        if let Some(l) = &mut self.lost {
            l.1 += raw;
            if l.1 > 3.4 {
                self.lost = None;
            }
        }
        for l in [self.toast.as_mut().map(|t| &mut t.1), self.said.as_mut().map(|t| &mut t.2), self.banner.as_mut().map(|t| &mut t.2)].into_iter().flatten() {
            *l -= raw;
        }
        self.toast.take_if(|t| t.1 <= 0.0);
        self.said.take_if(|t| t.2 <= 0.0);
        self.banner.take_if(|t| t.2 <= 0.0);
        self.gains.iter_mut().for_each(|g| g.1 -= raw);
        self.gains.retain(|g| g.1 > 0.0);
        if let Some(n) = self.notices.first_mut() {
            n.t += raw;
            if n.t > 5.0 {
                self.notices.remove(0);
            }
        }
        let mut now = Vec::new();
        self.later.retain_mut(|l| {
            l.0 -= raw;
            if l.0 <= 0.0 {
                now.push((l.1.clone(), l.2.clone()));
            }
            l.0 > 0.0
        });
        for (a, b) in now {
            self.shout(a, b);
        }
        // Refresh the online snapshot once a second.
        self.step += raw;
        if self.step >= 1.0 {
            self.step = 0.0;
            self.store();
            if self.fallen == 0.0 {
                self.s.write();
            }
        }
        let p = self.men[0].pos;
        if p.x < DEPTH {
            self.w.ground.update(p, false);
            self.w.flora.update(p, &mut self.w.solids, 1);
            self.w.shoals.update(self.view.cam.eye, p, (self.s.get("day") + self.s.get("clock")) * needs::DAY as f64);
        }
        self.report(raw);
    }
    /// Names of places, chests that open, waystones that wake, doors that open by themselves.
    fn places(&mut self, dt: f32) {
        let p = self.men[0].pos;
        for (i, l) in self.lids.iter_mut().enumerate() {
            // whatever is far off is asked about when one comes near
            if *l >= 1.0 || (CHESTS[i][0] - p.x).abs() > 90.0 {
                continue;
            }
            if self.s.on(&format!("chest.{i}")) || self.s.on(&format!("lid.{i}")) {
                *l = (*l + dt * 3.0).min(1.0);
            }
        }
        self.charting();
        if p.x < DEPTH {
            for i in 0..SHRINES.len() {
                let (name, x, z) = SHRINES[i];
                let q = v3(x + 3.0, 0., z);
                if (q - p).flat() < 5.0 && !self.s.on(&format!("found.{i}")) {
                    self.s.why(format!("wake {i}"));
                    self.s.set(&format!("found.{i}"), 1.0);
                    let g = self.ground(q);
                    self.snd("quest", None, 1.0);
                    self.fx.pillar(g, 1.2, 8.0, 0x8fd0ea, 0.9);
                    self.chart.reveal(q.x, q.z, 240.0);
                    self.tell(format!("Waystone discovered: {name}. The land around it is on your map."));
                    self.store();
                }
            }
        }
        let mut creak = Vec::new();
        for d in &mut self.w.built.doors {
            let far = (d.mid - p).flat();
            let near = far < 4.2 || far < 40.0 && self.folk.iter().any(|f| f.c.active && !f.c.dead && (f.c.pos - d.mid).flat() < 2.4);
            if near && !d.was && d.side > 0.0 && far < 40.0 {
                creak.push(d.mid);
            }
            d.was = near;
            d.open = damp(d.open, near as u32 as f32, 5.0, dt);
        }
        for q in creak {
            self.snd("door", Some(q), 1.0);
        }
        // the land and the place one walks into
        let land = if self.below(p) { self.land } else { realm_id(realm_at(p.x as f64, p.z as f64)) };
        let z = match &self.deep {
            // on the way there or back one is told nothing yet
            _ if self.on_stairs(p) => self.zone_name,
            Some(d) => d.def().name,
            None if self.tribe_at(p).is_some() => self.tribe_at(p).unwrap().name(),
            None => match self.lot_at(p,0.).filter(|i|self.taken(*i)) {
                Some(i) if !self.rents(i) => "Rented shop",
                Some(i) if self.s.u("bench.lease")==i as u32+1 => "Your workshop",
                Some(_) => "Your shop",
                None => zone(p.x,p.z),
            },
        };
        if land != self.land {
            self.land = land;
            self.zone_name = z;
            let (name, sub, c) = land_of(land);
            self.banner = Some((name.into(), sub.into(), 4.0, c));
            self.snd("horn", None, 0.35);
        } else if z != self.zone_name {
            self.zone_name = z;
            if !z.is_empty() {
                put("place", &self.bearings());
            }
            let den = CAMPS.iter().find(|c| c.name == z);
            let sub = match den {
                Some(c) if self.s.get(&format!("fallen.{}", c.id)) <= self.s.get("age") => format!("Enemy camp · Rank {}", kind(boss_kind(c.kind)).rank),
                _ if self.tribe_at(p).is_some_and(|t| t.name() == z) => if self.tribe_at(p).unwrap().lives() { "Settlement of orcs · Rank B".into() } else { "Nobody lives here any more".into() },
                _ if self.safe(p) => "Safe ground".into(),
                _ => String::new(),
            };
            if !z.is_empty() {
                self.banner = Some((z.into(), sub, 2.6, 0xfff6e4));
            }
        }
        // whoever is the greatest danger just now
        let boss = |f: &&foes::Foe| f.c.boss && f.c.active && !f.c.dead && (f.c.pos - p).flat() < 75.0 && match &f.sort {
            foes::Sort::Dragon(d) => d.angry(),
            _ => f.fighting(),
        };
        self.boss = self.foes.iter().filter(boss).min_by(|a, b| (a.c.pos - p).flat().total_cmp(&(b.c.pos - p).flat())).map_or(Who::None, |f| f.who());
        if self.boss == Who::None {
            if let Some(b) = self.bout.as_ref().filter(|b| b.two[0] == 0) {
                self.boss = Who::Man(b.two[1]);
            }
        }
    }
    /// How far a chest stands open.
    pub fn lid(&self, i: usize) -> f32 {
        self.lids[i]
    }
    /// The nearest place to this where somebody can stand: not in a wall, not in a gap one cannot get out of,
    /// and not where somebody else is standing.
    pub fn free_place(&self, p: Vec3, r: f32) -> Vec3 {
        let room = indoors(p.x, p.z).is_some();
        let taken = |q: Vec3| self.folk.iter().any(|f| !f.c.dead && !f.gone && !f.hidden() && (f.c.pos - q).flat() < 0.85) || self.men.iter().any(|m| m.alive && !m.gone && (m.pos - q).flat() < 0.75);
        let open = |q: Vec3| {
            let ways = (0..8).filter(|i| {
                let d = Vec3::heading(*i as f32 * PI / 4.0);
                [0.6, 1.2].iter().all(|k| !self.w.solids.blocked(q.x + d.x * k, q.z + d.z * k, 0.25))
            }).count();
            ways >= 3
        };
        let good = |q: Vec3| !self.w.solids.blocked(q.x, q.z, r) && indoors(q.x, q.z).is_some() == room && open(q) && (q.x > DEPTH || self.height(q.x, q.z) > WATER - 0.4);
        let mut spare = None;
        for k in 0..220 {
            // a spiral outwards, a step at a time
            let t = k as f32;
            let q = p + Vec3::heading(t * 2.39996) * (0.42 * t.sqrt());
            if good(q) {
                if !taken(q) {
                    return v3(q.x, self.height(q.x, q.z), q.z);
                }
                spare = spare.or(Some(q));
            }
        }
        spare.map_or(p, |q| v3(q.x, self.height(q.x, q.z), q.z))
    }
    /// Bodies take up room: nobody walks through anybody.
    fn press_apart(&mut self) {
        struct Body {
            w: Who,
            p: Vec3,
            r: f32,
            give: f32,
            h: f32,
            air: f32,
            dash: bool,
        }
        let me = self.men[0].pos;
        let mut l: Vec<Body> = Vec::new();
        // whoever sits, on a chair or on a coach, stays where they sit
        for f in self.men.iter().filter(|f| f.alive && !f.playing(&crate::actors::clips::SITCHAIR)) {
            l.push(Body { w: f.who(), p: f.pos, r: if f.mount.is_some() { 0.75 } else { 0.4 } * if f.buff("giant") { 1.5 } else { 1.0 }, give: if f.id == 0 { 0.5 } else { 0.7 }, h: f.height, air: f.air, dash: f.dash.is_some() });
        }
        for r in self.rigs.iter().filter(|r| r.stands.is_empty()) {
            // a wagon and its horse go where they go
            let mut add = |p: Vec3, r: f32| l.push(Body { w: Who::None, p, r, give: 0.0, h: 2.0, air: 0.0, dash: false });
            for z in [-0.95, 0.0, 0.95] {
                add(r.side(0.0, 0.0, z), 0.95);
            }
            if r.h.stage != lore::wagons::Stage::Lost {
                let d = Vec3::heading(r.yaw);
                add(r.horse - d * 0.5, 0.55);
                add(r.horse + d * 0.6, 0.5);
            }
        }
        for f in self.folk.iter().filter(|f| f.c.active && !f.c.dead && !f.hidden() && f.seat <= 0.0 && (f.c.pos - me).flat() < 75.0) {
            let firm = f.d.keeper || f.d.sit || f.d.named || f.d.always || f.role == folk::Role::Guard && f.foe == Who::None && f.d.walk.is_empty();
            l.push(Body { w: f.who(), p: f.c.pos, r: 0.4, give: if firm { 0.0 } else { 0.06 }, h: 2.0, air: 0.0, dash: false });
        }
        for f in self.foes.iter().filter(|f| f.c.active && !f.c.dead && f.fly.is_none() && f.c.air < 2.5) {
            let c = &f.c;
            let mut add = |p, r, give| l.push(Body { w: f.who(), p, r, give, h: c.height, air: c.air, dash: false });
            match &f.sort {
                foes::Sort::Dragon(_) => {
                    add(c.pos, 2.9, 0.0);
                    add(c.pos + Vec3::heading(c.yaw) * 3.1, 1.8, 0.0);
                }
                foes::Sort::Dummy(_) => add(c.pos, c.r, 0.0),
                foes::Sort::Animal(_) => add(c.pos, c.r * 0.75, 0.7),
                _ => add(c.pos, c.r * 0.85, (0.55 / c.weight.max(0.1)).min(0.6)),
            }
        }
        // Sweep the horizontal axis instead of comparing every pair in town.
        // Keep a fixed order for resolving the candidate pairs.
        let n = l.len();
        let mut order: Vec<_> = (0..n).collect();
        order.sort_unstable_by(|&a,&b| l[a].p.x.total_cmp(&l[b].p.x).then(a.cmp(&b)));
        let max_r = l.iter().map(|b| b.r).fold(0.0, f32::max);
        let mut pairs = Vec::new();
        for (k, &i) in order.iter().enumerate() {
            for &j in &order[k+1..] {
                if l[j].p.x - l[i].p.x > l[i].r + max_r + 0.5 { break; }
                if (l[i].p.z-l[j].p.z).abs() <= l[i].r + l[j].r + 0.5 {
                    pairs.push((i.min(j), i.max(j)));
                }
            }
        }
        pairs.sort_unstable();
        for (i,j) in pairs {
            let (a, b) = (&l[i], &l[j]);
            if a.w == b.w || a.air > 2.2 || b.air > 2.2 || (a.dash || b.dash) && matches!((a.w, b.w), (Who::Man(_), Who::Foe(_)) | (Who::Foe(_), Who::Man(_))) {
                continue;
            }
            let r = a.r + b.r;
            let d = (a.p - b.p).scale(v3(1., 0., 1.));
            if d.x.abs() > r || d.z.abs() > r || (a.p.y - b.p.y).abs() > a.h.max(b.h) * 0.85 {
                continue;
            }
            let gap = d.flat();
            let sum = a.give + b.give;
            if gap >= r || sum == 0.0 {
                continue;
            }
            let d = if gap < 0.001 { v3((i as f32 * 2.4).sin(), 0., (i as f32 * 2.4).cos()) } else { d * (1.0 / gap) };
            let push = d * (r - gap);
            let (ka, kb) = (a.give / sum, b.give / sum);
            l[i].p += push * ka;
            l[j].p -= push * kb;
        }
        // a dragon has two bodies but gives way to nobody, so the first entry of everyone is enough
        for b in &l {
            if b.give == 0.0 {
                continue;
            }
            let (p, air, r) = match b.w {
                Who::Man(id) => {
                    let Some(f) = self.men.iter_mut().find(|m| m.id == id) else { continue };
                    (&mut f.pos, f.air, 0.32)
                }
                w => {
                    let Some(c) = self.creature(w) else { continue };
                    let (air, r) = (c.air, (c.r * 0.7).min(1.0));
                    let (mut p, to) = (c.pos, b.p);
                    if (to - p).flat() > 0.002 {
                        let (dx, dz) = (to.x - p.x, to.z - p.z);
                        self.w.solids.walk(&mut p, dx, dz, r);
                        p.y = self.w.solids.footing(p - Vec3::Y * air) + air;
                        if let Some(c) = self.creature(w) {
                            c.pos = p;
                        }
                    }
                    continue;
                }
            };
            let q = *p;
            let (dx, dz, y) = (b.p.x - q.x, b.p.z - q.z, q.y);
            if dx.hypot(dz) > 0.002 {
                self.w.solids.walk(p, dx, dz, r);
                if air > 0.0 {
                    p.y = y;
                }
            }
        }
    }
    /// Who has an umbrella up: never in a fight, on horseback, in the water or below a roof.
    fn umbrellas(&mut self) {
        let wet = self.sky.rain > 0.25 && !self.sky.inside;
        let mine = data::UMBRELLAS.iter().find(|u| u.0 == self.s.word("umbrella")).map(|u| u.0);
        let up = self.s.on("brolly") && !self.sky.inside && self.bout.is_none();
        let h = &mut self.men[0];
        let ok = up && h.alive && h.mount.is_none() && h.calm > 1.2 && !h.busy() && h.guard <= 0.0;
        h.umbrella = if ok { mine } else { None };
        for f in &mut self.folk {
            let own = 1 + ((f.d.x * 12.9 + f.d.z * 78.2).sin().abs() * 1000.0) as usize;
            let has = (own % 5 < 3 && !f.d.walk.is_empty() || f.d.named && !f.d.sit && f.d.job.is_empty()) && f.role != folk::Role::Guard && indoors(f.c.pos.x, f.c.pos.z).is_none();
            f.umbrella = (wet && has && f.state == folk::Calm::Calm && !f.c.dead).then(|| data::UMBRELLAS[own % 5].0);
        }
    }
    /// Leaves, fireflies, smoke from the chimneys: small life in the air.
    fn moods(&mut self, dt: f32) {
        let p = self.men[0].pos;
        let deep = self.below(p);
        self.smoke_t -= dt;
        if self.smoke_t < 0.0 && !deep {
            self.smoke_t = 0.32;
            self.pin_notes();
            let w = v3(0.5, 1.1, 0.25) + self.wind * 0.1;
            for c in self.w.built.chimneys.iter().filter(|c| (**c - p).flat() < 90.0) {
                if self.rng.f() < 0.55 {
                    let s = self.rng.range(0.3, 0.55);
                    self.fx.drift(*c, w, s * 0.7, s * 0.4, 0.0, 3.4, hex(0xc9c3c0), 0.8, Shape::Puff);
                }
            }
        }
        let caul = self.w.built.spot("cauldron").pos;
        if (caul - p).flat() < 14.0 && self.rng.f() < dt * 9.0 {
            self.fx.puff(caul, &[0xc9e27a, 0xa6d25a], Cloud { n: 1, size: 0.14, rise: 1.1, speed: 0.25, spread: 0.4, life: 1.0, ..Default::default() });
        }
        for (q, size) in self.fires().collect::<Vec<_>>() {
            if (q - p).flat() < 45.0 && self.rng.f() < dt * 14.0 {
                self.fx.flame(q, size);
            }
        }
        if self.sky.inside {
            return;
        }
        let b = if p.y > 34.0 { Biome::Snow } else { biome(p.x as f64, p.z as f64) };
        let snow = b == Biome::Snow;
        let r = &mut self.rng;
        let at = v3(p.x + r.range(-22.0, 22.0), 0., p.z + r.range(-22.0, 22.0));
        let (k, h, c, spin) = (r.f(), r.range(2.0, 9.0), r.below(3), r.range(0.0, 6.0));
        let y = self.w.solids.height(at.x, at.z);
        if self.sky.rain < 0.5 && k < dt * 16.0 {
            let l: [u32; 3] = match b {
                Biome::Snow => [0xf4f8fa; 3],
                Biome::Autumn | Biome::Wheat => [0xd0843a, 0xc2622f, 0xdba545],
                Biome::Savanna => [0xd8b56a, 0xc9a35a, 0xa89048],
                Biome::Elven => [0xa8d8c0, 0xd8f5ff, 0xdccb86],
                Biome::Coast => [0xb18fbd, 0xdfe6ea, 0x9a78ac],
                Biome::Deep => [0x7aa05a, 0x93b052, 0x6b8a4a],
                _ => [0xefb9bf, 0xf2ccd0, 0x93b052],
            };
            let v = self.wind * 0.6 + v3(spin.sin() * 0.3, if snow { -1.3 } else { -0.62 }, spin.cos() * 0.3);
            if snow { self.fx.mote(v3(at.x, y + h, at.z), v, 0.06, h / 1.3, l[c]) } else { self.fx.leaf(v3(at.x, y + h, at.z), v, h / 0.62, l[c]) }
        }
        if (self.night > 0.35 || b == Biome::Elven) && !snow && k > 1.0 - dt * 9.0 {
            self.fx.mote(v3(at.x, y + 0.6 + h * 0.1, at.z), v3(spin.sin() * 0.4, 0.12, spin.cos() * 0.4), 0.045, 2.4, 0xf3f0a0);
        }
    }

    // ---------- the camera ----------
    pub fn look(&mut self, dt: f32) {
        // on the stairs the ceiling slopes, and whatever looks for walls minds it as well. The way there is narrow
        let shaft = self.w.solids.shaft(self.men[0].pos).map(|(s, q)| s.along([q.x, q.y, q.z]));
        let deep = self.deep.as_ref().filter(|_| shaft.is_none()).map(|d| d.roof(self.men[0].pos));
        let p = &self.men[0];
        let v = &mut self.view;
        let up = if p.mount.is_some() { 1.1 } else { 0.0 } + if p.buff("giant") { 0.9 } else { 0.0 };
        let hall = crate::world::built::indoors_at(p.pos);
        let roof = deep.or(hall.map(|h| h.0 + h.1));
        let calm = !self.comfort.rush;
        let fast = if calm { 0.0 } else { self.fx.speed };
        let rush = !calm && (p.rush && p.vel.flat() > 5.6 || p.sprint && p.vel.flat() > 7.0);
        let friend = self.buddy.and_then(|id| self.men.iter().find(|m| m.id == id)).map(|m| m.pos);
        let solo = friend.is_none() || self.split;
        if self.first && !p.buff("giant") && friend.is_none() {
            let head = p.person().map_or(p.pos.y + 1.6 * p.look.stature_ratio(), |q| q.at(HEAD, v3(0., 0.13, 0.)).y);
            let y = if (v.pivot.y - head).abs() > 0.6 { head } else { damp(v.pivot.y, head, 26.0, dt) };
            // the eyes sit a hand's breadth in front of the neck, and come forward over the chest when one bends the head
            let out = 0.15 + 0.10 * ease(0.3, 1.2, -v.pitch) + 0.05 * (p.vel.flat() / 7.0).min(1.0);
            v.pivot = v3(p.pos.x, y, p.pos.z) + Vec3::heading(v.yaw) * out * p.look.stature_ratio();
            v.now = 0.0;
            v.fov = damp(v.fov, 1.29 + if rush { 0.09 } else { 0.0 } - if p.draw.is_some() { 0.24 } else { 0.0 }, 9.0, dt);
        } else {
            let to = p.pos + v3(0., 1.75 * p.look.stature_ratio() + up - p.air * 0.3, 0.);
            // two who walk together share the middle
            let to = friend.filter(|_| !solo).map_or(to, |q| to.lerp(q + v3(0., 1.7, 0.), 0.5));
            v.pivot = if (v.pivot - to).len() > 6.0 || (v.goal - to).len() > 6.0 { to } else {
                v3(trail(v.pivot.x, v.goal.x, to.x, 22.0, dt), trail(v.pivot.y, v.goal.y, to.y, 12.0, dt), trail(v.pivot.z, v.goal.z, to.z, 22.0, dt))
            };
            v.goal = to;
            let boss = self.boss != Who::None;
            let dragon = matches!(self.boss, Who::Foe(i) if self.foes.iter().any(|f| f.c.id == i && matches!(f.sort, foes::Sort::Dragon(_))));
            let mut want = v.far + if dragon { 6.0 } else if boss { 2.0 } else { 0.0 } + if p.mount.is_some() { 1.6 } else { 0.0 } - if p.draw.is_some() { 2.2 } else { 0.0 };
            if let Some(q) = friend.filter(|_| !solo) {
                want += (q - p.pos).flat() * 0.8;
            }
            if hall.is_some() {
                want = want.min(5.2);
            }
            if let Some(d) = shaft {
                want = lerp(want, want.min(3.4), ease(0.0, 4.5, d));
            }
            // Looking up, the camera goes down in front of one's feet and sees one from below. Whoever takes aim has the sky
            // free instead: then it stays down by the ground and only turns upwards.
            v.low = damp(v.low, if p.draw.is_some() || boss || p.calm < 2.0 || !solo { 0.42 } else { 1.18 }, 5.0, dt);
            let pitch = v.pitch.min(v.low);
            let d = v3(v.yaw.sin() * pitch.cos(), pitch.sin(), v.yaw.cos() * pitch.cos());
            let right = v3(-v.yaw.cos(), 0., v.yaw.sin());
            let out = v.beside(solo, p.draw.is_some());
            let t = self.w.solids.clear(v.pivot, v.pivot + right * out, 0.18);
            let side = v.pivot + right * out * t;
            want = want.max(1.0);
            let mut len = want * self.w.solids.clear(side, side - d * want, 0.22);
            if let Some(r) = roof.filter(|_| d.y < -0.01) {
                len = len.min(((r - 0.5 - side.y) / -d.y).max(0.7));
            }
            // and it comes nearer rather than going into the ground
            if d.y > 0.05 {
                let (x, z) = (side.x - d.x * len, side.z - d.z * len);
                let ground = self.w.solids.footing(v3(x, side.y, z)).min(p.pos.y + 0.6);
                // nor under the water, unless one is all the way down there oneself
                let ground = if x < DEPTH && ground < WATER && p.pos.y + 1.2 > WATER { WATER } else { ground };
                len = len.min(((side.y - ground - LOWEST) / d.y).max(0.9));
            }
            v.now = if len < v.now { len } else { damp(v.now, len, 4.0, dt) };
            v.fov = damp(v.fov, 0.98 + fast * 0.157 + if !calm && p.mount.is_some() && p.vel.flat() > 13.0 { 0.14 } else if rush { 0.07 } else { 0.0 }, 9.0, dt);
        }
        self.fx.speed = (self.fx.speed - dt * 2.6).max(0.0);
        let v = &self.view;
        let d = v3(v.yaw.sin() * v.pitch.cos(), v.pitch.sin(), v.yaw.cos() * v.pitch.cos());
        let right = v3(-v.yaw.cos(), 0., v.yaw.sin());
        let low = v.pitch.min(v.low);
        let back = v3(v.yaw.sin() * low.cos(), low.sin(), v.yaw.cos() * low.cos());
        let k = (self.shake * self.shake * 0.9 + self.shake * 0.12) * self.comfort.shake;
        let t = self.time * 61.0;
        let jolt = right * ((t.sin() + (t * 2.3).sin()) * 0.25 * k) + v3(0., ((t * 1.7).cos() + (t * 2.9).sin()) * 0.25 * k, 0.);
        let breath = v3(0., (self.time * 1.1).sin() * 0.012, 0.);
        let first = self.first && !self.men[0].buff("giant") && friend.is_none();
        let eye = if first {
            v.pivot + jolt * 0.5
        } else {
            let out = v.beside(solo, self.men[0].draw.is_some());
            let offset = right * (out * (v.now / 2.0).min(1.0));
            let side = v.pivot + offset * self.w.solids.clear(v.pivot, v.pivot + offset, 0.18);
            side - back * v.now + jolt + breath
        };
        let floor = self.w.solids.footing(eye) + LOWEST;
        let eye = v3(eye.x, eye.y.max(floor.min(eye.y + 2.0)), eye.z);
        self.view.cam = Camera { eye, to: eye + d, fov: self.comfort.wide(self.view.fov) };
        self.look_after(dt);
    }
    /// The second player's half of the window.
    fn look_after(&mut self, dt: f32) {
        let Some(b) = self.buddy.and_then(|id| self.men.iter().find(|m| m.id == id)) else {
            self.split = false;
            return;
        };
        let apart = (b.pos - self.men[0].pos).flat();
        let was = self.split;
        self.split = apart > if was { 13.0 } else { 17.0 };
        let to = b.pos + v3(0., 1.75 * b.look.stature_ratio() + if b.mount.is_some() { 1.1 } else { 0.0 }, 0.);
        let v = &mut self.view2;
        if !was {
            (v.pivot, v.yaw) = (to, self.view.yaw);
        }
        if !was {
            v.goal = to;
        }
        v.pivot = v3(trail(v.pivot.x, v.goal.x, to.x, 22.0, dt), trail(v.pivot.y, v.goal.y, to.y, 22.0, dt), trail(v.pivot.z, v.goal.z, to.z, 22.0, dt));
        v.goal = to;
        let d = v3(v.yaw.sin() * v.pitch.cos(), v.pitch.sin(), v.yaw.cos() * v.pitch.cos());
        let len = v.far * self.w.solids.clear(v.pivot, v.pivot - d * v.far, 0.22);
        v.now = if len < v.now { len } else { damp(v.now, len, 4.0, dt) };
        let eye = v.pivot - d * v.now;
        let floor = self.w.solids.footing(eye) + 0.35;
        let eye = v3(eye.x, eye.y.max(floor.min(eye.y + 2.0)), eye.z);
        v.cam = Camera { eye, to: eye + d, fov: self.comfort.wide(v.fov) };
    }
    /// Whom the hero points at, and where.
    pub fn aim(&mut self) {
        let cam = Mat4::perspective(self.view.cam.fov, self.aspect, 0.1, 200.0) * Mat4::look(self.view.cam.eye, self.view.cam.to);
        let (yaw, p) = (self.view.yaw, self.men[0].pos);
        let (mut best, mut score, mut near, mut nd) = (Who::None, 0.11, Who::None, 1e9);
        for (m,hostile) in self.candidates(0) {
            let w = m.who;
            let d = (m.pos - p).flat();
            if d > 65.0 {
                continue;
            }
            let off = turn(yaw, (m.pos - p).yaw()).abs();
            if off < 1.4 && d < 24.0 && hostile && d + off * 6.0 < nd && self.w.solids.sight(self.view.cam.eye, m.mid()) {
                nd = d + off * 6.0;
                near = w;
            }
            let (x, y, z) = cam.project(m.mid());
            if z <= 0.1 || x.abs() > 1. || y.abs() > 1. {
                continue;
            }
            let e = if hostile { 0.0 } else { 0.035 } + ((x * self.aspect).hypot(y) - (m.r + 0.5) / d.max(4.0) * 1.4).max(0.0);
            if e < score && self.w.solids.sight(self.view.cam.eye, m.mid()) {
                (score, best) = (e, w);
            }
        }
        let c = &self.view.cam;
        let ray = (c.to - c.eye).norm();
        let mut at = c.eye + ray * 60.0;
        let mut d = 0.25;
        while d < 60.0 {
            let q = c.eye + ray * d;
            if q.y < self.w.solids.footing(q + Vec3::Y * 0.6) {
                let (mut lo, mut hi) = ((d - 1.2).max(0.0), d);
                for _ in 0..6 {
                    let mid = (lo + hi) * 0.5;
                    let hit = c.eye + ray * mid;
                    if hit.y < self.w.solids.footing(hit + Vec3::Y * 0.6) { hi = mid; } else { lo = mid; }
                }
                at = c.eye + ray * hi;
                break;
            }
            d += 1.2;
        }
        let f = &mut self.men[0];
        (f.aim_yaw, f.target, f.near, f.aim_at) = (yaw, best, near, at);
    }
}
/// The leader of a camp of some sort.
pub fn boss_kind(kind: &str) -> &'static str {
    match kind {
        "goblin" => "chief",
        "orc" => "general",
        "bandit" => "banditking",
        _ => "general",
    }
}
pub fn seat_of(realm: &str) -> &'static str {
    match realm {
        "dwarf" => "Khazrun",
        "elf" => "Sylvanor",
        "beast" => "Thornfang",
        "human" => "Lastlight Keep",
        _ => "Lightholm",
    }
}
/// A land's name, what is said at its border, and its colour.
pub fn land_of(id: &str) -> (&'static str, &'static str, u32) {
    match id {
        "dwarf" => ("Kharad", "Mountain halls of the Dwarves", 0xf2bc72),
        "elf" => ("Elowyn", "Realm of the Elves", 0x8fd0bd),
        "beast" => ("Rukhara", "Clans of the Beastfolk", 0xedbb7a),
        "human" => ("Lastlight", "Kingdom at the Edge of the World", 0xa5bde4),
        _ => ("The Eldorian Empire", "Welcome back across the border", 0xe0a79a),
    }
}

#[cfg(test)]
mod view_tests {
    use super::*;
    fn view() -> View {
        View { yaw: 0.0, course: 0.0, turned: 0.0, free: false, sight: [0.0; 2], low: 0.42, pitch: 0.0, far: 4.0, now: 4.0, pivot: Vec3::ZERO, goal: Vec3::ZERO, fov: 1.0, cam: Camera { eye: Vec3::ZERO, to: Vec3::Y, fov: 1.0 } }
    }
    fn look(v: &mut View, by: f32, walks: bool, faces: bool, t: f32) {
        // as the mouse does it: the view turns, and whoever turned it says so
        (v.yaw, v.turned) = (v.yaw + by, v.turned + by);
        for _ in 0..(t * 60.0) as usize {
            v.steer(walks, faces, 1.0 / 60.0);
        }
    }
    #[test]
    fn eyes_and_head_turn_first_and_the_body_comes_after() {
        let mut v = view();
        // one who stands looks aside without turning, as far as the neck goes
        look(&mut v, NECK * 0.9, false, false, 2.0);
        assert_eq!(v.course, 0.0);
        // and from there on the body comes along, and what is ahead with it
        look(&mut v, 1.0, false, false, 2.0);
        assert!((turn(v.course, v.yaw) - NECK).abs() < 0.02, "{} behind {}", v.course, v.yaw);
        // walking one ends up going where one looks, and in a fight that takes no time at all
        look(&mut v, 0.0, true, false, 2.0);
        assert!(turn(v.course, v.yaw).abs() < 0.01);
        look(&mut v, 1.0, false, true, 0.2);
        assert!(turn(v.course, v.yaw).abs() < 0.02);
        // with the key held down one looks round without the body minding
        v.free = true;
        let before = v.course;
        look(&mut v, 2.5, true, false, 1.0);
        assert_eq!(v.course, before);
    }
}
