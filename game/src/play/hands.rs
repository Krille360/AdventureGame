//! What the hands do: keys and mouse, what lies within reach, and what happens when one takes hold of it.

use super::furniture::LOTS;
use super::wilds::{Deed, Offer};
use crate::actors::face;
use crate::world::flora::BOULDER;
use super::*;
use crate::input::Input;
use ink::platform::key;

const SKILLS: [(u16, &str); 16] = [(key::F, "dodge"), (key::Z, "z"), (key::X, "x"), (35, "c"), (key::R, "r"), (key::G, "g"), (key::V, "v"), (key::T, "t"), (key::Q, "q"), (59, "f1"), (60, "f2"), (61, "f3"), (62, "f4"), (63, "f5"), (64, "f6"), (65, "f7")];
const PAGES: [(u16, Page); 9] = [(key::N, Page::Spells), (key::C, Page::Camp), (key::M, Page::Map), (key::B, Page::Bag), (key::J, Page::Journal), (key::P, Page::Party), (key::I, Page::Stats), (key::K, Page::Skills), (key::L, Page::Build)];

/// What the second player holds: arrows to walk, and these five.
const SORA: [(u16, &str); 5] = [(key::K, "lmb"), (key::L, "z"), (key::O, "x"), (key::U, "q"), (key::I, "dodge")];
const ARROWS: [u16; 4] = [key::UP, key::DOWN, key::LEFT, key::RIGHT];

