//! Going along with a coach (`lore::wagons::COACHES`): one pays whoever drives it, climbs up under the cloth and sits there until
//! it has arrived, or until one has had enough. What comes for the coach on the way comes for everybody on it.

use super::haul::Rig;
use super::sheet::{button, row, Block, Sheet};
use super::*;
use crate::actors::clips::SITCHAIR;
use lore::routes::{name, way, VILLAGES};
use lore::wagons::{self, coach, fare, Stage};

/// Somebody on their way: with which coach, and where to.
#[derive(Clone, Copy, Debug)]
pub struct Aboard {
    pub n: usize,
    pub to: usize,
    /// Which side one sits on.
    side: f32,
    t: f32,
    /// Which way the coach went a moment ago.
    yaw: Option<f32>,
}
/// On the bench under the cloth, seen from the middle of the wagon, with the feet on the floor.
const SEAT: Vec3 = v3(0.42, 0.84, -0.62);
/// Where one climbs down.
const DOWN: [Vec3; 5] = [v3(0.0, 0., -2.7), v3(-1.9, 0., -1.0), v3(1.9, 0., -1.0), v3(-1.9, 0., 0.8), v3(1.9, 0., 0.8)];

fn minutes(secs: f32) -> String {
    match secs as u32 { 0..=9 => "at once".into(), s @ 10..=59 => format!("in {} seconds", s / 10 * 10), s => format!("in {} minutes", (s + 30) / 60) }
}
impl Play {
    /// The coach that stands beside the hero, and where it goes from here.
    fn coach_here(&self) -> Option<(&Rig, usize)> {
        let p = self.men[0].pos;
        let r = self.rigs.iter().filter(|r| r.n >= lore::routes::PLACES && !r.h.moves() && r.h.stage != Stage::Lost).find(|r| (r.at - p).flat() < 3.4)?;
        // whoever drives it has to be there
        self.folk.iter().find(|f| haul::wagon_of(f.i) == Some(r.n)).filter(|f| !f.c.dead && !f.hidden())?;
        Some((r, if r.h.stage == Stage::Unloading { r.h.home } else { r.h.to }))
    }
    /// How long before a coach leaves the place where it stands.
    fn waits_yet(&self, r: &Rig) -> f32 {
        match r.h.stage {
            Stage::Unloading => (wagons::STAY - r.h.t).max(0.0),
            Stage::Hitching => (wagons::HITCH - r.h.t).max(0.0),
            _ => wagons::leaves_in(&self.s, r.n, self.today()).unwrap_or(0.0) + wagons::HITCH,
        }
    }
    /// What the line says that offers a seat, or the way down again.
    pub(super) fn coach_offer(&self) -> Option<(String, wilds::Deed)> {
        if let Some(a) = &self.aboard {
            let left = self.rig(a.n).map_or(0.0, |r| {
                let rest = |s: f32| (s - r.h.s).max(0.0) / r.h.pace;
                let half = r.h.half();
                if r.h.moves() { rest(if a.to == r.h.to { half } else { r.h.round() }) } else { self.waits_yet(r) }
            });
            let r = self.rig(a.n)?;
            return Some((if r.h.moves() { format!("Climb down  ·  {} {}", name(a.to), minutes(left)) } else { format!("Climb down  ·  leaves for {} {}", name(a.to), minutes(left)) }, wilds::Deed::Alight));
        }
        let (r, to) = self.coach_here()?;
        Some((format!("Ride to {} · {} gold  ·  leaves {}", name(to), fare(r.n), minutes(self.waits_yet(r))), wilds::Deed::Ride(r.n)))
    }
    pub fn climb_up(&mut self, n: usize) {
        let Some((_, to)) = self.coach_here().filter(|q| q.0.n == n) else { return self.tell("It has left.") };
        let cost = fare(n);
        if self.s.get("gold") < cost as f64 { return self.tell(format!("A seat costs {cost} gold.")); }
        if self.men[0].busy() || !self.hands_free() { return self.tell("Not now."); }
        self.dismount(0);
        self.s.why(format!("fare {n}"));
        self.pay(cost);
        self.s.why("");
        let side = if self.time as u32 % 2 == 0 { 1.0 } else { -1.0 };
        self.aboard = Some(Aboard { n, to, side, t: 0.0, yaw: None });
        self.snd("creak", None, 0.8);
        self.hint("coach", "You are on your way. Look around as you like. E or Space takes you down again, wherever you are.");
        self.store();
    }
    /// Down from the coach, on whichever side there is room.
    pub fn alight(&mut self) {
        let Some(a) = self.aboard.take() else { return };
        let to = self.rig(a.n).map(|r| DOWN.map(|q| r.side(q.x, 0., q.z)));
        if let Some(q) = to.and_then(|l| l.into_iter().find(|q| !self.w.solids.blocked(q.x, q.z, 0.4)).or(Some(l[0]))) {
            self.men[0].pos = v3(q.x, self.height(q.x, q.z), q.z);
        }
        let f = &mut self.men[0];
        (f.vel, f.air, f.vy) = (Vec3::ZERO, 0.0, 0.0);
        f.stop();
        self.snd("land", None, 0.6);
    }
    /// The hero sits, and goes where the coach goes. Whether they do.
    pub(super) fn sits_aboard(&mut self, dt: f32) -> bool {
        let Some(a) = self.aboard else { return false };
        let Some((at, yaw, v, h)) = self.rig(a.n).map(|r| (r.on_it(v3(SEAT.x * a.side, SEAT.y, SEAT.z)), r.yaw, r.v, r.h)) else {
            self.aboard = None;
            return false;
        };
        let there = match h.stage {
            Stage::Unloading => h.to == a.to,
            Stage::Done => h.home == a.to,
            _ => false,
        };
        if !self.men[0].alive || h.stage == Stage::Lost || there {
            self.alight();
            if there {
                self.tell(format!("{}. Here we are.", name(a.to)));
                self.store();
            } else if h.stage == Stage::Lost {
                self.tell("Nobody holds the reins any more.");
            }
            return false;
        }
        // one looks where one looked, as seen from the bench, when the road bends
        if let Some(a) = &mut self.aboard {
            a.t += dt;
            self.view.yaw += a.yaw.map_or(0.0, |was| turn(was, yaw));
            a.yaw = Some(yaw);
        }
        let f = &mut self.men[0];
        f.pos = at;
        // with one's back to the side, looking across
        f.yaw = yaw - a.side * PI * 0.5;
        (f.vel, f.push, f.air, f.vy, f.drop) = (Vec3::heading(yaw) * v, Vec3::ZERO, 0.0, 0.0, 0.0);
        (f.sprint, f.rush, f.dash, f.draw) = (false, false, None, None);
        if !f.playing(&SITCHAIR) { f.play(&SITCHAIR, 1.0); }
        self.stand(0, dt, true);
        true
    }
    /// The keys that count on a coach. Whether they are taken.
    pub(super) fn coach_keys(&mut self, input: &crate::input::Input) -> bool {
        use ink::platform::key;
        if self.aboard.is_none() || self.open != Page::None { return false; }
        if input.hit.contains(&key::E) || input.hit.contains(&key::SPACE) {
            self.alight();
            return true;
        }
        false
    }
    pub(super) fn about_the_coach(&self, n: usize) -> String {
        let Some((a, b)) = coach(n) else { return String::new() };
        match self.rig(n).map(|r| r.h.stage) {
            Some(Stage::Unloading) => format!("Back to {} in a moment. {} gold, and you sit in the dry.", name(a), fare(n)),
            _ => format!("{} and back, all day long. {} gold for a seat. If something comes out of the woods, hold on to the bench and not to me.", name(b), fare(n)),
        }
    }
    /// The coaches that stop in the town one is in.
    pub(super) fn coaches_page(&mut self) -> Sheet {
        let p = self.men[0].pos;
        let here = (0..VILLAGES).min_by(|a, b| { let far = |n: usize| { let (x, z) = lore::routes::middle(n); (x - p.x).hypot(z - p.z) }; far(*a).total_cmp(&far(*b)) }).unwrap_or(0);
        let now = self.today();
        let mut l: Vec<(f32, sheet::Row)> = (lore::routes::PLACES..wagons::ALL).filter_map(|n| {
            let (to, secs) = wagons::next(&self.s, n, here, now)?;
            let long = way(here, to)?.len();
            let k = Play::ident(&people::PEOPLE[haul::driver(n)]);
            let dead = self.s.on(&format!("{k}.n")) && self.s.get("day") < self.s.get(&k);
            Some((secs, row(format!("To {}", name(to)), format!("{:.1} km, about {} minutes on the road", long / 1000.0, (long / 5.0 / 60.0).ceil()), if dead { "Nobody drives it just now".into() } else { format!("{} gold · leaves {}", fare(n), minutes(secs)) }, |_| {}).off(true)))
        }).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        Sheet::new(format!("Coaches from {}", name(here)), vec![
            Block::P("They stop by the posts with a horseshoe, beside the road outside of the town.".into()),
            Block::List(l.into_iter().map(|q| q.1).collect()),
            Block::Soft("The last ones leave before it is dark. It is safer than walking, and not safe.".into()),
        ], vec![button("Back", |p| p.back())])
    }
}

