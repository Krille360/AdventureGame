//! Monsters without a home turn up while somebody goes about in the country, and go their own way.
use eldoria::play::{assets::Assets, foes::State, *};
use eldoria::save::Save;
use eldoria::world::map::{haven, soil, WATER};
use ink::*;

fn play() -> Box<Play> {
    ink::gl::blind();
    let f = eldoria::ui::fonts();
    let w = World::new(&f[2], &f[0], &mut |_| {});
    let mut p = Box::new(Play::new(Save::fresh("Nobody", "hunter", "human"), w, std::rc::Rc::new(Assets::new())));
    p.s.set("clock", 0.15);
    p.update(1.0 / 30.0);
    p
}
#[test]
fn some_turn_up_out_of_sight_go_their_way_and_are_gone_again() {
    let mut p = play();
    let (mut packs, mut far, mut kinds) = (0, 0.0f32, std::collections::BTreeMap::new());
    let mut from = std::collections::HashMap::new();
    let mut seen = 0;
    for (n, (x, z)) in [(-172.0, 15.0), (175.0, 465.0), (-560.0, -450.0), (900.0, 700.0), (-1300.0, 1300.0), (2400.0, -1900.0)].into_iter().enumerate() {
        p.s.set("day", 1.0 + n as f64);
        for t in 0..(30 * 420) {
            // the hero walks about slowly, and nothing sees or hurts them
            let a = t as f32 / 30.0 * 0.012;
            let q = v3(x + a.sin() * 40.0, 0.0, z + a.cos() * 40.0);
            let men = &mut p.men[0];
            men.pos = v3(q.x, soil(q.x, q.z).max(WATER), q.z);
            (men.hidden, men.immune, men.life) = (9.0, 9.0, men.max);
            if p.s.f("clock") > 0.4 { p.s.set("clock", 0.15); }
            p.update(1.0 / 30.0);
            let hero = p.men[0].pos;
            let l: Vec<_> = p.foes.iter().filter(|f| f.stray.is_some() && !f.c.dead).collect();
            assert!(l.len() <= 7, "too many at once: {}", l.len());
            for f in l {
                let at = f.c.pos;
                let first = *from.entry(f.c.id).or_insert_with(|| {
                    packs += (f.stray.unwrap().pack == f.c.id) as u32;
                    *kinds.entry(f.c.name.clone()).or_insert(0) += 1;
                    let d = (at - hero).flat();
                    assert!((54.0..78.0).contains(&d), "{} turned up {d:.0} m away", f.c.name);
                    let to = turn(p.men[0].yaw, (at - hero).yaw()).abs();
                    seen += (to < 1.0 && p.w.solids.sight(hero + v3(0., 1.6, 0.), at + v3(0., 1.3, 0.))) as u32;
                    at
                });
                far = far.max((at - first).flat());
                if f.state == State::Idle {
                    assert!(haven(f.c.home.x, f.c.home.z) > 10.0 && soil(f.c.home.x, f.c.home.z) > WATER, "{} goes to {:?}", f.c.name, f.c.home);
                }
            }
        }
        // whoever goes far away leaves nothing behind
        p.men[0].pos = v3(x + 600.0, soil(x + 600.0, z), z);
        p.update(1.0 / 30.0);
        p.update(1.0 / 30.0);
        let left: Vec<_> = p.foes.iter().filter(|f| f.stray.is_some()).map(|f| (f.c.name.clone(), f.state, f.c.active, f.c.dead, f.c.pos, f.c.hp)).collect();
        assert!(left.is_empty(), "{left:?}, and the hero is at {:?}", p.men[0].pos);
    }
    println!("{packs} packs in 42 minutes, {seen} in sight, {far:.0} m from where they came at most: {kinds:?}");
    assert!((8..=30).contains(&packs) && seen == 0 && far > 40.0 && kinds.len() >= 3);
}
#[test]
fn nobody_turns_up_in_a_town() {
    let mut p = play();
    for _ in 0..(30 * 600) {
        p.men[0].pos = v3(0.0, p.height(0.0, 40.0), 40.0);
        p.update(1.0 / 30.0);
        assert!(p.foes.iter().all(|f| f.stray.is_none()));
        if p.s.f("clock") > 0.4 { p.s.set("clock", 0.15); }
    }
}