impl Play {
    /// Reads the second player's keys. Gives what is left for the first.
    fn share(&mut self, id: u32, input: &Input, dt: f32) -> Input {
        for (c, s) in SORA {
            if input.hit.contains(&c) {
                self.press(id, s);
            }
            if !input.held.contains(&c) && self.m(id).held.contains_key(s) {
                self.release(id, s);
            }
        }
        let k = |c: u16| input.held.contains(&c) as i32 as f32;
        let (x, z) = (k(key::RIGHT) - k(key::LEFT), k(key::UP) - k(key::DOWN));
        if self.split {
            self.view2.yaw -= x * dt * 1.6;
        }
        let yaw = if self.split { self.view2.yaw } else { self.view.yaw };
        let wish = Vec3::heading(yaw) * z + v3(-yaw.cos(), 0., yaw.sin()) * x;
        // it turns towards whoever is near by itself
        let (pos, own, calm) = { let f = self.m(id); (f.pos, f.yaw, f.calm) };
        let hero = self.men[0].pos;
        let near = |s: &Play, l: Vec<Who>, r: f32| l.into_iter().filter_map(|w| s.mark(w)).filter(|m| (m.pos - pos).flat() < r).min_by(|a, b| (a.pos - pos).flat().total_cmp(&(b.pos - pos).flat()));
        let mut foe = near(self, self.foes_of(id), 22.0);
        if foe.is_none() && self.s.on("pvp") && calm > 1.0 && (hero - pos).flat() < 16.0 && turn(own, (hero - pos).yaw()).abs() < 0.6 {
            foe = self.mark(Who::Man(0));
        }
        let ground = self.w.solids.height(pos.x + own.sin() * 10.0, pos.z + own.cos() * 10.0);
        let f = self.mm(id);
        f.wish = (f.alive && wish.flat() > 0.01).then(|| wish.norm());
        match foe {
            Some(m) => (f.target, f.aim_yaw, f.aim_at) = (m.who, (m.pos - pos).yaw(), m.pos + v3(0., m.height * 0.5, 0.)),
            None => (f.target, f.aim_yaw, f.aim_at) = (Who::None, own, v3(pos.x + own.sin() * 10.0, ground + 1.0, pos.z + own.cos() * 10.0)),
        }
        let mut rest = input.clone();
        for c in SORA.iter().map(|s| s.0).chain(ARROWS) {
            rest.hit.remove(&c);
            rest.held.remove(&c);
        }
        rest
    }
    /// Reads the keyboard and the mouse. Gives whether anything was opened.
    pub fn control(&mut self, input: &Input, dt: f32) {
        let shared;
        let input = match self.buddy.filter(|_| self.open == Page::None) {
            Some(id) => {
                shared = self.share(id, input, dt);
                &shared
            }
            None => input,
        };
        let k = |c: u16| input.hit.contains(&c);
        // a window can always be left the way one came, unless it says otherwise
        if self.open != Page::None {
            self.release_all();
            if let Some(id) = self.buddy {
                self.mm(id).wish = None;
            }
            self.men[0].wish = None;
            (self.men[0].sprint, self.men[0].rush) = (false, false);
            return;
        }
        // nothing else has been turned since the last time when this is still the same
        self.view.free = input.held.contains(&key::ALT) && self.buddy.is_none();
        let h = &self.men[0];
        let (walks, faces) = (h.wish.is_some(), h.draw.is_some() || h.guard > 0.0 || h.busy() || h.calm < 1.5);
        self.view.steer(walks, faces, dt);
        let sens = self.s.f("sens").clamp(0.2, 3.0);
        let slow = if self.men[0].draw.is_some() { 0.6 } else { 1.0 };
        self.view.yaw -= input.look[0] * 0.0024 * sens * slow;
        self.view.pitch = (self.view.pitch - input.look[1] * 0.0021 * sens * slow).clamp(-1.5, 1.5);
        self.view.looked();
        if input.wheel != 0.0 {
            if self.first {
                if input.wheel < 0.0 {
                    self.first = false;
                    self.view.far = 3.0;
                }
            } else if self.view.far <= 2.41 && input.wheel > 0.0 && self.buddy.is_none() {
                self.first = true;
            } else {
                self.view.far = (self.view.far - input.wheel * 0.6).clamp(2.4, 15.0);
            }
        }
        let [x, z] = input.axis();
        // ahead is where the body points, which comes along with the eyes: see `View::steer`
        let ahead = self.view.course;
        let (f, r) = (Vec3::heading(ahead), v3(-ahead.cos(), 0., ahead.sin()));
        let alive = self.men[0].alive;
        let wish = f * z + r * x;
        let run = input.held.contains(&key::LSHIFT);
        // Shift held goes fast. Struck twice while going forward it turns into a run that needs no holding,
        // and which ends when one stops, strikes Shift again or is out of breath.
        self.taps.0 += dt;
        let ahead = z > 0.0 && alive;
        if !run {
            self.taps.1 = false;
        }
        let h = &mut self.men[0];
        if !ahead || h.energy < 4.0 || h.guard > 0.0 || h.draw.is_some() {
            h.rush = false;
        }
        if input.hit.contains(&key::LSHIFT) {
            if h.rush {
                // this stroke only ends the run: one walks on, however long it is held
                (h.rush, self.taps) = (false, (9.0, true));
            } else if ahead && self.taps.0 < 0.34 && h.energy >= 18.0 {
                h.rush = true;
                self.taps = (9.0, true);
            } else {
                self.taps.0 = 0.0;
            }
        }
        let run = run && !self.taps.1;
        h.wish = (alive && wish.flat() > 0.01).then_some(wish);
        if k(key::S) || k(key::DOWN) { h.retreat(); }
        // Do not alternate one frame of sprint with a short recovery at exhaustion.
        let minimum = if h.sprint || h.mount.is_some() { 1. } else { 18. };
        h.sprint = (run || h.rush) && h.energy >= minimum && h.wish.is_some() && h.guard <= 0.0 && h.draw.is_none();
        // out of breath one walks, until one strikes Shift again: nobody sets off by themselves because they got some back
        if run && h.mount.is_none() && h.energy < 1.5 {
            self.taps.1 = true;
        }
        self.reeling = input.buttons[0] || input.held.contains(&key::E) || input.held.contains(&key::SPACE);
        if input.lost {
            self.release_all();
        }
        if self.siting_keys(input) || self.coach_keys(input) {
            return;
        }
        if k(key::ESC) {
            self.open = Page::Menu;
            return;
        }
        for (c, p) in PAGES {
            if k(c) {
                self.open = p;
                self.snd("page", None, 0.7);
                return;
            }
        }
        if !alive {
            return;
        }
        if self.angling.is_some() {
            let pull = input.pressed[0] || k(key::E) || k(key::SPACE);
            if pull {
                self.tug();
            }
            self.fish(dt, self.reeling);
            if self.men[0].wish.is_some() && self.angling.as_ref().is_some_and(|a| !matches!(a.state, wilds::Bite::Fight)) {
                self.angling = None;
                self.men[0].tool = "";
            }
            return;
        }
        if k(key::SPACE) && input.held.contains(&key::LSHIFT) && self.s.on("spell.skywalk") && alive && self.men[0].mount.is_none() {
            let hero = &mut self.men[0];
            if hero.buffs.remove("skywalk").is_some() {
                hero.vy = 0.0;
                self.tell("Skywalk released");
            } else {
                hero.buffs.insert("skywalk", 3600.0);
                hero.vy = 4.2;
                self.tell("Skywalk active. Space to rise, Shift + Space to land.");
            }
        } else if k(key::SPACE) {
            if self.men[0].buff("skywalk") { self.men[0].vy = 4.2; } else { self.jump(0); }
        }
        for (i, b) in ["lmb", "rmb", "c"].into_iter().enumerate() {
            if input.pressed[i] {
                self.press(0, b);
            }
            if !input.buttons[i] && self.men[0].held.contains_key(b) && !(b == "c" && input.held.contains(&35)) {
                self.release(0, b);
            }
        }
        for (c, s) in SKILLS {
            if k(c) {
                self.press(0, s);
            }
            if !input.held.contains(&c) && self.men[0].held.contains_key(s) && !(s == "c" && input.buttons[2]) {
                self.release(0, s);
            }
        }
        for i in 0..9 {
            if k(key::N1 + i) {
                self.quick(i as usize);
            }
        }
        if k(11) { // 0
            self.umbrella();
        }
        if k(key::U) {
            self.first = !self.first;
            if !self.first {
                self.view.far = self.view.far.max(4.0);
            }
        }
        if k(key::Y) {
            self.ride();
        }
        if k(key::E) {
            if let Some(o) = self.offers[0].take() {
                self.take_hold(o.what);
            }
        }
        if k(key::O) {
            if let Some(o) = self.offers[1].take() {
                self.take_hold(o.what);
            }
        }
    }
    fn release_all(&mut self) {
        if self.men[0].draw.take().is_some() {
            self.men[0].action=None;
            self.men[0].stop();
        }
        let held: Vec<&'static str> = self.men[0].held.keys().copied().collect();
        for b in held {
            self.release(0, b);
        }
    }
    fn umbrella(&mut self) {
        if self.s.word("umbrella").is_empty() {
            return self.tell("You have no umbrella. The Draper on the market square sells them, and so do most armourers.");
        }
        if self.men[0].mount.is_some() {
            return self.tell("Reins in one hand, umbrella in the other? No.");
        }
        let on = !self.s.on("brolly");
        self.s.set("brolly", on as u32 as f64);
        self.snd("equip", None, 0.5);
    }

