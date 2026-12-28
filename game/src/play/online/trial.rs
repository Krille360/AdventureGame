//! For testing: things one does that others notice, and what has been heard of them. See `--demo`.

use super::*;

impl Play {
    /// Does something others notice, or looks up what they have done, for testing.
    pub fn try_out(&mut self, w: &[&str]) -> String {
        let n = |i: usize| w.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
        let other = self.net.as_ref().and_then(|n| n.peers.keys().next().copied()).unwrap_or(0);
        match w[0] {
            "buy" => format!("bought {}", self.buy_from(w[1], w[2], n(3) as u32)),
            "sell" => format!("sold {:?}", self.sell_to(w[1], w[2], n(3) as u32)),
            "stock" => format!("{:?}", self.stock_of(w[1])),
            "cook" => format!("cooked {}", self.prepare(DISHES.iter().find(|d| d.id == w[1]).unwrap())),
            "roast" => {
                self.cook(w[1]);
                format!("{} left", self.s.have(w[1]))
            }
            "raise" => {
                self.s.why("raise");
                self.s.add(&format!("stats.{}", w[1]), n(2) as f64);
                format!("{} points left", self.s.free_points())
            }
            "tool" => {
                let i = lore::tables::TOOLS.iter().find(|t| t.0 == w[1]).unwrap();
                self.s.why(format!("own tools.{}", i.0));
                self.pay(i.2);
                self.s.set(&format!("tools.{}", i.0), 1.0);
                self.store();
                format!("gold {}", self.s.u("gold"))
            }
            "work" => {
                // a bush, a tree or a boulder near by gives what it has
                let p = self.men[0].pos;
                let (kinds, skill): (&[Plant], _) = match w[1] { "bush" => (&[Plant::Bush], "do.pick"), "leaves" => (&[Plant::Broad, Plant::Pine], "do.pick"), "tree" => (&[Plant::Broad, Plant::Pine], "do.chop"), _ => (&[Plant::Rock], "do.quarry") };
                let Some(g) = self.w.flora.growing(p, 80.0, kinds) else { return "nothing here".into() };
                self.work = Some(match skill { "do.pick" => wilds::Work::Pick(g), "do.chop" => wilds::Work::Chop(g), _ => wilds::Work::Quarry(g) });
                self.wild_deed(skill, 1);
                format!("{:?} {:?}", g.kind, self.s.all("bag.").collect::<Vec<_>>())
            }
            "settle" => {
                // as if a bout had just ended
                let i = n(2) as usize;
                let kind = match w[1] { "champion" => party::Match::Duel(i), "partner" => party::Match::Spar(i), "duel" => party::Match::Challenge(i), _ => party::Match::Watch(0, 1, Some((0, 50))) };
                self.settle_bout(kind, if w.get(3) == Some(&"lost") { 1 } else { 0 }, 0, false, [0, 0]);
                format!("gold {} exp {}", self.s.u("gold"), self.s.u("exp"))
            }
            "ring" => {
                let name = self.s.name.clone();
                self.s.say("ring.by", if w[1] == "in" { &name } else { "" });
                format!("in the ring {:?}", self.s.word("ring.by"))
            }
            "guardian" => {
                let Some(i) = self.foes.iter().position(|f| f.guardian && !f.c.dead) else { return "nobody guards this".into() };
                let (who, p) = (self.foes[i].who(), self.foes[i].c.pos);
                self.place(0, p.x + 2.0, p.z);
                self.take(who, n(1), Hit { src: Who::Man(0), ..Default::default() });
                format!("{} hp {}", self.name_at(who), self.foes[i].c.hp)
            }
            "travel" => {
                let s = &SHRINES[n(1) as usize];
                self.travel_to(s.1 + 3.0, s.2);
                format!("{} found {}", s.0, self.s.get(&format!("found.{}", w[1])))
            }
            "brew" => format!("{:?}", self.brew(BREWS.iter().find(|b| b.id == w[1]).unwrap(), 1.0)),
            "kit" => { self.make_kit(w[1]);format!("{} {}",w[1],self.s.have(w[1])) }
            "install" => { self.install_forge(); format!("field forge {:?}",self.field_forge()) }
            "packforge" => { self.pack_forge();format!("packed {}",self.s.have("workshop")) }
            "forge" => format!("{:?}", self.forge(w[1], n(2) as usize, 'w')),
            "wear" => format!("{} {:?}", self.wear(w[1]), self.men[0].tiers),
            "strip" => {
                self.take_off(w[1]);
                format!("bare {:?}, wears {:?}", self.men[0].bare, crate::lobby::wardrobe::worn(&self.s.look).iter().map(|c| c.place()).collect::<Vec<_>>())
            }
            "cloth" => {
                // buys it if one has not got it, and puts it on
                let c = crate::lobby::wardrobe::Cloth::read(w[1]).unwrap();
                if !self.closet().contains(&c) {
                    if let Some((v,cost))=lore::equipment::offer(self.town(),self.s.u("day"),w[1]){
                        if self.buys(w[1],cost){self.s.set(w[1],v as f64);}
                    }
                }
                self.put_on(c);
                format!("gold {} wears {:?}", self.s.u("gold"), crate::lobby::wardrobe::worn(&self.s.look).iter().map(|c| c.key()).collect::<Vec<_>>())
            }
            "seen" => self.men.iter().filter(|m| m.peer.is_some()).map(|m| format!("{} at {:.1} {:.1} {:.1}, bare {:?}, wears {:?}", m.name, m.pos.x, m.pos.y, m.pos.z, m.bare, crate::lobby::wardrobe::worn(&m.look).iter().map(|c| c.place()).collect::<Vec<_>>())).collect::<Vec<_>>().join("; "),
            "learn" => {
                let t = tome(w[1]).unwrap();
                self.learn(t, true);
                format!("knows it {} gold {}", self.s.knows(t.id), self.s.u("gold"))
            }
            "dead" => self.foes.iter().filter(|f| f.c.dead).map(|f| format!("{} {}: {:.0} of {:.0} by me", f.key, f.c.name, f.c.by_me, f.c.max)).collect::<Vec<_>>().join(", "),
            "till" => {
                let k = format!("{}.till", Play::lot_key(n(1) as usize));
                format!("till {} paid {} day {}", self.s.get(&k), self.s.get(&format!("{}.paid", Play::lot_key(n(1) as usize))), self.s.get("day"))
            }
            "carve" => {
                let p = self.men[0].pos;
                let Some(i) = (0..self.foes.len()).filter(|i| self.foes[*i].c.dead && !self.foes[*i].c.carved).min_by(|a, b| (self.foes[*a].c.pos - p).flat().total_cmp(&(self.foes[*b].c.pos - p).flat())) else { return "nothing to carve".into() };
                self.work = Some(wilds::Work::Butcher(self.foes[i].c.id));
                self.odd_deed(0, "do.butcher", 1);
                format!("{:?}", self.s.all("bag.").collect::<Vec<_>>())
            }
            "tell" => format!("{:?} {:?}", self.toast, self.notices.iter().map(|n| (&n.title, &n.lines)).collect::<Vec<_>>()),
            "get" => format!("{} = {}", w[1], self.s.get(w[1])),
            "word" => format!("{} = {:?}", w[1], self.s.word(w[1])),
            "ask" => {
                self.outbox.push(Say::Invite { to: other, duel: w[1] == "duel" });
                "asked".into()
            }
            "yes" => {
                self.outbox.push(Say::Answer { to: other, duel: w[1] == "duel", yes: true });
                "answered".into()
            }
            "wound" => {
                // a blow from the other player, if there is a quarrel, or else from nobody
                let who = self.man_of(other).map_or(Who::None, Who::Man);
                let foe = w.get(2) == Some(&"them");
                if foe && !self.quarrel(who) {
                    return "they cannot hurt each other".into();
                }
                self.men[0].immune = 0.0;
                let r = self.hurt(0, n(1), Hit { src: if foe { who } else { Who::None }, ..Default::default() });
                format!("{r:?} life {:.0}", self.men[0].life)
            }
            "knock" => {
                self.knocked = Some(0.0);
                let f = &mut self.men[0];
                (f.alive, f.down_t) = (false, OUT_COLD);
                f.play(&DIE, 1.0);
                "out cold".into()
            }
            "bodies" => {
                // whoever stands nearest, and on which side of the hero
                let (p, d) = (self.men[0].pos, Vec3::heading(self.view.yaw));
                let f = self.folk.iter().filter(|f| f.c.active && !f.hidden()).min_by(|a, b| (a.c.pos - p).flat().total_cmp(&(b.c.pos - p).flat()));
                f.map_or("nobody".into(), |f| format!("{} is {:.2} m away, {:.2} ahead, hero at {:.2} {:.2} speed {:.1}", f.d.name, (f.c.pos - p).flat(), (f.c.pos - p).dot(d), p.x, p.z, self.men[0].vel.flat()))
            }
            "charge" => {
                // three metres in front of somebody who stands there, so far to one side
                let p = self.men[0].pos;
                let f = self.folk.iter().filter(|f| f.c.active && !f.hidden() && f.vel.flat() < 0.1 && (w[1] == "any" || f.d.role == w[1])).min_by(|a, b| (a.c.pos - p).flat().total_cmp(&(b.c.pos - p).flat()));
                let Some((q, y)) = f.map(|f| (f.c.pos, f.c.yaw)) else { return "nobody".into() };
                self.men[0].pos = q + Vec3::heading(y) * 3.0 + v3(y.cos(), 0., -y.sin()) * n(2);
                self.view.yaw = y + PI;
                "ready".into()
            }
            "state" => format!("alive {} life {:.0} knocked {:?} fallen {:.1} duel {:?} open {:?} doing {:?}", self.men[0].alive, self.men[0].life, self.knocked, self.fallen, self.net.as_ref().and_then(|n| n.duel), self.open != Page::None, self.men[0].action.as_ref().map(|a| a.skill)),
            "accept" => {
                let l = self.board();
                let q = l.into_iter().find(|q| q.bounty == (w[1] == "bounty") && self.allowed(q.rank)).unwrap();
                let ok = self.accept(&q);
                self.share_quest(&q);
                format!("accepted {} {ok}", q.title)
            }
            "claim" => {
                let q = self.accepted().remove(0);
                self.claim(&q);
                format!("claimed {}", q.title)
            }
            "board" => format!("{:?}", self.board().iter().filter(|q| q.bounty).map(|q| (q.id, &q.title)).collect::<Vec<_>>().len()),
            "offers" => format!("{:?}", self.net.as_ref().unwrap().offers),
            "rent" => format!("rented {}", self.rent(n(1) as usize)),
            "furnish" => {
                self.s.fits(furniture::LOTS[n(1) as usize].id);
                self.s.add("gold", -(furniture::FURNITURE[furniture::furniture(w[2]).unwrap()].price as f64));
                self.refurnish(n(1) as usize, |l| l.push(furniture::Piece { k: furniture::furniture(w[2]).unwrap(), x: 0.0, z: 0.0, r: 0.0, y: 0.0, w: 0, c: 0 }));
                "furnished".into()
            }
            "shelve" => format!("shelved {}", self.shelve(n(1) as usize, w[2], n(3) as u32)),
            "room" => format!("{:?} {:?} by {:?}", self.room(n(1) as usize).map(|r| r.items.len()), self.shelf_stock(n(1) as usize), self.tenant(n(1) as usize)),
            "purchase" => {
                self.buy_in(n(1) as usize, w[2]);
                format!("{} in the bag", self.s.have(w[2]))
            }
            "chest" => {
                let i = n(1) as usize;
                let c = CHESTS[i];
                self.place(0, c[0], c[1] + 1.5);
                if w.len() > 2 {
                    self.open_chest(i);
                }
                format!("chest {} lid {}", self.s.get(&format!("chest.{i}")), self.s.get(&format!("lid.{i}")))
            }
            "fell" => {
                let g = self.w.flora.growing(self.men[0].pos, 60.0, &[Plant::Pine, Plant::Broad]).unwrap();
                self.w.flora.fell(&g, true, &mut self.w.solids);
                let day = self.s.get("day");
                self.s.set(&plant(&g, "felled"), day + 3.0);
                format!("felled {:?} {} at {:.0} {:.0}", g.key, g.n, g.pos.x, g.pos.z)
            }
            "standing" => {
                let mut l: Vec<String> = Vec::new();
                for k in self.s.all("felled.").map(|k| k.0.to_string()) {
                    let (at, i) = k.split_once('.').unwrap();
                    let (x, z) = at.split_once(',').unwrap();
                    l.push(format!("{k}: {:?}", self.w.flora.gone((x.parse().unwrap(), z.parse().unwrap()), i.parse().unwrap())));
                }
                format!("{l:?}")
            }
            "folk" => {
                let p = self.men[0].pos;
                let mut l: Vec<_> = self.folk.iter().map(|f| ((f.c.pos - p).flat(), format!("{} {}{} at {:.1} {:.1} hp {:.0} {:?} {:?}", f.c.name, if f.ghost.is_some() { "ghost" } else { "mine" }, if f.c.dead { " dead" } else { "" }, f.c.pos.x, f.c.pos.z, f.c.hp, f.state, f.line.map(|l| l.0)))).collect();
                l.sort_by(|a, b| a.0.total_cmp(&b.0));
                l.into_iter().take(n(1) as usize).map(|l| l.1).collect::<Vec<_>>().join("\n    ")
            }
            "talk" => {
                let p = self.men[0].pos;
                let i = (0..self.folk.len()).filter(|i| !self.folk[*i].c.dead).min_by(|a, b| (self.folk[*a].c.pos - p).flat().total_cmp(&(self.folk[*b].c.pos - p).flat())).unwrap();
                self.address(i);
                format!("talks to {}", self.folk[i].c.name)
            }
            "hit" => {
                // the nearest one of a sort takes a blow from the hero
                let p = self.men[0].pos;
                let who = match w[1] {
                    "folk" => self.folk.iter().filter(|f| !f.c.dead && f.role == folk::Role::Plain).min_by(|a, b| (a.c.pos - p).flat().total_cmp(&(b.c.pos - p).flat())).map(|f| f.who()),
                    k => self.foes.iter().filter(|f| !f.c.dead && match &f.sort { Sort::Animal(_) => k == "animal", Sort::Dragon(_) => k == "dragon", Sort::Monster(_) => k == "monster", _ => false }).min_by(|a, b| (a.c.pos - p).flat().total_cmp(&(b.c.pos - p).flat())).map(|f| f.who()),
                };
                let Some(who) = who else { return "nobody".into() };
                let was = self.elsewhere(who);
                let did = self.take(who, n(2), Hit { src: Who::Man(0), ..Default::default() });
                format!("{} elsewhere {was} took {did:?}, wanted {}", self.name_at(who), self.wanted.len())
            }
            "dragons" => self.foes.iter().filter_map(|f| if let Sort::Dragon(d) = &f.sort { Some(format!("{}:{}{:?} hp {:.0} at {:.0} {:.0} up {:.0}{}{}", d.i, if f.ghost.is_some() { "ghost " } else { "mine " }, d.way, f.c.hp, f.c.pos.x, f.c.pos.z, f.c.air, if f.c.active { "" } else { " away" }, if f.c.dead { " dead" } else { "" })) } else { None }).collect::<Vec<_>>().join("\n    "),
            "lives" => self.lives.iter().enumerate().map(|(i, l)| format!("{}{} {} at {:.0} {:.0}{}", party::RIVALS[i].name, if self.looked_after(i) { " (theirs)" } else { "" }, l.task, l.x, l.z, if l.f.is_some() { " here" } else { "" })).collect::<Vec<_>>().join("\n    "),
            "hero" => format!("life {:.0} of {:.0} gold {} level {} alive {} at {:.1} {:.1} target {:?}", self.men[0].life, self.men[0].max, self.s.u("gold"), self.s.level(), self.men[0].alive, self.men[0].pos.x, self.men[0].pos.z, self.men[0].target),
            "camp" => {
                let p = self.men[0].front(3.0, 0.0);
                self.camp.fire = Some((self.ground(p), 300.0));
                let q = self.ground(self.men[0].front(6.0, 0.0));
                self.pitch(q, 0.5);
                "pitched".into()
            }
            "concert" => format!("{:.1?}", self.concert()),
            "camps" => format!("{:?} {:?}", self.others_fires().collect::<Vec<_>>(), self.others_tents().collect::<Vec<_>>()),
            "champion" => {
                self.duel(n(1) as usize);
                format!("in the ring {}", self.bout.is_some())
            }
            "challenge" => {
                self.challenge(n(1) as usize, None);
                format!("in the ring {}", self.bout.is_some())
            }
            "break" => {
                self.break_pact();
                for _ in 0..80 {
                    self.raid_t = 0.0;
                    self.wrath(0.01);
                }
                format!("the way {:?}", self.way)
            }
            "loot" => {
                self.loot_coffer(n(1) as usize);
                format!("gold {}", self.s.u("gold"))
            }
            "mine" => {
                while self.deep.as_ref().is_some_and(|d| d.nodes.len() > n(1) as usize) {
                    if self.mine_at(n(1) as usize).is_some() {
                        break;
                    }
                }
                "mined".into()
            }
            "floor" => self.deep.as_ref().map_or("above".into(), |d| format!("ore {} coffers {:?} open {} gold {}", d.nodes.len(), d.chests.iter().map(|c| c.2).collect::<Vec<_>>(), d.clear, self.s.u("gold"))),
            k => format!("what is {k}?"),
        }
    }
    /// Whether something has happened yet, for testing.
    pub fn is_so(&self, what: &str) -> bool {
        let Some(n) = &self.net else { return true };
        match what {
            "company" => self.men.iter().any(|m| m.peer.is_some() && m.key == 0),
            "asked" => !n.asks.is_empty(),
            "duel" => n.duel.is_some(),
            "peace" => n.duel.is_none(),
            "awake" => self.knocked.is_none(),
            _ => true,
        }
    }
    /// Who and what is here, for testing.
    pub fn summary(&self) -> String {
        let Some(n) = &self.net else { return "alone".into() };
        let men: Vec<String> = self.men.iter().filter(|m| m.peer.is_some()).map(|m| format!("{}{} at {:.1} {:.1} life {:.0} doing {:?}", if m.key != 0 { "+" } else { "" }, m.name, m.pos.x, m.pos.z, m.life, m.action.as_ref().map(|a| a.skill))).collect();
        let f = |ghost: bool| self.foes.iter().filter(|f| f.key != 0 && f.ghost.is_some() == ghost && f.c.active).map(|f| format!("{}:{}{:.0}@{:.0},{:.0}", if f.key < BELOW { f.key.to_string() } else { format!("{} {}", f.c.name, f.key) }, if f.c.dead { "dead " } else { "" }, f.c.hp, f.c.pos.x, f.c.pos.z)).collect::<Vec<_>>();
        let folk = |ghost: bool| self.folk.iter().filter(|f| f.ghost.is_some() == ghost).count();
        let rivals: Vec<usize> = (0..self.lives.len()).filter(|i| n.mine(RIVAL + *i as u32)).collect();
        format!("{}: near {} own {} party {:?} duel {:?} | players {men:?} | mine {:?} | ghosts {:?} | folk {} mine {} ghosts | rivals {rivals:?} | chat {:?}", n.name, n.near.len(), n.own.len(), n.party, n.duel, f(false), f(true), folk(false), folk(true), n.chat.iter().map(|c| format!("{}:{}", c.who, c.text)).collect::<Vec<_>>())
    }
}
