//! Clay for creatures: lumps on bones that melt together into one skin.
//!
//! Every lump belongs to a bone. Where lumps meet, the skin follows both bones a little, so
//! nothing comes apart when the creature moves. The work is done by threads while the world loads.

use super::body::pack_weights;
use ink::sculpt::*;
use ink::*;
use std::sync::{Arc, Condvar, Mutex};

/// More bones than any creature has.
const BONES: usize = 64;
/// A colour: one of the creature's own rows (which differ between kinds of the same creature), or fixed.
#[derive(Clone, Copy)]
pub struct Dye {
    pub a: u16,
    pub b: u16,
    pub t: f32,
    pub lit: f32,
    pub own: Option<Rgb>,
}
pub fn row(r: u16) -> Dye {
    Dye { a: r, b: r, t: 0.0, lit: 1.0, own: None }
}
pub fn flat(c: u32) -> Dye {
    Dye { a: 0, b: 0, t: 0.0, lit: 1.0, own: Some(hex(c)) }
}
impl Dye {
    /// Blends towards another row.
    pub fn to(mut self, r: u16, t: f32) -> Dye {
        (self.b, self.t) = (r, t.clamp(0.0, 1.0));
        self
    }
    pub fn lit(mut self, k: f32) -> Dye {
        self.lit *= k;
        self
    }
    pub fn rgb(&self, row: impl Fn(u16) -> Rgb) -> Rgb {
        self.own.unwrap_or_else(|| row(self.a).mix(row(self.b), self.t)).lit(self.lit)
    }
}
/// A place on the skin, for whoever paints it.
#[derive(Clone, Copy)]
pub struct Spot {
    pub p: Vec3,
    pub n: Vec3,
    pub bone: usize,
    /// How open it lies: 1 on a flat side, less in a fold.
    pub open: f32,
}
type Field = Box<dyn Fn(Vec3) -> f32 + Send + Sync>;
struct Lump {
    f: Field,
    mid: Vec3,
    reach: f32,
    bone: usize,
    soft: f32,
    add: bool,
}
pub type Painter = Box<dyn Fn(&Spot) -> Dye + Send + Sync>;
/// One skin of one material.
pub struct Clay {
    lumps: Vec<Lump>,
    pub step: f32,
    pub mat: u8,
    pub paint: Painter,
    /// Small bumps on everything, such as bark or rock.
    pub grain: Option<Field>,
    /// How far the skin is shared between bones, in metres.
    pub blend: f32,
    /// Where strands or scales lie: across and along, in metres.
    pub weave: Option<Box<dyn Fn(&Spot) -> [f32; 2] + Send + Sync>>,
}
pub fn clay(step: f32, mat: u8, paint: impl Fn(&Spot) -> Dye + Send + Sync + 'static) -> Clay {
    Clay { lumps: Vec::new(), step, mat, paint: Box::new(paint), grain: None, blend: step * 3.0, weave: None }
}
impl Clay {
    pub fn lump(&mut self, bone: usize, mid: Vec3, reach: f32, soft: f32, f: impl Fn(Vec3) -> f32 + Send + Sync + 'static) -> &mut Self {
        self.lumps.push(Lump { f: Box::new(f), mid, reach, bone, soft: soft.max(1e-4), add: true });
        self
    }
    pub fn rod(&mut self, bone: usize, a: Vec3, b: Vec3, r0: f32, r1: f32, soft: f32) -> &mut Self {
        let r = rod(a, b, r0, r1);
        self.lump(bone, (a + b) * 0.5, (a - b).len() * 0.5 + r0.max(r1), soft, move |p| r.dist(p))
    }
    pub fn egg(&mut self, bone: usize, c: Vec3, r: Vec3, soft: f32) -> &mut Self {
        self.lump(bone, c, r.x.max(r.y).max(r.z), soft, move |p| egg(p, c, r))
    }
    /// An egg that leans.
    pub fn lean(&mut self, bone: usize, c: Vec3, r: Vec3, q: Quat, soft: f32) -> &mut Self {
        let i = q.inv();
        self.lump(bone, c, r.x.max(r.y).max(r.z), soft, move |p| egg(i.rot(p - c), Vec3::ZERO, r))
    }
    /// A limb through several points with a radius at each, on one bone.
    pub fn limb(&mut self, bone: usize, pts: &[(Vec3, f32)], soft: f32) -> &mut Self {
        for w in pts.windows(2) {
            self.rod(bone, w[0].0, w[1].0, w[0].1, w[1].1, soft);
        }
        self
    }
    /// A pointed lock, horn or claw that bends: from a point along a direction, towards another.
    pub fn horn(&mut self, bone: usize, a: Vec3, d: Vec3, bend: Vec3, len: f32, r: f32, soft: f32) -> &mut Self {
        let n = 5;
        let mut p = a;
        let mut d = d.norm();
        for i in 0..n {
            let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let q = p + d * (len / n as f32);
            let w = |t: f32| r * (1.0 - t).powf(0.8) + r * 0.04;
            self.rod(bone, p, q, w(t0), w(t1), if i == 0 { soft } else { soft.min(r * 0.5) });
            p = q;
            d = (d + bend * (1.0 / n as f32)).norm();
        }
        self
    }
    /// Takes away instead.
    pub fn hollow(&mut self, mid: Vec3, reach: f32, soft: f32, f: impl Fn(Vec3) -> f32 + Send + Sync + 'static) -> &mut Self {
        self.lumps.push(Lump { f: Box::new(f), mid, reach, bone: usize::MAX, soft: soft.max(1e-4), add: false });
        self
    }
    fn blend_all<'a>(&'a self, l: impl Iterator<Item = &'a Lump>, p: Vec3) -> f32 {
        let mut o = 1e3f32;
        for l in l {
            let far = (p - l.mid).len() - l.reach;
            if l.add {
                if far <= o + l.soft {
                    o = melt(o, (l.f)(p), l.soft);
                }
            } else if far < l.soft + self.step * 2.0 {
                o = cut(o, -(l.f)(p), l.soft);
            }
        }
        match &self.grain {
            Some(g) if o.abs() < self.step * 6.0 => o + g(p),
            _ => o,
        }
    }
    /// The whole shape, slowly. For finding places on it before it is baked.
    pub fn dist(&self, p: Vec3) -> f32 {
        self.blend_all(self.lumps.iter(), p)
    }
    /// From far away towards a point, to where the skin is.
    pub fn touch(&self, from: Vec3, to: Vec3) -> Vec3 {
        let d = (to - from).norm();
        let mut p = from;
        for _ in 0..60 {
            p += d * self.dist(p).max(0.0) * 0.8;
        }
        p
    }
    fn bake(&self, coarse: f32, part: u8) -> Skin {
        let (mut lo, mut hi) = (Vec3::ONE * 1e9, Vec3::ONE * -1e9);
        for l in self.lumps.iter().filter(|l| l.add) {
            lo = lo.min(l.mid - Vec3::ONE * l.reach);
            hi = hi.max(l.mid + Vec3::ONE * l.reach);
        }
        let step = self.step * coarse;
        let pad = Vec3::ONE * step * 3.0;
        let (lo, hi) = (lo - pad, hi + pad);
        // space is divided into boxes that know which lumps are near them
        let soft = self.lumps.iter().map(|l| l.soft).fold(0.0, f32::max);
        let near = soft + self.step * 5.0;
        let size = (step * 9.0).max((hi - lo).len() / 90.0);
        let n = (hi - lo) * (1.0 / size);
        let n = [n.x as usize + 1, n.y as usize + 1, n.z as usize + 1];
        let half = size * 0.8661;
        let mut boxes: Vec<Vec<u16>> = vec![Vec::new(); n[0] * n[1] * n[2]];
        let mut free: Vec<f32> = vec![1e3; boxes.len()];
        for (b, (list, free)) in boxes.iter_mut().zip(&mut free).enumerate() {
            let c = lo + v3((b % n[0]) as f32 + 0.5, (b / n[0] % n[1]) as f32 + 0.5, (b / n[0] / n[1]) as f32 + 0.5) * size;
            for (i, l) in self.lumps.iter().enumerate() {
                let d = (c - l.mid).len() - l.reach - half;
                if l.add {
                    *free = free.min(d);
                }
                if d < near {
                    list.push(i as u16);
                }
            }
        }
        let find = |p: Vec3| {
            let q = (p - lo) * (1.0 / size);
            let k = |v: f32, n: usize| (v.max(0.0) as usize).min(n - 1);
            k(q.x, n[0]) + n[0] * (k(q.y, n[1]) + n[1] * k(q.z, n[2]))
        };
        let dist = |p: Vec3| {
            let b = find(p);
            if free[b] > near { free[b] } else { self.blend_all(boxes[b].iter().map(|i| &self.lumps[*i as usize]), p).min(near.max(free[b])) }
        };
        let s = carve(dist, lo, hi, step);
        let mut o = Skin { mat: self.mat, part, idx: s.idx, pos: s.pos, normal: s.normal, ..Default::default() };
        let mut d: Vec<(usize, f32)> = Vec::new();
        for i in 0..o.pos.len() {
            let (p, n) = (o.pos[i], o.normal[i]);
            // everyone near has a say, the nearest the most
            d.clear();
            d.extend(boxes[find(p)].iter().map(|i| &self.lumps[*i as usize]).filter(|l| l.add && (p - l.mid).len() - l.reach < self.blend * 4.0).map(|l| (l.bone, (l.f)(p))));
            let least = d.iter().fold(f32::MAX, |m, k| m.min(k.1));
            let mut w = [0f32; BONES];
            for &(b, d) in &d {
                w[b] = w[b].max((-(d - least) / self.blend).exp());
            }
            let bone = (0..BONES).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap();
            let (b, v) = pack_weights(&w);
            let e = self.step * 3.2;
            let spot = Spot { p, n, bone, open: (dist(p + n * e) / e).clamp(0.0, 1.0) };
            o.bones.push(b);
            o.weights.push(v);
            o.dye.push((self.paint)(&spot).lit(1.0 - 0.42 * (0.94 - spot.open).clamp(0.0, 0.8)));
            o.uv.push(self.weave.as_ref().map_or([-9.0; 2], |f| f(&spot)));
        }
        o
    }
}
#[derive(Default)]
pub struct Skin {
    pub pos: Vec<Vec3>,
    pub normal: Vec<Vec3>,
    pub bones: Vec<[u8; 4]>,
    pub weights: Vec<[u8; 4]>,
    pub dye: Vec<Dye>,
    pub uv: Vec<[f32; 2]>,
    pub idx: Vec<u32>,
    pub mat: u8,
    pub part: u8,
}
/// The skins of one creature up close and far away, ready sooner or later.
pub struct Oven {
    done: Mutex<Option<Arc<[Vec<Skin>; 2]>>>,
    bell: Condvar,
}
impl Oven {
    pub fn take(&self) -> Arc<[Vec<Skin>; 2]> {
        let mut g = self.done.lock().unwrap();
        while g.is_none() {
            g = self.bell.wait(g).unwrap();
        }
        g.clone().unwrap()
    }
}
type Job = (Arc<Oven>, Vec<Clay>);
/// Bakes everything on threads of its own and returns at once.
pub fn bake(l: Vec<Vec<Clay>>) -> Vec<Arc<Oven>> {
    let ovens: Vec<Arc<Oven>> = l.iter().map(|_| Arc::new(Oven { done: Mutex::new(None), bell: Condvar::new() })).collect();
    let jobs: Vec<Job> = ovens.iter().cloned().zip(l).rev().collect();
    let jobs = Arc::new(Mutex::new(jobs));
    let n = std::thread::available_parallelism().map_or(2, |n| n.get()).saturating_sub(1).clamp(1, 3);
    for _ in 0..n {
        let jobs = jobs.clone();
        std::thread::spawn(move || {
            while let Some((oven, clay)) = { let j = jobs.lock().unwrap().pop(); j } {
                let clay = if ink::gl::is_blind() { &clay[..0] } else { &clay[..] };
                let make = |k: f32| clay.iter().enumerate().map(|(i, c)| c.bake(k, ((i * 41 + 7) & 127) as u8)).collect::<Vec<_>>();
                let t = std::time::Instant::now();
                let s = Arc::new([make(0.88), make(2.5)]);
                if std::env::var("COUNT").is_ok() {
                    eprintln!("baked in {:?}", t.elapsed());
                }
                *oven.done.lock().unwrap() = Some(s);
                oven.bell.notify_all();
            }
        });
    }
    ovens
}
