//! What the hero builds out in the country (`lore::estates`): choosing what, marking out where, bringing wood and stone, and
//! doing it, stroke by stroke, the same way the villagers do. Anybody may lend a hand, and it stands there for everybody.

use super::sheet::{b, bad, button, Block, Sheet};
use super::wilds::{Deed, Work};
use super::*;
use crate::actors::clips::*;
use crate::actors::gestures::FORGE;
use crate::world::built::cottages::spot;
use crate::world::built::steading;
use crate::world::map::{road, shore, soil};
use lore::estates::{self, half, wares, ALL, NOWHERE};
use lore::names::{family, Lie};
use lore::sites::{self, Kind, Phase, Site, HALF, HOUSE, JOBS};
use std::collections::HashMap;

/// How near the ground one works on one has to be, and how near the door of a house.
const BESIDE: f32 = 2.4;
/// So many blows at a time.
const BLOWS: usize = 6;

/// Something that the hero is about to mark out: what, how it is turned besides facing them, and where that is just now.
pub struct Siting {
    pub kind: Kind,
    pub turned: u8,
    pub site: Site,
    /// What speaks against it.
    pub wrong: Option<&'static str>,
    mesh: Option<(Site, bool, ink::gl::Mesh)>,
}
/// What the hero has to know of what players have built.
#[derive(Default)]
pub struct Estate {
    pub siting: Option<Siting>,
    /// The pegs around whatever is marked out and hardly begun.
    pegs: HashMap<usize, ink::gl::Mesh>,
    /// The town one is in.
    town: Option<usize>,
}

/// Whether the ground is good for it: level, dry, and nobody's road. The server asks the same.
pub fn ground(k: Kind, s: &Site) -> Result<(), &'static str> {
    let [a, b] = half(k);
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for i in -3..=3 {
        for j in -3..=3 {
            let q = s.at(a * i as f32 / 3.0, b * j as f32 / 3.0);
            let (x, z) = (q[0] as f64, q[1] as f64);
            if road(x, z).min(lore::routes::verge(x, z) + 1.0) < 3.6 { return Err("The wagons need this road."); }
            let y = soil(q[0], q[1]);
            if y < WATER + 0.7 || shore(x, z) < 12.0 { return Err("The ground is too wet here."); }
            (low, high) = (low.min(y), high.max(y));
        }
    }
    if high - low > if k == Kind::House { 2.8 } else { 1.7 } { return Err("The ground is too steep here."); }
    Ok(())
}
/// What the land is like where a town lies, for its name.
pub fn lie(x: f32, z: f32) -> Lie {
    let y = soil(x, z);
    let around: Vec<f32> = (0..16).map(|i| { let d = Vec3::heading(i as f32 * PI / 8.0) * if i % 2 == 0 { 70.0 } else { 130.0 }; soil(x + d.x, z + d.z) }).collect();
    let wet = around.iter().filter(|h| **h < WATER).count();
    let mean = around.iter().sum::<f32>() / around.len() as f32;
    if shore(x as f64, z as f64) < 160.0 { return Lie::Coast; }
    if wet >= 2 { return Lie::Water; }
    if y > mean + 5.0 { return Lie::Hill; }
    if y < mean - 4.0 { return Lie::Valley; }
    match biome(x as f64, z as f64) {
        Biome::Snow => Lie::Snow,
        Biome::Savanna => Lie::Savanna,
        Biome::Elven => Lie::Elven,
        Biome::Deep | Biome::Mint | Biome::Autumn => Lie::Wood,
        Biome::Coast => Lie::Coast,
        _ => Lie::Plain,
    }
}
fn title(k: Kind, family: &str) -> String {
    if k == Kind::House && !family.is_empty() { format!("The {family} house") } else { wares(k).name.to_string() }
}

