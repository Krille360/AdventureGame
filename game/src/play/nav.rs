//! Finding the way. Everyone who walks asks here which direction to take: straight on if nothing is in the way,
//! otherwise around it, and through the nearest gate if there is a wall between.

use crate::world::{data::*, map::*};
use ink::*;
use std::collections::{BinaryHeap, HashMap};

const C: i32 = 32;
const WALK: u8 = 1;
const SEE: u8 = 2;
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
    path: Vec<Vec3>,
    i: usize,
}
impl Nav {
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
        for s in &SEATS {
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
        self.budget = 2;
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
            g
        });
        let (u, v) = ((x - (i * C) as f32) as i32, (z - (j * C) as f32) as i32);
        g[(v.clamp(0, C - 1) * C + u.clamp(0, C - 1)) as usize]
    }
    /// Is there a free way, or free sight, between two places?
    pub fn clear(&mut self, s: &Solids, a: Vec3, b: Vec3, sight: bool) -> bool {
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
    fn path(&mut self, s: &Solids, a: Vec3, b: Vec3) -> Vec<Vec3> {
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
                let g = cost[c] + w;
                let mut shut = |x: i32, z: i32| self.at(s, (o[0] + x) as f32 + 0.5, (o[1] + z) as f32 + 0.5) & WALK > 0;
                if g >= cost[q] - 1e-4 || shut(u, v) || dx != 0 && dz != 0 && (shut(x + dx, z) || shut(x, z + dz)) {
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
        out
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
            if n.stuck == 0 && self.clear(s, p, goal, false) {
                n.path.clear();
                n.t = 0.22 + self.r() * 0.16;
            } else if self.budget > 0 {
                self.budget -= 1;
                n.path = self.path(s, p, goal);
                n.i = 0;
                n.t = 0.9 + self.r() * 0.6;
            } else {
                n.t = 0.05;
            }
        }
        if !n.path.is_empty() {
            while n.i + 1 < n.path.len() && (n.path[n.i] - p).flat() < 0.8 {
                n.i += 1;
            }
            let q = n.path[n.i];
            if n.i + 1 == n.path.len() && (q - p).flat() < 0.8 {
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
