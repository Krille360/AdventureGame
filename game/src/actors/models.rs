//! Animals, monsters, weapons and things that came over from the first game as finished shapes with bones.

use super::anim::*;
use super::body::pack_weights;
use super::clay::{self, Oven};
use super::fauna;
use super::rig::*;
use ink::bin::Bin;
use ink::mesh::*;
use ink::render::*;
use ink::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

pub struct Model {
    pub name: String,
    pub height: f32,
    /// From the middle of the trunk out to the side of it, for those that lie on it when they are dead.
    girth: f32,
    /// For things to eat and drink: how far it is from the grip to the end that goes to the mouth.
    pub top: f32,
    pub handle: f32,
    names: Vec<String>,
    parent: Vec<usize>,
    local: Vec<Vec3>,
    world: Vec<Vec3>,
    pos: Vec<Vec3>,
    normal: Vec<Vec3>,
    glow: Vec<f32>,
    cloth: Vec<u8>,
    bones: Vec<[u8; 4]>,
    weights: Vec<[u8; 4]>,
    palette: Vec<Vec<Rgb>>,
    tint: Vec<u16>,
    tri: Vec<u32>,
    part: Vec<u8>,
    made: RefCell<HashMap<usize, Rc<gl::Mesh>>>,
    worn: RefCell<HashMap<usize, [Rc<gl::Mesh>; 2]>>,
    /// Set for those that move like people.
    pub rig: Option<Rig>,
    /// Creatures get a new skin, and only some of their old pieces stay.
    oven: Option<Arc<Oven>>,
    stays: Vec<bool>,
    puffs: Vec<bool>,
    /// For each of its own bones: which one of a person's it becomes, and how far that lies from it.
    moved: Option<Vec<(u8, Vec3)>>,
}
pub struct Models(HashMap<String, Rc<Model>>);

