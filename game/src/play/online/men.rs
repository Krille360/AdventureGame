//! Other players, and those who go about like players: companions, adventurers, and opponents in the ring.

use super::*;
use super::party::{look_of, RIVALS};

const TASKS: [&str; 7] = ["rest", "train", "arena", "hunt", "stroll", "camp", "bivouac"];
/// Added to a task while somebody is in the ring and cannot be spoken to.
const BUSY: u8 = 128;

/// The name of a skill as this program knows it.
fn skill(id: &str) -> Option<&'static str> {
    if let Some(t) = tome(id) {
        return Some(t.id);
    }
    ["hunter.knife", "alchemist.swap"].into_iter().chain(CLASSES.iter().flat_map(|c| [basic(c.id), dodge(c.id)])).find(|s| *s == id)
}
/// What can be in the hands. Anything unknown is nothing.
fn held(t: &str) -> &'static str {
    const L: [&str; 16] = ["tool.rod", "tool.axe", "tool.saw", "tool.pickaxe", "tool.knife", "knife", "none", "bottle", "bowl", "mug", "waterskin", "meat", "slice", "jug", "leaf", "apple"];
    L.into_iter().find(|k| *k == t).or_else(|| data::ITEMS.iter().map(|i| i.id).chain(data::ITEMS.iter().map(|i| i.kind)).find(|k| *k == t)).unwrap_or("")
}
/// The figure in a card, whatever else somebody may have written there.
fn figure(c: &wire::Card) -> Look {
    let t: String = c.look.lines().filter(|l| !l.starts_with(['#', '=']) && !l.starts_with("name ")).fold(String::new(), |t, l| t + l + "\n");
    Save::parse(&format!("eldoria 11\n{t}")).look
}
pub fn card(s: &Save) -> wire::Card {
    let c = s.cls();
    wire::Card { name: s.name.clone(), class: c.into(), level: s.level() as u16, weapon: s.gear(c, 'w') as u8, armour: s.gear(c, 'a') as u8, might: s.power(c), look: look_text(&s.dressed()) }
}

/// The same movement at the other end of some stairs.
fn carried(a: wire::Move, c: &Carry) -> wire::Move {
    if c.turn == 0 && c.from == c.to {
        return a;
    }
    let v = c.dir(v3(a.vel[0], 0., a.vel[1]));
    wire::Move { pos: a3(c.point(vec(a.pos))), vel: [v.x, v.z], yaw: a.yaw + c.yaw(), aim_yaw: a.aim_yaw + c.yaw(), aim_at: a3(c.point(vec(a.aim_at))), ..a }
}

