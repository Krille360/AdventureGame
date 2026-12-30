//! What one knows of the world. The great map starts as blank paper and fills in where one has been: a little around
//! one's feet, more from high ground, a good piece around every waystone. The Guild sells copies of the road maps.

use super::*;
use crate::world::data::SEATS;
use ink::noise;

/// Squares to a side. Each is about forty metres.
const SIDE: usize = 204;
const CELL: f32 = SIZE as f32 / SIDE as f32;
/// Points to a side of the paper that lies over what is unknown.
pub const SHEET: usize = 480;

pub struct Chart {
    known: Vec<bool>,
    /// Goes up whenever something new is drawn in.
    pub age: u32,
    last: Vec3,
}
impl Chart {
    pub fn read(t: &str) -> Chart {
        let mut known = vec![false; SIDE * SIDE];
        // Old charts had 96 cells at the same metres per cell, centred at (0,0).
        let old = match t.len() { 2304 => 96, 5184 => 144, _ => SIDE };
        let margin = (SIDE-old)/2;
        for (i, c) in t.chars().enumerate() {
            let v = c.to_digit(16).unwrap_or(0);
            for k in 0..4 {
                let j = i * 4 + k;
                let index = (j / old + margin) * SIDE + j % old + margin;
                if let Some(q) = known.get_mut(index) {
                    *q = v >> k & 1 == 1;
                }
            }
        }
        Chart { known, age: 1, last: Vec3::ONE * 1e9 }
    }
    pub fn text(&self) -> String {
        self.known.chunks(4).map(|c| char::from_digit(c.iter().enumerate().map(|(k, q)| (*q as u32) << k).sum(), 16).unwrap_or('0')).collect()
    }
    fn cell(v: f32) -> i32 {
        ((v + SIZE as f32 * 0.5) / CELL).floor() as i32
    }
    pub fn knows(&self, x: f32, z: f32) -> bool {
        let (i, j) = (Self::cell(x), Self::cell(z));
        (0..SIDE as i32).contains(&i) && (0..SIDE as i32).contains(&j) && self.known[j as usize * SIDE + i as usize]
    }
    /// Draws in everything around a point. Tells whether any of it was new.
    pub fn reveal(&mut self, x: f32, z: f32, r: f32) -> bool {
        let mut new = false;
        for j in Self::cell(z - r).max(0)..=Self::cell(z + r).min(SIDE as i32 - 1) {
            for i in Self::cell(x - r).max(0)..=Self::cell(x + r).min(SIDE as i32 - 1) {
                let mid = |k: i32| (k as f32 + 0.5) * CELL - SIZE as f32 * 0.5;
                let q = &mut self.known[j as usize * SIDE + i as usize];
                if !*q && (mid(i) - x).hypot(mid(j) - z) < r + CELL * 0.35 {
                    *q = true;
                    new = true;
                }
            }
        }
        self.age += new as u32;
        new
    }
    /// The blank paper with holes in it, seen from the squares.
    pub fn paper(&self) -> Vec<u8> {
        let at = |i: i32, j: i32| self.known[j.clamp(0, SIDE as i32 - 1) as usize * SIDE + i.clamp(0, SIDE as i32 - 1) as usize] as u32 as f32;
        let mut px = vec![0u8; SHEET * SHEET * 4];
        for v in 0..SHEET {
            for u in 0..SHEET {
                let (x, y) = ((u as f32 + 0.5) / SHEET as f32 * SIDE as f32 - 0.5, (v as f32 + 0.5) / SHEET as f32 * SIDE as f32 - 0.5);
                let (i, j) = (x.floor(), y.floor());
                let (a, b) = (x - i, y - j);
                let (i, j) = (i as i32, j as i32);
                let k = lerp(lerp(at(i, j), at(i + 1, j), a), lerp(at(i, j + 1), at(i + 1, j + 1), a), b);
                let n = |s: f64, o: f64| noise(u as f64 * s + o, v as f64 * s) as f32;
                // ink runs a little way into the paper
                let edge = k + (n(0.16, 3.0) - 0.5) * 0.34;
                let shown = ease(0.36, 0.60, edge);
                let rim = (1.0 - ((edge - 0.40) / 0.14).abs()).clamp(0.0, 1.0);
                let tone = 0.93 + 0.10 * n(0.035, 40.0) + 0.05 * n(0.4, 80.0);
                let c = hex(0xd9c8a4).lit(tone).mix(hex(0x7d6040), rim * 0.55);
                let o = (v * SHEET + u) * 4;
                px[o..o + 4].copy_from_slice(&[c.0, c.1, c.2, ((1.0 - shown) * 255.0) as u8]);
            }
        }
        px
    }
}
/// The road to a town, as the Guild draws it: the name, where it is, and what the copy costs.
pub fn road_maps() -> impl Iterator<Item = (usize, &'static str, f32, f32, u32)> {
    SEATS.iter().enumerate().map(|(i, c)| {
        let far = (c.x as f32).hypot(c.z as f32);
        (i, c.name, c.x as f32, c.z as f32, ((far * 0.16 / 10.0).round() * 10.0) as u32)
    })
}
impl Play {
    /// Draws in what one sees from here.
    pub fn charting(&mut self) {
        let p = self.men[0].pos;
        if p.x > DEPTH || self.deep.is_some() || (p - self.chart.last).flat() < 9.0 {
            return;
        }
        self.chart.last = p;
        for (i, f) in super::people::PEOPLE.iter().enumerate() {
            if !f.shop.is_empty() && (p.x - f.x).hypot(p.z - f.z) < 22.0 && masons::here(&self.s, i) {
                let key = format!("visited.{i}");
                if !self.s.on(&key) { self.s.set(&key, 1.0); }
            }
        }
        let view = (112.0 - 34.0 * self.night) * (1.0 - 0.25 * self.sky.rain.min(1.0)) + ((p.y - 8.0).max(0.0) * 1.9).min(150.0);
        self.chart.reveal(p.x, p.z, view);
        if let Some(b) = self.buddy.and_then(|id| self.men.iter().find(|m| m.id == id)).map(|b| b.pos) {
            self.chart.reveal(b.x, b.z, view);
        }
    }
    /// The map as it was saved. Heroes from before there was one know the land around the waystones they have woken.
    pub fn open_chart(&mut self) {
        self.chart = Chart::read(self.s.word("charted"));
        if self.s.word("charted").is_empty() {
            for (i, w) in SHRINES.iter().enumerate() {
                if self.s.on(&format!("found.{i}")) {
                    self.chart.reveal(w.1 + 3.0, w.2, if i == 0 { 110.0 } else { 240.0 });
                }
            }
        }
    }
    pub fn buy_map(&mut self, i: usize) {
        let Some((_, name, x, z, price)) = road_maps().nth(i) else { return };
        self.s.why(format!("own roadmap.{i}"));
        if !self.pay(price) {
            return;
        }
        let far = x.hypot(z);
        let n = (far / 30.0).ceil() as usize;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            self.chart.reveal(x * t, z * t, 85.0);
        }
        self.chart.reveal(x, z, 230.0);
        self.s.set(&format!("roadmap.{i}"), 1.0);
        self.snd("quest", None, 1.0);
        self.tell(format!("The road to {name} is on your map."));
        self.store();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_charts_are_still_centred_on_lightholm() {
        for side in [96,144] {
            let mut old = "0".repeat(side * side / 4);
            let centre = (side/2 * side + side/2) / 4;
            old.replace_range(centre..centre+1, "1");
            let chart = Chart::read(&old);
            assert!(chart.knows(1., 1.));
            assert!(!chart.knows(-1., 1.));
            assert!(Chart::read(&chart.text()).knows(1., 1.));
        }
    }
    #[test]
    fn the_map_is_blank_until_one_walks() {
        let mut c = Chart::read("");
        assert!(!c.knows(0.0, 0.0));
        assert!(c.reveal(0.0, 0.0, 110.0));
        assert!(c.knows(40.0, -60.0) && !c.knows(400.0, 0.0));
        assert!(!c.reveal(0.0, 0.0, 110.0), "nothing new the second time");
        let again = Chart::read(&c.text());
        assert!(again.knows(40.0, -60.0) && !again.knows(400.0, 0.0));
        assert_eq!(again.text(), c.text());
        // beyond the edge there is nothing to know
        assert!(!c.knows(99999.0, 0.0));
    }
}