/// Corners that hang together get the same number, so that a line is drawn around each piece.
fn pieces(n: usize, tri: &[u32], pos: &[Vec3]) -> Vec<u32> {
    let mut up: Vec<u32> = (0..n as u32).collect();
    fn root(up: &mut [u32], mut i: u32) -> u32 {
        while up[i as usize] != i {
            up[i as usize] = up[up[i as usize] as usize];
            i = up[i as usize];
        }
        i
    }
    for t in tri.chunks_exact(3) {
        let a = root(&mut up, t[0]);
        for &k in &t[1..] {
            let b = root(&mut up, k);
            up[b as usize] = a;
        }
    }
    // corners in the same spot next to each other in the file belong together too: flat faces share none
    for i in 1..n {
        for j in i.saturating_sub(24)..i {
            if (pos[i] - pos[j]).len() < 1e-4 {
                let (a, b) = (root(&mut up, i as u32), root(&mut up, j as u32));
                up[a as usize] = b;
            }
        }
    }
    let mut ids = HashMap::new();
    (0..n as u32)
        .map(|i| {
            let r = root(&mut up, i);
            let k = ids.len() as u32;
            *ids.entry(r).or_insert(k)
        })
        .collect()
}
fn fauna_pieces(piece: &[u32], pos: &[Vec3], ids: &[[u8; 4]], tint: &[u16], palette: &[Vec<Rgb>], glow: &[f32], cloth: &[u8]) -> Vec<fauna::Piece> {
    let count = piece.iter().copied().max().map_or(0, |k| k + 1);
    let mut by: Vec<Vec<usize>> = vec![Vec::new(); count as usize];
    piece.iter().enumerate().for_each(|(i, k)| by[*k as usize].push(i));
    by.iter().map(|v| {
        let i = v[v.len() / 2];
        let (lo, hi) = v.iter().fold((Vec3::ONE * 1e9, Vec3::ONE * -1e9), |(l, h), i| (l.min(pos[*i]), h.max(pos[*i])));
        fauna::Piece { n: v.len(), bone: ids[i][0] as usize, tint: tint[i], colour: palette[tint[i] as usize][0], glow: glow[i], cloth: cloth[i], lo, hi }
    }).collect()
}
/// Divides triangles finely and lets each bulge a little between its edges.
fn puff(v: &mut Vec<SkinVert>, tri: &mut Vec<u32>, t: &[u32], deep: f32) {
    const N: usize = 12;
    let c = [v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]];
    let p = c.map(|c| c.v.pos);
    let size = (p[1] - p[0]).cross(p[2] - p[0]).len().sqrt();
    let n = (p[1] - p[0]).cross(p[2] - p[0]).norm();
    let sag = if n.y > 0.0 { n } else { n * -1.0 } * (-deep * size);
    let at = |a: f32, b: f32, g: f32| p[0] * a + p[1] * b + p[2] * g + sag * ((a * b * g * 27.0).max(0.0).sqrt() + 0.10 * (a * b + b * g + g * a));
    let mut row = Vec::new();
    for i in 0..=N {
        row.push(v.len() as u32);
        for j in 0..=N - i {
            let (b, g) = (i as f32 / N as f32, j as f32 / N as f32);
            let a = 1.0 - b - g;
            let e = 0.02;
            let (q, q1, q2) = (at(a, b, g), at(a - e, b + e, g), at(a - e, b, g + e));
            let mut w = [0f32; 128];
            for (k, s) in [(0, a), (1, b), (2, g)] {
                for m in 0..4 {
                    w[c[k].bones[m] as usize] += s * c[k].weights[m] as f32;
                }
            }
            let (bones, weights) = pack_weights(&w);
            let mut o = c[0];
            o.v.pos = q;
            o.bones = bones;
            o.weights = weights;
            let nn = (q1 - q).cross(q2 - q).norm();
            o.v = vert(q, nn, Rgb(o.v.colour[0], o.v.colour[1], o.v.colour[2]), o.v.colour[3], o.v.normal[3] as u8);
            v.push(o);
        }
    }
    for i in 0..N {
        for j in 0..N - i {
            let (a, b) = (row[i] + j as u32, row[i + 1] + j as u32);
            tri.extend([a, b, a + 1]);
            if j + 1 < N - i {
                tri.extend([b, b + 1, a + 1]);
            }
        }
    }
}
impl Models {
    pub fn load() -> Models {
        let mut f = Bin::new(include_bytes!("../../assets/models.bin"));
        let mut clays = Vec::new();
        let mut l = f.list(|f| {
            let name = f.text();
            let e = f.floats::<3>();
            let bones = f.list(|f| (f.text(), f.i16(), v3(f.f32(), f.f32(), f.f32())));
            let n = f.i32() as usize;
            let mut pos = vec![Vec3::ZERO; n];
            pos.iter_mut().for_each(|p| p.x = f.i16() as f32 / 2500.0);
            pos.iter_mut().for_each(|p| p.y = f.i16() as f32 / 2500.0);
            pos.iter_mut().for_each(|p| p.z = f.i16() as f32 / 2500.0);
            let mut normal = vec![Vec3::ZERO; n];
            normal.iter_mut().for_each(|p| p.x = f.u8() as i8 as f32);
            normal.iter_mut().for_each(|p| p.y = f.u8() as i8 as f32);
            normal.iter_mut().for_each(|p| p.z = f.u8() as i8 as f32);
            normal.iter_mut().for_each(|p| *p = p.norm());
            let glow: Vec<f32> = (0..n).map(|_| f.u8() as f32 / 100.0).collect();
            let cloth: Vec<u8> = (0..n).map(|_| f.u8()).collect();
            let (mut ids, mut weights) = (vec![[0u8; 4]; n], vec![[255u8, 0, 0, 0]; n]);
            if bones.len() > 1 {
                (0..4).for_each(|k| ids.iter_mut().for_each(|b| b[k] = f.u8()));
                (0..4).for_each(|k| weights.iter_mut().for_each(|b| b[k] = f.u8()));
            }
            let (rows, cols) = (f.i32(), f.i32());
            let palette: Vec<Vec<Rgb>> = (0..rows).map(|_| (0..cols).map(|_| f.rgb()).collect()).collect();
            let tint: Vec<u16> = (0..n).map(|_| f.i16() as u16).collect();
            let tri: Vec<u32> = f.list(|f| f.i16() as u16 as u32);
            let parent: Vec<usize> = bones.iter().map(|b| if b.1 < 0 { usize::MAX } else { b.1 as usize }).collect();
            let mut world: Vec<Vec3> = Vec::new();
            for (i, b) in bones.iter().enumerate() {
                world.push(b.2 + if parent[i] == usize::MAX { Vec3::ZERO } else { world[parent[i]] });
            }
            let piece = pieces(n, &tri, &pos);
            if std::env::var("PIECES").is_ok_and(|k| k == name) {
                for (i, b) in bones.iter().enumerate() {
                    eprintln!("bone {i} {} of {} at {:.3} {:.3} {:.3}", b.0, b.1, world[i].x, world[i].y, world[i].z);
                }
                for q in 0..=piece.iter().copied().max().unwrap_or(0) {
                    let v: Vec<usize> = (0..n).filter(|i| piece[*i] == q).collect();
                    let (lo, hi) = v.iter().fold((Vec3::ONE * 1e9, Vec3::ONE * -1e9), |(l, h), i| (l.min(pos[*i]), h.max(pos[*i])));
                    let i = v[v.len() / 2];
                    let row: &Vec<Rgb> = &palette[tint[i] as usize];
                    eprintln!("{q}: {} {} tint {} {:02x}{:02x}{:02x} glow {} cloth {} x {:.3}..{:.3} y {:.3}..{:.3} z {:.3}..{:.3}", v.len(), bones[ids[i][0] as usize].0, tint[i], row[0].0, row[0].1, row[0].2, glow[i], cloth[i], lo.x, hi.x, lo.y, hi.y, lo.z, hi.z);
                }
            }
            let names: Vec<String> = bones.iter().map(|b| b.0.clone()).collect();
            let (mut stays, mut puffs) = (Vec::new(), Vec::new());
            let all = if names.len() > 2 || name == "slime" { fauna_pieces(&piece, &pos, &ids, &tint, &palette, &glow, &cloth) } else { Vec::new() };
            if let Some(c) = fauna::shape(&name, &fauna::Frame { names: &names, world: &world, pieces: &all }) {
                stays = piece.iter().map(|k| (c.keep)(*k)).collect();
                puffs = piece.iter().map(|k| (c.puff)(*k)).collect();
                clays.push((name.clone(), c.clay));
            }
            let part: Vec<u8> = piece.iter().map(|k| ((k * 37) & 127) as u8).collect();
            let girth = (0..n).filter(|i| matches!(names[ids[*i][0] as usize].as_str(), "body" | "front" | "rear")).map(|i| pos[i].x.abs()).fold(0.0, f32::max);
            let mut m = Model { name, girth, handle: 0.0, height: e[0], top: e[0], names, parent, local: bones.iter().map(|b| b.2).collect(), world, pos, normal, glow, cloth, bones: ids, weights, palette, tint, tri, part, made: RefCell::default(), worn: RefCell::default(), rig: None, oven: None, stays, puffs, moved: None };
            // Centre the neck between the fingers, with the wider body below the fist.
            if matches!(m.name.as_str(), "held.bottle" | "flask") {
                let (lo, hi) = m.span();
                let centre = (lo + hi) * 0.5;
                let h = (hi.y - lo.y).max(0.001);
                let mut anchor = lo.y + h * 0.79;
                let mut best = f32::INFINITY;
                for i in 12..=17 {
                    let y = lo.y + h * (i as f32 / 20.);
                    let radius = m.pos.iter().filter(|v| (v.y-y).abs() < h*0.045)
                        .map(|v| (*v-centre).flat()).fold(0.0_f32, f32::max);
                    if radius > 0.001 && radius < best { best = radius; anchor = y; }
                }
                let scale = (0.215 / h).clamp(0.45, 1.4);
                for v in &mut m.pos { *v = (*v - v3(centre.x,anchor,centre.z)) * scale; }
                m.top = (hi.y-anchor)*scale;
            }
            // Slice the handle through its authored pivot. Long shafts may
            // have no vertices near the hand, so intersect triangle edges.
            if m.names.len() <= 2 {
                let mut radius = 0.0f32;
                for face in m.tri.chunks_exact(3) {
                    for i in 0..3 {
                        let a = m.pos[face[i] as usize];
                        let b = m.pos[face[(i+1)%3] as usize];
                        if a.y * b.y <= 0.0 && (b.y-a.y).abs() > 0.00001 {
                            let r = a.lerp(b, -a.y/(b.y-a.y)).flat();
                            // Ignore the bowstring and guard outside the grip.
                            if r <= 0.041 { radius = radius.max(r); }
                        }
                    }
                }
                m.handle = radius.clamp(0.012, 0.036);
            }
            m.person();
            m
        });
        let (who, clays): (Vec<String>, Vec<_>) = clays.into_iter().unzip();
        for (n, o) in who.iter().zip(clay::bake(clays)) {
            l.iter_mut().find(|m| m.name == *n).unwrap().oven = Some(o);
        }
        assert!(f.done(), "the models do not add up");
        Models(l.into_iter().map(|m| (m.name.clone(), Rc::new(m))).collect())
    }
    pub fn get(&self, n: &str) -> Rc<Model> {
        self.0.get(n).unwrap_or_else(|| panic!("no model called {n}")).clone()
    }
    pub fn has(&self, n: &str) -> bool {
        self.0.contains_key(n)
    }
}
impl Model {
    /// The lowest and the highest corner.
    pub fn span(&self) -> (Vec3, Vec3) {
        let f = |k: fn(f32, f32) -> f32, s: f32| self.pos.iter().fold(Vec3::ONE * s, |a, p| v3(k(a.x, p.x), k(a.y, p.y), k(a.z, p.z)));
        (f(f32::min, 1e9), f(f32::max, -1e9))
    }
    fn bone(&self, n: &str) -> Option<usize> {
        self.names.iter().position(|k| k == n)
    }
    /// Those with hips and arms get the bones that people have, in their own proportions.
    fn person(&mut self) {
        let (Some(hips), Some(shin)) = (self.bone("hips"), self.bone("shinL")) else { return };
        let w = |n: &str| self.world[self.bone(n).unwrap()];
        let _ = hips;
        let hand = w("handR");
        let at = Frame {
            hip: v3(w("legL").x, w("hips").y, 0.0),
            chest: w("chest").y,
            neck: w("head").y - 0.05,
            head: w("head").y,
            shoulder: v3(w("armL").x, w("armL").y, 0.0),
            upper: w("armL").y - w("foreL").y,
            fore: w("foreL").y - w("handL").y,
            thigh: w("legL").y - self.world[shin].y,
            shin: self.world[shin].y - 0.06,
        };
        let mut rig = Rig::new(at);
        rig.rest[NECK].z = 0.0;
        if let Some(b) = self.bone("wpn") {
            let big = (at.upper / 0.33).max(1.0);
            rig.rest[WEAPON] = (self.world[b] - hand) * big;
        }
        // everything was built standing straight with the arms down
        rig.inv = rig.solve(&[Quat::ID; LOOSE], Vec3::ZERO, Mat4::ID).map(|m| m.inv_rigid());
        let to = |n: &str| match n {
            "hips" | "slR" | "slL" => HIPS,
            "chest" | "cape" | "cape2" => CHEST,
            "head" => HEAD,
            "armR" => ARM_R,
            "foreR" => FORE_R,
            "handR" => HAND_R,
            "armL" => ARM_L,
            "foreL" => FORE_L,
            "handL" => HAND_L,
            "fingL" => FING_L,
            "tipL" => TIP_L,
            "legR" => LEG_R,
            "shinR" => SHIN_R,
            "legL" => LEG_L,
            "shinL" => SHIN_L,
            _ => WEAPON,
        };
        let map: Vec<usize> = self.names.iter().map(|n| to(n)).collect();
        // a small difference between where the joints were and where they are now
        let joint: Vec<Vec3> = rig.inv.iter().map(|m| m.inv_rigid().pos()).collect();
        let exact = |b: usize| matches!(self.names[b].as_str(), "head" | "wpn" | "gripR");
        self.moved = Some((0..self.names.len()).map(|b| (map[b] as u8, if exact(b) { joint[map[b]] - self.world[b] } else { Vec3::ZERO })).collect());
        for i in 0..self.pos.len() {
            let mut d = Vec3::ZERO;
            for k in 0..4 {
                let (b, w) = (self.bones[i][k] as usize, self.weights[i][k] as f32 / 255.0);
                if w > 0.0 {
                    let exact = matches!(self.names[b].as_str(), "head" | "wpn" | "gripR");
                    if exact {
                        d += (joint[map[b]] - self.world[b]) * w;
                    }
                }
                self.bones[i][k] = map[b] as u8;
            }
            self.pos[i] += d;
        }
        self.rig = Some(rig);
    }
    fn material(&self, i: usize, c: Rgb) -> u8 {
        if self.glow[i] > 0.35 {
            return mat::GLOW;
        }
        match self.cloth[i] {
            14 => return mat::METAL,
            17 => return mat::HAIR,
            1..=13 | 15 | 16 => return mat::CLOTH,
            _ => {}
        }
        if self.name.starts_with("golem") {
            return mat::STONE;
        }
        let thing = self.name.starts_with("home.") || self.name.starts_with("tool.") || self.name.starts_with("yard.") || self.names.first().is_some_and(|n| n == "hand");
        if !thing {
            return mat::PLAIN;
        }
        let m = crate::world::built::stuff(0, false, c, Vec3::ONE);
        let (hi, lo) = (c.0.max(c.1).max(c.2) as f32, c.0.min(c.1).min(c.2) as f32);
        if m == mat::PLAIN && !self.name.starts_with("home.") && hi - lo < 0.24 * hi && hi > 90.0 {
            return mat::METAL;
        }
        m
    }
    fn vert(&self, i: usize, colour: usize) -> Vert {
        let row = &self.palette[self.tint[i] as usize];
        let c = row[colour.min(row.len() - 1)];
        vert(self.pos[i], self.normal[i], c, self.material(i, c), self.part[i])
    }
    pub fn blade_length(&self) -> f32 {
        let grip = self.bone("wpn").map_or(0., |b| self.world[b].y);
        (self.span().1.y - grip).max(0.3)
    }
    pub fn blade_width(&self) -> f32 {
        let origin = self.bone("wpn").map_or(Vec3::ZERO, |b| self.world[b]);
        let l = self.blade_length();
        self.pos.iter().map(|p| *p - origin).filter(|p| p.y > l * 0.36).fold(0.02, |w, p| w.max(p.x.abs()))
    }
    /// The shape in one of its colours, as something without bones.
    pub fn still(&self, colour: usize) -> Rc<gl::Mesh> {
        let origin = self.bone("wpn").map_or(Vec3::ZERO, |b| self.world[b]);
        self.made
            .borrow_mut()
            .entry(colour)
            .or_insert_with(|| {
                let v: Vec<Vert> = (0..self.pos.len()).map(|i| self.vert(i, colour)).map(|v| Vert { pos: v.pos - origin, ..v }).collect();
                Rc::new(gl::Mesh::new(&v, &self.tri, &STATIC))
            })
            .clone()
    }
    /// The shape with bones: up close, and a simpler one for far away.
    pub fn skinned(&self, colour: usize) -> [Rc<gl::Mesh>; 2] {
        self.worn
            .borrow_mut()
            .entry(colour)
            .or_insert_with(|| {
                let old: Vec<SkinVert> = (0..self.pos.len()).map(|i| SkinVert { v: self.vert(i, colour), bones: self.bones[i], weights: self.weights[i], uv: [-9.0; 2] }).collect();
                let Some(oven) = &self.oven else {
                    let m = Rc::new(gl::Mesh::new(&old, &self.tri, &SKINNED));
                    return [m.clone(), m];
                };
                let baked = oven.take();
                [0, 1].map(|k| {
                    let mut v = old.clone();
                    let mut tri: Vec<u32> = self.tri.chunks_exact(3).filter(|t| self.stays[t[0] as usize] && !self.puffs[t[0] as usize]).flatten().copied().collect();
                    for t in self.tri.chunks_exact(3).filter(|t| self.puffs[t[0] as usize]) {
                        puff(&mut v, &mut tri, t, 0.10);
                    }
                    for s in &baked[k] {
                        let base = v.len() as u32;
                        v.extend((0..s.pos.len()).map(|i| {
                            let c = s.dye[i].rgb(|r| {
                                let row = &self.palette[r as usize];
                                row[colour.min(row.len() - 1)]
                            });
                            let (mut p, mut bones) = (s.pos[i], s.bones[i]);
                            if let Some(m) = &self.moved {
                                for (b, w) in bones.iter_mut().zip(s.weights[i]) {
                                    let (to, d) = m[*b as usize];
                                    p += d * (w as f32 / 255.0);
                                    *b = to;
                                }
                            }
                            SkinVert { v: vert(p, s.normal[i], c, s.mat, s.part), bones, weights: s.weights[i], uv: s.uv[i] }
                        }));
                        tri.extend(s.idx.iter().map(|i| i + base));
                    }
                    if self.name == "dragon" {
                        let head = self.bone("head").unwrap();
                        let fins = crate::world::built::frontier::model(include_bytes!("../../assets/frill.mesh"), None);
                        let base = v.len() as u32;
                        v.extend(fins.verts.into_iter().map(|mut v| {
                            v.pos += self.world[head];
                            SkinVert { v, bones: [head as u8; 4], weights: [255,0,0,0], uv: [-9.;2] }
                        }));
                        tri.extend(fins.idx.into_iter().map(|i| i + base));
                    }
                    if std::env::var("COUNT").is_ok() {
                        eprintln!("{} has {} triangles", self.name, tri.len() / 3);
                    }
                    Rc::new(gl::Mesh::new(&v, &tri, &SKINNED))
                })
            })
            .clone()
    }
}

