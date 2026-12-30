//! Buying and selling, schools, crafts, camp and one's own shop: the pages where gold changes hands.

use super::craft::*;
use super::furniture::LOTS;
use lore::places::HOUSES;
use super::kinds::*;
use super::panels::*;
use super::party::*;
use super::sheet::*;
use super::shop::thousands as money;
use super::trade::*;
use super::wilds::{RODS, TOOLS};
use super::party::ARENA;
use super::sheet::Block;
use super::*;

/// The shops of the other lands have the same goods but other names, and another temper.
fn local(realm: &str, kind: &str) -> Option<(&'static str, &'static str)> {
    Some(match (realm, kind) {
        ("elf", "tomes") => ("Starlit Scrolls", "“These are copies. The originals are still being written.”"),
        ("elf", "weapons") => ("Silverleaf Arms", "“We only made one sword this century. It is a very good one.”"),
        ("elf", "armour") => ("The Woven Moon", "“It weighs nothing. That is how you know it was expensive.”"),
        ("elf", "potions") => ("Dewdrop Remedies", "“Sip. Do not gulp. The last one who gulped is a birch now.”"),
        ("beast", "tomes") => ("Spirit Stones", "“Stones remember better than paper. And goats do not eat them.”"),
        ("beast", "weapons") => ("Claw & Edge", "“You have no claws? Poor thing. Here, buy some.”"),
        ("beast", "armour") => ("Thick Hides", "“Everything here died of old age. Mostly.”"),
        ("beast", "potions") => ("Old Roots", "“Tastes like dirt. Works like thunder.”"),
        ("human", "tomes") => ("Driftwood Books", "“They wash ashore. I dry them. Some pages are more of a suggestion.”"),
        ("human", "weapons") => ("The Last Anvil", "“Last smithy before the end of the world. I put that on the sign. Too long.”"),
        ("human", "armour") => ("Oilskin & Mail", "“Keeps out swords, rain and small talk.”"),
        ("human", "potions") => ("Salt & Tonic", "“If it burns, it is working. If it sings, put it back.”"),
        _ => return None,
    })
}
fn homely(kind: &str) -> &'static str {
    match kind {
        "weapons" => "“The capital has fancier ones. Mine have been used.”",
        "armour" => "“If it fits, it is yours. If it does not, breathe in.”",
        "potions" => "“Local recipe. The river does most of the work.”",
        _ => "“Second-hand spells. Some still have the previous wizard’s notes.”",
    }
}
const GOSSIP: [&str; 7] = ["Dragons watch your feet. If you always roll left, they breathe left.", "Fire on acid goes boom. Ask any alchemist with eyebrows. If you find one.", "Lights in the ruins off the old roads. Somebody ought to look. Not me.", "Hild once parried a cart.", "The Undefeated is not a title. It is her name. Her parents were confident.", "An orc general blows his horn when he is scared. Do not tell him I said so.", "A Phoenix Tear in your pocket is worth ten in your will."];
fn need_text(p: &Play, l: &[(&str, u32)]) -> String {
    l.iter().map(|(k, n)| {
        let name = match *k {
            "@meat" => "raw meat".to_string(),
            "@fish" => "raw fish".to_string(),
            k => item_name(k),
        };
        let t = format!("{n} {name}");
        if p.larder(k) >= *n { good(t) } else { bad(t) }
    }).collect::<Vec<_>>().join(", ")
}

