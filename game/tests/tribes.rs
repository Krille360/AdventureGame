//! Settlements of orcs: there is room for them in the wilds, they can go in and out through their gate, and when all of them
//! have fallen the place is empty and falls apart.
use eldoria::play::{assets::Assets, fighter::Hit, foes::State, *};
use eldoria::save::Save;
use eldoria::world::built::orcish;
use ink::*;
use lore::tribes::{self, Tribe, What};

fn play() -> Box<Play> {
    ink::gl::blind();
    let f = eldoria::ui::fonts();
    let w = World::new(&f[2], &f[0], &mut |_| {});
    let mut p = Box::new(Play::new(Save::fresh("Nobody", "hunter", "human"), w, std::rc::Rc::new(Assets::new())));
    p.s.set("clock", 0.15);
    p.s.set("day", 40.0);
    p.update(1.0 / 30.0);
    p
}
/// How many of them are alive.
fn theirs(p: &Play) -> usize {
    p.foes.iter().filter(|f| tribes::one_of(f.key) && !f.c.dead).count()
}
/// Places they would like, the same ones every time.
fn places(n: usize) -> Vec<(f32, f32)> {
    let mut r = Rng::new(77);
    let b = lore::books::Hero::default();
    (0..200_000).map(|_| (r.range(-3500.0, 3500.0).round(), r.range(-3500.0, 3500.0).round())).filter(|q| tribes::room(&b, q.0, q.1, 1.0) && tribe::ground(q.0, q.1)).take(n).collect()
}
/// Under which deeds the server is told of a number like that. Without the right one it is refused.
fn told(s: &mut Save, k: &str) -> Vec<String> {
    let l = s.away.take().unwrap().news;
    l.into_iter().filter_map(|m| if let wire::Say::Deed { why, list, .. } = m { list.iter().any(|l| l.0 == k).then_some(why) } else { None }).collect()
}
#[test]
fn there_is_room_for_them_all_over_the_wilds() {
    let mut r = Rng::new(5);
    let b = lore::books::Hero::default();
    let n = 6000;
    let l: Vec<(f32, f32)> = (0..n).map(|_| (r.range(-3500.0, 3500.0), r.range(-3500.0, 3500.0))).filter(|q| tribes::room(&b, q.0, q.1, 1.0) && tribe::ground(q.0, q.1)).collect();
    let part = [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]].map(|s: [f32; 2]| l.iter().filter(|q| q.0 * s[0] > 0.0 && q.1 * s[1] > 0.0).count());
    println!("{} of {n} places would do, {part:?} in each quarter, like {:?}", l.len(), &l[..l.len().min(6)]);
    // whoever looks at one place a second finds one within half an hour
    assert!(l.len() * 500 > n && part.iter().filter(|k| **k > 0).count() >= 3);
}
#[test]
fn they_live_there_until_somebody_drives_them_out() {
    let mut p = play();
    let (x, z) = places(1)[0];
    let t = p.settled(0, x, z, 0.8, 12.0, 0.0);
    let away = |p: &mut Play, t: &Tribe, off: f32| {
        let q = t.at([off, 34.0]);
        p.men[0].pos = v3(q[0], p.height(q[0], q[1]), q[1]);
        (p.men[0].hidden, p.men[0].immune, p.men[0].life) = (9.0, 9.0, p.men[0].max);
    };
    for _ in 0..(30 * 20) {
        away(&mut p, &t, 0.0);
        p.update(1.0 / 30.0);
    }
    assert_eq!(theirs(&p), t.crew() as usize + 1, "all of them are at home");
    // everything stands where it is drawn, and nobody stands in it
    assert!(t.parts().iter().all(|q| orcish::step(q, &t).0 == 14));
    for f in p.foes.iter().filter(|f| tribes::one_of(f.key)) {
        assert!(!p.w.solids.blocked(f.c.pos.x, f.c.pos.z, 0.2), "{} stands in something", f.c.name);
        assert!((f.c.pos.x - t.x).hypot(f.c.pos.z - t.z) < tribes::REACH + 6.0);
    }
    let gate = t.at([0.0, tribes::RING]);
    let wall = t.at([tribes::RING, 0.0]);
    assert!(!p.w.solids.blocked(gate[0], gate[1], 0.5) && p.w.solids.blocked(wall[0], wall[1], 0.3), "the way in is at the gate");
    assert_eq!(p.tribe_at(v3(x, 0., z)).map(|t| t.name()), Some(t.name()));
    // somebody comes in sight, and they come out through the gate
    let q = t.at([0.0, 27.0]);
    let mut out = 0;
    for _ in 0..(30 * 14) {
        p.men[0].pos = v3(q[0], p.height(q[0], q[1]), q[1]);
        (p.men[0].hidden, p.men[0].immune, p.men[0].life, p.men[0].alive) = (0.0, 9.0, p.men[0].max, true);
        p.update(1.0 / 30.0);
        out = out.max(p.foes.iter().filter(|f| tribes::one_of(f.key) && f.state == State::Fight && (f.c.pos.x - t.x).hypot(f.c.pos.z - t.z) > tribes::RING + 1.0).count());
    }
    println!("{out} of {} came out", theirs(&p));
    assert!(out >= 3);
    // one after the other falls
    let gold = p.s.get("gold");
    let l: Vec<_> = p.foes.iter().filter(|f| tribes::one_of(f.key) && !f.c.dead).map(|f| (f.who(), f.key)).collect();
    for (w, key) in l {
        p.s.away = Some(Box::default());
        p.take(w, 1e6, Hit { src: kinds::Who::Man(0), ..Default::default() });
        assert_eq!(told(&mut p.s, "warband.n"), [format!("kill {key}")]);
    }
    for _ in 0..90 {
        away(&mut p, &t, 0.0);
        p.update(1.0 / 30.0);
    }
    let after = *p.tribe_no(t.no).unwrap();
    assert!(!after.lives() && p.s.u("deed.tribes") == 1 && p.s.get("gold") >= gold + tribes::plunder(&after) as f64);
    assert!(!p.w.built.fires.iter().any(|f| f.camp == "tribe.0"), "nobody feeds the fire");
    // a week later one can walk through where the stakes were, and later still it is only a clearing
    let solid = |p: &Play, t: &Tribe| t.parts().iter().filter(|q| q.what == What::Stakes).filter(|q| { let c = t.at(q.at); p.w.solids.blocked(c[0], c[1], 0.2) }).count();
    let was = solid(&p, &after);
    p.s.set("day", p.s.get("day") + 9.0);
    for _ in 0..60 {
        away(&mut p, &t, 0.0);
        p.update(1.0 / 30.0);
    }
    let now = solid(&p, &after);
    println!("{was} pieces of the palisade stood, and {now} after nine days");
    assert!(now * 2 < was && p.tribe_no(t.no).is_some());
    p.s.set("day", p.s.get("day") + 9.0);
    p.men[0].pos = v3(0., p.height(0., 40.), 40.);
    for _ in 0..90 {
        p.update(1.0 / 30.0);
    }
    assert!(p.tribe_no(t.no).is_none() && !p.w.solids.blocked(wall[0], wall[1], 0.3));
}
#[test]
fn the_grave_says_who_it_was() {
    let mut p = play();
    let (x, z) = places(1)[0];
    p.settled(0, x, z, 0.8, 3.0, 0.0);
    p.men[0].pos = v3(x, p.height(x, z + 9.0), z + 9.0);
    for _ in 0..90 {
        p.update(1.0 / 30.0);
    }
    let f = p.foes.iter().find(|f| f.c.name.starts_with("Orc")).expect("nobody lives there");
    let (who, name) = (f.who(), f.c.name.clone());
    p.men[0].last_foe = who;
    p.fall(0);
    // somebody else moves them now, or they have gone home
    p.foes.clear();
    assert_eq!(p.undoing(), name);
}
/// Whoever stands by the fire and fights has all of them against him before long, also those who look out through the gate.
#[test]
fn nobody_has_to_search_for_the_last_one() {
    let mut p = play();
    let (x, z) = places(1)[0];
    let t = p.settled(0, x, z, 0.8, 3.0, 0.0);
    let mut left = 0.0;
    for i in 0..30 * 90 {
        p.men[0].pos = v3(x + 2.0, p.height(x + 2.0, z + 3.0), z + 3.0);
        (p.men[0].hidden, p.men[0].immune, p.men[0].life, p.men[0].alive) = (0.0, 9.0, p.men[0].max, true);
        p.update(1.0 / 30.0);
        if i % 30 == 0 && i > 200 {
            let at = p.men[0].pos;
            if let Some(w) = p.foes.iter().find(|f| tribes::one_of(f.key) && !f.c.dead && (f.c.pos - at).flat() < 5.0).map(|f| f.who()) {
                p.take(w, 200.0, Hit { src: kinds::Who::Man(0), ..Default::default() });
            }
        }
        if theirs(&p) > 0 {
            left = i as f32 / 30.0;
        }
    }
    println!("the last of {} fell after {left} s", t.crew());
    assert!(left > 5.0 && left < 80.0 && !p.tribe_no(t.no).unwrap().lives());
}