    // ---------- what is within reach ----------
    pub fn reach_out(&mut self) {
        self.offers = [None, None];
        if self.aboard.is_some() {
            self.offers[0] = self.coach_offer().map(|(text, what)| Offer { d: 0.0, text, what, other: false });
            return;
        }
        if let Some(text) = self.siting_line() {
            self.offers[0] = Some(Offer { d: 0.0, text, what: Deed::Mark, other: false });
            return;
        }
        if self.angling.is_some() || !self.men[0].alive {
            return;
        }
        let me = &self.men[0];
        let (p, calm) = (me.pos, me.calm);
        let up = |q: Vec3| (q.y - p.y).abs() < 3.5;
        let mut l: Vec<Offer> = Vec::new();
        let mut offer = |at: Vec3, r: f32, text: &str, what: Deed, other: bool| {
            let d = (at - p).flat();
            if d < r && up(v3(at.x, if at.y == 0.0 { p.y } else { at.y }, at.z)) {
                l.push(Offer { d, text: text.into(), what, other });
            }
        };
        if let Some(d) = &self.deep {
            if d.barred {
                offer(d.down, 3.0, "Sealed. The guardian still stands", Deed::Sealed, false);
            }
            for (i, n) in d.nodes.iter().enumerate() {
                offer(n.pos, 2.0, &format!("Mine {}", if n.kind == "gem" { "cave ruby" } else { n.kind }), Deed::Dig(i), false);
            }
            for (i, c) in d.chests.iter().enumerate().filter(|c| !c.1 .2) {
                offer(c.0, 2.2, "Open the coffer", Deed::Coffer(i), false);
            }
        } else {
            let inside = hall_at(p.x, p.z).is_some();
            if calm > 1.5 && me.mount.is_none() {
                if let Some((t, _)) = self.camp.tent {
                    offer(t, 2.6, "Sleep in the tent", Deed::SleepTent, false);
                    offer(t, 2.6, "Pack up the tent", Deed::Strike, true);
                }
                if let Some((q, clean)) = self.water_near() {
                    offer(q, 9.0, if clean { "Drink and fill your waterskins" } else { "Drink from the water" }, Deed::Drink, false);
                    if !clean && self.s.on("rod") {
                        offer(q, 9.0, "Cast your line", Deed::Cast, true);
                    }
                }
                if !in_city(p.x, p.z, 0.0) && !inside && !self.below(p) {
                    if let Some((g, tree)) = self.grown_here() {
                        let tool = self.s.on("tools.knife") || self.s.on("tools.axe");
                        if tree {
                            if g.picks < 4 && !self.plucked(&g) {
                                offer(g.pos, 9.0, if tool { "Gather leaves and bark" } else { "Pick leaves" }, Deed::Forage, false);
                            }
                            offer(g.pos, 9.0, if self.s.on("tools.saw") { "Saw down the tree" } else { "Chop down the tree" }, Deed::Chop, true);
                        } else {
                            offer(g.pos, 9.0, match g.kind {
                                Plant::Bush => "Search the bush for herbs",
                                Plant::Glowcap => "Pick the glowcap",
                                Plant::Rock if g.size > BOULDER => if self.s.on("tools.pickaxe") { "Break the boulder" } else { "Boulder · needs a pickaxe" },
                                Plant::Rock => "Pick up the stone",
                                _ => "Pick up small stones",
                            }, if g.kind == Plant::Rock && g.size > BOULDER { Deed::Quarry } else { Deed::Forage }, false);
                        }
                    }
                }
            }
            if let Some(q)=self.field_forge(){offer(q,4.0,"Work the forge",Deed::Bench("forge"),false);}
            // shops of one's own
            for (i, lot) in LOTS.iter().enumerate() {
                if (lot.x - p.x).abs() > 16.0 || (lot.z - p.z).abs() > 16.0 {
                    continue;
                }
                let within = lot.has(p.x, p.z, 0.4);
                if self.taken(i) && !self.rents(i) {
                    let name = self.shop_title(i);
                    offer(v3(lot.out[0], 0., lot.out[1]), 3.4, &format!("See what {name} sells"), Deed::Visit(i), false);
                    if within {
                        offer(p, 3.0, &format!("See what {name} sells"), Deed::Visit(i), false);
                    }
                    continue;
                }
                if !self.rents(i) {
                    offer(v3(lot.out[0], 0., lot.out[1]), 3.4, "Read the notice: shop to let", Deed::Lot(i), false);
                    if within {
                        offer(p, 3.0, "Read the notice: shop to let", Deed::Lot(i), false);
                    }
                    continue;
                }
                if !within {
                    continue;
                }
                let mut used = self.s.u("bench.lease") == i as u32 + 1
                    && self.field_forge().is_some_and(|q| (q-p).flat()<4.);
                for it in self.room(i).map_or(&[][..], |r| &r.items) {
                    let f = it.def();
                    let desk = matches!(f.id, "counter" | "corner");
                    let (x, z) = lot.at(it.x, it.z);
                    let q = v3(x, 0., z);
                    if f.what.is_empty() && !desk && f.room == 0 || (q - p).flat() > f.size[0].max(f.size[1]) + 1.5 {
                        continue;
                    }
                    used = true;
                    let (t, d) = if desk { ("Mind the shop", Deed::Lot(i)) } else if f.room > 0 { ("Stock the shelves", Deed::Shelves(i)) } else {
                        match f.what {
                            "forge" => ("Work the forge", Deed::Bench("forge")),
                            "brew" => ("Brew potions", Deed::Bench("brew")),
                            "cook" => ("Cook", Deed::Bench("cook")),
                            _ => ("Sleep", Deed::SleepBed(0)),
                        }
                    };
                    offer(q, 4.0, t, d, false);
                }
                if !used {
                    offer(p, 1.5, "Mind the shop", Deed::Lot(i), false);
                }
                offer(p, 9.0, "Furnish", Deed::Furnish(i), true);
            }
            if let Some((text, what)) = self.coach_offer().filter(|_| calm > 1.0) { offer(p, 1.0, &text, what, false); }
            for q in self.w.built.stops.iter() { offer(q.at, 2.0, &format!("Coach to {} · when does it leave?", lore::routes::name(q.to)), Deed::Coaches, false); }
            if calm > 1.0 && me.mount.is_none() {
                if let Some((q, text, what)) = self.estate_offer() { offer(q, 3.0, &text, what, false); }
            }
            // the Guild
            for h in lore::places::HOUSES.iter().filter(|h| h.what == lore::places::Use::Merchants) {
                let q = h.at(lore::places::DESK[0], lore::places::DESK[1]);
                offer(v3(q[0], self.w.solids.height(q[0], q[1]), q[1]), 2.65, &format!("Merchant Guild · {}", h.town), Deed::Merchants, false);
            }
            for &(_,town,x,z) in &lore::places::BRANCHES {
                offer(v3(x,self.w.solids.height(x,z),z),2.65,&format!("Adventure Guild · {town}"),Deed::Branch,false);
            }
            if let Some(h) = lore::places::house_at(p.x, p.z).filter(|h| h.what == lore::places::Use::Guild) {
                let q = h.at(-7.9, 3.9);
                if p.y < self.w.solids.height(q[0], q[1]) + 1.0 { offer(v3(q[0], p.y, q[1]), 2.2, "Read the quest board", Deed::Board, false); }
                // the bunks upstairs are for whoever belongs to the Guild
                if h.in_room(1, p.x, p.z, 0.0) && p.y > self.w.solids.height(q[0], q[1]) + 1.0 && self.s.on("adventurer") { offer(p, 1.0, "Rest on a bunk", Deed::SleepBed(1), false); }
            }
            if self.at_rented_bed() {
                offer(p, 1.0, "Your bed · rest", Deed::SleepBed(2), false);
            } else {
                offer(v3(-435.,0.,123.),2.9,"Guest tent · rent a bed",Deed::Lodge,false);
            }
            offer(v3(-425.,0.,123.),2.9,"Mess tent · food and drink",Deed::Mess,false);
            // people
            let fine = self.owed(self.land) > 0.0;
            let hunted = self.wanted.contains_key(&Who::Man(0));
            let mut chat = (2.6, None);
            let mut served = false;
            for f in self.folk.iter().filter(|f| f.c.active && !f.c.dead && f.state == folk::Calm::Calm) {
                let (d, q) = (f.d, f.c.pos);
                let gap = (q - p).flat();
                if gap > 6.0 {
                    continue;
                }
                if f.role == folk::Role::Guard {
                    if hunted && calm > 1.5 {
                        offer(q, 5.0, "Surrender", Deed::Bail, false);
                    } else if fine && !hunted && f.realm == self.land {
                        offer(q, 3.0, "Pay your fine", Deed::Bail, false);
                    }
                }
                let name = self.name_of(f);
                if d.named || !d.ruler.is_empty() || !d.court.is_empty() || !d.elder.is_empty() {
                    offer(q, if d.royal { 5.0 } else { 3.6 }, &format!("Talk to {name}"), Deed::Talk(f.c.id), false);
                } else if d.keeper && !d.shop.is_empty() {
                    served |= gap < 3.9 && turn(self.view.yaw, (q - p).yaw()).abs() < 0.8;
                    offer(q, 3.9, &if d.title.is_empty() { name } else { format!("{name}, {}", d.title) }, Deed::Talk(f.c.id), false);
                } else if gap < chat.0 && f.foe == Who::None && turn(self.view.yaw, (q - p).yaw()).abs() < 1.2 {
                    chat = (gap, Some((q, name, f.c.id)));
                }
            }
            // whoever waits in line is not in the way when one looks at the seller
            if let Some((q, name, id)) = chat.1.filter(|_| !served) {
                offer(q, 2.6, &format!("Talk to {name}"), Deed::Talk(id), false);
            }
            for m in self.men.iter().filter(|m| m.id > 0 && m.alive && m.rogue == Who::None && !m.in_bout && m.helper.is_none()) {
                if m.rival.is_some_and(|r| !self.lives[r].busy) || m.mate.is_some() {
                    offer(m.pos, 3.0, &format!("Talk to {}", m.name), Deed::TalkMan(m.id), false);
                }
                // somebody else's hero is always worth a word, but never in the way of anything else
                if let Some(id) = m.peer.filter(|_| m.key == 0) {
                    offer(m.pos, 2.4, &m.name, Deed::Player(id), true);
                }
            }
            if me.mount.is_none() {
                for q in self.w.built.row("stalls4") {
                    offer(q.pos, 2.4, "Pat the horse", Deed::Pat, false);
                }
            }
            for (i, c) in CHESTS.iter().enumerate() {
                if (c[0] - p.x).abs() < 4.0 && !self.s.on(&format!("chest.{i}")) {
                    offer(v3(c[0], 0., c[1]), 3.0, "Open chest", Deed::Chest(i), false);
                }
            }
            for (i, w) in SHRINES.iter().enumerate() {
                if (w.1 + 3.0 - p.x).abs() < 4.0 && self.s.on(&format!("found.{i}")) {
                    offer(v3(w.1 + 3.0, 0., w.2), 3.0, "Travel by waystone", Deed::Stone(i), false);
                }
            }
        }
        for f in self.foes.iter().filter(|f| f.c.active && (f.c.pos - p).flat() < 26.0) {
            let q = f.c.pos;
            if f.c.lootable() {
                let big = matches!(f.sort, foes::Sort::Dragon(_));
                let q = if big { p + (q - p) * ((((q - p).flat() - 6.0).max(0.0)) / (q - p).flat().max(0.1)) } else { q };
                offer(v3(q.x, 0., q.z), 2.6 + f.c.r, &format!("Carve {}", f.c.name), Deed::Carve(f.c.id), false);
            }
            match &f.sort {
                foes::Sort::Dragon(d) if d.at_peace() && !f.c.dead => {
                    let far = ((q - p).flat() - 14.0).max(0.0);
                    offer(p + Vec3::heading(0.0) * far, 8.0, &format!("Speak with {}", f.c.name.split(',').next().unwrap_or("")), Deed::Dragon(d.i), false);
                }
                _ => {}
            }
        }
        if let Some(q) = self.near_fire(5.0) {
            let own = self.camp.fire.is_some_and(|f| (f.0 - q).flat() < 1.0) || self.w.built.fires.iter().any(|f| (f.village || !f.camp.is_empty()) && (f.pos - q).flat() < 1.0);
            offer(q, 5.0, if own { "Cook and rest" } else { "Cook" }, Deed::Hearth, false);
        }
        for o in l {
            let i = o.other as usize;
            if self.offers[i].as_ref().is_none_or(|b| o.d < b.d) {
                self.offers[i] = Some(o);
            }
        }
    }
    /// Does what was offered.
    pub fn take_hold(&mut self, d: Deed) {
        match d {
            Deed::Talk(id) => self.talk_to(id),
            Deed::TalkMan(id) => {
                let m = self.m(id);
                let (rival, mate, p) = (m.rival, m.mate, m.pos);
                let me = self.men[0].pos;
                self.mm(id).yaw = (me - p).yaw();
                self.men[0].yaw = (p - me).yaw();
                if let Some(r) = rival {
                    self.approached(r);
                    let line = party::RIVALS[r].line.to_string();
                    self.open = Page::Rival(r, line);
                } else if let Some(i) = mate {
                    let _ = i;
                    self.open = Page::Party;
                }
            }
            Deed::Dragon(i) => {
                self.speak_to_dragon(i);
                let line = if self.standing(i) > 28.0 { "Sit. Tell me what the world is doing without me." } else { "Well? You did not climb all this way to stare at my teeth." };
                self.open = Page::Wyrm(i, line.into());
            }
            Deed::Carve(id) => {
                if let Some(i) = self.foes.iter().position(|f| f.c.id == id) {
                    self.butcher(i);
                }
            }
            Deed::Chest(i) => self.open_chest(i),
            Deed::Stone(_) => self.open = Page::Map,
            Deed::Branch => self.open=Page::Broker,
            Deed::Lodge => self.open=Page::Lodge,
            Deed::Merchants => self.open = Page::Merchants,
            Deed::Ride(n) => self.climb_up(n),
            Deed::Alight => self.alight(),
            Deed::Coaches => self.open = Page::Coaches,
            Deed::Mark => self.mark_out(),
            Deed::Bring(id) => self.bring_stuff(id),
            Deed::Raise(id) => self.build_on(id),
            Deed::Plot(id) => self.open = Page::Plot(id),
            Deed::Mess => self.open=Page::Trade("kitchen","Cinderhollow mess".into(),"Hot meals and provisions for the road.".into(),false),
            Deed::Board => self.open = Page::Board,
            Deed::Forage => self.forage(),
            Deed::Chop => self.chop(),
            Deed::Quarry => self.break_rock(),
            Deed::Drink => self.drink_from(),
            Deed::Cast => self.cast_line(),
            Deed::SleepTent => self.open = Page::Rest(false),
            Deed::SleepBed(kind) => self.open = Page::Rest(kind == 2),
            Deed::Strike => self.strike_tent(true),
            Deed::Hearth => (self.open, self.making) = (Page::Camp, 1),
            Deed::Sealed => self.tell("The seal hums. It will not break while its guardian lives."),
            Deed::Dig(i) => self.dig(i),
            Deed::Coffer(i) => self.open_coffer(i),
            Deed::Lot(l) => self.open = Page::Lot(l),
            Deed::Visit(l) => self.open = Page::Visit(l),
            Deed::Player(id) => self.open = Page::Player(id),
            Deed::Furnish(l) => self.open = Page::Decor(l),
            Deed::Shelves(l) => self.open = Page::Shelves(l),
            Deed::Bench("forge") => {
                let c = CLASSES.iter().position(|c| c.id == self.men[0].cls.id).unwrap_or(0);
                self.open = Page::Forge(c, true);
            }
            Deed::Bench("brew") => self.open = Page::Brew,
            Deed::Bench(_) => self.open = Page::Kitchen,
            Deed::Bail => self.open = Page::Guard,
            Deed::Pat => {
                let p = self.men[0].pos;
                if let Some(q) = self.w.built.row("stalls4").into_iter().map(|q| q.pos).min_by(|a, b| (*a - p).flat().total_cmp(&(*b - p).flat())) {
                    let me = &mut self.men[0];
                    me.yaw = (q - p).yaw();
                    me.play(&clips::GATHER, 1.0);
                    self.snd("snort", Some(q), 1.0);
                    self.fx.icon(q + v3(0., 2.6, 0.), Shape::Heart, 0xd9737c, Icon { size: 0.6, life: 1.0, ..Default::default() });
                }
            }
        }
    }
    fn talk_to(&mut self, id: u32) {
        let Some(i) = self.folk.iter().position(|f| f.c.id == id) else { return };
        self.turn_to_them(i);
        self.open = self.page_for(i);
    }
    /// The two of them turn to each other, and whoever is spoken to stays where they are.
    pub(super) fn turn_to_them(&mut self, i: usize) {
        let (d, q, id) = (self.folk[i].d, self.folk[i].c.pos, self.folk[i].c.id);
        let me = self.men[0].pos;
        self.men[0].yaw = (q - me).yaw();
        self.trail.clear();
        self.address(i);
        let f = &mut self.folk[i];
        f.heed = true;
        if d.job.is_empty() && !d.sit && !d.keeper {
            f.c.yaw = (me - q).yaw();
        }
        // one is met with a smile or a frown, or with neither
        let r = self.regard(&self.folk[i]);
        if r.abs() > 20.0 {
            self.folk[i].express(if r > 0.0 { face::GLAD } else { face::ANGRY }, 1.2);
        }
        self.host = Some(id);
    }
    pub fn open_chest(&mut self, i: usize) {
        self.show_open(format!("chest.{i}"));
        self.s.why(format!("chest {i}"));
        if self.net.is_some() && !self.wired {
            let day = self.s.get("day");
            self.s.set(&format!("lid.{i}"), day + 1.0);
        }
        self.s.set(&format!("chest.{i}"), 1.0);
        let c = CHESTS[i];
        let p = v3(c[0], self.height(c[0], c[1]), c[1]);
        self.s.add("gold", 45.0);
        self.earn(40u32);
        self.snd("coin", Some(p), 1.0);
        self.fx.spark(p + v3(0., 0.8, 0.), 0xf0d27a, 22, 6.0, 0.06, 0.5, None);
        self.loot("gold".into(), 45, "");
        if i % 4 == 1 {
            self.give("potion", 1);
        }
        let n = self.s.all("chest.").count();
        self.tell(format!("Chest {n} of {}", CHESTS.len()));
        self.store();
    }
}