impl Play {
    /// Name and greeting of the shop one stands in, when it is not the one in the capital.
    fn abroad(&self, kind: &str) -> Option<(String, String)> {
        let f = self.host_folk()?;
        if !f.d.sign.is_empty() {
            return Some((f.d.sign.into(), homely(kind).into()));
        }
        local(f.realm, kind).map(|l| (l.0.into(), l.1.into()))
    }
    fn names(&self, kind: &str, title: &str, line: &str) -> (String, String) {
        self.abroad(kind).unwrap_or((title.into(), line.into()))
    }
    pub fn shop_page(&mut self, shop: &str) -> Page {
        match shop {
            "reception" => Page::Reception,
            "broker" => Page::Broker,
            "steward" => Page::Steward,
            "tomes" => Page::Tomes,
            "potions" => Page::Potions,
            "weapons" => Page::Smithy(true),
            "armour" => Page::Smithy(false),
            "inn" => Page::Inn,
            "lodge" => Page::Lodge,
            "stable" => Page::Stable,
            "trainer" => Page::Trainer,
            "arena" => Page::Arena,
            "master" => Page::Teacher,
            "angler" => Page::Angler,
            "draper" => Page::Draper,
            "lessons" => Page::Fireside,
            _ => {
                let t = self.host_folk().map_or("Market stall".into(), |f| if shop == "cook" { f.d.sign.to_string() } else if f.d.title.is_empty() { f.c.name.clone() } else { f.d.title.to_string() });
                let (kind, line) = match shop {
                    "fruit" => ("fruit", "“Squeeze them all you like. Then buy the one you squeezed.”"),
                    "greens" => ("greens", "“Straight out of the ground. I left some of the ground on, so you can tell.”"),
                    "bakery" => ("bakery", "“Up at three every morning. It shows in me, not in the bread.”"),
                    "dairy" => ("dairy", "“The red one is mild. The yellow one is not. Nobody has come back about the white one.”"),
                    "pots" => ("pots", "“You pay for what is in the jug. Bring the jug back, or do not. I make jugs.”"),
                    "flowers" => ("flowers", "“For somebody you like? Or somebody you have to apologise to? Same flowers.”"),
                    "store" => ("store", "“Everything on this counter has grown within sight of it, but for the bread and the ale. And bring us wood and stone, if you have any. We are building.”"),
                    "stewpot" => ("stewpot", "“Is good. Is hot. Is mostly not goblin.”"),
                    "cook" => ("kitchen", "“Fresh this morning. Some of it was fresh yesterday morning, too. Hunters bring what they catch, and I pay for it.”"),
                    // nobody sells what they were never meant to have
                    _ => return Page::None,
                };
                Page::Trade(kind, t, line.into(), false)
            }
        }
    }
    pub fn market_sheet(&mut self, page: Page) -> Option<Sheet> {
        let closed = self.hunted();
        let turned_away = |p: &Play, who: String| Some(Sheet::new(who, vec![Block::P("“I do not serve people who are being chased by the guards. Come back when you are boring again.”".into())], vec![button("Leave", |p: &mut Play| p.close())])).filter(|_| !p.outcast() || p.hunted());
        if closed {
            let who = match &page {
                Page::Trade(_, t, ..) => Some(t.clone()),
                Page::Potions => Some(self.host_name("Juniper")),
                Page::Tomes => Some(self.host_name("Professor Quill")),
                Page::Trainer | Page::Techniques => Some(self.master_at_arms()),
                Page::Smithy(w) => Some(self.host_name(if *w { "Hakon" } else { "Madame Plume" })),
                Page::Inn => Some(self.host_name("Old Tam")),
                Page::Lodge => Some(self.host_name("The innkeeper")),
                Page::Stable => Some("Fenna".into()),
                Page::Broker => Some(self.host_name("Rook")),
                Page::Teacher | Page::Steward => Some(self.host_name("Steward")),
                Page::Draper => Some("Draper".into()),
                Page::Angler => Some("Fishmonger".into()),
                Page::Lot(_) => Some("The landlord".into()),
                _ => None,
            };
            if let Some(w) = who {
                return turned_away(self, w);
            }
        }
        Some(match page {
            Page::Trade(kind, title, intro, sell) => self.trade_page(kind, title, intro, sell),
            Page::Potions => {
                let (title, line) = self.names("potions", "The Bubbling Cauldron", "“Red is for bleeding, blue is for thinking. If it is moving, that is normal.”");
                if self.abroad("potions").is_none() {
                    return Some(self.trade_page("apothecary", title, format!("{line} “I brew what I can, but I am slow, and mine come out thin. Bring me better ones and I will pay.”"), self.selling));
                }
                self.trade_page("apothecary", title, line, self.selling)
            }
            Page::Tomes => {
                let mine = Save::scholar(self.men[0].cls.id);
                let far = self.abroad("tomes");
                let title = far.as_ref().map_or("The Inkwell Arcanum".into(), |f| f.0.clone());
                let line = match (&far, mine) {
                    (Some(f), true) => f.1.clone(),
                    (Some(_), false) => "“Nothing here for people who swing things. Ask in the Training Yard. They shout, but they teach.”".into(),
                    (None, true) => "“Every tome teaches one thing, once. Read it aloud, away from curtains.”".into(),
                    _ => "“For you? These are books, dear. The people who hit things learn from Captain Hild, in the Training Yard by the south gate.”".into(),
                };
                self.school(true, title, line, mine, None)
            }
            Page::Techniques => {
                let mine = !Save::scholar(self.men[0].cls.id);
                let who = self.master_at_arms();
                self.school(false, format!("{who}’s techniques"), if mine { "“Talent is what lazy people call practice. Show me you can do the basics, and I will show you something better.”" } else { "“You hold that like a book. Quill at The Inkwell Arcanum teaches your kind. But the crystals and the targets are yours to blow up.”" }.into(), mine, None)
            }
            Page::Fireside => {
                let mine = !Save::scholar(self.men[0].cls.id);
                self.school(!mine, "Lessons by the fire".into(), if mine { "“The Captain in the city teaches you to win. I teach you to leave. Alive. It costs the same.”" } else { "“Stolen pages, mostly. The spelling is bad. The fire is real.”" }.into(), true, None)
            }
            Page::Teacher => {
                let (who, realm) = self.host_folk().map_or(("Master".into(), "elf"), |f| (f.c.name.clone(), f.realm));
                let cls = self.men[0].cls.id;
                let master = if realm == "elf" { "elf" } else { "beast" };
                let mine = LIBRARY.iter().any(|t| t.cls == cls && t.master == master);
                let line = match (master, mine) {
                    ("elf", true) => "“You have come a long way to stand very still. Good. That is the first lesson. There is only one more.”",
                    ("elf", false) => "“Our arts are of the bow, the staff and the root. Yours is a louder road. Stormpaw in Thornfang walks it.”",
                    (_, true) => "“You fight like a house cat. I can make you fight like a cat.”",
                    _ => "“You are a thinking one. Go to Master Erendil in Sylvanor. Tell him he still owes me a fish.”",
                };
                self.school(false, who, line.into(), mine, Some(master))
            }
            Page::Trainer => self.trainer(),
            Page::Smithy(w) => self.smithy(w),
            Page::Tools(rods) => self.tools_page(rods),
            Page::Angler => {
                let l = self.rods();
                Sheet::new("The Wet Wager", vec![Block::P("“People laugh at the price. Then they see what lives down there. Then they pay.”".into()), self.wallet(), Block::Soft("Stand at the water’s edge and press O to cast. When the float dives, press E or attack at once. Then hold the button to reel in, and let go before the line snaps. Better rods reach rarer fish.".into()), Block::List(l)], vec![button("Buy and sell fish", |p| p.go(Page::Trade("fishery", "The Wet Wager".into(), "“Fresh? I will be the judge of fresh.”".into(), p.selling)))]).wide()
            }
            Page::Draper => self.draper(),
            Page::Inn => Sheet::new("The Sleeping Griffin", vec![Block::P("“Follow me around the counter for your key. Log out at the guest bed for a rested bonus once per stay.”".into()), self.wallet()], vec![
                button(if self.inn_key() { "Room rented · key in bag" } else { "Rent room · 24 game hours · 40 gold" }, Play::rent_inn)
                    .off(self.inn_key() || self.inn_walk != 0),
                button("Sit down · stew and water · 12 gold", Play::dine),
                button("Food and drink", |p| p.go(Page::Trade("kitchen", "The kitchen at the Griffin".into(), "“Hunters bring it in, I cook it, you eat it. If the hunters are slow, so is the kitchen. Bring me meat and I will pay for it.”".into(), false))),
                button("Use the kitchen · 5 gold", |p| {
                    if p.pay(5) {
                        p.go(Page::Kitchen);
                    }
                }),
                button("Gossip", |p| {
                    let i = p.rng.below(GOSSIP.len());
                    p.go(Page::Gossip(i));
                }),
            ]),
            Page::Gossip(i) => Sheet::new("Gossip", vec![Block::P(format!("Old Tam leans in. “{}”", GOSSIP[i]))], vec![button("Another one", move |p| {
                let j = (i + 1 + p.rng.below(GOSSIP.len() - 1)) % GOSSIP.len();
                p.turn_to(Page::Gossip(j));
            })]),
            Page::Stable => {
                let l = HORSES.iter().map(|h| {
                    let own = self.s.on(&format!("horses.{}", h.id));
                    let on = self.s.word("horse") == h.id;
                    row(h.name, h.desc, if on { "Your horse".into() } else if own { "Ride this one".into() } else { format!("{} gold", money(h.price as f64)) }, move |p| {
                        if !own {
                            if !p.buys(&format!("horses.{}", h.id), h.price) {
                                return;
                            }
                            p.s.set(&format!("horses.{}", h.id), 1.0);
                            p.snd("neigh", None, 1.0);
                        }
                        p.s.say("horse", h.id);
                        p.store();
                    }).now(on).gem([0x8a5234, 0x3a3540, 0xe6dfd0, 0xa5714a][h.colour.min(3)], 0x6b4538)
                }).collect();
                Sheet::new("Hoof & Halter", vec![Block::P("“They are all good horses. Some of them are also good people.”".into()), self.wallet(), Block::Soft("Call your horse with Y anywhere outdoors.".into()), Block::List(l)], vec![])
            }
            Page::Arena => self.arena_page(),
            Page::Bets(a, c) => {
                let (n, m) = (RIVALS[a].name, RIVALS[c].name);
                let (la, lc) = (self.rival_level(a), self.rival_level(c));
                let bet = move |on: Option<usize>| move |p: &mut Play| {
                    p.s.why("wager");
                    if on.is_some() && !p.pay(50) {
                        return;
                    }
                    p.s.why("");
                    p.close();
                    p.watch(a, c, on.map(|o| (o, 50)));
                    p.place(0, ARENA.0, ARENA.1 - 17.5);
                    p.men[0].yaw = 0.0;
                    p.view.yaw = 0.0;
                };
                let l = vec![
                    row(format!("50 gold on {n}"), format!("Rating {}", self.elo(Some(a)).round()), "Double or nothing", bet(Some(a))),
                    row(format!("50 gold on {m}"), format!("Rating {}", self.elo(Some(c)).round()), "Double or nothing", bet(Some(c))),
                    row("Just watch", "The sausages are good", "", bet(None)),
                ];
                Sheet::new("Place your bets", vec![Block::P(format!("“Tonight: {}, level {la}, against {}, level {lc}!”", b(n), b(m))), self.wallet(), Block::List(l)], vec![])
            }
            Page::Steward => self.steward(),
            Page::Tour => {
                let king = self.host_folk().is_none_or(|f| f.d.court == "empire");
                let l: &[&str] = if king { &["“Straight ahead, the Grand Foyer. Beyond it the Throne Room, where the King sits and the Queen decides.”", "“To the west: the Banquet Hall, then the Royal Library, then the War Council. To the east: the Hall of Heroes, the Music Salon and the Royal Chambers. You did not hear about the chambers from me.”", "“The Treasury does not exist. It is behind the War Council.”"] } else { &["“The hall, the throne, a study and a bedroom. We are not the King. We manage.”"] };
                Sheet::new("A short tour", l.iter().map(|t| Block::P(t.to_string())).collect(), vec![])
            }
            Page::Lodge => {
                let (place, name) = self.lodging().unwrap_or((0.0, "A bed for the night"));
                let rented = self.inn_key() && self.s.get("inn.camp") == place;
                let host = place > 1.0;
                let mut opts = vec![if rented {
                    button("Rest and log out", |p| p.go(Page::Rest(true))).off(!self.at_rented_bed())
                } else {
                    button("Rent a bed · 24 game hours · 40 gold", |p| {
                        let Some((place, _)) = p.lodging() else { return };
                        if p.inn_key() || !p.hands_free() || !p.pay(40) { return; }
                        let until = p.s.get("day") + p.s.get("clock") + 1.0;
                        p.s.set("inn.camp", place);
                        p.s.set("inn.until", until);
                        p.s.set("inn.used", 0.0);
                        p.store();
                    }).off(self.inn_key() || place == 0.0)
                }];
                if host {
                    opts.push(button("Sit down · stew and water · 12 gold", Play::dine));
                    opts.push(button("Food and drink", move |p| p.go(Page::Trade("kitchen", format!("The kitchen at {name}"), "“What the land gives, and what the hunters bring. Bring me meat and I will pay for it.”".into(), false))));
                    opts.push(button("Use the kitchen · 5 gold", |p| {
                        if p.pay(5) {
                            p.go(Page::Kitchen);
                        }
                    }));
                }
                Sheet::new(name, vec![self.wallet(), Block::P(if rented {
                    format!("Your bed is yours for another {:.1} hours.{}", self.inn_hours(), if host { " The beds are behind the curtain. Stand beside one to rest and log out." } else { "" })
                } else if self.inn_key() {
                    let other = self.s.get("inn.camp") as usize;
                    format!("You still have a bed at {}.", if other == 0 { "the Sleeping Griffin" } else if other == 1 { "Cinderhollow" } else { HOUSES.get(other - 2).map_or("another inn", |h| h.name) })
                } else { "One bed for 24 game hours. Rest there to log out and wake refreshed.".into() })], opts)
            }
            Page::Broker => self.broker(),
            Page::Guard => self.guard_page(),
            Page::Kitchen => self.kitchen(),
            Page::Brew => self.brew_page(),
            Page::Forge(cls, weapon) => self.forge_page(cls, weapon),
            Page::Rest(guest) => Sheet::new("Rest and log out", vec![Block::P(if guest && !self.s.on("inn.used") {
                "Return with full health and class resource, plus 25% faster health recovery outside combat for ten minutes. Once per rental. Time will not skip ahead."
            } else { "Exit to the title screen. Time will not skip ahead." }.into())],
                vec![button("Exit", move |p| p.bed_logout(guest)), button("Stay awake", |p| p.close())]),
            Page::Lot(l) => self.lot_page(l),
            Page::EndLease(l) => Sheet::new("End the lease?", vec![Block::P("Your goods and the till come with you. The furniture stays.".into())], vec![button("Keep the shop", |p| p.back()), button("End it", move |p| {
                p.leave_shop(l);
                p.close();
            })]),
            Page::Shelves(l) => self.shelves_page(l),
            Page::Visit(l) => self.visit_page(l),
            _ => return None,
        })
    }

