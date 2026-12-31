//! Large attacks on towns: whoever comes finds the way down the road, through the gate and to the shops of every town, the
//! guards stand where they come, people get out of the way, and whoever leads them takes the courage of the rest along.
use eldoria::play::{assets::Assets, folk::Role, *};
use eldoria::save::Save;
use ink::*;
use lore::routes;
use lore::sieges::{Siege, Stage, WARNING, WAVES};

fn play() -> Box<Play> {
    ink::gl::blind();
    let f = eldoria::ui::fonts();
    let w = World::new(&f[2], &f[0], &mut |_| {});
    let mut p = Box::new(Play::new(Save::fresh("Nobody", "hunter", "human"), w, std::rc::Rc::new(Assets::new())));
    p.s.set("clock", 0.10);
    p.update(1.0 / 30.0);
    p
}
/// The hero stands on a roof, as it were: nobody sees them.
fn away(p: &mut Play, q: Vec3) {
    p.men[0].pos = v3(q.x, p.height(q.x, q.z), q.z);
    (p.men[0].hidden, p.men[0].immune, p.men[0].life) = (9.0, 9.0, p.men[0].max);
}
fn now(p: &Play) -> Siege {
    Siege::read(&p.s, p.today()).unwrap()
}
/// Under which deeds the server is told of a number like that. Without the right one it is refused.
fn told(s: &mut Save, k: &str) -> Vec<String> {
    let l = s.away.take().unwrap().news;
    l.into_iter().filter_map(|m| if let wire::Say::Deed { why, list, .. } = m { list.iter().any(|l| l.0 == k).then_some(why) } else { None }).collect()
}
#[test]
fn they_find_the_shops_of_every_town_and_get_away() {
    let (mut p, mut lost) = (play(), 0);
    for town in 0..routes::VILLAGES {
        let m = routes::middle(town);
        p.s.set("clock", 0.05);
        let s = p.attacked(town, 0, WARNING - 5.0).unwrap();
        let g = s.gate();
        let mut t = 0.0;
        let mut inside = std::collections::HashSet::new();
        while now(&p).on() && t < 560.0 {
            t += 1.0 / 30.0;
            away(&mut p, v3(g[0] + (m.0 - g[0]) * 0.4 + 9.0, 0., g[1] + (m.1 - g[1]) * 0.4));
            // nobody is there to stop them
            p.folk.retain(|f| f.role != Role::Guard);
            p.update(1.0 / 30.0);
            for f in p.foes.iter().filter(|f| f.raid.as_ref().is_some_and(|r| r.sack)) {
                inside.insert(f.key);
            }
        }
        let s = now(&p);
        println!("{}: from {} ({:.0} m), {} of {} filled a sack, {} away, {} beaten, {:?} after {t:.0} s", routes::name(town), routes::name(s.from), s.road().unwrap().len(), inside.len(), s.n, s.loot(), s.dead(), s.stage);
        for f in p.foes.iter().filter(|f| f.raid.is_some() && !f.c.dead) {
            println!("  {} at {:.1} {:.1} {:?} {:?} {:?}", f.c.name, f.c.pos.x, f.c.pos.z, f.state, f.raid, f.focus);
        }
        // adventurers who happen to be there do what they can
        lost += (s.loot() * 10 < (s.n - s.dead()) * 9 || s.dead() + s.loot() < s.n || s.loot() < 8) as u32;
        p.foes.clear();
    }
    assert_eq!(lost, 0, "not all of them got anywhere");
}
#[test]
fn guards_gather_people_hide_and_a_fallen_leader_ends_it() {
    let mut p = play();
    let s = p.attacked(0, 0, 0.0).unwrap();
    let g = s.gate();
    let at = v3(g[0], 0., g[1]);
    let mut t = 0.0;
    let run = |p: &mut Play, secs: f64, t: &mut f64, each: &mut dyn FnMut(&mut Play)| {
        let end = *t + secs;
        while *t < end {
            *t += 1.0 / 30.0;
            away(p, v3(at.x + 30.0, 0., at.z));
            each(p);
            p.update(1.0 / 30.0);
        }
    };
    let out = |p: &Play| p.folk.iter().filter(|f| f.role != Role::Guard && !f.hidden() && f.c.active && !f.c.dead && (f.c.pos - at).flat() < 170.0).count();
    let guards = |p: &Play| p.folk.iter().filter(|f| f.role == Role::Guard && !f.c.dead && (f.c.pos - at).flat() < 16.0).count();
    run(&mut p, 3.0, &mut t, &mut |_| {});
    let (before, few) = (out(&p), guards(&p));
    assert!(p.siege().is_some_and(|s| s.stage == Stage::Bell) && p.alarm().is_some());
    run(&mut p, WARNING - 6.0, &mut t, &mut |_| {});
    let (after, many) = (out(&p), guards(&p));
    println!("{before} people were out of doors, and {after} when they came. {few} guards stood by the gate, and then {many}");
    assert!(after * 2 < before && many >= 4 && many > few);
    // the guards do what they can on their own
    let (mut most, mut hurt) = (0, std::collections::HashSet::new());
    run(&mut p, 78.0, &mut t, &mut |p| {
        most = most.max(p.foes.iter().filter(|f| f.raid.is_some() && !f.c.dead).count());
        hurt.extend(p.foes.iter().filter(|f| f.raid.is_some() && f.c.hp < f.c.max).map(|f| f.key));
    });
    let first = now(&p);
    println!("after the first wave: {} of {} beaten, {} away, {most} at the same time", first.dead(), first.n, first.loot());
    assert!(hurt.len() >= 3, "the guards did nothing");
    // and the leader comes with the last ones
    run(&mut p, 57.0, &mut t, &mut |_| {});
    assert_eq!(now(&p).wave(), WAVES);
    let key = s.key(s.n - 1);
    let lead = p.foes.iter().position(|f| f.key == key).expect("nobody leads them");
    let (who, had) = (p.foes[lead].who(), p.s.u("horde.n"));
    p.s.away = Some(Box::default());
    p.take(who, 1e6, fighter::Hit { src: kinds::Who::Man(0), ..Default::default() });
    assert_eq!(p.s.u("horde.n"), had + 1);
    assert_eq!(told(&mut p.s, "horde.n"), [format!("kill {key}")]);
    let gold = p.s.get("gold");
    run(&mut p, 100.0, &mut t, &mut |_| {});
    let s = now(&p);
    println!("{:?}: {} of {} beaten, {} away with something. {} gold more", s.stage, s.dead(), s.n, s.loot(), p.s.get("gold") - gold);
    assert!(s.stage == Stage::Won && p.s.u("horde.paid") == s.no && p.s.get("gold") >= gold + s.gold() as f64);
    // nobody is left, and nothing of it either after a while
    run(&mut p, 170.0, &mut t, &mut |_| {});
    assert!(p.siege().is_none() && !p.foes.iter().any(|f| f.raid.is_some()));
}
/// What becomes of a town that nobody helps, for whoever wants to change how strong they are.
#[test]
#[ignore]
fn what_the_guards_manage_alone() {
    for (level, host) in [(3, 0), (10, 1), (15, 2), (22, 3), (32, 4)] {
        let mut p = play();
        p.s.set("exp", lore::growth::xp_for(level) as f64);
        for town in [0, 1, 5, 9] {
            p.s.set("clock", 0.05);
            let s = p.attacked(town, host, WARNING - 40.0).unwrap();
            let g = s.gate();
            let (mut t, mut guards, mut fell, mut least) = (0.0, 0, 0, 1.0f32);
            while now(&p).on() && t < 700.0 {
                t += 1.0 / 30.0;
                away(&mut p, v3(g[0] + 30.0, 0., g[1]));
                p.update(1.0 / 30.0);
                guards = guards.max(p.folk.iter().filter(|f| f.role == Role::Guard && !f.c.dead && (f.c.pos.x - g[0]).hypot(f.c.pos.z - g[1]) < 40.0).count());
                least = p.folk.iter().filter(|f| f.role == Role::Guard && !f.c.dead).map(|f| f.c.hp / f.c.max).fold(least, f32::min);
                fell = fell.max(p.folk.iter().filter(|f| f.role == Role::Guard && f.c.dead).count());
            }
            let s = now(&p);
            println!("level {}: {} at {}, {guards} guards of whom {fell} fell (the worst had {:.0}% left): {} of {} beaten, {} away, {:?} after {t:.0} s", p.s.level(), s.host().name, routes::name(town), least * 100.0, s.dead(), s.n, s.loot(), s.stage);
            p.foes.clear();
        }
    }
}
