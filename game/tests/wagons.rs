//! The wagons on their roads, as they lie in the world.
use eldoria::play::*;
use lore::Books;
use lore::routes::{name, way, VILLAGES};
use lore::wagons::*;

/// Neither a house nor a tree, a boulder or a well, on any road that any wagon takes, and not where they wait or turn either.
/// Nor is there anything when people have built all that they ever will.
#[test]
fn nothing_stands_in_the_way_of_a_wagon() {
    ink::gl::blind();
    let f = eldoria::ui::fonts();
    let mut w = World::new(&f[2], &f[0], &mut |_| {});
    for n in (0..lore::sites::JOBS).filter(|n| lore::sites::order(lore::sites::place(*n)).contains(n)) {
        for b in eldoria::world::built::cottages::blocks(n, lore::sites::work(n)) { w.solids.block(b); }
    }
    // where they all go, once
    let mut spots = std::collections::BTreeMap::new();
    for n in 0..ALL {
        for to in (0..VILLAGES).filter(|to| coach(n).is_none_or(|c| c.1 == *to)) {
            let Some(l) = way(home(n), to).filter(|w| w.len() < 3000.0).map(|w| w.len()) else { continue };
            for q in 0..5 {
                let mut b = lore::books::Hero::default();
                for (k, v) in [("g", to as f64 + 1.0), ("t", 1.0), ("q", q as f64)] {
                    b.set(&format!("cart.{n}.{k}"), v);
                }
                let Some(h) = haul(n, &b, 1.0) else { continue };
                let (mut s, end) = if q == 0 { (0.0, l * 2.0 + 20.0) } else { ((l - 60.0).max(0.0), l + 30.0) };
                while s < end {
                    let (p, _) = h.spot(s).unwrap();
                    spots.entry(((p[0] / 60.0).floor() as i32, (p[1] / 60.0).floor() as i32)).or_insert_with(Vec::new).push((p, n, to));
                    s += 1.5;
                }
            }
        }
    }
    let mut bad = std::collections::BTreeMap::new();
    let mut n = 0;
    for (k, l) in &spots {
        let c = v3(k.0 as f32 * 60.0 + 30.0, 0., k.1 as f32 * 60.0 + 30.0);
        w.flora.update(c, &mut w.solids, 100_000);
        for (p, a, b) in l {
            n += 1;
            let y = w.solids.height(p[0], p[1]);
            if w.solids.blocked(p[0], p[1], 0.8) || y < eldoria::world::map::WATER - 0.1 {
                let near: Vec<_> = w.solids.near(p[0], p[1]).iter().filter(|b| (b.x - p[0]).hypot(b.z - p[1]) < 2.0 + b.a.max(b.b)).map(|b| format!("{:.1} {:.1} {:.1}x{:.1} h{:.1} {}", b.x, b.z, b.a, b.b, b.h, b.round)).collect();
                bad.entry([(p[0] / 4.0) as i32 * 4, (p[1] / 4.0) as i32 * 4]).or_insert((name(home(*a)), name(*b), near));
            }
        }
    }
    assert!(bad.is_empty(), "{n} places, and something stands in {}: {:#?}", bad.len(), bad.iter().take(20).collect::<Vec<_>>());
}
use ink::*;

