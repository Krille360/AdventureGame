//! Every flight of stairs to a dungeon and between its floors is walked, down and up again. Nothing may jump on the way:
//! not the hero, not the camera, and nobody who follows.
use eldoria::play::{assets::Assets, Play, World};
use eldoria::save::Save;
use ink::*;
use lore::wells::{self, End, Well};

fn play() -> Box<Play> {
    ink::gl::blind();
    let f = eldoria::ui::fonts();
    let w = World::new(&f[2], &f[0], &mut |_| {});
    let mut p = Box::new(Play::new(Save::fresh("Nobody", "swordsman", "human"), w, std::rc::Rc::new(Assets::new())));
    p.god = true;
    for i in 0..2 {
        p.s.set(&format!("team.{i}"), 1.0);
    }
    p.sync_team();
    p.update(1.0 / 60.0);
    p
}
fn local(e: &End, p: Vec3) -> Vec3 {
    let q = e.frame.local([p.x, p.y, p.z]);
    v3(q[0], q[1], q[2])
}
fn world(e: &End, q: Vec3) -> Vec3 {
    let p = e.frame.world([q.x, q.y, q.z]);
    v3(p[0], p[1], p[2])
}
/// The way through a stairwell, from in front of the upper door to in front of the lower one.
fn way() -> Vec<Vec3> {
    let [x, y, z] = wells::OUT;
    let m = wells::MID[2];
    vec![v3(0., 0., -2.5), v3(0., 0., 1.0), v3(0., 0., m), v3(x, 0., m), v3(x, y, z - 1.0), v3(x, y, z + 2.5)]
}
/// Walks to the other side, or past the middle and back again. Gives how long it took, and how long the slowest moment of
/// it was.
fn walk(p: &mut Play, w: &Well, down: bool, speed: bool, back: bool) -> (f32, f32) {
    let mut path = way();
    if !down {
        path.reverse();
    }
    if back {
        path.truncate(4);
        path.extend(path.clone().into_iter().rev().skip(1));
    }
    let dt = 1.0 / 60.0;
    let (from, to) = (*w.end(!down), *w.end(down));
    p.stand_on(wells::all().iter().position(|q| std::ptr::eq(q, w)).unwrap(), !down, [path[0].x, path[0].z], if down { 0.0 } else { PI });
    for (k, id) in p.men.iter().filter(|m| m.mate.is_some()).map(|m| m.id).collect::<Vec<_>>().into_iter().enumerate() {
        let q = world(&from, path[0] - (path[1] - path[0]).norm() * 1.6 + v3(k as f32 * 1.6 - 0.8, 0., 0.));
        p.place(id, q.x, q.z);
    }
    let here = |p: &Play| if p.whereabouts() == from.place && (from.place != to.place) { from } else { to };
    let mut at = 1;
    let mut was: Option<(Vec3, Vec3, f32)> = None;
    let mut mates: Vec<(u32, Vec3)> = Vec::new();
    let mut crossed = 0;
    let mut worst = 0.0f32;
    for i in 0..60 * 30 {
        let e = here(p);
        let q = local(&e, p.men[0].pos);
        let to = path[at] - q;
        if to.flat() < 0.35 {
            at += 1;
            if at == path.len() {
                assert_eq!(crossed, if back { 2 } else { 1 }, "went over {crossed} times");
                assert_eq!(p.whereabouts(), if back { from.place } else { w.end(down).place });
                // those who follow have come along
                for (id, _) in &mates {
                    let m = p.men.iter().find(|m| m.id == *id).unwrap();
                    assert!((m.pos - p.men[0].pos).len() < 14.0, "{} stayed behind, {:?} from {:?}", m.name, m.pos, p.men[0].pos);
                }
                return (i as f32 * dt, worst);
            }
            continue;
        }
        let d = (path[at] - q).norm();
        let h = v3(d.x, 0., d.z).norm();
        let out = world(&e, q + h) - world(&e, q);
        p.men[0].wish = Some(out);
        // nobody who lives there is to strike anybody off their feet
        p.foes.clear();
        p.men[0].sprint = speed;
        // the camera turns towards where one goes, as a hand on a mouse would turn it
        p.view.yaw += turn(p.view.yaw, out.yaw()).clamp(-0.09, 0.09);
        let t = std::time::Instant::now();
        p.update(dt);
        worst = worst.max(t.elapsed().as_secs_f32() * 1e3);
        let now = here(p);
        if now.place != e.place {
            crossed += 1;
        }
        let (q, eye) = (local(&now, p.men[0].pos), local(&now, p.view.cam.eye));
        let yaw = p.view.yaw - now.frame.turn as f32 * PI * 0.5;
        if let Some((a, b, y)) = was {
            assert!((q - a).len() < 8.0 * dt * 1.4, "the hero jumped from {a:?} to {q:?}");
            assert!((eye - b).len() < 0.45, "the camera jumped from {b:?} to {eye:?} with the hero at {q:?}");
            assert!(turn(y, yaw).abs() < 0.1, "the view turned from {y} to {yaw} at {q:?}");
        }
        was = Some((q, eye, yaw));
        // on the stairs nobody floats above the steps or sinks into them
        if wells::covers(q.x, q.z) && p.men[0].air == 0.0 {
            let h = wells::floor(q.x, q.z);
            assert!((q.y - h).abs() < 0.12, "at {q:?} the step is at {h}");
        }
        let l: Vec<(u32, Vec3)> = p.men.iter().filter(|m| m.mate.is_some()).map(|m| (m.id, local(&now, m.pos))).collect();
        for (id, a) in mates.iter().filter(|_| i > 30) {
            let Some((_, b)) = l.iter().find(|m| m.0 == *id) else { continue };
            // only those who are out of sight behind a corner may be brought along
            assert!((*b - *a).len() < 0.35 || (*a - q).len() > 6.0, "a companion jumped from {a:?} to {b:?} with the hero at {q:?}");
        }
        mates = l;
    }
    panic!("got stuck at {:?} on the way to {:?}", was.map(|w| w.0), path[at]);
}
#[test]
fn every_flight_is_walked_down_and_up_without_a_jolt() {
    let mut p = play();
    for (i, w) in wells::all().iter().enumerate() {
        // the stairs behind the last guardian lead up to the gate, and in at the gate one goes down to the first floor
        let out = w.upper.place == 0 && wells::all()[..i].iter().any(|q| q.upper == w.upper);
        walk(&mut p, w, false, true, true);
        for speed in [false, true] {
            let (up, b) = walk(&mut p, w, false, speed, false);
            if out {
                eprintln!("{i}: up from {} and out, {up:.1} s, the slowest moment {b:.1} ms", w.lower.place);
                continue;
            }
            let (down, a) = walk(&mut p, w, true, speed, false);
            eprintln!("{i}: {} to {}, {down:.1} s down and {up:.1} s up, the slowest moments {a:.1} and {b:.1} ms", w.upper.place, w.lower.place);
        }
    }
}
/// The places in the plan are those where the world and the floors have their doors.
#[test]
fn the_plan_and_the_world_agree() {
    let mut p = play();
    for gate in &wells::GATES[3..] {
        for step in 1..=12 {
            let [x,_,z] = gate.world([0.,0.,-(step as f32)]);
            assert!(!p.w.solids.blocked(x,z,0.65), "blocked approach at {x},{z}");
            assert!((p.w.solids.height(x,z)-gate.at[1]).abs()<2., "steep approach at {x},{z}");
        }
    }
    for (i, w) in wells::all().iter().enumerate() {
        for lower in [false, true] {
            p.stand_on(i, lower, if lower { [wells::OUT[0], wells::OUT[2] + 1.0] } else { [0.0, -1.0] }, 0.0);
            let e = w.end(lower);
            let s = &p.w.solids;
            // level ground outside, and nothing in the way through the door and down
            for k in 0..=20 {
                let l = if lower { v3(wells::OUT[0], wells::OUT[1], wells::OUT[2] - 1.5 + k as f32 * 0.2) } else { v3(0., 0., 1.5 - k as f32 * 0.2) };
                for x in [-0.9, 0.0, 0.9] {
                    let q = world(e, l + v3(x, 0., 0.));
                    assert!(!s.blocked(q.x, q.z, 0.4), "stairs {i}, lower {lower}: something stands at {q:?}");
                    if !wells::covers(l.x, l.z) {
                        assert!((s.height(q.x, q.z) - q.y).abs() < 0.12, "stairs {i}, lower {lower}: the ground at {q:?} is {}", s.height(q.x, q.z));
                    }
                }
            }
        }
    }
}