impl Play {
    // ---------- what is told ----------
    /// A skill somebody is about to use, as it has to be repeated elsewhere.
    pub fn casting(&self, id: u32, skill: &str, drawn: f32) -> wire::Cast {
        let f = self.m(id);
        let at = self.mark(f.target).map_or(f.aim_at, |m| m.mid());
        let w = f.wish.unwrap_or(Vec3::ZERO);
        wire::Cast { key: f.key, group: f.group, skill: skill.into(), pos: a3(f.pos), yaw: f.yaw, aim_yaw: f.aim_yaw, aim_at: a3(at), on: self.outward(f.target), wish: [w.x, w.z], m: f.m, combo: if f.combo_t > 0.0 { f.combo as u8 } else { 0 }, brew: f.brew as u8, drawn }
    }
    /// Whether others want to see what somebody does: the hero, and those who go about like one.
    pub fn on_stage(&self, id: u32) -> bool {
        self.net.is_some() && { let f = self.m(id); f.peer.is_none() && f.helper.is_none() && (id == 0 || f.key != 0) }
    }
    pub fn show_cast(&mut self, cast: wire::Cast) {
        self.outbox.push(Say::Cast { cast });
    }
    pub(super) fn move_of(&self, id: u32, place: u16) -> wire::Move {
        let h = self.m(id);
        let mut flags = 0;
        for (on, b) in [(h.alive, doing::ALIVE), (h.guard > 0.5, doing::GUARD), (h.calm < 5.0, doing::FIGHT), (h.sprint, doing::SPRINT), (h.rush, doing::RUSH), (h.buff("skywalk"), doing::FLOAT), (h.hidden > 0.0, doing::HIDDEN), (id == 0 && self.aboard.is_some(), doing::SEATED)] {
            if on {
                flags |= b;
            }
        }
        let horse = if h.mount.is_none() { 255 } else if id != 0 { 0 } else { party::HORSES.iter().find(|q| q.id == self.s.word("horse")).map_or(0, |q| q.colour as u8) };
        let umbrella = h.umbrella.and_then(|u| data::UMBRELLAS.iter().position(|q| q.0 == u)).map_or(255, |i| i as u8);
        let wanted = if self.wanted.contains_key(&h.who()) { folk::realm_no(self.law_where) as u8 } else { 255 };
        wire::Move { place, pos: a3(h.pos), vel: [h.vel.x, h.vel.z], air: h.air, yaw: h.yaw, aim_yaw: h.aim_yaw, aim_at: a3(h.aim_at), life: h.life, max: h.max, flags, horse, umbrella, wanted, tool: h.tool.into(), eats: h.eats.into(), sips: h.sips }
    }
    /// One's companions, one's opponent, and the adventurers one moves.
    pub(super) fn tell_figs(&mut self, place: u16) -> Option<Say> {
        let n = self.net.as_ref()?;
        let (own, group) = n.own_key(0);
        let own = own & !0x3fff;
        for f in self.men.iter_mut().filter(|f| f.id != 0 && f.peer.is_none() && f.helper.is_none() && f.key == 0) {
            (f.key, f.group) = match f.rival {
                Some(i) => (RIVAL + i as u32, RIVAL + i as u32),
                None => (own | f.id & 0x3fff, group),
            };
        }
        let figs: Vec<wire::Fig> = self.men.iter().filter(|f| f.key != 0 && f.peer.is_none()).map(|f| wire::Fig { key: f.key, group: f.group, name: f.name.clone(), class: f.cls.id.into(), level: f.level as u16, weapon: (f.level / 5).min(13) as u8, might: self.power_of(f.id), at: self.move_of(f.id, place) }).collect();
        (!figs.is_empty()).then_some(Say::Figs { figs })
    }
    pub(super) fn tell_lives(&self) -> Option<Say> {
        let n = self.net.as_ref()?;
        let lives: Vec<wire::Life> = self.lives.iter().enumerate().filter(|(i, _)| n.mine(RIVAL + *i as u32)).map(|(i, l)| {
            let b = self.bivouacs.iter().find(|b| b.who == i);
            let g = l.goal.unwrap_or((l.x, l.z));
            wire::Life { i: i as u8, at: [l.x, l.z], goal: [g.0, g.1], task: TASKS.iter().position(|t| *t == l.task).unwrap_or(0) as u8 | if l.busy { BUSY } else { 0 }, left: l.left(), camp: b.map_or(vec![], |b| vec![b.fire.x, b.fire.y, b.fire.z, b.tent.x, b.tent.y, b.tent.z, b.yaw, b.lit as u8 as f32, b.up as u8 as f32]) }
        }).collect();
        (!lives.is_empty()).then_some(Say::Lives { lives })
    }
    /// Tells of movements that no skill explains: bread, a flip, a fall.
    pub(super) fn gestures(&mut self) {
        let near = self.watched(self.men[0].pos, SIGHT);
        for f in &mut self.men {
            if f.peer.is_some() || f.helper.is_some() || f.id != 0 && f.key == 0 {
                continue;
            }
            let skill = f.action.as_ref().is_some_and(|a| a.skill.is_empty() && f.id == 0 || !a.skill.is_empty() && !a.skill.starts_with("do."));
            let now = f.person().and_then(|p| p.anim.clip.map(|c| (c, p.anim.t, p.anim.rate)));
            if let Some(m) = news(&mut f.shown, now, |c| skill || [&DRAW, &LOOSE, &RIDE].iter().any(|k| std::ptr::eq(*k, *c))).filter(|_| near) {
                self.outbox.push(Say::Gesture { key: f.key, group: f.group, clip: m.0, rate: m.1 });
            }
        }
    }

