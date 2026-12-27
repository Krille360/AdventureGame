//! What people carry on their backs, laid out on every kind of back there is. Nothing is drawn: it needs no window.

use eldoria::actors::{anim::{Clip, Gait, Stance}, body::Race, clips::*, person::*, rig::*};
use eldoria::play::{assets::held_shield, forge};
use ink::{mesh::Builder, *};
use std::collections::HashMap;
use std::rc::Rc;

#[test]
fn a_hammer_and_a_shield_on_the_same_back_never_touch() {
    gl::blind();
    let (shield, mut inside, mut least) = (held_shield(), None, f32::MAX);
    for race in [Race::Human, Race::Elf, Race::Orc, Race::Goblin, Race::Dwarf, Race::Beast, Race::Demon] {
        for (female, muscle) in [(false, 0.0), (false, 1.0), (true, 0.5)] {
            let mut l = Look::default();
            (l.build.race, l.build.female, l.build.muscle) = (race, female, muscle);
            let p = Person::new(Rc::new(Draft::bare(l)), Stance::None, 0.0);
            for tier in 0..14 {
                let size = forge::size(tier);
                let to = p.shield_rest(size).inv_rigid() * p.hammer_rest(size);
                // the farthest out the hammer comes and the farthest in the shield does, in small squares over the shield
                let over = |b: &Builder, m: Mat4, pick: fn(f32, f32) -> f32| {
                    let mut o: HashMap<(i32, i32), f32> = HashMap::new();
                    for t in b.idx.chunks(3) {
                        let c = [0, 1, 2].map(|i| m.point(b.verts[t[i] as usize].pos));
                        for (i, j) in (0..=9).flat_map(|i| (0..=9 - i).map(move |j| (i, j))) {
                            let q = c[0] + (c[1] - c[0]) * (i as f32 / 9.0) + (c[2] - c[0]) * (j as f32 / 9.0);
                            let e = o.entry(((q.x * 70.0).floor() as i32, (q.y * 70.0).floor() as i32)).or_insert(q.z);
                            *e = pick(*e, q.z);
                        }
                    }
                    o
                };
                let inside = inside.get_or_insert_with(|| over(&shield, Mat4::ID, f32::min));
                let out = over(&forge::hammer(tier), to, f32::max);
                let near = out.iter().filter_map(|(c, z)| inside.get(c).map(|s| s - z)).fold(f32::MAX, f32::min);
                least = least.min(near);
                assert!(near > 0.0015, "{race:?}, {female}, {muscle}, hammer {tier}: {near}");
            }
        }
    }
    println!("the least there is between them is {:.1} mm", least * 1000.0);
}
/// How deep inside the shield a point lies, seen from the shield. Its two sides are read off `held_shield`.
fn depth(p: Vec3) -> f32 {
    let at = |l: &[(f32, f32)], r: f32| l.windows(2).find(|w| r <= w[1].0).map_or(l[l.len() - 1].1, |w| lerp(w[0].1, w[1].1, (r - w[0].0) / (w[1].0 - w[0].0)));
    let r = p.x.hypot(p.y);
    if r > 0.427 {
        return 0.0;
    }
    let inner = at(&[(0.0, 0.080), (0.10, 0.078), (0.22, 0.060), (0.34, 0.030), (0.385, 0.002), (0.402, -0.006), (0.427, 0.020)], r);
    let outer = at(&[(0.0, 0.186), (0.06, 0.150), (0.12, 0.130), (0.22, 0.088), (0.30, 0.066), (0.38, 0.045), (0.427, 0.020)], r);
    (p.z - inner).min(outer - p.z).max(0.0)
}
#[test]
fn no_blow_takes_the_hammer_through_the_shield() {
    check_blows(false);
}

#[test]
fn no_blow_takes_the_greatsword_through_the_shield() {
    check_blows(true);
}

fn check_blows(sword: bool) {
    gl::blind();
    let blows: [(&str, Option<&'static Clip>); 10] = [("none", None), ("first", Some(&HEAVY1)), ("second", Some(&HEAVY2)), ("bash", Some(&BASH)), ("charge", Some(&CHARGE)), ("roar", Some(&ROAR)), ("slam", Some(&SLAM)), ("hurl", Some(&HURL)), ("leap", Some(&LEAPSLAM)), ("raise", Some(&RAISE))];
    let x = v3(1., 0., 0.);
    for (race, female, tier) in [(Race::Human, true, 0), (Race::Human, false, 13), (Race::Orc, false, 5), (Race::Dwarf, false, 0), (Race::Goblin, true, 9)] {
        let mut l = Look::default();
        (l.build.race, l.build.female) = (race, female);
        let mut p = Person::new(Rc::new(Draft::bare(l)), Stance::Axe, 0.3);
        (p.anim.grip, p.anim.left_grip) = (true, true);
        // the haft and the edges of the head are enough to tell
        let hammer: Vec<Vec3> = forge::hammer(tier).verts.iter().map(|v| v.pos).chain((-40..90).map(|i| v3(0., i as f32 * 0.01, 0.))).collect();
        let points = if sword {
            p.anim.rest = eldoria::actors::anim::Rest::Knight;
            p.anim.stance = Stance::Sword;
            let length = p.sword_length(true);
            (-10..=50).flat_map(|i| {
                let w = if (6..=8).contains(&i) { 0.135 } else { 0.052 };
                [-w, 0., w].map(move |x| v3(x, i as f32 * length / 50., 0.))
            }).collect()
        } else { hammer };
        for (name, blow) in blows {
            for speed in [0.0, 5.0] {
                p.anim.clip = None;
                for i in 0..130 {
                    if i == 60 {
                        if let Some(b) = blow {
                            p.anim.play(b, 1.0);
                        }
                    }
                    p.update(1.0 / 60.0, i as f32 / 60.0, Gait { speed, ready: true, ..Default::default() }, Vec3::ZERO, true);
                    let hand = p.hold(HAND_L) * Mat4::trs(p.socket(true), Quat::axis(x, std::f32::consts::FRAC_PI_2), Vec3::ONE) * Mat4::trs(Vec3::ZERO, Quat::axis(Vec3::Y, std::f32::consts::FRAC_PI_2), Vec3::ONE);
                    // the haft goes through the palm
                    let held = p.hold(WEAPON);
                    let held = Mat4::at(p.hold(HAND_R).point(p.socket(false)) - held.pos()) * held;
                    let to = hand.inverse() * held;
                    let deep = points.iter().map(|q| depth(to.point(*q))).fold(0.0, f32::max);
                    assert!(deep < 0.004, "{race:?}, sword={sword}, tier {tier}, {name} at {speed} m/s, picture {i}: {:.0} mm", deep * 1000.0);
                }
            }
        }
    }
}

#[test]
fn the_knight_carries_a_longer_sword_on_every_build() {
    gl::blind();
    for race in eldoria::actors::body::RACES {
        for female in [false, true] {
            for tall in [0., 1.] {
                let mut look = Look::default();
                (look.build.race, look.build.female, look.tall) = (race, female, tall);
                let p = Person::new(Rc::new(Draft::bare(look)), Stance::None, 0.);
                let length = p.sword_length(true);
                assert!(length > p.sword_length(false)*1.25);
                let sheath = p.sheath(length/1.03);
                assert!(sheath.point(v3(0.,length,0.)).y > -p.cast.rig.at.hip.y);
                assert!(p.knife_rest().pos().x < -p.cast.belt.x);
                assert!(p.bow_rest().pos().z < p.quiver_mount().pos().z);
                assert!(p.knight_shield().pos().z < p.cast.spine[0]);
            }
        }
    }
}
