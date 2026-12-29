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
/// How far straight out from its door a house has a street, or the middle of the village.
fn ahead(s: &Site) -> Option<f32> {
    let (c, _) = middle(s.place as usize);
    (0..30).map(|i| i as f32 * 0.5).find(|l| {
        let q = s.at(HOUSE[0], PLOT[1] + l);
        paving(s.place as usize, q[0], q[1]) < 0.4 || s.place as usize >= VILLAGES && (q[0] - c[0]).hypot(q[1] - c[1]) < 11.0
    })
}
/// What is wrong with a plot, if anything is.
fn wrong(w: &World, r: &Around, s: &Site, others: &[Site]) -> Option<String> {
    let p = s.place as usize;
    let (c, far) = middle(p);
    let h = s.at(HOUSE[0], HOUSE[1]);
    if (h[0] - c[0]).hypot(h[1] - c[1]) > far - if (1..VILLAGES).contains(&p) { 10.0 } else { 0.0 } {
        return Some("too far out".into());
    }
    if p == 0 && !in_city(h[0], h[1], -9.0) {
        return Some("outside of the walls".into());
    }
    for o in others {
        let (a, b) = if s.turn % 2 == o.turn % 2 { (PLOT[0] * 2.0, PLOT[1] * 2.0) } else { (PLOT[0] + PLOT[1], PLOT[0] + PLOT[1]) };
        let (a, b) = if s.turn % 2 == 0 || s.turn % 2 != o.turn % 2 { (a, b) } else { (b, a) };
        if ((s.x - o.x).abs() - a).max((s.z - o.z).abs() - b) < 1.0 {
            return Some("on somebody else's plot".into());
        }
    }
    if let Some(q) = r.stands.iter().find(|q| s.gap(q.0[0], q.0[1]) < q.1) {
        return Some(format!("too near to {}", q.2));
    }
    if r.ways.iter().any(|q| s.gap(q[0], q[1]) < 4.6) {
        return Some("in the way of a wagon".into());
    }
    if r.walks.iter().any(|(a, b)| (0..=20).any(|i| { let t = i as f32 / 20.0; s.gap(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t) < 0.8 })) {
        return Some("where people walk".into());
    }
    let mut ground = (f32::MAX, f32::MIN);
    for i in -8..=8 {
        for j in -7..=7 {
            let q = s.at((PLOT[0] + 0.5) * i as f32 / 8.0, (PLOT[1] + 0.5) * j as f32 / 7.0);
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
            ground = (ground.0.min(y), ground.1.max(y));
        }
    }
    if ground.1 - ground.0 > 2.1 {
        return Some(format!("on a slope of {:.1} m", ground.1 - ground.0));
    }
    ahead(s).filter(|l| *l < 9.0).is_none().then(|| "with its back to the street".into())
}
fn world() -> World {
    ink::gl::blind();
    let f = eldoria::ui::fonts();
    World::new(&f[2], &f[0], &mut |_| {})
}
/// Writes them down in `lore/src/plots.rs`. Whatever is there already is kept and stays first in its place, because there may be
/// houses there in somebody's world.
/// Every plot is still free: nothing of the world stands on it, no wagon drives over it, nobody walks across it, and the door
/// looks at the street. And in a wood no tree grows there.
#[test]
fn every_plot_is_free() {
    let mut w = world();
    let mut around: Option<(u8, Around)> = None;
    for (i, s) in SITES.iter().enumerate() {
        if around.as_ref().is_none_or(|a| a.0 != s.place) {
            around = Some((s.place, Around::of(&w, s.place as usize)));
        }
        let others: Vec<Site> = SITES[..i].iter().filter(|o| o.place == s.place).copied().collect();
        let t = wrong(&w, &around.as_ref().unwrap().1, s, &others);
        assert!(t.is_none(), "plot {i} in {}, {s:?}: {}", name(s.place as usize), t.unwrap());
        w.flora.update(v3(s.x, 0., s.z), &mut w.solids, 100_000);
        for k in 0..81 {
            let q = s.at(PLOT[0] * ((k % 9) as f32 / 4.0 - 1.0), PLOT[1] * ((k / 9) as f32 / 4.0 - 1.0));
            assert!(!w.solids.blocked(q[0], q[1], 0.4), "something has grown on plot {i} in {} at {q:?}", name(s.place as usize));
            assert!(eldoria::world::map::haven(q[0], q[1]) < 0.0, "monsters walk about on plot {i}");
        }
    }
}
/// Everybody who grows has somebody to build, and whoever moves in lives in front of their own door.
#[test]
fn somebody_builds_everywhere() {
    for (n, s) in SITES.iter().enumerate() {
        let l = masons::crew(n);
        assert!(l.len() >= 2, "only {} to build on plot {n} in {}", l.len(), name(s.place as usize));
        for k in 0..masons::FAMILY {
            let d = &PEOPLE[masons::NEWCOMERS + n * masons::FAMILY + k];
            let q = s.porch();
            assert!((d.x - q[0]).hypot(d.z - q[1]) < 3.6 && s.gap(d.x, d.z) < 0.6, "{} of plot {n} lives at {} {}", d.name, d.x, d.z);
        }
    }
    assert_eq!(masons::NEWCOMERS + SITES.len() * masons::FAMILY, PEOPLE.len());
}
fn play() -> Box<Play> {
    let w = world();
    let mut p = Box::new(Play::new(eldoria::save::Save::fresh("Nobody", "hunter", "human"), w, std::rc::Rc::new(assets::Assets::new())));
    p.s.set("clock", 0.03);
    p.s.set("day", 2.0);
    p.update(1.0 / 30.0);
    p
}
/// Those who live there go to the plot, dig, lay stones, raise beams, climb up to the roof and down again, and in the end
/// somebody else lives there.
#[test]
fn a_house_is_built_while_one_looks_on() {
    for n in [of(11).start, of(5).start + 1, of(40).start, of(9).start] {
        let mut p = play();
        p.half_built(n, 0);
        let s = &SITES[n];
        let at = s.at(0.0, PLOT[1] + 9.0);
        let mut poses = std::collections::BTreeMap::new();
        let (mut phases, mut up, mut last, mut secs) = (vec![], 0.0f32, (0, 0.0f32), 0.0f32);
        let all = used(WORK);
        for t in 0..(30 * 60 * 60) {
            let y = p.height(at[0], at[1]);
            p.men[0].pos = v3(at[0], y, at[1]);
            (p.men[0].hidden, p.men[0].immune) = (9.0, 9.0);
            // the same morning all the time, and everything they need
            if p.s.f("clock") > 0.4 { p.s.set("clock", 0.03); }
            p.s.set(&key(n, "log"), all[0] as f64);
            p.s.set(&key(n, "stone"), all[1] as f64);
            p.sky.rain = 0.0;
            p.update(1.0 / 30.0);
            secs = t as f32 / 30.0;
            let Some(w) = p.works(n) else { break };
            if phases.last() != Some(&phase(w.w)) { phases.push(phase(w.w)); }
            if w.w != last.0 { last = (w.w, secs); }
            assert!(secs - last.1 < 240.0, "plot {n}: nobody has done anything for four minutes, in {:?} after {} strokes: {:?}", phase(w.w), w.w, masons::crew(n).iter().map(|i| p.folk.iter().find(|f| f.i == *i).map(|f| (f.c.pos, f.c.dead))).collect::<Vec<_>>());
            for i in masons::crew(n) {
                let Some(f) = p.folk.iter().find(|f| f.i == *i) else { continue };
                if let Some(c) = p.chore_of(*i) {
                    *poses.entry((c.tool, c.load)).or_insert(0) += 1;
                }
                let high = f.c.pos.y - soil(f.c.pos.x, f.c.pos.z);
                if s.gap(f.c.pos.x, f.c.pos.z) < 1.0 { up = up.max(high); }
            }
        }
        let min = secs / 60.0;
        println!("plot {n} in {}: {min:.0} minutes, {up:.1} m up, {phases:?}, {poses:?}", name(s.place as usize));
        assert!(p.works(n).is_none() && built(&p.s, n), "plot {n}: {:?} after {min:.0} minutes", p.works(n));
        assert_eq!(phases, [Phase::Digging, Phase::Footing, Phase::Frame, Phase::Walls, Phase::Roof, Phase::Finish]);
        assert!(up > 1.2, "nobody has climbed up to the roof on plot {n}");
        assert!((15.0..50.0).contains(&min), "{min} minutes");
        // somebody moves in, and nobody is left on the roof or in the wall
        for _ in 0..(30 * 40) {
            p.update(1.0 / 30.0);
        }
        let here = p.folk.iter().filter(|f| masons::home_of(f.i) == Some(n)).count();
        assert_eq!(here, masons::FAMILY, "nobody has moved in on plot {n}");
        let q = s.at(HOUSE[0], HOUSE[1]);
        assert!(p.w.solids.blocked(q[0], q[1], 0.1) && p.w.built.porches.iter().any(|d| (d.x - s.porch()[0]).hypot(d.z - s.porch()[1]) < 0.1));
        for f in p.folk.iter().filter(|f| !f.hidden() && s.gap(f.c.pos.x, f.c.pos.z) < 2.0) {
            assert!(!p.w.solids.blocked(f.c.pos.x, f.c.pos.z, 0.1) && (f.c.pos.y - p.height(f.c.pos.x, f.c.pos.z)).abs() < 0.6, "{} is left at {:?}", f.d.name, f.c.pos);
        }
    }
}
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
                    match wrong(&w, &r, &s, &[]) {
                        None => {
                            let q = s.at(HOUSE[0], HOUSE[1]);
                            let slope = (0..25).map(|k| { let q = s.at(PLOT[0] * ((k % 5) as f32 / 2.0 - 1.0), PLOT[1] * ((k / 5) as f32 / 2.0 - 1.0)); soil(q[0], q[1]) }).fold((f32::MAX, f32::MIN), |a, y| (a.0.min(y), a.1.max(y)));
                            // near the middle, near the street, and on level ground
                            l.push(((q[0] - c[0]).hypot(q[1] - c[1]) * if p < VILLAGES { 0.15 } else { 0.6 } + (ahead(&s).unwrap() - 2.0).abs() + (slope.1 - slope.0) * 6.0, s));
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
            if mine.len() < most && wrong(&w, &r, s, &mine).is_none() {
                mine.push(*s);
            }
        }
        println!("{}: {} of {} {:?}", name(p), mine.len(), l.len(), if mine.len() < most { why } else { Default::default() });
        all.extend(mine);
    }
    let head = "/// Where there is room for another house: in which place, the middle of the plot, and which way it looks, in quarters of a turn.\n/// Found by `find_room_for_more_houses` in `game/tests/sites.rs`.\n";
    let l: String = all.iter().map(|s| format!("    Site {{ place: {}, x: {:?}, z: {:?}, turn: {} }},\n", s.place, s.x, s.z, s.turn)).collect();
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../lore/src/plots.rs"), format!("{head}pub static SITES: [Site; {}] = [\n{l}];\n", all.len())).unwrap();
}
