//! Weapons that burn, freeze or shine: what drips and rises from them while somebody holds them, and the light they give.

use super::fx::{Cloud, Icon, Shape};
use super::*;
use crate::actors::arsenal::{motif, Motif};

/// Nobody sees sparks from farther away.
const SEEN: f32 = 32.0;

impl Play {
    /// Everybody close by who has such a weapon drawn: from the grip to the point of it, and what it is.
    fn aglow(&self) -> impl Iterator<Item = (Vec3, Vec3, Motif)> + '_ {
        let eye = self.fx.eye;
        self.men.iter().filter(move |f| !f.gone && f.hidden <= 0.0 && !f.bare[0] && f.tool.is_empty() && f.eats.is_empty() && (f.pos - eye).flat() < SEEN).filter_map(move |f| {
            let k = motif('w', self.tier_of(f));
            let p = f.person().filter(|_| k as u8 >= Motif::Flame as u8)?;
            let (a, b) = match f.cls.id {
                "hunter" if p.anim.bow => { let m = p.hold(HAND_L); (m.point(v3(0., 0., -0.45)), m.point(v3(0., 0., 0.45))) }
                "alchemist" if p.anim.grip => { let q = p.hold(HAND_R).point(p.socket(false)); (q, q + Vec3::Y * 0.12) }
                "mage" => { let m = p.hold(WEAPON); (m.point(v3(0., 0.62, 0.)), m.point(v3(0., 0.86, 0.))) }
                "smith" if !p.anim.stowed() => { let m = p.hold(WEAPON); (m.point(v3(0., 0.95, 0.)), m.point(v3(0., 1.30, 0.))) }
                "swordsman" | "knight" if !p.anim.stowed() => { let m = p.hold(WEAPON); (m.point(v3(0., 0.16, 0.)), m.point(v3(0., p.sword_length(f.is("knight")), 0.))) }
                _ => return None,
            };
            Some((a, b, k))
        })
    }
    /// A lamp in the middle of each, warm or cool.
    pub(super) fn gleams(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.aglow().map(|(a, b, k)| (a.lerp(b, 0.5), match k { Motif::Halo => 5.0, Motif::Flame => 4.4, Motif::Horn => 3.4, Motif::Thorn => 2.4, Motif::Bolt => -4.0, _ => -3.0 }))
    }
    pub(super) fn gleam(&mut self, dt: f32) {
        if ink::gl::is_blind() { return; }
        let l: Vec<_> = self.aglow().collect();
        for (a, b, k) in l {
            if self.rng.f() > dt * match k { Motif::Flame => 26.0, Motif::Horn => 18.0, Motif::Bolt => 7.0, _ => 9.0 } { continue; }
            let q = a.lerp(b, self.rng.f());
            let small = Cloud { n: 1, size: 0.022, speed: 0.10, life: 0.5, rise: 0.6, spread: 0.02 };
            match k {
                Motif::Flame => self.fx.puff(q, &[0xfff0b0, 0xf2a03d, 0xd2553a], Cloud { size: 0.036, rise: 0.9, ..small }),
                Motif::Horn => self.fx.puff(q, &[0xff6a4a, 0x8a2030, 0x2a1c26], Cloud { size: 0.034, rise: 0.5, life: 0.7, ..small }),
                Motif::Ice => self.fx.puff(q, &[0xffffff, 0xcfeaf0], Cloud { rise: -0.5, life: 0.8, ..small }),
                Motif::Venom => self.fx.puff(q, &[0xe4ff9a, 0x9fd84f], Cloud { size: 0.016, rise: -1.1, ..small }),
                Motif::Thorn => self.fx.puff(q, &[0xe04a5c, 0x7a1a2a], Cloud { size: 0.018, rise: -0.4, ..small }),
                Motif::Bolt => { let to = a.lerp(b, self.rng.f()) + v3(self.rng.range(-0.1, 0.1), 0., self.rng.range(-0.1, 0.1)); self.fx.zap(q, to, 0xc8d2ff) }
                _ => self.fx.icon(q, Shape::Star, 0xfff0c0, Icon { size: 0.10, spread: 0.05, life: 0.7, rise: 0.25, turn: 1.0, ..Default::default() }),
            }
        }
    }
}
