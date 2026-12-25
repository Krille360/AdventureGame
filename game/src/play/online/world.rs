//! What stays when one has left: shops, the board, trees, ore, chests, graves, rooms to let, tents and fires.
//!
//! The world's memory is part of every hero's while they play, under the same names as when one plays alone. `Save`
//! notices what is changed there, and here is what has to happen when somebody else has changed it.

use super::*;
use super::furniture::LOTS;
use crate::world::flora::{Grown, Kind as Plant, BOULDER};

/// How close one has to stand to have a share in a chest somebody opens.
const SHARE: f32 = 25.0;

/// The name of something that grows, for everybody the same.
pub fn plant(g: &Grown, what: &str) -> String {
    format!("{what}.{},{}.{}", g.key.0, g.key.1, g.n)
}
fn planted(k: &str) -> Option<((i32, i32), usize, usize)> {
    let (what, k) = if let Some(k) = k.strip_prefix("felled.") { (0, k) } else { (1, k.strip_prefix("picked.")?) };
    let (at, n) = k.split_once('.')?;
    let (i, j) = at.split_once(',')?;
    Some(((i.parse().ok()?, j.parse().ok()?), n.parse().ok()?, what))
}

impl Play {
    /// Everything the server has told about the world is put in its place.
    pub(super) fn furnish_world(&mut self) {
        self.w.flora.today = self.s.get("day");
        let l: Vec<(String, f64)> = ["felled.", "picked."].iter().flat_map(|w| self.s.all(w).map(move |(k, v)| (format!("{w}{k}"), v))).collect();
        for (k, v) in l {
            if let Some((key, n, what)) = planted(&k) {
                self.w.flora.mark(key, n, what, v, &mut self.w.solids);
            }
        }
        self.load_rooms();
    }
    /// A number the world remembers has changed.
    pub(super) fn number_is(&mut self, k: &str, v: f64) {
        if !wire::world::number(k) || !v.is_finite() {
            return;
        }
        let was = self.s.get(k);
        self.s.put(k, v);
        if let Some((key, n, what)) = planted(k) {
            return self.grown(key, n, what, v);
        }
        if was == v {
            return;
        }
        if k == "pact" {
            self.pact_is(v > 0.0);
        } else if let Some(r) = k.strip_prefix("lot.") {
            // a shop has been let, or stands empty again
            if let Some(l) = LOTS.iter().position(|l| l.id == r) {
                self.let_go(l, v > 0.0);
            }
        } else if let Some(r) = k.strip_prefix("goods.") {
            if let Some(l) = LOTS.iter().position(|l| r.strip_prefix(l.id).is_some_and(|r| r.starts_with('.'))) {
                self.restock(l);
            }
        } else if k.starts_with("mined.") {
            let found = self.deep.as_mut().and_then(|d| d.nodes.iter().position(|n| n.key == k).filter(|_| v > 0.0).map(|i| d.nodes.remove(i)));
            if let Some(n) = found {
                self.w.solids.unblock(n.pos.x, n.pos.z);
                self.w.ways.forget();
            }
        } else if let Some(r) = k.strip_prefix("loot.") {
            let day = self.s.get("day");
            if let Some(d) = &mut self.deep {
                let start = format!("{}.{}.", d.def().id, d.f);
                if let Some(c) = r.strip_prefix(&start).and_then(|i| i.parse::<usize>().ok()).and_then(|i| d.chests.get_mut(i)) {
                    c.2 = v > day;
                }
            }
        }
    }
    pub(super) fn word_is(&mut self, k: &str, v: &str) {
        if !wire::world::word(k) {
            return;
        }
        let same = self.s.word(k) == v;
        self.s.say_quietly(k, v);
        if same {
            return;
        }
        if let Some((l, what)) = k.strip_prefix("lot.").and_then(|r| r.split_once('.')).and_then(|(id, what)| Some((LOTS.iter().position(|l| l.id == id)?, what))) {
            match what {
                "items" => self.rearranged(l),
                "floor" | "wall" => self.repaint(l),
                _ => {}
            }
        }
    }
    /// The oldest promise in the land is broken, or made anew.
    fn pact_is(&mut self, kept: bool) {
        if kept {
            self.notice("The pact is renewed", &["A white flag flies from the castle. Far above, something golden turns back towards the mountain.".into()]);
            self.call_off();
        } else {
            self.raid_t = self.raid_t.max(200.0);
            if self.s.on("oathbroken") {
                self.snd("horn", None, 1.4);
                self.notice("The pact is broken", &["Somebody has struck Aurelion. She will not wait on her mountain any more.".into(), "No village is safe until she is dead, or until the crown pays for what was done.".into()]);
            }
        }
    }

    // ---------- what grows ----------
    /// A tree is cut down, a stone is picked up, or it has all grown back.
    fn grown(&mut self, key: (i32, i32), n: usize, what: usize, v: f64) {
        let hero = self.men[0].pos;
        if v == 0.0 {
            // it does not grow back while somebody watches
            let known = |g: &Grown| g.key == key && g.n == n;
            if self.fallen_trees.iter_mut().any(|f| known(f.grown())) || self.broken.iter().any(|b| known(&b.0)) {
                self.w.flora.unmark(key, n, what);
                return;
            }
        }
        let Some(g) = self.w.flora.mark(key, n, what, v, &mut self.w.solids) else { return };
        self.w.ways.forget();
        self.grow_t = 0.0;
        if v == 0.0 || (g.pos - hero).flat() > 90.0 {
            return;
        }
        match g.kind {
            Plant::Rock if g.size > BOULDER => {
                let c = hex(0x8d8a96);
                self.snd("boom", Some(g.pos), 0.4);
                self.fx.chunk(g.pos + v3(0., g.size * 0.4, 0.), c, 26, 5.0, 0.16, 1.1);
                self.broken.push((g, v));
            }
            Plant::Rock | Plant::Pebble | Plant::Bush | Plant::Glowcap => {}
            _ => {
                self.snd("timber", Some(g.pos), 1.0);
                self.topple(g, v);
            }
        }
    }