    // ---------- buying and selling ----------
    fn trade_page(&mut self, kind: &'static str, title: String, intro: String, sell: bool) -> Sheet {
        let guild = kind == "guild";
        let sell = sell || guild;
        let purse = self.purse(kind);
        let mut body = vec![Block::P(intro), Block::Soft(format!("You have {} gold. The till holds {} gold{}.", money(self.s.get("gold")), b(money(purse)), if guild { ", and the Guild earns it back by selling on to the shops in town" } else { "" }))];
        let turn = move |on: bool| move |p: &mut Play| {
            p.selling = on;
            if let Page::Trade(.., s) = &mut p.open {
                *s = on;
            }
        };
        if !guild {
            if matches!(kind, "stewpot" | "flowers" | "pots") {
                body.push(Block::Soft("This stall only sells goods.".into()));
            } else {
                body.push(Block::Tabs(vec![button("Buy", turn(false)).on(!sell), button("Sell", turn(true)).on(sell)]));
            }
            let p = self.men[0].pos;
            if (p.x + 82.).hypot(p.z + 19.) < 16. && lore::trade::goods(kind).is_some() {
                let member = self.s.on("merchant");
                body.push(Block::Tabs(vec![if member {
                    button("Merchant Guild · sell goods", |p| p.go(Page::Trade("guild", "Merchant Guild".into(), "We buy across trades at member prices.".into(), true)))
                } else {
                    button("Join Merchant Guild · sell at member prices", |p| p.join_guild("merchant"))
                }]));
            }
        }
        if let Some(t) = self.supplies(kind, sell) {
            body.push(Block::Soft(t));
        }
        let mut cards = Vec::new();
        if !sell {
            for (id, n) in self.stock_of(kind) {
                let c = self.buy_price(kind, &id);
                let lv = item(&id).map_or(1, |i| i.lv);
                let low = lv > self.s.level();
                let have = self.s.have(&id);
                let mut text = if low { format!("From level {lv}.") } else { item_desc(&id) };
                if have > 0 {
                    text += &format!(" You carry {have}.");
                }
                let buy = |n: u32| {
                    let id = id.clone();
                    move |p: &mut Play| {
                        if p.s.get("gold") < c as f64 {
                            p.pay(c);
                            return;
                        }
                        let got = p.buy_from(kind, &id, n);
                        if got > 0 && item(&id).is_some_and(|i| i.uses) && p.s.belted(&id).is_none() {
                            if let Some(i) = p.s.free_key() {
                                p.s.put_on_belt(i, &id);
                            }
                        }
                    }
                };
                let mut acts = vec![button(format!("{} gold", money(c as f64)), buy(1)).off(low)];
                if n > 4 {
                    acts.push(button("Buy 5", buy(5)).off(low));
                }
                cards.push(Card { title: item_name(&id), note: format!("{n} left"), text, acts, id });
            }
        } else {
            let mut l: Vec<(String, u32)> = self.s.all("bag.").filter(|i| i.1 > 0.0 && worth(i.0) > 0 && takes(kind, i.0)).map(|i| (i.0.to_string(), i.1 as u32)).collect();
            l.sort_by_key(|i| std::cmp::Reverse(worth(&i.0)));
            let stock = self.stock_of(kind);
            for (id, n) in l {
                let c = self.sell_price(kind, &id);
                let has = stock.iter().find(|s| s.0 == id).map_or(0, |s| s.1);
                let sell = |n: u32| {
                    let id = id.clone();
                    move |p: &mut Play| {
                        let (sold, _) = p.sell_to(kind, &id, n);
                        if sold == 0 {
                            p.tell("They cannot afford it right now. Come back when the till has filled up.");
                        } else if sold < n {
                            p.tell(format!("They could only pay for {sold}."));
                        }
                    }
                };
                let mut acts = vec![button(format!("Sell 1 · {}", money(c as f64)), sell(1)).off(purse < c as f64)];
                if n > 1 {
                    acts.push(button(format!("Sell {n}"), sell(n)).off(purse < c as f64));
                }
                cards.push(Card { title: item_name(&id), note: String::new(), text: format!("{n} in your bag. They have {has} already."), acts, id });
            }
        }
        body.push(match (cards.is_empty(), sell) {
            (true, true) => Block::P("Your bag holds nothing they would pay for.".into()),
            (true, false) => Block::P("The shelves are empty. The suppliers are slow. Perhaps you know somebody faster.".into()),
            _ => Block::Cards(cards),
        });
        Sheet::new(title, body, vec![]).wide()
    }
    /// Pays for something one only buys once.
    pub(super) fn buys(&mut self, k: &str, n: u32) -> bool {
        self.s.why(format!("own {k}"));
        self.pay(n)
    }
    fn tools_page(&mut self, rods: bool) -> Sheet {
        let l = TOOLS.iter().map(|t| {
            let (id, name, price) = (t.0, t.1, t.2);
            let skin = id == "waterskin";
            let own = if skin { self.s.get("skins") >= 4.0 } else { self.s.on(&format!("tools.{id}")) };
            row(name, t.3, if own { "You have it".into() } else { format!("{} gold", money(price as f64)) }, move |p| {
                if !p.buys(&if skin { "skins".into() } else { format!("tools.{id}") }, price) {
                    return;
                }
                if skin {
                    p.s.add("skins", 1.0);
                    let v = (p.s.get("skin") + 3.0).min(p.skin_max());
                    p.s.set("skin", v);
                } else {
                    p.s.set(&format!("tools.{id}"), 1.0);
                }
                p.snd("equip", None, 1.0);
                p.tell(format!("{name} bought."));
                p.store();
            }).now(own).off(own)
        }).collect();
        let mut body = vec![Block::P("“Steel for people who work. An axe never asked anybody how they feel.”".into()), self.wallet(), Block::List(l)];
        if rods {
            body.push(Block::Head("Fishing rods".into()));
            body.push(Block::List(self.rods()));
        }
        Sheet::new("Tools", body, vec![]).wide()
    }
    fn rods(&self) -> Vec<Row> {
        let mine = self.s.u("rod") as usize;
        RODS.iter().enumerate().map(|(i, r)| {
            let (own, old) = (mine == i + 1, i + 1 < mine);
            row(r.0, r.2, if own { "In your pack".into() } else if old { "Outgrown".into() } else { format!("{} gold", money(r.1 as f64)) }, move |p| {
                if p.buys("rod", r.1) {
                    p.s.set("rod", i as f64 + 1.0);
                    p.snd("equip", None, 1.0);
                    p.tell(format!("{} is yours. Stand by the water and press O.", r.0));
                    p.store();
                }
            }).now(own).off(own || old).gem([0xc9a45a, 0x9a6a44, 0x7fae58, 0x5b8fe0, 0xffd76a][i.min(4)], 0x6b4538)
        }).collect()
    }

