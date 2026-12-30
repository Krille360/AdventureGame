//! The plots on which villages and towns can grow, as they lie in the world.
use eldoria::play::people::{NETS, PEOPLE};
use eldoria::play::*;
use ink::*;
use eldoria::world::map::{in_city, road, seat_street, shore, soil, street, WATER};
use lore::lands::{SEATS, STOPS};
use lore::routes::{name, verge, way, PLACES, VILLAGES};
use lore::sites::*;

/// The middle of a place, and how far from it people live there.
fn middle(p: usize) -> ([f32; 2], f32) {
    match p {
        0 => ([0.0, 10.0], 150.0),
        p if p < VILLAGES => ([SEATS[p - 1].x as f32, SEATS[p - 1].z as f32], SEATS[p - 1].r as f32),
        p => ([STOPS[p - VILLAGES].x as f32, STOPS[p - VILLAGES].z as f32], 40.0),
    }
}
/// How far it is from a point to the edge of the nearest street or road, below zero on it.
fn paving(p: usize, x: f32, z: f32) -> f32 {
    let open = (road(x as f64, z as f64) - verge(x as f64, z as f64)) as f32;
    match p {
        0 => street(x, z),
        p if p < VILLAGES => (seat_street(&SEATS[p - 1], x as f64, z as f64) as f32).min(open + 1.5),
        _ => open,
    }
}
/// What is around a place that nobody builds on: the ways of the wagons, and where people walk and stand.
struct Around {
    ways: Vec<[f32; 2]>,
    walks: Vec<([f32; 2], [f32; 2])>,
    stands: Vec<([f32; 2], f32, &'static str)>,
}
impl Around {
    fn of(w: &World, p: usize) -> Around {
        let (c, r) = middle(p);
        let near = |x: f32, z: f32| (x - c[0]).hypot(z - c[1]) < r + 30.0;
        let mut ways: Vec<[f32; 2]> = Vec::new();
        for n in 0..PLACES {
            for to in 0..PLACES {
                let Some(l) = way(n, to).filter(|l| l.len() < 3000.0) else { continue };
                let a = l.around();
                if c[0] + r + 30.0 < a[0] || c[0] - r - 30.0 > a[2] || c[1] + r + 30.0 < a[1] || c[1] - r - 30.0 > a[3] { continue }
                ways.extend(l.l.iter().step_by(2).map(|q| q.0).filter(|q| near(q[0], q[1])));
            }
        }
        ways.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        ways.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.4);
        let walks = NETS.iter().flat_map(|n| n.at.iter().flat_map(|q| q.3.iter().map(|k| ([q.1, q.2], [n.at[*k].1, n.at[*k].2])))).filter(|e| near(e.0[0], e.0[1])).collect();
        let mut stands: Vec<([f32; 2], f32, &'static str)> = PEOPLE[..masons::NEWCOMERS].iter().filter(|d| near(d.x, d.z)).map(|d| ([d.x, d.z], 1.2, "somebody")).collect();
        stands.extend(w.built.porches.iter().filter(|q| near(q.x, q.z)).map(|q| ([q.x, q.z], 2.0, "a door")));
        stands.extend(w.built.lamps.iter().filter(|q| near(q.pos.x, q.pos.z)).map(|q| ([q.pos.x, q.pos.z], 0.8, "a lamp")));
        stands.extend(w.built.fires.iter().filter(|q| near(q.pos.x, q.pos.z)).map(|q| ([q.pos.x, q.pos.z], 2.0, "a fire")));
        stands.extend(w.built.trees.iter().filter(|q| near(q[0], q[1])).map(|q| (*q, 1.6, "a tree")));
        stands.extend(w.built.spots.values().filter(|q| near(q.pos.x, q.pos.z)).map(|q| ([q.pos.x, q.pos.z], 1.2, "a place for somebody")));
        stands.extend(lore::data::LAIRS.iter().filter(|q| near(q.x, q.z)).map(|q| ([q.x, q.z], 22.0, "a lair")));
        Around { ways, walks, stands }
    }
}
/// Half of the ground that something stands on, along the map, and its middle.
type Ground = ([f32; 2], [f32; 2]);
fn ground(s: &Site, half: [f32; 2]) -> Ground {
    ([s.x, s.z], if s.turn % 2 == 0 { half } else { [half[1], half[0]] })
}
/// How far straight out from its door a house has a street, or the middle of the village.
fn ahead(s: &Site, half: [f32; 2]) -> Option<f32> {
    let (c, _) = middle(s.place as usize);
    (0..30).map(|i| i as f32 * 0.5).find(|l| {
        let q = s.at(if half == PLOT { HOUSE[0] } else { 0.0 }, half[1] + l);
        paving(s.place as usize, q[0], q[1]) < 0.4 || s.place as usize >= VILLAGES && (q[0] - c[0]).hypot(q[1] - c[1]) < 11.0
    })
}
/// What is wrong with a plot, if anything is.
fn wrong(w: &World, r: &Around, s: &Site, half: [f32; 2], others: &[Ground]) -> Option<String> {
    let p = s.place as usize;
    let (c, far) = middle(p);
    let h = if half == PLOT { s.at(HOUSE[0], HOUSE[1]) } else { [s.x, s.z] };
    if (h[0] - c[0]).hypot(h[1] - c[1]) > far - if (1..VILLAGES).contains(&p) { 10.0 } else { 0.0 } {
        return Some("too far out".into());
    }
    if p == 0 && !in_city(h[0], h[1], -9.0) {
        return Some("outside of the walls".into());
    }
    let me = ground(s, half);
    if others.iter().any(|o| ((me.0[0] - o.0[0]).abs() - me.1[0] - o.1[0]).max((me.0[1] - o.0[1]).abs() - me.1[1] - o.1[1]) < 1.0) {
        return Some("on somebody else's plot".into());
    }
    if let Some(q) = r.stands.iter().find(|q| s.beyond(half, q.0[0], q.0[1]) < q.1) {
        return Some(format!("too near to {}", q.2));
    }
    if r.ways.iter().any(|q| s.beyond(half, q[0], q[1]) < 4.6) {
        return Some("in the way of a wagon".into());
    }
    if r.walks.iter().any(|(a, b)| (0..=20).any(|i| { let t = i as f32 / 20.0; s.beyond(half, a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t) < 0.8 })) {
        return Some("where people walk".into());
    }
    let mut level = (f32::MAX, f32::MIN);
    for i in -8..=8 {
        for j in -7..=7 {
            let q = s.at((half[0] + 0.5) * i as f32 / 8.0, (half[1] + 0.5) * j as f32 / 7.0);
            if w.solids.founded(q[0], q[1], 0.7) || w.solids.paved(q[0], q[1], 0.0) {
                return Some(format!("something stands at {:.1} {:.1}", q[0], q[1]));
            }
            if paving(p, q[0], q[1]) < 0.5 {
                return Some("in the street".into());
            }
            let y = soil(q[0], q[1]);
            if y < WATER + 0.8 || shore(q[0] as f64, q[1] as f64) < 14.0 {
                return Some("under water".into());
            }
            level = (level.0.min(y), level.1.max(y));
        }
    }
    if level.1 - level.0 > if half == PLOT { 2.1 } else { 1.1 } {
        return Some(format!("on a slope of {:.1} m", level.1 - level.0));
    }
    ahead(s, half).filter(|l| *l < 9.0).is_none().then(|| "with its back to the street".into())
}
fn world() -> World {
    ink::gl::blind();
    let f = eldoria::ui::fonts();
    World::new(&f[2], &f[0], &mut |_| {})
}
/// Every plot is still free: nothing of the world stands on it, no wagon drives over it, nobody walks across it, and the door
/// looks at the street. And in a wood no tree grows there.
#[test]
fn every_plot_is_free() {
    let mut w = world();
    for p in 0..PLACES {
        let r = Around::of(&w, p);
        let mut others: Vec<Ground> = Vec::new();
        let l = SITES[of(p)].iter().map(|s| (s, PLOT)).chain(STORES.iter().filter(|s| s.place as usize == p).map(|s| (s, STALL)));
        for (i, (s, half)) in l.enumerate() {
            let t = wrong(&w, &r, s, half, &others);
            assert!(t.is_none(), "plot {i} in {}, {s:?}: {}", name(p), t.unwrap());
            others.push(ground(s, half));
            w.flora.update(v3(s.x, 0., s.z), &mut w.solids, 100_000);
            for k in 0..81 {
                let q = s.at(half[0] * ((k % 9) as f32 / 4.0 - 1.0), half[1] * ((k / 9) as f32 / 4.0 - 1.0));
                assert!(!w.solids.blocked(q[0], q[1], 0.4), "something has grown on plot {i} in {} at {q:?}", name(p));
                assert!(eldoria::world::map::haven(q[0], q[1]) < 0.0, "monsters walk about on plot {i} in {}", name(p));
            }
        }
    }
}
/// Where all wagons are at one time or another, near a village.
fn wagons(c: [f32; 2], far: f32) -> Vec<[f32; 2]> {
    let mut l = Vec::new();
    for n in 0..PLACES {
        for to in 0..VILLAGES {
            let Some(w) = way(n, to).filter(|w| w.len() < 3000.0) else { continue };
            let a = w.around();
            if c[0] + far < a[0] || c[0] - far > a[2] || c[1] + far < a[1] || c[1] - far > a[3] { continue }
            let mut b = lore::books::Hero::default();
            for (k, v) in [("g", to as f64 + 1.0), ("t", 1.0)] {
                lore::Books::set(&mut b, &format!("cart.{n}.{k}"), v);
            }
            let Some(h) = lore::wagons::haul(n, &b, 1.0) else { continue };
            let mut at = -4.0;
            while at < w.len() * 2.0 + 24.0 {
                if let Some((q, _)) = h.spot(at) {
                    let d = (q[0] - c[0]).hypot(q[1] - c[1]);
                    // nothing of it can be near before it has come that far
                    at += if d > far { (d - far).max(1.5) * 0.5 } else { l.push(q); 1.5 };
                } else { at += 1.5 }
            }
        }
    }
    l.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    l.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.4);
    l
}
const STEP: f32 = 1.2;
/// What there is on a circle around a village: stakes, a gate or nothing, a step at a time, and how much of it is no good.
/// A wagon needs so much room to each side.
fn circle(w: &World, p: usize, r: f32, wagons: &[[f32; 2]], room: f32) -> (String, u32) {
    let (c, _) = middle(p);
    let n = (r * std::f32::consts::TAU / STEP).round() as usize;
    let mut bad = 0;
    let mut l: Vec<u8> = (0..n).map(|i| {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let (x, z) = (c[0] + a.sin() * r, c[1] + a.cos() * r);
        let near = wagons.iter().map(|q| (q[0] - x).hypot(q[1] - z)).fold(99.0, f32::min);
        if near < room || road(x as f64, z as f64) < (room + 0.6) as f64 {
            return b'.';
        }
        let y = soil(x, z);
        let steep = [(a.sin(), a.cos()), (a.cos(), -a.sin())].iter().any(|d| (soil(x + d.0, z + d.1) - y).abs() > 1.0);
        let taken = w.solids.founded(x, z, 0.9) || w.built.lamps.iter().any(|q| (q.pos.x - x).hypot(q.pos.z - z) < 1.2);
        if y < WATER + 0.3 || steep || taken {
            bad += 1 + 3 * taken as u32;
            return b'~';
        }
        b'#'
    }).collect();
    // a few stakes between two gates, or in the water, are nothing one would put up
    for i in 0..n {
        if l[i] == b'#' && l[(i + n - 1) % n] != b'#' {
            let long = (0..n).take_while(|k| l[(i + k) % n] == b'#').count();
            if long < 4 {
                let by = l[(i + n - 1) % n];
                (0..long).for_each(|k| l[(i + k) % n] = by);
            }
        }
    }
    (String::from_utf8(l).unwrap(), bad)
}
/// The least that a palisade has to have inside.
fn least(w: &World, p: usize) -> f32 {
    let (c, _) = middle(p);
    let far = |x: f32, z: f32| (x - c[0]).hypot(z - c[1]);
    let mut r = 33.0f32;
    for s in &SITES[of(p)] {
        for k in 0..4 {
            let q = s.at(PLOT[0] * [-1.0, 1.0][k % 2], PLOT[1] * [-1.0, 1.0][k / 2]);
            r = r.max(far(q[0], q[1]) + 2.6);
        }
    }
    w.built.porches.iter().filter(|q| far(q.x, q.z) < 32.0).fold(r, |r, q| r.max(far(q.x, q.z) + 9.0))
}
/// A palisade can still stand where it is said to stand, with a gate wherever a wagon or a road goes through, and no lair near.
#[test]
fn nothing_is_in_the_way_of_a_palisade() {
    let w = world();
    let mut n = 0;
    for v in 0..PLACES - VILLAGES {
        let Some(r) = ring(v) else { continue };
        let p = VILLAGES + v;
        let (c, _) = middle(p);
        assert!(r.r >= least(&w, p), "{}", name(p));
        let (l, _) = circle(&w, p, r.r, &wagons(c, r.r + 8.0), 3.0);
        assert!(l.len() == r.steps.len() && l.bytes().zip(r.steps.bytes()).all(|(now, then)| now == b'#' || then != b'#'), "{}: {l}", name(p));
        assert!(lore::data::LAIRS.iter().all(|q| (q.x - c[0]).hypot(q.z - c[1]) > r.r + 8.0), "a lair by the palisade of {}", name(p));
        assert!(l.contains('.') && l.bytes().filter(|b| *b == b'#').count() > 60, "{}", name(p));
        n += 1;
    }
    assert!(n >= 28, "only {n} palisades");
}
/// Every job has somebody to do it, whoever moves in lives in front of their own door, and whoever keeps a store stands
/// behind its counter.
#[test]
fn somebody_builds_everywhere() {
    for p in 0..PLACES {
        for n in order(p) {
            assert!(masons::crew(*n).len() >= 2, "only {} for {} in {}", masons::crew(*n).len(), masons::called(*n), name(p));
        }
    }
    for (n, s) in SITES.iter().enumerate() {
        for k in 0..masons::FAMILY {
            let d = &PEOPLE[masons::NEWCOMERS + n * masons::FAMILY + k];
            let q = s.porch();
            assert!((d.x - q[0]).hypot(d.z - q[1]) < 3.6 && s.gap(d.x, d.z) < 0.6, "{} of plot {n} lives at {} {}", d.name, d.x, d.z);
        }
    }
    for s in &STORES {
        let v = s.place as usize - VILLAGES;
        let (d, q) = (&PEOPLE[masons::KEEPERS + v], eldoria::world::built::hamlet::KEEPER);
        let q = s.at(q[0], q[1]);
        assert!(d.shop == "store" && (d.x - q[0]).hypot(d.z - q[1]) < 0.05 && (d.yaw - s.yaw()).abs() < 0.01, "the keeper of {} at {} {}", name(s.place as usize), d.x, d.z);
    }
    assert_eq!(masons::STAFF + lore::places::STAFF + lore::wagons::COACHES.len(), PEOPLE.len());
}
fn play() -> Box<Play> {
    let w = world();
    let mut p = Box::new(Play::new(eldoria::save::Save::fresh("Nobody", "hunter", "human"), w, std::rc::Rc::new(assets::Assets::new())));
    p.s.set("clock", 0.03);
    p.s.set("day", 2.0);
    p.update(1.0 / 30.0);
    p
}
/// Somebody looks on while a job is done from beginning to end, and nothing is missing. Gives which parts it had, how many
/// minutes it took, and how high somebody climbed.
fn look_on(p: &mut Play, n: usize) -> (Vec<Phase>, f32, f32) {
    p.half_built(n, 0);
    let all = used(n, work(n));
    let (mut phases, mut up, mut last, mut secs) = (vec![], 0.0f32, (0, 0.0f32), 0.0f32);
    for t in 0..(30 * 60 * 90) {
        if let Some(w) = p.works(n) {
            // a few steps away from where they are
            let c = masons::scene_of(n, w.w);
            let m = middle(place(n)).0;
            let d = [m[0] - c[0], m[1] - c[1]];
            let l = d[0].hypot(d[1]);
            let at = if l < 1.0 { [c[0] + 14.0, c[1]] } else { [c[0] + d[0] / l * 14.0, c[1] + d[1] / l * 14.0] };
            p.men[0].pos = v3(at[0], p.height(at[0], at[1]), at[1]);
        }
        (p.men[0].hidden, p.men[0].immune) = (9.0, 9.0);
        // the same morning all the time, and everything they need
        if p.s.f("clock") > 0.4 { p.s.set("clock", 0.03); }
        if p.works(n).is_some() {
            p.s.set(&key(n, "log"), all[0] as f64);
            p.s.set(&key(n, "stone"), all[1] as f64);
        }
        p.sky.rain = 0.0;
        // whoever is chased indoors comes out again when it is over, but that is not what this is about
        p.foes.clear();
        p.update(1.0 / 30.0);
        secs = t as f32 / 30.0;
        let Some(w) = p.works(n) else { break };
        if phases.last() != Some(&w.phase()) { phases.push(w.phase()); }
        if w.w != last.0 { last = (w.w, secs); }
        assert!(secs - last.1 < 240.0, "{} in {}: nobody has done anything for four minutes, in {:?} after {} strokes: {:?}", masons::called(n), name(place(n)), w.phase(), w.w, masons::crew(n).iter().map(|i| p.folk.iter().find(|f| f.i == *i).map(|f| (f.c.pos, f.c.dead, p.builds_at(*i)))).collect::<Vec<_>>());
        for i in masons::crew(n) {
            let Some(f) = p.folk.iter().find(|f| f.i == *i) else { continue };
            let c = masons::scene_of(n, w.w);
            if (f.c.pos.x - c[0]).hypot(f.c.pos.z - c[1]) < 9.0 { up = up.max(f.c.pos.y - soil(f.c.pos.x, f.c.pos.z)); }
        }
    }
    assert!(p.works(n).is_none() && built(&p.s, n), "{} in {}: {:?} after {:.0} minutes", masons::called(n), name(place(n)), p.works(n), secs / 60.0);
    // nobody is left on a roof or in a wall
    for _ in 0..(30 * 40) {
        p.foes.clear();
        p.update(1.0 / 30.0);
    }
    for f in p.folk.iter().filter(|f| !f.hidden() && masons::crew(n).contains(&f.i)) {
        assert!(!p.w.solids.blocked(f.c.pos.x, f.c.pos.z, 0.1) && (f.c.pos.y - p.height(f.c.pos.x, f.c.pos.z)).abs() < 0.6, "{} is left at {:?}", f.d.name, f.c.pos);
    }
    println!("{} in {}: {:.0} minutes, {up:.1} m up, {phases:?}", masons::called(n), name(place(n)), secs / 60.0);
    assert_eq!(phases, parts(n).iter().map(|q| q.0).collect::<Vec<_>>());
    (phases, secs / 60.0, up)
}
/// How long somebody takes who walks from one place to another as people do, and 999 if they never get there.
fn goes(p: &mut Play, from: Vec3, to: Vec3, r: f32) -> f32 {
    let (mut at, mut nav, mut secs) = (from, nav::Nav::slim(), 0.0);
    while (at - to).flat() > if r < 0.3 { 0.5 } else { 1.0 } {
        p.w.ways.refresh();
        let y = p.w.ways.steer(&p.w.solids, &mut nav, at, to, 1.0 / 30.0);
        let d = Vec3::heading(y) * (1.8 / 30.0);
        if !nav.hold { p.w.solids.walk(&mut at, d.x, d.z, r); }
        secs += 1.0 / 30.0;
        if secs > 200.0 { return 999.0 }
    }
    secs
}
/// Those who live there go to the plot, dig, lay stones, raise beams, climb up to the roof and down again, lay the street, and
/// in the end somebody else lives there.
#[test]
fn a_house_is_built_while_one_looks_on() {
    for n in [of(11).start, of(5).start + 1, of(40).start, of(9).start] {
        let mut p = play();
        let (_, min, up) = look_on(&mut p, n);
        let s = &SITES[n];
        assert!(up > 1.2, "nobody has climbed up to the roof on plot {n}");
        assert!((15.0..60.0).contains(&min), "{min} minutes");
        let here = p.folk.iter().filter(|f| masons::home_of(f.i) == Some(n)).count();
        assert_eq!(here, masons::FAMILY, "nobody has moved in on plot {n}");
        let q = s.at(HOUSE[0], HOUSE[1]);
        assert!(p.w.solids.blocked(q[0], q[1], 0.1) && p.w.built.porches.iter().any(|d| (d.x - s.porch()[0]).hypot(d.z - s.porch()[1]) < 0.1));
    }
}
/// A village gets a store with somebody behind the counter, and stones around its well.
#[test]
fn a_village_gets_a_store_and_a_square() {
    let mut p = play();
    for (n, s) in STORES.iter().enumerate() {
        // whoever is in there when the counter is put up comes out beside it
        p.half_built(job(Kind::Store, s.place as usize - VILLAGES), 9999);
        let q = [s.at(-0.45, -0.3), s.at(-0.45, 4.0)].map(|q| v3(q[0], p.height(q[0], q[1]), q[1]));
        for (from, to) in [(q[0], q[1]), (q[1], q[0])] {
            let secs = goes(&mut p, from, to, 0.294);
            assert!(secs < 15.0, "store {n} in {}: from {from:?} to {to:?}", name(s.place as usize));
        }
    }
    for v in [1, 14, 28] {
        let mut p = play();
        let n = job(Kind::Store, v);
        look_on(&mut p, n);
        let keeper = p.folk.iter().find(|f| f.i == masons::KEEPERS + v).expect("nobody keeps the store");
        let q = keeper.c.pos;
        assert!((q.x - PEOPLE[keeper.i].x).hypot(q.z - PEOPLE[keeper.i].z) < 0.6, "the keeper is at {q:?}");
        look_on(&mut p, job(Kind::Square, v));
    }
}
/// And at last a palisade. Nobody gets through it, but through its gates, and there everybody finds the way in and out.
#[test]
fn a_palisade_keeps_out_and_lets_in() {
    let v = 12;
    let mut p = play();
    let n = job(Kind::Wall, v);
    look_on(&mut p, n);
    let r = ring(v).unwrap();
    let c = middle(VILLAGES + v).0;
    p.men[0].pos = v3(c[0] + 5.0, p.height(c[0] + 5.0, c[1]), c[1]);
    p.w.flora.update(p.men[0].pos, &mut p.w.solids, 100_000);
    let mut shut = 0;
    for (i, b) in r.steps.bytes().enumerate() {
        let q = eldoria::world::built::hamlet::on_ring(v, i as f32, -3.0);
        let out = v3(q.x - c[0], 0., q.z - c[1]).norm();
        let mut at = q;
        for _ in 0..40 { p.w.solids.walk(&mut at, out.x * 0.15, out.z * 0.15, 0.35); }
        let through = (at.x - c[0]).hypot(at.z - c[1]) > r.r + 0.5;
        if b == b'#' { assert!(!through, "one walks through the stakes at step {i}"); shut += 1; }
    }
    assert!(shut > 60);
    for n in 0..3 {
        // from the well to somewhere outside, straight through the stakes
        let i = r.steps.bytes().enumerate().filter(|b| b.1 == b'#').nth(20 + n * 25).unwrap().0;
        let to = eldoria::world::built::hamlet::on_ring(v, i as f32, 16.0);
        for (from, to) in [(v3(c[0] + 6.0, 0., c[1] + 3.0), to), (to, v3(c[0] + 6.0, 0., c[1] + 3.0))] {
            assert!(goes(&mut p, from, to, 0.35) < 150.0, "nobody finds the way from {from:?} to {to:?}");
        }
    }
}
/// Writes them down in `lore/src/plots.rs`. Whatever is there already is kept and stays first in its place, because there may be
/// houses there in somebody's world.
#[test]
#[ignore]
fn find_room_for_more_houses() {
    let w = world();
    let mut all: Vec<Site> = Vec::new();
    for p in 0..PLACES {
        let r = Around::of(&w, p);
        let (c, far) = middle(p);
        let mut l: Vec<(f32, Site)> = Vec::new();
        let n = far as i32 + 2;
        let step = if p == 0 { 3 } else { 1 };
        let mut why = std::collections::BTreeMap::new();
        for i in (-n..=n).step_by(step) {
            for j in (-n..=n).step_by(step) {
                for turn in 0..4 {
                    let s = Site { place: p as u8, x: c[0] + i as f32, z: c[1] + j as f32, turn };
                    match wrong(&w, &r, &s, PLOT, &[]) {
                        None => {
                            let q = s.at(HOUSE[0], HOUSE[1]);
                            let slope = (0..25).map(|k| { let q = s.at(PLOT[0] * ((k % 5) as f32 / 2.0 - 1.0), PLOT[1] * ((k / 5) as f32 / 2.0 - 1.0)); soil(q[0], q[1]) }).fold((f32::MAX, f32::MIN), |a, y| (a.0.min(y), a.1.max(y)));
                            // near the middle, near the street, and on level ground
                            l.push(((q[0] - c[0]).hypot(q[1] - c[1]) * if p < VILLAGES { 0.15 } else { 0.6 } + (ahead(&s, PLOT).unwrap() - 2.0).abs() + (slope.1 - slope.0) * 6.0, s));
                        }
                        Some(t) => *why.entry(t.split(" at ").next().unwrap().split(" of ").next().unwrap().to_string()).or_insert(0) += 1,
                    }
                }
            }
        }
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        let most = if p == 0 { 6 } else if p < VILLAGES { 4 } else { 3 };
        let mut mine: Vec<Site> = SITES[of(p)].to_vec();
        for (_, s) in &l {
            if mine.len() < most && wrong(&w, &r, s, PLOT, &mine.iter().map(|s| ground(s, PLOT)).collect::<Vec<_>>()).is_none() {
                mine.push(*s);
            }
        }
        println!("{}: {} of {} {:?}", name(p), mine.len(), l.len(), if mine.len() < most { why } else { Default::default() });
        all.extend(mine);
    }
    // and in every village one place for a store, as near the well as there is room for it, that looks at whoever comes by
    let mut stores: Vec<Site> = Vec::new();
    let mut rings: Vec<(f32, String)> = Vec::new();
    for p in VILLAGES..PLACES {
        let r = Around::of(&w, p);
        let (c, _) = middle(p);
        let others: Vec<Ground> = all.iter().filter(|s| s.place as usize == p).map(|s| ground(s, PLOT)).collect();
        let l = (-52..=52).flat_map(|i| (-52..=52).map(move |j| (i as f32 * 0.5, j as f32 * 0.5))).filter(|d| (10.0..26.0).contains(&d.0.hypot(d.1)));
        let old = STORES.iter().find(|s| s.place as usize == p).copied();
        let s = old.or_else(|| l.flat_map(|d| (0..4).map(move |turn| Site { place: p as u8, x: c[0] + d.0, z: c[1] + d.1, turn })).filter_map(|s| {
            let far = (s.x - c[0]).hypot(s.z - c[1]);
            // whoever stands behind the counter sees the well, more or less
            let look = s.at(0.0, 1.0);
            let sees = ((c[0] - s.x) * (look[0] - s.x) + (c[1] - s.z) * (look[1] - s.z)) / far;
            wrong(&w, &r, &s, STALL, &others).is_none().then(|| (far - sees * 9.0 + ahead(&s, STALL).unwrap() * 0.5, s))
        }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1));
        stores.extend(s);
        let near = lore::data::LAIRS.iter().map(|q| (q.x - c[0]).hypot(q.z - c[1])).fold(999.0, f32::min);
        let from = least(&w, p);
        let l = wagons(c, from + 24.0);
        let best = (0..14).map(|k| (from + k as f32).ceil()).filter(|r| near > r + 8.0).map(|r| { let (l, bad) = circle(&w, p, r, &l, 3.3); (bad as f32 + r * 0.8, r, l) }).min_by(|a, b| a.0.total_cmp(&b.0));
        let (r, l) = best.filter(|b| b.2.bytes().filter(|b| *b == b'#').count() > 60).map_or((0.0, String::new()), |b| (b.1, b.2));
        println!("{}: a store {:?}, a palisade {r} m out: {l}", name(p), s.map(|s| (s.x - c[0], s.z - c[1], s.turn)));
        rings.push((r, l));
    }
    let head = "/// Where there is room for another house: in which place, the middle of the plot, and which way it looks, in quarters of a turn.\n/// Found by `find_room_for_more_houses` in `game/tests/sites.rs`.\n";
    let line = |l: &[Site]| l.iter().map(|s| format!("    Site {{ place: {}, x: {:?}, z: {:?}, turn: {} }},\n", s.place, s.x, s.z, s.turn)).collect::<String>();
    let l = line(&all);
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../lore/src/plots.rs"), format!("{head}pub static SITES: [Site; {}] = [\n{l}];\n/// Where there is room for a store in the villages, in their order.\npub static STORES: [Site; {}] = [\n{}];\n/// Where a palisade can stand around each village.\npub static RINGS: [Ring; {}] = [\n{}];\n", all.len(), stores.len(), line(&stores), rings.len(), rings.iter().map(|r| format!("    Ring {{ r: {:?}, steps: {:?} }},\n", r.0, r.1)).collect::<String>())).unwrap();
}
/// Nothing is in the way of the large houses of the towns either, and they are in nobody's way: they stand clear of the
/// streets, the wagons, the ways people walk and whoever stands somewhere, and one comes straight out into a street.
#[test]
fn the_large_houses_stand_clear() {
    use lore::places::{HOUSE, HOUSES};
    let w = world();
    let mut wrong: Vec<String> = Vec::new();
    for h in &HOUSES {
        let p = (0..VILLAGES).find(|p| name(*p) == h.town).unwrap();
        let r = Around::of(&w, p);
        let s = Site { place: p as u8, x: h.x, z: h.z, turn: h.turn };
        let mut bad = |t: String| wrong.push(format!("{} in {}: {t}", h.name, h.town));
        for i in 0..=16 {
            for j in 0..=12 {
                let q = h.at(HOUSE[0] * (i as f32 / 8.0 - 1.0), HOUSE[1] * (j as f32 / 6.0 - 1.0));
                if paving(p, q[0], q[1]) < -0.65 { bad(format!("in the street at {q:?}")); }
            }
        }
        if let Some(q) = r.ways.iter().find(|q| s.beyond(HOUSE, q[0], q[1]) < 2.4) { bad(format!("a wagon goes by at {q:?}")); }
        for (a, b) in &r.walks {
            if (0..=20).any(|i| { let t = i as f32 / 20.0; s.beyond(HOUSE, a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t) < 0.35 }) { bad(format!("somebody walks through it from {a:?} to {b:?}")); }
        }
        for d in PEOPLE[..masons::STAFF].iter().filter(|d| s.beyond(HOUSE, d.x, d.z) < 0.4 && d.shop.is_empty() && d.job.is_empty() && !d.named) { bad(format!("{} stands at {} {}", d.name, d.x, d.z)); }
        for q in SITES[of(p)].iter() {
            let (a, b) = (ground(&s, HOUSE), ground(q, PLOT));
            if ((a.0[0] - b.0[0]).abs() - a.1[0] - b.1[0]).max((a.0[1] - b.0[1]).abs() - a.1[1] - b.1[1]) < 0.3 { bad(format!("on the plot at {} {}", q.x, q.z)); }
        }
        let Some(l) = (0..40).map(|i| i as f32 * 0.5).find(|l| { let q = h.at(0.0, HOUSE[1] + l); paving(p, q[0], q[1]) < 0.4 }) else { bad("no street before the door".into()); continue };
        if let Some(k) = (0..(l * 4.0) as i32 + 4).find(|k| { let q = h.at(0.0, HOUSE[1] + 0.4 + *k as f32 * 0.25); w.solids.founded(q[0], q[1], 0.42) }) { bad(format!("something stands {} m before the door", k as f32 * 0.25)); }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