fn play() -> Box<Play> {
    ink::gl::blind();
    let f = eldoria::ui::fonts();
    let w = World::new(&f[2], &f[0], &mut |_| {});
    let mut p = Box::new(Play::new(eldoria::save::Save::fresh("Nobody", "hunter", "human"), w, std::rc::Rc::new(assets::Assets::new())));
    p.s.set("clock", 0.1);
    p.s.set("day", 2.0);
    p.update(1.0 / 30.0);
    p
}
/// The hero walks along beside a wagon, and nothing sees or hurts them.
fn beside(p: &mut Play, q: Vec3, off: f32) {
    let at = v3(q.x + off, 0., q.z);
    p.men[0].pos = v3(at.x, p.height(at.x, at.z), at.z);
    (p.men[0].hidden, p.men[0].immune) = (9.0, 9.0);
}
/// Somebody harnesses the horse, drives to town, takes the goods off and is home again.
#[test]
fn a_carter_drives_to_town_and_home_again() {
    let mut p = play();
    let (n, to) = (11, 0);
    let i = haul::driver(n);
    // the wagon is put on the road without a look at who else is there, so the coaches stay at home
    for c in lore::routes::PLACES..ALL { p.s.set(&key(c, "w"), 99.0); }
    let home = Haul::parked(n, &p.s).unwrap().at();
    beside(&mut p, v3(home[0], 0., home[1]), 14.0);
    for _ in 0..60 { p.foes.clear(); p.update(1.0 / 30.0); }
    let before = p.s.get("stock.empire.bakery.flour") + p.s.get("stock.empire.kitchen.flour") + p.s.get("stock.empire.stewpot.flour");
    p.sent_off(n, to, 0.0, &[("flour", 20.0)]).unwrap();
    let (mut sat, mut stood, mut worked, mut far, mut last) = (0.0, 0.0f32, 0.0, 0.0f32, Vec3::ZERO);
    let mut heap: Vec<(usize, usize)> = vec![];
    let mut stages = vec![];
    for t in 0..(30 * 700) {
        p.foes.clear();
        // the hero is not alone in the world, and the others keep to their own business
        p.update(1.0 / 30.0);
        let Some(h) = p.haul_of(i) else { break };
        if stages.last() != Some(&h.stage) { stages.push(h.stage) }
        let Some(r) = p.rig(n) else { panic!("the wagon is gone at {h:?}") };
        let (at, horse) = (r.at, r.horse);
        assert!(((horse - at).flat() - 3.6).abs() < 0.9, "the horse is {} m from the wagon", (horse - at).flat());
        if t > 5 { assert!((at - last).flat() < 0.4, "a jump of {} m at {h:?}", (at - last).flat()); }
        last = at;
        let f = p.folk.iter().find(|f| f.i == i).expect("nobody drives");
        let bench = (f.c.pos - r.bench()).len();
        if h.moves() && h.s > 3.0 {
            assert!(bench < 0.3, "whoever drives is {bench} m from the bench at {h:?}");
            sat += 1.0 / 30.0;
        }
        if h.stage == Stage::Unloading {
            stood = stood.max((f.c.pos.y - p.height(f.c.pos.x, f.c.pos.z)).abs() * (10.0..80.0).contains(&h.t) as u32 as f32);
            let l = p.lugs(r);
            if let Some(l) = &l {
                // nothing is lost between the wagon and the heap, and nothing jumps there
                let (now, held) = ((l.aboard, l.heaped), l.holds.is_some());
                if heap.last() != Some(&now) { heap.push(now) }
                if held { worked += 1.0 / 30.0; far = far.max((f.c.pos - at).flat()); }
            }
        }
        // nobody stands in the wagon
        for q in p.folk.iter().filter(|q| q.i != i && q.c.active && !q.c.dead && !q.hidden()) {
            let d = (q.c.pos - at).flat();
            assert!(d > 1.0, "{} stands {d} m from the middle of it", q.c.name);
        }
        beside(&mut p, last, 14.0);
    }
    println!("{stages:?}, sat {sat:.0} s, carried things for {worked:.0} s, {far:.1} m away at the most: {heap:?}");
    assert_eq!(stages, [Stage::Hitching, Stage::Going, Stage::Unloading, Stage::Returning]);
    assert!(sat > 250.0 && stood < 0.4 && worked > 12.0 && far > 3.0);
    assert!(heap.contains(&(0, heap[0].0)), "not everything was carried off");
    let after = p.s.get("stock.empire.bakery.flour") + p.s.get("stock.empire.kitchen.flour") + p.s.get("stock.empire.stewpot.flour");
    println!("{before} flour in town, and {after} after that");
}
/// Something that lives by the road comes for the wagon: the horse runs, or nobody drives it any more.
#[test]
fn a_wolf_by_the_road_makes_the_horse_run() {
    let mut p = play();
    let (mut ran, mut lost) = (0, 0);
    for (k, n) in [11usize, 13, 14, 16, 19, 30].into_iter().enumerate() {
        p.s.set("day", 3.0 + k as f64);
        p.s.set("clock", 0.1);
        let to = nearest(n).unwrap();
        let h = p.sent_off(n, to, 40.0, &[("flour", 20.0)]).unwrap();
        let q = h.at();
        beside(&mut p, v3(q[0], 0., q[1]), 25.0);
        for _ in 0..30 { p.foes.clear(); p.update(1.0 / 30.0); }
        let i = haul::driver(n);
        let r = p.rig(n).unwrap();
        let w = r.at + Quat::axis(Vec3::Y, r.yaw).rot(v3(1., 0., 0.)) * 13.0;
        let j = p.spawn("wolf", w.x, w.z, 0);
        p.foes[j].c.active = true;
        let was = p.haul_of(i).unwrap().s;
        for _ in 0..(30 * 25) {
            let Some(r) = p.rig(n) else { break };
            let at = r.at;
            beside(&mut p, at, 25.0);
            p.update(1.0 / 30.0);
            if p.haul_of(i).is_some_and(|h| h.flees || h.stage == Stage::Lost) { break }
        }
        match p.haul_of(i) {
            Some(h) if h.flees => ran += 1,
            Some(h) if h.stage == Stage::Lost => lost += 1,
            h => println!("nothing came for {}: {h:?}, from {was}", name(n)),
        }
    }
    println!("{ran} ran, {lost} lost");
    assert!(ran >= 3);
}
/// Whoever is killed on the bench does not go on sitting in the air when the wagon has rolled away from under them.
#[test]
fn a_driver_who_falls_lies_on_the_ground() {
    let mut p = play();
    let n = 13;
    p.sent_off(n, nearest(n).unwrap(), 40.0, &[("flour", 20.0)]).unwrap();
    let i = haul::driver(n);
    for _ in 0..90 {
        p.foes.clear();
        let q = p.haul_of(i).unwrap().at();
        beside(&mut p, v3(q[0], 0., q[1]), 25.0);
        p.update(1.0 / 30.0);
    }
    let high = |p: &Play| { let f = p.folk.iter().find(|f| f.i == i).unwrap(); (f.c.pos.y - p.w.solids.height(f.c.pos.x, f.c.pos.z), f.c.dead) };
    assert!(high(&p).0 > 0.5 && !high(&p).1, "nobody sits up there: {:?}", high(&p));
    let who = p.folk.iter().find(|f| f.i == i).unwrap().who();
    p.take(who, 1e5, fighter::Hit::default());
    for _ in 0..60 { p.foes.clear(); p.update(1.0 / 30.0); }
    assert!(high(&p).0.abs() < 0.12 && high(&p).1, "{:?}", high(&p));
}
/// Looks for a way for a wagon through each village, past the well, the lamps and the houses, and writes `lore/src/bends.rs`.
/// Only needed when a village, a road or what stands there has changed: `cargo test --release -p eldoria --test wagons -- --ignored`.
#[test]
#[ignore]
fn find_the_ways_through_the_villages() {
    ink::gl::blind();
    let f = eldoria::ui::fonts();
    let w = World::new(&f[2], &f[0], &mut |_| {});
    let mut o = String::new();
    let mut n = 0;
    for (i, a, b) in lore::routes::passages() {
        let c = &lore::lands::STOPS[i];
        let to = |p: [f64; 2]| ((p[0] - c.x).round() as i32, (p[1] - c.z).round() as i32);
        let (from, goal) = (to(a), to(b));
        let at = |p: (i32, i32)| (c.x as f32 + p.0 as f32, c.z as f32 + p.1 as f32);
        // so much room there is around a place, up to four metres
        let room = |p: (i32, i32)| { let (x, z) = at(p); [4.0f32, 3.2, 2.6, 2.2, 1.9, 1.7, 1.5].into_iter().find(|r| !w.solids.blocked(x, z, *r)).unwrap_or(0.0) };
        let mut cost = std::collections::HashMap::from([(from, 0.0f32)]);
        let mut by = std::collections::HashMap::new();
        let mut open = vec![from];
        while let Some(k) = (0..open.len()).min_by(|x, y| cost[&open[*x]].total_cmp(&cost[&open[*y]])) {
            let p = open.swap_remove(k);
            if p == goal { break }
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1), (1, 2), (2, 1), (-1, 2), (2, -1), (1, -2), (-2, 1), (-1, -2), (-2, -1)] {
                let q = (p.0 + d.0, p.1 + d.1);
                if q.0.abs() > 25 || q.1.abs() > 25 { continue }
                let r = room(q);
                if r < 1.5 && q != goal { continue }
                let g = cost[&p] + (d.0 as f32).hypot(d.1 as f32) * (1.0 + (4.0 - r).max(0.0) * 0.5);
                if g < *cost.get(&q).unwrap_or(&f32::MAX) {
                    cost.insert(q, g);
                    by.insert(q, p);
                    open.push(q);
                }
            }
        }
        if !by.contains_key(&goal) {
            println!("no way through {} from {from:?} to {goal:?}", c.name);
            continue;
        }
        let mut l = vec![goal];
        while let Some(p) = by.get(l.last().unwrap()) { l.push(*p) }
        l.reverse();
        let least = l.iter().map(|p| room(*p)).fold(9.0, f32::min);
        // every other point is enough
        let l: Vec<(i32, i32)> = l.iter().enumerate().filter(|(k, _)| k % 2 == 0 || *k + 1 == l.len()).map(|p| *p.1).collect();
        println!("{}: {} points, {least} m", c.name, l.len());
        o += &format!("    ({i}, &[{}]),\n", l.iter().map(|p| format!("[{}, {}]", p.0 * 10, p.1 * 10)).collect::<Vec<_>>().join(", "));
        n += 1;
    }
    let head = "/// How a wagon gets past the well and the houses in a village: which village, and points in tenths of a metre from its middle.\n/// Found by `find_the_ways_through_the_villages` in `game/tests/wagons.rs`.\n";
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../lore/src/bends.rs"), format!("{head}static BENDS: [(u8, &[[i16; 2]]); {n}] = [\n{o}];\n")).unwrap();
}