/// What a creature is doing, for those that move by themselves instead of by clips.
#[derive(Clone, Copy, Default, Debug)]
pub struct Act {
    pub speed: f32,
    pub crouch: f32,
    pub bite: f32,
    pub graze: f32,
    pub up: f32,
    pub hurt: f32,
    pub howl: f32,
    /// Squeezed or stretched, for slimes. Nought means nothing special.
    pub squash: f32,
    pub dead: bool,
}
/// The many things a dragon can do at once.
#[derive(Clone, Copy, Debug)]
pub struct Drake {
    pub speed: f32,
    pub fold: f32,
    pub flap: f32,
    pub look: [f32; 2],
    pub jaw: f32,
    pub rear: f32,
    pub crouch: f32,
    pub tail: f32,
    pub sleep: f32,
    pub dead: f32,
    pub fly: f32,
    pub lunge: f32,
    pub claw: f32,
    pub dive: f32,
    pub rate: f32,
    pub shake: f32,
    pub yawn: f32,
    pub stretch: f32,
    pub scratch: f32,
    pub stalk: f32,
    pub wingslam: f32,
    pub throat: f32,
    pub twist: f32,
}
impl Default for Drake {
    fn default() -> Drake {
        Drake { speed: 0., fold: 1., flap: 0., look: [0.; 2], jaw: 0., rear: 0., crouch: 0., tail: 0., sleep: 0., dead: 0., fly: 0., lunge: 0., claw: 0., dive: 0., rate: 7., shake: 0., yawn: 0., stretch: 0., scratch: 0., stalk: 0., wingslam: 0., throat: 0., twist: 0. }
    }
}
/// A creature of its own shape, with bones that turn.
pub struct Puppet {
    pub model: Rc<Model>,
    mesh: std::cell::OnceCell<[Rc<gl::Mesh>; 2]>,
    colour: usize,
    pub scale: f32,
    pub m: Vec<Mat4>,
    turn: Vec<Vec3>,
    size: Vec<Vec3>,
    lift: f32,
    phase: f32,
    flap: f32,
    heat: f32,
    st: [f32; 6],
    squash: [f32; 2],
    /// Someone made of the same bones as people moves with their clips.
    pub anim: Option<Box<Anim>>,
}
fn xyz(e: Vec3) -> Quat {
    Quat::axis(v3(1., 0., 0.), e.x) * Quat::axis(Vec3::Y, e.y) * Quat::axis(v3(0., 0., 1.), e.z)
}
impl Puppet {
    pub fn new(model: Rc<Model>, colour: usize, scale: f32, seed: f32) -> Puppet {
        let n = model.names.len();
        let anim = model.rig.as_ref().map(|_| Box::new(Anim::new(false, Stance::None, seed)));
        Puppet { mesh: Default::default(), colour, scale, m: vec![Mat4::ID; n.max(LOOSE)], turn: vec![Vec3::ZERO; n], size: vec![Vec3::ONE; n], lift: 0.0, phase: seed * 6.0, flap: 0.0, heat: 0.0, st: [0.0; 6], squash: [1.0, 0.0], anim, model }
    }
    pub fn carried(&mut self, c: &Carry) {
        self.m.iter_mut().for_each(|m| *m = c.mat(m));
    }
    pub fn height(&self) -> f32 {
        if self.model.rig.is_some() { self.model.height.min(3.2) * self.scale } else { self.model.height * self.scale }
    }
    fn set(&mut self, n: &str, x: f32, y: f32, z: f32) {
        if let Some(b) = self.model.bone(n) {
            self.turn[b] = v3(x, y, z);
        }
    }
    fn ease(&mut self, dt: f32, n: &str, x: f32, y: f32, z: f32, r: f32) {
        if let Some(b) = self.model.bone(n) {
            let t = &mut self.turn[b];
            *t = v3(damp(t.x, x, r, dt), damp(t.y, y, r, dt), damp(t.z, z, r, dt));
        }
    }
    /// Works out where every bone is. `air` is height above the ground.
    fn place(&mut self, root: Mat4) {
        for i in 0..self.turn.len() {
            let l = self.model.local[i] + if i == 0 { v3(0., self.lift, 0.) } else { Vec3::ZERO };
            let m = Mat4::trs(l, xyz(self.turn[i]), self.size[i]);
            self.m[i] = if self.model.parent[i] == usize::MAX { root * m } else { self.m[self.model.parent[i]] * m };
        }
    }
    pub fn point(&self, n: &str, p: Vec3) -> Vec3 {
        let b = if self.model.rig.is_some() { if n == "wpn" { WEAPON } else { HEAD } } else { self.model.bone(n).unwrap_or(0) };
        self.m[b].point(p)
    }
    /// With clips, like people.
    pub fn walk(&mut self, dt: f32, time: f32, pos: Vec3, yaw: f32, g: Gait) {
        let (Some(anim), Some(rig)) = (&mut self.anim, &self.model.rig) else { return };
        let (pose, shift, whole) = anim.update(dt, time, g);
        let hip = rig.at.hip.y;
        let fallen = anim.clip.is_some_and(|c| c.fall > 0.0);
        let turn = if fallen { Mat4::trs(Vec3::ZERO, whole, Vec3::ONE) } else { Mat4::at(v3(0., hip, 0.)) * Mat4::trs(Vec3::ZERO, whole, Vec3::ONE) * Mat4::at(v3(0., -hip, 0.)) };
        let root = Mat4::trs(pos, Quat::axis(Vec3::Y, yaw), Vec3::ONE * self.scale) * turn;
        self.m = rig.solve(&pose, shift, root).to_vec();
    }
    pub fn slime(&mut self, dt: f32, pos: Vec3, yaw: f32, a: Act) {
        self.phase += dt * if a.speed > 0.3 { 7.5 } else { 2.4 };
        let s = self.phase.sin();
        let hop = if a.speed > 0.3 { s.max(0.0) } else { 0.0 };
        let want = if a.dead { 0.22 } else if a.squash != 0.0 { a.squash } else if a.speed > 0.3 { 0.86 + hop * 0.4 } else { 1.0 + s * 0.035 };
        let [q, v] = &mut self.squash;
        *v += (want - *q) * 210.0 * dt;
        *v *= (-11.0 * dt).exp();
        *q = (*q + *v * dt).clamp(0.15, 1.8);
        let (sq, v) = (*q, *v);
        let w = 1.0 / sq.max(0.2).sqrt();
        self.size[0] = v3(w, sq, w);
        self.size[1] = v3(1.0 / w, 1.0 / sq, 1.0 / w);
        self.lift = hop * 0.55;
        self.set("crown", 0., 0., v * 0.03 + if a.dead { 1.2 } else { 0.0 });
        self.place(Mat4::trs(pos, Quat::axis(Vec3::Y, yaw), Vec3::ONE * self.scale));
    }
    pub fn beast(&mut self, dt: f32, time: f32, pos: Vec3, yaw: f32, a: Act) {
        let kind = self.model.name.clone();
        let (horse, hare, fox) = (kind == "horse", kind == "hare", kind == "fox");
        let run = ((a.speed - 3.2) / 3.0).clamp(0.0, 1.0);
        let m = (a.speed / 2.2).clamp(0.0, 1.0);
        self.phase += dt * (a.speed / self.scale * if hare { 2.3 } else if horse { 0.72 } else { 1.35 } + if m > 0.0 { 3.0 } else { 0.0 });
        for (s, (v, r)) in self.st.iter_mut().zip([(a.crouch, 16.0), (a.bite, 16.0), (a.graze, 16.0), (a.up, 16.0), (a.howl, 16.0), (a.dead as u8 as f32, 5.0)]) {
            *s = damp(*s, v, r, dt);
        }
        let [crouch, bite, graze, up, howl, side] = self.st;
        // whoever dies goes down on their knees first, and then over on their side, where nothing moves any more
        let crouch = crouch.max(3.4 * side * (1.0 - side)).min(1.0);
        let still = 1.0 - side;
        let ph = self.phase;
        let (s, c) = ph.sin_cos();
        for (id, p, d) in [("FR", 0.0, 1.0f32), ("FL", lerp(PI, 0.5, run), 1.0), ("BR", lerp(PI, 2.8, run), -1.0), ("BL", lerp(0.0, 3.3, run), -1.0)] {
            let q = (ph + p).sin() * lerp(0.5, 0.95, run) * m;
            let l = (ph + p).cos().max(0.0) * lerp(0.55, 1.1, run) * m;
            self.set(id, q - crouch * 0.7 * d - up * 0.9 * d + side * (0.25 * d + if id.ends_with('L') { 0.16 } else { -0.10 }), 0., 0.);
            let low = if d > 0.0 { -(l * -0.9) } else { l - 0.12 } + crouch * 1.1 * d;
            self.set(&format!("{id}2"), low, 0., 0.);
        }
        let rest = self.model.local[0].y;
        self.lift = rest * (1.0 - crouch * 0.33) * (1.0 - side) + side * self.model.girth * 0.92 + s.abs() * 0.05 * m + run * s.max(0.0) * 0.1 - rest;
        self.set("body", run * m * c * 0.12 + crouch * 0.18 - up * 0.35 - a.hurt * 0.3, 0., side * 1.5);
        self.set("front", -run * c * 0.16, 0., 0.);
        self.set("rear", run * c * 0.2, 0., 0.);
        self.set("neck", -howl * 0.75 + graze * if hare { 0.4 } else { 1.1 } + crouch * 0.3 - up * 0.1 + (ph * 0.5).sin() * 0.03 * still + run * 0.25 - a.hurt * 0.5 + side * 0.25, 0., side * 0.18);
        self.set("head", -howl * 0.7 + graze * 0.5 - bite * 0.45 - run * 0.2, 0., 0.);
        self.set("jaw", bite * 0.85 + side * 0.22 + if graze > 0.5 { (time * 7.0).sin().abs() * 0.15 } else { 0.0 }, 0., 0.);
        self.set("t0", if horse { 0.12 } else if fox { -0.1 } else { 0.55 } - run * 0.55 + crouch * 0.4, (time * 3.0 + ph * 0.3).sin() * 0.25 * still, 0.);
        self.set("t1", -0.1, (time * 3.0 - 0.8).sin() * 0.3 * still, 0.);
        self.set("t2", -0.15, (time * 3.0 - 1.6).sin() * 0.3 * still, 0.);
        self.place(Mat4::trs(pos, Quat::axis(Vec3::Y, yaw), Vec3::ONE * self.scale));
    }
    pub fn spider(&mut self, dt: f32, pos: Vec3, yaw: f32, a: Act) {
        let m = (a.speed / 2.4).clamp(0.0, 1.0);
        self.phase += dt * (2.0 + a.speed / self.scale * 3.1);
        for (s, (v, r)) in self.st.iter_mut().zip([(a.crouch, 14.0), (a.bite, 18.0), (0.0, 1.0), (a.up, 12.0), (0.0, 1.0), (a.dead as u8 as f32, 5.0)]) {
            *s = damp(*s, v, r, dt);
        }
        let [c, b, _, u, _, d] = self.st;
        let ph = self.phase;
        let y = if d > 0.1 { 0.62 - 0.3 * d } else { 0.62 * (1.0 - c * 0.35 - d * 0.5) + (ph * 2.0).sin() * 0.03 * m };
        self.lift = y - 0.62;
        self.set("body", c * 0.22 - u * 0.4 - b * 0.12, 0., d * PI);
        self.set("head", -b * 0.5, 0., 0.);
        self.set("tail", (ph * 0.5).sin() * 0.05 + b * 0.3, 0., 0.);
        for i in 0..4 {
            for (q, n) in [(-1.0f32, "R"), (1.0, "L")] {
                let p = ph + ((i + (q > 0.0) as usize) % 2) as f32 * PI;
                let (s, l) = (p.sin() * 0.42 * m, p.cos().max(0.0) * 0.38 * m);
                self.set(&format!("a{n}{i}"), 0., -s * q + if i < 2 { -q * b * 0.5 } else { 0.0 }, q * (l + d * 0.9 + if i == 0 { b * 0.7 } else { 0.0 }));
                self.set(&format!("b{n}{i}"), 0., 0., -q * (l * 0.5 + d * 1.3));
            }
        }
        self.place(Mat4::trs(pos, Quat::axis(Vec3::Y, yaw), Vec3::ONE * self.scale));
    }
    pub fn wraith(&mut self, dt: f32, pos: Vec3, yaw: f32, a: Act) {
        let m = (a.speed / 4.0).clamp(0.0, 1.0);
        self.phase += dt;
        for (s, (v, r)) in self.st.iter_mut().zip([(a.crouch, 10.0), (a.bite, 16.0), (0.0, 1.0), (0.0, 1.0), (0.0, 1.0), (a.dead as u8 as f32, 2.4)]) {
            *s = damp(*s, v, r, dt);
        }
        let [c, b, _, _, _, d] = self.st;
        let ph = self.phase;
        self.lift = (ph * 1.8).sin() * 0.1 - d * 1.05;
        self.set("body", m * 0.35 + b * 0.4 - c * 0.3, 0., 0.);
        self.set("t0", m * 0.5 + (ph * 2.2).sin() * 0.12, 0., 0.);
        self.set("t1", m * 0.4 + (ph * 2.2 - 1.0).sin() * 0.2, 0., 0.);
        self.set("head", -m * 0.3, 0., 0.);
        for (s, arm, fore) in [(-1.0, "armR", "foreR"), (1.0, "armL", "foreL")] {
            self.set(arm, -0.35 - c * 1.6 - b * 0.9 + (ph * 1.6 + s).sin() * 0.1, 0., s * (0.2 + c * 0.4));
            self.set(fore, -0.4 + b * 0.6, 0., 0.);
        }
        self.place(Mat4::trs(pos, Quat::axis(Vec3::Y, yaw), Vec3::ONE * self.scale));
    }
    pub fn dragon(&mut self, dt: f32, t: f32, root: Mat4, a: Drake) {
        let br = (t * if a.sleep > 0.0 { 0.9 } else { 1.7 }).sin();
        let m = (a.speed / 5.0).clamp(0.0, 1.0);
        self.phase += dt * if a.speed > 0.0 { 2.0 + a.speed * 0.55 } else { 0.0 };
        self.flap += dt * (4.0 + a.flap * 3.2);
        let (ph, r) = (self.phase, a.rate);
        let crouch = a.crouch.max(a.stalk * 0.55);
        let jaw = a.jaw.max(a.yawn);
        let sh = a.shake * (t * 26.0).sin() * 0.5;
        let yaw = sh * 0.4 + turn(0.0, a.look[0]).clamp(-1.5, 1.5) / 5.0;
        let nod = a.look[1].clamp(-0.8, 0.9) / 4.0;
        let down = a.sleep.max(a.dead);
        let rest = self.model.local[0].y;
        let to = rest * (1.0 - crouch * 0.28) - down * 1.32 + a.rear * 0.7 + br * 0.035 + ph.sin().abs() * 0.12 * m - rest;
        self.lift = damp(self.lift, to, 6.0, dt);
        self.ease(dt, "body", -a.rear * 0.75 + crouch * 0.12 + a.yawn * 0.06 + a.dive * 0.75 - a.fly * 0.08, a.twist, ph.sin() * 0.05 * m + a.dead * 0.35 + a.scratch * 0.14, r);
        self.ease(dt, "chest", a.rear * 0.1 + br * 0.02 + a.lunge * 0.2, yaw * 0.8, -ph.sin() * 0.04 * m, r);
        self.ease(dt, "rear", -crouch * 0.15, -yaw * 0.5 - a.tail * 0.2, 0., r);
        let up = -0.12 - a.yawn * 0.28 + a.stalk * 0.34 - a.rear * 0.15 + a.lunge * 0.55 + down * 0.62 + a.fly * 0.32 + crouch * 0.1;
        self.ease(dt, "n1", up + nod, yaw * 1.1 + down * 0.35, 0., r);
        self.ease(dt, "n2", up * 0.8 + nod + (t * 1.3).sin() * 0.02 - a.lunge * 0.1, yaw * 1.2 + down * 0.45, 0., r);
        self.ease(dt, "n3", 0.1 + nod + (t * 1.3 - 0.6).sin() * 0.03 + a.lunge * 0.1 + down * 0.15, yaw * 1.2 + down * 0.5, 0., r);
        self.ease(dt, "n4", 0.25 + nod - a.rear * 0.12 - a.lunge * 0.15 - down * 0.1, yaw * 1.1 + down * 0.5, 0., r);
        self.ease(dt, "head", 0.45 + a.rear * 0.5 - a.lunge * 0.5 - jaw * 0.22 - down * 0.85 + nod * 0.5 - a.fly * 0.2, yaw * 0.6 + sh, a.dead * 0.3 + a.yawn * 0.2 * (t * 2.0).sin() + a.scratch * 0.4, r * 1.4);
        self.ease(dt, "jaw", 0.04 + jaw * 0.75, 0., 0., 14.0);
        for i in 0..8 {
            let q = i as f32;
            let x = if i < 2 { 0.12 } else { -0.045 } + a.fly * 0.03 + down * if i < 2 { -0.1 } else { 0.05 };
            let y = (t * if a.stalk > 0.0 { 3.4 } else { 1.1 } - q * 0.55).sin() * (0.06 + 0.02 * q) * (1.0 + a.stalk * 0.8) * (1.0 - down * 0.7) + a.tail * 0.32 + down * 0.26;
            self.ease(dt, &format!("t{i}"), x, y, 0., if a.tail != 0.0 { 11.0 } else { 5.0 });
        }
        for (id, p) in [("FR", 0.0), ("BL", 0.4), ("FL", PI), ("BR", PI + 0.4)] {
            let (f, side) = (id.starts_with('F'), if id.ends_with('L') { 1.0f32 } else { -1.0 });
            let (s, l) = ((ph + p).sin() * 0.5 * m, (ph + p).cos().max(0.0) * 0.6 * m);
            let cl = if f && a.claw != 0.0 && (a.claw > 0.0) == (side > 0.0) { a.claw.abs() } else { 0.0 };
            let itch = if !f && side > 0.0 { a.scratch } else { 0.0 };
            let g = |x: f32, y: f32| if f { x } else { y };
            self.ease(dt, id, s - l * 0.3 + g(a.rear * -0.7, a.rear * 0.7) + crouch * g(-0.35, -0.55) + a.fly * g(0.7, 1.1) - down * 0.9 - cl * 1.5 - itch * (1.5 + (t * 19.0).sin() * 0.35), 0., side * (down * 0.4 + cl * 0.5), 12.0);
            self.ease(dt, &format!("{id}2"), g(-l, l) * 0.9 + g(a.rear * -0.5, 0.0) + crouch * g(0.7, 0.8) + a.fly * g(-0.6, 0.5) + down * g(1.5, 1.7) + cl * 0.4 + itch * 1.3, 0., 0., 12.0);
            self.ease(dt, &format!("{id}3"), -s * 0.4 + a.rear * 0.3 - crouch * 0.3 + a.fly * 0.6 - down * 0.6, 0., 0., 12.0);
        }
        self.heat = damp(self.heat, a.throat, 6.0, dt);
        for (n, k, w) in [("gl", 1.0, 30.0), ("gl2", 0.9, 23.0)] {
            if let Some(b) = self.model.bone(n) {
                self.size[b] = Vec3::ONE * (self.heat * (k + (t * w).sin() * 0.08)).max(0.01);
            }
        }
        let (beat, late, late2) = (self.flap.sin(), (self.flap - 0.9).sin(), (self.flap - 1.5).sin());
        let wr = if a.flap > 0.0 { 22.0 } else { 6.0 };
        for (w, s) in [("L", 1.0f32), ("R", -1.0)] {
            let (o, idle) = (1.0 - a.fold, (t * 1.2 + s).sin() * 0.03);
            let slam = if a.wingslam > 0.0 { 1.05 } else { a.wingslam * 1.25 };
            self.ease(dt, &format!("w1{w}"), o * -0.05, s * a.fold * 1.12, s * (a.fold * 0.5 + o * (0.18 + a.rear * 0.2) + a.flap * beat * 0.72 + idle - a.dead * 0.3 + a.stretch * (0.55 + (t * 2.2).sin() * 0.08) + slam), wr);
            self.ease(dt, &format!("w2{w}"), 0., s * (a.fold * -2.35 + a.dive * 0.5), s * (a.fold * -0.25 + a.flap * late * 0.4), wr);
            for i in 0..3 {
                self.ease(dt, &format!("f{i}{w}"), 0., s * (a.fold * [2.55, 2.0, 1.45][i] + a.dive * [0.8, 0.5, 0.2][i]), s * (a.fold * -0.12 + a.flap * late2 * 0.24 + idle), wr);
                self.ease(dt, &format!("g{i}{w}"), 0., s * a.fold * 0.15, s * (a.flap * late2 * 0.22 - 0.06), wr);
            }
        }
        self.place(root * Mat4::trs(Vec3::ZERO, Quat::ID, Vec3::ONE * self.scale));
    }
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>, centre: Vec3, flash: [f32; 4]) {
        let radius = (self.height()*1.6).max(3.);
        if !s.sees(centre,radius) { return; }
        let mesh = self.mesh.get_or_init(|| self.model.skinned(self.colour));
        let bones = match &self.model.rig {
            Some(r) => self.m.iter().zip(&r.inv).map(|(m, i)| *m * *i).collect(),
            None => self.m.iter().zip(&self.model.world).map(|(m, w)| *m * Mat4::at(-*w)).collect(),
        };
        let reach = [12., 18., 26., 40.][s.graphics.people.min(3) as usize];
        let far = (s.focus - centre).len() > reach * self.scale.max(1.0) + self.height() * 4.0;
        s.figures.push(Figure { contact: [[0.;4];4], eyes: [0.;4], gaze: [0.;2], speech: None, only: None, shadow_mesh: Some(&mesh[1]), mesh: &mesh[far as usize], bones, face: None, mood: [1.0, 1.0, 0.0, 0.0], flash, centre, radius });
    }
}
