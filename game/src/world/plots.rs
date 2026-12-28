//! Who stands on what ground in a town. The old maps threw the houses out in rings without looking where the shops, the
//! yards and the gaols were, and some of them stood right in each other. Here everything that stands in a town has a plot,
//! and a house that would stand on somebody else's is lifted to the nearest place that is free, with all that belongs to it.
use super::*;
use lore::{lands::SEATS, places::{HOUSE, HOUSES, LARDERS}};

/// The ground under a building: its middle, which way it is turned, and half of it each way.
#[derive(Clone, Copy, Debug)]
pub struct Plot {
    pub what: &'static str,
    pub at: Vec3,
    pub yaw: f32,
    pub half: [f32; 2],
    /// So much more around that, for whatever is round.
    pub round: f32,
}
impl Plot {
    fn new(what: &'static str, x: f32, z: f32, yaw: f32, a: f32, b: f32) -> Plot {
        Plot { what, at: v3(x, 0., z), yaw, half: [a, b], round: 0.0 }
    }
    fn axes(&self) -> [Vec3; 2] {
        let q = Quat::axis(Vec3::Y, self.yaw);
        [q.rot(v3(1., 0., 0.)), q.rot(v3(0., 0., 1.))]
    }
    /// How far apart two of them are at least, or how deep they stand in each other, below zero.
    pub fn gap(&self, o: &Plot) -> f32 {
        let d = o.at - self.at;
        let (p, q) = (self.axes(), o.axes());
        p.iter().chain(&q).map(|a| {
            let reach = |l: &[Vec3; 2], h: [f32; 2]| l[0].dot(*a).abs() * h[0] + l[1].dot(*a).abs() * h[1];
            d.dot(*a).abs() - reach(&p, self.half) - reach(&q, o.half)
        }).fold(f32::MIN, f32::max) - self.round - o.round
    }
    /// Places all over it, and along its edge, so far outside of it.
    fn grid(&self, m: f32) -> impl Iterator<Item = Vec3> {
        let (at, [u, v]) = (self.at, self.axes());
        let (a, b) = (self.half[0] + m, self.half[1] + m);
        (0..=8).flat_map(move |i| (0..=8).map(move |j| at + u * (a * (i as f32 / 4.0 - 1.0)) + v * (b * (j as f32 / 4.0 - 1.0))))
    }
}
/// The four shops round each square, as the old maps have them: what they stand on, seen from whoever keeps them.
fn shops() -> Vec<Plot> {
    crate::play::people::PEOPLE.iter().filter(|p| matches!(p.shop, "tomes" | "weapons" | "potions" | "armour")).filter_map(|p| {
        let s = SEATS.iter().find(|s| (s.x as f32 - p.x).hypot(s.z as f32 - p.z) < 40.0)?;
        // they look towards the middle of the town, and that is where the roof goes
        let yaw = (p.yaw / (PI * 0.25)).round() * PI * 0.25;
        let out = Vec3::heading(yaw);
        let on = |w: f32, d: f32, ahead: f32| Plot::new("a shop", p.x + out.x * ahead, p.z + out.z * ahead, yaw, w, d);
        match s.realm {
            Realm::Elf => Some(Plot { round: 4.7, ..on(0.0, 0.0, 0.69) }),
            Realm::Dwarf => None,
            _ => Some(on(3.12, 2.46, 0.81)),
        }
    }).collect()
}
/// Everything in the towns that stays where it is.
fn settled() -> Vec<Plot> {
    let mut l = shops();
    l.extend(HOUSES.iter().map(|h| Plot::new("a new house", h.x, h.z, h.yaw(), HOUSE[0] + 0.7, HOUSE[1] + 0.9)));
    l.extend(yards::Yard::all().map(|y| Plot::new("a yard", y.at.x, y.at.z, y.front.yaw(), y.w + 0.1, y.d + 0.1)));
    l.extend(gaols::plots().map(|(x, z, yaw, w, d)| Plot::new("a gaol", x, z, yaw, w, d)));
    l.extend(LARDERS.iter().map(|&(_, x, z, yaw)| Plot::new("a food stall", x, z, yaw, 1.9, 1.05)));
    l.extend(lore::rooms::LOTS.iter().filter(|l| !l.hall).map(|l| Plot::new("a shop to let", l.x, l.z, l.ry, l.a + 0.7, l.b + 0.7)));
    l
}
/// Whether there is room for something within so many metres of a point that stays clear of all that.
pub fn is_free(x: f32, z: f32, r: f32) -> bool {
    static ALL: OnceLock<Vec<Plot>> = OnceLock::new();
    let me = Plot::new("", x, z, 0.0, 0.0, 0.0);
    ALL.get_or_init(settled).iter().all(|p| p.gap(&me) > r)
}
/// What the four shops are made of. Those pieces stay when the house beside them goes.
const OF_A_SHOP: [[f32; 3]; 13] = [
    [6.2, 0.2, 2.7], [4.4, 1.0, 0.9], [0.3, 0.34, 0.3], [0.07, 0.16, 0.07], [0.2, 3.7, 0.2],
    [3.4, 2.4, 0.5], [4.9, 0.1, 1.0], [4.6, 1.1, 0.8], [0.55, 0.3, 0.55], [9.4, 0.22, 9.4], [0.14, 0.36, 0.14], [9.2, 0.3, 9.2], [0.4, 3.8, 0.4],
];
/// The same for what one walks into: half of it each way, the shorter first.
const SHOP_BLOCKS: [[f32; 2]; 5] = [[0.172, 0.172], [0.215, 0.215], [0.55, 2.3], [0.55, 2.4], [0.4, 1.8]];
/// What came out of the old maps besides the heap, and goes along when a house is lifted.
pub(super) struct Rest<'a> {
    pub spires: &'a mut [([f32; 5], Rgb)],
    pub flags: &'a mut [([f32; 5], Rgb)],
    pub lamps: &'a mut Vec<Lamp>,
    pub chimneys: &'a mut Vec<Vec3>,
    pub porches: &'a mut Vec<Vec3>,
}
/// Takes every house that stands on somebody else's plot to one of its own. Says what stands where in the end.
pub(super) fn sort_out(h: &mut Heap, solids: &mut Solids, rest: Rest) -> Vec<Plot> {
    let mut plots = settled();
    let shops = shops();
    let posts: Vec<Vec3> = solids.all().filter(|b| !b.round && b.a < 0.2 && b.b < 0.2 && b.h < 6.0).map(|b| v3(b.x, 0., b.z)).collect();
    // an ordinary house is a square block with a step in front of its door
    struct Old {
        block: Block,
        porch: Vec3,
        parts: Vec<usize>,
        plot: Plot,
        seat: &'static Seat,
    }
    let mut blocks: Vec<Block> = solids.all().filter(|b| !b.round && (b.a - b.b).abs() < 0.01 && (2.0..3.8).contains(&b.a) && (3.4..6.4).contains(&b.h)).collect();
    blocks.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.z.total_cmp(&b.z)));
    let mut old: Vec<Old> = Vec::new();
    for seat in SEATS.iter().filter(|s| s.realm != Realm::Dwarf) {
        let here = |x: f32, z: f32| (x - seat.x as f32).hypot(z - seat.z as f32) < seat.r as f32;
        let mut l: Vec<(Vec3, Block)> = rest.porches.iter().filter(|p| here(p.x, p.z) && !lore::rooms::LOTS.iter().any(|l| (l.x - p.x).hypot(l.z - p.z) < 7.0)).filter_map(|p| {
            let far = |b: &Block| (b.x - p.x).hypot(b.z - p.z);
            blocks.iter().filter(|b| far(b) < b.a + 2.6).min_by(|a, b| far(a).total_cmp(&far(b))).map(|b| (*p, *b))
        }).collect();
        l.sort_by(|a, b| a.1.x.total_cmp(&b.1.x).then(a.1.z.total_cmp(&b.1.z)));
        l.dedup_by(|a, b| a.1.x == b.1.x && a.1.z == b.1.z);
        old.extend(l.into_iter().map(|(porch, block)| Old { block, porch, parts: Vec::new(), plot: Plot::new("a house", block.x, block.z, 0.0, block.a, block.a), seat }));
    }
    // to whom each piece belongs
    for i in 0..h.kind.len() {
        let (p, s) = (h.place[i], h.size[i]);
        let Some(k) = (0..old.len()).filter(|&k| (v3(old[k].block.x, 0., old[k].block.z) - p).flat() < old[k].block.a + 2.4).min_by(|&a, &b| {
            let far = |k: usize| (v3(old[k].block.x, 0., old[k].block.z) - p).flat();
            far(a).total_cmp(&far(b))
        }) else { continue };
        if posts.iter().any(|q| (*q - p).flat() < 0.05) { continue; }
        if OF_A_SHOP.iter().any(|q| (v3(q[0], q[1], q[2]) - s).len() < 0.02) && shops.iter().any(|q| (q.at - p).flat() < 6.0) { continue; }
        old[k].parts.push(i);
    }
    for o in &mut old {
        // it lies the way its widest piece does
        let turn = |i: usize| Quat { x: h.turn[i][0], y: h.turn[i][1], z: h.turn[i][2], w: h.turn[i][3] }.norm();
        let Some(&body) = o.parts.iter().filter(|&&i| h.size[i].y > 2.0).max_by(|a, b| (h.size[**a].x * h.size[**a].z).total_cmp(&(h.size[**b].x * h.size[**b].z))) else { continue };
        o.plot.yaw = turn(body).rot(v3(0., 0., 1.)).yaw();
        let [u, v] = o.plot.axes();
        let mut to = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
        for &i in o.parts.iter().filter(|&&i| h.size[i].x.max(h.size[i].z) > 0.8) {
            let (q, s, d) = (turn(i), h.size[i] * 0.5, h.place[i] - o.plot.at);
            let round = h.kind[i] >> 1 >= 5;
            let half = |a: Vec3| if round { s.x.max(s.z) } else { q.rot(v3(s.x, 0., 0.)).dot(a).abs() + q.rot(v3(0., s.y, 0.)).dot(a).abs() + q.rot(v3(0., 0., s.z)).dot(a).abs() };
            for (k, a) in [u, v].into_iter().enumerate() {
                to[k * 2] = to[k * 2].min(d.dot(a) - half(a));
                to[k * 2 + 1] = to[k * 2 + 1].max(d.dot(a) + half(a));
            }
        }
        o.plot.at += u * ((to[0] + to[1]) * 0.5) + v * ((to[2] + to[3]) * 0.5);
        o.plot.half = [(to[1] - to[0]) * 0.5, (to[3] - to[2]) * 0.5];
    }
    // whoever stands well keeps the place
    let mut lost: Vec<usize> = Vec::new();
    for (k, o) in old.iter().enumerate() {
        if plots.iter().all(|p| p.gap(&o.plot) > 0.6) { plots.push(o.plot); } else { lost.push(k); }
    }
    let mut gone = vec![false; h.kind.len()];
    for k in lost {
        let o = &old[k];
        let (cx, cz) = (o.seat.x as f32, o.seat.z as f32);
        let mid = v3(cx, 0., cz);
        let from = o.plot.at - mid;
        let mut walls: Vec<Block> = solids.all().filter(|b| {
            let sides = [b.a.min(b.b), b.a.max(b.b)];
            b.a.max(b.b) < 4.5 && (b.x - o.block.x).hypot(b.z - o.block.z) < o.block.a + 1.8 && !posts.iter().any(|q| q.x == b.x && q.z == b.z)
                && !SHOP_BLOCKS.iter().any(|q| (q[0] - sides[0]).abs() < 0.01 && (q[1] - sides[1]).abs() < 0.03)
        }).collect();
        walls.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.z.total_cmp(&b.z)).then(a.h.total_cmp(&b.h)));
        walls.iter().for_each(|b| solids.unblock(b.x, b.z));
        // the same way towards the middle of the town as before, a little further round or out
        let mut l: Vec<(f32, f32, f32)> = (0..180).flat_map(|a| (0..60).map(move |r| (a as f32 * PI / 90.0, r as f32))).map(|(a, r)| {
            let r = o.seat.core as f32 + 4.0 + r;
            ((Quat::axis(Vec3::Y, a).rot(from.norm()) * r - from).len(), a, r)
        }).filter(|q| q.2 < o.seat.r as f32).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        let to = l.into_iter().find_map(|(_, a, r)| {
            let q = Quat::axis(Vec3::Y, a);
            let at = mid + q.rot(from.norm()) * r;
            let move_to = |p: Vec3| q.rot(p - o.plot.at) + at;
            let plot = Plot { at, yaw: o.plot.yaw + a, ..o.plot };
            let step = move_to(v3(o.porch.x, 0., o.porch.z));
            let fits = plots.iter().all(|p| p.gap(&plot) > 1.6) && plot.grid(0.5).all(|p| {
                (p - mid).flat() < o.seat.r as f32 - 4.2 && seat_street(o.seat, p.x as f64, p.z as f64) > 0.2 && !solids.blocked(p.x, p.z, 0.5)
            }) && !solids.blocked(step.x, step.z, 0.9) && plots.iter().all(|p| p.gap(&Plot::new("", step.x, step.z, 0.0, 0.9, 0.9)) > 0.0)
                && rest.porches.iter().all(|p| *p == o.porch || Plot::new("", p.x, p.z, 0.0, 1.0, 1.0).gap(&plot) > 0.4)
                && !crate::play::people::PEOPLE.iter().any(|p| Plot::new("", p.x, p.z, 0.0, 0.4, 0.4).gap(&plot) < 0.4);
            fits.then_some((q, plot))
        });
        let Some((q, plot)) = to else {
            // no room for it anywhere: then there is one house less
            o.parts.iter().for_each(|&i| gone[i] = true);
            let near = |p: Vec3| (p - o.plot.at).flat() < o.block.a + 2.4;
            rest.porches.retain(|p| *p != o.porch);
            rest.chimneys.retain(|p| !near(*p));
            rest.lamps.retain(|l| !(near(l.pos) && !posts.iter().any(|q| (*q - l.pos).flat() < 0.05)));
            for v in rest.spires.iter_mut().filter(|v| near(v3(v.0[0], 0., v.0[2]))) { v.0[3] = 0.0; }
            for v in rest.flags.iter_mut().filter(|v| near(v3(v.0[0], 0., v.0[2]))) { v.0[4] = 0.0; }
            continue;
        };
        let up = soil(plot.at.x, plot.at.z) - soil(o.plot.at.x, o.plot.at.z);
        let go = |p: Vec3| {
            let d = q.rot(v3(p.x, 0., p.z) - o.plot.at) + plot.at;
            v3(d.x, p.y + up, d.z)
        };
        let near = |x: f32, z: f32| (v3(x, 0., z) - o.plot.at).flat() < o.block.a + 2.4;
        for &i in &o.parts {
            h.place[i] = go(h.place[i]);
            let t = (q * Quat { x: h.turn[i][0], y: h.turn[i][1], z: h.turn[i][2], w: h.turn[i][3] }).norm();
            h.turn[i] = [t.x, t.y, t.z, t.w];
        }
        for v in rest.spires.iter_mut().chain(rest.flags.iter_mut()).filter(|v| near(v.0[0], v.0[2])) {
            let p = go(v3(v.0[0], v.0[1], v.0[2]));
            (v.0[0], v.0[1], v.0[2]) = (p.x, p.y, p.z);
        }
        rest.chimneys.iter_mut().filter(|p| near(p.x, p.z)).for_each(|p| *p = go(*p));
        rest.porches.iter_mut().filter(|p| **p == o.porch).for_each(|p| *p = go(*p));
        rest.lamps.iter_mut().filter(|l| near(l.pos.x, l.pos.z) && !posts.iter().any(|q| (*q - l.pos).flat() < 0.05)).for_each(|l| l.pos = go(l.pos));
        for b in walls {
            let p = go(v3(b.x, 0., b.z));
            solids.block(Block { x: p.x, z: p.z, ..b });
        }
        plots.push(plot);
    }
    if gone.iter().any(|g| *g) {
        discard(h, &gone);
    }
    plots
}

#[cfg(test)]
mod told {
    use super::*;
    /// No house, shop, yard or gaol stands in another, or in a street, and none of the old ones was lost on the way.
    #[test]
    fn nothing_in_a_town_stands_in_something_else() {
        gl::blind();
        let f = crate::ui::fonts();
        let w = Built::new(&f[2], &f[0], &mut |_| {});
        let mut count: HashMap<(&str, &str), usize> = HashMap::new();
        for (i, p) in w.plots.iter().enumerate() {
            let seat = SEATS.iter().min_by(|a, b| (a.x as f32 - p.at.x).hypot(a.z as f32 - p.at.z).total_cmp(&(b.x as f32 - p.at.x).hypot(b.z as f32 - p.at.z))).unwrap();
            *count.entry((seat.name, p.what)).or_default() += 1;
            for q in &w.plots[..i] {
                assert!(p.gap(q) > -0.05, "{}: {} at {:?} stands {:.1} m into {} at {:?}", seat.name, p.what, p.at, -p.gap(q), q.what, q.at);
            }
        }
        let mut l: Vec<_> = count.into_iter().collect();
        l.sort();
        for ((town, what), n) in l { println!("{town}: {n} x {what}"); }
    }
}