impl Play {
    // ---------- choosing what and where ----------
    /// Begins to look for a place for something.
    pub fn site_out(&mut self, k: Kind) {
        if k == Kind::House && family(self.s.word("family")).is_none() {
            return self.tell("Write your family’s name first. It goes over the door.");
        }
        self.close();
        self.dismount(0);
        self.estate.siting = Some(Siting { kind: k, turned: 0, site: Site { place: NOWHERE, x: 0.0, z: 0.0, turn: 0 }, wrong: None, mesh: None });
        self.siting_update();
    }
    /// Where it would stand just now: in front of the hero, with its front towards them, and stakes at the end of stakes.
    fn siting_update(&mut self) {
        let Some(q) = &self.estate.siting else { return };
        let (k, turned) = (q.kind, q.turned);
        let [a, c] = half(k);
        let (p, yaw) = (self.men[0].pos, self.view.yaw);
        let quarter = ((yaw + PI) / (PI * 0.5)).round().rem_euclid(4.0) as u8;
        let turn = (quarter + turned) % 4;
        let deep = if turned % 2 == 0 { c } else { a };
        let mid = p + Vec3::heading(yaw) * (deep + if k == Kind::House { 3.6 } else { 2.2 });
        let snap = |v: f32| (v * 5.0).round() * 0.2;
        let mut s = Site { place: NOWHERE, x: snap(mid.x), z: snap(mid.z), turn };
        if matches!(k, Kind::Fence | Kind::Gate) {
            // the nearest loose end of what stands there already, straight on or round a corner
            let ends = |s: &Site| [-1.0f32, 1.0].map(|e| s.at(e * a, 0.0));
            let mut best = (2.2f32, None);
            for (_, o, t) in estates::all(&self.s).filter(|q| matches!(q.1, Kind::Fence | Kind::Gate) && (q.2.x - s.x).hypot(q.2.z - s.z) < 9.0) {
                let _ = o;
                for (e, f) in ends(&t).into_iter().flat_map(|e| ends(&s).map(|f| (e, f))) {
                    let d = (e[0] - f[0]).hypot(e[1] - f[1]);
                    if d < best.0 {
                        best = (d, Some([s.x + e[0] - f[0], s.z + e[1] - f[1]]));
                    }
                }
            }
            if let Some([x, z]) = best.1 { (s.x, s.z) = (x, z); }
        }
        let wrong = if p.x > DEPTH || self.w.solids.house(p.x, p.z).is_some() { Some("Not in here.") } else { estates::room_for(&self.s, k, &s).and_then(|_| ground(k, &s)).err() }
            .or_else(|| PEAKS.iter().any(|q| (q.x as f32 - s.x).hypot(q.z as f32 - s.z) < 60.0).then_some("Not here."));
        let q = self.estate.siting.as_mut().unwrap();
        (q.site, q.wrong) = (s, wrong);
        let good = wrong.is_none();
        if !ink::gl::is_blind() && q.mesh.as_ref().is_none_or(|m| m.0 != s || m.1 != good) {
            q.mesh = Some((s, good, steading::pegs(s.x, s.z, s.turn, half(k), good).upload()));
        }
    }
    /// The keys while one looks for a place. Whether they are taken.
    pub(super) fn siting_keys(&mut self, input: &crate::input::Input) -> bool {
        use ink::platform::key;
        let k = |c: u16| input.hit.contains(&c);
        let Some(q) = &mut self.estate.siting else { return false };
        if k(key::R) {
            q.turned = (q.turned + 1) % 4;
            self.snd("page", None, 0.5);
        } else if k(key::ESC) || input.pressed[1] || k(key::L) {
            self.estate.siting = None;
        } else if k(key::E) || input.pressed[0] {
            self.mark_out();
        }
        true
    }
    /// What the line below says while one looks for a place.
    pub(super) fn siting_line(&self) -> Option<String> {
        let q = self.estate.siting.as_ref()?;
        Some(match q.wrong {
            Some(t) => format!("{t}  ·  R turns it, Esc lets it be"),
            None => format!("Mark out the {} here  ·  R turns it, Esc lets it be", wares(q.kind).name.to_lowercase()),
        })
    }
    pub fn mark_out(&mut self) {
        let Some(q) = &self.estate.siting else { return };
        if let Some(t) = q.wrong {
            self.snd("deny", None, 1.0);
            return self.tell(t);
        }
        let (k, s) = (q.kind, q.site);
        let name = if k == Kind::House { family(self.s.word("family")).unwrap_or_default() } else { String::new() };
        let why = format!("found {} {:.2} {:.2} {} {name}", wares(k).id, s.x, s.z, s.turn).trim_end().to_string();
        if self.net.is_some() {
            self.s.does(why);
            self.s.why("");
        } else {
            let (by, now) = (self.s.name.clone(), self.today());
            if let Err(t) = estates::found(&mut self.s, &by, &name, k, s, now) {
                self.snd("deny", None, 1.0);
                return self.tell(t);
            }
        }
        self.snd("chop", None, 0.8);
        // stakes go on where the last ones ended
        if !matches!(k, Kind::Fence) { self.estate.siting = None; }
        let [log, stone] = sites_need(k);
        self.hint("build", &format!("Marked out. It takes {log} wood and {stone} stone. Fell trees and break boulders (E), bring it here, and build."));
    }

