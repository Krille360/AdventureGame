//! The roads as one net, and the ways of the wagons along it from one place to another.

use crate::lands::{ROADS, SEATS, STOPS};
use std::sync::OnceLock;

/// Places by number: the capital, then the towns as in `SEATS`, and then the villages as in `STOPS`.
pub const PLACES: usize = 1 + SEATS.len() + STOPS.len();
pub const VILLAGES: usize = 1 + SEATS.len();

/// The middle of a place.
pub fn middle(p: usize) -> (f32, f32) {
    match p {
        0 => (0.0, 10.0),
        p if p < VILLAGES => (SEATS[p - 1].x as f32, SEATS[p - 1].z as f32),
        p => (STOPS[p - VILLAGES].x as f32, STOPS[p - VILLAGES].z as f32),
    }
}
pub fn name(p: usize) -> &'static str {
    match p {
        0 => "Lightholm",
        p if p < VILLAGES => SEATS[p - 1].name,
        p => STOPS.get(p - VILLAGES).map_or("", |s| s.name),
    }
}
/// The middle of a place, and how far from it the wagons stop.
fn seat(p: usize) -> ([f64; 2], f64) {
    match p {
        0 => ([0.0, 0.0], 0.0),
        p if p < VILLAGES => ([SEATS[p - 1].x, SEATS[p - 1].z], SEATS[p - 1].r + 9.0),
        p => ([STOPS[p - VILLAGES].x, STOPS[p - VILLAGES].z], 25.0),
    }
}
/// The outside of the capital's gates.
const GATES: [[f64; 2]; 3] = [[0.0, 178.0], [170.0, 10.0], [-170.0, 10.0]];

/// What stands in the middle of the roads and has been there longer than the wagons: x, z and how far it reaches. A tower, a
/// ring of stones, the gates one travels by, and signs.
const ROUND: [[f64; 3]; 8] = [[198.0, 132.0, 5.4], [211.0, -130.0, 11.2], [213.0, -118.0, 1.4], [-1097.0, 1280.0, 1.4], [-254.0, -150.0, 1.0], [214.0, 70.0, 1.0], [344.0, 136.0, 3.4], [1046.0, 485.0, 0.8]];
/// Where one road all but turns back into another, and the wagons swing out.
const HAIRPINS: [[f64; 2]; 8] = [[-884.0, -327.0], [-885.0, 1118.0], [155.0, 510.0], [365.0, 822.0], [366.0, 88.0], [775.0, 1273.0], [806.0, -884.0], [979.0, 865.0]];
/// Half a wagon, how far to the side of the middle it goes, and a hand's breadth.
const ROOM: f64 = 0.85 + 1.35 + 0.35;

include!("bends.rs");