    // ---------- schools ----------
    pub(super) fn learn(&mut self, t: &'static Tome, book: bool) {
        if !self.buys(&format!("learned.{}", t.id), t.gold) {
            return;
        }
        self.s.set(&format!("learned.{}", t.id), 1.0);
        let free = t.bindings().find(|k| self.s.word(&format!("slot.{}.{k}", t.cls)).is_empty());
        if let Some(k) = free {
            self.s.say(&format!("slot.{}.{k}", t.cls), t.id);
        }
        self.refit();
        self.snd("learn", None, 1.0);
        self.close();
        let (p, c) = (self.men[0].pos, self.men[0].cls);
        self.men[0].play(if book { &clips::INSPECT } else { &clips::ROAR }, 1.0);
        self.rune(p, 2.2, c.res_colour, 1.6, if c.id == "alchemist" { Paint::Alchemy } else { Paint::Magic }, 1.0);
        self.fx.pillar(p, 1.0, 5.0, c.res_colour, 0.9);
        let key = free.map_or(String::new(), |k| format!(", on {}", k.to_uppercase()));
        self.tell(format!("You learned {}{key}.", t.skill.name));
    }
    fn school(&mut self, book: bool, title: String, intro: String, mine: bool, master: Option<&'static str>) -> Sheet {
        let mut body = vec![Block::P(intro), self.wallet()];
        if !mine {
            return Sheet::new(title, body, vec![]);
        }
        let c = self.men[0].cls;
        let m = self.s.mastery(fighter::basic(c.id)).0;
        body.push(Block::Soft(format!("Your {} is at practice level {m} of 10.", c.basic.name)));
        let teaches = |t: &Tome| match master {
            Some(m) => t.master == m,
            None => t.master.is_empty() || self.s.knows(t.id),
        };
        let l = LIBRARY.iter().filter(|t| t.cls == c.id && teaches(t)).map(|t| {
            let k = self.s.knows(t.id);
            let ok = self.s.level() >= t.lv && m >= t.prac;
            let mut a = Art { icon: t.skill.icon, title: format!("{}{}", t.skill.name, if t.skill.ult { " · Ultimate" } else { "" }), text: format!("{}{}", t.skill.desc, self.cost_text(&t.skill)), soft: if k { "Learned".into() } else if ok { String::new() } else { self.where_from(t) }, boxed: true, have: k, faded: !k && !ok, grade: if k { self.letter(t.id) } else { None }, ..Default::default() };
            if k && matches!(self.s.word(&format!("gift.{}", t.id)), "F" | "E") {
                let cost = (t.gold as f32 * 0.6).round() as u32;
                a.acts.push(button(format!("Refine to D · {}", money(cost as f64)), move |p| {
                    p.s.why(format!("refine {}", t.id));
                    if p.pay(cost) {
                        p.s.why("");
                        p.s.say(&format!("gift.{}", t.id), "D");
                        p.snd("learn", None, 1.0);
                        p.close();
                        p.tell(format!("{} is now rank D.", t.skill.name));
                    }
                }));
            }
            if !k && ok {
                a.acts.push(button(format!("{} · {}", if book { "Buy tome" } else { "Train" }, money(t.gold as f64)), move |p| p.learn(t, book)));
            }
            a
        }).collect();
        body.push(Block::Arts(l, true));
        Sheet::new(title, body, vec![button("Class and skills", |p| p.go(Page::Skills))]).wide()
    }
    fn trainer(&mut self) -> Sheet {
        let c = self.men[0].cls;
        let (k, d) = (self.s.craft(c.id), self.s.craft("defence"));
        let busy = self.again.0 > 0.0 || self.bout.is_some() || self.drill.is_some();
        let lv = self.s.level() as i32;
        let l = PARTNERS.iter().enumerate().map(|(i, p)| {
            let n = self.s.u(&format!("spars.{i}"));
            row(p.name, format!("{}, level {}", class(p.cls).name, (lv + p.gap).max(1)), if n > 0 { format!("Beaten {n} ×") } else { "First blood to the ground".into() }, move |p| {
                p.close();
                p.spar_with(i);
            }).off(busy)
        }).collect();
        Sheet::new(self.master_at_arms(), vec![
            Block::P("“Out there you learn slowly, and it bites. In here you learn fast, and I shout. Pick one.”".into()),
            Block::Craft(c.craft.into(), k.0, k.1),
            Block::Craft("Defence".into(), d.0, d.1),
            Block::Soft("Each new combat craft level grants 2 Strength and 2 Agility. Craft raises damage by 1.2 % per level. Defence lowers damage taken by 0.8 %. Sparring teaches most, then targets, then dummies. Fighting monsters teaches too, but slowly.".into()),
            Block::Head("Spar".into()),
            Block::List(l),
        ], vec![button("Target drill, 45 seconds", |p| {
            p.close();
            p.start_drill();
        }).off(busy), button("Learn techniques", |p| p.go(Page::Techniques))]).wide()
    }

