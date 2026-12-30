//! Somebody from a village goes to work, with nobody drawing it: there, work, and home again, and what happens when there
//! are monsters about.
use eldoria::play::{assets::Assets, errands::*, folk::*, people::PEOPLE, *};
use eldoria::save::Save;
use ink::*;

fn play() -> Box<Play> {
    ink::gl::blind();
    let f = eldoria::ui::fonts();
    let w = World::new(&f[2], &f[0], &mut |_| {});
    let mut p = Box::new(Play::new(Save::fresh("Nobody", "hunter", "human"), w, std::rc::Rc::new(Assets::new())));
    p.s.set("clock", 0.05);
    p.update(1.0 / 30.0);
    p
}
/// Where somebody is, if they are anywhere near.
fn body(p: &Play, i: usize) -> Option<&Folk> {
    p.folk.iter().find(|f| f.i == i)
}
/// The hero goes along, well away from them, and nothing sees or hurts the hero.
fn beside(p: &mut Play, q: Vec3) {
    let at = p.men[0].pos;
    if (at - q).flat() > 45.0 {
        let to = q + v3(32.0, 0., 0.);
        p.men[0].pos = v3(to.x, p.height(to.x, to.z), to.z);
    }
    (p.men[0].hidden, p.men[0].immune) = (9.0, 9.0);
}
#[test]
fn a_villager_goes_to_work_and_comes_home() {
    let mut p = play();
    // the lair is empty today
    let mut done = 0;
    for (n, i) in [83, 104, 109, 214, 802, 104, 109, 214].into_iter().enumerate() {
        if n == 5 {
            // and once more when there is a palisade around every village, and they go in and out through its gates
            for v in 0..lore::routes::PLACES - lore::routes::VILLAGES {
                if lore::sites::ring(v).is_some() { p.half_built(lore::sites::job(lore::sites::Kind::Wall, v), 9999) }
            }
            p.s.set("day", 9.0);
            p.s.set("clock", 0.05);
        }
        let w = worker(i).unwrap();
        let t = p.sent_out(i, 0.0).unwrap();
        let home = v3(w.home[0], 0., w.home[1]);
        beside(&mut p, home + v3(20., 0., 0.));
        p.men[0].pos = v3(home.x + 12.0, p.height(home.x + 12.0, home.z), home.z);
        let (mut worked, mut last, mut far) = (0.0f32, Stage::Going, 0.0f32);
        let mut left = 0.0;
        while left < 900.0 {
            left += 1.0 / 30.0;
            p.foes.clear();
            p.update(1.0 / 30.0);
            let Some(f) = body(&p, i) else { continue };
            let q = f.c.pos;
            if let Some((_, t)) = p.trip_of(i) {
                last = t.stage;
                far = far.max((q - home).flat());
                if f.toils && f.spot.is_some_and(|s| (s.0 - q).flat() < 1.5) && t.stage == Stage::Working { worked += 1.0 / 30.0 }
                assert!(!p.w.solids.blocked(q.x, q.z, 0.15), "{i} stands in something at {q:?}");
            } else if (q - home).flat() < 30.0 {
                break;
            }
            beside(&mut p, q);
        }
        let way = (t.site[0] - home.x).hypot(t.site[1] - home.z);
        println!("{} of {:?}: {way:.0} m, worked {worked:.0} s, {far:.0} m from home, over after {left:.0} s, {last:?}", PEOPLE[i].name, w.home);
        done += (worked > 60.0 && far > way - 14.0 && last == Stage::Returning) as u32;
    }
    assert_eq!(done, 8, "not everybody did their work");
}
/// Those who meet something out there either come home and tell the Guild, or do not come home. The hero stands in the bushes
/// and does nothing about it.
#[test]
fn whoever_meets_a_monster_runs_home_and_tells_the_guild_or_does_not_come_home() {
    let mut p = play();
    let (mut safe, mut dead, mut notes) = (0, 0, 0);
    for (n, i) in [104, 105, 106, 109, 110, 123, 144, 150, 154].into_iter().enumerate() {
        let w = worker(i).unwrap();
        p.s.set("clock", 0.05);
        p.s.set("day", 1.0 + n as f64);
        p.foes.clear();
        p.dens.clear();
        p.sent_out(i, 0.0).unwrap();
        let home = v3(w.home[0], 0., w.home[1]);
        p.men[0].pos = v3(home.x + 12.0, p.height(home.x + 12.0, home.z), home.z);
        let serial = p.s.u("serial");
        let (mut met, mut fell, mut left) = (false, false, 0.0);
        while left < 900.0 {
            left += 1.0 / 30.0;
            p.update(1.0 / 30.0);
            let Some(f) = body(&p, i) else { if fell { break } else { continue } };
            (met, fell) = (met || p.trip_of(i).is_some_and(|t| t.1.chased), fell || f.c.dead);
            let q = f.c.pos;
            // the arrival is told a second later
            if fell || p.trip_of(i).is_none() && p.s.get(&format!("errand.{i}.t")) == 0.0 {
                break;
            }
            beside(&mut p, q);
        }
        for _ in 0..90 { p.update(1.0 / 30.0) }
        let hung = (serial.max(100)..p.s.u("serial")).find(|b| p.s.u(&format!("bounty.{b}.w")) as usize == i + 1);
        println!("{i}: met {met}, fell {fell}, after {left:.0} s, note {:?}", hung.and_then(|b| p.told_by(&format!("bounty.{b}"), b)).map(|t| format!("{} / {} / {}", t.title, t.who, t.text)));
        assert!(p.s.get(&format!("errand.{i}.t")) == 0.0, "{i} is still out");
        if fell {
            dead += 1;
            assert!(hung.is_none() && p.s.get(&format!("{}.n", Play::ident(&PEOPLE[i]))) == 1.0, "somebody who fell cannot tell");
        } else if met {
            safe += 1;
        }
        notes += hung.is_some() as u32;
        p.s.forget("bounty.");
    }
    println!("{safe} got away, {dead} fell, {notes} notes");
    assert!(safe >= 2 && notes >= 2, "{safe} got away, {dead} fell and {notes} notes hang there");
}