struct Net {
    at: Vec<[f64; 2]>,
    next: Vec<Vec<(usize, f64)>>,
}
/// Where two pieces of road meet, as how far along each, if they do.
fn crossing(a: &[f64; 4], b: &[f64; 4]) -> Option<(f64, f64)> {
    let (r, s) = ([a[2] - a[0], a[3] - a[1]], [b[2] - b[0], b[3] - b[1]]);
    let d = r[0] * s[1] - r[1] * s[0];
    if d.abs() < 1e-6 {
        return None;
    }
    let q = [b[0] - a[0], b[1] - a[1]];
    let (t, u) = ((q[0] * s[1] - q[1] * s[0]) / d, (q[0] * r[1] - q[1] * r[0]) / d);
    // a road that ends a step short of another leads into it all the same
    let (e, f) = (4.0 / r[0].hypot(r[1]).max(1.0), 4.0 / s[0].hypot(s[1]).max(1.0));
    ((-e..=1.0 + e).contains(&t) && (-f..=1.0 + f).contains(&u)).then(|| (t.clamp(0.0, 1.0), u.clamp(0.0, 1.0)))
}
fn net() -> &'static Net {
    static NET: OnceLock<Net> = OnceLock::new();
    NET.get_or_init(|| {
        let mut cuts: Vec<Vec<f64>> = vec![vec![0.0, 1.0]; ROADS.len()];
        for i in 0..ROADS.len() {
            for j in i + 1..ROADS.len() {
                if let Some((t, u)) = crossing(&ROADS[i], &ROADS[j]) {
                    cuts[i].push(t);
                    cuts[j].push(u);
                }
            }
        }
        let mut n = Net { at: Vec::new(), next: Vec::new() };
        let node = |n: &mut Net, p: [f64; 2]| {
            n.at.iter().position(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 4.5).unwrap_or_else(|| {
                n.at.push(p);
                n.next.push(Vec::new());
                n.at.len() - 1
            })
        };
        for (r, mut c) in ROADS.iter().zip(cuts) {
            c.sort_by(f64::total_cmp);
            let l: Vec<usize> = c.iter().map(|t| node(&mut n, [r[0] + (r[2] - r[0]) * t, r[1] + (r[3] - r[1]) * t])).collect();
            for w in l.windows(2).filter(|w| w[0] != w[1]) {
                let d = (n.at[w[0]][0] - n.at[w[1]][0]).hypot(n.at[w[0]][1] - n.at[w[1]][1]);
                n.next[w[0]].push((w[1], d));
                n.next[w[1]].push((w[0], d));
            }
        }
        n
    })
}
/// The nodes one may set out from at a place.
fn doors(p: usize) -> Vec<usize> {
    let n = net();
    let nearest = |q: [f64; 2]| (0..n.at.len()).min_by(|a, b| (n.at[*a][0] - q[0]).hypot(n.at[*a][1] - q[1]).total_cmp(&(n.at[*b][0] - q[0]).hypot(n.at[*b][1] - q[1]))).unwrap();
    if p == 0 {
        return GATES.iter().map(|g| nearest(*g)).collect();
    }
    // a town has a street from each of its gates
    let (c, r) = seat(p);
    let l: Vec<usize> = (0..n.at.len()).filter(|i| p < VILLAGES && (n.at[*i][0] - c[0]).hypot(n.at[*i][1] - c[1]) < r * 0.35).collect();
    if l.is_empty() { vec![nearest(c)] } else { l }
}
/// The shortest ways from one place to all nodes: how long, and from which node one comes.
fn spread(from: usize) -> (Vec<f64>, Vec<usize>) {
    let n = net();
    let (mut far, mut by) = (vec![f64::MAX; n.at.len()], vec![usize::MAX; n.at.len()]);
    let mut open: Vec<usize> = doors(from);
    open.iter().for_each(|i| far[*i] = 0.0);
    while let Some(k) = (0..open.len()).min_by(|a, b| far[open[*a]].total_cmp(&far[open[*b]])) {
        let i = open.swap_remove(k);
        for &(j, d) in &n.next[i] {
            // nobody drives through the middle of the capital to get past it
            let through = p_inside(n.at[i]) && p_inside(n.at[j]);
            let d = far[i] + d * if through { 6.0 } else { 1.0 };
            if d < far[j] - 1e-9 {
                (far[j], by[j]) = (d, i);
                open.push(j);
            }
        }
    }
    (far, by)
}
fn p_inside(p: [f64; 2]) -> bool {
    p[0].abs() < 160.0 && p[1].abs() < 160.0
}
/// How far from the middle of the road nothing may grow or lie there, for the wagons: more where they turn, wait or go around
/// something.
pub fn verge(x: f64, z: f64) -> f64 {
    let far = |c: [f64; 2]| (x - c[0]).hypot(z - c[1]);
    if ROUND.iter().any(|t| far([t[0], t[1]]) < t[2] + 2.0 * ROOM + 1.0) {
        return 30.0;
    }
    if HAIRPINS.iter().any(|h| far(*h) < 16.0) {
        return 9.0;
    }
    let waits = (0..PLACES).any(|p| if p == 0 { GATES.iter().any(|g| far(*g) < 90.0) } else { let (c, r) = seat(p); far(c) < r + if p < VILLAGES { 80.0 } else { 20.0 } });
    if waits { 4.6 } else { 2.7 }
}
/// A way along the roads, with how far each of its points is from the first.
pub struct Way {
    pub l: Vec<([f32; 2], f32)>,
    /// The middle of the villages it goes through, where there is no room to keep to the side.
    narrow: Vec<[f32; 2]>,
    /// West, north, east and south of all of it.
    around: [f32; 4],
}
impl Way {
    pub fn len(&self) -> f32 {
        self.l.last().map_or(0.0, |p| p.1)
    }
    pub fn is_empty(&self) -> bool {
        self.l.len() < 2
    }
    pub fn around(&self) -> &[f32; 4] {
        &self.around
    }
    /// Where one is after so many metres.
    pub fn at(&self, s: f32) -> [f32; 2] {
        let i = self.l.partition_point(|p| p.1 <= s).clamp(1, self.l.len() - 1);
        let (a, b) = (&self.l[i - 1], &self.l[i]);
        let k = ((s - a.1) / (b.1 - a.1).max(1e-6)).clamp(0.0, 1.0);
        [a.0[0] + (b.0[0] - a.0[0]) * k, a.0[1] + (b.0[1] - a.0[1]) * k]
    }
    /// How much of the road is one's own there: all of one side, or next to nothing in a village.
    pub fn width(&self, s: f32) -> f32 {
        let p = self.at(s);
        self.narrow.iter().map(|c| ((p[0] - c[0]).hypot(p[1] - c[1]) - 18.0) / 14.0).fold(1.0, f32::min).clamp(0.0, 1.0)
    }
    /// Which way one is going there: how far east and how far south one gets by a step.
    pub fn dir(&self, s: f32) -> [f32; 2] {
        let (a, b) = (self.at((s - 1.6).max(0.0)), self.at((s + 1.6).min(self.len())));
        let d = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-6);
        [(b[0] - a[0]) / d, (b[1] - a[1]) / d]
    }
}
/// The same line with a point every two metres.
fn dense(l: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut o = Vec::new();
    for w in l.windows(2) {
        let d = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        let k = (d / 2.0).ceil().max(1.0) as usize;
        o.extend((0..k).map(|i| [w[0][0] + (w[1][0] - w[0][0]) * i as f64 / k as f64, w[0][1] + (w[1][1] - w[0][1]) * i as f64 / k as f64]));
    }
    o.extend(l.last());
    o
}
/// The bare road from one place to another, a point every two metres.
fn rough(from: usize, to: usize, tree: &(Vec<f64>, Vec<usize>)) -> Option<Vec<[f64; 2]>> {
    let n = net();
    let mut i = doors(to).into_iter().min_by(|a, b| tree.0[*a].total_cmp(&tree.0[*b]))?;
    if tree.0[i] == f64::MAX || from == to {
        return None;
    }
    let mut l = vec![n.at[i]];
    while tree.1[i] != usize::MAX {
        i = tree.1[i];
        l.push(n.at[i]);
    }
    l.reverse();
    // wagons stop at the edge of a village and outside of the walls of a town
    let fine = dense(&l);
    let out = |p: usize, q: &[f64; 2]| {
        let (c, r) = seat(p);
        (q[0] - c[0]).hypot(q[1] - c[1]) >= r
    };
    let a = fine.iter().rposition(|q| !out(from, q)).map_or(0, |i| i + 1);
    let b = fine.iter().position(|q| !out(to, q)).unwrap_or(fine.len());
    if a + 2 > b {
        return None;
    }
    Some(fine[a..b].to_vec())
}
/// Which villages a road goes through, and from which point of it to which, so far from the middle.
const EDGE: f64 = 21.0;
fn through(from: usize, to: usize, l: &[[f64; 2]]) -> Vec<(usize, usize, usize)> {
    let mut o: Vec<(usize, usize, usize)> = (0..STOPS.len()).filter(|i| i + VILLAGES != from && i + VILLAGES != to).filter_map(|i| {
        let far = |p: &[f64; 2]| (p[0] - STOPS[i].x).hypot(p[1] - STOPS[i].z);
        l.iter().any(|p| far(p) < 13.0).then_some(())?;
        Some((i, l.iter().position(|p| far(p) < EDGE)?, l.iter().rposition(|p| far(p) < EDGE)?))
    }).collect();
    o.sort_by_key(|t| t.1);
    o
}
/// Every way through a village that any wagon ever takes: the village, and where it comes in and goes out. For whoever finds
/// out how they get past the houses.
pub fn passages() -> Vec<(usize, [f64; 2], [f64; 2])> {
    let mut o: Vec<(usize, [f64; 2], [f64; 2])> = Vec::new();
    for from in 0..PLACES {
        let tree = spread(from);
        for to in 0..PLACES {
            let Some(l) = rough(from, to, &tree) else { continue };
            for (i, a, b) in through(from, to, &l) {
                let near = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 3.5;
                if !o.iter().any(|t| t.0 == i && (near(t.1, l[a]) && near(t.2, l[b]) || near(t.1, l[b]) && near(t.2, l[a]))) {
                    o.push((i, l[a], l[b]));
                }
            }
        }
    }
    o
}
fn build(from: usize, to: usize, tree: &(Vec<f64>, Vec<usize>)) -> Option<Way> {
    let mut l = rough(from, to, tree)?;
    // in a village it goes past the well and the houses, as somebody has found out once and for all
    let mut narrow: Vec<[f64; 2]> = Vec::new();
    for (i, a, b) in through(from, to, &l).into_iter().rev() {
        let c = [STOPS[i].x, STOPS[i].z];
        let near = |p: &[i16; 2], q: [f64; 2]| (p[0] as f64 / 10.0 + c[0] - q[0]).hypot(p[1] as f64 / 10.0 + c[1] - q[1]) < 5.0;
        let Some((t, back)) = BENDS.iter().filter(|t| t.0 as usize == i).find_map(|t| {
            let (x, y) = (t.1.first()?, t.1.last()?);
            if near(x, l[a]) && near(y, l[b]) { Some((t.1, false)) } else if near(x, l[b]) && near(y, l[a]) { Some((t.1, true)) } else { None }
        }) else { continue };
        let mut q: Vec<[f64; 2]> = t.iter().map(|p| [p[0] as f64 / 10.0 + c[0], p[1] as f64 / 10.0 + c[1]]).collect();
        if back {
            q.reverse();
        }
        l.splice(a..=b, q);
        narrow.push(c);
    }
    if !narrow.is_empty() {
        l = dense(&l);
    }
    // where one road all but turns back into another they swing out, and come back beside where they went
    let plain = l.clone();
    let run = |a: [f64; 2], b: [f64; 2]| {
        let d = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
        [(b[0] - a[0]) / d, (b[1] - a[1]) / d]
    };
    for i in 2..plain.len().saturating_sub(2) {
        let (u, v) = (run(plain[i - 1], plain[i]), run(plain[i], plain[i + 1]));
        if u[0] * v[0] + u[1] * v[1] > -0.3 {
            continue;
        }
        let side = if u[0] * v[1] - u[1] * v[0] < 0.0 { [u[1], -u[0]] } else { [-u[1], u[0]] };
        for k in 0..12usize {
            let w = 4.5 * (1.0 - k as f64 / 12.0);
            for (j, w) in [(i.checked_sub(k), -w), (Some(i + k + 1).filter(|j| *j < l.len()), w)] {
                if let Some(j) = j {
                    l[j] = [l[j][0] + side[0] * w, l[j][1] + side[1] * w];
                }
            }
        }
    }
    let mut l = dense(&l);
    let things: Vec<[f64; 3]> = ROUND.iter().copied().filter(|t| l.iter().any(|p| (p[0] - t[0]).hypot(p[1] - t[1]) < t[2] + ROOM)).collect();
    // and nobody turns on the spot: a corner is rounded off. Around whatever stands in the way the road is bent like a bow
    for pass in 0..160 {
        let old = l.clone();
        let bend = |i: usize| {
            let (a, b, c) = (old[i.saturating_sub(2)], old[i], old[(i + 2).min(old.len() - 1)]);
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
            (u[0] * v[0] + u[1] * v[1]) / (u[0].hypot(u[1]) * v[0].hypot(v[1])).max(1e-9)
        };
        let close = |p: &[f64; 2]| things.iter().any(|t| (p[0] - t[0]).hypot(p[1] - t[1]) < t[2] + ROOM + 9.0);
        let sharp: Vec<bool> = (0..old.len()).map(|i| i > 1 && i + 2 < old.len() && bend(i) < 0.6).collect();
        if pass >= 8 && things.is_empty() && !sharp.contains(&true) {
            break;
        }
        for i in 1..l.len() - 1 {
            if pass < 8 || close(&old[i]) || sharp[i.saturating_sub(7)..(i + 8).min(old.len())].contains(&true) {
                for k in 0..2 {
                    l[i][k] = old[i][k] * 0.5 + (old[i - 1][k] + old[i + 1][k]) * 0.25;
                }
            }
        }
        for t in &things {
            for i in 1..l.len() - 1 {
                let (dx, dz) = (l[i][0] - t[0], l[i][1] - t[1]);
                let d = dx.hypot(dz).max(1e-3);
                if d < t[2] + ROOM {
                    let k = (t[2] + ROOM - d) / d;
                    l[i] = [l[i][0] + dx * k, l[i][1] + dz * k];
                }
            }
        }
    }
    let mut s = 0.0;
    let mut o: Vec<([f32; 2], f32)> = Vec::with_capacity(l.len());
    for p in l {
        let p = [p[0] as f32, p[1] as f32];
        if let Some(q) = o.last() {
            s += (p[0] - q.0[0]).hypot(p[1] - q.0[1]);
        }
        o.push((p, s));
    }
    let around = o.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |a, p| [a[0].min(p.0[0]), a[1].min(p.0[1]), a[2].max(p.0[0]), a[3].max(p.0[1])]);
    Some(Way { l: o, around, narrow: narrow.iter().map(|c| [c[0] as f32, c[1] as f32]).collect() })
}
/// Finds all ways that a wagon may take, so that nobody has to wait for one of them later on.
pub fn find_all() {
    for a in 0..PLACES {
        for b in 0..VILLAGES {
            way(a, b);
            way(b, a);
        }
    }
}
/// The way from one place to another, if there is one.
pub fn way(from: usize, to: usize) -> Option<&'static Way> {
    type From = (OnceLock<(Vec<f64>, Vec<usize>)>, Vec<OnceLock<Option<Way>>>);
    static ALL: OnceLock<Vec<From>> = OnceLock::new();
    let l = ALL.get_or_init(|| (0..PLACES).map(|_| (OnceLock::new(), (0..PLACES).map(|_| OnceLock::new()).collect())).collect());
    let (tree, ways) = l.get(from)?;
    ways.get(to)?.get_or_init(|| build(from, to, tree.get_or_init(|| spread(from)))).as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_wagon_gets_everywhere() {
        let t = std::time::Instant::now();
        let mut lost = Vec::new();
        let mut bad = std::collections::BTreeMap::new();
        for a in 0..PLACES {
            for b in 0..PLACES {
                if a == b { continue }
                let Some(w) = way(a, b) else { lost.push((name(a), name(b))); continue };
                let sharp = (0..(w.len() / 2.0) as usize).map(|i| { let (p, q) = (w.dir(i as f32 * 2.0), w.dir(i as f32 * 2.0 + 2.0)); p[0] * q[0] + p[1] * q[1] }).fold(1.0, f32::min);
                if sharp < 0.35 {
                    let i = (0..(w.len() / 2.0) as usize).min_by(|i, j| { let f = |i: usize| { let (p, q) = (w.dir(i as f32 * 2.0), w.dir(i as f32 * 2.0 + 2.0)); p[0] * q[0] + p[1] * q[1] }; f(*i).total_cmp(&f(*j)) }).unwrap() as f32 * 2.0;
                    bad.insert(format!("{sharp:.2} at {:.0?} {:.0} of {:.0}", w.at(i), i, w.len()), (name(a), name(b)));
                }
            }
        }
        println!("{} ways are missing: {:?}, {:?}", lost.len(), lost.iter().take(12).collect::<Vec<_>>(), t.elapsed());
        for v in VILLAGES..PLACES {
            let mut l: Vec<(f32, usize)> = (0..VILLAGES).filter_map(|t| Some((way(v, t)?.len(), t))).collect();
            l.sort_by(|a, b| a.0.total_cmp(&b.0));
            println!("{}: {:?}", name(v), l.iter().take(3).map(|l| format!("{} {:.0}", name(l.1), l.0)).collect::<Vec<_>>());
        }
        println!("{} sharp: {:?}", bad.len(), bad.iter().take(30).collect::<Vec<_>>());
        assert!(bad.is_empty());
        // there are three nets of roads that do not meet, and wagons do not drive where there is no road
        assert!(lost.len() < 520);
    }
}