    // ---------- other players ----------
    pub(super) fn arrives(&mut self, id: u32, card: wire::Card) {
        let look = figure(&card);
        let Some(n) = &mut self.net else { return };
        match n.peers.get_mut(&id) {
            Some(p) => {
                (p.card, p.look) = (card, look);
                if let Some(m) = p.man {
                    self.dress(id, m);
                }
            }
            None => {
                // those who were here first are listed at once
                if n.age > 1.5 {
                    n.note("", format!("{} has arrived.", card.name));
                }
                // a double has its own player in its own place
                let man = (n.double == Some(id)).then_some(0);
                n.peers.insert(id, Peer { card, look, at: None, man, ms: 0, camp: Vec::new() });
                if man.is_some() {
                    self.dress(id, 0);
                }
            }
        }
    }
    pub(super) fn walks_to(&mut self, id: u32, a: wire::Move) {
        let seen = self.seen_as(a.place, a.pos);
        let Some(p) = self.net.as_mut().and_then(|n| n.peers.get_mut(&id)) else { return };
        p.at = Some(a.clone());
        if let Some(c) = seen {
            let a = carried(a, &c);
            let m = p.man.unwrap_or_else(|| self.embodied(id, &a));
            self.moved(m, a);
        }
    }
    fn embodied(&mut self, id: u32, a: &wire::Move) -> u32 {
        let m = self.fresh();
        let Some(p) = self.net.as_mut().and_then(|n| n.peers.get_mut(&id)) else { return m };
        p.man = Some(m);
        let mut f = Fighter::new(m, &p.card.name, class(&p.card.class).id, p.look, false, p.card.level as u32);
        f.peer = Some(id);
        f.pos = vec(a.pos);
        f.yaw = a.yaw;
        self.men.push(f);
        self.dress(id, m);
        m
    }
    pub(super) fn vanish(&mut self, id: u32) {
        let Some(m) = self.net.as_mut().and_then(|n| n.peers.get_mut(&id)).and_then(|p| p.man.take_if(|m| *m != 0)) else { return };
        self.fades(m);
    }
    /// Somebody is not here any more, and neither is anything they have done.
    fn fades(&mut self, m: u32) {
        self.men.retain(|f| f.id != m && !(f.helper.is_some() && f.owner == m));
        // what they threw would otherwise belong to nobody, and nobody is the hero
        self.shots.retain(|s| s.src != Who::Man(m));
        let marks: Vec<u32> = self.zones.iter().filter(|z| z.owner == m).map(|z| z.mark).collect();
        marks.into_iter().for_each(|k| self.fx.kill(k));
        self.zones.retain(|z| z.owner != m);
        for l in &mut self.lives {
            l.f.take_if(|f| *f == m);
        }
    }
    pub(super) fn figs_gone(&mut self, which: impl Fn(&Fighter) -> bool) {
        let l: Vec<u32> = self.men.iter().filter(|f| f.key != 0 && f.peer.is_some() && which(f)).map(|f| f.id).collect();
        l.into_iter().for_each(|m| self.fades(m));
    }
    /// Figures are only here for those in the same place, and as long as something is heard of them.
    pub(super) fn scatter(&mut self) {
        let away: Vec<u32> = self.net.as_ref().unwrap().peers.iter().filter(|p| p.1.man.is_some_and(|m| m != 0) && p.1.at.as_ref().is_none_or(|a| self.seen_as(a.place, a.pos).is_none())).map(|p| *p.0).collect();
        away.into_iter().for_each(|id| self.vanish(id));
        self.figs_gone(|f| f.net.as_ref().is_none_or(|n| n.4 > 2.5));
    }
    /// Level, clothes and weapon as they are now.
    fn dress(&mut self, id: u32, m: u32) {
        let Some(p) = self.net.as_ref().and_then(|n| n.peers.get(&id)) else { return };
        let (c, look) = (p.card.clone(), p.look);
        let f = self.mm(m);
        if f.id != m {
            return;
        }
        f.name = c.name;
        f.look = look;
        f.cls = class(&c.class);
        f.level = (c.level as u32).clamp(1, 60);
        f.bare = [c.weapon, c.armour].map(|t| t == u8::MAX);
        f.tiers = [('w', c.weapon), ('a', c.armour)].map(|(s, t)| if t != u8::MAX && lore::arms::known(s, t as usize) { t as usize } else { 0 });
        f.might = c.might.clamp(0.01, 100.0);
    }
    fn moved(&mut self, m: u32, a: wire::Move) {
        let horse = self.a.models.get("horse");
        let f = self.mm(m);
        if f.id != m {
            return;
        }
        let on = |k: u16| a.flags & k != 0;
        let up = on(doing::ALIVE);
        if up && !f.alive {
            f.stop();
        }
        f.alive = up;
        (f.life, f.max) = (a.life.max(0.0), a.max.max(1.0));
        (f.aim_yaw, f.aim_at) = (a.aim_yaw, vec(a.aim_at));
        f.guard = if on(doing::GUARD) { 1.0 } else { 0.0 };
        // a skill has just been seen, or the weapon is out for some other reason
        if on(doing::FIGHT) { f.calm = f.calm.min(4.0) } else { f.calm = f.calm.max(9.0) }
        (f.sprint, f.rush) = (on(doing::SPRINT), on(doing::RUSH));
        f.hidden = if on(doing::HIDDEN) { 0.4 } else { 0.0 };
        if on(doing::FLOAT) {
            f.buffs.insert("skywalk", 0.5);
        }
        if on(doing::SEATED) != f.playing(&crate::actors::clips::SITCHAIR) {
            if on(doing::SEATED) { f.play(&crate::actors::clips::SITCHAIR, 1.0) } else { f.stop() }
        }
        f.umbrella = data::UMBRELLAS.get(a.umbrella as usize).map(|u| u.0);
        f.outlaw = folk::REALMS.get(a.wanted as usize).copied();
        (f.tool, f.eats, f.sips) = (held(&a.tool), held(&a.eats), a.sips);
        if (a.horse != 255) != f.mount.is_some() {
            f.mount = (a.horse != 255).then(|| Box::new(Puppet::new(horse, (a.horse as usize).min(3), 1.0, 0.3)));
            f.stop();
        }
        f.net = Some(Box::new((vec(a.pos), v3(a.vel[0], 0., a.vel[1]), a.yaw, a.air, 0.0)));
    }
    /// One moment for somebody another program moves.
    pub fn remote(&mut self, id: u32, dt: f32) {
        let calm = (self.shake, self.dim, self.fx.speed);
        let f = self.mm(id);
        for t in [&mut f.immune, &mut f.stun, &mut f.slow, &mut f.parry, &mut f.combo_t, &mut f.hidden] {
            *t -= dt;
        }
        f.calm += dt;
        f.buffs.values_mut().for_each(|b| *b -= dt);
        f.buffs.retain(|_, b| *b > 0.0);
        f.flash = (f.flash - dt * 7.0).max(0.0);
        if let Some(l) = &mut f.line {
            l.1 -= dt;
        }
        f.line.take_if(|l| l.1 <= 0.0);
        if let Some(d) = &mut f.draw {
            *d += dt;
        }
        // what happens during a skill, just as for the hero
        if let Some(a) = &mut f.action {
            a.t += dt;
        }
        loop {
            let f = self.mm(id);
            let Some(a) = &mut f.action else { break };
            if a.events.first().is_none_or(|e| a.t < e.0) {
                break;
            }
            let (e, skill) = (a.events.remove(0).1, a.skill);
            // what the hands do outside of a fight is only done where they are
            if !skill.starts_with("do.") {
                self.deed(id, skill, e);
            }
        }
        let f = self.mm(id);
        f.action.take_if(|a| a.t >= a.dur);
        f.dash = None;
        f.push = Vec3::ZERO;
        f.vy = 0.0;
        if let Some(n) = &mut f.net {
            n.4 += dt;
            // a little ahead of what was heard, but not for long if nothing more comes
            let to = n.0 + n.1 * n.4.min(0.2);
            let k = 1.0 - (-14.0 * dt).exp();
            f.pos = if (to - f.pos).len() > 8.0 { to } else { f.pos.lerp(to, k) };
            f.vel = if n.4 > 1.0 { Vec3::ZERO } else { n.1 };
            f.air = n.3;
            f.yaw += turn(f.yaw, n.2) * k;
        }
        let big = if f.buff("giant") { 1.55 } else if f.buff("tiny") { 0.42 } else { 1.0 };
        f.hop.y = damp(if f.hop.y == 0.0 { 1.0 } else { f.hop.y }, big, 7.0, dt);
        f.r = 0.4 * big;
        f.height = 2.2 * big * f.look.stature_ratio();
        // their great blows do not shake one's own eyes
        (self.shake, self.dim, self.fx.speed) = calm;
        let up = self.m(id).alive;
        self.stand(id, dt, up);
    }
    /// Whom a skill or a movement belongs to: a player, or somebody they move.
    fn actor(&self, id: u32, key: u32) -> Option<u32> {
        if key == 0 { self.man_of(id) } else { self.men.iter().find(|m| m.key == key && m.peer.is_some()).map(|m| m.id) }
    }
    /// Somebody else has used a skill.
    pub(super) fn repeat(&mut self, id: u32, c: wire::Cast) {
        let (Some(m), Some(k)) = (self.actor(id, c.key), skill(&c.skill)) else { return };
        if !self.men.iter().any(|f| f.id == m && f.alive) {
            return;
        }
        let at = self.net.as_ref().and_then(|n| n.peers.get(&id)?.at.as_ref()).map(|a| a.place);
        let Some(way) = self.seen_as(at.unwrap_or(self.whereabouts()), c.pos) else { return };
        let (here, wish) = (way.point(vec(c.pos)), way.dir(v3(c.wish[0], 0., c.wish[1])));
        let on = self.inward(c.on);
        let calm = (self.shake, self.dim, self.fx.speed);
        let f = self.mm(m);
        (f.yaw, f.aim_yaw, f.aim_at) = (c.yaw + way.yaw(), c.aim_yaw + way.yaw(), way.point(vec(c.aim_at)));
        f.target = on;
        f.wish = Some(wish).filter(|w| w.flat() > 0.01);
        f.stun = 0.0;
        f.calm = 0.0;
        if c.drawn >= 0.0 {
            f.draw = Some(c.drawn);
            self.loose(m);
        } else {
            f.m = c.m.clamp(0.0, 100.0);
            (f.combo, f.combo_t) = ((c.combo as usize).min(8), 1.0);
            f.brew = c.brew as usize;
            f.using = k;
            f.casts += 1;
            if (f.pos - here).len() < 8.0 {
                f.pos = here;
            }
            self.use_skill(m, k);
        }
        (self.shake, self.dim, self.fx.speed) = calm;
    }
    pub(super) fn moves_so(&mut self, id: u32, key: u32, clip: u8, rate: f32) {
        let (c, rate) = (CLIPS.get(clip as usize).copied(), rate.clamp(0.1, 5.0));
        if let Some(i) = self.resident(key).filter(|_| key != 0) {
            let f = &mut self.folk[i];
            if f.ghost.is_some() && !f.c.dead {
                if let Some(c) = c { f.play(c, rate) } else { f.stop() }
            }
        } else if let Some(m) = self.actor(id, key) {
            let f = self.mm(m);
            if let Some(c) = c { f.play(c, rate) } else { f.stop() }
        }
    }