    // ---------- smiths ----------
    fn smithy(&mut self, weapon: bool) -> Sheet {
        let c = self.men[0].cls;
        let slot = if weapon { 'w' } else { 'a' };
        let mine = self.s.gear(c.id, slot);
        let (title, line) = if weapon { self.names("weapons", "Ironheart Arms", "“A sword is a promise. This one is mostly a promise to come back and buy a better one.”") } else { self.names("armour", "Plate & Thread", "“Darling, you are dressed for a funeral. Let us make sure it is not yours.”") };
        let names = if weapon { c.weapons } else { c.armours };
        let lv = self.s.level();
        let city=self.town();
        let day=self.s.u("day");
        let skill=lore::tables::LADDER[lore::equipment::skill(city,weapon)];
        let few = if lore::equipment::supply(&self.s, city) < 75 { " · little iron has come in, and there is less on the rack than usual" } else { "" };
        let line=format!("{line}   ·   Maker {skill} · new stock daily{few}");
        let l = names.iter().enumerate().filter(|(i,_)|lore::equipment::stocks(&self.s,city,day,slot,*i)).map(|(i, n)| {
            let (own, old) = (i == mine && lore::growth::dons(&self.s,slot), i <= mine);
            let low = LEVEL[i] > lv;
            let short = SCALES[i] > 0 && self.s.have("scale") < SCALES[i];
            let power = if Save::scholar(c.id) { FOCUS[i] } else { STEEL[i] };
            let stat = if weapon { format!("{} % damage", (power * 100.0).round()) } else { format!("{} · +{} HP",super::closet::stats(&format!("a.{}.{i}",c.id),0),HP[i]) };
            let right = if own { "Equipped".into() } else if old { "Outgrown".into() } else if low { format!("Level {}", LEVEL[i]) } else { format!("{} gold{}", money(COST[i] as f64), if SCALES[i] > 0 { format!(", {} Dragon Scales", SCALES[i]) } else { String::new() }) };
            let name = *n;
            row(format!("{} · {}",lore::equipment::tier(i),n), stat, right, move |p| {
                if p.s.u("day")!=day || p.town()!=city{return p.tell("The stock has changed.")}
                if !p.buys(&format!("gear.{}.{slot}", c.id), COST[i]) {
                    return;
                }
                if SCALES[i] > 0 {
                    p.give("scale", -(SCALES[i] as i32));
                }
                if lore::growth::dons(&p.s, slot) { p.give(&format!("{slot}.{}.{mine}",c.id),1); }
                p.s.set(&format!("off.{slot}"), 0.0);
                if slot=='a' { p.change_dress("armour"); }
                p.s.set(&format!("gear.{}.{slot}", c.id), i as f64);
                let f = p.men[0].life / p.men[0].max;
                p.men[0].measure(Some(&p.s));
                p.men[0].life = (p.men[0].max * f).round();
                p.snd("equip", None, 1.0);
                p.tell(format!("{name} equipped."));
                p.store();
            }).now(own).off(own || old || low || short).gem(GEMS[i].0, GEMS[i].1)
        }).collect();
        let t = title.clone();
        let mut opts = vec![button("Ore and materials", move |p| p.go(Page::Trade("smithy", t, "“Ore, coal, hides, timber, and steel you made yourself. I pay by weight and by mood.”".into(), false)))];
        if weapon {
            if c.id == "hunter" {
                let n = (50-self.s.arrows()).min(10);
                let label = if n == 0 { "Quiver full".to_string() } else { format!("Buy {n} arrows · {n} gold") };
                opts.push(button(label, |p| {
                    p.s.why("arrows buy");
                    let got = p.s.restock_arrows(false);
                    if got>0 {p.store(); p.tell(format!("Bought {got} arrows."));}
                }).off(n==0 || self.s.u("gold")<n));
            }
            let rods = self.host_folk().is_some_and(|f| f.realm == "human" || !f.d.sign.is_empty() && f.realm == "elf");
            opts.push(button("Tools", move |p| p.go(Page::Tools(rods))));
        } else {
            opts.push(button("Clothes & umbrellas", |p| p.go(Page::Draper)));
        }
        if c.id == "smith" && self.near_forge() {
            opts.push(button("Use the forge", move |p| p.go(Page::Forge(CLASSES.iter().position(|q| q.id == c.id).unwrap_or(0), weapon))));
        }
        Sheet::new(title, vec![Block::P(line), self.wallet(), Block::List(l)], opts).wide()
    }
    fn forge_page(&mut self, cls: usize, weapon: bool) -> Sheet {
        let k = self.skill_for(false);
        if k < 0 {
            return Sheet::new("The forge", vec![Block::P("The anvil is warm. You are not a smith, and the anvil can tell.".into())], vec![]).wide();
        }
        let slot = if weapon { 'w' } else { 'a' };
        let c = &CLASSES[cls];
        let mut body = vec![
            Block::Craft("Forging".into(),k as u32,self.s.craft("forging").1),
            Block::P(format!("Skill {k} of 20 at the forge. Dig ore in the dungeons, bring coal, logs and hides, and make anything the shops sell. Sell it on, or wear it if it is made for your class.")),
            Block::Tabs(CLASSES.iter().enumerate().map(|(i, c)| button(c.name, move |p| p.turn_to(Page::Forge(i, weapon))).on(i == cls)).collect()),
            Block::Tabs(vec![button("Weapons", move |p| p.turn_to(Page::Forge(cls, true))).on(weapon), button("Clothing", move |p| p.turn_to(Page::Forge(cls, false))).on(!weapon)]),
        ];
        let cards = (0..COST.len()).map(|t| {
            let id = format!("{slot}.{}.{t}", c.id);
            let need = forge_need(t, slot);
            let lv = forge_level(t);
            let low = k < lv as i32;
            Card { title: format!("{} · {}",lore::equipment::tier(t),item_name(&id)), note: String::new(), text: if low { format!("Needs forging skill {lv}") } else { format!("Worth about {} gold.\n{}", money(worth(&id) as f64), need_text(self, &need)) }, acts: vec![button("Forge", move |p| {
                p.close();
                p.work_forge(c.id, t, slot);
            }).off(low || !self.stocked(&need))], id }
        }).collect();
        body.push(Block::Cards(cards));
        Sheet::new("The forge", body, vec![]).wide()
    }
    pub(super) fn parasols(&self) -> Vec<Block> {
        let l = UMBRELLAS.iter().map(|u| {
            let (id, name, price) = (u.0, u.1, u.2);
            let own = self.s.on(&format!("parasol.{id}"));
            let on = self.s.word("umbrella") == id;
            let mut r = row(name, u.6, if on { "In your hand".into() } else if own { "Yours".into() } else { format!("{} gold", money(price as f64)) }, move |p| {
                if own {
                    p.s.say("umbrella", id);
                    p.snd("equip", None, 1.0);
                } else if p.buys(&format!("parasol.{id}"), price) {
                    p.s.set(&format!("parasol.{id}"), 1.0);
                    p.s.say("umbrella", id);
                    let wet = p.sky.rain > 0.2;
                    p.s.set("brolly", wet as u32 as f64);
                    p.snd("equip", None, 1.0);
                    p.tell(format!("{name} is yours. Press 0 to open it."));
                }
                p.store();
            }).now(on).off(on);
            r.umbrella = Some(id);
            r
        }).collect();
        vec![Block::P("“Oiled paper, split bamboo and a great deal of patience. The rain hates me.”".into()), Block::Soft("An umbrella keeps the rain off, so you stay warm for longer. Press 0 to open it or fold it. It folds by itself when a fight starts.".into()), Block::List(l)]
    }
    /// What an alchemist can brew, at a bench or without one.
    pub(super) fn brewing(&self, bench: bool) -> Vec<Block> {
        let k = self.skill_for(true);
        let cards = BREWS.iter().map(|r| {
            let low = k < r.lv as i32;
            Card { id: r.id.into(), title: item_name(r.id), note: String::new(), text: if low { format!("Needs alchemy skill {}", r.lv) } else { format!("{}\n{}", item_desc(r.id), need_text(self, r.need)) }, acts: vec![button(format!("Brew {}", r.n), move |p| {
                if let Some(id) = p.brew(r, bench as u32 as f32) {
                    p.tell(format!("{} × {}", r.n, item_name(&id)));
                }
            }).off(low || !self.stocked(r.need))] }
        }).collect();
        vec![Block::Soft(format!("Skill {k} of 20 in alchemy. {} Practice raises the quality from Watery to Masterwork.", if bench { "A proper bench gives finer brews." } else { "Brewing on your knee works, but a proper bench gives finer brews." })), Block::Cards(cards)]
    }
    fn brew_page(&mut self) -> Sheet {
        if self.skill_for(true) < 0 {
            return Sheet::new("Your alembic", vec![Block::P("You look at the glassware. The glassware looks at you. Only alchemists know what goes in first.".into())], vec![]).wide();
        }
        Sheet::new("Your alembic", self.brewing(true), vec![]).wide()
    }

