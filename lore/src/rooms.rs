//! Shops to let and what stands in them, as it is written down and read again.

pub use crate::furniture::*;

/// One piece in a room, in the room's own measure.
#[derive(Clone, PartialEq, Debug)]
pub struct Piece {
    pub k: usize,
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub y: f32,
    pub w: usize,
    pub c: usize,
}
impl Piece {
    pub fn def(&self) -> &'static Furniture {
        &FURNITURE[self.k]
    }
}
pub fn furniture(id: &str) -> Option<usize> {
    FURNITURE.iter().position(|f| f.id == id)
}
pub fn write_items(l: &[Piece]) -> String {
    l.iter().map(|p| format!("{},{:.3},{:.3},{:.4},{:.3},{},{}", p.def().id, p.x, p.z, p.r, p.y, p.w, p.c)).collect::<Vec<_>>().join(";")
}
pub fn read_items(t: &str) -> Vec<Piece> {
    let one = |t: &str| {
        let p: Vec<&str> = t.split(',').collect();
        let n = |i: usize| p.get(i).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite());
        Some(Piece { k: furniture(p[0])?, x: n(1)?, z: n(2)?, r: n(3)?, y: n(4)?, w: (n(5)? as usize).min(WOODS.len() - 1), c: (n(6)? as usize).min(CLOTHS.len() - 1) })
    };
    t.split(';').filter_map(one).collect()
}
impl Lot {
    pub fn at(&self, x: f32, z: f32) -> (f32, f32) {
        let (s, c) = self.ry.sin_cos();
        (self.x + x * c + z * s, self.z - x * s + z * c)
    }
    pub fn local(&self, x: f32, z: f32) -> (f32, f32) {
        let (s, c) = self.ry.sin_cos();
        let (u, w) = (x - self.x, z - self.z);
        (u * c - w * s, u * s + w * c)
    }
    pub fn ground(&self) -> f32 {
        self.y + if self.hall { 0.1 } else { 0.17 }
    }
    pub fn ceiling(&self) -> f32 {
        if self.hall { 4.35 } else { 3.62 }
    }
    pub fn has(&self, x: f32, z: f32, m: f32) -> bool {
        let (u, w) = self.local(x, z);
        u.abs() < self.a + m && w.abs() < self.b + m
    }
}
