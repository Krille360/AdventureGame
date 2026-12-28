//! Transfer the Blender panels onto each customer's lining. Rows run from
//! hem to collar. Both sides share centre-front and centre-back samples.
use super::{body::Body, cloth::Kind, figure::Garment, outfit::Outfit, person::Look};
use ink::*;

const U: usize = 48;
const V: usize = 32;
const SIZE: usize = 4 + 4 * (U + 1) * (V + 1);
const FILE: &[u8; 134 * SIZE] = include_bytes!("../../../art/wardrobe.mesh");

#[derive(Clone, Copy)]
pub(super) struct Pattern(pub(super) usize);
pub(super) const HAT: Pattern = Pattern(125);
pub(super) const CAPE: Pattern = Pattern(119);
pub(super) const SCARF: Pattern = Pattern(122);
pub(super) const TOP: Pattern = Pattern(12);
pub(super) const BOTTOM: Pattern = Pattern(55);
pub(super) const LEGS: Pattern = Pattern(71);
pub(super) const SHOE: Pattern = Pattern(79);
pub(super) const JACKET: Pattern = Pattern(93);
pub(super) const BRA: Pattern = Pattern(97);
pub(super) const BRIEF: Pattern = Pattern(108);

pub(super) struct Stitch {
    pub relief: f32,
    pub hem: f32,
    thread: f32,
    shade: f32,
    accent: Rgb,
}
impl Stitch {
    pub fn dye(&self, c: Rgb, strength: f32) -> Rgb {
        c.lit(1. - 0.42 * self.shade * strength)
            .mix(self.accent, self.thread * strength)
    }
}
impl Pattern {
    pub fn item(self, id: u8) -> Self {
        if self.0 == 93 && (4..=7).contains(&id) { return Self(126 + id as usize); }
        if self.0 == 79 && (14..=17).contains(&id) { return Self(112 + id as usize); }
        let count = match self.0 {
            12 => 43,
            55 => 16,
            71 => 8,
            79 => 14,
            93 => 4,
            97 | 108 => 11,
            119 | 122 => 3,
            _ => 1,
        };
        Self(
            self.0
                + if (id as usize) < count {
                    id as usize
                } else {
                    0
                },
        )
    }
    pub fn set(self, garments: &mut [Garment]) {
        for (i, g) in garments.iter_mut().enumerate() {
            g.layer = i as u8;
            g.pattern = Some(self);
        }
    }
    pub fn suit(o: Outfit) -> Self {
        Self((o as usize).min(11))
    }
    pub fn hanging(l: &Look, kind: Kind) -> Self {
        let w = l.wear;
        match kind {
            Kind::Cape => CAPE.item(w.cape_cut),
            Kind::Scarf => SCARF.item(w.scarf_cut),
            Kind::Skirt if w.chosen && w.own == 2 => BOTTOM.item(w.bottom),
            Kind::Skirt => Self::suit(if w.chosen && w.own == 1 {
                Outfit::Regalia
            } else {
                l.outfit
            }),
        }
    }
    pub fn sample(self, u: f32, v: f32) -> Stitch {
        let data = &FILE[self.0 * SIZE..][..SIZE];
        let (x, y) = (u.clamp(0., 1.) * U as f32, v.clamp(0., 1.) * V as f32);
        let (i, j) = ((x as usize).min(U - 1), (y as usize).min(V - 1));
        let offset = 4 + 4 * (i + j * (U + 1));
        let value = |channel: usize| {
            let at = |q: usize| {
                let b = data[offset + q * 4 + channel];
                if channel < 2 {
                    b as i8 as f32
                } else {
                    b as f32
                }
            };
            let row = |q| lerp(at(q), at(q + 1), x - i as f32);
            lerp(row(0), row(U + 1), y - j as f32)
        };
        Stitch {
            relief: value(0) / 40000.,
            hem: value(1) / 4000.,
            thread: value(2) / 255.,
            shade: value(3) / 255.,
            accent: hex(u32::from_le_bytes(data[..4].try_into().unwrap())),
        }
    }
    pub fn fitted(self, b: &Body, p: Vec3, lo: f32, hi: f32) -> Stitch {
        let x = if p.y < b.at.hip.y - 0.09 {
            p.x.abs() - b.foot_x()
        } else {
            p.x.abs()
        };
        self.sample(x.atan2(p.z).abs() / PI, (p.y - lo) / (hi - lo).max(0.001))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        figure::cloth_piece,
        outfit,
        person::{Wear, BASE},
    };
    use super::*;
    fn look(key: usize) -> Look {
        use Outfit::*;
        let mut l = Look::default();
        l.build.female = !matches!(key, 43..=45 | 54 | 69 | 70 | 89 | 90);
        let mut w = Wear {
            chosen: true,
            own: 2,
            top: BASE,
            bottom: BASE,
            legs: 0,
            shoes: 5,
            ..Wear::default()
        };
        match key {
            0..=11 => {
                w = Wear::default();
                l.outfit = [
                    Traveller, Knight, Mage, Ranger, Gown, Villager, Smith, Guard, Raider, Miss,
                    Coat, Regalia,
                ][key];
            }
            12..=54 => w.top = (key - 12) as u8,
            55..=70 => w.bottom = (key - 55) as u8,
            72..=78 => w.legs = (key - 71) as u8,
            126..=129 => w.shoes = (key - 112) as u8,
            79..=92 => w.shoes = (key - 79) as u8,
            130..=133 => w.jacket = (key - 126) as u8,
            94..=96 => w.jacket = (key - 93) as u8,
            97..=107 => {
                w.bra = true;
                w.lingerie[0] = (key - 97) as u8;
            }
            108..=118 => {
                w.briefs = true;
                w.lingerie[1] = (key - 108) as u8;
            }
            119..=121 => {
                w.cape = Some(l.main);
                w.cape_cut = (key - 119) as u8;
            }
            122..=124 => {
                w.scarf = Some(l.main);
                w.scarf_cut = (key - 122) as u8;
            }
            _ => unreachable!(),
        }
        l.wear = w;
        l
    }
    fn slots() -> impl Iterator<Item = usize> {
        (0..125).chain(126..134).filter(|k| !matches!(k, 71 | 84 | 93))
    }
    #[test]
    fn wardrobe_coverage() {
        for key in slots().chain([125]) {
            let pattern = Pattern(key);
            assert!(
                (0..=U).any(|x| pattern.sample(x as f32 / U as f32, 0.06).thread > 0.1),
                "empty {key}"
            );
            if key == 125 {
                continue;
            }
            let l = look(key);
            let d = outfit::dress(&Body::new(l.build), &l);
            assert!(
                d.wear.iter().any(|g| g.pattern.map(|p| p.0) == Some(key)) || !d.drapes.is_empty(),
                "missing {key}"
            );
        }
        let mut l = look(97);
        l.wear.bra = false;
        assert!(outfit::dress_only(&Body::new(l.build), &l).is_empty());
    }
    #[test]
    fn cut_follows_both_body_types_after_remeshing() {
        use super::super::fitting;
        for female in [true, false] {
            for k in [12, 53, 66, 87, 94] {
                let mut l = look(k);
                l.build.female = female;
                l.build.wide = if female { 0. } else { 1. };
                let b = Body::new(l.build);
                let pieces = outfit::dress_only(&b, &l);
                let g = pieces
                    .iter()
                    .find(|g| g.pattern.map(|p| p.0) == Some(k) && !g.trim)
                    .unwrap();
                let mut mesh = ink::sculpt::carve(
                    |p| cloth_piece(&b, g, p),
                    v3(-0.74, -0.03, -0.30),
                    v3(0.74, b.at.neck + 0.12, 0.34),
                    0.015,
                );
                let before = mesh.pos.clone();
                fitting::transfer(g, &mut mesh);
                let mut moved = 0;
                for ((p, q), n) in mesh.pos.iter().zip(&before).zip(&mesh.normal) {
                    let delta = *p - *q;
                    assert!(delta.len() < 0.006 && delta.dot(*n) > -0.00001);
                    moved += usize::from(delta.len() > 0.00001);
                }
                assert!(moved > 0, "{k} {female}");
            }
        }
    }
    // Export reference linings only on explicit request. No Blender dependency in the game.
    #[test]
    #[ignore]
    fn export_linings() {
        let Ok(dir) = std::env::var("ELDORIA_LININGS") else {
            return;
        };
        std::fs::create_dir_all(&dir).unwrap();
        std::thread::scope(|s| {
            for lane in 0..10 {
                let dir = &dir;
                s.spawn(move || {
                    for key in slots().filter(|k| k % 10 == lane) {
                        let l = look(key);
                        let b = Body::new(l.build);
                        let mut cloth = vec![];
                        let wear = outfit::make(&b, &l, &mut |f| cloth.push(f()));
                        let mut points = vec![];
                        let mut indices = vec![];
                        let mut layers = String::new();
                        for g in wear.iter().filter(|g| g.pattern.map(|p| p.0) == Some(key)) {
                            layers.push_str(&format!(
                                "{} {} {} {} 0 0 0\n",
                                points.len(),
                                g.layer,
                                g.mat,
                                g.trim as u8
                            ));
                            let step = if key >= 97 {
                                0.009
                            } else if g.trim {
                                0.012
                            } else {
                                0.016
                            };
                            let mesh = ink::sculpt::carve(
                                |p| cloth_piece(&b, g, p),
                                v3(-0.74, -0.03, -0.30),
                                v3(0.74, b.at.neck + 0.12, 0.34),
                                step,
                            );
                            let (lo, hi) = mesh
                                .pos
                                .iter()
                                .fold((f32::MAX, f32::MIN), |(a, z), p| (a.min(p.y), z.max(p.y)));
                            let start = points.len() as u32;
                            indices.extend(mesh.idx.iter().map(|j| j + start));
                            for p in mesh.pos {
                                let x = if p.y < b.at.hip.y - 0.09 {
                                    p.x.abs() - b.foot_x()
                                } else {
                                    p.x.abs()
                                };
                                points.push([
                                    p.x,
                                    -p.z,
                                    p.y,
                                    x.atan2(p.z).abs() / PI,
                                    (p.y - lo) / (hi - lo).max(0.001),
                                ]);
                            }
                        }
                        for d in cloth {
                            if key < 12 && d.kind != Kind::Skirt {
                                continue;
                            }
                            let (rest, cols, closed) = d.template();
                            layers.push_str(&format!(
                                "{} {} 0 0 {} {} {}\n",
                                points.len(),
                                d.part,
                                cols,
                                closed as u8,
                                if d.kind == Kind::Skirt {
                                    b.at.hip.y
                                } else {
                                    b.at.chest
                                }
                            ));
                            let span = if closed { cols } else { cols - 1 };
                            let start = points.len() as u32;
                            for (j, p) in rest.iter().enumerate() {
                                let c = j % cols;
                                points.push([
                                    p.x,
                                    -p.z,
                                    p.y + if d.kind == Kind::Skirt {
                                        b.at.hip.y
                                    } else {
                                        b.at.chest
                                    },
                                    (2. * c as f32 / span as f32 - 1.).abs(),
                                    1. - (j / cols) as f32 / (rest.len() / cols - 1) as f32,
                                ]);
                                if j >= cols && c < span {
                                    let a = start + j as u32;
                                    let z = start + (j - c + (c + 1) % cols) as u32;
                                    let n = cols as u32;
                                    indices.extend([a, z, z - n, a, z - n, a - n]);
                                }
                            }
                        }
                        assert!(!indices.is_empty(), "blank {key}");
                        std::fs::write(format!("{dir}/{key}.layers"), layers).unwrap();
                        let mut data = (points.len() as u32).to_le_bytes().to_vec();
                        for f in points.into_iter().flatten() {
                            data.extend(f.to_le_bytes());
                        }
                        for j in indices {
                            data.extend(j.to_le_bytes());
                        }
                        std::fs::write(format!("{dir}/{key}.bin"), data).unwrap();
                    }
                });
            }
        });
    }
}