    // ---------- the fire ----------
    fn raw(&self) -> Vec<(String, u32)> {
        self.s.all("bag.").filter(|i| i.1 > 0.0 && item(i.0).is_some_and(|q| !q.cook.is_empty())).map(|i| (i.0.to_string(), i.1 as u32)).collect()
    }
    /// What can be roasted and cooked with what one has, at a stove or over an open fire. Without a fire it is only told.
    pub(super) fn cooking(&self, stove: bool, lit: bool) -> Vec<Block> {
        let mut body = vec![];
        let raw = self.raw();
        if !raw.is_empty() {
            body.push(Block::Head("Straight on the fire".into()));
            body.push(Block::Cards(raw.iter().map(|(id, n)| {
                let q = id.clone();
                Card { id: id.clone(), title: format!("{} × {n}", item_name(id)), note: String::new(), text: format!("Becomes {}.", item_name(item(id).unwrap().cook)), acts: vec![button("Roast", move |p| p.cook(&q)).off(!lit)] }
            }).collect()));
        }
        body.push(Block::Head("Recipes".into()));
        let mut l: Vec<(&Recipe, bool)> = DISHES.iter().filter(|d| d.simple || stove).map(|d| (d, self.stocked(d.need))).collect();
        l.sort_by_key(|d| !d.1);
        body.push(Block::Cards(l.into_iter().map(|(d, ok)| Card { id: d.id.into(), title: format!("{}{}", item_name(d.id), if d.n > 1 { format!(" × {}", d.n) } else { String::new() }), note: String::new(), text: format!("{}\n{}", item_desc(d.id), need_text(self, d.need)), acts: vec![button("Cook", move |p| {
            if p.prepare(d) {
                let t = ["Smells right.", "Perfect.", "Chef’s kiss.", "Nobody burned anything."][p.rng.below(4)];
                p.tell(format!("{}. {t}", item_name(d.id)));
            }
        }).off(!ok || !lit)] }).collect()));
        body
    }
    /// What else one does by a fire.
    pub(super) fn by_the_fire(&self) -> Vec<Button> {
        let raw = self.raw();
        let mut opts = vec![];
        if raw.len() > 1 {
            opts.push(button("Roast everything", move |p| raw.iter().for_each(|(id, n)| (0..*n).for_each(|_| p.cook(id)))));
        }
        opts.push(button("Rest until healed", |p| {
            p.heal(0, 1e9, true);
            let t = (p.s.get("clock") + 0.05).min(0.995);
            p.s.set("clock", t);
            p.s.set("warmth", 100.0);
            for (k, n) in [("food", 4.0), ("water", 5.0)] {
                let v = (p.s.get(k) - n).max(5.0);
                p.s.set(k, v);
            }
            p.close();
            p.black = 1.0;
            p.tell("You doze by the fire for a while.");
        }));
        opts
    }
    fn kitchen(&mut self) -> Sheet {
        let mut body = vec![Block::P("Hot stove, sharp knives, and nobody watching. What will it be?".into())];
        body.extend(self.cooking(true, true));
        let raw = self.raw();
        let opts = if raw.len() > 1 { vec![button("Roast everything", move |p| raw.iter().for_each(|(id, n)| (0..*n).for_each(|_| p.cook(id))))] } else { vec![] };
        Sheet::new("The kitchen", body, opts).wide()
    }
    /// What is made with bare hands.
    pub(super) fn kits(&self) -> Vec<Block> {
        let mut fire = need_text(self, &[("stick", 3), ("stone", 4)]);
        if !self.men[0].is("mage") {
            let t = "2 leaves or bark";
            fire += &format!(", {}", if self.kindling() >= 2 { good(t) } else { bad(t) });
        }
        let make = |id: &'static str, title: String, small: &str, need: String, ok: bool| Card { id: id.into(), title, note: String::new(), text: format!("{small}\n{need}"), acts: vec![button("Make", move |p| p.make_kit(id)).off(!ok)] };
        let n = |id: &str| if self.s.have(id) > 0 { format!(" × {}", self.s.have(id)) } else { String::new() };
        let mut l = vec![
            make("campfire", format!("Campfire{}", n("campfire")), "Warms, cooks and keeps the night away.", fire, self.can_fire()),
            make("tent", format!("Tent{}", n("tent")), "Shelter from the cold, and somewhere to sleep.", need_text(self, &[("hide", 3), ("stick", 5)]), self.stocked(&[("hide", 3), ("stick", 5)])),
            make("waterskin", format!("Waterskin · {} of 4", self.s.u("skins")), "Three sips each. Fill it at a well or a lake.", need_text(self, &[("hide", 2)]), self.s.have("hide") >= 2 && self.s.u("skins") < 4),
        ];
        if self.men[0].is("smith"){
            for (id,name) in lore::equipment::TOOLS{
                let need=lore::deeds::recipe(id,"smith",0).unwrap();
                let help=if id=="workshop"{"Place in your rented shop or outdoors for two hours."}else{"Part of a field forge."};
                l.push(make(id,format!("{name}{}",n(id)),help,need_text(self,&need),self.stocked(&need)));
            }
        }
        if self.men[0].is("hunter") {
            let left = self.s.arrows();
            l.push(Card { id: "arrows".into(), title: format!("10 arrows · {left} of 50"), note: String::new(), text: format!("Straight into the quiver.\n{}", need_text(self, &[("stick", 2), ("iron", 1)])), acts: vec![button("Make", |p| {
                p.s.why("arrows make");
                if p.s.restock_arrows(true) > 0 {
                    p.store();
                    p.tell("Made 10 arrows.");
                }
            }).off(left > 40 || !self.stocked(&[("stick", 2), ("iron", 1)]))] });
        }
        vec![Block::Soft("What you make lies in your bag (B). Drag a kit to one of the keys 1 to 9 and use it from there. Pack up your tent within two hours, even if you leave the server.".into()), Block::Cards(l)]
    }

