//! Every door in the world can be walked up to, and every training yard opens on a street.
use eldoria::world::{built::*, map::*};
use ink::*;
use lore::{lands::SEATS, places::Seat};

fn world() -> Built {
    ink::gl::blind();
    let f = eldoria::ui::fonts();
    Built::new(&f[2], &f[0], &mut |_| {})
}
/// The ground around a place, in small squares, and how far one has to walk to each of them from its middle.
struct Ways {
    x: f32,
    z: f32,
    far: Vec<u32>,
}
const SIDE: usize = 1000;
const STEP: f32 = 0.4;
impl Ways {
    fn from(s: &Solids, x: f32, z: f32) -> Ways {
        let mut w = Ways { x, z, far: vec![u32::MAX; SIDE * SIDE] };
        let at = |i: usize| (x + ((i % SIDE) as f32 - SIDE as f32 / 2.0) * STEP, z + ((i / SIDE) as f32 - SIDE as f32 / 2.0) * STEP);
        let free: Vec<bool> = (0..SIDE * SIDE).map(|i| at(i)).map(|(x, z)| !s.blocked(x, z, 0.33)).collect();
        let start = (0..SIDE * SIDE).filter(|i| free[*i]).min_by_key(|i| (((at(*i).0 - x).hypot(at(*i).1 - z)) * 10.0) as u32).unwrap();
        w.far[start] = 0;
        let mut next = std::collections::VecDeque::from([start]);
        while let Some(i) = next.pop_front() {
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (a, b) = ((i % SIDE) as i32 + di, (i / SIDE) as i32 + dj);
                if a < 0 || b < 0 || a >= SIDE as i32 || b >= SIDE as i32 {
                    continue;
                }
                let k = a as usize + b as usize * SIDE;
                if free[k] && w.far[k] == u32::MAX {
                    w.far[k] = w.far[i] + 1;
                    next.push_back(k);
                }
            }
        }
        w
    }
    /// Whether one gets there, or to within an arm's length of it.
    fn reaches(&self, p: Vec3) -> bool {
        let k = |a: f32, b: f32| ((a - b) / STEP + SIDE as f32 / 2.0).round() as i32;
        let (i, j) = (k(p.x, self.x), k(p.z, self.z));
        (-2..=2).any(|a| (-2..=2).any(|b| {
            let (i, j) = (i + a, j + b);
            i >= 0 && j >= 0 && i < SIDE as i32 && j < SIDE as i32 && self.far[i as usize + j as usize * SIDE] != u32::MAX
        }))
    }
}
#[test]
fn every_door_can_be_reached_from_the_middle_of_town_and_every_yard_opens_on_a_street() {
    let w = world();
    let s = &w.solids;
    let middle = |s: &Seat| (s.x as f32, s.z as f32);
    for (k, (x, z)) in std::iter::once((0.0, 10.0)).chain(SEATS.iter().map(middle)).enumerate() {
        let name = if k == 0 { "Lightholm" } else { SEATS[k - 1].name };
        let ways = Ways::from(s, x, z);
        let near = |p: Vec3| (p.x - x).hypot(p.z - z) < 190.0;
        for p in w.porches.iter().filter(|p| near(**p)) {
            assert!(ways.reaches(*p), "{name}: nobody gets to the door at {p:?}");
        }
        for d in w.doors.iter().filter(|d| near(d.mid)) {
            for side in [-1.6, 1.6] {
                let p = d.mid + Vec3::heading(d.base) * side;
                assert!(ways.reaches(p), "{name}: nobody gets through the door at {:?}", d.mid);
            }
        }
        let Some((seat, y)) = k.checked_sub(1).map(|k| (&SEATS[k], yards::Yard::all().nth(k).unwrap())) else { continue };
        // how far it is from the middle of each side to a street, and how far one can walk straight out, two abreast
        let side = |d: Vec3| {
            let p = y.at + d * (if d.x.abs() == y.front.x.abs() { y.d } else { y.w } + 0.5);
            let street = road(p.x as f64, p.z as f64).min(seat_street(seat, p.x as f64, p.z as f64)) as f32;
            let free = |l: f32| [-1.0, 0.0, 1.0].iter().all(|u| !s.blocked(p.x + d.x * l + d.z * u, p.z + d.z * l + d.x * u, 0.3));
            (street, (1..60).map(|i| i as f32 * 0.25).take_while(|l| free(*l)).last().unwrap_or(0.0))
        };
        let (street, clear) = side(y.front);
        assert!(clear >= 4.0_f32.min(street), "{name}: something stands before the gate, {clear} m from it");
        assert!(street < 13.0, "{name}: the yard lies {street} m from any street");
        assert!(ways.reaches(y.at(0.0, y.d + 1.5)) && ways.reaches(y.at(0.0, 0.0)), "{name}: nobody gets into the yard");
        for d in [v3(1., 0., 0.), v3(-1., 0., 0.), v3(0., 0., 1.), v3(0., 0., -1.)] {
            let o = side(d);
            assert!(o.0 > street - 0.5 || o.1 < 4.0_f32.min(o.0), "{name}: the gate should look {d:?}, where a street is {} m away and not {street}", o.0);
        }
    }
}
/// The villages and farms far from any city: one gets away from every door there.
#[test]
fn no_door_is_walled_in() {
    let w = world();
    for p in &w.porches {
        let mut free = std::collections::HashSet::from([(0i32, 0i32)]);
        let mut next = vec![(0i32, 0i32)];
        let mut out = false;
        while let Some((i, j)) = next.pop() {
            if i.abs().max(j.abs()) >= 40 {
                out = true;
                break;
            }
            for k in [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)] {
                // the first steps are taken past whatever stands beside the door
                let near = k.0.abs().max(k.1.abs()) <= 2;
                if !free.contains(&k) && (near || !w.solids.blocked(p.x + k.0 as f32 * 0.3, p.z + k.1 as f32 * 0.3, 0.33)) {
                    free.insert(k);
                    next.push(k);
                }
            }
        }
        assert!(out, "the door at {p:?} is walled in");
    }
}