    // ---------- the work ----------
    /// What of all that the hero stands beside: its number, what it is and where.
    fn estate_here(&self) -> Option<(usize, Kind, Site)> {
        let p = self.men[0].pos;
        if p.x > DEPTH { return None; }
        estates::all(&self.s).map(|(i, k, s)| (s.beyond(if k == Kind::House { [HALF[0] + 0.4, HALF[1] + 0.4] } else { half(k) }, p.x - offset(k, &s)[0], p.z - offset(k, &s)[1]), i, k, s)).filter(|q| q.0 < BESIDE).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| (q.1, q.2, q.3))
    }
    /// What one can do there, and where the hand goes.
    pub fn estate_offer(&self) -> Option<(Vec3, String, Deed)> {
        let near = self.estate_here();
        // from the string around it one can carry things in, and for the rest one steps up to the walls
        let at = self.men[0].pos;
        let (id, k, s) = near.or_else(|| estates::all(&self.s).find(|q| at.x < DEPTH && q.1 == Kind::House && q.2.beyond(half(q.1), at.x, at.z) < 1.2 && self.works(JOBS + q.0).is_some()))?;
        let close = near.is_some();
        let n = JOBS + id;
        let p = self.men[0].pos;
        let who = title(k, self.s.word(&estates::key(id, "name")));
        if let Some(w) = self.works(n) {
            let lacks = estates::lacks(&self.s, id);
            let have = [self.s.have("log"), self.s.have("stone")];
            let near = v3(p.x, p.y, p.z);
            let what = |l: [u32; 2]| [(l[0], "wood"), (l[1], "stone")].iter().filter(|q| q.0 > 0).map(|q| format!("{} {}", q.0, q.1)).collect::<Vec<_>>().join(" and ");
            let bring = [lacks[0].min(have[0]), lacks[1].min(have[1])];
            // first whatever stops the work, or all of it at once
            if bring[0] + bring[1] > 0 && (w.lacks().is_some() || w.w == 0) {
                return Some((near, format!("{who} · bring {}", what(bring)), Deed::Bring(id)));
            }
            let k = w.w * 100 / sites::work(n).max(1);
            if w.lacks().is_some() {
                return Some((near, format!("{who} · {k} % · needs {}", what(lacks)), Deed::Plot(id)));
            }
            if !close { return Some((near, format!("{who} · {k} % · step up to the walls to build"), Deed::Plot(id))); }
            return Some((near, format!("{who} · {k} % · build"), Deed::Raise(id)));
        }
        if k == Kind::House {
            let q = s.porch();
            if (p.x - q[0]).hypot(p.z - q[1]) < BESIDE {
                return Some((v3(q[0], p.y, q[1]), if self.mine(id) { format!("{who} · your home") } else { who }, Deed::Plot(id)));
            }
        }
        None
    }
    fn mine(&self, id: usize) -> bool {
        estates::owner(&self.s, id) == self.s.name
    }
    pub fn bring_stuff(&mut self, id: usize) {
        let lacks = estates::lacks(&self.s, id);
        self.s.why(format!("bring {id}"));
        for (what, most) in ["log", "stone"].into_iter().zip(lacks) {
            let part = most.min(self.s.have(what));
            if part == 0 { continue; }
            self.give(what, -(part as i32));
            let k = estates::key(id, what);
            let v = self.s.get(&k) + part as f64;
            // the server says the same in a moment
            self.s.put(&k, v);
        }
        self.s.why("");
        self.snd("drop", None, 1.0);
        let yaw = self.men[0].yaw;
        self.act(0, "do.lay", &SETDOWN, Do { face: Some(yaw), walk: 0.0, still: true, ..Default::default() });
        self.store();
    }
    /// Some blows at what is being built, with whatever that takes just now.
    pub fn build_on(&mut self, id: usize) {
        let Some(w) = self.works(JOBS + id).filter(|w| w.lacks().is_none()) else { return };
        if !self.hands_free() || self.men[0].calm < 1.5 { return self.tell("Not now."); }
        let (tool, clip): (&'static str, &'static Clip) = match w.phase() {
            Phase::Digging => ("tool.pickaxe", &MINE),
            Phase::Footing | Phase::Paving => ("", &GATHER),
            _ => ("hand.hammer", &FORGE),
        };
        let (_, k, s) = match self.estate_here() { Some(q) if q.0 == id => q, _ => return };
        let c = offset(k, &s);
        // towards the nearest of its walls
        let p = self.men[0].pos;
        let [a, b] = if k == Kind::House { HALF } else { half(k) };
        let (a, b) = if s.turn % 2 == 0 { (a, b) } else { (b, a) };
        let to = v3(p.x.clamp(s.x + c[0] - a, s.x + c[0] + a), p.y, p.z.clamp(s.z + c[1] - b, s.z + c[1] + b));
        let to = if (to - p).flat() < 0.1 { spot(JOBS + id, Vec3::ZERO) } else { to };
        self.toil(Work::Raise(id), "do.raise", tool, clip, to, if tool.is_empty() { BLOWS / 2 } else { BLOWS });
    }
    /// One blow has fallen. Whether there is anything left to do.
    pub(super) fn a_blow(&mut self, id: usize) -> bool {
        let n = JOBS + id;
        let Some(w) = self.works(n).filter(|w| w.lacks().is_none()) else { return false };
        let p = self.men[0].pos;
        let q = p + Vec3::heading(self.men[0].yaw) * 0.8 + v3(0., 0.9, 0.);
        match w.phase() {
            Phase::Digging => {
                self.snd("stone", Some(p), 0.5);
                self.fx.chunk(q - v3(0., 0.7, 0.), hex(0x7d5a44), 6, 2.6, 0.08, 0.7);
            }
            Phase::Footing | Phase::Paving => {
                self.snd("stone", Some(p), 0.7);
                self.fx.chunk(q - v3(0., 0.5, 0.), hex(0x9c958e), 3, 1.6, 0.05, 0.5);
            }
            _ => {
                self.snd("chop", Some(p), 0.9);
                self.fx.chunk(q, hex(0xc9a06a), 4, 2.4, 0.05, 0.6);
            }
        }
        if self.net.is_some() {
            self.s.does(format!("stroke {id}"));
            self.earn(2);
            self.s.why("");
            return true;
        }
        self.earn(2);
        let now = self.today();
        for _ in 0..lore::deeds::BLOWS {
            if sites::stroke(&mut self.s, n, now) {
                self.finished(id);
                self.estate_told();
                return false;
            }
        }
        true
    }
    /// What has come of what stands by now, when nobody but the hero decides that.
    pub fn estate_told(&mut self) {
        let told = estates::settle(&mut self.s, &lie);
        if told.is_empty() { return; }
        // whoever reads that is told its name already
        let p = self.men[0].pos;
        self.estate.town = estates::towns(&self.s).find(|t| (t.x - p.x).hypot(t.z - p.z) < estates::REACH - 25.0).map(|t| t.id);
        told.into_iter().for_each(|t| self.notice("A new town", &[t]));
    }
    fn finished(&mut self, id: usize) {
        let who = title(estates::own(JOBS + id).0, self.s.word(&estates::key(id, "name")));
        self.snd("quest", None, 1.0);
        self.tell(format!("{who} is finished."));
        self.store();
    }
    /// Takes down something of one's own.
    pub fn tear_down(&mut self, id: usize) {
        if !self.mine(id) { return; }
        self.s.why(format!("raze {id}"));
        let l = match self.works(JOBS + id) {
            Some(_) => [self.s.u(&estates::key(id, "log")), self.s.u(&estates::key(id, "stone"))],
            None => sites::used(JOBS + id, sites::work(JOBS + id)).map(|v| v / 2),
        };
        for (what, v) in ["log", "stone"].into_iter().zip(l) {
            if v > 0 { self.give(what, v as i32); }
        }
        if l == [0, 0] { self.s.does(format!("raze {id}")); }
        self.s.why("");
        if self.net.is_none() {
            estates::raze(&mut self.s, id);
            self.estate_told();
        }
        self.close();
        self.snd("timber", None, 0.8);
        self.store();
    }
    /// By the door of a house of one's own.
    pub fn at_home(&self) -> bool {
        let p = self.men[0].pos;
        p.x < DEPTH && estates::all(&self.s).any(|(i, k, s)| k == Kind::House && self.s.on(&estates::key(i, "d")) && self.mine(i) && { let q = s.porch(); (p.x - q[0]).hypot(p.z - q[1]) < 3.2 })
    }

    // ---------- once a moment ----------
    pub(super) fn estate_update(&mut self) {
        if self.open != Page::None || self.men[0].mount.is_some() || !self.men[0].alive || self.men[0].calm < 1.0 { self.estate.siting = None; }
        self.siting_update();
        let p = self.men[0].pos;
        // the name of a town that players have founded, as one walks into it
        let here = if p.x > DEPTH { None } else { estates::towns(&self.s).find(|t| (t.x - p.x).hypot(t.z - p.z) < estates::REACH - if self.estate.town == Some(t.id) { 0.0 } else { 25.0 }) };
        let id = here.as_ref().map(|t| t.id);
        if id != self.estate.town {
            self.estate.town = id;
            if let Some(t) = here {
                let land = estates::land_of(&self.s, t.id).map_or(String::new(), |l| format!(" · {}", l.1));
                self.banner = Some((t.name, format!("{} house{}{land}", t.n, if t.n == 1 { "" } else { "s" }), 4.0, 0xf2c14e));
            }
        }
        if ink::gl::is_blind() { return; }
        let l: Vec<(usize, Kind, Site)> = estates::all(&self.s).filter(|q| (q.2.x - p.x).hypot(q.2.z - p.z) < 120.0 && self.works(JOBS + q.0).is_some_and(|w| w.w * 4 < sites::work(w.n))).collect();
        self.estate.pegs.retain(|i, _| l.iter().any(|q| q.0 == *i));
        for (i, k, s) in l {
            self.estate.pegs.entry(i).or_insert_with(|| steading::pegs(s.x, s.z, s.turn, half(k), true).upload());
        }
    }
    pub(super) fn draw_estate<'a>(&'a self, s: &mut Scene<'a>) {
        for (i, m) in &self.estate.pegs {
            let q = estates::own(JOBS + i).1;
            let p = v3(q.x, soil(q.x, q.z), q.z);
            self.a.model(s, m, Mat4::ID, p, 9.0);
        }
        if let Some((q, _, m)) = self.estate.siting.as_ref().and_then(|q| q.mesh.as_ref()) {
            let p = v3(q.x, soil(q.x, q.z), q.z);
            self.a.model(s, m, Mat4::ID, p, 9.0);
        }
    }

    // ---------- the pages ----------
    pub(super) fn build_page(&mut self) -> Sheet {
        let name = self.s.word("family").to_string();
        let named = family(&name).is_some();
        let things = ALL.iter().map(|w| {
            let [log, stone] = sites_need(w.kind);
            let k = w.kind;
            let need = |id: &str, n: u32, t: &str| format!("{t} {} / {n}", self.s.have(id).min(n));
            let text = [(log, "log", "wood"), (stone, "stone", "stone")].into_iter().filter(|q| q.0 > 0).map(|q| need(q.1, q.0, q.2)).collect::<Vec<_>>().join("  ·  ");
            sheet::row(w.name, w.what, text, move |p| p.site_out(k)).off(k == Kind::House && !named)
        }).collect();
        let l: Vec<_> = estates::all(&self.s).filter(|q| self.mine(q.0)).map(|(i, k, s)| {
            let km = (s.x - self.men[0].pos.x).hypot(s.z - self.men[0].pos.z);
            let how = self.works(JOBS + i).map_or("finished".to_string(), |w| format!("{} %", w.w * 100 / sites::work(w.n).max(1)));
            sheet::row(title(k, self.s.word(&estates::key(i, "name"))), format!("{km:.0} m from here"), how, move |p| p.go(Page::Plot(i)))
        }).collect();
        let mut body = vec![
            Block::P("Out in the country, away from towns and villages, the ground belongs to whoever builds on it.".into()),
            Block::Soft("Choose something and where it is to stand (R turns it, E marks it out). Bring wood and stone, and build with E. Fell trees with an axe or a saw, break boulders with a pickaxe, or buy both at a village store. Others can help.".into()),
            Block::Input("Family", name),
        ];
        body.push(if named { Block::Soft("Your family’s name goes over the door. Where two families are neighbours a town begins, and it is named after them.".into()) } else { Block::Soft(bad("A house needs a family’s name: letters only, one word.")) });
        body.push(Block::List(things));
        if !l.is_empty() {
            body.push(Block::Head("Yours".into()));
            body.push(Block::List(l));
        }
        let l: Vec<_> = estates::towns(&self.s).map(|t| {
            let land = estates::land_of(&self.s, t.id).map_or(String::new(), |l| l.1);
            sheet::row(t.name, land, format!("{} houses", t.n), |_| {}).off(true)
        }).collect();
        if !l.is_empty() {
            body.push(Block::Head("Towns that people have founded".into()));
            body.push(Block::List(l));
        }
        Sheet::new("Building", body, vec![]).tab(8)
    }
    pub(super) fn plot_page(&mut self, id: usize) -> Option<Sheet> {
        let (k, s) = estates::read(&self.s, id)?;
        let n = JOBS + id;
        let who = title(k, self.s.word(&estates::key(id, "name")));
        let by = estates::owner(&self.s, id);
        let mine = by == self.s.name;
        let mut opts = Vec::new();
        let mut body = Vec::new();
        if let Some(w) = self.works(n) {
            let [log, stone] = estates::lacks(&self.s, id);
            body.push(Block::P(format!("{} % done.{}", w.w * 100 / sites::work(n).max(1), if log + stone > 0 { format!(" It still takes {log} wood and {stone} stone.") } else { " Everything it takes lies there.".into() })));
            body.push(Block::Soft(format!("{} began it. Anybody may help.", b(&by))));
        } else {
            body.push(Block::P(if mine { "It stands, and it is yours.".into() } else { format!("{} built it.", b(&by)) }));
            if k == Kind::House && mine && self.at_home() {
                opts.push(button("Rest and log out", |p| p.go(Page::Rest(true))));
            }
        }
        if let Some(t) = estates::towns(&self.s).find(|t| (t.x - s.x).hypot(t.z - s.z) < estates::REACH) {
            body.push(Block::Soft(format!("It belongs to {}.", t.name)));
        }
        if mine {
            let near = (self.men[0].pos - v3(s.x, 0., s.z)).flat() < 12.0;
            opts.push(button("Tear it down", move |p| p.go(Page::Raze(id))).off(!near));
        }
        Some(Sheet::new(who, body, opts))
    }
    pub(super) fn raze_page(&mut self, id: usize) -> Option<Sheet> {
        let (k, _) = estates::read(&self.s, id)?;
        let who = title(k, self.s.word(&estates::key(id, "name")));
        let back = if self.works(JOBS + id).is_some() { "You get back what lies there." } else { "You get back half of the wood and stone. It is gone for everybody, and cannot be undone." };
        Some(Sheet::new(format!("Tear down {who}?"), vec![Block::P(back.into())], vec![button("Leave it", |p| p.back()), button("Tear it down", move |p| p.tear_down(id))]))
    }
}
/// How many logs and stones all of it takes.
fn sites_need(k: Kind) -> [u32; 2] {
    sites::parts_of(k).iter().fold([0, 0], |a, p| [a[0] + p.2, a[1] + p.3])
}
/// How far from the middle of its plot something stands.
fn offset(k: Kind, s: &Site) -> [f32; 2] {
    if k != Kind::House { return [0.0; 2]; }
    let q = s.at(HOUSE[0], HOUSE[1]);
    [q[0] - s.x, q[1] - s.z]
}