    // ---------- the ring ----------
    fn arena_page(&mut self) -> Sheet {
        let l = self.ladder();
        let me = l.iter().position(|q| q.6.is_none()).unwrap_or(0);
        let guest = self.ring_guest().map(String::from);
        let busy = self.bout.is_some() || !self.cup.is_empty() || self.next_cup.0 > 0.0 || guest.is_some();
        let won = self.s.get("cups");
        let beaten = self.s.u("arena") as usize;
        let lessons = self.s.all("lore.").map(|l| l.1).sum::<f64>().round();
        let mut cup = vec![
            row("Enter the cup", "Eight fighters, three rounds, one night", format!("50 gold · won {won}"), |p| {
                p.s.why("enter");
                if p.pay(50) {
                    p.close();
                    p.tournament();
                }
            }).now(true).off(busy),
            row(if self.buddy.is_some() { "Fight Sora" } else { "Fight a friend" }, if self.buddy.is_some() { "Player two, best of three" } else { "Add player two under Party (P) first" }, "Two players", |p| {
                p.close();
                p.versus();
            }).off(busy || self.buddy.is_none()),
            row("Watch a match", "Two adventurers, one ring", "Bets are open", |p| {
                let mut l: Vec<usize> = (0..RIVALS.len()).collect();
                l.sort_by(|a, b| p.elo(Some(*a)).total_cmp(&p.elo(Some(*b))));
                let i = p.rng.below(l.len() - 1);
                p.go(Page::Bets(l[i], l[i + 1]));
            }).off(busy),
        ];
        if self.net.is_some() {
            // two at one keyboard is not for a server, where friends meet as themselves
            cup.remove(1);
        }
        let rank = l.into_iter().enumerate().map(|(i, (name, elo, w, d, lv, cls, r))| {
            row(format!("{}. {name}", i + 1), format!("{}, level {lv} · {w} wins, {d} losses", class(cls).name), format!("{}{}", elo.round(), if r.is_some() { " · Challenge" } else { " · You" }), move |p| {
                if let Some(r) = r {
                    p.close();
                    p.challenge(r, None);
                }
            }).now(r.is_none()).off(r.is_none() || busy || i + 3 < me)
        }).collect();
        let champs = CHAMPIONS.iter().enumerate().map(|(i, c)| {
            row(c.name, format!("{}, level {}", class(c.cls).name, c.lv), if i < beaten { format!("Beaten · rematch for {}", (c.prize as f32 * 0.3).round()) } else if i == beaten { format!("Prize {} gold", money(c.prize as f64)) } else { "Beat the others first".into() }, move |p| {
                p.close();
                p.duel(i);
            }).now(i == beaten).off(i > beaten || busy)
        }).collect();
        Sheet::new("The Arena", vec![
            Block::P(match guest {
                Some(n) => format!("“Not now. {n} is in the ring. You can watch from the rail like everybody else.”"),
                None => "“No killing, no biting, no refunds. The crowd likes a story.”".into(),
            }),
            Block::Soft(format!("Losing costs nothing but pride. Everyone who fights here learns, and they remember how you fight{}. Hits inside the ring are not a crime.", if lessons > 0.0 { format!(": {lessons} lessons so far") } else { String::new() })),
            Block::Head("The cup".into()),
            Block::List(cup),
            Block::Head("Ranking".into()),
            Block::List(rank),
            Block::Head("The champions".into()),
            Block::List(champs),
        ], vec![]).wide()
    }