    // ---------- chests ----------
    /// Somebody opens something. Whoever stands by has a share.
    pub(super) fn opened(&mut self, id: u32, what: &str) {
        let me = self.men[0].pos;
        if !self.men[0].alive || !self.man_of(id).is_some_and(|m| (self.m(m).pos - me).flat() < SHARE) {
            return;
        }
        if let Some(i) = what.strip_prefix("chest.").and_then(|i| i.parse::<usize>().ok()).filter(|i| *i < CHESTS.len()) {
            if !self.s.on(&format!("chest.{i}")) {
                self.open_chest(i);
            }
        } else if let Some(i) = self.deep.as_ref().and_then(|d| what.strip_prefix(&format!("loot.{}.{}.", d.def().id, d.f))).and_then(|i| i.parse().ok()) {
            self.loot_coffer(i);
        }
    }
    /// Tells those who stand by, unless it was they who told.
    pub fn show_open(&mut self, what: String) {
        if self.net.is_some() && !self.wired {
            self.outbox.push(Say::Open { what });
        }
    }

    // ---------- tents and fires ----------
    /// One's own camp, when it has changed.
    pub(super) fn tell_camp(&mut self) -> Option<Say> {
        let fire = self.camp.fire.map_or(vec![], |f| vec![f.0.x, f.0.y, f.0.z]);
        let tent = self.camp.tent.map_or(vec![], |t| vec![t.0.x, t.0.y, t.0.z, t.1]);
        let n = self.net.as_mut()?;
        let now = Some((fire.clone(), tent.clone()));
        if n.camp == now || n.camp.is_none() && fire.is_empty() && tent.is_empty() {
            return None;
        }
        n.camp = now;
        Some(Say::Camp { fire, tent })
    }
    fn stakes(p: Vec3, yaw: f32) -> [(f32, f32); 2] {
        [-1.0f32, 1.0].map(|q| (p.x + yaw.cos() * q * 1.25, p.z - yaw.sin() * q * 1.25))
    }
    pub(super) fn strike_camp(&mut self, id: u32) {
        let Some(p) = self.net.as_mut().and_then(|n| n.peers.get_mut(&id)) else { return };
        for (p, tent, yaw) in std::mem::take(&mut p.camp) {
            if tent {
                Play::stakes(p, yaw).into_iter().for_each(|(x, z)| self.w.solids.unblock(x, z));
                self.w.ways.forget();
            }
        }
    }
    pub(super) fn camp_of(&mut self, id: u32, fire: &[f32], tent: &[f32]) {
        self.strike_camp(id);
        if fire.iter().chain(tent).any(|v| !v.is_finite()) {
            return;
        }
        let mut l = Vec::new();
        if let [x, _, z, ..] = *fire {
            l.push((v3(x, self.height(x, z), z), false, 0.0));
        }
        if let [x, _, z, yaw] = *tent {
            for (x, z) in Play::stakes(v3(x, 0., z), yaw) {
                self.w.solids.block(Block { x, z, a: 0.28 + yaw.sin().abs() * 1.1, b: 0.28 + yaw.cos().abs() * 1.1, h: 1.4, round: false });
            }
            self.w.ways.forget();
            l.push((v3(x, self.height(x, z), z), true, yaw));
        }
        if let Some(p) = self.net.as_mut().and_then(|n| n.peers.get_mut(&id)) {
            p.camp = l;
        }
    }
    /// The fires and the tents of the others: where, and which way a tent faces.
    pub fn others_fires(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.net.iter().flat_map(|n| n.peers.values()).flat_map(|p| &p.camp).filter(|c| !c.1).map(|c| c.0)
    }
    pub fn others_tents(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.net.iter().flat_map(|n| n.peers.values()).flat_map(|p| &p.camp).filter(|c| c.1).map(|c| (c.0, c.2))
    }

    // ---------- shops and the board ----------
    /// Whether one is the one who keeps the shops going, for everybody or for oneself.
    pub fn keeps_shop(&self) -> bool {
        self.net.as_ref().is_none_or(|n| n.steward)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_tree_is_called_the_same_by_everybody() {
        let g = Grown { key: (-3, 12), n: 7, kind: Plant::Pine, pos: Vec3::ZERO, size: 1.0, picks: 0, day: 0.0 };
        assert_eq!(planted(&plant(&g, "felled")), Some(((-3, 12), 7, 0)));
        assert_eq!(planted(&plant(&g, "picked")), Some(((-3, 12), 7, 1)));
        assert!(wire::world::number(&plant(&g, "felled")) && wire::world::free(&plant(&g, "picked")));
        assert_eq!(planted("felled.x,1.2"), None);
        assert_eq!(planted("stock.a.b"), None);
    }
}