#[cfg(test)]
mod told {
    use super::*;
    use crate::save::Save;
    /// Out in the country, where it is level enough for everything that there is.
    fn country() -> (f32, f32) {
        let b = Save::fresh("Nobody", "hunter", "elf");
        let fine = |x: f32, z: f32| { let s = Site { place: NOWHERE, x, z, turn: 0 }; estates::room_for(&b, Kind::House, &s).is_ok() && ground(Kind::House, &s).is_ok() };
        (0..14400).map(|i| (-1800.0 + (i % 120) as f32 * 30.0, -1800.0 + (i / 120) as f32 * 30.0)).find(|(x, z)| (0..12).all(|k| fine(x + (k % 4) as f32 * 9.0, z + (k / 4) as f32 * 9.0))).expect("level ground")
    }
    fn after(p: &mut Play, secs: f32) {
        for _ in 0..(secs * 5.0) as usize { p.homes_update(0.2); }
    }
    /// Walks straight ahead, and says how far that was.
    fn pushes(p: &mut Play, from: Vec3, yaw: f32) -> f32 {
        let mut q = from;
        q.y = p.w.solids.height(q.x, q.z);
        for _ in 0..80 {
            let d = Vec3::heading(yaw) * 0.08;
            p.w.solids.walk(&mut q, d.x, d.z, 0.31);
            q.y = p.w.solids.height(q.x, q.z);
        }
        (q - from).flat()
    }
    #[test]
    fn a_hero_builds_a_home_out_of_nothing() {
        ink::gl::blind();
        let f = crate::ui::fonts();
        let w = World::new(&f[2], &f[0], &mut |_| {});
        let mut p = Box::new(Play::new(Save::fresh("Ada", "hunter", "elf"), w, std::rc::Rc::new(assets::Assets::new())));
        p.time = 5.0;
        let (x, z) = country();
        p.men[0].pos = v3(x, p.w.solids.height(x, z), z + 9.0);
        (p.view.yaw, p.men[0].yaw) = (PI, PI);
        // a house wants a name
        p.site_out(Kind::House);
        assert!(p.estate.siting.is_none());
        p.s.say("family", "Berg");
        p.site_out(Kind::House);
        let q = p.estate.siting.as_ref().unwrap();
        assert!(q.wrong.is_none(), "{:?}", q.wrong);
        assert!((q.site.x - x).abs() < 0.3 && (q.site.z - z).abs() < 2.0 && q.site.turn == 0, "it looks at whoever builds it: {:?}", q.site);
        p.mark_out();
        after(&mut p, 0.6);
        let (id, k, s) = estates::all(&p.s).next().unwrap();
        assert_eq!((id, k), (0, Kind::House));
        p.men[0].pos.z = s.z + 5.4;
        assert!(p.estate_here().is_none() && matches!(p.estate_offer(), Some((_, t, Deed::Plot(0))) if t.contains("step up")));
        // it cannot stand twice in one place
        p.men[0].pos.z = z + 9.0;
        p.site_out(Kind::House);
        assert!(p.estate.siting.as_ref().unwrap().wrong.is_some());
        p.estate.siting = None;
        p.men[0].pos.z = s.z + 4.0;
        // the hole is dug first, and after that it takes stones
        for _ in 0..200 { if !p.a_blow(id) { break; } }
        assert!(p.works(JOBS).unwrap().lacks().is_some() && matches!(p.estate_offer(), Some((_, t, Deed::Plot(0))) if t.contains("needs")));
        for (k, n) in [("log", 70), ("stone", 40)] { p.give(k, n); }
        assert!(matches!(p.estate_offer(), Some((_, _, Deed::Bring(0)))));
        p.bring_stuff(id);
        let [log, stone] = sites_need(Kind::House);
        assert_eq!((p.s.have("log"), p.s.have("stone")), (70 - log, 40 - stone));
        assert!(matches!(p.estate_offer(), Some((_, _, Deed::Raise(0)))));
        let exp = p.s.get("exp") + p.s.get("lv") * 1e6;
        let mut n = 0;
        while p.a_blow(id) {
            n += 1;
            if n % 9 == 0 { after(&mut p, 0.6); }
            assert!(n < 400);
        }
        after(&mut p, 0.6);
        assert!(p.works(JOBS).is_none() && p.s.on("own.0.d") && p.s.get("exp") + p.s.get("lv") * 1e6 > exp);
        // it is a house now: solid, and a home by its door
        let c = offset(k, &s);
        assert!(pushes(&mut p, v3(s.x + c[0] - 8.0, 0., s.z + c[1]), PI * 0.5) < 4.6, "one walks through the wall");
        let door = s.porch();
        p.men[0].pos = v3(door[0], p.w.solids.height(door[0], door[1]), door[1]);
        assert!(p.at_home());
        assert!(matches!(p.estate_offer(), Some((_, t, Deed::Plot(0))) if t.contains("Berg") && t.contains("your home")));
        assert!(p.plot_page(0).is_some() && p.raze_page(0).is_some());
        p.build_page();
        // a row of stakes with a gate in it, each at the end of the last
        p.men[0].pos = v3(x + 14.0, 0., z + 10.0);
        p.view.yaw = PI;
        for k in [Kind::Fence, Kind::Gate, Kind::Well, Kind::Lantern] {
            p.site_out(k);
            let q = p.estate.siting.as_ref().unwrap();
            assert!(q.wrong.is_none(), "{k:?}: {:?}", q.wrong);
            p.mark_out();
            p.estate.siting = None;
            p.men[0].pos.x += if k == Kind::Fence { 4.4 } else { 5.6 };
        }
        let l: Vec<_> = estates::all(&p.s).collect();
        assert!((l[2].2.x - l[1].2.x - 4.8).abs() < 0.01 && (l[2].2.z - l[1].2.z).abs() < 0.01, "they do not fit: {:?} and {:?}", l[1].2, l[2].2);
        for (i, k, _) in &l[1..] {
            let [log, stone] = sites_need(*k);
            p.s.set(&estates::key(*i, "log"), log as f64);
            p.s.set(&estates::key(*i, "stone"), stone as f64);
            let mut n = 0;
            while p.a_blow(*i) { n += 1; assert!(n < 100); }
        }
        after(&mut p, 0.6);
        let to = |i: usize, dx: f32| v3(l[i].2.x + dx, 0., l[i].2.z + 3.0);
        assert!(pushes(&mut p, to(1, 0.0), PI) < 3.0, "one walks through the stakes");
        assert!(pushes(&mut p, to(1, -2.1), PI) < 3.0 && pushes(&mut p, to(1, 2.3), PI) < 3.0, "at an end of them");
        assert!(pushes(&mut p, to(2, 0.0), PI) > 5.5, "nobody gets through the gate");
        assert!(pushes(&mut p, to(3, 0.0), PI) < 3.0, "one walks into the well");
        p.men[0].pos = to(3, 0.0) - v3(0., 0., 1.2);
        assert!(p.water_near().is_some_and(|w| w.1), "a well is there to drink from");
        // whoever takes it down gets half of it back, and the ground is free again
        p.men[0].pos = v3(door[0], 0., door[1]);
        let had = p.s.have("log");
        p.tear_down(0);
        after(&mut p, 0.6);
        assert_eq!(p.s.have("log"), had + log / 2);
        assert!(estates::read(&p.s, 0).is_none() && pushes(&mut p, v3(s.x + c[0] - 5.0, 0., s.z + c[1]), PI * 0.5) > 5.5);
        for n in 0..5 { estates::put(JOBS + n, None); }
    }
}