    // ---------- doors that are shut ----------
    fn steward(&mut self) -> Sheet {
        let (who, id) = self.host_folk().map_or(("Steward".to_string(), "empire"), |f| (f.c.name.clone(), f.d.court));
        let realm = super::folk::court_realm(id);
        let name = self.court_name(id);
        let big = matches!(id, "empire" | "elf" | "beast" | "human");
        let fee = if id == "empire" { 600 } else if big { 250 } else { 120 };
        let lv = self.s.level();
        let (need, ok) = if id == "empire" { ("rank C at the Guild", self.s.u("rank") >= 3 || self.s.u("quest") >= 3) } else if big { ("level 6", lv >= 6) } else { ("level 4", lv >= 4) };
        let owed = self.owed(realm);
        if owed > 0.0 {
            return Sheet::new(who, vec![Block::P(format!("“You owe {} {} gold. People with debts do not get to admire the ceilings. Pay a guard, then come back.”", short(realm), money(owed)))], vec![]);
        }
        let tour = || button("What is there to see?", |p| p.go(Page::Tour));
        if self.s.on(&format!("pass.{id}")) {
            return Sheet::new(who, vec![Block::P("“Your name is on the list. Wipe your feet, do not touch the paintings, and bow when it feels right.”".into())], vec![button("Thank you", |p| p.close()), tour()]);
        }
        let grant = move |p: &mut Play, paid: bool| {
            p.s.set(&format!("pass.{id}"), 1.0);
            p.snd("quest", None, 1.0);
            let n = p.court_name(id);
            p.close();
            p.notice("Permission granted", &[format!("You may enter {n}."), if paid { "The steward slips your coins into a very deep pocket." } else { "The guards have been told your name." }.into()]);
        };
        let hi = if id == "empire" { "“The King’s Castle is not a tavern. Nobody walks in without leave, or the Royal Guard walks them out. Quickly.”".into() } else { format!("“{} is open to those with a reason to be here. Do you have a reason?”", name.replacen("the ", "The ", 1)) };
        let mut opts = vec![];
        if ok {
            opts.push(button("Ask for leave to enter", move |p| grant(p, false)));
        }
        opts.push(button(format!("Donate {fee} gold"), move |p| {
            if p.pay(fee) {
                grant(p, true);
            }
        }));
        opts.push(tour());
        Sheet::new(format!("{who}, Steward"), vec![Block::P(hi), Block::Soft(format!("Free of charge from {need}{}. Otherwise a donation of {fee} gold does wonders. You have {} gold.", if ok { ". That is you" } else { "" }, money(self.s.get("gold"))))], opts)
    }
    pub fn court_name(&self, id: &str) -> &'static str {
        match id {
            "elf" => "the Moon Court",
            "beast" => "the Great Den",
            "human" => "Lastlight Keep",
            "wintermere" => "Winterhall",
            "goosegate" => "Goosegate Manor",
            "barley-cross" => "Barley Court",
            "whitby-hollow" => "Hollow Hall",
            "lunareth" => "the Tide Court",
            _ => "the King’s Castle",
        }
    }
    fn guard_page(&mut self) -> Sheet {
        let here = self.land;
        let owed = self.owed(here);
        let who = guards_of(here);
        if self.outcast() && self.hunted() && owed == 0.0 {
            return Sheet::new(who, vec![Block::P("“It surrenders? Can it do that?” They look at each other. Nobody has a page for this.".into()), Block::P("“Out. Through the gate. Now. And we will all say that you fought like a beast.”".into())], vec![button("Let them walk you out", |p| {
                p.close();
                p.dismount(0);
                p.black = 1.1;
                p.jail();
                p.wanted.clear();
                p.arrive();
            }), button("No", |p| p.close())]);
        }
        if owed == 0.0 {
            return Sheet::new(who, vec![Block::P("“All quiet. Keep it that way.”".into())], vec![]);
        }
        Sheet::new(who, vec![Block::P(format!("“You owe {} {} gold for disturbing the peace. Pay, or we settle it the loud way.”", if here == "empire" { "the city" } else { short(here) }, money(owed))), self.wallet()], vec![button(format!("Pay {} gold", money(owed)), move |p| {
            if p.pay_debt(here) {
                p.snd("coin", None, 1.0);
                p.close();
                p.tell("Your name is clean again.");
            } else {
                p.pay(owed as u32);
            }
        })])
    }
    /// Rook: a board, wages, and letters from those in the city who do not mind horns.
    fn broker(&mut self) -> Sheet {
        let out = self.outcast();
        let p=self.men[0].pos;
        let town=lore::places::BRANCHES.iter().find(|b|(p.x-b.2).hypot(p.z-b.3)<4.5).map_or("Cinderhollow",|b|b.1);
        let local=town!="Cinderhollow";
        let mut body = vec![Block::P(if local { "Register here, collect contract rewards or read letters from the capital." } else if out { "“Another one the city threw back. Good. The Guild posts work it is too polite to do, and Mira sends it out here with a crow. She counts results. Not horns.”" } else { "“A visitor from the clean side! Sit. Do not touch the tail. The Guild sends me the notes nobody wants.”" }.into()), Block::Soft(self.standing_line())];
        if out {
            let l = ["empire", "elf", "beast", "human"].iter().map(|r| format!("{} {}", short(r), self.repute(r).round())).collect::<Vec<_>>().join(", ");
            body.push(Block::Soft(format!("Folk in the cities run from your kind, and the guards attack on sight. Slay what threatens them and finish quests: at a reputation of {PARDON} a country lets you walk in the open. {l}.")));
        }
        let l = self.paid(|q| format!("{} will hear of it", q.npc));
        if !l.is_empty() {
            body.push(Block::List(l));
        }
        let mut opts = vec![];
        if let Some(p) = self.progress().filter(|p| p.3) {
            opts.push(button(format!("Claim rank {}", p.0), |p| p.promote()));
        }
        if self.s.u("rank") == 5 {
            let trials = self.trials();
            let ready = trials.iter().all(|t| t.1);
            body.push(Block::Trials(trials.into_iter().map(|t| (t.1, format!("{} {}", t.0, t.2))).collect()));
            if ready {
                opts.push(button("Accept rank S", |p| {
                    p.close();
                    p.crown_s();
                }));
            }
        }
        if !self.s.on("adventurer") {
            opts.push(button("Join Adventure Guild · contracts", |p| p.join_guild("adventurer")));
        } else {
            opts.push(button("Look at the notes", |p| p.go(Page::Board)));
        }
        if !self.s.on("merchant") {
            opts.push(button("Join Merchant Guild · better prices", |p| p.join_guild("merchant")));
        }
        opts.push(button("A letter from Mira", |p| p.go(Page::Story)));
        if self.s.u("quest") >= 2 {
            opts.push(button("A letter from Sir Leon", |p| p.go(Page::Knight)));
        }
        if !local && !self.s.on("tools.glamour") {
            opts.push(button("Buy the Quiet Charm · 400 gold", |p| {
                if p.buys("tools.glamour", lore::deeds::CHARM) {
                    p.s.set("tools.glamour", 1.0);
                    p.snd("equip", None, 1.0);
                    p.tell("The Quiet Charm hums. Guards must be very close to notice what you are.");
                    p.store();
                }
            }));
        }

        if self.s.on("adventurer") || self.s.on("merchant") {
            opts.push(button("Sell what you carry", |p| p.go(Page::Trade("guild", "Guild counter".into(), "Sell goods at member prices.".into(), true))));
        }
        Sheet::new(format!("{town} · Adventure Guild"), body, opts)
    }

    // ---------- a shop of one's own ----------
    fn lot_page(&mut self, l: usize) -> Sheet {
        let lot = &LOTS[l];
        if self.taken(l) && !self.rents(l) {
            return self.visit_page(l);
        }
        if !self.rents(l) {
            return Sheet::new("Shop to let", vec![Block::P(format!("“Dry, sturdy, and nobody has died in it recently. In {}. Do what you like inside. Pay on time.”", lot.place)), Block::Soft(format!("Deposit {} gold, then {} gold every day, taken from the till first. Furnish it, stock the shelves and customers will come by themselves. Smiths, alchemists and cooks can work here too.", money(lot.deposit as f64), money(lot.rent as f64))), self.wallet()], vec![button(format!("Rent it · {} gold", money(lot.deposit as f64)), move |p| {
                if !p.rent(l) {
                    p.pay(lot.deposit);
                }
            }), button("Not today", |p| p.close())]);
        }
        let k = Play::lot_key(l);
        let name = { let n = self.s.word(&format!("{k}.name")); if n.is_empty() { format!("{}’s shop", self.s.name) } else { n.to_string() } };
        let desk = self.room(l).is_some_and(|r| r.items.iter().any(|i| matches!(i.def().id, "counter" | "corner")));
        let (till, markup) = (self.s.get(&format!("{k}.till")), self.s.f(&format!("{k}.markup")));
        let word = if markup < 0.9 { "They will queue" } else if markup < 1.3 { "Fair" } else if markup < 1.6 { "Bold" } else { "Daylight robbery" };
        let mut body = vec![
            Block::Soft(format!("{}. Rent {} gold a day. Shelves {} of {}. Charm {}{}", lot.place, money(lot.rent as f64), self.shelved(l), self.room_in(l), self.charm(l).round(), if desk { "" } else { ". \x02You need a counter before anyone will buy.\x02" })),
            Block::P(match self.s.u(&format!("{k}.debt")) {
                0 => format!("The till holds {} gold. The landlord comes at dawn and takes {} of it, or the rest from your purse.", b(money(till)), money(lot.rent as f64)),
                n => format!("The till holds {} gold. \x02You owe the landlord. {} left before the locks are changed.\x02", b(money(till)), if n >= 2 { "One day is" } else { "Two days are" }),
            }),
            Block::Input("Name", name.clone()),
            Block::Slider("Prices", format!("{} % {word}", (markup * 100.0).round()), (markup - 0.6) / 1.4, Box::new(move |p, v| p.s.set(&format!("{}.markup", Play::lot_key(l)), (((0.6 + v * 1.4) * 20.0).round() / 20.0) as f64))),
        ];
        let log = self.s.word(&format!("{k}.log"));
        if !log.is_empty() {
            body.push(Block::Head("Lately sold".into()));
            body.push(Block::Soft(log.split(';').filter_map(|t| t.split_once('|')).map(|(n, c)| format!("{n}, {}", money(c.parse().unwrap_or(0.0)))).collect::<Vec<_>>().join(" · ")));
        }
        Sheet::new(name, body, vec![button("Empty the till", move |p| {
            let k = format!("{}.till", Play::lot_key(l));
            let v = p.s.get(&k);
            p.s.why(format!("till {}", LOTS[l].id));
            p.s.add("gold", v);
            p.s.add(&k, -v);
            p.snd("coin", None, 1.0);
            p.store();
        }).off(till <= 0.0), button("Stock the shelves", move |p| p.go(Page::Shelves(l))), button("Furnish the shop", move |p| p.go(Page::Decor(l))), button("End the lease", move |p| p.go(Page::EndLease(l)))]).wide()
    }
    /// What somebody else has for sale.
    fn visit_page(&mut self, l: usize) -> Sheet {
        let l_ = self.shelf_stock(l);
        let inside = self.lot_at(self.men[0].pos, 1.5) == Some(l);
        let mut body = vec![Block::Soft(format!("{} keeps this shop. {}", self.tenant(l), LOTS[l].place)), self.wallet()];
        body.push(if l_.is_empty() { Block::P("There is nothing on the shelves just now.".into()) } else {
            Block::Cards(l_.into_iter().map(|(id, n)| {
                let (q, c) = (id.clone(), self.shelf_price(l, &id));
                Card { title: item_name(&id), note: String::new(), text: format!("{n} left at {} gold each", money(c as f64)), acts: vec![button("Buy", move |p| p.buy_in(l, &q)).off(!inside || self.s.get("gold") < c as f64)], id }
            }).collect())
        });
        Sheet::new(self.shop_title(l), body, vec![]).wide()
    }
    fn shelves_page(&mut self, l: usize) -> Sheet {
        let free = self.room_in(l).saturating_sub(self.shelved(l));
        let on: Vec<Card> = self.shelf_stock(l).into_iter().map(|(id, n)| {
            let q = id.clone();
            Card { title: item_name(&id), note: String::new(), text: format!("{n} for sale at {} each", money(self.shelf_price(l, &id) as f64)), acts: vec![button("Take back", move |p| p.unshelve(l, &q))], id }
        }).collect();
        let mut bag: Vec<(String, u32)> = self.s.all("bag.").filter(|i| i.1 > 0.0 && worth(i.0) > 0).map(|i| (i.0.to_string(), i.1 as u32)).collect();
        bag.sort_by_key(|i| std::cmp::Reverse(worth(&i.0)));
        let bag = bag.into_iter().map(|(id, n)| {
            let (a, c) = (id.clone(), id.clone());
            let mut acts = vec![button("Put 1", move |p| {
                p.shelve(l, &a, 1);
            }).off(free == 0)];
            if n > 1 {
                acts.push(button(format!("Put {}", free.min(n)), move |p| {
                    p.shelve(l, &c, 999);
                }).off(free == 0));
            }
            Card { title: item_name(&id), note: String::new(), text: format!("{n} in your bag. Would sell for {}.", money(self.shelf_price(l, &id) as f64)), acts, id }
        }).collect();
        let mut body = vec![Block::Soft(format!("{free} of {} places free. Customers pay more than the shops do.", self.room_in(l))), Block::Head("On the shelves".into())];
        body.push(if on.is_empty() { Block::P("Empty.".into()) } else { Block::Cards(on) });
        body.push(Block::Head("In your bag".into()));
        body.push(Block::Cards(bag));
        Sheet::new("Shelves", body, vec![]).wide()
    }
}
