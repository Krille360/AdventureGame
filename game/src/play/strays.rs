//! Monsters that live nowhere. Now and then a few turn up somewhere out in the country, of the kinds that live around there,
//! and go their own way across it. Nobody sees them come, and when nobody is near any more they are gone again.
use super::data::*;
use super::foes::State;
use super::*;
use crate::world::map::{soil, WATER};
use lore::kinds::kind;
use lore::prey::BROOD;

/// Seconds between those that turn up near somebody, and how many there may be at the same time.
const PAUSE: (f32, f32) = (100.0, 240.0);
const MOST: usize = 5;
/// How far away they turn up: just inside of where monsters begin to move, and farther off than any of them sees.
const AWAY: (f32, f32) = (58.0, 72.0);
/// So far from the houses they stay.
const SHY: f32 = 16.0;

/// Where somebody without a home is going, and with whom.
#[derive(Clone, Copy, Debug)]
pub struct Stray {
    pub pack: u32,
    pub way: f32,
    t: f32,
}
/// Whether a place is out in the country, dry, and not on the side of a cliff.
fn country(x: f32, z: f32) -> bool {
    let h = soil(x, z);
    x < DEPTH - 200.0 && h > WATER + 0.4 && haven(x, z) > SHY && [(4.0, 0.0), (-4.0, 0.0), (0.0, 4.0), (0.0, -4.0)].iter().all(|d| (soil(x + d.0, z + d.1) - h).abs() < 3.0)
}
/// Who might come by there: somebody from one of the lairs that are nearest.
fn native(x: f32, z: f32, r: f32) -> Option<&'static Lair> {
    let mut l: Vec<(f32, &Lair)> = LAIRS.iter().filter(|l| l.camp.is_empty() && !l.boss).map(|l| ((l.x - x).hypot(l.z - z), l)).filter(|l| l.0 < 450.0).collect();
    l.sort_by(|a, b| a.0.total_cmp(&b.0));
    l.truncate(8);
    l.get((r * l.len() as f32) as usize).map(|l| l.1)
}

impl Play {
    /// Whether any player looks that way and could see somebody there.
    fn in_view(&self, q: Vec3) -> bool {
        let online = self.net.is_some();
        self.men.iter().filter(|m| m.id == 0 || online && m.peer.is_some() && m.key == 0).any(|m| {
            let to = q - m.pos;
            to.flat() < 110.0 && turn(m.yaw, to.yaw()).abs() < 1.2 && self.w.solids.sight(m.pos + v3(0., 1.6, 0.), v3(q.x, self.height(q.x, q.z) + 1.3, q.z))
        })
    }
    /// Lets some turn up by this place. Gives how many.
    pub fn stray(&mut self, q: Vec3) -> usize {
        let r = [self.rng.f(), self.rng.f(), self.rng.f() * TAU];
        let Some(l) = native(q.x, q.z, r[0]) else { return 0 };
        // those who shoot and throw come along with others, and the large ones go alone
        let k = kind(l.kind);
        let n = if k.r > 1.1 { 1 } else { 1 + (r[1] * 3.0) as usize };
        let mut came = 0;
        for i in 0..n {
            let at = q + Vec3::heading(r[2] + i as f32 * 2.1) * if i == 0 { 0.0 } else { 2.6 };
            // whoever comes along stays behind the same hill
            if self.w.solids.blocked(at.x, at.z, k.r + 0.3) || !country(at.x, at.z) || i > 0 && self.in_view(at) {
                continue;
            }
            let j = self.spawn(k.id, at.x, at.z, l.tier.min(2));
            let f = &mut self.foes[j];
            f.stray = Some(Stray { pack: 0, way: r[2], t: 0.0 });
            (f.respawn, f.c.active) = (1e9, true);
            came += 1;
        }
        let first = self.foes.len() - came;
        let pack = self.foes.get(first).map_or(0, |f| f.c.id);
        self.foes[first..].iter_mut().for_each(|f| f.stray.as_mut().unwrap().pack = pack);
        came
    }
    pub(super) fn strays_update(&mut self, dt: f32) {
        let p = self.men[0].pos;
        let below = self.below(p);
        let mut near = 0;
        for i in 0..self.foes.len() {
            let f = &self.foes[i];
            // what another player's world has let out counts as well
            near += (!f.c.dead && !f.prowler && (f.stray.is_some() || f.key & BROOD != 0)) as usize;
            let Some(s) = f.stray.filter(|_| f.ghost.is_none()) else { continue };
            if self.eyes(f.c.pos) > 105.0 && (f.c.dead || f.state != State::Fight) || f.c.dead && f.c.corpse <= 0.0 {
                self.foes[i].gone = true;
                continue;
            }
            if f.c.dead || f.state != State::Idle || !f.c.active {
                continue;
            }
            if s.t > 0.0 {
                self.foes[i].stray = Some(Stray { t: s.t - dt, ..s });
                continue;
            }
            // whoever wants to go on takes the others along
            let r = [self.rng.f(), self.rng.f()];
            let home = f.c.home;
            let step = (0..9).map(|k| s.way + (r[0] - 0.5) * 0.7 + [0.0, 0.7, -0.7, 1.4, -1.4, 2.1, -2.1, 2.8, PI][k]).find(|y| {
                let q = home + Vec3::heading(*y) * 13.0;
                country(q.x, q.z) && !self.w.solids.blocked(q.x, q.z, 1.2)
            });
            let t = 7.0 + r[1] * 6.0;
            for f in self.foes.iter_mut().filter(|f| f.stray.is_some_and(|q| q.pack == s.pack) && !f.c.dead) {
                if let Some(y) = step {
                    // each beside the others, unless that would be out in a pond or down a cliff
                    let q = f.c.home + Vec3::heading(y) * 13.0;
                    f.c.home = if country(q.x, q.z) { q } else { home + Vec3::heading(y) * 13.0 };
                }
                f.stray = Some(Stray { way: step.unwrap_or(s.way + PI), t, ..s });
            }
        }
        self.stray_t -= dt;
        if self.stray_t > 0.0 {
            return;
        }
        if below || !self.men[0].alive || self.god || near >= MOST || haven(p.x, p.z) < 25.0 {
            self.stray_t = 15.0;
            return;
        }
        for _ in 0..14 {
            let q = p + Vec3::heading(self.rng.f() * TAU) * self.rng.range(AWAY.0, AWAY.1);
            if country(q.x, q.z) && self.eyes(q) > AWAY.0 - 1.0 && !self.w.solids.blocked(q.x, q.z, 1.5) && !self.in_view(q) && self.stray(q) > 0 {
                self.stray_t = self.rng.range(PAUSE.0, PAUSE.1);
                return;
            }
        }
        // nowhere to be out of sight. Somewhat later there is
        self.stray_t = 5.0;
    }
}