    // ---------- those who go about like players ----------
    pub(super) fn fig(&mut self, id: u32, g: wire::Fig) {
        let seen = self.seen_as(g.at.place, g.at.pos);
        let Some(n) = &self.net else { return };
        if g.key == 0 || n.mine(g.group) {
            return;
        }
        let rival = (RIVAL..RIVAL + RIVALS.len() as u32).contains(&g.key).then(|| (g.key - RIVAL) as usize);
        let old = self.men.iter().find(|m| m.key == g.key).map(|m| m.id);
        let Some(c) = seen else { return self.figs_gone(|f| f.key == g.key) };
        let g = wire::Fig { at: carried(g.at, &c), ..g };
        let m = old.unwrap_or_else(|| {
            let m = self.fresh();
            // everybody who goes about like this has a name that is known everywhere
            let mut f = Fighter::new(m, &g.name, class(&g.class).id, look_of(&g.name), true, (g.level as u32).clamp(1, 60));
            (f.key, f.group, f.rival) = (g.key, g.group, rival);
            (f.pos, f.yaw) = (vec(g.at.pos), g.at.yaw);
            self.men.push(f);
            m
        });
        let t = (g.weapon as usize).min(COST.len() - 1);
        let f = self.mm(m);
        f.peer = Some(id);
        f.level = (g.level as u32).clamp(1, 60);
        f.tiers = [t, t];
        f.might = g.might.clamp(0.01, 100.0);
        self.moved(m, g.at);
        if let Some(l) = rival.and_then(|i| self.lives.get_mut(i)) {
            l.f = Some(m);
        }
    }
    /// An adventurer has been given to somebody else to look after, or to oneself.
    pub(super) fn adventurer_is(&mut self, group: u32, mine: bool) {
        let i = (group - RIVAL) as usize;
        let id = self.men.iter().find(|m| m.key == group).map(|m| m.id);
        if let Some(id) = id {
            let f = self.mm(id);
            if mine {
                (f.peer, f.net, f.ai) = (None, None, true);
                (f.foe, f.target, f.rogue) = (Who::None, Who::None, Who::None);
                f.hop_goal = f.pos;
                f.held.clear();
                f.draw = None;
            } else if f.peer.is_none() {
                // nobody has that number: who it is will be heard at once
                f.peer = Some(0);
                f.net = Some(Box::new((f.pos, Vec3::ZERO, f.yaw, f.air, 0.0)));
                f.wish = None;
            }
        }
        if let Some(l) = self.lives.get_mut(i) {
            l.f = id;
            l.carve = None;
            if mine {
                l.busy = false;
            }
        }
        if let Some(b) = self.bivouacs.iter_mut().find(|b| b.who == i) {
            b.resume();
        }
    }
    /// What an adventurer is up to whom somebody else looks after.
    pub(super) fn life_is(&mut self, w: wire::Life) {
        let i = w.i as usize;
        if self.lives.len() <= i || self.net.as_ref().is_none_or(|n| n.mine(RIVAL + i as u32)) {
            return;
        }
        let l = &mut self.lives[i];
        (l.x, l.z, l.goal) = (w.at[0], w.at[1], Some((w.goal[0], w.goal[1])));
        l.task = TASKS[(w.task & !BUSY) as usize % TASKS.len()];
        l.busy = w.task & BUSY != 0;
        l.wait(w.left.clamp(0.0, 600.0));
        self.mirror_camp(i, &w.camp);
    }
    /// One speaks to an adventurer: whoever does that looks after them.
    pub fn approached(&mut self, i: usize) {
        self.take_over(RIVAL + i as u32);
    }
    /// Whether an adventurer is somebody else's to look after.
    pub fn looked_after(&self, i: usize) -> bool {
        self.net.as_ref().is_some_and(|n| !n.mine(RIVAL + i as u32))
    }
    /// Takes an adventurer along to the ring. Whoever looked after them hears of it.
    pub fn borrow(&mut self, i: usize) {
        let g = RIVAL + i as u32;
        if self.looked_after(i) {
            let n = self.net.as_mut().unwrap();
            n.asked.remove(&g);
            n.own.insert(g);
            n.near.insert(g);
            self.outbox.push(Say::Claim { group: g });
            self.adventurer_is(g, true);
        }
    }
    /// The server looks after the adventurers again once a bout is over.
    pub(super) fn give_back(&mut self) {
        if !self.kept() || self.bout.is_some() || self.next_cup.0 > 0.0 {
            return;
        }
        let l: Vec<u32> = self.net.as_ref().unwrap().own.iter().copied().filter(|g| (RIVAL..lore::sieges::GROUP).contains(g) && !self.lives.get((g - RIVAL) as usize).is_some_and(|l| l.busy)).collect();
        for g in l {
            self.net.as_mut().unwrap().own.remove(&g);
            self.adventurer_is(g, false);
            self.deal(g, wire::deal::BACK, 0.0);
        }
    }
    /// An adventurer comes along for a while, or no longer.
    pub fn hunt_with(&mut self, id: u32, secs: f32) {
        self.mm(id).follow = self.time + secs;
        if let Some(i) = self.m(id).rival {
            self.deal(RIVAL + i as u32, wire::deal::FOLLOW, secs);
        }
    }
    /// Somebody speaks to an adventurer, who stops for it.
    pub(super) fn attends(&mut self, i: usize) {
        let me = self.men[0].pos;
        let Some(id) = self.lives.get(i).and_then(|l| l.f) else { return };
        let f = self.mm(id);
        f.hop_goal = f.pos;
        f.yaw = (me - f.pos).yaw();
        let p = f.pos;
        self.lives[i].goal = Some((p.x, p.z));
        self.lives[i].wait(8.0);
    }
    /// Whether somebody else is in the ring, and who.
    pub fn ring_guest(&self) -> Option<&str> {
        Some(self.s.word("ring.by")).filter(|w| self.net.is_some() && !w.is_empty() && *w != self.s.name)
    }
    pub fn ring_taken(&mut self) -> bool {
        let who = self.ring_guest().map(String::from);
        if let Some(n) = &who {
            self.tell(format!("{n} is in the ring just now."));
        }
        who.is_some()
    }
    /// Whether an adventurer has a match with somebody else.
    pub fn engaged(&mut self, i: usize) -> bool {
        let on = self.looked_after(i) && self.lives[i].busy;
        if on {
            self.tell(format!("{} has a match already.", RIVALS[i].name));
        }
        on
    }
    /// The ring is one's own for a match, and everybody's again after it.
    pub fn hold_ring(&mut self) {
        if self.net.is_none() {
            return;
        }
        let hold = self.bout.as_ref().is_some_and(|b| b.ring.1 > 14.0) || self.next_cup.0 > 0.0;
        let name = self.s.name.clone();
        let mine = self.s.word("ring.by") == name;
        if hold != mine && (hold || mine) {
            self.s.say("ring.by", if hold { &name } else { "" });
        }
    }
}
/// Notices when a movement of the body begins. Gives what others have to be told, if anything.
pub(super) fn news(was: &mut (usize, f32, bool), now: Option<(&'static Clip, f32, f32)>, known: impl Fn(&&'static Clip) -> bool) -> Option<(u8, f32)> {
    let Some((c, t, rate)) = now else {
        let told = was.2;
        *was = (0, 0.0, false);
        return told.then_some((STOP, 1.0));
    };
    let p = c as *const Clip as usize;
    if p == was.0 && t >= was.1 {
        was.1 = t;
        return None;
    }
    let i = clip_no(c).filter(|_| !known(&c));
    *was = (p, t, i.is_some());
    i.map(|i| (i, rate))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_figure_travels_whole_and_brings_nothing_else() {
        let mut s = Save::fresh("Åsa", "mage", "elf");
        s.look.build.bust = 0.7;
        s.look.wear.top = 3;
        let mut c = card(&s);
        assert!(figure(&c) == Save::parse(&s.text()).look);
        assert!(c.look.len() < 4000);
        c.look += "name x\n# gold 9\nbody NaN 99 7\nnonsense\n";
        figure(&c);
    }
    #[test]
    fn every_skill_is_known_by_name() {
        for t in &data::LIBRARY {
            assert_eq!(skill(t.id), Some(t.id));
        }
        for c in &CLASSES {
            assert!(skill(basic(c.id)).is_some() && skill(dodge(c.id)).is_some());
        }
        assert_eq!(skill("mage.everything"), None);
        assert_eq!((held("tool.rod"), held("bottle"), held("a sword of ten thousand truths")), ("tool.rod", "bottle", ""));
    }
    #[test]
    fn a_movement_is_told_once() {
        let mut w = (0, 0.0, false);
        let no = |_: &&'static Clip| false;
        assert_eq!(news(&mut w, Some((&WAVE, 0.0, 1.0)), no), Some((clip_no(&WAVE).unwrap(), 1.0)));
        assert_eq!(news(&mut w, Some((&WAVE, 0.3, 1.0)), no), None);
        assert_eq!(news(&mut w, Some((&WAVE, 0.1, 1.0)), no), Some((clip_no(&WAVE).unwrap(), 1.0)), "again from the beginning");
        assert_eq!(news(&mut w, None, no), Some((STOP, 1.0)));
        assert_eq!(news(&mut w, None, no), None);
        assert_eq!(news(&mut w, Some((&SLASH1, 0.0, 1.0)), |_| true), None, "a skill tells of itself");
        assert_eq!(news(&mut w, None, no), None);
        assert_eq!(TASKS.iter().collect::<HashSet<_>>().len(), TASKS.len());
    }
}
