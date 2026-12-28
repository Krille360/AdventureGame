//! How people hold themselves: musicians have their hands on what they play, and short legs walk when they walk.
use eldoria::actors::{anim::{cadence, Gait, Plays, Stance}, body::Race, gestures::{DRUMMING, HARPING, PIPING, STRUM}, person::*, rig::*};
use ink::*;
use std::rc::Rc;

const PEOPLES: [Race; 6] = [Race::Human, Race::Elf, Race::Dwarf, Race::Beast, Race::Orc, Race::Demon];
fn somebody(race: Race, female: bool, tall: f32) -> Person {
    let mut l = Look::default();
    (l.build.race, l.build.female) = (race, female);
    l.tall = tall;
    let mut p = Person::new(Rc::new(Draft::bare(l)), Stance::None, 0.0);
    p.whole = true;
    p
}
#[test]
fn musicians_have_their_hands_on_the_instrument() {
    gl::blind();
    // for each of them: where the left palm may be and where the right one, from the instrument: lowest and highest
    let places = [
        (Plays::Lute, &STRUM, [[0.01, 0.32, -0.03], [0.07, 0.42, 0.04]], [[-0.09, -0.13, 0.04], [0.03, -0.06, 0.10]]),
        (Plays::Harp, &HARPING, [[-0.02, -0.33, 0.02], [0.05, -0.20, 0.10]], [[-0.09, -0.04, -0.08], [-0.02, 0.09, 0.04]]),
        (Plays::Flute, &PIPING, [[-0.06, -0.18, -0.06], [0.00, -0.11, 0.00]], [[0.00, -0.29, -0.06], [0.06, -0.22, 0.00]]),
        (Plays::Drum, &DRUMMING, [[0.05, -0.04, -0.20], [0.11, 0.03, -0.14]], [[-0.02, 0.02, -0.12], [0.06, 0.15, -0.05]]),
    ];
    for (what, clip, left, right) in places {
        for race in PEOPLES {
            for female in [true, false] {
                let mut p = somebody(race, female, 0.5);
                p.anim.plays = Some(what);
                p.anim.play(clip, 1.0);
                for i in 0..180 {
                    p.update(1.0 / 60.0, i as f32 / 60.0, Gait::default(), Vec3::ZERO, true);
                    if i < 45 { continue; }
                    // as large as everybody is before they are given their height
                    let to = (Mat4::trs(Vec3::ZERO, Quat::ID, Vec3::ONE * (1.0 / p.scale)) * p.instrument()).inv_rigid();
                    for (hand, [lo, hi]) in [(HAND_L, left), (HAND_R, right)] {
                        // the middle of the palm, in the measure of the instrument
                        let q = to.point(p.at(hand, v3(0., -0.085, 0.)) * (1.0 / p.scale));
                        let q = [q.x, q.y, q.z];
                        assert!((0..3).all(|k| (lo[k]..=hi[k]).contains(&q[k])), "{what:?}, {race:?}, {female}: the {} hand is at {q:.2?} after {i} pictures", if hand == HAND_L { "left" } else { "right" });
                    }
                }
            }
        }
    }
}
/// How far the knees bend at the most while somebody goes at a speed.
fn knees(p: &mut Person, speed: f32) -> f32 {
    let mut most = 0.0f32;
    for i in 0..240 {
        let g = Gait::of(speed, p.scale);
        p.update(1.0 / 60.0, i as f32 / 60.0, g, Vec3::ZERO, true);
        if i > 90 {
            let (hip, knee, foot) = (p.at(LEG_L, Vec3::ZERO), p.at(SHIN_L, Vec3::ZERO), p.at(FOOT_L, Vec3::ZERO));
            most = most.max(180.0 - ((hip - knee).norm().dot((foot - knee).norm())).clamp(-1.0, 1.0).acos().to_degrees());
        }
    }
    most
}
#[test]
fn whoever_is_short_walks_when_they_walk() {
    gl::blind();
    let (mut dwarf, mut elf) = (somebody(Race::Dwarf, false, 0.0), somebody(Race::Elf, false, 1.0));
    assert!(dwarf.scale < elf.scale * 0.85, "{} and {}", dwarf.scale, elf.scale);
    let (walk, run) = (1.9, 7.5);
    let (a, b) = (knees(&mut dwarf, walk), knees(&mut elf, walk));
    assert!((a - b).abs() < 9.0, "a dwarf bends the knees {a:.0} degrees at a walk and an elf {b:.0}");
    let c = knees(&mut dwarf, run);
    assert!(c > a + 15.0, "a dwarf who sprints ({c:.0} degrees) does not look like one who walks ({a:.0})");
    // shorter steps, and more of them
    assert!(Gait::of(walk, dwarf.scale).haste > Gait::of(walk, elf.scale).haste && cadence(walk) > 0.0);
}
