//! The ground in squares: fine near the hero, coarser far away. Made in the background.

use super::data::SEATS;
use super::map::*;
use ink::mesh::*;
use ink::render::*;
use ink::*;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};

const SIZE: f32 = 64.0;
/// Colour of grass in each kind of nature: two tones and two kinds of patches.
fn tones(b: Biome) -> [Rgb; 4] {
    match b {
        Biome::Meadow => [hex(0x8fb95a), hex(0x74a24d), hex(0xc7b45a), hex(0x5d9152)],
        Biome::Deep => [hex(0x5d9152), hex(0x4a7c4b), hex(0x87ab68), hex(0x4f7a4a)],
        Biome::Mint => [hex(0xa3bf74), hex(0x87ab68), hex(0xd9c876), hex(0x74a24d)],
        Biome::Wheat => [hex(0xd9bf66), hex(0xc7a84f), hex(0xcda673), hex(0x8fb95a)],
        Biome::Autumn => [hex(0xcf9a4c), hex(0xb97f3c), hex(0xb98f62), hex(0x7a8f4a)],
        Biome::Snow => [hex(0xe9f0f4), hex(0xd4e0e8), hex(0xb9cfdd), hex(0xf7fafc)],
        Biome::Elven => [hex(0x7fb694), hex(0x5f9d84), hex(0xa3bf74), hex(0x4f7a4a)],
        Biome::Savanna => [hex(0xd2b062), hex(0xbf964c), hex(0xc08a5a), hex(0x9cab72)],
        Biome::Coast => [hex(0x9cab72), hex(0x8a8f72), hex(0xd2b062), hex(0x4a7c4b)],
    }
}
/// The colour of the ground, without roads: those are drawn point by point.
pub fn colour(x: f64, z: f64, h: f64) -> Rgb {
    let n = noise(x * 0.11, z * 0.11);
    let n2 = noise(x * 0.6 + 9.0, z * 0.6);
    let wob = (n2 - 0.5) * 1.8;
    let sand = hex(0xe9d2a0);
    if x.hypot(z) > 1500.0 && shore(x, z) < 11.0 + wob * 2.0 {
        return sand;
    }
    let (fx, fz) = (x as f32, z as f32);
    if in_city(fx, fz, 4.0) {
        let dusty = (fx - ARENA[0]).hypot(fz - ARENA[1]) < ARENA[2] || (fx - YARD[0]).abs() < YARD[2] && (fz - YARD[1]).abs() < YARD[3];
        return if dusty { hex(0xc9a877).mix(hex(0xb8956a), n2 as f32) } else { hex(0x8fb95a).mix(hex(0x74a24d), ease(0.35, 0.65, n as f32)) };
    }
    for f in flats(x, z) {
        let l = (x - f.x).hypot(z - f.z);
        match f.kind {
            FlatKind::Camp(_) | FlatKind::Hollow if l < f.r - 3.0 + wob * 2.0 => return hex(0x9a7a5c).lit(0.94 + n2 as f32 * 0.14),
            FlatKind::Stop(_) if l < 9.0 + wob * 2.0 => return hex(0xb98f62),
            _ => {}
        }
    }
    if h > 46.0 + wob * 3.0 {
        return hex(0xe9eef2);
    }
    if h > 27.0 + wob * 3.0 {
        return hex(0x8d8a96).mix(hex(0x726f80), ease(0.3, 0.7, n as f32));
    }
    if h < WATER as f64 + 0.7 + wob * 0.3 {
        return sand.lit(if h < WATER as f64 { 0.74 } else { 0.95 });
    }
    let t = tones(biome(x + wob * 3.0, z + wob * 3.0));
    let mut c = t[0].mix(t[1], ease(0.38, 0.62, (n + (n2 - 0.5) * 0.3) as f32));
    let p = noise(x * 0.052 - 7.0, z * 0.052 + 3.0) as f32;
    c = c.lit(0.93 + p * 0.14);
    if p > 0.66 {
        c = c.mix(t[2], ((p - 0.66) * 2.4).min(0.40));
    } else if p < 0.30 {
        c = c.mix(t[3], ((0.30 - p) * 2.4).min(0.40));
    }
    c
}
struct Patch {
    verts: Vec<Vert>,
    idx: Vec<u32>,
    water: Option<(Vec<Vert>, Vec<u32>)>,
}
fn make(i: i32, j: i32, n: usize) -> Patch {
    let (x0, z0) = (i as f64 * SIZE as f64, j as f64 * SIZE as f64);
    let st = SIZE as f64 / n as f64;
    let w = n + 3;
    let mut h = vec![0f64; w * w];
    for b in 0..w {
        for a in 0..w {
            h[b * w + a] = soil64(x0 + (a as f64 - 1.0) * st, z0 + (b as f64 - 1.0) * st);
        }
    }
    let mut p = Patch { verts: Vec::with_capacity((n + 1) * (n + 5)), idx: Vec::new(), water: None };
    let mut put = |a: usize, b: usize, drop: f32| {
        let (x, z) = (x0 + a as f64 * st, z0 + b as f64 * st);
        let k = (b + 1) * w + a + 1;
        let nrm = v3((h[k - 1] - h[k + 1]) as f32, 2.0 * st as f32, (h[k - w] - h[k + w]) as f32).norm();
        let c = colour(x, z, h[k]);
        let d = if in_city(x as f32, z as f32, 3.0) { street(x as f32, z as f32) } else { road(x, z) as f32 };
        // the capitals of the lands: a square in the middle, streets in a cross, and one round about
        let seat = flats(x, z).iter().find_map(|f| if let FlatKind::Seat(i) = f.kind { Some(&SEATS[i]).filter(|s| (x - s.x).hypot(z - s.z) < s.r + 4.0) } else { None });
        let (d, m) = seat.map_or((d, mat::GROUND), |s| {
            let (dx, dz) = ((x - s.x).abs(), (z - s.z).abs());
            let l = dx.hypot(dz);
            let w = if s.realm == Realm::Elf { 2.6 } else { 3.0 };
            let q = (l - s.core).min(dx.min(dz) - w).min((l - s.r * 0.62).abs() - 2.0).max(l - s.r - 4.0);
            (q as f32, match s.realm { Realm::Elf => mat::MOON, Realm::Beast => mat::CLAY, Realm::Human => mat::FLAG, _ => mat::COBBLES })
        });
        let mut v = vert(v3(x as f32, h[k] as f32 - drop, z as f32), nrm, c, m, 0);
        v.normal[3] = (d / 12.0 * 127.0).clamp(-127.0, 127.0) as i8;
        p.verts.push(v);
        p.verts.len() as u32 - 1
    };
    let mut ids = vec![0u32; (n + 1) * (n + 1)];
    for b in 0..=n {
        for a in 0..=n {
            ids[b * (n + 1) + a] = put(a, b, 0.0);
        }
    }
    // a skirt around the edge hides the joint between fine and coarse
    let drop = st as f32 * 0.8;
    let rim: Vec<(usize, usize)> = (0..n).map(|a| (a, 0)).chain((0..n).map(|b| (n, b))).chain((0..n).map(|a| (n - a, n))).chain((0..n).map(|b| (0, n - b))).collect();
    let low: Vec<u32> = rim.iter().map(|&(a, b)| put(a, b, drop)).collect();
    for b in 0..n {
        for a in 0..n {
            let q = |a: usize, b: usize| ids[b * (n + 1) + a];
            let (e, f, g, k) = (q(a, b), q(a + 1, b), q(a, b + 1), q(a + 1, b + 1));
            p.idx.extend([e, g, f, f, g, k]);
        }
    }
    for t in 0..rim.len() {
        let u = (t + 1) % rim.len();
        let top = |r: (usize, usize)| ids[r.1 * (n + 1) + r.0];
        let (a, b, c, d) = (top(rim[t]), top(rim[u]), low[t], low[u]);
        p.idx.extend([a, b, c, b, d, c, a, c, b, b, c, d]);
    }
    if h.iter().any(|v| *v < WATER as f64 + 0.2) {
        // All neighbouring near-field tiles use the same wave grid.
        let m = if n >= 20 { 64 } else { 16 };
        let s2 = SIZE as f64 / m as f64;
        let (mut v, mut q) = (Vec::new(), Vec::new());
        for b in 0..=m {
            for a in 0..=m {
                let (x, z) = (x0 + a as f64 * s2, z0 + b as f64 * s2);
                let d = ((WATER as f64 - soil64(x, z)) / 6.0).clamp(0.0, 1.0);
                v.push(vert(v3(x as f32, WATER, z as f32), Vec3::Y, Rgb((d * 255.0) as u8, 0, 0), 0, 0));
            }
        }
        let w = m as u32 + 1;
        for b in 0..m as u32 {
            for a in 0..m as u32 {
                let e = b * w + a;
                if [e, e+w, e+1, e+w+1].iter().any(|i| v[*i as usize].colour[0] != 0) {
                    q.extend([e, e + w, e + 1, e + 1, e + w, e + w + 1]);
                }
            }
        }
        if !q.is_empty() { p.water = Some((v, q)); }
    }
    p
}
// Workers prepare CPU data. Delay GL allocation until a camera needs this mesh.
struct Pending {
    data: std::cell::RefCell<Option<(Vec<Vert>, Vec<u32>)>>,
    mesh: std::cell::OnceCell<gl::Mesh>,
}
impl Pending {
    fn new(data: (Vec<Vert>, Vec<u32>)) -> Self {
        Self { data: std::cell::RefCell::new(Some(data)), mesh: Default::default() }
    }
    fn get(&self) -> &gl::Mesh {
        self.mesh.get_or_init(|| {
            let (vertices, indices) = self.data.borrow_mut().take().unwrap();
            gl::Mesh::new(&vertices, &indices, &STATIC)
        })
    }
}
struct Tile {
    mesh: Pending,
    water: Option<Pending>,
    radius: f32,
    centre: Vec3,
}
type Job = (i32, i32, usize);
pub struct Ground {
    tiles: HashMap<(i32, i32), Tile>,
    asked: HashMap<(i32, i32), usize>,
    jobs: Sender<Job>,
    done: Receiver<(Job, Patch)>,
    pub far: i32,
    pub quality: u8,
    requested: Option<(i32, i32, i32, u8)>,
}
/// How many squares of the finest kind a tile is cut into at a distance in tiles.
fn detail(d: i32) -> usize {
    match d {
        0..=1 => 40,
        2 => 20,
        3..=4 => 10,
        5..=8 => 5,
        _ => 3,
    }
}
impl Ground {
    pub fn new() -> Ground {
        let (jobs, take) = channel::<Job>();
        let (give, done) = channel();
        let take = std::sync::Arc::new(std::sync::Mutex::new(take));
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get().clamp(2, 5) - 1).max(1) {
            let (take, give) = (take.clone(), give.clone());
            std::thread::spawn(move || loop {
                let job = take.lock().unwrap().recv();
                let Ok(job) = job else { return };
                if give.send((job, make(job.0, job.1, job.2))).is_err() {
                    return;
                }
            });
        }
        Ground { tiles: HashMap::new(), asked: HashMap::new(), jobs, done, far: 13, quality: 0, requested: None }
    }
    /// Asks for what is missing and takes in what is ready. Gives how much of it is done.
    pub fn update(&mut self, p: Vec3, wait: bool) -> f32 {
        let (ci, cj) = ((p.x / SIZE).floor() as i32, (p.z / SIZE).floor() as i32);
        let f = self.far;
        if self.requested != Some((ci, cj, f, self.quality)) {
            self.requested = Some((ci, cj, f, self.quality));
            let mut want: Vec<Job> = Vec::new();
            for i in ci - f..=ci + f {
                for j in cj - f..=cj + f {
                    let d = (i - ci).abs().max((j - cj).abs());
                    if (i - ci).pow(2) + (j - cj).pow(2) > f * f {
                        continue;
                    }
                    let n = if self.quality >= 6 && d <= 1 { 160 } else if self.quality >= 5 && d <= 1 { 136 } else if self.quality >= 4 && d <= 1 { 112 } else if self.quality >= 3 && d <= 1 { 80 } else { detail(d) };
                    if self.asked.get(&(i, j)) != Some(&n) {
                        want.push((i, j, n));
                    }
                }
            }
            want.sort_by_key(|(i, j, _)| (i - ci).pow(2) + (j - cj).pow(2));
            for w in want {
                self.asked.insert((w.0, w.1), w.2);
                let _ = self.jobs.send(w);
            }
            self.tiles.retain(|k, _| (k.0 - ci).abs() <= f + 2 && (k.1 - cj).abs() <= f + 2);
            self.asked.retain(|k, _| (k.0 - ci).abs() <= f + 2 && (k.1 - cj).abs() <= f + 2);
        }
        let t = std::time::Instant::now();
        // On arrival, give the workers time to finish a patch between
        // progress checks. Ordinary movement never waits for a worker.
        let first = if wait && self.tiles.len() < self.asked.len() {
            self.done.recv_timeout(std::time::Duration::from_millis(3)).ok()
        } else { None };
        for ((i, j, n), p) in first.into_iter().chain(self.done.try_iter()) {
            if self.asked.get(&(i, j)) == Some(&n) {
                let mid = SIZE * 0.5;
                let (low, high) = p.verts.iter().fold((f32::MAX, f32::MIN),
                    |(lo, hi), v| (lo.min(v.pos.y), hi.max(v.pos.y)));
                let tile = Tile {
                    centre: v3(i as f32 * SIZE + mid, (low+high)*0.5, j as f32 * SIZE + mid),
                    radius: (SIZE*0.71).hypot((high-low)*0.5),
                    mesh: Pending::new((p.verts, p.idx)), water: p.water.map(Pending::new),
                };
                self.tiles.insert((i, j), tile);
            }
            if !wait && t.elapsed().as_millis() > 3 {
                break;
            }
        }
        self.tiles.len() as f32 / self.asked.len().max(1) as f32
    }
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>) {
        for t in self.tiles.values() {
            if s.sees(t.centre, t.radius) {
                s.fixed.push(Fixed { mesh: t.mesh.get(), model: Mat4::ID, centre: t.centre, radius: t.radius, shadow: false, two_sided: false, flash: [0.;4] });
            }
            let water = v3(t.centre.x, WATER, t.centre.z);
            if let Some(mesh) = t.water.as_ref().filter(|_| s.sees(water, SIZE*0.71 + 1.)) {
                s.water.push((mesh.get(), water, SIZE*0.71 + 1.));
            }
        }
    }
}