#[cfg(test)]
mod told {
    use super::*;
    use crate::save::Save;
    fn play() -> Box<Play> {
        ink::gl::blind();
        let f = crate::ui::fonts();
        let w = World::new(&f[2], &f[0], &mut |_| {});
        let mut p = Box::new(Play::new(Save::fresh("Nobody", "hunter", "human"), w, std::rc::Rc::new(assets::Assets::new())));
        p.s.set("clock", 0.1);
        p.s.set("day", 2.0);
        p.s.set("gold", 100.0);
        p.update(1.0 / 30.0);
        p
    }
    /// Every line has a post at both ends, and nobody waits in a wall.
    #[test]
    fn there_is_a_post_wherever_a_coach_stops() {
        let p = play();
        assert_eq!(p.w.built.stops.len(), wagons::COACHES.len() * 2, "{:?}", p.w.built.stops.iter().map(|q| (name(q.town), name(q.to))).collect::<Vec<_>>());
        for q in &p.w.built.stops {
            let (x, z) = lore::routes::middle(q.town);
            assert!((q.at.x - x).hypot(q.at.z - z) < 260.0, "{}: {:?}", name(q.town), q.at);
        }
        // whoever is in a town finds a coach to somewhere, and all of them hang together
        let mut seen = vec![0usize];
        while let Some(t) = wagons::COACHES.iter().flat_map(|c| [(c.0, c.1), (c.1, c.0)]).find(|c| seen.contains(&c.0) && !seen.contains(&c.1)) { seen.push(t.1); }
        assert_eq!(seen.len(), VILLAGES);
    }
    /// Somebody pays, sits down, and gets off in another town, without having been anywhere else than on the bench.
    #[test]
    fn a_hero_goes_along_to_another_town() {
        let mut p = play();
        let n = lore::routes::PLACES + 6;
        let (a, b) = coach(n).unwrap();
        let q = wagons::Haul::parked(n, &p.s).unwrap().at();
        let come = |p: &mut Play, q: Vec3| { p.men[0].pos = v3(q.x, p.height(q.x, q.z), q.z); };
        come(&mut p, v3(q[0] + 1.6, 0., q[1] + 1.6));
        let step = |p: &mut Play, k: usize| for _ in 0..k { p.foes.clear(); p.dens.clear(); p.s.set("food", 90.0); p.s.set("water", 90.0); p.update(1.0 / 30.0); };
        step(&mut p, 45);
        let (r, to) = p.coach_here().map(|(r, to)| (r.n, to)).expect("the coach is there, and somebody drives it");
        assert_eq!((r, to), (n, b));
        p.climb_up(n);
        assert!(p.aboard.is_some() && p.s.get("gold") == 100.0 - fare(n) as f64);
        let long = way(a, b).unwrap().len();
        let (mut last, mut secs, mut rolled) = (p.men[0].pos, 0.0, 0.0f32);
        while p.aboard.is_some() && secs < 900.0 {
            step(&mut p, 1);
            secs += 1.0 / 30.0;
            let at = p.men[0].pos;
            if p.aboard.is_none() { break; }
            assert!((at - last).len() < 0.75 || secs < 0.2, "a jump of {} after {secs} s", (at - last).len());
            rolled += (at - last).flat();
            last = at;
            let r = p.rig(n).unwrap();
            assert!((r.at - at).flat() < 1.2 && p.men[0].playing(&SITCHAIR));
        }
        let (x, z) = lore::routes::middle(b);
        println!("{rolled:.0} m of {long:.0} in {secs:.0} s, to {:?}", p.men[0].pos);
        assert!(p.aboard.is_none() && rolled > long * 0.8 && (p.men[0].pos.x - x).hypot(p.men[0].pos.z - z) < 260.0, "one ends up at {:?}", p.men[0].pos);
        assert!(p.men[0].air < 0.1 && !p.w.solids.blocked(p.men[0].pos.x, p.men[0].pos.z, 0.2));
        // it stands there, and goes home again: up, and down in the middle of nowhere
        assert_eq!(p.coach_here().map(|q| q.1), Some(a));
        p.climb_up(n);
        step(&mut p, 30 * 130);
        assert!(p.aboard.is_some() && p.rig(n).unwrap().h.moves());
        p.alight();
        let was = p.men[0].pos;
        step(&mut p, 30);
        assert!(p.aboard.is_none() && (p.men[0].pos - was).flat() < 1.0 && (p.men[0].pos.y - p.height(was.x, was.z)).abs() < 1.0);
    }
}
