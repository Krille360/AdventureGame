//! Finding the way. Everyone who walks asks here which direction to take: straight on if nothing is in the way,
//! otherwise around it, and through the nearest gate if there is a wall between.

use crate::world::{data::*, map::*};
use ink::*;
use std::collections::{BinaryHeap, HashMap};

const C: i32 = 32;
const WALK: u8 = 1;
const SEE: u8 = 2;
/// Not even the slimmest get through there.
const SHUT: u8 = 4;
/// A town, castle or camp with a wall around it, and where one gets in.
pub struct Wall {
    pub shape: Shape,
    /// Place and outward direction.
    pub gates: Vec<[f32; 4]>,
}
pub enum Shape {
    Box(f32, f32, f32, f32),
    Round(f32, f32, f32),
}
impl Wall {
    pub fn has(&self, x: f32, z: f32) -> bool {
        match self.shape {
            Shape::Box(a, b, c, d) => x > a && x < b && z > c && z < d,
            Shape::Round(a, b, r) => (x - a).hypot(z - b) < r,
        }
    }
}
#[derive(Default, Clone)]
pub struct Nav {
    t: f32,
    k: f32,
    asked: f32,
    stuck: u32,
    at: Option<Vec3>,
    to: Vec3,
    goal: Option<Vec3>,
    /// Where the way leads that was found last.
    sought: Option<Vec3>,
    path: Vec<Vec3>,
    i: usize,
    /// Somebody of ordinary width, who gets through where the map is only nearly shut.
    pub slim: bool,
    /// There is no way all the way there: this goes as near as one gets.
    pub lost: bool,
    /// Something is in the way and nobody has had time to look for a way round it yet. It is better to wait than to push.
    pub hold: bool,
}
impl Nav {
    pub fn slim() -> Nav {
        Nav { slim: true, ..Default::default() }
    }
    /// The way that was found is not good enough: another one, please.
    pub fn again(&mut self) {
        self.t = 0.0;
        self.stuck = self.stuck.max(1);
        self.path.clear();
    }
    /// At the end of a way that does not lead all the way there.
    pub fn no_nearer(&self, p: Vec3) -> bool {
        self.lost && self.path.last().is_none_or(|q| (*q - p).flat() < 1.0)
    }
    /// Something is in the way of a straight line just now.
    pub fn detour(&self) -> bool {
        !self.path.is_empty()
    }
}
#[derive(Default)]
pub struct Ways {
    cells: HashMap<(i32, i32), Vec<u8>>,
    pub walls: Vec<Wall>,
    budget: u32,
    rng: u32,
}
#[derive(PartialEq)]
struct Node(f32, usize);
impl Eq for Node {}
impl Ord for Node {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        o.0.total_cmp(&self.0)
    }
}
impl PartialOrd for Node {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
const W: i32 = 144;
const DIR: [(i32, i32, f32); 8] = [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, 1.42), (1, -1, 1.42), (-1, 1, 1.42), (-1, -1, 1.42)];
impl Ways {
    pub fn new() -> Ways {
        let mut walls = vec![
            Wall { shape: Shape::Box(CITY.x0, CITY.x1, CITY.z0, CITY.z1), gates: vec![[0., CITY.z1, 0., 1.], [CITY.x0, 10., -1., 0.], [CITY.x1, 10., 1., 0.], [0., CITY.z0, 0., -1.]] },
            Wall { shape: Shape::Box(-64., 64., CITY.back, CITY.z0), gates: vec![[0., CITY.z0, 0., 1.]] },
        ];
        // the dwarves have built no wall: the mountains are enough
        for s in SEATS.iter().filter(|s| s.realm != Realm::Dwarf) {
            let (x, z, r) = (s.x as f32, s.z as f32, s.r as f32);
            walls.push(Wall { shape: Shape::Round(x, z, r), gates: vec![[x, z + r, 0., 1.], [x + r, z, 1., 0.], [x - r, z, -1., 0.]] });
        }
        for c in &CAMPS {
            let a = camp_gate(c);
            let (x, z, r) = (c.x as f32, c.z as f32, c.r as f32);
            walls.push(Wall { shape: Shape::Round(x, z, r), gates: vec![[x + a.sin() * r, z + a.cos() * r, a.sin(), a.cos()]] });
        }
        Ways { walls, budget: 2, rng: 7, ..Default::default() }
    }
    fn r(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }
    /// Few searches a frame. The others wait a little.
    pub fn refresh(&mut self) {
        self.budget = 3;
    }
    /// A village has got a palisade, and one goes in and out through its gates, or it is gone again.
    pub fn fence(&mut self, c: [f32; 3], r: f32, gates: Option<Vec<[f32; 4]>>) {
        self.walls.retain(|w| !matches!(w.shape, Shape::Round(x, z, _) if x == c[0] && z == c[2]));
        self.walls.extend(gates.map(|gates| Wall { shape: Shape::Round(c[0], c[2], r), gates }));
    }
    /// Something new stands somewhere.
    pub fn forget(&mut self) {
        self.cells.clear();
    }
    fn at(&mut self, s: &Solids, x: f32, z: f32) -> u8 {
        let (i, j) = ((x / C as f32).floor() as i32, (z / C as f32).floor() as i32);
        if self.cells.len() > 500 {
            self.cells.clear();
        }
        let g = self.cells.entry((i, j)).or_insert_with(|| {
            let mut g = vec![0u8; (C * C) as usize];
            let (x0, z0) = ((i * C) as f32, (j * C) as f32);
            for a in 0..=6 {
                for b in 0..=6 {
                    for q in s.near(x0 - 1.0 + a as f32 * 6.0, z0 - 1.0 + b as f32 * 6.0) {
                        let m = 0.4;
                        let bit = WALK | if q.h > 2.2 && q.a.max(q.b) > 0.9 { SEE } else { 0 };
                        let f = |v: f32| v.clamp(-1.0, C as f32) as i32;
                        for u in f((q.x - q.a - m - x0 - 0.5).ceil()).max(0)..=f((q.x + q.a + m - x0 - 0.5).floor()).min(C - 1) {
                            for v in f((q.z - q.b - m - z0 - 0.5).ceil()).max(0)..=f((q.z + q.b + m - z0 - 0.5).floor()).min(C - 1) {
                                g[(v * C + u) as usize] |= bit;
                            }
                        }
                    }
                }
            }
            // the stairs in a house are walked as `Loft::hop` says, and nobody finds a way through the rail beside them
            for r in s.lofts().iter().flat_map(|l| &l.parts[1..3]) {
                let f = |v: f32| v.clamp(-1.0, C as f32) as i32;
                for u in f((r[0] - x0 - 0.5).ceil()).max(0)..=f((r[1] - x0 - 0.5).floor()).min(C - 1) {
                    for v in f((r[2] - z0 - 0.5).ceil()).max(0)..=f((r[3] - z0 - 0.5).floor()).min(C - 1) {
                        g[(v * C + u) as usize] |= WALK | SHUT;
                    }
                }
            }
            g
        });
        let (u, v) = ((x - (i * C) as f32) as i32, (z - (j * C) as f32) as i32);
        g[(v.clamp(0, C - 1) * C + u.clamp(0, C - 1)) as usize]
    }
    /// Is there a free way, or free sight, between two places?
    pub fn clear(&mut self, s: &Solids, a: Vec3, b: Vec3, sight: bool) -> bool {
        if s.loft(a).is_some() || s.loft(b).is_some() {
            return s.sight(a + Vec3::Y, b + Vec3::Y);
        }
        let bit = if sight { SEE } else { WALK };
        let d = b - a;
        let l = d.flat();
        if sight && l > 60.0 {
            return false;
        }
        let far = l.min(45.0);
        let n = (far / 0.5).ceil() as usize;
        (1..n).all(|i| {
            let p = a + d * (i as f32 * 0.5 / l.max(0.01));
            self.at(s, p.x, p.z) & bit == 0
        })
    }
    /// What one step onto a square costs. Beside a wall it is dear, so that people keep to the middle of an alley, and use a
    /// narrow door only when it is worth it.
    fn toll(&mut self, s: &Solids, x: f32, z: f32, slim: bool) -> f32 {
        let g = self.at(s, x, z);
        if g & WALK == 0 {
            1.0
        } else if slim && g & SHUT == 0 && !s.blocked(x, z, 0.27) {
            3.6
        } else {
            f32::INFINITY
        }
    }
    /// The nearest place to this where one can stand, so that nobody searches the whole town for a way into a wall.
    fn footing(&mut self, s: &Solids, p: Vec3, slim: bool) -> Vec3 {
        if self.toll(s, p.x.floor() + 0.5, p.z.floor() + 0.5, slim).is_finite() {
            return p;
        }
        for k in 1..60 {
            let t = k as f32;
            let q = p + Vec3::heading(t * 2.39996) * (0.55 * t.sqrt());
            if self.toll(s, q.x.floor() + 0.5, q.z.floor() + 0.5, slim).is_finite() {
                return q;
            }
        }
        p
    }
    /// The way from one place to another, and whether it gets there.
    fn path(&mut self, s: &Solids, a: Vec3, b: Vec3, slim: bool) -> (Vec<Vec3>, bool) {
        let want = b;
        let b = self.footing(s, b, slim);
        let d = v3(b.x - a.x, 0., b.z - a.z);
        let l = d.len();
        let g = if l > 58.0 { a + d * (58.0 / l) } else { b };
        let o = [((a.x + g.x) * 0.5).floor() as i32 - W / 2, ((a.z + g.z) * 0.5).floor() as i32 - W / 2];
        let cell = |p: Vec3| ((p.x.floor() as i32 - o[0]).clamp(1, W - 2), (p.z.floor() as i32 - o[1]).clamp(1, W - 2));
        let (st, to) = (cell(a), cell(g));
        let h = |x: i32, z: i32| {
            let (u, v) = ((x - to.0).abs() as f32, (z - to.1).abs() as f32);
            u.max(v) + 0.42 * u.min(v)
        };
        let mut cost = vec![1e9f32; (W * W) as usize];
        let mut from = vec![usize::MAX; (W * W) as usize];
        let mut tolls = vec![0.0f32; (W * W) as usize];
        let start = (st.1 * W + st.0) as usize;
        cost[start] = 0.0;
        let mut heap = BinaryHeap::from([Node(h(st.0, st.1), start)]);
        let (mut best, mut near, mut n) = (start, h(st.0, st.1), 0);
        while let Some(Node(_, c)) = heap.pop() {
            n += 1;
            let (x, z) = (c as i32 % W, c as i32 / W);
            let d = h(x, z);
            if d < near {
                (near, best) = (d, c);
            }
            if d < 1.1 || n > 4500 {
                break;
            }
            for (dx, dz, w) in DIR {
                let (u, v) = (x + dx, z + dz);
                if u < 1 || v < 1 || u >= W - 1 || v >= W - 1 {
                    continue;
                }
                let q = (v * W + u) as usize;
                let mut toll = |x: i32, z: i32| {
                    let t = &mut tolls[(z * W + x) as usize];
                    if *t == 0.0 {
                        *t = self.toll(s, (o[0] + x) as f32 + 0.5, (o[1] + z) as f32 + 0.5, slim);
                    }
                    *t
                };
                let step = if dx != 0 && dz != 0 { toll(u, v).max(toll(x + dx, z)).max(toll(x, z + dz)) } else { toll(u, v) };
                let g = cost[c] + w * step;
                if !step.is_finite() || g >= cost[q] - 1e-4 {
                    continue;
                }
                cost[q] = g;
                from[q] = c;
                heap.push(Node(g + h(u, v) * 1.02, q));
            }
        }
        let mut p = Vec::new();
        let mut c = best;
        while c != usize::MAX {
            p.push(v3((o[0] + c as i32 % W) as f32 + 0.5, 0., (o[1] + c as i32 / W) as f32 + 0.5));
            c = from[c];
        }
        p.reverse();
        // corners are pulled out so that the walk gets straight
        let (mut out, mut i) = (Vec::new(), 0);
        while i + 1 < p.len() {
            let mut j = (p.len() - 1).min(i + 26);
            while j > i + 1 && !self.clear(s, p[i], p[j], false) {
                j -= 1;
            }
            out.push(p[j]);
            i = j;
        }
        (out, near < 1.6 && (b - want).flat() < 0.8)
    }
    /// The next stop if a wall lies between, otherwise the goal itself.
    fn gateway(&self, a: Vec3, b: Vec3) -> Vec3 {
        let mut goal = b;
        for _ in 0..4 {
            let Some(w) = self.walls.iter().find(|w| w.has(a.x, a.z) != w.has(goal.x, goal.z)) else { break };
            let inside = w.has(a.x, a.z);
            let far = |g: &[f32; 4]| (g[0] - a.x).hypot(g[1] - a.z) + (g[0] - goal.x).hypot(g[1] - goal.z);
            let Some(g) = w.gates.iter().min_by(|p, q| far(p).total_cmp(&far(q))) else { break };
            let out = v3(g[0] + g[2] * 5.5, 0., g[1] + g[3] * 5.5);
            let inn = v3(g[0] - g[2] * 5.5, 0., g[1] - g[3] * 5.5);
            let near = (g[0] - a.x).hypot(g[1] - a.z) < 7.5;
            let mut hop = if inside == near { out } else { inn };
            if (hop - a).flat() < 1.4 {
                hop = if inside { out } else { inn };
            }
            if (hop - goal).flat() < 0.01 {
                break;
            }
            goal = hop;
            if self.walls.iter().all(|w| w.has(a.x, a.z) == w.has(goal.x, goal.z)) {
                break;
            }
        }
        goal
    }
    /// Which way to go just now.
    pub fn steer(&mut self, s: &Solids, n: &mut Nav, p: Vec3, to: Vec3, dt: f32) -> f32 {
        // up or down some stairs, and from room to room up there
        let to = match s.house(p.x, p.z).and_then(|l| l.hop(p, to)).or_else(|| s.house(to.x, to.z).and_then(|l| l.hop(p, to))) {
            Some((q, true)) => {
                (n.hold, n.lost) = (false, false);
                n.path.clear();
                n.t = 0.0;
                return (q - p).yaw();
            }
            Some((q, false)) => q,
            None => to,
        };
        n.t -= dt;
        n.k += dt;
        // someone who stands and pushes against something is not on a free way, whatever the eye says
        if n.k > 0.7 {
            let l = n.at.map_or(9.0, |q| (p - q).flat());
            n.stuck = if l < 0.35 && n.asked > 0.45 { n.stuck + 1 } else { 0 };
            n.at = Some(p);
            n.k = 0.0;
            n.asked = 0.0;
            if n.stuck > 0 {
                n.t = 0.0;
            }
        }
        n.asked += dt;
        if n.t <= 0.0 || n.goal.is_none() || (to - n.to).flat() > 3.0 {
            let goal = self.gateway(p, to);
            n.goal = Some(goal);
            n.to = to;
            let same = n.sought.is_some_and(|q| (q - goal).flat() < 0.6);
            n.hold = false;
            if n.stuck == 0 && self.clear(s, p, goal, false) {
                n.path.clear();
                n.lost = false;
                n.t = 0.22 + self.r() * 0.16;
            } else if n.stuck == 0 && same && n.slim && n.path.get(n.i).is_some_and(|q| self.clear(s, p, *q, false)) {
                // still on a good way
                n.t = 0.9 + self.r() * 0.6;
            } else if self.budget > 0 {
                self.budget -= 1;
                let (path, there) = self.path(s, p, goal, n.slim);
                (n.path, n.lost, n.sought) = (path, !there, Some(goal));
                n.i = 0;
                n.t = 0.9 + self.r() * 0.6;
            } else {
                n.hold = n.path.is_empty();
                n.t = 0.05;
            }
        }
        if !n.path.is_empty() {
            // corners are taken close only where there is no room to swing wide
            while n.i + 1 < n.path.len() && (n.path[n.i] - p).flat() < if n.slim { 0.55 } else { 0.8 } {
                n.i += 1;
            }
            let q = n.path[n.i];
            if n.i + 1 == n.path.len() && (q - p).flat() < 0.8 {
                if n.lost && n.slim {
                    // this is as near as one gets
                    return (to - p).yaw();
                }
                n.path.clear();
                n.t = 0.0;
            } else {
                return (q - p).yaw();
            }
        }
        let goal = n.goal.unwrap_or(to);
        ((if (goal - n.to).flat() < 0.1 { to } else { goal }) - p).yaw()
    }
    /// A quick sense for those who flee: turn off before running into something.
    pub fn feel(&mut self, s: &Solids, p: Vec3, yaw: f32) -> f32 {
        for o in [0.0, 0.45, -0.45, 0.9, -0.9, 1.5, -1.5] {
            let d = Vec3::heading(yaw + o);
            if [1.1, 2.2, 3.4].iter().all(|k| self.at(s, p.x + d.x * k, p.z + d.z * k) & WALK == 0) {
                return yaw + o;
            }
        }
        yaw + 2.6
    }
}
/// The gate of a camp looks towards the nearest road.
pub fn camp_gate(c: &Camp) -> f32 {
    (0..24).map(|i| i as f32 / 24.0 * TAU).map(|a| (a, road(c.x + a.sin() as f64 * (c.r + 14.0), c.z + a.cos() as f64 * (c.r + 14.0)))).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0.0, |a| a.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wall(s: &mut Solids, x: f32, z: f32, a: f32, b: f32) {
        s.block(Block { x, z, a, b, h: 3.0, round: false });
    }
    /// Walks as people do, with their width, and gives where that ends and how long it took.
    fn walk(s: &Solids, from: Vec3, to: Vec3, slim: bool) -> (Vec3, f32) {
        let mut w = Ways { budget: 3, rng: 7, ..Default::default() };
        let mut n = Nav { slim, ..Default::default() };
        let (mut p, mut t) = (from, 0.0);
        while t < 60.0 && (p - to).flat() > 0.6 && !n.no_nearer(p) {
            w.refresh();
            let y = w.steer(s, &mut n, p, to, 1.0 / 30.0);
            if !n.hold {
                let d = Vec3::heading(y) * (1.6 / 30.0);
                s.walk(&mut p, d.x, d.z, 0.294);
            }
            t += 1.0 / 30.0;
        }
        (p, t)
    }
    #[test]
    fn a_narrow_door_is_found_and_walked_through() {
        let mut s = Solids::default();
        // a long wall with a gap of eighty centimetres, which the map of whole metres calls shut
        wall(&mut s, 210.0, 200.3, 9.6, 0.3);
        wall(&mut s, 230.0, 200.3, 9.6, 0.3);
        let (a, b) = (v3(212.0, 0., 194.0), v3(212.0, 0., 206.0));
        let (p, t) = walk(&s, a, b, true);
        assert!((p - b).flat() < 0.7 && t < 25.0, "{p:?} after {t}");
    }
    #[test]
    fn a_goal_inside_a_wall_ends_beside_it_and_a_shut_yard_is_given_up() {
        let mut s = Solids::default();
        wall(&mut s, 200.0, 200.0, 3.0, 3.0);
        let (p, t) = walk(&s, v3(190.0, 0., 200.0), v3(200.0, 0., 200.0), true);
        assert!((p - v3(200.0, 0., 200.0)).flat() < 5.2 && t < 12.0, "{p:?} after {t}");
        let mut s = Solids::default();
        for (x, z, a, b) in [(200.0, 194.0, 6.0, 0.4), (200.0, 206.0, 6.0, 0.4), (194.0, 200.0, 0.4, 6.0), (206.0, 200.0, 0.4, 6.0)] {
            wall(&mut s, x, z, a, b);
        }
        let (p, t) = walk(&s, v3(180.0, 0., 200.0), v3(200.0, 0., 200.0), true);
        assert!(t < 30.0 && (p - v3(200.0, 0., 200.0)).flat() > 5.0, "{p:?} after {t}");
    }
}
